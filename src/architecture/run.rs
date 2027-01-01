//! Carries out transactions. Nothing else changes a model, apart from undo, which takes back what this did.

use super::{
    Change, ChangeSet, Code, Command, Decision, DecisionStatus, Diagram, Error, Id, Kind, Model, Object, ObjectKind, Record, Transaction, Transition,
};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::Arc;

fn no(code: Code, id: &str, field: &str, message: String) -> Error {
    Error { code, id: id.into(), field: field.into(), message }
}

/// Carries out all of a transaction, or changes nothing. A model is only as good as its records together, so all of
/// it is checked.
pub fn run(model: &mut Model, revision: &mut u64, t: &Transaction) -> Result<ChangeSet, Error> {
    if t.revision != *revision {
        let text = format!("The project was changed since (it's at {}, not {}).", revision, t.revision);
        return Err(no(Code::Stale, "", "", text));
    }
    let mut tx = Tx { model: model.clone(), before: BTreeMap::new(), scarred: HashSet::new(), time: t.time, author: t.author.clone() };
    for c in &t.commands {
        tx.carry_out(c)?;
    }
    tx.follow();
    if let Some(e) = tx.model.problems().into_iter().next() {
        return Err(e);
    }
    // deleting may leave references that lead nowhere, but nothing else may add any
    let known = |e: &Error, all: &[Error]| all.iter().any(|a| a.id == e.id && a.field == e.field);
    let now = tx.model.dangling();
    if !now.is_empty() {
        let before = model.dangling();
        let gone = |e: &Error| tx.scarred.contains(&e.id);
        if let Some(e) = now.into_iter().find(|e| !known(e, &before) && !gone(e)) {
            return Err(e);
        }
    }
    let Tx { model: new, before, .. } = tx;
    let changes = before.into_iter().filter_map(|((kind, id), before)| {
        let after = new.get(kind, &id);
        (before != after).then_some(Change { kind, id, before, after })
    });
    let changes: Vec<Change> = changes.collect();
    *model = new;
    *revision += u64::from(!changes.is_empty());
    Ok(ChangeSet { revision: *revision, changes })
}

/// What commands would do, without doing it. For previews.
pub fn would(model: &Model, commands: &[Command], time: i64) -> Result<ChangeSet, Error> {
    let t = Transaction { revision: 0, author: String::new(), time, label: String::new(), commands: commands.to_vec() };
    run(&mut model.clone(), &mut 0, &t)
}

/// The model as commands leave it, without looking at whether it's still whole. To find out all that's wrong.
pub fn tried(model: &Model, commands: &[Command], time: i64) -> Result<Model, Error> {
    let mut tx = Tx { model: model.clone(), before: BTreeMap::new(), scarred: HashSet::new(), time, author: String::new() };
    for c in commands {
        tx.carry_out(c)?;
    }
    tx.follow();
    Ok(tx.model)
}

/// Brings back what was before a change set, or what was after it.
pub fn swap(model: &mut Model, set: &ChangeSet, back: bool) {
    for c in &set.changes {
        let to = if back { &c.before } else { &c.after };
        let done = model.set(c.kind, &c.id, to.clone());
        debug_assert!(done);
    }
}

/// Takes a record out with all that goes with it, whether it's still there itself or not.
pub(super) fn cut(m: &mut Model, r: &Record) {
    let mut tx = Tx::of(m);
    let gone = tx.doomed(r);
    tx.scrub(&gone);
    for (k, id) in &gone {
        tx.set(*k, id, None);
    }
    *m = tx.model;
}

/// What would go with a record if that was deleted.
pub(super) fn goes_with(m: &Model, r: &Record) -> Vec<(Kind, Id)> {
    let gone = Tx::of(m).doomed(r);
    // each after what it's in
    let mut all: Vec<(Kind, Id)> = gone.into_iter().collect();
    all.sort_by_key(|(k, id)| (*k, m.above(id).len()));
    all
}

/// Gives all instances the names of what they're instances of.
pub(super) fn follow(m: &mut Model) {
    let mut tx = Tx::of(m);
    tx.follow();
    *m = tx.model;
}

/// Has nothing refer to something that's gone.
pub(super) fn let_go(m: &mut Model, kind: Kind, id: &str) {
    let mut tx = Tx::of(m);
    tx.scrub(&BTreeSet::from([(kind, id.to_string())]));
    *m = tx.model;
}

