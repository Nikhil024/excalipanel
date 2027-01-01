//! Puts a draft together with what became of the model since. Every field is looked at by itself: what only one side changed
//! is kept, and where both did, the user says whose it is. Nothing is decided for them.
//!
//! What comes out is whole, whatever was chosen so far: something that can't be there next to what the other side did is
//! taken back or out again, and that's a conflict too. So there's always a way to decide all of them.

use super::{Change, Code, Decision, Diagram, Draft, EdgeView, Error, Id, Kind, Level, Model, ObjectKind, Record, history, is_open, plain_name, run};
use serde_json::{Map, Value, json};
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
    /// The draft deletes something that's been changed or used since.
    Deletes,
    /// The draft accepts a decision whose text was changed since. Only one text can be the one that was accepted.
    Accepts,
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
const SETS: [&str; 13] = ["places", "tags", "technologies", "teams", "groups", "objects", "diagrams", "decisions", "drafts", "handles", "providers", "consumers", "producers"];
/// Fields that hold things by their id.
const MAPS: [&str; 9] = ["placements", "edges", "landings", "labels", "checks", "attachments", "code", "rules", "ties"];
/// They say when something was done, or what was in view, which isn't a change.
const QUIET: [&str; 4] = ["updated", "created", "camera", "transitions"];

