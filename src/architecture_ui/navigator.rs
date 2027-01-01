//! The panel with the whole model: its domains, what's in them, and the diagrams of each.

use super::Carried;
use crate::app::App;
use crate::architecture::{Command, Graph, Id, Kind, Level, ObjectKind, plain_name};
use crate::icons;
use crate::lang::{t, visual};
use crate::ui::{Naming, danger_item, icon_button, item, search_box};
use egui::{FontId, Rect, RichText, Sense, Ui, pos2, vec2};
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

#[derive(Default)]
pub struct Navigator {
    pub open: bool,
    search: String,
    /// Whether the search gets the keyboard next.
    focus: bool,
    /// What's folded. The others show what's in them.
    folded: HashSet<Id>,
    /// Environments of which that's shown.
    unfolded: HashSet<Id>,
    /// How often something was folded or unfolded, to notice it.
    folds: u64,
    lines: Option<(Known, Rc<Vec<Line>>)>,
    naming: Option<(Kind, Naming)>,
}

impl Navigator {
    pub(super) fn is_typing(&self) -> bool {
        self.naming.is_some()
    }
}

/// What the lines were worked out for: the graph, which is another one after each change, what's searched for, the domain that's
/// chosen, and what's folded.
struct Known(Arc<Graph>, String, Option<Id>, u64);

/// A line of the tree.
struct Line {
    kind: Kind,
    id: Id,
    name: String,
    icon: &'static str,
    depth: usize,
    /// Whether there's something in it, and whether that's shown.
    folds: Option<bool>,
    object: Option<ObjectKind>,
}

enum Wanted {
    Open(Id),
    OpenInTab(Id),
    Show(Id),
    Rename(Kind, Id, String),
    NewDiagram(Id),
    Delete(Kind, Id),
}

/// How many pages are listed if somebody wants only some.
const FEW: usize = 7;

impl App {
    /// Opens the panel with the keyboard in its search.
    pub fn search_model(&mut self) {
        self.open_side(Some(crate::side::Side::Model));
        let n = &mut self.architecture.navigator;
        n.search.clear();
        n.focus = true;
    }

    /// The lines to show. In a large model it takes too long to work them out for each frame.
    fn tree(&mut self) -> Rc<Vec<Line>> {
        let Some(g) = self.session().map(|s| s.graph().clone()) else { return Rc::default() };
        let (only, n) = (self.chosen_domain(), &self.architecture.navigator);
        if let Some((k, lines)) = &n.lines
            && Arc::ptr_eq(&k.0, &g)
            && (&k.1, &k.2, k.3) == (&n.search, &only, n.folds)
        {
            return lines.clone();
        }
        let known = Known(g, n.search.clone(), only, n.folds);
        let lines = Rc::new(self.all_lines());
        self.architecture.navigator.lines = Some((known, lines.clone()));
        lines
    }

    fn all_lines(&self) -> Vec<Line> {
        let Some(s) = self.session() else { return vec![] };
        let (m, g) = (s.model(), s.graph());
        let n = &self.architecture.navigator;
        let wanted = plain_name(&n.search);
        let mut out = vec![];
        let only = self.chosen_domain();
        // the whole landscape first
        for d in g.diagrams(&m.landscape.id).iter().filter(|_| only.is_none()) {
            out.push(Line { kind: Kind::Diagram, id: d.clone(), name: m.diagrams[d].name.clone(), icon: icons::MAP, depth: 0, folds: None, object: None });
        }
        let mut domains: Vec<_> = m.domains.values().filter(|d| only.as_ref().is_none_or(|o| *o == d.id)).collect();
        domains.sort_by(|a, b| a.order.total_cmp(&b.order).then_with(|| a.name.cmp(&b.name)));
        for d in domains {
            let some = !g.children(&d.root).is_empty() || !g.diagrams(&d.root).is_empty();
            let open = !n.folded.contains(&d.id) || !wanted.is_empty();
            out.push(Line { kind: Kind::Domain, id: d.id.clone(), name: d.name.clone(), icon: icons::FOLDER, depth: 0, folds: some.then_some(open), object: None });
            if open {
                self.branch(&d.root, 1, &mut out);
            }
        }
        for e in m.environments_in_order().into_iter().filter(|_| only.is_none()) {
            let some = !g.children(&e.id).is_empty();
            // what runs where is a lot to see for somebody who looks for an app, so it's folded at first
            let open = n.unfolded.contains(&e.id) || !wanted.is_empty();
            out.push(Line { kind: Kind::Environment, id: e.id.clone(), name: e.name.clone(), icon: super::environments::RUNS, depth: 0, folds: some.then_some(open), object: None });
            if open {
                self.branch(&e.id, 1, &mut out);
            }
        }
        if !wanted.is_empty() {
            // what fits, with what it's in
            let mut keep = vec![false; out.len()];
            for i in 0..out.len() {
                if plain_name(&out[i].name).contains(&wanted) {
                    let mut depth = out[i].depth + 1;
                    for j in (0..=i).rev() {
                        if out[j].depth < depth {
                            (keep[j], depth) = (true, out[j].depth);
                        }
                    }
                }
            }
            let mut k = keep.into_iter();
            out.retain(|_| k.next() == Some(true));
        }
        out
    }

