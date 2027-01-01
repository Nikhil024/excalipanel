//! Lines between objects as they're drawn while they move, and the short marks that drift along them.

use crate::architecture::view::{self, Part};
use crate::architecture::{Diagram, Id};
use crate::canvas::Canvas;
use crate::color;
use crate::geom::*;
use crate::model::{Element, Kind};
use crate::shape;
use egui::{Color32, Painter, Pos2, Shape, Stroke, Vec2, vec2};
use std::collections::HashMap;
use std::sync::Arc;

/// A line with how far each of its points is along it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Path {
    pts: Vec<Pt>,
    at: Vec<f64>,
}

impl Path {
    pub fn new(pts: Vec<Pt>) -> Path {
        let mut at = Vec::with_capacity(pts.len());
        let mut far = 0.0;
        for (i, p) in pts.iter().enumerate() {
            far += if i > 0 { dist(pts[i - 1], *p) } else { 0.0 };
            at.push(far);
        }
        Path { pts, at }
    }

    pub fn of(e: &Element) -> Path {
        Path::new(shape::centerline(e).into_iter().map(|p| add(p, [e.x, e.y])).collect())
    }

    pub fn length(&self) -> f64 {
        self.at.last().copied().unwrap_or(0.0)
    }

    pub fn bounds(&self) -> Bounds {
        Bounds::from_points(self.pts.iter().copied())
    }

    /// The point that far along it.
    pub fn point(&self, s: f64) -> Pt {
        let Some(last) = self.pts.last() else { return [0.0, 0.0] };
        let i = self.at.partition_point(|a| *a <= s);
        if i == 0 {
            return self.pts[0];
        }
        let Some(b) = self.pts.get(i) else { return *last };
        let l = self.at[i] - self.at[i - 1];
        lerp(self.pts[i - 1], *b, if l > 0.0 { (s - self.at[i - 1]) / l } else { 0.0 })
    }

    /// The part from one place to another, with the bends between them.
    pub fn part(&self, from: f64, to: f64) -> Vec<Pt> {
        let (from, to) = (from.max(0.0), to.min(self.length()));
        if from >= to {
            return vec![];
        }
        let (a, b) = (self.at.partition_point(|s| *s <= from), self.at.partition_point(|s| *s < to));
        let mut out = vec![self.point(from)];
        out.extend_from_slice(self.pts.get(a..b).unwrap_or_default());
        out.push(self.point(to));
        out
    }

    pub fn distance(&self, p: Pt) -> f64 {
        dist_to_polyline(p, &self.pts, false)
    }

    pub fn turned(&self) -> Path {
        Path::new(self.pts.iter().rev().copied().collect())
    }

    /// Somewhere on the way from this line to another. Both keep their corners at the start and the end of it.
    pub fn toward(&self, to: &Path, u: f64) -> Path {
        let (a, b) = (self.length(), to.length());
        if a <= 0.0 || b <= 0.0 {
            return to.clone();
        }
        let mut all: Vec<f64> = self.at.iter().map(|s| s / a).chain(to.at.iter().map(|s| s / b)).collect();
        all.sort_by(f64::total_cmp);
        all.dedup_by(|x, y| (*x - *y).abs() < 1e-6);
        Path::new(all.into_iter().map(|k| lerp(self.point(k * a), to.point(k * b), u)).collect())
    }

    /// The stretches of it that are in one of these places.
    pub fn within(&self, places: &[Bounds]) -> Vec<(f64, f64)> {
        let mut out: Vec<(f64, f64)> = vec![];
        if places.is_empty() || !places.iter().any(|b| b.intersects(&self.bounds())) {
            return out;
        }
        let step = 3.0;
        let n = (self.length() / step).ceil() as usize;
        for i in 0..=n.min(4000) {
            let s = i as f64 * step;
            let p = self.point(s);
            if !places.iter().any(|b| b.contains(p)) {
                continue;
            }
            match out.last_mut() {
                Some(l) if s - l.1 <= step * 1.5 => l.1 = s,
                _ => out.push((s, s)),
            }
        }
        out
    }
}

/// Which way what's told by a line goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Onward,
    Back,
    Both,
    /// It has no direction, so nothing moves on it.
    Neither,
}

/// A connection on the diagram in front.
pub struct Line {
    pub id: Id,
    /// The placements it's between.
    pub ends: [Id; 2],
    pub e: Arc<Element>,
    pub path: Path,
    /// Where its name and the like are, along it.
    pub gaps: Vec<(f64, f64)>,
    pub way: Way,
    /// Whether somebody wants it to be still.
    pub still: bool,
    pub bounds: Bounds,
    /// What's in its way, such as its name.
    places: Vec<(Id, Bounds)>,
}