struct Tx {
    model: Model,
    before: BTreeMap<(Kind, Id), Option<Record>>,
    /// The records that referred to something that was deleted.
    scarred: HashSet<Id>,
    time: i64,
    author: String,
}

/// Merges as RFC 7396 says.
fn merge(into: &mut Value, patch: &Value) {
    let Value::Object(patch) = patch else {
        *into = patch.clone();
        return;
    };
    if !into.is_object() {
        *into = Value::Object(Map::new());
    }
    let Value::Object(into) = into else { return };
    for (k, v) in patch {
        if v.is_null() {
            into.remove(k);
        } else {
            merge(into.entry(k.clone()).or_insert(Value::Null), v);
        }
    }
}

/// The fields of a record that this app doesn't know.
fn unknown(r: &Record) -> &Map<String, Value> {
    match r {
        Record::Landscape(r) => &r.extra,
        Record::Domain(r) => &r.extra,
        Record::Object(r) => &r.extra,
        Record::Connection(r) => &r.extra,
        Record::Diagram(r) => &r.extra,
        Record::DiagramGroup(r) => &r.extra,
        Record::Flow(r) => &r.extra,
        Record::TagGroup(r) => &r.extra,
        Record::Tag(r) => &r.extra,
        Record::Technology(r) => &r.extra,
        Record::Team(r) => &r.extra,
        Record::Decision(r) => &r.extra,
        Record::Environment(r) => &r.extra,
        Record::Contract(r) => &r.extra,
        Record::Channel(r) => &r.extra,
        Record::Document(r) => &r.extra,
    }
}

fn mentions(v: &Value, ids: &BTreeSet<&str>) -> bool {
    match v {
        Value::String(s) => ids.contains(s.as_str()),
        Value::Array(l) => l.iter().any(|v| mentions(v, ids)),
        Value::Object(o) => o.iter().any(|(k, v)| ids.contains(k.as_str()) || mentions(v, ids)),
        _ => false,
    }
}

/// Whether what a decision says can still change.
pub fn is_open(d: &Decision) -> bool {
    matches!(d.status, DecisionStatus::Draft | DecisionStatus::Rejected)
}

/// What was decided stays as it was written. All that can still happen to it is that something else takes its place.
fn decided(old: &Decision, new: &Decision) -> Result<(), Error> {
    if new.transitions != old.transitions {
        return Err(no(Code::InvalidField, &old.id, "transitions", "These are kept by the app.".into()));
    }
    if is_open(old) || new == old {
        return Ok(());
    }
    let next = matches!(new.status, DecisionStatus::Superseded | DecisionStatus::Deprecated) || new.status == old.status;
    if next && (Decision { status: old.status, ..new.clone() }) == *old {
        return Ok(());
    }
    Err(no(Code::ReadOnly, &old.id, "", format!("“{}” was decided, so it can't be changed any more.", old.title)))
}

impl Tx {
    fn of(m: &Model) -> Tx {
        Tx { model: m.clone(), before: BTreeMap::new(), scarred: HashSet::new(), time: crate::model::now_ms(), author: String::new() }
    }

    /// Puts a record in place, and keeps what was there first.
    fn set(&mut self, kind: Kind, id: &str, r: Option<Record>) {
        let was = self.model.get(kind, id);
        self.before.entry((kind, id.into())).or_insert(was);
        let done = self.model.set(kind, id, r);
        debug_assert!(done);
    }

    fn stamped(&self, r: Record, new: bool) -> Record {
        macro_rules! stamp {
            ($r:ident, $kind:ident) => {{
                let mut r = $r;
                let n = Arc::make_mut(&mut r);
                if new && n.created == 0 {
                    n.created = self.time;
                }
                n.updated = self.time;
                Record::$kind(r)
            }};
        }
        match r {
            Record::Landscape(r) => stamp!(r, Landscape),
            Record::Domain(r) => stamp!(r, Domain),
            Record::Object(r) => stamp!(r, Object),
            Record::Connection(r) => stamp!(r, Connection),
            Record::Diagram(r) => stamp!(r, Diagram),
            Record::Flow(r) => stamp!(r, Flow),
            Record::Environment(r) => stamp!(r, Environment),
            Record::Contract(r) => stamp!(r, Contract),
            Record::Channel(r) => stamp!(r, Channel),
            Record::Document(r) => stamp!(r, Document),
            Record::Decision(mut r) => {
                // every status it gets is kept, with who gave it
                if r.transitions.last().is_none_or(|t| t.status != r.status) {
                    let t = Transition { status: r.status, author: self.author.clone(), time: self.time, extra: Map::new() };
                    Arc::make_mut(&mut r).transitions.push(t);
                }
                stamp!(r, Decision)
            }
            r => r,
        }
    }

