//! Following things on a shared landscape: the button for it, and how what comes of it is told in the list "For you".

use super::beside::{Then, What};
use super::comments::Notice;
use super::history::field_word;
use super::sharing::Link;
use super::{App, ArchitectureDialog, Page};
use crate::app::Dialog;
use crate::architecture::ownership::owners;
use crate::architecture::{Id, Kind};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::ui::{icon_button, wrapped};
use egui::{Context, RichText, Ui};
use serde_json::json;

/// A bell.
pub(super) const BELL: &str = "M4 14.5 C6 12.5 5 6 10 6 C15 6 14 12.5 16 14.5 Z M10 6 L10 3.5 M8.3 16.5 C8.6 18 11.4 18 11.7 16.5";

/// One in the words of the app. With `within` it says where, for when that isn't said otherwise.
pub(super) fn told_line(n: &Notice, within: bool) -> String {
    let who = if n.by.is_empty() { t("arch.somebody", "Somebody") } else { &*n.by };
    let v = [("who", who), ("what", &*n.about)];
    let text = match n.kind.as_str() {
        "review-asked" => fill("arch.t_asked", "{who} asks you to look at the proposal “{what}”", &v),
        "review-approved" => fill("arch.t_approved", "{who} approved the proposal “{what}”", &v),
        "review-changes" => fill("arch.t_changes", "{who} asked for changes to the proposal “{what}”", &v),
        "review-comment" => fill("arch.t_comment", "{who} said something about the proposal “{what}”", &v),
        "proposal-ready" => fill("arch.t_ready", "The proposal “{what}” is ready for review", &v),
        "proposal-merged" => fill("arch.t_merged", "{who} merged the proposal “{what}”", &v),
        "proposal-closed" => fill("arch.t_closed", "{who} closed the proposal “{what}”", &v),
        "task-given" => fill("arch.t_given", "{who} gave you a task about {what}", &v),
        "task-due" => fill("arch.t_due", "A task about {what} is due", &v),
        "task-done" => fill("arch.t_done", "{who} did a task about {what}", &v),
        "item-added" => fill("arch.t_added", "{who} added {what}", &v),
        "item-removed" => fill("arch.t_removed", "{who} removed {what}", &v),
        _ => fill("arch.t_changed", "{who} changed {what}", &v),
    };
    if within && n.what != "landscape" { fill("arch.t_within", "{text}, in {within}", &[("text", &text), ("within", &n.within)]) } else { text }
}

/// What of it was changed.
pub(super) fn fields_line(n: &Notice) -> String {
    let mut out: Vec<String> = n.text.split(',').filter(|f| !f.is_empty()).map(|f| match f {
        "placements" => t("arch.f_on_it", "what's on it").into(),
        "edges" => t("arch.f_lines_on_it", "which connections are on it").into(),
        "connections" => t("arch.connections", "Connections").to_lowercase(),
        "flows" => t("arch.flows", "Flows").to_lowercase(),
        f => field_word(f),
    }).collect();
    if n.times > 1 {
        out.push(fill("arch.n_edits", "{n} edits", &[("n", &n.times.to_string())]));
    }
    out.join(", ")
}

pub(super) fn icon_of(what: &str) -> Option<&'static str> {
    Some(match what {
        "proposal" => super::history::PROPOSAL,
        "task" => super::tasks::TASK,
        "diagram" => icons::DIAGRAM,
        "decision" => super::decisions::DECISION,
        "object" => Page::Objects.icon(),
        "landscape" => super::history::CLOCK,
        _ => return None,
    })
}

impl App {
    /// A button to follow something, with why it's followed already if somebody's team owns it.
    pub(super) fn follow_part(&mut self, ui: &mut Ui, what: &str, item: &str) {
        self.follow_as(ui, what, item, None, false);
    }

    /// The same for an object, small, in the line that says what it is.
    pub(super) fn follow_icon(&mut self, ui: &mut Ui, object: &str) {
        self.follow_as(ui, "object", object, Some(object), true);
    }

    fn follow_as(&mut self, ui: &mut Ui, what: &str, item: &str, of: Option<&str>, small: bool) {
        if self.there().is_none() {
            return;
        }
        let chosen = self.followed(what, item);
        let all = self.followed("landscape", "") == Some(true);
        let theirs = of.is_some_and(|o| self.is_my_teams(o));
        let on = chosen.unwrap_or(theirs);
        let (label, about) = match (on, theirs, chosen) {
            (true, true, None) => (t("arch.following", "Following"), t("arch.follows_as_owner", "You follow it as it's your team's. Click to stop that")),
            (true, ..) => (t("arch.following", "Following"), t("arch.follows_chosen", "You're told when somebody changes it. Click to stop that")),
            (false, _, Some(false)) => (t("arch.follow_this", "Follow"), t("arch.follows_stopped", "You don't hear of it. Click to follow it")),
            _ if all => (t("arch.follow_this", "Follow"), t("arch.follows_all", "You follow all of this landscape. Click to be told of this by itself")),
            _ => (t("arch.follow_this", "Follow"), t("arch.follows_not", "Be told when somebody changes it")),
        };
        let b = if small { icon_button(ui, BELL, label, on, true, 26.0, "") } else { super::canvas::word_button_on(ui, BELL, label, on) };
        if b.on_hover_text(about).clicked() {
            let to = match (on, theirs) {
                (true, true) => Some(false),
                (true, false) => None,
                (false, true) => None,
                (false, false) => Some(true),
            };
            self.follow(&ui.ctx().clone(), what, item, to);
        }
    }