impl Line {
    /// Where its name and the like are along another way, with each so far from its place.
    pub fn gaps_on(&self, path: &Path, off: impl Fn(&str) -> Pt) -> Vec<(f64, f64)> {
        path.within(&self.places.iter().map(|(id, b)| b.translate(off(id))).collect::<Vec<_>>())
    }
}

fn way(e: &Element) -> Way {
    match (e.start_arrowhead.is_some(), e.end_arrowhead.is_some()) {
        (false, true) => Way::Onward,
        (true, false) => Way::Back,
        (true, true) => Way::Both,
        (false, false) => Way::Neither,
    }
}

/// All connections among these elements. Those of `known` that are still the same aren't worked out again.
pub fn lines(all: &[Arc<Element>], d: &Diagram, known: Vec<Line>) -> Vec<Line> {
    let mut known: HashMap<Id, Line> = known.into_iter().map(|l| (l.id.clone(), l)).collect();
    let mut places: HashMap<Id, Vec<(Id, Bounds)>> = HashMap::new();
    let is_line = |id: &str| d.edges.contains_key(id);
    for e in all.iter().filter(|e| e.kind != Kind::Arrow) {
        let of = e.part_of().or(e.container_id.as_deref()).filter(|i| is_line(i));
        // the back of a row of tags and the like is as wide as what's on it
        if let Some(of) = of {
            places.entry(of.into()).or_default().push((e.id.clone(), shape::scene_bounds(e).expand(4.0)));
        }
    }
    let mut out = vec![];
    for e in all.iter().filter(|e| e.kind == Kind::Arrow) {
        let Some(Part::Edge { edge, .. }) = view::part(e) else { continue };
        let Some(v) = d.edges.get(&edge) else { continue };
        let still = v.extra.get(STILL).is_some_and(|s| s == true);
        let places = places.remove(&edge).unwrap_or_default();
        let as_it_was = |b: &Element| (b.x, b.y, &b.points, &b.roundness, &b.elbowed) == (e.x, e.y, &e.points, &e.roundness, &e.elbowed);
        let same = |l: &Line| (Arc::ptr_eq(&l.e, e) || as_it_was(&l.e)) && l.places == places;
        if let Some(l) = known.remove(&edge).filter(same) {
            out.push(Line { still, way: way(e), e: e.clone(), ends: [v.from.clone(), v.to.clone()], ..l });
            continue;
        }
        let path = Path::of(e);
        let (gaps, bounds) = (path.within(&places.iter().map(|p| p.1).collect::<Vec<_>>()), path.bounds());
        out.push(Line { id: edge, ends: [v.from.clone(), v.to.clone()], e: e.clone(), path, gaps, way: way(e), still, bounds, places });
    }
    out
}

/// What an edge has in the file if nothing is to move on it.
pub const STILL: &str = "still";

/// The marks on a line: how long, how far from one to the next, and how fast, all as on the diagram.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marks {
    pub long: f64,
    pub every: f64,
    pub speed: f64,
}

/// A line of short marks for each style. Dots go faster than dashes, and look lighter for it.
pub fn marks(style: &str) -> Marks {
    match style {
        "dashed" => Marks { long: 9.0, every: 18.0, speed: 16.0 },
        "dotted" => Marks { long: 1.5, every: 9.0, speed: 26.0 },
        _ => Marks { long: 11.0, every: 48.0, speed: 24.0 },
    }
}

/// Where the marks of a line are at a time, each as from where to where. They go on whatever else happens, as only the time
/// and the line itself count.
pub fn drift(m: Marks, length: f64, id: &str, now: f64) -> impl Iterator<Item = (f64, f64)> {
    // not all in step
    let own = id.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b.into())) % 97;
    let first = (now * m.speed + own as f64 / 97.0 * m.every).rem_euclid(m.every) - m.every;
    let n = ((length - first) / m.every).ceil().max(0.0) as usize;
    (0..n).map(move |i| first + i as f64 * m.every).map(move |s| (s, s + m.long)).filter(move |(a, b)| *b > 0.0 && *a < length)
}

/// How a line looks on the screen.
#[derive(Clone, Copy)]
pub struct Look {
    pub color: Color32,
    pub width: f32,
}

pub fn ink(css: &str, dark: bool) -> Color32 {
    let c = color::resolve(css, dark);
    Color32::from_rgb(c.0, c.1, c.2)
}

/// Whether it's a colour somebody chose, and not only a gray.
fn is_coloured(c: Color32) -> bool {
    let all = [c.r(), c.g(), c.b()];
    all.iter().max().expect("three") - all.iter().min().expect("three") > 50
}

/// The colour of the light around something, and of the marks on a line: its own if it has one, or else one that's seen on
/// gray, in the dark too.
pub fn tint(css: &str, dark: bool) -> Color32 {
    let c = ink(css, dark);
    if is_coloured(c) { c } else { Color32::from_rgb(0x7f, 0x7a, 0xff) }
}