struct Fields<'a> {
    /// Whether lists are one thing each, and not put together of what both sides did.
    whole: bool,
    kind: Kind,
    /// Whether it's an instance, whose name only follows another.
    follows: bool,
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

    /// Two people can draw on the same diagram, as long as it's not the same thing they change. What's behind the objects
    /// and what's before them is looked at as one list, so that something can go from one to the other.
    fn drawn(&mut self, base: &Map<String, Value>, draft: &Map<String, Value>, latest: &Map<String, Value>, out: &mut Map<String, Value>) {
        type Flat = Vec<(String, bool)>;
        let flat = |m: &Map<String, Value>| -> (Flat, Map<String, Value>) {
            let (mut order, mut all) = (vec![], Map::new());
            for (list, under) in [("under", true), ("drawing", false)] {
                for e in m.get(list).and_then(Value::as_array).into_iter().flatten() {
                    let id = e.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
                    order.push((id.clone(), under));
                    all.insert(id, json!({ "under": under, "element": e }));
                }
            }
            (order, all)
        };
        let ((b, bs), (d, ds), (l, ls)) = (flat(base), flat(draft), flat(latest));
        let mut all = self.all("drawing", &bs, &ds, &ls, 0);
        let only = |a: &Flat, with: &[&Flat]| -> Flat { a.iter().filter(|x| with.iter().all(|w| w.contains(x))).cloned().collect() };
        let moved = |x: &Flat| only(&b, &[x]) != only(x, &[&b]);
        let order = match (moved(&d), moved(&l)) {
            (true, true) if only(&d, &[&b, &l]) != only(&l, &[&b, &d]) => {
                let ids = |x: &Flat| Some(json!(x.iter().map(|i| &i.0).collect::<Vec<_>>()));
                let whose = self.both("drawing".into(), ids(&b).as_ref(), ids(&d).as_ref(), ids(&l).as_ref());
                if whose == ids(&d) { [d, l] } else { [l, d] }
            }
            (true, false) => [d, l],
            _ => [l, d],
        };
        let (mut under, mut drawing) = (vec![], vec![]);
        for (id, _) in order.iter().flatten() {
            let Some(Value::Object(mut e)) = all.remove(id) else { continue };
            let list = if e.get("under") == Some(&json!(true)) { &mut under } else { &mut drawing };
            list.extend(e.remove("element"));
        }
        for (name, list) in [("under", under), ("drawing", drawing)] {
            if !list.is_empty() {
                out.insert(name.into(), Value::Array(list));
            }
        }
    }

    /// One field after the other. `deep` is how many levels of names are fields as well.
    fn all(&mut self, at: &str, base: &Map<String, Value>, draft: &Map<String, Value>, latest: &Map<String, Value>, deep: usize) -> Map<String, Value> {
        let keys: BTreeSet<&String> = base.keys().chain(draft.keys()).chain(latest.keys()).collect();
        let mut out = Map::new();
        let is_diagram = self.kind == Kind::Diagram;
        let drawn = |k: &str| at.is_empty() && is_diagram && matches!(k, "drawing" | "under");
        if keys.iter().any(|k| drawn(k)) {
            self.drawn(base, draft, latest, &mut out);
        }
        for k in keys.into_iter().filter(|k| !drawn(k)) {
            let (b, d, l) = (base.get(k), draft.get(k), latest.get(k));
            let path = if at.is_empty() { k.clone() } else { format!("{at}.{k}") };
            let of = match () {
                _ if at.is_empty() && (QUIET.contains(&k.as_str()) || self.follows && k == "name") => l.or(d).cloned(),
                _ if d == b || d == l => l.cloned(),
                _ if l == b => d.cloned(),
                _ if !self.whole && at.is_empty() && SETS.contains(&k.as_str()) => Some(sets(b, d, l)),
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
    merge_as(d, latest, choices, false)
}

/// The same, where lists can be one thing each.
pub(super) fn merge_as(d: &Draft, latest: &Model, choices: &Choices, whole: bool) -> Merged {
    let changes = history::diff(&d.base, &d.model).changes;
    let mut x = Joining { whole, d, latest, choices, out: latest.clone(), conflicts: vec![], wanted: BTreeSet::new(), touched: BTreeSet::new() };
    for c in &changes {
        x.take(c);
    }
    renumber(&d.base, latest, &mut x.out);
    // each time round something of the draft is taken back, so it ends at how things are now at the latest
    for _ in 0..changes.len() * 4 + 40 {
        let mut wrong = x.out.problems();
        if wrong.is_empty() {
            break;
        }
        // what comes back can be what something else was missing, so that's first
        let first = wrong.iter().position(|e| x.wanted.iter().any(|w| w.1 == e.id)).unwrap_or(0);
        let e = wrong.swap_remove(first);
        if !x.mend(&e) {
            x.conflicts.push(Conflict { at: Spot { kind: Kind::Landscape, id: e.id.clone(), field: e.field.clone() }, name: String::new(), clash: Clash::Invalid(e), choice: None });
            break;
        }
    }
    run::follow(&mut x.out);
    Merged { model: x.out, conflicts: x.conflicts }
}

/// A draft on its way into the model.
struct Joining<'a> {
    whole: bool,
    d: &'a Draft,
    latest: &'a Model,
    choices: &'a Choices,
    out: Model,
    conflicts: Vec<Conflict>,
    /// Those that were asked for by themselves, so what they need comes along.
    wanted: BTreeSet<(Kind, Id)>,
    /// What the draft changed that wasn't taken back.
    touched: BTreeSet<(Kind, Id)>,
}

/// Fields that let go of what's deleted, as they also do outside of drafts.
const LOOSE: [&str; 15] = [
    "tags", "technologies", "teams", "groups", "groupParent", "via", "group", "defaultDomain", "object", "objects", "diagrams", "decisions", "providers", "consumers", "producers",
];

impl Joining<'_> {
    fn put(&mut self, kind: Kind, id: &str, r: Option<Record>) {
        let done = self.out.set(kind, id, r);
        debug_assert!(done);
    }

    fn name(&self, kind: Kind, id: &str) -> String {
        [&self.d.model, self.latest, &*self.d.base].iter().find_map(|m| Some(m.title(&m.get(kind, id)?))).unwrap_or_default()
    }

    /// Notes a conflict, and gives what was chosen for it.
    fn ask(&mut self, kind: Kind, id: &str, field: &str, clash: Clash) -> Option<Side> {
        let at = Spot { kind, id: id.into(), field: field.into() };
        let only_out = matches!(clash, Clash::Invalid(_));
        let choice = self.choices.get(&at).copied().filter(|c| !only_out || *c == Side::Latest);
        if !self.conflicts.iter().any(|c| c.at == at) {
            self.conflicts.push(Conflict { name: self.name(kind, id), at, clash, choice });
        }
        choice
    }

    fn asked(&mut self, kind: Kind, id: &str) -> Option<&mut Conflict> {
        self.conflicts.iter_mut().find(|c| c.at.kind == kind && c.at.id == id && c.at.field.is_empty())
    }

    fn take(&mut self, c: &Change) {
        let key = (c.kind, c.id.clone());
        let now = self.latest.get(c.kind, &c.id);
        // what was decided since stays as it was written then
        if let Some(e) = now.as_ref().and_then(|l| decided_since(c, l)) {
            self.ask(c.kind, &c.id, "", Clash::Invalid(e));
            return;
        }
        let new = match (&c.before, &c.after, &now) {
            (None, Some(r), None) => r.clone(),
            (Some(_), None, None) | (None, None, _) => return,
            (Some(b), None, Some(l)) => {
                if !same(b, l) && self.ask(c.kind, &c.id, "", Clash::Deletes) != Some(Side::Draft) {
                    self.wanted.insert(key);
                    return;
                }
                self.touched.insert(key);
                return self.put(c.kind, &c.id, None);
            }
            (Some(b), Some(r), None) => {
                if same(b, r) || self.ask(c.kind, &c.id, "", Clash::Gone) != Some(Side::Draft) {
                    return;
                }
                self.wanted.insert(key.clone());
                r.clone()
            }
            (Some(b), Some(r), Some(l)) if accepts(b, r, l) => match self.ask(c.kind, &c.id, "", Clash::Accepts) {
                Some(Side::Draft) => r.clone(),
                _ => return,
            },
            (b, Some(r), Some(l)) => {
                let follows = matches!(l, Record::Object(o) if o.kind == ObjectKind::Instance);
                let mut f = Fields { whole: self.whole, kind: c.kind, follows, id: &c.id, choices: self.choices, conflicts: vec![] };
                let base = b.as_ref().map(inner).unwrap_or_default();
                let fields = f.all("", &base, &inner(r), &inner(l), 0);
                let name = self.name(c.kind, &c.id);
                self.conflicts.extend(f.conflicts.into_iter().map(|(at, clash, choice)| Conflict { at, name: name.clone(), clash, choice }));
                let mut v = Map::new();
                v.insert(history::kind_id(c.kind), Value::Object(fields));
                // two sides that are fine by themselves can't make something that isn't one of these
                let mut made = serde_json::from_value(Value::Object(v)).unwrap_or_else(|_| l.clone());
                if let (Record::Decision(m), Some(Record::Decision(b)), Record::Decision(r), Record::Decision(l)) = (&mut made, b, r, l) {
                    // how it got to the status that it has
                    let ours = l.transitions == b.transitions || r.transitions != b.transitions && m.status == r.status && m.status != l.status;
                    Arc::make_mut(m).transitions = if ours { r.transitions.clone() } else { l.transitions.clone() };
                }
                made
            }
        };
        self.touched.insert(key);
        self.put(c.kind, &c.id, Some(new));
    }

    /// Does something about what's wrong with the outcome. Gives whether it could.
    fn mend(&mut self, e: &Error) -> bool {
        let Some((kind, r)) = Kind::ALL.iter().find_map(|k| Some((*k, self.out.get(*k, &e.id)?))) else { return false };
        let key = (kind, e.id.clone());
        let part = e.field.split_once('.').and_then(|(list, rest)| Some((list, rest.split('.').next()?, rest.split('.').nth(1).unwrap_or_default())));
        if e.code == Code::MissingReference
            && let Some((k, id)) = missing(&self.out, &r, &e.field)
        {
            if LOOSE.contains(&e.field.as_str()) {
                run::let_go(&mut self.out, k, &id);
                return true;
            }
            let deleted = self.latest.get(k, &id).is_some();
            if self.wanted.contains(&key) && part.is_none() {
                // what it's in comes along
                let from = if deleted { self.latest } else { &self.d.model };
                let Some(r) = from.get(k, &id) else { return false };
                self.put(k, &id, Some(r));
                self.wanted.insert((k, id.clone()));
                if let Some(c) = self.asked(k, &id) {
                    c.choice = Some(if deleted { Side::Latest } else { Side::Draft });
                }
                return true;
            }
            if deleted {
                // the draft deletes something that was used since
                let r = self.latest.get(k, &id).expect("just seen");
                if self.ask(k, &id, "", Clash::Deletes) == Some(Side::Draft) {
                    run::cut(&mut self.out, &r);
                } else {
                    self.keep(k, &id);
                }
                return true;
            }
        }
        if kind == Kind::Diagram
            && let Some((list, part, field)) = part
        {
            return self.mend_part(e, list, part, field);
        }
        self.take_back(e, &key)
    }

    /// Something on a diagram that can't be there.
    fn mend_part(&mut self, e: &Error, list: &str, part: &str, field: &str) -> bool {
        let Some(d) = self.out.diagrams.get(&e.id).cloned() else { return false };
        let there = self.latest.diagrams.get(&e.id).cloned().unwrap_or_default();
        let mut n = (*d).clone();
        let mut at = part.to_string();
        if list == "edges" {
            // a line goes with its ends, and one that both drew is there once
            if e.code == Code::AlreadyPlaced && there.edges.contains_key(&at) {
                let of = &d.edges[&at];
                at = d.edges.values().find(|x| same_line(&d, x, of) && !there.edges.contains_key(&x.id)).map_or(at, |x| x.id.clone());
            } else if self.whole || !matches!(field, "from" | "to") || e.code != Code::MissingReference {
                // what goes without a word in the app is said to a program, which has nobody who'd see it
                self.ask(Kind::Diagram, &e.id, &format!("edges.{at}"), Clash::Invalid(e.clone()));
            }
            if n.edges.remove(&at).is_none() {
                return false;
            }
        } else {
            let of = d.placements.get(&at).map(|p| p.object.clone());
            let other = d.placements.values().find(|p| Some(&p.object) == of.as_ref() && p.id != at).map(|p| p.id.clone());
            let mut stays = None;
            if e.code == Code::AlreadyPlaced {
                let Some(o) = other else { return false };
                (at, stays) = if there.placements.contains_key(&at) { (o, Some(at)) } else { (at, Some(o)) };
            }
            self.ask(Kind::Diagram, &e.id, &format!("placements.{at}"), Clash::Invalid(e.clone()));
            if n.placements.remove(&at).is_none() {
                return false;
            }
            // lines go on to where the object is instead
            if let Some(s) = stays {
                for x in n.edges.values_mut() {
                    for end in [&mut x.from, &mut x.to] {
                        if *end == at {
                            *end = s.clone();
                        }
                    }
                }
            }
            let left = n.placements.clone();
            n.edges.retain(|_, x| left.contains_key(&x.from) && left.contains_key(&x.to));
        }
        self.put(Kind::Diagram, &e.id, Some(Record::Diagram(Arc::new(n))));
        true
    }

    /// Finds the change of the draft that something is wrong with, and takes it back.
    fn take_back(&mut self, e: &Error, first: &(Kind, Id)) -> bool {
        let before = self.out.problems().len();
        let name = plain_name(&self.name(first.0, &first.1));
        let mut all: Vec<(Kind, Id)> = self.touched.iter().cloned().collect();
        all.sort_by_cached_key(|k| (k != first, plain_name(&self.name(k.0, &k.1)) != name));
        for (kind, id) in all {
            let was = self.out.clone();
            let now = self.latest.get(kind, &id);
            let mut field = "";
            match (self.out.get(kind, &id), &now) {
                (Some(r), None) => run::cut(&mut self.out, &r),
                // only the name of something is in the way of another
                (r, _) => match r.zip(now.as_ref()).filter(|_| e.field == "name").and_then(|(r, l)| renamed(r, l)) {
                    Some(r) => {
                        field = "name";
                        self.put(kind, &id, Some(r));
                    }
                    None => self.put(kind, &id, now.clone()),
                },
            }
            if self.out.problems().len() < before {
                if field.is_empty() {
                    self.touched.remove(&(kind, id.clone()));
                }
                self.ask(kind, &id, field, Clash::Invalid(e.clone()));
                return true;
            }
            self.out = was;
        }
        false
    }

    /// Has something stay that the draft deletes, with all that went along with it.
    fn keep(&mut self, kind: Kind, id: &str) {
        let Some(r) = self.latest.get(kind, id) else { return };
        let all = run::goes_with(self.latest, &r);
        let decided = |x: &Self, k: Kind, i: &str| x.choices.get(&Spot { kind: k, id: i.into(), field: String::new() }) == Some(&Side::Draft);
        let mut back: BTreeSet<Id> = BTreeSet::new();
        for (k, i) in std::iter::once((kind, id.to_string())).chain(all) {
            if self.out.get(k, &i).is_some() || i != id && decided(self, k, &i) {
                continue;
            }
            let r = self.latest.get(k, &i);
            // what this one needs itself comes back after it
            let fits = i == id || match &r {
                Some(Record::Connection(c)) => self.out.objects.contains_key(&c.from) && self.out.objects.contains_key(&c.to),
                Some(Record::Flow(f)) => self.out.diagrams.contains_key(&f.diagram),
                Some(Record::Object(o)) => {
                    let of = o.of.as_ref().is_none_or(|x| self.out.objects.contains_key(x));
                    of && o.parent.as_ref().is_some_and(|p| self.out.objects.contains_key(p) || self.out.environments.contains_key(p))
                }
                _ => true,
            };
            if fits {
                self.put(k, &i, r);
                back.insert(i);
            }
        }
        self.wanted.insert((kind, id.into()));
        for l in self.latest.diagrams.values() {
            let Some(d) = self.out.diagrams.get(&l.id) else { continue };
            let mut n = (**d).clone();
            let places = l.placements.values().filter(|p| back.contains(&p.object) && !n.placements.values().any(|x| x.object == p.object)).cloned().collect::<Vec<_>>();
            n.placements.extend(places.into_iter().map(|p| (p.id.clone(), p)));
            for e in l.edges.values().filter(|e| !d.edges.contains_key(&e.id)) {
                let about = back.contains(&e.connection) && !n.edges.values().any(|x| same_line(l, x, e));
                if about && n.placements.contains_key(&e.from) && n.placements.contains_key(&e.to) {
                    n.edges.insert(e.id.clone(), e.clone());
                }
            }
            if n != **d {
                self.out.diagrams.insert(l.id.clone(), Arc::new(n));
            }
        }
    }
}