    /// Whether one of the teams of whoever is signed in owns something, by itself or by what it's in.
    fn is_my_teams(&self, object: &str) -> bool {
        let (Some(x), Some(m)) = (self.shared(), self.session().map(|s| s.model())) else { return false };
        m.objects.get(object).is_some_and(|o| owners(m, m.meant(o)).0.iter().any(|t| x.info.teams.contains(*t)))
    }

    /// Whether all of the landscape is followed, in a menu.
    pub(super) fn follow_entry(&mut self, ui: &mut Ui) {
        if self.there().is_none() {
            return;
        }
        let mut on = self.followed("landscape", "") == Some(true);
        if ui.checkbox(&mut on, t("arch.follow_all", "Follow this landscape")).on_hover_text(t("arch.follow_all_about", "You're told once an hour at most who changed something in it")).changed() {
            self.follow(&ui.ctx().clone(), "landscape", "", on.then_some(true));
        }
    }

    /// Which mails come, above the list of what's new.
    pub(super) fn mails_line(&mut self, ui: &mut Ui) {
        let Some(b) = self.beside_mut() else { return };
        if b.preferences.is_none() {
            b.want(What::Mails);
        }
        let kinds = [("following", t("arch.mail_following", "What I follow")), ("reviews", t("arch.mail_reviews", "Proposals and reviews")), ("tasks", t("arch.mail_tasks", "Tasks"))];
        let preferences = b.preferences.clone();
        let mut wanted = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            ui.label(RichText::new(t("arch.also_by_mail", "Also by mail, if you didn't see it here:")).size(12.5).weak());
            for (k, label) in kinds {
                let mut on = preferences.as_ref().is_some_and(|p| p["mails"][k] == true);
                if ui.add_enabled(preferences.is_some(), egui::Checkbox::new(&mut on, RichText::new(label).size(12.5))).changed() {
                    wanted = Some((k, on));
                }
            }
            if ui.button(t("arch.digest_more", "Digest by mail…")).clicked() {
                self.ask_digest(None);
            }
        });
        if let (Some((k, on)), Some(mut p)) = (wanted, preferences) {
            if !p["mails"].is_object() {
                p["mails"] = json!({});
            }
            p["mails"][k] = json!(on);
            let v = json!({ "preferences": p });
            if let Some(b) = self.beside_mut() {
                b.preferences = Some(p);
            }
            self.do_there(&ui.ctx().clone(), "PATCH", "/me".into(), v, Then::Again(What::Mails));
        }
        ui.add_space(4.0);
    }

    /// Goes to what something is about that somebody was told of.
    pub(super) fn open_told(&mut self, ctx: &Context, n: &Notice) {
        self.see_told(ctx, &n.id);
        let here = self.shared().map(|x| (x.account.server.clone(), x.landscape.clone())).unwrap_or_default();
        if n.landscape != here.1 {
            // what's there is found once it's open
            return self.open_shared(ctx, &here.0, &n.landscape);
        }
        let gone = |a: &mut App| a.tell(t("arch.told_gone", "What this was about isn't there any more"));
        let has = |a: &App, k: Kind, id: &str| a.session().is_some_and(|s| s.model().get(k, id).is_some());
        match n.what.as_str() {
            "proposal" if self.session().is_some_and(|s| s.draft(&n.item).is_some()) => self.show_draft_page(&n.item),
            "object" if has(self, Kind::Object, &n.item) => {
                if !self.show_where(Kind::Object, &n.item, None) {
                    self.show_row(Kind::Object, &n.item);
                }
            }
            "diagram" if has(self, Kind::Diagram, &n.item) => self.show_diagram(&n.item),
            "decision" if has(self, Kind::Decision, &n.item) => self.show_decision(&n.item),
            "landscape" => self.turn_to(Page::History),
            _ => gone(self),
        }
    }

    /// One was looked at.
    fn see_told(&mut self, ctx: &Context, id: &Id) {
        let Some(x) = self.shared_mut() else { return };
        let Some(n) = x.talk.inbox.iter_mut().find(|n| n.id == *id && !n.seen) else { return };
        n.seen = true;
        if x.link == Link::Online {
            self.do_there(ctx, "POST", "/inbox".into(), json!({ "tiding": id }), Then::Nothing);
        }
    }

    pub fn ask_digest(&mut self, team: Option<Id>) {
        self.settle();
        if let Some(b) = self.beside_mut() {
            b.digests = None;
            b.want_again(What::Digests);
        }
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Digest(Box::new(super::digests::DigestDialog::of(team)))));
    }
}

/// A line that says what something is about, for dialogs.
pub(super) fn about(ui: &mut Ui, s: &str) {
    wrapped(ui, &visual(s), |t| t.size(12.0).weak());
}
