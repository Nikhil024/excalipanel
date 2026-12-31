//! What came, went and moved on a diagram since the last look, and how it's on its way there. Whoever changed it, and how,
//! doesn't matter: a new object, an undo, a tidied diagram and somebody else at a shared one are all told by the elements.

use super::engine::{Curve, Span};
use super::lines::Path;
use crate::geom::Pt;
use crate::architecture::Id;
use crate::architecture::view;
use crate::model::{Element, Kind};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

/// How long things take, in seconds.
pub const APPEAR: f64 = 0.28;
pub const FADE: f64 = 0.2;
pub const DRAW: f64 = 0.42;
pub const GLIDE: f64 = 0.4;
/// With more than this many at once it'd be a mess, and slow.
pub const MOST: usize = 600;

struct Move {
    /// Where it was, as `x`, `y`, width and height.
    from: [f64; 4],
    line: Option<Rc<Path>>,
    span: Span,
}

struct Ghost {
    e: Arc<Element>,
    /// The one it was before, to be behind what it was behind.
    before: Option<Id>,
    span: Span,
}

#[derive(Default)]
pub struct Stage {
    /// As the editor had them at the last look.
    last: Vec<Arc<Element>>,
    moves: HashMap<Id, Move>,
    comes: HashMap<Id, Span>,
    ghosts: Vec<Ghost>,
}

/// Whether nothing was made anew, which is so in nearly all frames.
pub fn same(a: &[Arc<Element>], b: &[Arc<Element>]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| Arc::ptr_eq(a, b))
}

fn place(e: &Element) -> [f64; 4] {
    [e.x, e.y, e.width, e.height]
}

fn mix(a: [f64; 4], b: [f64; 4], u: f64) -> [f64; 4] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * u)
}

fn owner(e: &Element) -> Id {
    view::stands_with(e).unwrap_or_else(|| e.id.clone())
}

impl Stage {
    /// Takes these as they are, without anything on its way.
    pub fn settle(&mut self, all: &[Arc<Element>]) {
        (self.moves, self.comes, self.ghosts) = Default::default();
        if !same(&self.last, all) {
            self.last = all.to_vec();
        }
    }

    pub fn last(&self) -> &[Arc<Element>] {
        &self.last
    }

    pub fn is_moving(&self) -> bool {
        !(self.moves.is_empty() && self.comes.is_empty() && self.ghosts.is_empty())
    }

    /// Forgets what's done by now.
    pub fn sweep(&mut self, now: f64) {
        self.moves.retain(|_, m| !m.span.is_over(now));
        self.comes.retain(|_, s| !s.is_over(now));
        self.ghosts.retain(|g| !g.span.is_over(now));
    }

