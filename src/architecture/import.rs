//! Reads a model from JSON or YAML, and tells what it'd do and what's wrong with it before anything is done.
//!
//! The ids in a file are only handles. They're kept as `externalId`, so that the same file can be read again.

use super::exchange::{FORMAT, FORMAT_VERSION, XConnection, XDomain, XEnvironment, XObject, XTagGroup, XTeam, XTechnology};
use super::{
    Command, Connection, Domain, Environment, Id, Kind, Link, MOST_INSIDE, Model, Object, ObjectKind, Record, Tag, TagGroup, Team, Technology, plain_name,
};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};
use std::cell::Cell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
use yaml_rust2::parser::{Event, MarkedEventReceiver, Parser};
use yaml_rust2::scanner::{Marker, TScalarStyle};

/// How large a file may be, and how much there may be in it.
pub const MOST_BYTES: usize = 8 << 20;
pub const MOST_ROWS: usize = 20_000;
const MOST_DEPTH: usize = 40;
const MOST_TEXT: usize = 100_000;
/// How long a name of a field can be, and how many values there can be. What's known about each takes much more than the file does.
const MOST_NAME: usize = 500;
const MOST_VALUES: usize = 1_500_000;

/// What to do with what's in the model already.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Known {
    /// Have it be as in the file, where the file says something.
    #[default]
    Update,
    /// Leave it as it is.
    Keep,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    New,
    Update,
    /// It's there already, and stays as it is.
    Keep,
    /// It's no longer in the file, and is taken out.
    Gone,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// Where it is in the file, such as `objects[3]`.
    pub path: String,
    pub kind: Kind,
    pub name: String,
    pub action: Action,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Issue {
    /// Which file it's in, if there are several.
    pub file: String,
    /// Such as `objects[3].parent`. Empty if it's about the whole file.
    pub path: String,
    /// The line, counted from 1, if that's known.
    pub line: Option<usize>,
    pub message: String,
}

/// What reading a file came to. Nothing may be done if there are issues.
#[derive(Clone, Debug, Default)]
pub struct Import {
    pub commands: Vec<Command>,
    pub rows: Vec<Row>,
    pub issues: Vec<Issue>,
    /// What's in the file, but isn't read, such as diagrams.
    pub skipped: Vec<(String, usize)>,
    /// What becomes of diagrams.
    pub effects: Vec<super::Effect>,
    /// It's one of IcePanel's, which was never tried with a real one.
    pub from_icepanel: bool,
    /// It was written for another tool.
    pub from: Option<super::foreign::Foreign>,
    /// It's one that somebody wrote by hand, see [`super::hand`].
    pub by_hand: bool,
    /// Where objects and the like are written down, if they were by hand: the file and the line.
    pub places: BTreeMap<Id, (String, usize)>,
    /// The objects that are new, by their ids in the model.
    pub created: Vec<Id>,
    /// What was passed over without harm, or should be looked at. The import can be done all the same.
    pub notes: Vec<Issue>,
    /// Diagrams that go with it. They're only laid out by [`Import::finished`], as that takes long.
    views: Vec<super::View>,
}

impl Import {
    pub(super) fn by_hand() -> Import {
        Import { by_hand: true, ..Default::default() }
    }

    /// Whether there's anything to do.
    pub fn is_empty(&self) -> bool {
        self.rows.iter().all(|r| r.action == Action::Keep) && self.commands.is_empty()
    }

    /// All there's to do, with the diagrams.
    pub fn finished(&self, m: &Model, new_id: &mut dyn FnMut() -> Id, time: i64) -> Vec<Command> {
        let mut out = self.commands.clone();
        if !self.views.is_empty() && let Ok(after) = super::tried(m, &out, time) {
            out.extend(super::views_drawn(&after, &self.views, new_id));
        }
        out
    }
}

/// Where each value is, by its path. Only what tells one path from another is kept, as there can be a great many, and long ones.
#[derive(Default)]
pub(super) struct Lines(HashMap<u64, u32>);

