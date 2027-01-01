//! The page with all objects of the model, also those that are on no diagram.

use super::inspector::{pick, status_word};
use super::knowledge::KnowledgeDialog;
use super::table::{Col, Pressed, Table, arrow, cell, ground, pill};
use super::{ArchitectureDialog, Page, kind_icon, kind_word};
use crate::app::{App, Dialog};
use crate::architecture::inventory::{self, Column, Filter, Gap, List, Row, Sort, Want};
use crate::architecture::view::status_mark;
use crate::architecture::{Graph, Id, Kind, Model, Object, ObjectKind, Status, markdown, technologies};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::ui::{accent, first_button, icon_button, item, search_box};
use egui::{Rect, RichText, Ui, UiBuilder, pos2, vec2};
use std::collections::HashSet;
use std::sync::Arc;

/// How wide the part at the right is, which is about what's chosen.
const PANE: f32 = 268.0;

/// Folds everything, or shows all of it.
const FOLD: &str = "M5 8.5 L10 3.5 L15 8.5 M5 16.5 L10 11.5 L15 16.5";
const UNFOLD: &str = "M5 3.5 L10 8.5 L15 3.5 M5 11.5 L10 16.5 L15 11.5";

#[derive(Default)]
pub struct Objects {
    pub filter: Filter,
    pub table: Table,
    /// What shows all that's in it.
    open: HashSet<Id>,
    /// The same while something is looked for. It starts anew with each search.
    revealed: HashSet<Id>,
    made: Option<Made>,
}

/// The rows, and what they were made for.
struct Made {
    graph: Arc<Graph>,
    filter: Filter,
    sort: Sort,
    rows: Arc<Vec<Row>>,
    /// Those that can be chosen.
    ids: Arc<Vec<Id>>,
    found: usize,
    gaps: Vec<(Gap, usize)>,
}

impl Objects {
    fn unfolded(&mut self) -> &mut HashSet<Id> {
        self.made = None;
        if self.filter.is_open() { &mut self.open } else { &mut self.revealed }
    }

    /// Shows or folds what's in something, and in all that's in it.
    fn toggle_all(&mut self, g: &Graph, id: &str, open: bool) {
        let all: Vec<Id> = g.with_inside(id).into_iter().filter(|o| !g.children(o).is_empty()).collect();
        let set = self.unfolded();
        for o in all {
            if open { set.insert(o) } else { set.remove(&o) };
        }
    }

    fn toggle(&mut self, id: &str) {
        let set = self.unfolded();
        if !set.remove(id) {
            set.insert(id.into());
        }
    }

    /// Makes the rows again if anything they depend on is another one.
    fn refresh(&mut self, m: &Model, g: &Arc<Graph>) {
        self.filter.mend(m);
        if self.made.as_ref().is_some_and(|k| k.filter != self.filter) {
            self.revealed.clear();
        }
        let fresh = |k: &Made| Arc::ptr_eq(&k.graph, g) && k.filter == self.filter && k.sort == self.table.sort;
        if self.made.as_ref().is_some_and(fresh) {
            return;
        }
        self.table.chosen.keep(|id| m.objects.contains_key(id));
        let open = if self.filter.is_open() { &self.open } else { &self.revealed };
        let rows = inventory::object_rows(m, g, &self.filter, self.table.sort, open);
        // an environment is a line in between, as a domain is
        let real = |r: &&Row| m.objects.get(&r.id).is_some_and(|o| o.kind != ObjectKind::Root);
        self.made = Some(Made {
            graph: g.clone(),
            filter: self.filter.clone(),
            sort: self.table.sort,
            ids: Arc::new(rows.iter().filter(real).map(|r| r.id.clone()).collect()),
            found: inventory::count(m, g, Kind::Object, &self.filter),
            gaps: inventory::gaps(m, g, Kind::Object, self.filter.domain.as_ref()),
            rows: Arc::new(rows),
        });
    }

    /// The rows there are, for tests as well.
    pub fn rows(&self) -> &[Row] {
        self.made.as_ref().map_or(&[], |m| &m.rows)
    }

    pub fn gaps(&self) -> &[(Gap, usize)] {
        self.made.as_ref().map_or(&[], |m| &m.gaps)
    }
}

