//! Puts a draft together with what became of the model since. Every field is looked at by itself: what only one side changed
//! is kept, and where both did, the user says whose it is. Nothing is decided for them.

use super::{Change, Code, Decision, Draft, Error, Id, Kind, Model, Record, history, is_open};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Side {
    Draft,
    /// What's there now. For something that the draft adds, that's to leave it out.
    Latest,
}

/// Where two sides meet: a record, and the way to a field of it. An empty way is the whole record.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Spot {
    pub kind: Kind,
    pub id: Id,
    pub field: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Clash {
    /// Both changed it. Has what it was, what the draft has and what there is now.
    Both { base: Option<Value>, draft: Option<Value>, latest: Option<Value> },
    /// The draft changed something that's been deleted since.
    Gone,
    /// The draft deletes something that's been changed since.
    Deletes,
    /// It can't be there as it is, such as inside of something that's gone, or a new text of what was decided meanwhile. It
    /// can only be left out.
    Invalid(Error),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Conflict {
    pub at: Spot,
    pub name: String,
    pub clash: Clash,
    pub choice: Option<Side>,
}

#[derive(Clone, Debug, Default)]
pub struct Merged {
    pub model: Model,
    pub conflicts: Vec<Conflict>,
}

impl Merged {
    /// Whether nothing is left to be decided.
    pub fn is_ready(&self) -> bool {
        self.conflicts.iter().all(|c| c.choice.is_some())
    }
}

pub type Choices = BTreeMap<Spot, Side>;

fn inner(r: &Record) -> Map<String, Value> {
    let v = serde_json::to_value(r).expect("records are plain data");
    v.as_object().and_then(|o| o.values().next()?.as_object().cloned()).unwrap_or_default()
}

/// Fields where the order means nothing, so both sides can add and take away.
const SETS: [&str; 9] = ["tags", "technologies", "teams", "groups", "objects", "diagrams", "decisions", "drafts", "transitions"];
/// Fields that hold things by their id.
const MAPS: [&str; 3] = ["placements", "edges", "landings"];
/// Lists of what's drawn, where each thing has an id.
const DRAWN: [&str; 2] = ["drawing", "under"];
/// They say when something was done, or what was in view, which isn't a change.
const QUIET: [&str; 3] = ["updated", "created", "camera"];

struct Fields<'a> {
    kind: Kind,
    id: &'a str,
    choices: &'a Choices,
    conflicts: Vec<(Spot, Clash, Option<Side>)>,
}

impl Fields<'_> {
    fn both(&mut self, path: String, base: Option<&Value>, draft: Option<&Value>, latest: Option<&Value>) -> Option<Value> {
        let at = Spot { kind: self.kind, id: self.id.into(), field: path };
        let choice = self.choices.get(&at).copied();
        self.conflicts.push((at, Clash::Both { base: base.cloned(), draft: draft.cloned(), latest: latest.cloned() }, choice));
        if choice == Some(Side::Draft) { draft.cloned() } else { latest.cloned() }
    }

    /// Two people can draw on the same diagram, as long as it's not the same thing they change.
    fn drawn(&mut self, at: &str, base: Option<&Value>, draft: Option<&Value>, latest: Option<&Value>) -> Value {
        let list = |v: Option<&Value>| v.and_then(Value::as_array).cloned().unwrap_or_default();
        let id = |v: &Value| v.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
        let by = |v: Option<&Value>| list(v).into_iter().map(|e| (id(&e), e)).collect::<Map<String, Value>>();
        let mut all = self.all(at, &by(base), &by(draft), &by(latest), 0);
        let order: Vec<String> = list(latest).iter().chain(&list(draft)).map(id).collect();
        Value::Array(order.iter().filter_map(|i| all.remove(i)).collect())
    }

    /// One field after the other. `deep` is how many levels of names are fields as well.
    fn all(&mut self, at: &str, base: &Map<String, Value>, draft: &Map<String, Value>, latest: &Map<String, Value>, deep: usize) -> Map<String, Value> {
        let keys: BTreeSet<&String> = base.keys().chain(draft.keys()).chain(latest.keys()).collect();
        let mut out = Map::new();
        for k in keys {
            let (b, d, l) = (base.get(k), draft.get(k), latest.get(k));
            let path = if at.is_empty() { k.clone() } else { format!("{at}.{k}") };
            let of = match () {
                _ if at.is_empty() && QUIET.contains(&k.as_str()) => l.or(d).cloned(),
                _ if d == b || d == l => l.cloned(),
                _ if l == b => d.cloned(),
                _ if at.is_empty() && SETS.contains(&k.as_str()) => Some(sets(b, d, l)),
                _ if at.is_empty() && DRAWN.contains(&k.as_str()) => Some(self.drawn(&path, b, d, l)),
                _ if deep > 0 || at.is_empty() && MAPS.contains(&k.as_str()) => match (d, l) {
                    (Some(Value::Object(d)), Some(Value::Object(l))) => {
                        let none = Map::new();
                        let b = b.and_then(Value::as_object).unwrap_or(&none);
                        let deep = if at.is_empty() { 2 } else { deep - 1 };
                        Some(Value::Object(self.all(&path, b, d, l, deep)))
                    }
                    _ => self.both(path, b, d, l),
                },
                _ => self.both(path, b, d, l),
            };
            if let Some(v) = of {
                out.insert(k.clone(), v);
            }
        }
        out
    }
}