pub fn on_screen(c: &Canvas, pts: &[Pt]) -> Vec<Pos2> {
    pts.iter().map(|p| c.to_screen(*p)).collect()
}

fn stroke(p: &Painter, pts: Vec<Pos2>, s: Stroke) {
    match pts[..] {
        [a, b] => drop(p.line_segment([a, b], s)),
        [_, _, ..] => drop(p.add(Shape::line(pts, s))),
        _ => {}
    }
}

/// A line without a hand-drawn look, for as long as it moves: from its start to a part of it, with a head at the end.
#[allow(clippy::too_many_arguments)]
pub fn paint_line(p: &Painter, c: &Canvas, path: &Path, e: &Element, look: Look, part: f64, gaps: &[(f64, f64)], phase: f64) {
    let to = path.length() * part;
    let dash = match e.stroke_style.as_str() {
        "dashed" | "dotted" => Some(marks(&e.stroke_style)),
        _ => None,
    };
    // a line that's drawn by hand is a little wider, as it goes there twice
    let s = Stroke::new(look.width * if dash.is_none() { 1.25 } else { 1.0 }, look.color);
    let clear = |a: f64, b: f64| gaps.iter().all(|g| b <= g.0 || a >= g.1);
    match dash {
        Some(m) => {
            let first = phase.rem_euclid(m.every) - m.every;
            let n = ((to - first) / m.every).ceil().max(0.0) as usize;
            for a in (0..n).map(|i| first + i as f64 * m.every) {
                let (a, b) = (a.max(0.0), (a + m.long).min(to));
                if clear(a, b) {
                    stroke(p, on_screen(c, &path.part(a, b)), s);
                }
            }
        }
        None => {
            let mut from = 0.0;
            for g in gaps.iter().filter(|g| g.0 < to) {
                stroke(p, on_screen(c, &path.part(from, g.0)), s);
                from = g.1;
            }
            stroke(p, on_screen(c, &path.part(from, to)), s);
        }
    }
    let size = 30f64.min(path.length() * 0.5);
    if to < size * 0.7 {
        return;
    }
    for (is, back) in [(e.end_arrowhead.is_some(), false), (e.start_arrowhead.is_some(), true)] {
        if !is {
            continue;
        }
        let (tip, from) = if back { (path.point(0.0), path.point(size * 0.6)) } else { (path.point(to), path.point(to - size * 0.6)) };
        let d = dist(tip, from);
        if d <= 0.0 {
            continue;
        }
        let base = add(tip, mul(sub(from, tip), size / d));
        for angle in [-20f64, 20.0] {
            stroke(p, on_screen(c, &[tip, rotate(base, tip, angle.to_radians())]), s);
        }
    }
}

/// A bent line in one colour, given by where it is on the diagram.
pub fn stroke_on(p: &Painter, c: &Canvas, pts: &[Pt], s: Stroke) {
    stroke(p, on_screen(c, pts), s);
}

/// A soft light behind a line.
pub fn paint_glow(p: &Painter, c: &Canvas, path: &Path, gaps: &[(f64, f64)], color: Color32, strength: f64) {
    if strength <= 0.01 {
        return;
    }
    let zoom = (c.zoom as f32).clamp(0.5, 1.6);
    let mut from = 0.0;
    // not over the name of the line
    for (a, b) in gaps.iter().copied().chain([(path.length(), path.length())]) {
        let pts = on_screen(c, &path.part(from, a));
        for (width, a) in [(16.0, 0.09), (11.0, 0.13), (6.5, 0.20)] {
            stroke(p, pts.clone(), Stroke::new(width * zoom, color.gamma_multiply(a * strength as f32)));
        }
        from = b;
    }
}

/// The marks that drift along a line.
pub struct Drift<'a> {
    pub line: &'a Line,
    pub color: Color32,
    pub alpha: f64,
    /// From 0 at rest to 1 under the pointer.
    pub strength: f64,
    pub now: f64,
}

pub fn paint_drift(p: &Painter, c: &Canvas, d: &Drift) {
    let l = d.line;
    let width = (l.e.stroke_width * c.zoom).clamp(1.0, 6.0) as f32 * (1.8 + 0.4 * d.strength as f32);
    let run = Run { width, color: d.color, alpha: d.alpha * (0.85 + 0.15 * d.strength), now: d.now, beside: 0.0 };
    let turned = || (l.path.turned(), l.gaps.iter().rev().map(|g| (l.path.length() - g.1, l.path.length() - g.0)).collect::<Vec<_>>());
    match l.way {
        Way::Onward => run.paint(p, c, &l.path, &l.gaps, &l.id),
        Way::Back => {
            let (path, gaps) = turned();
            run.paint(p, c, &path, &gaps, &l.id);
        }
        // each on its own side of the line
        Way::Both => {
            let (path, gaps) = turned();
            let run = Run { beside: (l.e.stroke_width * c.zoom).clamp(1.5, 4.0) as f32, ..run };
            run.paint(p, c, &l.path, &l.gaps, &l.id);
            run.paint(p, c, &path, &gaps, &l.id);
        }
        Way::Neither => {}
    }
}