pub(super) fn gap_word(g: Gap) -> &'static str {
    match g {
        Gap::Name => t("arch.gap_name", "No name"),
        Gap::Caption => t("arch.gap_caption", "No caption"),
        Gap::Description => t("arch.gap_description", "No description"),
        Gap::Technology => t("arch.gap_technology", "No technology"),
        Gap::Team => t("arch.gap_team", "No team"),
        Gap::Diagram => t("arch.gap_diagram", "On no diagram"),
        Gap::Inside => t("arch.gap_inside", "No diagram inside"),
    }
}

/// A list to filter with. The first line is for all.
pub(super) fn narrow<T: PartialEq + Clone>(ui: &mut Ui, id: &str, label: &str, now: &mut Option<T>, any: &str, all: Vec<(T, String)>, width: f32) {
    ui.allocate_ui(vec2(width, 24.0), |ui| {
        if now.is_some() {
            tint(ui);
        }
        let all: Vec<(Option<T>, String)> = std::iter::once((None, any.to_string())).chain(all.into_iter().map(|(v, s)| (Some(v), s))).collect();
        if let Some(v) = pick(ui, id, label, now, &all) {
            *now = v;
        }
    });
}

/// Has a filter that does something stand out.
pub(super) fn tint(ui: &mut Ui) {
    let on = ui.visuals().widgets.active.bg_fill;
    let v = ui.visuals_mut();
    (v.widgets.inactive.weak_bg_fill, v.widgets.hovered.weak_bg_fill) = (on, on);
}

pub(super) fn yes_no(yes: &str, no: &str) -> Vec<(bool, String)> {
    vec![(true, yes.into()), (false, no.into())]
}

impl App {
    /// What was looked for in one project is of no use in another.
    pub(super) fn fresh_pages(&mut self) {
        let front = self.arch.as_ref().map(|v| v.project);
        if self.architecture.paged != front {
            let a = &mut self.architecture;
            (a.objects, a.connections, a.tags) = Default::default();
            (a.technologies, a.teams, a.flow_index, a.paged) = (Default::default(), Default::default(), Default::default(), front);
            (a.history, a.drafts, a.decisions) = Default::default();
            (a.radar, a.ownership, a.findings, a.lights) = Default::default();
            (a.contracts, a.channels, a.documents, a.memory) = Default::default();
            a.at_work.chosen = None;
            a.pictures.borrow_mut().clear();
            a.no_pictures.borrow_mut().clear();
        }
    }

    /// The row that the part at the right is about, if it's only one.
    pub(super) fn chosen_row(&self) -> Option<Id> {
        let a = &self.architecture;
        match self.page()? {
            Page::Objects => a.objects.table.chosen.one(),
            Page::Connections => a.connections.table.chosen.one(),
            Page::Tags => a.tags.table.chosen.one(),
            Page::Technologies => a.technologies.table.chosen.one(),
            Page::Teams => a.teams.table.chosen.one(),
            Page::Dependencies => a.dependencies.chosen.as_ref(),
            Page::Viewer => a.viewer.chosen(),
            Page::Contracts => a.contracts.chosen.as_ref(),
            Page::Channels => a.channels.table.chosen.one(),
            Page::Documents => a.documents.chosen.as_ref(),
            _ => None,
        }
        .cloned()
    }

    /// Shows only some rows of a page. The domain stays the one that's chosen.
    pub fn show_rows(&mut self, page: Page, f: Filter) {
        self.turn_to(page);
        let domain = self.chosen_domain();
        let f = Filter { domain, ..f };
        let table = match page {
            Page::Connections => {
                self.architecture.connections.filter = f;
                &mut self.architecture.connections.table
            }
            _ => {
                self.architecture.objects.filter = f;
                &mut self.architecture.objects.table
            }
        };
        table.chosen.clear();
        table.jump = Some(0);
    }

    /// Goes to the row of an object or a connection.
    pub fn show_row(&mut self, kind: Kind, id: &str) {
        let Some(m) = self.session().map(|s| s.model()) else { return };
        let of = if kind == Kind::Object { Some(id) } else { m.connections.get(id).map(|c| c.from.as_str()) };
        let Some(domain) = of.and_then(|o| m.objects.get(o)).map(|o| o.domain.clone()) else { return };
        let above: Vec<Id> = m.above(id).iter().map(|o| o.id.clone()).collect();
        if self.chosen_domain().is_some_and(|d| d != domain) {
            self.domain_of_lists(Some(&domain));
        }
        if kind == Kind::Object {
            self.show_rows(Page::Objects, Filter::default());
            let o = &mut self.architecture.objects;
            o.unfolded().extend(above);
            o.table.chosen.only(id);
        } else {
            self.show_rows(Page::Connections, Filter::default());
            self.architecture.connections.table.chosen.only(id);
        }
        self.architecture.jump_to_chosen = true;
    }

