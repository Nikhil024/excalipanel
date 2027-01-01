//! Landscapes that several people work on. A server keeps each one, and is the only one that changes it. Whoever has it open
//! has a copy, asks for changes, and is told of all changes in the order they were made.
//!
//! What's here is the same on both ends and has no network: what can be asked for ([`Deed`]), what came of it ([`Delta`]),
//! what to do if others changed something meanwhile ([`joined`]), and taking back one's own work and nothing else ([`taking_back`]).

use super::merge::{self, Choices, Clash, Conflict, Side, Spot};
use super::{Change, ChangeSet, Code, Command, Draft, DraftStatus, Error, Id, JournalEntry, Kind, Model, Project, Record, Schedule, Session, Showing, Transaction, Version, run, tried};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// What somebody asks the server to do. All of it is done, or nothing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "kebab-case", rename_all_fields = "camelCase")]
pub enum Deed {
    /// Changes how things are now, or a proposal.
    Change {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        draft: Option<Id>,
        label: String,
        commands: Vec<Command>,
    },
    KeepVersion { #[serde(default, skip_serializing_if = "Option::is_none")] id: Option<Id>, name: String, #[serde(default)] notes: String },
    DescribeVersion { version: Id, name: String, #[serde(default)] notes: String },
    DeleteVersion { version: Id },
    /// `id` is for the version of how it was before.
    Revert { #[serde(default, skip_serializing_if = "Option::is_none")] id: Option<Id>, version: Id, reason: String },
    NewDraft { #[serde(default, skip_serializing_if = "Option::is_none")] id: Option<Id>, name: String, #[serde(default)] description: String },
    /// The same, but nobody else sees it until it's shown. Only a server knows who that is.
    NewPrivateDraft { #[serde(default, skip_serializing_if = "Option::is_none")] id: Option<Id>, name: String, #[serde(default)] description: String },
    /// Has everybody see it.
    ShowDraft { draft: Id },
    DescribeDraft { draft: Id, name: String, #[serde(default)] description: String },
    ArchiveDraft { draft: Id, archived: bool },
    DeleteDraft { draft: Id },
    /// `reviewed` are the revisions of the model and the draft that were looked at.
    /// `id` is for the version that's kept of it.
    Merge { #[serde(default, skip_serializing_if = "Option::is_none")] id: Option<Id>, draft: Id, #[serde(default)] choices: Vec<Choice>, reviewed: (u64, u64) },
    Plan { schedule: Schedule },
}

/// What was decided about a conflict. The same as an entry of [`Choices`], for JSON.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Choice {
    pub kind: Kind,
    pub id: Id,
    #[serde(default)]
    pub field: String,
    /// Whether it's as the draft has it.
    pub draft: bool,
}

pub fn to_list(c: &Choices) -> Vec<Choice> {
    c.iter().map(|(s, side)| Choice { kind: s.kind, id: s.id.clone(), field: s.field.clone(), draft: *side == Side::Draft }).collect()
}

fn to_choices(l: &[Choice]) -> Choices {
    l.iter().map(|c| (Spot { kind: c.kind, id: c.id.clone(), field: c.field.clone() }, if c.draft { Side::Draft } else { Side::Latest })).collect()
}

/// What's sent to the server for a deed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Request {
    /// Made by whoever asks, and new for each deed. Asking twice with the same one does it once.
    pub id: Id,
    /// The number of the last change that whoever asks had seen.
    pub base: u64,
    pub deed: Deed,
}

impl Deed {
    /// The proposal that it's about, if it's about one that's there already.
    pub fn draft(&self) -> Option<&Id> {
        match self {
            Deed::Change { draft, .. } => draft.as_ref(),
            Deed::ShowDraft { draft } | Deed::DescribeDraft { draft, .. } | Deed::ArchiveDraft { draft, .. } | Deed::DeleteDraft { draft } | Deed::Merge { draft, .. } => Some(draft),
            _ => None,
        }
    }
}

/// The deeds that an outcome needs more of than what a `Session` does by itself.
pub fn carry_out(s: &mut Session, deed: &Deed, author: &str, time: i64) -> Result<(), Error> {
    s.show(Showing::Current)?;
    s.author = author.into();
    // whoever asks may have said what something new is called, so that they know it at once
    let given = match deed {
        Deed::KeepVersion { id, .. } | Deed::Revert { id, .. } | Deed::NewDraft { id, .. } | Deed::NewPrivateDraft { id, .. } | Deed::Merge { id, .. } => id.clone(),
        _ => None,
    };
    if let Some(i) = &given {
        let p = s.project();
        let fine = !i.is_empty() && i.len() <= 64 && i.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        if !fine || p.versions.iter().any(|v| v.id == *i) || p.drafts.iter().any(|d| d.id == *i) {
            return Err(Error { code: Code::DuplicateId, message: "This id can't be used.".into(), id: i.clone(), field: "id".into() });
        }
    }
    s.given = given;
    let done = carry_out_now(s, deed, author, time);
    s.given = None;
    done
}

fn carry_out_now(s: &mut Session, deed: &Deed, author: &str, time: i64) -> Result<(), Error> {
    let named = |n: &str| if n.trim().is_empty() { Err(Error { code: Code::EmptyName, message: "It needs a name.".into(), id: Id::new(), field: "name".into() }) } else { Ok(()) };
    match deed {
        Deed::Change { draft, label, commands } => {
            if let Some(d) = draft {
                s.show(Showing::Draft(d.clone()))?;
            }
            let t = Transaction { revision: s.revision(), author: author.into(), time, label: label.clone(), commands: commands.clone() };
            let done = s.carry_out(&t, None).map(drop);
            s.show(Showing::Current)?;
            done
        }
        Deed::KeepVersion { name, notes, .. } => named(name).map(|()| drop(s.keep_version(name, notes))),
        Deed::DescribeVersion { version, name, notes } => named(name).and_then(|()| s.describe_version(version, name, notes)),
        Deed::DeleteVersion { version } => s.delete_version(version),
        Deed::Revert { version, reason, .. } => s.revert(version, reason).map(drop),
        Deed::NewDraft { name, description, .. } => named(name).map(|()| drop(s.new_draft(name, description))),
        Deed::NewPrivateDraft { name, description, .. } => named(name).map(|()| drop(s.new_private_draft(name, description))),
        Deed::ShowDraft { draft } => s.show_draft(draft, time),
        Deed::DescribeDraft { draft, name, description } => named(name).and_then(|()| s.describe_draft(draft, name, description)),
        Deed::ArchiveDraft { draft, archived } => s.archive_draft(draft, *archived),
        Deed::DeleteDraft { draft } => s.delete_draft(draft),
        Deed::Merge { draft, choices, reviewed, .. } => {
            let private = super::review::is_private(s.project(), draft);
            s.merge_draft(draft, &to_choices(choices), *reviewed)?;
            if private {
                s.shown_at(draft, time);
            }
            Ok(())
        }
        Deed::Plan { schedule } => {
            s.set_schedule(schedule.clone());
            Ok(())
        }
    }
}

// ------------------------------------------------------------------ what came of it

/// All that differs between two states of a project. Whoever has the one gets to the other with it.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Delta {
    /// Goes up by one with each. Not the revision of the model, which stays if only a version is kept.
    pub seq: u64,
    /// The `Request` it came of. Empty if the server did it by itself.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub request: Id,
    /// Who did it, as they're called.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub author: String,
    pub time: i64,
    /// The revision of the model after it.
    pub revision: u64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub changes: Vec<Change>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub versions: Vec<VersionNews>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drafts: Vec<DraftNews>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub journal: Vec<JournalEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule: Option<Schedule>,
    /// Of the proposals that are gone those that only one person saw, and who that was. Nobody else is told of them.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub hidden: BTreeMap<Id, Id>,
}

/// A model that's most often one that both ends have already.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Whole {
    /// How things were right before this.
    Before,
    /// How they are after it.
    After,
    This(Box<Model>),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VersionNews {
    /// All but its model, which is empty in here.
    New(Box<Version>, Whole),
    Described { id: Id, name: String, notes: String },
    Gone(Id),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DraftNews {
    /// All but its two models, which are the same at first.
    New(Box<Draft>, Whole),
    /// What's told about it, without models, and what changed in it.
    Changed(Box<Draft>, Vec<Change>),
    Gone(Id),
}

fn whole(m: &Model, before: &Model, after: &Model) -> Whole {
    match m {
        m if *m == *after => Whole::After,
        m if *m == *before => Whole::Before,
        m => Whole::This(Box::new(m.clone())),
    }
}

fn bare(d: &Draft) -> Box<Draft> {
    Box::new(Draft { base: Arc::default(), model: Model::default(), ..d.clone() })
}

impl Delta {
    /// What leads from one state to the other. The images aren't in here: they're sent by themselves, before what shows them.
    pub fn between(a: &Project, b: &Project) -> Delta {
        let mut versions = vec![];
        for v in &b.versions {
            match a.versions.iter().find(|x| x.id == v.id) {
                None => versions.push(VersionNews::New(Box::new(Version { model: Arc::default(), ..v.clone() }), whole(&v.model, &a.model, &b.model))),
                Some(x) if (&x.name, &x.notes) != (&v.name, &v.notes) => versions.push(VersionNews::Described { id: v.id.clone(), name: v.name.clone(), notes: v.notes.clone() }),
                _ => {}
            }
        }
        versions.extend(a.versions.iter().filter(|v| !b.versions.iter().any(|x| x.id == v.id)).map(|v| VersionNews::Gone(v.id.clone())));
        let mut drafts = vec![];
        for d in &b.drafts {
            match a.drafts.iter().find(|x| x.id == d.id) {
                None => drafts.push(DraftNews::New(bare(d), whole(&d.base, &a.model, &b.model))),
                Some(x) => {
                    let changes = x.model.changed_in(&d.model);
                    if !changes.is_empty() || bare(x) != bare(d) {
                        drafts.push(DraftNews::Changed(bare(d), changes));
                    }
                }
            }
        }
        drafts.extend(a.drafts.iter().filter(|d| !b.drafts.iter().any(|x| x.id == d.id)).map(|d| DraftNews::Gone(d.id.clone())));
        Delta {
            revision: b.revision,
            changes: a.model.changed_in(&b.model),
            versions,
            drafts,
            // entries are only ever added
            journal: b.journal.get(a.journal.len()..).unwrap_or_default().to_vec(),
            schedule: b.schedule.clone().filter(|s| a.schedule.as_ref() != Some(s)),
            hidden: a.drafts.iter().filter(|d| !b.drafts.iter().any(|x| x.id == d.id)).filter_map(|d| Some((d.id.clone(), super::review::private_to(d)?.into()))).collect(),
            ..Default::default()
        }
    }

    pub fn is_empty(&self) -> bool {
        self.changes.is_empty() && self.versions.is_empty() && self.drafts.is_empty() && self.journal.is_empty() && self.schedule.is_none()
    }

    /// The oldest version of a project's file that an app has to know to read this. See [`Project::schema`].
    pub fn schema(&self) -> u64 {
        let new = |l: &[Change]| l.iter().any(|c| matches!(c.kind, Kind::Contract | Kind::Channel | Kind::Document));
        let model = |w: &Whole| if let Whole::This(m) = w { m.schema() } else { 1 };
        let versions = self.versions.iter().map(|v| if let VersionNews::New(_, w) = v { model(w) } else { 1 });
        let drafts = self.drafts.iter().map(|d| match d {
            DraftNews::New(_, w) => model(w),
            DraftNews::Changed(_, l) if new(l) => 3,
            _ => 1,
        });
        // what's before that is read by every app that there is
        versions.chain(drafts).max().unwrap_or(1).max(if new(&self.changes) { 3 } else { 1 })
    }

    /// Brings a copy up to date. Says no if it isn't the one that this was made for, and then it's of no use any more.
    pub fn apply(&self, p: &mut Project) -> Result<(), Error> {
        let before = p.model.clone();
        apply(&mut p.model, &self.changes)?;
        p.revision = self.revision;
        let of = |w: &Whole, after: &Model| match w {
            Whole::Before => before.clone(),
            Whole::After => after.clone(),
            Whole::This(m) => (**m).clone(),
        };
        for v in &self.versions {
            match v {
                VersionNews::New(v, w) => p.versions.push(Version { model: Arc::new(of(w, &p.model)), ..(**v).clone() }),
                VersionNews::Described { id, name, notes } => {
                    if let Some(v) = p.versions.iter_mut().find(|v| v.id == *id) {
                        (v.name, v.notes) = (name.clone(), notes.clone());
                    }
                }
                VersionNews::Gone(id) => p.versions.retain(|v| v.id != *id),
            }
        }
        for d in &self.drafts {
            match d {
                DraftNews::New(d, w) => {
                    let m = of(w, &p.model);
                    p.drafts.push(Draft { base: Arc::new(m.clone()), model: m, ..(**d).clone() });
                }
                DraftNews::Changed(d, changes) => {
                    let x = p.drafts.iter_mut().find(|x| x.id == d.id).ok_or_else(|| apart(&d.id))?;
                    let (base, mut model) = (x.base.clone(), std::mem::take(&mut x.model));
                    apply(&mut model, changes)?;
                    *x = Draft { base, model, ..(**d).clone() };
                }
                DraftNews::Gone(id) => p.drafts.retain(|d| d.id != *id),
            }
        }
        p.journal.extend(self.journal.iter().cloned());
        if self.schedule.is_some() {
            p.schedule = self.schedule.clone();
        }
        Ok(())
    }
}

pub(super) fn apart(id: &str) -> Error {
    Error { code: Code::Stale, message: "This copy isn't the one that the server has.".into(), id: id.into(), field: String::new() }
}

/// What's in view of a diagram is everybody's own, so it's no difference.
fn without_view(r: &Record) -> Record {
    match r {
        Record::Diagram(d) if d.camera.is_some() => {
            let mut d = d.clone();
            Arc::make_mut(&mut d).camera = None;
            Record::Diagram(d)
        }
        r => r.clone(),
    }
}

fn apply(m: &mut Model, changes: &[Change]) -> Result<(), Error> {
    for c in changes {
        let now = m.get(c.kind, &c.id);
        if now.as_ref().map(without_view) != c.before.as_ref().map(without_view) {
            return Err(apart(&c.id));
        }
        let mut after = c.after.clone();
        // everybody looks at a diagram in their own way
        if let (Some(Record::Diagram(old)), Some(Record::Diagram(new))) = (&now, &mut after)
            && new.camera != old.camera
        {
            Arc::make_mut(new).camera = old.camera.clone();
        }
        if !m.set(c.kind, &c.id, after) {
            return Err(apart(&c.id));
        }
    }
    Ok(())
}

// ------------------------------------------------------------ who changed the same

/// Fields that change along with others.
const QUIET: [&str; 4] = ["updated", "created", "camera", "transitions"];

fn inner(r: &Record) -> Map<String, Value> {
    let v = serde_json::to_value(r).expect("records are plain data");
    v.as_object().and_then(|o| o.values().next()?.as_object().cloned()).unwrap_or_default()
}

/// What's asked for, as it is on a model that others changed since it was asked. That goes by the same rules as merging a
/// proposal: what only one side changed is kept, and for anything else it says what both did, and nothing is done.
pub fn joined(base: &Model, draft: Option<&Draft>, latest: &Model, commands: &[Command], author: &str, time: i64) -> Result<Model, Refusal> {
    joined_as(base, draft, latest, commands, author, time, false)
}

/// The same for a program, which says what a list is and not what to add to it, and chooses ids. So a list that both changed is a list that
/// both changed, and something new isn't put together with what somebody else made under its id.
pub fn joined_whole(base: &Model, draft: Option<&Draft>, latest: &Model, commands: &[Command], author: &str, time: i64) -> Result<Model, Refusal> {
    let new = commands.iter().filter_map(|c| if let Command::Put { record } = c { Some(record) } else { None });
    let taken = new.filter_map(|r| latest.get(r.kind(), r.id()).filter(|_| base.get(r.kind(), r.id()).is_none()));
    let taken: Vec<Overlap> = taken.map(|r| Overlap { kind: r.kind(), id: r.id().into(), field: String::new(), name: latest.name_of(r.kind(), r.id()), latest: None }).collect();
    if !taken.is_empty() {
        return Err(Refusal::Both(taken));
    }
    let m = joined_as(base, draft, latest, commands, author, time, true)?;
    // frames fit what's in them now, whoever put it there
    let fit = super::refit_after(latest, &m);
    if fit.is_empty() { Ok(m) } else { Ok(super::tried(&m, &fit, time)?) }
}

fn joined_as(base: &Model, draft: Option<&Draft>, latest: &Model, commands: &[Command], author: &str, time: i64, whole: bool) -> Result<Model, Refusal> {
    let mut mine = base.clone();
    let mut t = Transaction { revision: 0, author: author.into(), time, label: String::new(), commands: commands.to_vec() };
    if let Some(d) = draft {
        t = super::proposed(d, &t)?;
    }
    run(&mut mine, &mut 0, &t)?;
    let d = Draft { base: Arc::new(base.clone()), model: mine, ..no_draft() };
    let m = merge::merge_as(&d, latest, &Choices::new(), whole);
    if !m.conflicts.is_empty() {
        return Err(Refusal::Both(m.conflicts.into_iter().map(Overlap::from).collect()));
    }
    Ok(m.model)
}

fn no_draft() -> Draft {
    Draft {
        id: Id::new(),
        name: String::new(),
        description: String::new(),
        author: String::new(),
        status: DraftStatus::InProgress,
        base_revision: 0,
        base: Arc::default(),
        revision: 0,
        model: Model::default(),
        contributors: vec![],
        created: 0,
        updated: 0,
        extra: Map::new(),
    }
}

/// Why something wasn't done.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Refusal {
    /// It can't be done at all.
    Wrong(Error),
    /// Somebody else changed the same since.
    Both(Vec<Overlap>),
}

impl From<Error> for Refusal {
    fn from(e: Error) -> Self {
        Refusal::Wrong(e)
    }
}

/// Something that two people changed at the same time.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Overlap {
    pub kind: Kind,
    pub id: Id,
    /// Empty if it's about all of it, as when one of them deleted it.
    pub field: String,
    /// What it's called.
    pub name: String,
    /// What the other side has now, if that's one value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest: Option<Value>,
}

impl From<Conflict> for Overlap {
    fn from(c: Conflict) -> Self {
        let latest = if let Clash::Both { latest, .. } = c.clash { latest } else { None };
        Overlap { kind: c.at.kind, id: c.at.id, field: c.at.field, name: c.name, latest }
    }
}

// ------------------------------------------------------------------- taking back

/// The fields of `to` where somebody's own change led from `to` to `from`, unless they're others by now.
fn back(from: &Map<String, Value>, to: &Map<String, Value>, now: &Map<String, Value>) -> Map<String, Value> {
    let mut out = Map::new();
    let keys: BTreeSet<&String> = from.keys().chain(to.keys()).filter(|k| !QUIET.contains(&k.as_str())).collect();
    for k in keys.into_iter().filter(|k| from.get(*k) != to.get(*k)) {
        match (from.get(k), to.get(k), now.get(k)) {
            (Some(Value::Object(f)), Some(Value::Object(t)), Some(Value::Object(n))) => {
                let inside = back(f, t, n);
                if !inside.is_empty() {
                    out.insert(k.clone(), Value::Object(inside));
                }
            }
            (f, t, n) if f == n => drop(out.insert(k.clone(), t.cloned().unwrap_or(Value::Null))),
            _ => {}
        }
    }
    out
}

/// The commands that take back a change, or do it again if `again`, on a model that others may have changed since. What they
/// changed stays, so it can be that nothing is left to do. If others built on what was made, all of it stays.
pub fn taking_back(m: &Model, set: &ChangeSet, again: bool) -> Vec<Command> {
    let side = |c: &Change| if again { (c.before.clone(), c.after.clone()) } else { (c.after.clone(), c.before.clone()) };
    let mut out: Vec<Command> = vec![];
    // what's needed by others comes first when it's put back, and last when it's taken away
    let mut put: Vec<Record> = set.changes.iter().filter_map(|c| match side(c) {
        (None, Some(r)) if m.get(c.kind, &c.id).is_none() => Some(r),
        _ => None,
    }).collect();
    let depth = |r: &Record| {
        let mut n = 0;
        let mut up = if let Record::Object(o) = r { o.parent.clone() } else { None };
        while let Some(p) = up {
            n += 1;
            up = put_parent(set, &p);
        }
        n
    };
    put.sort_by_cached_key(|r| (r.kind(), depth(r)));
    out.extend(put.into_iter().map(|record| Command::Put { record }));
    for c in &set.changes {
        let (Some(from), Some(to)) = side(c) else { continue };
        let Some(now) = m.get(c.kind, &c.id) else { continue };
        if let (Record::Object(f), Record::Object(t), Record::Object(n)) = (&from, &to, &now)
            && f.parent != t.parent
            && n.parent == f.parent
            && let Some(parent) = &t.parent
        {
            out.push(Command::Move { object: c.id.clone(), parent: parent.clone() });
        }
        let mut fields = back(&inner(&from), &inner(&to), &inner(&now));
        if c.kind == Kind::Object {
            fields.remove("parent");
            fields.remove("domain");
            if matches!(&now, Record::Object(o) if o.kind == super::ObjectKind::Instance) {
                fields.remove("name");
            }
        }
        if !fields.is_empty() {
            out.push(Command::Patch { kind: c.kind, id: c.id.clone(), fields });
        }
    }
    let mut left = tried(m, &out, 0).unwrap_or_else(|_| m.clone());
    for c in &set.changes {
        // others go along with something else, and what others changed since isn't one's own any more
        if let (Some(from), None) = side(c)
            && left.get(c.kind, &c.id).is_some()
            && m.get(c.kind, &c.id).is_some_and(|n| fields_only_quiet(&from, &n))
        {
            let gone = Command::Delete { kind: c.kind, id: c.id.clone() };
            if let Ok(m) = tried(&left, std::slice::from_ref(&gone), 0) {
                // whatever goes along has to be one's own too, and nothing of others may lose what it's about
                let own = |k: Kind, id: &str| set.changes.iter().any(|c| c.kind == k && c.id == id && matches!(side(c), (Some(_), None)));
                if super::history::diff(&left, &m).changes.iter().any(|c| !own(c.kind, &c.id) && !matches!((&c.before, &c.after), (Some(a), Some(b)) if fields_only_quiet(a, b))) {
                    return vec![];
                }
                left = m;
                out.push(gone);
            }
        }
    }
    out
}

fn put_parent(set: &ChangeSet, id: &str) -> Option<Id> {
    let c = set.changes.iter().find(|c| c.id == id && c.kind == Kind::Object)?;
    match c.before.as_ref().or(c.after.as_ref())? {
        Record::Object(o) => o.parent.clone(),
        _ => None,
    }
}

pub(super) fn fields_only_quiet(a: &Record, b: &Record) -> bool {
    let bare = |r: &Record| {
        let mut m = inner(r);
        QUIET.iter().for_each(|k| drop(m.remove(*k)));
        m
    };
    a == b || bare(a) == bare(b)
}

/// Whether a proposal can still be worked on.
pub fn is_open_draft(p: &Project, id: &str) -> bool {
    p.drafts.iter().any(|d| d.id == id && d.status == DraftStatus::InProgress)
}
