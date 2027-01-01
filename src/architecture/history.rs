//! What was done to a project, what differs between two models, and going back. Entries are only ever added: undoing
//! something is one more of them.

use super::{Change, ChangeSet, FieldChange, Id, JournalEntry, Kind, Model, ObjectKind, Record, Subject, exchange, flows, plain_name};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// How many fields an entry tells of. A large import would else fill the file.
const MOST_CHANGES: usize = 400;
/// Values longer than this, as JSON, are only said to have changed.
const LONGEST: usize = 700;

pub fn kind_id(k: Kind) -> String {
    serde_json::to_value(k).ok().and_then(|v| v.as_str().map(Into::into)).unwrap_or_default()
}

pub fn kind_from(s: &str) -> Option<Kind> {
    serde_json::from_value(json!(s)).ok()
}

/// The records that differ from one model to another, as the change that would lead there.
pub fn diff(from: &Model, to: &Model) -> ChangeSet {
    ChangeSet { revision: 0, changes: from.changed_in(to) }
}

fn inner(r: &Record) -> Map<String, Value> {
    match serde_json::to_value(r) {
        Ok(Value::Object(o)) => o.into_iter().next().and_then(|(_, v)| if let Value::Object(v) = v { Some(v) } else { None }).unwrap_or_default(),
        _ => Map::new(),
    }
}

/// The name that something has or had, whatever it is.
pub fn name_in(m: &Model, id: &str) -> Option<String> {
    Kind::ALL.iter().find_map(|k| Some(m.title(&m.get(*k, id)?)))
}

/// Fields that only change along with others.
const QUIET: [&str; 3] = ["updated", "created", "camera"];
/// Fields that hold ids, which mean nothing to people once what they're of is gone.
const IDS: [&str; 23] = [
    "of", "environment", "parent", "domain", "tags", "technologies", "teams", "groups", "groupParent", "icon", "from", "to", "via", "scope", "group", "diagram", "objects",
    "diagrams", "decisions", "providers", "consumers", "producers", "object",
];

struct Teller<'a> {
    before: &'a Model,
    after: &'a Model,
}