    fn branch(&self, scope: &str, depth: usize, out: &mut Vec<Line>) {
        let Some(s) = self.session() else { return };
        let (m, g) = (s.model(), s.graph());
        let n = &self.architecture.navigator;
        for d in g.diagrams(scope) {
            let x = &m.diagrams[d];
            let icon = if x.level == Level::Deployment { super::environments::RUNS } else { icons::DIAGRAM };
            // several can have the same name, each for another environment
            let name = match x.environment.as_ref().map(|e| m.place_name(e)) {
                Some(e) if !plain_name(&x.name).contains(&plain_name(&e)) => format!("{} ({e})", x.name),
                _ => x.name.clone(),
            };
            out.push(Line { kind: Kind::Diagram, id: d.clone(), name, icon, depth, folds: None, object: None });
        }
        let mut inside: Vec<_> = g.children(scope).iter().map(|c| &m.objects[c]).collect();
        inside.sort_by_cached_key(|o| (o.kind, plain_name(&o.name), o.id.clone()));
        for o in inside {
            let some = !g.children(&o.id).is_empty() || !g.diagrams(&o.id).is_empty();
            let open = !n.folded.contains(&o.id) || !n.search.trim().is_empty();
            let line = Line { kind: Kind::Object, id: o.id.clone(), name: o.name.clone(), icon: super::shown_icon(m, o), depth, folds: some.then_some(open), object: Some(o.kind) };
            out.push(line);
            if some && open {
                self.branch(&o.id, depth + 1, out);
            }
        }
    }

