//! Finds places for objects on a diagram when nobody says where they go: in layers, as their connections lead.

use super::{Command, Connection, Diagram, EdgeView, Id, Kind, Level, Model, ObjectKind, Placement, Route, view};
use crate::geom::{Bounds, Pt, add, closest_on_segment, dist, mul, sub};
use crate::layout::{Direction, Layout, Plan, layered};
use crate::text;
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};

/// The room for the frame of a group around what's in it, with its name at the top.
const FRAME: f64 = 40.0;
const HEAD: f64 = 30.0;

/// The room for what's written on a line: its name, and rows of technologies and tags below that.
pub(super) fn room_for(c: &Connection) -> Pt {
    let rows = f64::from(u8::from(!c.technologies.is_empty()) + u8::from(!c.tags.is_empty()));
    if c.name.trim().is_empty() && rows == 0.0 {
        return [0.0; 2];
    }
    let (w, h) = text::measure(5, 16.0, 1.25, &text::wrap(5, 16.0, &c.name, 176.0));
    [w.max(rows * 40.0) + 10.0, h + 10.0 + rows * 30.0]
}

/// The outermost group that something is in, which has the others in it.
fn outer_group(m: &Model, id: &str) -> Option<Id> {
    let o = m.objects.get(id)?;
    let of = std::iter::once(o.clone()).chain(m.above(id)).find_map(|o| o.groups.first().cloned())?;
    Some(m.groups_above(&of).last().cloned().unwrap_or(of))
}

pub(super) type Along<'a> = (&'a Connection, (usize, usize));

/// Where a line goes between two places: its bends, and the middle of what's written on it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Bent {
    pub bends: Vec<Pt>,
    pub label: Option<Pt>,
}

impl Bent {
    pub fn moved(mut self, by: Pt) -> Bent {
        self.bends.iter_mut().chain(&mut self.label).for_each(|p| *p = add(*p, by));
        self
    }
}

/// The fields of a line on a diagram for a way between two boxes, which are given by their middles and sizes.
pub(super) fn as_drawn(w: &Bent, a: (Pt, Pt), z: (Pt, Pt)) -> Value {
    let all: Vec<Pt> = std::iter::once(a.0).chain(w.bends.iter().copied()).chain([z.0]).collect();
    // only what's between the boxes is seen
    let border = |p: Pt, (c, s): (Pt, Pt)| {
        let d = sub(p, c);
        let k = (s[0] / 2.0 / d[0].abs().max(1e-6)).min(s[1] / 2.0 / d[1].abs().max(1e-6)).min(1.0);
        add(c, mul(d, k))
    };
    let mut seen = all.clone();
    let n = seen.len();
    (seen[0], seen[n - 1]) = (border(all[1], a), border(all[n - 2], z));
    let whole: f64 = seen.windows(2).map(|p| dist(p[0], p[1])).sum();
    let at = w.label.map(|l| {
        let mut best = (f64::INFINITY, 0.5);
        let mut before = 0.0;
        for p in seen.windows(2) {
            let near = closest_on_segment(l, p[0], p[1]);
            if dist(near, l) < best.0 {
                best = (dist(near, l), (before + dist(p[0], near)) / whole.max(1.0));
            }
            before += dist(p[0], p[1]);
        }
        (best.1.clamp(0.1, 0.9) * 1000.0).round() / 1000.0
    });
    let at = at.filter(|t| (t - 0.5).abs() > 0.02);
    if w.bends.is_empty() {
        return json!({ "points": null, "x": null, "y": null, "start": null, "end": null, "labelAt": at });
    }
    let [x, y] = all[0].map(f64::round);
    let points: Vec<Pt> = all.iter().map(|p| sub(p.map(f64::round), [x, y])).collect();
    json!({ "points": points, "x": x, "y": y, "start": null, "end": null, "labelAt": at })
}

/// More than this isn't put in layers, as nobody could follow the lines and it'd take too long.
const MOST_BOXES: usize = 250;
const MOST_LINES: usize = 600;