impl Teller<'_> {
    /// Where something is in the code, with the name of the repository.
    fn place(&self, p: &super::code::Place) -> String {
        let r = [self.after, self.before].iter().find_map(|m| m.landscape.code.repositories.get(&p.repository)).map(|r| r.name.clone()).unwrap_or_default();
        format!("{r} {}", p.told()).trim().to_string()
    }

    fn said(&self, field: &str, v: &Value) -> Option<Value> {
        let name = |id: &str| name_in(self.after, id).or_else(|| name_in(self.before, id)).map_or_else(|| id.into(), |n| exchange::without_secrets(&n));
        let v = match v {
            Value::String(s) if IDS.contains(&field) => json!(name(s)),
            Value::Array(l) if IDS.contains(&field) => l.iter().map(|i| i.as_str().map_or(i.clone(), |i| json!(name(i)))).collect(),
            v => clean(v),
        };
        (v.to_string().len() <= LONGEST).then_some(v)
    }

    fn fields(&self, a: &Map<String, Value>, b: &Map<String, Value>, at: &str, out: &mut Vec<(String, Option<Value>, Option<Value>)>) {
        let keys: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
        for k in keys.into_iter().filter(|k| !QUIET.contains(&k.as_str()) && a.get(*k) != b.get(*k)) {
            let path = if at.is_empty() { k.clone() } else { format!("{at}.{k}") };
            let none = Map::new();
            let map = |v: Option<&'_ Value>| v.and_then(Value::as_object).cloned().unwrap_or(none.clone());
            match k.as_str() {
                // each thing on a diagram by itself, with only what changed of it
                "placements" | "edges" if at.is_empty() => {
                    let (a, b) = (map(a.get(k)), map(b.get(k)));
                    let ids: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
                    for id in ids.into_iter().filter(|i| a.get(*i) != b.get(*i)) {
                        let part = |v: Option<&Value>, other: Option<&Value>| {
                            let (v, other) = (v?.as_object()?, other.and_then(Value::as_object));
                            let some = v.iter().filter(|(k, v)| other.is_none_or(|o| o.get(*k) != Some(v)) && *k != "id");
                            Some(Value::Object(some.map(|(k, v)| (k.clone(), if other.is_none() && matches!(k.as_str(), "object" | "connection") { self.said("objects", v).unwrap_or_default() } else { v.clone() })).collect()))
                        };
                        let (x, y) = (a.get(id), b.get(id));
                        out.push((format!("{path}.{id}"), part(x, y).filter(|v| v.to_string().len() <= LONGEST), part(y, x).filter(|v| v.to_string().len() <= LONGEST)));
                    }
                }
                // each limit and each finding by itself, without the ids that it's known again by
                "checks" if at.is_empty() => self.fields(&map(a.get(k)), &map(b.get(k)), &path, out),
                "limits" | "notes" if at == "checks" => {
                    let (a, b) = (map(a.get(k)), map(b.get(k)));
                    let keys: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
                    let brief = |v: Option<&Value>| match v {
                        Some(Value::Object(o)) => {
                            let team = o.get("team").and_then(|t| self.said("teams", &json!([t])));
                            let reason = o.get("left").and_then(|l| self.said("reason", l.get("reason")?));
                            Some(json!([reason, team.and_then(|t| t.get(0).cloned())].into_iter().flatten().collect::<Vec<_>>()))
                        }
                        v => v.cloned(),
                    };
                    for i in keys.into_iter().filter(|i| a.get(*i) != b.get(*i)) {
                        out.push((format!("{path}.{i}"), brief(a.get(i)), brief(b.get(i))));
                    }
                }
                // each file by its name, as its id says nothing
                "attachments" if at.is_empty() => {
                    let (a, b) = (map(a.get(k)), map(b.get(k)));
                    let ids: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
                    let name = |v: Option<&Value>| v.and_then(|v| self.said("name", v.get("name")?));
                    out.extend(ids.into_iter().filter(|i| a.get(*i) != b.get(*i)).map(|i| (format!("{path}.{i}"), name(a.get(i)), name(b.get(i)))));
                }
                "servers" if at.is_empty() => {
                    let all = |v: Option<&Value>| Some(v?.as_array()?.iter().filter_map(|s| self.said("url", s.get("url")?)).collect::<Value>());
                    out.push((path, all(a.get(k)), all(b.get(k))));
                }
                // each repository, day, folder and rule by itself, with its name and what changed of it
                "code" if at.is_empty() => self.fields(&map(a.get(k)), &map(b.get(k)), &path, out),
                "repositories" | "days" | "passed" | "rules" if at == "code" || at.is_empty() => {
                    let (a, b) = (map(a.get(k)), map(b.get(k)));
                    let keys: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
                    for i in keys.into_iter().filter(|i| a.get(*i) != b.get(*i)) {
                        let (x, y) = (a.get(i), b.get(i));
                        let brief = |v: Option<&Value>, other: Option<&Value>| {
                            let (o, other) = (v?.as_object()?, other.and_then(Value::as_object));
                            let name = o.get("name").and_then(Value::as_str).unwrap_or(if k == "days" { i } else { i.split_once(':').map_or(i, |p| p.1) });
                            let changed = o.iter().filter(|(k, v)| *k != "name" && *k != "order" && other.is_none_or(|x| x.get(*k) != Some(v))).filter(|(_, v)| k != "rules" || other.is_some() && !v.is_object());
                            let told: Vec<String> = changed.map(|(k, v)| format!("{k} {}", v.as_str().map_or_else(|| v.to_string(), Into::into))).collect();
                            let text = if told.is_empty() { name.to_string() } else { format!("{name}: {}", told.join(", ")) };
                            self.said("text", &json!(text))
                        };
                        out.push((format!("{path}.{i}"), brief(x, y), brief(y, x)));
                    }
                }
                // each thing that runs by itself, with what it is or why it's left out
                "ties" if at.is_empty() => {
                    let (a, b) = (map(a.get(k)), map(b.get(k)));
                    let keys: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
                    let brief = |v: Option<&Value>| v.and_then(|v| v.get("of").map(|o| self.said("of", o)).or_else(|| v.get("left").map(|l| self.said("reason", l))).flatten());
                    out.extend(keys.into_iter().filter(|i| a.get(*i) != b.get(*i)).map(|i| (format!("{path}.{i}"), brief(a.get(i)), brief(b.get(i)))));
                }
                "places" => {
                    let l = |v: Option<&Value>| {
                        let all: Vec<super::code::Place> = serde_json::from_value(v?.clone()).ok()?;
                        self.said("text", &json!(all.iter().map(|p| self.place(p)).collect::<Vec<_>>()))
                    };
                    out.push((path, l(a.get(k)), l(b.get(k))));
                }
                "drawing" | "under" | "steps" | "points" => {
                    let count = |v: Option<&Value>| Some(json!(v.and_then(Value::as_array).map_or(0, Vec::len)));
                    out.push((path, count(a.get(k)), count(b.get(k))));
                }
                _ => out.push((path, a.get(k).and_then(|v| self.said(k, v)), b.get(k).and_then(|v| self.said(k, v)))),
            }
        }
    }
}

