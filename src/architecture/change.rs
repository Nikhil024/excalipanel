//! Changes that touch more than what they're about, with what comes of them, to be looked at before they're made.

use super::{
    Command, Connection, Diagram, Error, Id, Kind, Model, Object, ObjectKind, Placement, Record, plain_name, reattach, tried,
};
use serde_json::{Map, Value, json};
use std::collections::{BTreeSet, HashMap};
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
                match after.objects.get(&d.scope).and_then(|o| o.kind.level_inside()) {
                    Some(l) if l != d.level => {
                        more.push(Command::Patch { kind: Kind::Diagram, id: d.id.clone(), fields: fields(json!({ "level": l })) });
                    }
                    _ => {
                        effects.push(Effect::DiagramGone(d.name.clone()));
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
    let Some(level) = m.objects.get(scope).and_then(|o| o.kind.level_inside()) else {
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

/// Puts other ids in place of those in the map, wherever they are.
pub fn remapped(v: &Value, ids: &HashMap<Id, Id>) -> Value {
    match v {
        Value::String(s) => Value::String(ids.get(s).unwrap_or(s).clone()),
        Value::Array(l) => l.iter().map(|v| remapped(v, ids)).collect(),
        Value::Object(o) => Value::Object(o.iter().map(|(k, v)| (ids.get(k).unwrap_or(k).clone(), remapped(v, ids))).collect()),
        v => v.clone(),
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
    let v = remapped(&serde_json::to_value(d).expect("plain data"), &ids);
    let mut n: Diagram = serde_json::from_value(v).expect("only the ids are others");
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
        let name = free_name(&o.name, |n| taken.contains(&(parent.clone(), n.into())) || above.iter().any(|a| a == n));
        taken.insert((parent, plain_name(&name)));
        // in the copy of a group rather than in the group, if that's copied as well
        let other = |g: &Id| ids.get(g).unwrap_or(g).clone();
        let (groups, group_parent) = (o.groups.iter().map(other).collect(), o.group_parent.as_ref().map(other));
        let n = Object { id: other(&o.id), name, groups, group_parent, external_id: None, created: 0, updated: 0, ..Object::clone(o) };
        out.push(Command::Put { record: Record::Object(Arc::new(n)) });
    }
    for c in connections.iter().filter_map(|c| m.connections.get(c)) {
        let (Some(from), Some(to)) = (ids.get(&c.from), ids.get(&c.to)) else { continue };
        let id = new_id();
        let via = c.via.as_ref().map(|v| ids.get(v).unwrap_or(v).clone());
        let n = Connection { id: id.clone(), from: from.clone(), to: to.clone(), via, external_id: None, created: 0, updated: 0, ..Connection::clone(c) };
        ids.insert(c.id.clone(), id);
        out.push(Command::Put { record: Record::Connection(Arc::new(n)) });
    }
    (out, ids)
}
