//! The page with the tags, in the groups they're in.

use super::inspector::{head, pick};
use super::knowledge::{add_field, is_taken, new_tag, tag_colors};
use super::objects::{looker, count_line, nothing_here, square};
use super::table::{Col, Pressed, Table, cell, ground, pill};
use crate::app::App;
use crate::architecture::inventory::{self, Filter, Uses, Want};
use crate::architecture::{Command, Id, Kind, Record, Tag, TagGroup, plain_name};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::new_id;
use crate::ui::{danger_item, icon_button, palette};
use egui::{RichText, Ui, vec2};
use serde_json::json;
use std::sync::Arc;

#[derive(Default)]
pub struct Tags {
    pub table: Table,
    search: String,
}

/// What `TagGroup.icon` can say, with how it looks. The first is for those that say nothing or something else.
const ICONS: [(&str, &str); 16] = [
    ("tag", "M3 3 L10 3 L17 10 L10 17 L3 10 Z O6.5 6.5 1.2 1.2"),
    ("shield", "M10 2.5 L16.5 5 L16.5 10 C16.5 14 13.5 16.5 10 17.8 C6.5 16.5 3.5 14 3.5 10 L3.5 5 Z"),
    ("warning", "M10 3 L18 16.5 L2 16.5 Z M10 8 L10 12 O10 14.3 .5 .5"),
    ("lock", icons::LOCK),
    ("star", icons::STAR),
    ("flag", "M4.5 18 L4.5 3 M4.5 3.5 L15.5 3.5 L13 7 L15.5 10.5 L4.5 10.5"),
    ("bolt", "M11 2.5 L4.5 11.5 L9.5 11.5 L9 17.5 L15.5 8.5 L10.5 8.5 Z"),
    ("clock", "O10 10 7.5 7.5 M10 5.5 L10 10 L13 12"),
    ("cloud", "M6 15.5 C1 15.5 1.5 9 6 9.3 C6.5 3.5 14.5 4 14.3 9 C19 9 18.8 15.5 14.5 15.5 Z"),
    ("people", "O7 6.5 3 3 M1.5 16.5 C1.5 10.5 12.5 10.5 12.5 16.5 M12.5 4 C16.5 4 16.5 9.5 12.5 9.5 M14 11.5 C17 12 18.5 13.5 18.5 16.5"),
    ("money", "O10 10 7.5 7.5 M12.8 7.2 C11.5 5.6 7.4 6 7.5 8.2 C7.6 10.6 12.6 9.4 12.6 12 C12.6 14.3 8.3 14.6 7 12.6 M10 4.6 L10 15.4"),
    ("eye", icons::EYE),
    ("map", icons::MAP),
    ("magnet", icons::MAGNET),
    ("tick", icons::TICK),
    ("folder", icons::FOLDER),
];

fn icon(name: &str) -> &'static str {
    ICONS.iter().find(|i| i.0 == name).unwrap_or(&ICONS[0]).1
}

#[derive(Clone)]
enum Line {
    Group(Arc<TagGroup>, usize),
    Tag(Arc<Tag>),
}

impl Line {
    fn id(&self) -> &Id {
        match self {
            Line::Group(g, _) => &g.id,
            Line::Tag(t) => &t.id,
        }
    }
}

/// How often something is used, in words.
pub(super) fn uses_text(u: Uses) -> String {
    let count = |n: usize, one: &'static str, many: String| match n {
        0 => None,
        1 => Some(one.to_string()),
        _ => Some(many),
    };
    let objects = fill("arch.n_objects", "{count} objects", &[("count", &u.objects.to_string())]);
    let lines = fill("arch.n_connections", "{count} connections", &[("count", &u.connections.to_string())]);
    let all = [count(u.objects, t("arch.single_object", "1 object"), objects), count(u.connections, t("arch.one_connection_long", "1 connection"), lines)];
    let all: Vec<String> = all.into_iter().flatten().collect();
    if all.is_empty() { t("arch.not_used", "Not used").into() } else { all.join(", ") }
}

