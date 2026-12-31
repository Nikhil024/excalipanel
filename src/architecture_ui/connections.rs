//! The page with all connections of the model, also those that are on no diagram.

use super::objects::{looker, all_or, clear_button, count_line, listed, nothing_here, paint_status, paint_text, square, status_filter, text_filters, tint, wanted};
use super::relation_word;
use super::table::{Col, Pressed, Table, cell, ground};
use crate::app::App;
use crate::architecture::inventory::{self, Column, Filter, Gap, List, Sort};
use crate::architecture::{Direction, Graph, Id, Kind, Model, ObjectKind};
use crate::icons;
use crate::lang::{t, visual};
use egui::{Rect, Ui, vec2};
use std::sync::Arc;

#[derive(Default)]
pub struct Connections {
    pub filter: Filter,
    pub table: Table,
    made: Option<Made>,
}

struct Made {
    graph: Arc<Graph>,
    filter: Filter,
    sort: Sort,
    rows: Arc<Vec<Id>>,
    gaps: Vec<(Gap, usize)>,
}

impl Connections {
    fn refresh(&mut self, m: &Model, g: &Arc<Graph>) {
        self.filter.mend(m);
        let fresh = |k: &Made| Arc::ptr_eq(&k.graph, g) && k.filter == self.filter && k.sort == self.table.sort;
        if self.made.as_ref().is_some_and(fresh) {
            return;
        }
        self.table.chosen.keep(|id| m.connections.contains_key(id));
        self.made = Some(Made {
            graph: g.clone(),
            filter: self.filter.clone(),
            sort: self.table.sort,
            rows: Arc::new(inventory::connection_rows(m, g, &self.filter, self.table.sort)),
            gaps: inventory::gaps(m, g, Kind::Connection, self.filter.domain.as_ref()),
        });
    }

    /// The rows there are, for tests as well.
    pub fn rows(&self) -> &[Id] {
        self.made.as_ref().map_or(&[], |m| &m.rows)
    }

    pub fn gaps(&self) -> &[(Gap, usize)] {
        self.made.as_ref().map_or(&[], |m| &m.gaps)
    }
}

impl App {
    /// An object to filter with, with all that's in it.
    fn end_pick(&self, ui: &mut Ui, id: &str, label: &str, any: &str, now: &mut Option<Id>, width: f32) {
        use super::inspector::{Picked, search_pick};
        let Some(m) = self.session().map(|s| s.model()) else { return };
        ui.allocate_ui(vec2(width, 24.0), |ui| {
            if now.is_some() {
                tint(ui);
            }
            let own = |o: &&Arc<crate::architecture::Object>| !matches!(o.kind, ObjectKind::Root | ObjectKind::Group);
            let all = all_or(ui, now.as_ref(), || m.objects.values().filter(own).map(|o| listed(m, o)).collect());
            match search_pick(ui, id, label, now.as_ref(), any, all, false) {
                Some(Picked::One(id)) => *now = Some(id),
                Some(Picked::Nothing) => *now = None,
                _ => {}
            }
        });
    }

