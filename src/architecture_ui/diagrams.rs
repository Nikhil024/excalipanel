//! The page with all diagrams: to find them, put them in order and in groups, copy and move them.

use super::dialogs::level_word;
use super::inspector::{Picked, parent_name, pick, search_pick};
use super::relations::{Asked, Choice};
use super::{App, ArchitectureDialog, fields};
use crate::app::Dialog;
use crate::architecture::{Command, Diagram, DiagramGroup, Graph, Id, Kind, Model, Object, Plan, Record, copy_of, plain_name, view};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::new_id;
use crate::raster;
use crate::ui::{accent, danger_item, icon_button, item, search_box};
use egui::{Color32, FontId, Rect, RichText, Sense, Ui, pos2, vec2};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use web_time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum Sort {
    #[default]
    Order,
    Name,
    Changed,
    /// All of them in one list, by what they show, by how many people worked on them, and by how often they were opened and changed.
    Level,
    People,
    Opened,
    Edits,
}

impl Sort {
    /// Whether places and groups don't matter for it.
    fn is_flat(self) -> bool {
        matches!(self, Sort::Level | Sort::People | Sort::Opened | Sort::Edits)
    }
}

/// How many small pictures are kept.
const MOST_PICTURES: usize = 300;

/// What a small picture was made for: the project, its state, and whether it's dark.
type Look = (u64, u64, bool);

#[derive(Default)]
pub struct Diagrams {
    search: String,
    sort: Sort,
    pictures: HashMap<Id, (Look, Option<egui::TextureHandle>)>,
    /// The card that's dragged to another place.
    pub(super) held: Option<Id>,
}

/// Puts a diagram before another of the same scope, or at the end. The first of all is where going into it leads.
pub(crate) fn reordered(m: &Model, g: &Graph, diagram: &str, before: Option<&str>) -> Vec<Command> {
    let Some(d) = m.diagrams.get(diagram) else { return vec![] };
    let mut all: Vec<&Id> = g.diagrams(&d.scope).iter().filter(|i| *i != diagram).collect();
    let at = before.and_then(|b| all.iter().position(|i| *i == b)).unwrap_or(all.len());
    all.insert(at, &d.id);
    let moved = all.iter().enumerate().filter(|(i, id)| m.diagrams[**id].order != *i as f64);
    moved.map(|(i, id)| Command::Patch { kind: Kind::Diagram, id: (*id).clone(), fields: fields(json!({ "order": i as f64 })) }).collect()
}

pub(super) enum Wanted {
    Open(Id),
    Tab(Id),
    Pin(Id),
    Details(Id),
    Copy(Id),
    Move(Id),
    Shift(Id, bool),
    Before(Id, Id),
    Group(Id, Option<Id>),
    NewGroup(Id, Option<Id>),
    Delete(Kind, Id),
    New(Id),
    RenameGroup(Id),
}

