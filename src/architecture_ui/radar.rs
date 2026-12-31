//! The page with the technologies as a radar: by how much they're used or by what was decided about them. The same is there as a table,
//! and what a project depends on can be held against it (see `project_check.rs`).

use super::inspector::{head, pick};
use super::knowledge::Shown;
use super::objects::{count_line, looker, narrow, nothing_here, paint_text, square};
use super::project_check::ProjectCheck;
use super::sharing::Coming;
use super::table::{Col, Table, cell, ground};
use super::tags::uses_text;
use super::{Page, kind_icon};
use crate::app::App;
use crate::architecture::inventory::{Column, Filter, Want};
use crate::architecture::radar::{self, Area, Blip, By, EDGES, Ring, Verdict, Verdicts};
use crate::architecture::{Graph, Id, Kind, Object, Technology, plain_name};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::now_ms;
use crate::shared::asking;
use crate::ui::accent;
use egui::{Align2, Color32, FontId, Pos2, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

pub(super) const RADAR: &str = "O10 10 7.5 7.5 O10 10 3.8 3.8 M10 10 L15.3 4.7 M10 2.5 L10 17.5 M2.5 10 L17.5 10";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum How {
    #[default]
    Radar,
    Table,
    /// What a project depends on.
    Check,
}

#[derive(Default)]
pub struct RadarPage {
    pub how: How,
    pub by: By,
    pub search: String,
    pub area: Option<Area>,
    /// The ring by what `by` says, or 4 for those without a decision.
    pub ring: Option<usize>,
    pub chosen: Option<Id>,
    pub table: Table,
    pub check: ProjectCheck,
    made: Option<Made>,
    deciding: Option<Deciding>,
    /// The organization is told, and what it's told.
    telling: Option<(Coming<Value>, String, Option<Verdict>)>,
}

struct Made {
    graph: Arc<Graph>,
    domain: Option<Id>,
    by: By,
    shared: Verdicts,
    all: Arc<Vec<Blip>>,
}

/// A decision that's being written.
struct Deciding {
    technology: Id,
    reason: String,
    for_all: bool,
}

pub(crate) fn area_word(a: Area) -> &'static str {
    match a {
        Area::Languages => t("arch.area_languages", "Languages"),
        Area::Frameworks => t("arch.area_frameworks", "Frameworks and libraries"),
        Area::Data => t("arch.area_data", "Data and messages"),
        Area::Infrastructure => t("arch.area_infrastructure", "Infrastructure and other"),
    }
}

pub(super) fn ring_word(r: Ring) -> &'static str {
    match r {
        Ring::Adopt => t("arch.adopt", "Adopt"),
        Ring::Trial => t("arch.trial", "Trial"),
        Ring::Assess => t("arch.assess", "Assess"),
        Ring::Hold => t("arch.hold", "Hold"),
    }
}

fn ring_about(r: Ring) -> &'static str {
    match r {
        Ring::Adopt => t("arch.adopt_about", "The usual choice"),
        Ring::Trial => t("arch.trial_about", "To be tried where it does little harm"),
        Ring::Assess => t("arch.assess_about", "To be looked at, but not used for real yet"),
        Ring::Hold => t("arch.hold_about", "Not for anything new"),
    }
}

pub(super) fn ring_color(r: Ring) -> &'static str {
    match r {
        Ring::Adopt => "#2f9e44",
        Ring::Trial => "#1971c2",
        Ring::Assess => "#e8590c",
        Ring::Hold => "#e03131",
    }
}

/// How much something is used, in a word.
fn use_word(ring: usize) -> &'static str {
    match ring {
        0 => t("arch.widely", "Widely"),
        1 => t("arch.at_times", "At times"),
        2 => t("arch.rarely", "Rarely"),
        _ => t("arch.unused", "Not used"),
    }
}

fn ring_name(by: By, ring: usize) -> &'static str {
    match by {
        _ if ring > 3 => t("arch.undecided", "Not decided"),
        By::Use => use_word(ring),
        By::Verdict => ring_word(Ring::ALL[ring]),
    }
}

