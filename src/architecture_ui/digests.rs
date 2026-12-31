//! Digests by mail: when one is sent to a team or to oneself, and what's in it. How it would look is shown before anything is sent.

use super::App;
use super::beside::{Then, What};
use super::delivery_hooks::trouble;
use super::following::about;
use super::inspector::{Picked, head, pick, search_pick};
use crate::architecture::Id;
use crate::lang::{fill, t, visual};
use crate::ui::{bad, first_button, wrapped};
use egui::{RichText, Ui, vec2};
use serde_json::{Value, json};

#[derive(Clone, Debug)]
pub struct DigestDialog {
    /// Whose it is: a team's, or one's own.
    team: Option<Id>,
    form: Option<Form>,
    /// What's on its way, and what came of it.
    sent: Option<Sent>,
    preview: Option<(String, String, bool)>,
    said: Option<String>,
    problem: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Sent {
    Save,
    Preview,
    Test,
    Stop,
}

/// As it's sent, with its id if there's one already.
#[derive(Clone, Debug, PartialEq)]
struct Form {
    id: Option<Id>,
    rhythm: String,
    day: i64,
    hour: i64,
    zone: String,
    parts: Vec<String>,
    whole: bool,
    reading: bool,
    is_in: bool,
    may_change: bool,
    next: Option<i64>,
}

const PARTS: [&str; 6] = ["changes", "decisions", "proposals", "tasks", "releases", "findings"];

fn part_word(p: &str) -> &'static str {
    match p {
        "changes" => t("arch.g_changes", "What changed"),
        "decisions" => t("arch.decisions", "Decisions"),
        "proposals" => t("arch.g_proposals", "Proposals that wait for a review"),
        "tasks" => t("arch.g_tasks", "Tasks that are due"),
        "releases" => t("arch.r_section", "Releases"),
        _ => t("arch.g_findings", "New findings"),
    }
}

/// The time zone of this computer, if it says so.
fn own_zone() -> String {
    iana_time_zone::get_timezone().unwrap_or_else(|_| "UTC".into())
}

impl DigestDialog {
    pub fn of(team: Option<Id>) -> Self {
        DigestDialog { team, form: None, sent: None, preview: None, said: None, problem: None }
    }
}

impl Form {
    fn read(v: Option<&Value>, zones: &[String], may: bool) -> Form {
        let Some(v) = v else {
            let zone = Some(own_zone()).filter(|z| zones.contains(z)).unwrap_or_else(|| "UTC".into());
            return Form { id: None, rhythm: "weekly".into(), day: 1, hour: 8, zone, parts: PARTS.map(String::from).to_vec(), whole: false, reading: true, is_in: true, may_change: may, next: None };
        };
        let text = |k: &str| v[k].as_str().unwrap_or_default().to_string();
        Form {
            id: v["id"].as_str().map(Id::from), rhythm: text("rhythm"), day: v["day"].as_i64().unwrap_or(1), hour: v["hour"].as_i64().unwrap_or(8), zone: text("zone"), parts: serde_json::from_value(v["parts"].clone()).unwrap_or_default(), whole: v["whole"] == true,
            reading: v["reading"] == true, is_in: v["isIn"] == true, may_change: v["mayChange"] == true, next: v["next"].as_i64(),
        }
    }

    fn body(&self, team: &Option<Id>) -> Value {
        json!({ "team": team, "rhythm": self.rhythm, "day": self.day, "hour": self.hour, "zone": self.zone, "parts": self.parts, "whole": self.whole })
    }
}

