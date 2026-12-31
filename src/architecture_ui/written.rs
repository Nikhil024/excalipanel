//! What the pages for contracts, channels and documents share: who has a part in one, where it's named, and what of these there is at
//! the side of an object.

use super::inspector::{Picked, head, parent_name, search_pick};
use super::naming::icon_of;
use super::objects::{all_or, square};
use super::table::{cell, ground};
use super::{App, Page};
use crate::architecture::mentions::Named;
use crate::architecture::{Id, Kind, Model, ObjectKind, Record, plain_name};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::ui::{accent, icon_button};
use egui::{Rect, RichText, Sense, Ui, UiBuilder, pos2, vec2};
use serde_json::json;
use std::sync::Arc;

/// Where each record is named, and what it was worked out for.
#[derive(Default)]
pub struct NamedAt(Option<((u64, u64), Arc<Named>)>);

/// A row of a list with two lines.
pub(super) struct Line {
    pub id: Id,
    pub icon: &'static str,
    pub name: String,
    pub about: String,
    /// A short word at the right.
    pub word: String,
}

impl App {
    /// Goes to a contract, a channel or a document.
    pub fn show_written(&mut self, kind: Kind, id: &str) {
        let page = match kind {
            Kind::Contract => Page::Contracts,
            Kind::Channel => Page::Channels,
            _ => Page::Documents,
        };
        self.turn_to(page);
        let id = Some(Id::from(id));
        match kind {
            Kind::Contract => self.architecture.contracts = super::contracts::ContractsPage { chosen: id, ..Default::default() },
            Kind::Channel => {
                self.architecture.channels = Default::default();
                self.architecture.channels.table.chosen.only(id.as_deref().unwrap_or_default());
            }
            _ => self.architecture.documents = super::documents::DocumentsPage { chosen: id, ..Default::default() },
        }
        self.architecture.jump_to_chosen = true;
    }

    pub(super) fn named_at(&mut self) -> Arc<Named> {
        let Some(s) = self.session() else { return Default::default() };
        let of = (s.number(), s.state());
        if let Some((_, l)) = self.architecture.named_at.0.as_ref().filter(|n| n.0 == of) {
            return l.clone();
        }
        let l = Arc::new(Named::new(s.model()));
        self.architecture.named_at.0 = Some((of, l.clone()));
        l
    }

    /// A list on the left, and what's chosen in it beside, which has most of the room.
    pub(super) fn list_and_page(&mut self, ui: &mut Ui, wide: f32, list: impl FnOnce(&mut Self, &mut Ui), page: impl FnOnce(&mut Self, &mut Ui)) {
        let all = ui.available_rect_before_wrap();
        let wide = wide.min(all.width() * 0.42);
        let left = Rect::from_min_max(all.min, pos2(all.left() + wide, all.bottom()));
        let right = Rect::from_min_max(pos2(all.left() + wide + 20.0, all.top()), all.max);
        ui.scope_builder(UiBuilder::new().max_rect(left).id_salt("list"), |ui| list(self, ui));
        ui.painter().vline(left.right() + 10.0, right.y_range(), ui.visuals().widgets.noninteractive.bg_stroke);
        ui.scope_builder(UiBuilder::new().max_rect(right).id_salt("chosen"), |ui| page(self, ui));
    }

