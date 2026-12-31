//! A click while a drawing is only looked at: what goes through that object or line lights up, the rest steps back, and a light runs along
//! all of it, from what's furthest away to where it ends. `architecture::through` says what that is.

use super::lines::{Drift, Line, Look, paint_drift, paint_glow, paint_line, stroke_on};
use super::{App, Amount, Part, Path, on_canvas, paint_halo, round_of};
use crate::architecture::through::{Along, Far, Through, through};
use crate::architecture::{Diagram, Flow, Id, Kind, Model, flows};
use crate::geom::Pt;
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::ui::{icon_button, island};
use egui::{Align2, Color32, Context, Painter, Pos2, RichText, Sense, Stroke, StrokeKind, Ui, vec2};
use std::collections::HashMap;
use std::sync::Arc;

/// How long the light takes along one line, and how long it's away before it starts anew.
pub const HOP: f64 = 0.7;
pub const AWAY: f64 = 0.8;
/// How long what it came to stays bright.
const FLARE: f64 = 0.6;
/// With more lines than this nothing runs, as nobody could follow it.
const MOST_RUNNING: usize = 150;

/// What's lit.
pub struct Light {
    diagram: Id,
    /// The placement or edge that was clicked.
    part: Id,
    far: Far,
    found: Through,
    turns: Vec<i32>,
    /// The state of the project that `found` is of.
    state: Option<u64>,
    /// When the light set off.
    since: f64,
    /// The flows that tell of it.
    flows: Vec<(Id, String)>,
}

/// What comes to it has another colour than what goes away from it.
pub fn color_of(step: i32, dark: bool) -> Color32 {
    match (step < 0, dark) {
        (true, false) => Color32::from_rgb(0x0b, 0x72, 0x85),
        (true, true) => Color32::from_rgb(0x66, 0xd9, 0xe8),
        (false, _) => crate::ui::accent(dark),
    }
}

impl Light {
    /// How far the light is at its turn: which one, and how far along. Nothing while it's away.
    fn at(&self, now: f64) -> Option<(i32, f64)> {
        let whole = self.turns.len() as f64 * HOP + AWAY;
        let t = (now - self.since).max(0.0) % whole / HOP;
        self.turns.get(t as usize).map(|n| (*n, t.fract()))
    }

    /// How bright something is that the light came to at the end of a turn, or left at the start of the first.
    fn flare(&self, level: i32, now: f64) -> f64 {
        let whole = self.turns.len() as f64 * HOP + AWAY;
        let t = (now - self.since).max(0.0) % whole;
        // what's before it is left at its own turn, and what's after it is come to at the end of that
        let i = match level {
            n if n < 0 => self.turns.iter().position(|s| *s == n).map(|i| i as f64),
            0 => self.turns.iter().position(|s| *s >= 0).map(|i| i as f64).or(Some(self.turns.len() as f64)),
            n => self.turns.iter().position(|s| *s == n).map(|i| i as f64 + 1.0),
        };
        let Some(at) = i.map(|i| i * HOP) else { return 0.0 };
        if t < at || self.turns.is_empty() { 0.0 } else { (1.0 - (t - at) / FLARE).max(0.0) }
    }
}

