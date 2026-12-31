//! The page with what's worth a look in how things are put together, with the limits for it, what was left as it is, and the way to each
//! of it on the diagrams.

use super::history::who;
use super::inspector::{Picked, connection_name, head, pick, search_pick};
use super::knowledge::shade;
use super::objects::{count_line, looker, narrow, nothing_here, square, wanted};
use super::table::{Col, Table, cell, ground};
use super::{Page, kind_icon};
use crate::app::App;
use crate::architecture::findings::{Finding, Rule, Severity, Text, best_diagram, findings};
use crate::architecture::inventory::{Column, Sort, Want};
use crate::architecture::{Command, Graph, Id, Kind, Scope, plain_name};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::now_ms;
use crate::ui::{accent, first_button, icon_button, wrapped};
use egui::{RichText, Sense, Ui, pos2, vec2};
use serde_json::{Value, json};
use std::sync::Arc;

/// A lens over something that isn't quite round.
pub(super) const LOOK: &str = "O8 8 5.5 5.5 M12.2 12.2 L17.5 17.5 M8 5 L8 8.6 M8 10.6 L8 10.9";

pub struct FindingsPage {
    pub search: String,
    pub severity: Option<Severity>,
    pub rule: Option<Rule>,
    pub team: Want,
    /// Whether those that were left as they are are listed too.
    pub with_left: bool,
    /// Whether the limits are at the side.
    pub limits: bool,
    /// Whether it's what breaks the rules of the landscape that's listed.
    pub rules: bool,
    pub table: Table,
    reason: String,
    made: Option<Made>,
}

/// What's found, and in what and for which domain that was.
type Made = (Arc<Graph>, Option<Id>, Arc<Vec<Finding>>);

impl Default for FindingsPage {
    fn default() -> Self {
        let mut table = Table::default();
        table.sort = Sort { by: Column::Status, down: false };
        FindingsPage { search: String::new(), severity: None, rule: None, team: Want::Any, with_left: false, limits: false, rules: false, table, reason: String::new(), made: None }
    }
}

pub(super) fn rule_word(r: Rule) -> &'static str {
    match r {
        Rule::Ring => t("arch.rule_ring", "Rings of dependencies"),
        Rule::SinglePoint => t("arch.rule_single", "Single points that many depend on"),
        Rule::OutsideAtData => t("arch.rule_outside", "Outsiders at a database"),
        Rule::StillNeeded => t("arch.rule_needed", "Gone or going, but still needed"),
        Rule::SharedStore => t("arch.rule_shared", "Stores that several systems write to"),
        Rule::ManyIn => t("arch.rule_in", "Many connections in"),
        Rule::ManyOut => t("arch.rule_out", "Many connections out"),
        Rule::ManyInAll => t("arch.rule_all", "Many connections in all"),
        Rule::Alone => t("arch.rule_alone", "Without any connection"),
        Rule::AlmostTheSame => t("arch.rule_alike", "Almost the same name"),
        Rule::NoDescription => t("arch.rule_undescribed", "Without a description"),
        Rule::NobodyConsumes => t("arch.rule_no_consumer", "Channels that nobody takes from"),
        Rule::NobodyProduces => t("arch.rule_no_producer", "Channels that nobody puts into"),
    }
}

pub(super) fn severity_word(s: Severity) -> &'static str {
    match s {
        Severity::High => t("arch.high", "High"),
        Severity::Medium => t("arch.medium", "Medium"),
        Severity::Low => t("arch.low", "Low"),
    }
}

pub(super) fn severity_color(s: Severity) -> &'static str {
    match s {
        Severity::High => "#e03131",
        Severity::Medium => "#e8590c",
        Severity::Low => "#1971c2",
    }
}

/// Another shape for each, so that it isn't only the colour that tells them apart.
pub(super) fn severity_icon(s: Severity) -> &'static str {
    match s {
        Severity::High => "M10 2.5 L18 16.5 L2 16.5 Z M10 7.5 L10 11.8 M10 13.8 L10 14.2",
        Severity::Medium => "M10 2 L18 10 L10 18 L2 10 Z M10 6.5 L10 11 M10 13 L10 13.4",
        Severity::Low => "O10 10 7.5 7.5 M10 9 L10 14 M10 6.2 L10 6.6",
    }
}

