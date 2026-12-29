//! Finds places for objects on a diagram when nobody says where they go: in layers, as their connections lead.

use super::{Command, Connection, Diagram, EdgeView, Id, Kind, Model, ObjectKind, Placement, view};
use crate::geom::{Bounds, Pt, add, mul, sub};
use crate::layout::{Direction, Plan, layered};
use crate::text;
use serde_json::{Map, Value, json};
use std::collections::HashMap;

/// The room for the frame of a group around what's in it, with its name at the top.
const FRAME: f64 = 40.0;
const HEAD: f64 = 30.0;

/// The room for what's written on a line.
fn room_for(name: &str) -> Pt {
    if name.trim().is_empty() {
        return [0.0; 2];
    }
    let (w, h) = text::measure(5, 16.0, 1.25, &text::wrap(5, 16.0, name, 176.0));
    [w + 10.0, h + 10.0]
}

/// The outermost group that something is in, which has the others in it.
fn outer_group(m: &Model, id: &str) -> Option<Id> {
    let o = m.objects.get(id)?;
    let of = std::iter::once(o.clone()).chain(m.above(id)).find_map(|o| o.groups.first().cloned())?;
    Some(m.groups_above(&of).last().cloned().unwrap_or(of))
}

type Line<'a> = (&'a Connection, (usize, usize));

/// The middles of boxes in layers, starting from the top left corner, and the size of it all.
fn layers(sizes: &[Pt], lines: &[Line]) -> (Vec<Pt>, Pt) {
    let edges: Vec<(usize, usize)> = lines.iter().map(|l| l.1).collect();
    let labels: Vec<Pt> = lines.iter().map(|l| room_for(&l.0.name)).collect();
    let l = layered(&Plan { sizes, edges: &edges, labels: &labels, direction: Direction::Down, gap: 90.0, pins: &[] });
    let mut b = Bounds::EMPTY;
    for (c, s) in l.centers.iter().zip(sizes) {
        b = b.union(Bounds::from_corners(sub(*c, mul(*s, 0.5)), add(*c, mul(*s, 0.5))));
    }
    (l.centers.iter().map(|c| sub(*c, [b.x1, b.y1])).collect(), [b.width(), b.height()])
}

/// Where the middles of these are to be, starting from the top left corner. What's in a group stays together: it's laid
/// out by itself, and is a single box to all others.
fn places(m: &Model, ids: &[Id], size: &dyn Fn(&Id) -> Pt, used: &dyn Fn(&Connection) -> bool) -> HashMap<Id, Pt> {
    let mut parts: Vec<(Option<Id>, Vec<Id>)> = vec![];
    for id in ids {
        let group = outer_group(m, id);
        match parts.iter_mut().find(|p| p.0.is_some() && p.0 == group) {
            Some(p) => p.1.push(id.clone()),
            None => parts.push((group, vec![id.clone()])),
        }
    }
    let part: HashMap<&Id, usize> = parts.iter().enumerate().flat_map(|(i, p)| p.1.iter().map(move |id| (id, i))).collect();
    let mut lines: Vec<&Connection> = m.connections.values().map(|c| &**c).filter(|c| used(c)).collect();
    // the same model is laid out the same way, whatever ids it got
    lines.sort_by_cached_key(|c| (m.path_of(&c.from), m.path_of(&c.to), c.name.clone()));
    let mut inner: Vec<(Vec<Pt>, Pt)> = vec![];
    for (group, all) in &parts {
        let at = |id: &Id| all.iter().position(|a| a == id);
        let mine: Vec<Line> = lines.iter().filter_map(|c| Some((*c, (at(&c.from)?, at(&c.to)?)))).collect();
        let sizes: Vec<Pt> = all.iter().map(size).collect();
        let (mut centers, mut whole) = layers(&sizes, &mine);
        if group.is_some() {
            centers.iter_mut().for_each(|c| *c = add(*c, [FRAME, FRAME + HEAD]));
            whole = add(whole, [2.0 * FRAME, 2.0 * FRAME + HEAD]);
        }
        inner.push((centers, whole));
    }
    let between: Vec<Line> = lines.iter().filter_map(|c| Some((*c, (*part.get(&c.from)?, *part.get(&c.to)?)))).filter(|l| l.1.0 != l.1.1).collect();
    let sizes: Vec<Pt> = inner.iter().map(|i| i.1).collect();
    let (centers, _) = layers(&sizes, &between);
    let mut out = HashMap::new();
    for (i, (_, all)) in parts.iter().enumerate() {
        let corner = sub(centers[i], mul(sizes[i], 0.5));
        out.extend(all.iter().zip(&inner[i].0).map(|(id, c)| (id.clone(), add(corner, *c))));
    }
    out
}

