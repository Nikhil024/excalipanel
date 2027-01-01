//! Changes that touch more than what they're about, with what comes of them, to be looked at before they're made.

use super::{
    Command, Connection, Diagram, EdgeView, Error, Id, Kind, Level, Model, Object, ObjectKind, Placement, Record, Step, StepKind,
    plain_name, reattach, tried,
};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

/// What a change does besides what was asked for. Each has the name of what it's about.
#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    /// An object, and the diagram it can't be on any more.
    TakenOff(String, String),
    /// A connection, and the diagram it's no longer drawn on.
    LineGone(String, String),
    /// A connection that's drawn between others on a diagram.
    LineMoved(String, String),
    /// An object that no longer leads to the diagram that was chosen, and the diagram it was chosen on.
    LandingGone(String, String),
    /// A diagram that can't be there any more.
    DiagramGone(String),
    /// A flow that goes with its diagram.
    FlowGone(String, String),
}

/// What to do to get a change done, or why it can't be.
#[derive(Clone, Debug, Default)]
pub struct Plan {
    pub commands: Vec<Command>,
    pub effects: Vec<Effect>,
    pub blocked: Vec<Error>,
}

fn fields(v: Value) -> Map<String, Value> {
    if let Value::Object(m) = v { m } else { Map::new() }
}

/// Finishes what was begun: what has no place any more goes, and what's still wrong then blocks it.
pub fn plan(m: &Model, mut commands: Vec<Command>, time: i64) -> Plan {
    let mut effects = vec![];
    let before = m.problems();
    loop {
        let after = match tried(m, &commands, time) {
            Ok(a) => a,
            Err(e) => return Plan { commands, effects, blocked: vec![e] },
        };
        let wrong: Vec<Error> = after.problems().into_iter().filter(|e| !before.contains(e)).collect();
        let mut more = vec![];
        for d in after.diagrams.values() {
            let mine: Vec<&Error> = wrong.iter().filter(|e| e.id == d.id).collect();
            if mine.is_empty() {
                continue;
            }
            if mine.iter().any(|e| e.field == "scope") {
                // a system that's no longer one isn't deployed as a whole either
                match after.objects.get(&d.scope).and_then(|o| o.kind.level_inside()).filter(|_| d.level != Level::Deployment) {
                    Some(l) if l != d.level => {
                        more.push(Command::Patch { kind: Kind::Diagram, id: d.id.clone(), fields: fields(json!({ "level": l })) });
                    }
                    _ => {
                        effects.push(Effect::DiagramGone(d.name.clone()));
                        effects.extend(after.flows.values().filter(|f| f.diagram == d.id).map(|f| Effect::FlowGone(f.name.clone(), d.name.clone())));
                        more.push(Command::Delete { kind: Kind::Diagram, id: d.id.clone() });
                    }
                }
                continue;
            }
            let object = |e: &&&Error| Some(d.placements.get(e.field.strip_prefix("placements.")?.strip_suffix(".object")?)?.clone());
            let off: Vec<Placement> = mine.iter().filter_map(|e| object(&e)).collect();
            if !off.is_empty() {
                for p in off {
                    effects.push(Effect::TakenOff(after.name_of(Kind::Object, &p.object), d.name.clone()));
                    more.push(Command::Unplace { diagram: d.id.clone(), placement: p.id });
                }
                continue;
            }
            let (fix, lost) = reattach(&after, d);
            for e in d.edges.values().filter(|e| !lost.contains(&e.connection)) {
                if mine.iter().any(|w| w.field.starts_with(&format!("edges.{}.", e.id))) {
                    effects.push(Effect::LineMoved(after.name_of(Kind::Connection, &e.connection), d.name.clone()));
                }
            }
            effects.extend(lost.iter().map(|c| Effect::LineGone(after.name_of(Kind::Connection, c), d.name.clone())));
            more.extend(fix);
        }
        if more.is_empty() {
            return Plan { commands, effects, blocked: wrong };
        }
        commands.extend(more);
    }
}

