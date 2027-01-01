//! The page with the environments: what there are, what runs in each, and what's missing in one that others have. Also where
//! something runs, for the side of it.

use super::inspector::{Picked, head, search_pick};
use super::knowledge::is_taken;
use super::objects::square;
use super::table::{cell, ground};
use super::tags::color_choice;
use super::{App, ArchitectureDialog, Page, kind_icon};
use crate::app::Dialog;
use crate::architecture::inventory::reorder;
use crate::architecture::{Cell, Command, Compared, Environment, Graph, Id, Kind, Level, Model, Object, ObjectKind, Record, compared, copied_environment, instance_of, runs_on};
use crate::icons;
use crate::lang::{fill, fill_plain, t, visual};
use crate::model::new_id;
use crate::ui::{accent, bad, danger_item, first_button, icon_button, item};
use egui::{Color32, FontId, Key, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};
use std::sync::Arc;

/// Boxes on a shelf.
pub(super) const RUNS: &str = "M3 3 L17 3 L17 13 L3 13 Z M6 6 L9.2 6 L9.2 10 L6 10 Z M11 6 L14.2 6 L14.2 10 L11 10 Z M10 13 L10 17 M6 17 L14 17";
pub(super) const COLORS: [&str; 6] = ["#2f9e44", "#1971c2", "#e8590c", "#9c36b5", "#0c8599", "#495057"];

#[derive(Default)]
pub struct Environments {
    pub chosen: Option<Id>,
    /// Only those that are missing somewhere.
    pub missing: bool,
    search: String,
    made: Option<Made>,
}

/// What was compared last, for which state of the model and which domain.
type Made = (Arc<Graph>, Option<Id>, Arc<Vec<Compared>>);

/// What's asked for a new environment.
#[derive(Clone, Debug)]
pub struct NewEnvironment {
    pub name: String,
    /// The one whose nodes it begins with.
    pub like: Option<Id>,
    pub fresh: bool,
    pub problem: Option<String>,
}

fn color_of(e: &Environment) -> &str {
    if e.color.is_empty() { "#868e96" } else { &e.color }
}

/// Where instances are, one line for each node, with how many there are in all.
fn places(m: &Model, all: &[Id]) -> String {
    let one = |i: &Id| {
        let at = m.above(i).first().map(|o| o.name.clone()).unwrap_or_default();
        match m.total_count(i) {
            1 => at,
            n => format!("{at} ×{n}"),
        }
    };
    all.iter().map(one).collect::<Vec<_>>().join(", ")
}