/// Without anything that looks like a key or a password. What's deleted from the model mustn't live on in here.
fn clean(v: &Value) -> Value {
    match v {
        Value::String(s) => json!(exchange::without_secrets(s)),
        Value::Array(l) => l.iter().map(clean).collect(),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (k.clone(), clean(v))).collect()),
        v => v.clone(),
    }
}

fn subject(m: &Model, k: Kind, r: &Record) -> Subject {
    Subject { kind: kind_id(k), id: r.id().into(), name: exchange::without_secrets(&m.title(r)), extra: Map::new() }
}

/// What changed, field by field.
pub fn told(before: &Model, after: &Model, set: &ChangeSet) -> Vec<FieldChange> {
    let t = Teller { before, after };
    let mut out = vec![];
    for c in &set.changes {
        let (m, r) = match (&c.before, &c.after) {
            (_, Some(r)) => (after, r),
            (Some(r), None) => (before, r),
            _ => continue,
        };
        let s = subject(m, c.kind, r);
        let whole = |r: &Option<Record>| r.as_ref().map(|_| json!(s.name));
        if c.before.is_none() || c.after.is_none() {
            out.push(FieldChange { subject: s.clone(), before: whole(&c.before), after: whole(&c.after), ..Default::default() });
            continue;
        }
        let mut fields = vec![];
        t.fields(&c.before.as_ref().map(inner).unwrap_or_default(), &c.after.as_ref().map(inner).unwrap_or_default(), "", &mut fields);
        // the name of an instance only follows that of what it's of
        if matches!(r, Record::Object(o) if o.kind == ObjectKind::Instance) {
            fields.retain(|f| f.0 != "name");
        }
        // what it is on the diagram, as the id of a place says nothing
        let what = |field: &str| {
            let id = field.strip_prefix("placements.").or(field.strip_prefix("edges."))?;
            let of = |r: &Option<Record>| match r {
                Some(Record::Diagram(d)) => d.placements.get(id).map(|p| p.object.clone()).or_else(|| d.edges.get(id).map(|e| e.connection.clone())),
                _ => None,
            };
            let of = of(&c.after).or_else(|| of(&c.before))?;
            name_in(after, &of).or_else(|| name_in(before, &of)).map(|n| [("of".to_string(), json!(exchange::without_secrets(&n)))].into_iter().collect())
        };
        out.extend(fields.into_iter().map(|(field, before, after)| FieldChange { extra: what(&field).unwrap_or_default(), subject: s.clone(), field, before, after }));
    }
    out
}

/// What an entry says besides its changes.
pub struct Deed<'a> {
    pub author: &'a str,
    pub time: i64,
    pub revision: u64,
    /// Nothing to have it go by what changed.
    pub op: &'a str,
    pub label: &'a str,
}