/// Makes an object another kind, in another place if it can't stay where it is.
pub fn convert(m: &Model, object: &str, kind: ObjectKind, parent: Option<&str>, time: i64) -> Plan {
    let mut c = vec![Command::Patch { kind: Kind::Object, id: object.into(), fields: fields(json!({ "kind": kind })) }];
    c.extend(parent.map(|p| Command::Move { object: object.into(), parent: p.into() }));
    plan(m, c, time)
}

/// Moves an object, with all that's in it.
pub fn relocate(m: &Model, object: &str, parent: &str, time: i64) -> Plan {
    plan(m, vec![Command::Move { object: object.into(), parent: parent.into() }], time)
}

/// Has a connection go between others, wherever it's drawn. Nothing is put on a diagram for it.
pub fn retarget(m: &Model, connection: &str, from: &str, to: &str, time: i64) -> Plan {
    let mut c = vec![Command::Patch { kind: Kind::Connection, id: connection.into(), fields: fields(json!({ "from": from, "to": to })) }];
    // it can't go through one of its own ends
    if m.connections.get(connection).and_then(|c| c.via.as_deref()).is_some_and(|v| v == from || v == to) {
        c.push(Command::Patch { kind: Kind::Connection, id: connection.into(), fields: fields(json!({ "via": null })) });
    }
    plan(m, c, time)
}

/// Has a diagram look into something else.
pub fn move_diagram(m: &Model, diagram: &str, scope: &str, time: i64) -> Plan {
    let kept = m.diagrams.get(diagram).map(|d| d.level).filter(|l| *l == Level::Deployment || m.objects.get(scope).is_some_and(|o| o.kind.levels().contains(l)));
    let level = m.objects.get(scope).and_then(|o| o.kind.level_inside()).map(|l| kept.unwrap_or(l));
    let Some(level) = level else {
        let e = tried(m, &[Command::Patch { kind: Kind::Diagram, id: diagram.into(), fields: fields(json!({ "scope": scope })) }], time);
        let blocked = e.map_or_else(|e| vec![e], |m| m.problems());
        return Plan { blocked, ..Default::default() };
    };
    let order = m.diagrams.values().filter(|d| d.scope == scope).map(|d| d.order + 1.0).fold(0.0, f64::max);
    let f = json!({ "scope": scope, "level": level, "group": null, "order": order });
    let mut commands = vec![Command::Patch { kind: Kind::Diagram, id: diagram.into(), fields: fields(f) }];
    let mut effects = vec![];
    // it's no longer inside of what led to it
    for d in m.diagrams.values() {
        for (o, _) in d.landings.iter().filter(|(_, l)| *l == diagram) {
            commands.push(Command::Patch { kind: Kind::Diagram, id: d.id.clone(), fields: fields(json!({ "landings": { o: null } })) });
            effects.push(Effect::LandingGone(m.name_of(Kind::Object, o), d.name.clone()));
        }
    }
    // nothing is taken off it to have it fit, as that would be another diagram
    let blocked = tried(m, &commands, time).map_or_else(|e| vec![e], |after| after.problems());
    Plan { commands, effects, blocked }
}