pub(super) fn too_many(boxes: usize, lines: usize) -> bool {
    boxes > MOST_BOXES || lines > MOST_LINES
}

/// The same in rows, in the order they come.
pub(super) fn rows(sizes: &[Pt]) -> (Vec<Pt>, Pt) {
    let columns = (sizes.len() as f64).sqrt().ceil().max(1.0) as usize;
    let (mut out, mut whole, mut y) = (vec![], [0.0f64; 2], 0.0);
    for row in sizes.chunks(columns) {
        let mut x = 0.0;
        for s in row {
            out.push([x + s[0] / 2.0, y + s[1] / 2.0]);
            whole = [whole[0].max(x + s[0]), whole[1].max(y + s[1])];
            x += s[0] + 90.0;
        }
        y = whole[1] + 90.0;
    }
    (out, whole)
}

/// The middles of boxes in layers, starting from the top left corner, and the size of it all.
pub(super) fn layers(sizes: &[Pt], lines: &[Along]) -> (Vec<Pt>, Pt, Vec<Bent>) {
    if too_many(sizes.len(), lines.len()) {
        let (centers, whole) = rows(sizes);
        return (centers, whole, vec![]);
    }
    let edges: Vec<(usize, usize)> = lines.iter().map(|l| l.1).collect();
    let labels: Vec<Pt> = lines.iter().map(|l| room_for(l.0)).collect();
    let l = layered(&Plan { sizes, edges: &edges, labels: &labels, direction: Direction::Down, gap: 90.0, pins: &[] });
    let mut b = Bounds::EMPTY;
    for (c, s) in l.centers.iter().zip(sizes) {
        b = b.union(Bounds::from_corners(sub(*c, mul(*s, 0.5)), add(*c, mul(*s, 0.5))));
    }
    let by = [-b.x1, -b.y1];
    let ways = ways_of(&l, by);
    (l.centers.iter().map(|c| add(*c, by)).collect(), [b.width(), b.height()], ways)
}

/// The ways of lines.
pub(super) fn ways_of(l: &Layout, by: Pt) -> Vec<Bent> {
    l.bends.iter().zip(&l.labels).map(|(b, t)| Bent { bends: b.clone(), label: *t }.moved(by)).collect()
}

/// Where the middles of these are to be, starting from the top left corner. What's in a group stays together: it's laid
/// out by itself, and is a single box to all others. Also has the ways of connections.
fn places(m: &Model, ids: &[Id], size: &dyn Fn(&Id) -> Pt, used: &dyn Fn(&Connection) -> bool) -> (HashMap<Id, Pt>, HashMap<Id, Bent>) {
    let mut parts: Vec<(Option<Id>, Vec<Id>)> = vec![];
    for id in ids {
        let group = outer_group(m, id);
        match parts.iter_mut().find(|p| group.is_some() && p.0 == group) {
            Some(p) => p.1.push(id.clone()),
            None => parts.push((group, vec![id.clone()])),
        }
    }
    let part: HashMap<&Id, usize> = parts.iter().enumerate().flat_map(|(i, p)| p.1.iter().map(move |id| (id, i))).collect();
    let mut lines: Vec<&Connection> = m.connections.values().map(|c| &**c).filter(|c| used(c)).collect();
    // the same model is laid out the same way, whatever ids it got
    lines.sort_by_cached_key(|c| (m.path_of(&c.from), m.path_of(&c.to), c.name.clone()));
    let mut inner: Vec<(Vec<Pt>, Pt)> = vec![];
    let mut within: Vec<Vec<(Id, Bent)>> = vec![];
    for (group, all) in &parts {
        let index: HashMap<&Id, usize> = all.iter().enumerate().map(|(i, a)| (a, i)).collect();
        let at = |id: &Id| index.get(id).copied();
        let mine: Vec<Along> = lines.iter().filter_map(|c| Some((*c, (at(&c.from)?, at(&c.to)?)))).collect();
        let sizes: Vec<Pt> = all.iter().map(size).collect();
        let (mut centers, mut whole, ways) = layers(&sizes, &mine);
        let by = if group.is_some() { [FRAME, FRAME + HEAD] } else { [0.0; 2] };
        within.push(mine.iter().zip(ways).map(|(l, w)| (l.0.id.clone(), w.moved(by))).collect());
        if group.is_some() {
            centers.iter_mut().for_each(|c| *c = add(*c, [FRAME, FRAME + HEAD]));
            whole = add(whole, [2.0 * FRAME, 2.0 * FRAME + HEAD]);
        }
        inner.push((centers, whole));
    }
    let between: Vec<Along> = lines.iter().filter_map(|c| Some((*c, (*part.get(&c.from)?, *part.get(&c.to)?)))).filter(|l| l.1.0 != l.1.1).collect();
    let sizes: Vec<Pt> = inner.iter().map(|i| i.1).collect();
    let (centers, _, ways) = layers(&sizes, &between);
    let mut out = HashMap::new();
    let mut lead: HashMap<Id, Bent> = between.iter().zip(ways).map(|(l, w)| (l.0.id.clone(), w)).collect();
    for (i, (_, all)) in parts.iter().enumerate() {
        let corner = sub(centers[i], mul(sizes[i], 0.5));
        out.extend(all.iter().zip(&inner[i].0).map(|(id, c)| (id.clone(), add(corner, *c))));
        lead.extend(within[i].drain(..).map(|(c, w)| (c, w.moved(corner))));
    }
    (out, lead)
}

