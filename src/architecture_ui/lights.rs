//! Light on a part of a diagram, such as on what a finding is about, and what the colours mean when everything has that of its owner. It's
//! only a way to look at it: nothing of the model or of the diagram changes.

use super::motion::Path;
use crate::app::App;
use crate::architecture::ownership::{color_of, owners};
use crate::architecture::{Id, Kind, ObjectKind};
use crate::geom::Bounds;
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::ui::{icon_button, island};
use egui::{Color32, Context, Pos2, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Ui, vec2};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub struct Lights {
    /// What's in the light on one diagram, until that's left.
    on: Option<Lit>,
    /// The placements and lines that were lit in the last frame, for tests.
    pub lit: BTreeSet<Id>,
    /// How high what's told about it was in the last frame.
    bar: f32,
}

struct Lit {
    diagram: Id,
    title: String,
    color: &'static str,
    /// Placements and edges.
    parts: BTreeSet<Id>,
    /// How many objects it's about aren't on this diagram.
    elsewhere: usize,
}

impl App {
    /// Opens a diagram with some of what's on it in the light.
    pub(super) fn light_up(&mut self, diagram: &str, title: String, color: &'static str, objects: &[Id], connections: &[Id]) {
        self.show_diagram(diagram);
        self.stop_flow(true);
        self.end_reach();
        let Some(d) = self.diagram().filter(|d| d.id == diagram) else { return };
        let on: BTreeSet<&Id> = d.placements.values().map(|p| &p.object).collect();
        let places = d.placements.values().filter(|p| objects.contains(&p.object)).map(|p| p.id.clone());
        let parts: BTreeSet<Id> = places.chain(d.edges.values().filter(|e| connections.contains(&e.connection)).map(|e| e.id.clone())).collect();
        let elsewhere = objects.iter().filter(|o| !on.contains(o)).count();
        self.ed.selected.clear();
        self.tool = crate::app::Tool::Select;
        let all: crate::editor::Ids = parts.iter().filter(|p| self.ed.get(p).is_some()).cloned().collect();
        if let Some(b) = self.ed.bounds_of(&all).filter(|b| !self.canvas.shows(b)) {
            self.canvas.reveal(b);
        }
        self.architecture.lights.on = Some(Lit { diagram: diagram.into(), title, color, parts, elsewhere });
    }

    pub fn lights_off(&mut self) {
        self.architecture.lights.on = None;
    }

    /// The light itself, below the marks and over the drawing.
    pub(super) fn show_lights(&mut self, ui: &Ui) {
        self.architecture.lights.lit.clear();
        let here = self.arch.as_ref().and_then(|v| v.diagram.clone());
        if self.architecture.lights.on.as_ref().is_some_and(|l| Some(&l.diagram) != here.as_ref()) {
            self.architecture.lights.on = None;
        }
        if self.is_playing() || here.is_none() {
            return;
        }
        let dark = self.prefs.dark;
        let zoom = self.canvas.zoom as f32;
        let mut lit = BTreeSet::new();
        let on_screen = |b: Bounds| Rect::from_two_pos(self.canvas.to_screen([b.x1, b.y1]), self.canvas.to_screen([b.x2, b.y2]));
        if let Some(l) = &self.architecture.lights.on {
            let color = super::knowledge::shade(l.color, dark);
            for id in &l.parts {
                let Some(e) = self.ed.get(id).filter(|e| !self.ed.is_veiled(e)) else { continue };
                if e.has_points() {
                    // its name stays free, as it does on the line itself
                    let on_it = |x: &&std::sync::Arc<crate::model::Element>| !x.has_points() && (x.part_of() == Some(id) || x.container_id.as_ref() == Some(id));
                    let names: Vec<Bounds> = self.ed.elements().iter().filter(on_it).map(|x| crate::shape::scene_bounds(x).expand(5.0)).collect();
                    let path = Path::of(e);
                    let mut from = 0.0;
                    for (start, end) in path.within(&names).into_iter().chain([(path.length(), 0.0)]) {
                        let pts: Vec<Pos2> = path.part(from, start).into_iter().map(|p| self.canvas.to_screen(p)).collect();
                        from = end;
                        if pts.len() > 1 {
                            ui.painter().add(Shape::line(pts.clone(), Stroke::new(11.0 * zoom.clamp(0.5, 1.2), color.gamma_multiply(0.25))));
                            ui.painter().add(Shape::line(pts, Stroke::new((2.5 * zoom).max(1.5), color.gamma_multiply(0.8))));
                        }
                    }
                } else {
                    let r = on_screen(crate::shape::scene_bounds(e));
                    let round = 10.0 * zoom;
                    ui.painter().rect_stroke(r.expand(6.0), round + 6.0, Stroke::new(7.0, color.gamma_multiply(0.22)), StrokeKind::Middle);
                    ui.painter().rect_stroke(r.expand(3.0), round + 3.0, Stroke::new(2.5, color), StrokeKind::Middle);
                }
                lit.insert(id.clone());
            }
        }
        self.architecture.lights.lit = lit;
    }

    /// Whether there's anybody to colour by.
    pub(super) fn owner_switch(&mut self, ui: &mut Ui) {
        if self.session().is_none_or(|s| s.model().teams.is_empty()) || self.page().is_some() {
            return;
        }
        ui.checkbox(&mut self.architecture.filters.overlay.by_owner, t("arch.color_by_owner", "Colour by owner"));
    }

