//! The page with the technologies: those of the model by how much they're used, and all that the app knows of.

use super::inspector::{Picked, head, pick_from};
use super::knowledge::{add_field, from_catalog, is_taken};
use super::objects::{looker, count_line, nothing_here, paint_text, square};
use super::table::{Col, Pressed, Table, cell, ground};
use crate::app::{App, Ask};
use crate::architecture::inventory::{self, Column, Filter, Sort, Want};
use crate::architecture::technologies::{self, BadPicture};
use crate::architecture::{Command, Id, Kind, Record, Technology, plain_name};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::{Files, new_id};
use crate::ui::{accent, danger_item, first_button};
use egui::{RichText, Sense, Ui, vec2};
use serde_json::json;
use std::path::Path;
use std::sync::Arc;

pub struct Technologies {
    pub table: Table,
    /// Whether it's all that the app knows of, and which of these is chosen.
    pub catalog: bool,
    known: Table,
    search: String,
    /// What the next picture is for.
    pub(super) picture_for: Option<Id>,
}

impl Default for Technologies {
    fn default() -> Self {
        let mut table = Table::default();
        // the most used first
        table.sort = Sort { by: Column::Usage, down: true };
        Technologies { table, catalog: false, known: Table::default(), search: String::new(), picture_for: None }
    }
}