impl App {
    pub(super) fn diagrams_page(&mut self, ui: &mut Ui) {
        let Some(s) = self.session() else { return };
        let (m, g) = (s.model().clone(), s.graph().clone());
        let mut wanted = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            search_box(ui, &mut self.architecture.diagrams.search, t("arch.find_diagrams", "Find diagrams..."), 260.0);
            let all = [
                (Sort::Order, t("arch.sort_order", "In their order").to_string()),
                (Sort::Name, t("arch.sort_name", "By name").into()),
                (Sort::Changed, t("arch.sort_changed", "Last changed first").into()),
                (Sort::Level, t("arch.sort_level", "By level").into()),
                (Sort::People, t("arch.sort_people", "Most people first").into()),
                (Sort::Opened, t("arch.sort_opened", "Most opened first").into()),
                (Sort::Edits, t("arch.sort_edits", "Most changed first").into()),
            ];
            ui.scope(|ui| {
                ui.set_max_width(170.0);
                if let Some(v) = pick(ui, "sort diagrams", t("arch.sort", "Sort"), &self.architecture.diagrams.sort.clone(), &all) {
                    self.architecture.diagrams.sort = v;
                }
            });
            ui.scope(|ui| {
                ui.set_max_width(190.0);
                self.domain_pick(ui, "domain of diagrams");
            });
            if matches!(self.architecture.diagrams.sort, Sort::Opened | Sort::Edits) {
                self.range_pick(ui, "time of diagrams");
            }
        });
        ui.add_space(8.0);
        let (words, only, sort) = {
            let st = &self.architecture.diagrams;
            (plain_name(&st.search), self.chosen_domain(), st.sort)
        };
        let fits = |d: &Diagram| {
            let domain = m.objects.get(&d.scope).map(|o| &o.domain);
            let group = d.group.as_ref().and_then(|g| m.diagram_groups.get(g)).map(|g| plain_name(&g.name)).unwrap_or_default();
            only.as_ref().is_none_or(|w| domain == Some(w))
                && (plain_name(&d.name).contains(&words) || plain_name(&d.description).contains(&words) || group.contains(&words))
        };
        // places in the order of the tree
        let mut scopes: Vec<Arc<Object>> = vec![];
        let mut domains: Vec<_> = m.domains.values().filter(|d| only.as_ref().is_none_or(|w| *w == d.id)).collect();
        domains.sort_by(|a, b| a.order.total_cmp(&b.order).then_with(|| a.name.cmp(&b.name)));
        for d in domains {
            fn down(m: &Model, g: &Graph, id: &str, out: &mut Vec<Arc<Object>>) {
                out.extend(m.objects.get(id).cloned());
                g.children(id).iter().for_each(|c| down(m, g, c, out));
            }
            down(&m, &g, &d.root, &mut scopes);
        }
        if only.is_none() {
            // as if it was a domain, though there's no such object
            let l = &m.landscape;
            scopes.insert(0, Arc::new(Object { id: l.id.clone(), name: l.name.clone(), kind: crate::architecture::ObjectKind::Root, ..Default::default() }));
        }
        let title = |o: &Arc<Object>| if o.id == m.landscape.id { t("arch.whole_landscape", "The whole landscape").to_string() } else { parent_name(&m, o) };
        let started = Instant::now();
        let mut some = false;
        // in one list, each says where it is and why it's there
        let mut flat: Vec<(Arc<Diagram>, String)> = vec![];
        if sort.is_flat() {
            some = m.diagrams.values().any(|d| fits(d));
            flat = self.flat_list(&m, m.diagrams.values().filter(|d| fits(d)).cloned().collect(), sort);
            scopes.clear();
        }
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
                for (d, about) in &flat {
                    if let Some(w) = self.diagram_card_with(ui, &m, d, false, false, &started, Some(about)) {
                        wanted = Some(w);
                    }
                }
            });
            for scope in &scopes {
                let all: Vec<Arc<Diagram>> = g.diagrams(&scope.id).iter().map(|d| m.diagrams[d].clone()).filter(|d| fits(d)).collect();
                let mut groups: Vec<&Arc<DiagramGroup>> = m.diagram_groups.values().filter(|x| x.scope == scope.id).collect();
                groups.sort_by(|a, b| a.order.total_cmp(&b.order).then_with(|| a.name.cmp(&b.name)));
                let empty = |x: &DiagramGroup| !all.iter().any(|d| d.group.as_ref() == Some(&x.id));
                groups.retain(|x| words.is_empty() || !empty(x) || plain_name(&x.name).contains(&words));
                if all.is_empty() && groups.is_empty() {
                    continue;
                }
                some = true;
                ui.horizontal(|ui| {
                    ui.label(RichText::new(visual(&title(scope))).size(15.0).strong());
                    if !self.view {
                        let of = |s: &str| format!("{s} ({})", visual(&title(scope)));
                        if icon_button(ui, icons::PLUS, &of(t("arch.new_diagram", "New diagram…")), false, true, 24.0, "").clicked() {
                            wanted = Some(Wanted::New(scope.id.clone()));
                        }
                        if icon_button(ui, icons::FOLDER, &of(t("arch.new_group", "New group")), false, true, 24.0, "").clicked() {
                            wanted = Some(Wanted::NewGroup(scope.id.clone(), None));
                        }
                    }
                });
                let first = g.inside(&m, &scope.id).first().cloned();
                for group in std::iter::once(None).chain(groups.into_iter().map(Some)) {
                    let mut part: Vec<&Arc<Diagram>> = all.iter().filter(|d| d.group.as_ref() == group.map(|g| &g.id)).collect();
                    match sort {
                        Sort::Order => {}
                        Sort::Name => part.sort_by_cached_key(|d| plain_name(&d.name)),
                        Sort::Changed => part.sort_by_key(|d| -d.updated),
                        _ => {}
                    }
                    if let Some(x) = group {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                            icons::paint(ui.painter(), r, icons::FOLDER, ui.visuals().weak_text_color(), 1.2);
                            ui.label(RichText::new(visual(&x.name)).size(13.0));
                            if !self.view {
                                let name = |s: &'static str, k| fill(k, s, &[("name", &x.name)]);
                                if icon_button(ui, icons::PENCIL, &name("Rename the group {name}", "arch.rename_group"), false, true, 22.0, "").clicked() {
                                    wanted = Some(Wanted::RenameGroup(x.id.clone()));
                                }
                                if icon_button(ui, icons::DELETE, &name("Delete the group {name}", "arch.delete_group"), false, true, 22.0, "").clicked() {
                                    wanted = Some(Wanted::Delete(Kind::DiagramGroup, x.id.clone()));
                                }
                            }
                        });
                        if part.is_empty() {
                            ui.label(RichText::new(t("arch.empty_group", "Nothing in here yet")).size(12.0).weak());
                        }
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
                        for d in part {
                            if let Some(w) = self.diagram_card(ui, &m, d, first.as_ref() == Some(&d.id), sort == Sort::Order, &started) {
                                wanted = Some(w);
                            }
                        }
                    });
                    ui.add_space(8.0);
                }
                ui.add_space(6.0);
            }
            if !some {
                ui.label(RichText::new(t("search.noMatch", "No matches found...")).weak());
            }
        });
        if ui.input(|i| !i.pointer.any_down()) {
            self.architecture.diagrams.held = None;
        }
        if let Some(w) = wanted {
            self.do_with_diagrams(&m, &g, w);
        }
    }

    /// Diagrams in one order, wherever they are, with what that goes by.
    fn flat_list(&mut self, m: &Model, mut all: Vec<Arc<Diagram>>, sort: Sort) -> Vec<(Arc<Diagram>, String)> {
        let ids: Vec<Id> = all.iter().map(|d| d.id.clone()).collect();
        let (people, often) = (self.people_at(), if matches!(sort, Sort::Opened | Sort::Edits) { self.how_often(&ids) } else { HashMap::new() });
        let count = |d: &Diagram| {
            let o = often.get(&d.id).copied().unwrap_or_default();
            match sort {
                Sort::People => people.get(&d.id).map_or(0, |l| l.len()) as i64,
                Sort::Opened => i64::from(o.opened),
                Sort::Edits => i64::from(o.changed),
                _ => -(d.level as i64),
            }
        };
        all.sort_by_cached_key(|d| (std::cmp::Reverse(count(d)), plain_name(&d.name), d.id.clone()));
        let about = |d: &Diagram| {
            let n = count(d).to_string();
            match sort {
                Sort::People => match super::worked::names_of(people.get(&d.id)) {
                    l if l.is_empty() => fill("arch.n_people", "People: {n}", &[("n", &n)]),
                    l => fill("arch.by_people", "By {names}", &[("names", &l)]),
                },
                Sort::Opened => fill("arch.opened_times", "Opened: {count}", &[("count", &n)]),
                Sort::Edits => fill("arch.changed_times", "Changed: {count}", &[("count", &n)]),
                _ => m.scope_name(&d.scope),
            }
        };
        all.into_iter().map(|d| { let a = about(&d); (d, a) }).collect()
    }

    pub(super) fn diagram_card(&mut self, ui: &mut Ui, m: &Model, d: &Arc<Diagram>, first: bool, movable: bool, started: &Instant) -> Option<Wanted> {
        self.diagram_card_with(ui, m, d, first, movable, started, None)
    }

    /// The same, with something to say about it in place of when it was changed.
    #[allow(clippy::too_many_arguments)]
    fn diagram_card_with(&mut self, ui: &mut Ui, m: &Model, d: &Arc<Diagram>, first: bool, movable: bool, started: &Instant, about: Option<&str>) -> Option<Wanted> {
        let size = vec2(218.0, 204.0);
        let (r, resp) = ui.allocate_exact_size(size, Sense::click_and_drag());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, about.map_or(d.name.clone(), |a| format!("{}, {a}", d.name))));
        let mut out = None;
        let v = ui.visuals().clone();
        let held = self.architecture.diagrams.held.clone();
        // pins are in an order of their own
        let pinned_page = self.page() == Some(super::Page::Overview);
        if movable && !self.view && resp.drag_started() {
            self.architecture.diagrams.held = Some(d.id.clone());
        }
        let below = ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| r.contains(p));
        let target = held.as_ref().filter(|h| **h != d.id && below && (pinned_page || m.diagrams.get(*h).is_some_and(|h| h.scope == d.scope)));
        let line = if target.is_some() || resp.hovered() { egui::Stroke::new(1.5, accent(v.dark_mode)) } else { v.window_stroke };
        ui.painter().rect(r, 8.0, v.extreme_bg_color, line, egui::StrokeKind::Inside);
        if let Some(h) = target
            && ui.input(|i| i.pointer.any_released())
        {
            out = Some(Wanted::Before(h.clone(), d.id.clone()));
        }
        let picture = Rect::from_min_size(r.min + vec2(6.0, 6.0), vec2(size.x - 12.0, 118.0));
        self.diagram_picture(ui, d, picture, started);
        let text = |s: String, size: f32, color: Color32, y: f32, width: f32| {
            let mut job = egui::text::LayoutJob::simple_singleline(s, FontId::proportional(size), color);
            job.wrap = egui::text::TextWrapping::truncate_at_width(width);
            let g = ui.painter().layout_job(job);
            ui.painter().galley(pos2(r.left() + 10.0, r.top() + y), g, color);
        };
        let weak = v.weak_text_color();
        text(visual(&d.name), 14.0, v.text_color(), 130.0, size.x - 50.0);
        let kind = match d.environment.as_ref().map(|e| m.place_name(e)) {
            Some(e) => format!("{}, {e}", level_word(d.level)),
            None => level_word(d.level).to_string(),
        };
        let line = if about.is_some() { format!("{kind} · {}", m.scope_name(&d.scope)) } else if d.description.trim().is_empty() { kind } else { d.description.replace('\n', " ") };
        text(visual(&line), 12.0, weak, 151.0, size.x - 20.0);
        let changed = std::time::UNIX_EPOCH + std::time::Duration::from_millis(d.updated.max(d.created).max(0) as u64);
        let changed = fill("arch.changed", "Changed {when}", &[("when", &crate::home::day(changed))]);
        text(about.map_or(changed, visual), 12.0, weak, 172.0, if about.is_some() { size.x - 20.0 } else { 130.0 });
        if first {
            let s = t("arch.opens_first", "Opens first");
            let g = ui.painter().layout_no_wrap(s.into(), FontId::proportional(11.0), accent(v.dark_mode));
            ui.painter().galley(pos2(r.right() - 10.0 - g.size().x, r.top() + 173.0), g, Color32::PLACEHOLDER);
        }
        let more = Rect::from_center_size(pos2(r.right() - 20.0, r.top() + 140.0), vec2(26.0, 26.0));
        let star = Rect::from_center_size(pos2(r.right() - 20.0, r.top() + 20.0), vec2(26.0, 26.0));
        // it's always made, or what comes after it would be something else to egui while it's not there
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(star).id_salt((&d.id, "pin")));
        if resp.contains_pointer() || self.is_pinned(&d.id) {
            self.pin_button(&mut child, &d.id, &d.name);
        }
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(more).id_salt(&d.id));
        let b = icon_button(&mut child, icons::MORE, &fill("arch.more_about", "More for {name}", &[("name", &d.name)]), false, true, 26.0, "");
        let (pinned, may_pin) = (self.is_pinned(&d.id), self.may_pin());
        let mut menu = |ui: &mut Ui| {
            ui.set_width(210.0);
            if item(ui, t("arch.open", "Open"), "") {
                out = Some(Wanted::Open(d.id.clone()));
            }
            if item(ui, t("arch.open_in_tab", "Open in a new tab"), "") {
                out = Some(Wanted::Tab(d.id.clone()));
            }
            if may_pin && item(ui, if pinned { t("arch.unpin_it", "Unpin from the overview") } else { t("arch.pin_it", "Pin to the overview") }, "") {
                out = Some(Wanted::Pin(d.id.clone()));
            }
            if self.view {
                return;
            }
            ui.separator();
            if item(ui, t("arch.name_and_description", "Name and description…"), "") {
                out = Some(Wanted::Details(d.id.clone()));
            }
            if item(ui, t("arch.duplicate", "Duplicate"), "") {
                out = Some(Wanted::Copy(d.id.clone()));
            }
            if item(ui, t("arch.move_diagram", "Move to…"), "") {
                out = Some(Wanted::Move(d.id.clone()));
            }
            if item(ui, t("arch.earlier", "Move forward"), "") {
                out = Some(Wanted::Shift(d.id.clone(), true));
            }
            if item(ui, t("arch.later", "Move back"), "") {
                out = Some(Wanted::Shift(d.id.clone(), false));
            }
            ui.separator();
            for g in m.diagram_groups.values().filter(|g| g.scope == d.scope) {
                let on = d.group.as_ref() == Some(&g.id);
                if ui.selectable_label(on, visual(&g.name)).clicked() {
                    out = Some(Wanted::Group(d.id.clone(), (!on).then(|| g.id.clone())));
                    ui.close();
                }
            }
            if item(ui, t("arch.group_of_new", "Put in a new group…"), "") {
                out = Some(Wanted::NewGroup(d.scope.clone(), Some(d.id.clone())));
            }
            ui.separator();
            if danger_item(ui, t("arch.delete_more", "Delete…")) {
                out = Some(Wanted::Delete(Kind::Diagram, d.id.clone()));
            }
        };
        egui::Popup::menu(&b).show(&mut menu);
        resp.context_menu(&mut menu);
        if resp.clicked() {
            out = Some(if ui.input(|i| i.modifiers.command) { Wanted::Tab(d.id.clone()) } else { Wanted::Open(d.id.clone()) });
        } else if resp.middle_clicked() {
            out = Some(Wanted::Tab(d.id.clone()));
        }
        out
    }

    /// What was opened and what was changed last, to go there from the menu on a diagram. Gives the one that was chosen.
    pub(super) fn last_diagrams(&mut self, ui: &mut Ui, here: &str) -> Option<Id> {
        /// More than this is what the overview is for.
        const MOST: usize = 8;
        let m = self.session()?.model().clone();
        let place = |d: &Diagram| if d.scope == m.landscape.id { m.landscape.name.clone() } else { m.scope_name(&d.scope) };
        let u = self.usage();
        let opened: Vec<_> = u.opened.last().iter().filter_map(|(id, at)| Some((m.diagrams.get(id)?.clone(), *at))).filter(|d| d.0.id != here).take(MOST).collect();
        // whoever changed them
        let mut changed: Vec<_> = m.diagrams.values().filter(|d| d.id != here).map(|d| (d.clone(), d.updated.max(d.created))).collect();
        changed.sort_by_key(|d| std::cmp::Reverse(d.1));
        changed.truncate(MOST);
        let mut out = None;
        ui.separator();
        for (title, all) in [(t("arch.last_opened", "Opened last"), opened), (t("arch.last_changed", "Changed last"), changed)] {
            ui.menu_button(title, |ui| {
                ui.set_min_width(240.0);
                if all.is_empty() {
                    ui.label(RichText::new(t("arch.no_others", "No others yet")).weak());
                }
                for (d, at) in &all {
                    let about = format!("{} · {}", place(d), super::overview::ago(*at));
                    let b = egui::Button::selectable(false, visual(&d.name)).right_text(RichText::new(visual(&about)).size(11.5).weak());
                    if ui.add(b).clicked() {
                        out = Some(d.id.clone());
                        ui.close();
                    }
                }
            });
        }
        ui.separator();
        out
    }

    /// When a diagram was changed last, and by whom if that's known.
    pub(super) fn last_changed(&self, d: &Diagram) -> String {
        let when = super::overview::ago(d.updated.max(d.created));
        let journal = self.session().map(|s| &s.project().journal[..]).unwrap_or_default();
        let by = crate::architecture::history::of(journal, Kind::Diagram, &d.id).first().map(|e| e.author.clone()).filter(|a| !a.is_empty());
        match by {
            Some(who) => fill("arch.changed_by", "Changed {when} by {who}", &[("when", &when), ("who", &who)]),
            None => fill("arch.changed", "Changed {when}", &[("when", &when)]),
        }
    }

    /// What can be done with the diagram in front as a whole. Its card has the same.
    pub(super) fn own_entries(&mut self, ui: &mut Ui, d: &Diagram) {
        let id = || d.id.clone();
        let mut wanted = None;
        if item(ui, t("arch.name_and_description", "Name and description…"), "") {
            wanted = Some(Wanted::Details(id()));
        }
        if item(ui, t("arch.duplicate", "Duplicate"), "") {
            wanted = Some(Wanted::Copy(id()));
        }
        if item(ui, t("arch.move_diagram", "Move to…"), "") {
            wanted = Some(Wanted::Move(id()));
        }
        if let (Some(w), Some((m, g))) = (wanted, self.session().map(|s| (s.model().clone(), s.graph().clone()))) {
            self.do_with_diagrams(&m, &g, w);
        }
    }

    /// A small picture of a diagram. They're made one after the other, as there's time.
    pub(super) fn diagram_picture(&mut self, ui: &Ui, d: &Diagram, r: Rect, started: &Instant) {
        let Some((key, s)) = self.arch.as_ref().map(|v| v.project).zip(self.session()) else { return };
        // there can be hundreds of others above and below
        if !ui.is_rect_visible(r) {
            return;
        }
        let look = (key, s.state(), self.prefs.dark);
        let old = self.architecture.diagrams.pictures.get(&d.id);
        if old.is_none_or(|o| o.0 != look) {
            if started.elapsed().as_millis() > 10 {
                ui.ctx().request_repaint();
            } else {
                let scene = view::project(s.model(), d, &s.project().files);
                let images = raster::Images::default();
                let cx = raster::Context { dark: self.prefs.dark, canvas: scene.background(), files: &scene.files, images: &images };
                let b = raster::drawn_bounds(&scene.elements, &cx);
                let fits = (r.width() as f64 / b.width().max(1.0)).min(r.height() as f64 / b.height().max(1.0)).min(0.6);
                let pm = (!b.is_empty()).then(|| raster::render_scene(&scene.elements, b, fits * ui.ctx().pixels_per_point() as f64, None, &cx)).flatten();
                let texture = pm.map(|pm| {
                    let image = egui::ColorImage::from_rgba_premultiplied([pm.width() as usize, pm.height() as usize], pm.data());
                    ui.ctx().load_texture("diagram", image, egui::TextureOptions::LINEAR)
                });
                // those that were scrolled past are made again when they're needed
                if self.architecture.diagrams.pictures.len() >= MOST_PICTURES {
                    self.architecture.diagrams.pictures.clear();
                }
                self.architecture.diagrams.pictures.insert(d.id.clone(), (look, texture));
            }
        }
        let paper = crate::color::resolve(d.background.as_deref().unwrap_or("#ffffff"), self.prefs.dark);
        ui.painter().rect_filled(r, 5.0, Color32::from_rgb(paper.0, paper.1, paper.2));
        if let Some((_, Some(p))) = self.architecture.diagrams.pictures.get(&d.id) {
            let size = p.resolution_vec2() / ui.ctx().pixels_per_point();
            let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            ui.painter().image(p.id(), Rect::from_center_size(r.center(), size), whole, Color32::WHITE);
        }
    }

    pub(super) fn do_with_diagrams(&mut self, m: &Model, g: &Graph, w: Wanted) {
        let patch = |kind: Kind, id: &str, f: Value| Command::Patch { kind, id: id.into(), fields: fields(f) };
        let name = |id: &str| m.name_of(Kind::Diagram, id);
        match w {
            Wanted::Open(id) => self.show_diagram(&id),
            Wanted::Tab(id) => self.show_diagram_in_tab(&id),
            Wanted::Pin(id) => self.toggle_pin(&id),
            Wanted::New(scope) => {
                if scope == m.landscape.id {
                    self.ask_landscape_diagram();
                } else if let Some((o, level)) = m.objects.get(&scope).zip(m.usual_level(&scope)) {
                    self.ask_new_diagram(o, level);
                }
            }
            Wanted::Details(id) => self.ask_details(Kind::Diagram, &id),
            Wanted::RenameGroup(id) => self.ask_details(Kind::DiagramGroup, &id),
            Wanted::Copy(id) => {
                let d = copy_of(m, &m.diagrams[&id], &mut new_id);
                // its flows are told on the copy as well
                let own = m.flows.values().filter(|f| f.diagram == id);
                let flows: Vec<_> = own.map(|f| crate::architecture::Flow { diagram: d.id.clone(), ..crate::architecture::flows::copy(m, f, &f.name) }).collect();
                let mut commands = vec![Command::Put { record: Record::Diagram(Arc::new(d)) }];
                commands.extend(flows.into_iter().map(|f| Command::Put { record: Record::Flow(Arc::new(f)) }));
                self.carry_out(&format!("Duplicate {}", name(&id)), commands);
            }
            Wanted::Move(id) => {
                let title = fill("arch.move_diagram_of", "Move the diagram {name}", &[("name", &name(&id))]);
                let flows = m.flows.values().filter(|f| f.diagram == id).count();
                let mut facts = vec![];
                if flows > 0 {
                    facts.push(fill("arch.flows_go_along", "Its flows go along: {count}", &[("count", &flows.to_string())]));
                }
                let choice = Some(Choice::Diagram(id.clone(), None));
                self.ask_plan(Asked { title, label: format!("Move {}", name(&id)), facts, plan: Plan::default(), choice }, true);
            }
            Wanted::Shift(id, forward) => {
                let d = &m.diagrams[&id];
                // among those it's shown with
                let all: Vec<&Id> = g.diagrams(&d.scope).iter().filter(|i| m.diagrams[*i].group == d.group).collect();
                let at = all.iter().position(|i| **i == id).unwrap_or(0);
                let before = if forward { all.get(at.wrapping_sub(1)).copied() } else { all.get(at + 2).copied() };
                if forward && before.is_none() || !forward && at + 1 >= all.len() {
                    return;
                }
                self.carry_out(&format!("Reorder {}", name(&id)), reordered(m, g, &id, before.map(|b| b.as_str())));
            }
            Wanted::Before(id, before) => {
                let mut c = reordered(m, g, &id, Some(&before));
                // it's shown with the others then
                if m.diagrams[&id].group != m.diagrams[&before].group {
                    c.push(patch(Kind::Diagram, &id, json!({ "group": m.diagrams[&before].group })));
                }
                self.carry_out(&format!("Reorder {}", name(&id)), c);
            }
            Wanted::Group(id, to) => {
                self.carry_out(&format!("Group {}", name(&id)), vec![patch(Kind::Diagram, &id, json!({ "group": to }))]);
            }
            Wanted::NewGroup(scope, with) => {
                self.settle();
                self.dialog = Some(Dialog::Architecture(ArchitectureDialog::NewGroup { scope, with, name: String::new(), fresh: true, problem: None }));
            }
            Wanted::Delete(kind, id) => self.ask_delete(kind, &id),
        }
    }

    /// Asks for the name and the description of something.
    pub(super) fn ask_details(&mut self, kind: Kind, id: &str) {
        self.settle();
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let about = match m.get(kind, id) {
            Some(Record::Diagram(d)) => Some(d.description.clone()),
            Some(Record::Domain(d)) => Some(d.description.clone()),
            Some(Record::Landscape(d)) => Some(d.description.clone()),
            _ => None,
        };
        let d = ArchitectureDialog::Details { kind, id: id.into(), name: m.name_of(kind, id), description: about, fresh: true, problem: None };
        self.dialog = Some(Dialog::Architecture(d));
    }

    /// Where going into an object leads from this diagram.
    pub(super) fn landing_section(&mut self, ui: &mut Ui, object: &str) {
        let (Some(s), Some(d)) = (self.session(), self.diagram()) else { return };
        let (m, inside) = (s.model().clone(), s.graph().inside(s.model(), object).to_vec());
        let Some(first) = inside.first() else { return };
        let label = t("arch.leads_to", "Going into it opens");
        ui.add_space(3.0);
        ui.label(RichText::new(label).size(12.0));
        // one that's gone counts as none
        let now = d.landings.get(object).filter(|l| inside.contains(l));
        let usual = fill("arch.the_first", "{name} (the first)", &[("name", &m.name_of(Kind::Diagram, first))]);
        let all: Vec<(Id, String)> = inside.iter().map(|i| (i.clone(), m.name_of(Kind::Diagram, i))).collect();
        let to = match search_pick(ui, "landing", label, now, &usual, all, false) {
            Some(Picked::One(i)) => json!(i),
            Some(Picked::Nothing) => Value::Null,
            _ => return,
        };
        self.lead_to(object, to);
    }
}