/// Whether two lines on a diagram are the same one. Where things run, a connection has one for each two instances.
fn same_line(d: &Diagram, a: &EdgeView, b: &EdgeView) -> bool {
    a.connection == b.connection && (d.level != Level::Deployment || (&a.from, &a.to) == (&b.from, &b.to))
}

/// An object with the name that another state of it has, if that's another one.
fn renamed(r: Record, l: &Record) -> Option<Record> {
    let (Record::Object(mut r), Record::Object(l)) = (r, l) else { return None };
    if r.name == l.name {
        return None;
    }
    Arc::make_mut(&mut r).name = l.name.clone();
    Some(Record::Object(r))
}

/// What a field refers to that isn't there. Nothing if it's within the record itself.
fn missing(m: &Model, r: &Record, field: &str) -> Option<(Kind, Id)> {
    let v = Value::Object(inner(r));
    // what's in an environment has it in place of a domain, and sometimes of what it's in
    let deployed = matches!(r, Record::Object(o) if o.kind.is_deployed());
    let apart = |r: &Record| matches!(r, Record::Object(o) if o.parent.as_ref() == Some(&o.domain));
    let kind = match field.rsplit('.').next()? {
        "domain" if deployed => Kind::Environment,
        "parent" if deployed && apart(r) => Kind::Environment,
        "environment" => Kind::Environment,
        "domain" | "defaultDomain" => Kind::Domain,
        "tags" => Kind::Tag,
        "technologies" => Kind::Technology,
        "teams" => Kind::Team,
        "connection" => Kind::Connection,
        "diagram" | "diagrams" => Kind::Diagram,
        "decisions" => Kind::Decision,
        "group" if r.kind() == Kind::Tag => Kind::TagGroup,
        "group" => Kind::DiagramGroup,
        "from" | "to" if field.contains('.') => return None,
        _ => Kind::Object,
    };
    let at = field.split('.').try_fold(&v, |v, k| v.get(k))?;
    let ids: Vec<&str> = match at {
        Value::Array(l) => l.iter().filter_map(Value::as_str).collect(),
        v => v.as_str().into_iter().collect(),
    };
    ids.into_iter().find(|i| m.get(kind, i).is_none()).map(|i| (kind, i.into()))
}