/// Groups have no place of their own, as they go around what's in them.
fn is_frame(m: &Model, id: &str) -> bool {
    m.objects.get(id).is_some_and(|o| o.kind == ObjectKind::Group)
}

/// Puts objects on a diagram, below what's there already, and draws those connections between what's on it then that are
/// `used`. What's on it stays where it is.
pub fn lay_out(m: &Model, d: &Diagram, objects: &[Id], used: &dyn Fn(&Connection) -> bool, new_id: &mut dyn FnMut() -> Id) -> Vec<Command> {
    let (now, new, lines) = laid_out(m, d, objects, used, new_id);
    let mut out: Vec<Command> = new.into_iter().map(|p| Command::Place { diagram: d.id.clone(), placement: p }).collect();
    out.extend(lines.into_iter().map(|e| Command::Show { diagram: d.id.clone(), edge: e }));
    if d.level == Level::Deployment {
        // nodes go around what's on them, so nothing can be told of one without the others
        out.extend(super::deployment::nested(m, &now));
    }
    out
}

/// The diagram with all of that on it, and what's new there.
pub(super) fn laid_out(m: &Model, d: &Diagram, objects: &[Id], used: &dyn Fn(&Connection) -> bool, new_id: &mut dyn FnMut() -> Id) -> (Diagram, Vec<Placement>, Vec<EdgeView>) {
    let mut there: HashSet<&Id> = d.placements.values().map(|p| &p.object).collect();
    let mut new: Vec<Id> = objects.iter().filter(|id| m.objects.contains_key(*id) && there.insert(id)).cloned().collect();
    new.sort_by_cached_key(|id| (m.objects[id].kind, m.path_of(id).to_lowercase(), id.clone()));
    let (frames, boxes): (Vec<Id>, Vec<Id>) = new.into_iter().partition(|id| is_frame(m, id));
    let size = |id: &Id| view::first_size(m.objects[id].kind);
    let (at, _) = places(m, &boxes, &size, used);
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
        out.push(p);
    }
    let lines = lines_between(m, &now, used, new_id);
    now.edges.extend(lines.iter().map(|e| (e.id.clone(), e.clone())));
    (now, out, lines)
}

/// Draws the connections that are `used` and between what's on a diagram, as far as they aren't on it.
pub fn draw_lines(m: &Model, d: &Diagram, used: &dyn Fn(&Connection) -> bool, new_id: &mut dyn FnMut() -> Id) -> Vec<Command> {
    lines_between(m, d, used, new_id).into_iter().map(|edge| Command::Show { diagram: d.id.clone(), edge }).collect()
}

