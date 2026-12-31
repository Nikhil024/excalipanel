//! Connections between things that are inside of what a diagram shows, and opening objects to show what's in them.
//!
//! A connection is lower where one of its ends isn't on the diagram itself, but something is that the end is in.

use super::{Command, Connection, Diagram, EdgeView, Graph, Id, Inside, Kind, Level, Model, ObjectKind, Placement, is_boundary, view};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// How a connection could be drawn on a diagram.
#[derive(Clone, Debug, PartialEq)]
pub struct Way {
    pub connection: Id,
    /// The placements it goes between.
    pub from: Id,
    pub to: Id,
    pub lower: bool,
    /// Its line, if it has one.
    pub shown: Option<Id>,
}

/// The connections of an object: those of its own, and those of what's in it with something outside of it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Counts {
    pub direct: usize,
    pub lower: usize,
}

impl Model {
    /// What stands for an object on a diagram: itself, or else the nearest that it's in.
    pub fn stands_for(&self, d: &Diagram, object: &str) -> Option<Id> {
        let at = |id: &str| d.placements.values().find(|p| p.object == id).map(|p| p.id.clone());
        at(object).or_else(|| self.above(object).iter().find_map(|o| at(&o.id)))
    }

    /// How a connection is drawn on a diagram, unless there's nothing to draw it between.
    pub fn route_on(&self, d: &Diagram, c: &Connection) -> Option<Way> {
        let (from, to) = (self.stands_for(d, &c.from)?, self.stands_for(d, &c.to)?);
        let object = |p: &Id| &d.placements[p].object;
        let nested = self.is_within(object(&from), object(&to)) || self.is_within(object(&to), object(&from));
        let lower = *object(&from) != c.from || *object(&to) != c.to;
        let shown = d.edges.values().find(|e| e.connection == c.id).map(|e| e.id.clone());
        (!nested).then(|| Way { connection: c.id.clone(), from, to, lower, shown })
    }

    /// All connections that can be drawn on a diagram, the direct ones first.
    pub fn routes_on(&self, d: &Diagram) -> Vec<Way> {
        let mut all: Vec<Way> = self.connections.values().flat_map(|c| self.ways_on(d, c)).collect();
        all.sort_by_cached_key(|r| (r.lower, self.name_of(Kind::Connection, &r.connection).to_lowercase(), r.connection.clone(), r.from.clone(), r.to.clone()));
        all
    }

    /// Each connection counts once, however often it's drawn.
    pub fn counts(&self, g: &Graph, object: &str) -> Counts {
        let direct = |id: &str| g.outgoing(id).iter().chain(g.incoming(id)).cloned().collect::<std::collections::BTreeSet<Id>>();
        let own = direct(object);
        let inside: std::collections::BTreeSet<Id> = g.with_inside(object).iter().skip(1).flat_map(|o| direct(o)).collect();
        let leaves = |c: &&Id| {
            let c = &self.connections[*c];
            self.is_within(&c.from, object) != self.is_within(&c.to, object)
        };
        Counts { direct: own.len(), lower: inside.iter().filter(|c| !own.contains(*c)).filter(leaves).count() }
    }
}

fn edge_fields(r: &Way) -> Value {
    let mut f = json!({ "from": r.from, "to": r.to, "lower": r.lower });
    // it goes another way now
    for k in ["points", "x", "y", "start", "end"] {
        f[k] = Value::Null;
    }
    if !r.lower {
        f["lower"] = Value::Null;
    }
    f
}

fn patch(d: &Diagram, key: &str, fields: Map<String, Value>) -> Command {
    let mut f = Map::new();
    f.insert(key.into(), Value::Object(fields));
    Command::Patch { kind: Kind::Diagram, id: d.id.clone(), fields: f }
}

