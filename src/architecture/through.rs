//! What goes through a part of a diagram: the lines that lead to it and away from it, one after the other, as they're drawn there.
//! It's about the diagram and not about the model, so that what lights up is what can be seen. `reach` is about the model.
//!
//! service/web/viewer/through.js does the same for whoever looks at a link, and a test compares the two.

use super::{Diagram, Direction, Id, Model, Placement};
use std::collections::{BTreeMap, VecDeque};

/// How far it's followed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Far {
    /// Only what's connected with it.
    Next,
    #[default]
    All,
}

/// Which way something goes along a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Along {
    /// From where the line starts to where it ends.
    Onward,
    Back,
    Both,
    /// The connection has no direction, so nothing goes along it.
    Still,
}

/// Something that goes along a line, at its turn. What comes to the part that was chosen has turns below 0, what goes away from it above.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hop {
    pub step: i32,
    pub along: Along,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Through {
    /// How many lines away the placements are, below 0 for those that it comes from. What was chosen has 0.
    pub placements: BTreeMap<Id, i32>,
    pub edges: BTreeMap<Id, Hop>,
}

impl Through {
    /// The turns of all that goes along lines, one after the other from what's furthest away. A turn of 0 is left out if nothing has it.
    pub fn turns(&self) -> Vec<i32> {
        let mut all: Vec<i32> = self.edges.values().filter(|h| h.along != Along::Still).map(|h| h.step).collect();
        all.sort_unstable();
        all.dedup();
        all
    }

    /// How far away the parts are, whichever way.
    pub fn levels(&self) -> impl Iterator<Item = (&Id, usize)> {
        self.placements.iter().map(|(i, n)| (i, *n)).chain(self.edges.iter().map(|(i, h)| (i, h.step))).map(|(i, n)| (i, n.unsigned_abs() as usize))
    }
}

/// Whether one is drawn around the other.
fn is_around(outer: &Placement, inner: &Placement) -> bool {
    outer.id != inner.id
        && outer.x <= inner.x
        && outer.y <= inner.y
        && outer.x + outer.width >= inner.x + inner.width
        && outer.y + outer.height >= inner.y + inner.height
        && (outer.width > inner.width || outer.height > inner.height)
}

