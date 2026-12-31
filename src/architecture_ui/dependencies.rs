//! The page that has one object in the middle, with what needs it at the left and what it needs at the right.

use super::inspector::{Picked, connection_name, parent_name, search_pick, status_word};
use super::{App, Page, kind_icon};
use crate::architecture::{Dependency, Id, Kind, Model, ObjectKind, dependencies, most_connected, plain_name, reach, through, view};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::ui::{accent, search_box};
use egui::{Color32, FontId, Rect, RichText, Sense, Ui, UiBuilder, pos2, vec2};

pub struct Dependencies {
    focus: Option<Id>,
    /// Those that were looked at before.
    trail: Vec<Id>,
    search: String,
    direct: bool,
    lower: bool,
    /// What only goes through the object, such as a queue.
    through: bool,
    /// Only what goes through something.
    via: bool,
    pub(super) chosen: Option<Id>,
}

impl Default for Dependencies {
    fn default() -> Self {
        Dependencies { focus: None, trail: vec![], search: String::new(), direct: true, lower: true, through: true, via: false, chosen: None }
    }
}

const ROW: f32 = 46.0;

impl App {
    /// Shows what an object needs, and what needs it.
    pub fn show_dependencies(&mut self, object: &str) {
        // those of an instance are those of what it's an instance of
        let meant = self.session().and_then(|s| Some(s.model().meant(s.model().objects.get(object)?).id.clone()));
        let object = meant.as_deref().unwrap_or(object);
        self.turn_to(Page::Dependencies);
        let d = &mut self.architecture.dependencies;
        if let Some(f) = d.focus.replace(object.into()).filter(|f| f != object) {
            d.trail.push(f);
        }
        d.chosen = None;
    }