/// The flows of a diagram with a step about something on it, or about a line there.
fn telling(m: &Model, d: &Diagram, part: &str) -> Vec<(Id, String)> {
    let is_it = |p: &Id| p == part || d.edges.get(p).is_some_and(|e| e.from == part || e.to == part);
    let of = |f: &&Arc<Flow>| f.diagram == d.id && !f.steps.is_empty() && flows::on_canvas(m, f).iter().any(|(p, _)| is_it(p));
    let mut all: Vec<&Arc<Flow>> = m.flows.values().filter(of).collect();
    all.sort_by(|a, b| a.order.total_cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
    all.into_iter().map(|f| (f.id.clone(), f.name.clone())).collect()
}

impl App {
    /// Lights up what goes through an object or a line of the diagram in front, given as its placement or edge.
    pub fn show_through(&mut self, part: &str, far: Far) {
        let Some(d) = self.diagram().filter(|d| d.placements.contains_key(part) || d.edges.contains_key(part)) else { return };
        self.end_reach();
        self.lights_off();
        let since = self.canvas.time + 0.25;
        self.architecture.motion.light = Some(Light { diagram: d.id.clone(), part: part.into(), far, found: Through::default(), turns: vec![], state: None, since, flows: vec![] });
    }

    pub fn end_through(&mut self) -> bool {
        self.architecture.motion.light.take().is_some()
    }

    /// What's lit now, with what was clicked.
    pub fn through_shown(&self) -> Option<(&Id, &Through)> {
        self.architecture.motion.light.as_ref().map(|l| (&l.part, &l.found))
    }

    /// At which turn the light is, and how far along the lines of it.
    pub fn through_runs(&self) -> Option<(i32, f64)> {
        self.architecture.motion.light.as_ref()?.at(self.canvas.time)
    }

    /// Somebody clicked while they only look.
    pub(crate) fn look_through(&mut self, at: Pos2) {
        if self.arch.is_none() || self.page().is_some() || self.is_playing() {
            return;
        }
        let p = self.where_it_goes(self.canvas.to_scene(at));
        match self.part_at(p) {
            Some(Part::Node { placement: part, .. } | Part::Edge { edge: part, .. }) => {
                let far = self.architecture.motion.light.as_ref().map_or(Far::All, |l| l.far);
                self.show_through(&part, far);
            }
            _ => drop(self.end_through()),
        }
    }

    /// It's for one diagram while that's only looked at, and goes along with what's chosen elsewhere, such as in the tree at the side.
    pub(super) fn look_after_through(&mut self, ctx: &Context) {
        let chosen = match self.selected_part() {
            Some(Part::Node { placement: p, .. } | Part::Edge { edge: p, .. }) if self.view && !self.is_playing() && !egui::Popup::is_any_open(ctx) => Some(p),
            _ => None,
        };
        let other = chosen != self.architecture.motion.picked;
        if other {
            self.architecture.motion.picked = chosen.clone();
            if let Some(p) = chosen.filter(|_| self.page().is_none()) {
                self.show_through(&p, self.architecture.motion.light.as_ref().map_or(Far::All, |l| l.far));
            }
        }
        let Some(l) = &self.architecture.motion.light else { return };
        let there = self.diagram().is_some_and(|d| d.id == l.diagram && (d.placements.contains_key(&l.part) || d.edges.contains_key(&l.part)));
        if !there || !self.view || self.page().is_some() || self.is_playing() {
            self.architecture.motion.light = None;
        }
    }

    /// How far away each part is, once that's worked out for how the project is now. `true` if it's another answer.
    pub(super) fn lit_parts(&mut self) -> (Option<HashMap<Id, usize>>, bool) {
        let Some(l) = &self.architecture.motion.light else { return (None, false) };
        let (Some(s), Some(d)) = (self.session(), self.diagram()) else { return (None, false) };
        let levels = |f: &Through| f.levels().map(|(i, n)| (i.clone(), n)).collect::<HashMap<_, _>>();
        if l.state == Some(s.state()) {
            return (Some(levels(&l.found)), false);
        }
        let found = through(s.model(), &d, &l.part, l.far);
        let (state, flows, all) = (s.state(), telling(s.model(), &d, &l.part), levels(&found));
        let l = self.architecture.motion.light.as_mut().expect("just there");
        (l.turns, l.found, l.state, l.flows) = (found.turns(), found, Some(state), flows);
        (Some(all), true)
    }

    pub(super) fn paint_through(&mut self, p: &Painter) {
        let Some(l) = &self.architecture.motion.light else { return };
        let (now, dark, c, m) = (self.canvas.time, self.prefs.dark, &self.canvas, &self.architecture.motion);
        let (zoom, seen) = (c.zoom as f32, c.view_bounds());
        let runs = self.motion() == Amount::Full && l.found.edges.len() <= MOST_RUNNING && !l.turns.is_empty();
        let come = |id: &str| m.values.get(&format!("reach/{id}"), 1.0, now) * self.ed.veil.get(id).copied().unwrap_or(1.0);
        let light = l.at(now).filter(|_| runs && now >= l.since);
        let mut drifted = usize::from(runs);
        for line in m.lines.iter().filter(|x| x.bounds.expand(20.0).intersects(&seen) && !m.stage.is_loose(&x.id)) {
            let Some(hop) = l.found.edges.get(&line.id) else { continue };
            let (color, a) = (color_of(hop.step, dark), come(&line.id));
            if a <= 0.02 {
                continue;
            }
            paint_glow(p, c, &line.path, &line.gaps, color, 0.7 * a);
            let look = Look { color: color.gamma_multiply(a as f32), width: (line.e.stroke_width as f32 * zoom * 1.25).clamp(1.4, 5.0) };
            paint_line(p, c, &line.path, &line.e, look, 1.0, &line.gaps, 0.0);
            if !runs || hop.along == Along::Still {
                continue;
            }
            let pale = if dark { Color32::from_rgb(0x20, 0x20, 0x24) } else { Color32::WHITE };
            paint_drift(p, c, &Drift { line, color: pale, alpha: 0.7 * a, strength: 0.4, now });
            drifted += 1;
            if let Some((turn, u)) = light.filter(|t| t.0 == hop.step) {
                debug_assert_eq!(turn, hop.step);
                for back in [false, true] {
                    if hop.along == Along::Both || (hop.along == Along::Back) == back {
                        self.paint_light(p, line, back, u, color, a);
                    }
                }
            }
        }
        for (id, n) in &l.found.placements {
            let Some(e) = self.ed.get(id).filter(|e| !e.has_points() && !self.ed.is_veiled(e)) else { continue };
            let at = on_canvas(c, crate::shape::scene_bounds(e));
            if !at.expand(40.0).intersects(c.rect) {
                continue;
            }
            let (color, a) = (color_of(*n, dark), come(id) as f32);
            if *id == l.part {
                paint_halo(p, c, e, color, a);
            } else {
                p.rect_stroke(at.expand(2.0), round_of(e) as f32 * zoom + 2.0, Stroke::new(2.0, color.gamma_multiply(a)), StrokeKind::Outside);
            }
            // where the light came to just now
            let flare = if runs && now >= l.since { l.flare(*n, now) as f32 } else { 0.0 };
            if flare > 0.01 {
                // it spreads as it goes
                let far = 3.0 + 13.0 * (1.0 - flare);
                p.rect_stroke(at.expand(far), round_of(e) as f32 * zoom + far, Stroke::new(1.0 + 5.0 * flare, color.gamma_multiply(0.8 * flare * a)), StrokeKind::Middle);
            }
        }
        self.architecture.motion.drifted += drifted;
    }

    /// The light on a line, with what it leaves behind it. It goes below the names.
    fn paint_light(&self, p: &Painter, line: &Line, back: bool, u: f64, color: Color32, a: f64) {
        let c = &self.canvas;
        let whole = line.path.length();
        // gently off and gently in
        let u = u * u * (3.0 - 2.0 * u);
        let turned: Path;
        let path = if back {
            turned = line.path.turned();
            &turned
        } else {
            &line.path
        };
        let hides = |s: f64| line.gaps.iter().any(|g| if back { (whole - g.1..=whole - g.0).contains(&s) } else { (g.0..=g.1).contains(&s) });
        let (head, tail) = (u * whole, (whole * 0.45).clamp(30.0, 160.0));
        let zoom = (c.zoom as f32).clamp(0.65, 1.6);
        let n = 14;
        for i in 0..n {
            let (from, to) = (head - tail * (1.0 - i as f64 / n as f64), head - tail * (1.0 - (i + 1) as f64 / n as f64));
            if to <= 0.0 || hides((from.max(0.0) + to) / 2.0) {
                continue;
            }
            let k = (i + 1) as f32 / n as f32;
            stroke_on(p, c, &path.part(from.max(0.0), to), Stroke::new((3.0 + 8.0 * k) * zoom, color.gamma_multiply(k * k * a as f32)));
        }
        if !hides(head) {
            let at: Pt = path.point(head);
            let at = c.to_screen(at);
            for (r, s) in [(24.0, 0.10), (18.0, 0.16), (13.0, 0.28)] {
                p.circle_filled(at, r * zoom, color.gamma_multiply(s * a as f32));
            }
            p.circle_filled(at, 8.5 * zoom, color.gamma_multiply(a as f32));
            p.circle_filled(at, 5.0 * zoom, Color32::WHITE.gamma_multiply(a as f32));
        }
    }

    /// What's lit and how far, the flows that tell of it, and the way out.
    pub(crate) fn show_through_bar(&mut self, ctx: &Context, left: f32, right: f32) {
        let (Some(l), Some(s), Some(d)) = (&self.architecture.motion.light, self.session(), self.diagram()) else { return };
        let m = s.model();
        let name = match (d.placements.get(&l.part), d.edges.get(&l.part)) {
            (Some(p), _) => m.name_of(Kind::Object, &p.object),
            (_, Some(e)) => m.name_of(Kind::Connection, &e.connection),
            _ => String::new(),
        };
        let steps: Vec<i32> = l.found.edges.values().map(|h| h.step).collect();
        let (before, after, far, flows, part) = (steps.iter().any(|n| *n < 0), steps.iter().any(|n| *n > 0), l.far, l.flows.clone(), l.part.clone());
        let (mut other, mut done, mut play) = (None, false, None);
        let width = ctx.content_rect().width() - left - right;
        // not over what's at the bottom left
        let up = if width < 1050.0 { -60.0 } else { -12.0 };
        let area = egui::Area::new(egui::Id::unique("through")).anchor(Align2::CENTER_BOTTOM, vec2((left - right) / 2.0, up)).constrain(true);
        area.show(ctx, |ui| {
            island(ui).inner_margin(6).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.add_space(3.0);
                    let short: String = if name.chars().count() > 40 { name.chars().take(39).chain(['…']).collect() } else { name.clone() };
                    ui.label(RichText::new(visual(&short)).size(13.5).strong());
                    for (f, label) in [(Far::Next, t("arch.through_next", "What's next to it")), (Far::All, t("arch.through_all", "All the way"))] {
                        if ui.selectable_label(far == f, label).clicked() && far != f {
                            other = Some(f);
                        }
                    }
                    if before || after {
                        ui.separator();
                    }
                    for (is, step, label) in [(before, -1, t("arch.through_before", "Comes to it")), (after, 1, t("arch.through_after", "Goes on from it"))] {
                        if is {
                            dot(ui, color_of(step, ui.visuals().dark_mode));
                            ui.label(RichText::new(label).size(12.0));
                        }
                    }
                    if steps.is_empty() {
                        ui.label(RichText::new(t("arch.through_nothing", "Nothing goes through it on this diagram")).size(12.0).weak());
                    }
                    if !flows.is_empty() {
                        ui.separator();
                    }
                    // the others are in the list of flows
                    for (id, name) in flows.iter().take(2) {
                        let short: String = if name.chars().count() > 24 { name.chars().take(23).chain(['…']).collect() } else { name.clone() };
                        let label = fill("arch.play_name", "Play {name}", &[("name", name)]);
                        if icon_button(ui, icons::PLAY, &label, false, true, 24.0, "").clicked() || ui.small_button(visual(&short)).clicked() {
                            play = Some(id.clone());
                        }
                    }
                    if icon_button(ui, icons::CLOSE, t("arch.through_end", "Show all of it again"), false, true, 24.0, "").clicked() {
                        done = true;
                    }
                });
            });
        });
        match (done, play, other) {
            (true, ..) => drop(self.end_through()),
            (_, Some(f), _) => self.play_flow(&f, None),
            (.., Some(f)) => self.show_through(&part, f),
            _ => {}
        }
    }
}

