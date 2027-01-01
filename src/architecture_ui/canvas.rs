//! What's over a diagram: the way to it, the marks that lead into its objects, and the objects to add.

use super::{Carried, kinds_for};
use crate::app::App;
use crate::architecture::view::{self, Part};
use crate::architecture::{Id, Model, Object, ObjectKind, Words};
use crate::geom::Pt;
use crate::icons;
use crate::keys::Action;
use crate::lang::{fill, t, visual};
use crate::ui::{TOP, accent, icon_button, island, with_keys};
use egui::{Align2, Color32, Context, FontId, Pos2, Rect, RichText, Sense, Ui, pos2, vec2};

const ACTOR: &str = "O10 6 3.4 3.4 M3.5 17.5 C3.5 9.8 16.5 9.8 16.5 17.5 Z";
const SYSTEM: &str = "M3 3 L17 3 L17 17 L3 17 Z M7 7 L13 7 L13 13 L7 13 Z";
const APP: &str = "M2.5 4 L17.5 4 L17.5 16 L2.5 16 Z M2.5 8 L17.5 8";
const STORE: &str = "O10 5 6 2.4 M4 5 L4 15 C4 18.2 16 18.2 16 15 L16 5";
const COMPONENT: &str = "M6 3 L17 3 L17 17 L6 17 Z M3 6 L8.5 6 L8.5 8.7 L3 8.7 Z M3 11.3 L8.5 11.3 L8.5 14 L3 14 Z";
const GROUP: &str = "M3 6 L3 3 L6 3 M9 3 L11 3 M14 3 L17 3 L17 6 M17 9 L17 11 M17 14 L17 17 L14 17 M11 17 L9 17 M6 17 L3 17 L3 14 M3 11 L3 9";
/// Down into something.
const INTO: &str = "M4 4 L16 4 M10 7 L10 16 M6 12 L10 16 L14 12";

pub fn kind_icon(k: ObjectKind) -> &'static str {
    match k {
        ObjectKind::Actor => ACTOR,
        ObjectKind::System => SYSTEM,
        ObjectKind::App => APP,
        ObjectKind::Store => STORE,
        ObjectKind::Component => COMPONENT,
        ObjectKind::Group => GROUP,
        ObjectKind::Root => icons::FOLDER,
        k => view::kind_path(k),
    }
}

/// The icon of what kind of an app or a store something is, or else that of its kind.
pub fn shown_icon(m: &Model, o: &Object) -> &'static str {
    let of = m.meant(o);
    of.subtype.map_or(kind_icon(o.kind), view::path_of)
}

/// What a kind is called, in the words of the landscape in front.
pub fn kind_word(k: ObjectKind) -> &'static str {
    let c4 = super::c4::words() == Words::C4;
    match k {
        ObjectKind::Actor if c4 => t("arch.c4_person", "Person"),
        ObjectKind::System if c4 => t("arch.c4_system", "Software system"),
        ObjectKind::App if c4 => t("arch.c4_container", "Container"),
        ObjectKind::Store if c4 => t("arch.c4_data_container", "Data container"),
        ObjectKind::Node if c4 => t("arch.c4_node", "Deployment node"),
        ObjectKind::Infrastructure if c4 => t("arch.c4_infrastructure", "Infrastructure node"),
        ObjectKind::Code => t("arch.code", "Code"),
        ObjectKind::Node => t("arch.node", "Node"),
        ObjectKind::Infrastructure => t("arch.infrastructure", "Infrastructure"),
        ObjectKind::Instance => t("arch.instance", "Instance"),
        ObjectKind::Actor => t("arch.actor", "Actor"),
        ObjectKind::System => t("arch.system", "System"),
        ObjectKind::App => t("arch.app", "App"),
        ObjectKind::Store => t("arch.store", "Store"),
        ObjectKind::Component => t("arch.component", "Component"),
        ObjectKind::Group => t("arch.group", "Group"),
        ObjectKind::Root => t("arch.domain", "Domain"),
    }
}

/// A button with an icon and a word, of which one of several is on.
pub(super) fn word_button_on(ui: &mut Ui, icon: &str, label: &str, on: bool) -> egui::Response {
    let resp = word_button_as(ui, icon, label, Sense::click(), on);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, label));
    resp
}