/// Groups have no place of their own, as they go around what's in them.
fn is_frame(m: &Model, id: &str) -> bool {
    m.objects.get(id).is_some_and(|o| o.kind == ObjectKind::Group)
}

/// Puts objects on a diagram, below what's there already, and draws those connections between what's on it then that are
/// `used`. What's on it stays where it is.
pub fn lay_out(m: &Model, d: &Diagram, objects: &[Id], used: &dyn Fn(&Connection) -> bool, new_id: &mut dyn FnMut() -> Id) -> Vec<Command> {
    let there = |id: &Id| d.placements.values().any(|p| p.object == *id);
    let mut new: Vec<Id> = vec![];
    for id in objects.iter().filter(|id| m.objects.contains_key(*id) && !there(id)) {
        if !new.contains(id) {
            new.push(id.clone());
        }
    }
    new.sort_by_cached_key(|id| (m.objects[id].kind, m.path_of(id).to_lowercase(), id.clone()));
    let (frames, boxes): (Vec<Id>, Vec<Id>) = new.into_iter().partition(|id| is_frame(m, id));
    let size = |id: &Id| view::first_size(m.objects[id].kind);
    let at = places(m, &boxes, &size, used);
    let b = d.placements.values().fold(Bounds::EMPTY, |b, p| b.union(Bounds::from_corners([p.x, p.y], [p.x + p.width, p.y + p.height])));
    let drawn = d.under.iter().chain(&d.drawing).fold(b, |b, e| b.union(crate::shape::scene_bounds(e)));
    let corner = if drawn.is_empty() { [0.0, 0.0] } else { [drawn.x1, drawn.y2 + 100.0] };
    let mut z = d.placements.values().map(|p| p.z + 1.0).fold(0.0, f64::max);
    let mut now = d.clone();
    let mut out = vec![];
    for id in frames.iter().chain(&boxes) {
        let [width, height] = size(id);
        let c = at.get(id).copied().unwrap_or([width / 2.0, height / 2.0]);
        let [x, y] = add(corner, sub(c, [width / 2.0, height / 2.0])).map(f64::round);
        let p = Placement { id: new_id(), object: id.clone(), x, y, width, height, z, ..Default::default() };
        z += 1.0;
        now.placements.insert(p.id.clone(), p.clone());
        out.push(Command::Place { diagram: d.id.clone(), placement: p });
    }
    out.extend(draw_lines(m, &now, used, new_id));
    out
}

/// Draws the connections that are `used` and between what's on a diagram, as far as they aren't on it.
pub fn draw_lines(m: &Model, d: &Diagram, used: &dyn Fn(&Connection) -> bool, new_id: &mut dyn FnMut() -> Id) -> Vec<Command> {
    let ways = m.routes_on(d).into_iter().filter(|w| !w.lower && w.shown.is_none() && m.connections.get(&w.connection).is_some_and(|c| used(c)));
    let edge = |w: super::Way, id: Id| EdgeView { id, connection: w.connection, from: w.from, to: w.to, ..Default::default() };
    ways.map(|w| Command::Show { diagram: d.id.clone(), edge: edge(w, new_id()) }).collect()
}

/// Arranges all of a diagram anew. Lines that were bent by hand are straight again.
pub fn arranged(m: &Model, d: &Diagram) -> Option<Command> {
    let drawn = |c: &Connection| d.edges.values().any(|e| e.connection == c.id);
    let ids: Vec<Id> = d.placements.values().filter(|p| !is_frame(m, &p.object) && !p.inside.as_ref().is_some_and(|i| i.open)).map(|p| p.object.clone()).collect();
    let size = |id: &Id| d.placements.values().find(|p| p.object == *id).map_or(view::SIZE, |p| [p.width, p.height]);
    let at = places(m, &ids, &size, &drawn);
    let left = d.placements.values().map(|p| p.x).fold(f64::INFINITY, f64::min);
    let top = d.placements.values().map(|p| p.y).fold(f64::INFINITY, f64::min);
    let mut to = Map::new();
    for p in d.placements.values() {
        if let Some(c) = at.get(&p.object) {
            let [x, y] = add([left, top], sub(*c, mul([p.width, p.height], 0.5))).map(f64::round);
            to.insert(p.id.clone(), json!({ "x": x, "y": y }));
        }
    }
    if to.is_empty() {
        return None;
    }
    let free = json!({ "points": null, "x": null, "y": null, "start": null, "end": null });
    let lines: Map<String, Value> = d.edges.keys().map(|e| (e.clone(), free.clone())).collect();
    let mut fields = Map::from_iter([("placements".to_string(), Value::Object(to))]);
    if !lines.is_empty() {
        fields.insert("edges".into(), Value::Object(lines));
    }
    Some(Command::Patch { kind: Kind::Diagram, id: d.id.clone(), fields })
}
