//! What a server knows of everybody on a shared landscape: how much they opened and changed things, what's pinned for all of them, and who's
//! in the teams. Files of one's own have none of it.

use super::inspector::{Picked, head, pick, search_pick};
use super::worked::Often;
use super::{App, ArchitectureDialog};
use crate::app::Dialog;
use crate::architecture::{Id, Range};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::shared::{Trouble, asking};
use crate::ui::{bad, first_button, icon_button, wrapped};
use egui::{Context, RichText, Ui, vec2};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::Duration;
use web_time::Instant;

/// How long what was told counts as what's so.
const FRESH: Duration = Duration::from_secs(60);

/// What everybody did with a diagram or a flow in a time.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Use {
    pub often: Often,
    pub viewers: usize,
    pub changed_by: usize,
    /// When somebody last opened or changed it, in milliseconds. 0 if nobody did.
    pub last: i64,
}

pub(super) type Uses = Arc<HashMap<Id, Use>>;

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Member {
    pub user: Id,
    pub name: String,
    pub role: String,
    /// Only admins are told.
    #[serde(default)]
    pub email: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct TeamOfAll {
    pub id: Id,
    pub members: Vec<Member>,
}

pub(super) type Coming = Receiver<Result<Value, Trouble>>;

enum Doing {
    /// Who's in the teams, and who else there is.
    Teams,
    /// Something was done, after which these are asked for again.
    Change,
}

/// What came of asking, and what's asked for just now.
#[derive(Default)]
pub struct Everybody {
    uses: HashMap<&'static str, (Uses, Instant)>,
    wanted: Option<&'static str>,
    asked: Option<(&'static str, Coming)>,
    teams: Option<(Vec<TeamOfAll>, Vec<Member>, Instant)>,
    wants_teams: bool,
    about: Option<(Coming, Doing)>,
    /// When it's tried again after there was no answer.
    again: Option<Instant>,
}

/// Somebody who's to come to the organization of the landscape in front.
#[derive(Clone, Debug)]
pub struct Inviting {
    email: String,
    role: &'static str,
    edits: bool,
    fresh: bool,
    problem: Option<String>,
    /// What came of it, with an address to pass on if there's no mail.
    done: Option<(String, Option<String>)>,
}

fn word_of(r: Range) -> &'static str {
    match r {
        Range::Today => "today",
        Range::Yesterday => "yesterday",
        Range::Week => "week",
        Range::Month => "month",
        Range::All => "all",
    }
}

fn role_word(r: &str) -> &str {
    match r {
        "admin" => t("arch.role_admin", "Admin"),
        "editor" => t("arch.role_editor", "Editor"),
        "viewer" => t("arch.role_viewer", "Viewer"),
        r => r,
    }
}

/// Puts the two lists of an answer together, by what they're about.
fn uses_of(v: &Value) -> Uses {
    let mut out: HashMap<Id, Use> = HashMap::new();
    let n = |v: &Value| v.as_u64().unwrap_or(0);
    for u in ["viewed", "changed"].iter().flat_map(|k| v[*k].as_array().into_iter().flatten()) {
        let one = Use { often: Often { opened: n(&u["views"]) as u32, changed: n(&u["changes"]) as u32 }, viewers: n(&u["viewers"]) as usize, changed_by: u["changedBy"].as_array().map_or(0, Vec::len), last: u["lastViewed"].as_i64().max(u["lastChanged"].as_i64()).unwrap_or(0) };
        out.insert(u["id"].as_str().unwrap_or_default().into(), one);
    }
    Arc::new(out)
}

impl App {
    /// What everybody did in a time, if the landscape in front is shared and its server said so. It's asked for if not.
    pub(super) fn everybody_in(&mut self, range: Range) -> Option<Uses> {
        let x = self.shared_mut()?;
        let word = word_of(range);
        let e = &mut x.everybody;
        let kept = e.uses.get(word);
        if kept.is_none_or(|k| k.1.elapsed() > FRESH) {
            e.wanted = Some(word);
        }
        kept.map(|k| k.0.clone())
    }

    pub(super) fn look_after_everybody(&mut self, ctx: &Context) {
        let Some(x) = self.shared_mut() else { return };
        let (a, l, o) = (x.account.clone(), x.landscape.clone(), x.info.organization.clone());
        let online = x.link == super::sharing::Link::Online;
        let e = &mut x.everybody;
        let mut said = None;
        if let Some((word, r)) = e.asked.take() {
            match r.try_recv() {
                Ok(Ok(v)) => drop(e.uses.insert(word, (uses_of(&v), Instant::now()))),
                // it's only a number, so nobody is bothered with that
                Ok(Err(_)) => e.again = Some(Instant::now() + FRESH),
                Err(std::sync::mpsc::TryRecvError::Empty) => e.asked = Some((word, r)),
                Err(_) => {}
            }
        }
        if let Some((r, doing)) = e.about.take() {
            match (r.try_recv(), doing) {
                (Ok(Ok(v)), Doing::Teams) => {
                    let teams = serde_json::from_value(v["teams"].clone()).unwrap_or_default();
                    e.teams = Some((teams, serde_json::from_value(v["people"].clone()).unwrap_or_default(), Instant::now()));
                }
                (Ok(Ok(_)), Doing::Change) => (e.teams, e.wants_teams) = (None, true),
                (Ok(Err(why)), Doing::Change) => said = Some(why.to_string()),
                (Ok(Err(_)), _) => e.again = Some(Instant::now() + FRESH),
                (Err(std::sync::mpsc::TryRecvError::Empty), doing) => e.about = Some((r, doing)),
                _ => {}
            }
        }
        let may = online && e.again.is_none_or(|t| t < Instant::now());
        if may && e.asked.is_none() && let Some(word) = e.wanted.take() {
            let (a, path) = (a.clone(), format!("/organizations/{o}/activity?range={word}&landscape={l}&most=1000"));
            e.asked = Some((word, asking(ctx, move || async move { a.ask("GET", &path, None).await })));
        }
        if may && e.about.is_none() && std::mem::take(&mut e.wants_teams) && e.teams.as_ref().is_none_or(|t| t.2.elapsed() > FRESH) {
            e.about = Some((asking(ctx, move || async move {
                let teams = a.ask("GET", &format!("/organizations/{o}/teams"), None).await?;
                let people = a.ask("GET", &format!("/organizations/{o}/people"), None).await?;
                Ok(json!({ "teams": teams, "people": people }))
            }), Doing::Teams));
        }
        if let Some(s) = said {
            self.tell(visual(&s));
        }
    }

    fn change_team(&mut self, ctx: &Context, team: &str, user: &str, on: bool) {
        let Some(x) = self.shared_mut().filter(|x| x.everybody.about.is_none()) else { return };
        let (a, path) = (x.account.clone(), format!("/organizations/{}/teams/{team}/members/{user}", x.info.organization));
        let method = if on { "PUT" } else { "DELETE" };
        x.everybody.about = Some((asking(ctx, move || async move { a.ask(method, &path, on.then(|| json!({})).as_ref()).await }), Doing::Change));
    }

    /// Pins something for everybody, or takes it away. It's seen at once, and as the server has it once that answers.
    pub(super) fn pin_for_all(&mut self, id: &str, before: Option<&str>, off: bool) {
        if !self.may_pin() {
            return self.tell_no_right();
        }
        let Some(x) = self.shared_mut() else { return };
        if x.link != super::sharing::Link::Online {
            return self.tell(t("arch.pins_offline", "What's pinned is for everybody, so that needs a connection"));
        }
        let Some(pins) = &mut x.pins else { return };
        pins.retain(|p| p != id);
        if !off {
            let at = before.and_then(|b| pins.iter().position(|p| p == b)).unwrap_or(pins.len());
            pins.insert(at, id.into());
        }
        if let Some(l) = x.line() {
            l.pin(id, before, off);
        }
    }

    /// Who's in a team, below its name. In a file of one's own nobody is.
    pub(super) fn members_part(&mut self, ui: &mut Ui, team: &str, edit: bool) {
        let Some(x) = self.shared_mut() else { return };
        x.everybody.wants_teams = true;
        let is_admin = x.info.role == "admin";
        let known = x.teams.iter().any(|t| t.id == team);
        let found = x.everybody.teams.as_ref().map(|t| (t.0.iter().find(|x| x.id == team).cloned(), t.1.clone()));
        let busy = matches!(x.everybody.about, Some((_, Doing::Change)));
        let Some((of, people)) = found else {
            ui.label(RichText::new(t("arch.asking", "Asking the server…")).size(12.0).weak());
            return;
        };
        let Some(of) = of else {
            let about = if known { t("arch.asking", "Asking the server…") } else { t("arch.only_a_name", "This team is only a name in this landscape. Teams of the organization have people in them") };
            wrapped(ui, about, |t| t.size(12.0).weak());
            return;
        };
        if of.members.is_empty() {
            ui.label(RichText::new(t("arch.nobody_in_it", "Nobody is in it yet")).size(12.0).weak());
        }
        let mut change = None;
        for m in &of.members {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                super::sharing::avatar(ui, &m.user, &m.name, 20.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if edit && is_admin && !busy {
                        let label = fill("arch.out_of_team", "Take {name} out of the team", &[("name", &m.name)]);
                        if icon_button(ui, icons::CLOSE, &label, false, true, 20.0, "").clicked() {
                            change = Some((m.user.clone(), false));
                        }
                    }
                    if let Some(mail) = &m.email {
                        let label = fill("arch.copy_mail", "Copy the address of {name}: {mail}", &[("name", &m.name), ("mail", mail)]);
                        if icon_button(ui, icons::DUPLICATE, &label, false, true, 20.0, "").clicked() {
                            ui.ctx().copy_text(mail.clone());
                            self.tell(t("arch.copied", "Copied"));
                        }
                    }
                    ui.label(RichText::new(role_word(&m.role)).size(11.5).weak());
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add(egui::Label::new(RichText::new(visual(&m.name)).size(13.0)).truncate());
                    });
                });
            });
        }
        if edit && is_admin && !busy {
            let rest: Vec<(Id, String)> = people.iter().filter(|p| !of.members.iter().any(|m| m.user == p.user)).map(|p| (p.user.clone(), p.name.clone())).collect();
            let label = t("arch.add_to_team", "Add somebody to the team");
            if let Some(Picked::One(u)) = search_pick(ui, "to team", label, None, label, rest, false) {
                change = Some((u, true));
            }
        }
        if let Some((user, on)) = change {
            let ctx = ui.ctx().clone();
            self.change_team(&ctx, team, &user, on);
        }
    }

    // ------------------------------------------------------------------------------ inviting

    /// Whether somebody can be invited from here.
    pub(super) fn may_invite(&self) -> bool {
        self.shared().is_some_and(|x| x.info.role == "admin" || x.info.role == "editor" && x.info.settings["editorsInvite"] == true)
    }

    pub fn ask_invite(&mut self) {
        self.settle();
        if !self.may_invite() {
            return self.tell_no_right();
        }
        let d = Inviting { email: String::new(), role: "viewer", edits: false, fresh: true, problem: None, done: None };
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Invite(d)));
    }

    /// Returns whether it stays open.
    pub(super) fn invite_dialog(&mut self, ui: &mut Ui, d: &mut Inviting) -> bool {
        let Some(x) = self.shared() else { return false };
        let (name, landscape, organization, account) = (x.info.name.clone(), x.landscape.clone(), x.info.organization.clone(), x.account.clone());
        ui.set_width(400.0);
        ui.heading(visual(&fill("arch.invite_to", "Invite somebody to {name}", &[("name", &name)])));
        let sending = self.architecture.inviting.is_some();
        if let Some(r) = self.architecture.inviting.take() {
            match r.try_recv() {
                Ok(Ok(v)) => {
                    let one = &v[0];
                    match one["outcome"].as_str().unwrap_or_default() {
                        "invited" => d.done = Some((d.email.trim().into(), one["address"].as_str().map(String::from))),
                        "member" => d.problem = Some(t("arch.is_member", "They're in the organization already. What they may do is on the page of the server, under People").into()),
                        "too-many" => d.problem = Some(t("arch.invited_enough", "They were invited often enough today").into()),
                        _ => d.problem = Some(t("arch.no_mail_address", "That isn't a mail address").into()),
                    }
                }
                Ok(Err(e)) => d.problem = Some(e.to_string()),
                Err(std::sync::mpsc::TryRecvError::Empty) => self.architecture.inviting = Some(r),
                Err(_) => {}
            }
        }
        if let Some((mail, address)) = &d.done {
            wrapped(ui, &visual(&fill("arch.was_invited", "{mail} is invited. They have access once they accept.", &[("mail", mail)])), |t| t);
            if let Some(a) = address {
                wrapped(ui, t("arch.pass_it_on", "This server sends no mail, so pass this address on to them. It's only for them:"), |t| t.size(12.5).weak());
                ui.horizontal(|ui| {
                    let mut shown = a.clone();
                    let e = ui.add(egui::TextEdit::singleline(&mut shown).desired_width(300.0));
                    e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, t("arch.address", "Address")));
                    if ui.button(t("arch.copy", "Copy")).clicked() {
                        ui.ctx().copy_text(a.clone());
                        self.tell(t("arch.copied", "Copied"));
                    }
                });
            }
            ui.add_space(6.0);
            return !ui.button(t("arch.close", "Close")).clicked();
        }
        let edit = super::dialogs::field(ui, t("arch.mail_address", "Mail address"), &mut d.email, Some(&mut d.fresh));
        head(ui, t("arch.role", "Role"));
        let roles = [("viewer", t("arch.role_viewer_about", "Viewer: looks and comments").to_string()), ("editor", t("arch.role_editor_about", "Editor: also changes what they're given").into())];
        if let Some(r) = pick(ui, "role", t("arch.role", "Role"), &d.role, &roles) {
            (d.role, d.edits) = (r, r == "editor");
        }
        if d.role == "editor" {
            ui.checkbox(&mut d.edits, t("arch.may_edit_this", "They can change this landscape"));
        }
        wrapped(ui, t("arch.invite_about", "They only get this landscape. Others can be given to them on the page of the server."), |t| t.size(12.0).weak());
        if let Some(p) = &d.problem {
            ui.colored_label(bad(ui), RichText::new(visual(p)).size(12.5));
        }
        let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        ui.add_space(6.0);
        let mut keep = true;
        ui.horizontal(|ui| {
            let ready = !d.email.trim().is_empty() && !sending;
            if ui.add_enabled_ui(ready, |ui| first_button(ui, t("arch.invite", "Invite"), vec2(90.0, 28.0)).clicked()).inner || enter && ready {
                d.problem = None;
                let v = json!({ "emails": [d.email.trim()], "role": d.role, "everywhere": "none", "grants": { landscape.as_str(): if d.edits { "edit" } else { "view" } } });
                self.architecture.inviting = Some(asking(ui.ctx(), move || async move { account.ask("POST", &format!("/organizations/{organization}/invitations"), Some(&v)).await }));
            }
            if sending {
                ui.spinner();
            }
            keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
        });
        keep
    }
}
