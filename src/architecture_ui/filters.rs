//! What's focused or hidden on a diagram and in the model viewer. None of it is saved, or a change of the model.

use super::inspector::{STATUSES, status_word};
use super::knowledge::shade;
use super::table::cell;
use super::{App, Page};
use crate::architecture::overlay::{About, Facet, Overlay, Seen, facets, shown_on};
use crate::architecture::{Id, Kind, Model, Relation, Status, Subtype, plain_name, view};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::ui::{accent, icon_button, island};
use egui::{Color32, Context, FontId, Pos2, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};
use std::collections::{BTreeMap, HashMap, HashSet};

pub(super) const FILTER: &str = "M3.33 5 L16.67 5 M5.83 10 L14.17 10 M8.33 15 L11.67 15";
const EYE_OFF: &str = "M3.33 3.33 L16.67 16.67 M8.8 8.8 C8.5 9.1 8.33 9.53 8.33 10 C8.33 10.92 9.08 11.67 10 11.67 C10.47 11.67 10.9 11.5 11.2 11.2 M14 14 C12.8 14.67 11.5 15 10 15 C7 15 4.5 13.33 2.5 10 C3.5 8.33 4.67 7.08 6 6.25 M8.33 5.17 C8.87 5.05 9.42 5 10 5 C13 5 15.5 6.67 17.5 10 C17 10.83 16.45 11.55 15.85 12.15";
/// How much is left of what isn't focused.
const DIM: f64 = 0.22;
/// How many of a category are listed before the rest has to be asked for.
const FIRST: usize = 6;
pub(super) const WIDTH: f32 = 250.0;

#[derive(Default)]
pub struct Filters {
    pub overlay: Overlay,
    pub open: bool,
    /// What the pointer is at in the list. It's focused for as long as that.
    pub hovered: Option<Facet>,
    /// The categories that are listed whole.
    more: HashSet<About>,
    /// Where these are for: the project, and the diagram unless it's the viewer.
    place: Option<(u64, Option<Id>)>,
    /// What the key on the diagram was last made for.
    keyed: Overlay,
    /// Whether what a step is about is shown even if it's hidden.
    pub reveal: bool,
}

impl Filters {
    /// Puts back what was filtered on a diagram, before it's opened again.
    pub(super) fn restore(&mut self, overlay: Overlay, project: u64, diagram: &str) {
        (self.overlay, self.place) = (overlay, Some((project, Some(diagram.into()))));
    }
}

fn facet_name(m: &Model, f: &Facet) -> String {
    match f.about {
        About::Tag => m.name_of(Kind::Tag, &f.value),
        About::Technology => m.name_of(Kind::Technology, &f.value),
        About::Team => m.name_of(Kind::Team, &f.value),
        About::Type => Subtype::ALL.into_iter().find(|s| s.id() == f.value).map(super::subtype_word).unwrap_or_default().into(),
        About::Status => STATUSES.into_iter().find(|s| Facet::status(*s) == *f).map(status_word).unwrap_or_default().into(),
        About::Relation => Relation::read(&f.value).map(super::relation_word).unwrap_or_default().into(),
    }
}

pub(crate) fn status_color(s: Status) -> &'static str {
    match s {
        Status::Live => "#2f9e44",
        Status::Future => "#1971c2",
        Status::Deprecated => "#e8590c",
        Status::Removed => "#e03131",
    }
}

fn category(a: About) -> &'static str {
    match a {
        About::Tag => t("arch.tags", "Tags"),
        About::Technology => t("arch.technologies", "Technologies"),
        About::Status => t("arch.status", "Status"),
        About::Team => t("arch.teams", "Teams"),
        About::Type => t("arch.kinds", "Kinds"),
        About::Relation => t("arch.relations", "Kinds of connections"),
    }
}

impl App {
    /// What's focused and hidden now, with what the pointer is at.
    pub fn overlay(&self) -> Overlay {
        let f = &self.architecture.filters;
        match &f.hovered {
            Some(h) if !f.overlay.hide.contains(h) => Overlay { focus: [h.clone()].into(), ..f.overlay.clone() },
            _ => f.overlay.clone(),
        }
    }

