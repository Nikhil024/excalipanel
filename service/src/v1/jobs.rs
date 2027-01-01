//! What takes a while: importing a model, exporting one, and drawing a diagram. Whoever asks gets a job at once, looks at how far it is, and
//! fetches the result by itself. Whether they may is looked at when it's asked for, when it's done, and when the result is fetched.
//!
//! Jobs are in the database, so they go on after the server was stopped. An import is one change that has the id of its job, so however
//! often it's begun it's made once.

use super::call::by_time;
use super::diagrams::with_frames;
use super::pictures::{self, Format, How};
use excalidraw_rs::architecture::dynamic::Told;
use super::{Answer, Call, Operation, op};
use crate::error::{Error, Result, checked};
use crate::keys::{Level, Meter};
use crate::orgs::{caller, read, word};
use crate::policy::{Right, Role};
use crate::sql::{Connection, OptionalExtension, Row, params};
use crate::{Service, api, store};
use axum::http::Method;
use excalidraw_rs::architecture::overlay::{About, Facet, Overlay};
use excalidraw_rs::architecture::shared::{Deed, Request};
use excalidraw_rs::architecture::{
    self as arch, Action, Command, Effect, Export, FORMAT_VERSION, FieldChange, Graph, Id, Import, Issue, Kind, Known, Model, ObjectKind, Project, Scope, channels_csv, connections_csv, contracts_csv, dependencies_json, history, objects_csv_at, picture,
    foreign, hand::{self, Gone}, read_import_from, redacted, report, report_pdf, tried, would,
};
use excalidraw_rs::export::Paper;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;

pub const TABLES: &str = "
CREATE TABLE jobs (
  id TEXT PRIMARY KEY, organization TEXT NOT NULL REFERENCES organizations ON DELETE CASCADE, landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE,
  user TEXT NOT NULL, kind TEXT NOT NULL, asked TEXT NOT NULL, input BLOB, state TEXT NOT NULL, progress INTEGER NOT NULL DEFAULT 0, tries INTEGER NOT NULL DEFAULT 0,
  created INTEGER NOT NULL, begun INTEGER, ended INTEGER, revision INTEGER, counts TEXT, problem TEXT, mime TEXT, name TEXT, size INTEGER, result BLOB
) STRICT;
CREATE INDEX jobs_of ON jobs (organization, state);
CREATE INDEX jobs_on ON jobs (landscape, created);
";

const DAY: i64 = 24 * 60 * 60 * 1000;
/// How many jobs of an organization can be waiting or running.
pub const MOST_JOBS: i64 = 20;
/// How large a result can be, and all of an organization together that are kept.
const MOST_BYTES: usize = 64 << 20;
pub const MOST_KEPT: i64 = 256 << 20;
/// How long it's told that there was a job.
const TOLD: i64 = 30 * DAY;
/// So many things that are wrong are listed with a job.
const MOST_ISSUES: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum JobKind {
    Import,
    Export,
    Picture,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
#[schemars(rename = "JobState")]
pub enum State {
    Waiting,
    Running,
    /// The result is there, for a day.
    Done,
    /// Nothing was changed. `problem` says why.
    Failed,
}

/// Something that takes a while.
#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Job {
    pub id: Id,
    pub kind: JobKind,
    pub landscape: Id,
    pub state: State,
    /// From 0 to 100.
    pub progress: u8,
    pub created: i64,
    pub begun: Option<i64>,
    pub ended: Option<i64>,
    /// The revision of the landscape that an import made, or that something else is of.
    pub revision: Option<u64>,
    /// What an import did.
    pub counts: Option<Counts>,
    pub problem: Option<Problem>,
    pub result: Option<Made>,
}

/// What can be fetched.
#[derive(Clone, Debug, Serialize, JsonSchema)]
#[schemars(rename = "JobResult")]
pub struct Made {
    pub name: String,
    pub mime: String,
    /// In bytes.
    pub size: u64,
    /// When it's deleted.
    pub until: i64,
}

/// Why a job failed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(rename = "JobProblem")]
pub struct Problem {
    /// The same words as in the answers of other operations, such as `wrong` or `not-allowed`.
    pub error: String,
    pub message: String,
    /// What's wrong with the file.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub issues: Vec<Said>,
    /// How many more there are.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub more: usize,
}

fn is_zero(n: &usize) -> bool {
    *n == 0
}

/// Something about a part of a file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(rename = "FileIssue")]
pub struct Said {
    /// Which file it's in, if several were sent.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub file: String,
    /// Such as `objects[3].parent`. Empty if it's about all of the file.
    pub path: String,
    /// Counted from 1, if it's known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
    pub message: String,
}

impl From<&Issue> for Said {
    fn from(i: &Issue) -> Said {
        Said { file: i.file.clone(), path: i.path.clone(), line: i.line, message: i.message.clone() }
    }
}

/// How many records of a file are new, change something, or are there already.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(rename = "ImportCounts")]
pub struct Counts {
    pub new: usize,
    pub changed: usize,
    pub same: usize,
    /// Those that are in none of the files any more, and are taken out. Only for what's written by hand.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub gone: usize,
}

/// What an import does, or would do.
#[derive(Clone, Debug, Default, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(rename = "ImportCheck")]
pub struct Found {
    /// Whether it can be imported.
    pub fine: bool,
    /// Whether all of it is there already, so that nothing would change.
    pub nothing: bool,
    pub counts: Counts,
    /// What changes in the landscape, field by field. Without a field it's all of a record that comes or goes.
    pub changes: Vec<FieldChange>,
    /// What comes with it, such as what can't be on a diagram any more.
    pub effects: Vec<String>,
    /// What's wrong. Nothing is imported before it's right.
    pub issues: Vec<Said>,
    /// What should be looked at.
    pub notes: Vec<Said>,
    /// What's in the file and isn't imported, such as diagrams.
    pub skipped: Vec<Skipped>,
    /// It was read as one of IcePanel's, which was only tried with files made for tests.
    pub from_icepanel: bool,
    /// Which other tool it was written for: `Structurizr`, `LikeC4` or `Backstage`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub written_for: Option<String>,
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
#[schemars(rename = "LeftOut")]
pub struct Skipped {
    pub what: String,
    pub count: usize,
}

// ------------------------------------------------------------------- what's asked for

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum KnownWord {
    /// It becomes as it's in the file, where the file says something.
    #[default]
    Update,
    /// It stays as it is.
    Keep,
}

/// What becomes of what's in none of the files, where they have the list that it'd be in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum RestWord {
    #[default]
    Keep,
    /// It's taken out, unless that's more than a quarter of all of its kind. Then nothing is done.
    Remove,
    /// It's taken out, however much it is.
    Force,
}

impl RestWord {
    fn is_usual(&self) -> bool {
        *self == RestWord::Keep
    }

