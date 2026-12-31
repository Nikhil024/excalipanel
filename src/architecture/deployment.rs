//! What runs where. An environment has nodes, nodes have others in them and instances of systems, apps and stores.
//!
//! An instance has nothing of its own but its place, how many of it there are, and what's written about it there. Its name,
//! technologies and connections are those of what it's an instance of. So lines between instances are worked out from the
//! connections of these, and only nodes have connections of their own.

use super::arrange::{Bent, as_drawn, room_for, rows, too_many, ways_of};
use super::boundary::{ROOM, TOP};
use super::{
    Command, Connection, Diagram, EdgeView, Environment, Graph, Id, Kind, Level, Model, Object, ObjectKind, Placement, Record, Route, Subtype, Way, arranged, draw_lines, lay_out,
    plain_name, tried, view,
};
use crate::geom::{Bounds, Pt, add, dist, mul, sub};
use crate::layout::{Direction, Pin, Plan, crosses, layered, straighten};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

impl Model {
    /// The environments in the order the user gave them.
    pub fn environments_in_order(&self) -> Vec<Arc<Environment>> {
        let mut all: Vec<Arc<Environment>> = self.environments.values().cloned().collect();
        all.sort_by(|a, b| a.order.total_cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
        all
    }

    /// The nodes that something is on, the outermost first, as in "AWS / eu-central-1 / Cluster".
    pub fn nodes_of(&self, id: &str) -> String {
        let above = self.above(id);
        above.iter().rev().map(|o| o.name.as_str()).collect::<Vec<_>>().join(" / ")
    }

    /// How many of an instance or a node there are in all, with those of the nodes it's on.
    pub fn total_count(&self, id: &str) -> u64 {
        let own = self.objects.get(id).and_then(|o| o.count).unwrap_or(1);
        self.above(id).iter().fold(u64::from(own), |n, o| n.saturating_mul(u64::from(o.count.unwrap_or(1))))
    }

    /// All the ways a connection can be drawn on a diagram. It's one at most, except for where things run: there it's between
    /// the instances of its ends that are nearest to each other, and wherever it's drawn already.
    pub fn ways_on(&self, d: &Diagram, c: &Connection) -> Vec<Way> {
        let own = |id: &Id| self.objects.get(id).is_some_and(|o| o.kind.is_deployed());
        if d.level != Level::Deployment || own(&c.from) || own(&c.to) {
            return self.route_on(d, c).into_iter().collect();
        }
        /// An end of the line: the placement, whether something inside of it is meant, and the nodes it's on, the outermost first.
        struct End<'a> {
            place: &'a Placement,
            lower: bool,
            of: &'a Id,
            nodes: Vec<Id>,
        }
        let ends = |id: &Id| -> Vec<End> {
            let stands = |p: &'_ Placement| {
                let of = self.objects.get(&p.object)?.of.as_ref()?;
                self.is_within(id, of).then_some(of)
            };
            let nodes = |p: &Placement| self.above(&p.object).iter().rev().map(|o| o.id.clone()).collect();
            let all = d.placements.values().filter_map(|p| Some((p, stands(p)?)));
            let mut all: Vec<End> = all.map(|(p, of)| End { place: p, lower: of != id, of, nodes: nodes(p) }).collect();
            // the thing itself rather than what it's in
            if all.iter().any(|e| !e.lower) {
                all.retain(|e| !e.lower);
            }
            all
        };
        let (from, to) = (ends(&c.from), ends(&c.to));
        let near = |a: &End, b: &End| a.nodes.iter().zip(&b.nodes).take_while(|(x, y)| x == y).count();
        let mut pairs: BTreeSet<(usize, usize)> = BTreeSet::new();
        // each has one that it goes to and one that it comes from, or several that are as near
        for (i, a) in from.iter().enumerate() {
            let most = to.iter().map(|b| near(a, b)).max();
            pairs.extend(to.iter().enumerate().filter(|(_, b)| Some(near(a, b)) == most).map(|(j, _)| (i, j)));
        }
        for (j, b) in to.iter().enumerate() {
            if !pairs.iter().any(|p| p.1 == j) {
                let most = from.iter().map(|a| near(a, b)).max();
                pairs.extend(from.iter().enumerate().filter(|(_, a)| Some(near(a, b)) == most).map(|(i, _)| (i, j)));
            }
        }
        let shown = |a: &str, b: &str| d.edges.values().find(|e| e.connection == c.id && e.from == a && e.to == b).map(|e| e.id.clone());
        let mut out: Vec<Way> = vec![];
        for (a, b) in pairs.into_iter().map(|(i, j)| (&from[i], &to[j])) {
            if self.is_within(a.of, b.of) || self.is_within(b.of, a.of) {
                continue;
            }
            let shown = shown(&a.place.id, &b.place.id);
            out.push(Way { connection: c.id.clone(), from: a.place.id.clone(), to: b.place.id.clone(), lower: a.lower || b.lower, shown });
        }
        for e in d.edges.values().filter(|e| e.connection == c.id) {
            if !out.iter().any(|w| w.shown.as_ref() == Some(&e.id)) {
                out.push(Way { connection: c.id.clone(), from: e.from.clone(), to: e.to.clone(), lower: e.lower, shown: Some(e.id.clone()) });
            }
        }
        out
    }
}

