//! Proposals: the page that lists them with what each changes, and the window that merges one.

use super::dialogs::field;
use super::history::{PROPOSAL, field_word, how_word, value_text, when, who};
use super::inspector::head;
use super::objects::{at_right, looker, nothing_here, square};
use super::table::{cell, ground};
use super::{App, ArchitectureDialog, Page};
use crate::app::Dialog;
use crate::architecture::history::{self, Difference, How, differences};
use crate::architecture::merge::{Choices, Clash, Conflict, Merged, Side, Spot};
use crate::architecture::{Draft, DraftStatus, Id, Kind, Showing, plain_name};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::ui::{BAD, bad, accent, danger_item, first_button, icon_button, item, wrapped};
use egui::{Color32, RichText, Sense, Ui, vec2};
use std::sync::Arc;

#[derive(Default)]
pub struct DraftsPage {
    pub search: String,
    pub chosen: Option<Id>,
    /// Among the changes of the one that's chosen.
    pub find: String,
}

/// What's asked about proposals.
#[derive(Clone, Debug)]
pub enum DraftDialog {
    /// A new one, or the name and description of one that's there.
    Name { id: Option<Id>, name: String, description: String, fresh: bool, private: bool },
    Delete { id: Id },
    Merge(Merging),
}

/// A proposal that's about to be merged, with what was decided so far.
#[derive(Clone, Debug)]
pub struct Merging {
    pub id: Id,
    /// The revisions that were looked at.
    reviewed: (u64, u64),
    pub choices: Choices,
    pub(super) made: Arc<Merged>,
    problem: Option<String>,
}

fn status_text(s: DraftStatus) -> &'static str {
    match s {
        DraftStatus::InProgress => t("arch.in_progress", "In progress"),
        DraftStatus::Merged => t("arch.merged", "Merged"),
        DraftStatus::Archived => t("arch.archived", "Archived"),
    }
}