/// The colours of the sectors, which can be told apart in both themes and by whoever sees fewer colours. The place says the same.
pub(super) fn area_color(a: Area, dark: bool) -> Color32 {
    let c = match (a, dark) {
        (Area::Languages, false) => 0x1c7ed6,
        (Area::Frameworks, false) => 0xd9480f,
        (Area::Data, false) => 0x0b8f6a,
        (Area::Infrastructure, false) => 0xa61e8c,
        (Area::Languages, true) => 0x4c9bea,
        (Area::Frameworks, true) => 0xe0682a,
        (Area::Data, true) => 0x17a37f,
        (Area::Infrastructure, true) => 0xb8449f,
    };
    Color32::from_rgb((c >> 16) as u8, (c >> 8) as u8, c as u8)
}

impl App {
    /// What the organization of a shared landscape decided, by the names of technologies.
    pub(super) fn shared_verdicts(&self) -> Verdicts {
        let of_theirs = |x: &super::sharing::Shared| x.technologies.iter().filter(|t| t.at.starts_with("/organizations/")).filter_map(|t| Some((plain_name(&t.name), t.verdict.clone()?))).collect();
        self.shared().map(of_theirs).unwrap_or_default()
    }

    /// All of it, worked out once for each change.
    pub fn radar_blips(&mut self) -> Arc<Vec<Blip>> {
        let (domain, by, shared) = (self.chosen_domain(), self.architecture.radar.by, self.shared_verdicts());
        let Some(s) = self.session() else { return Default::default() };
        let g = s.graph().clone();
        if let Some(m) = &self.architecture.radar.made
            && Arc::ptr_eq(&m.graph, &g) && m.domain == domain && m.by == by && m.shared == shared
        {
            return m.all.clone();
        }
        let all = Arc::new(radar::radar(s.model(), domain.as_ref(), by, &shared));
        self.architecture.radar.made = Some(Made { graph: g, domain, by, shared, all: all.clone() });
        all
    }

    /// Opens the page with one of them chosen.
    pub fn show_on_radar(&mut self, technology: &str) {
        self.turn_to(Page::Radar);
        let r = &mut self.architecture.radar;
        (r.how, r.chosen, r.area, r.ring) = (How::Radar, Some(technology.into()), None, None);
        r.search.clear();
    }