/// The instances of something and of what's in it, by environment and place.
pub fn runs_on(m: &Model, g: &Graph, object: &str) -> Vec<Id> {
    let mut all: Vec<Id> = g.with_inside(object).iter().flat_map(|o| g.instances(o)).cloned().collect();
    let order: HashMap<Id, usize> = m.environments_in_order().iter().enumerate().map(|(i, e)| (e.id.clone(), i)).collect();
    let key = |id: &Id| {
        let o = &m.objects[id];
        (order.get(&o.domain).copied(), o.of.as_deref() != Some(object), plain_name(&m.nodes_of(id)), plain_name(&o.name), id.clone())
    };
    all.sort_by_cached_key(key);
    all
}

/// Where something is in one environment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cell {
    /// The instances of it.
    Runs(Vec<Id>),
    /// It's only there with the whole of what it's in, by the instances of that.
    Within(Vec<Id>),
    /// It isn't there, but is elsewhere.
    Missing,
    /// It isn't anywhere.
    Nowhere,
}

/// Something that can run, with where it does in each environment.
#[derive(Clone, Debug, PartialEq)]
pub struct Compared {
    pub object: Id,
    pub cells: Vec<Cell>,
}

/// What runs in each environment, for all apps and stores that are one's own, and for systems that nothing is known to be in or
/// that run as a whole. The cells are in the order of [`Model::environments_in_order`].
pub fn compared(m: &Model, g: &Graph, domain: Option<&str>) -> Vec<Compared> {
    let environments = m.environments_in_order();
    let external = |o: &Object| o.external || m.above(&o.id).iter().any(|a| a.external);
    let own = |o: &&Arc<Object>| {
        let parts = || g.children(&o.id).iter().any(|c| m.objects[c].kind.runs());
        let runs = !g.instances(&o.id).is_empty();
        domain.is_none_or(|d| o.domain == d) && o.kind.runs() && (runs || !external(o) && (o.kind != ObjectKind::System || !parts()))
    };
    let mut rows: Vec<&Arc<Object>> = m.objects.values().filter(own).collect();
    rows.sort_by_cached_key(|o| {
        let d = m.domains.get(&o.domain);
        (d.map(|d| d.order.to_bits()), plain_name(&m.path_of(&o.id)), o.id.clone())
    });
    let one = |o: &Arc<Object>| {
        let here = |of: &str, e: &Environment| -> Vec<Id> { g.instances(of).iter().filter(|i| m.objects[*i].domain == e.id).cloned().collect() };
        let above = m.above(&o.id);
        let mut cells: Vec<Cell> = vec![];
        for e in &environments {
            let direct = here(&o.id, e);
            let whole: Vec<Id> = above.iter().filter(|a| a.kind.runs()).flat_map(|a| here(&a.id, e)).collect();
            cells.push(if !direct.is_empty() {
                Cell::Runs(direct)
            } else if !whole.is_empty() {
                Cell::Within(whole)
            } else {
                Cell::Missing
            });
        }
        if cells.iter().all(|c| *c == Cell::Missing) {
            cells.fill(Cell::Nowhere);
        }
        Compared { object: o.id.clone(), cells }
    };
    rows.into_iter().map(one).collect()
}

