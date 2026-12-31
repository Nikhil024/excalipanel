//! The page with all flows: which diagram each is on, what leads to it, and what has to be mended.

use super::flows::{FLOWS, step_name, trouble_text};
use super::inspector::{head, parent_name, pick};
use super::objects::{count_line, looker, nothing_here, square};
use super::overview::{ago, ranges, today};
use super::table::{Col, Pressed, Table, cell, ground};
use super::App;
use crate::architecture::flows;
use crate::architecture::inventory::{Column, leading_to};
use crate::architecture::{Flow, Id, Kind, Model, Range, plain_name};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::ui::{BAD, danger_item, first_button, icon_button, wrapped};
use egui::{Rect, RichText, Sense, Ui, vec2};
use std::sync::Arc;

/// Which flows are listed, going by how they're used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Used {
    #[default]
    Any,
    /// Another flow leads to it.
    Led,
    Alone,
    Troubled,
}

#[derive(Default)]
pub struct FlowIndex {
    pub table: Table,
    pub search: String,
    pub used: Used,
    /// When it was changed last, by this user.
    pub changed: Range,
}

/// The domain that a flow's diagram is about.
fn domain_of(m: &Model, f: &Flow) -> String {
    let d = m.diagrams.get(&f.diagram).and_then(|d| m.objects.get(&d.scope));
    d.map(|o| m.place_name(&o.domain)).unwrap_or_default()
}

impl App {
    /// Opens a flow on its diagram, at one of its steps.
    pub fn show_flow(&mut self, id: &str, step: Option<&str>) {
        let Some(on) = self.session().and_then(|s| Some(s.model().flows.get(id)?.diagram.clone())) else { return };
        self.show_diagram(&on);
        self.ed.selected.clear();
        self.edit_flow(id);
        if let Some(s) = step {
            self.choose_step(s);
        }
    }