    /// Compares with what was there before, and has it go over into what's there now. `leaves` tells whether what's gone is
    /// still seen for a moment.
    pub fn look(&mut self, all: &[Arc<Element>], now: f64, leaves: bool) {
        if same(&self.last, all) {
            return;
        }
        let before: HashMap<&str, &Arc<Element>> = self.last.iter().map(|e| (e.id.as_str(), e)).collect();
        let there: HashSet<&str> = all.iter().map(|e| e.id.as_str()).collect();
        let (mut comes, mut moves, mut far): (Vec<&Arc<Element>>, Vec<&Arc<Element>>, f64) = (vec![], vec![], 0.0);
        // what's shown on something goes along with it, and by itself only changes
        let mut carriers: HashSet<Id> = HashSet::new();
        for e in all {
            match before.get(e.id.as_str()) {
                None => comes.push(e),
                Some(b) => {
                    let (p, q) = (place(b), place(e));
                    let by = (0..4).map(|i| (p[i] - q[i]).abs()).fold(0.0, f64::max);
                    let bent = e.kind == Kind::Arrow && by <= 0.01 && b.points != e.points;
                    if by <= 0.01 && !bent {
                        continue;
                    }
                    moves.push(e);
                    if owner(e) == e.id {
                        carriers.insert(e.id.clone());
                        far = far.max(if bent { 50.0 } else { by });
                    }
                }
            }
        }
        let gone: Vec<(usize, &Arc<Element>)> = self.last.iter().enumerate().filter(|(_, e)| !there.contains(e.id.as_str())).collect();
        if comes.len() + moves.len() + gone.len() > MOST * 4 || comes.iter().chain(&moves).filter(|e| owner(e) == e.id).count() > MOST {
            return self.settle(all);
        }
        // a nudge with a key is just there
        let length = if far <= 6.0 { 0.0 } else if far < 40.0 { GLIDE * 0.4 } else { GLIDE };
        let mut new: HashMap<Id, Move> = HashMap::new();
        for e in moves.into_iter().filter(|e| length > 0.0 && carriers.contains(&owner(e))) {
            let b = before[e.id.as_str()];
            // something else than its place is another drawing
            if e.kind != b.kind || e.kind == Kind::Freedraw && e.points != b.points {
                continue;
            }
            let from = self.now_at(b, now);
            let line = (e.kind == Kind::Arrow).then(|| Rc::new(self.path_now(b, now).unwrap_or_else(|| Path::of(b))));
            new.insert(e.id.clone(), Move { from, line, span: Span { start: now, length } });
        }
        // what was on its way and didn't change again goes on
        let changed: HashSet<&str> = all.iter().filter(|e| before.get(e.id.as_str()).is_some_and(|b| place(b) != place(e))).map(|e| e.id.as_str()).collect();
        self.moves.retain(|id, _| there.contains(id.as_str()) && !changed.contains(id.as_str()));
        self.moves.extend(new);
        let fresh: HashSet<Id> = comes.iter().map(|e| owner(e)).collect();
        let shapes = comes.iter().any(|e| e.kind != Kind::Arrow && owner(e) == e.id);
        for e in comes {
            let of = owner(e);
            // a detail that's new on something that was there, such as a tag, just appears
            let own = of == e.id || fresh.contains(&of);
            let on_line = e.kind != Kind::Arrow && all.iter().any(|a| a.id == of && a.kind == Kind::Arrow) && own;
            // lines wait for what they're between, and their names for them
            let (wait, length) = match (e.kind == Kind::Arrow, on_line) {
                (true, _) => (if shapes { APPEAR * 0.5 } else { 0.0 }, DRAW),
                (_, true) => (DRAW * 0.6, APPEAR),
                _ => (0.0, APPEAR),
            };
            self.comes.insert(e.id.clone(), Span { start: now + wait, length });
        }
        self.comes.retain(|id, _| there.contains(id.as_str()));
        // one that's back isn't a ghost any more
        self.ghosts.retain(|g| !there.contains(g.e.id.as_str()));
        if leaves {
            for (i, e) in gone {
                let after = self.last[i + 1..].iter().find(|e| there.contains(e.id.as_str()));
                self.ghosts.push(Ghost { e: e.clone(), before: after.map(|e| e.id.clone()), span: Span { start: now, length: FADE } });
            }
        }
        self.last = all.to_vec();
    }

    /// Where something is that's on its way. Nothing if it's in its place.
    pub fn seen_at(&self, id: &str, now: f64) -> Option<[f64; 4]> {
        let e = self.last.iter().find(|e| e.id == id).filter(|_| self.moves.contains_key(id))?;
        Some(self.now_at(e, now))
    }

    /// How far something is from its place.
    pub fn off(&self, id: &str, now: f64) -> Pt {
        self.seen_at(id, now).zip(self.last.iter().find(|e| e.id == id)).map_or([0.0, 0.0], |(p, e)| [p[0] - e.x, p[1] - e.y])
    }

    fn now_at(&self, e: &Element, now: f64) -> [f64; 4] {
        match self.moves.get(&e.id) {
            Some(m) => mix(m.from, place(e), Curve::Both.at(m.span.at(now))),
            None => place(e),
        }
    }

    /// The way of a line that's on its way.
    pub fn path_now(&self, e: &Element, now: f64) -> Option<Path> {
        let m = self.moves.get(&e.id)?;
        Some(m.line.as_ref()?.toward(&Path::of(e), Curve::Both.at(m.span.at(now))))
    }

    /// How much of a line that's new is there, and since when it's drawn as it stays.
    pub fn drawn(&self, id: &str, now: f64) -> Option<f64> {
        self.comes.get(id).map(|s| Curve::Both.at(s.at(now)))
    }

    /// The lines that are drawn by hand now.
    pub fn is_loose(&self, id: &str) -> bool {
        self.comes.contains_key(id) || self.moves.contains_key(id)
    }