/// Another environment with all that's in this one. Gives the id of it as well.
pub fn copied_environment(m: &Model, environment: &str, name: &str, new_id: &mut dyn FnMut() -> Id) -> Option<(Id, Vec<Command>)> {
    let e = m.environments.get(environment)?;
    let id = new_id();
    let order = m.environments.values().map(|e| e.order + 1.0).fold(0.0, f64::max);
    let n = Environment { id: id.clone(), name: name.into(), order, created: 0, updated: 0, extra: Map::new(), ..(**e).clone() };
    let mut out = vec![Command::Put { record: Record::Environment(Arc::new(n)) }];
    let mut ids: HashMap<Id, Id> = HashMap::from([(e.id.clone(), id.clone())]);
    let all: Vec<&Arc<Object>> = m.objects.values().filter(|o| o.domain == e.id).collect();
    for o in &all {
        ids.insert(o.id.clone(), new_id());
    }
    for o in all {
        let mut r = Record::Object(Arc::new(Object { external_id: None, handles: vec![], labels: Default::default(), created: 0, updated: 0, ..(**o).clone() }));
        super::remap(&mut r, &ids);
        out.push(Command::Put { record: r });
    }
    for c in m.connections.values().filter(|c| ids.contains_key(&c.from) && ids.contains_key(&c.to)) {
        let mut r = Record::Connection(Arc::new(Connection { id: new_id(), external_id: None, handles: vec![], labels: Default::default(), created: 0, updated: 0, ..(**c).clone() }));
        super::remap(&mut r, &ids);
        out.push(Command::Put { record: r });
    }
    Some((id, out))
}

/// A new instance of something on a node.
pub fn instance_of(m: &Model, of: &str, node: &str, id: Id) -> Option<Object> {
    let (o, n) = (m.objects.get(of).filter(|o| o.kind.runs())?, m.objects.get(node).filter(|n| n.kind == ObjectKind::Node)?);
    Some(Object { id, name: o.name.clone(), kind: ObjectKind::Instance, of: Some(of.into()), parent: Some(node.into()), domain: n.domain.clone(), ..Default::default() })
}

/// How a node is written, such as "Cluster: Kubernetes". Without a type it's only what it is.
pub fn is_vague(s: Option<Subtype>) -> bool {
    s.is_none_or(|s| s == Subtype::Other)
}

// ------------------------------------------------------------------ filling

/// What belongs on a diagram and isn't on it yet: all actors and systems for one of the landscape, what runs of its scope and where
/// for a deployment diagram, and for the others what's right inside of what they look into.
pub fn belongs_on(m: &Model, d: &Diagram) -> Vec<Id> {
    let on: HashSet<&Id> = d.placements.values().map(|p| &p.object).collect();
    let mut wanted: BTreeSet<Id> = BTreeSet::new();
    match (d.level, &d.environment) {
        (Level::Landscape, _) => wanted.extend(m.objects.values().filter(|o| matches!(o.kind, ObjectKind::Actor | ObjectKind::System)).map(|o| o.id.clone())),
        (Level::Deployment, Some(e)) => {
            let whole = m.objects.get(&d.scope).is_some_and(|o| o.kind == ObjectKind::Root);
            let fits = |o: &&Arc<Object>| o.kind == ObjectKind::Instance && o.domain == *e && m.is_within(&m.meant(o).id, &d.scope);
            for o in m.objects.values().filter(fits) {
                wanted.insert(o.id.clone());
                wanted.extend(m.above(&o.id).iter().map(|a| a.id.clone()));
            }
            // what's on the nodes besides, or leads to any of it
            for _ in 0..8 {
                let next = |o: &&Arc<Object>| {
                    let joined = || m.connections.values().any(|c| c.from == o.id && wanted.contains(&c.to) || c.to == o.id && wanted.contains(&c.from));
                    o.kind == ObjectKind::Infrastructure && o.domain == *e && !wanted.contains(&o.id) && (whole || o.parent.as_ref().is_some_and(|p| wanted.contains(p)) || joined())
                };
                let more: Vec<Id> = m.objects.values().filter(next).flat_map(|o| m.above(&o.id).into_iter().map(|a| a.id.clone()).chain([o.id.clone()]).collect::<Vec<_>>()).collect();
                if more.is_empty() {
                    break;
                }
                wanted.extend(more);
            }
        }
        _ => wanted.extend(m.objects.values().filter(|o| o.parent.as_ref() == Some(&d.scope) && d.level.kinds().contains(&o.kind)).map(|o| o.id.clone())),
    }
    // groups go around those that are there
    if d.level != Level::Deployment {
        let some = |g: &str| wanted.iter().filter_map(|i| m.objects.get(i)).any(|o| m.is_in_group(o, g));
        let groups: Vec<Id> = m.objects.values().filter(|o| o.kind == ObjectKind::Group && some(&o.id)).map(|o| o.id.clone()).collect();
        wanted.extend(groups);
    }
    wanted.into_iter().filter(|i| !on.contains(i)).collect()
}