    pub(super) fn flows_page(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            looker(ui, &mut self.architecture.flow_index.search, t("arch.search_flows", "Search flows..."));
            self.domain_pick(ui, "domain of the page");
            let f = &mut self.architecture.flow_index;
            let used = [
                (Used::Any, t("arch.used_any", "Used or not").to_string()),
                (Used::Led, t("arch.used_led", "Another flow leads to it").into()),
                (Used::Alone, t("arch.used_alone", "No flow leads to it").into()),
                (Used::Troubled, t("arch.used_troubled", "Has to be mended").into()),
            ];
            ui.scope(|ui| {
                ui.set_max_width(180.0);
                if let Some(u) = pick(ui, "f used", t("arch.used_filter", "Filter by use"), &f.used.clone(), &used) {
                    f.used = u;
                }
            });
            ui.scope(|ui| {
                ui.set_max_width(150.0);
                let mut all = ranges();
                all.last_mut().expect("there are five").1 = t("arch.changed_ever", "Changed or not").into();
                if let Some(r) = pick(ui, "f changed", t("arch.changed_filter", "Filter by when you changed it"), &f.changed.clone(), &all) {
                    f.changed = r;
                }
            });
            self.range_pick(ui, "time of flows");
        });
        ui.add_space(4.0);
        self.split(ui, Self::flows_table, Self::about_flow);
    }

    /// The flows that fit what's looked for and chosen.
    fn listed_flows(&self, m: &Model) -> Vec<Arc<Flow>> {
        let f = &self.architecture.flow_index;
        let (wanted, domain, usage, now) = (plain_name(&f.search), self.chosen_domain(), self.usage(), today());
        let fits = |x: &&Arc<Flow>| {
            let d = m.diagrams.get(&x.diagram);
            let of = d.and_then(|d| m.objects.get(&d.scope)).map(|o| &o.domain);
            domain.as_ref().is_none_or(|w| of == Some(w))
                && (plain_name(&x.name).contains(&wanted) || d.is_some_and(|d| plain_name(&d.name).contains(&wanted)))
                && (f.changed == Range::All || usage.changed.count(&x.id, f.changed, now) > 0)
                && match f.used {
                    Used::Any => true,
                    Used::Led => !leading_to(m, &x.id).is_empty(),
                    Used::Alone => leading_to(m, &x.id).is_empty(),
                    Used::Troubled => !flows::troubles(m, x).is_empty(),
                }
        };
        m.flows.values().filter(fits).cloned().collect()
    }

    fn flows_table(&mut self, ui: &mut Ui) {
        let mut table = std::mem::take(&mut self.architecture.flow_index.table);
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        table.chosen.keep(|id| m.flows.contains_key(id));
        let mut rows = self.listed_flows(&m);
        let ids: Vec<Id> = rows.iter().map(|f| f.id.clone()).collect();
        let (people, often) = (self.people_at(), self.how_often(&ids));
        let often = |id: &Id| often.get(id).copied().unwrap_or_default();
        let n_people = |id: &Id| people.get(id).map_or(0, |l| l.len());
        rows.sort_by_cached_key(|f| {
            let by = match table.sort.by {
                Column::Place => plain_name(&m.name_of(Kind::Diagram, &f.diagram)),
                Column::Steps => format!("{:09}", flows::all(&f.steps).len()),
                Column::Usage => format!("{:09}", leading_to(&m, &f.id).len()),
                Column::Changed => format!("{:020}", f.updated.max(f.created).max(0)),
                Column::Type => plain_name(&domain_of(&m, f)),
                Column::People => format!("{:09}", n_people(&f.id)),
                Column::Opened => format!("{:09}", often(&f.id).opened),
                Column::Edits => format!("{:09}", often(&f.id).changed),
                _ => String::new(),
            };
            (by, plain_name(&f.name), f.id.clone())
        });
        if table.sort.down {
            rows.reverse();
        }
        count_line(ui, rows.len(), m.flows.len(), 0);
        if rows.is_empty() {
            let about = (t("arch.no_flows_at_all", "There are no flows yet"), t("arch.no_flows_about", "Open a diagram and choose Flows at its top to tell what happens on it."));
            if nothing_here(ui, m.flows.is_empty(), about) {
                self.architecture.flow_index = FlowIndex::default();
                self.domain_of_lists(None);
            } else {
                self.architecture.flow_index.table = table;
            }
            return;
        }
        let ids: Vec<Id> = rows.iter().map(|f| f.id.clone()).collect();
        if self.dialog.is_none() && table.keys(ui, &ids) == Some(Pressed::Delete) && !self.view {
            self.delete_flow(&table.chosen.ids[0].clone());
        }
        if let Some(last) = table.chosen.ids.last().cloned().filter(|_| table.chosen.ids.len() > 1) {
            table.chosen.only(&last);
        }
        let cols = [
            Col { name: t("arch.name", "Name"), width: -2.0, sort: Some(Column::Name) },
            Col { name: t("arch.diagram", "Diagram"), width: -1.6, sort: Some(Column::Place) },
            Col { name: t("arch.steps", "Steps"), width: 62.0, sort: Some(Column::Steps) },
            Col { name: t("arch.used_by", "Used by"), width: 76.0, sort: Some(Column::Usage) },
            Col { name: t("arch.last_change", "Changed"), width: 104.0, sort: Some(Column::Changed) },
            Col { name: t("arch.people_n", "People"), width: 66.0, sort: Some(Column::People) },
            Col { name: t("arch.opened_n", "Opened"), width: 68.0, sort: Some(Column::Opened) },
            Col { name: t("arch.edits_n", "Edits"), width: 58.0, sort: Some(Column::Edits) },
            Col { name: t("arch.domain", "Domain"), width: -1.0, sort: Some(Column::Type) },
        ];
        let mut chosen = std::mem::take(&mut table.chosen);
        let mut open = None;
        table.show(ui, &cols, rows.len(), |ui, i, r, cells| {
            let f = &rows[i];
            let resp = ground(ui, r, &f.id, &fill("arch.flow_row", "{name}, flow", &[("name", &f.name)]), chosen.has(&f.id));
            let (ink, weak) = (ui.visuals().text_color(), ui.visuals().weak_text_color());
            let broken = !flows::troubles(&m, f).is_empty();
            icons::paint(ui.painter(), square(cells[0].left() + 7.0, r, 15.0), FLOWS, if broken { BAD } else { ink }, 1.2);
            cell(ui.painter(), cells[0].with_min_x(cells[0].left() + 20.0), &visual(&f.name), ink, 13.5);
            cell(ui.painter(), cells[1], &visual(&m.name_of(Kind::Diagram, &f.diagram)), ink, 12.5);
            cell(ui.painter(), cells[2], &flows::all(&f.steps).len().to_string(), weak, 12.5);
            let n = leading_to(&m, &f.id).len();
            cell(ui.painter(), cells[3], &if n == 0 { String::new() } else { n.to_string() }, weak, 12.5);
            cell(ui.painter(), cells[4], &ago(f.updated.max(f.created)), weak, 12.5);
            for (i, n) in [(5, n_people(&f.id) as u32), (6, often(&f.id).opened), (7, often(&f.id).changed)] {
                cell(ui.painter(), cells[i], &if n == 0 { String::new() } else { n.to_string() }, weak, 12.5);
            }
            cell(ui.painter(), cells[8], &visual(&domain_of(&m, f)), weak, 12.5);
            if resp.clicked() {
                chosen.only(&f.id);
            }
            if resp.double_clicked() {
                open = Some(f.id.clone());
            }
            resp.context_menu(|ui| {
                ui.set_width(220.0);
                self.copy_flow_entries(ui, &f.id);
            });
        });
        table.chosen = chosen;
        self.architecture.flow_index.table = table;
        if let Some(f) = open {
            self.show_flow(&f, None);
        }
    }

    fn about_flow(&mut self, ui: &mut Ui) {
        let one = self.architecture.flow_index.table.chosen.one().cloned();
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let Some(f) = one.and_then(|id| m.flows.get(&id).cloned()) else {
            ui.add_space(30.0);
            ui.label(RichText::new(t("arch.choose_flow_row", "Click a flow to see what it's about. A double click opens it.")).weak());
            return;
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("arch.flow", "Flow")).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let on = self.is_pinned(&f.id);
                let label = if on { fill("arch.unpin", "Unpin {name}", &[("name", &f.name)]) } else { fill("arch.pin", "Pin {name}", &[("name", &f.name)]) };
                if icon_button(ui, if on { icons::STAR_FULL } else { icons::STAR }, &label, false, true, 26.0, "").clicked() {
                    self.toggle_pin(&f.id);
                }
            });
        });
        if self.view {
            ui.label(visual(&f.name));
        } else {
            self.text_field(ui, (Kind::Flow, f.id.as_str()), "name", &f.name, t("arch.name", "Name"), 1);
            self.text_field(ui, (Kind::Flow, f.id.as_str()), "description", &f.description, t("arch.description", "Description"), 2);
        }
        ui.horizontal(|ui| {
            if first_button(ui, t("arch.open", "Open"), vec2(80.0, 26.0)).clicked() {
                self.show_flow(&f.id, None);
            }
            let play = egui::Button::new(t("arch.play", "Play")).min_size(vec2(80.0, 26.0));
            if ui.add_enabled(!f.steps.is_empty(), play).clicked() {
                self.show_flow(&f.id, None);
                self.play_flow(&f.id, None);
            }
            ui.menu_button(t("arch.copy_as", "Copy as…"), |ui| {
                ui.set_width(220.0);
                self.copy_flow_entries(ui, &f.id);
            });
        });
        let who = super::worked::names_of(self.people_at().get(&f.id));
        if !who.is_empty() {
            wrapped(ui, &visual(&fill("arch.by_people", "By {names}", &[("names", &who)])), |t| t.size(12.0).weak());
        }
        if let Some(d) = m.diagrams.get(&f.diagram) {
            head(ui, t("arch.diagram", "Diagram"));
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 130.0), Sense::click());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, fill("arch.open_diagram", "Open the diagram {name}", &[("name", &d.name)])));
            ui.painter().rect(r, 6.0, ui.visuals().extreme_bg_color, ui.visuals().window_stroke, egui::StrokeKind::Inside);
            self.diagram_picture(ui, d, Rect::from_min_max(r.min, r.max).shrink(5.0), &web_time::Instant::now());
            if resp.clicked() {
                self.show_diagram(&d.id);
            }
            let place = m.objects.get(&d.scope).map(|o| parent_name(&m, o)).unwrap_or_default();
            ui.label(RichText::new(visual(&format!("{} · {}", d.name, place))).size(12.0).weak());
        }
        let troubles = flows::troubles(&m, &f);
        if !troubles.is_empty() {
            head(ui, t("arch.to_mend", "To mend"));
            for (id, x) in &troubles {
                let Some(s) = flows::step(&f.steps, id) else { continue };
                if Self::way(ui, FLOWS, &visual(&step_name(&m, s)), true) {
                    self.show_flow(&f.id, Some(id));
                }
                wrapped(ui, trouble_text(&s.kind, *x), |t| t.size(11.5).weak());
            }
        }
        for (title, list) in [
            (t("arch.leads_here", "Flows that lead here"), leading_to(&m, &f.id)),
            (t("arch.leads_on", "It leads to"), crate::architecture::inventory::led_to(&f)),
        ] {
            let list: Vec<&Arc<Flow>> = list.iter().filter_map(|x| m.flows.get(x)).collect();
            if !list.is_empty() {
                head(ui, title);
                for x in list {
                    if Self::way(ui, FLOWS, &visual(&x.name), true) {
                        self.architecture.flow_index.table.chosen.only(&x.id);
                    }
                }
            }
        }
        if !self.view {
            ui.add_space(6.0);
            ui.separator();
            if ui.button(t("arch.duplicate", "Duplicate")).clicked() {
                self.duplicate_flow(&f.id);
            }
            if danger_item(ui, t("arch.delete_flow", "Delete flow")) {
                self.delete_flow(&f.id);
            }
        }
    }

    /// The flows that tell of an object or a connection, each leading to the first step that does.
    pub(super) fn told_in_flows(&mut self, ui: &mut Ui, id: &str) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let mut all: Vec<Arc<Flow>> = crate::architecture::inventory::told_in(&m, id).iter().filter_map(|f| m.flows.get(f).cloned()).collect();
        if all.is_empty() {
            return;
        }
        all.sort_by_cached_key(|f| plain_name(&f.name));
        ui.add_space(4.0);
        ui.label(RichText::new(t("arch.told_in", "Flows that tell of it")).size(12.0).weak());
        for f in all {
            if Self::way(ui, FLOWS, &visual(&f.name), true) {
                let step = flows::all(&f.steps).into_iter().find(|s| crate::architecture::inventory::tells_of(s, id)).map(|s| s.id.clone());
                self.show_flow(&f.id, step.as_deref());
            }
        }
    }
}
