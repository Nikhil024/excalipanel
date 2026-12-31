//! The page with decisions: what was decided about the architecture, why, by whom, and what it's about. Once something is
//! accepted it stays as it was written.

use super::history::{when, who};
use super::inspector::{Picked, head, parent_name, pick, search_pick};
use super::objects::{at_right, looker, nothing_here, square};
use super::table::{cell, ground, pill};
use super::{App, KnowledgeDialog, Page, kind_icon};
use crate::app::Dialog;
use crate::architecture::links::Target;
use crate::architecture::{Command, Decision, DecisionStatus, Id, Kind, Record, Showing, is_open, plain_name};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::new_id;
use crate::ui::{accent, danger_item, first_button, icon_button};
use egui::{RichText, Sense, Ui, vec2};
use serde_json::json;
use std::sync::Arc;

pub(super) const DECISION: &str = "M10 3 L10 17 M5 17 L15 17 M4 6 L16 6 M4 6 L1.5 11 L6.5 11 Z M16 6 L13.5 11 L18.5 11 Z";

/// Where a click leads.
type Way = Box<dyn FnOnce(&mut App)>;

#[derive(Default)]
pub struct DecisionsPage {
    pub search: String,
    pub status: Option<DecisionStatus>,
    pub chosen: Option<Id>,
}

pub(super) fn status_word(s: DecisionStatus) -> &'static str {
    match s {
        DecisionStatus::Draft => t("arch.decision_draft", "Draft"),
        DecisionStatus::Accepted => t("arch.decision_accepted", "Accepted"),
        DecisionStatus::Rejected => t("arch.decision_rejected", "Rejected"),
        DecisionStatus::Superseded => t("arch.decision_superseded", "Superseded"),
        DecisionStatus::Deprecated => t("arch.decision_deprecated", "Deprecated"),
    }
}

const STATUSES: [DecisionStatus; 5] = [DecisionStatus::Draft, DecisionStatus::Accepted, DecisionStatus::Rejected, DecisionStatus::Superseded, DecisionStatus::Deprecated];

fn status_colors(s: DecisionStatus) -> (&'static str, &'static str) {
    match s {
        DecisionStatus::Draft => ("#e7f5ff", "#1864ab"),
        DecisionStatus::Accepted => ("#d3f9d8", "#1e6b2e"),
        DecisionStatus::Rejected => ("#ffe3e3", "#c92a2a"),
        DecisionStatus::Superseded | DecisionStatus::Deprecated => ("#e9ecef", "#495057"),
    }
}

fn day_text(d: &Decision) -> String {
    d.date.clone().unwrap_or_else(|| super::overview::ago(d.created))
}

impl App {
    pub fn show_decision(&mut self, id: &str) {
        self.turn_to(Page::Decisions);
        self.architecture.decisions = DecisionsPage { chosen: Some(id.into()), ..Default::default() };
    }

    /// Starts a new one, about nothing or about something.
    pub fn new_decision(&mut self, about: Option<(Kind, Id)>) {
        self.settle();
        let Some(s) = self.session() else { return };
        let number = s.model().decisions.values().map(|d| d.number).max().unwrap_or(0) + 1;
        let mut d = Decision {
            id: new_id(),
            number,
            title: t("arch.untitled_decision", "Untitled decision").into(),
            author: self.prefs.author.clone(),
            date: Some(crate::architecture::now().format("%Y-%m-%d").to_string()),
            ..Default::default()
        };
        match about {
            Some((Kind::Object, id)) => d.objects.push(id),
            Some((Kind::Diagram, id)) => d.diagrams.push(id),
            _ => {}
        }
        // a proposal that's open is what it's most likely about
        if let Showing::Draft(id) = s.showing() {
            d.drafts.push(id.clone());
        }
        let id = d.id.clone();
        if self.carry_out(&format!("Add decision {number}"), vec![Command::Put { record: Record::Decision(Arc::new(d)) }]) {
            self.show_decision(&id);
        }
    }