/// What's there now, without what the draft took away and with what it added.
fn sets(base: Option<&Value>, draft: Option<&Value>, latest: Option<&Value>) -> Value {
    let list = |v: Option<&Value>| v.and_then(Value::as_array).cloned().unwrap_or_default();
    let (b, d, l) = (list(base), list(draft), list(latest));
    let mut out: Vec<Value> = l.into_iter().filter(|v| d.contains(v) || !b.contains(v)).collect();
    for v in d.into_iter().filter(|v| !b.contains(v)) {
        if !out.contains(&v) {
            out.push(v);
        }
    }
    Value::Array(out)
}

/// What the model would be with a draft in it. What isn't decided yet stays as it is now, and is among the conflicts.
pub fn merge(d: &Draft, latest: &Model, choices: &Choices) -> Merged {
    let mut out = latest.clone();
    let mut conflicts: Vec<Conflict> = vec![];
    let name = |k: Kind, id: &str| [&d.model, latest, &*d.base].iter().find_map(|m| Some(m.title(&m.get(k, id)?))).unwrap_or_default();
    let changes: Vec<Change> = history::diff(&d.base, &d.model).changes;
    let mut touched: BTreeSet<(Kind, Id)> = BTreeSet::new();
    for c in &changes {
        let whole = Spot { kind: c.kind, id: c.id.clone(), field: String::new() };
        let choice = choices.get(&whole).copied();
        let now = latest.get(c.kind, &c.id);
        let mut say = |clash: Clash| conflicts.push(Conflict { at: whole.clone(), name: name(c.kind, &c.id), clash, choice });
        // what was decided since stays as it was written then
        if let Some(e) = now.as_ref().and_then(|l| decided_since(c, l)) {
            say(Clash::Invalid(e));
            continue;
        }
        let new = match (&c.before, &c.after, &now) {
            (None, Some(_), _) if choice == Some(Side::Latest) => {
                // it was left out as it couldn't be there, which is found out again below
                touched.insert((c.kind, c.id.clone()));
                continue;
            }
            (None, Some(r), None) => Some(r.clone()),
            (Some(_), None, None) | (None, None, _) => continue,
            (Some(b), None, Some(l)) => {
                if same(b, l) {
                    None
                } else {
                    say(Clash::Deletes);
                    if choice != Some(Side::Draft) {
                        continue;
                    }
                    None
                }
            }
            (Some(b), Some(r), None) => {
                if same(b, r) {
                    continue;
                }
                say(Clash::Gone);
                if choice != Some(Side::Draft) {
                    continue;
                }
                Some(r.clone())
            }
            (b, Some(r), Some(l)) => {
                let mut f = Fields { kind: c.kind, id: &c.id, choices, conflicts: vec![] };
                let base = b.as_ref().map(inner).unwrap_or_default();
                let fields = f.all("", &base, &inner(r), &inner(l), 0);
                conflicts.extend(f.conflicts.into_iter().map(|(at, clash, choice)| Conflict { at, name: name(c.kind, &c.id), clash, choice }));
                let mut v = Map::new();
                v.insert(history::kind_id(c.kind), Value::Object(fields));
                // two sides that are fine by themselves can't make something that isn't one of these
                Some(serde_json::from_value(Value::Object(v)).unwrap_or_else(|_| l.clone()))
            }
        };
        touched.insert((c.kind, c.id.clone()));
        let done = out.set(c.kind, &c.id, new);
        debug_assert!(done);
    }
    renumber(&d.base, latest, &mut out);
    // what refers to something that's gone, or has a name that's taken by now
    let known = latest.problems();
    for e in out.problems().into_iter().chain(out.dangling()).filter(|e| !known.contains(e) && !latest.dangling().contains(e)) {
        let Some(kind) = Kind::ALL.iter().copied().find(|k| out.get(*k, &e.id).is_some()) else { continue };
        let at = Spot { kind, id: e.id.clone(), field: String::new() };
        if !conflicts.iter().any(|c| c.at == at && matches!(c.clash, Clash::Invalid(_))) {
            conflicts.push(Conflict { name: name(kind, &e.id), at, clash: Clash::Invalid(e), choice: None });
        }
    }
    // those that were left out are shown as decided
    for c in changes.iter().filter(|c| c.before.is_none() && choices.get(&Spot { kind: c.kind, id: c.id.clone(), field: String::new() }) == Some(&Side::Latest)) {
        let e = Error { code: Code::NotFound, message: String::new(), id: c.id.clone(), field: String::new() };
        let at = Spot { kind: c.kind, id: c.id.clone(), field: String::new() };
        conflicts.push(Conflict { name: name(c.kind, &c.id), at, clash: Clash::Invalid(e), choice: Some(Side::Latest) });
    }
    Merged { model: out, conflicts }
}

