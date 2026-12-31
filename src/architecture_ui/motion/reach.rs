//! What an object needs and what needs it, on the diagram itself: each thing in the colour of how many steps it's away, with
//! marks that go the way the dependency does. The page Dependencies lists the same.

use super::lines::{Drift, Look, Way, paint_drift, paint_glow, paint_line};
use super::{App, Amount, Part, paint_halo};
use crate::architecture::{Direction, Graph, Id, Kind, Model, reach};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::ui::{icon_button, island};
use egui::{Align2, Color32, Context, FontId, Painter, Pos2, Rect, RichText, Stroke, Ui, vec2};
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// What it needs, along the connections.
    Needs,
    /// What needs it, against them.
    Needed,
    Both,
}

/// Whose dependencies are shown.
pub struct Reach {
    pub object: Id,
    pub side: Side,
    diagram: Id,
    /// How many steps each placement and edge is away, for a state of the project.
    levels: HashMap<Id, usize>,
    state: Option<u64>,
    /// How many objects are reached that aren't on this diagram.
    elsewhere: usize,
}

/// The colour of a number of steps: the closer, the stronger.
pub fn color_of(steps: usize, dark: bool) -> Color32 {
    let (r, g, b) = match (steps, dark) {
        (0 | 1, false) => (0xc2, 0x25, 0x5c),
        (2, false) => (0xe8, 0x59, 0x0c),
        (_, false) => (0xe6, 0x99, 0x00),
        (0 | 1, true) => (0xf7, 0x83, 0xac),
        (2, true) => (0xff, 0xa9, 0x4d),
        (_, true) => (0xff, 0xe0, 0x66),
    };
    Color32::from_rgb(r, g, b)
}

/// How far away the parts of a diagram are. An object is as far as the closest of what's in it. What runs somewhere goes by what
/// it is, so the dependencies of an instance are those of its app.
fn levels(m: &Model, g: &Graph, d: &crate::architecture::Diagram, object: &str, side: Side) -> (HashMap<Id, usize>, usize) {
    let mut out: HashMap<Id, usize> = HashMap::new();
    let mut all: BTreeMap<Id, usize> = BTreeMap::new();
    let of = |o: &str| m.objects.get(o).map(|o| &m.meant(o).id);
    let Some(meant) = of(object) else { return (out, 0) };
    for forward in [true, false] {
        if matches!((side, forward), (Side::Needs, false) | (Side::Needed, true)) {
            continue;
        }
        let mut found = reach(m, g, object, forward);
        if meant != object {
            for (o, n) in reach(m, g, meant, forward) {
                found.entry(o).and_modify(|x| *x = n.min(*x)).or_insert(n);
            }
        }
        for o in g.with_inside(object).into_iter().chain(g.with_inside(meant)) {
            found.insert(o, 0);
        }
        let steps = |o: &Id| found.get(o).or_else(|| found.get(of(o)?)).copied();
        for p in d.placements.values() {
            let near = g.with_inside(&p.object).iter().filter_map(steps).min();
            // what it's in isn't one it needs
            if let Some(n) = near.filter(|n| *n > 0 || p.object == object || m.is_within(&p.object, object) || of(&p.object) == Some(meant)) {
                out.entry(p.id.clone()).and_modify(|o| *o = n.min(*o)).or_insert(n);
            }
        }
        for v in d.edges.values() {
            let Some(c) = m.connections.get(&v.connection) else { continue };
            let two = c.direction != Direction::Outgoing;
            let ends = if forward { [Some(&c.from), two.then_some(&c.to)] } else { [Some(&c.to), two.then_some(&c.from)] };
            // from what it's reached
            let near = ends.into_iter().flatten().filter_map(|o| found.get(o)).min();
            if let Some(n) = near {
                out.entry(v.id.clone()).and_modify(|o| *o = (n + 1).min(*o)).or_insert(n + 1);
            }
        }
        for (o, n) in found {
            all.entry(o).and_modify(|x| *x = n.min(*x)).or_insert(n);
        }
    }
    let here: std::collections::HashSet<Id> = d.placements.values().flat_map(|p| g.with_inside(&p.object)).flat_map(|o| [of(&o).cloned(), Some(o)]).flatten().collect();
    let elsewhere = all.iter().filter(|(o, n)| **n > 0 && !here.contains(*o)).count();
    (out, elsewhere)
}

