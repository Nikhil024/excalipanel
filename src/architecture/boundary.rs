//! Frames around other objects: groups, and objects that were opened on a diagram. They fit what's in them there.
//!
//! The size that's stored always fits, so nothing has to be worked out to show a diagram. What isn't stored is whose
//! frame it is. That follows from the model, so it can be another on each diagram.

use super::{Command, Diagram, Id, Kind, Model, Object, ObjectKind, Placement};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

/// The room between a frame and what's in it.
pub(super) const ROOM: f64 = 26.0;
/// The same at the top, where the name is.
pub(super) const TOP: f64 = 46.0;
/// How far frames that don't belong in each other keep apart.
const APART: f64 = 14.0;

type Box4 = [f64; 4];

/// Whether this goes around others there.
pub fn is_boundary(o: &Object, p: &Placement) -> bool {
    matches!(o.kind, ObjectKind::Group | ObjectKind::Node) || p.inside.as_ref().is_some_and(|i| i.open)
}

impl Model {
    /// A group and all the groups it's in, the nearest first.
    pub fn groups_above(&self, group: &str) -> Vec<Id> {
        let mut out: Vec<Id> = vec![];
        let mut seen: HashSet<Id> = HashSet::new();
        let mut next = Some(group.to_string());
        while let Some(g) = next.filter(|g| seen.insert(g.clone())) {
            next = self.objects.get(&g).and_then(|o| o.group_parent.clone());
            out.push(g);
        }
        out
    }

    /// Whether an object is in a group, or in a group that's in it.
    pub fn is_in_group(&self, o: &Object, group: &str) -> bool {
        o.groups.iter().chain(&o.group_parent).any(|g| self.groups_above(g).iter().any(|a| a == group))
    }
}

/// A set of small numbers.
#[derive(Clone, PartialEq)]
struct Bits(Vec<u64>);

impl Bits {
    fn has(&self, i: usize) -> bool {
        self.0[i / 64] >> (i % 64) & 1 == 1
    }

    fn set(&mut self, i: usize, on: bool) {
        let bit = 1u64 << (i % 64);
        if on { self.0[i / 64] |= bit } else { self.0[i / 64] &= !bit }
    }

    fn add(&mut self, other: &Bits) {
        self.0.iter_mut().zip(&other.0).for_each(|(a, b)| *a |= b);
    }

    fn count(&self) -> usize {
        self.0.iter().map(|b| b.count_ones() as usize).sum()
    }

    fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        let of = |(k, b): (usize, &u64)| { let b = *b; (0..64).filter(move |i| b >> i & 1 == 1).map(move |i| k * 64 + i) };
        self.0.iter().enumerate().filter(|(_, b)| **b != 0).flat_map(of)
    }
}

/// What's in which frame of a diagram, by numbers. Files come from others, and one can have hundreds of nodes in each other.
struct Inside<'a> {
    all: Vec<(&'a Placement, Option<&'a Object>)>,
    /// For each that's a frame what's in it, also in frames in it.
    frames: BTreeMap<usize, Bits>,
}

impl<'a> Inside<'a> {
    fn of(m: &'a Model, d: &'a Diagram) -> Self {
        let all: Vec<(&Placement, Option<&Object>)> = d.placements.values().map(|p| (p, m.objects.get(&p.object).map(|o| &**o))).collect();
        let none = Bits(vec![0; all.len().div_ceil(64)]);
        let mut frames: BTreeMap<usize, Bits> = all.iter().enumerate().filter(|(_, (p, o))| o.is_some_and(|o| is_boundary(o, p))).map(|(i, _)| (i, none.clone())).collect();
        let mut by: HashMap<&str, Vec<usize>> = HashMap::new();
        frames.keys().for_each(|i| by.entry(&all[*i].0.object).or_default().push(*i));
        for (i, o) in all.iter().enumerate().filter_map(|(i, a)| Some((i, a.1?))).filter(|_| !by.is_empty()) {
            let mut around: Vec<Id> = m.above(&o.id).iter().filter(|a| a.kind != ObjectKind::Group).map(|a| a.id.clone()).collect();
            around.extend(o.groups.iter().chain(&o.group_parent).flat_map(|g| m.groups_above(g)));
            for f in around.iter().filter(|a| **a != o.id).filter_map(|a| by.get(a.as_str())).flatten() {
                frames.entry(*f).or_insert_with(|| none.clone()).set(i, true);
            }
        }
        // something in an opened object is in the groups of that object too
        loop {
            let mut more = false;
            for f in frames.keys().copied().collect::<Vec<_>>() {
                let mut own = frames[&f].clone();
                frames.iter().filter(|(i, _)| own.has(**i)).map(|(_, b)| b.clone()).collect::<Vec<_>>().iter().for_each(|b| own.add(b));
                own.set(f, false);
                more |= own != frames[&f];
                frames.insert(f, own);
            }
            if !more {
                return Inside { all, frames };
            }
        }
    }
}

