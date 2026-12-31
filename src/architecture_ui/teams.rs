//! The page with the teams and what each of them owns. A team is only a name: it lets nobody in anywhere.

use super::inspector::head;
use super::knowledge::{TEAM_COLORS, add_field, is_taken, new_team, shade};
use super::objects::{looker, count_line, nothing_here, paint_text};
use super::table::{Col, Pressed, Table, cell, ground};
use super::tags::{color_choice, uses_text};
use super::{Page, kind_icon};
use crate::app::App;
use crate::architecture::inventory::{Column, Filter, Want};
use crate::architecture::{Id, Kind, Object, Team, plain_name};
use crate::lang::{fill, t, visual};
use crate::ui::{danger_item, wrapped};
use egui::{RichText, Ui, pos2};
use serde_json::json;
use std::sync::Arc;

#[derive(Default)]
pub struct Teams {
    pub table: Table,
    search: String,
}

impl App {
    pub(super) fn teams_page(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            looker(ui, &mut self.architecture.teams.search, t("arch.search_teams", "Search teams..."));
            self.domain_pick(ui, "domain of the page");
        });
        ui.add_space(4.0);
        self.split(ui, Self::teams_table, Self::about_team);
    }

    fn teams_table(&mut self, ui: &mut Ui) {
        let mut table = std::mem::take(&mut self.architecture.teams.table);
        let uses = self.uses_now();
        let Some(m) = self.session().map(|s| s.model()) else { return };
        table.chosen.keep(|id| m.teams.contains_key(id));
        let owns = |t: &Team| uses.get(&t.id).copied().unwrap_or_default();
        let wanted = plain_name(&self.architecture.teams.search);
        let mut rows: Vec<Arc<Team>> = m.teams.values().filter(|t| plain_name(&t.name).contains(&wanted)).cloned().collect();
        rows.sort_by_cached_key(|t| (if table.sort.by == Column::Usage { owns(t).objects } else { 0 }, plain_name(&t.name), t.id.clone()));
        if table.sort.down {
            rows.reverse();
        }
        let of = m.teams.len();
        count_line(ui, rows.len(), of, 0);
        if rows.is_empty() {
            let about = (t("arch.no_teams", "There are no teams yet"), t("arch.no_teams_about", "Add one at the right. Then choose at the side of an object who owns it."));
            if nothing_here(ui, of == 0, about) {
                self.architecture.teams.search.clear();
            }
            self.architecture.teams.table = table;
            return;
        }
        let ids: Vec<Id> = rows.iter().map(|t| t.id.clone()).collect();
        if self.dialog.is_none() && table.keys(ui, &ids) == Some(Pressed::Delete) && !self.view {
            self.ask_delete_all(Kind::Team, &table.chosen.ids[..1]);
        }
        if let Some(last) = table.chosen.ids.last().cloned().filter(|_| table.chosen.ids.len() > 1) {
            table.chosen.only(&last);
        }
        let cols = [
            Col { name: t("arch.name", "Name"), width: -1.5, sort: Some(Column::Name) },
            Col { name: t("arch.owns", "Owns"), width: 110.0, sort: Some(Column::Usage) },
            Col { name: t("arch.description", "Description"), width: -2.5, sort: None },
        ];
        let mut chosen = std::mem::take(&mut table.chosen);
        let dark = self.prefs.dark;
        table.show(ui, &cols, rows.len(), |ui, i, r, cells| {
            let team = &rows[i];
            let resp = ground(ui, r, &team.id, &fill("arch.team_row", "{name}, team", &[("name", &team.name)]), chosen.has(&team.id));
            let (ink, weak) = (ui.visuals().text_color(), ui.visuals().weak_text_color());
            ui.painter().circle_filled(pos2(cells[0].left() + 7.0, r.center().y), 5.0, shade(if team.color.is_empty() { "#495057" } else { &team.color }, dark));
            cell(ui.painter(), cells[0].with_min_x(cells[0].left() + 20.0), &visual(&team.name), ink, 13.5);
            cell(ui.painter(), cells[1], &uses_text(owns(team)), weak, 12.5);
            paint_text(ui, cells[2], &team.description, ink);
            if resp.clicked() {
                chosen.only(&team.id);
            }
        });
        table.chosen = chosen;
        self.architecture.teams.table = table;
    }

    fn about_team(&mut self, ui: &mut Ui) {
        let one = self.architecture.teams.table.chosen.one().cloned();
        let team = one.and_then(|id| self.session()?.model().teams.get(&id).cloned());
        let edit = !self.view;
        if let Some(team) = &team {
            ui.label(RichText::new(t("arch.team", "Team")).strong());
            if edit {
                let of = (Kind::Team, team.id.as_str());
                self.text_field(ui, of, "name", &team.name, t("arch.name", "Name"), 1);
                head(ui, t("arch.color", "Color"));
                let now = if team.color.is_empty() { "#495057" } else { &team.color };
                if let Some(c) = color_choice(ui, "team color", now, &TEAM_COLORS, self.prefs.dark) {
                    self.patch(&format!("Change color of {}", team.name), Kind::Team, &team.id, json!({ "color": c }));
                }
                self.text_field(ui, of, "description", &team.description, t("arch.description", "Description"), 3);
            } else {
                ui.label(visual(&team.name));
                wrapped(ui, &team.description, |t| t);
            }
            if self.shared().is_some() {
                head(ui, t("arch.members_of_team", "Who's in it"));
                self.members_part(ui, &team.id, true);
            }
            let domain = self.chosen_domain();
            let mut owned: Vec<Arc<Object>> = self
                .session()
                .map(|s| s.model().objects.values().filter(|o| o.teams.contains(&team.id) && domain.as_ref().is_none_or(|d| o.domain == *d)).cloned().collect())
                .unwrap_or_default();
            owned.sort_by_cached_key(|o| plain_name(&o.name));
            head(ui, t("arch.owns", "Owns"));
            for o in owned.iter().take(50) {
                if Self::way(ui, kind_icon(o.kind), &visual(&o.name), true) {
                    return self.show_row(Kind::Object, &o.id);
                }
            }
            let all = if owned.is_empty() { t("arch.owns_nothing", "Nothing yet") } else { t("arch.show_in_table", "Show in the table") };
            if Self::way(ui, Page::Objects.icon(), all, !owned.is_empty()) {
                return self.show_rows(Page::Objects, Filter { team: Want::One(team.id.clone()), ..Default::default() });
            }
            if edit {
                ui.add_space(6.0);
                ui.separator();
                if danger_item(ui, t("arch.delete_team", "Delete team…")) {
                    self.ask_delete_all(Kind::Team, std::slice::from_ref(&team.id));
                }
                ui.add_space(12.0);
            }
        }
        if edit {
            head(ui, t("arch.more_teams", "Another team"));
            if let Some(name) = add_field(ui, "team", t("arch.new_team", "New team")) {
                let Some(m) = self.session().map(|s| s.model()) else { return };
                if is_taken(&name, m.teams.values().map(|t| &t.name)) {
                    return self.tell(fill("arch.taken", "There's already one called “{name}”", &[("name", &name)]));
                }
                let (id, c) = new_team(m, &name);
                if self.carry_out(&format!("Add team {name}"), vec![c]) {
                    self.architecture.teams.table.chosen.only(&id);
                }
            }
        }
        ui.add_space(10.0);
        let about = if self.shared().is_some() { t("arch.shared_teams_about", "Teams say who looks after what. What they own can be locked for others, and gives them no more access than they have.") } else { t("arch.teams_about", "Teams say who looks after what. They're only names here, and give nobody access to anything.") };
        ui.label(RichText::new(about).size(12.0).weak());
    }
}