impl App {
    /// Shows on the diagram in front what an object needs, what needs it, or both.
    pub fn show_reach(&mut self, object: &str, side: Side) {
        self.settle();
        let Some(d) = self.diagram().filter(|d| d.placements.values().any(|p| p.object == object)) else { return };
        self.stop_flow(true);
        self.tool = crate::app::Tool::Select;
        self.architecture.motion.reach = Some(Reach { object: object.into(), side, diagram: d.id.clone(), levels: HashMap::new(), state: None, elsewhere: 0 });
    }

    pub fn end_reach(&mut self) -> bool {
        self.architecture.motion.reach.take().is_some()
    }

    /// Whose dependencies are shown on the diagram, and of what side.
    pub fn reach_shown(&self) -> Option<(Id, Side)> {
        self.architecture.motion.reach.as_ref().map(|r| (r.object.clone(), r.side))
    }

    /// How many steps each part of the diagram is away from that object.
    pub fn reach_levels(&self) -> HashMap<Id, usize> {
        self.architecture.motion.reach.as_ref().map(|r| r.levels.clone()).unwrap_or_default()
    }

    /// It's for one diagram, and goes along with what's selected.
    pub(super) fn look_after_reach(&mut self) {
        let Some(r) = &self.architecture.motion.reach else { return };
        let d = self.diagram().filter(|d| d.id == r.diagram && self.page().is_none() && !self.is_playing());
        let there = d.is_some_and(|d| d.placements.values().any(|p| p.object == r.object));
        if !there {
            self.architecture.motion.reach = None;
            return;
        }
        if let Some(Part::Node { object, .. }) = self.selected_part()
            && let Some(r) = &mut self.architecture.motion.reach
            && r.object != object
            && !self.canvas.busy()
        {
            (r.object, r.state) = (object, None);
        }
    }

    /// The parts that are reached, once that's worked out for how the project is now. `true` if it's another answer.
    pub(super) fn reached_parts(&mut self) -> (Option<HashMap<Id, usize>>, bool) {
        let Some(r) = &self.architecture.motion.reach else { return (None, false) };
        let (Some(s), Some(d)) = (self.session(), self.diagram()) else { return (None, false) };
        if r.state == Some(s.state()) {
            return (Some(r.levels.clone()), false);
        }
        let (l, elsewhere) = levels(s.model(), s.graph(), &d, &r.object, r.side);
        let state = s.state();
        let r = self.architecture.motion.reach.as_mut().expect("just there");
        (r.levels, r.state, r.elsewhere) = (l.clone(), Some(state), elsewhere);
        (Some(l), true)
    }

    pub(super) fn paint_reach(&mut self, _: &Ui, p: &Painter) {
        let Some(r) = &self.architecture.motion.reach else { return };
        let (now, dark, c) = (self.canvas.time, self.prefs.dark, &self.canvas);
        let m = &self.architecture.motion;
        let seen = c.view_bounds();
        let zoom = c.zoom as f32;
        let moves = self.motion() == Amount::Full;
        let come = |id: &str| m.values.get(&format!("reach/{id}"), 1.0, now);
        let mut drifted = 0;
        for l in m.lines.iter().filter(|l| l.bounds.intersects(&seen) && !m.stage.is_loose(&l.id)) {
            let Some(n) = r.levels.get(&l.id) else { continue };
            let (color, a) = (color_of(*n, dark), come(&l.id) * self.ed.veil.get(&l.id).copied().unwrap_or(1.0));
            if a <= 0.02 {
                continue;
            }
            paint_glow(p, c, &l.path, &l.gaps, color, 0.8 * a);
            let look = Look { color: color.gamma_multiply(a as f32), width: (l.e.stroke_width as f32 * zoom * 1.2).clamp(1.2, 5.0) };
            paint_line(p, c, &l.path, &l.e, look, 1.0, &l.gaps, 0.0);
            if moves && l.way != Way::Neither {
                // light on the coloured line, so that it's seen on it
                let light = if dark { Color32::from_rgb(0x20, 0x20, 0x24) } else { Color32::WHITE };
                paint_drift(p, c, &Drift { line: l, color: light, alpha: a, strength: 0.55, now });
                drifted += 1;
            }
        }
        for (id, n) in &r.levels {
            let Some(e) = self.ed.get(id).filter(|e| !e.has_points() && !self.ed.is_veiled(e)) else { continue };
            let b = crate::shape::scene_bounds(e);
            let at = Rect::from_min_max(c.to_screen([b.x1, b.y1]), c.to_screen([b.x2, b.y2]));
            if !at.expand(40.0).intersects(c.rect) {
                continue;
            }
            let (color, a) = (color_of(*n, dark), come(id) as f32);
            if *n == 0 {
                paint_halo(p, c, e, crate::ui::accent(dark), a);
                continue;
            }
            p.rect_stroke(at.expand(2.0), super::round_of(e) as f32 * zoom + 2.0, Stroke::new(2.4, color.gamma_multiply(a)), egui::StrokeKind::Outside);
            number(p, at.right_top() + vec2(-4.0, 4.0), *n, color.gamma_multiply(a), dark);
        }
        self.architecture.motion.drifted += drifted;
    }