pub fn entry(before: &Model, after: &Model, set: &ChangeSet, d: Deed, new_id: Id) -> JournalEntry {
    let mut changes = told(before, after, set);
    let all = changes.len();
    changes.truncate(MOST_CHANGES);
    let op = match d.op {
        "" if set.changes.iter().all(|c| c.before.is_none()) => "create",
        "" if set.changes.iter().all(|c| c.after.is_none()) => "delete",
        "" => "edit",
        o => o,
    };
    // what it's mostly about: something of the model rather than of a diagram, and what's named rather than what follows
    let first = set.changes.iter().min_by_key(|c| {
        let name = c.after.as_ref().map(|r| after.title(r)).or(c.before.as_ref().map(|r| before.title(r))).unwrap_or_default();
        let named = !name.is_empty() && plain_name(d.label).contains(&plain_name(&name));
        (!named, matches!(c.kind, Kind::Diagram | Kind::Landscape))
    });
    let subject = first.and_then(|c| match (&c.before, &c.after) {
        (_, Some(r)) => Some(subject(after, c.kind, r)),
        (Some(r), _) => Some(subject(before, c.kind, r)),
        _ => None,
    });
    let mut extra = Map::new();
    if all > changes.len() {
        extra.insert("more".into(), json!(all - changes.len()));
    }
    JournalEntry { id: new_id, time: d.time, author: d.author.into(), revision: d.revision, op: op.into(), subject, detail: exchange::without_secrets(d.label), changes, extra }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum How {
    Added,
    Changed,
    Removed,
}

/// One record that's another in two models, for lists.
#[derive(Clone, Debug, PartialEq)]
pub struct Difference {
    pub kind: Kind,
    pub id: Id,
    pub name: String,
    pub how: How,
    pub fields: Vec<FieldChange>,
}

/// What differs from one model to another, with the most important first. Records of which only the time differs are left out.
pub fn differences(from: &Model, to: &Model) -> Vec<Difference> {
    let set = diff(from, to);
    let mut by: BTreeMap<(String, Id), Vec<FieldChange>> = BTreeMap::new();
    told(from, to, &set).into_iter().for_each(|f| by.entry((f.subject.kind.clone(), f.subject.id.clone())).or_default().push(f));
    let mut out: Vec<Difference> = set.changes.iter().filter_map(|c: &Change| {
        let fields = by.remove(&(kind_id(c.kind), c.id.clone()))?;
        let how = match (&c.before, &c.after) {
            (None, _) => How::Added,
            (_, None) => How::Removed,
            _ => How::Changed,
        };
        let name = c.after.as_ref().map(|r| to.title(r)).or(c.before.as_ref().map(|r| from.title(r))).unwrap_or_default();
        Some(Difference { kind: c.kind, id: c.id.clone(), name, how, fields })
    }).collect();
    let order = |k: Kind| [Kind::Object, Kind::Connection, Kind::Diagram, Kind::Flow, Kind::Decision, Kind::Contract, Kind::Channel, Kind::Document].iter().position(|x| *x == k).unwrap_or(9);
    out.sort_by_cached_key(|d| (order(d.kind), d.how, plain_name(&d.name), d.id.clone()));
    out
}

/// What two models have in an object and all that's inside it: that itself, connections that go out of it, and what others
/// use as well. To look at only: going back for a part alone would leave the rest with something that it was never made for.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Part {
    pub own: Vec<Difference>,
    /// Connections with only one end in it.
    pub across: Vec<Difference>,
    /// Tags, technologies, teams, and diagrams elsewhere that show some of it.
    pub shared: Vec<Difference>,
}

pub fn part(from: &Model, to: &Model, object: &str) -> Part {
    let inside = |id: &str| from.is_within(id, object) || to.is_within(id, object);
    let mut out = Part::default();
    let used: BTreeSet<Id> = [from, to].iter().flat_map(|m| m.objects.values().filter(|o| inside(&o.id)).flat_map(|o| o.tags.iter().chain(&o.technologies).chain(&o.teams).cloned())).collect();
    for d in differences(from, to) {
        let ends = |m: &Model| m.connections.get(&d.id).map(|c| (inside(&c.from), inside(&c.to)));
        let shows = |m: &Model| m.diagrams.get(&d.id).is_some_and(|x| x.placements.values().any(|p| inside(&p.object)));
        let scope = |m: &Model, id: &str| m.diagrams.get(id).is_some_and(|x| inside(&x.scope));
        match d.kind {
            Kind::Object if inside(&d.id) => out.own.push(d),
            Kind::Connection => match ends(to).or(ends(from)) {
                Some((true, true)) => out.own.push(d),
                Some((false, false)) | None => {}
                _ => out.across.push(d),
            },
            Kind::Diagram if scope(to, &d.id) || scope(from, &d.id) => out.own.push(d),
            Kind::Diagram if shows(to) || shows(from) => out.shared.push(d),
            Kind::Flow if [to, from].iter().any(|m| m.flows.get(&d.id).is_some_and(|f| scope(m, &f.diagram))) => out.own.push(d),
            Kind::Tag | Kind::Technology | Kind::Team if used.contains(&d.id) => out.shared.push(d),
            _ => {}
        }
    }
    out
}

/// The entries that are about a record, or changed it along with others. The latest is first.
pub fn of<'a>(journal: &'a [JournalEntry], kind: Kind, id: &str) -> Vec<&'a JournalEntry> {
    journal.iter().rev().filter(|e| is_about(e, kind, id)).collect()
}

pub fn is_about(e: &JournalEntry, kind: Kind, id: &str) -> bool {
    let is = |s: &Subject| s.id == id && kind_from(&s.kind) == Some(kind);
    e.subject.as_ref().is_some_and(is) || e.changes.iter().any(|c| is(&c.subject))
}

/// The steps of a flow that aren't the same in two models, for showing them.
pub fn changed_steps(from: &Model, to: &Model, flow: &str) -> BTreeSet<Id> {
    let steps = |m: &Model| m.flows.get(flow).map(|f| flows::all(&f.steps).into_iter().map(|s| (s.id.clone(), s.clone())).collect::<BTreeMap<_, _>>()).unwrap_or_default();
    let (a, b) = (steps(from), steps(to));
    b.into_iter().filter(|(id, s)| a.get(id) != Some(s)).map(|s| s.0).collect()
}