    /// How the parts of the diagram in front are seen: placements and edges.
    pub fn seen_parts(&self) -> BTreeMap<Id, Seen> {
        let (Some(s), Some(d)) = (self.session(), self.diagram()) else { return BTreeMap::new() };
        let mut all = self.overlay().on(s.model(), &d);
        if self.architecture.filters.reveal {
            for p in self.parts_of_step() {
                all.remove(&p);
            }
        }
        all
    }

    /// Those that a filter hides out of what a step of a flow is about, by placement and edge.
    pub(super) fn hidden_parts_of_step(&self) -> Vec<Id> {
        let (Some(s), Some(d)) = (self.session(), self.diagram()) else { return vec![] };
        let all = self.overlay().on(s.model(), &d);
        self.parts_of_step().into_iter().filter(|p| all.get(p) == Some(&Seen::Hidden)).collect()
    }

    /// Lets go of what's not for the diagram in front, and has the canvas know what to dim and hide.
    pub(super) fn look_after_filters(&mut self) {
        let place = self.arch.as_ref().and_then(|v| match v.page {
            Page::Diagram => Some((v.project, v.diagram.clone())),
            Page::Viewer => Some((v.project, None)),
            // lists don't show any of it
            _ => None,
        });
        // those of one project are nothing to another, whatever is shown of it
        let project = self.arch.as_ref().map(|v| v.project);
        let f = &mut self.architecture.filters;
        if f.place.as_ref().map(|p| p.0) != project {
            (f.overlay, f.more, f.hovered) = Default::default();
            f.place = project.map(|p| (p, None));
        }
        if place.is_some() && place != f.place {
            f.overlay.keep_pinned();
            (f.place, f.hovered) = (place, None);
        }
        let Some(m) = self.session().map(|s| s.model().clone()) else {
            self.ed.veil.clear();
            return;
        };
        self.architecture.filters.overlay.mend(&m);
        let seen = self.seen_parts();
        let veil: HashMap<String, f64> = if seen.is_empty() {
            HashMap::new()
        } else {
            let look = |e: &crate::model::Element| match seen.get(&view::stands_with(e)?)? {
                Seen::Clear => None,
                Seen::Dimmed => Some((e.id.clone(), DIM)),
                Seen::Hidden => Some((e.id.clone(), 0.0)),
            };
            let ways = self.diagram().map(|d| self.overlay().hidden_ways(&m, &d)).unwrap_or_default();
            let through = ways.iter().flat_map(|e| ["-via", "-via-back"].map(|w| (format!("{e}{w}"), 0.0)));
            self.ed.elements().iter().filter_map(|e| look(e)).chain(through).collect()
        };
        // the key on a diagram tells of what's in focus
        let focus = self.architecture.filters.overlay.clone();
        if self.architecture.filters.keyed != focus {
            let colors = self.architecture.filters.keyed.by_owner != focus.by_owner;
            self.architecture.filters.keyed = focus;
            if self.diagram().is_some_and(|d| d.key.is_some() || colors) && !self.canvas.busy() {
                self.settle();
                if let Some(v) = &mut self.arch {
                    v.forget();
                }
                self.sync();
            }
        }
        if veil != self.ed.veil {
            self.ed.selected.retain(|i| veil.get(i) != Some(&0.0));
            self.ed.veil = veil;
        }
    }