    /// What's shown, which colour is what, and the way out of it.
    pub(crate) fn show_reach_bar(&mut self, ctx: &Context, at: Pos2) -> f32 {
        let Some(r) = &self.architecture.motion.reach else { return 0.0 };
        let (object, side, elsewhere) = (r.object.clone(), r.side, r.elsewhere);
        let most = r.levels.values().max().copied().unwrap_or(0);
        let name = self.session().map(|s| s.model().name_of(Kind::Object, &object)).unwrap_or_default();
        let mut other = None;
        let mut done = false;
        let area = egui::Area::new(egui::Id::unique("reach")).fixed_pos(at).constrain(true);
        let shown = area.show(ctx, |ui| {
            island(ui).inner_margin(6).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    ui.add_space(3.0);
                    let short: String = if name.chars().count() > 30 { name.chars().take(29).chain(['…']).collect() } else { name.clone() };
                    ui.label(RichText::new(visual(&short)).size(13.5).strong());
                    for (s, label) in [(Side::Needs, t("arch.reach_needs", "What it needs")), (Side::Needed, t("arch.reach_needed", "What needs it")), (Side::Both, t("arch.reach_both", "Both"))] {
                        if ui.selectable_label(side == s, label).clicked() && side != s {
                            other = Some(s);
                        }
                    }
                    ui.separator();
                    for n in 1..=most.min(3) {
                        let (r, _) = ui.allocate_exact_size(vec2(18.0, 20.0), egui::Sense::hover());
                        number(ui.painter(), r.center(), n, color_of(n, ui.visuals().dark_mode), ui.visuals().dark_mode);
                        let text = match n {
                            1 => t("arch.one_away", "1 step").to_string(),
                            3 => t("arch.more_away", "3 or more").into(),
                            n => fill("arch.n_away", "{n} steps", &[("n", &n.to_string())]),
                        };
                        ui.label(RichText::new(text).size(12.0));
                    }
                    if most == 0 {
                        ui.label(RichText::new(t("arch.reaches_nothing", "Nothing on this diagram")).size(12.0).weak());
                    }
                    if elsewhere > 0 {
                        let one = t("arch.reached_one_elsewhere", "1 more isn't on this diagram");
                        let text = if elsewhere == 1 { one.into() } else { fill("arch.reached_elsewhere", "{n} more aren't on this diagram", &[("n", &elsewhere.to_string())]) };
                        ui.label(RichText::new(text).size(12.0).weak());
                    }
                    if ui.small_button(t("arch.as_list", "As a list")).clicked() {
                        done = true;
                        other = Some(side);
                    }
                    if icon_button(ui, icons::CLOSE, t("arch.end_reach", "Stop showing dependencies"), false, true, 24.0, "").clicked() {
                        done = true;
                    }
                });
            });
        });
        match (done, other) {
            (true, list) => {
                self.end_reach();
                if list.is_some() {
                    self.show_dependencies(&object);
                }
            }
            (false, Some(s)) => self.show_reach(&object, s),
            _ => {}
        }
        shown.response.rect.height() + 8.0
    }
}

fn number(p: &Painter, at: Pos2, n: usize, color: Color32, dark: bool) {
    p.circle_filled(at, 8.5, color);
    let ink = if dark { Color32::from_rgb(0x1b, 0x1b, 0x1f) } else { Color32::WHITE };
    p.text(at, Align2::CENTER_CENTER, n, FontId::proportional(11.5), ink.gamma_multiply(color.a() as f32 / 255.0));
}