/// What goes through a placement or a line. A frame stands for all that's in it. Nothing for what isn't on the diagram.
pub fn through(m: &Model, d: &Diagram, part: &str, far: Far) -> Through {
    let mut out = Through::default();
    let lines: Vec<(&Id, &Id, &Id, Direction)> = d.edges.values().filter_map(|e| Some((&e.id, &e.from, &e.to, m.connections.get(&e.connection)?.direction))).collect();
    // where it goes on from, and where it comes from
    let (mut after, mut before): (Vec<&Id>, Vec<&Id>) = (vec![], vec![]);
    let is_place = d.placements.contains_key(part);
    if let Some(p) = d.placements.get(part) {
        after = std::iter::once(&p.id).chain(d.placements.values().filter(|q| is_around(p, q)).map(|q| &q.id)).collect();
        before = after.clone();
        for (id, _, _, direction) in lines.iter().filter(|l| after.contains(&l.1) && after.contains(&l.2)) {
            out.edges.insert((*id).clone(), Hop { step: 0, along: whole(*direction) });
        }
    } else if let Some((id, from, to, direction)) = lines.iter().find(|l| l.0 == part) {
        out.edges.insert((*id).clone(), Hop { step: 0, along: whole(*direction) });
        match direction {
            Direction::Outgoing => (after, before) = (vec![*to], vec![*from]),
            Direction::Both => (after, before) = (vec![*from, *to], vec![*from, *to]),
            Direction::None => {}
        }
        out.placements.extend([(*from).clone(), (*to).clone()].map(|p| (p, 0)));
    } else {
        return out;
    }
    out.placements.extend(after.iter().chain(&before).map(|p| ((*p).clone(), 0)));

    // the lines at each placement
    let mut at: BTreeMap<&Id, Vec<usize>> = BTreeMap::new();
    for (i, l) in lines.iter().enumerate() {
        at.entry(l.1).or_default().push(i);
        if l.1 != l.2 {
            at.entry(l.2).or_default().push(i);
        }
    }
    for (sign, seeds) in [(1, after), (-1, before)] {
        let mut seen: BTreeMap<&Id, i32> = seeds.iter().map(|p| (*p, 0)).collect();
        let mut next: VecDeque<&Id> = seeds.into();
        // next to it, and nothing goes on from there by that
        let mut beside: Vec<&Id> = vec![];
        while let Some(p) = next.pop_front() {
            let n = seen[p];
            if far == Far::Next && n > 0 {
                break;
            }
            for (id, from, to, direction) in at.get(p).into_iter().flatten().map(|i| &lines[*i]) {
                let starts = p == *from;
                // a line without a direction only shows what's next to an object
                let goes = match direction {
                    Direction::Outgoing => starts == (sign > 0),
                    Direction::Both => true,
                    Direction::None => n == 0 && is_place,
                };
                if !goes || from == to {
                    continue;
                }
                let step = sign * (n + 1);
                let along = match direction {
                    Direction::None => Along::Still,
                    _ if starts == (sign > 0) => Along::Onward,
                    _ => Along::Back,
                };
                match out.edges.get_mut(*id) {
                    Some(h) if h.step.abs() < step.abs() => {}
                    Some(h) if h.step.abs() == step.abs() => {
                        // it goes there and comes back
                        if h.along != along {
                            h.along = Along::Both;
                        }
                    }
                    _ => drop(out.edges.insert((*id).clone(), Hop { step, along })),
                }
                let other = if starts { *to } else { *from };
                if *direction == Direction::None {
                    beside.push(other);
                } else if !seen.contains_key(other) {
                    seen.insert(other, n + 1);
                    next.push_back(other);
                }
            }
        }
        for p in beside {
            seen.entry(p).or_insert(1);
        }
        for (p, n) in seen {
            let now = out.placements.entry(p.clone()).or_insert(sign * n);
            if n < now.abs() {
                *now = sign * n;
            }
        }
    }
    // frames around what's lit
    let lit: Vec<(&Placement, i32)> = d.placements.values().filter_map(|p| Some((p, *out.placements.get(&p.id)?))).collect();
    let near = |q: &Placement| lit.iter().filter(|l| is_around(q, l.0)).map(|l| l.1).min_by_key(|n| (n.abs(), *n));
    let frames: Vec<(Id, i32)> = d.placements.values().filter(|q| !out.placements.contains_key(&q.id)).filter_map(|q| Some((q.id.clone(), near(q)?))).collect();
    out.placements.extend(frames);
    out
}