pub(super) fn said(x: &Text) -> String {
    let v: Vec<(&str, &str)> = x.values.iter().map(|(k, v)| (*k, v.as_str())).collect();
    fill(x.key, x.english, &v)
}

impl App {
    /// All that's found in the domain that's chosen, worked out once for each change.
    pub fn found_here(&mut self) -> Arc<Vec<Finding>> {
        let domain = self.chosen_domain();
        let Some(s) = self.session() else { return Default::default() };
        let g = s.graph().clone();
        if let Some((of, d, l)) = &self.architecture.findings.made
            && Arc::ptr_eq(of, &g) && *d == domain
        {
            return l.clone();
        }
        let l = Arc::new(findings(s.model(), &g, domain.as_deref()));
        self.architecture.findings.made = Some((g, domain, l.clone()));
        l
    }

    /// How much is found, with the way there. For the page on how a landscape is.
    pub(super) fn findings_way(&mut self, ui: &mut Ui) {
        let all = self.found_here();
        let n = |s: Severity| all.iter().filter(|f| f.left.is_none() && f.severity == s).count().to_string();
        ui.label(RichText::new(t("arch.findings", "Findings")).size(15.0).strong());
        let text = fill("arch.findings_n", "High: {high}, medium: {medium}, low: {low}", &[("high", &n(Severity::High)), ("medium", &n(Severity::Medium)), ("low", &n(Severity::Low))]);
        if Self::way(ui, LOOK, &text, true) {
            self.turn_to(Page::Findings);
        }
        ui.add_space(10.0);
    }