    /// An instance is called what it's an instance of is called, whoever changed that. It's kept with it to have it at hand.
    fn follow(&mut self) {
        let name = |o: &Object| self.model.objects.get(o.of.as_ref()?).map(|x| x.name.clone()).filter(|n| *n != o.name);
        let instances = self.model.objects.values().filter(|o| o.kind == ObjectKind::Instance);
        let late: Vec<(Id, String)> = instances.filter_map(|o| Some((o.id.clone(), name(o)?))).collect();
        for (id, name) in late {
            let mut o = self.model.objects[&id].clone();
            Arc::make_mut(&mut o).name = name;
            self.set(Kind::Object, &id, Some(Record::Object(o)));
        }
    }

    fn find(&self, kind: Kind, id: &str) -> Result<Record, Error> {
        self.model.get(kind, id).ok_or_else(|| no(Code::NotFound, id, "", format!("There's no {kind:?} with the id {id}.")))
    }

    fn diagram(&mut self, id: &str, f: impl FnOnce(&mut Diagram) -> Result<(), Error>) -> Result<(), Error> {
        let Record::Diagram(mut d) = self.find(Kind::Diagram, id)? else { unreachable!("it's of that kind") };
        f(Arc::make_mut(&mut d))?;
        let r = self.stamped(Record::Diagram(d), false);
        self.set(Kind::Diagram, id, Some(r));
        Ok(())
    }

    fn carry_out(&mut self, c: &Command) -> Result<(), Error> {
        match c {
            Command::Put { record } => {
                let id = record.id();
                if id.is_empty() || record.kind() == Kind::Landscape {
                    return Err(no(Code::InvalidField, id, "id", "This can't be added.".into()));
                }
                if Kind::ALL.iter().any(|k| self.model.get(*k, id).is_some()) {
                    return Err(no(Code::DuplicateId, id, "id", format!("The id {id} is already used.")));
                }
                let r = self.stamped(record.clone(), true);
                self.set(r.kind(), id, Some(r.clone()));
                Ok(())
            }
            Command::Patch { kind, id, fields } => self.patch(*kind, id, fields),
            Command::Delete { kind, id } => self.delete(*kind, id),
            Command::Move { object, parent } => self.move_to(object, parent),
            Command::Place { diagram, placement } => self.diagram(diagram, |d| {
                if d.placements.contains_key(&placement.id) {
                    return Err(no(Code::DuplicateId, &d.id, "placements", format!("The id {} is already used.", placement.id)));
                }
                d.placements.insert(placement.id.clone(), placement.clone());
                Ok(())
            }),
            Command::Unplace { diagram, placement } => self.diagram(diagram, |d| {
                if d.placements.remove(placement).is_none() {
                    return Err(no(Code::NotFound, &d.id, "placements", "That object isn't on the diagram.".into()));
                }
                d.edges.retain(|_, e| e.from != *placement && e.to != *placement);
                Ok(())
            }),
            Command::Show { diagram, edge } => self.diagram(diagram, |d| {
                if d.edges.contains_key(&edge.id) {
                    return Err(no(Code::DuplicateId, &d.id, "edges", format!("The id {} is already used.", edge.id)));
                }
                d.edges.insert(edge.id.clone(), edge.clone());
                Ok(())
            }),
            Command::Hide { diagram, edge } => self.diagram(diagram, |d| match d.edges.remove(edge) {
                Some(_) => Ok(()),
                None => Err(no(Code::NotFound, &d.id, "edges", "That connection isn't on the diagram.".into())),
            }),
        }
    }