    /// Shows rows with two lines, and gives the one that was clicked, or gone to with the arrow keys.
    pub(super) fn line_list(&mut self, ui: &mut Ui, salt: &str, rows: &[Line], chosen: Option<&Id>) -> Option<Id> {
        const ROW: f32 = 44.0;
        let mut now = None;
        let at = chosen.and_then(|c| rows.iter().position(|r| r.id == *c));
        let mut jump = if std::mem::take(&mut self.architecture.jump_to_chosen) { at } else { None };
        if self.dialog.is_none() && self.architecture.writing.is_none() && !ui.ctx().egui_wants_keyboard_input() && !egui::Popup::is_any_open(ui.ctx()) && !rows.is_empty() {
            let by = ui.input(|i| i32::from(i.key_pressed(egui::Key::ArrowDown)) - i32::from(i.key_pressed(egui::Key::ArrowUp)));
            if by != 0 {
                let to = at.map_or(0, |a| (a as i32 + by).clamp(0, rows.len() as i32 - 1) as usize);
                now = Some(rows[to].id.clone());
                jump = Some(to);
            }
        }
        ui.spacing_mut().item_spacing.y = 1.0;
        let mut area = egui::ScrollArea::vertical().id_salt(salt).auto_shrink(false);
        if let Some(i) = jump {
            // near the middle, whichever it is
            area = area.vertical_scroll_offset(((i as f32 + 0.5) * (ROW + 1.0) - ui.available_height() / 2.0).max(0.0));
        }
        area.show_rows(ui, ROW, rows.len(), |ui, seen| {
            for l in &rows[seen] {
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width() - 10.0, ROW), Sense::hover());
                let resp = ground(ui, r, &l.id, &if l.word.is_empty() { l.name.clone() } else { format!("{}, {}", l.name, l.word) }, chosen == Some(&l.id));
                let v = ui.visuals();
                let line = |top: f32, bottom: f32, right: f32| Rect::from_min_max(pos2(r.left() + 32.0, r.top() + top), pos2(r.right() - right, r.top() + bottom));
                icons::paint(ui.painter(), square(r.left() + 16.0, r, 16.0), l.icon, accent(v.dark_mode), 1.2);
                let g = ui.painter().layout_no_wrap(l.word.clone(), egui::FontId::proportional(11.0), v.weak_text_color());
                let word = if l.word.is_empty() { 0.0 } else { g.size().x + 14.0 };
                cell(ui.painter(), line(3.0, 23.0, word + 4.0), &visual(&l.name), v.text_color(), 13.5);
                cell(ui.painter(), line(22.0, 41.0, 8.0), &visual(&l.about), v.weak_text_color(), 11.5);
                ui.painter().galley(pos2(r.right() - word + 6.0, r.top() + 7.0), g, v.weak_text_color());
                if resp.clicked() {
                    now = Some(l.id.clone());
                }
            }
        });
        now
    }

    /// Records that something is linked with, each with a way there and one to take it off, and a list to add others from.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn linked(&mut self, ui: &mut Ui, (kind, id): (Kind, &str), field: &'static str, of: Kind, now: &[Id], title: &str, add: &str) {
        if now.is_empty() && self.view {
            return;
        }
        head(ui, title);
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let (mut go, mut left) = (None, None);
        for x in now {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let name = shown_name(&m, of, x);
                let more = if self.view { 0.0 } else { 26.0 };
                ui.scope(|ui| {
                    ui.set_max_width(ui.available_width() - more);
                    if Self::way(ui, icon_of(&m, of, x), &visual(&name), true) {
                        go = Some(x.clone());
                    }
                });
                if !self.view && icon_button(ui, icons::CLOSE, &fill("arch.take_away", "Remove {name}", &[("name", &name)]), false, true, 22.0, "").clicked() {
                    left = Some(x.clone());
                }
            });
        }
        let name = m.name_of(kind, id);
        if !self.view {
            let own = |o: &crate::architecture::Object| !matches!(o.kind, ObjectKind::Root | ObjectKind::Instance) && !now.contains(&o.id);
            let all = || -> Vec<(Id, String)> {
                match of {
                    Kind::Object => m.objects.values().filter(|o| own(o)).map(|o| (o.id.clone(), parent_name(&m, o))).collect(),
                    Kind::Diagram => m.diagrams.values().filter(|d| !now.contains(&d.id)).map(|d| (d.id.clone(), d.name.clone())).collect(),
                    _ => m.decisions.values().filter(|d| !now.contains(&d.id)).map(|d| (d.id.clone(), format!("{}. {}", d.number, d.title))).collect(),
                }
            };
            let all = all_or(ui, None, all);
            if let Some(Picked::One(x)) = search_pick(ui, &format!("link {field}"), add, None, add, all, false) {
                let mut l = now.to_vec();
                l.push(x);
                self.patch(&format!("Link {name}"), kind, id, json!({ field: l }));
            }
        }
        if let Some(x) = left {
            self.patch(&format!("Unlink from {name}"), kind, id, json!({ field: now.iter().filter(|i| **i != x).collect::<Vec<_>>() }));
        }
        if let Some(x) = go {
            self.go_to_record(of, &x);
        }
    }

    /// The texts that name a record.
    pub(super) fn mentioned_in(&mut self, ui: &mut Ui, id: &str) {
        let all = self.named_at();
        let at = all.at(id);
        if at.is_empty() {
            return;
        }
        ui.add_space(4.0);
        ui.label(RichText::new(t("arch.mentioned_in", "Mentioned in")).size(12.0).weak());
        self.ways_to(ui, "mentioned in", at.iter().map(|(k, i)| (*k, i.clone())).collect());
    }

    /// A list that leads to each. A long one can be scrolled.
    fn ways_to(&mut self, ui: &mut Ui, salt: &str, all: Vec<(Kind, Id)>) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let mut go = None;
        egui::ScrollArea::vertical().id_salt(salt).max_height(24.0 * 7.5).show_rows(ui, 24.0, all.len(), |ui, seen| {
            for (k, i) in &all[seen] {
                let name = if *k == Kind::Connection { super::connection_name(&m, i) } else { shown_name(&m, *k, i) };
                if Self::way(ui, icon_of(&m, *k, i), &visual(&name), true) {
                    go = Some((*k, i.clone()));
                }
            }
        });
        if let Some((k, i)) = go {
            self.go_to_record(k, &i);
        }
    }

    /// The contracts, channels and documents that an object or a diagram has a part in, and which texts name it.
    pub(super) fn written_about(&mut self, ui: &mut Ui, kind: Kind, id: &str) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let has = |l: &[Id]| l.iter().any(|i| i == id);
        let by_name = |mut l: Vec<(Kind, Id)>| { l.sort_by_cached_key(|(k, i)| plain_name(&m.name_of(*k, i))); l };
        let contracts = |of: fn(&crate::architecture::Contract) -> &[Id]| by_name(m.contracts.values().filter(|c| has(of(c))).map(|c| (Kind::Contract, c.id.clone())).collect());
        let channels = |of: fn(&crate::architecture::Channel) -> &[Id]| by_name(m.channels.values().filter(|c| has(of(c))).map(|c| (Kind::Channel, c.id.clone())).collect());
        let documents = by_name(m.documents.values().filter(|d| has(&d.objects) || has(&d.diagrams) || has(&d.decisions)).map(|d| (Kind::Document, d.id.clone())).collect());
        let lists = [
            (t("arch.offers_contracts", "Contracts that it offers"), contracts(|c| &c.providers)),
            (t("arch.uses_contracts", "Contracts that it uses"), contracts(|c| &c.consumers)),
            (t("arch.stands_for_channel", "Stands for the channel"), channels(|c| c.object.as_slice())),
            (t("arch.puts_into", "Puts messages into"), channels(|c| &c.producers)),
            (t("arch.takes_from", "Takes messages from"), channels(|c| &c.consumers)),
            (t("arch.documents_about", "Documents about it"), documents),
        ];
        for (i, (title, l)) in lists.into_iter().enumerate().filter(|x| !x.1.1.is_empty()) {
            ui.add_space(4.0);
            ui.label(RichText::new(title).size(12.0).weak());
            self.ways_to(ui, &format!("written {i}"), l);
        }
        self.mentioned_in(ui, id);
        if self.view || !matches!(kind, Kind::Object | Kind::Diagram) {
            return;
        }
        let more = egui::Button::new(RichText::new(t("arch.write_about_it", "Write about it")).size(13.0)).right_text(RichText::new("+").weak());
        let b = ui.add_sized(vec2(ui.available_width(), 24.0), more);
        let object = kind == Kind::Object;
        egui::Popup::menu(&b).show(|ui| {
            ui.set_width(200.0);
            if crate::ui::item(ui, t("arch.new_document", "New document"), "") {
                self.new_document(Some((kind, id.into())));
            }
            if crate::ui::item(ui, t("arch.new_decision", "New decision"), "") {
                self.new_decision(Some((kind, id.into())));
            }
            if object && crate::ui::item(ui, t("arch.new_contract_offered", "New contract that it offers"), "") {
                self.new_contract(Some(id.into()));
            }
            if object && crate::ui::item(ui, t("arch.new_channel_into", "New channel that it puts messages into"), "") {
                self.new_channel(Some(id.into()));
            }
        });
    }

    /// What can be done with one of these as a whole.
    pub(super) fn written_end(&mut self, ui: &mut Ui, kind: Kind, id: &str, delete: &str) {
        self.mentioned_in(ui, id);
        let n = self.history_count(kind, id);
        if n > 0 && Self::way(ui, super::history::CLOCK, &fill("arch.history_n", "History ({n})", &[("n", &n.to_string())]), true) {
            return self.show_history_of(kind, id);
        }
        if !self.view {
            ui.add_space(6.0);
            ui.separator();
            if crate::ui::danger_item(ui, delete) {
                self.ask_delete(kind, id);
            }
        }
        ui.add_space(12.0);
    }
}

/// What something is called in a list.
pub(super) fn shown_name(m: &Model, kind: Kind, id: &str) -> String {
    match m.get(kind, id) {
        Some(Record::Decision(d)) => format!("{}. {}", d.number, d.title),
        Some(r) => m.title(&r),
        None => t("arch.is_gone", "gone").into(),
    }
}