    /// What's missing, as switches for the filter.
    pub(super) fn gap_row(ui: &mut Ui, gaps: &[(Gap, usize)], f: &mut Filter) -> bool {
        let mut on = false;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            ui.label(RichText::new(t("arch.missing", "Missing:")).size(12.0).weak());
            for (g, n) in gaps {
                let now = g.is_in(f);
                let text = format!("{}  {n}", gap_word(*g));
                let mut b = egui::Button::new(RichText::new(&text).size(12.0)).corner_radius(9);
                if now {
                    b = b.fill(ui.visuals().widgets.active.bg_fill).stroke(egui::Stroke::new(1.0, accent(ui.visuals().dark_mode)));
                }
                let b = ui.add_enabled(*n > 0 || now, b);
                b.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, *n > 0 || now, now, gap_word(*g)));
                if b.clicked() {
                    g.set(f, !now);
                    on = !now;
                }
            }
        });
        on
    }

    /// A list of tags, technologies or teams to filter with.
    pub(super) fn want_pick(&self, ui: &mut Ui, list: List, want: &mut Want, width: f32) {
        let Some(m) = self.session().map(|s| s.model()) else { return };
        let (id, label, any, none) = match list {
            List::Tags => ("want tag", t("arch.tag_filter", "Filter by tag"), t("arch.any_tag", "Any tag"), t("arch.no_tag", "No tag")),
            List::Technologies => (
                "want technology",
                t("arch.technology_filter", "Filter by technology"),
                t("arch.any_technology", "Any technology"),
                t("arch.no_technology", "No technology"),
            ),
            List::Teams => ("want team", t("arch.team_filter", "Filter by team"), t("arch.any_team", "Any team"), t("arch.no_team", "No team")),
        };
        let all = || -> Vec<(Id, String)> {
            match list {
                List::Tags => m.tags.values().map(|t| (t.id.clone(), t.name.clone())).collect(),
                List::Technologies => m.technologies.values().map(|t| (t.id.clone(), t.name.clone())).collect(),
                List::Teams => m.teams.values().map(|t| (t.id.clone(), t.name.clone())).collect(),
            }
        };
        wanted(ui, id, label, want, (any, none), all, width);
    }

    /// The page is split in the table and what's about the chosen rows.
    pub(super) fn split(&mut self, ui: &mut Ui, table: impl FnOnce(&mut Self, &mut Ui), pane: impl FnOnce(&mut Self, &mut Ui)) {
        let all = ui.available_rect_before_wrap();
        let wide = PANE.min(all.width() * 0.45);
        let left = Rect::from_min_max(all.min, pos2(all.right() - wide - 16.0, all.bottom()));
        let right = Rect::from_min_max(pos2(all.right() - wide, all.top()), all.max);
        ui.scope_builder(UiBuilder::new().max_rect(left), |ui| table(self, ui));
        let line = ui.visuals().widgets.noninteractive.bg_stroke;
        ui.painter().vline(right.left() - 10.0, right.y_range(), line);
        ui.scope_builder(UiBuilder::new().max_rect(right).id_salt("about"), |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                ui.set_width(wide - 12.0);
                ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                pane(self, ui);
            });
        });
    }

    pub(super) fn objects_page(&mut self, ui: &mut Ui) {
        let mut f = std::mem::take(&mut self.architecture.objects.filter);
        f.domain = self.chosen_domain();
        ui.horizontal(|ui| {
            looker(ui, &mut f.text, t("arch.search_objects", "Search objects..."));
            self.domain_pick(ui, "domain of the page");
            f.domain = self.chosen_domain();
            if icon_button(ui, UNFOLD, t("arch.expand_all", "Expand all"), false, true, 28.0, "").clicked() {
                let all: Vec<Id> = self.session().map(|s| s.model().objects.keys().filter(|o| !s.graph().children(o).is_empty()).cloned().collect()).unwrap_or_default();
                self.architecture.objects.filter = f.clone();
                self.architecture.objects.unfolded().extend(all);
            }
            if icon_button(ui, FOLD, t("arch.fold_all", "Fold all"), false, true, 28.0, "").clicked() {
                self.architecture.objects.filter = f.clone();
                self.architecture.objects.unfolded().clear();
            }
            if !self.view {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if first_button(ui, t("arch.new_object", "New object"), vec2(110.0, 28.0)).clicked() {
                        self.ask_new_object();
                    }
                    self.import_button(ui);
                });
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            let kinds = self.session().map(|s| super::c4::kinds_in(s.model())).unwrap_or_default();
            let kinds = kinds.into_iter().map(|k| (k, kind_word(k).to_string())).collect();
            narrow(ui, "f kind", t("arch.type_filter", "Filter by type"), &mut f.kind, t("arch.any_type", "Any type"), kinds, 108.0);
            let there: std::collections::BTreeSet<_> = self.session().map(|s| s.model().objects.values().filter_map(|o| o.subtype).collect()).unwrap_or_default();
            if !there.is_empty() || f.subtype.is_some() {
                let all = there.into_iter().map(|s| (s, super::subtype_word(s).to_string())).collect();
                narrow(ui, "f subtype", t("arch.kind_filter", "Filter by kind of app or store"), &mut f.subtype, t("arch.any_kind", "Any kind"), all, 118.0);
            }
            status_filter(ui, &mut f);
            let sides = yes_no(t("arch.external", "External"), t("arch.internal", "Internal"));
            narrow(ui, "f external", t("arch.external_filter", "Filter by external"), &mut f.external, t("arch.inside_or_out", "Internal or not"), sides, 122.0);
            self.want_pick(ui, List::Tags, &mut f.tag, 110.0);
            self.want_pick(ui, List::Technologies, &mut f.technology, 134.0);
            self.want_pick(ui, List::Teams, &mut f.team, 110.0);
            let has = yes_no(t("arch.with_caption", "With a caption"), gap_word(Gap::Caption));
            narrow(ui, "f caption", t("arch.caption_filter", "Filter by caption"), &mut f.caption, t("arch.any_caption", "Any caption"), has, 124.0);
            text_filters(ui, &mut f);
            let has = yes_no(t("arch.with_inside", "Diagram inside"), gap_word(Gap::Inside));
            narrow(ui, "f inside", t("arch.inside_filter", "Filter by diagrams inside"), &mut f.inside, t("arch.any_inside", "Inside or not"), has, 124.0);
            self.told_filter(ui, &mut f);
            clear_button(ui, &mut f);
        });
        let gaps = self.architecture.objects.gaps().to_vec();
        let toggled = Self::gap_row(ui, &gaps, &mut f);
        ui.add_space(4.0);
        let o = &mut self.architecture.objects;
        o.filter = f;
        self.make_object_rows();
        if toggled {
            // to the first one that has this gap
            let o = &mut self.architecture.objects;
            if let Some(i) = o.rows().iter().position(|r| r.fits) {
                let id = o.rows()[i].id.clone();
                o.table.chosen.only(&id);
                o.table.jump = Some(i);
            }
        }
        self.split(ui, Self::objects_table, |app, ui| {
            let ids = app.architecture.objects.table.chosen.ids.clone();
            app.about_rows(ui, Kind::Object, &ids);
        });
    }

    fn make_object_rows(&mut self) {
        let Some(i) = self.open_index_of_front() else { return };
        let s = &self.projects[i].session;
        let o = &mut self.architecture.objects;
        o.refresh(s.model(), s.graph());
        if std::mem::take(&mut self.architecture.jump_to_chosen)
            && let Some(id) = o.table.chosen.one()
        {
            o.table.jump = o.rows().iter().position(|r| r.id == *id);
        }
    }

    fn objects_table(&mut self, ui: &mut Ui) {
        let Some(k) = &self.architecture.objects.made else { return };
        let (rows, ids, found) = (k.rows.clone(), k.ids.clone(), k.found);
        let mut table = std::mem::take(&mut self.architecture.objects.table);
        let f = self.architecture.objects.filter.clone();
        let of = self.session().map_or(0, |s| {
            s.model().objects.values().filter(|o| o.kind != ObjectKind::Root && f.domain.as_ref().is_none_or(|d| o.domain == *d)).count()
        });
        count_line(ui, found, of, table.chosen.ids.len());
        if rows.is_empty() {
            let empty = (t("arch.no_objects", "There are no objects yet"), t("arch.no_objects_about", "Add one here, or on a diagram."));
            if nothing_here(ui, of == 0, empty) {
                self.architecture.objects.filter.clear();
            }
            self.architecture.objects.table = table;
            return;
        }
        if self.dialog.is_none() && self.architecture.writing.is_none() {
            match table.keys(ui, &ids) {
                Some(Pressed::Delete) if !self.view => self.ask_delete_all(Kind::Object, &table.chosen.ids),
                Some(p @ (Pressed::Fold | Pressed::Unfold)) => {
                    let one = table.chosen.one().and_then(|id| rows.iter().find(|r| r.id == *id));
                    let (open, whole) = (p == Pressed::Unfold, ui.input(|i| i.modifiers.shift));
                    // with Shift all that's in there too, even if it's open itself already
                    if let Some(id) = one.filter(|r| r.folds == Some(!open) || whole && r.folds.is_some()).map(|r| r.id.clone()) {
                        self.fold_row(&id, open, whole);
                    }
                }
                _ => {}
            }
            if let Some(i) = table.jump.filter(|_| rows.len() != ids.len()) {
                // the lines of domains are in between
                table.jump = ids.get(i).and_then(|id| rows.iter().position(|r| r.id == *id)).or(Some(i));
            }
        }
        let cols = [
            Col { name: t("arch.name", "Name"), width: -3.0, sort: Some(Column::Name) },
            Col { name: t("arch.type", "Type"), width: 122.0, sort: Some(Column::Type) },
            Col { name: t("arch.status", "Status"), width: 92.0, sort: Some(Column::Status) },
            Col { name: t("arch.tags", "Tags"), width: -1.6, sort: Some(Column::Tags) },
            Col { name: t("arch.diagrams", "Diagrams"), width: 84.0, sort: Some(Column::Usage) },
            Col { name: t("arch.description", "Description"), width: -2.4, sort: Some(Column::Description) },
        ];
        let modifiers = ui.input(|i| i.modifiers);
        let mut chosen = std::mem::take(&mut table.chosen);
        let (mut toggle, mut show) = (None, None);
        let dark = self.prefs.dark;
        table.show(ui, &cols, rows.len(), |ui, i, r, cells| {
            let row = &rows[i];
            if let Some(e) = self.session().and_then(|s| s.model().environments.get(&row.id).cloned()) {
                let ink = ui.visuals().text_color();
                icons::paint(ui.painter(), square(cells[0].left() + 8.0, r, 15.0), super::environments::RUNS, ink, 1.2);
                cell(ui.painter(), r.with_min_x(cells[0].left() + 22.0), &visual(&e.name), ink, 13.5);
                return;
            }
            let Some((o, shown)) = self.session().and_then(|s| Some((s.model().objects.get(&row.id)?.clone(), s.graph().shown_in(&row.id).len()))) else { return };
            let ink = ui.visuals().text_color();
            let ink = if row.fits { ink } else { ink.gamma_multiply(0.45) };
            let x = cells[0].left() + row.depth as f32 * 16.0;
            if o.kind == ObjectKind::Root {
                let name = self.session().map(|s| s.model().name_of(Kind::Object, &o.id)).unwrap_or_default();
                icons::paint(ui.painter(), square(x + 8.0, r, 15.0), icons::FOLDER, ink, 1.2);
                cell(ui.painter(), r.with_min_x(x + 22.0), &visual(&name), ink, 13.5);
                return;
            }
            let on = chosen.has(&o.id);
            let word = match o.subtype.map(super::subtype_word) {
                Some(w) => w,
                None => kind_word(o.kind),
            };
            let resp = ground(ui, r, &o.id, &format!("{}, {word}", o.name), on);
            let name = [("name", o.name.as_str())];
            let word = if row.folds == Some(true) { fill("arch.fold", "Fold {name}", &name) } else { fill("arch.unfold", "Unfold {name}", &name) };
            if let Some(open) = row.folds
                && arrow(ui, square(x + 7.0, r, 13.0), &o.id, &word, open)
            {
                toggle = Some((o.id.clone(), !open));
            }
            let icon = self.session().and_then(|s| technologies::shown_on(s.model(), s.model().meant(&o)).cloned());
            let at = square(x + 25.0, r, 17.0);
            match icon.and_then(|t| self.technology_icon(ui.ctx(), &t)) {
                Some(i) => i.paint(ui.painter(), at, row.fits),
                None => icons::paint(ui.painter(), at, self.session().map_or(kind_icon(o.kind), |s| super::shown_icon(s.model(), &o)), ink, 1.2),
            }
            cell(ui.painter(), cells[0].with_min_x(x + 39.0), &visual(&o.name), ink, 13.5);
            // what kind of an app it is says more than that it's one
            let kind = if o.subtype.is_some_and(|s| s != crate::architecture::Subtype::Other) {
                self.session().map(|s| crate::architecture::view::type_name(s.model(), &o)).unwrap_or_default()
            } else if o.external { fill("arch.external_kind", "External {kind}", &[("kind", &kind_word(o.kind).to_lowercase())]) } else { kind_word(o.kind).into() };
            cell(ui.painter(), cells[1], &kind, ink, 12.0);
            if o.kind != ObjectKind::Group {
                paint_status(ui, cells[2], o.status, ink, dark);
            }
            self.paint_tags(ui, cells[3], &o.tags);
            cell(ui.painter(), cells[4], &shown.to_string(), if shown == 0 { ui.visuals().weak_text_color() } else { ink }, 13.0);
            paint_text(ui, cells[5], &o.description, ink);
            if resp.double_clicked() {
                show = Some(o.id.clone());
            } else if resp.clicked() {
                chosen.click(&ids, &o.id, modifiers);
            }
            if resp.secondary_clicked() && !on {
                chosen.only(&o.id);
            }
            let (one, all) = (o.id.clone(), chosen.ids.clone());
            resp.context_menu(|ui| {
                ui.set_width(210.0);
                self.row_menu(ui, Kind::Object, &one, &all);
            });
        });
        table.chosen = chosen;
        self.architecture.objects.table = table;
        if let Some((id, open)) = toggle {
            self.fold_row(&id, open, modifiers.shift);
        }
        if let Some(id) = show {
            self.show_or_tell(Kind::Object, &id);
        }
    }

    fn fold_row(&mut self, id: &str, open: bool, whole: bool) {
        let g = self.session().map(|s| s.graph().clone());
        match g.filter(|_| whole) {
            Some(g) => self.architecture.objects.toggle_all(&g, id, open),
            None => self.architecture.objects.toggle(id),
        }
    }

    /// Lets go of what's chosen on a page. Tells whether anything was, as Escape only leaves the page if not.
    pub(crate) fn let_go_of_rows(&mut self) -> bool {
        let a = &mut self.architecture;
        let page = self.arch.as_ref().map(|v| v.page);
        let c = match page {
            Some(Page::Objects) => &mut a.objects.table.chosen,
            Some(Page::Connections) => &mut a.connections.table.chosen,
            Some(Page::Dependencies) => return a.dependencies.chosen.take().is_some(),
            _ => return false,
        };
        let some = !c.ids.is_empty();
        c.clear();
        some
    }

    /// What can be done with the rows that are chosen.
    pub(super) fn row_menu(&mut self, ui: &mut Ui, kind: Kind, one: &str, all: &[Id]) {
        if all.len() < 2 {
            let on = self.session().map(|s| if kind == Kind::Object { s.graph().shown_in(one).to_vec() } else { s.graph().drawn_in(one).to_vec() }).unwrap_or_default();
            for d in on.iter().take(12) {
                let name = self.session().map(|s| s.model().name_of(Kind::Diagram, d)).unwrap_or_default();
                if item(ui, &fill("arch.show_on", "Show on {name}", &[("name", &name)]), "") {
                    self.show_where(kind, one, Some(d));
                }
            }
            if item(ui, t("arch.documentation", "Documentation…"), "") {
                self.write_about(kind, one);
            }
        }
        if self.view {
            return;
        }
        if kind == Kind::Object && item(ui, t("arch.duplicate", "Duplicate"), "") {
            self.duplicate_objects(all);
        }
        if item(ui, t("arch.off_all_diagrams", "Remove from all diagrams…"), "") {
            self.ask_take_off(kind, all);
        }
        if crate::ui::danger_item(ui, t("arch.delete_from_model", "Delete from the model…")) {
            self.ask_delete_all(kind, all);
        }
    }

    pub(super) fn show_or_tell(&mut self, kind: Kind, id: &str) {
        if !self.show_where(kind, id, None) {
            self.tell(t("arch.on_none", "That isn't on any diagram"));
        }
    }

    pub fn duplicate_objects(&mut self, ids: &[Id]) {
        self.settle();
        let Some(s) = self.session() else { return };
        let label = if let [id] = ids { format!("Duplicate {}", s.model().name_of(Kind::Object, id)) } else { format!("Duplicate {} objects", ids.len()) };
        match inventory::duplicate(s.model(), s.graph(), ids, &mut crate::model::new_id) {
            Err(e) => self.tell(visual(&e.message)),
            Ok((commands, copies)) => {
                if self.carry_out(&label, commands) {
                    let c = &mut self.architecture.objects.table.chosen;
                    c.clear();
                    c.ids = copies;
                }
            }
        }
    }

    fn ask_new_object(&mut self) {
        self.settle();
        let Some(m) = self.session().map(|s| s.model()) else { return };
        // next to or in what's chosen
        let near = self.architecture.objects.table.chosen.one().and_then(|id| m.objects.get(id)).filter(|o| !o.kind.is_deployed());
        let root = self.chosen_domain().and_then(|d| m.domains.get(&d)).or(m.domains.values().next()).map(|d| d.root.clone());
        let kind = near.map_or(ObjectKind::System, |o| if o.kind == ObjectKind::Group { ObjectKind::System } else { o.kind });
        let parent = near.and_then(|o| o.parent.clone()).or(root).unwrap_or_default();
        let d = KnowledgeDialog::NewObject { name: String::new(), kind, parent, fresh: true, problem: None };
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Knowledge(d)));
    }

    /// The tags of a row, as many as there's room for.
    pub(super) fn paint_tags(&self, ui: &Ui, mut r: Rect, tags: &[Id]) {
        let Some(m) = self.session().map(|s| s.model()) else { return };
        let all: Vec<_> = tags.iter().filter_map(|t| m.tags.get(t)).collect();
        for (i, tag) in all.iter().enumerate() {
            let (fill, ink) = super::knowledge::tag_colors(&tag.color, self.prefs.dark);
            match pill(ui.painter(), r, &visual(&tag.name), fill, ink) {
                Some(at) => r = r.with_min_x(at.right() + 4.0),
                None => {
                    cell(ui.painter(), r, &format!("+{}", all.len() - i), ui.visuals().weak_text_color(), 11.5);
                    return;
                }
            }
        }
    }

    pub(super) fn told_filter(&self, ui: &mut Ui, f: &mut Filter) {
        if self.session().is_some_and(|s| !s.model().flows.is_empty()) {
            let has = yes_no(t("arch.in_a_flow", "In a flow"), t("arch.in_no_flow", "In no flow"));
            narrow(ui, "f told", t("arch.flow_filter", "Filter by flows"), &mut f.told, t("arch.any_flow", "In flows or not"), has, 124.0);
        }
    }

    pub(super) fn open_index_of_front(&self) -> Option<usize> {
        self.open_index(self.arch.as_ref()?.project)
    }
}