    fn patch(&mut self, kind: Kind, id: &str, fields: &Map<String, Value>) -> Result<(), Error> {
        let old = self.find(kind, id)?;
        let fixed = |f: &str| f == "id" || kind == Kind::Object && matches!(f, "parent" | "domain");
        if let Some(f) = fields.keys().find(|f| fixed(f)) {
            return Err(no(Code::InvalidField, id, f, format!("`{f}` can't be set like this.")));
        }
        // a record is under the name of its kind
        let mut v = serde_json::to_value(&old).expect("records are plain data");
        if let Some(inner) = v.as_object_mut().and_then(|o| o.values_mut().next()) {
            merge(inner, &Value::Object(fields.clone()));
        }
        let bad = |e: String| no(Code::InvalidField, id, "", format!("That can't be set: {e}."));
        let mut new: Record = serde_json::from_value(v).map_err(|e| bad(e.to_string()))?;
        if let Some(f) = unknown(&new).keys().find(|k| fields.contains_key(*k) && !unknown(&old).contains_key(*k)) {
            return Err(no(Code::InvalidField, id, f, format!("There's no field `{f}`.")));
        }
        if let (Record::Object(a), Record::Object(b)) = (&old, &mut new) {
            if b.kind == ObjectKind::Instance && a.name != b.name {
                let text = format!("“{}” is an instance, which has the name of what it's an instance of. Rename that to rename all of them.", a.name);
                return Err(no(Code::InvalidField, id, "name", text));
            }
            // what kind of an app it was means nothing once it's no app
            if a.kind != b.kind && !fields.contains_key("subtype") && b.subtype.is_some_and(|s| !b.kind.subtypes().contains(&s)) {
                Arc::make_mut(b).subtype = None;
            }
        }
        if let (Record::Decision(a), Record::Decision(b)) = (&old, &new) {
            decided(a, b)?;
        }
        if new != old {
            let new = self.stamped(new, false);
            self.set(kind, id, Some(new));
        }
        Ok(())
    }

    fn inside(&self, id: &str) -> Vec<Id> {
        let mut all = vec![id.to_string()];
        let mut i = 0;
        while i < all.len() {
            let more: Vec<Id> = self.model.objects.values().filter(|o| o.parent.as_ref() == Some(&all[i])).map(|o| o.id.clone()).collect();
            // in a cycle they'd come up again
            all.extend(more.into_iter().filter(|m| m != id));
            i += 1;
        }
        all
    }

    fn move_to(&mut self, object: &str, parent: &str) -> Result<(), Error> {
        self.find(Kind::Object, object)?;
        // what's right in an environment is in nothing else
        let domain = match self.model.environments.get(parent) {
            Some(e) => e.id.clone(),
            None => {
                let Record::Object(p) = self.find(Kind::Object, parent)? else { unreachable!("it's of that kind") };
                p.domain.clone()
            }
        };
        if self.model.is_within(parent, object) {
            let name = self.model.name_of(Kind::Object, object);
            return Err(no(Code::Cycle, object, "parent", format!("“{name}” would be inside itself.")));
        }
        for id in self.inside(object) {
            let mut o = self.model.objects[&id].clone();
            if id == object || o.domain != domain {
                let n = Arc::make_mut(&mut o);
                n.domain = domain.clone();
                if id == object {
                    n.parent = Some(parent.into());
                }
                let r = self.stamped(Record::Object(o), false);
                self.set(Kind::Object, &id, Some(r));
            }
        }
        Ok(())
    }

    fn delete(&mut self, kind: Kind, id: &str) -> Result<(), Error> {
        let r = self.find(kind, id)?;
        let name = self.model.title(&r);
        match &r {
            Record::Landscape(_) => return Err(no(Code::InUse, id, "", "The landscape can't be deleted.".into())),
            Record::Domain(_) if self.model.domains.len() == 1 => {
                return Err(no(Code::InUse, id, "", format!("“{name}” is the only domain.")));
            }
            Record::Object(o) if o.kind == ObjectKind::Root => {
                return Err(no(Code::InUse, id, "", "This goes with its domain.".into()));
            }
            Record::Decision(d) if !is_open(d) => {
                return Err(no(Code::ReadOnly, id, "", format!("“{name}” was decided, so it stays. It can be marked as superseded instead.")));
            }
            _ => {}
        }
        let gone = self.doomed(&r);
        // something from a newer version may need it, and it can't be known how
        let ids: BTreeSet<&str> = gone.iter().map(|(_, id)| id.as_str()).collect();
        let keeps = |r: &Record| !ids.contains(r.id()) && unknown(r).values().any(|v| mentions(v, &ids));
        if self.model.extra.values().any(|v| mentions(v, &ids)) || self.records().any(|r| keeps(&r)) {
            let text = format!("“{name}” is used by something this version of the app doesn't know, so it can't be deleted.");
            return Err(no(Code::InUse, id, "", text));
        }
        self.scrub(&gone);
        let before = self.model.dangling().len();
        for (k, id) in &gone {
            self.set(*k, id, None);
        }
        let now = self.model.dangling();
        if now.len() != before {
            self.scarred.extend(now.into_iter().map(|e| e.id));
        }
        Ok(())
    }