/// One line for each two things on a diagram that only have something inside of them connected, and no line yet.
fn implied(m: &Model, d: &Diagram, new_id: &mut dyn FnMut() -> Id) -> Vec<Command> {
    let ways: Vec<Way> = m.routes_on(d);
    let mut joined: HashSet<(Id, Id)> = d.edges.values().map(|e| (e.from.clone(), e.to.clone())).collect();
    joined.extend(ways.iter().filter(|w| !w.lower).map(|w| (w.from.clone(), w.to.clone())));
    let mut out = vec![];
    for w in ways.into_iter().filter(|w| w.lower && w.shown.is_none()) {
        if joined.insert((w.from.clone(), w.to.clone())) {
            let edge = EdgeView { id: new_id(), connection: w.connection, from: w.from, to: w.to, lower: true, ..Default::default() };
            out.push(Command::Show { diagram: d.id.clone(), edge });
        }
    }
    out
}

/// Puts everything on a diagram that belongs there, with the connections between, and arranges it. What's on it already stays where it
/// is, except for where things run, as nodes fit what's in them.
pub fn filled(m: &Model, d: &Diagram, new_id: &mut dyn FnMut() -> Id) -> Vec<Command> {
    let new = belongs_on(m, d);
    let mut out = lay_out(m, d, &new, &|_| true, new_id);
    let now = |c: &[Command]| tried(m, c, 0).ok().and_then(|after| after.diagrams.get(&d.id).cloned());
    if let Some(after) = now(&out) {
        out.extend(implied(m, &after, new_id));
    }
    if d.level == Level::Deployment || d.placements.is_empty() {
        out.extend(now(&out).and_then(|after| arranged(m, &after)));
    }
    out
}

/// Draws all connections between what's on a diagram, as far as they aren't on it. Also those of things inside where nothing else is
/// between the two.
pub fn joined_up(m: &Model, d: &Diagram, new_id: &mut dyn FnMut() -> Id) -> Vec<Command> {
    let mut out = draw_lines(m, d, &|_| true, new_id);
    if let Some(after) = tried(m, &out, 0).ok().and_then(|a| a.diagrams.get(&d.id).cloned()) {
        out.extend(implied(m, &after, new_id));
    }
    out
}

// ------------------------------------------------------------------ places

/// Arranges a deployment diagram: nodes with what's on them, inside of each other, and the lines around what's in their way. Has nothing
/// for the frames, as these fit by themselves.
pub(super) fn nested(m: &Model, d: &Diagram) -> Option<Command> {
    let at: HashMap<&Id, &Id> = d.placements.values().map(|p| (&p.object, &p.id)).collect();
    let up: HashMap<Id, Option<Id>> = d.placements.values().map(|p| (p.id.clone(), m.above(&p.object).iter().find_map(|a| at.get(&a.id).map(|i| (*i).clone())))).collect();
    let mut inside: BTreeMap<Option<Id>, Vec<Id>> = BTreeMap::new();
    let mut all: Vec<&Placement> = d.placements.values().collect();
    // the same model is laid out the same way, whatever ids it got
    all.sort_by_cached_key(|p| (m.objects.get(&p.object).map(|o| (o.kind, plain_name(&o.name))), p.id.clone()));
    for p in all {
        inside.entry(up[&p.id].clone()).or_default().push(p.id.clone());
    }
    let mut lines: Vec<(&Connection, &EdgeView)> = d.edges.values().filter_map(|e| Some((&**m.connections.get(&e.connection)?, e))).collect();
    lines.sort_by_cached_key(|l| (l.0.name.clone(), m.path_of(&l.0.from), m.path_of(&l.0.to), l.1.id.clone()));
    let mut n = Nest { m, inside, lines, up, d, before: HashMap::new(), out: HashMap::new(), parts: HashMap::new() };
    n.lay(None, [0.0; 2], 0, false);
    // once it's known what's above and below what, lines can go around things, and what they lead to is in their order
    for _ in 0..2 {
        n.before = std::mem::take(&mut n.out);
        n.parts.clear();
        n.in_order();
        n.lay(None, [0.0; 2], 0, false);
    }
    n.command()
}