    pub(super) fn connections_page(&mut self, ui: &mut Ui) {
        let mut f = std::mem::take(&mut self.architecture.connections.filter);
        ui.horizontal(|ui| {
            looker(ui, &mut f.text, t("arch.search_connections", "Search connections..."));
            self.domain_pick(ui, "domain of the page");
            f.domain = self.chosen_domain();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| self.import_button(ui));
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            self.end_pick(ui, "f within", t("arch.scope_filter", "Filter by what it's at"), t("arch.any_scope", "At anything"), &mut f.within, 130.0);
            self.end_pick(ui, "f from", t("arch.from_filter", "Filter by sender"), t("arch.any_sender", "From anything"), &mut f.from, 130.0);
            self.end_pick(ui, "f to", t("arch.to_filter", "Filter by receiver"), t("arch.any_receiver", "To anything"), &mut f.to, 130.0);
            if let Some(m) = self.session().map(|s| s.model()) {
                // only what something goes through
                let all = || {
                    let mut all: Vec<Id> = m.connections.values().filter_map(|c| c.via.clone()).collect();
                    all.sort();
                    all.dedup();
                    all.iter().filter_map(|v| m.objects.get(v)).map(|o| listed(m, o)).collect()
                };
                let words = (t("arch.any_via", "Through anything"), t("arch.no_via", "Through nothing"));
                wanted(ui, "f via", t("arch.via_filter", "Filter by what it goes through"), &mut f.via, words, all, 140.0);
            }
            self.relation_filter(ui, &mut f.relation);
            status_filter(ui, &mut f);
            self.want_pick(ui, List::Tags, &mut f.tag, 110.0);
            self.want_pick(ui, List::Technologies, &mut f.technology, 134.0);
            text_filters(ui, &mut f);
            self.told_filter(ui, &mut f);
            clear_button(ui, &mut f);
        });
        let gaps = self.architecture.connections.gaps().to_vec();
        let toggled = Self::gap_row(ui, &gaps, &mut f);
        ui.add_space(4.0);
        self.architecture.connections.filter = f;
        if let Some(i) = self.open_index_of_front() {
            let s = &self.projects[i].session;
            self.architecture.connections.refresh(s.model(), s.graph());
        }
        let c = &mut self.architecture.connections;
        if toggled && let Some(id) = c.rows().first().cloned() {
            c.table.chosen.only(&id);
            c.table.jump = Some(0);
        }
        if std::mem::take(&mut self.architecture.jump_to_chosen)
            && let Some(id) = c.table.chosen.one()
        {
            c.table.jump = c.rows().iter().position(|r| r == id);
        }
        self.split(ui, Self::connections_table, |app, ui| {
            let ids = app.architecture.connections.table.chosen.ids.clone();
            app.about_rows(ui, Kind::Connection, &ids);
        });
    }

    fn connections_table(&mut self, ui: &mut Ui) {
        let Some(rows) = self.architecture.connections.made.as_ref().map(|k| k.rows.clone()) else { return };
        let mut table = std::mem::take(&mut self.architecture.connections.table);
        let domain = Filter { domain: self.chosen_domain(), ..Default::default() };
        let of = match self.architecture.connections.filter.is_open() {
            true => rows.len(),
            false => self.session().map_or(0, |s| inventory::count(s.model(), s.graph(), Kind::Connection, &domain)),
        };
        count_line(ui, rows.len(), of, table.chosen.ids.len());
        if rows.is_empty() {
            let empty = (t("arch.no_connections", "There are no connections yet"), t("arch.no_connections_about", "Draw an arrow between two objects on a diagram."));
            if nothing_here(ui, of == 0, empty) {
                self.architecture.connections.filter.clear();
            }
            self.architecture.connections.table = table;
            return;
        }
        if self.dialog.is_none() && self.architecture.writing.is_none() && table.keys(ui, &rows) == Some(Pressed::Delete) && !self.view {
            self.ask_delete_all(Kind::Connection, &table.chosen.ids);
        }
        let cols = [
            Col { name: t("arch.name", "Name"), width: -2.4, sort: Some(Column::Name) },
            Col { name: t("arch.from", "From"), width: -1.5, sort: Some(Column::From) },
            Col { name: "", width: 28.0, sort: None },
            Col { name: t("arch.to", "To"), width: -1.5, sort: Some(Column::To) },
            Col { name: t("arch.kind", "Kind"), width: 146.0, sort: Some(Column::Type) },
            Col { name: t("arch.through_short", "Through"), width: -1.3, sort: Some(Column::Via) },
            Col { name: t("arch.status", "Status"), width: 92.0, sort: Some(Column::Status) },
            Col { name: t("arch.tags", "Tags"), width: -1.4, sort: Some(Column::Tags) },
            Col { name: t("arch.diagrams", "Diagrams"), width: 84.0, sort: Some(Column::Usage) },
            Col { name: t("arch.description", "Description"), width: -1.8, sort: Some(Column::Description) },
        ];
        let modifiers = ui.input(|i| i.modifiers);
        let mut chosen = std::mem::take(&mut table.chosen);
        let mut show = None;
        let dark = self.prefs.dark;
        table.show(ui, &cols, rows.len(), |ui, i, r, cells| {
            let Some(s) = self.session() else { return };
            let m = s.model();
            let Some(c) = m.connections.get(&rows[i]).cloned() else { return };
            let shown = s.graph().drawn_in(&c.id).len();
            let name = |id: &Id| m.objects.get(id).map(|o| o.name.clone()).unwrap_or_default();
            let ends = super::from_to(&name(&c.from), &name(&c.to));
            let label = if c.name.is_empty() { ends } else { format!("{}, {ends}", c.name) };
            let (ink, weak) = (ui.visuals().text_color(), ui.visuals().weak_text_color());
            let on = chosen.has(&c.id);
            let resp = ground(ui, r, &c.id, &label, on);
            if c.name.is_empty() {
                cell(ui.painter(), cells[0], t("arch.nameless", "No name"), weak, 13.0);
            } else {
                cell(ui.painter(), cells[0], &visual(&c.name), ink, 13.5);
            }
            cell(ui.painter(), cells[1], &visual(&name(&c.from)), ink, 13.0);
            cell(ui.painter(), cells[3], &visual(&name(&c.to)), ink, 13.0);
            let icon = match c.direction {
                Direction::Outgoing => icons::ARROW,
                Direction::Both => "M3 10 L17 10 M7 5.5 L3 10 L7 14.5 M13 5.5 L17 10 L13 14.5",
                Direction::None => icons::LINE,
            };
            if cells[2].is_positive() {
                icons::paint(ui.painter(), Rect::from_center_size(cells[2].center(), vec2(14.0, 14.0)), icon, weak, 1.2);
            }
            if let Some(r) = c.relation.filter(|_| cells[4].is_positive()) {
                icons::paint(ui.painter(), square(cells[4].left() + 8.0, cells[4], 14.0), r.path(), weak, 1.2);
                cell(ui.painter(), cells[4].with_min_x(cells[4].left() + 21.0), relation_word(r), ink, 13.0);
            }
            if let Some(v) = &c.via {
                cell(ui.painter(), cells[5], &visual(&name(v)), ink, 13.0);
            }
            paint_status(ui, cells[6], c.status, ink, dark);
            self.paint_tags(ui, cells[7], &c.tags);
            cell(ui.painter(), cells[8], &shown.to_string(), if shown == 0 { weak } else { ink }, 13.0);
            paint_text(ui, cells[9], &c.description, ink);
            if resp.double_clicked() {
                show = Some(c.id.clone());
            } else if resp.clicked() {
                chosen.click(&rows, &c.id, modifiers);
            }
            if resp.secondary_clicked() && !on {
                chosen.only(&c.id);
            }
            let all = chosen.ids.clone();
            resp.context_menu(|ui| {
                ui.set_width(210.0);
                self.row_menu(ui, Kind::Connection, &c.id, &all);
            });
        });
        table.chosen = chosen;
        self.architecture.connections.table = table;
        if let Some(id) = show {
            self.show_or_tell(Kind::Connection, &id);
        }
    }
}