    fn records(&self) -> impl Iterator<Item = Record> {
        let m = &self.model;
        let all = std::iter::once(Record::Landscape(m.landscape.clone()));
        let all = all.chain(m.domains.values().cloned().map(Record::Domain));
        let all = all.chain(m.objects.values().cloned().map(Record::Object));
        let all = all.chain(m.connections.values().cloned().map(Record::Connection));
        let all = all.chain(m.diagrams.values().cloned().map(Record::Diagram));
        let all = all.chain(m.diagram_groups.values().cloned().map(Record::DiagramGroup));
        let all = all.chain(m.flows.values().cloned().map(Record::Flow));
        let all = all.chain(m.tag_groups.values().cloned().map(Record::TagGroup));
        let all = all.chain(m.tags.values().cloned().map(Record::Tag));
        let all = all.chain(m.technologies.values().cloned().map(Record::Technology));
        let all = all.chain(m.teams.values().cloned().map(Record::Team));
        let all = all.chain(m.environments.values().cloned().map(Record::Environment));
        let all = all.chain(m.contracts.values().cloned().map(Record::Contract));
        let all = all.chain(m.channels.values().cloned().map(Record::Channel));
        let all = all.chain(m.documents.values().cloned().map(Record::Document));
        all.chain(m.decisions.values().cloned().map(Record::Decision))
    }

    /// All that goes with a record.
    fn doomed(&self, r: &Record) -> BTreeSet<(Kind, Id)> {
        let m = &self.model;
        let mut gone = BTreeSet::from([(r.kind(), r.id().to_string())]);
        let top = match r {
            Record::Domain(d) => Some(&d.root),
            Record::Object(o) => Some(&o.id),
            Record::Environment(e) => Some(&e.id),
            _ => None,
        };
        if let Some(top) = top {
            gone.extend(self.inside(top).into_iter().filter(|id| m.objects.contains_key(id)).map(|id| (Kind::Object, id)));
            // what no longer is can't run anywhere
            let instance = |o: &&Arc<Object>| o.of.as_ref().is_some_and(|of| gone.contains(&(Kind::Object, of.clone())));
            let instances: Vec<Id> = m.objects.values().filter(instance).map(|o| o.id.clone()).collect();
            gone.extend(instances.into_iter().map(|id| (Kind::Object, id)));
        }
        // what's in it can also be in something that's gone already, once two sides are put together
        if matches!(r, Record::Domain(_) | Record::Environment(_)) {
            let all = |gone: &BTreeSet<(Kind, Id)>| -> Vec<Id> {
                let of = |o: &Object| o.of.as_ref().is_some_and(|of| gone.contains(&(Kind::Object, of.clone())));
                m.objects.values().filter(|o| o.domain == r.id() || of(o)).map(|o| o.id.clone()).collect()
            };
            let own = all(&gone);
            gone.extend(own.into_iter().map(|id| (Kind::Object, id)));
            let own = all(&gone);
            gone.extend(own.into_iter().map(|id| (Kind::Object, id)));
        }
        let is = |gone: &BTreeSet<(Kind, Id)>, k: Kind, id: &Id| gone.contains(&(k, id.clone()));
        for c in m.connections.values() {
            if is(&gone, Kind::Object, &c.from) || is(&gone, Kind::Object, &c.to) {
                gone.insert((Kind::Connection, c.id.clone()));
            }
        }
        let shows = |d: &Diagram| d.environment.as_ref().is_some_and(|e| is(&gone, Kind::Environment, e));
        for d in m.diagrams.values().filter(|d| is(&gone, Kind::Object, &d.scope) || shows(d)).collect::<Vec<_>>() {
            gone.insert((Kind::Diagram, d.id.clone()));
        }
        for g in m.diagram_groups.values().filter(|g| is(&gone, Kind::Object, &g.scope)).collect::<Vec<_>>() {
            gone.insert((Kind::DiagramGroup, g.id.clone()));
        }
        for f in m.flows.values().filter(|f| is(&gone, Kind::Diagram, &f.diagram)).collect::<Vec<_>>() {
            gone.insert((Kind::Flow, f.id.clone()));
        }
        for t in m.tags.values().filter(|t| is(&gone, Kind::TagGroup, &t.group)).collect::<Vec<_>>() {
            gone.insert((Kind::Tag, t.id.clone()));
        }
        gone
    }

