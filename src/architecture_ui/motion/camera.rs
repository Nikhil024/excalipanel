//! Gliding from what's in view to what's to be in view. It's found out by looking: whatever put another part of the diagram
//! in view did so at once, and it's shown as a glide there.

use super::engine::{Curve, Span};
use crate::geom::*;
use egui::Rect;

/// What's in view: the point at the top left, and how large all is.
pub type View = (Pt, f64);

#[derive(Clone, Copy, Debug)]
pub struct Glide {
    pub from: View,
    pub to: View,
    pub span: Span,
}

/// Somewhere between two views. `middle` is the middle of the canvas, from its corner.
pub fn between(from: View, to: View, middle: Pt, u: f64) -> View {
    let center = |v: View| add(v.0, mul(middle, 1.0 / v.1));
    let zoom = from.1 * (to.1 / from.1).powf(u);
    // what's the same place in both stays where it is on the screen
    let k = if (to.1 / from.1 - 1.0).abs() < 0.01 { u } else { (1.0 / from.1 - 1.0 / zoom) / (1.0 / from.1 - 1.0 / to.1) };
    let c = lerp(center(from), center(to), k);
    (sub(c, mul(middle, 1.0 / zoom)), zoom)
}

impl Glide {
    pub fn new(from: View, to: View, size: Pt, now: f64) -> Glide {
        let middle = mul(size, 0.5);
        let screens = |v: View| {
            let d = sub(add(v.0, mul(middle, 1.0 / v.1)), add(to.0, mul(middle, 1.0 / to.1)));
            d[0].hypot(d[1]) * v.1.min(to.1) / size[0].hypot(size[1]).max(1.0)
        };
        let mut from = from;
        let far = screens(from);
        if far > 1.2 {
            // from the other end of a large diagram it only comes in from that side
            from = (lerp(to.0, from.0, 1.2 / far), from.1);
        }
        let zoomed = (to.1 / from.1).ln().abs();
        let length = 0.25 + 0.15 * (far.min(1.2) / 1.2).max((zoomed / 1.2).min(1.0));
        Glide { from, to, span: Span { start: now, length } }
    }

    pub fn at(&self, now: f64, size: Pt) -> View {
        if self.span.is_over(now) { self.to } else { between(self.from, self.to, mul(size, 0.5), Curve::Both.at(self.span.at(now))) }
    }
}

/// A view in which what `to` shows in all of `free` is only as large as `place`, and there.
pub fn within(to: View, free: Rect, place: Rect) -> View {
    let k = (place.width() / free.width()).min(place.height() / free.height()).clamp(0.3, 3.5) as f64;
    let zoom = to.1 * k;
    let point = |r: Rect| [r.center().x as f64, r.center().y as f64];
    // the middle of what's free is a point of the diagram, and that's in the middle of the place then
    let p = add(to.0, mul(point(free), 1.0 / to.1));
    (sub(p, mul(point(place), 1.0 / zoom)), zoom)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, vec2};

    const SIZE: Pt = [1000.0, 800.0];

    #[test]
    fn a_glide_arrives_exactly() {
        let (a, b) = (([0.0, 0.0], 1.0), ([500.0, 100.0], 1.0));
        let g = Glide::new(a, b, SIZE, 2.0);
        assert!((0.25..=0.4).contains(&g.span.length), "{}", g.span.length);
        assert_eq!((g.at(2.0, SIZE), g.at(9.0, SIZE)), (a, b));
        let half = g.at(2.0 + g.span.length / 2.0, SIZE);
        assert!((half.0[0] - 250.0).abs() < 1e-6 && (half.0[1] - 50.0).abs() < 1e-6);
    }

    #[test]
    fn a_place_on_the_screen_stays_while_it_gets_larger() {
        // the scene point 300, 200 is at the same place in both
        let (a, b) = (([0.0, 0.0], 1.0), ([150.0, 100.0], 2.0));
        for u in [0.0, 0.3, 0.7, 1.0] {
            let (s, z) = between(a, b, mul(SIZE, 0.5), u);
            let at = [(300.0 - s[0]) * z, (200.0 - s[1]) * z];
            assert!(dist(at, [300.0, 200.0]) < 1e-6, "{at:?}");
        }
    }

    #[test]
    fn from_far_away_it_only_comes_in_from_the_side() {
        let g = Glide::new(([90_000.0, 0.0], 1.0), ([0.0, 0.0], 1.0), SIZE, 0.0);
        assert!(g.from.0[0] > 0.0 && g.from.0[0] < 2000.0);
    }

    #[test]
    fn a_diagram_starts_within_its_object() {
        let free = Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 800.0));
        let place = Rect::from_min_size(pos2(200.0, 100.0), vec2(500.0, 400.0));
        let (s, z) = within(([0.0, 0.0], 1.0), free, place);
        assert_eq!(z, 0.5);
        assert_eq!([(500.0 - s[0]) * z, (400.0 - s[1]) * z], [450.0, 300.0]);
    }
}