/// What a path goes on with, after what it's made of so far. The whole of it at once comes to the same (FNV-1a).
pub(super) fn further(from: u64, s: &str) -> u64 {
    s.bytes().fold(from, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

pub(super) const NOTHING: u64 = 0xcbf2_9ce4_8422_2325;

impl Lines {
    pub(super) fn of(&self, path: &str) -> Option<usize> {
        self.0.get(&further(NOTHING, path)).map(|l| *l as usize)
    }

    /// The line of what has this number as its path, and of the name in front of it if that's kept.
    pub(super) fn at(&self, path: u64) -> Option<usize> {
        self.0.get(&further(path, NAMED)).or_else(|| self.0.get(&path)).map(|l| *l as usize)
    }
}

impl From<HashMap<String, usize>> for Lines {
    fn from(l: HashMap<String, usize>) -> Self {
        Lines(l.into_iter().map(|(p, l)| (further(NOTHING, &p), l as u32)).collect())
    }
}

/// What comes after a path for the place of the name itself, and not of what it stands for.
const NAMED: &str = "\u{0}";

/// Makes JSON of YAML. Scalars stay as they're written, so `no` and `1.10` are texts where a text is expected.
struct Reader {
    /// The containers that aren't complete, each with its path and, in a map, the key that comes next.
    stack: Vec<(Value, u64, Option<String>)>,
    out: Option<Value>,
    lines: Lines,
    error: Option<(usize, String)>,
    documents: usize,
    values: usize,
    /// Whether the places of names are kept as well.
    named: bool,
    /// Whether there can be several documents, which are put into a list then.
    several: bool,
}

const NUMBERS: [&str; 10] = ["count", "version", "created", "updated", "exported", "revision", "x", "y", "width", "height"];
const FLAGS: [&str; 2] = ["external", "response"];

impl Reader {
    fn fail(&mut self, m: Marker, s: &str) {
        self.error.get_or_insert((m.line(), s.into()));
    }

    fn path(&self) -> u64 {
        match self.stack.last() {
            None if self.several => further(NOTHING, &format!("[{}]", self.documents.saturating_sub(1))),
            None => NOTHING,
            Some((Value::Array(l), p, _)) => further(*p, &format!("[{}]", l.len())),
            Some((_, p, Some(k))) if *p == NOTHING => further(*p, k),
            Some((_, p, Some(k))) => further(further(*p, "."), k),
            Some((_, p, None)) => *p,
        }
    }

    fn at(&mut self, path: u64, m: &Marker) {
        self.lines.0.insert(path, m.line() as u32);
    }

    fn put(&mut self, v: Value, m: Marker) {
        match self.stack.last_mut() {
            None if self.several => match &mut self.out {
                Some(Value::Array(l)) => l.push(v),
                o => *o = Some(json!([v])),
            },
            None => self.out = Some(v),
            Some((Value::Array(l), ..)) => l.push(v),
            Some((Value::Object(o), _, key)) => match key.take() {
                Some(k) => {
                    if o.insert(k.clone(), v).is_some() {
                        self.fail(m, &format!("`{k}` is there twice"));
                    }
                }
                None => match v {
                    Value::String(s) if s.len() > MOST_NAME => self.fail(m, "a name is too long"),
                    Value::String(s) => *key = Some(s),
                    _ => self.fail(m, "a name was expected here"),
                },
            },
            _ => {}
        }
    }
}

impl MarkedEventReceiver for Reader {
    fn on_event(&mut self, e: Event, m: Marker) {
        if self.error.is_some() {
            return;
        }
        let is_key = matches!(self.stack.last(), Some((Value::Object(_), _, None)));
        self.values += 1;
        if self.values > MOST_VALUES {
            return self.fail(m, "there's too much in it");
        }
        match e {
            Event::Alias(_) => self.fail(m, "aliases (*) aren't allowed"),
            Event::DocumentStart => {
                self.documents += 1;
                if self.documents > 1 && !self.several {
                    self.fail(m, "there's more than one document in it");
                }
            }
            Event::MappingStart(..) | Event::SequenceStart(..) if is_key => self.fail(m, "a name was expected here"),
            Event::MappingStart(..) | Event::SequenceStart(..) if self.stack.len() >= MOST_DEPTH => self.fail(m, "it's nested too deep"),
            Event::MappingStart(..) => {
                let p = self.path();
                self.at(p, &m);
                self.stack.push((json!({}), p, None));
            }
            Event::SequenceStart(..) => {
                let p = self.path();
                self.at(p, &m);
                self.stack.push((json!([]), p, None));
            }
            Event::MappingEnd | Event::SequenceEnd => {
                if let Some((v, ..)) = self.stack.pop() {
                    self.put(v, m);
                }
            }
            Event::Scalar(s, style, ..) => {
                let p = self.path();
                if !is_key {
                    self.at(p, &m);
                } else if matches!(self.stack.last(), Some((Value::Object(o), ..)) if o.contains_key(&*s)) {
                    return self.fail(m, &format!("`{s}` is there twice"));
                } else if self.named {
                    let own = if p == NOTHING { further(p, &s) } else { further(further(p, "."), &s) };
                    self.at(further(own, NAMED), &m);
                }
                let key = self.stack.last().and_then(|s| s.2.clone()).unwrap_or_default();
                let plain = style == TScalarStyle::Plain;
                let v = match &*s {
                    _ if is_key => Value::String(s),
                    "" | "~" | "null" if plain => Value::Null,
                    "true" | "yes" if plain && FLAGS.contains(&&*key) => json!(true),
                    "false" | "no" if plain && FLAGS.contains(&&*key) => json!(false),
                    n if plain && NUMBERS.contains(&&*key) && (key != "version" || self.stack.len() == 1) => {
                        n.parse::<i64>().map(|n| json!(n)).or_else(|_| n.parse::<f64>().map(|n| json!(n))).unwrap_or(Value::String(s))
                    }
                    _ => Value::String(s),
                };
                self.put(v, m);
            }
            _ => {}
        }
    }
}

fn depth(v: &Value) -> usize {
    match v {
        Value::Array(l) => 1 + l.iter().map(depth).max().unwrap_or(0),
        Value::Object(o) => 1 + o.values().map(depth).max().unwrap_or(0),
        _ => 0,
    }
}

/// Reads the text as either of the two.
fn parse(text: &str) -> Result<(Value, Lines), Issue> {
    parse_as(text, false, false)
}

/// The same, with the places of names, and for several documents as a list of these.
pub(super) fn parse_as(text: &str, named: bool, several: bool) -> Result<(Value, Lines), Issue> {
    let whole = |line, message: String| Issue { path: String::new(), line, message, ..Default::default() };
    if text.len() > MOST_BYTES {
        return Err(whole(None, format!("The file is larger than {} MB.", MOST_BYTES >> 20)));
    }
    let text = text.trim_start_matches('\u{feff}');
    if text.trim_start().starts_with(['{', '[']) {
        let v: Value = serde_json::from_str(text).map_err(|e| whole(Some(e.line()), format!("This isn't valid JSON: {e}.")))?;
        if depth(&v) > MOST_DEPTH {
            return Err(whole(None, "It's nested too deep.".into()));
        }
        return Ok((if several && !v.is_array() { json!([v]) } else { v }, Lines::default()));
    }
    let mut r = Reader { stack: vec![], out: None, lines: Lines::default(), error: None, documents: 0, values: 0, named, several };
    // one by one, as the reader's own way calls itself for each level, however deep it goes
    let mut p = Parser::new_from_str(text);
    let done = loop {
        match p.next_token() {
            Ok((e, m)) => {
                let end = e == Event::StreamEnd;
                r.on_event(e, m);
                if end || r.error.is_some() {
                    break Ok(());
                }
            }
            Err(e) => break Err(e),
        }
    };
    if let Some((line, e)) = r.error {
        return Err(whole(Some(line), format!("This can't be read: {e}.")));
    }
    done.map_err(|e| whole(Some(e.marker().line()), format!("This isn't valid YAML: {}.", e.info())))?;
    Ok((r.out.unwrap_or(Value::Null), r.lines))
}

/// Words that others use for the kinds.
fn kind_of(s: &str) -> &str {
    match s {
        "person" | "user" => "actor",
        "software-system" | "softwareSystem" => "system",
        "container" | "application" | "service" => "app",
        "database" | "queue" => "store",
        "deployment-node" | "deploymentNode" => "node",
        "infrastructure-node" | "infrastructureNode" => "infrastructure",
        "container-instance" | "containerInstance" | "software-system-instance" | "softwareSystemInstance" => "instance",
        "class" | "code-element" => "code",
        s => s,
    }
}

/// Lists of the file, one after the other.
struct Lists<'a> {
    file: &'a Map<String, Value>,
    lines: &'a Lines,
    issues: Vec<Issue>,
    count: usize,
}

impl Lists<'_> {
    fn issue(&mut self, path: &str, message: String) {
        // the line of the field, or of what it's in
        let mut p = path;
        let line = loop {
            if let Some(l) = self.lines.of(p) {
                break Some(l);
            }
            match p.rfind(['.', '[']) {
                Some(i) => p = &p[..i],
                None => break None,
            }
        };
        self.issues.push(Issue { path: path.into(), line, message, ..Default::default() });
    }

    /// The rows of a list that can be read, each with its path and the names of what it says.
    fn rows<T: DeserializeOwned>(&mut self, name: &str) -> Vec<(String, T, Vec<String>)> {
        let all = match self.file.get(name) {
            None | Some(Value::Null) => return vec![],
            Some(Value::Array(l)) => l.clone(),
            Some(_) => {
                self.issue(name, format!("`{name}` has to be a list."));
                return vec![];
            }
        };
        self.count += all.len();
        if self.count > MOST_ROWS {
            self.issue(name, format!("There are more than {MOST_ROWS} rows."));
            return vec![];
        }
        let mut out = vec![];
        for (i, mut v) in all.into_iter().enumerate() {
            let path = format!("{name}[{i}]");
            if let Some(o) = v.as_object_mut() {
                // nothing is the same as not there
                o.retain(|_, v| !v.is_null());
                if let Some(Value::String(k)) = o.get_mut("type") {
                    *k = kind_of(k).to_string();
                }
                if let Some(Value::String(r)) = o.get_mut("relation")
                    && let Some(known) = super::Relation::read(r)
                {
                    *r = known.id().into();
                }
                // ids that look like numbers are still ids
                for k in ["version", "id", "name", "parent", "domain", "from", "to", "via", "externalId", "groupParent", "of", "environment"] {
                    if let Some(n @ Value::Number(_)) = o.get_mut(k) {
                        *n = Value::String(n.to_string());
                    }
                }
                if let Some(k) = o.iter().find(|(k, v)| v.as_str().is_some_and(|s| s.len() > super::exchange_written::longest(name, k).unwrap_or(MOST_TEXT))).map(|(k, _)| k.clone()) {
                    self.issue(&format!("{path}.{k}"), "This text is too long.".into());
                    continue;
                }
            }
            let keys = v.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
            match serde_json::from_value(v) {
                Ok(r) => out.push((path, r, keys)),
                Err(e) => self.issue(&path, format!("{e}.")),
            }
        }
        out
    }
}