/// Puts other ids in place of those in the map, wherever a record refers to something, also in a text that names it. Texts that only look the same stay.
pub fn remap(r: &mut Record, ids: &HashMap<Id, Id>) {
    let one = |id: &mut Id| {
        if let Some(n) = ids.get(id) {
            *id = n.clone();
        }
    };
    let some = |id: &mut Option<Id>| id.iter_mut().for_each(one);
    let all = |l: &mut Vec<Id>| l.iter_mut().for_each(one);
    // what a text names
    let words = |s: &mut String| super::mentions::remap(s, ids);
    match r {
        Record::Landscape(r) => {
            let r = Arc::make_mut(r);
            one(&mut r.id);
            some(&mut r.default_domain);
            r.checks.remap(ids);
            r.rules.values_mut().for_each(|r| r.remap(ids));
        }
        Record::Domain(r) => {
            let r = Arc::make_mut(r);
            one(&mut r.id);
            one(&mut r.root);
        }
        Record::Object(r) => {
            let r = Arc::make_mut(r);
            one(&mut r.id);
            one(&mut r.domain);
            words(&mut r.description);
            [&mut r.parent, &mut r.icon, &mut r.group_parent, &mut r.of].into_iter().for_each(some);
            [&mut r.tags, &mut r.technologies, &mut r.teams, &mut r.groups].into_iter().for_each(all);
        }
        Record::Connection(r) => {
            let r = Arc::make_mut(r);
            [&mut r.id, &mut r.from, &mut r.to].into_iter().for_each(one);
            some(&mut r.via);
            words(&mut r.description);
            [&mut r.tags, &mut r.technologies].into_iter().for_each(all);
        }
        Record::Diagram(r) => {
            let r = Arc::make_mut(r);
            [&mut r.id, &mut r.scope].into_iter().for_each(one);
            [&mut r.group, &mut r.environment].into_iter().for_each(some);
            words(&mut r.description);
            remap_places(&mut r.placements, ids);
            remap_lines(&mut r.edges, ids);
            r.landings = std::mem::take(&mut r.landings).into_iter().map(|(mut o, mut d)| {
                one(&mut o);
                one(&mut d);
                (o, d)
            }).collect();
            remap_elements(&mut r.drawing, ids);
            remap_elements(&mut r.under, ids);
        }
        Record::DiagramGroup(r) => {
            let r = Arc::make_mut(r);
            [&mut r.id, &mut r.scope].into_iter().for_each(one);
        }
        Record::Flow(r) => {
            let r = Arc::make_mut(r);
            [&mut r.id, &mut r.diagram].into_iter().for_each(one);
            remap_steps(&mut r.steps, ids);
        }
        Record::TagGroup(r) => one(&mut Arc::make_mut(r).id),
        Record::Tag(r) => {
            let r = Arc::make_mut(r);
            [&mut r.id, &mut r.group].into_iter().for_each(one);
        }
        Record::Technology(r) => one(&mut Arc::make_mut(r).id),
        Record::Team(r) => one(&mut Arc::make_mut(r).id),
        Record::Environment(r) => {
            let r = Arc::make_mut(r);
            one(&mut r.id);
            // one that isn't copied along would be somebody else's
            r.ties.retain(|_, t| t.of.as_ref().is_none_or(|o| ids.contains_key(o)));
            r.ties.values_mut().for_each(|t| some(&mut t.of));
        }
        Record::Decision(r) => {
            let r = Arc::make_mut(r);
            one(&mut r.id);
            [&mut r.context, &mut r.decision, &mut r.notes].into_iter().for_each(words);
            [&mut r.objects, &mut r.diagrams, &mut r.decisions].into_iter().for_each(all);
        }
        Record::Contract(r) => {
            let r = Arc::make_mut(r);
            one(&mut r.id);
            words(&mut r.description);
            [&mut r.providers, &mut r.consumers].into_iter().for_each(all);
        }
        Record::Channel(r) => {
            let r = Arc::make_mut(r);
            one(&mut r.id);
            some(&mut r.object);
            words(&mut r.description);
            [&mut r.producers, &mut r.consumers].into_iter().for_each(all);
        }
        Record::Document(r) => {
            let r = Arc::make_mut(r);
            one(&mut r.id);
            words(&mut r.text);
            [&mut r.tags, &mut r.objects, &mut r.diagrams, &mut r.decisions].into_iter().for_each(all);
        }
    }
}

/// What's drawn can be tied to an object.
pub(super) fn remap_elements(l: &mut [crate::model::Element], ids: &HashMap<Id, Id>) {
    let one = |id: &mut Id| {
        if let Some(n) = ids.get(id) {
            *id = n.clone();
        }
    };
    for e in l {
        [&mut e.start_binding, &mut e.end_binding].into_iter().flatten().for_each(|b| one(&mut b.element_id));
        e.bound_elements.iter_mut().flatten().for_each(|b| one(&mut b.id));
    }
}