/// For each frame on a diagram, all the placements in it, also those in frames in it.
pub fn members(m: &Model, d: &Diagram) -> BTreeMap<Id, BTreeSet<Id>> {
    let x = Inside::of(m, d);
    let id = |i: usize| x.all[i].0.id.clone();
    x.frames.iter().map(|(f, b)| (id(*f), b.iter().map(id).collect())).collect()
}

fn around(a: Option<Box4>, b: Box4) -> Option<Box4> {
    Some(a.map_or(b, |a| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]))
}

/// Where the frames of a diagram have to be, given where all else is. Those with nothing in them stay.
pub fn fitted(m: &Model, d: &Diagram) -> BTreeMap<Id, Box4> {
    let Inside { all, frames } = Inside::of(m, d);
    let mut boxes: Vec<Box4> = all.iter().map(|(p, _)| [p.x, p.y, p.x + p.width, p.y + p.height]).collect();
    // the inner ones first
    let mut order: Vec<(usize, usize)> = frames.iter().map(|(b, i)| (*b, i.count())).filter(|(_, n)| *n > 0).collect();
    order.sort_by_key(|(b, n)| (*n, all[*b].1.map(|o| &o.name), &all[*b].0.id));
    let mut done: Vec<usize> = vec![];
    for (b, _) in order {
        let own = &frames[&b];
        let Some([x1, y1, x2, y2]) = own.iter().fold(None, |a, i| around(a, boxes[i])) else { continue };
        let mut r = [x1 - ROOM, y1 - TOP, x2 + ROOM, y2 + ROOM];
        // lines of others would be on top of each other
        for side in 0..4 {
            let way = if side < 2 { -1.0 } else { 1.0 };
            for _ in 0..done.len() {
                let close = |o: &usize| !own.has(*o) && (boxes[*o][side] - r[side]).abs() < APART - 1.0 && meets(&boxes[*o], &r);
                if !done.iter().any(close) {
                    break;
                }
                r[side] += way * APART;
            }
        }
        // the name of a node is on one line with what it is
        if let Some(o) = all[b].1.filter(|o| o.kind == ObjectKind::Node) {
            r[2] = r[2].max(r[0] + super::view::title_width(m, o).ceil());
        }
        boxes[b] = r;
        done.push(b);
    }
    done.into_iter().map(|b| (all[b].0.id.clone(), boxes[b])).collect()
}

fn meets(a: &Box4, b: &Box4) -> bool {
    a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3]
}

/// What has to be done for all frames to fit.
pub fn refit(m: &Model) -> Vec<Command> {
    refit_these(m, |_| true)
}

/// The same after a change, when all of them fitted before it. Diagrams that it can't have to do with aren't looked at.
pub fn refit_after(before: &Model, m: &Model) -> Vec<Command> {
    let mut renamed: BTreeSet<&Id> = BTreeSet::new();
    let changed = m.objects.iter().filter_map(|(id, o)| Some((before.objects.get(id)?, o))).filter(|(b, o)| !Arc::ptr_eq(b, o));
    for (b, o) in changed.take_while(|_| !before.objects.same(&m.objects)) {
        // whose frame something is in goes by these
        if (b.kind, &b.parent, &b.groups, &b.group_parent) != (o.kind, &o.parent, &o.groups, &o.group_parent) {
            return refit(m);
        }
        let title = |o: &Object| (o.subtype, o.count, o.technologies.clone());
        if b.name != o.name || o.kind == ObjectKind::Node && title(b) != title(o) {
            renamed.insert(&o.id);
        }
    }
    // frames with as many in them are worked out in the order of their names
    let frame = |p: &Placement| renamed.contains(&p.object) && m.objects.get(&p.object).is_some_and(|o| is_boundary(o, p));
    refit_these(m, |d| before.diagrams.get(&d.id).is_none_or(|b| !std::ptr::eq(&**b, d)) || !renamed.is_empty() && d.placements.values().any(frame))
}

fn refit_these(m: &Model, which: impl Fn(&Diagram) -> bool) -> Vec<Command> {
    let mut out = vec![];
    for d in m.diagrams.values().filter(|d| which(d)) {
        let mut fields = Map::new();
        for (id, [x1, y1, x2, y2]) in fitted(m, d) {
            let p = &d.placements[&id];
            if [p.x - x1, p.y - y1, p.width - (x2 - x1), p.height - (y2 - y1)].iter().any(|v| v.abs() > 0.01) {
                fields.insert(id, json!({ "x": x1, "y": y1, "width": x2 - x1, "height": y2 - y1 }));
            }
        }
        if !fields.is_empty() {
            let mut f = Map::new();
            f.insert("placements".into(), Value::Object(fields));
            out.push(Command::Patch { kind: Kind::Diagram, id: d.id.clone(), fields: f });
        }
    }
    out
}

/// The way frames are drawn: outer ones first, and all of them behind the rest.
pub fn depth_of_frame(m: &Model, d: &Diagram) -> BTreeMap<Id, usize> {
    let x = Inside::of(m, d);
    x.frames.keys().map(|b| (x.all[*b].0.id.clone(), x.frames.values().filter(|i| i.has(*b)).count())).collect()
}