/// Has a line leave its box downwards or upwards, and then beside the other boxes, if one of these is in its way.
fn around(bends: &mut Vec<Pt>, (a, size): (Pt, Pt), z: Pt, boxes: &[Bounds]) {
    let next = bends.first().copied().unwrap_or(z);
    let clear = |p: Pt, q: Pt| !boxes.iter().any(|b| !b.contains(a) && !b.contains(z) && crosses(p, q, b));
    if clear(a, next) {
        return;
    }
    let y = a[1] + (size[1] / 2.0 + 20.0).copysign(next[1] - a[1]);
    let (p, q) = ([a[0], y], [next[0], y]);
    if clear(p, q) && clear(q, next) {
        bends.splice(0..0, [p, q]);
    }
}

/// How a line gets out of the nodes that its start is in, across to those of its end, and into these.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Leg {
    Out(std::cmp::Reverse<usize>),
    Across,
    In(usize),
}

struct Nest<'a> {
    m: &'a Model,
    inside: BTreeMap<Option<Id>, Vec<Id>>,
    lines: Vec<(&'a Connection, &'a EdgeView)>,
    up: HashMap<Id, Option<Id>>,
    d: &'a Diagram,
    /// The middles of the round before this one.
    before: HashMap<Id, Pt>,
    out: HashMap<Id, Pt>,
    /// The way of each line, in pieces.
    parts: HashMap<usize, BTreeMap<Leg, Bent>>,
}