/// Has the lines of a diagram go to what's nearest to their connection's ends, and takes those off that have nowhere to
/// go. Also tells which connections these are.
pub fn reattach(m: &Model, d: &Diagram) -> (Vec<Command>, Vec<Id>) {
    let (mut fields, mut gone, mut lost) = (Map::new(), vec![], vec![]);
    for e in d.edges.values() {
        let Some(c) = m.connections.get(&e.connection) else { continue };
        if d.level == Level::Deployment {
            // it's for these two instances, and others have lines of their own
            let object = |p: &Id| d.placements.get(p).and_then(|p| m.objects.get(&p.object));
            let stands = |p: &Id, end: &Id| object(p).is_some_and(|o| m.is_within(end, &o.id) || m.is_within(end, &m.meant(o).id));
            if !stands(&e.from, &c.from) || !stands(&e.to, &c.to) {
                gone.push(Command::Hide { diagram: d.id.clone(), edge: e.id.clone() });
                lost.push(c.id.clone());
            }
            continue;
        }
        match m.route_on(d, c) {
            Some(r) if r.from != e.from || r.to != e.to || r.lower != e.lower => drop(fields.insert(e.id.clone(), edge_fields(&r))),
            Some(_) => {}
            None => {
                gone.push(Command::Hide { diagram: d.id.clone(), edge: e.id.clone() });
                lost.push(c.id.clone());
            }
        }
    }
    if !fields.is_empty() {
        gone.insert(0, patch(d, "edges", fields));
    }
    (gone, lost)
}

/// Whether an object can be opened on a diagram, to show what's in it.
pub fn can_open(m: &Model, d: &Diagram, p: &Placement) -> bool {
    // nodes always are
    let shut = m.objects.get(&p.object).is_some_and(|o| !o.kind.is_deployed());
    shut && m.objects.values().any(|o| o.parent.as_ref() == Some(&p.object) && d.level.shows(o.kind))
}

/// Shows what's in an object on a diagram, as it was the last time, or else all of it.
pub fn open(m: &Model, d: &Diagram, placement: &str, new_id: &mut dyn FnMut() -> Id) -> Vec<Command> {
    let Some(p) = d.placements.get(placement).filter(|p| can_open(m, d, p)) else { return vec![] };
    let was = p.inside.clone().unwrap_or(Inside { width: p.width, height: p.height, ..Default::default() });
    if was.open {
        return vec![];
    }
    let mut after = d.clone();
    let mut placements = Map::new();
    let there = |o: &str| d.placements.values().any(|p| p.object == o);
    let top = d.placements.values().map(|p| p.z).fold(0.0, f64::max) + 1.0;
    let mut add = |p: Placement| {
        after.placements.insert(p.id.clone(), p.clone());
        placements.insert(p.id.clone(), json!(p));
    };
    for i in was.placements.values().filter(|i| !there(&i.object) && m.is_within(&i.object, &p.object)) {
        add(i.clone());
    }
    if was.placements.is_empty() {
        let mut inside: Vec<_> = m.objects.values().filter(|o| o.parent.as_ref() == Some(&p.object) && !there(&o.id) && d.level.shows(o.kind)).collect();
        inside.sort_by_cached_key(|o| (o.kind, o.name.to_lowercase(), o.id.clone()));
        let [w, h] = view::SIZE;
        let columns = (inside.len() as f64).sqrt().ceil().max(1.0) as usize;
        for (i, o) in inside.into_iter().enumerate() {
            let at = [p.x + 26.0 + (i % columns) as f64 * (w + 130.0), p.y + 46.0 + (i / columns) as f64 * (h + 60.0)];
            add(Placement { id: new_id(), object: o.id.clone(), x: at[0], y: at[1], width: w, height: h, z: top + i as f64, ..Default::default() });
        }
    }
    let state = Inside { open: true, placements: BTreeMap::new(), edges: BTreeMap::new(), ..was.clone() };
    placements.insert(p.id.clone(), json!({ "inside": null }));
    let mut out = vec![patch(d, "placements", placements)];
    let mut f = Map::new();
    f.insert(p.id.clone(), json!({ "inside": state }));
    out.push(patch(d, "placements", f));
    // those that went to it as a whole go to what's in it now, on the way they had
    let mut edges = Map::new();
    let inner = |id: &Id| after.placements.contains_key(id);
    for e in was.edges.values().filter(|e| inner(&e.from) && inner(&e.to)) {
        let Some(c) = m.connections.get(&e.connection) else { continue };
        let Some(r) = m.route_on(&after, c).filter(|r| r.from == e.from && r.to == e.to) else { continue };
        let was_outside = m.is_within(&c.from, &p.object) != m.is_within(&c.to, &p.object);
        match d.edges.values().find(|s| s.connection == e.connection) {
            Some(s) => {
                let mut v = json!(EdgeView { id: s.id.clone(), lower: r.lower, ..e.clone() });
                for k in ["points", "x", "y", "start", "end", "style", "lower", "route", "labelAt"] {
                    if v.get(k).is_none() {
                        v[k] = Value::Null;
                    }
                }
                edges.insert(s.id.clone(), v);
            }
            // it was taken off since
            None if was_outside => {}
            None => drop(edges.insert(e.id.clone(), json!(e))),
        }
    }
    let known: Vec<Id> = edges.values().filter_map(|e| e["connection"].as_str().map(Id::from)).collect();
    for e in d.edges.values().filter(|e| (e.from == p.id || e.to == p.id) && !known.contains(&e.connection)) {
        if let Some(r) = m.connections.get(&e.connection).and_then(|c| m.route_on(&after, c)).filter(|r| r.from != e.from || r.to != e.to) {
            edges.insert(e.id.clone(), edge_fields(&r));
        }
    }
    // what's between the things in it is of use at once
    if was.placements.is_empty() {
        for c in m.connections.values().filter(|c| m.is_within(&c.from, &p.object) && m.is_within(&c.to, &p.object)) {
            if let Some(r) = m.route_on(&after, c).filter(|r| !r.lower && r.shown.is_none()) {
                let id = new_id();
                edges.insert(id.clone(), json!(EdgeView { id, connection: c.id.clone(), from: r.from, to: r.to, ..Default::default() }));
            }
        }
    }
    if !edges.is_empty() {
        out.push(patch(d, "edges", edges));
    }
    out
}