    /// How strong something is that's just coming.
    pub fn strength(&self, id: &str, now: f64) -> f64 {
        self.comes.get(id).map_or(1.0, |s| Curve::Out.at(s.at(now)))
    }

    /// All as it's to be seen now, with what's gone but still fades.
    pub fn elements(&self, all: &[Arc<Element>], now: f64) -> Vec<Arc<Element>> {
        let mut behind: HashMap<Option<&Id>, Vec<Arc<Element>>> = HashMap::new();
        for g in &self.ghosts {
            behind.entry(g.before.as_ref()).or_default().push(g.e.clone());
        }
        let mut out = Vec::with_capacity(all.len() + self.ghosts.len());
        for e in all {
            out.extend(behind.remove(&Some(&e.id)).unwrap_or_default());
            // lines are drawn elsewhere while they move
            if !self.moves.contains_key(&e.id) || e.kind == Kind::Arrow {
                out.push(e.clone());
                continue;
            }
            let mut moved = (**e).clone();
            [moved.x, moved.y, moved.width, moved.height] = self.now_at(e, now);
            if e.kind == Kind::Text || e.has_points() {
                // letters are never stretched
                (moved.width, moved.height) = (e.width, e.height);
            }
            out.push(Arc::new(moved));
        }
        out.extend(behind.into_values().flatten());
        out
    }

    pub fn ghosts(&self, now: f64) -> impl Iterator<Item = (&Id, f64)> {
        self.ghosts.iter().map(move |g| (&g.e.id, 1.0 - Curve::Out.at(g.span.at(now))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape(id: &str, x: f64) -> Arc<Element> {
        Arc::new(Element { id: id.into(), kind: Kind::Rectangle, x, width: 100.0, height: 50.0, ..Default::default() })
    }

    #[test]
    fn what_comes_goes_and_moves() {
        let mut s = Stage::default();
        let (a, b) = (shape("a", 0.0), shape("b", 300.0));
        s.settle(&[a.clone(), b.clone()]);
        assert!(!s.is_moving());
        s.look(&[a.clone(), b.clone()], 1.0, true);
        assert!(!s.is_moving(), "nothing changed");
        let now = [shape("a", 200.0), shape("c", 500.0)];
        s.look(&now, 1.0, true);
        let at = |s: &Stage, t: f64| s.elements(&now, t).iter().map(|e| (e.id.clone(), e.x)).collect::<Vec<_>>();
        assert_eq!(at(&s, 1.0), [("a".to_string(), 0.0), ("c".into(), 500.0), ("b".into(), 300.0)], "what's gone is where it was");
        assert!((at(&s, 1.2)[0].1 - 100.0).abs() < 1e-6);
        assert!(s.strength("c", 1.0) == 0.0 && (s.strength("c", 1.14) - 0.875).abs() < 1e-9);
        let (id, left) = s.ghosts(1.1).next().unwrap();
        assert!(id == "b" && (left - 0.125).abs() < 1e-9);
        // moved on while it's still on its way, it goes on from there
        let next = [shape("a", 400.0), now[1].clone()];
        s.look(&next, 1.2, true);
        let x = |t| s.elements(&next, t)[0].x;
        assert!((x(1.2) - 100.0).abs() < 1e-6 && (x(1.4) - 250.0).abs() < 1e-6);
        s.sweep(1.6);
        assert!(!s.is_moving());
        assert_eq!(s.elements(&next, 1.6)[0].x, 400.0);
    }

    #[test]
    fn small_steps_and_large_changes_are_just_there() {
        let mut s = Stage::default();
        s.settle(&[shape("a", 0.0)]);
        s.look(&[shape("a", 5.0)], 1.0, true);
        assert!(!s.is_moving());
        let many: Vec<_> = (0..MOST + 1).map(|i| shape(&i.to_string(), 0.0)).collect();
        s.look(&many, 2.0, true);
        assert!(!s.is_moving() && s.last().len() == MOST + 1);
    }

    #[test]
    fn what_comes_back_isnt_a_ghost() {
        let mut s = Stage::default();
        let a = shape("a", 0.0);
        s.settle(std::slice::from_ref(&a));
        s.look(&[], 1.0, true);
        assert_eq!(s.elements(&[], 1.05).len(), 1);
        s.look(std::slice::from_ref(&a), 1.1, true);
        assert_eq!(s.elements(&[a], 1.1).len(), 1);
    }
}