impl App {
    pub(super) fn tags_page(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            looker(ui, &mut self.architecture.tags.search, t("arch.search_tags", "Search tags..."));
            self.domain_pick(ui, "domain of the page");
        });
        ui.add_space(4.0);
        self.split(ui, Self::tags_table, Self::about_tag);
    }

    fn tag_lines(&self) -> Vec<Line> {
        let Some(m) = self.session().map(|s| s.model()) else { return vec![] };
        let wanted = plain_name(&self.architecture.tags.search);
        let mut out = vec![];
        for (g, tags) in inventory::tags_in_order(m) {
            let all = plain_name(&g.name).contains(&wanted);
            let of = tags.len();
            let tags: Vec<_> = tags.into_iter().filter(|t| all || plain_name(&t.name).contains(&wanted)).map(Line::Tag).collect();
            if all || !tags.is_empty() {
                out.push(Line::Group(g, of));
                out.extend(tags);
            }
        }
        out
    }

    fn tags_table(&mut self, ui: &mut Ui) {
        let lines = self.tag_lines();
        let mut table = std::mem::take(&mut self.architecture.tags.table);
        let uses = self.uses_now();
        let Some(s) = self.session() else { return };
        let m = s.model();
        table.chosen.keep(|id| m.tags.contains_key(id) || m.tag_groups.contains_key(id));
        let shown = lines.iter().filter(|l| matches!(l, Line::Tag(_))).count();
        count_line(ui, shown, m.tags.len(), 0);
        let empty = m.tag_groups.is_empty();
        if lines.is_empty() {
            let about = (t("arch.no_tags", "There are no tags yet"), t("arch.no_tags_about", "Make a group at the right, such as Risk, and then its tags."));
            if nothing_here(ui, empty, about) {
                self.architecture.tags.search.clear();
            }
        } else {
            let ids: Vec<Id> = lines.iter().map(|l| l.id().clone()).collect();
            if self.dialog.is_none() && table.keys(ui, &ids) == Some(Pressed::Delete) && !self.view {
                let one = table.chosen.ids.last().cloned();
                self.delete_label(one.as_ref());
            }
            // one at a time, as groups and tags aren't changed alike
            if let Some(last) = table.chosen.ids.last().cloned().filter(|_| table.chosen.ids.len() > 1) {
                table.chosen.only(&last);
            }
            let cols = [Col { name: t("arch.name", "Name"), width: -2.0, sort: None }, Col { name: t("arch.used_by", "Used by"), width: -1.0, sort: None }];
            let mut chosen = std::mem::take(&mut table.chosen);
            let dark = self.prefs.dark;
            table.show(ui, &cols, lines.len(), |ui, i, r, cells| {
                let l = &lines[i];
                let on = chosen.has(l.id());
                let (ink, weak) = (ui.visuals().text_color(), ui.visuals().weak_text_color());
                match l {
                    Line::Group(g, n) => {
                        let label = fill("arch.tag_group_row", "{name}, tag group", &[("name", &g.name)]);
                        let resp = ground(ui, r, &g.id, &label, on);
                        icons::paint(ui.painter(), square(cells[0].left() + 9.0, r, 16.0), icon(&g.icon), ink, 1.3);
                        cell(ui.painter(), cells[0].with_min_x(cells[0].left() + 24.0), &visual(&g.name), ink, 14.5);
                        let tags = if *n == 1 { t("arch.one_tag", "1 tag").to_string() } else { fill("arch.n_tags", "{count} tags", &[("count", &n.to_string())]) };
                        cell(ui.painter(), cells[1], &tags, weak, 12.5);
                        if resp.clicked() {
                            chosen.only(&g.id);
                        }
                    }
                    Line::Tag(tag) => {
                        let resp = ground(ui, r, &tag.id, &fill("arch.tag_row", "{name}, tag", &[("name", &tag.name)]), on);
                        let (fill, text) = tag_colors(&tag.color, dark);
                        let at = cells[0].with_min_x(cells[0].left() + 24.0);
                        if pill(ui.painter(), at, &visual(&tag.name), fill, text).is_none() {
                            cell(ui.painter(), at, &visual(&tag.name), ink, 12.5);
                        }
                        cell(ui.painter(), cells[1], &uses_text(uses.get(&tag.id).copied().unwrap_or_default()), weak, 12.5);
                        if resp.clicked() {
                            chosen.only(&tag.id);
                        }
                    }
                }
            });
            table.chosen = chosen;
        }
        self.architecture.tags.table = table;
    }

    fn delete_label(&mut self, id: Option<&Id>) {
        let Some((id, s)) = id.zip(self.session()) else { return };
        let kind = if s.model().tags.contains_key(id) { Kind::Tag } else { Kind::TagGroup };
        self.ask_delete_all(kind, std::slice::from_ref(id));
    }

    fn about_tag(&mut self, ui: &mut Ui) {
        let Some(m) = self.session().map(|s| s.model()) else { return };
        let one = self.architecture.tags.table.chosen.one().cloned();
        let tag = one.as_ref().and_then(|id| m.tags.get(id)).cloned();
        let group = one.as_ref().and_then(|id| m.tag_groups.get(id)).cloned();
        let edit = !self.view;
        if let Some(g) = &group {
            ui.label(RichText::new(t("arch.tag_group", "Tag group")).strong());
            if edit {
                self.text_field(ui, (Kind::TagGroup, &g.id), "name", &g.name, t("arch.name", "Name"), 1);
                head(ui, t("arch.icon", "Icon"));
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(1.0, 1.0);
                    for (name, path) in ICONS {
                        let on = name == g.icon || g.icon.is_empty() && name == "tag";
                        if icon_button(ui, path, &fill("arch.icon_named", "Icon {name}", &[("name", name)]), on, true, 26.0, "").clicked() && !on {
                            self.patch(&format!("Change icon of {}", g.name), Kind::TagGroup, &g.id, json!({ "icon": name }));
                        }
                    }
                });
                ui.add_space(4.0);
                if let Some(name) = add_field(ui, &g.id, t("arch.new_tag", "New tag")) {
                    self.add_tag(&name, &g.id);
                }
                self.order_buttons(ui, Kind::TagGroup, &g.id);
            } else {
                ui.label(visual(&g.name));
            }
        }
        if let Some(tag) = &tag {
            ui.label(RichText::new(t("arch.tag", "Tag")).strong());
            if edit {
                self.text_field(ui, (Kind::Tag, &tag.id), "name", &tag.name, t("arch.name", "Name"), 1);
                head(ui, t("arch.color", "Color"));
                let now = if tag.color.is_empty() { "#e9ecef" } else { &tag.color };
                if let Some(c) = color_choice(ui, "tag color", now, &super::knowledge::TAG_COLORS, self.prefs.dark) {
                    self.patch(&format!("Change color of {}", tag.name), Kind::Tag, &tag.id, json!({ "color": c }));
                }
                let groups: Vec<(Id, String)> = self.session().map(|s| inventory::tags_in_order(s.model()).into_iter().map(|g| (g.0.id.clone(), visual(&g.0.name))).collect()).unwrap_or_default();
                head(ui, t("arch.tag_group", "Tag group"));
                if let Some(g) = pick(ui, "group", t("arch.tag_group", "Tag group"), &tag.group, &groups) {
                    self.patch(&format!("Move {}", tag.name), Kind::Tag, &tag.id, json!({ "group": g }));
                }
                self.order_buttons(ui, Kind::Tag, &tag.id);
            } else {
                ui.label(visual(&tag.name));
            }
            self.use_ways(ui, &tag.id, Filter { tag: Want::One(tag.id.clone()), ..Default::default() });
        }
        if edit && (tag.is_some() || group.is_some()) {
            ui.add_space(6.0);
            ui.separator();
            let label = if tag.is_some() { t("arch.delete_tag", "Delete tag…") } else { t("arch.delete_tag_group", "Delete group with its tags…") };
            if danger_item(ui, label) {
                self.delete_label(one.as_ref());
            }
            ui.add_space(12.0);
        }
        if edit {
            head(ui, t("arch.more_groups", "Another group"));
            if let Some(name) = add_field(ui, "tag group", t("arch.new_tag_group", "New tag group")) {
                let Some(m) = self.session().map(|s| s.model()) else { return };
                if is_taken(&name, m.tag_groups.values().map(|g| &g.name)) {
                    return self.tell(fill("arch.taken", "There's already one called “{name}”", &[("name", &name)]));
                }
                let order = m.tag_groups.values().map(|g| g.order + 1.0).fold(0.0, f64::max);
                let icon = ICONS[m.tag_groups.len() % ICONS.len()].0.to_string();
                let g = TagGroup { id: new_id(), name: name.clone(), icon, order, ..Default::default() };
                let id = g.id.clone();
                if self.carry_out(&format!("Add tag group {name}"), vec![Command::Put { record: Record::TagGroup(Arc::new(g)) }]) {
                    self.architecture.tags.table.chosen.only(&id);
                }
            }
        }
    }

    fn add_tag(&mut self, name: &str, group: &Id) {
        let Some(m) = self.session().map(|s| s.model()) else { return };
        if is_taken(name, m.tags.values().filter(|t| t.group == *group).map(|t| &t.name)) {
            return self.tell(fill("arch.taken", "There's already one called “{name}”", &[("name", name)]));
        }
        let (_, c) = new_tag(m, name, Some(group));
        self.carry_out(&format!("Add tag {name}"), c);
    }

    /// Up and down among those next to it.
    fn order_buttons(&mut self, ui: &mut Ui, kind: Kind, id: &Id) {
        let all: Vec<(Id, f64)> = {
            let Some(m) = self.session().map(|s| s.model()) else { return };
            let groups = inventory::tags_in_order(m);
            match kind {
                Kind::TagGroup => groups.iter().map(|g| (g.0.id.clone(), g.0.order)).collect(),
                _ => groups.iter().find(|g| g.1.iter().any(|t| t.id == *id)).map(|g| g.1.iter().map(|t| (t.id.clone(), t.order)).collect()).unwrap_or_default(),
            }
        };
        let at = all.iter().position(|a| a.0 == *id).unwrap_or(0);
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("arch.order", "Order")).size(12.0));
            for (icon, name, by, can) in [(icons::UP, t("arch.move_up", "Move up"), -1, at > 0), (icons::DOWN, t("arch.move_down", "Move down"), 1, at + 1 < all.len())] {
                if icon_button(ui, icon, name, false, can, 26.0, "").clicked() {
                    let name = self.session().map(|s| s.model().name_of(kind, id)).unwrap_or_default();
                    self.carry_out(&format!("Move {name}"), inventory::reorder(kind, &all, id, by));
                }
            }
        });
    }
}

/// Some colours, and all others behind the last one.
pub(super) fn color_choice(ui: &mut Ui, id: &str, now: &str, picks: &[&str], dark: bool) -> Option<String> {
    let mut out = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
        for c in picks {
            let on = *c == now;
            let (r, resp) = ui.allocate_exact_size(vec2(22.0, 22.0), egui::Sense::click());
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ColorWell, true, on, *c));
            ui.painter().rect_filled(r.shrink(2.0), 5.0, super::knowledge::shade(c, dark));
            if on || resp.hovered() {
                ui.painter().rect_stroke(r, 6.0, egui::Stroke::new(1.5, crate::ui::accent(ui.visuals().dark_mode)), egui::StrokeKind::Inside);
            }
            if resp.clicked() && !on {
                out = Some(c.to_string());
            }
        }
        if let Some(c) = palette(ui, id, now, dark, false) {
            out = Some(c);
        }
    });
    out
}