/// Shows an opened object as one box again. What was in it is remembered.
pub fn close(m: &Model, d: &Diagram, placement: &str) -> Vec<Command> {
    let Some(p) = d.placements.get(placement) else { return vec![] };
    let Some(was) = p.inside.as_ref().filter(|i| i.open) else { return vec![] };
    let within = |o: &str| o != p.object && m.is_within(o, &p.object);
    let inner: BTreeMap<Id, Placement> = d.placements.iter().filter(|(_, i)| within(&i.object)).map(|(k, v)| (k.clone(), v.clone())).collect();
    let edges: BTreeMap<Id, EdgeView> =
        d.edges.iter().filter(|(_, e)| inner.contains_key(&e.from) || inner.contains_key(&e.to)).map(|(k, v)| (k.clone(), v.clone())).collect();
    let mut after = d.clone();
    after.placements.retain(|id, _| !inner.contains_key(id));
    let (mut lines, mut left) = (Map::new(), Map::new());
    for (id, e) in &edges {
        match m.connections.get(&e.connection).and_then(|c| m.route_on(&after, c)) {
            Some(r) => lines.insert(id.clone(), edge_fields(&r)),
            None => lines.insert(id.clone(), Value::Null),
        };
    }
    for id in inner.keys() {
        left.insert(id.clone(), Value::Null);
    }
    let state = Inside { open: false, placements: inner, edges, ..was.clone() };
    left.insert(p.id.clone(), json!({ "inside": null, "width": was.width, "height": was.height }));
    let mut f = Map::new();
    f.insert(p.id.clone(), json!({ "inside": state }));
    let mut out = vec![];
    if !lines.is_empty() {
        out.push(patch(d, "edges", lines));
    }
    out.push(patch(d, "placements", left));
    out.push(patch(d, "placements", f));
    out
}

/// Whether what's shown is a group or an opened object that something can be put in.
pub fn frame_at(m: &Model, d: &Diagram, p: super::super::geom::Pt) -> Option<Id> {
    let inside = |b: &&Placement| {
        m.objects.get(&b.object).is_some_and(|o| is_boundary(o, b) && o.kind != ObjectKind::Group)
            && (b.x..b.x + b.width).contains(&p[0])
            && (b.y..b.y + b.height).contains(&p[1])
    };
    let area = |b: &&Placement| b.width * b.height;
    d.placements.values().filter(inside).min_by(|a, b| area(a).total_cmp(&area(b))).map(|b| b.object.clone())
}