impl App {
    pub(super) fn technologies_page(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            looker(ui, &mut self.architecture.technologies.search, t("arch.search_technologies", "Search technologies..."));
            let n = self.session().map_or(0, |s| s.model().technologies.len());
            let own = fill("arch.own_technologies", "In this project ({count})", &[("count", &n.to_string())]);
            let all = fill("arch.catalog", "Catalog ({count})", &[("count", &technologies::CATALOG.len().to_string())]);
            let v = &mut self.architecture.technologies;
            ui.selectable_value(&mut v.catalog, false, own);
            ui.selectable_value(&mut v.catalog, true, all);
            if !self.architecture.technologies.catalog {
                self.domain_pick(ui, "domain of the page");
            }
        });
        ui.add_space(4.0);
        if self.architecture.technologies.catalog {
            self.split(ui, Self::catalog_table, Self::about_known);
        } else {
            self.split(ui, Self::technologies_table, Self::about_technology);
        }
    }

    fn technologies_table(&mut self, ui: &mut Ui) {
        let mut table = std::mem::take(&mut self.architecture.technologies.table);
        let uses = self.uses_now();
        let Some(m) = self.session().map(|s| s.model()) else { return };
        table.chosen.keep(|id| m.technologies.contains_key(id));
        let wanted = plain_name(&self.architecture.technologies.search);
        let mut rows = inventory::ranked(m, &uses);
        rows.retain(|(id, _)| [&m.technologies[id].name, &m.technologies[id].description].iter().any(|s| plain_name(s).contains(&wanted)));
        match (table.sort.by, table.sort.down) {
            (Column::Usage, true) => {}
            (Column::Usage, false) => rows.reverse(),
            (_, down) => {
                rows.sort_by_cached_key(|(id, _)| (plain_name(&m.technologies[id].name), id.clone()));
                if down {
                    rows.reverse();
                }
            }
        }
        let of = m.technologies.len();
        count_line(ui, rows.len(), of, 0);
        if rows.is_empty() {
            let about = (t("arch.no_technologies", "There are no technologies yet"), t("arch.no_technologies_about", "Take some from the catalog, or add them at the side of an object."));
            if nothing_here(ui, of == 0, about) {
                self.architecture.technologies.search.clear();
            }
            self.architecture.technologies.table = table;
            return;
        }
        let ids: Vec<Id> = rows.iter().map(|r| r.0.clone()).collect();
        if self.dialog.is_none() && table.keys(ui, &ids) == Some(Pressed::Delete) && !self.view {
            self.ask_delete_all(Kind::Technology, &table.chosen.ids[..1]);
        }
        if let Some(last) = table.chosen.ids.last().cloned().filter(|_| table.chosen.ids.len() > 1) {
            table.chosen.only(&last);
        }
        let cols = [
            Col { name: t("arch.name", "Name"), width: -1.6, sort: Some(Column::Name) },
            Col { name: t("arch.used_by", "Used by"), width: 190.0, sort: Some(Column::Usage) },
            Col { name: t("arch.description", "Description"), width: -2.4, sort: None },
        ];
        let mut chosen = std::mem::take(&mut table.chosen);
        table.show(ui, &cols, rows.len(), |ui, i, r, cells| {
            let Some(tech) = self.session().and_then(|s| s.model().technologies.get(&rows[i].0)) else { return };
            let resp = ground(ui, r, &tech.id, &fill("arch.technology_row", "{name}, technology", &[("name", &tech.name)]), chosen.has(&tech.id));
            let (ink, weak) = (ui.visuals().text_color(), ui.visuals().weak_text_color());
            if let Some(i) = self.technology_icon(ui.ctx(), tech) {
                i.paint(ui.painter(), square(cells[0].left() + 10.0, r, 19.0), true);
            }
            cell(ui.painter(), cells[0].with_min_x(cells[0].left() + 28.0), &visual(&tech.name), ink, 13.5);
            cell(ui.painter(), cells[1], &super::tags::uses_text(rows[i].1), weak, 12.5);
            paint_text(ui, cells[2], &tech.description, ink);
            if resp.clicked() {
                chosen.only(&tech.id);
            }
        });
        table.chosen = chosen;
        self.architecture.technologies.table = table;
    }

    fn about_technology(&mut self, ui: &mut Ui) {
        let one = self.architecture.technologies.table.chosen.one().cloned();
        let tech = one.and_then(|id| self.session()?.model().technologies.get(&id).cloned());
        let edit = !self.view;
        if let Some(tech) = &tech {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
                match self.technology_icon(ui.ctx(), tech) {
                    Some(i) => i.paint(ui.painter(), r, true),
                    None => {
                        icons::paint(ui.painter(), r.shrink(5.0), icons::IMAGE, ui.visuals().weak_text_color(), 1.3);
                    }
                }
                ui.label(RichText::new(visual(&tech.name)).size(16.0));
            });
            if tech.custom && self.session().is_some_and(|s| !s.project().files.contains_key(&tech.icon)) {
                ui.colored_label(crate::ui::bad(ui), t("arch.picture_gone", "Its picture isn't in the project any more."));
            }
            if edit {
                let of = (Kind::Technology, tech.id.as_str());
                self.text_field(ui, of, "name", &tech.name, t("arch.name", "Name"), 1);
                self.text_field(ui, of, "description", &tech.description, t("arch.description", "Description"), 3);
                self.text_field(ui, of, "url", &tech.url, t("arch.address", "Address"), 1);
                self.text_field(ui, of, "docs", &tech.docs, t("arch.docs_address", "Address of its documentation"), 1);
                self.text_field(ui, of, "news", &tech.news, t("arch.news_address", "Address of what's new"), 1);
                ui.horizontal_wrapped(|ui| {
                    if ui.button(t("arch.choose_picture", "Choose a picture…")).clicked() {
                        self.architecture.technologies.picture_for = Some(tech.id.clone());
                        self.ask = Some(Ask::Picture);
                    }
                    if tech.custom && ui.button(t("arch.use_letters", "Use letters")).clicked() {
                        self.patch(&format!("Change icon of {}", tech.name), Kind::Technology, &tech.id, json!({ "custom": null, "icon": null }));
                    }
                    self.web_page_button(ui, tech);
                });
            } else {
                ui.label(visual(&tech.description));
            }
            self.technology_ways(ui, tech);
            self.use_ways(ui, &tech.id, Filter { technology: Want::One(tech.id.clone()), ..Default::default() });
            if edit {
                self.replace_part(ui, tech);
                ui.add_space(6.0);
                ui.separator();
                if danger_item(ui, t("arch.delete_technology", "Delete technology…")) {
                    self.ask_delete_all(Kind::Technology, std::slice::from_ref(&tech.id));
                }
                ui.add_space(12.0);
            }
        }
        if edit {
            head(ui, t("arch.more_technologies", "Another technology"));
            if let Some(name) = add_field(ui, "technology", t("arch.new_technology", "New technology")) {
                let Some(m) = self.session().map(|s| s.model()) else { return };
                if is_taken(&name, m.technologies.values().map(|t| &t.name)) {
                    return self.tell(fill("arch.taken", "There's already one called “{name}”", &[("name", &name)]));
                }
                let id = new_id();
                // one that's known by this name gets its icon
                let known = technologies::CATALOG.iter().find(|k| plain_name(k.name) == plain_name(&name));
                let new = known.map_or_else(|| Technology { id: id.clone(), name: name.clone(), ..Default::default() }, |k| k.record(id.clone()));
                if self.carry_out(&format!("Add technology {name}"), vec![Command::Put { record: Record::Technology(Arc::new(new)) }]) {
                    self.architecture.technologies.table.chosen.only(&id);
                }
            }
        }
    }

    /// Its pages, as far as their addresses are known.
    fn technology_ways(&mut self, ui: &mut Ui, tech: &Technology) {
        for (url, name) in [(&tech.url, t("arch.open_page", "Open its page")), (&tech.docs, t("arch.open_docs", "Open its documentation")), (&tech.news, t("arch.open_news", "See what's new"))] {
            if !url.trim().is_empty() && Self::way(ui, icons::OPEN_LINK, name, true) {
                self.ask_open(url);
            }
        }
    }

    /// Has what uses this one use another.
    fn replace_part(&mut self, ui: &mut Ui, tech: &Technology) {
        let Some(m) = self.session().map(|s| s.model()) else { return };
        let used = inventory::uses(m, None).get(&tech.id).is_some_and(|u| u.all() > 0);
        if !used || m.technologies.len() < 2 {
            return;
        }
        let all = super::objects::all_or(ui, None, || m.technologies.values().filter(|t| t.id != tech.id).map(|t| (t.id.clone(), t.name.clone())).collect());
        let label = t("arch.replace_with", "Replace everywhere with…");
        head(ui, t("arch.replace", "Replace"));
        if let Some(Picked::One(new)) = pick_from(ui, "replace", label, None, label, all, (false, false)) {
            let Some(m) = self.session().map(|s| s.model()) else { return };
            let c = inventory::replace_technology(m, &tech.id, &new);
            let label = format!("Replace {} with {}", tech.name, m.name_of(Kind::Technology, &new));
            self.carry_out(&label, c);
        }
    }

    /// Gives a technology a picture from a file. It's checked, made small, and kept in the project.
    pub fn set_picture(&mut self, technology: &str, path: &Path) {
        let Some(tech) = self.session().and_then(|s| s.model().technologies.get(technology).cloned()) else { return };
        let bad = |e: BadPicture| match e {
            BadPicture::TooHeavy => t("arch.picture_heavy", "That picture has more than 4 MB"),
            BadPicture::TooLarge => t("arch.picture_large", "That picture has more than 4096 dots at one side"),
            BadPicture::Unreadable => t("arch.picture_bad", "That isn't a picture that can be read. Use PNG, JPEG, GIF, WebP, BMP or SVG."),
        };
        // not even read if it's too large
        let failed = |e: std::io::Error| crate::app::cant_open(&crate::app::file_name(path), &e.to_string());
        let read = || -> Result<_, String> {
            let heavy = std::fs::metadata(path).is_ok_and(|m| m.len() > technologies::MOST_BYTES as u64);
            if heavy {
                return Err(bad(BadPicture::TooHeavy).into());
            }
            technologies::picture(&crate::app::read_file(path).map_err(failed)?).map_err(|e| bad(e).into())
        };
        match read() {
            Err(e) => self.tell(e),
            Ok(file) => {
                let id = file.id.clone();
                if let Some(s) = self.session_mut() {
                    s.add_files(&Files::from([(id.clone(), Arc::new(file))]));
                }
                self.patch(&format!("Change icon of {}", tech.name), Kind::Technology, technology, json!({ "custom": true, "icon": id }));
            }
        }
    }

    /// The same for the one that was asked for.
    pub(crate) fn take_picture(&mut self, path: &Path) {
        if let Some(id) = self.architecture.technologies.picture_for.take() {
            self.set_picture(&id, path);
        }
    }

    fn catalog_table(&mut self, ui: &mut Ui) {
        let mut table = std::mem::take(&mut self.architecture.technologies.known);
        let mut rows = technologies::search(&self.architecture.technologies.search);
        if table.sort.by == Column::Type {
            rows.sort_by_key(|k| technologies::CATEGORIES.iter().position(|c| c.0 == k.category));
        }
        if table.sort.down {
            rows.reverse();
        }
        count_line(ui, rows.len(), technologies::CATALOG.len(), 0);
        if rows.is_empty() {
            if nothing_here(ui, false, ("", "")) {
                self.architecture.technologies.search.clear();
            }
            self.architecture.technologies.known = table;
            return;
        }
        let ids: Vec<Id> = rows.iter().map(|k| k.key.to_string()).collect();
        if self.dialog.is_none() {
            table.keys(ui, &ids);
        }
        if let Some(last) = table.chosen.ids.last().cloned().filter(|_| table.chosen.ids.len() > 1) {
            table.chosen.only(&last);
        }
        let cols = [
            Col { name: t("arch.name", "Name"), width: -1.6, sort: Some(Column::Name) },
            Col { name: t("arch.category", "Category"), width: 110.0, sort: Some(Column::Type) },
            Col { name: t("arch.description", "Description"), width: -2.6, sort: None },
            Col { name: "", width: 34.0, sort: None },
        ];
        let mut chosen = std::mem::take(&mut table.chosen);
        let mut add = None;
        table.show(ui, &cols, rows.len(), |ui, i, r, cells| {
            let k = rows[i];
            let resp = ground(ui, r, k.key, &fill("arch.known_row", "{name}, in the catalog", &[("name", k.name)]), chosen.has(k.key));
            let (ink, weak) = (ui.visuals().text_color(), ui.visuals().weak_text_color());
            if let Some(i) = self.technology_icon(ui.ctx(), &k.record(Id::new())) {
                i.paint(ui.painter(), square(cells[0].left() + 10.0, r, 19.0), true);
            }
            cell(ui.painter(), cells[0].with_min_x(cells[0].left() + 28.0), k.name, ink, 13.5);
            cell(ui.painter(), cells[1], k.category, weak, 12.5);
            cell(ui.painter(), cells[2], k.about, ink.gamma_multiply(0.8), 12.5);
            if cells[3].is_positive() && self.session().is_some_and(|s| technologies::in_model(s.model(), k).is_some()) {
                icons::paint(ui.painter(), square(cells[3].center().x, r, 14.0), icons::TICK, accent(ui.visuals().dark_mode), 1.6);
            }
            if resp.clicked() {
                chosen.only(k.key);
            }
            if resp.double_clicked() {
                add = Some(k.key);
            }
        });
        table.chosen = chosen;
        self.architecture.technologies.known = table;
        if let Some(k) = add.filter(|_| !self.view) {
            self.add_known(k);
        }
    }

    fn add_known(&mut self, key: &str) {
        let Some((_, put)) = self.session().and_then(|s| from_catalog(s.model(), key)) else { return };
        if let (Some(c), Some(k)) = (put, technologies::find(key)) {
            self.carry_out(&format!("Add technology {}", k.name), vec![c]);
        }
    }

    fn about_known(&mut self, ui: &mut Ui) {
        let one = self.architecture.technologies.known.chosen.one().and_then(|k| technologies::find(k));
        let Some(k) = one else {
            ui.add_space(30.0);
            let about = t("arch.catalog_about", "Choose one to see what it is and to add it to the project. The icons are the app's own and no logos: you can give each a picture.");
            ui.label(RichText::new(about).weak());
            return;
        };
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
            if let Some(i) = self.technology_icon(ui.ctx(), &k.record(Id::new())) {
                i.paint(ui.painter(), r, true);
            }
            ui.label(RichText::new(k.name).size(16.0));
        });
        ui.label(RichText::new(k.category).size(12.0).weak());
        ui.label(k.about);
        if Self::way(ui, icons::OPEN_LINK, t("arch.open_page", "Open its page"), true) {
            self.ask_open(k.url);
        }
        ui.add_space(6.0);
        let there = self.session().and_then(|s| technologies::in_model(s.model(), k)).map(|t| t.id.clone());
        match there {
            Some(id) => {
                if Self::way(ui, icons::TICK, t("arch.in_project", "In this project"), true) {
                    let v = &mut self.architecture.technologies;
                    v.catalog = false;
                    v.search.clear();
                    v.table.chosen.only(&id);
                }
            }
            None => {
                if !self.view && first_button(ui, t("arch.add_to_project", "Add to the project"), vec2(ui.available_width(), 28.0)).clicked() {
                    self.add_known(k.key);
                }
            }
        }
    }
}