fn remap_places(l: &mut BTreeMap<Id, Placement>, ids: &HashMap<Id, Id>) {
    let other = |id: &Id| ids.get(id).unwrap_or(id).clone();
    *l = std::mem::take(l).into_values().map(|mut p| {
        (p.id, p.object) = (other(&p.id), other(&p.object));
        if let Some(i) = &mut p.inside {
            remap_places(&mut i.placements, ids);
            remap_lines(&mut i.edges, ids);
        }
        (p.id.clone(), p)
    }).collect();
}

fn remap_lines(l: &mut BTreeMap<Id, EdgeView>, ids: &HashMap<Id, Id>) {
    let other = |id: &Id| ids.get(id).unwrap_or(id).clone();
    *l = std::mem::take(l).into_values().map(|mut e| {
        (e.id, e.connection, e.from, e.to) = (other(&e.id), other(&e.connection), other(&e.from), other(&e.to));
        (e.id.clone(), e)
    }).collect();
}

fn remap_steps(l: &mut [Step], ids: &HashMap<Id, Id>) {
    let some = |id: &mut Option<Id>| {
        if let Some(n) = id.as_ref().and_then(|i| ids.get(i)) {
            *id = Some(n.clone());
        }
    };
    for s in l {
        match &mut s.kind {
            StepKind::Process { object } => some(object),
            StepKind::Message { connection, from, to, .. } => [connection, from, to].into_iter().for_each(some),
            StepKind::Subflow { flow } => some(flow),
            StepKind::Alternate { paths } | StepKind::Parallel { paths } => paths.iter_mut().for_each(|p| remap_steps(&mut p.steps, ids)),
            StepKind::Introduction | StepKind::Information | StepKind::Conclusion => {}
        }
    }
}

/// What has to be merged into one value to get another, as RFC 7396 says. An empty map if they're the same.
pub fn merge_patch(from: &Value, to: &Value) -> Value {
    let (Value::Object(a), Value::Object(b)) = (from, to) else { return if from == to { json!({}) } else { to.clone() } };
    let mut out = Map::new();
    for k in a.keys().filter(|k| !b.contains_key(*k)) {
        out.insert(k.clone(), Value::Null);
    }
    for (k, v) in b {
        match a.get(k) {
            Some(x) if x == v => {}
            Some(x) if x.is_object() && v.is_object() => drop(out.insert(k.clone(), merge_patch(x, v))),
            _ => drop(out.insert(k.clone(), v.clone())),
        }
    }
    Value::Object(out)
}

/// A record and all that goes if it's deleted.
pub fn gone_with(m: &Model, r: &Record) -> Vec<(Kind, Id)> {
    super::run::goes_with(m, r)
}

/// Lets go of what's no longer there. A record may still refer to it, but a new one can't.
pub(super) fn sever(m: &Model, r: &mut Record) {
    match r {
        Record::Object(o) if o.icon.as_ref().is_some_and(|i| !m.technologies.contains_key(i)) => Arc::make_mut(o).icon = None,
        Record::Diagram(d) if d.landings.iter().any(|(o, l)| !m.objects.contains_key(o) || !m.diagrams.contains_key(l)) => {
            Arc::make_mut(d).landings.retain(|o, l| m.objects.contains_key(o) && m.diagrams.contains_key(l));
        }
        Record::Flow(f) => {
            let f = Arc::make_mut(f);
            f.steps.iter_mut().for_each(|s| super::flows::sever(m, s));
        }
        Record::Decision(d) => {
            let d = Arc::make_mut(d);
            d.objects.retain(|i| m.objects.contains_key(i));
            d.diagrams.retain(|i| m.diagrams.contains_key(i));
            d.decisions.retain(|i| m.decisions.contains_key(i));
            // drafts are never where a copy is
            d.drafts.clear();
        }
        _ => {}
    }
}

/// A name that isn't taken yet, such as "Shop 2".
pub fn free_name(name: &str, taken: impl Fn(&str) -> bool) -> String {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    // so that a copy of a copy isn't called "Shop 2 2"
    let stem = match name.rsplit_once(' ') {
        Some((s, n)) if n.parse::<u32>().is_ok_and(|n| n > 1) => s.to_string(),
        _ => name,
    };
    (2..).map(|n| format!("{stem} {n}")).find(|n| !taken(&plain_name(n))).unwrap_or(stem)
}