/// Marks along a way of one's own.
#[allow(clippy::too_many_arguments)]
pub fn paint_marks(p: &Painter, c: &Canvas, path: &Path, gaps: &[(f64, f64)], id: &str, now: f64, color: Color32, alpha: f64) {
    Run { width: (2.2 * c.zoom).clamp(1.2, 4.0) as f32, color, alpha, now, beside: 0.0 }.paint(p, c, path, gaps, id);
}

struct Run {
    width: f32,
    color: Color32,
    alpha: f64,
    now: f64,
    /// How far they're to the right of the way they go.
    beside: f32,
}

impl Run {
    fn paint(&self, p: &Painter, c: &Canvas, path: &Path, gaps: &[(f64, f64)], id: &str) {
        let (length, zoom) = (path.length(), c.zoom);
        if length * zoom < 24.0 {
            return;
        }
        let mut m = marks("solid");
        // from afar they'd be too small and too many
        let k = (0.6 / zoom).max(1.0);
        (m.long, m.every) = (m.long * k, m.every * k);
        let seen = c.view_bounds().expand(20.0);
        for (a, b) in drift(m, length, id, self.now) {
            let (a, b) = (a.max(0.0), b.min(length));
            if gaps.iter().any(|g| b > g.0 && a < g.1) || !seen.contains(path.point(a)) {
                continue;
            }
            // they come and go gently at the ends, and aren't on the head
            let middle = (a + b) / 2.0;
            let near = (middle / 16.0).min((length - middle) / 22.0).clamp(0.0, 1.0);
            let mut pts = on_screen(c, &path.part(a, b));
            if self.beside != 0.0
                && let (Some(x), Some(y)) = (pts.first(), pts.last())
            {
                let along: Vec2 = (*y - *x).normalized();
                let by = vec2(-along.y, along.x) * self.beside;
                pts.iter_mut().for_each(|p| *p += by);
            }
            let color = self.color.gamma_multiply((self.alpha * near) as f32);
            if self.width >= 2.5 {
                // round ends, as from a pen
                for end in [pts.first(), pts.last()].into_iter().flatten() {
                    p.circle_filled(*end, self.width * 0.5, color);
                }
            }
            stroke(p, pts, Stroke::new(self.width, color));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bent() -> Path {
        Path::new(vec![[0.0, 0.0], [100.0, 0.0], [100.0, 50.0]])
    }

    #[test]
    fn places_along_a_line() {
        let p = bent();
        assert_eq!((p.length(), p.point(-5.0), p.point(40.0), p.point(120.0), p.point(999.0)), (150.0, [0.0, 0.0], [40.0, 0.0], [100.0, 20.0], [100.0, 50.0]));
        assert_eq!(p.part(90.0, 110.0), [[90.0, 0.0], [100.0, 0.0], [100.0, 10.0]], "it goes around the corner");
        assert!(p.part(20.0, 20.0).is_empty() && p.part(200.0, 300.0).is_empty());
        assert_eq!(p.turned().point(10.0), [100.0, 40.0]);
        let b = Bounds::from_corners([30.0, -10.0], [60.0, 10.0]);
        assert_eq!(p.within(&[b]), [(30.0, 60.0)]);
    }

    #[test]
    fn a_line_goes_over_into_another() {
        let (a, b) = (bent(), Path::new(vec![[0.0, 100.0], [200.0, 100.0]]));
        assert_eq!(a.toward(&b, 0.0).bounds(), a.bounds());
        assert_eq!(a.toward(&b, 1.0).bounds(), b.bounds());
        assert_eq!(a.toward(&b, 0.5).point(0.0), [0.0, 50.0]);
    }

    #[test]
    fn marks_only_go_by_the_time() {
        let m = marks("solid");
        let at = |now| drift(m, 300.0, "x", now).map(|a| a.0).collect::<Vec<_>>();
        let (a, b) = (at(5.0), at(5.5));
        // half a second is 12 along the line
        assert!((b[1] - a[1] - 12.0).abs() < 1e-9);
        assert!(a.windows(2).all(|w| (w[1] - w[0] - m.every).abs() < 1e-9));
        let (again, later) = (at(5.0), at(5.0 + m.every / m.speed));
        assert_eq!(a, again);
        assert!((later[0] - a[0]).abs() < 1e-6, "after one round it's the same picture");
        assert!(drift(m, 0.0, "x", 1.0).count() <= 1);
    }
}