    pub(super) fn findings_page(&mut self, ui: &mut Ui) {
        let all = self.found_here();
        // what stands out by itself, and what isn't as somebody wants it
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let rules = self.breaches_here().iter().filter(|b| b.except.is_none()).count();
            let found = all.iter().filter(|f| f.left.is_none()).count();
            for (is, name, n) in [(false, t("arch.what_stands_out", "What stands out"), found), (true, t("arch.broken_rules", "Broken rules"), rules)] {
                let on = self.architecture.findings.rules == is;
                let b = ui.selectable_label(on, format!("{name}  {n}"));
                b.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, on, format!("{name}, {n}")));
                if b.clicked() {
                    self.architecture.findings.rules = is;
                }
            }
        });
        ui.add_space(2.0);
        if self.architecture.findings.rules {
            return self.breaches_part(ui);
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            looker(ui, &mut self.architecture.findings.search, t("arch.search_findings", "Search findings..."));
            self.domain_pick(ui, "domain of the page");
            let p = &mut self.architecture.findings;
            let there: Vec<(Rule, String)> = Rule::ALL.into_iter().filter(|r| p.rule == Some(*r) || all.iter().any(|f| f.rule == *r)).map(|r| (r, rule_word(r).to_string())).collect();
            narrow(ui, "f rule", t("arch.rule_filter", "Filter by what was found"), &mut p.rule, t("arch.any_rule", "All kinds"), there, 190.0);
            let mut team = p.team.clone();
            if let Some(m) = self.session().map(|s| s.model().clone()) {
                let teams = || m.teams.values().map(|t| (t.id.clone(), t.name.clone())).collect();
                wanted(ui, "f looked after", t("arch.looked_after_filter", "Filter by who looks after it"), &mut team, (t("arch.any_team", "Any team"), t("arch.no_team", "No team")), teams, 110.0);
            }
            self.architecture.findings.team = team;
            if ui.selectable_label(self.architecture.findings.limits, t("arch.limits", "Limits…")).clicked() {
                self.architecture.findings.limits ^= true;
            }
            if ui.button(t("arch.as_report", "As a report…")).clicked() {
                let scope = self.chosen_domain().map_or(Scope::Landscape, Scope::Domain);
                self.ask_give(Some(scope), Some(super::Format::Pdf));
                if let Some(crate::app::Dialog::Architecture(super::ArchitectureDialog::Give(g))) = &mut self.dialog {
                    g.findings = true;
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            let p = &mut self.architecture.findings;
            for s in Severity::ALL {
                let n = all.iter().filter(|f| f.severity == s && f.left.is_none()).count();
                let on = p.severity == Some(s);
                let mut b = egui::Button::new(RichText::new(format!("{}  {n}", severity_word(s))).size(12.0)).corner_radius(9);
                if on {
                    b = b.fill(ui.visuals().widgets.active.bg_fill).stroke(egui::Stroke::new(1.0, accent(ui.visuals().dark_mode)));
                }
                let b = ui.add_enabled(n > 0 || on, b);
                b.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, n > 0 || on, on, severity_word(s)));
                if b.clicked() {
                    p.severity = if on { None } else { Some(s) };
                }
            }
            let left = all.iter().filter(|f| f.left.is_some()).count();
            if left > 0 || p.with_left {
                ui.checkbox(&mut p.with_left, fill("arch.with_left", "Also those left as they are ({n})", &[("n", &left.to_string())]));
            }
        });
        ui.add_space(4.0);
        self.split(ui, Self::findings_table, Self::findings_pane);
    }

    fn findings_shown(&mut self) -> Vec<Finding> {
        let all = self.found_here();
        let Some(m) = self.session().map(|s| s.model()) else { return vec![] };
        let p = &self.architecture.findings;
        let text = plain_name(&p.search);
        let team = |f: &Finding| match &p.team {
            Want::Any => true,
            Want::None => f.team.is_none(),
            Want::One(t) => f.team.as_ref() == Some(t),
        };
        let fits = |f: &&Finding| {
            (p.with_left || f.left.is_none()) && p.severity.is_none_or(|s| f.severity == s) && p.rule.is_none_or(|r| f.rule == r) && team(f)
                && (text.is_empty() || plain_name(&said(&f.title(m))).contains(&text) || plain_name(rule_word(f.rule)).contains(&text))
        };
        let mut out: Vec<Finding> = all.iter().filter(fits).cloned().collect();
        match p.table.sort.by {
            // that's how they come
            Column::Status => {}
            Column::Type => out.sort_by_key(|f| f.rule),
            Column::Usage => out.sort_by_cached_key(|f| (f.team.is_none(), f.team.as_ref().map(|t| m.name_of(Kind::Team, t).to_lowercase()))),
            _ => out.sort_by_cached_key(|f| plain_name(&said(&f.title(m)))),
        }
        if p.table.sort.down {
            out.reverse();
        }
        out
    }

    fn findings_table(&mut self, ui: &mut Ui) {
        let rows = self.findings_shown();
        let all = self.found_here();
        let open = all.iter().filter(|f| f.left.is_none() || self.architecture.findings.with_left).count();
        let mut table = std::mem::take(&mut self.architecture.findings.table);
        table.chosen.keep(|k| rows.iter().any(|f| f.key == *k));
        count_line(ui, rows.len(), open, table.chosen.ids.len());
        if rows.is_empty() {
            let about = (t("arch.nothing_found", "Nothing was found"), t("arch.nothing_found_about", "By the limits that this landscape has, nothing in how it's put together stands out."));
            if nothing_here(ui, open == 0, about) {
                let p = &mut self.architecture.findings;
                (p.severity, p.rule, p.team) = (None, None, Want::Any);
                p.search.clear();
            }
            self.architecture.findings.table = table;
            return;
        }
        let ids: Vec<Id> = rows.iter().map(|f| f.key.clone()).collect();
        if self.dialog.is_none() {
            table.keys(ui, &ids);
        }
        let cols = [
            Col { name: t("arch.severity", "Severity"), width: 96.0, sort: Some(Column::Status) },
            Col { name: t("arch.what_was_found", "What was found"), width: -3.4, sort: Some(Column::Name) },
            Col { name: t("arch.kind", "Kind"), width: -1.6, sort: Some(Column::Type) },
            Col { name: t("arch.looked_after", "Looked after by"), width: 128.0, sort: Some(Column::Usage) },
        ];
        let modifiers = ui.input(|i| i.modifiers);
        let mut chosen = std::mem::take(&mut table.chosen);
        let dark = self.prefs.dark;
        let (mut show, mut clicked) = (None, false);
        table.show(ui, &cols, rows.len(), |ui, i, r, cells| {
            let f = &rows[i];
            let Some(m) = self.session().map(|s| s.model()) else { return };
            let title = said(&f.title(m));
            let on = chosen.has(&f.key);
            let resp = ground(ui, r, &f.key, &format!("{}: {title}", severity_word(f.severity)), on);
            let v = ui.visuals();
            let (ink, weak) = (v.text_color(), v.weak_text_color());
            let gone = f.left.is_some();
            let color = if gone { weak } else { shade(severity_color(f.severity), dark) };
            icons::paint(ui.painter(), square(cells[0].left() + 9.0, r, 16.0), severity_icon(f.severity), color, 1.5);
            cell(ui.painter(), cells[0].with_min_x(cells[0].left() + 24.0), if gone { t("arch.left", "Left") } else { severity_word(f.severity) }, if gone { weak } else { ink }, 12.5);
            cell(ui.painter(), cells[1], &visual(&title), if gone { weak } else { ink }, 13.5);
            cell(ui.painter(), cells[2], rule_word(f.rule), weak, 12.5);
            if let Some(t_) = f.team.as_ref().filter(|_| cells[3].is_positive()) {
                let c = m.teams.get(t_).map(|x| shade(&crate::architecture::ownership::color_of(x), dark)).unwrap_or(weak);
                ui.painter().circle_filled(pos2(cells[3].left() + 5.0, r.center().y), 4.0, c);
                cell(ui.painter(), cells[3].with_min_x(cells[3].left() + 14.0), &visual(&m.name_of(Kind::Team, t_)), ink, 12.5);
            }
            if resp.double_clicked() {
                show = Some(f.clone());
            } else if resp.clicked() {
                chosen.click(&ids, &f.key, modifiers);
                clicked = true;
            }
        });
        if clicked {
            self.architecture.findings.limits = false;
        }
        table.chosen = chosen;
        self.architecture.findings.table = table;
        if let Some(f) = show {
            self.show_finding(&f);
        }
    }

    fn findings_pane(&mut self, ui: &mut Ui) {
        if self.architecture.findings.limits {
            return self.limits_part(ui);
        }
        let all = self.found_here();
        let ids = self.architecture.findings.table.chosen.ids.clone();
        let chosen: Vec<Finding> = ids.iter().filter_map(|k| all.iter().find(|f| f.key == *k)).cloned().collect();
        match &chosen[..] {
            [] => {
                ui.add_space(30.0);
                let about = t("arch.findings_about", "What stands out in how things are put together, by fixed rules and without AI. None of it has to be wrong. Choose one to see why it's here and what one can do, or to leave it as it is with a reason.");
                ui.label(RichText::new(about).weak());
            }
            [f] => self.about_finding(ui, f),
            several => {
                ui.label(RichText::new(fill("arch.selected", "{count} selected", &[("count", &several.len().to_string())])).strong());
                self.finding_choices(ui, several);
            }
        }
    }

    fn about_finding(&mut self, ui: &mut Ui, f: &Finding) {
        let Some((m, g)) = self.session().map(|s| (s.model().clone(), s.graph().clone())) else { return };
        let dark = self.prefs.dark;
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
            icons::paint(ui.painter(), r, severity_icon(f.severity), shade(severity_color(f.severity), dark), 1.5);
            ui.label(RichText::new(format!("{}  ·  {}", severity_word(f.severity), rule_word(f.rule))).size(12.0).weak());
        });
        wrapped(ui, &said(&f.title(&m)), |t| t.size(15.0));
        head(ui, t("arch.why_here", "Why it's here"));
        wrapped(ui, &said(&f.why), |t| t);
        head(ui, t("arch.what_to_do", "What one can do"));
        wrapped(ui, &said(&f.advice()), |t| t);
        ui.add_space(6.0);
        if let Some(c) = &f.channel
            && Self::way(ui, super::channels::CHANNEL, &visual(&fill("arch.show_channel", "Show the channel {name}", &[("name", &m.name_of(Kind::Channel, c))])), true)
        {
            return self.show_written(Kind::Channel, c);
        }
        let on = best_diagram(&m, &g, f);
        let label = t("arch.show_finding", "Show it on a diagram");
        let b = ui.add_enabled_ui(on.is_some(), |ui| first_button(ui, label, vec2(ui.available_width(), 28.0))).inner;
        let b = b.on_disabled_hover_text(t("arch.on_none", "That isn't on any diagram"));
        if b.clicked() {
            return self.show_finding(f);
        }
        head(ui, t("arch.its_about", "It's about"));
        for o in f.objects.iter().take(25) {
            let Some(x) = m.objects.get(o) else { continue };
            if Self::way(ui, kind_icon(x.kind), &visual(&m.path_of(o)), true) {
                return self.show_row(Kind::Object, o);
            }
        }
        for c in f.connections.iter().take(25) {
            if Self::way(ui, Page::Connections.icon(), &visual(&connection_name(&m, c)), true) {
                return self.show_row(Kind::Connection, c);
            }
        }
        let more = f.objects.len().saturating_sub(25) + f.connections.len().saturating_sub(25);
        if more > 0 {
            ui.label(RichText::new(fill("arch.n_more", "{n} more", &[("n", &more.to_string())])).size(12.0).weak());
        }
        self.finding_choices(ui, std::slice::from_ref(f));
        ui.add_space(12.0);
    }

    /// Who looks after these, and whether they stay as they are.
    fn finding_choices(&mut self, ui: &mut Ui, all: &[Finding]) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let left = all.iter().filter_map(|f| f.left.clone()).next();
        if let [Finding { left: Some(l), .. }] = all {
            head(ui, t("arch.left_as_it_is", "Left as it is"));
            wrapped(ui, &l.reason, |t| t);
            ui.label(RichText::new(visual(&format!("{}, {}", who(&l.author), super::overview::ago(l.time)))).size(12.0).weak());
        }
        if self.view {
            if let [Finding { team: Some(t_), .. }] = all {
                head(ui, t("arch.looked_after", "Looked after by"));
                ui.label(visual(&m.name_of(Kind::Team, t_)));
            }
            return;
        }
        let mut notes = vec![];
        let note = |f: &Finding, v: Value| Some((f.key.clone(), v));
        if !m.teams.is_empty() {
            let title = t("arch.looked_after", "Looked after by");
            head(ui, title);
            let first = all[0].team.clone();
            let same = all.iter().all(|f| f.team == first);
            let teams = m.teams.values().map(|t| (t.id.clone(), t.name.clone())).collect();
            let nobody = if same { t("arch.nobody", "Nobody") } else { t("arch.mixed", "Mixed") };
            match search_pick(ui, "looked after", title, first.as_ref().filter(|_| same), nobody, teams, false) {
                Some(Picked::One(t_)) => notes.extend(all.iter().filter_map(|f| {
                    let there = m.landscape.checks.notes.get(&f.key).is_some_and(|n| !n.about.is_empty());
                    note(f, if there { json!({ "team": t_ }) } else { json!({ "team": t_, "about": f.about }) })
                })),
                Some(Picked::Nothing) => notes.extend(all.iter().filter_map(|f| note(f, if f.left.is_some() { json!({ "team": null }) } else { Value::Null }))),
                _ => {}
            }
            if !notes.is_empty() {
                return self.note_findings("Say who looks after it", notes);
            }
        }
        ui.add_space(6.0);
        if left.is_some() {
            if ui.button(t("arch.look_again", "Look at it again")).clicked() {
                notes.extend(all.iter().filter(|f| f.left.is_some()).filter_map(|f| note(f, if f.team.is_some() { json!({ "left": null }) } else { Value::Null })));
                self.note_findings("Look at it again", notes);
            }
            return;
        }
        head(ui, t("arch.leave_it", "Leave it as it is"));
        let label = t("arch.leave_why", "Why it's fine this way");
        let reason = &mut self.architecture.findings.reason;
        let edit = ui.add(egui::TextEdit::multiline(reason).desired_rows(2).desired_width(f32::INFINITY).hint_text(label).char_limit(1000));
        edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, label));
        let said = reason.trim().to_string();
        if ui.add_enabled(!said.is_empty(), egui::Button::new(t("arch.leave_button", "Leave it"))).on_disabled_hover_text(t("arch.leave_say_why", "Say why first")).clicked() {
            reason.clear();
            let author = self.session().map(|s| s.author.clone()).unwrap_or_default();
            notes.extend(all.iter().filter_map(|f| note(f, json!({ "left": { "reason": said, "author": author, "time": now_ms() }, "about": f.about }))));
            self.note_findings("Leave it as it is", notes);
        }
        let about = t("arch.leave_about", "It's kept in the project and out of the list. It comes back once there's something new about it.");
        ui.label(RichText::new(about).size(12.0).weak());
    }

    fn note_findings(&mut self, label: &str, notes: Vec<(String, Value)>) {
        let notes: serde_json::Map<String, Value> = notes.into_iter().collect();
        self.patch_checks(label, json!({ "notes": notes }));
    }

    fn patch_checks(&mut self, label: &str, checks: Value) {
        let Some(id) = self.session().map(|s| s.model().landscape.id.clone()) else { return };
        self.carry_out(label, vec![Command::Patch { kind: Kind::Landscape, id, fields: super::fields(json!({ "checks": checks })) }]);
    }

    /// From how many on something is found, for this landscape.
    fn limits_part(&mut self, ui: &mut Ui) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let checks = &m.landscape.checks;
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("arch.limits_of", "Limits for this landscape")).size(15.5));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icon_button(ui, icons::CLOSE, t("arch.close_limits", "Close the limits"), false, true, 24.0, "").clicked() {
                    self.architecture.findings.limits = false;
                }
            });
        });
        wrapped(ui, t("arch.limits_about", "They're kept in the project, so everybody sees the same. From twice a limit on, something is severe."), |t| t.size(12.0).weak());
        let mut wanted = None;
        ui.add_enabled_ui(!self.view, |ui| {
            for r in Rule::ALL {
                ui.add_space(5.0);
                let (now, (least, most)) = (checks.limit(r), r.range());
                let mut on = now > 0;
                if ui.checkbox(&mut on, rule_word(r)).changed() {
                    wanted = Some((r, if on { json!(null) } else { json!(0) }));
                }
                if !on || least == most {
                    continue;
                }
                ui.horizontal(|ui| {
                    ui.add_space(22.0);
                    if r == Rule::NoDescription {
                        let all = [(1, t("arch.deep_1", "Systems")), (2, t("arch.deep_2", "And apps and stores")), (3, t("arch.deep_3", "And components"))].map(|(n, s)| (n, s.to_string()));
                        ui.set_max_width(210.0);
                        if let Some(n) = pick(ui, "deep", t("arch.how_deep", "How far down descriptions are looked for"), &now, &all) {
                            wanted = Some((r, json!(n)));
                        }
                        return;
                    }
                    let key = egui::Id::unique(("limit", r.id()));
                    let mut n = ui.data(|d| d.get_temp::<u32>(key)).unwrap_or(now);
                    let name = fill("arch.limit_of", "From how many on: {name}", &[("name", rule_word(r))]);
                    ui.label(RichText::new(t("arch.from_on", "From")).size(12.5));
                    let v = ui.add(egui::DragValue::new(&mut n).range(least..=most).speed(0.1));
                    v.widget_info(|| egui::WidgetInfo::labeled(egui::Role::SpinButton, true, &name));
                    // one step for all of a drag, and for all that's typed
                    if v.dragged() || v.has_focus() {
                        ui.data_mut(|d| d.insert_temp(key, n));
                    } else {
                        ui.data_mut(|d| d.remove::<u32>(key));
                        if n != now {
                            wanted = Some((r, json!(n)));
                        }
                    }
                    if now != r.usual() && ui.small_button(fill("arch.usual_limit", "Back to {n}", &[("n", &r.usual().to_string())])).clicked() {
                        wanted = Some((r, json!(null)));
                    }
                });
            }
        });
        ui.add_space(12.0);
        if let Some((r, v)) = wanted {
            // what's usual isn't kept, so that it goes along if that changes
            let v = if v == json!(r.usual()) { Value::Null } else { v };
            self.patch_checks(&format!("Change limits: {}", r.name()), json!({ "limits": { r.id(): v } }));
        }
    }

    /// Opens the diagram that shows most of it, with what it's about in the light.
    pub fn show_finding(&mut self, f: &Finding) {
        let Some(s) = self.session() else { return };
        let Some(d) = best_diagram(s.model(), s.graph(), f) else { return self.tell(t("arch.on_none", "That isn't on any diagram")) };
        let title = said(&f.title(s.model()));
        self.light_up(&d, title, severity_color(f.severity), &f.objects, &f.connections);
    }
}