/// Whether a draft accepts a decision that says something else by now.
fn accepts(base: &Record, draft: &Record, latest: &Record) -> bool {
    let (Record::Decision(b), Record::Decision(d), Record::Decision(l)) = (base, draft, latest) else { return false };
    let text = |x: &Arc<Decision>| {
        let mut m = inner(&Record::Decision(x.clone()));
        QUIET.iter().chain(&["status"]).for_each(|k| drop(m.remove(*k)));
        m
    };
    is_open(b) && !is_open(d) && is_open(l) && text(l) != text(b) && text(l) != text(d)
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
    let taken = |n: u32| latest.decisions.values().any(|l| l.number == n);
    let new: Vec<&Arc<Decision>> = out.decisions.values().filter(|d| !latest.decisions.contains_key(&d.id)).collect();
    // those that come back have their old one, unless it's another's by now
    let (back, new): (Vec<_>, Vec<_>) = new.into_iter().partition(|d| base.decisions.contains_key(&d.id));
    let clash = new.iter().any(|d| taken(d.number) || back.iter().any(|b| b.number == d.number));
    let some = back.into_iter().filter(|d| taken(d.number)).chain(new.into_iter().filter(|_| clash));
    let mut added: Vec<(u32, Id)> = some.map(|d| (d.number, d.id.clone())).collect();
    added.sort();
    let last = out.decisions.values().filter(|d| !added.iter().any(|a| a.1 == d.id)).map(|d| d.number).max().unwrap_or(0);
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