impl Nest<'_> {
    /// The one of these that a placement is, or is in.
    fn at(&self, all: &[Id], id: &Id) -> Option<usize> {
        let mut now = Some(id.clone());
        while let Some(i) = now {
            if let Some(k) = all.iter().position(|a| *a == i) {
                return Some(k);
            }
            now = self.up.get(&i).cloned().flatten();
        }
        None
    }

    /// Has things on a node come in the order of what they're connected with elsewhere, and lines in that of their ends.
    fn in_order(&mut self) {
        let before = &self.before;
        let x = |p: &Id| before.get(p).map_or(0.0, |p| p[0]);
        self.lines.sort_by(|a, b| (x(&a.1.from) + x(&a.1.to)).total_cmp(&(x(&b.1.from) + x(&b.1.to))));
        let mut inside = std::mem::take(&mut self.inside);
        for all in inside.values_mut() {
            let mut near = vec![(0.0, 0usize); all.len()];
            for (_, e) in &self.lines {
                let (a, z) = (self.at(all, &e.from), self.at(all, &e.to));
                if let (Some(k), None, far) | (None, Some(k), far) = (a, z, if a.is_some() { &e.to } else { &e.from })
                    && let Some(p) = self.before.get(far)
                {
                    near[k] = (near[k].0 + p[0], near[k].1 + 1);
                }
            }
            // those that lead nowhere else stay behind the others
            let mean = |k: usize| if near[k].1 == 0 { f64::INFINITY } else { near[k].0 / near[k].1 as f64 };
            let mut order: Vec<usize> = (0..all.len()).collect();
            order.sort_by(|a, b| mean(*a).total_cmp(&mean(*b)).then(a.cmp(b)));
            *all = order.into_iter().map(|k| all[k].clone()).collect();
        }
        self.inside = inside;
    }

    /// Puts what's in something in place, starting from the top left, and gives the size of it.
    fn lay(&mut self, of: Option<Id>, corner: Pt, depth: usize, only_size: bool) -> Pt {
        let all = self.inside.get(&of).cloned().unwrap_or_default();
        let mut sizes: Vec<Pt> = all.iter().map(|p| self.size(p, depth)).collect();
        let boxes = sizes.len();
        // lines between two of these, and those that lead out of here, up or down to a point at the border
        let (mut edges, mut labels, mut legs) = (vec![], vec![], vec![]);
        let mut pins = vec![None; boxes];
        let mine: Vec<Id> = self.before.keys().filter(|p| self.at(&all, p).is_some()).cloned().collect();
        let middle = mine.iter().map(|p| self.before[p][1]).sum::<f64>() / mine.len().max(1) as f64;
        for (i, (c, e)) in self.lines.iter().enumerate() {
            let (k, far, leads) = match (self.at(&all, &e.from), self.at(&all, &e.to)) {
                (Some(a), Some(z)) => {
                    if a != z {
                        edges.push((a, z));
                        labels.push(room_for(c));
                        legs.push((i, Leg::Across, false));
                    }
                    continue;
                }
                (Some(a), None) => (a, &e.to, true),
                (None, Some(z)) => (z, &e.from, false),
                (None, None) => continue,
            };
            let Some(far) = self.before.get(far) else { continue };
            let last = far[1] > middle;
            // of those that lead to the same, the ones that are to the left also leave there
            let near = self.before.get(if leads { &e.from } else { &e.to }).map_or(0.0, |p| p[0]);
            pins.push(Some(Pin { last, order: Some(far[0] + near / 1000.0) }));
            sizes.push([0.0; 2]);
            labels.push([0.0; 2]);
            // it has to lead down
            edges.push(if last { (k, sizes.len() - 1) } else { (sizes.len() - 1, k) });
            legs.push((i, if leads { Leg::Out(std::cmp::Reverse(depth)) } else { Leg::In(depth) }, leads != last));
        }
        if too_many(sizes.len(), edges.len()) {
            sizes.truncate(boxes);
            let (centers, whole) = rows(&sizes);
            self.put(&all, &sizes, &centers, corner, depth, only_size);
            return whole;
        }
        let l = layered(&Plan { sizes: &sizes, edges: &edges, labels: &labels, direction: Direction::Down, gap: 90.0, pins: &pins });
        let mut b = Bounds::EMPTY;
        for (c, s) in l.centers.iter().zip(&sizes).take(boxes) {
            b = b.union(Bounds::from_corners(sub(*c, mul(*s, 0.5)), add(*c, mul(*s, 0.5))));
        }
        for p in l.bends.iter().flatten().filter(|_| depth > 0) {
            (b.x1, b.x2) = (b.x1.min(p[0]), b.x2.max(p[0]));
        }
        let by = [-b.x1, -b.y1];
        let whole = [b.width(), b.height()];
        let middles = &l.centers;
        if !only_size {
            for (((leg, w), e), turned) in legs.iter().zip(ways_of(&l, by)).zip(&edges).zip(legs.iter().map(|l| l.2)) {
                let mut w = w;
                if leg.1 != Leg::Across {
                    // where it goes through the border
                    let pin = e.0.max(e.1);
                    let y = if pins[pin].is_some_and(|p| p.last) { whole[1] + ROOM } else { -TOP };
                    let p = [middles[pin][0] + by[0], y];
                    w.bends.retain(|b| if e.1 == pin { b[1] < y - 5.0 } else { b[1] > y + 5.0 });
                    if e.1 == pin { w.bends.push(p) } else { w.bends.insert(0, p) }
                }
                if let Some(l) = w.label.filter(|l| !w.bends.iter().any(|b| dist(*b, *l) < 1.0)) {
                    // the line may go through other nodes from here on, and still has to come by what's written on it
                    let down = middles[e.0][1] < middles[e.1][1];
                    let k = w.bends.iter().position(|b| (b[1] > l[1]) == down).unwrap_or(w.bends.len());
                    w.bends.insert(k, l);
                }
                if turned {
                    w.bends.reverse();
                }
                self.parts.entry(leg.0).or_default().insert(leg.1, w.moved(corner));
            }
        }
        let centers: Vec<Pt> = l.centers.iter().take(boxes).map(|c| add(*c, by)).collect();
        self.put(&all, &sizes, &centers, corner, depth, only_size);
        whole
    }

    fn put(&mut self, all: &[Id], sizes: &[Pt], centers: &[Pt], corner: Pt, depth: usize, only_size: bool) {
        for ((p, c), s) in all.iter().zip(centers).zip(sizes).filter(|_| !only_size) {
            if self.inside.contains_key(&Some(p.clone())) {
                let at = add(corner, sub(*c, mul(*s, 0.5)));
                self.lay(Some(p.clone()), add(at, [ROOM, TOP]), depth + 1, false);
            } else {
                self.out.insert(p.clone(), add(corner, *c));
            }
        }
    }

    fn title(&self, p: &Id) -> f64 {
        self.d.placements.get(p).and_then(|p| self.m.objects.get(&p.object)).map_or(0.0, |o| view::title_width(self.m, o))
    }

    /// Where a box is, or a node with all that's on it.
    fn area(&self, p: &Id) -> Bounds {
        let Some(all) = self.inside.get(&Some(p.clone())) else {
            let place = &self.d.placements[p];
            let half = [place.width / 2.0, place.height / 2.0];
            return self.out.get(p).map_or(Bounds::EMPTY, |c| Bounds::from_corners(sub(*c, half), add(*c, half)));
        };
        let b = all.iter().map(|i| self.area(i)).fold(Bounds::EMPTY, Bounds::union);
        let right = (b.x2 + ROOM).max(b.x1 - ROOM + self.title(p));
        Bounds::from_corners([b.x1 - ROOM, b.y1 - TOP], [right, b.y2 + ROOM])
    }

    fn size(&mut self, p: &Id, depth: usize) -> Pt {
        let place = &self.d.placements[p];
        let title = self.title(p);
        if self.inside.contains_key(&Some(p.clone())) {
            let [w, h] = self.lay(Some(p.clone()), [0.0; 2], depth + 1, true);
            return [(w + 2.0 * ROOM).max(title), h + TOP + ROOM];
        }
        [place.width, place.height]
    }

    /// Has everything on the diagram be where it was found to go.
    fn command(&self) -> Option<Command> {
        let d = self.d;
        let left = d.placements.values().map(|p| p.x).fold(f64::INFINITY, f64::min);
        let top = d.placements.values().map(|p| p.y).fold(f64::INFINITY, f64::min);
        let middle = |p: &Id| self.out.get(p).map(|c| add([left, top], *c));
        let to: Map<String, Value> = d.placements.values().filter_map(|p| {
            let [x, y] = sub(middle(&p.id)?, [p.width / 2.0, p.height / 2.0]).map(f64::round);
            Some((p.id.clone(), json!({ "x": x, "y": y })))
        }).collect();
        if to.is_empty() {
            return None;
        }
        let area = |c: Pt, s: Pt| Bounds::from_corners(sub(c, mul(s, 0.5)), add(c, mul(s, 0.5)));
        let boxes: Vec<Bounds> = d.placements.values().filter_map(|p| Some(area(middle(&p.id)?, [p.width, p.height]))).collect();
        // the names of nodes are in the way as well
        let names: HashMap<&Id, Bounds> = self.inside.keys().flatten().map(|p| {
            let b = self.area(p);
            let corner = add([left, top], [b.x1, b.y1]);
            (p, Bounds::from_corners(add(corner, [0.0, 8.0]), add(corner, [self.title(p) - 20.0, 32.0])))
        }).collect();
        // a line from above comes in beside the name of the node, if the box reaches that far. It's a part of the width of the box
        let aim = |p: &Id, far: Pt| {
            let (n, c, w) = (names.get(self.up.get(p)?.as_ref()?)?, middle(p)?, self.d.placements[p].width);
            let x = n.x2 + 12.0;
            (far[1] < n.y1 && c[0] < x && x < c[0] + w / 2.0 - 16.0).then(|| (x - c[0]) / w + 0.5)
        };
        let ends = boxes.clone();
        let boxes: Vec<Bounds> = boxes.into_iter().chain(names.values().copied()).collect();
        let mut ways: Vec<Bent> = (0..self.lines.len()).map(|i| {
            let mut whole = Bent::default();
            for w in self.parts.get(&i).into_iter().flat_map(BTreeMap::values) {
                whole.bends.extend(&w.bends);
                whole.label = whole.label.or(w.label);
            }
            whole.moved([left, top])
        }).collect();
        let written: Vec<Option<Bounds>> = self.lines.iter().zip(&ways).map(|(l, w)| Some(area(w.label?, room_for(l.0)))).collect();
        let mut lines = Map::new();
        for (i, (_, e)) in self.lines.iter().enumerate() {
            let w = &mut ways[i];
            let size = |p: &Id| d.placements.get(p).map_or([0.0; 2], |p| [p.width, p.height]);
            let free = json!({ "points": null, "x": null, "y": null, "start": null, "end": null, "labelAt": null });
            let (Some(a), Some(z)) = (middle(&e.from), middle(&e.to)) else {
                // a node itself is connected, and how large that is follows from what's on it
                lines.insert(e.id.clone(), free);
                continue;
            };
            let (at_a, at_z) = (aim(&e.from, z), aim(&e.to, a));
            let shift = |c: Pt, p: &Id, at: Option<f64>| at.map_or(c, |t| [c[0] + (t - 0.5) * self.d.placements[p].width, c[1]]);
            let (a, z) = (shift(a, &e.from, at_a), shift(z, &e.to, at_z));
            for (p, c, _) in [(&e.from, a, at_a), (&e.to, z, at_z)].into_iter().filter(|x| x.2.is_some()) {
                let near = size(p)[1] / 2.0 + TOP + 10.0;
                w.bends.iter_mut().filter(|b| (b[1] - c[1]).abs() < near).for_each(|b| b[0] = c[0]);
            }
            let others: Vec<Bounds> = boxes.iter().copied().chain(written.iter().enumerate().filter(|o| o.0 != i).filter_map(|o| *o.1)).collect();
            let label = w.label.and_then(|l| w.bends.iter().position(|b| dist(*b, l) < 1.0));
            straighten(&mut w.bends, label, a, z, &others);
            around(&mut w.bends, (a, size(&e.from)), z, &ends);
            w.bends.reverse();
            around(&mut w.bends, (z, size(&e.to)), a, &ends);
            w.bends.reverse();
            let mut v = if e.route == Route::Orthogonal { free } else { as_drawn(w, (a, size(&e.from)), (z, size(&e.to))) };
            for (k, t) in [("start", at_a), ("end", at_z)] {
                if let Some(t) = t.filter(|_| e.route != Route::Orthogonal) {
                    v[k] = json!([(t * 1000.0).round() / 1000.0, 0.5]);
                }
            }
            lines.insert(e.id.clone(), v);
        }
        let mut fields = Map::from_iter([("placements".to_string(), Value::Object(to))]);
        if !lines.is_empty() {
            fields.insert("edges".into(), Value::Object(lines));
        }
        Some(Command::Patch { kind: Kind::Diagram, id: d.id.clone(), fields })
    }
}

/// The place on a node where something new fits, below or beside what's on it on this diagram.
pub fn room_in(m: &Model, d: &Diagram, node: &str, size: Pt) -> Option<Pt> {
    let p = d.placements.values().find(|p| p.object == node)?;
    let inner = d.placements.values().filter(|i| i.object != node && m.is_within(&i.object, node));
    let b = inner.fold(None, |b: Option<[f64; 4]>, i| {
        let c = [i.x, i.y, i.x + i.width, i.y + i.height];
        Some(b.map_or(c, |b| [b[0].min(c[0]), b[1].min(c[1]), b[2].max(c[2]), b[3].max(c[3])]))
    });
    Some(match b {
        None => [p.x + ROOM + size[0] / 2.0, p.y + TOP + size[1] / 2.0],
        // rather wide than tall
        Some(b) if b[2] - b[0] > 2.2 * (b[3] - b[1]) => [b[0] + size[0] / 2.0, b[3] + 60.0 + size[1] / 2.0],
        Some(b) => [b[2] + 80.0 + size[0] / 2.0, b[1] + size[1] / 2.0],
    })
}