    /// Opens and closes the list, next to the way at the top.
    pub(super) fn filters_button(&mut self, ui: &mut Ui) {
        let f = &self.architecture.filters;
        let (n, open) = (f.overlay.focus.len() + f.overlay.hide.len(), f.open);
        let label = t("arch.filters", "Filters");
        let shown = if n > 0 { format!("{label} ({n})") } else { label.into() };
        let v = ui.visuals();
        let text = ui.painter().layout_no_wrap(shown, FontId::proportional(13.0), v.text_color());
        let (r, resp) = ui.allocate_exact_size(vec2(text.size().x + 32.0, 28.0), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, open, label));
        let v = ui.visuals();
        if open || resp.hovered() || resp.has_focus() {
            ui.painter().rect_filled(r, 6.0, if open { v.widgets.active.bg_fill } else { v.widgets.inactive.bg_fill });
        }
        icons::paint(ui.painter(), Rect::from_center_size(r.left_center() + vec2(14.0, 0.0), vec2(16.0, 16.0)), FILTER, v.text_color(), 1.3);
        ui.painter().galley(pos2(r.left() + 26.0, r.center().y - text.size().y / 2.0), text, v.text_color());
        if resp.on_hover_text(t("arch.filters_about", "Focus or hide by tag, technology, status, team and kind")).clicked() {
            self.architecture.filters.open = !open;
            self.architecture.viewer.see_all();
        }
    }

    /// The list, or only what's chosen in it if that's closed. `items` are the objects and connections it's about.
    pub(super) fn show_filters(&mut self, ctx: &Context, at: Pos2, low: f32, items: Option<(Vec<Id>, Vec<Id>)>) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let (objects, connections) = match items {
            Some(i) => i,
            None => self.diagram().map(|d| shown_on(&d)).unwrap_or_default(),
        };
        let mut hovered = None;
        if self.architecture.filters.open {
            egui::Area::new(egui::Id::unique("filters")).fixed_pos(at).constrain(true).show(ctx, |ui| {
                island(ui).inner_margin(8).show(ui, |ui| {
                    ui.set_width(WIDTH - 16.0);
                    ui.spacing_mut().item_spacing = vec2(4.0, 2.0);
                    hovered = self.filter_list(ui, &m, &objects, &connections, (ctx.content_rect().bottom() - at.y - low).max(160.0));
                });
            });
        } else if !self.architecture.filters.overlay.is_empty() {
            egui::Area::new(egui::Id::unique("filters")).fixed_pos(at).constrain(true).show(ctx, |ui| {
                island(ui).inner_margin(5).show(ui, |ui| {
                    ui.set_max_width(560.0);
                    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                    self.legend(ui, &m);
                });
            });
        }
        if self.architecture.filters.hovered != hovered {
            self.architecture.filters.hovered = hovered;
            ctx.request_repaint();
        }
    }

    fn filter_list(&mut self, ui: &mut Ui, m: &Model, objects: &[Id], connections: &[Id], height: f32) -> Option<Facet> {
        let now = self.architecture.filters.overlay.clone();
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("arch.filters", "Filters")).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icon_button(ui, icons::CLOSE, t("arch.close_filters", "Close filters"), false, true, 26.0, "").clicked() {
                    self.architecture.filters.open = false;
                    self.architecture.viewer.see_all();
                }
                if ui.add_enabled(!now.is_empty(), egui::Button::new(t("arch.clear", "Clear"))).clicked() {
                    self.architecture.filters.overlay.clear();
                }
            });
        });
        let (o, c) = now.count(m, objects.iter(), connections.iter());
        let values = [("objects", &*o.to_string()), ("connections", &*c.to_string())];
        let text = match now.is_empty() {
            true => fill("arch.filters_none", "All is shown. Objects: {objects}, connections: {connections}", &values),
            false => fill("arch.filters_some", "What fits: objects {objects}, connections {connections}", &values),
        };
        ui.label(RichText::new(text).size(12.0).weak());
        self.owner_switch(ui);
        self.rules_switch(ui);
        let mut there = facets(m, objects.iter(), connections.iter());
        // what's chosen stays in the list where nothing has it
        for f in now.focus.iter().chain(&now.hide) {
            there.entry(f.clone()).or_default();
        }
        let mut hovered = None;
        if !self.view && ui.button(RichText::new(t("arch.new_tag_more", "New tag…")).size(12.5)).on_hover_text(t("arch.new_tag_about", "In a group there is, or in a new one. What's selected gets it")).clicked() {
            let (objects, connections) = if self.page().is_none() { self.selected_parts() } else { Default::default() };
            let on = if !objects.is_empty() { Some((Kind::Object, objects)) } else { (!connections.is_empty()).then_some((Kind::Connection, connections)) };
            self.ask_new_tag("", on);
        }
        let height = height - if self.view { 0.0 } else { 28.0 };
        egui::ScrollArea::vertical().max_height(height - 92.0).min_scrolled_height(height - 92.0).show(ui, |ui| {
            for a in About::ALL {
                let mut all: Vec<(&Facet, (usize, usize))> = there.iter().filter(|f| f.0.about == a).map(|(f, n)| (f, *n)).collect();
                if all.is_empty() {
                    continue;
                }
                match a {
                    About::Status => all.sort_by_key(|f| STATUSES.iter().position(|s| Facet::status(*s) == *f.0)),
                    // those of a group stay together
                    About::Tag => {
                        let order: Vec<Id> = crate::architecture::inventory::tags_in_order(m).into_iter().flat_map(|g| g.1).map(|t| t.id.clone()).collect();
                        all.sort_by_key(|f| order.iter().position(|t| *t == f.0.value));
                    }
                    _ => all.sort_by_cached_key(|f| (std::cmp::Reverse(f.1.0 + f.1.1), plain_name(&facet_name(m, f.0)))),
                }
                ui.add_space(5.0);
                ui.label(RichText::new(category(a)).size(12.0).strong());
                let whole = self.architecture.filters.more.contains(&a) || all.len() <= FIRST + 1;
                let is_on = |f: &Facet| now.focus.contains(f) || now.hide.contains(f);
                let rest = all.iter().skip(FIRST).filter(|f| !is_on(f.0)).count();
                for (i, (f, n)) in all.iter().enumerate() {
                    if (whole || i < FIRST || is_on(f)) && self.filter_row(ui, m, f, *n, &now) {
                        hovered = Some((*f).clone());
                    }
                }
                if !whole && rest > 0 && ui.small_button(fill("arch.n_more", "{n} more", &[("n", &rest.to_string())])).clicked() {
                    self.architecture.filters.more.insert(a);
                }
            }
        });
        hovered
    }

    /// The colour or the icon of a facet.
    fn facet_mark(&self, ui: &Ui, m: &Model, f: &Facet, at: Pos2) {
        let dark = self.prefs.dark;
        let dot = |c: &str| {
            let edge = Stroke::new(1.0, ui.visuals().text_color().gamma_multiply(0.35));
            ui.painter().circle(at, 5.5, shade(if c.is_empty() { "#adb5bd" } else { c }, dark), edge);
        };
        match f.about {
            About::Tag => dot(m.tags.get(&f.value).map_or("", |t| &t.color)),
            About::Team => dot(m.teams.get(&f.value).map_or("", |t| &t.color)),
            About::Status => dot(STATUSES.into_iter().find(|s| Facet::status(*s) == *f).map_or("", status_color)),
            About::Type => {
                if let Some(s) = Subtype::ALL.into_iter().find(|s| s.id() == f.value) {
                    icons::paint(ui.painter(), Rect::from_center_size(at, vec2(15.0, 15.0)), view::path_of(s), ui.visuals().text_color(), 1.2);
                }
            }
            About::Relation => {
                if let Some(r) = Relation::read(&f.value) {
                    icons::paint(ui.painter(), Rect::from_center_size(at, vec2(15.0, 15.0)), r.path(), ui.visuals().text_color(), 1.2);
                }
            }
            About::Technology => match m.technologies.get(&f.value).and_then(|t| self.technology_icon(ui.ctx(), t)) {
                Some(i) => i.paint(ui.painter(), Rect::from_center_size(at, vec2(15.0, 15.0)), true),
                None => dot(""),
            },
        }
    }

    /// Whether the pointer is at it.
    fn filter_row(&mut self, ui: &mut Ui, m: &Model, f: &Facet, n: (usize, usize), now: &Overlay) -> bool {
        let name = facet_name(m, f);
        let (focused, hidden, pinned) = (now.focus.contains(f), now.hide.contains(f), now.pinned.contains(f));
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 25.0), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, focused, fill("arch.focus_on", "Focus {name}", &[("name", &name)])));
        let v = ui.visuals().clone();
        // what's in the row counts as well
        let at = resp.contains_pointer();
        if focused || at {
            ui.painter().rect_filled(r, 5.0, if focused { v.widgets.active.bg_fill } else { v.widgets.inactive.bg_fill });
        }
        self.facet_mark(ui, m, f, pos2(r.left() + 12.0, r.center().y));
        let ink = if hidden { v.weak_text_color() } else { v.text_color() };
        let count = ui.painter().layout_no_wrap((n.0 + n.1).to_string(), FontId::proportional(12.0), v.weak_text_color());
        let room = Rect::from_min_max(pos2(r.left() + 24.0, r.top()), pos2(r.right() - 54.0 - count.size().x, r.bottom()));
        let width = cell(ui.painter(), room, &visual(&name), ink, 13.0);
        if hidden {
            ui.painter().hline(room.left()..=room.left() + width, r.center().y, Stroke::new(1.0, ink));
        }
        ui.painter().galley(pos2(r.right() - 50.0 - count.size().x, r.center().y - count.size().y / 2.0), count, v.weak_text_color());
        let button = |ui: &mut Ui, x: f32, icon: &str, label: String, on: bool| {
            let b = Rect::from_center_size(pos2(x, r.center().y), vec2(20.0, 20.0));
            let resp = ui.interact(b, resp.id.with(&label), Sense::click());
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, &label));
            let ink = if on { accent(v.dark_mode) } else { v.text_color().gamma_multiply(if resp.hovered() { 1.0 } else { 0.55 }) };
            icons::paint(ui.painter(), b.shrink(2.5), icon, ink, 1.3);
            resp.on_hover_text(label).clicked()
        };
        if button(ui, r.right() - 34.0, if hidden { EYE_OFF } else { icons::EYE }, fill("arch.hide_these", "Hide {name}", &[("name", &name)]), hidden) {
            self.architecture.filters.overlay.toggle_hide(f);
        }
        let label = fill("arch.pin_these", "Keep {name} on other diagrams", &[("name", &name)]);
        if button(ui, r.right() - 12.0, icons::PIN, label, pinned) {
            self.architecture.filters.overlay.toggle_pin(f);
        }
        if resp.clicked() {
            self.architecture.filters.overlay.toggle_focus(f);
        }
        at
    }

    /// What's focused and hidden, each to be taken away.
    fn legend(&mut self, ui: &mut Ui, m: &Model) {
        let now = self.architecture.filters.overlay.clone();
        ui.horizontal_wrapped(|ui| {
            for (word, list) in [(t("arch.focused", "Focused"), &now.focus), (t("arch.hidden", "Hidden"), &now.hide)] {
                if list.is_empty() {
                    continue;
                }
                ui.label(RichText::new(word).size(12.0).weak());
                for f in list {
                    let name = facet_name(m, f);
                    let color = ui.visuals().text_color();
                    let mut job = egui::text::LayoutJob::simple_singleline(visual(&name), FontId::proportional(12.5), color);
                    job.wrap = egui::text::TextWrapping::truncate_at_width(150.0);
                    let g = ui.painter().layout_job(job);
                    let pin = if now.pinned.contains(f) { 16.0 } else { 0.0 };
                    let (r, resp) = ui.allocate_exact_size(vec2(g.size().x + 42.0 + pin, 24.0), Sense::click());
                    let label = fill("arch.drop_filter", "Stop filtering by {name}", &[("name", &name)]);
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
                    let v = ui.visuals();
                    ui.painter().rect_filled(r, 6.0, if resp.hovered() { v.widgets.hovered.bg_fill } else { v.widgets.inactive.bg_fill });
                    self.facet_mark(ui, m, f, pos2(r.left() + 12.0, r.center().y));
                    ui.painter().galley(pos2(r.left() + 22.0, r.center().y - g.size().y / 2.0), g, color);
                    let small = |x: f32| Rect::from_center_size(pos2(x, r.center().y), vec2(11.0, 11.0));
                    if pin > 0.0 {
                        icons::paint(ui.painter(), small(r.right() - 27.0), icons::PIN, accent(ui.visuals().dark_mode), 1.2);
                    }
                    icons::paint(ui.painter(), small(r.right() - 10.0), icons::CLOSE, color.gamma_multiply(0.7), 1.2);
                    if resp.on_hover_text(label).clicked() {
                        self.architecture.filters.overlay.drop_facet(f);
                    }
                }
            }
            if ui.button(RichText::new(t("arch.clear", "Clear")).size(12.5)).clicked() {
                self.architecture.filters.overlay.clear();
            }
        });
    }

    /// Whether filters hide something on the diagram in front.
    pub(super) fn is_veiled(&self, element: &str) -> bool {
        self.ed.veil.get(element) == Some(&0.0)
    }
}

/// How strong something is shown in the viewer.
pub(super) fn strength(c: Color32, fits: bool) -> Color32 {
    if fits { c } else { c.gamma_multiply(DIM as f32) }
}