fn dot(ui: &mut Ui, color: Color32) {
    let (r, _) = ui.allocate_exact_size(vec2(12.0, 20.0), Sense::hover());
    ui.painter().circle_filled(r.center(), 5.0, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light(turns: &[i32]) -> Light {
        Light { diagram: "d".into(), part: "p".into(), far: Far::All, found: Through::default(), turns: turns.to_vec(), state: None, since: 10.0, flows: vec![] }
    }

    #[test]
    fn the_light_goes_from_the_furthest_to_the_end_and_starts_anew() {
        let l = light(&[-2, -1, 1]);
        let round = 3.0 * HOP + AWAY;
        for k in [0.0, 1.0, 5.0] {
            let at = |t: f64| l.at(10.0 + k * round + t);
            assert_eq!(at(0.001).unwrap().0, -2);
            assert_eq!(at(HOP * 1.5).unwrap().0, -1);
            assert!((at(HOP * 2.25).unwrap().1 - 0.25).abs() < 1e-6);
            assert_eq!(at(HOP * 3.0 + 0.1), None, "it's away");
        }
        assert_eq!(light(&[]).at(11.0), None);
    }

    #[test]
    fn what_it_comes_to_lights_up() {
        let l = light(&[-1, 1, 2]);
        let bright = |level, t: f64| l.flare(level, 10.0 + t) > 0.5;
        assert!(bright(-1, 0.01) && !bright(0, 0.01) && !bright(1, 0.01));
        assert!(bright(0, HOP + 0.01) && !bright(1, HOP + 0.01));
        assert!(bright(1, 2.0 * HOP + 0.01) && bright(2, 3.0 * HOP + 0.01) && !bright(2, 2.0 * HOP + 0.01));
        // where it ends at what was clicked
        assert!(light(&[-1]).flare(0, 10.0 + HOP + 0.01) > 0.5);
        assert_eq!(light(&[]).flare(0, 10.1), 0.0);
    }
}