impl App {
    /// Returns whether it stays open.
    pub(super) fn digest_dialog(&mut self, ui: &mut Ui, d: &mut DigestDialog) -> bool {
        ui.set_width(560.0);
        ui.heading(t("arch.g_title", "Digest by mail"));
        let ctx = ui.ctx().clone();
        if let Some(s) = d.sent && let Some(a) = self.came_back() {
            d.sent = None;
            match (s, a) {
                (_, Err(e)) => d.problem = Some(e),
                (Sent::Preview, Ok(v)) => d.preview = Some((v["subject"].as_str().unwrap_or_default().into(), v["text"].as_str().unwrap_or_default().into(), v["empty"] == true)),
                (Sent::Test, Ok(_)) => d.said = Some(t("arch.g_tested", "It's on its way to you").into()),
                (Sent::Save | Sent::Stop, Ok(_)) => {
                    d.said = Some(t("arch.g_saved", "Saved").into());
                    d.form = None;
                    if let Some(b) = self.beside_mut() {
                        b.digests = None;
                        b.want_again(What::Digests);
                    }
                }
            }
        }
        let Some(o) = self.shared().map(|x| x.info.organization.clone()) else { return false };
        // teams are of the organization, and of these only what the server says can be changed
        let teams: Vec<(Id, String)> = self.shared().map(|x| x.teams.iter().map(|t| (t.id.clone(), t.name.clone())).collect()).unwrap_or_default();
        let whose: Vec<(Option<Id>, String)> = std::iter::once((None, t("arch.g_mine", "For myself").to_string())).chain(teams.into_iter().map(|t| (Some(t.0), fill("arch.g_team", "For the team {name}", &[("name", &t.1)])))).collect();
        if whose.len() > 1 && let Some(w) = pick(ui, "digest of", t("arch.g_whose", "Whose digest"), &d.team, &whose) {
            *d = DigestDialog::of(w);
        }
        let Some(all) = self.there().and_then(|b| b.digests.clone()) else {
            ui.label(RichText::new(t("arch.asking", "Asking the server…")).weak());
            return !ui.button(t("buttons.close", "Close")).clicked();
        };
        let zones: Vec<String> = serde_json::from_value(all["zones"].clone()).unwrap_or_default();
        let there = all["digests"].as_array().and_then(|l| l.iter().find(|x| x["team"].as_str() == d.team.as_deref()));
        let admin = self.may("manage") || self.shared().is_some_and(|x| x.info.role == "admin");
        let editor = self.shared().is_some_and(|x| x.info.role != "viewer" && d.team.as_ref().is_some_and(|t| x.info.teams.contains(t)));
        let f = d.form.get_or_insert_with(|| Form::read(there, &zones, d.team.is_none() || admin || editor));
        if all["mail"] != true {
            let red = bad(ui);
            wrapped(ui, t("arch.g_no_mail", "This server can't send mail yet. An admin of the server sets that up."), |t| t.color(red).size(12.5));
        }
        let mut then = None;
        ui.add_enabled_ui(f.may_change, |ui| {
            ui.columns(3, |c| {
                let ui = &mut c[0];
                head(ui, t("arch.g_how_often", "How often"));
                let all = [("weekly".to_string(), t("arch.g_weekly", "Every week").to_string()), ("fortnightly".into(), t("arch.g_fortnightly", "Every two weeks").into()), ("monthly".into(), t("arch.g_monthly", "Every month").into())];
                if let Some(r) = pick(ui, "digest rhythm", t("arch.g_how_often", "How often"), &f.rhythm, &all) {
                    if (r == "monthly") != (f.rhythm == "monthly") {
                        f.day = 1;
                    }
                    f.rhythm = r;
                }
                let ui = &mut c[1];
                head(ui, t("arch.g_day", "On which day"));
                let days: Vec<(i64, String)> = if f.rhythm == "monthly" { (1..=31).map(|d| (d, if d == 31 { t("arch.g_last_day", "the last one").into() } else { format!("{d}.") })).collect() } else { (1..=7).map(|d| (d, weekday(d).to_string())).collect() };
                if let Some(x) = pick(ui, "digest day", t("arch.g_day", "On which day"), &f.day, &days) {
                    f.day = x;
                }
                let ui = &mut c[2];
                head(ui, t("arch.g_hour", "At what time"));
                let hours: Vec<(i64, String)> = (0..24).map(|h| (h, format!("{h:02}:00"))).collect();
                if let Some(x) = pick(ui, "digest hour", t("arch.g_hour", "At what time"), &f.hour, &hours) {
                    f.hour = x;
                }
            });
            head(ui, t("arch.g_zone", "By the clocks of"));
            let l = zones.iter().map(|z| (Id::from(z.as_str()), z.replace('_', " "))).collect();
            let now = Id::from(f.zone.as_str());
            if let Some(Picked::One(z)) = search_pick(ui, "digest zone", t("arch.g_zone", "By the clocks of"), Some(&now), "", l, false) {
                f.zone = z.to_string();
            }
            head(ui, t("arch.g_in_it", "What's in it"));
            ui.columns(2, |c| {
                for (i, p) in PARTS.iter().enumerate() {
                    let mut on = f.parts.iter().any(|x| x == p);
                    if c[i / 3].checkbox(&mut on, part_word(p)).changed() {
                        f.parts = PARTS.iter().filter(|x| if *x == p { on } else { f.parts.iter().any(|y| y == *x) }).map(|x| x.to_string()).collect();
                    }
                }
            });
            ui.add_space(3.0);
            let label = if d.team.is_some() { t("arch.g_whole_team", "All of the organization, and not only what the team owns") } else { t("arch.g_whole", "All of the organization, and not only what you follow or your teams own") };
            ui.checkbox(&mut f.whole, label);
        });
        about(ui, t("arch.g_only", "Everybody only gets what they may see. What's empty is left out, and if all of it is, nothing is sent. Each mail has an address that ends it."));
        if let Some(n) = f.next {
            ui.label(RichText::new(fill("arch.g_next", "The next one is due {when}", &[("when", &local(n))])).size(12.5));
        }
        if f.id.is_some() && f.is_in && d.team.is_some() {
            let mut on = f.reading;
            if ui.checkbox(&mut on, t("arch.g_reading", "I want to get it")).changed() {
                then = Some((Sent::Stop, "PATCH", format!("/organizations/{o}/digests/{}", f.id.clone().unwrap_or_default()), json!({ "reading": on })));
            }
        }
        let body = f.body(&d.team);
        let (has, may) = (f.id.clone(), f.may_change && !f.parts.is_empty());
        trouble(ui, d.problem.as_deref());
        if let Some(s) = &d.said {
            ui.label(RichText::new(s).size(12.5));
        }
        let mut keep = true;
        ui.add_space(6.0);
        ui.add_enabled_ui(d.sent.is_none(), |ui| {
            ui.horizontal_wrapped(|ui| {
                let word = if has.is_some() { t("buttons.save", "Save") } else { t("arch.g_begin", "Send it from now on") };
                if ui.add_enabled_ui(may && all["mail"] == true, |ui| first_button(ui, word, vec2(if has.is_some() { 80.0 } else { 150.0 }, 28.0)).clicked()).inner {
                    then = Some((Sent::Save, "PUT", format!("/organizations/{o}/digests"), body.clone()));
                }
                let b = |ui: &mut Ui, on: bool, s: &str| ui.add_enabled(on, egui::Button::new(s).min_size(vec2(0.0, 28.0))).clicked();
                if b(ui, may, t("arch.g_preview", "Show how it would look")) {
                    then = Some((Sent::Preview, "POST", format!("/organizations/{o}/digests/preview"), body.clone()));
                }
                if b(ui, may && all["mail"] == true, t("arch.g_test", "Send it to me once")) {
                    then = Some((Sent::Test, "POST", format!("/organizations/{o}/digests/test"), body.clone()));
                }
                if let Some(id) = has.as_ref().filter(|_| may) && b(ui, true, t("arch.g_end", "End it")) {
                    then = Some((Sent::Stop, "DELETE", format!("/organizations/{o}/digests/{id}"), Value::Null));
                }
                keep = !b(ui, true, t("buttons.close", "Close"));
            });
        });
        if let Some((s, method, path, v)) = then {
            (d.sent, d.said, d.problem) = (Some(s), None, None);
            self.do_there(&ctx, method, path, v, Then::Dialog);
        }
        if let Some((subject, text, empty)) = &d.preview {
            ui.add_space(4.0);
            ui.separator();
            ui.label(RichText::new(visual(subject)).strong());
            if *empty {
                ui.label(RichText::new(t("arch.g_empty", "There's nothing to tell, so nothing would be sent")).weak());
            } else {
                let high = (ui.ctx().content_rect().height() - 640.0).clamp(150.0, 420.0);
                // the mail begins with what it's called
                let text = text.strip_prefix(subject.as_str()).unwrap_or(text).trim_start();
                egui::ScrollArea::vertical().max_height(high).min_scrolled_height(high).show(ui, |ui| ui.add(egui::Label::new(RichText::new(visual(text)).size(12.5)).wrap().selectable(true)));
            }
        }
        keep
    }
}

fn local(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms).map(|d| d.with_timezone(&chrono::Local).format("%-d %b %Y, %H:%M").to_string()).unwrap_or_default()
}

fn weekday(d: i64) -> &'static str {
    match d {
        1 => t("arch.monday", "Monday"),
        2 => t("arch.tuesday", "Tuesday"),
        3 => t("arch.wednesday", "Wednesday"),
        4 => t("arch.thursday", "Thursday"),
        5 => t("arch.friday", "Friday"),
        6 => t("arch.saturday", "Saturday"),
        _ => t("arch.sunday", "Sunday"),
    }
}