/// A diagram with the same objects in the same places. Only the places are its own.
pub fn copy_of(m: &Model, d: &Diagram, new_id: &mut dyn FnMut() -> Id) -> Diagram {
    let mut ids: HashMap<Id, Id> = HashMap::from([(d.id.clone(), new_id())]);
    let inside = d.placements.values().filter_map(|p| p.inside.as_ref());
    let folded = inside.flat_map(|i| i.placements.keys().chain(i.edges.keys()));
    for id in d.placements.keys().chain(d.edges.keys()).chain(folded) {
        ids.entry(id.clone()).or_insert_with(&mut *new_id);
    }
    let mut r = Record::Diagram(Arc::new(d.clone()));
    sever(m, &mut r);
    remap(&mut r, &ids);
    let Record::Diagram(n) = r else { unreachable!("it's still a diagram") };
    let mut n = Diagram::clone(&n);
    let beside = |name: &str| m.diagrams.values().any(|o| o.scope == d.scope && plain_name(&o.name) == name);
    n.name = free_name(&d.name, beside);
    (n.created, n.updated) = (0, 0);
    n.order = m.diagrams.values().filter(|o| o.scope == d.scope).map(|o| o.order + 1.0).fold(0.0, f64::max);
    n
}

/// Copies of objects that have nothing to do with the originals from then on, and of the connections between them.
/// What's in them isn't copied. Also gives the new id of each.
pub fn clones(m: &Model, objects: &[Id], connections: &[Id], new_id: &mut dyn FnMut() -> Id) -> (Vec<Command>, HashMap<Id, Id>) {
    let mut ids: HashMap<Id, Id> = HashMap::new();
    for o in objects.iter().filter(|o| m.objects.contains_key(*o)) {
        ids.insert(o.clone(), new_id());
    }
    let mut out = vec![];
    let mut taken: BTreeSet<(Id, String)> =
        m.objects.values().filter_map(|o| Some((o.parent.clone()?, plain_name(&o.name)))).collect();
    for o in objects.iter().filter_map(|o| m.objects.get(o)).filter(|o| o.kind != ObjectKind::Root) {
        let parent = o.parent.clone().unwrap_or_default();
        let above: Vec<String> = m.above(&o.id).iter().map(|a| plain_name(&a.name)).collect();
        let instance = o.kind == ObjectKind::Instance;
        let name = if instance { o.name.clone() } else { free_name(&o.name, |n| taken.contains(&(parent.clone(), n.into())) || above.iter().any(|a| a == n)) };
        taken.insert((parent, plain_name(&name)));
        // in the copy of a group rather than in the group, if that's copied as well
        let other = |g: &Id| ids.get(g).unwrap_or(g).clone();
        let (groups, group_parent) = (o.groups.iter().map(other).collect(), o.group_parent.as_ref().map(other));
        let n = Object { id: other(&o.id), name, groups, group_parent, places: vec![], external_id: None, handles: vec![], labels: Default::default(), created: 0, updated: 0, ..Object::clone(o) };
        let n = Object { icon: n.icon.clone().filter(|i| m.technologies.contains_key(i)), ..n };
        out.push(Command::Put { record: Record::Object(Arc::new(n)) });
    }
    for c in connections.iter().filter_map(|c| m.connections.get(c)) {
        let (Some(from), Some(to)) = (ids.get(&c.from), ids.get(&c.to)) else { continue };
        let id = new_id();
        let via = c.via.as_ref().map(|v| ids.get(v).unwrap_or(v).clone());
        let n = Connection { id: id.clone(), from: from.clone(), to: to.clone(), via, external_id: None, handles: vec![], labels: Default::default(), created: 0, updated: 0, ..Connection::clone(c) };
        ids.insert(c.id.clone(), id);
        out.push(Command::Put { record: Record::Connection(Arc::new(n)) });
    }
    (out, ids)
}