/// A button with an icon and a word.
fn word_button(ui: &mut Ui, icon: &str, label: &str, sense: Sense) -> egui::Response {
    let resp = word_button_as(ui, icon, label, sense, false);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    resp
}

fn word_button_as(ui: &mut Ui, icon: &str, label: &str, sense: Sense, on: bool) -> egui::Response {
    let font = FontId::proportional(13.0);
    let text = ui.painter().layout_no_wrap(label.into(), font, ui.visuals().text_color());
    let (r, resp) = ui.allocate_exact_size(vec2(text.size().x + 34.0, 30.0), sense);
    let v = ui.visuals();
    if on || resp.hovered() || resp.has_focus() {
        ui.painter().rect_filled(r, 6.0, if on { v.widgets.active.bg_fill } else { v.widgets.inactive.bg_fill });
    }
    icons::paint(ui.painter(), Rect::from_center_size(r.left_center() + vec2(15.0, 0.0), vec2(17.0, 17.0)), icon, v.text_color(), 1.3);
    ui.painter().galley(pos2(r.left() + 27.0, r.center().y - text.size().y / 2.0), text, v.text_color());
    resp
}

impl App {
    /// All that a diagram has over it.
    pub(crate) fn show_architecture(&mut self, ctx: &Context, left: f32, right: f32) {
        self.look_after_flows();
        if self.arch.is_none() {
            self.architecture.chooser = None;
            self.architecture.writing = None;
            self.show_board(ctx, left, right);
            return;
        }
        self.look_after_showing();
        self.sync_showing();
        if self.canvas.time >= self.architecture.next_look {
            self.architecture.next_look = self.canvas.time + 30.0;
            self.keep_scheduled();
        }
        self.look_after_inspector();
        self.look_after_counting(ctx);
        self.look_after_filters();
        self.show_writing(ctx);
        if let Some(p) = self.page() {
            self.show_page(ctx, p, left, right);
            return;
        }
        self.show_flows(ctx, left, right);
        if self.prefs.zen {
            return;
        }
        let area = |id: &str, align: Align2, x: f32, y: f32| egui::Area::new(egui::Id::unique(id)).anchor(align, vec2(x, y)).constrain(true);
        let top = TOP + self.canvas.bar + 12.0;
        area("the way here", Align2::LEFT_TOP, left + 12.0, top).show(ctx, |ui| island(ui).show(ui, |ui| self.breadcrumbs(ui)));
        if self.diagram().is_none() {
            return self.show_no_diagram(ctx, left, right);
        }
        let mut below = top + 46.0;
        self.canvas.head = 88.0;
        if self.has_strip() {
            let room = ctx.content_rect().width() - left - right - 40.0;
            let strip = area("what is shown", Align2::LEFT_TOP, left + 12.0, below).show(ctx, |ui| {
                island(ui).show(ui, |ui| {
                    ui.set_max_width(room);
                    self.state_strip(ui);
                })
            });
            below = strip.response.rect.bottom() + 8.0;
        }
        below += self.show_reach_bar(ctx, pos2(left + 12.0, below));
        below += self.show_lights_bar(ctx, pos2(left + 12.0, below));
        self.show_filters(ctx, pos2(left + 12.0, below), 76.0, None);
        self.show_rings(ctx, pos2(left + 12.0, below));
        if !self.view {
            let width = ctx.content_rect().width() - left - right;
            // not over what's at the bottom left
            let up = if width < 1050.0 { -60.0 } else { -12.0 };
            area("objects to add", Align2::CENTER_BOTTOM, (left - right) / 2.0, up).show(ctx, |ui| island(ui).show(ui, |ui| self.palette(ui)));
        }
        self.show_through_bar(ctx, left, right);
        self.offer_to_fill(ctx, left, right);
        self.carry(ctx);
        self.show_versions(ctx);
        self.show_work_marks(ctx);
        self.show_comments(ctx);
        self.show_chooser(ctx);
    }