    pub(super) fn decisions_page(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            looker(ui, &mut self.architecture.decisions.search, t("arch.search_decisions", "Search decisions..."));
            ui.scope(|ui| {
                ui.set_max_width(140.0);
                let all: Vec<(Option<DecisionStatus>, String)> = std::iter::once((None, t("arch.any_status", "Any status").to_string())).chain(STATUSES.map(|s| (Some(s), status_word(s).to_string()))).collect();
                if let Some(s) = pick(ui, "f decision", t("arch.status_filter", "Filter by status"), &self.architecture.decisions.status, &all) {
                    self.architecture.decisions.status = s;
                }
            });
            if !self.view {
                at_right(ui, 120.0, |ui| {
                    if first_button(ui, t("arch.new_decision", "New decision"), vec2(120.0, 28.0)).clicked() {
                        self.new_decision(None);
                    }
                });
            }
        });
        ui.add_space(4.0);
        self.split(ui, Self::decisions_list, Self::about_decision);
    }

    fn decisions_list(&mut self, ui: &mut Ui) {
        let Some(s) = self.session() else { return };
        let page = &self.architecture.decisions;
        let wanted = plain_name(&page.search);
        let all = &s.model().decisions;
        let fits = |d: &&Arc<Decision>| {
            page.status.is_none_or(|s| d.status == s) && plain_name(&format!("{}. {} {} {} {} {} {}", d.number, d.title, d.summary, d.context, d.decision, d.notes, d.author)).contains(&wanted)
        };
        let mut rows: Vec<Arc<Decision>> = all.values().filter(fits).cloned().collect();
        // the latest first, as in a diary
        rows.sort_by_key(|d| std::cmp::Reverse((d.date.clone().unwrap_or_default(), d.number)));
        if rows.is_empty() {
            let about = (t("arch.no_decisions", "No decisions are written down yet"), t("arch.no_decisions_about", "Note what you decided and why, and link what it's about. Once it's accepted it can't be changed any more."));
            if nothing_here(ui, all.is_empty(), about) {
                self.architecture.decisions = DecisionsPage::default();
            }
            return;
        }
        let chosen = page.chosen.clone();
        let dark = self.prefs.dark;
        let mut now = None;
        ui.spacing_mut().item_spacing.y = 1.0;
        let height = 44.0;
        egui::ScrollArea::vertical().auto_shrink(false).show_rows(ui, height, rows.len(), |ui, seen| {
            for d in &rows[seen] {
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width() - 10.0, height), Sense::hover());
                let name = format!("{}. {}", d.number, d.title);
                let resp = ground(ui, r, &d.id, &fill("arch.decision_row", "{name}, decision", &[("name", &name)]), chosen.as_ref() == Some(&d.id));
                let (v, line) = (ui.visuals(), |top: f32, bottom: f32, left: f32, right: f32| egui::Rect::from_min_max(egui::pos2(r.left() + left, r.top() + top), egui::pos2(r.right() - right, r.top() + bottom)));
                icons::paint(ui.painter(), square(r.left() + 16.0, r, 16.0), DECISION, accent(v.dark_mode), 1.2);
                cell(ui.painter(), line(3.0, 23.0, 32.0, 110.0), &visual(&name), v.text_color(), 13.5);
                let about = if d.summary.trim().is_empty() { format!("{} · {}", day_text(d), who(&d.author)) } else { format!("{} · {} · {}", day_text(d), who(&d.author), d.summary) };
                cell(ui.painter(), line(22.0, 41.0, 32.0, 8.0), &visual(&about), v.weak_text_color(), 11.5);
                let (ground, ink) = status_colors(d.status);
                let color = |c: &str| super::knowledge::shade(c, dark);
                pill(ui.painter(), line(3.0, 24.0, r.width() - 100.0, 4.0), status_word(d.status), color(ground), color(ink));
                if resp.clicked() {
                    now = Some(d.id.clone());
                }
            }
        });
        if now.is_some() {
            self.architecture.decisions.chosen = now;
        }
    }

    fn set_decision_status(&mut self, d: &Decision, s: DecisionStatus) {
        self.patch(&format!("{} decision {}", status_word(s), d.number), Kind::Decision, &d.id, json!({ "status": s }));
    }

    fn about_decision(&mut self, ui: &mut Ui) {
        let chosen = self.architecture.decisions.chosen.clone();
        let Some(d) = chosen.and_then(|c| self.session()?.model().decisions.get(&c).cloned()) else {
            ui.add_space(30.0);
            ui.label(RichText::new(t("arch.choose_decision", "Click a decision to read it.")).weak());
            return;
        };
        let edit = !self.view && is_open(&d);
        let (ground, ink) = status_colors(d.status);
        let dark = self.prefs.dark;
        let color = |c: &str| super::knowledge::shade(c, dark);
        ui.horizontal(|ui| {
            ui.label(RichText::new(fill("arch.decision_n", "Decision {n}", &[("n", &d.number.to_string())])).strong());
            ui.label(RichText::new(format!("  {}  ", status_word(d.status))).size(12.0).color(color(ink)).background_color(color(ground)));
            self.follow_part(ui, "decision", &d.id);
        });
        if !self.view {
            let ways: &[(DecisionStatus, &str)] = match d.status {
                DecisionStatus::Draft => &[(DecisionStatus::Accepted, t("arch.accept", "Accept")), (DecisionStatus::Rejected, t("arch.reject", "Reject"))],
                DecisionStatus::Rejected => &[(DecisionStatus::Draft, t("arch.reopen", "Take up again"))],
                DecisionStatus::Accepted => &[(DecisionStatus::Superseded, t("arch.supersede", "Superseded")), (DecisionStatus::Deprecated, t("arch.deprecate", "No longer applies"))],
                _ => &[],
            };
            ui.horizontal(|ui| {
                for (s, word) in ways {
                    if ui.button(*word).clicked() {
                        self.settle();
                        self.set_decision_status(&d, *s);
                    }
                }
            });
            if !is_open(&d) {
                ui.label(RichText::new(t("arch.decided_about", "It was decided, so it stays as it's written. If you think otherwise by now, write another one.")).size(12.0).weak());
            }
        }
        if edit {
            let of = (Kind::Decision, d.id.as_str());
            self.text_field(ui, of, "title", &d.title, t("arch.title", "Title"), 1);
            ui.columns(2, |c| {
                self.text_field(&mut c[0], of, "date", d.date.as_deref().unwrap_or_default(), t("arch.date", "Date"), 1);
                self.text_field(&mut c[1], of, "author", &d.author, t("arch.author", "Author"), 1);
            });
            self.text_field(ui, of, "summary", &d.summary, t("arch.summary", "Summary"), 2);
            self.text_field(ui, of, "context", &d.context, t("arch.decision_context", "Context"), 4);
            self.text_field(ui, of, "decision", &d.decision, t("arch.decision", "Decision"), 4);
            self.text_field(ui, of, "notes", &d.notes, t("arch.other_notes", "Other notes"), 2);
            ui.label(RichText::new(t("arch.markdown_hint", "Context, decision and notes can have Markdown. Type # to name an object, a diagram, a document and so on.")).size(11.5).weak());
        } else {
            ui.label(RichText::new(visual(&d.title)).size(18.0));
            ui.label(RichText::new(visual(&format!("{} · {}", day_text(&d), who(&d.author)))).size(12.0).weak());
            if !d.summary.trim().is_empty() {
                crate::ui::wrapped(ui, &visual(&d.summary), |t| t);
            }
            for (title, text) in [(t("arch.decision_context", "Context"), &d.context), (t("arch.decision", "Decision"), &d.decision), (t("arch.other_notes", "Other notes"), &d.notes)] {
                if text.trim().is_empty() {
                    continue;
                }
                head(ui, title);
                let read = self.read_text(text);
                let open = ui.push_id(title, |ui| super::docs::show_blocks(ui, &read)).inner;
                if let Some(l) = open {
                    self.follow_link(&l);
                }
                ui.spacing_mut().item_spacing.y = 4.0;
            }
        }
        self.evidence(ui, &d, edit);
        self.written_about(ui, Kind::Decision, &d.id);
        head(ui, t("arch.how_it_went", "How it went"));
        for x in &d.transitions {
            let text = fill("arch.transition", "{status}: {when} by {who}", &[("status", status_word(x.status)), ("when", &when(x.time)), ("who", &who(&x.author))]);
            ui.label(RichText::new(visual(&text)).size(12.0));
        }
        if Self::way(ui, super::history::CLOCK, t("arch.its_history", "Its history"), true) {
            return self.show_history_of(Kind::Decision, &d.id);
        }
        if edit {
            ui.add_space(6.0);
            ui.separator();
            if danger_item(ui, t("arch.delete_decision", "Delete decision")) {
                self.settle();
                self.carry_out(&format!("Delete decision {}", d.number), vec![Command::Delete { kind: Kind::Decision, id: d.id.clone() }]);
            }
        }
        ui.add_space(12.0);
    }

    /// What it's about: pages, objects, diagrams, proposals and earlier decisions.
    fn evidence(&mut self, ui: &mut Ui, d: &Decision, edit: bool) {
        head(ui, t("arch.about_what", "What it's about"));
        let Some(s) = self.session() else { return };
        let m = s.model().clone();
        let mut go: Option<Way> = None;
        let mut drop_it: Option<(&'static str, Id)> = None;
        let row = |ui: &mut Ui, icon: &str, name: &str, field: &'static str, id: &Id, there: bool, drop_it: &mut Option<(&'static str, Id)>| -> bool {
            let mut clicked = false;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                let room = ui.available_width() - if edit { 26.0 } else { 0.0 };
                ui.scope(|ui| {
                    ui.set_max_width(room);
                    clicked = Self::way(ui, icon, &visual(name), there);
                });
                if edit && icon_button(ui, icons::CLOSE, &fill("arch.take_away", "Remove {name}", &[("name", name)]), false, true, 22.0, "").clicked() {
                    *drop_it = Some((field, id.clone()));
                }
            });
            clicked
        };
        let gone = |what: &str| fill("arch.not_there", "{what} that isn't there any more", &[("what", what)]);
        for l in &d.links {
            let name = if l.name.trim().is_empty() { &l.url } else { &l.name };
            let fine = crate::architecture::links::target(&l.url) != Target::Refused;
            if row(ui, icons::LINK, name, "links", &l.id, fine, &mut drop_it) {
                let u = l.url.clone();
                go = Some(Box::new(move |a: &mut App| a.ask_open(&u)));
            }
        }
        for id in &d.objects {
            let o = m.objects.get(id);
            let name = o.map_or_else(|| gone(t("arch.object", "Object")), |o| o.name.clone());
            if row(ui, o.map_or(icons::CLOSE, |o| kind_icon(o.kind)), &name, "objects", id, o.is_some(), &mut drop_it) {
                let id = id.clone();
                go = Some(Box::new(move |a: &mut App| a.go_to(&crate::architecture::search::Target::Object(id), false)));
            }
        }
        for id in &d.diagrams {
            let x = m.diagrams.get(id);
            let name = x.map_or_else(|| gone(t("arch.diagram", "Diagram")), |x| x.name.clone());
            if row(ui, icons::DIAGRAM, &name, "diagrams", id, x.is_some(), &mut drop_it) {
                let id = id.clone();
                go = Some(Box::new(move |a: &mut App| a.show_diagram(&id)));
            }
        }
        for id in &d.drafts {
            // it leads to the proposal as it is, and never to how things are now instead
            let x = s.draft(id);
            let name = x.map_or_else(
                || gone(t("arch.proposal", "Proposal")),
                |x| match x.status {
                    crate::architecture::DraftStatus::InProgress => x.name.clone(),
                    crate::architecture::DraftStatus::Merged => fill("arch.merged_named", "{name} (merged)", &[("name", &x.name)]),
                    crate::architecture::DraftStatus::Archived => fill("arch.archived_named", "{name} (archived)", &[("name", &x.name)]),
                },
            );
            if row(ui, super::history::PROPOSAL, &name, "drafts", id, x.is_some(), &mut drop_it) {
                let id = id.clone();
                go = Some(Box::new(move |a: &mut App| a.open_draft(&id)));
            }
        }
        for id in &d.decisions {
            let x = m.decisions.get(id);
            let name = x.map_or_else(|| gone(t("arch.decision", "Decision")), |x| format!("{}. {}", x.number, x.title));
            if row(ui, DECISION, &name, "decisions", id, x.is_some(), &mut drop_it) {
                let id = id.clone();
                go = Some(Box::new(move |a: &mut App| a.show_decision(&id)));
            }
        }
        // those that came later and lead here
        for x in m.decisions.values().filter(|x| x.decisions.contains(&d.id)) {
            if Self::way(ui, DECISION, &visual(&fill("arch.later_decision", "Later: {n}. {name}", &[("n", &x.number.to_string()), ("name", &x.title)])), true) {
                let id = x.id.clone();
                go = Some(Box::new(move |a: &mut App| a.show_decision(&id)));
            }
        }
        if d.links.is_empty() && d.objects.is_empty() && d.diagrams.is_empty() && d.drafts.is_empty() && d.decisions.is_empty() && !edit {
            ui.label(RichText::new(t("arch.nothing_linked", "Nothing is linked")).size(12.5).weak());
        }
        if edit {
            let proposals: Vec<(Id, String)> = s.project().drafts.iter().filter(|x| !d.drafts.contains(&x.id)).map(|x| (x.id.clone(), x.name.clone())).collect();
            let objects = m.objects.values().filter(|o| !matches!(o.kind, crate::architecture::ObjectKind::Root) && !d.objects.contains(&o.id)).map(|o| (o.id.clone(), parent_name(&m, o))).collect();
            let diagrams = m.diagrams.values().filter(|x| !d.diagrams.contains(&x.id)).map(|x| (x.id.clone(), x.name.clone())).collect();
            // earlier ones, so that it never leads to itself
            let earlier = m.decisions.values().filter(|x| x.number < d.number && !d.decisions.contains(&x.id)).map(|x| (x.id.clone(), format!("{}. {}", x.number, x.title))).collect();
            let lists = [
                ("objects", t("arch.add_object", "Add an object"), objects, &d.objects),
                ("diagrams", t("arch.add_diagram", "Add a diagram"), diagrams, &d.diagrams),
                ("drafts", t("arch.add_proposal", "Add a proposal"), proposals, &d.drafts),
                ("decisions", t("arch.add_decision", "Add an earlier decision"), earlier, &d.decisions),
            ];
            for (field, label, all, now) in lists {
                if let Some(Picked::One(id)) = search_pick(ui, &format!("evidence {field}"), label, None, label, all, false) {
                    let mut l = now.clone();
                    l.push(id);
                    self.patch(&format!("Link decision {}", d.number), Kind::Decision, &d.id, json!({ field: l }));
                }
            }
            if ui.add(egui::Button::new(RichText::new(t("arch.add_link", "Add a link")).size(13.0)).right_text(RichText::new("+").weak()).min_size(vec2(ui.available_width(), 24.0))).clicked() {
                let q = KnowledgeDialog::Link { kind: Kind::Decision, of: d.id.clone(), id: None, name: String::new(), url: String::new(), fresh: true };
                self.dialog = Some(Dialog::Architecture(super::ArchitectureDialog::Knowledge(q)));
            }
        }
        if let Some((field, id)) = drop_it {
            let left = match field {
                "links" => json!(d.links.iter().filter(|l| l.id != id).collect::<Vec<_>>()),
                f => {
                    let l = match f {
                        "objects" => &d.objects,
                        "diagrams" => &d.diagrams,
                        "drafts" => &d.drafts,
                        _ => &d.decisions,
                    };
                    json!(l.iter().filter(|x| **x != id).collect::<Vec<_>>())
                }
            };
            self.patch(&format!("Unlink from decision {}", d.number), Kind::Decision, &d.id, json!({ field: left }));
        }
        if let Some(f) = go {
            self.settle();
            f(self);
        }
    }

    /// The decisions about an object or a diagram, and a way to write one.
    pub(super) fn decisions_about(&mut self, ui: &mut Ui, kind: Kind, id: &str) {
        let Some(s) = self.session() else { return };
        let is = |d: &&Arc<Decision>| if kind == Kind::Diagram { d.diagrams.iter().any(|x| x == id) } else { d.objects.iter().any(|x| x == id) };
        let mut all: Vec<Arc<Decision>> = s.model().decisions.values().filter(is).cloned().collect();
        if all.is_empty() {
            return;
        }
        all.sort_by_key(|d| d.number);
        ui.add_space(4.0);
        ui.label(RichText::new(t("arch.decisions_about", "Decisions about it")).size(12.0).weak());
        for d in all {
            if Self::way(ui, DECISION, &visual(&format!("{}. {}", d.number, d.title)), true) {
                self.show_decision(&d.id);
            }
        }
    }
}