impl App {
    /// Asks what a new proposal is called.
    pub fn ask_new_draft(&mut self) {
        if !self.may("change") {
            return self.tell_no_right();
        }
        self.settle();
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Draft(DraftDialog::Name { id: None, name: String::new(), description: String::new(), fresh: true, private: false })));
    }

    pub fn show_draft_page(&mut self, id: &str) {
        self.turn_to(Page::Drafts);
        self.architecture.drafts = DraftsPage { chosen: Some(id.into()), ..Default::default() };
    }

    /// Shows what merging a proposal would do, and what has to be decided for that.
    pub fn ask_merge(&mut self, id: &str) {
        if !self.may("change") {
            return self.tell_no_right();
        }
        self.settle();
        if let Some(m) = self.merging(id, Choices::new(), None) {
            self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Draft(DraftDialog::Merge(m))));
        }
    }

    fn merging(&self, id: &str, choices: Choices, problem: Option<String>) -> Option<Merging> {
        let s = self.session()?;
        let made = s.merged(id, &choices).ok()?;
        let reviewed = (s.project().revision, s.draft(id)?.revision);
        Some(Merging { id: id.into(), reviewed, choices, made: Arc::new(made), problem })
    }

    /// Decides everything for one side. What only shows then is decided too, and what can't be there is left out.
    fn all_for(&self, id: &str, side: Side) -> Option<Merging> {
        let mut choices = Choices::new();
        let mut made = self.merging(id, choices.clone(), None)?;
        for _ in 0..12 {
            let open: Vec<&Conflict> = made.made.conflicts.iter().filter(|c| c.choice.is_none()).collect();
            if open.is_empty() {
                break;
            }
            // whether something fits is only known once the rest is decided
            let first = open.iter().any(|c| !matches!(c.clash, Clash::Invalid(_)));
            for c in open {
                match c.clash {
                    Clash::Invalid(_) if first => {}
                    Clash::Invalid(_) => drop(choices.insert(c.at.clone(), Side::Latest)),
                    _ => drop(choices.insert(c.at.clone(), side)),
                }
            }
            made = self.merging(id, choices.clone(), None)?;
        }
        Some(made)
    }

    /// Looks at it anew after something was changed. What was chosen only counts where it's still about the same.
    fn merged_again(&self, g: &Merging) -> Option<Merging> {
        let mut n = self.merging(&g.id, g.choices.clone(), None)?;
        for _ in 0..12 {
            let same = |c: &Conflict| g.made.conflicts.iter().any(|o| o.at == c.at && o.clash == c.clash);
            let other: Vec<Spot> = n.made.conflicts.iter().filter(|c| c.choice.is_some() && !same(c)).map(|c| c.at.clone()).collect();
            let mut choices = n.choices.clone();
            choices.retain(|at, _| !other.contains(at));
            if choices.len() == n.choices.len() {
                break;
            }
            n = self.merging(&g.id, choices, None)?;
        }
        Some(n)
    }

    pub(super) fn drafts_page(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            looker(ui, &mut self.architecture.drafts.search, t("arch.search_proposals", "Search proposals..."));
            at_right(ui, 130.0, |ui| {
                if self.may("change") && first_button(ui, t("arch.new_proposal", "New proposal…"), vec2(130.0, 28.0)).clicked() {
                    self.ask_new_draft();
                }
            });
        });
        ui.add_space(4.0);
        self.rules_line(ui);
        self.split(ui, Self::drafts_list, Self::about_draft);
    }

    fn drafts_list(&mut self, ui: &mut Ui) {
        let Some(s) = self.session() else { return };
        let wanted = plain_name(&self.architecture.drafts.search);
        let all = &s.project().drafts;
        if all.is_empty() {
            let about = (t("arch.no_proposals", "There are no proposals yet"), t("arch.no_proposals_about", "Try something out on a copy of the whole landscape. Nothing changes for others until you merge it."));
            nothing_here(ui, true, about);
            return;
        }
        let fits = |d: &&Draft| plain_name(&format!("{} {} {}", d.name, d.description, d.contributors.join(" "))).contains(&wanted);
        let mut rows: Vec<Result<Draft, DraftStatus>> = vec![];
        for st in [DraftStatus::InProgress, DraftStatus::Merged, DraftStatus::Archived] {
            let mut l: Vec<&Draft> = all.iter().filter(|d| d.status == st).filter(fits).collect();
            if l.is_empty() {
                continue;
            }
            l.sort_by_key(|d| std::cmp::Reverse(d.updated));
            rows.push(Err(st));
            rows.extend(l.into_iter().map(|d| Ok(d.clone())));
        }
        if rows.is_empty() && nothing_here(ui, false, ("", "")) {
            self.architecture.drafts.search.clear();
        }
        let chosen = self.architecture.drafts.chosen.clone();
        let (mut now, mut open) = (None, None);
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            for row in &rows {
                let d = match row {
                    Err(s) => {
                        ui.add_space(8.0);
                        ui.label(RichText::new(status_text(*s)).size(12.5).strong());
                        continue;
                    }
                    Ok(d) => d,
                };
                let n = self.changes_of(d).len();
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width() - 10.0, 42.0), Sense::hover());
                let resp = ground(ui, r, &d.id, &fill("arch.proposal_row", "{name}, proposal", &[("name", &d.name)]), chosen.as_ref() == Some(&d.id));
                let v = ui.visuals();
                let ink = if d.status == DraftStatus::InProgress { accent(v.dark_mode) } else { v.weak_text_color() };
                icons::paint(ui.painter(), square(r.left() + 16.0, r, 16.0), PROPOSAL, ink, 1.4);
                let line = |top: f32, bottom: f32| egui::Rect::from_min_max(egui::pos2(r.left() + 32.0, r.top() + top), egui::pos2(r.right() - 8.0, r.top() + bottom));
                cell(ui.painter(), line(3.0, 22.0), &visual(&d.name), v.text_color(), 13.5);
                let changes = if n == 1 { t("arch.one_change", "1 change").to_string() } else { fill("arch.n_changes", "{n} changes", &[("n", &n.to_string())]) };
                let people = if d.contributors.is_empty() { who(&d.author) } else { d.contributors.join(", ") };
                let mut at = line(21.0, 39.0);
                if let Some(s) = self.standing(&d.id).filter(|s| s.state.is_open()) {
                    let word = if s.private { t("arch.only_you_see_it", "Only you see it") } else { super::reviews::state_word(s.state) };
                    let ink = super::knowledge::shade(super::reviews::state_color(s.state), v.dark_mode);
                    at = at.with_min_x(at.left() + cell(ui.painter(), at, word, ink, 11.5) + 6.0);
                }
                cell(ui.painter(), at, &visual(&format!("{changes} · {people} · {}", when(d.updated))), v.weak_text_color(), 11.5);
                if resp.clicked() {
                    now = Some(d.id.clone());
                }
                if resp.double_clicked() {
                    open = Some(d.id.clone());
                }
            }
        });
        if now.is_some() {
            self.architecture.drafts.chosen = now;
            self.architecture.drafts.find.clear();
        }
        if let Some(id) = open {
            self.open_draft(&id);
        }
    }

    pub(super) fn changes_of(&self, d: &Draft) -> Arc<Vec<Difference>> {
        self.differences_of(&format!("draft {} {}", d.id, d.revision), |_| Some(differences(&d.base, &d.model)))
    }

    /// Shows a proposal on the diagram.
    pub fn open_draft(&mut self, id: &str) {
        if self.show_state(Showing::Draft(id.into())) {
            self.turn_to(Page::Diagram);
        }
    }

    fn about_draft(&mut self, ui: &mut Ui) {
        let chosen = self.architecture.drafts.chosen.clone();
        let Some(d) = chosen.and_then(|c| self.session()?.draft(&c).cloned()) else {
            ui.add_space(30.0);
            ui.label(RichText::new(t("arch.choose_proposal", "Click a proposal to see what it changes. A double click opens it.")).weak());
            return;
        };
        ui.horizontal(|ui| {
            match self.standing(&d.id).map(|s| s.state) {
                Some(s) => super::reviews::state_pill(ui, s),
                None => drop(ui.label(RichText::new(status_text(d.status)).strong())),
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let b = icon_button(ui, icons::MORE, t("arch.more", "More"), false, true, 26.0, "");
                egui::Popup::menu(&b).show(|ui| {
                    ui.set_width(190.0);
                    let ask = |d: DraftDialog| Some(Dialog::Architecture(ArchitectureDialog::Draft(d)));
                    if item(ui, t("arch.name_and_description", "Name and description…"), "") {
                        self.dialog = ask(DraftDialog::Name { id: Some(d.id.clone()), name: d.name.clone(), description: d.description.clone(), fresh: true, private: false });
                    }
                    if danger_item(ui, t("arch.delete_proposal", "Delete proposal…")) {
                        self.dialog = ask(DraftDialog::Delete { id: d.id.clone() });
                    }
                });
            });
        });
        ui.label(RichText::new(visual(&d.name)).size(17.0));
        if !d.description.trim().is_empty() {
            wrapped(ui, &visual(&d.description), |t| t);
        }
        let revision = self.session().map_or(0, |s| s.project().revision);
        let since = revision.saturating_sub(d.base_revision);
        let mut about = fill("arch.proposal_from", "Started {when} by {who}, from revision {n}.", &[("when", &when(d.created)), ("who", &who(&d.author)), ("n", &d.base_revision.to_string())]);
        if d.status == DraftStatus::InProgress && since > 0 {
            about += " ";
            about += &fill("arch.newer_revisions", "The landscape is at revision {n} by now.", &[("n", &revision.to_string())]);
        }
        ui.label(RichText::new(about).size(12.0).weak());
        if !d.contributors.is_empty() {
            ui.label(RichText::new(visual(&fill("arch.contributors", "Contributors: {names}", &[("names", &d.contributors.join(", "))]))).size(12.0).weak());
        }
        ui.horizontal_wrapped(|ui| {
            if first_button(ui, t("arch.open", "Open"), vec2(76.0, 26.0)).clicked() {
                self.open_draft(&d.id);
            }
            let big = |s: &'static str| egui::Button::new(s).min_size(vec2(0.0, 26.0));
            if !self.may("change") {
                // it can only be looked at
            } else if d.status == DraftStatus::InProgress {
                let held = self.merge_held(&d.id);
                let b = ui.add_enabled(held.is_none(), big(t("arch.merge", "Merge…")));
                if b.on_disabled_hover_text(visual(held.as_deref().unwrap_or_default())).clicked() {
                    self.ask_merge(&d.id);
                }
                if held.is_some() && self.may("manage") && ui.add(big(t("arch.merge_anyway_button", "Merge anyway…"))).clicked() {
                    self.ask_around(Some(d.id.clone()));
                }
                if ui.add(big(t("arch.archive", "Archive"))).clicked() {
                    self.archive(&d.id, true);
                }
            } else if d.status == DraftStatus::Archived && ui.add(big(t("arch.reopen", "Take up again"))).clicked() {
                self.archive(&d.id, false);
            }
        });
        self.review_part(ui, &d);
        self.follow_part(ui, "proposal", &d.id);
        let l = self.changes_of(&d);
        head(ui, &fill("arch.what_it_changes", "What it changes ({n})", &[("n", &l.len().to_string())]));
        if l.len() > 8 {
            looker(ui, &mut self.architecture.drafts.find, t("arch.find_change", "Find a change..."));
        }
        let wanted = plain_name(&self.architecture.drafts.find);
        let some: Vec<Difference> = l.iter().filter(|x| plain_name(&format!("{} {}", x.name, how_word(x.how))).contains(&wanted)).cloned().collect();
        let id = d.id.clone();
        let at = self.comments_at(&d.id);
        self.difference_list_with(ui, &some, Some(&move |a: &mut App, x: &Difference| a.go_to_difference(&id, x)), &at);
        // decisions tell what it's for
        let about: Vec<(Id, String)> = self.session().map(|s| s.model().decisions.values().filter(|x| x.drafts.contains(&d.id)).map(|x| (x.id.clone(), format!("{}. {}", x.number, x.title))).collect()).unwrap_or_default();
        if !about.is_empty() {
            head(ui, t("arch.decisions_about", "Decisions about it"));
            for (i, name) in about {
                if Self::way(ui, super::decisions::DECISION, &visual(&name), true) {
                    self.show_decision(&i);
                }
            }
        }
    }

    fn archive(&mut self, id: &str, archived: bool) {
        let done = self.session_mut().map(|s| s.archive_draft(id, archived));
        self.after_showing(done.and_then(Result::err).map(|e| e.message));
    }

    /// Goes to something that a proposal changes: in the proposal, or in what it started from if it's gone there.
    fn go_to_difference(&mut self, draft: &str, d: &Difference) {
        let to = if d.how == How::Removed { Showing::Base(draft.into()) } else { Showing::Draft(draft.into()) };
        if !self.show_state(to) {
            return;
        }
        match d.kind {
            Kind::Diagram => {
                self.show_diagram(&d.id);
                // the first thing on it that's another
                let part = d.fields.iter().find_map(|f| f.field.strip_prefix("placements.").or(f.field.strip_prefix("edges.")));
                if let Some(p) = part.filter(|p| self.ed.get(p).is_some()) {
                    self.point_out(p);
                }
            }
            Kind::Flow => {
                let step = self.session().and_then(|s| s.draft(draft)).and_then(|x| history::changed_steps(&x.base, &x.model, &d.id).into_iter().next());
                self.show_flow(&d.id, step.as_deref());
            }
            Kind::Object | Kind::Connection if self.show_where(d.kind, &d.id, None) => {}
            Kind::Object | Kind::Connection => self.show_row(d.kind, &d.id),
            Kind::Tag | Kind::TagGroup => self.turn_to(Page::Tags),
            Kind::Technology => self.turn_to(Page::Technologies),
            Kind::Team => self.turn_to(Page::Teams),
            Kind::Environment => self.show_environments(Some(&d.id)),
            Kind::Decision => self.show_decision(&d.id),
            Kind::Contract | Kind::Channel | Kind::Document => self.show_written(d.kind, &d.id),
            Kind::DiagramGroup | Kind::Domain | Kind::Landscape => self.turn_to(Page::Diagrams),
        }
    }

    // ----------------------------------------------------------- the windows

    /// Returns whether it stays open.
    pub(super) fn draft_dialog(&mut self, ui: &mut Ui, d: &mut DraftDialog) -> bool {
        let mut keep = true;
        match d {
            DraftDialog::Name { id, name, description, fresh, private } => {
                ui.set_width(400.0);
                ui.heading(if id.is_some() { t("arch.name_and_description_title", "Name and description") } else { t("arch.new_proposal_title", "New proposal") });
                if id.is_none() {
                    ui.label(RichText::new(t("arch.new_proposal_about", "It starts as a copy of how all is now. What you add in it is marked as future.")).size(12.5).weak());
                }
                field(ui, t("arch.name", "Name"), name, Some(fresh));
                ui.label(RichText::new(t("arch.description", "Description")).size(12.0));
                let e = ui.add(egui::TextEdit::multiline(description).desired_rows(3).desired_width(f32::INFINITY).margin(egui::Margin::symmetric(8, 5)));
                e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, true, t("arch.description", "Description")));
                if id.is_none() && self.there().is_some() {
                    ui.checkbox(private, t("arch.private_proposal", "Only I see it for now")).on_hover_text(t("arch.private_proposal_about", "Until you show it to others, or say that it's ready for review"));
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let word = if id.is_some() { t("buttons.save", "Save") } else { t("arch.start_it", "Start") };
                    if ui.add_enabled_ui(!name.trim().is_empty(), |ui| first_button(ui, word, vec2(90.0, 28.0)).clicked()).inner {
                        keep = false;
                        let (n, about) = (name.split_whitespace().collect::<Vec<_>>().join(" "), description.trim().to_string());
                        match id {
                            Some(i) => drop(self.session_mut().map(|s| s.describe_draft(i, &n, &about))),
                            None => {
                                if let Some(i) = self.session_mut().map(|s| if *private { s.new_private_draft(&n, &about) } else { s.new_draft(&n, &about) }) {
                                    self.architecture.drafts.chosen = Some(i.clone());
                                    self.open_draft(&i);
                                }
                            }
                        }
                    }
                    keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
                });
            }
            DraftDialog::Delete { id } => {
                let Some(d) = self.session().and_then(|s| s.draft(id)).cloned() else { return false };
                ui.set_width(400.0);
                ui.heading(t("arch.delete_proposal_title", "Delete this proposal?"));
                let n = self.changes_of(&d).len().to_string();
                wrapped(ui, &fill("arch.delete_proposal_about", "“{name}” and its changes ({n}) are gone for good. The landscape itself stays as it is. To only put it aside, archive it.", &[("name", &d.name), ("n", &n)]), |t| t);
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.add_sized(vec2(90.0, 28.0), egui::Button::new(RichText::new(t("arch.delete", "Delete")).color(Color32::WHITE)).fill(BAD)).clicked() {
                        keep = false;
                        let done = self.session_mut().map(|s| s.delete_draft(id));
                        self.after_showing(done.and_then(Result::err).map(|e| e.message));
                    }
                    keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
                });
            }
            DraftDialog::Merge(m) => keep = self.merge_window(ui, m),
        }
        keep
    }

    fn merge_window(&mut self, ui: &mut Ui, g: &mut Merging) -> bool {
        let Some(s) = self.session() else { return false };
        let Some(d) = s.draft(&g.id).cloned() else { return false };
        // somebody else, such as an AI app, may have been quicker. What's shown is never merged as something else
        let stale = g.reviewed != (s.project().revision, d.revision);
        let height = (ui.ctx().content_rect().height() - 150.0).min(620.0);
        ui.set_width(660.0);
        ui.heading(visual(&fill("arch.merge_title", "Merge “{name}”", &[("name", &d.name)])));
        if !d.contributors.is_empty() {
            ui.label(RichText::new(visual(&fill("arch.contributors", "Contributors: {names}", &[("names", &d.contributors.join(", "))]))).size(12.0).weak());
        }
        let (mut changed, mut all) = (false, None);
        let open = g.made.conflicts.iter().filter(|c| c.choice.is_none()).count();
        egui::ScrollArea::vertical().max_height(height - 130.0).show(ui, |ui| {
            if !g.made.conflicts.is_empty() {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(fill("arch.to_decide", "To decide ({n})", &[("n", &g.made.conflicts.len().to_string())])).strong());
                    for (side, label) in [(Side::Draft, t("arch.all_proposed", "All as proposed")), (Side::Latest, t("arch.all_as_now", "All as now"))] {
                        if ui.small_button(label).clicked()
                            && let Some(n) = self.all_for(&g.id, side)
                        {
                            all = Some(n);
                        }
                    }
                });
                for c in g.made.conflicts.iter() {
                    if let Some(side) = self.conflict_row(ui, c) {
                        g.choices.insert(c.at.clone(), side);
                        changed = true;
                    }
                }
                ui.add_space(6.0);
            }
            let revision = g.reviewed;
            let (made, choices) = (g.made.clone(), format!("{:?}", g.choices));
            let l = self.differences_of(&format!("merge {} {revision:?} {choices}", g.id), |s| Some(differences(s.current(), &made.model)));
            ui.label(RichText::new(fill("arch.merge_changes", "What changes ({n})", &[("n", &l.len().to_string())])).strong());
            self.difference_list(ui, &l, None);
        });
        if let Some(n) = all {
            *g = n;
        } else if changed && let Some(n) = self.merging(&g.id, g.choices.clone(), None) {
            *g = n;
        }
        ui.separator();
        ui.label(RichText::new(t("arch.merge_about", "All of it is one step. The outcome is kept as a version, and the project is saved.")).size(12.0).weak());
        if let Some(p) = &g.problem {
            ui.colored_label(bad(ui), visual(p));
        }
        if stale {
            ui.horizontal(|ui| {
                ui.colored_label(bad(ui), t("arch.merge_again", "Something was changed since you opened this."));
                if ui.button(t("arch.look_again", "Look again")).clicked()
                    && let Some(n) = self.merged_again(g)
                {
                    *g = n;
                }
            });
        }
        let mut keep = true;
        ui.horizontal(|ui| {
            if ui.add_enabled_ui(open == 0 && !stale, |ui| first_button(ui, t("arch.merge_now", "Merge"), vec2(90.0, 28.0)).clicked()).inner {
                match self.merge_and_save(&g.id, &g.choices, g.reviewed) {
                    Ok(()) => {
                        keep = false;
                        self.tell(fill("arch.merged_it", "“{name}” was merged", &[("name", &d.name)]));
                    }
                    Err(e) => g.problem = Some(e),
                }
            }
            keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
            if open > 0 {
                ui.label(RichText::new(fill("arch.still_open", "Still to decide: {n}", &[("n", &open.to_string())])).size(12.5));
            }
        });
        keep
    }

    /// Merges a proposal and saves the project. If that fails, all is as it was.
    pub fn merge_and_save(&mut self, id: &str, choices: &Choices, reviewed: (u64, u64)) -> Result<(), String> {
        let there = self.session().and_then(|s| s.path.as_ref()).is_some_and(|p| p.is_file());
        if there && !self.file_is_as_known() {
            let text = t("arch.merge_changed_elsewhere", "Something else changed the file since, so nothing was merged. Look at it first, or save this project if yours is the right one.");
            return Err(text.into());
        }
        let Some(s) = self.session_mut() else { return Err(String::new()) };
        let (kept, path) = (s.kept(), s.path.clone());
        s.merge_draft(id, choices, reviewed).map_err(|e| e.message)?;
        if let Some(p) = path
            && let Err(e) = self.write_project(&p)
        {
            if let Some(s) = self.session_mut() {
                s.bring_back(kept);
            }
            self.after_showing(None);
            return Err(fill("arch.merge_not_saved", "It couldn't be saved, so nothing was merged: {why}", &[("why", &e.to_string())]));
        }
        self.after_showing(None);
        Ok(())
    }

    /// Something to decide, with both sides. Gives what was chosen.
    fn conflict_row(&self, ui: &mut Ui, c: &Conflict) -> Option<Side> {
        let mut now = c.choice;
        ui.add_space(3.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new(visual(&c.name)).size(13.5));
            let field = conflict_field(self, &c.at);
            if !field.is_empty() {
                ui.label(RichText::new(visual(&field)).size(12.0).weak());
            }
        });
        let mut side = |ui: &mut Ui, s: Side, word: &str, what: &str| {
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                let label = format!("{word}: {}", visual(what));
                let r = ui.add(egui::RadioButton::new(now == Some(s), RichText::new(&label).size(13.0)));
                r.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, now == Some(s), format!("{}: {label}", c.name)));
                if r.clicked() {
                    now = Some(s);
                }
            });
        };
        let (proposed, latest) = (t("arch.proposed", "Proposed"), t("arch.now", "Now"));
        match &c.clash {
            Clash::Both { .. } if matches!(c.at.field.split('.').next(), Some("drawing")) => {
                side(ui, Side::Draft, proposed, t("arch.as_drawn_there", "as it's drawn in the proposal"));
                side(ui, Side::Latest, latest, t("arch.as_drawn_now", "as it's drawn now"));
            }
            Clash::Accepts => {
                side(ui, Side::Draft, proposed, t("arch.accept_as_proposed", "accept it, as it's written in the proposal"));
                side(ui, Side::Latest, latest, t("arch.text_changed_since", "keep the text that was changed since, and don't accept it yet"));
            }
            Clash::Both { base, draft, latest: l } => {
                side(ui, Side::Draft, proposed, &value_text(draft));
                side(ui, Side::Latest, latest, &value_text(l));
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    ui.label(RichText::new(visual(&fill("arch.it_was", "It was: {value}", &[("value", &value_text(base))]))).size(11.5).weak());
                });
            }
            Clash::Gone => {
                side(ui, Side::Draft, proposed, t("arch.bring_it_back", "bring it back, with the changes"));
                side(ui, Side::Latest, latest, t("arch.it_was_deleted", "it was deleted, and stays so"));
            }
            Clash::Deletes => {
                side(ui, Side::Draft, proposed, t("arch.delete_it_anyway", "delete it, although it was changed or used since"));
                side(ui, Side::Latest, latest, t("arch.keep_it_there", "keep it"));
            }
            Clash::Invalid(e) => {
                if !e.message.is_empty() {
                    ui.horizontal(|ui| {
                        ui.add_space(10.0);
                        ui.label(RichText::new(visual(&e.message)).size(12.0).color(bad(ui)));
                    });
                }
                side(ui, Side::Latest, t("arch.solution", "Solution"), t("arch.leave_it_out", "leave this change out"));
            }
        }
        (now != c.choice).then_some(now).flatten()
    }
}

/// The field that two sides changed, with the name of what's on a diagram.
fn conflict_field(a: &App, at: &Spot) -> String {
    let word = field_word(&at.field);
    let mut parts = at.field.split('.');
    let part = parts.next().zip(parts.next()).filter(|p| matches!(p.0, "placements" | "edges")).map(|p| p.1.to_string());
    let Some((part, s)) = part.zip(a.session()) else { return word };
    let d = s.current().diagrams.get(&at.id).or_else(|| s.project().drafts.iter().find_map(|d| d.model.diagrams.get(&at.id)));
    let of = d.and_then(|d| d.placements.get(&part).map(|p| p.object.clone()).or_else(|| d.edges.get(&part).map(|e| e.connection.clone())));
    let name = of.and_then(|o| history::name_in(s.current(), &o)).unwrap_or_default();
    let last = at.field.rsplit('.').next().unwrap_or_default();
    format!("{name}, {last}")
}