    pub(super) fn radar_page(&mut self, ui: &mut Ui) {
        self.hear_organization();
        let m = &mut self.architecture.radar;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            for (h, name) in [(How::Radar, t("arch.as_radar", "Radar")), (How::Table, t("arch.as_table", "Table")), (How::Check, t("arch.check_project", "Check a project"))] {
                ui.selectable_value(&mut m.how, h, name);
            }
            if m.how == How::Check {
                return;
            }
            ui.separator();
            let before = m.by;
            ui.selectable_value(&mut m.by, By::Use, t("arch.by_use", "By use"));
            ui.selectable_value(&mut m.by, By::Verdict, t("arch.by_decision", "By decision"));
            if m.by != before {
                m.ring = None;
            }
        });
        if self.architecture.radar.how == How::Check {
            ui.add_space(4.0);
            return self.project_check(ui);
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            looker(ui, &mut self.architecture.radar.search, t("arch.search_technologies", "Search technologies..."));
            self.domain_pick(ui, "domain of the page");
            let m = &mut self.architecture.radar;
            let areas = Area::ALL.map(|a| (a, area_word(a).to_string())).into();
            narrow(ui, "f area", t("arch.area_filter", "Filter by part of the radar"), &mut m.area, t("arch.any_area", "All parts"), areas, 160.0);
            let rings = (0..if m.by == By::Use { 4 } else { 5 }).map(|r| (r, ring_name(m.by, r).to_string())).collect();
            narrow(ui, "f ring", t("arch.ring_filter", "Filter by ring"), &mut m.ring, t("arch.any_ring", "All rings"), rings, 110.0);
        });
        ui.add_space(4.0);
        if self.architecture.radar.how == How::Table {
            self.split(ui, Self::radar_table, Self::radar_pane);
        } else {
            self.split(ui, Self::radar_picture, Self::radar_pane);
        }
    }

    /// Those that fit what's looked for.
    fn radar_shown(&mut self) -> Vec<Blip> {
        let all = self.radar_blips();
        let r = &self.architecture.radar;
        let wanted = plain_name(&r.search);
        let fits = |b: &&Blip| plain_name(&b.name).contains(&wanted) && r.area.is_none_or(|a| b.area == a) && r.ring.is_none_or(|x| b.ring.unwrap_or(4) == x);
        all.iter().filter(fits).cloned().collect()
    }

    // --------------------------------------------------------------------------- the picture

    fn radar_picture(&mut self, ui: &mut Ui) {
        let all = self.radar_blips();
        let shown = self.radar_shown();
        let by = self.architecture.radar.by;
        let out = all.iter().filter(|b| b.ring.is_none()).count();
        let steps = self.session().map(|s| radar::steps(s.model())).unwrap_or_default();
        let about = match by {
            By::Use => {
                let n = steps.map(|n| n.to_string());
                fill("arch.radar_use_about", "How many objects and connections have it: widely from {a} on, at times from {b}, rarely below that.", &[("a", &n[0]), ("b", &n[1])])
            }
            By::Verdict if out == 1 => t("arch.radar_one_undecided", "What was decided about each. One isn't decided, and is outside of the rings.").into(),
            By::Verdict if out > 0 => fill("arch.radar_undecided", "What was decided about each. {n} aren't decided, and are outside of the rings.", &[("n", &out.to_string())]),
            By::Verdict => t("arch.radar_decided", "What was decided about each.").into(),
        };
        ui.label(RichText::new(about).size(12.0).weak());
        if all.is_empty() {
            let about = (t("arch.no_technologies", "There are no technologies yet"), t("arch.no_technologies_about", "Take some from the catalog, or add them at the side of an object."));
            nothing_here(ui, true, about);
            return;
        }
        let (r, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
        let dark = ui.visuals().dark_mode;
        // those without a decision need a ring more
        let edge = if out > 0 { EDGES[4] } else { EDGES[3] };
        let radius = (r.width().min(r.height()) / 2.0 - 4.0) / edge as f32;
        let mid = pos2(r.center().x, r.top() + 4.0 + radius * edge as f32);
        let v = ui.visuals().clone();
        let p = ui.painter_at(r);
        let ink = v.text_color();
        for (i, e) in EDGES[..4].iter().enumerate().rev() {
            let ground = v.panel_fill.lerp_to_gamma(ink, if i % 2 == 0 { 0.065 } else { 0.03 });
            p.circle(mid, radius * *e as f32, ground, Stroke::new(1.0, v.panel_fill.lerp_to_gamma(ink, 0.22)));
        }
        let line = Stroke::new(1.0, v.panel_fill.lerp_to_gamma(ink, 0.22));
        let far = radius * edge as f32;
        p.hline(mid.x - far..=mid.x + far, mid.y, line);
        p.vline(mid.x, mid.y - far..=mid.y + far, line);
        let mut taken: Vec<Rect> = vec![];
        for (i, e) in EDGES[..4].iter().enumerate() {
            let from = if i == 0 { 0.0 } else { EDGES[i - 1] };
            let at = pos2(mid.x, mid.y - radius * (from + e) as f32 / 2.0);
            let g = p.layout_no_wrap(ring_name(by, i).into(), FontId::proportional(11.5), v.weak_text_color());
            let b = Rect::from_center_size(at, g.size() + vec2(8.0, 3.0));
            p.rect_filled(b, 4.0, v.panel_fill);
            p.galley(b.min + vec2(4.0, 1.5), g, ink);
            taken.push(b);
        }
        // the names of the sectors are in the corners, where there's nothing else
        for (a, align, at) in [
            (Area::Languages, Align2::LEFT_TOP, pos2(mid.x - far, mid.y - far)),
            (Area::Frameworks, Align2::RIGHT_TOP, pos2(mid.x + far, mid.y - far)),
            (Area::Data, Align2::RIGHT_BOTTOM, pos2(mid.x + far, mid.y + far)),
            (Area::Infrastructure, Align2::LEFT_BOTTOM, pos2(mid.x - far, mid.y + far)),
        ] {
            let mut job = egui::text::LayoutJob::simple(area_word(a).into(), FontId::proportional(13.0), ink, (far * 0.42).max(70.0));
            job.halign = if align.x() == egui::Align::Max { egui::Align::Max } else { egui::Align::Min };
            let g = p.layout_job(job);
            let b = align.anchor_size(at, g.size());
            let dot = pos2(if align.x() == egui::Align::Max { b.right() - 5.0 } else { b.left() + 5.0 }, if align.y() == egui::Align::Max { b.top() - 9.0 } else { b.bottom() + 9.0 });
            p.circle_filled(dot, 4.5, area_color(a, dark));
            p.galley(pos2(if align.x() == egui::Align::Max { b.right() } else { b.left() }, b.top()), g, ink);
            taken.push(b.expand(4.0));
        }
        let mut count: BTreeMap<(Area, usize), usize> = BTreeMap::new();
        all.iter().for_each(|b| *count.entry((b.area, b.ring.unwrap_or(4))).or_default() += 1);
        let place = |b: &Blip| {
            let ring = b.ring.unwrap_or(4);
            let size = radar::size_for(ring, count[&(b.area, ring)]) as f32 * radius;
            Rect::from_center_size(mid + vec2(b.at[0] as f32, b.at[1] as f32) * radius, vec2(size, size))
        };
        taken.extend(all.iter().map(|b| place(b).expand(1.5)));
        let mut clicked = None;
        let mut hovered = None;
        for b in &all[..] {
            let at = place(b);
            let on = self.architecture.radar.chosen.as_deref() == Some(&b.technology);
            let fits = shown.iter().any(|s| s.technology == b.technology);
            let color = area_color(b.area, dark);
            if !fits {
                p.circle_stroke(at.center(), at.width() / 2.0 - 1.0, Stroke::new(1.0, color.gamma_multiply(0.35)));
                continue;
            }
            let resp = ui.interact(at.expand(2.0), ui.scope_id().with(("blip", &b.technology)), Sense::click());
            let label = blip_label(b, by);
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, &label));
            let near = resp.hovered() || resp.has_focus();
            p.circle_filled(at.center(), at.width() / 2.0 + if near { 2.0 } else { 0.0 }, color);
            if on || near {
                p.circle_stroke(at.center(), at.width() / 2.0 + 3.0, Stroke::new(2.0, if on { ink } else { accent(dark) }));
            }
            let size = (at.width() * if b.number > 99 { 0.42 } else { 0.54 }).clamp(6.0, 14.0);
            p.text(at.center(), Align2::CENTER_CENTER, b.number, FontId::proportional(size), Color32::WHITE);
            if near {
                hovered = Some(b.clone());
            }
            if resp.clicked() {
                clicked = Some(b.technology.clone());
            }
        }
        // names where they're on nothing else. All of them are in the list at the side
        let area = r.shrink(2.0);
        let mut named = shown.clone();
        named.sort_by_key(|b| (self.architecture.radar.chosen.as_deref() != Some(&b.technology), b.ring.unwrap_or(4), b.number));
        for b in &named {
            let at = place(b);
            let g = p.layout_no_wrap(visual(&b.name), FontId::proportional(11.5), ink);
            let s = g.size();
            let spots = [
                pos2(at.right() + 3.0, at.center().y - s.y / 2.0),
                pos2(at.left() - 3.0 - s.x, at.center().y - s.y / 2.0),
                pos2(at.center().x - s.x / 2.0, at.bottom() + 1.0),
                pos2(at.center().x - s.x / 2.0, at.top() - 1.0 - s.y),
            ];
            // a name in another part would look as if it was of something there
            let own = |x: Rect| match b.area {
                Area::Languages | Area::Infrastructure => x.right() < mid.x - 1.0,
                _ => x.left() > mid.x + 1.0,
            } && match b.area {
                Area::Languages | Area::Frameworks => x.bottom() < mid.y,
                _ => x.top() > mid.y,
            };
            let free = |x: &Rect| area.contains_rect(*x) && own(*x) && !taken.iter().any(|t| t.intersects(*x) && *t != at.expand(1.5));
            if let Some(x) = spots.map(|q| Rect::from_min_size(q, s)).into_iter().find(free) {
                p.galley(x.min, g, ink);
                taken.push(x);
            }
        }
        if let Some(b) = hovered {
            tip(ui, &b, by, place(&b), r);
        }
        if let Some(c) = clicked {
            self.architecture.radar.chosen = Some(c);
        }
    }

    // ----------------------------------------------------------------------------- the table

    fn radar_table(&mut self, ui: &mut Ui) {
        let mut rows = self.radar_shown();
        let of = self.radar_blips().len();
        let mut table = std::mem::take(&mut self.architecture.radar.table);
        let steps = self.session().map(|s| radar::steps(s.model())).unwrap_or_default();
        let by_use = |b: &Blip| steps.iter().position(|s| b.uses.all() >= *s).unwrap_or(3);
        let sort = table.sort;
        rows.sort_by_cached_key(|b| {
            let first = match sort.by {
                Column::Type => b.area as usize,
                Column::Usage => usize::MAX - b.uses.all(),
                Column::Status => b.verdict.as_ref().map_or(4, |v| v.ring as usize),
                _ => 0,
            };
            // numbers begin with the largest
            (if sort.by == Column::Usage { usize::MAX - first } else { first }, plain_name(&b.name), b.number)
        });
        if sort.down {
            rows.reverse();
        }
        count_line(ui, rows.len(), of, 0);
        if rows.is_empty() {
            let about = (t("arch.no_technologies", "There are no technologies yet"), t("arch.no_technologies_about", "Take some from the catalog, or add them at the side of an object."));
            if nothing_here(ui, of == 0, about) {
                let r = &mut self.architecture.radar;
                (r.area, r.ring) = (None, None);
                r.search.clear();
            }
            self.architecture.radar.table = table;
            return;
        }
        match &self.architecture.radar.chosen {
            Some(c) if !table.chosen.has(c) => table.chosen.only(c),
            None => table.chosen.clear(),
            _ => {}
        }
        let ids: Vec<Id> = rows.iter().map(|b| b.technology.clone()).collect();
        if self.dialog.is_none() {
            table.keys(ui, &ids);
        }
        if let Some(last) = table.chosen.ids.last().cloned().filter(|_| table.chosen.ids.len() > 1) {
            table.chosen.only(&last);
        }
        let cols = [
            Col { name: t("arch.name", "Name"), width: -1.5, sort: Some(Column::Name) },
            Col { name: t("arch.area", "Part of the radar"), width: 170.0, sort: Some(Column::Type) },
            Col { name: t("arch.used", "Used"), width: 76.0, sort: Some(Column::Usage) },
            Col { name: t("arch.verdict", "Decision"), width: 92.0, sort: Some(Column::Status) },
            Col { name: t("arch.used_by", "Used by"), width: 180.0, sort: None },
            Col { name: t("arch.reason", "Reason"), width: -2.0, sort: None },
        ];
        let mut chosen = std::mem::take(&mut table.chosen);
        let dark = self.prefs.dark;
        table.show(ui, &cols, rows.len(), |ui, i, r, cells| {
            let b = &rows[i];
            let words = format!("{}, {}, {}", b.name, area_word(b.area), b.verdict.as_ref().map_or(t("arch.undecided", "Not decided"), |v| ring_word(v.ring)));
            let resp = ground(ui, r, &b.technology, &words, chosen.has(&b.technology));
            let (ink, weak) = (ui.visuals().text_color(), ui.visuals().weak_text_color());
            if let Some(i) = self.session().and_then(|s| s.model().technologies.get(&b.technology)).and_then(|t| self.technology_icon(ui.ctx(), t)) {
                i.paint(ui.painter(), square(cells[0].left() + 10.0, r, 19.0), true);
            }
            cell(ui.painter(), cells[0].with_min_x(cells[0].left() + 28.0), &visual(&b.name), ink, 13.5);
            if cells[1].is_positive() {
                ui.painter().circle_filled(pos2(cells[1].left() + 5.0, r.center().y), 4.0, area_color(b.area, dark));
                cell(ui.painter(), cells[1].with_min_x(cells[1].left() + 15.0), area_word(b.area), ink, 12.5);
            }
            cell(ui.painter(), cells[2], use_word(by_use(b)), ink, 12.5);
            if cells[3].is_positive() {
                verdict_chip(ui, cells[3], b.verdict.as_ref(), dark);
            }
            cell(ui.painter(), cells[4], &uses_text(b.uses), weak, 12.5);
            paint_text(ui, cells[5], b.verdict.as_ref().map_or("", |v| &v.reason), ink);
            if resp.clicked() {
                chosen.only(&b.technology);
            }
        });
        table.chosen = chosen;
        self.architecture.radar.chosen = table.chosen.one().cloned();
        self.architecture.radar.table = table;
    }

    // --------------------------------------------------------------------------- at the side

    fn radar_pane(&mut self, ui: &mut Ui) {
        let all = self.radar_blips();
        let chosen = self.architecture.radar.chosen.clone();
        let one = chosen.and_then(|c| all.iter().find(|b| b.technology == c).cloned());
        match one {
            Some(b) => self.about_blip(ui, &b),
            None if self.architecture.radar.how == How::Table => {
                ui.add_space(30.0);
                ui.label(RichText::new(t("arch.radar_choose", "Choose one to see what uses it, and to decide about it.")).weak());
            }
            None => self.blip_list(ui),
        }
    }

    /// All of them with their numbers, sector by sector.
    fn blip_list(&mut self, ui: &mut Ui) {
        let (shown, by) = (self.radar_shown(), self.architecture.radar.by);
        let dark = ui.visuals().dark_mode;
        if shown.is_empty() {
            ui.label(RichText::new(t("arch.nothing_fits", "Nothing fits these filters")).weak());
        }
        for a in Area::ALL {
            let l: Vec<&Blip> = shown.iter().filter(|b| b.area == a).collect();
            if l.is_empty() {
                continue;
            }
            head(ui, &format!("{} ({})", area_word(a), l.len()));
            for b in l {
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 23.0), Sense::click());
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, fill("arch.about_this", "About {name}", &[("name", &b.name)])));
                let v = ui.visuals();
                if resp.hovered() || resp.has_focus() {
                    ui.painter().rect_filled(r, 5.0, v.widgets.inactive.bg_fill);
                }
                ui.painter().circle_filled(pos2(r.left() + 11.0, r.center().y), 9.0, area_color(a, dark));
                ui.painter().text(pos2(r.left() + 11.0, r.center().y), Align2::CENTER_CENTER, b.number, FontId::proportional(if b.number > 99 { 8.5 } else { 10.5 }), Color32::WHITE);
                let right = ring_name(by, b.ring.unwrap_or(4));
                let g = ui.painter().layout_no_wrap(right.into(), FontId::proportional(11.5), v.weak_text_color());
                let end = r.right() - g.size().x - 4.0;
                ui.painter().galley(pos2(end, r.center().y - g.size().y / 2.0), g, v.weak_text_color());
                cell(ui.painter(), Rect::from_min_max(pos2(r.left() + 27.0, r.top()), pos2(end - 8.0, r.bottom())), &visual(&b.name), v.text_color(), 13.0);
                if resp.clicked() {
                    self.architecture.radar.chosen = Some(b.technology.clone());
                }
            }
        }
    }

    fn about_blip(&mut self, ui: &mut Ui, b: &Blip) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let Some(tech) = m.technologies.get(&b.technology).cloned() else { return };
        let dark = self.prefs.dark;
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(30.0, 30.0), Sense::hover());
            paint_technology(ui, r, self.technology_icon(ui.ctx(), &tech));
            ui.label(RichText::new(visual(&tech.name)).size(16.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if crate::ui::icon_button(ui, icons::CLOSE, t("arch.back_to_all", "Back to all of them"), false, true, 24.0, "").clicked() {
                    self.architecture.radar.chosen = None;
                }
            });
        });
        if !tech.description.is_empty() {
            crate::ui::wrapped(ui, &tech.description, |t| t.size(12.5).weak());
        }
        // what it's for
        let title = t("arch.area", "Part of the radar");
        head(ui, title);
        let usual = radar::known(&tech).map(radar::area_of_known).unwrap_or(Area::Infrastructure);
        if self.view {
            ui.label(area_word(b.area));
        } else {
            let mut list = vec![(None, fill("arch.area_usual", "As usual: {area}", &[("area", area_word(usual))]))];
            list.extend(Area::ALL.map(|a| (Some(a), area_word(a).to_string())));
            if let Some(a) = pick(ui, "area", title, &tech.area, &list) {
                self.patch(&format!("Move {} on the radar", tech.name), Kind::Technology, &tech.id, json!({ "area": a }));
            }
        }
        self.decision_part(ui, b, &tech, dark);
        self.use_ways(ui, &tech.id, Filter { technology: Want::One(tech.id.clone()), ..Default::default() });
        let domain = self.chosen_domain();
        let mut users: Vec<Arc<Object>> = m.objects.values().filter(|o| o.technologies.contains(&tech.id) && domain.as_ref().is_none_or(|d| o.domain == *d)).cloned().collect();
        users.sort_by_cached_key(|o| (plain_name(&m.path_of(&o.id)), o.id.clone()));
        for o in users.iter().take(30) {
            if Self::way(ui, kind_icon(o.kind), &visual(&m.path_of(&o.id)), true) {
                return self.show_row(Kind::Object, &o.id);
            }
        }
        let with = radar::together(&m, &tech.id);
        if !with.is_empty() {
            head(ui, t("arch.used_together", "Often used together"));
            for (id, n) in with.into_iter().take(6) {
                let text = format!("{}  ·  {n}", m.name_of(Kind::Technology, &id));
                if Self::way(ui, Page::Technologies.icon(), &visual(&text), true) {
                    self.architecture.radar.chosen = Some(id);
                }
            }
        }
        ui.add_space(6.0);
        if Self::way(ui, Page::Technologies.icon(), t("arch.edit_technology", "On the page of technologies"), true) {
            self.turn_to(Page::Technologies);
            let p = &mut self.architecture.technologies;
            p.catalog = false;
            p.table.chosen.only(&tech.id);
        }
        ui.add_space(12.0);
    }

    /// What was decided, and what to decide it anew with.
    fn decision_part(&mut self, ui: &mut Ui, b: &Blip, tech: &Technology, dark: bool) {
        head(ui, t("arch.verdict", "Decision"));
        if let Some(v) = &b.verdict {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(66.0, 20.0), Sense::hover());
                verdict_chip(ui, r, Some(v), dark);
                ui.label(RichText::new(ring_about(v.ring)).size(12.0).weak());
            });
            if !v.reason.is_empty() {
                crate::ui::wrapped(ui, &v.reason, |t| t);
            }
            let by = [super::history::who(&v.author), if v.time > 0 { super::overview::ago(v.time) } else { String::new() }];
            let mut by = by.into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
            if b.shared {
                by += &format!("  ·  {}", t("arch.of_organization", "for the whole organization"));
            }
            ui.label(RichText::new(visual(&by)).size(12.0).weak());
        } else {
            ui.label(RichText::new(t("arch.nothing_decided", "Nothing is decided yet")).weak());
        }
        let admin = self.shared().is_some_and(|x| x.is_admin());
        if self.view && !admin {
            return;
        }
        if self.architecture.radar.deciding.as_ref().is_none_or(|d| d.technology != tech.id) {
            self.architecture.radar.deciding = Some(Deciding { technology: tech.id.clone(), reason: String::new(), for_all: admin && (b.shared || self.view) });
        }
        let telling = self.architecture.radar.telling.is_some();
        let view = self.view;
        let Some(d) = &mut self.architecture.radar.deciding else { return };
        ui.add_space(4.0);
        if admin && !view {
            ui.radio_value(&mut d.for_all, true, t("arch.for_organization", "For the whole organization"));
            ui.radio_value(&mut d.for_all, false, t("arch.for_landscape", "Only for this landscape"));
        }
        let label = t("arch.decide_why", "Why (for a new decision)");
        let edit = ui.add(egui::TextEdit::multiline(&mut d.reason).desired_rows(2).desired_width(f32::INFINITY).hint_text(label).char_limit(1000));
        edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, label));
        let mut wanted = None;
        ui.add_enabled_ui(!telling, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for r in Ring::ALL {
                    let button = ui.add(egui::Button::new(RichText::new(ring_word(r)).size(12.5)).min_size(vec2((PANE_ROOM - 12.0) / 4.0, 25.0)));
                    if button.on_hover_text(ring_about(r)).clicked() {
                        wanted = Some(Some(r));
                    }
                }
            });
            // only what's from here can be taken back here
            if b.verdict.is_some() && b.shared == d.for_all && ui.button(RichText::new(t("arch.take_decision_back", "Take the decision back")).size(12.5)).clicked() {
                wanted = Some(None);
            }
        });
        let Some(ring) = wanted else { return };
        let (reason, for_all) = (d.reason.trim().to_string(), d.for_all);
        d.reason.clear();
        let author = self.session().map(|s| s.author.clone()).unwrap_or_default();
        let v = ring.map(|ring| Verdict { ring, reason, author, time: now_ms(), extra: Default::default() });
        if for_all {
            return self.tell_organization(ui, tech, v);
        }
        let label = match &v {
            Some(v) => format!("{}: {}", tech.name, v.ring.name()),
            None => format!("Take back what's decided about {}", tech.name),
        };
        self.patch(&label, Kind::Technology, &tech.id, json!({ "verdict": v }));
    }

    /// The organization keeps it with its own technologies. One that it doesn't have yet is added there.
    fn tell_organization(&mut self, ui: &Ui, tech: &Technology, v: Option<Verdict>) {
        let Some(x) = self.shared() else { return };
        let (account, name) = (x.account.clone(), plain_name(&tech.name));
        let there = x.technologies.iter().find(|t| t.at.starts_with("/organizations/") && plain_name(&t.name) == name);
        let base = format!("/organizations/{}/technologies", x.info.organization);
        let mut body = json!({ "ring": v.as_ref().map_or("", |v| v.ring.id()) });
        if let Some(v) = v.as_ref().filter(|v| !v.reason.is_empty()) {
            body["why"] = json!(v.reason);
        }
        let (method, path) = match there {
            Some(t) => ("PATCH", format!("{base}/{}", t.id)),
            None => {
                let page = if tech.url.starts_with("http") { tech.url.clone() } else { String::new() };
                (body["name"], body["description"], body["url"]) = (json!(tech.name), json!(tech.description.chars().take(2000).collect::<String>()), json!(page));
                if let Some(a) = tech.area {
                    body["area"] = json!(a.id());
                }
                ("POST", base)
            }
        };
        let answer = asking(ui.ctx(), move || async move { account.ask(method, &path, Some(&body)).await });
        self.architecture.radar.telling = Some((answer, tech.name.clone(), v));
    }

    fn hear_organization(&mut self) {
        let Some((answer, ..)) = &self.architecture.radar.telling else { return };
        let Ok(done) = answer.try_recv() else { return };
        let Some((_, name, v)) = self.architecture.radar.telling.take() else { return };
        match done {
            Err(e) => self.tell(visual(&e.to_string())),
            Ok(answer) => {
                let front = self.arch.as_ref().map(|v| v.project);
                let Some(x) = self.projects.iter_mut().find(|p| Some(p.key) == front).and_then(|p| p.shared.as_deref_mut()) else { return };
                let at = format!("/organizations/{}/technologies", x.info.organization);
                match x.technologies.iter_mut().find(|t| t.at.starts_with("/organizations/") && plain_name(&t.name) == plain_name(&name)) {
                    Some(t) => t.verdict = v,
                    None => {
                        let id: Id = answer["id"].as_str().unwrap_or_default().into();
                        x.technologies.push(super::sharing::Technology { at: format!("{at}/{id}/picture"), id, name, verdict: v, ..Default::default() });
                    }
                }
            }
        }
    }
}