fn lines_between(m: &Model, d: &Diagram, used: &dyn Fn(&Connection) -> bool, new_id: &mut dyn FnMut() -> Id) -> Vec<EdgeView> {
    if d.level == Level::Deployment {
        let mut all: Vec<_> = m.routes_on(d).into_iter().filter(|w| !w.lower && w.shown.is_none() && m.connections.get(&w.connection).is_some_and(|c| used(c))).collect();
        all.sort_by_cached_key(|w| (m.name_of(Kind::Connection, &w.connection).to_lowercase(), w.connection.clone(), w.from.clone(), w.to.clone()));
        return all.into_iter().map(|w| EdgeView { id: new_id(), connection: w.connection, from: w.from, to: w.to, ..Default::default() }).collect();
    }
    let at: HashMap<&Id, &Id> = d.placements.values().map(|p| (&p.object, &p.id)).collect();
    let drawn: HashSet<&Id> = d.edges.values().map(|e| &e.connection).collect();
    let mut all: Vec<&Connection> = m.connections.values().map(|c| &**c).filter(|c| used(c) && !drawn.contains(&c.id) && at.contains_key(&c.from) && at.contains_key(&c.to)).collect();
    all.sort_by_cached_key(|c| (c.name.to_lowercase(), c.id.clone()));
    all.into_iter().map(|c| EdgeView { id: new_id(), connection: c.id.clone(), from: at[&c.from].clone(), to: at[&c.to].clone(), ..Default::default() }).collect()
}

/// Arranges all of a diagram anew. Lines that were bent by hand only bend again where something is in their way.
pub fn arranged(m: &Model, d: &Diagram) -> Option<Command> {
    if d.level == Level::Deployment {
        return super::deployment::nested(m, d);
    }
    let shown: HashSet<&Id> = d.edges.values().map(|e| &e.connection).collect();
    let drawn = |c: &Connection| shown.contains(&c.id);
    let mut ids: Vec<Id> = d.placements.values().filter(|p| !is_frame(m, &p.object) && !p.inside.as_ref().is_some_and(|i| i.open)).map(|p| p.object.clone()).collect();
    // the same model is laid out the same way, whatever ids it got
    ids.sort_by_cached_key(|id| (m.objects.get(id).map(|o| (o.kind, m.path_of(id).to_lowercase())), id.clone()));
    let sizes: HashMap<&Id, Pt> = d.placements.values().rev().map(|p| (&p.object, [p.width, p.height])).collect();
    let size = |id: &Id| sizes.get(id).copied().unwrap_or(view::SIZE);
    let (at, ways) = places(m, &ids, &size, &drawn);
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
    let lines: Map<String, Value> = d.edges.values().map(|e| {
        let place = |p: &Id| d.placements.get(p).and_then(|p| Some((add([left, top], *at.get(&p.object)?), [p.width, p.height])));
        // a line that shows something inside, or that has corners, finds its way by itself
        let own = |p: &Id, o: &Id| d.placements.get(p).is_some_and(|p| p.object == *o);
        let c = m.connections.get(&e.connection).filter(|c| e.route != Route::Orthogonal && own(&e.from, &c.from) && own(&e.to, &c.to));
        let way = c.and_then(|c| ways.get(&c.id)).cloned().unwrap_or_default().moved([left, top]);
        let v = match (place(&e.from), place(&e.to)) {
            (Some(a), Some(z)) => as_drawn(&way, a, z),
            _ => json!({ "points": null, "x": null, "y": null, "start": null, "end": null, "labelAt": null }),
        };
        (e.id.clone(), v)
    }).collect();
    let mut fields = Map::from_iter([("placements".to_string(), Value::Object(to))]);
    if !lines.is_empty() {
        fields.insert("edges".into(), Value::Object(lines));
    }
    Some(Command::Patch { kind: Kind::Diagram, id: d.id.clone(), fields })
}