/// Looks at one file or several for a model, and can take out what's no longer in them, which only what's written by hand can say.
#[allow(clippy::too_many_arguments)]
pub fn read_import_from(m: &Model, project: &str, source: &super::hand::Source, known: Known, gone: super::hand::Gone, new_id: &mut dyn FnMut() -> Id, time: i64) -> Import {
    match source.shelf.text(source.main) {
        Ok(t) if super::hand::is_by_hand(&t) => super::hand::read(m, source, known, gone, new_id, time),
        Ok(t) => match super::foreign::which(source.main, &t) {
            Some(what) => {
                let c = super::foreign::read(what, source.main, source.shelf);
                let mut out = imported(m, project, "", Some(c), known, new_id, time);
                out.from = Some(what);
                out
            }
            None => read_import(m, project, &t, known, new_id, time),
        },
        Err(e) => Import { issues: vec![Issue { file: source.main.into(), message: format!("It can't be read: {e}."), ..Default::default() }], ..Default::default() },
    }
}

/// Looks at a file for a model. `project` is the id of the project, to know its own exports again.
pub fn read_import(m: &Model, project: &str, text: &str, known: Known, new_id: &mut dyn FnMut() -> Id, time: i64) -> Import {
    if text.len() <= MOST_BYTES && super::hand::is_by_hand(text) {
        let own = super::hand::alone("", text);
        return super::hand::read(m, &super::hand::Source { main: "", shelf: &own }, known, super::hand::Gone::Keep, new_id, time);
    }
    if text.len() <= MOST_BYTES && super::foreign::which("", text).is_some() {
        let own = super::hand::alone("", text);
        return read_import_from(m, project, &super::hand::Source { main: "", shelf: &own }, known, super::hand::Gone::Keep, new_id, time);
    }
    imported(m, project, text, None, known, new_id, time)
}