    pub(crate) fn navigator_panel(&mut self, ui: &mut Ui) {
        let Some(landscape) = self.session().map(|s| s.model().landscape.clone()) else { return };
        let width = ui.available_width();
        ui.spacing_mut().item_spacing = vec2(4.0, 6.0);
        let renaming = |n: &Navigator, id: &str| n.naming.as_ref().is_some_and(|n| n.1.id == id);
        let mut named = None;
        ui.horizontal(|ui| {
            let (r, resp) = ui.allocate_exact_size(vec2(width - 98.0, 28.0), Sense::click());
            if renaming(&self.architecture.navigator, &landscape.id) {
                named = self.architecture.navigator.naming.as_mut().and_then(|n| n.1.show(ui, r, 15.0));
            } else {
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &landscape.name));
                let mut job = egui::text::LayoutJob::simple_singleline(visual(&landscape.name), FontId::proportional(16.0), ui.visuals().text_color());
                job.wrap = egui::text::TextWrapping::truncate_at_width(r.width());
                let text = ui.painter().layout_job(job);
                ui.painter().galley(pos2(r.left(), r.center().y - text.size().y / 2.0), text, ui.visuals().text_color());
                if resp.on_hover_text(t("arch.double_click_rename", "Double-click to rename")).double_clicked() && !self.view {
                    self.rename_in_tree(Kind::Landscape, &landscape.id, &landscape.name);
                }
            }
            if !self.view {
                if icon_button(ui, icons::PENCIL, t("arch.rename_landscape", "Rename landscape"), false, true, 28.0, "").clicked() {
                    self.rename_in_tree(Kind::Landscape, &landscape.id, &landscape.name);
                }
                if icon_button(ui, icons::PLUS, t("arch.new_domain", "New domain"), false, true, 28.0, "").clicked() {
                    self.ask_new_domain();
                }
            }
            self.landscape_menu(ui);
        });
        self.shared_line(ui);
        self.state_pick(ui);
        self.assist_waiting(ui);
        self.page_list(ui);
        let search = search_box(ui, &mut self.architecture.navigator.search, t("arch.search_model", "Search the model..."), width);
        if std::mem::take(&mut self.architecture.navigator.focus) {
            search.request_focus();
        }
        self.domain_pick(ui, "domain of the tree");
        let lines = self.tree();
        // the first that fits is shown with Enter
        if search.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            let wanted = plain_name(&self.architecture.navigator.search);
            let fits = lines.iter().filter(|l| l.kind != Kind::Domain && !wanted.is_empty());
            let hit = fits.filter_map(|l| Some((super::choose::rank(&plain_name(&l.name), &wanted)?, l))).min_by_key(|l| l.0).map(|l| l.1);
            match hit.map(|l| (l.kind, l.id.clone())) {
                Some((Kind::Object, id)) => {
                    if !self.show_where(Kind::Object, &id, None) {
                        self.tell(t("arch.on_none", "That isn't on any diagram"));
                    }
                }
                Some((Kind::Environment, id)) => self.show_environments(Some(&id)),
                Some((_, id)) => self.show_diagram(&id),
                None => {}
            }
        }
        let here = self.arch.as_ref().and_then(|v| v.diagram.clone());
        let on: HashSet<Id> = self.diagram().map(|d| d.placements.values().map(|p| p.object.clone()).collect()).unwrap_or_default();
        let chosen = self.selected_object().map(|o| o.id.clone());
        let mut wanted = None;
        // the first steps are below it
        let below = if self.prefs.skip_first_steps { 0.0 } else { 152.0 };
        let height = (ui.available_height() - below).max(120.0);
        ui.spacing_mut().item_spacing.y = 1.0;
        egui::ScrollArea::vertical().auto_shrink(false).max_height(height).show_rows(ui, 26.0, lines.len(), |ui, seen| {
            for l in &lines[seen] {
                let width = ui.available_width();
                let (r, resp) = ui.allocate_exact_size(vec2(width, 26.0), Sense::click_and_drag());
                let x = r.left() + l.depth as f32 * 14.0;
                if renaming(&self.architecture.navigator, &l.id) {
                    let r = r.with_min_x(x + 34.0);
                    named = self.architecture.navigator.naming.as_mut().and_then(|n| n.1.show(ui, r, 13.0)).or(named.take());
                    continue;
                }
                let lit = here.as_ref() == Some(&l.id) || chosen.as_ref() == Some(&l.id);
                resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, lit, &l.name));
                let v = ui.visuals().clone();
                if lit || resp.hovered() {
                    ui.painter().rect_filled(r, 6.0, if lit { v.widgets.active.bg_fill } else { v.widgets.inactive.bg_fill });
                }
                if let Some(open) = l.folds {
                    let at = Rect::from_center_size(pos2(x + 8.0, r.center().y), vec2(14.0, 14.0));
                    let fold = ui.interact(at.expand(3.0), resp.id.with("fold"), Sense::click());
                    icons::paint(ui.painter(), at, if open { icons::DOWN } else { icons::CHEVRON }, v.weak_text_color(), 1.3);
                    if fold.clicked() {
                        let n = &mut self.architecture.navigator;
                        let f = if l.kind == Kind::Environment { &mut n.unfolded } else { &mut n.folded };
                        if !f.remove(&l.id) {
                            f.insert(l.id.clone());
                        }
                        self.architecture.navigator.folds += 1;
                    }
                }
                let ink = if l.kind == Kind::Diagram { crate::ui::accent(v.dark_mode) } else { v.text_color() };
                icons::paint(ui.painter(), Rect::from_center_size(pos2(x + 24.0, r.center().y), vec2(15.0, 15.0)), l.icon, ink, 1.2);
                let mut job = egui::text::LayoutJob::simple_singleline(visual(&l.name), FontId::proportional(13.0), v.text_color());
                job.wrap = egui::text::TextWrapping::truncate_at_width(r.right() - x - 52.0);
                let text = ui.painter().layout_job(job);
                ui.painter().galley(pos2(x + 36.0, r.center().y - text.size().y / 2.0), text, v.text_color());
                if on.contains(&l.id) {
                    ui.painter().circle_filled(pos2(r.right() - 9.0, r.center().y), 3.0, crate::ui::accent(v.dark_mode));
                }
                let movable = l.object.is_some() && !self.view && here.is_some();
                if movable && resp.drag_started() {
                    self.architecture.carried = Some(Carried::Object(l.id.clone()));
                }
                let new_tab = resp.middle_clicked() || resp.clicked() && ui.input(|i| i.modifiers.command);
                match l.kind {
                    Kind::Diagram if new_tab => wanted = Some(Wanted::OpenInTab(l.id.clone())),
                    Kind::Diagram if resp.clicked() => wanted = Some(Wanted::Open(l.id.clone())),
                    Kind::Environment if resp.clicked() => self.show_environments(Some(&l.id)),
                    Kind::Object if resp.double_clicked() => wanted = Some(Wanted::Show(l.id.clone())),
                    Kind::Object if resp.clicked() && on.contains(&l.id) => {
                        let d = self.diagram();
                        if let Some(p) = d.and_then(|d| d.placements.values().find(|p| p.object == l.id).map(|p| p.id.clone())) {
                            self.point_out(&p);
                        }
                    }
                    _ => {}
                }
                resp.context_menu(|ui| {
                    ui.set_width(200.0);
                    if let Some(w) = self.line_menu(ui, l) {
                        wanted = Some(w);
                    }
                });
            }
            if lines.is_empty() {
                ui.label(RichText::new(t("search.noMatch", "No matches found...")).weak());
            }
        });
        ui.spacing_mut().item_spacing.y = 6.0;
        self.first_steps(ui);
        if let Some(name) = named {
            let n = self.architecture.navigator.naming.take();
            if let (Some((kind, n)), Some(name)) = (n, name) {
                self.rename_record(kind, &n.id, &name);
            }
        }
        match wanted {
            Some(Wanted::Open(id)) => self.show_diagram(&id),
            Some(Wanted::OpenInTab(id)) => self.show_diagram_in_tab(&id),
            Some(Wanted::Show(id)) => self.go_into(&id),
            Some(Wanted::Rename(kind, id, name)) => self.rename_in_tree(kind, &id, &name),
            Some(Wanted::Delete(kind, id)) => self.ask_delete(kind, &id),
            Some(Wanted::NewDiagram(object)) => {
                let o = self.session().and_then(|s| s.model().objects.get(&object).cloned());
                let level = self.session().and_then(|s| s.model().usual_level(&object));
                if let Some((o, level)) = o.zip(level) {
                    self.settle();
                    self.ask_new_diagram(&o, level);
                }
            }
            None => {}
        }
    }

    /// What there is to see of the whole model, two in a row.
    fn page_list(&mut self, ui: &mut Ui) {
        let now = self.page();
        let width = (ui.available_width() - 4.0) / 2.0;
        ui.spacing_mut().item_spacing.y = 1.0;
        let few = self.prefs.fewer_pages;
        // the one that's shown is always there
        let mut all: Vec<Option<super::Page>> = self.pages().into_iter().enumerate().filter(|(i, p)| !few || *i < FEW || now == Some(*p)).map(|p| Some(p.1)).collect();
        // at the end is what has the others be there or not
        all.push(None);
        for pair in all.chunks(2) {
            ui.horizontal(|ui| {
                for p in pair {
                    let (r, resp) = ui.allocate_exact_size(vec2(width, 20.0), Sense::click());
                    let Some(p) = p else {
                        let name = if few { t("arch.all_pages", "All pages") } else { t("arch.fewer_pages", "Fewer pages") };
                        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
                        let v = ui.visuals();
                        if resp.hovered() || resp.has_focus() {
                            ui.painter().rect_filled(r, 6.0, v.widgets.inactive.bg_fill);
                        }
                        let at = Rect::from_center_size(pos2(r.left() + 13.0, r.center().y), vec2(13.0, 13.0));
                        icons::paint(ui.painter(), at, if few { icons::DOWN } else { icons::UP }, v.weak_text_color(), 1.2);
                        ui.painter().text(pos2(r.left() + 26.0, r.center().y), egui::Align2::LEFT_CENTER, visual(name), FontId::proportional(13.0), v.weak_text_color());
                        if resp.clicked() {
                            self.prefs.fewer_pages = !few;
                            self.save_preferences();
                        }
                        continue;
                    };
                    let on = now == Some(*p);
                    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, p.name()));
                    let v = ui.visuals();
                    if on || resp.hovered() {
                        ui.painter().rect_filled(r, 6.0, if on { v.widgets.active.bg_fill } else { v.widgets.inactive.bg_fill });
                    }
                    let at = Rect::from_center_size(pos2(r.left() + 13.0, r.center().y), vec2(15.0, 15.0));
                    icons::paint(ui.painter(), at, p.icon(), v.text_color(), 1.2);
                    let font = FontId::proportional(13.0);
                    ui.painter().text(pos2(r.left() + 26.0, r.center().y), egui::Align2::LEFT_CENTER, visual(p.name()), font, v.text_color());
                    if resp.clicked() {
                        self.turn_to(if on { super::Page::Diagram } else { *p });
                    }
                }
            });
        }
        ui.add_space(4.0);
        ui.spacing_mut().item_spacing.y = 6.0;
    }

    fn line_menu(&mut self, ui: &mut Ui, l: &Line) -> Option<Wanted> {
        let mut out = None;
        let edit = !self.view;
        if l.kind == Kind::Diagram {
            if item(ui, t("arch.open", "Open"), "") {
                out = Some(Wanted::Open(l.id.clone()));
            }
            if item(ui, t("arch.open_in_tab", "Open in a new tab"), "") {
                out = Some(Wanted::OpenInTab(l.id.clone()));
            }
        }
        if l.kind == Kind::Environment {
            if item(ui, t("arch.compare", "Compare environments"), "") {
                self.show_environments(Some(&l.id));
            }
            let m = self.session().map(|s| s.model().clone())?;
            if edit && item(ui, t("arch.rename", "Rename"), "") {
                out = Some(Wanted::Rename(l.kind, l.id.clone(), l.name.clone()));
            }
            if let Some(e) = m.environments.get(&l.id) {
                self.environment_entries(ui, &m, e, &m.environments_in_order());
            }
            return out;
        }
        if matches!(l.kind, Kind::Diagram | Kind::Object) && item(ui, t("arch.documentation", "Documentation…"), "") {
            self.write_about(l.kind, &l.id);
        }
        let scope = match l.kind {
            Kind::Domain => self.session().and_then(|s| Some(s.model().domains.get(&l.id)?.root.clone())),
            Kind::Object if l.object.is_some_and(|k| k.level_inside().is_some()) => Some(l.id.clone()),
            _ => None,
        };
        if let Some(s) = scope.filter(|_| edit)
            && item(ui, t("arch.new_diagram", "New diagram…"), "")
        {
            out = Some(Wanted::NewDiagram(s));
        }
        if edit && l.kind == Kind::Object && item(ui, t("arch.add_to_diagram", "Add to this diagram"), "") {
            self.put_down(Carried::Object(l.id.clone()), self.canvas.view_center());
        }
        if l.kind == Kind::Domain {
            if item(ui, t("arch.its_diagrams", "Its diagrams"), "") {
                self.diagrams_of_domain(&l.id);
            }
            let first = self.session().is_some_and(|s| s.model().landscape.default_domain.as_ref() == Some(&l.id));
            if edit && !first && item(ui, t("arch.make_first", "Show this one first"), "") {
                self.make_default_domain(&l.id);
            }
        }
        if edit && matches!(l.kind, Kind::Domain | Kind::Diagram) && item(ui, t("arch.name_and_description", "Name and description…"), "") {
            self.ask_details(l.kind, &l.id);
        }
        // an instance has the name of what it's of
        if edit && l.object != Some(ObjectKind::Instance) && item(ui, t("arch.rename", "Rename"), "") {
            let name = self.session().map(|s| s.model().name_of(l.kind, &l.id)).unwrap_or_default();
            out = Some(Wanted::Rename(l.kind, l.id.clone(), name));
        }
        if edit && danger_item(ui, t("arch.delete_from_model", "Delete from the model…")) {
            out = Some(Wanted::Delete(l.kind, l.id.clone()));
        }
        out
    }

    fn rename_in_tree(&mut self, kind: Kind, id: &str, name: &str) {
        self.settle();
        self.architecture.navigator.naming = Some((kind, Naming::new(id.into(), name.into())));
    }

    /// Keeps the name that's being typed in the tree.
    pub(crate) fn finish_naming(&mut self) {
        if let Some((kind, n)) = self.architecture.navigator.naming.take() {
            let name = n.typed();
            if !name.is_empty() {
                self.rename_record(kind, &n.id, name);
            }
        }
    }

    /// Gives something another name, everywhere.
    pub fn rename_record(&mut self, kind: Kind, id: &str, name: &str) {
        let Some(s) = self.session() else { return };
        let old = s.model().name_of(kind, id);
        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
        if old != name {
            let f = super::fields(serde_json::json!({ "name": name }));
            self.carry_out(&format!("Rename {old}"), vec![Command::Patch { kind, id: id.into(), fields: f }]);
        }
    }
}