/// Puts something at the right end of a row, or into the next row if there's no room.
pub(super) fn at_right(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui)) {
    if ui.available_size_before_wrap().x >= width + 6.0 {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), add);
    } else {
        ui.end_row();
        add(ui);
    }
}

/// The box to search a page with.
pub(super) fn looker(ui: &mut Ui, text: &mut String, label: &str) {
    let now = text.clone();
    let edit = search_box(ui, text, label, 240.0);
    edit.widget_info(|| {
        let mut w = egui::WidgetInfo::text_edit(true, &now, &now, "");
        w.label = Some(label.into());
        w
    });
}

/// A square in a row, with its middle there.
pub(super) fn square(x: f32, r: Rect, size: f32) -> Rect {
    Rect::from_center_size(pos2(x, r.center().y), vec2(size, size))
}

pub(super) fn paint_status(ui: &Ui, r: Rect, s: Status, ink: egui::Color32, dark: bool) {
    match status_mark(s) {
        None => {
            cell(ui.painter(), r, status_word(s), ink, 12.0);
        }
        Some((_, text, ground)) => {
            let c = |s: &str| super::knowledge::shade(s, dark);
            pill(ui.painter(), r, status_word(s), c(ground), c(text));
        }
    }
}

/// The start of a longer text, without its marks.
pub(super) fn paint_text(ui: &Ui, r: Rect, text: &str, ink: egui::Color32) {
    let start: String = text.trim_start().chars().take(240).collect();
    let line = markdown::plain(&start).split_whitespace().collect::<Vec<_>>().join(" ");
    cell(ui.painter(), r, &visual(&line), ink.gamma_multiply(0.8), 12.5);
}