/// Why a draft can't change a decision that was accepted after the draft was started.
fn decided_since(c: &Change, latest: &Record) -> Option<Error> {
    let (Some(Record::Decision(b)), Record::Decision(l)) = (&c.before, latest) else { return None };
    if is_open(l) || !is_open(b) || c.after.as_ref().is_some_and(|a| same(a, latest)) {
        return None;
    }
    Some(Error { code: Code::ReadOnly, message: format!("“{}” was decided meanwhile, so it stays as it's written.", l.title), id: l.id.clone(), field: String::new() })
}

/// Decisions of a draft get the next numbers if theirs were given to others since.
fn renumber(base: &Model, latest: &Model, out: &mut Model) {
    let new = |d: &&Arc<Decision>| !latest.decisions.contains_key(&d.id) && !base.decisions.contains_key(&d.id);
    let mut added: Vec<(u32, Id)> = out.decisions.values().filter(new).map(|d| (d.number, d.id.clone())).collect();
    added.sort();
    if !added.iter().any(|(n, _)| latest.decisions.values().any(|l| l.number == *n)) {
        return;
    }
    let last = latest.decisions.values().map(|d| d.number).max().unwrap_or(0);
    for ((_, id), n) in added.into_iter().zip(last + 1..) {
        Arc::make_mut(out.decisions.get_mut(&id).expect("just seen")).number = n;
    }
}

/// Whether two states of a record differ in more than when they were changed.
fn same(a: &Record, b: &Record) -> bool {
    let without = |r: &Record| {
        let mut m = inner(r);
        QUIET.iter().for_each(|k| drop(m.remove(*k)));
        m
    };
    a == b || without(a) == without(b)
}