/// The same for a text in our own format, that of IcePanel or Mermaid, or for what was read of another one.
fn imported(m: &Model, project: &str, text: &str, read: Option<super::C4>, known: Known, new_id: &mut dyn FnMut() -> Id, time: i64) -> Import {
    let mut files = HashMap::new();
    let mut out = looked_at(m, project, text, read, known, new_id, time, &mut files);
    // which file it was in, for several
    for i in out.issues.iter_mut().chain(&mut out.notes).filter(|i| i.file.is_empty()) {
        let row = i.path.find(']').map_or(i.path.as_str(), |e| &i.path[..=e]);
        i.file = files.get(row).cloned().unwrap_or_default();
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn looked_at(m: &Model, project: &str, text: &str, read: Option<super::C4>, known: Known, new_id: &mut dyn FnMut() -> Id, time: i64, files: &mut HashMap<String, String>) -> Import {
    let mut out = Import::default();
    let of = |id: &str| m.objects.values().find(|o| o.external_id.as_deref() == Some(id) && o.kind != ObjectKind::Root);
    let mut c4 = None;
    let read = if let Some(mut c) = read {
        out.notes = std::mem::take(&mut c.notes);
        if !c.issues.is_empty() {
            out.issues = c.issues;
            return out;
        }
        *files = std::mem::take(&mut c.files);
        let read = (std::mem::take(&mut c.file), Lines::from(std::mem::take(&mut c.lines)));
        c4 = Some(c.views);
        Ok(read)
    } else if super::is_c4(text) && text.len() <= MOST_BYTES {
        let joined = |a: &str, b: &str| {
            let (Some(a), Some(b)) = (of(a), of(b)) else { return false };
            m.connections.values().any(|c| c.from == a.id && c.to == b.id || c.from == b.id && c.to == a.id)
        };
        let mut c = super::read_c4(text, &|id| of(id).map(|o| o.kind), &joined);
        out.notes = std::mem::take(&mut c.notes);
        if !c.issues.is_empty() {
            out.issues = c.issues;
            return out;
        }
        let read = (std::mem::take(&mut c.file), Lines::from(std::mem::take(&mut c.lines)));
        c4 = Some(c.views);
        Ok(read)
    } else {
        parse(text)
    };
    let (mut v, mut lines) = match read {
        Ok(v) => v,
        Err(e) => {
            out.issues.push(e);
            return out;
        }
    };
    if super::is_icepanel(&v) {
        (v, out.skipped) = super::from_icepanel(&v);
        // the places are those in our own format then
        lines = Lines::default();
        out.from_icepanel = true;
    }
    let Value::Object(file) = v else {
        out.issues.push(Issue { path: String::new(), line: None, message: "There's no model in this file.".into(), ..Default::default() });
        return out;
    };
    // what's there already, by its name and by what it's called elsewhere. The first of several counts, as it would by looking through them
    fn first<'a, K: std::hash::Hash + Eq, V: 'a>(all: impl Iterator<Item = (K, &'a V)>) -> HashMap<K, &'a V> {
        let mut out = HashMap::new();
        for (k, v) in all {
            out.entry(k).or_insert(v);
        }
        out
    }
    let domains = first(m.domains.values().map(|x| (plain_name(&x.name), x)));
    let tag_groups = first(m.tag_groups.values().map(|x| (plain_name(&x.name), x)));
    let known_tags = first(m.tags.values().map(|x| ((x.group.clone(), plain_name(&x.name)), x)));
    let known_technologies = first(m.technologies.values().map(|x| (plain_name(&x.name), x)));
    let known_environments = first(m.environments.values().map(|x| (plain_name(&x.name), x)));
    let known_teams = first(m.teams.values().map(|x| (plain_name(&x.name), x)));
    let objects_elsewhere = first(m.objects.values().filter_map(|x| Some((x.external_id.as_deref()?, x))));
    let connections_elsewhere = first(m.connections.values().filter_map(|x| Some((x.external_id.as_deref()?, x))));
    let mut l = Lists { file: &file, lines: &lines, issues: vec![], count: 0 };
    match file.get("format").and_then(Value::as_str) {
        Some(FORMAT) => {}
        Some(_) => l.issue("format", format!("`format` has to be `{FORMAT}`.")),
        None if file.get("type").and_then(Value::as_str) == Some(super::TYPE) => {
            l.issue("", "This is a project of this app. Open it instead of importing it.".into());
        }
        None => l.issue("format", format!("It has to begin with `format: {FORMAT}`.")),
    }
    match file.get("version").and_then(Value::as_u64) {
        Some(n) if (1..=u64::from(FORMAT_VERSION)).contains(&n) => {}
        Some(n) if n > u64::from(FORMAT_VERSION) => l.issue("version", format!("Version {n} is newer than what this app reads ({FORMAT_VERSION}).")),
        _ => l.issue("version", format!("`version` has to be a number up to {FORMAT_VERSION}.")),
    }
    let fields = [
        "format", "version", "name", "description", "scope", "source", "domains", "tagGroups", "technologies", "teams", "environments", "objects", "connections",
        "diagrams", "flows", "contracts", "channels", "documents", "references", "omitted",
    ];
    for k in file.keys().filter(|k| !fields.contains(&k.as_str())) {
        l.issue(k, format!("There's nothing called `{k}`."));
    }
    if !l.issues.is_empty() {
        out.issues = l.issues;
        return out;
    }
    let own = file.get("source").and_then(|s| s.get("project")).and_then(Value::as_str) == Some(project);
    for k in ["diagrams", "flows"] {
        if let Some(n) = file.get(k).and_then(Value::as_array).map(Vec::len).filter(|n| *n > 0) {
            out.skipped.push((k.into(), n));
        }
    }

    // what a handle of the file is in the model
    let mut ids: HashMap<String, Id> = HashMap::new();
    let mut seen: HashSet<String> = HashSet::new();
    // where each new record comes from, to say what's wrong with it
    let mut from: BTreeMap<Id, String> = BTreeMap::new();
    let mut commands: Vec<Command> = vec![];
    macro_rules! handle {
        ($l:ident, $path:expr, $id:expr) => {{
            let fine = !$id.trim().is_empty();
            if !fine {
                $l.issue(&format!("{}.id", $path), "An id can't be empty.".into());
            } else if !seen.insert($id.clone()) {
                $l.issue(&format!("{}.id", $path), format!("The id `{}` is there twice.", $id));
            }
            fine
        }};
    }
    let row = |out: &mut Import, path: &str, kind: Kind, name: &str, action: Action| {
        out.rows.push(Row { path: path.into(), kind, name: name.into(), action });
    };

    for (path, d, keys) in l.rows::<XDomain>("domains") {
        if !handle!(l, path, d.id) {
            continue;
        }
        let there = m.domains.get(&d.id).filter(|_| own).or_else(|| domains.get(&plain_name(&d.name)).copied());
        match there {
            Some(x) => {
                ids.insert(d.id.clone(), x.id.clone());
                let f = json!({ "name": d.name, "description": d.description });
                let changes = pick(&f, &keys, |k| match k {
                    "name" => json!(x.name),
                    _ => json!(x.description),
                });
                let act = act_on(&mut commands, Kind::Domain, &x.id, changes, known);
                row(&mut out, &path, Kind::Domain, &d.name, act);
            }
            None => {
                let (id, root) = (new_id(), new_id());
                ids.insert(d.id.clone(), id.clone());
                from.insert(id.clone(), path.clone());
                from.insert(root.clone(), path.clone());
                let order = m.domains.values().map(|d| d.order + 1.0).fold(0.0, f64::max) + commands.len() as f64;
                let [mut a, b] = super::domain_records(&id, &root, &d.name, order);
                if let Record::Domain(x) = &mut a {
                    let x: &mut Domain = Arc::make_mut(x);
                    x.description = d.description.clone();
                }
                commands.extend([Command::Put { record: a }, Command::Put { record: b }]);
                row(&mut out, &path, Kind::Domain, &d.name, Action::New);
            }
        }
    }
    // the roots of new ones
    let roots: HashMap<Id, Id> = commands.iter().filter_map(|c| if let Command::Put { record: Record::Domain(d) } = c { Some((d.id.clone(), d.root.clone())) } else { None }).collect();
    let domains_in_file: Vec<Id> = file.get("domains").and_then(Value::as_array).into_iter().flatten().filter_map(|d| d.get("id")?.as_str().and_then(|i| ids.get(i)).cloned()).collect();

    for (path, g, _) in l.rows::<XTagGroup>("tagGroups") {
        if !handle!(l, path, g.id) {
            continue;
        }
        let there = tag_groups.get(&plain_name(&g.name));
        let id = there.map_or_else(&mut *new_id, |x| x.id.clone());
        ids.insert(g.id.clone(), id.clone());
        if there.is_none() {
            from.insert(id.clone(), path.clone());
            let n = TagGroup { id: id.clone(), name: g.name.clone(), icon: g.icon.clone(), order: commands.len() as f64, ..Default::default() };
            commands.push(Command::Put { record: Record::TagGroup(Arc::new(n)) });
        }
        row(&mut out, &path, Kind::TagGroup, &g.name, if there.is_some() { Action::Keep } else { Action::New });
        for (i, t) in g.tags.iter().enumerate() {
            let path = format!("{path}.tags[{i}]");
            if !handle!(l, path, t.id) {
                continue;
            }
            let there = known_tags.get(&(id.clone(), plain_name(&t.name)));
            let tag = there.map_or_else(&mut *new_id, |x| x.id.clone());
            ids.insert(t.id.clone(), tag.clone());
            if there.is_none() {
                from.insert(tag.clone(), path.clone());
                let n = Tag { id: tag, name: t.name.clone(), group: id.clone(), color: t.color.clone(), order: i as f64, ..Default::default() };
                commands.push(Command::Put { record: Record::Tag(Arc::new(n)) });
            }
            row(&mut out, &path, Kind::Tag, &t.name, if there.is_some() { Action::Keep } else { Action::New });
        }
    }
    for (path, t, _) in l.rows::<XTechnology>("technologies") {
        if !handle!(l, path, t.id) {
            continue;
        }
        let there = known_technologies.get(&plain_name(&t.name));
        let id = there.map_or_else(&mut *new_id, |x| x.id.clone());
        ids.insert(t.id.clone(), id.clone());
        if there.is_none() {
            from.insert(id.clone(), path.clone());
            let n = Technology { id, name: t.name.clone(), description: t.description.clone(), url: t.url.clone(), docs: t.docs.clone(), news: t.news.clone(), icon: t.icon.clone(), ..Default::default() };
            commands.push(Command::Put { record: Record::Technology(Arc::new(n)) });
        }
        row(&mut out, &path, Kind::Technology, &t.name, if there.is_some() { Action::Keep } else { Action::New });
    }
    for (path, t, _) in l.rows::<XTeam>("teams") {
        if !handle!(l, path, t.id) {
            continue;
        }
        let there = known_teams.get(&plain_name(&t.name));
        let id = there.map_or_else(&mut *new_id, |x| x.id.clone());
        ids.insert(t.id.clone(), id.clone());
        if there.is_none() {
            from.insert(id.clone(), path.clone());
            let n = Team { id, name: t.name.clone(), color: t.color.clone(), description: t.description.clone(), ..Default::default() };
            commands.push(Command::Put { record: Record::Team(Arc::new(n)) });
        }
        row(&mut out, &path, Kind::Team, &t.name, if there.is_some() { Action::Keep } else { Action::New });
    }

    let mut new_places: HashSet<Id> = HashSet::new();
    let mut places_in_file: Vec<Id> = vec![];
    for (path, e, keys) in l.rows::<XEnvironment>("environments") {
        if !handle!(l, path, e.id) {
            continue;
        }
        let there = m.environments.get(&e.id).filter(|_| own).or_else(|| known_environments.get(&plain_name(&e.name)).copied());
        let act = match there {
            Some(x) => {
                ids.insert(e.id.clone(), x.id.clone());
                places_in_file.push(x.id.clone());
                let was = serde_json::to_value(&**x).unwrap_or_default();
                let f = json!({ "name": e.name, "description": e.description, "color": e.color });
                let changes = pick(&f, &keys, |k| was.get(k).cloned().unwrap_or_else(|| json!("")));
                act_on(&mut commands, Kind::Environment, &x.id, changes, known)
            }
            None => {
                let id = new_id();
                ids.insert(e.id.clone(), id.clone());
                from.insert(id.clone(), path.clone());
                new_places.insert(id.clone());
                places_in_file.push(id.clone());
                let order = m.environments.values().map(|e| e.order + 1.0).fold(0.0, f64::max) + places_in_file.len() as f64;
                let n = Environment { id, name: e.name.clone(), description: e.description.clone(), color: e.color.clone(), order, ..Default::default() };
                commands.push(Command::Put { record: Record::Environment(Arc::new(n)) });
                Action::New
            }
        };
        row(&mut out, &path, Kind::Environment, &e.name, act);
    }

    let objects = l.rows::<XObject>("objects");
    let connections = l.rows::<XConnection>("connections");
    // two that are called the same elsewhere would be one the next time
    let mut handles: HashSet<&str> = HashSet::new();
    let elsewhere: HashSet<&str> = objects.iter().filter_map(|(_, o, _)| o.external_id.as_deref()).collect();
    for (path, o, _) in &objects {
        let handle = o.external_id.as_deref().unwrap_or(&o.id);
        // the same id twice is said below
        if !handles.insert(handle) && elsewhere.contains(handle) {
            l.issue(&format!("{path}.externalId"), format!("Something else in the file is called `{handle}` too."));
        }
    }
    handles.clear();
    // all of them first, as they can refer to each other in any order
    let mut there: HashMap<Id, Arc<Object>> = HashMap::new();
    for (path, o, _) in &objects {
        if !handle!(l, path, o.id) {
            continue;
        }
        let elsewhere = objects_elsewhere.get(o.external_id.as_deref().unwrap_or(&o.id)).copied();
        let x = [m.objects.get(&o.id).filter(|_| own), elsewhere].into_iter().flatten().filter(|x| x.kind != ObjectKind::Root).min_by(|a, b| a.id.cmp(&b.id));
        let id = x.map_or_else(&mut *new_id, |x| x.id.clone());
        if let Some(x) = x {
            there.insert(id.clone(), x.clone());
        }
        ids.insert(o.id.clone(), id);
    }
    // what's referred to can also be in the model already
    let outside = |s: &str| [m.objects.get(s).filter(|_| own), objects_elsewhere.get(s).copied()].into_iter().flatten().map(|o| o.id.clone()).min();
    let find = |s: &str| ids.get(s).cloned().or_else(|| outside(s));
    let is_domain = |id: &Id| m.domains.contains_key(id) || roots.contains_key(id);
    let is_environment = |id: &Id| m.environments.contains_key(id) || new_places.contains(id);
    // the only one there is needn't be said
    let usual_place = match (&places_in_file[..], m.environments.len()) {
        ([one], _) => Some(one.clone()),
        ([], 1) => m.environments.keys().next().cloned(),
        _ => None,
    };
    let root_of = |domain: &Id| roots.get(domain).cloned().or_else(|| m.domains.get(domain).map(|d| d.root.clone()));
    let by_handle: HashMap<&str, &XObject> = objects.iter().map(|(_, o, _)| (o.id.as_str(), o)).collect();
    let parents = chains(&objects, &by_handle, |o| o.parent.as_deref());
    let groups_in_groups = chains(&objects, &by_handle, |o| o.group_parent.as_deref());
    let usual = domains_in_file.first().filter(|_| domains_in_file.len() == 1).cloned();
    let usual = usual.or_else(|| if domains_in_file.is_empty() { m.landscape.default_domain.clone().or_else(|| m.domains.keys().next().cloned()) } else { None });
    for (path, o, keys) in &objects {
        let Some(id) = ids.get(&o.id).cloned() else { continue };
        let fine = Cell::new(true);
        let need = |l: &mut Lists, field: &str, s: &str| -> Option<Id> {
            let to = find(s);
            if to.is_none() {
                l.issue(&format!("{path}.{field}"), format!("There's nothing with the id `{s}`."));
                fine.set(false);
            }
            to
        };
        let list = |l: &mut Lists, field: &str, all: &[Id]| -> Vec<Id> {
            all.iter().enumerate().filter_map(|(i, s)| need(l, &format!("{field}[{i}]"), s)).collect()
        };
        let tags = list(&mut l, "tags", &o.tags);
        let technologies = list(&mut l, "technologies", &o.technologies);
        let teams = list(&mut l, "teams", &o.teams);
        let groups = list(&mut l, "groups", &o.groups);
        let group_parent = o.group_parent.as_ref().and_then(|g| need(&mut l, "groupParent", g));
        let parent = o.parent.as_ref().and_then(|p| need(&mut l, "parent", p));
        let of = o.of.as_ref().and_then(|p| need(&mut l, "of", p));
        // nodes and what's on them are in an environment in place of a domain
        let deployed = o.kind.is_deployed();
        let is_place = |id: &Id| if deployed { is_environment(id) } else { is_domain(id) };
        // the domain is that of the topmost one it's in
        let mut top = o;
        match parents.get(o.id.as_str()) {
            Some(Chain::To(t, deep)) if *deep <= MOST_INSIDE => top = t,
            Some(Chain::To(..)) => {
                l.issue(&format!("{path}.parent"), format!("“{}” is in more than {MOST_INSIDE} others.", o.name));
                fine.set(false);
            }
            Some(Chain::Round) => {
                l.issue(&format!("{path}.parent"), format!("“{}” would be inside itself.", o.name));
                fine.set(false);
            }
            None => {}
        }
        if matches!(groups_in_groups.get(o.id.as_str()), Some(Chain::To(_, deep)) if *deep > MOST_INSIDE) {
            l.issue(&format!("{path}.groupParent"), format!("“{}” is in more than {MOST_INSIDE} others.", o.name));
            fine.set(false);
        }
        let outer = top.parent.as_ref().and_then(|p| find(p));
        let (field, said) = if deployed { ("environment", &top.environment) } else { ("domain", &top.domain) };
        let domain = match (&outer, said) {
            (Some(p), _) if is_place(p) => Some(p.clone()),
            (Some(p), _) => m.objects.get(p).map(|o| o.domain.clone()),
            (None, Some(d)) => need(&mut l, field, d).filter(is_place),
            (None, None) => if deployed { usual_place.clone() } else { usual.clone() },
        };
        let Some(domain) = domain else {
            if fine.get() {
                l.issue(&format!("{path}.{field}"), format!("It has to say which {field} it's in."));
            }
            continue;
        };
        if o.domain.as_ref().and_then(|d| find(d)).is_some_and(|d| d != domain) {
            l.issue(&format!("{path}.domain"), "This is another domain than that of what it's in.".into());
            continue;
        }
        let parent = match parent.filter(|p| !is_place(p)) {
            Some(p) => Some(p),
            None if deployed => Some(domain.clone()),
            None => root_of(&domain),
        };
        if !fine.get() {
            continue;
        }
        let external = o.external_id.clone().or(Some(o.id.clone()));
        match there.get(&id) {
            Some(x) => {
                // a new one gets it like this too, so that reading the same again changes nothing
                let name = o.name.split_whitespace().collect::<Vec<_>>().join(" ");
                let f = json!({
                    "name": name, "kind": o.kind, "external": o.external, "status": o.status, "caption": o.caption,
                    "description": o.description, "tags": tags, "technologies": technologies, "teams": teams, "groups": groups,
                    "groupParent": group_parent, "subtype": o.subtype, "of": of, "count": o.count,
                });
                let was = serde_json::to_value(&**x).unwrap_or_default();
                let mut keys: Vec<String> = keys.iter().map(|k| if k == "type" { "kind".into() } else { k.clone() }).collect();
                let keys_said = keys.clone();
                // the name of an instance is that of what it's of
                keys.retain(|k| f.get(k).is_some() && !(k == "name" && o.kind == ObjectKind::Instance));
                let changes = pick(&f, &keys, |k| was.get(k).cloned().unwrap_or_else(|| usual_of(&f[k])));
                let changes = with_links(changes, &keys_said, &o.links, &x.links, new_id);
                let mut note = |message: String| out.notes.push(Issue { path: path.clone(), line: lines.of(path), message, ..Default::default() });
                if c4.is_some() && known == Known::Update && changes.contains_key("name") {
                    note(format!("“{}” is {} here already, which gets this name. If it's something else, give it another name to refer to it by.", o.id, x.name));
                }
                if known == Known::Update && changes.contains_key("kind") {
                    note(format!("“{}” is {} here already, and becomes {}.", x.name, super::a(x.kind).to_lowercase(), super::a(o.kind).to_lowercase()));
                }
                if known == Known::Update && o.parent.is_some() && x.parent != parent {
                    // it can be another thing that only has the same id
                    let now = x.parent.as_ref().map(|p| m.path_of(p)).filter(|p| !p.is_empty()).unwrap_or_else(|| m.name_of(Kind::Domain, &x.domain));
                    let to = o.parent.as_deref().and_then(|p| by_handle.get(p)).map(|p| p.name.clone()).or_else(|| parent.as_ref().map(|p| m.path_of(p))).unwrap_or_default();
                    note(format!("“{}” ({}) is in {now} here, and moves to {to} with all that's in it. If it's something else, give it another id.", x.name, o.id));
                }
                let mut act = act_on(&mut commands, Kind::Object, &id, changes, known);
                if known == Known::Update && o.parent.is_some() && x.parent != parent {
                    commands.extend(parent.map(|p| Command::Move { object: id.clone(), parent: p }));
                    act = Action::Update;
                }
                from.insert(id.clone(), path.clone());
                row(&mut out, path, Kind::Object, &o.name, act);
            }
            None => {
                let n = Object {
                    id: id.clone(),
                    name: o.name.split_whitespace().collect::<Vec<_>>().join(" "),
                    kind: o.kind,
                    subtype: o.subtype,
                    parent,
                    domain,
                    of,
                    count: o.count,
                    external: o.external,
                    status: o.status,
                    caption: o.caption.clone(),
                    description: o.description.clone(),
                    links: links(&o.links, new_id),
                    places: vec![],
                    tags,
                    technologies,
                    icon: None,
                    teams,
                    locked: false,
                    groups,
                    group_parent,
                    external_id: external,
                    handles: vec![],
                    labels: Default::default(),
                    created: 0,
                    updated: 0,
                    extra: Map::new(),
                };
                if o.kind == ObjectKind::Root {
                    l.issue(&format!("{path}.type"), "This isn't a type.".into());
                    continue;
                }
                from.insert(id.clone(), path.clone());
                out.created.push(id);
                commands.push(Command::Put { record: Record::Object(Arc::new(n)) });
                row(&mut out, path, Kind::Object, &o.name, Action::New);
            }
        }
    }
    for (path, c, keys) in &connections {
        if !handle!(l, path, c.id) {
            continue;
        }
        let fine = Cell::new(true);
        let need = |l: &mut Lists, field: &str, s: &str| -> Option<Id> {
            let to = find(s);
            if to.is_none() {
                l.issue(&format!("{path}.{field}"), format!("There's nothing with the id `{s}`."));
                fine.set(false);
            }
            to
        };
        let (a, b) = (need(&mut l, "from", &c.from), need(&mut l, "to", &c.to));
        let via = c.via.as_ref().and_then(|v| need(&mut l, "via", v));
        let tags: Vec<Id> = c.tags.iter().enumerate().filter_map(|(i, t)| need(&mut l, &format!("tags[{i}]"), t)).collect();
        let technologies: Vec<Id> = c.technologies.iter().enumerate().filter_map(|(i, t)| need(&mut l, &format!("technologies[{i}]"), t)).collect();
        let (Some(a), Some(b), true) = (a, b, fine.get()) else { continue };
        let handle = c.external_id.as_deref().unwrap_or(&c.id);
        if !handles.insert(handle) {
            l.issue(&format!("{path}.externalId"), format!("Something else in the file is called `{handle}` too."));
            continue;
        }
        let x = [m.connections.get(&c.id).filter(|_| own), connections_elsewhere.get(handle).copied()].into_iter().flatten().min_by(|a, b| a.id.cmp(&b.id));
        match x {
            Some(x) => {
                let f = json!({
                    "name": c.name, "from": a, "to": b, "via": via, "direction": c.direction, "relation": c.relation, "status": c.status,
                    "description": c.description, "tags": tags, "technologies": technologies,
                });
                let was = serde_json::to_value(&**x).unwrap_or_default();
                let known_keys: Vec<String> = keys.iter().filter(|k| f.get(k.as_str()).is_some()).cloned().collect();
                let changes = pick(&f, &known_keys, |k| was.get(k).cloned().unwrap_or_else(|| usual_of(&f[k])));
                let changes = with_links(changes, keys, &c.links, &x.links, new_id);
                let act = act_on(&mut commands, Kind::Connection, &x.id, changes, known);
                from.insert(x.id.clone(), path.clone());
                row(&mut out, path, Kind::Connection, &c.name, act);
            }
            None => {
                let id = new_id();
                from.insert(id.clone(), path.clone());
                let n = Connection {
                    id,
                    name: c.name.clone(),
                    from: a,
                    to: b,
                    via,
                    direction: c.direction,
                    relation: c.relation,
                    status: c.status,
                    description: c.description.clone(),
                    links: links(&c.links, new_id),
                    tags,
                    technologies,
                    external_id: c.external_id.clone().or(Some(c.id.clone())),
                    ..Default::default()
                };
                commands.push(Command::Put { record: Record::Connection(Arc::new(n)) });
                row(&mut out, path, Kind::Connection, &c.name, Action::New);
            }
        }
    }
    // a tag is found as an object is
    let tag = |s: &str| ids.get(s).cloned().or_else(|| m.tags.get(s).filter(|_| own).map(|t| t.id.clone()));
    let mut rows: Vec<(String, Kind, Id, String, Vec<String>, super::exchange_written::Read)> = vec![];
    rows.extend(l.rows::<super::XContract>("contracts").into_iter().map(|(p, x, k)| { let f = x.fields(&find); (p, Kind::Contract, x.id, x.name, k, f) }));
    rows.extend(l.rows::<super::XChannel>("channels").into_iter().map(|(p, x, k)| { let f = x.fields(&find); (p, Kind::Channel, x.id, x.name, k, f) }));
    rows.extend(l.rows::<super::XDocument>("documents").into_iter().map(|(p, x, k)| { let f = x.fields(m, &tag, &find); (p, Kind::Document, x.id, x.title, k, f) }));
    let mut new_ids: HashMap<Id, Id> = HashMap::new();
    for (path, kind, id, name, keys, fields) in rows {
        if id.is_empty() || ids.contains_key(&id) || new_ids.contains_key(&id) {
            l.issue(&format!("{path}.id"), format!("The id `{id}` is there twice, or is empty."));
            continue;
        }
        let mut f = match fields {
            Ok(f) => f,
            Err((field, why)) => {
                l.issue(&format!("{path}.{field}"), why);
                continue;
            }
        };
        // the one of this project, or else one of the same kind that's called the same
        let same = |k: Kind| m.records_named(k, &name);
        let there = m.get(kind, &id).filter(|_| own).or_else(|| same(kind));
        let act = match there {
            Some(x) => {
                new_ids.insert(id, x.id().into());
                super::exchange_written::as_it_was(&x, &mut f);
                let was = serde_json::to_value(&x).ok().and_then(|v| v.as_object()?.values().next().cloned()).unwrap_or_default();
                let known_keys: Vec<String> = keys.iter().map(|k| if k == "type" { "kind".to_string() } else { k.clone() }).collect();
                let changes = pick(&f, &known_keys, |k| was.get(k).cloned().unwrap_or_else(|| usual_of(&f[k])));
                from.insert(x.id().into(), path.clone());
                act_on(&mut commands, kind, x.id(), changes, known)
            }
            None => {
                let new = new_id();
                new_ids.insert(id, new.clone());
                from.insert(new.clone(), path.clone());
                match super::exchange_written::record(kind, &new, f) {
                    Some(record) => commands.push(Command::Put { record }),
                    None => l.issue(&path, "This can't be read.".into()),
                }
                Action::New
            }
        };
        row(&mut out, &path, kind, &name, act);
    }
    let all_ids: HashMap<Id, Id> = ids.iter().map(|(a, b)| (a.clone(), b.clone())).chain(new_ids).collect();
    super::exchange_written::renamed(&mut commands, &all_ids, m);
    // addresses that would do something else than open a page or a file
    for (path, o, _) in &objects {
        for (i, x) in o.links.iter().enumerate().filter(|(_, x)| !is_plain_link(&x.url)) {
            l.issue(&format!("{path}.links[{i}].url"), format!("`{}` can't be a link.", x.url.chars().take(60).collect::<String>()));
        }
    }
    for (path, c, _) in &connections {
        for (i, x) in c.links.iter().enumerate().filter(|(_, x)| !is_plain_link(&x.url)) {
            l.issue(&format!("{path}.links[{i}].url"), format!("`{}` can't be a link.", x.url.chars().take(60).collect::<String>()));
        }
    }
    // the rest is as for any other change
    if l.issues.is_empty() {
        // what's drawn goes along where it can
        let p = super::plan(m, commands, time);
        for e in p.blocked {
            let at = from.get(&e.id).cloned().unwrap_or_default();
            let field = match e.field.as_str() {
                "" => at.clone(),
                "kind" => format!("{at}.type"),
                f => format!("{at}.{f}"),
            };
            l.issue(if at.is_empty() { "" } else { &field }, e.message);
        }
        (commands, out.effects) = (p.commands, p.effects);
        if let (Some(views), true, Ok(after)) = (c4, l.issues.is_empty(), super::tried(m, &commands, time)) {
            let told = super::views_told(&after, &views);
            out.views = views;
            for (i, (name, new)) in told.into_iter().enumerate() {
                let action = new.map_or(Action::Keep, |n| if n { Action::New } else { Action::Update });
                out.rows.push(Row { path: format!("diagrams[{i}]"), kind: Kind::Diagram, name, action });
            }
        }
    }
    out.issues = l.issues;
    out.commands = if out.issues.is_empty() { commands } else { vec![] };
    out
}

/// Where a way up ends.
enum Chain<'a> {
    /// With the last one, and how many are on the way.
    To(&'a XObject, usize),
    Round,
}

/// What each object ends up in, each step looked at once, however long the ways are.
fn chains<'a>(all: &'a [(String, XObject, Vec<String>)], by_handle: &HashMap<&'a str, &'a XObject>, up: impl Fn(&'a XObject) -> Option<&'a str>) -> HashMap<&'a str, Chain<'a>> {
    let mut out: HashMap<&str, Chain> = HashMap::new();
    for (_, o, _) in all {
        let (mut way, mut on, mut now) = (vec![], HashSet::new(), o);
        let end = loop {
            match out.get(now.id.as_str()) {
                Some(Chain::To(t, n)) => break Some((*t, *n)),
                Some(Chain::Round) => break None,
                None if !on.insert(now.id.as_str()) => break None,
                None => way.push(now),
            }
            match up(now).and_then(|p| by_handle.get(p)) {
                Some(p) => now = p,
                None => {
                    way.pop();
                    out.insert(&now.id, Chain::To(now, 0));
                    break Some((now, 0));
                }
            }
        };
        for (i, x) in way.into_iter().rev().enumerate() {
            out.insert(&x.id, end.map_or(Chain::Round, |(t, n)| Chain::To(t, n + 1 + i)));
        }
    }
    out
}

fn links(all: &[super::XLink], new_id: &mut dyn FnMut() -> Id) -> Vec<Link> {
    all.iter().map(|x| Link { id: new_id(), name: x.name.clone(), url: x.url.clone(), extra: Map::new() }).collect()
}

/// Adds the links to what's changed, if the file says any and they're others than those that are there.
fn with_links(mut f: Map<String, Value>, said: &[String], now: &[super::exchange::XLink], was: &[Link], new_id: &mut dyn FnMut() -> Id) -> Map<String, Value> {
    let is = |was: &[super::exchange::XLink]| now.len() == was.len() && now.iter().zip(was).all(|(a, b)| (&a.name, &a.url) == (&b.name, &b.url));
    let all: Vec<_> = was.iter().map(|l| super::exchange::XLink { name: l.name.clone(), url: l.url.clone() }).collect();
    // the same goes for links that were left out of an export
    let same = is(&all) || is(&super::exchange::shared_links(was));
    if !same && said.iter().any(|k| k == "links") {
        f.insert("links".into(), serde_json::to_value(links(now, new_id)).expect("plain data"));
    }
    f
}

/// Whether an address is one that people open: a page, a mail or a file.
pub fn is_plain_link(url: &str) -> bool {
    super::links::target(url) != super::links::Target::Refused
}

/// What a field has when it isn't written.
fn usual_of(v: &Value) -> Value {
    match v {
        Value::String(s) if ["live", "future", "deprecated", "removed"].contains(&s.as_str()) => json!("live"),
        Value::String(s) if ["outgoing", "none", "both"].contains(&s.as_str()) => json!("outgoing"),
        Value::String(_) => json!(""),
        Value::Array(_) => json!([]),
        Value::Bool(_) => json!(false),
        _ => Value::Null,
    }
}

/// The fields that the file has and that differ from what's there.
fn pick(now: &Value, keys: &[String], was: impl Fn(&str) -> Value) -> Map<String, Value> {
    let fields = now.as_object().into_iter().flatten().filter(|(k, _)| keys.iter().any(|x| x == *k));
    // a text that comes back from an export without what's private is the one that's there
    let same = |a: &Value, b: &Value| a == b || matches!((a, b), (Value::String(a), Value::String(b)) if super::redacted(a) == *b || super::redacted_source(a) == *b);
    fields.filter(|(k, v)| !same(&was(k), v)).map(|(k, v)| (k.clone(), v.clone())).collect()
}

fn act_on(commands: &mut Vec<Command>, kind: Kind, id: &str, changes: Map<String, Value>, known: Known) -> Action {
    if changes.is_empty() || known == Known::Keep {
        return Action::Keep;
    }
    commands.push(Command::Patch { kind, id: id.into(), fields: changes });
    Action::Update
}