    fn show_no_diagram(&mut self, ctx: &Context, left: f32, right: f32) {
        let middle = egui::Area::new(egui::Id::unique("no diagram")).anchor(Align2::CENTER_CENTER, vec2((left - right) / 2.0, 0.0));
        middle.show(ctx, |ui| {
            island(ui).inner_margin(20).show(ui, |ui| {
                ui.set_width(300.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new(t("arch.no_diagram", "No diagram is open")).size(18.0));
                    ui.label(RichText::new(t("arch.no_diagram_about", "Choose one in the panel at the side, or make a new one.")).weak());
                    ui.add_space(6.0);
                    let domain = self.session().and_then(|s| {
                        let m = s.model();
                        let d = m.landscape.default_domain.as_ref().and_then(|d| m.domains.get(d)).or(m.domains.values().next())?;
                        m.objects.get(&d.root).cloned()
                    });
                    if let Some(o) = domain
                        && !self.view
                        && crate::ui::first_button(ui, t("arch.new_context", "New context diagram"), vec2(200.0, 32.0)).clicked()
                    {
                        self.ask_new_diagram(&o, crate::architecture::Level::Context);
                    }
                });
            });
        });
    }

    /// The names of what the diagram is in, each leading there.
    fn breadcrumbs(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let back = self.can_go_back();
            if icon_button(ui, icons::ARROW_BACK, t("arch.back", "Back"), false, back, 28.0, "").clicked() {
                self.go_back();
            }
            let (Some(s), Some(d)) = (self.session(), self.diagram()) else {
                ui.label(visual(&self.session().map(|s| s.model().landscape.name.clone()).unwrap_or_default()));
                return;
            };
            let m = s.model();
            let mut way: Vec<(Id, String)> = m.above(&d.scope).iter().rev().map(|o| (o.id.clone(), o.name.clone())).collect();
            way.extend(m.objects.get(&d.scope).map(|o| (o.id.clone(), o.name.clone())));
            if d.scope == m.landscape.id {
                way.push((d.scope.clone(), m.landscape.name.clone()));
            }
            for w in &mut way {
                if let Some(domain) = m.domains.values().find(|d| d.root == w.0) {
                    w.1 = domain.name.clone();
                }
            }
            let trail: Vec<Id> = self.arch.as_ref().map(|v| v.trail.clone()).unwrap_or_default();
            // the diagram of each that the way here led through, or else its first
            let targets: Vec<Option<Id>> = way
                .iter()
                .map(|(o, _)| {
                    let of = s.graph().diagrams(o);
                    trail.iter().rev().find(|t| of.contains(t)).or(of.first()).cloned()
                })
                .collect();
            let others: Vec<(Id, String)> = s.graph().diagrams(&d.scope).iter().map(|i| (i.clone(), m.diagrams[i].name.clone())).collect();
            let mut go = None;
            for ((_, name), target) in way.iter().zip(targets) {
                let there = target.as_ref() == Some(&d.id);
                let b = egui::Button::new(RichText::new(visual(name)).size(13.0)).frame(false);
                if ui.add_enabled(target.is_some() && !there, b).clicked() {
                    go = target;
                }
                let (r, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                icons::paint(ui.painter(), r, icons::CHEVRON, ui.visuals().weak_text_color(), 1.3);
            }
            ui.menu_button(RichText::new(visual(&d.name)).size(13.0).strong(), |ui| {
                ui.set_width(230.0);
                for (id, name) in &others {
                    if ui.selectable_label(*id == d.id, visual(name)).clicked() {
                        go = Some(id.clone());
                        ui.close();
                    }
                }
                if let Some(id) = self.last_diagrams(ui, &d.id) {
                    go = Some(id);
                }
                if crate::ui::item(ui, t("arch.its_history", "Its history"), "") {
                    self.show_history_of(crate::architecture::Kind::Diagram, &d.id);
                }
                self.follow_part(ui, "diagram", &d.id);
                if !self.view {
                    ui.separator();
                    if crate::ui::item(ui, t("arch.new_diagram", "New diagram…"), "") {
                        if self.session().is_some_and(|s| s.model().landscape.id == d.scope) {
                            self.ask_landscape_diagram();
                        }
                        let scope = self.session().and_then(|s| s.model().objects.get(&d.scope).cloned());
                        if let Some(o) = scope {
                            self.ask_new_diagram(&o, d.level);
                        }
                    }
                    self.own_entries(ui, &d);
                    ui.separator();
                    self.fill_entry(ui);
                    let key = if d.key.is_some() { t("arch.key_off", "Take the key off the diagram") } else { t("arch.key_on", "Put a key on the diagram") };
                    if crate::ui::item(ui, key, "") {
                        self.toggle_key();
                    }
                    if crate::ui::item(ui, t("arch.bring_in", "Bring in a drawing…"), "") {
                        self.ask = Some(crate::app::Ask::BringIn);
                    }
                    if self.shared().is_some() && crate::ui::item(ui, t("board.bring_in", "Bring in a board…"), "") {
                        self.ask_bring_board();
                    }
                    if crate::ui::item(ui, t("arch.shapes_menu", "Make objects of shapes…"), "") {
                        self.ask_shapes();
                    }
                    ui.separator();
                    if crate::ui::item(ui, t("arch.decide_about", "Write a decision about it"), "") {
                        self.new_decision(Some((crate::architecture::Kind::Diagram, d.id.clone())));
                    }
                    if crate::ui::item(ui, t("arch.new_proposal", "New proposal…"), "") {
                        self.ask_new_draft();
                    }
                    if crate::ui::item(ui, t("arch.export_menu", "Export…"), "") {
                        self.ask_give(None, None);
                    }
                    self.assist_entries(ui, &d.id);
                }
                ui.separator();
                self.scores_line(ui, &crate::architecture::score::About::Diagram(d.id.clone()));
                ui.label(RichText::new(self.last_changed(&d)).size(12.0).weak());
            });
            let about = t("arch.about_diagram", "Documentation of this diagram");
            let has = |s: &crate::architecture::Session| s.model().documents.values().any(|x| x.diagrams.contains(&d.id)) || s.model().decisions.values().any(|x| x.diagrams.contains(&d.id));
            let said = !d.description.is_empty() || self.session().is_some_and(has);
            if icon_button(ui, super::links::FILE, about, said, true, 28.0, "").clicked() {
                self.write_about(crate::architecture::Kind::Diagram, &d.id);
            }
            self.connections_button(ui);
            self.key_button(ui);
            self.flows_button(ui);
            self.filters_button(ui);
            self.versions_button(ui);
            self.work_button(ui);
            self.rings_button(ui);
            self.comment_button(ui);
            self.open_comments_button(ui, &d.id);
            if let Some(id) = go {
                self.go_up_to(&id);
            }
        });
    }

    fn palette(&mut self, ui: &mut Ui) {
        let Some(d) = self.diagram() else { return };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for k in kinds_for(d.level) {
                let about = t("arch.click_or_drag", "Click to add one, or drag it to its place");
                let about = format!("{}\n{about}", super::guide::also_known_as(k));
                let b = word_button(ui, kind_icon(k), kind_word(k), Sense::click_and_drag()).on_hover_text(about);
                if b.drag_started() {
                    self.architecture.carried = Some(Carried::Kind(k));
                } else if b.clicked() {
                    self.ask_object(Some(k), None);
                }
            }
            ui.separator();
            let find = with_keys(t("arch.find_object", "Find or add"), &self.keys(Action::AddObject));
            if icon_button(ui, icons::SEARCH, &find, false, true, 30.0, "").clicked() {
                self.ask_object(None, None);
            }
        });
    }

    /// What's dragged from a panel, at the pointer until it's let go.
    fn carry(&mut self, ctx: &Context) {
        let Some(c) = self.architecture.carried.clone() else { return };
        let at = ctx.input(|i| i.pointer.latest_pos());
        if let Some(p) = at {
            let (icon, name) = match &c {
                Carried::Kind(k) => (kind_icon(*k), kind_word(*k).to_string()),
                Carried::Object(id) => match self.session().and_then(|s| s.model().objects.get(id)) {
                    Some(o) => (kind_icon(o.kind), visual(&o.name)),
                    None => (icons::PLUS, String::new()),
                },
            };
            let area = egui::Area::new(egui::Id::unique("carried")).order(egui::Order::Tooltip).interactable(false).fixed_pos(p + vec2(10.0, 8.0));
            area.show(ctx, |ui| island(ui).show(ui, |ui| word_button(ui, icon, &name, Sense::hover())));
        }
        if ctx.input(|i| i.pointer.any_released()) || !ctx.input(|i| i.pointer.any_down()) {
            self.architecture.carried = None;
            let over = |p: &Pos2| ctx.layer_id_at(*p).is_none_or(|l| l.order == egui::Order::Background);
            if let Some(p) = at.filter(over) {
                let at = self.canvas.to_scene(p);
                self.put_down(c, at);
            }
        }
    }

    // -------------------------------------------------------- on the canvas

    /// The marks on objects that have something inside, with how many. Painted with the drawing.
    pub(crate) fn show_marks(&mut self, ui: &mut Ui) {
        self.architecture.marks.clear();
        self.rename_clicked(ui);
        self.show_differences(ui);
        self.show_lights(ui);
        self.show_breaches(ui);
        self.show_cursors(ui);
        self.show_on_board(ui);
        if self.show_flow_marks(ui) {
            return;
        }
        if self.arch.is_none() || self.canvas.busy() {
            return;
        }
        let Some(s) = self.session() else { return };
        let mut all = vec![];
        for e in self.ed.elements() {
            let Some(Part::Node { placement, object }) = crate::architecture::view::part(e).filter(|_| !self.ed.is_veiled(e)) else { continue };
            let Some(o) = s.model().objects.get(&object) else { continue };
            let of = s.model().meant(o);
            if of.kind.level_inside().is_none() {
                continue;
            }
            let count = s.graph().children(&of.id).len();
            let some = count > 0 || !s.graph().inside(s.model(), &of.id).is_empty();
            let corner = self.canvas.to_screen([e.x + e.width, e.y + e.height]);
            let selected = self.ed.selected.contains(&e.id);
            // too small to be hit
            if self.architecture.motion.is_loose(&e.id) || (e.width * self.canvas.zoom) < 70.0 || !(some || selected) || (self.view && !some) {
                continue;
            }
            // one that's only there while it's selected goes above the row of tags, which has no room for it
            let lift = if some || o.tags.is_empty() && o.teams.is_empty() { 0.0 } else { 22.0 * self.canvas.zoom.min(1.0) as f32 };
            all.push((placement, object, o.name.clone(), count, corner - vec2(0.0, lift)));
        }
        // what lines go through is a button too
        let mut via = vec![];
        for e in self.ed.elements().iter().filter(|e| e.id.ends_with("-via-back") && !self.ed.is_veiled(e)) {
            let Some(edge) = e.part_of() else { continue };
            let connection = self.diagram().and_then(|d| Some(d.edges.get(edge)?.connection.clone()));
            let o = connection.and_then(|c| s.model().objects.get(s.model().connections.get(&c)?.via.as_ref()?).cloned());
            let b = crate::shape::scene_bounds(e);
            let r = Rect::from_two_pos(self.canvas.to_screen([b.x1, b.y1]), self.canvas.to_screen([b.x2, b.y2]));
            via.extend(o.map(|o| (edge.to_string(), r, o)));
        }
        let mut wanted = None;
        for (edge, r, o) in via {
            let resp = ui.interact(r, egui::Id::unique(("via", &edge)), Sense::click());
            let label = fill("arch.goes_through", "Goes through {name}", &[("name", &o.name)]);
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
            self.architecture.marks.push((edge, r));
            if resp.hovered() {
                ui.painter().rect_stroke(r.expand(1.0), 5.0, egui::Stroke::new(1.5, accent(ui.visuals().dark_mode)), egui::StrokeKind::Outside);
            }
            egui::Popup::menu(&resp).show(|ui| {
                ui.set_width(220.0);
                ui.label(RichText::new(visual(&o.name)).strong());
                let on = self.session().map(|s| s.graph().shown_in(&o.id).to_vec()).unwrap_or_default();
                let here = self.arch.as_ref().and_then(|v| v.diagram.clone()).unwrap_or_default();
                if on.contains(&here) {
                    if crate::ui::item(ui, t("arch.select_it", "Select it"), "") {
                        wanted = Some((o.id.clone(), Some(here)));
                    }
                } else if !self.view && crate::ui::item(ui, t("arch.put_here", "Put it on this diagram"), "") {
                    wanted = Some((o.id.clone(), None));
                }
                for d in on.iter().filter(|d| self.arch.as_ref().is_some_and(|v| v.diagram.as_ref() != Some(d))) {
                    let name = self.session().and_then(|s| Some(s.model().diagrams.get(d)?.name.clone())).unwrap_or_default();
                    if crate::ui::item(ui, &fill("arch.show_on", "Show on {name}", &[("name", &name)]), "") {
                        wanted = Some((o.id.clone(), Some(d.clone())));
                    }
                }
            });
        }
        match wanted {
            Some((o, Some(d))) => {
                self.show_where(crate::architecture::Kind::Object, &o, Some(&d));
                return;
            }
            Some((o, None)) => {
                let at = self.canvas.view_center();
                return self.put_down(Carried::Object(o), at);
            }
            None => {}
        }
        let mut go = None;
        for (placement, object, name, count, corner) in all {
            let text = if count > 0 { count.to_string() } else { String::new() };
            let color = ui.visuals().text_color();
            // it gets smaller along with the box, so that it stays clear of the tags and of the corner's curve
            let k = (self.canvas.zoom as f32).clamp(0.5, 1.0);
            let text = ui.painter().layout_no_wrap(text, FontId::proportional(12.0 * k), color);
            let width = 24.0 * k + if count > 0 { text.size().x + 5.0 * k } else { 0.0 };
            let r = Rect::from_min_size(corner - vec2(width + 16.0 * k, 31.0 * k), vec2(width, 22.0 * k));
            let resp = ui.interact(r, egui::Id::unique(("into", &placement)), Sense::click());
            let label = fill("arch.go_into", "Go into {name}", &[("name", &name)]);
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
            let v = ui.visuals();
            let line = egui::Stroke::new(1.0, if resp.hovered() { accent(v.dark_mode) } else { Color32::from_gray(150) });
            ui.painter().rect(r, 11.0 * k, v.panel_fill, line, egui::StrokeKind::Inside);
            icons::paint(ui.painter(), Rect::from_center_size(pos2(r.left() + 12.0 * k, r.center().y), vec2(14.0, 14.0) * k), INTO, color, 1.4 * k);
            ui.painter().galley(pos2(r.left() + 22.0 * k, r.center().y - text.size().y / 2.0), text, color);
            self.architecture.marks.push((placement.clone(), r));
            self.note_mark(ui, &resp, &placement);
            let clicked = resp.clicked();
            if self.architecture.inside_list.open.is_none() {
                resp.on_hover_text(label);
            }
            if clicked {
                go = Some(object);
            } else {
                self.show_inside_list(&ui.ctx().clone(), &placement, &object, r);
            }
        }
        self.show_plus(ui);
        if let Some(o) = go {
            self.go_into(&o);
        }
    }

    /// Whether a click there is for a mark, and not for what's below it.
    pub(crate) fn on_mark(&self, p: Pos2) -> bool {
        self.arch.is_some() && self.architecture.marks.iter().any(|m| m.1.contains(p))
    }

    /// The element at a point of the diagram, also in the middle of an object.
    fn seen_at(&self, at: Pt) -> Option<Id> {
        self.ed.hit(at, 6.0 / self.canvas.zoom).or_else(|| {
            // also in the middle of an object without a colour
            let over = |e: &&std::sync::Arc<crate::model::Element>| {
                matches!(crate::architecture::view::part(e), Some(Part::Node { .. }))
                    && (e.x..e.x + e.width).contains(&at[0])
                    && (e.y..e.y + e.height).contains(&at[1])
            };
            self.ed.elements().iter().rev().find(over).filter(|e| e.background_color != "transparent").map(|e| e.id.clone())
        })
    }

    /// The object or line at a point. What's written on them is a part of them.
    pub(super) fn part_at(&self, at: Pt) -> Option<Part> {
        let id = self.seen_at(at)?;
        match self.part_of_element(&id)? {
            Part::Other => {
                let e = self.ed.get(&id)?;
                let of = crate::architecture::view::stands_with(e)?;
                self.part_of_element(&of).filter(|p| *p != Part::Other)
            }
            p => Some(p),
        }
    }

    /// Goes into an object, or asks for one where there's nothing. Everything else is as in a drawing.
    pub(crate) fn double_click_diagram(&mut self, p: Pos2) -> bool {
        if self.arch.is_none() || self.diagram().is_none() || self.canvas.editing.is_some() || self.canvas.busy() {
            return false;
        }
        if self.tool != crate::app::Tool::Select && !self.view {
            return false;
        }
        let at = self.where_it_goes(self.canvas.to_scene(p));
        let hit = self.seen_at(at);
        match hit.as_deref().and_then(|id| self.part_of_element(id)) {
            Some(Part::Node { object, .. }) => {
                let inside = self.goes_in(&object);
                if inside {
                    self.go_into(&object);
                }
                // the name of the others is what can be changed on them
                inside || self.view
            }
            Some(_) => self.view,
            None if hit.is_none() => {
                self.ask_object(None, Some(at));
                true
            }
            None => false,
        }
    }
}