    /// What's in the light, which colour is whose, and the way out of it. Gives how high it is.
    pub(super) fn show_lights_bar(&mut self, ctx: &Context, at: Pos2) -> f32 {
        let mut high = 0.0;
        let mut wide: f32 = 0.0;
        let mut off = (false, false);
        let dark = self.prefs.dark;
        if let Some(l) = &self.architecture.lights.on {
            let (title, color, elsewhere) = (l.title.clone(), super::knowledge::shade(l.color, dark), l.elsewhere);
            let shown = egui::Area::new(egui::Id::unique("lights")).fixed_pos(at).constrain(true).show(ctx, |ui| {
                island(ui).inner_margin(6).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let (r, _) = ui.allocate_exact_size(vec2(12.0, 20.0), Sense::hover());
                        ui.painter().circle_filled(r.center(), 5.0, color);
                        let short: String = if title.chars().count() > 90 { title.chars().take(89).chain(['…']).collect() } else { title.clone() };
                        ui.label(RichText::new(visual(&short)).size(13.5).strong());
                        if elsewhere > 0 {
                            let one = t("arch.reached_one_elsewhere", "1 more isn't on this diagram");
                            let text = if elsewhere == 1 { one.into() } else { fill("arch.reached_elsewhere", "{n} more aren't on this diagram", &[("n", &elsewhere.to_string())]) };
                            ui.label(RichText::new(text).size(12.0).weak());
                        }
                        if ui.small_button(t("arch.back_to_findings", "Back to the findings")).clicked() {
                            off = (true, true);
                        }
                        if icon_button(ui, icons::CLOSE, t("arch.lights_off", "Stop showing it"), false, true, 24.0, "").clicked() {
                            off.0 = true;
                        }
                    });
                });
            });
            high += shown.response.rect.height() + 8.0;
            wide = shown.response.rect.width();
        }
        if self.architecture.filters.overlay.by_owner && !self.is_playing() {
            let r = self.owners_bar(ctx, at + vec2(0.0, high));
            high += r.height() + 8.0;
            wide = wide.max(r.width());
        }
        self.canvas.head += high;
        if self.architecture.lights.bar == 0.0 && high > 0.0 {
            self.clear_from(Rect::from_min_size(at, vec2(wide, high)));
        }
        self.architecture.lights.bar = high;
        if off.0 {
            self.lights_off();
        }
        if off.1 {
            self.turn_to(super::Page::Findings);
        }
        high
    }

    /// Moves the drawing once if some of it is below what has just come up there.
    fn clear_from(&mut self, bar: Rect) {
        let drawn: Vec<_> = self.ed.elements().iter().map(|e| crate::shape::scene_bounds(e)).collect();
        let place = |b: &Bounds| Rect::from_two_pos(self.canvas.to_screen([b.x1, b.y1]), self.canvas.to_screen([b.x2, b.y2]));
        let Some(top) = drawn.iter().map(place).filter(|r| r.intersects(bar)).map(|r| r.top()).min_by(f32::total_cmp) else { return };
        let all = drawn.iter().fold(Bounds::EMPTY, |a, b| a.union(*b));
        if self.canvas.shows(&all) {
            self.canvas.fit(all);
        } else {
            self.canvas.move_by([0.0, -((bar.bottom() - top) as f64) / self.canvas.zoom]);
        }
    }

    fn owners_bar(&mut self, ctx: &Context, at: Pos2) -> Rect {
        let dark = self.prefs.dark;
        let mut there: BTreeMap<(String, Id), Color32> = BTreeMap::new();
        let mut nobody = 0;
        if let (Some(s), Some(d)) = (self.session(), self.diagram()) {
            let m = s.model();
            for p in d.placements.values() {
                let Some(o) = m.objects.get(&p.object).filter(|o| !matches!(o.kind, ObjectKind::Group | ObjectKind::Node | ObjectKind::Actor)) else { continue };
                let l = owners(m, m.meant(o)).0;
                nobody += usize::from(l.is_empty() && !o.external);
                there.extend(l.into_iter().map(|x| ((m.name_of(Kind::Team, x), x.clone()), super::knowledge::shade(&color_of(&m.teams[x]), dark))));
            }
        }
        let mut done = false;
        let shown = egui::Area::new(egui::Id::unique("owners on it")).fixed_pos(at).constrain(true).show(ctx, |ui| {
            island(ui).inner_margin(6).show(ui, |ui| {
                ui.set_max_width(620.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 3.0);
                    ui.label(RichText::new(t("arch.by_owner", "By owner")).size(13.0).strong());
                    for ((name, _), c) in &there {
                        let (r, _) = ui.allocate_exact_size(vec2(12.0, 18.0), Sense::hover());
                        ui.painter().rect_filled(Rect::from_center_size(r.center(), vec2(11.0, 11.0)), 3.0, *c);
                        ui.label(RichText::new(visual(name)).size(12.5));
                    }
                    if nobody > 0 {
                        ui.label(RichText::new(fill("arch.without_owner_here", "Without an owner: {n}", &[("n", &nobody.to_string())])).size(12.5).weak());
                    }
                    if icon_button(ui, icons::CLOSE, t("arch.owners_off", "Stop colouring by owner"), false, true, 24.0, "").clicked() {
                        done = true;
                    }
                });
            });
        });
        if done {
            self.architecture.filters.overlay.by_owner = false;
        }
        shown.response.rect
    }
}
