//! Reviews of proposals on a shared landscape: how it stands with one, who's asked, what was said, and what the landscape asks for before it's changed.
//! In a file of one's own there's none of it.

use super::beside::{Then, What};
use super::dialogs::field;
use super::history::when;
use super::inspector::{Picked, head, pick, search_pick};
use super::knowledge::shade;
use super::{App, ArchitectureDialog};
use crate::app::Dialog;
use crate::architecture::review::{MOST_APPROVALS, ProposalState, Rules, Standing, Verdict};
use crate::architecture::talk::with_names;
use crate::architecture::{Draft, DraftStatus, Id, Showing};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::new_id;
use crate::ui::{bad, first_button, icon_button, wrapped};
use egui::{Color32, FontId, RichText, Sense, Ui, vec2};
use serde_json::{Value, json};
use std::collections::HashMap;

/// An eye.
const EYE: &str = "M2 10 C5 4.5 15 4.5 18 10 C15 15.5 5 15.5 2 10 Z O10 10 2.6 2.6";
const TICK: &str = "M3 10.5 L8 15.5 L17 5";
const ASKS: &str = "M10 3 L10 12 M10 15.5 L10 16";

/// What's written about a proposal and isn't sent yet.
#[derive(Default)]
pub struct Reviewing {
    /// The proposal that the text is about. What's written about one is kept while another is looked at.
    texts: HashMap<Id, (Verdict, String)>,
    /// What's on its way, by the proposal that it's about.
    sending: HashMap<Id, String>,
    problem: Option<(Id, String)>,
}

impl Reviewing {
    /// What's written about a proposal and isn't sent yet.
    pub fn text(&self, draft: &str) -> Option<&str> {
        self.texts.get(draft).map(|t| &*t.1)
    }
}

/// What an admin decides about how a landscape is changed.
#[derive(Clone, Debug)]
pub struct RulesDialog {
    pub rules: Rules,
    sent: bool,
    problem: Option<String>,
}

pub(super) fn state_word(s: ProposalState) -> &'static str {
    match s {
        ProposalState::Working => t("arch.state_working", "Being worked on"),
        ProposalState::Ready => t("arch.state_ready", "Ready for review"),
        ProposalState::Approved => t("arch.state_approved", "Approved"),
        ProposalState::ChangesAsked => t("arch.state_changes", "Changes asked for"),
        ProposalState::Merged => t("arch.merged", "Merged"),
        ProposalState::Closed => t("arch.state_closed", "Closed"),
    }
}

pub(super) fn state_color(s: ProposalState) -> &'static str {
    match s {
        ProposalState::Working | ProposalState::Closed => "#868e96",
        ProposalState::Ready => "#1971c2",
        ProposalState::Approved => "#2f9e44",
        ProposalState::ChangesAsked => "#e8590c",
        ProposalState::Merged => "#7048e8",
    }
}

fn verdict_word(v: Verdict) -> &'static str {
    match v {
        Verdict::Approve => t("arch.approved_it", "approved it"),
        Verdict::AskForChanges => t("arch.asked_for_changes", "asked for changes"),
        Verdict::Comment => t("arch.said_something", "said"),
    }
}

/// A word on a ground of its colour.
pub(super) fn state_pill(ui: &mut Ui, s: ProposalState) {
    let c = shade(state_color(s), ui.visuals().dark_mode);
    let g = ui.painter().layout_no_wrap(state_word(s).into(), FontId::proportional(12.0), c);
    let (r, resp) = ui.allocate_exact_size(vec2(g.size().x + 16.0, 21.0), Sense::hover());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, state_word(s)));
    ui.painter().rect_filled(r, 10.0, c.gamma_multiply(0.14));
    ui.painter().galley(r.min + vec2(8.0, (r.height() - g.size().y) / 2.0), g, c);
}

impl App {
    pub(super) fn standing(&self, draft: &str) -> Option<&Standing> {
        self.there()?.standings.get(draft)
    }