    fn gone(self) -> Gone {
        match self {
            RestWord::Keep => Gone::Keep,
            RestWord::Remove => Gone::TakeOut,
            RestWord::Force => Gone::Force,
        }
    }
}

/// How to import.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct Importing {
    /// What to do with what's there already. It's updated if nothing is said.
    known: Option<KnownWord>,
    /// What becomes of what's no longer in it. It stays if nothing is said. Only for models that are written by hand.
    rest: Option<RestWord>,
}

/// JSON, YAML, Mermaid, Structurizr's DSL, LikeC4 or a catalogue of Backstage, up to 8 MB. Several files that belong together come as a ZIP.
#[derive(JsonSchema)]
#[allow(dead_code)]
struct ModelText(String);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
#[schemars(rename = "ExportFormat")]
enum Kinds {
    /// The model for other programs. It can be imported again.
    Json,
    /// The same as YAML.
    Yaml,
    /// YAML that people write by hand, with names in place of ids. It can be imported again.
    ByHand,
    /// The DSL of Structurizr, as far as there are words for it in there. Only of a whole landscape.
    Structurizr,
    /// All there is, with diagrams, images, versions and proposals. Only of a whole landscape as it is now.
    Excalipanel,
    Pdf,
    Html,
    Markdown,
    /// For language models.
    Llms,
    ObjectsCsv,
    ConnectionsCsv,
    ContractsCsv,
    ChannelsCsv,
    Dependencies,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum Orientation {
    #[default]
    Portrait,
    Landscape,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum PaperSize {
    A3,
    A4,
    A5,
    Letter,
    Legal,
    Tabloid,
}

impl PaperSize {
    fn paper(self) -> Paper {
        match self {
            PaperSize::A3 => Paper::A3,
            PaperSize::A4 => Paper::A4,
            PaperSize::A5 => Paper::A5,
            PaperSize::Letter => Paper::Letter,
            PaperSize::Legal => Paper::Legal,
            PaperSize::Tabloid => Paper::Tabloid,
        }
    }
}

/// What to export, and as what. Of these, only one can be said: `domain`, `object`, `diagram` or `flow`. Without any it's all of it.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(rename = "NewExport")]
struct Exporting {
    format: Kinds,
    /// The newest version of the schema that you can read, for `json` and `yaml`. It's 1, 2 or 3. A file is always written as the oldest one that has all that's in it. If
    /// it needs more than you can read, the export fails and says so.
    schema_version: Option<u32>,
    /// A domain with all that's in it.
    domain: Option<Id>,
    /// An object with all that's in it.
    object: Option<Id>,
    /// What's shown on a diagram.
    diagram: Option<Id>,
    /// What the steps of a flow are about.
    flow: Option<Id>,
    /// A proposal, rather than how it is now.
    draft: Option<Id>,
    /// A version, rather than how it is now.
    version: Option<Id>,
    /// Whether paths, mail addresses and links with keys are left out. They are if nothing is said.
    redact: Option<bool>,
    /// Whether a report also has what was found in how things are put together. Only for `pdf`, `html`, `markdown` and `llms`.
    findings: Option<bool>,
    /// Whether everything has its id beside its name. Only for `by-hand`.
    ids: Option<bool>,
    /// How the pages of a PDF lie.
    orientation: Option<Orientation>,
    /// The size of the pages of a PDF, A4 if nothing is said.
    paper: Option<PaperSize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum Theme {
    #[default]
    Light,
    Dark,
}

/// Objects and connections that have any of these.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Facets {
    #[serde(default)]
    tags: Vec<Id>,
    #[serde(default)]
    technologies: Vec<Id>,
    #[serde(default)]
    teams: Vec<Id>,
    #[serde(default)]
    status: Vec<arch::Status>,
}

impl Facets {
    fn all(&self) -> impl Iterator<Item = Facet> + '_ {
        let of = |a: About, l: &'_ [Id]| l.iter().map(|i| Facet::new(a, i)).collect::<Vec<_>>();
        [of(About::Tag, &self.tags), of(About::Technology, &self.technologies), of(About::Team, &self.teams)].into_iter().flatten().chain(self.status.iter().map(|s| Facet::status(*s)))
    }
}

/// A flow by itself.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum FlowAs {
    /// The dynamic diagram of C4: what takes part, with numbered lines.
    Dynamic,
    /// A lane for each that takes part, from top to bottom.
    Sequence,
}

/// How to draw a diagram.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(rename = "NewPicture")]
struct Drawing {
    #[serde(default)]
    format: Format,
    theme: Option<Theme>,
    /// Whether there's a color behind it. There is if nothing is said.
    background: Option<bool>,
    /// In pixels, up to 16,000. It's either this or `scale`.
    width: Option<f64>,
    /// How much larger than on the screen it is, from 0.1 to 10. It's 2 if nothing is said.
    scale: Option<f64>,
    /// For a PDF: how the page lies.
    orientation: Option<Orientation>,
    /// For a PDF: the size of the page. Without it it's as large as the diagram.
    paper: Option<PaperSize>,
    /// A flow on this diagram, whose steps get their numbers. What it isn't about is dimmed.
    flow: Option<Id>,
    /// Only the way through the flow over this path.
    path: Option<Id>,
    /// Shows the flow as a diagram of its own, in place of on this one.
    flow_as: Option<FlowAs>,
    /// Whether there's a key for what's on it. A diagram that has one always takes it along.
    key: Option<bool>,
    /// All else is dimmed. If several kinds are said, it has to fit one of each.
    focus: Option<Facets>,
    /// It's left out, with all that's in it.
    hide: Option<Facets>,
    /// Whether the drawing is put into a PNG or SVG, so that Excalidraw can open it.
    editable: Option<bool>,
    /// A proposal, rather than how it is now.
    draft: Option<Id>,
    /// A version, rather than how it is now.
    version: Option<Id>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "kebab-case")]
enum Asked {
    Import { known: KnownWord, #[serde(default, skip_serializing_if = "RestWord::is_usual")] rest: RestWord, draft: Option<Id>, #[serde(default)] since: Option<u64> },
    Export(Exporting),
    Picture { diagram: Id, how: Drawing },
}

impl Asked {
    fn kind(&self) -> JobKind {
        match self {
            Asked::Import { .. } => JobKind::Import,
            Asked::Export(_) => JobKind::Export,
            Asked::Picture { .. } => JobKind::Picture,
        }
    }