pub(super) fn status_filter(ui: &mut Ui, f: &mut Filter) {
    let all = super::inspector::STATUSES.map(|s| (s, status_word(s).to_string())).into();
    narrow(ui, "f status", t("arch.status_filter", "Filter by status"), &mut f.status, t("arch.any_status", "Any status"), all, 108.0);
}

/// Those that objects and connections both have.
pub(super) fn text_filters(ui: &mut Ui, f: &mut Filter) {
    let has = yes_no(t("arch.with_description", "With a description"), gap_word(Gap::Description));
    narrow(ui, "f description", t("arch.description_filter", "Filter by description"), &mut f.description, t("arch.any_description", "Any description"), has, 140.0);
    let has = yes_no(t("arch.on_a_diagram", "On a diagram"), gap_word(Gap::Diagram));
    narrow(ui, "f shown", t("arch.diagram_filter", "Filter by diagrams"), &mut f.shown, t("arch.any_diagram", "Shown or not"), has, 116.0);
}

pub(super) fn clear_button(ui: &mut Ui, f: &mut Filter) {
    if !f.is_open() && ui.button(RichText::new(t("arch.clear_filters", "Clear filters")).size(12.5)).clicked() {
        f.clear();
    }
}

/// A list with a search to filter with, where `none` is for those that have nothing of the kind.
pub(super) fn wanted(ui: &mut Ui, id: &str, label: &str, want: &mut Want, (any, none): (&str, &str), all: impl Fn() -> Vec<(Id, String)>, width: f32) {
    use super::inspector::{Picked, search_pick};
    const NONE: &str = "\u{0}";
    ui.allocate_ui(vec2(width, 24.0), |ui| {
        if *want != Want::Any {
            tint(ui);
        }
        let now = match want {
            Want::Any => None,
            Want::None => Some(NONE.to_string()),
            Want::One(id) => Some(id.clone()),
        };
        let mut list = all_or(ui, now.as_ref(), all);
        list.push((NONE.into(), none.into()));
        match search_pick(ui, id, label, now.as_ref(), any, list, false) {
            Some(Picked::One(id)) if id == NONE => *want = Want::None,
            Some(Picked::One(id)) => *want = Want::One(id),
            Some(Picked::Nothing) => *want = Want::Any,
            _ => {}
        }
    });
}