/// How all of what a connection tells goes along its line.
fn whole(d: Direction) -> Along {
    match d {
        Direction::Outgoing => Along::Onward,
        Direction::Both => Along::Both,
        Direction::None => Along::Still,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::architecture::{Connection, EdgeView, Object, ObjectKind};
    use std::sync::Arc;

    /// Boxes beside each other, and lines between them such as `a>b`, `a=b` for one that goes both ways and `a-b` for one without a direction.
    fn drawn(boxes: &str, lines: &str) -> (Model, Diagram) {
        let (mut m, mut d) = (Model::default(), Diagram { id: "d".into(), ..Default::default() });
        for (i, b) in boxes.chars().enumerate() {
            let id = b.to_string();
            m.objects.insert(id.clone(), Arc::new(Object { id: id.clone(), kind: ObjectKind::System, ..Default::default() }));
            d.placements.insert(id.clone(), Placement { id: id.clone(), object: id, x: i as f64 * 200.0, width: 100.0, height: 60.0, ..Default::default() });
        }
        for l in lines.split_whitespace() {
            let c: Vec<char> = l.chars().collect();
            let direction = match c[1] {
                '>' => Direction::Outgoing,
                '=' => Direction::Both,
                _ => Direction::None,
            };
            let (from, to) = (c[0].to_string(), c[2].to_string());
            m.connections.insert(l.into(), Arc::new(Connection { id: l.into(), from: from.clone(), to: to.clone(), direction, ..Default::default() }));
            d.edges.insert(l.into(), EdgeView { id: l.into(), connection: l.into(), from, to, ..Default::default() });
        }
        (m, d)
    }

    fn told(t: &Through) -> String {
        let mark = |a| match a {
            Along::Onward => "",
            Along::Back => "<",
            Along::Both => "=",
            Along::Still => "-",
        };
        let boxes = t.placements.iter().map(|(i, n)| format!("{i}{n}"));
        boxes.chain(t.edges.iter().map(|(i, h)| format!("{i}:{}{}", h.step, mark(h.along)))).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn it_comes_from_somewhere_and_goes_on() {
        let (m, d) = drawn("abcdex", "a>b b>c c>d e>c x>a");
        assert_eq!(told(&through(&m, &d, "c", Far::All)), "a-2 b-1 c0 d1 e-1 x-3 a>b:-2 b>c:-1 c>d:1 e>c:-1 x>a:-3");
        assert_eq!(told(&through(&m, &d, "c", Far::Next)), "b-1 c0 d1 e-1 b>c:-1 c>d:1 e>c:-1");
        assert_eq!(through(&m, &d, "c", Far::All).turns(), [-3, -2, -1, 1]);
        // what else comes to where a line ends isn't of that line
        assert_eq!(told(&through(&m, &d, "b>c", Far::All)), "a-1 b0 c0 d1 x-2 a>b:-1 b>c:0 c>d:1 x>a:-2");
        assert_eq!(told(&through(&m, &d, "b>c", Far::Next)), "a-1 b0 c0 d1 a>b:-1 b>c:0 c>d:1");
        assert_eq!(through(&m, &d, "nowhere", Far::All), Through::default());
    }

    #[test]
    fn rings_end() {
        let (m, d) = drawn("abcd", "a>b b>c c>d d>a");
        assert_eq!(told(&through(&m, &d, "a", Far::All)), "a0 b1 c2 d-1 a>b:1 b>c:2 c>d:-2 d>a:-1");
        let (m, d) = drawn("ab", "a>b b>a a>a");
        assert_eq!(told(&through(&m, &d, "a", Far::All)), "a0 b1 a>a:0 a>b:1 b>a:-1");
    }

    #[test]
    fn both_ways_and_no_way() {
        let (m, d) = drawn("abcd", "a=b b>c b-d");
        assert_eq!(told(&through(&m, &d, "a", Far::All)), "a0 b1 c2 a=b:1= b>c:2", "nothing says that it goes on to d");
        assert_eq!(told(&through(&m, &d, "b", Far::All)), "a1 b0 c1 d1 a=b:1= b-d:1- b>c:1");
        assert_eq!(told(&through(&m, &d, "b-d", Far::All)), "b0 d0 b-d:0-");
        assert_eq!(told(&through(&m, &d, "a=b", Far::All)), "a0 b0 c1 a=b:0= b>c:1");
        assert!(through(&m, &d, "b-d", Far::All).turns().is_empty());
    }

    #[test]
    fn what_is_beside_it_can_also_be_on_the_way() {
        // whichever line comes first
        for lines in ["a-b a>b b>c", "a>b a-b b>c", "b-a b>c a>b"] {
            let (m, d) = drawn("abc", lines);
            let t = through(&m, &d, "a", Far::All);
            assert_eq!((t.placements["b"], t.placements.get("c")), (1, Some(&2)), "{lines}");
        }
    }

    #[test]
    fn a_frame_is_all_thats_in_it() {
        let (mut m, mut d) = drawn("abcd", "a>b b>c c>d");
        for (id, x, w) in [("f", 190.0, 320.0), ("g", 590.0, 120.0)] {
            m.objects.insert(id.into(), Arc::new(Object { id: id.into(), kind: ObjectKind::System, ..Default::default() }));
            d.placements.insert(id.into(), Placement { id: id.into(), object: id.into(), x, y: -10.0, width: w, height: 80.0, ..Default::default() });
        }
        assert_eq!(told(&through(&m, &d, "f", Far::All)), "a-1 b0 c0 d1 f0 g1 a>b:-1 b>c:0 c>d:1");
        assert_eq!(told(&through(&m, &d, "a", Far::All)), "a0 b1 c2 d3 f1 g3 a>b:1 b>c:2 c>d:3", "frames are lit with what's in them");
    }
}