    /// What somebody needs to have it done, and to get what came of it.
    fn right(&self) -> Right {
        match self {
            Asked::Import { draft: None, .. } => Right::Replace,
            Asked::Import { .. } => Right::Change,
            _ => Right::Export,
        }
    }
}

// ------------------------------------------------------------------------- importing

fn effect(e: &Effect) -> String {
    match e {
        Effect::TakenOff(o, d) => format!("{o} is taken off {d}"),
        Effect::LineGone(c, d) => format!("{c} is no longer drawn on {d}"),
        Effect::LineMoved(c, d) => format!("{c} goes elsewhere on {d}"),
        Effect::LandingGone(o, d) => format!("Going into {o} on {d} opens the first one again"),
        Effect::FlowGone(f, d) => format!("The flow {f} is deleted with the diagram {d}"),
        Effect::DiagramGone(d) => format!("The diagram {d} is deleted"),
    }
}

/// Looks at a file for a model: what it would do, and how it's done.
pub fn look(m: &Model, project: &str, text: &str, keep: bool, time: i64) -> (Found, Vec<Command>) {
    look_at(m, project, text.as_bytes(), keep, Gone::Keep, time)
}

/// The same for what somebody sent, which can be several files in a ZIP.
fn look_at(m: &Model, project: &str, sent: &[u8], keep: bool, gone: Gone, time: i64) -> (Found, Vec<Command>) {
    let known = if keep { Known::Keep } else { Known::Update };
    let wrong = |message: String| (Found { issues: vec![Said { file: String::new(), path: String::new(), line: None, message }], ..Default::default() }, vec![]);
    let files = if sent.starts_with(b"PK") {
        match foreign::unpacked(sent) {
            Ok(f) => f,
            Err(e) => return wrong(e),
        }
    } else {
        hand::alone("", &String::from_utf8_lossy(sent))
    };
    let main = if files.len() == 1 { files.keys().next().cloned() } else { foreign::main_of(&files) };
    let Some(main) = main else { return wrong("There's no file with a model in it.".into()) };
    let i: Import = read_import_from(m, project, &hand::Source { main: &main, shelf: &files }, known, gone, &mut crate::new_id, time);
    if gone != Gone::Keep && !i.by_hand && i.issues.is_empty() {
        return wrong("Only a model that's written by hand can say what's no longer there.".into());
    }
    let mut commands = if i.issues.is_empty() { i.finished(m, &mut crate::new_id, time) } else { vec![] };
    if !commands.is_empty() {
        commands = with_frames(m, commands, time);
    }
    let mut out = Found {
        issues: i.issues.iter().map(Said::from).collect(),
        notes: i.notes.iter().map(Said::from).collect(),
        skipped: i.skipped.iter().map(|(what, count)| Skipped { what: what.clone(), count: *count }).collect(),
        effects: i.effects.iter().map(effect).collect(),
        from_icepanel: i.from_icepanel,
        written_for: i.from.map(|f| f.name().into()),
        ..Default::default()
    };
    for r in &i.rows {
        match r.action {
            Action::New => out.counts.new += 1,
            Action::Update => out.counts.changed += 1,
            Action::Keep => out.counts.same += 1,
            Action::Gone => out.counts.gone += 1,
        }
    }
    if out.issues.is_empty() {
        match would(m, &commands, time).and_then(|set| Ok((tried(m, &commands, time)?, set))) {
            Ok((after, set)) => {
                (out.fine, out.nothing, out.changes) = (true, set.changes.is_empty(), history::told(m, &after, &set));
                // nobody sees the root of a domain, and it has the same name
                out.changes.retain(|c| !after.objects.get(&c.subject.id).is_some_and(|o| o.kind == ObjectKind::Root));
                // the same each time, whatever ids something new gets
                out.changes.sort_by_cached_key(|c| (history::kind_from(&c.subject.kind), c.subject.name.to_lowercase(), c.subject.id.clone(), c.field.clone()));
            }
            Err(e) => out.issues.push(Said { file: String::new(), path: String::new(), line: None, message: e.message }),
        }
    }
    (out, commands)
}

/// What an import does isn't known before it's looked at again, so any change since is reason enough not to do it.
fn changed_since(r: u64) -> Error {
    Error::Conflict(format!("The landscape was changed since revision {r}, so nothing was imported. Look again at what the import would do."))
}

/// The text of a file that somebody sent.
fn model_text(b: &[u8]) -> Result<&[u8]> {
    if b.len() > arch::MOST_BYTES {
        return Err(Error::Bad(format!("The file is larger than {} MB.", arch::MOST_BYTES >> 20)));
    }
    if b.starts_with(b"PK") {
        return Ok(b);
    }
    let t = std::str::from_utf8(b).map_err(|_| Error::Bad("The file isn't text.".into()))?;
    if t.trim().is_empty() { Err(Error::Bad("There's nothing in the file.".into())) } else { Ok(b) }
}

/// What a landscape, a proposal or a version is at the moment, with the revision it has and what it's called if it's not how things are now.
struct Source {
    model: Model,
    project: Id,
    revision: u64,
    label: String,
    seq: u64,
}

fn source(s: &Service, landscape: &str, draft: Option<&Id>, version: Option<&Id>) -> Result<Source> {
    let (found, seq) = s.hub.look(landscape, |x| {
        let p: &Project = x.project();
        let found = match (draft, version) {
            (Some(_), Some(_)) => return (Err(Error::Bad("It's either a draft or a version.".into())), x.seq),
            (Some(d), _) => p.drafts.iter().find(|x| x.id == *d).map(|d| (d.model.clone(), d.revision, format!("Proposal “{}”, revision {}", d.name, d.revision))),
            (_, Some(v)) => p.versions.iter().find(|x| x.id == *v).map(|v| ((*v.model).clone(), v.revision, format!("Version “{}”, revision {}", v.name, v.revision))),
            _ => Some((p.model.clone(), p.revision, String::new())),
        };
        (found.map(|f| (f, p.id.clone())).ok_or(Error::NotFound), x.seq)
    })?;
    let ((model, revision, label), project) = found?;
    Ok(Source { model, project, revision, label, seq })
}

// ----------------------------------------------------------------- exporting and drawing

type Bytes = (&'static str, String, Vec<u8>);

impl Exporting {
    fn scope(&self) -> Result<Scope> {
        let all = [self.domain.clone().map(Scope::Domain), self.object.clone().map(Scope::Object), self.diagram.clone().map(Scope::Diagram), self.flow.clone().map(Scope::Flow)];
        let mut all = all.into_iter().flatten();
        match (all.next(), all.next()) {
            (None, _) => Ok(Scope::Landscape),
            (Some(s), None) => Ok(s),
            _ => Err(Error::Bad("Say only one of domain, object, diagram and flow.".into())),
        }
    }

    /// Whether it makes sense, and is about something that's there.
    fn check(&self, s: &Service, landscape: &str) -> Result<()> {
        let scope = self.scope()?;
        if self.schema_version.is_some_and(|v| !(1..=FORMAT_VERSION).contains(&v)) {
            return Err(Error::Bad(format!("There are only versions 1 to {FORMAT_VERSION} of the schema.")));
        }
        if self.schema_version.is_some() && !matches!(self.format, Kinds::Json | Kinds::Yaml) {
            return Err(Error::Bad("Only json and yaml have a schema to choose.".into()));
        }
        if (self.orientation.is_some() || self.paper.is_some()) && self.format != Kinds::Pdf {
            return Err(Error::Bad("Only a PDF has pages.".into()));
        }
        if self.ids.is_some() && self.format != Kinds::ByHand {
            return Err(Error::Bad("Only what's written by hand can have ids or not.".into()));
        }
        if matches!(self.format, Kinds::ByHand | Kinds::Structurizr) && scope != Scope::Landscape {
            return Err(Error::Bad("This is always about all of a landscape.".into()));
        }
        if self.findings.is_some() && !matches!(self.format, Kinds::Pdf | Kinds::Html | Kinds::Markdown | Kinds::Llms) {
            return Err(Error::Bad("Only what's to read can have findings in it.".into()));
        }
        if self.format == Kinds::Excalipanel && (scope != Scope::Landscape || self.draft.is_some() || self.version.is_some() || self.redact.is_some()) {
            return Err(Error::Bad("An .excalipanel file always has all of a landscape.".into()));
        }
        let of = source(s, landscape, self.draft.as_ref(), self.version.as_ref())?;
        arch::select(&of.model, &scope).map(drop).ok_or(Error::NotFound)
    }

    fn made(&self, s: &Service, landscape: &str) -> Result<(Bytes, u64)> {
        let (scope, redact) = (self.scope()?, self.redact.unwrap_or(true));
        let of = source(s, landscape, self.draft.as_ref(), self.version.as_ref())?;
        let (m, g) = (&of.model, &Graph::new(&of.model));
        let label = if redact { redacted(&of.label) } else { of.label.clone() };
        let name = match &scope {
            Scope::Landscape => m.landscape.name.clone(),
            Scope::Domain(i) => m.name_of(Kind::Domain, i),
            Scope::Object(i) => m.name_of(Kind::Object, i),
            Scope::Diagram(i) => m.name_of(Kind::Diagram, i),
            Scope::Flow(i) => m.name_of(Kind::Flow, i),
        };
        let report = || {
            let mut r = report::report(m, g, &scope, redact).ok_or(Error::NotFound)?;
            r.source = if label.is_empty() { format!("Revision {}", of.revision) } else { label.clone() };
            if self.findings == Some(true) {
                r.add_findings(m, g, &scope);
            }
            Ok::<_, Error>(r)
        };
        let files = || -> Result<_> {
            let p = Project { model: m.clone(), ..Project::empty("", "Main") };
            Ok(crate::hub::with_images(&s.store, landscape, p)?.files)
        };
        let (mime, ending, bytes) = match self.format {
            Kinds::Json | Kinds::Yaml => {
                let e = Export { model: m, project: &of.project, revision: of.revision, label: label.clone(), scope: scope.clone(), redact, time: s.now() }.run().ok_or(Error::NotFound)?;
                if self.schema_version.is_some_and(|v| e.version > v) {
                    return Err(Error::Conflict(format!("There's something in this that only version {} of the schema has.", e.version)));
                }
                match self.format {
                    Kinds::Json => ("application/json", "json", serde_json::to_vec_pretty(&e)?),
                    _ => ("application/yaml", "yaml", yaml(&serde_json::to_value(&e)?).into_bytes()),
                }
            }
            Kinds::ByHand => {
                let how = hand::Ways { ids: self.ids == Some(true), without_places: false, redact };
                ("application/yaml", "yaml", hand::write(m, how).text.into_bytes())
            }
            Kinds::Structurizr => ("text/plain; charset=utf-8", "dsl", foreign::structurizr(m, g, redact).0.into_bytes()),
            Kinds::Excalipanel => {
                let mut p = api::as_file(s, landscape)?;
                // another project than the one that's here, so that neither is ever taken for the other
                p.id = crate::new_id();
                ("application/json", "excalipanel", p.to_file().into_bytes())
            }
            Kinds::Pdf => {
                let paper = self.paper.map_or(Paper::A4, PaperSize::paper);
                ("application/pdf", "pdf", report_pdf::pdf(&report()?, m, &files()?, paper, self.orientation == Some(Orientation::Landscape)))
            }
            Kinds::Html => ("text/html; charset=utf-8", "html", report()?.html(m, &files()?).into_bytes()),
            Kinds::Markdown => ("text/markdown; charset=utf-8", "md", report()?.markdown().into_bytes()),
            Kinds::Llms => ("text/plain; charset=utf-8", "txt", report()?.llms().into_bytes()),
            Kinds::ObjectsCsv => ("text/csv; charset=utf-8", "csv", objects_csv_at(m, g, &scope, redact, Some(&format!("{}/landscapes/{landscape}", s.config.address))).ok_or(Error::NotFound)?.into_bytes()),
            Kinds::ContractsCsv => ("text/csv; charset=utf-8", "csv", contracts_csv(m, &scope, redact).ok_or(Error::NotFound)?.into_bytes()),
            Kinds::ChannelsCsv => ("text/csv; charset=utf-8", "csv", channels_csv(m, &scope, redact).ok_or(Error::NotFound)?.into_bytes()),
            Kinds::ConnectionsCsv => ("text/csv; charset=utf-8", "csv", connections_csv(m, g, &scope, redact).ok_or(Error::NotFound)?.into_bytes()),
            Kinds::Dependencies => {
                let mut v = dependencies_json(m, g, &scope, redact).ok_or(Error::NotFound)?;
                v["source"] = json!({ "revision": of.revision, "label": label });
                ("application/json", "json", serde_json::to_vec_pretty(&v)?)
            }
        };
        Ok(((mime, format!("{name}.{ending}"), bytes), of.seq))
    }
}

/// All that a result can be.
const MIMES: [&str; 10] = [
    "application/json", "application/yaml", "application/pdf", "text/html; charset=utf-8", "text/markdown; charset=utf-8", "text/plain; charset=utf-8", "text/csv; charset=utf-8", "image/png", "image/svg+xml",
    "application/octet-stream",
];

/// JSON as YAML that's easy to read. Texts have quotes unless nobody could take them for anything else.
fn yaml(v: &Value) -> String {
    fn plain(s: &str) -> bool {
        let words = ["true", "false", "yes", "no", "on", "off", "null", "y", "n", "nan", "inf"];
        s.starts_with(|c: char| c.is_ascii_alphabetic()) && s.chars().all(|c| c.is_ascii_alphanumeric() || " _-./".contains(c)) && !s.ends_with(' ') && !words.contains(&s.to_lowercase().as_str())
    }
    fn one(v: &Value) -> Option<String> {
        Some(match v {
            Value::String(s) if plain(s) => s.clone(),
            Value::Array(l) if !l.is_empty() => return None,
            Value::Object(o) if !o.is_empty() => return None,
            // JSON is YAML too, in one line
            v => v.to_string(),
        })
    }
    fn walk(v: &Value, indent: usize, out: &mut String) {
        let pad = "  ".repeat(indent);
        match v {
            Value::Object(o) => {
                for (k, v) in o {
                    let k = if plain(k) { k.clone() } else { Value::from(k.as_str()).to_string() };
                    match one(v) {
                        Some(s) => *out += &format!("{pad}{k}: {s}\n"),
                        None => {
                            *out += &format!("{pad}{k}:\n");
                            walk(v, indent + 1, out);
                        }
                    }
                }
            }
            Value::Array(l) => {
                for v in l {
                    match one(v) {
                        Some(s) => *out += &format!("{pad}- {s}\n"),
                        None => {
                            // the first line of it goes behind the dash
                            let mut inner = String::new();
                            walk(v, indent + 1, &mut inner);
                            *out += &format!("{pad}- {}", &inner[(indent + 1) * 2..]);
                        }
                    }
                }
            }
            v => *out += &format!("{pad}{v}\n"),
        }
    }
    let mut out = String::new();
    walk(v, 0, &mut out);
    out
}

impl Drawing {
    fn check(&self, m: &Model, diagram: &str) -> Result<()> {
        let d = m.diagrams.get(diagram).ok_or(Error::NotFound)?;
        if self.width.is_some() && self.scale.is_some() {
            return Err(Error::Bad("It's either a width or a scale.".into()));
        }
        if self.width.is_some_and(|w| !(16.0..=picture::WIDEST).contains(&w)) || self.scale.is_some_and(|s| !(0.1..=10.0).contains(&s)) {
            return Err(Error::Bad("The width is from 16 to 16000 pixels, and the scale from 0.1 to 10.".into()));
        }
        let pdf = self.format == Format::Pdf;
        if !pdf && (self.orientation.is_some() || self.paper.is_some()) || pdf && (self.width.is_some() || self.scale.is_some() || self.editable.is_some()) {
            return Err(Error::Bad("Only a PDF has a paper and an orientation, and only the others have a width, a scale or the drawing in them.".into()));
        }
        if self.orientation.is_some() && self.paper.is_none() {
            return Err(Error::Bad("Only a paper has an orientation, so say which paper.".into()));
        }
        let flow = match &self.flow {
            Some(f) => Some(m.flows.get(f).filter(|f| f.diagram == d.id).ok_or_else(|| Error::Bad("This flow isn't on this diagram.".into()))?),
            None => None,
        };
        if self.flow_as.is_some() && (flow.is_none() || self.path.is_some() || self.key.is_some() || self.focus.is_some() || self.hide.is_some()) {
            return Err(Error::Bad("A flow by itself needs a flow, and has no path, key or filters.".into()));
        }
        if let Some(p) = &self.path
            && !flow.is_some_and(|f| arch::flows::path(&f.steps, p).is_some())
        {
            return Err(Error::Bad("This path isn't in the flow.".into()));
        }
        // one that isn't there would hide nothing, and nobody would notice
        if let Some(f) = self.focus.iter().chain(&self.hide).flat_map(Facets::all).find(|f| !f.is_there(m)) {
            return Err(Error::Bad(format!("There's nothing with the id {} to filter by.", f.value)));
        }
        Ok(())
    }

    fn made(&self, s: &Service, landscape: &str, diagram: &str) -> Result<(Bytes, u64)> {
        let of = source(s, landscape, self.draft.as_ref(), self.version.as_ref())?;
        self.check(&of.model, diagram)?;
        let d = &of.model.diagrams[diagram];
        let some = |f: &Option<Facets>| f.iter().flat_map(Facets::all).collect();
        let overlay = Overlay { focus: some(&self.focus), hide: some(&self.hide), ..Default::default() };
        let own = match (self.flow.as_ref().and_then(|f| of.model.flows.get(f)), self.flow_as) {
            (Some(f), Some(how)) => pictures::told(s, landscape, &of.model, d, f, if how == FlowAs::Dynamic { Told::Dynamic } else { Told::Sequence })?,
            _ => None,
        };
        let shown = picture::Shown { overlay, flow: self.flow.clone(), path: self.path.clone(), key: self.key == Some(true), ..Default::default() };
        let mut drawn = own.map_or_else(|| pictures::scene(s, landscape, &of.model, d, &shown), Ok)?;
        if !of.label.is_empty() && !drawn.elements.is_empty() {
            picture::caption(&mut drawn, &redacted(&of.label));
        }
        let how = How {
            dark: self.theme == Some(Theme::Dark), background: self.background.unwrap_or(true), width: self.width, scale: self.scale.unwrap_or(2.0), editable: self.editable.unwrap_or(false),
            paper: self.paper.map_or(Paper::AsDrawn, PaperSize::paper), landscape: self.orientation == Some(Orientation::Landscape),
        };
        let bytes = pictures::draw(&drawn, &d.name, self.format, &how).map_err(Error::Conflict)?;
        Ok(((self.format.mime(), format!("{}.{}", d.name, self.format.ending()), bytes), of.seq))
    }
}

// ----------------------------------------------------------------------------- jobs

/// One that's to be done now.
struct Due {
    id: Id,
    landscape: Id,
    user: Id,
    asked: Asked,
    input: Option<Vec<u8>>,
}

/// What came of one.
struct Outcome {
    made: Bytes,
    revision: u64,
    counts: Option<Counts>,
}

enum Failure {
    Error(Error),
    /// The file is wrong.
    Issues(Vec<Said>),
}

impl From<Error> for Failure {
    fn from(e: Error) -> Failure {
        Failure::Error(e)
    }
}

impl Failure {
    fn problem(self) -> Problem {
        match self {
            Failure::Error(e) => {
                if let Error::Broken(e) = &e {
                    eprintln!("a job: {e}");
                }
                let (_, error, message) = e.told();
                // whoever asked could see it then, so that isn't it
                let message = if e == Error::NotFound { "It isn't there any more, or the key can't get at it any more.".into() } else { message };
                Problem { error: error.into(), message, issues: vec![], more: 0 }
            }
            Failure::Issues(mut l) => {
                let all = l.len();
                l.truncate(MOST_ISSUES);
                let message = if all == 1 { "Something in the file is wrong, so nothing was imported.".into() } else { format!("{all} things in the file are wrong, so nothing was imported.") };
                Problem { error: "wrong".into(), message, more: all - l.len(), issues: l }
            }
        }
    }
}

const COLUMNS: &str = "id, kind, landscape, state, progress, created, begun, ended, revision, counts, problem, name, mime, size, result IS NOT NULL, user, asked";

/// A job, who asked for it, and what for.
fn row(r: &Row) -> rusqlite::Result<(Job, Id, String)> {
    let json = |s: Option<String>| s.map(|s| serde_json::from_str::<Value>(&s).unwrap_or_default());
    let ended: Option<i64> = r.get(7)?;
    let result = match (r.get::<_, bool>(14)?, ended) {
        (true, Some(e)) => Some(Made { name: r.get(11)?, mime: r.get(12)?, size: r.get::<_, i64>(13)? as u64, until: e + DAY }),
        _ => None,
    };
    let job = Job {
        id: r.get(0)?, kind: read(r.get(1)?)?, landscape: r.get(2)?, state: read(r.get(3)?)?, progress: r.get(4)?, created: r.get(5)?, begun: r.get(6)?, ended,
        revision: r.get::<_, Option<i64>>(8)?.map(|n| n as u64), counts: json(r.get(9)?).and_then(|v| serde_json::from_value(v).ok()), problem: json(r.get(10)?).and_then(|v| serde_json::from_value(v).ok()), result,
    };
    Ok((job, r.get(15)?, r.get(16)?))
}

fn find(db: &Connection, landscape: &str, id: &str) -> Result<(Job, Id, Asked)> {
    let q = format!("SELECT {COLUMNS} FROM jobs WHERE id = ? AND landscape = ?");
    let (j, user, asked) = db.query_row(&q, params![id, landscape], row).optional()?.ok_or(Error::NotFound)?;
    Ok((j, user, serde_json::from_str(&asked)?))
}

/// What happens to jobs that the server was in the middle of when it was stopped. They're begun again, but one that was begun twice may
/// be why it stopped. An import that was made already only has to be told.
pub fn after_restart(s: &store::Store, now: i64) -> Result<()> {
    let why = |message: &str| serde_json::to_string(&Problem { error: "broken".into(), message: message.into(), issues: vec![], more: 0 });
    let made = "EXISTS (SELECT 1 FROM changes c WHERE c.landscape = jobs.landscape AND c.request = jobs.id)";
    s.all(|t| {
        t.execute(&format!("UPDATE jobs SET state = 'waiting', progress = 0 WHERE state = 'running' AND (tries < 2 OR {made})"), [])?;
        let q = "UPDATE jobs SET state = 'failed', ended = ?1, input = NULL, result = NULL, problem = ?2 WHERE state = 'running'";
        t.execute(q, params![now, why("The server was stopped twice while it did this, so it was given up. Nothing was changed.")?])?;
        let q = format!("UPDATE jobs SET state = 'failed', ended = ?1, input = NULL, result = NULL, problem = ?2 WHERE state = 'waiting' AND created < ?3 AND NOT {made}");
        t.execute(&q, params![now, why("The server was away for too long. Nothing was changed, so ask for it again.")?, now - DAY])?;
        Ok(())
    })
}

/// Has jobs done that wait, if somebody isn't doing them already. It comes back at once.
pub fn go_on(s: &Arc<Service>) {
    let Ok(h) = tokio::runtime::Handle::try_current() else { return };
    let s = s.clone();
    h.spawn(async move {
        let Ok(_turn) = s.asked.jobs.clone().acquire_owned().await else { return };
        loop {
            let t = s.clone();
            let due = match tokio::task::spawn_blocking(move || t.next_job()).await {
                Ok(Ok(Some(d))) => d,
                Ok(Ok(None)) => return,
                Ok(Err(e)) => return eprintln!("the next job: {e}"),
                Err(e) => return eprintln!("the next job: {e}"),
            };
            let (t, id) = (s.clone(), due.id.clone());
            let done = tokio::task::spawn_blocking(move || {
                let r = t.do_job(&due);
                t.end_job(&due.id, r)
            }).await;
            let ended = match done {
                Ok(r) => r,
                // it's no reason for the others not to be done
                Err(e) => {
                    let t = s.clone();
                    tokio::task::spawn_blocking(move || t.end_job(&id, Err(Error::Broken(format!("a job stopped: {e}")).into()))).await.unwrap_or(Ok(()))
                }
            };
            if let Err(e) = ended {
                return eprintln!("the end of a job: {e}");
            }
        }
    });
}

impl Service {
    /// Notes what's to be done. The same id again is the same job.
    fn add_job(&self, c: &Call, landscape: &str, asked: &Asked, input: Option<&[u8]>) -> Result<Job> {
        let (id, now) = (c.new_id(), self.now());
        self.store.all(|t| {
            let by = caller(t, landscape, &c.key.id)?;
            by.check(asked.right())?;
            if t.query_row("SELECT 1 FROM jobs WHERE id = ?", [&id], |_| Ok(())).optional()?.is_none() {
                let n: i64 = t.query_row("SELECT count(*) FROM jobs WHERE organization = ? AND state IN ('waiting', 'running')", [&by.organization], |r| r.get(0))?;
                if n >= MOST_JOBS {
                    return Err(Error::TooMany);
                }
                let q = "INSERT INTO jobs (id, organization, landscape, user, kind, asked, input, state, created) VALUES (?, ?, ?, ?, ?, ?, ?, 'waiting', ?)";
                t.execute(q, params![id, by.organization, landscape, c.key.id, word(asked.kind()), serde_json::to_string(asked)?, input, now])?;
            }
            Ok(find(t, landscape, &id)?.0)
        })
    }

    /// Takes the job that waits the longest. An organization has one done at a time, so that others get their turn, and no two imports into
    /// the same landscape add the same.
    fn next_job(&self) -> Result<Option<Due>> {
        self.store.all(|t| {
            let q = "SELECT id, landscape, user, asked, input FROM jobs j WHERE state = 'waiting' AND NOT EXISTS (SELECT 1 FROM jobs r WHERE r.organization = j.organization AND r.state = 'running')
                ORDER BY created, rowid LIMIT 1";
            let found = t.query_row(q, [], |r| Ok((r.get::<_, String>(0)?, r.get(1)?, r.get(2)?, r.get::<_, String>(3)?, r.get(4)?))).optional()?;
            let Some((id, landscape, user, asked, input)) = found else { return Ok(None) };
            t.execute("UPDATE jobs SET state = 'running', begun = ?, tries = tries + 1, progress = 5 WHERE id = ?", params![self.now(), id])?;
            Ok(Some(Due { asked: serde_json::from_str(&asked)?, id, landscape, user, input }))
        })
    }

    fn job_is_at(&self, id: &str, progress: u8) -> Result<()> {
        self.store.db().execute("UPDATE jobs SET progress = ? WHERE id = ?", params![progress, id])?;
        Ok(())
    }

    fn do_job(&self, j: &Due) -> std::result::Result<Outcome, Failure> {
        // whoever asked may have lost the right since
        let made = matches!(j.asked, Asked::Import { .. }) && self.store.done(&j.landscape, &j.id)?.is_some();
        if !made {
            caller(&self.store.db(), &j.landscape, &j.user)?.check(j.asked.right())?;
        }
        self.job_is_at(&j.id, 20)?;
        let (made, revision) = match &j.asked {
            Asked::Import { known, rest, draft, since } => return self.import(j, *known == KnownWord::Keep, rest.gone(), draft.as_ref(), *since),
            Asked::Export(e) => e.made(self, &j.landscape)?,
            Asked::Picture { diagram, how } => how.made(self, &j.landscape, diagram)?,
        };
        Ok(Outcome { made, revision, counts: None })
    }

    fn import(&self, j: &Due, keep: bool, gone: Gone, draft: Option<&Id>, since: Option<u64>) -> std::result::Result<Outcome, Failure> {
        let file = |f: &[u8]| ("application/json", "import.json".to_string(), f.to_vec());
        // the server went down after it was made, and before that was noted
        if let Some(d) = self.store.done(&j.landscape, &j.id)? {
            let q = "SELECT result, counts FROM jobs WHERE id = ?";
            let (made, counts): (Option<Vec<u8>>, Option<String>) = self.store.db().query_row(q, [&j.id], |r| Ok((r.get(0)?, r.get(1)?))).map_err(Error::from)?;
            return Ok(Outcome { made: file(&made.unwrap_or_else(|| b"{}".into())), revision: d.seq, counts: counts.and_then(|c| serde_json::from_str(&c).ok()) });
        }
        let sent = j.input.as_deref().unwrap_or_default();
        // others can change something meanwhile. Then it's looked at again what's to be done
        let mut tries = 0;
        loop {
            let of = source(self, &j.landscape, draft, None)?;
            if let Some(r) = since.filter(|r| *r != of.seq) {
                return Err(changed_since(r).into());
            }
            let (found, commands) = look_at(&of.model, &of.project, sent, keep, gone, self.now());
            if !found.fine {
                return Err(Failure::Issues(found.issues));
            }
            let made = serde_json::to_vec(&found).map_err(Error::from)?;
            // kept before it's done, to have it whatever comes
            let q = "UPDATE jobs SET progress = 60, result = ?, counts = ? WHERE id = ?";
            self.store.db().execute(q, params![made, serde_json::to_string(&found.counts).map_err(Error::from)?, j.id]).map_err(Error::from)?;
            if found.nothing {
                return Ok(Outcome { made: file(&made), revision: of.seq, counts: Some(found.counts) });
            }
            // the right was looked at before the file was read, which can take a while
            caller(&self.store.db(), &j.landscape, &j.user)?.check(j.asked.right())?;
            let deed = Deed::Change { draft: draft.cloned(), label: "Import a model".into(), commands };
            let request = Request { id: j.id.clone(), base: of.seq, deed };
            // where somebody works all the time there may be no moment without a change, so in the end it's put together with these
            let done = if tries < 5 || since.is_some() { self.hub.ask_as_it_is(&j.landscape, &j.user, &request) } else { self.hub.ask(&j.landscape, &j.user, &request) };
            match done {
                Ok(d) => return Ok(Outcome { made: file(&made), revision: d.seq, counts: Some(found.counts) }),
                Err(Error::Both(_) | Error::Behind) if tries < 10 => tries += 1,
                Err(e) => return Err(e.into()),
            }
        }
    }

    fn end_job(&self, id: &str, r: std::result::Result<Outcome, Failure>) -> Result<()> {
        let now = self.now();
        let r = r.and_then(|o| {
            let size = o.made.2.len();
            // what an import did is done, so nothing about its result is a reason to say that it failed
            if o.counts.is_some() {
                return Ok(o);
            }
            if size > MOST_BYTES {
                return Err(Error::Conflict(format!("It's larger than {} MB. Ask for a part of it.", MOST_BYTES >> 20)).into());
            }
            let q = "SELECT COALESCE(sum(size), 0) FROM jobs WHERE result IS NOT NULL AND id <> ?1 AND organization = (SELECT organization FROM jobs WHERE id = ?1)";
            let kept: i64 = self.store.db().query_row(q, [id], |r| r.get(0)).map_err(Error::from)?;
            if kept + size as i64 > MOST_KEPT {
                return Err(Error::Conflict("Too many results are kept already. Delete some of the jobs, or wait until tomorrow.".into()).into());
            }
            Ok(o)
        });
        match r {
            Ok(o) => {
                let q = "UPDATE jobs SET state = 'done', progress = 100, ended = ?, input = NULL, revision = ?, counts = ?, mime = ?, name = ?, size = ?, result = ? WHERE id = ?";
                let counts = o.counts.map(|c| serde_json::to_string(&c)).transpose()?;
                self.store.db().execute(q, params![now, o.revision as i64, counts, o.made.0, o.made.1, o.made.2.len() as i64, o.made.2, id])?;
            }
            Err(f) => {
                let q = "UPDATE jobs SET state = 'failed', ended = ?, input = NULL, result = NULL, counts = NULL, problem = ? WHERE id = ?";
                self.store.db().execute(q, params![now, serde_json::to_string(&f.problem())?, id])?;
            }
        }
        Ok(())
    }

    /// Deletes results after a day, and after a while that there was a job at all.
    pub fn forget_jobs(&self) -> Result<usize> {
        let (db, now) = (self.store.db(), self.now());
        db.execute("DELETE FROM jobs WHERE ended < ?", [now - TOLD])?;
        Ok(db.execute("UPDATE jobs SET result = NULL WHERE result IS NOT NULL AND ended < ?", [now - DAY])?)
    }

    /// A job that whoever asks may know of: one of their own, or any if they're an admin.
    fn job(&self, landscape: &str, id: &str, user: &str) -> Result<(Job, Asked)> {
        let db = self.store.db();
        let c = caller(&db, landscape, user)?;
        c.check(Right::Browse)?;
        let (mut j, by, asked) = find(&db, landscape, id)?;
        if by != user && c.role != Role::Admin {
            return Err(Error::NotFound);
        }
        self.outdated(&mut j);
        Ok((j, asked))
    }

    /// A result that's to be deleted isn't there any more, whether or not it has been.
    fn outdated(&self, j: &mut Job) {
        j.result.take_if(|r| r.until <= self.now());
    }
}

/// Which jobs.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct Which {
    kind: Option<JobKind>,
    state: Option<State>,
}

fn begin(c: &Call, landscape: &str, asked: Asked, input: Option<&[u8]>) -> Result<Answer> {
    let j = c.s.add_job(c, landscape, &asked, input)?;
    go_on(&c.s);
    Answer::begun(j)
}

pub fn operations() -> Vec<Operation> {
    vec![
        op(Method::POST, "/landscapes/{landscape}/imports/check", "imports.check", "Says what importing a file would change, and what's wrong with it. Nothing is changed").needs(Level::Read).counts_as(Meter::Import)
            .query::<Importing>().takes_file::<ModelText>("text/plain").gives::<Found>().at()
            .most(9).does(|c| {
                let (l, q): (_, Importing) = (c.id("landscape")?, c.query()?);
                c.may(&l, Right::Browse)?;
                let of = source(&c.s, &l, c.at()?.draft.as_ref(), None)?;
                let (found, _) = look_at(&of.model, &of.project, model_text(&c.body)?, q.known == Some(KnownWord::Keep), q.rest.unwrap_or_default().gone(), c.s.now());
                Ok(Answer::json(found)?.of_revision(of.seq))
            }),
        op(Method::POST, "/landscapes/{landscape}/imports", "imports.begin", "Begins to import a file into a landscape, or into a proposal. With Expected-Revision only if nothing was changed since").like(&["landscapes/import/create"]).counts_as(Meter::Import)
            .query::<Importing>().takes_file::<ModelText>("text/plain").gives::<Job>().at()
            .most(9).does(|c| {
                let (l, q, draft): (_, Importing, _) = (c.id("landscape")?, c.query()?, c.at()?.draft);
                let asked = Asked::Import { known: q.known.unwrap_or_default(), rest: q.rest.unwrap_or_default(), draft: draft.clone(), since: c.expected()? };
                c.may(&l, asked.right())?;
                let (text, of) = (model_text(&c.body)?, source(&c.s, &l, draft.as_ref(), None)?);
                match c.expected()? {
                    Some(r) if r > of.seq => return Err(Error::Bad(format!("There's no revision {r} yet."))),
                    // unless it's this import that changed it, and only the answer got lost
                    Some(r) if r != of.seq && c.idempotency()?.is_none() => return Err(changed_since(r)),
                    _ => {}
                }
                begin(c, &l, asked, Some(text))
            }),
        op(Method::POST, "/landscapes/{landscape}/exports", "exports.begin", "Begins to export a landscape, or a part of it, as a file").like(&["landscapes/export/create"]).needs(Level::Read).counts_as(Meter::Export)
            .body::<Exporting>().gives::<Job>()
            .does(|c| {
                let (l, e): (_, Exporting) = (c.id("landscape")?, c.body()?);
                c.may(&l, Right::Export)?;
                e.check(&c.s, &l)?;
                begin(c, &l, Asked::Export(e), None)
            }),
        op(Method::POST, "/landscapes/{landscape}/diagrams/{diagram}/pictures", "pictures.begin", "Begins to draw a diagram as PNG, SVG or PDF").like(&["diagrams/export/create"]).needs(Level::Read).counts_as(Meter::Export)
            .body::<Drawing>().gives::<Job>()
            .does(|c| {
                let (l, diagram, how): (_, _, Drawing) = (c.id("landscape")?, c.id("diagram")?, c.body()?);
                c.may(&l, Right::Export)?;
                how.check(&source(&c.s, &l, how.draft.as_ref(), how.version.as_ref())?.model, &diagram)?;
                begin(c, &l, Asked::Picture { diagram, how }, None)
            }),
        op(Method::GET, "/landscapes/{landscape}/jobs", "jobs.list", "Lists the jobs of this key, the last one first. A key for admins gets all").query::<Which>().lists::<Job>()
            .does(|c| {
                let (l, w): (_, Which) = (c.id("landscape")?, c.query()?);
                let by = c.may(&l, Right::Browse)?;
                let all = {
                    let db = c.s.store.db();
                    let mut q = db.prepare_cached(&format!("SELECT {COLUMNS} FROM jobs WHERE landscape = ?"))?;
                    q.query_map([&l], row)?.collect::<rusqlite::Result<Vec<_>>>()?
                };
                let mine = all.into_iter().filter(|(j, user, _)| (*user == c.key.id || by.role == Role::Admin) && w.kind.is_none_or(|k| k == j.kind) && w.state.is_none_or(|s| s == j.state));
                c.page_back(mine.map(|(mut j, ..)| {
                    c.s.outdated(&mut j);
                    (by_time(j.created, &j.id), j)
                }))
            }),
        op(Method::GET, "/landscapes/{landscape}/jobs/{job}", "jobs.get", "Says how far a job is, and why it failed").like(&["landscapes/import/get", "landscapes/export/get", "diagrams/export/get"]).gives::<Job>()
            .does(|c| Answer::json(c.s.job(&c.id("landscape")?, &c.id("job")?, &c.key.id)?.0)),
        op(Method::GET, "/landscapes/{landscape}/jobs/{job}/result", "jobs.result", "Gives what a job made: a file, or for an import what it changed").like(&["landscapes/export/get", "diagrams/export/get"]).gives_file(&MIMES)
            .does(|c| {
                let (l, id) = (c.id("landscape")?, c.id("job")?);
                let (j, asked) = c.s.job(&l, &id, &c.key.id)?;
                // it could be that they could have it made, and can't have it any more
                c.may(&l, asked.right())?;
                let made = match (j.state, j.result) {
                    (State::Done, Some(m)) => m,
                    (State::Done, None) => return Err(Error::Conflict("The result was deleted after a day. Ask for it again.".into())),
                    (State::Failed, _) => return Err(Error::Conflict(format!("There's no result, as it failed: {}", j.problem.map(|p| p.message).unwrap_or_default()))),
                    _ => return Err(Error::Conflict("It isn't done yet.".into())),
                };
                let bytes: Option<Vec<u8>> = c.s.store.db().query_row("SELECT result FROM jobs WHERE id = ?", [&id], |r| r.get(0))?;
                let mime = MIMES.into_iter().find(|m| *m == made.mime).unwrap_or("application/octet-stream");
                let a = Answer::file(mime, &made.name, bytes.ok_or(Error::NotFound)?);
                Ok(match j.revision {
                    Some(r) => a.of_revision(r),
                    None => a,
                })
            }),
        op(Method::DELETE, "/landscapes/{landscape}/jobs/{job}", "jobs.delete", "Deletes a job that isn't running, with its result. What was imported stays")
            .does(|c| {
                let (l, id) = (c.id("landscape")?, c.id("job")?);
                c.s.job(&l, &checked(&id)?, &c.key.id)?;
                match c.s.store.db().execute("DELETE FROM jobs WHERE id = ? AND state <> 'running'", [&id])? {
                    0 => Err(Error::Conflict("It's being done just now.".into())),
                    _ => Ok(Answer::Nothing),
                }
            }),
    ]
}