/// All of a list while it's open. Before that only the one that's chosen, as there can be thousands.
pub(super) fn all_or(ui: &Ui, now: Option<&Id>, all: impl Fn() -> Vec<(Id, String)>) -> Vec<(Id, String)> {
    let open = egui::Popup::is_any_open(ui.ctx());
    if open || now.is_some() { all().into_iter().filter(|a| open || Some(&a.0) == now).collect() } else { vec![] }
}

pub(super) fn count_line(ui: &mut Ui, found: usize, of: usize, chosen: usize) {
    let (found, of) = (found.to_string(), of.to_string());
    let mut text = if found == of { fill("arch.in_all", "{count} in all", &[("count", &of)]) } else { fill("arch.found_of", "{count} of {all}", &[("count", &found), ("all", &of)]) };
    if chosen > 0 {
        text += &format!(",  {}", fill("arch.selected", "{count} selected", &[("count", &chosen.to_string())]));
    }
    ui.label(RichText::new(text).size(12.0).weak());
}

/// Why a table is empty. Gives whether the filters are to be cleared.
pub(super) fn nothing_here(ui: &mut Ui, none_at_all: bool, (title, about): (&str, &str)) -> bool {
    let mut clear = false;
    ui.add_space(60.0);
    ui.vertical_centered(|ui| {
        if none_at_all {
            ui.label(RichText::new(title).size(17.0));
            ui.label(RichText::new(about).weak());
        } else {
            ui.label(RichText::new(t("arch.nothing_fits", "Nothing fits these filters")).size(17.0));
            ui.add_space(4.0);
            clear = ui.button(t("arch.show_all", "Show all")).clicked();
        }
    });
    clear
}

/// What an object is called in a list with all of them.
pub(super) fn listed(m: &Model, o: &Arc<Object>) -> (Id, String) {
    let place = m.place_name(&o.domain);
    let domain = place.as_str();
    let name = match o.kind {
        // the environment always says something
        k if k.is_deployed() => format!("{domain} / {}", m.path_of(&o.id)),
        ObjectKind::Root => domain.to_string(),
        // the domain only says something if there are several
        _ if m.domains.len() > 1 => format!("{domain} / {}", m.path_of(&o.id)),
        _ => m.path_of(&o.id),
    };
    (o.id.clone(), name)
}