    /// How many open comments there are on each object of a proposal, and on each diagram by itself.
    pub(super) fn comments_at(&self, draft: &str) -> HashMap<Id, Vec<Id>> {
        let mut out: HashMap<Id, Vec<Id>> = HashMap::new();
        for th in self.talk().into_iter().flat_map(|x| x.threads.values()).filter(|x| x.resolved.is_none() && x.anchor.draft.as_deref() == Some(draft)) {
            out.entry(th.anchor.object.clone().unwrap_or_else(|| th.anchor.diagram.clone())).or_default().push(th.id.clone());
        }
        out
    }

    /// All there is to a review, below what a proposal is about.
    pub(super) fn review_part(&mut self, ui: &mut Ui, d: &Draft) {
        let ctx = ui.ctx().clone();
        self.look_after_review(d);
        let Some(s) = self.standing(&d.id).cloned() else { return };
        let me = self.shared().map(|x| x.account.user.clone()).unwrap_or_default();
        let may = self.may("change");
        let open = d.status == DraftStatus::InProgress;
        let busy = self.is_doing_beside();
        if s.private {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(18.0, 22.0), Sense::hover());
                icons::paint(ui.painter(), egui::Rect::from_center_size(r.center(), vec2(15.0, 15.0)), EYE, ui.visuals().text_color(), 1.3);
                ui.label(t("arch.only_you_see_it", "Only you see it"));
                if ui.button(t("arch.show_to_others", "Show it to others")).clicked() {
                    let done = self.session_mut().map(|x| x.show_draft(&d.id, crate::model::now_ms()));
                    if let Some(Err(e)) = done {
                        self.tell(visual(&e.message));
                    }
                }
            });
        }
        if open && may {
            ui.horizontal_wrapped(|ui| {
                let (label, on) = if s.ready.is_none() { (t("arch.set_ready", "Ready for review"), true) } else { (t("arch.set_working", "Work on it again"), false) };
                if ui.add_enabled(!busy, egui::Button::new(label).min_size(vec2(0.0, 26.0))).clicked() {
                    self.settle();
                    self.do_beside(&ctx, "PATCH", &format!("/proposals/{}", d.id), json!({ "ready": on }), Then::Again(What::Proposals));
                }
                if s.private && s.ready.is_none() {
                    ui.label(RichText::new(t("arch.ready_shows", "Others see it from then on")).size(12.0).weak());
                }
            });
        }
        if let Some(h) = s.held.as_ref().filter(|_| open) {
            let ink = shade("#e8590c", ui.visuals().dark_mode);
            wrapped(ui, &fill("arch.held", "It can't be merged yet: {why}", &[("why", h)]), |t| t.size(12.5).color(ink));
        }
        if s.needed > 0 && open {
            ui.label(RichText::new(fill("arch.approvals_of", "Approvals: {n} of {of}", &[("n", &s.approvals.to_string()), ("of", &s.needed.to_string())])).size(12.5));
        }
        for o in s.owners.iter().filter(|_| open) {
            line(ui, o.fine, &visual(&fill(if o.fine { "arch.owners_agree" } else { "arch.owners_missing" }, if o.fine { "{team} agrees" } else { "Somebody of {team} has to agree" }, &[("team", &o.name)])));
        }
        if !s.private && (open && may || !s.asked.is_empty()) {
            head(ui, t("arch.asked_people", "Asked to look at it"));
            for a in &s.asked {
                ui.horizontal(|ui| {
                    super::sharing::avatar(ui, &a.user, &a.name, 20.0);
                    ui.label(RichText::new(visual(&a.name)).size(13.0));
                    let done = if a.answered { t("arch.has_looked", "has looked") } else { t("arch.not_yet", "not yet") };
                    ui.label(RichText::new(done).size(12.0).weak());
                    if open && may {
                        let label = fill("arch.dont_ask", "Don't ask {name} any more", &[("name", &a.name)]);
                        if icon_button(ui, icons::CLOSE, &label, false, !busy, 20.0, "").clicked() {
                            self.do_beside(&ctx, "DELETE", &format!("/proposals/{}/reviewers/{}", d.id, a.user), Value::Null, Then::Again(What::Proposals));
                        }
                    }
                });
            }
            if open && may {
                let all: Vec<(Id, String)> = self.talk().map(|x| x.people.iter().filter(|p| !s.makers.contains(&p.user) && !s.asked.iter().any(|a| a.user == p.user)).map(|p| (p.user.clone(), p.name.clone())).collect()).unwrap_or_default();
                let label = t("arch.ask_somebody", "Ask somebody");
                if let Some(Picked::One(u)) = search_pick(ui, "ask reviewer", label, None, label, all, false) {
                    self.do_beside(&ctx, "PUT", &format!("/proposals/{}/reviewers/{u}", d.id), json!({}), Then::Again(What::Proposals));
                }
            }
        }
        if !s.reviews.is_empty() {
            head(ui, &fill("arch.reviews_n", "What was said ({n})", &[("n", &s.reviews.len().to_string())]));
        }
        for r in &s.reviews {
            ui.push_id(&r.id, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    super::sharing::avatar(ui, &r.user, &r.name, 20.0);
                    ui.label(RichText::new(visual(&r.name)).size(12.5).strong());
                    let ink = match r.verdict {
                        Verdict::Approve => shade("#2f9e44", ui.visuals().dark_mode),
                        Verdict::AskForChanges => shade("#e8590c", ui.visuals().dark_mode),
                        Verdict::Comment => ui.visuals().text_color(),
                    };
                    let ink = if r.counts || r.verdict == Verdict::Comment { ink } else { ui.visuals().weak_text_color() };
                    ui.label(RichText::new(verdict_word(r.verdict)).size(12.5).color(ink));
                    ui.label(RichText::new(when(r.time)).size(11.5).weak());
                });
                if !r.counts && r.verdict != Verdict::Comment {
                    let why = if r.gone { t("arch.left_since", "They aren't here any more, so it doesn't count") } else if r.revision != d.revision { t("arch.before_last_change", "Before the last change, so it doesn't count any more") } else { t("arch.program_said_it", "A program said it, so it doesn't count") };
                    ui.label(RichText::new(why).size(11.5).weak());
                }
                if !r.text.is_empty() {
                    let people = self.talk().map(|x| x.people.clone()).unwrap_or_default();
                    wrapped(ui, &visual(&with_names(&r.text, |u| people.iter().find(|p| p.user == u).map(|p| p.name.clone()))), |t| t.size(13.0));
                }
                ui.add_space(3.0);
            });
        }
        if open && may && !s.private {
            self.say_part(ui, d, &s, &me);
        }
    }

    /// Takes what came of what was sent. What's written stays until it's there.
    fn look_after_review(&mut self, d: &Draft) {
        if self.architecture.reviewing.sending.is_empty() {
            return;
        }
        let Some(b) = self.beside_mut() else { return };
        let (all, going) = (std::mem::take(&mut b.said), b.is_doing());
        let r = &mut self.architecture.reviewing;
        for (of, a) in all {
            let text = r.sending.remove(&of);
            match a {
                Ok(()) => {
                    // what was written since is something else to say
                    if r.texts.get(&of).map(|t| &t.1) == text.as_ref() {
                        r.texts.remove(&of);
                    }
                    r.problem = None;
                }
                Err(e) => r.problem = Some((of, e)),
            }
        }
        // nobody hears what came of it if the landscape was closed meanwhile
        if !going {
            r.sending.remove(&d.id);
        }
    }

    fn say_part(&mut self, ui: &mut Ui, d: &Draft, s: &Standing, me: &str) {
        head(ui, t("arch.your_review", "Your review"));
        let own = s.makers.iter().any(|m| m == me);
        let (mut verdict, mut text) = self.architecture.reviewing.texts.get(&d.id).cloned().unwrap_or_default();
        let (was, said) = (verdict, text.clone());
        let all = [
            (Verdict::Approve, t("arch.approve", "Approve"), !own && s.ready.is_some()), (Verdict::AskForChanges, t("arch.ask_for_changes", "Ask for changes"), true), (Verdict::Comment, t("arch.only_say", "Only say something"), true),
        ];
        ui.horizontal_wrapped(|ui| {
            for (v, label, fits) in all {
                let r = ui.add_enabled(fits, egui::RadioButton::new(verdict == v, RichText::new(label).size(13.0)));
                let why = if own { t("arch.not_your_own", "Nobody approves what they worked on themselves") } else { t("arch.not_ready_yet", "It isn't ready for review yet") };
                if r.on_disabled_hover_text(why).clicked() {
                    verdict = v;
                }
            }
        });
        let hint = if verdict == Verdict::Approve { t("arch.review_maybe", "Something to add, if you like") } else { t("arch.review_what", "What it's about") };
        let edit = ui.add(egui::TextEdit::multiline(&mut text).id(egui::Id::unique(("review", &d.id))).desired_rows(2).desired_width(f32::INFINITY).hint_text(hint).char_limit(10_000).margin(egui::Margin::symmetric(8, 5)));
        edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, t("arch.your_review", "Your review")));
        let ready = (verdict == Verdict::Approve || !text.trim().is_empty()) && !self.architecture.reviewing.sending.contains_key(&d.id);
        if (verdict, &text) != (was, &said) {
            self.architecture.reviewing.texts.insert(d.id.clone(), (verdict, text.clone()));
        }
        if let Some((_, p)) = self.architecture.reviewing.problem.as_ref().filter(|p| p.0 == d.id) {
            let red = bad(ui);
            wrapped(ui, &visual(p), |t| t.size(12.5).color(red));
        }
        if ui.add_enabled_ui(ready, |ui| first_button(ui, t("arch.send_review", "Send"), vec2(76.0, 26.0)).clicked()).inner {
            self.settle();
            self.architecture.reviewing.sending.insert(d.id.clone(), text.clone());
            let v = json!({ "id": new_id(), "verdict": verdict, "text": text.trim(), "revision": d.revision });
            self.do_beside(&ui.ctx().clone(), "POST", &format!("/proposals/{}/reviews", d.id), v, Then::Said(d.id.clone()));
        }
    }

    // ------------------------------------------------------------------------- the rules

    /// What this landscape asks for, above the list of its proposals.
    pub(super) fn rules_line(&mut self, ui: &mut Ui) {
        let Some(r) = self.there().map(|b| b.rules) else { return };
        let admin = self.may("manage");
        if !r.only_proposals && !admin {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            let mut text = if r.only_proposals { t("arch.rule_only", "This landscape is only changed by proposals.").to_string() } else { t("arch.rule_none", "Everybody who may change this landscape can do so directly.").into() };
            if r.approvals > 0 {
                text += " ";
                text += &if r.approvals == 1 { t("arch.rule_one", "Somebody else has to approve them.").into() } else { fill("arch.rule_n", "{n} others have to approve them.", &[("n", &r.approvals.to_string())]) };
            }
            if r.owners {
                text += " ";
                text += t("arch.rule_owners", "Teams that own what's changed have to agree.");
            }
            ui.label(RichText::new(text).size(12.5).weak());
            if admin && ui.small_button(t("arch.change_rules", "Change…")).clicked() {
                self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Rules(RulesDialog { rules: r, sent: false, problem: None })));
            }
        });
    }

    /// Returns whether it stays open.
    pub(super) fn rules_dialog(&mut self, ui: &mut Ui, d: &mut RulesDialog) -> bool {
        ui.set_width(430.0);
        ui.heading(t("arch.rules_title", "How this landscape is changed"));
        if d.sent && let Some(a) = self.came_back() {
            d.sent = false;
            match a {
                Ok(_) => {
                    if let Some(b) = self.beside_mut() {
                        b.want_again(What::Proposals);
                    }
                    return false;
                }
                Err(e) => d.problem = Some(e),
            }
        }
        ui.checkbox(&mut d.rules.only_proposals, t("arch.rules_only", "Only by proposals"));
        wrapped(ui, t("arch.rules_only_about", "Nobody changes it directly any more: not in the app or the browser, and no program or assistant either. An admin still can, and has to say why. That's written into the log."), |t| t.size(12.0).weak());
        ui.add_space(4.0);
        ui.add_enabled_ui(d.rules.only_proposals, |ui| {
            head(ui, t("arch.rules_approvals", "How many others have to approve one"));
            let all: Vec<(u8, String)> = (0..=MOST_APPROVALS).map(|n| (n, if n == 0 { t("arch.rules_nobody", "Nobody").into() } else { n.to_string() })).collect();
            ui.scope(|ui| {
                ui.set_max_width(160.0);
                if let Some(n) = pick(ui, "approvals", t("arch.rules_approvals", "How many others have to approve one"), &d.rules.approvals, &all) {
                    d.rules.approvals = n;
                }
            });
            ui.add_space(3.0);
            ui.checkbox(&mut d.rules.owners, t("arch.rules_owners", "Also somebody of each team that owns what's changed"));
            wrapped(ui, t("arch.rules_owners_about", "If one of them made the proposal, that's enough. A team with nobody in it is left out."), |t| t.size(12.0).weak());
        });
        if let Some(p) = &d.problem {
            ui.colored_label(bad(ui), visual(p));
        }
        ui.add_space(8.0);
        let mut keep = true;
        ui.horizontal(|ui| {
            if ui.add_enabled_ui(!d.sent, |ui| first_button(ui, t("buttons.save", "Save"), vec2(90.0, 28.0)).clicked()).inner {
                (d.sent, d.problem) = (true, None);
                self.do_beside(&ui.ctx().clone(), "PUT", "/rules", json!(d.rules.tidy()), Then::Dialog);
            }
            keep = !ui.button(t("buttons.cancel", "Cancel")).clicked();
        });
        keep
    }

    /// Says that how it is now isn't changed directly, with what one can do instead.
    pub(super) fn closed_strip(&mut self, ui: &mut Ui) {
        let around = self.around().map(String::from);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 3.0);
            let (r, _) = ui.allocate_exact_size(vec2(18.0, 26.0), Sense::hover());
            icons::paint(ui.painter(), egui::Rect::from_center_size(r.center(), vec2(16.0, 16.0)), super::history::PROPOSAL, crate::ui::accent(ui.visuals().dark_mode), 1.4);
            if let Some(why) = around {
                let ink = shade("#e8590c", ui.visuals().dark_mode);
                ui.label(RichText::new(visual(&fill("arch.around_now", "You change it without a proposal: {why}", &[("why", &why)]))).size(13.0).color(ink));
                if ui.button(t("arch.around_end", "That's all")).clicked() {
                    self.settle();
                    // what waits still needs the reason
                    if self.session().and_then(|s| s.mirror()).is_some_and(|m| m.waiting() > 0) {
                        self.tell(t("arch.sending", "Sending…"));
                    } else {
                        self.get_around(None);
                    }
                }
                return;
            }
            ui.label(RichText::new(t("arch.closed_now", "Only changed by proposals")).size(13.0));
            if self.may("change") && ui.button(t("arch.new_proposal", "New proposal…")).clicked() {
                self.ask_new_draft();
            }
            if self.may("manage") && ui.button(t("arch.change_anyway", "Change it anyway…")).clicked() {
                self.ask_around(None);
            }
        });
    }

    /// Asks an admin why they do it anyway: change how it is now, or merge a proposal.
    pub(super) fn ask_around(&mut self, merge: Option<Id>) {
        self.settle();
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Around { reason: String::new(), merge, fresh: true }));
    }

    /// Returns whether it stays open.
    pub(super) fn around_dialog(&mut self, ui: &mut Ui, reason: &mut String, merge: &Option<Id>, fresh: &mut bool) -> bool {
        ui.set_width(420.0);
        ui.heading(if merge.is_some() { t("arch.merge_anyway", "Merge it anyway?") } else { t("arch.change_anyway_title", "Change it without a proposal?") });
        wrapped(ui, t("arch.around_about", "As an admin you can. Why you did is in the log of the organization, along with what you change."), |t| t);
        let e = field(ui, t("arch.around_why", "Why it has to be"), reason, Some(fresh));
        let said = reason.trim().to_string();
        let enter = e.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.add_space(6.0);
        let mut keep = true;
        ui.horizontal(|ui| {
            if ui.add_enabled_ui(!said.is_empty(), |ui| first_button(ui, t("arch.go_on", "Go on"), vec2(90.0, 28.0)).clicked()).inner || enter && !said.is_empty() {
                keep = false;
                self.get_around(Some(said.clone()));
                if let Some(d) = merge {
                    self.ask_merge(d);
                }
            }
            keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
        });
        keep
    }

    pub(super) fn get_around(&mut self, reason: Option<String>) {
        let closed = reason.is_none() && self.there().is_some_and(|b| b.rules.only_proposals);
        if let Some(b) = self.beside_mut() {
            b.around = reason.clone();
        }
        if let Some(l) = self.shared().and_then(|x| x.line()) {
            l.around(reason);
        }
        if let Some(m) = self.session_mut().and_then(|s| s.mirror_mut()) {
            m.closed = closed;
        }
        self.look_after_showing();
    }

    /// Whether a proposal can be merged by whoever looks at it, and if not, why.
    pub(super) fn merge_held(&self, draft: &str) -> Option<String> {
        self.standing(draft).and_then(|s| s.held.clone()).filter(|_| self.around().is_none())
    }

    fn around(&self) -> Option<&str> {
        self.there()?.around.as_deref()
    }

    /// Whether there's nothing that somebody could do but look, so that they still need what they find their way with.
    pub(crate) fn only_looks(&self) -> bool {
        !self.may("change") || self.only_proposals() && self.session().is_some_and(|s| *s.showing() == Showing::Current)
    }

    /// Whether what's shown has something said above it.
    pub(crate) fn has_strip(&self) -> bool {
        let now = self.arch.is_none() || self.session().is_none_or(|s| *s.showing() == Showing::Current);
        !now || self.only_proposals() || self.around().is_some()
    }

    /// What waits for whoever is signed in, on the overview.
    pub(super) fn waiting_line(&mut self, ui: &mut Ui) {
        let (reviews, tasks) = (self.waits_for_me(), self.my_tasks());
        if reviews + tasks == 0 {
            return;
        }
        ui.horizontal(|ui| {
            if reviews > 0 {
                let text = if reviews == 1 { t("arch.waits_one", "A proposal waits for your review").to_string() } else { fill("arch.waits_n", "{n} proposals wait for your review", &[("n", &reviews.to_string())]) };
                if ui.add(egui::Button::new(text).min_size(vec2(0.0, 26.0))).clicked() {
                    self.turn_to(super::Page::Drafts);
                }
            }
            if tasks > 0 {
                let text = if tasks == 1 { t("arch.tasks_one", "You have a task").to_string() } else { fill("arch.tasks_many", "You have {n} tasks", &[("n", &tasks.to_string())]) };
                if ui.add(egui::Button::new(text).min_size(vec2(0.0, 26.0))).clicked() {
                    self.turn_to(super::Page::Comments);
                    self.architecture.comments.tab = super::comments::Tab::Tasks;
                    self.architecture.tasks = Default::default();
                }
            }
        });
    }

    /// The proposals that wait for whoever is signed in.
    fn waits_for_me(&self) -> usize {
        let Some(me) = self.shared().map(|x| x.account.user.clone()) else { return 0 };
        self.there().map_or(0, |b| b.standings.values().filter(|s| s.state == ProposalState::Ready && s.asked.iter().any(|a| a.user == me && !a.answered)).count())
    }
}

fn line(ui: &mut Ui, fine: bool, text: &str) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(18.0, 20.0), Sense::hover());
        let ink: Color32 = shade(if fine { "#2f9e44" } else { "#e8590c" }, ui.visuals().dark_mode);
        icons::paint(ui.painter(), egui::Rect::from_center_size(r.center(), vec2(13.0, 13.0)), if fine { TICK } else { ASKS }, ink, 1.6);
        ui.label(RichText::new(text).size(12.5));
    });
}