    /// Takes what's about to go out of what stays.
    fn scrub(&mut self, gone: &BTreeSet<(Kind, Id)>) {
        let is = |k: Kind, id: &Id| gone.contains(&(k, id.clone()));
        let stays = |k: Kind, id: &Id| !is(k, id);
        let m = self.model.clone();
        let mut out: Vec<Record> = vec![];
        if m.landscape.default_domain.as_ref().is_some_and(|d| is(Kind::Domain, d)) {
            let mut l = m.landscape.clone();
            Arc::make_mut(&mut l).default_domain = m.domains.keys().find(|d| stays(Kind::Domain, d)).cloned();
            out.push(Record::Landscape(l));
        }
        for o in m.objects.values().filter(|o| stays(Kind::Object, &o.id)) {
            let mut n = Object::clone(o);
            n.tags.retain(|t| stays(Kind::Tag, t));
            n.technologies.retain(|t| stays(Kind::Technology, t));
            n.teams.retain(|t| stays(Kind::Team, t));
            n.groups.retain(|g| stays(Kind::Object, g));
            // a group inside of one that goes moves up
            while let Some(g) = n.group_parent.clone().filter(|g| is(Kind::Object, g)) {
                n.group_parent = m.objects.get(&g).and_then(|g| g.group_parent.clone());
            }
            if n != **o {
                out.push(Record::Object(Arc::new(n)));
            }
        }
        for c in m.connections.values().filter(|c| stays(Kind::Connection, &c.id)) {
            let mut n = (**c).clone();
            n.via = n.via.filter(|v| stays(Kind::Object, v));
            n.tags.retain(|t| stays(Kind::Tag, t));
            n.technologies.retain(|t| stays(Kind::Technology, t));
            if n != **c {
                out.push(Record::Connection(Arc::new(n)));
            }
        }
        for d in m.diagrams.values().filter(|d| stays(Kind::Diagram, &d.id)) {
            let placed = d.placements.values().any(|p| is(Kind::Object, &p.object));
            let drawn = d.edges.values().any(|e| is(Kind::Connection, &e.connection));
            let grouped = d.group.as_ref().is_some_and(|g| is(Kind::DiagramGroup, g));
            if placed || drawn || grouped {
                let mut n = Diagram::clone(d);
                n.placements.retain(|_, p| stays(Kind::Object, &p.object));
                let left = &n.placements;
                n.edges.retain(|_, e| {
                    stays(Kind::Connection, &e.connection) && left.contains_key(&e.from) && left.contains_key(&e.to)
                });
                n.group = n.group.filter(|g| stays(Kind::DiagramGroup, g));
                out.push(Record::Diagram(Arc::new(n)));
            }
        }
        for c in m.contracts.values().filter(|c| stays(Kind::Contract, &c.id)) {
            let mut n = (**c).clone();
            [&mut n.providers, &mut n.consumers].into_iter().for_each(|l| l.retain(|o| stays(Kind::Object, o)));
            if n != **c {
                out.push(Record::Contract(Arc::new(n)));
            }
        }
        for c in m.channels.values().filter(|c| stays(Kind::Channel, &c.id)) {
            let mut n = (**c).clone();
            [&mut n.producers, &mut n.consumers].into_iter().for_each(|l| l.retain(|o| stays(Kind::Object, o)));
            n.object = n.object.filter(|o| stays(Kind::Object, o));
            if n != **c {
                out.push(Record::Channel(Arc::new(n)));
            }
        }
        for d in m.documents.values().filter(|d| stays(Kind::Document, &d.id)) {
            let mut n = (**d).clone();
            n.tags.retain(|t| stays(Kind::Tag, t));
            n.objects.retain(|o| stays(Kind::Object, o));
            n.diagrams.retain(|x| stays(Kind::Diagram, x));
            n.decisions.retain(|x| stays(Kind::Decision, x));
            if n != **d {
                out.push(Record::Document(Arc::new(n)));
            }
        }
        for e in m.environments.values().filter(|e| stays(Kind::Environment, &e.id) && e.ties.values().any(|t| t.of.as_ref().is_some_and(|o| is(Kind::Object, o)))) {
            let mut n = (**e).clone();
            n.ties.retain(|_, t| t.of.as_ref().is_none_or(|o| stays(Kind::Object, o)));
            out.push(Record::Environment(Arc::new(n)));
        }
        for r in out {
            let (kind, id) = (r.kind(), r.id().to_string());
            let r = self.stamped(r, false);
            self.set(kind, &id, Some(r));
        }
    }
}