    pub(super) fn dependencies_page(&mut self, ui: &mut Ui) {
        let Some(s) = self.session() else { return };
        let (m, g) = (s.model().clone(), s.graph().clone());
        let domain = self.chosen_domain();
        let d = &mut self.architecture.dependencies;
        d.trail.retain(|o| m.objects.contains_key(o));
        if d.focus.as_ref().is_none_or(|f| !m.objects.contains_key(f)) {
            d.focus = most_connected(&m, &g, domain.as_deref());
        }
        let Some(focus) = d.focus.clone() else {
            ui.label(RichText::new(t("arch.nothing_in_model", "There's nothing in the model yet.")).weak());
            return;
        };
        let mut all = dependencies(&m, &g, &focus);
        let direct = all.iter().filter(|d| !d.lower).count();
        let lower = all.len() - direct;
        let passing = through(&m, &g, &focus);
        // each of these is there once for each end
        let n_passing = passing.iter().map(|d| &d.connection.id).collect::<std::collections::BTreeSet<_>>().len();
        all.extend(passing);
        let mut to: Option<Id> = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let back = !self.architecture.dependencies.trail.is_empty();
            if crate::ui::icon_button(ui, icons::ARROW_BACK, t("arch.last_object", "The one before"), false, back, 28.0, "").clicked() {
                let d = &mut self.architecture.dependencies;
                d.focus = d.trail.pop();
                d.chosen = None;
            }
            ui.scope(|ui| {
                ui.set_max_width(260.0);
                let list = m.objects.values().filter(|o| !matches!(o.kind, ObjectKind::Root | ObjectKind::Group));
                let list: Vec<(Id, String)> = list.map(|o| (o.id.clone(), parent_name(&m, o))).collect();
                if let Some(Picked::One(o)) = search_pick(ui, "focus", t("arch.object", "Object"), Some(&focus), "", list, false) {
                    to = Some(o);
                }
            });
            search_box(ui, &mut self.architecture.dependencies.search, t("arch.find", "Find..."), 180.0);
            let d = &mut self.architecture.dependencies;
            ui.checkbox(&mut d.direct, t("arch.direct_ones", "Direct"));
            ui.checkbox(&mut d.lower, t("arch.lower_ones", "Of what's inside"));
            if n_passing > 0 {
                ui.checkbox(&mut d.through, t("arch.passing", "Through it"));
            }
            ui.checkbox(&mut d.via, t("arch.only_via", "Only through something"));
        });
        ui.add_space(10.0);
        let st = &self.architecture.dependencies;
        let words = plain_name(&st.search);
        let fits = |d: &&Dependency| {
            let via = d.connection.via.as_ref().and_then(|v| m.objects.get(v)).map(|v| plain_name(&v.name));
            let text = format!("{} {} {}", plain_name(&d.connection.name), plain_name(&m.path_of(&d.far)), via.clone().unwrap_or_default());
            (if d.through { st.through } else if d.lower { st.lower } else { st.direct }) && (!st.via || via.is_some()) && text.contains(&words)
        };
        let shown: Vec<&Dependency> = all.iter().filter(fits).collect();
        let chosen = st.chosen.clone().filter(|c| shown.iter().any(|d| d.connection.id == *c));
        let mut whole = ui.available_rect_before_wrap();
        // what's known of the one that's chosen is at the side, as in the tables, and is changed there
        const PANE: f32 = 280.0;
        if let Some(c) = &chosen {
            let r = whole.with_min_x(whole.right() - PANE);
            whole.max.x -= PANE + 18.0;
            ui.painter().vline(r.left() - 9.0, r.y_range(), ui.visuals().widgets.noninteractive.bg_stroke);
            ui.scope_builder(UiBuilder::new().max_rect(r).id_salt("chosen"), |ui| {
                egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                    ui.set_width(PANE - 12.0);
                    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                    self.about_rows(ui, Kind::Connection, std::slice::from_ref(c));
                });
            });
            if self.page() != Some(Page::Dependencies) {
                return;
            }
        }
        let middle = 240.0;
        let side = ((whole.width() - middle) / 2.0 - 14.0).max(150.0);
        let height = whole.height();
        let left = Rect::from_min_size(whole.min, vec2(side, height));
        let right = Rect::from_min_size(pos2(whole.right() - side, whole.top()), vec2(side, height));
        let center = Rect::from_min_max(pos2(left.right() + 14.0, whole.top()), pos2(right.left() - 14.0, whole.top() + height));
        let mut chose = None;
        for (r, incoming) in [(left, true), (right, false)] {
            let part: Vec<&Dependency> = shown.iter().filter(|d| if incoming { d.incoming } else { d.outgoing }).copied().collect();
            let mut ui = ui.new_child(UiBuilder::new().max_rect(r).id_salt(incoming));
            let title = if incoming { t("arch.needed_by", "Comes in") } else { t("arch.needs", "Goes out") };
            ui.label(RichText::new(format!("{title} ({})", part.len())).strong());
            let list = egui::ScrollArea::vertical().auto_shrink(false).id_salt(incoming);
            list.show_rows(&mut ui, ROW, part.len(), |ui, range| {
                for d in &part[range] {
                    let on = chosen.as_ref() == Some(&d.connection.id);
                    match self.dependency_row(ui, &m, d, on) {
                        Some(true) => to = Some(d.far.clone()),
                        Some(false) => chose = Some(if on { None } else { Some(d.connection.id.clone()) }),
                        None => {}
                    }
                }
            });
        }
        // the one in the middle
        let o = m.objects[&focus].clone();
        let card = Rect::from_min_size(center.min + vec2(0.0, 26.0), vec2(center.width(), if n_passing > 0 { 224.0 } else { 206.0 }));
        let v = ui.visuals().clone();
        ui.painter().rect(card, 10.0, v.extreme_bg_color, egui::Stroke::new(1.5, accent(v.dark_mode)), egui::StrokeKind::Inside);
        let mut inner = ui.new_child(UiBuilder::new().max_rect(card.shrink(12.0)));
        inner.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
            icons::paint(ui.painter(), r, kind_icon(o.kind), v.text_color(), 1.3);
            ui.add(egui::Label::new(RichText::new(visual(&o.name)).size(16.0).strong()).truncate());
        });
        inner.label(RichText::new(view::type_name(&m, &o)).weak());
        let count = |n: usize| n.to_string();
        let line = fill("arch.counts", "Connections: {direct} direct, {lower} inside", &[("direct", &count(direct)), ("lower", &count(lower))]);
        inner.label(RichText::new(line).size(12.0));
        if n_passing > 0 {
            inner.label(RichText::new(fill("arch.n_through", "Go through it: {n}", &[("n", &count(n_passing))])).size(12.0));
        }
        let (needs, needed) = (reach(&m, &g, &focus, true).len(), reach(&m, &g, &focus, false).len());
        let further = fill("arch.reach", "In the end it needs {needs} objects, and {needed} need it", &[("needs", &count(needs)), ("needed", &count(needed))]);
        inner.label(RichText::new(further).size(12.0).weak());
        inner.add_space(4.0);
        if !g.shown_in(&focus).is_empty() && inner.button(t("arch.show_on_diagram", "Show on a diagram")).clicked() {
            self.show_where(Kind::Object, &focus, None);
            return;
        }
        if !g.shown_in(&focus).is_empty() && inner.button(t("arch.reach_on_diagram", "Show how far it reaches")).clicked() {
            if self.show_where(Kind::Object, &focus, None) {
                self.show_reach(&focus, super::motion::ReachSide::Both);
            }
            return;
        }
        if let Some(c) = chose {
            self.architecture.dependencies.chosen = c;
        }
        if let Some(o) = to {
            self.show_dependencies(&o);
        }
    }

    /// True for a click on the object, and false for one on the connection.
    fn dependency_row(&mut self, ui: &mut Ui, m: &Model, d: &Dependency, on: bool) -> Option<bool> {
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width() - 8.0, ROW - 4.0), Sense::click());
        let far = m.objects.get(&d.far)?;
        let c = &d.connection;
        let name = connection_name(m, &c.id);
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, &name));
        let v = ui.visuals().clone();
        let bg = if on { v.widgets.active.bg_fill } else if resp.hovered() { v.widgets.inactive.bg_fill } else { v.extreme_bg_color };
        ui.painter().rect(r, 6.0, bg, v.window_stroke, egui::StrokeKind::Inside);
        let go = Rect::from_min_size(r.min, vec2(34.0, r.height()));
        let go = ui.interact(go, resp.id.with("go"), Sense::click()).on_hover_text(fill("arch.go_on_with", "Go on with {name}", &[("name", &far.name)]));
        go.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, fill("arch.go_on_with", "Go on with {name}", &[("name", &far.name)])));
        let ink = if go.hovered() { accent(v.dark_mode) } else { v.text_color() };
        icons::paint(ui.painter(), Rect::from_center_size(pos2(r.left() + 17.0, r.center().y), vec2(17.0, 17.0)), kind_icon(far.kind), ink, 1.2);
        let line = |s: String, size: f32, color: Color32| {
            let mut job = egui::text::LayoutJob::simple_singleline(s, FontId::proportional(size), color);
            job.wrap = egui::text::TextWrapping::truncate_at_width(r.width() - 66.0);
            ui.painter().layout_job(job)
        };
        let weak = v.weak_text_color();
        ui.painter().galley(pos2(r.left() + 36.0, r.top() + 4.0), line(visual(&m.path_of(&far.id)), 13.0, v.text_color()), weak);
        let mut about = if c.name.is_empty() { t("arch.unnamed", "Without a name").to_string() } else { visual(&c.name) };
        if let Some(r) = c.relation {
            about += &format!(" · {}", super::relation_word(r));
        }
        if let Some(o) = c.via.as_ref().and_then(|o| m.objects.get(o)) {
            about += &format!(", via {}", visual(&o.name));
        }
        if d.through && !d.lower {
            about += &format!(" · {}", t("arch.through_it", "through it"));
        }
        if d.lower {
            about += &format!(" · {}", m.objects.get(&d.near).map(|o| visual(&o.name)).unwrap_or_default());
        }
        ui.painter().galley(pos2(r.left() + 36.0, r.top() + 22.0), line(about, 11.5, weak), weak);
        let both = d.incoming && d.outgoing;
        let arrow = if both { "M3 10 L17 10 M7 5.5 L3 10 L7 14.5 M13 5.5 L17 10 L13 14.5" } else { icons::ARROW };
        icons::paint(ui.painter(), Rect::from_center_size(pos2(r.right() - 16.0, r.center().y), vec2(15.0, 15.0)), arrow, weak, 1.2);
        if go.clicked() || resp.double_clicked() { Some(true) } else { resp.clicked().then_some(false) }
    }

    /// What's known of a connection, with its ends. Tells whether it was left for a diagram.
    pub(super) fn connection_facts(&mut self, ui: &mut Ui, m: &Model, id: &str, to: &mut Option<Id>) -> bool {
        let Some(c) = m.connections.get(id) else { return false };
        let v = ui.visuals().clone();
        ui.painter().rect(ui.max_rect(), 8.0, v.extreme_bg_color, v.window_stroke, egui::StrokeKind::Inside);
        let mut left = false;
        egui::Frame::new().inner_margin(12).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("facts").show(ui, |ui| {
                ui.set_width(ui.available_width());
                let name = if c.name.is_empty() { t("arch.unnamed", "Without a name").to_string() } else { visual(&c.name) };
                ui.label(RichText::new(name).size(15.0).strong());
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for (what, o) in [(t("arch.from", "From"), Some(&c.from)), (t("arch.to", "To"), Some(&c.to)), (t("arch.via_what", "Via"), c.via.as_ref())] {
                        let Some(o) = o.and_then(|o| m.objects.get(o)) else { continue };
                        ui.label(RichText::new(what).weak());
                        if ui.link(visual(&m.path_of(&o.id))).clicked() {
                            *to = Some(o.id.clone());
                        }
                    }
                    if let Some(r) = c.relation {
                        ui.label(RichText::new(super::relation_word(r)).weak());
                    }
                    ui.label(RichText::new(status_word(c.status)).weak());
                });
                if !c.description.trim().is_empty() {
                    ui.label(visual(&c.description));
                }
                let on: Vec<Id> = self.session().map(|s| s.graph().drawn_in(id).to_vec()).unwrap_or_default();
                ui.horizontal_wrapped(|ui| {
                    if on.is_empty() {
                        ui.label(RichText::new(t("arch.not_drawn", "It isn't drawn on any diagram")).weak());
                    }
                    for d in &on {
                        let name = m.name_of(Kind::Diagram, d);
                        if ui.button(fill("arch.show_on", "Show on {name}", &[("name", &name)])).clicked() {
                            left = self.show_where(Kind::Connection, id, Some(d));
                        }
                    }
                });
            });
        });
        left
    }
}