/// How much room there is for what's in a row at the side.
const PANE_ROOM: f32 = 254.0;

fn paint_technology(ui: &Ui, r: Rect, icon: Option<Shown>) {
    match icon {
        Some(i) => i.paint(ui.painter(), r, true),
        None => {
            icons::paint(ui.painter(), r.shrink(5.0), Page::Technologies.icon(), ui.visuals().weak_text_color(), 1.3);
        }
    }
}

pub(super) fn verdict_chip(ui: &Ui, r: Rect, v: Option<&Verdict>, dark: bool) {
    match v {
        Some(v) => {
            let c = super::knowledge::shade(ring_color(v.ring), dark);
            let ink = if dark { Color32::from_rgb(0x1b, 0x1b, 0x1f) } else { Color32::WHITE };
            super::table::pill(ui.painter(), r, ring_word(v.ring), c, ink);
        }
        None => {
            cell(ui.painter(), r, t("arch.undecided", "Not decided"), ui.visuals().weak_text_color(), 12.0);
        }
    }
}

fn blip_label(b: &Blip, by: By) -> String {
    format!("{}. {}, {}, {}", b.number, b.name, area_word(b.area), ring_name(by, b.ring.unwrap_or(4)))
}

/// What's known of one at a glance, next to it.
fn tip(ui: &Ui, b: &Blip, by: By, at: Rect, within: Rect) {
    // not over what's at the side
    let over = at.right() + 280.0 > within.right();
    let at: Pos2 = if over { at.left_top() - vec2(280.0, 6.0) } else { at.right_top() + vec2(10.0, -6.0) };
    let tip = egui::Area::new(egui::Id::unique("about a blip")).order(egui::Order::Tooltip).fixed_pos(at).constrain(true).interactable(false);
    tip.show(ui.ctx(), |ui| {
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            ui.set_width(250.0);
            ui.label(RichText::new(visual(&b.name)).strong());
            ui.label(RichText::new(format!("{}  ·  {}", area_word(b.area), ring_name(by, b.ring.unwrap_or(4)))).size(12.0));
            ui.label(RichText::new(uses_text(b.uses)).size(12.0).weak());
            if let Some(v) = b.verdict.as_ref().filter(|v| !v.reason.is_empty()) {
                ui.label(RichText::new(format!("{}: {}", ring_word(v.ring), visual(&v.reason))).size(12.0));
            }
        });
    });
}