impl App {
    pub fn ask_new_environment(&mut self) {
        self.settle();
        let there = self.session().map(|s| s.model().environments.values().map(|e| e.name.clone()).collect::<Vec<_>>()).unwrap_or_default();
        let usual = [t("arch.live", "Live"), t("arch.staging", "Staging"), t("arch.testing", "Test")];
        let name = usual.into_iter().find(|n| !is_taken(n, there.iter())).unwrap_or_default().to_string();
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::NewEnvironment(NewEnvironment { name, like: None, fresh: true, problem: None })));
    }

    /// The commands for a new environment, with its id.
    pub(super) fn environment_made(&self, name: &str) -> (Id, Command) {
        let m = self.session().map(|s| s.model());
        let order = m.map_or(0.0, |m| m.environments.values().map(|e| e.order + 1.0).fold(0.0, f64::max));
        let used: Vec<&str> = m.map(|m| m.environments.values().map(|e| e.color.as_str()).collect()).unwrap_or_default();
        let color = COLORS.into_iter().find(|c| !used.contains(c)).unwrap_or(COLORS[0]);
        let e = Environment { id: new_id(), name: name.into(), color: color.into(), order, ..Default::default() };
        (e.id.clone(), Command::Put { record: Record::Environment(Arc::new(e)) })
    }

    /// Returns whether it stays open.
    pub(super) fn environment_dialog(&mut self, ui: &mut Ui, n: &mut NewEnvironment) -> bool {
        ui.set_width(360.0);
        ui.heading(t("arch.new_environment", "New environment"));
        let edit = super::dialogs::field(ui, t("arch.name", "Name"), &mut n.name, Some(&mut n.fresh));
        let Some(m) = self.session().map(|s| s.model().clone()) else { return false };
        if !m.environments.is_empty() {
            head(ui, t("arch.begin_like", "Begin with the nodes of"));
            let all = m.environments_in_order().iter().map(|e| (e.id.clone(), e.name.clone())).collect();
            match search_pick(ui, "like", t("arch.begin_like", "Begin with the nodes of"), n.like.as_ref(), t("arch.empty_environment", "None, it begins empty"), all, false) {
                Some(Picked::One(e)) => n.like = Some(e),
                Some(Picked::Nothing) => n.like = None,
                _ => {}
            }
        }
        if let Some(p) = &n.problem {
            ui.colored_label(bad(ui), visual(p));
        }
        let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        let mut keep = true;
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if first_button(ui, t("arch.create", "Create"), vec2(90.0, 28.0)).clicked() || enter {
                let name = n.name.split_whitespace().collect::<Vec<_>>().join(" ");
                let (id, first) = self.environment_made(&name);
                let (id, commands) = match n.like.as_ref().and_then(|l| copied_environment(&m, l, &name, &mut new_id)) {
                    Some((id, mut all)) => {
                        // it has a colour of its own
                        if let (Command::Put { record: Record::Environment(e) }, Some(Command::Put { record: Record::Environment(c) })) = (&first, all.first_mut()) {
                            Arc::make_mut(c).color = e.color.clone();
                        }
                        (id, all)
                    }
                    None => (id, vec![first]),
                };
                match crate::architecture::would(&m, &commands, crate::model::now_ms()) {
                    Err(e) => (n.problem, n.fresh) = (Some(e.message), true),
                    Ok(_) => {
                        keep = false;
                        if self.carry_out(&format!("Add environment {name}"), commands) {
                            self.architecture.environments.chosen = Some(id);
                        }
                    }
                }
            }
            keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
        });
        keep
    }

    fn compared_now(&mut self) -> Arc<Vec<Compared>> {
        let domain = self.chosen_domain();
        let Some(s) = self.session() else { return Default::default() };
        if let Some((g, d, all)) = &self.architecture.environments.made
            && Arc::ptr_eq(g, s.graph())
            && *d == domain
        {
            return all.clone();
        }
        let g = s.graph().clone();
        let all = Arc::new(compared(s.model(), &g, domain.as_deref()));
        self.architecture.environments.made = Some((g, domain, all.clone()));
        all
    }

    pub(super) fn environments_page(&mut self, ui: &mut Ui) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let all = m.environments_in_order();
        if !all.is_empty() {
            self.runs_tabs(ui);
            if self.architecture.runs.on {
                return self.runs_part(ui);
            }
        }
        ui.horizontal(|ui| {
            super::objects::looker(ui, &mut self.architecture.environments.search, t("arch.search_running", "Search what runs..."));
            self.domain_pick(ui, "domain of the environments");
            ui.checkbox(&mut self.architecture.environments.missing, t("arch.only_missing", "Only what's missing somewhere"));
            if !self.view {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if first_button(ui, t("arch.new_environment", "New environment"), vec2(150.0, 28.0)).clicked() {
                        self.ask_new_environment();
                    }
                });
            }
        });
        ui.add_space(6.0);
        if all.is_empty() {
            ui.add_space(60.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new(t("arch.no_environments", "There are no environments yet")).size(17.0));
                ui.set_max_width(460.0);
                let about = "An environment is a place where things run, such as Live or Staging. It has nodes, such as a cluster, and instances of your apps and stores on them.";
                crate::ui::wrapped(ui, &fill_plain("arch.no_environments_about", about, &[]), |t| t.weak());
            });
            return;
        }
        self.environment_cards(ui, &m, &all);
        ui.add_space(8.0);
        self.comparison(ui, &m, &all);
    }

    /// The environments next to each other, with what can be done with the one that's chosen below.
    fn environment_cards(&mut self, ui: &mut Ui, m: &Model, all: &[Arc<Environment>]) {
        let dark = self.prefs.dark;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
            for e in all {
                let on = self.architecture.environments.chosen.as_ref() == Some(&e.id);
                let (r, resp) = ui.allocate_exact_size(vec2(212.0, 62.0), Sense::click());
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, &e.name));
                let v = ui.visuals().clone();
                let line = if on || resp.hovered() { Stroke::new(1.5, accent(v.dark_mode)) } else { v.window_stroke };
                ui.painter().rect(r, 8.0, v.extreme_bg_color, line, egui::StrokeKind::Inside);
                let color = super::knowledge::shade(color_of(e), dark);
                ui.painter().rect_filled(Rect::from_min_size(r.min + vec2(9.0, 11.0), vec2(5.0, r.height() - 22.0)), 2.5, color);
                cell(ui.painter(), Rect::from_min_max(pos2(r.left() + 24.0, r.top() + 9.0), pos2(r.right() - 34.0, r.top() + 31.0)), &visual(&e.name), v.text_color(), 14.5);
                let count = |k: ObjectKind| m.objects.values().filter(|o| o.kind == k && o.domain == e.id).count().to_string();
                let text = fill("arch.nodes_and_instances", "Nodes: {nodes}   Instances: {instances}", &[("nodes", &count(ObjectKind::Node)), ("instances", &count(ObjectKind::Instance))]);
                cell(ui.painter(), Rect::from_min_max(pos2(r.left() + 24.0, r.top() + 33.0), pos2(r.right() - 8.0, r.bottom() - 9.0)), &text, v.weak_text_color(), 12.0);
                let more = Rect::from_center_size(pos2(r.right() - 20.0, r.top() + 20.0), vec2(26.0, 26.0));
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(more).id_salt(&e.id));
                let b = icon_button(&mut child, icons::MORE, &fill("arch.more_about", "More for {name}", &[("name", &e.name)]), false, true, 26.0, "");
                egui::Popup::menu(&b).show(|ui| {
                    ui.set_width(220.0);
                    self.environment_entries(ui, m, e, all);
                });
                if resp.clicked() {
                    self.architecture.environments.chosen = (!on).then(|| e.id.clone());
                }
            }
        });
        let chosen = self.architecture.environments.chosen.as_ref().and_then(|c| m.environments.get(c)).cloned();
        let Some(e) = chosen.filter(|_| !self.view) else { return };
        ui.add_space(6.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 16.0;
            ui.vertical(|ui| {
                ui.set_width(230.0);
                self.text_field(ui, (Kind::Environment, &e.id), "name", &e.name, t("arch.name", "Name"), 1);
            });
            ui.vertical(|ui| {
                ui.set_width(330.0);
                self.text_field(ui, (Kind::Environment, &e.id), "description", &e.description, t("arch.description", "Description"), 1);
            });
            ui.vertical(|ui| {
                ui.set_width(240.0);
                head(ui, t("arch.color", "Color"));
                if let Some(c) = color_choice(ui, "environment color", color_of(&e), &COLORS, dark) {
                    self.patch(&format!("Change color of {}", e.name), Kind::Environment, &e.id, serde_json::json!({ "color": c }));
                }
            });
        });
    }

    /// What can be done with an environment. The tree has these too.
    pub(super) fn environment_entries(&mut self, ui: &mut Ui, m: &Model, e: &Arc<Environment>, all: &[Arc<Environment>]) {
        let diagrams: Vec<_> = m.diagrams.values().filter(|d| d.environment.as_ref() == Some(&e.id)).cloned().collect();
        for d in diagrams.iter().take(12) {
            if item(ui, &fill("arch.show_on", "Show on {name}", &[("name", &d.name)]), "") {
                self.show_diagram(&d.id);
            }
        }
        if self.view {
            return;
        }
        if item(ui, t("arch.new_deployment_diagram", "New deployment diagram…"), "") {
            self.ask_deployment_diagram(&e.id);
        }
        ui.separator();
        let at = all.iter().position(|x| x.id == e.id).unwrap_or(0);
        let list: Vec<(Id, f64)> = all.iter().map(|x| (x.id.clone(), x.order)).collect();
        if at > 0 && item(ui, t("arch.move_up", "Move up"), "") {
            self.carry_out(&format!("Move {}", e.name), reorder(Kind::Environment, &list, &e.id, -1));
        }
        if at + 1 < all.len() && item(ui, t("arch.move_down", "Move down"), "") {
            self.carry_out(&format!("Move {}", e.name), reorder(Kind::Environment, &list, &e.id, 1));
        }
        if danger_item(ui, t("arch.delete_from_model", "Delete from the model…")) {
            self.ask_delete(Kind::Environment, &e.id);
        }
    }

    /// Asks for a deployment diagram of an environment: of the only system there is, or else of the domain that's shown first.
    pub fn ask_deployment_diagram(&mut self, environment: &str) {
        self.settle();
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        // what most of it is of
        let mut of: std::collections::BTreeMap<Id, usize> = Default::default();
        for o in m.objects.values().filter(|o| o.kind == ObjectKind::Instance && o.domain == environment) {
            let x = m.meant(o);
            let system = if x.kind == ObjectKind::System { Some(x.id.clone()) } else { x.parent.clone() };
            system.into_iter().for_each(|s| *of.entry(s).or_default() += 1);
        }
        let root = m.landscape.default_domain.as_ref().and_then(|d| m.domains.get(d)).or(m.domains.values().next()).map(|d| d.root.clone());
        let scope = super::c4::only(&of.into_keys().collect::<Vec<_>>()).or(root);
        let Some(o) = scope.and_then(|s| m.objects.get(&s).cloned()) else { return };
        self.ask_new_diagram(&o, Level::Deployment);
        if let Some(Dialog::Architecture(ArchitectureDialog::NewDiagram { environment: e, .. })) = &mut self.dialog {
            *e = Some(environment.into());
        }
    }

    /// A row for each thing that can run, and a column for each environment.
    fn comparison(&mut self, ui: &mut Ui, m: &Model, all: &[Arc<Environment>]) {
        let rows = self.compared_now();
        let wanted = crate::architecture::plain_name(&self.architecture.environments.search);
        let only = self.architecture.environments.missing;
        let fits = |c: &&Compared| {
            let name = crate::architecture::plain_name(&m.path_of(&c.object));
            name.contains(&wanted) && (!only || c.cells.contains(&Cell::Missing))
        };
        let shown: Vec<&Compared> = rows.iter().filter(fits).collect();
        let missing = rows.iter().filter(|c| c.cells.contains(&Cell::Missing)).count();
        let text = match missing {
            0 => fill("arch.runs_all_same", "{count} in all. Each runs in all environments, or in none", &[("count", &rows.len().to_string())]),
            n => fill("arch.runs_missing", "{count} in all, {missing} missing somewhere", &[("count", &rows.len().to_string()), ("missing", &n.to_string())]),
        };
        ui.label(RichText::new(text).size(12.0).weak());
        if shown.is_empty() {
            ui.label(RichText::new(t("search.noMatch", "No matches found...")).weak());
            return;
        }
        let width = ui.available_width() - 12.0;
        let first = (width * 0.3).clamp(190.0, 320.0);
        let one = ((width - first) / all.len() as f32).max(130.0);
        let dark = self.prefs.dark;
        let mut go: Option<Id> = None;
        let mut add: Option<(Id, Id)> = None;
        egui::ScrollArea::both().auto_shrink(false).show_rows(ui, 34.0, shown.len() + 1, |ui, seen| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for i in seen {
                let (_, r) = ui.allocate_space(vec2(first + one * all.len() as f32, 34.0));
                let at = |k: usize| Rect::from_min_size(pos2(r.left() + first + one * k as f32 + 8.0, r.top()), vec2(one - 14.0, r.height()));
                let v = ui.visuals().clone();
                if i == 0 {
                    for (k, e) in all.iter().enumerate() {
                        ui.painter().circle_filled(pos2(at(k).left() + 5.0, r.center().y), 5.0, super::knowledge::shade(color_of(e), dark));
                        cell(ui.painter(), at(k).with_min_x(at(k).left() + 16.0), &visual(&e.name), v.text_color(), 13.5);
                    }
                    ui.painter().hline(r.x_range(), r.bottom() - 1.0, Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color));
                    continue;
                }
                let c = shown[i - 1];
                let Some(o) = m.objects.get(&c.object) else { continue };
                let resp = ground(ui, r.with_max_x(r.left() + first), &o.id, &o.name, false);
                icons::paint(ui.painter(), square(r.left() + 13.0, r, 16.0), super::shown_icon(m, o), v.text_color(), 1.2);
                let path = m.path_of(&o.id);
                let above = path.rsplit_once(" / ").map_or("", |p| p.0);
                let line = |y: f32, h: f32| Rect::from_min_size(pos2(r.left() + 28.0, r.top() + y), vec2(first - 34.0, h));
                if above.is_empty() {
                    cell(ui.painter(), line(0.0, 34.0), &visual(&o.name), v.text_color(), 13.5);
                } else {
                    cell(ui.painter(), line(2.0, 18.0), &visual(&o.name), v.text_color(), 13.5);
                    cell(ui.painter(), line(18.0, 14.0), &visual(above), v.weak_text_color(), 11.0);
                }
                if resp.clicked() {
                    go = Some(o.id.clone());
                }
                for (k, (e, x)) in all.iter().zip(&c.cells).enumerate() {
                    let at = at(k);
                    match x {
                        Cell::Runs(l) => {
                            let label = format!("{}, {}: {}", o.name, e.name, places(m, l));
                            let resp = ui.interact(at, ui.scope_id().with(("runs", &o.id, &e.id)), Sense::click());
                            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
                            if resp.hovered() {
                                ui.painter().rect_filled(at.shrink2(vec2(-4.0, 4.0)), 5.0, v.widgets.inactive.bg_fill);
                            }
                            icons::paint(ui.painter(), square(at.left() + 5.0, at, 13.0), icons::TICK, super::knowledge::shade("#2f9e44", dark), 1.6);
                            cell(ui.painter(), at.with_min_x(at.left() + 18.0), &visual(&places(m, l)), v.text_color(), 12.5);
                            if resp.on_hover_text(visual(&l.iter().map(|i| m.nodes_of(i)).collect::<Vec<_>>().join("\n"))).clicked() {
                                go = l.first().cloned();
                            }
                        }
                        Cell::Within(l) => {
                            let of = l.first().and_then(|i| m.objects.get(i)).map(|i| i.name.clone()).unwrap_or_default();
                            cell(ui.painter(), at.with_min_x(at.left() + 18.0), &visual(&fill("arch.runs_with", "With {name}", &[("name", &of)])), v.weak_text_color(), 12.5);
                        }
                        Cell::Missing => {
                            let word = t("arch.missing_here", "Missing");
                            let red = super::knowledge::shade("#e03131", dark);
                            let g = ui.painter().layout_no_wrap(word.into(), FontId::proportional(12.0), red);
                            let p = Rect::from_min_size(pos2(at.left(), at.center().y - 10.0), vec2(g.size().x + 16.0, 20.0));
                            ui.painter().rect_filled(p, 10.0, red.gamma_multiply(0.14));
                            ui.painter().galley(pos2(p.left() + 8.0, p.center().y - g.size().y / 2.0), g, Color32::PLACEHOLDER);
                            if !self.view {
                                let label = fill("arch.run_here", "Run {name} in {place}…", &[("name", &o.name), ("place", &e.name)]);
                                let b = Rect::from_center_size(pos2(p.right() + 16.0, at.center().y), vec2(22.0, 22.0));
                                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(b).id_salt(("add", &o.id, &e.id)));
                                if icon_button(&mut child, icons::PLUS, &label, false, true, 22.0, "").clicked() {
                                    add = Some((o.id.clone(), e.id.clone()));
                                }
                            }
                        }
                        Cell::Nowhere => {
                            cell(ui.painter(), at.with_min_x(at.left() + 18.0), "–", v.weak_text_color(), 12.5);
                        }
                    }
                }
            }
        });
        if let Some(id) = go
            && !self.show_where(Kind::Object, &id, None)
        {
            self.show_row(Kind::Object, &id);
        }
        if let Some((of, e)) = add {
            self.ask_instance(&of, &e);
        }
    }

    /// Asks on which node of an environment something is to run.
    pub(super) fn ask_instance(&mut self, of: &str, environment: &str) {
        self.settle();
        let nodes = self.session().map(|s| s.model().objects.values().filter(|o| o.kind == ObjectKind::Node && o.domain == environment).map(|o| o.id.clone()).collect::<Vec<_>>()).unwrap_or_default();
        if nodes.is_empty() {
            return self.tell(t("arch.no_node_yet", "There's no node to run it on yet. Add one on a deployment diagram first"));
        }
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::NewInstance { of: of.into(), environment: environment.into(), node: super::c4::only(&nodes) }));
    }

    /// Returns whether it stays open.
    pub(super) fn instance_dialog(&mut self, ui: &mut Ui, of: &str, environment: &str, node: &mut Option<Id>) -> bool {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return false };
        ui.set_width(380.0);
        let names = [("name", m.name_of(Kind::Object, of)), ("place", m.place_name(environment))];
        let names: Vec<(&str, &str)> = names.iter().map(|(k, v)| (*k, v.as_str())).collect();
        ui.heading(visual(&fill("arch.run_it_in", "Run {name} in {place}", &names)));
        head(ui, t("arch.on_node", "On the node"));
        let all = m.objects.values().filter(|o| o.kind == ObjectKind::Node && o.domain == environment).map(|o| (o.id.clone(), m.path_of(&o.id))).collect();
        if let Some(Picked::One(n)) = search_pick(ui, "node", t("arch.on_node", "On the node"), node.as_ref(), t("arch.choose_one", "Choose one"), all, false) {
            *node = Some(n);
        }
        let mut keep = true;
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.add_enabled_ui(node.is_some(), |ui| first_button(ui, t("arch.add_it", "Add it"), vec2(90.0, 28.0)).clicked()).inner
                && let Some(o) = node.as_ref().and_then(|n| instance_of(&m, of, n, new_id()))
            {
                keep = false;
                self.carry_out(&format!("Run {} in {}", o.name, m.place_name(environment)), vec![Command::Put { record: Record::Object(Arc::new(o)) }]);
            }
            keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
        });
        keep
    }

    /// Where something runs, for the side. Each line leads there.
    pub(super) fn runs_section(&mut self, ui: &mut Ui, id: &str) {
        let Some(s) = self.session() else { return };
        let (m, g) = (s.model(), s.graph());
        let Some(o) = m.objects.get(id) else { return };
        if !o.kind.runs() || m.environments.is_empty() {
            return;
        }
        let all = runs_on(m, g, id);
        let lines: Vec<(Id, Color32, String, String)> = all.iter().take(30).filter_map(|i| {
            let x = m.objects.get(i)?;
            let e = m.environments.get(&x.domain)?;
            let count = m.total_count(i);
            let many = if count > 1 { format!(" ×{count}") } else { String::new() };
            // what's inside of it runs by itself
            let of = if x.of.as_deref() == Some(id) { String::new() } else { format!("{}: ", x.name) };
            Some((i.clone(), super::knowledge::shade(color_of(e), self.prefs.dark), format!("{of}{}{many}", e.name), m.nodes_of(i)))
        }).collect();
        let nowhere = all.is_empty();
        let environments = m.environments_in_order();
        let single = super::c4::only(&environments).map(|e| e.id.clone());
        head(ui, t("arch.runs_on", "Runs on"));
        if nowhere {
            ui.label(RichText::new(t("arch.runs_nowhere", "It isn't said where")).size(13.0).weak());
        }
        let mut go = None;
        for (i, color, name, at) in lines {
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{name}, {at}")));
            let v = ui.visuals();
            if resp.hovered() || resp.has_focus() {
                ui.painter().rect_filled(r, 5.0, v.widgets.inactive.bg_fill);
            }
            ui.painter().rect_filled(Rect::from_min_size(r.min + vec2(5.0, 6.0), vec2(4.0, r.height() - 12.0)), 2.0, color);
            cell(ui.painter(), Rect::from_min_size(r.min + vec2(16.0, 1.0), vec2(r.width() - 20.0, 18.0)), &visual(&name), v.text_color(), 13.0);
            cell(ui.painter(), Rect::from_min_size(r.min + vec2(16.0, 17.0), vec2(r.width() - 20.0, 15.0)), &visual(&at), v.weak_text_color(), 11.0);
            if resp.on_hover_text(visual(&at)).clicked() {
                go = Some(i);
            }
        }
        if let Some(i) = go {
            if !self.show_where(Kind::Object, &i, None) {
                self.show_row(Kind::Object, &i);
            }
            return;
        }
        if self.view {
            return;
        }
        let label = t("arch.run_somewhere", "Run it in…");
        let list: Vec<(Id, String)> = environments.iter().map(|e| (e.id.clone(), e.name.clone())).collect();
        match single {
            Some(e) if nowhere => {
                if ui.add(egui::Button::new(RichText::new(fill("arch.run_in", "Run it in {place}…", &[("place", &list[0].1)])).size(13.0)).min_size(vec2(ui.available_width(), 24.0))).clicked() {
                    self.ask_instance(id, &e);
                }
            }
            _ => {
                if let Some(Picked::One(e)) = search_pick(ui, "run in", label, None, label, list, false) {
                    self.ask_instance(id, &e);
                }
            }
        }
    }

    /// What an instance is one of, which leads there.
    pub(super) fn instance_section(&mut self, ui: &mut Ui, o: &Object) {
        let Some((of, inside)) = self.session().and_then(|s| {
            let of = s.model().objects.get(o.of.as_ref()?)?.clone();
            let inside: Vec<Arc<Object>> = s.graph().children(&of.id).iter().filter_map(|c| s.model().objects.get(c).cloned()).collect();
            Some((of, inside))
        }) else {
            return;
        };
        head(ui, t("arch.instance_of", "Instance of"));
        if Self::way(ui, kind_icon(of.kind), &visual(&of.name), true) {
            if !self.show_where(Kind::Object, &of.id, None) {
                self.show_row(Kind::Object, &of.id);
            }
            return;
        }
        let tech: Vec<String> = self.session().map(|s| of.technologies.iter().map(|t| s.model().name_of(Kind::Technology, t)).collect()).unwrap_or_default();
        if !tech.is_empty() {
            ui.label(RichText::new(visual(&tech.join(", "))).size(12.0).weak());
        }
        if !inside.is_empty() {
            let names = inside.iter().take(6).map(|c| c.name.as_str()).collect::<Vec<_>>().join(", ");
            let more = if inside.len() > 6 { fill("arch.and_more", ", and {count} more", &[("count", &(inside.len() - 6).to_string())]) } else { String::new() };
            ui.label(RichText::new(visual(&fill("arch.has_inside", "Has inside: {names}{more}", &[("names", &names), ("more", &more)]))).size(12.0).weak());
        }
    }

    /// What isn't right with where things run, or with what's in what, for the health check.
    pub(super) fn deployment_health(&mut self, ui: &mut Ui, m: &Model, g: &Graph, domain: Option<&str>) {
        let beside: Vec<_> = m.code_beside_components().into_iter().filter(|o| domain.is_none_or(|d| o.domain == d)).collect();
        if !beside.is_empty() {
            ui.label(RichText::new(t("arch.code", "Code")).size(15.0).strong());
            let text = fill("arch.code_beside", "Right in something that has components: {n}", &[("n", &beside.len().to_string())]);
            if Self::way(ui, icons::PENCIL, &text, true) {
                self.show_row(Kind::Object, &beside[0].id);
            }
            ui.add_space(10.0);
        }
        if m.environments.is_empty() {
            return;
        }
        let all = compared(m, g, domain);
        ui.label(RichText::new(t("arch.environments", "Environments")).size(15.0).strong());
        let missing = all.iter().filter(|c| c.cells.contains(&Cell::Missing)).count();
        let nowhere = all.iter().filter(|c| c.cells.contains(&Cell::Nowhere)).count();
        let empty: Vec<_> = m.objects.values().filter(|o| o.kind == ObjectKind::Node && g.children(&o.id).is_empty()).collect();
        if missing + nowhere + empty.len() == 0 {
            ui.label(RichText::new(t("arch.all_runs", "Everything runs in each of them")).weak());
        }
        for (n, text) in [
            (missing, fill("arch.health_missing", "Missing in one that others have: {n}", &[("n", &missing.to_string())])),
            (nowhere, fill("arch.health_nowhere", "It isn't said where it runs: {n}", &[("n", &nowhere.to_string())])),
        ] {
            if n > 0 && Self::way(ui, RUNS, &text, true) {
                self.architecture.environments.missing = n == missing;
                self.show_environments(None);
            }
        }
        if !empty.is_empty() && Self::way(ui, RUNS, &fill("arch.health_empty", "Nodes with nothing on them: {n}", &[("n", &empty.len().to_string())]), true) {
            self.show_row(Kind::Object, &empty[0].id);
        }
        ui.add_space(10.0);
    }

    /// Shows the page with all of them.
    pub fn show_environments(&mut self, chosen: Option<&str>) {
        self.architecture.environments.chosen = chosen.map(Into::into);
        self.turn_to(Page::Environments);
    }
}
