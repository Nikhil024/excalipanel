//! The page about releases: a list by month, what's live where, and four numbers about how that goes. Also what's live of something at its side and,
//! if it's wanted, on deployment diagrams. In a file they're a list beside the model, and a shared landscape has them on its server.

use super::beside::{Then, What};
use super::dialogs::field;
use super::inspector::{Picked, head, pick, search_pick};
use super::knowledge::shade;
use super::objects::{at_right, count_line, looker, narrow, nothing_here, square};
use super::table::{Col, Table, cell, ground, pill};
use super::{App, ArchitectureDialog, Page};
use crate::app::Dialog;
use crate::architecture::delivery::{About, Counted, Missing, Named, Numbers, Release, ReleaseStatus, ReportedBy, SPANS, There, Wanted, Whereabouts, along_with, called, can_go, gone_environments, main_environment, numbers, of_team, trouble};
use crate::architecture::{Graph, Id, Kind, Level, Model, ObjectKind, Showing};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::{new_id, now_ms};
use crate::ui::{accent, bad, danger_item, first_button, icon_button, wrapped};
use egui::{Color32, Context, FontId, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};
use serde_json::{Map, Value, json};
use std::collections::HashSet;
use std::sync::Arc;

/// A box that goes up to a shelf.
pub(super) const RELEASES: &str = "M3 17 L17 17 M6 13.5 L14 13.5 L14 8 L6 8 Z M10 8 L10 2.5 M7.4 5 L10 2.5 L12.6 5";
const CLOCK: &str = "O10 10 7 7 M10 6 L10 10 L13 12";
const FAILED: &str = "M5 5 L15 15 M15 5 L5 15";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    List,
    Where,
    Numbers,
}

type Kept = Option<(Arc<Vec<Release>>, Arc<Graph>)>;

pub struct DeliveryPage {
    pub tab: Tab,
    pub wanted: Wanted,
    pub table: Table,
    /// Only what isn't the same everywhere.
    pub differs: bool,
    search: String,
    /// What the numbers are about. Without an environment it's the one that people use.
    pub environment: Option<Id>,
    pub object: Option<Id>,
    pub team: Option<Id>,
    pub weeks: i64,
    pub as_table: bool,
    /// Whether deployment diagrams say what's live.
    pub on_diagrams: bool,
    /// What was worked out last, and from what.
    listed: Option<(Kept, Wanted, Arc<Vec<usize>>)>,
    there: Option<(Arc<Vec<Release>>, Arc<Whereabouts>)>,
    counted: Option<(Kept, Asked, i64, Arc<Numbers>)>,
    /// The ones of the file, by the state that it's in.
    of_file: Option<OfFile>,
}

type OfFile = ((u64, u64), Arc<Vec<Release>>);

/// What numbers are asked for: the environment, the object, the team and the weeks.
type Asked = (Id, Option<Id>, Option<Id>, i64);

impl Default for DeliveryPage {
    fn default() -> Self {
        DeliveryPage {
            tab: Tab::List, wanted: Wanted::default(), table: Table::default(), differs: false, search: String::new(), environment: None, object: None, team: None, weeks: 13, as_table: false, on_diagrams: false, listed: None, there: None, counted: None,
            of_file: None,
        }
    }
}

/// One that's written down or changed.
#[derive(Clone, Debug)]
pub struct ReleaseDialog {
    /// As it was. Nothing for a new one.
    was: Option<Release>,
    pub release: Release,
    pub time: String,
    pub back: String,
    pub committed: String,
    fresh: bool,
    sent: bool,
    pub problem: Option<String>,
}

pub fn release_word(s: ReleaseStatus) -> &'static str {
    match s {
        ReleaseStatus::Planned => t("arch.r_planned", "Planned"),
        ReleaseStatus::UnderWay => t("arch.r_under_way", "Under way"),
        ReleaseStatus::Live => t("arch.live", "Live"),
        ReleaseStatus::Failed => t("arch.r_failed", "Failed"),
        ReleaseStatus::TakenBack => t("arch.r_taken_back", "Taken back"),
    }
}

fn look(s: ReleaseStatus) -> (&'static str, &'static str) {
    match s {
        ReleaseStatus::Planned => (CLOCK, "#868e96"),
        ReleaseStatus::UnderWay => (icons::ARROW, "#1971c2"),
        ReleaseStatus::Live => (icons::TICK, "#2f9e44"),
        ReleaseStatus::Failed => (FAILED, "#e03131"),
        ReleaseStatus::TakenBack => (icons::UNDO, "#e8590c"),
    }
}

fn source_word(s: ReportedBy) -> &'static str {
    match s {
        ReportedBy::Hand => t("arch.r_by_hand", "written down by hand"),
        ReportedBy::Api => t("arch.r_by_api", "told by a program"),
        ReportedBy::Github => t("arch.r_by_github", "told by GitHub"),
        ReportedBy::Gitlab => t("arch.r_by_gitlab", "told by GitLab"),
    }
}

/// How long something takes or took, in the largest unit that says enough.
pub fn lasts(ms: i64) -> String {
    let n = |key, text: &'static str, v: f64| {
        let s = if v < 10.0 { format!("{v:.1}") } else { format!("{v:.0}") };
        fill(key, text, &[("n", s.strip_suffix(".0").unwrap_or(&s))])
    };
    let m = ms.max(0) as f64 / 60_000.0;
    match m {
        m if m < 1.0 => t("arch.l_less", "under a minute").into(),
        m if m < 90.0 => n("arch.l_minutes", "{n} min", m),
        m if m < 48.0 * 60.0 => n("arch.l_hours", "{n} h", m / 60.0),
        m => n("arch.l_days", "{n} days", m / 1440.0),
    }
}

fn local(ms: i64) -> Option<chrono::DateTime<chrono::Local>> {
    chrono::DateTime::from_timestamp_millis(ms).map(|d| d.with_timezone(&chrono::Local))
}

fn written(ms: i64) -> String {
    local(ms).map_or(String::new(), |d| d.format("%Y-%m-%d %H:%M").to_string())
}

/// A time as people write it here. Nothing if it can't be one.
fn read_time(s: &str) -> Option<i64> {
    let s = s.trim().replace('T', " ");
    let d = chrono::NaiveDateTime::parse_from_str(&s, "%Y-%m-%d %H:%M").ok().or_else(|| chrono::NaiveDate::parse_from_str(&s, "%Y-%m-%d").ok()?.and_hms_opt(12, 0, 0))?;
    d.and_local_timezone(chrono::Local).earliest().map(|t| t.timestamp_millis())
}

pub(super) fn missing_word(m: Missing) -> &'static str {
    match m {
        Missing::NoReleases => t("arch.m_none", "Nobody told of a release there yet"),
        Missing::NoneInTime => t("arch.m_not_now", "There was no release in this time"),
        Missing::NoCommits => t("arch.m_no_commit", "No release says when its commit was made"),
        Missing::NothingFailed => t("arch.m_nothing_failed", "Nothing went wrong, so there was nothing to put right"),
        Missing::NotRightYet => t("arch.m_not_right", "What went wrong isn't put right yet"),
    }
}

fn environment_color(m: &Model, id: &str, dark: bool) -> Color32 {
    let c = m.environments.get(id).map(|e| e.color.as_str()).filter(|c| !c.is_empty()).unwrap_or("#868e96");
    shade(c, dark)
}

impl App {
    /// All that's known, if it's here yet. A shared landscape is asked for them once they're needed.
    pub(super) fn releases(&mut self) -> Option<Arc<Vec<Release>>> {
        if self.shared().is_some() {
            let b = self.beside_mut()?;
            if b.releases.is_none() {
                b.want(What::Releases);
            }
            return b.releases.clone();
        }
        let s = self.session()?;
        let at = (s.number(), s.state());
        if let Some((k, l)) = &self.architecture.delivery.of_file
            && *k == at
        {
            return Some(l.clone());
        }
        let l = Arc::new(s.project().releases.clone());
        self.architecture.delivery.of_file = Some((at, l.clone()));
        Some(l)
    }

    /// What's where of these.
    fn whereabouts(&mut self, all: &Arc<Vec<Release>>) -> Arc<Whereabouts> {
        if let Some((of, w)) = &self.architecture.delivery.there
            && Arc::ptr_eq(of, all)
        {
            return w.clone();
        }
        let w = Arc::new(Whereabouts::of(all));
        self.architecture.delivery.there = Some((all.clone(), w.clone()));
        w
    }

    /// Whether releases can be written down here and now.
    fn may_release(&self) -> bool {
        match self.shared() {
            Some(_) => self.may("change"),
            None => self.session().is_some_and(|s| *s.showing() == Showing::Current) && !self.view,
        }
    }

    /// Has some be as they're here. On a server that's asked, and in a file it's one step.
    pub(super) fn put_releases(&mut self, ctx: &Context, label: &str, put: Vec<Release>, gone: &[Id]) -> Result<(), String> {
        if self.shared().is_none() {
            self.settle();
            let done = self.session_mut().map(|s| s.change_releases(label, put, gone));
            return done.unwrap_or(Ok(())).map_err(|e| e.message);
        }
        let all = self.releases().unwrap_or_default();
        for r in put {
            match all.iter().find(|x| x.id == r.id) {
                None => self.do_beside(ctx, "POST", "/releases", new_body(&r), Then::Dialog),
                Some(was) => {
                    let v = changed_body(was, &r);
                    if !v.is_empty() {
                        self.do_beside(ctx, "PATCH", &format!("/releases/{}", r.id), Value::Object(v), Then::Dialog);
                    }
                }
            }
        }
        for id in gone {
            self.do_beside(ctx, "DELETE", &format!("/releases/{id}"), Value::Null, Then::Again(What::Releases));
        }
        Ok(())
    }

    pub fn ask_release(&mut self, objects: Vec<Id>, environment: Option<Id>) {
        self.settle();
        let Some(m) = self.session().map(|s| s.current().clone()) else { return };
        if m.environments.is_empty() {
            return self.tell(t("arch.r_no_environment", "Make an environment first, on the page Environments"));
        }
        let now = now_ms();
        let named = |id: &Id| m.objects.get(id).map(|o| Named::of(id.clone(), o.name.clone()));
        let e = environment.or_else(|| main_environment(&m)).and_then(|e| m.environments.get(&e)).map(|e| Named::of(e.id.clone(), e.name.clone()));
        let r = Release { id: new_id(), objects: objects.iter().filter_map(named).collect(), environment: e.unwrap_or_default(), time: now, ..Default::default() };
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Release(Box::new(ReleaseDialog { was: None, time: written(now), back: String::new(), committed: String::new(), release: r, fresh: true, sent: false, problem: None }))));
    }

    fn change_release(&mut self, r: &Release) {
        self.settle();
        let text = |t: Option<i64>| t.map(written).unwrap_or_default();
        let d = ReleaseDialog { was: Some(r.clone()), time: written(r.time), back: text(r.back), committed: text(r.committed), release: r.clone(), fresh: true, sent: false, problem: None };
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Release(Box::new(d))));
    }

    /// Returns whether it stays open.
    pub(super) fn release_dialog(&mut self, ui: &mut Ui, d: &mut ReleaseDialog) -> bool {
        let Some(m) = self.session().map(|s| s.current().clone()) else { return false };
        if d.sent && let Some(a) = self.came_back() {
            d.sent = false;
            match a {
                Ok(v) => {
                    if let Some(b) = self.beside_mut() {
                        b.hear("release", &v);
                    }
                    self.architecture.delivery.table.chosen.only(&d.release.id);
                    return false;
                }
                Err(e) => d.problem = Some(e),
            }
        }
        let written_before = (d.release.clone(), d.time.clone(), d.back.clone(), d.committed.clone());
        ui.set_width(460.0);
        ui.heading(if d.was.is_some() { t("arch.r_edit_title", "Change this release") } else { t("arch.r_new_title", "New release") });
        egui::ScrollArea::vertical().max_height((ui.ctx().content_rect().height() - 220.0).max(200.0)).show(ui, |ui| {
            ui.set_width(446.0);
            field(ui, t("arch.r_version", "Version"), &mut d.release.version, Some(&mut d.fresh));
            head(ui, t("arch.r_what", "What it brings"));
            let mut gone = None;
            for (i, o) in d.release.objects.iter().enumerate() {
                ui.horizontal(|ui| {
                    let there = m.objects.get(&o.id);
                    let (r, _) = ui.allocate_exact_size(vec2(18.0, 20.0), Sense::hover());
                    icons::paint(ui.painter(), square(r.center().x, r, 14.0), there.map_or(icons::DELETE, |o| super::shown_icon(&m, o)), ui.visuals().text_color(), 1.2);
                    ui.label(RichText::new(visual(&if there.is_some() { m.path_of(&o.id) } else { called(&m, o) })).size(13.0));
                    if icon_button(ui, icons::CLOSE, &fill("arch.r_not_this", "It doesn't bring {name}", &[("name", &called(&m, o))]), false, true, 20.0, "").clicked() {
                        gone = Some(i);
                    }
                });
            }
            if let Some(i) = gone {
                d.release.objects.remove(i);
            }
            let all: Vec<(Id, String)> = m.objects.values().filter(|o| o.kind.runs() && !d.release.objects.iter().any(|x| x.id == o.id)).map(|o| (o.id.clone(), m.path_of(&o.id))).collect();
            let label = t("arch.r_add_object", "Add a system, an app or a store");
            if let Some(Picked::One(o)) = search_pick(ui, "release object", label, None, label, all, false) {
                d.release.objects.push(Named::of(o.clone(), m.name_of(Kind::Object, &o)));
            }
            ui.columns(2, |c| {
                let ui = &mut c[0];
                head(ui, t("arch.environment", "Environment"));
                let mut all: Vec<(Id, String)> = m.environments_in_order().iter().map(|e| (e.id.clone(), e.name.clone())).collect();
                if !m.environments.contains_key(&d.release.environment.id) {
                    all.push((d.release.environment.id.clone(), called(&m, &d.release.environment)));
                }
                if let Some(e) = pick(ui, "release environment", t("arch.environment", "Environment"), &d.release.environment.id, &all) {
                    d.release.environment = Named::of(e.clone(), m.environments.get(&e).map(|e| e.name.clone()).unwrap_or_default());
                }
                let ui = &mut c[1];
                head(ui, t("arch.status", "Status"));
                let all: Vec<(ReleaseStatus, String)> = ReleaseStatus::ALL.iter().map(|s| (*s, release_word(*s).to_string())).collect();
                if let Some(s) = pick(ui, "release status", t("arch.status", "Status"), &d.release.status, &all) {
                    d.release.status = s;
                    if s == ReleaseStatus::TakenBack && d.back.is_empty() {
                        d.back = written(now_ms());
                    }
                }
            });
            ui.columns(2, |c| {
                let label = match d.release.status {
                    ReleaseStatus::Planned => t("arch.r_time_planned", "For when"),
                    ReleaseStatus::UnderWay => t("arch.r_time_began", "Since when"),
                    ReleaseStatus::Failed => t("arch.r_time_failed", "When it failed"),
                    _ => t("arch.r_time_live", "When it went live"),
                };
                time_field(&mut c[0], label, &mut d.time);
                if d.release.status == ReleaseStatus::TakenBack {
                    time_field(&mut c[1], t("arch.r_time_back", "When it was taken back"), &mut d.back);
                }
            });
            ui.columns(2, |c| {
                field(&mut c[0], t("arch.r_commit", "Commit"), &mut d.release.commit, None);
                time_field(&mut c[1], t("arch.r_committed", "When that was made"), &mut d.committed);
            });
            field(ui, t("arch.r_url", "Address with more about it"), &mut d.release.url, None);
            ui.label(RichText::new(t("arch.r_notes", "Notes")).size(12.0));
            let e = ui.add(egui::TextEdit::multiline(&mut d.release.notes).desired_rows(3).desired_width(f32::INFINITY).char_limit(10_000).margin(egui::Margin::symmetric(8, 5)));
            e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, true, t("arch.r_notes", "Notes")));
        });
        // what was wrong may be mended by now
        if written_before != (d.release.clone(), d.time.clone(), d.back.clone(), d.committed.clone()) {
            d.problem = None;
        }
        if let Some(p) = &d.problem {
            let red = bad(ui);
            wrapped(ui, &visual(p), |t| t.color(red).size(13.0));
        }
        ui.add_space(6.0);
        let mut keep = true;
        ui.horizontal(|ui| {
            if ui.add_enabled_ui(!d.sent, |ui| first_button(ui, t("buttons.save", "Save"), vec2(90.0, 28.0)).clicked()).inner {
                match d.read().and_then(|r| trouble(&r, now_ms()).map_or(Ok(r), |x| Err(trouble_word(&x.1)))) {
                    Err(e) => d.problem = Some(e),
                    Ok(r) => {
                        d.problem = None;
                        d.release = r.clone();
                        let label = if d.was.is_some() { format!("Change release {}", r.version) } else { format!("Add release {}", r.version) };
                        let shared = self.shared().is_some();
                        let same = d.was.as_ref().is_some_and(|w| changed_body(w, &r).is_empty());
                        match self.put_releases(&ui.ctx().clone(), &label, vec![r.clone()], &[]) {
                            Err(e) => d.problem = Some(e),
                            Ok(()) if shared && !same => d.sent = true,
                            Ok(()) => {
                                self.architecture.delivery.table.chosen.only(&r.id);
                                keep = false;
                            }
                        }
                    }
                }
            }
            keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
        });
        keep
    }

    // -------------------------------------------------------------------------- the page

    pub(super) fn delivery_page(&mut self, ui: &mut Ui) {
        let Some((m, g)) = self.session().map(|s| (s.current().clone(), s.graph().clone())) else { return };
        if self.shared().is_some_and(|x| x.beside.there == Some(false)) {
            ui.label(RichText::new(t("arch.r_old_server", "This server is older and keeps no releases")).weak());
            return;
        }
        // what was done by a button of the list has no dialog that waits for it
        if self.dialog.is_none() && let Some(a) = self.came_back() {
            match a {
                Ok(v) => drop(self.beside_mut().map(|b| b.hear("release", &v))),
                Err(e) => self.tell(visual(&e)),
            }
        }
        ui.horizontal_wrapped(|ui| {
            for (tab, icon, label) in [(Tab::List, icons::MAP, t("arch.r_tab_list", "By month")), (Tab::Where, icons::GRID, t("arch.r_tab_where", "What's live where")), (Tab::Numbers, icons::CHART, t("arch.r_tab_numbers", "How it goes"))] {
                if super::canvas::word_button_on(ui, icon, label, self.architecture.delivery.tab == tab).clicked() {
                    self.architecture.delivery.tab = tab;
                }
            }
            let hooks = self.shared().is_some() && self.may("manage");
            at_right(ui, if hooks { 330.0 } else { 130.0 }, |ui| {
                if self.may_release() && first_button(ui, t("arch.r_new", "New release…"), vec2(130.0, 28.0)).clicked() {
                    self.ask_release(vec![], self.architecture.delivery.wanted.environment.clone());
                }
                if hooks && ui.add(egui::Button::new(t("arch.r_hooks", "From GitHub or GitLab…")).min_size(vec2(0.0, 28.0))).clicked() {
                    self.ask_release_hooks();
                }
            });
        });
        ui.add_space(4.0);
        let Some(all) = self.releases() else {
            ui.label(RichText::new(t("arch.asking", "Asking the server…")).weak());
            return;
        };
        if all.is_empty() {
            let about = "Write down what was brought where and when, or have your pipeline tell it. From that comes what's live in each environment, and how well it goes.";
            nothing_here(ui, true, (t("arch.r_none", "There are no releases yet"), t("arch.r_none_about", about)));
            return;
        }
        match self.architecture.delivery.tab {
            Tab::List => self.release_list(ui, &m, &g, &all),
            Tab::Where => self.where_part(ui, &m, &all),
            Tab::Numbers => self.numbers_part(ui, &m, &g, &all),
        }
    }

    fn release_list(&mut self, ui: &mut Ui, m: &Model, g: &Arc<Graph>, all: &Arc<Vec<Release>>) {
        let mut w = self.architecture.delivery.wanted.clone();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            looker(ui, &mut w.text, t("arch.r_search", "Search releases..."));
            let mut places: Vec<(Id, String)> = m.environments_in_order().iter().map(|e| (e.id.clone(), e.name.clone())).collect();
            places.extend(gone_environments(m, all).into_iter().map(|e| (e.id.clone(), fill("arch.r_gone", "{name} (gone)", &[("name", &called(m, &e))]))));
            narrow(ui, "f environment", t("arch.r_filter_environment", "Filter by environment"), &mut w.environment, t("arch.r_any_environment", "Any environment"), places, 140.0);
            let words = ReleaseStatus::ALL.iter().map(|s| (*s, release_word(*s).to_string())).collect();
            narrow(ui, "f release status", t("arch.r_filter_status", "Filter by status"), &mut w.status, t("arch.any_status", "Any status"), words, 110.0);
            about_pick(ui, "f release", m, &mut w.object, &mut w.team);
        });
        self.architecture.delivery.wanted = w.clone();
        let now: Kept = Some((all.clone(), g.clone()));
        let same = |k: &Kept| k.as_ref().zip(now.as_ref()).is_some_and(|(a, b)| Arc::ptr_eq(&a.0, &b.0) && Arc::ptr_eq(&a.1, &b.1));
        let listed = match &self.architecture.delivery.listed {
            Some((k, of, l)) if same(k) && *of == w => l.clone(),
            _ => {
                let l = Arc::new(w.of(m, all));
                self.architecture.delivery.listed = Some((now.clone(), w.clone(), l.clone()));
                l
            }
        };
        ui.add_space(4.0);
        self.split(ui, |a, ui| a.release_table(ui, m, all, &listed), |a, ui| a.release_pane(ui, m, all));
    }

    fn release_table(&mut self, ui: &mut Ui, m: &Model, all: &Arc<Vec<Release>>, listed: &Arc<Vec<usize>>) {
        let mut table = std::mem::take(&mut self.architecture.delivery.table);
        table.chosen.keep(|k| all.iter().any(|r| r.id == *k));
        count_line(ui, listed.len(), all.len(), table.chosen.ids.len());
        if self.there().is_some_and(|b| b.more_releases) {
            ui.label(RichText::new(t("arch.r_more", "There are more on the server. These are the last ones, and what's still live of those before.")).size(12.0).weak());
        }
        if listed.is_empty() {
            if nothing_here(ui, false, ("", "")) {
                self.architecture.delivery.wanted = Wanted::default();
            }
            self.architecture.delivery.table = table;
            return;
        }
        // the months are rows of their own
        let mut rows: Vec<Result<usize, String>> = vec![];
        let mut month = String::new();
        for i in listed.iter() {
            let at = local(all[*i].time).map(|d| d.format("%B %Y").to_string()).unwrap_or_default();
            if at != month {
                rows.push(Err(at.clone()));
                month = at;
            }
            rows.push(Ok(*i));
        }
        let ids: Vec<Id> = listed.iter().map(|i| all[*i].id.clone()).collect();
        let pressed = if self.dialog.is_none() { table.keys(ui, &ids) } else { None };
        if let Some(j) = table.jump {
            table.jump = rows.iter().position(|r| *r == Ok(listed[j]));
        }
        let cols = [
            Col { name: t("arch.r_version", "Version"), width: -1.2, sort: None },
            Col { name: t("arch.r_what_col", "What"), width: -1.8, sort: None },
            Col { name: t("arch.environment", "Environment"), width: -1.0, sort: None },
            Col { name: t("arch.status", "Status"), width: 108.0, sort: None },
            Col { name: t("arch.r_when", "When"), width: 108.0, sort: None },
            Col { name: t("arch.r_who", "Told by"), width: -1.0, sort: None },
        ];
        let modifiers = ui.input(|i| i.modifiers);
        let mut chosen = std::mem::take(&mut table.chosen);
        let dark = self.prefs.dark;
        let mut open = None;
        table.show(ui, &cols, rows.len(), |ui, i, r, cells| {
            let v = ui.visuals().clone();
            let x = match &rows[i] {
                Err(month) => {
                    cell(ui.painter(), r.with_min_x(r.left() + 6.0).with_min_y(r.top() + 6.0), &visual(month), v.text_color(), 12.5);
                    ui.painter().hline(r.x_range(), r.bottom() - 1.0, Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color));
                    return;
                }
                Ok(i) => &all[*i],
            };
            let what = x.objects.iter().map(|o| called(m, o)).collect::<Vec<_>>().join(", ");
            let place = called(m, &x.environment);
            let on = chosen.has(&x.id);
            let resp = ground(ui, r, &x.id, &format!("{} {what}, {place}: {}", x.version, release_word(x.status)), on);
            let weak = v.weak_text_color();
            cell(ui.painter(), cells[0], &visual(&x.version), v.text_color(), 13.5);
            cell(ui.painter(), cells[1], &visual(&what), v.text_color(), 13.0);
            if cells[2].is_positive() {
                ui.painter().circle_filled(pos2(cells[2].left() + 5.0, r.center().y), 4.0, environment_color(m, &x.environment.id, dark));
                cell(ui.painter(), cells[2].with_min_x(cells[2].left() + 14.0), &visual(&place), if m.environments.contains_key(&x.environment.id) { v.text_color() } else { weak }, 12.5);
            }
            if cells[3].is_positive() {
                let (icon, color) = look(x.status);
                icons::paint(ui.painter(), square(cells[3].left() + 7.0, r, 12.0), icon, shade(color, dark), 1.6);
                cell(ui.painter(), cells[3].with_min_x(cells[3].left() + 18.0), release_word(x.status), v.text_color(), 12.5);
            }
            let when = local(x.time).map(|d| d.format("%-d %b, %H:%M").to_string()).unwrap_or_default();
            cell(ui.painter(), cells[4], &when, weak, 12.5);
            cell(ui.painter(), cells[5], &visual(&x.author), weak, 12.5);
            if resp.double_clicked() {
                open = Some(x.clone());
            } else if resp.clicked() {
                chosen.click(&ids, &x.id, modifiers);
            }
        });
        let gone = chosen.ids.clone();
        table.chosen = chosen;
        self.architecture.delivery.table = table;
        if pressed == Some(super::table::Pressed::Delete) && self.may_release() && !gone.is_empty() {
            self.delete_releases(&ui.ctx().clone(), &gone);
        }
        if let Some(r) = open.filter(|_| self.may_release()) {
            self.change_release(&r);
        }
    }

    fn delete_releases(&mut self, ctx: &Context, ids: &[Id]) {
        let label = if ids.len() == 1 { "Delete a release".to_string() } else { format!("Delete {} releases", ids.len()) };
        // on a server there's no way back, so it's asked for each by itself
        if let Err(e) = self.put_releases(ctx, &label, vec![], ids) {
            self.tell(visual(&e));
        }
    }

    fn release_pane(&mut self, ui: &mut Ui, m: &Model, all: &Arc<Vec<Release>>) {
        let ids = self.architecture.delivery.table.chosen.ids.clone();
        let ctx = ui.ctx().clone();
        let may = self.may_release();
        let r = match &ids[..] {
            [] => {
                ui.add_space(30.0);
                ui.label(RichText::new(t("arch.r_choose", "Click a release to see more about it. A double click changes it.")).weak());
                return;
            }
            [id] => all.iter().find(|r| r.id == *id).cloned(),
            l => {
                ui.label(RichText::new(fill("arch.selected", "{count} selected", &[("count", &l.len().to_string())])).strong());
                if may && ui.button(RichText::new(t("arch.r_delete_all", "Delete them")).color(bad(ui))).clicked() {
                    self.delete_releases(&ctx, l);
                }
                return;
            }
        };
        let Some(r) = r else { return };
        let dark = self.prefs.dark;
        ui.horizontal(|ui| {
            let (icon, color) = look(r.status);
            let (at, _) = ui.allocate_exact_size(vec2(18.0, 24.0), Sense::hover());
            icons::paint(ui.painter(), square(at.center().x, at, 14.0), icon, shade(color, dark), 1.6);
            ui.label(RichText::new(release_word(r.status)).strong());
            if may {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let b = icon_button(ui, icons::MORE, t("arch.more", "More"), false, true, 26.0, "");
                    egui::Popup::menu(&b).show(|ui| {
                        ui.set_width(170.0);
                        if danger_item(ui, t("arch.r_delete", "Delete this release")) {
                            self.delete_releases(&ctx, std::slice::from_ref(&r.id));
                        }
                    });
                });
            }
        });
        ui.label(RichText::new(visual(&r.version)).size(18.0));
        let place = called(m, &r.environment);
        let when = super::history::when(r.time);
        let v = [("place", &*place), ("when", &*when)];
        let text = match r.status {
            ReleaseStatus::Planned => fill("arch.r_is_planned", "For {place}, {when}", &v),
            ReleaseStatus::UnderWay => fill("arch.r_is_under_way", "On its way to {place} since {when}", &v),
            ReleaseStatus::Live | ReleaseStatus::TakenBack => fill("arch.r_is_live", "Went live in {place} {when}", &v),
            ReleaseStatus::Failed => fill("arch.r_is_failed", "Failed in {place} {when}", &v),
        };
        ui.label(visual(&text));
        if let Some(b) = r.back {
            ui.label(visual(&fill("arch.r_is_back", "Taken back {when}, after {long}", &[("when", &super::history::when(b)), ("long", &lasts(b.saturating_sub(r.time)))])));
        }
        let by = if r.author.is_empty() { source_word(r.source).to_string() } else { format!("{}, {}", r.author, source_word(r.source)) };
        ui.label(RichText::new(visual(&by)).size(12.0).weak());
        if may {
            self.next_steps(ui, &r);
        }
        head(ui, t("arch.r_what", "What it brings"));
        for o in &r.objects {
            let there = m.objects.get(&o.id);
            let name = if there.is_some() { m.path_of(&o.id) } else { fill("arch.r_gone", "{name} (gone)", &[("name", &called(m, o))]) };
            if Self::way(ui, there.map_or(icons::DELETE, |o| super::shown_icon(m, o)), &visual(&name), there.is_some()) && !self.show_where(Kind::Object, &o.id, None) {
                self.show_row(Kind::Object, &o.id);
            }
        }
        if !r.commit.is_empty() || r.committed.is_some() {
            head(ui, t("arch.r_commit", "Commit"));
            if !r.commit.is_empty() {
                ui.add(egui::Label::new(RichText::new(visual(&r.commit)).monospace().size(12.0)).truncate());
            }
            if let Some(c) = r.committed {
                let mut text = super::history::when(c);
                if r.status.was_live() && c <= r.time {
                    text = format!("{text}, {}", fill("arch.r_lead", "{long} before it was live", &[("long", &lasts(r.time.saturating_sub(c)))]));
                }
                ui.label(RichText::new(text).size(12.5));
            }
        }
        if !r.notes.trim().is_empty() {
            head(ui, t("arch.r_notes", "Notes"));
            // what comes from elsewhere is only shown as it was written
            wrapped(ui, &visual(&r.notes), |t| t.size(13.0));
        }
        if !r.url.is_empty() {
            ui.add_space(4.0);
            if ui.button(t("arch.r_open_address", "Open its address")).on_hover_text(visual(&r.url)).clicked() {
                self.ask_open(&r.url);
            }
        }
    }

    /// What usually comes next, with one click, and all else in a window.
    fn next_steps(&mut self, ui: &mut Ui, r: &Release) {
        use ReleaseStatus::*;
        let next: &[(ReleaseStatus, &str)] = match r.status {
            Planned => &[(UnderWay, t("arch.r_now_under_way", "It's under way")), (Live, t("arch.r_now_live", "It's live"))],
            UnderWay => &[(Live, t("arch.r_now_live", "It's live")), (Failed, t("arch.r_now_failed", "It failed"))],
            Live => &[(TakenBack, t("arch.r_now_back", "Taken back"))],
            Failed | TakenBack => &[],
        };
        ui.horizontal_wrapped(|ui| {
            for (s, label) in next {
                if ui.add(egui::Button::new(*label).min_size(vec2(0.0, 26.0))).clicked() {
                    let now = now_ms();
                    let time = if *s == TakenBack { r.time } else { now };
                    let x = Release { status: *s, time, back: (*s == TakenBack).then_some(now.max(r.time)), ..r.clone() };
                    if let Err(e) = self.put_releases(&ui.ctx().clone(), &format!("Release {}: {}", r.version, release_word(*s)), vec![x], &[]) {
                        self.tell(visual(&e));
                    }
                }
            }
            if ui.add(egui::Button::new(t("arch.r_edit", "Change…")).min_size(vec2(0.0, 26.0))).clicked() {
                self.change_release(r);
            }
        });
    }

    /// A row for each thing, and a column for each environment, with what's live there.
    fn where_part(&mut self, ui: &mut Ui, m: &Model, all: &Arc<Vec<Release>>) {
        let w = self.whereabouts(all);
        let places = m.environments_in_order();
        let objects = w.objects(m);
        let differs = |o: &Id| {
            let l: HashSet<Option<&str>> = places.iter().map(|e| w.at(o, &e.id).live.map(|i| all[i].version.trim())).collect();
            l.len() > 1
        };
        let n = objects.iter().filter(|o| differs(o)).count();
        ui.horizontal(|ui| {
            looker(ui, &mut self.architecture.delivery.search, t("arch.r_search_where", "Search what's live..."));
            ui.checkbox(&mut self.architecture.delivery.differs, fill("arch.r_differs", "Only what differs between environments ({n})", &[("n", &n.to_string())]));
        });
        ui.add_space(6.0);
        let wanted = crate::architecture::plain_name(&self.architecture.delivery.search);
        let only = self.architecture.delivery.differs;
        let rows: Vec<&Id> = objects.iter().filter(|o| (!only || differs(o)) && crate::architecture::plain_name(&m.path_of(o)).contains(&wanted)).collect();
        if rows.is_empty() || places.is_empty() {
            ui.label(RichText::new(t("search.noMatch", "No matches found...")).weak());
            return;
        }
        let width = ui.available_width() - 12.0;
        let first = (width * 0.3).clamp(170.0, 320.0);
        let one = ((width - first) / places.len() as f32).clamp(170.0, 330.0);
        let (dark, now) = (self.prefs.dark, now_ms());
        let mut go = None;
        egui::ScrollArea::both().auto_shrink(false).show_rows(ui, 44.0, rows.len() + 1, |ui, seen| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for i in seen {
                let (_, r) = ui.allocate_space(vec2(first + one * places.len() as f32, 44.0));
                let at = |k: usize| Rect::from_min_size(pos2(r.left() + first + one * k as f32 + 8.0, r.top()), vec2(one - 14.0, r.height()));
                let v = ui.visuals().clone();
                ui.painter().hline(r.x_range(), r.bottom() - 0.5, Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color.gamma_multiply(if i == 0 { 1.0 } else { 0.5 })));
                if i == 0 {
                    for (k, e) in places.iter().enumerate() {
                        ui.painter().circle_filled(pos2(at(k).left() + 5.0, r.center().y), 5.0, environment_color(m, &e.id, dark));
                        cell(ui.painter(), at(k).with_min_x(at(k).left() + 16.0), &visual(&e.name), v.text_color(), 13.5);
                    }
                    continue;
                }
                let Some(o) = m.objects.get(rows[i - 1]) else { continue };
                icons::paint(ui.painter(), square(r.left() + 13.0, r, 16.0), super::shown_icon(m, o), v.text_color(), 1.2);
                let path = m.path_of(&o.id);
                let above = path.rsplit_once(" / ").map_or("", |p| p.0);
                let half = |r: Rect, top: bool| if top { r.with_max_y(r.center().y + 1.0).with_min_y(r.top() + 5.0) } else { r.with_min_y(r.center().y).with_max_y(r.bottom() - 5.0) };
                let line = Rect::from_min_size(pos2(r.left() + 28.0, r.top()), vec2(first - 34.0, r.height()));
                cell(ui.painter(), if above.is_empty() { line } else { half(line, true) }, &visual(&o.name), v.text_color(), 13.5);
                cell(ui.painter(), if above.is_empty() { Rect::NOTHING } else { half(line, false) }, &visual(above), v.weak_text_color(), 11.0);
                for (k, e) in places.iter().enumerate() {
                    let (at, x) = (at(k), w.at(&o.id, &e.id));
                    let Some(live) = x.live.map(|i| &all[i]) else {
                        let word = if x == There::default() { "–" } else { t("arch.r_nothing_live", "nothing live") };
                        cell(ui.painter(), half(at, true), word, v.weak_text_color(), 12.5);
                        self.beside_live(ui, half(at, false), all, &x, dark);
                        continue;
                    };
                    let age = lasts(now.saturating_sub(live.time));
                    let behind = if x.behind == 1 { t("arch.r_behind_one", "1 version behind").to_string() } else { fill("arch.r_behind", "{n} versions behind", &[("n", &x.behind.to_string())]) };
                    let label = format!("{}, {}: {}, {age}{}", o.name, e.name, live.version, if x.behind > 0 { format!(", {behind}") } else { String::new() });
                    let resp = ui.interact(at, ui.scope_id().with(("live", &o.id, &e.id)), Sense::click());
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
                    if resp.hovered() || resp.has_focus() {
                        ui.painter().rect_filled(at.shrink2(vec2(-4.0, 3.0)), 5.0, v.widgets.inactive.bg_fill);
                    }
                    let wide = cell(ui.painter(), half(at, true).with_max_x(at.right() - 60.0), &visual(&live.version), v.text_color(), 14.0);
                    cell(ui.painter(), half(at, true).with_min_x(at.left() + wide + 8.0), &fill("arch.r_since", "for {long}", &[("long", &age)]), v.weak_text_color(), 12.0);
                    if x.behind > 0 {
                        let c = shade("#e8590c", dark);
                        pill(ui.painter(), half(at, false).translate(vec2(-2.0, 1.0)), &behind, c.gamma_multiply(0.14), c);
                    } else {
                        self.beside_live(ui, half(at, false), all, &x, dark);
                    }
                    if resp.clicked() {
                        go = Some(live.id.clone());
                    }
                }
            }
        });
        if let Some(id) = go {
            self.show_release(&id);
        }
    }

    /// What else there is of something in an environment, below what's live.
    fn beside_live(&self, ui: &Ui, r: Rect, all: &[Release], x: &There, dark: bool) {
        let (text, color) = match (x.coming, x.failed) {
            (Some(i), _) => (fill("arch.r_coming", "{version} is under way", &[("version", &all[i].version)]), "#1971c2"),
            (_, Some(i)) if all[i].status == ReleaseStatus::TakenBack => (fill("arch.r_was_back", "{version} was taken back", &[("version", &all[i].version)]), "#e8590c"),
            (_, Some(i)) => (fill("arch.r_did_fail", "{version} failed", &[("version", &all[i].version)]), "#e03131"),
            _ => return,
        };
        cell(ui.painter(), r, &visual(&text), shade(color, dark), 11.5);
    }

    /// Shows one in the list, whatever is filtered there.
    pub(super) fn show_release(&mut self, id: &str) {
        self.turn_to(Page::Releases);
        let p = &mut self.architecture.delivery;
        (p.tab, p.wanted) = (Tab::List, Wanted::default());
        p.table.chosen.only(id);
        let id = Id::from(id);
        let all = self.releases().unwrap_or_default();
        let listed = Wanted::default().of(&Model::default(), &all);
        self.architecture.delivery.table.jump = listed.iter().position(|i| all[*i].id == id);
    }

    // ----------------------------------------------------------------------- the numbers

    fn numbers_part(&mut self, ui: &mut Ui, m: &Model, g: &Arc<Graph>, all: &Arc<Vec<Release>>) {
        let p = &mut self.architecture.delivery;
        let places: Vec<(Id, String)> = m.environments_in_order().iter().map(|e| (e.id.clone(), e.name.clone())).collect();
        let Some(environment) = p.environment.clone().filter(|e| m.environments.contains_key(e)).or_else(|| main_environment(m)) else {
            ui.label(RichText::new(t("arch.r_no_environment", "Make an environment first, on the page Environments")).weak());
            return;
        };
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            ui.allocate_ui(vec2(150.0, 24.0), |ui| {
                if let Some(e) = pick(ui, "numbers environment", t("arch.environment", "Environment"), &environment, &places) {
                    p.environment = Some(e);
                }
            });
            let spans: Vec<(i64, String)> = SPANS.iter().map(|s| (s.0, fill("arch.r_weeks", "{n} weeks", &[("n", &s.0.to_string())]))).collect();
            ui.allocate_ui(vec2(100.0, 24.0), |ui| {
                if let Some(w) = pick(ui, "numbers weeks", t("arch.r_how_long", "How long back"), &p.weeks, &spans) {
                    p.weeks = w;
                }
            });
            about_pick(ui, "numbers", m, &mut p.object, &mut p.team);
            ui.checkbox(&mut p.as_table, t("arch.r_as_table", "As a table"));
        });
        let environment = p.environment.clone().filter(|e| m.environments.contains_key(e)).unwrap_or(environment);
        let asked: Asked = (environment.clone(), p.object.clone(), p.team.clone(), p.weeks);
        let as_table = p.as_table;
        let now: Kept = Some((all.clone(), g.clone()));
        // it's about the time until now, which goes on
        let minute = now_ms().div_euclid(60_000);
        let same = |k: &Kept| k.as_ref().zip(now.as_ref()).is_some_and(|(a, b)| Arc::ptr_eq(&a.0, &b.0) && Arc::ptr_eq(&a.1, &b.1));
        let n = match &self.architecture.delivery.counted {
            Some((k, a, at, n)) if same(k) && *a == asked && *at == minute => n.clone(),
            _ => {
                let objects = match (asked.1.as_ref().map(|o| along_with(m, o)), asked.2.as_ref().map(|t| of_team(m, t))) {
                    (Some(a), Some(b)) => Some(a.intersection(&b).cloned().collect()),
                    (a, b) => a.or(b),
                };
                let n = Arc::new(numbers(m, all, &About { environment, objects, until: (minute + 1) * 60_000, weeks: asked.3 }));
                self.architecture.delivery.counted = Some((now.clone(), asked.clone(), minute, n.clone()));
                n
            }
        };
        if self.there().is_some_and(|b| b.more_releases) {
            ui.label(RichText::new(t("arch.r_more_numbers", "There are more on the server than are counted here, so for a long time it can say too little.")).size(12.0).weak());
        }
        ui.add_space(8.0);
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let wide = ui.available_width() - 14.0;
            let across = if wide > 900.0 { 4 } else { 2 };
            let size = vec2((wide - 12.0 * (across - 1) as f32) / across as f32, 176.0);
            let x = &n.whole;
            let count = |a: usize, b: usize| fill("arch.r_known_of", "known of {n} of {all}", &[("n", &a.to_string()), ("all", &b.to_string())]);
            let days = fill("arch.r_n_live", "{n} went live in {days} days", &[("n", &x.live.to_string()), ("days", &format!("{:.0}", n.days))]);
            let tiles: [Tile; 4] = [
                Tile {
                    title: t("arch.n_often", "How often"), value: n.often().map(|v| fill("arch.n_a_week", "{n} a week", &[("n", &short(v))])), about: days,
                    bars: n.parts.iter().map(|p| Some(p.live as f64)).collect(), say: |p| p.live.to_string(),
                },
                Tile {
                    title: t("arch.n_lead", "From commit to live"), value: n.lead().map(lasts), about: count(x.lead_of, x.live),
                    bars: n.parts.iter().map(|p| p.lead.map(|v| v as f64)).collect(), say: |p| p.lead.map_or("–".into(), lasts),
                },
                Tile {
                    title: t("arch.n_wrong", "Failed or taken back"), value: n.wrong().map(|v| format!("{} %", short(v * 100.0))), about: fill("arch.r_n_wrong", "{n} of {all}", &[("n", &x.wrong.to_string()), ("all", &x.ended.to_string())]),
                    bars: n.parts.iter().map(|p| (p.ended > 0).then(|| p.wrong as f64 / p.ended as f64)).collect(), say: |p| if p.ended == 0 { "–".into() } else { fill("arch.r_n_wrong", "{n} of {all}", &[("n", &p.wrong.to_string()), ("all", &p.ended.to_string())]) },
                },
                Tile {
                    title: t("arch.n_mended", "Until it's right again"), value: n.mended().map(lasts), about: count(x.mended_of, x.wrong),
                    bars: n.parts.iter().map(|p| p.mended.map(|v| v as f64)).collect(), say: |p| p.mended.map_or("–".into(), lasts),
                },
            ];
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
                for tile in &tiles {
                    tile.show(ui, size, &n.parts);
                }
            });
            if as_table {
                ui.add_space(12.0);
                egui::Grid::new("numbers table").striped(true).spacing(vec2(24.0, 5.0)).show(ui, |ui| {
                    ui.label(RichText::new(t("arch.r_time_col", "Time")).size(12.0).weak());
                    tiles.iter().for_each(|x| drop(ui.label(RichText::new(x.title).size(12.0).weak())));
                    ui.end_row();
                    for p in &n.parts {
                        ui.label(span(p));
                        tiles.iter().for_each(|x| drop(ui.label((x.say)(p))));
                        ui.end_row();
                    }
                });
            }
            ui.add_space(12.0);
            ui.set_max_width(760.0);
            head(ui, t("arch.r_how_counted", "How it's counted"));
            for line in [
                t("arch.r_how_1", "How often: releases that went live, for each week. Those that were taken back later count too. Planned ones and those under way don't."),
                t("arch.r_how_2", "From commit to live: from when the commit was made until it was live, in the middle of all that say so."),
                t("arch.r_how_3", "Failed or taken back: how many of those that came to an end did."),
                t("arch.r_how_4", "Until it's right again: from then until it was taken back, or until all that it was to bring went live, in the middle."),
            ] {
                wrapped(ui, line, |t| t.size(12.5).weak());
            }
        });
    }

    // --------------------------------------------------------------- beside the model

    /// What's live of something, for the side of it. Of an instance it's what's in its environment.
    pub(super) fn releases_section(&mut self, ui: &mut Ui, id: &str) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let Some(o) = m.objects.get(id).cloned() else { return };
        let of = m.meant(&o).id.clone();
        if m.environments.is_empty() || !can_go(&m, &of) {
            return;
        }
        let Some(all) = self.releases() else { return };
        let w = self.whereabouts(&all);
        let only = (o.kind == ObjectKind::Instance).then(|| o.domain.clone());
        let places: Vec<_> = m.environments_in_order().into_iter().filter(|e| only.as_ref().is_none_or(|x| *x == e.id)).collect();
        let there: Vec<(String, Color32, There)> = places.iter().map(|e| (e.name.clone(), environment_color(&m, &e.id, self.prefs.dark), w.with_above(&m, &of, &e.id))).filter(|x| x.2 != There::default()).collect();
        let may = self.may_release();
        if there.is_empty() && !may {
            return;
        }
        head(ui, t("arch.r_section", "Releases"));
        let (now, dark) = (now_ms(), self.prefs.dark);
        let mut go = None;
        for (name, color, x) in &there {
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
            let live = x.live.map(|i| &all[i]);
            let version = live.map_or(t("arch.r_nothing_live", "nothing live").to_string(), |l| l.version.clone());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{name}: {version}")));
            let v = ui.visuals().clone();
            if resp.hovered() || resp.has_focus() {
                ui.painter().rect_filled(r, 5.0, v.widgets.inactive.bg_fill);
            }
            ui.painter().rect_filled(Rect::from_min_size(r.min + vec2(4.0, 6.0), vec2(4.0, r.height() - 12.0)), 2.0, *color);
            let line = |top: bool| Rect::from_min_max(pos2(r.left() + 16.0, if top { r.top() + 2.0 } else { r.top() + 17.0 }), pos2(r.right() - 4.0, if top { r.top() + 18.0 } else { r.bottom() - 1.0 }));
            cell(ui.painter(), line(true), &visual(&version), v.text_color(), 13.5);
            let mut about = match live {
                Some(l) => fill("arch.r_in_for", "{place}, for {long}", &[("place", name), ("long", &lasts(now.saturating_sub(l.time)))]),
                None => name.clone(),
            };
            if x.behind > 0 {
                about = format!("{about}, {}", if x.behind == 1 { t("arch.r_behind_one", "1 version behind").to_string() } else { fill("arch.r_behind", "{n} versions behind", &[("n", &x.behind.to_string())]) });
            }
            let used = cell(ui.painter(), line(false), &visual(&about), v.weak_text_color(), 11.5);
            if x.behind == 0 {
                self.beside_live(ui, line(false).with_min_x(r.left() + 16.0 + used + 8.0), &all, x, dark);
            }
            if resp.clicked() {
                go = x.live.or(x.failed).or(x.coming).map(|i| all[i].id.clone());
            }
        }
        if may && ui.small_button(t("arch.r_new", "New release…")).clicked() {
            self.ask_release(vec![of.clone()], only);
        }
        if let Some(id) = go {
            self.show_release(&id);
        }
    }

    /// Turns the versions on a deployment diagram on and off.
    pub(super) fn versions_button(&mut self, ui: &mut Ui) {
        if self.diagram().is_none_or(|d| d.level != Level::Deployment) || self.shared().is_some() && self.there().is_none() {
            return;
        }
        let on = self.architecture.delivery.on_diagrams;
        if icon_button(ui, RELEASES, t("arch.r_on_diagram", "Show which version is live"), on, true, 28.0, "").clicked() {
            self.architecture.delivery.on_diagrams = !on;
        }
    }

    /// Says on each instance which version of it is live there. It's a way to look at it: nothing of it is on the diagram itself.
    pub(super) fn show_versions(&mut self, ctx: &Context) {
        if !self.architecture.delivery.on_diagrams {
            return;
        }
        let (Some(d), Some(m)) = (self.diagram().filter(|d| d.level == Level::Deployment), self.session().map(|s| s.model().clone())) else { return };
        let (Some(e), Some(all)) = (d.environment.clone(), self.releases()) else { return };
        let w = self.whereabouts(&all);
        let zoom = self.canvas.view().1 as f32;
        // smaller than this nobody can read it
        if zoom < 0.35 {
            return;
        }
        let (seen, dark, now) = (self.canvas.rect, self.prefs.dark, now_ms());
        let size = (12.0 * zoom).clamp(8.5, 16.0);
        let area = egui::Area::new(egui::Id::unique("live versions")).order(egui::Order::Background).interactable(false).fixed_pos(seen.min).constrain(false);
        area.show(ctx, |ui| {
            ui.set_clip_rect(seen);
            for p in d.placements.values() {
                let Some(o) = m.objects.get(&p.object).filter(|o| o.kind == ObjectKind::Instance) else { continue };
                let x = w.with_above(&m, &m.meant(o).id, &e);
                let Some(l) = x.live.map(|i| &all[i]) else { continue };
                let corner = self.canvas.to_screen([p.x + p.width, p.y + p.height]);
                if !seen.expand(80.0).contains(corner) {
                    continue;
                }
                let color = shade(if x.behind > 0 { "#e8590c" } else { "#2f9e44" }, dark);
                let version: String = l.version.chars().take(24).collect();
                let v = ui.visuals().clone();
                let g = ui.painter().layout_no_wrap(visual(&version), FontId::proportional(size), v.text_color());
                let r = Rect::from_min_size(pos2(corner.x - g.size().x - size * 1.5, corner.y - 2.0), g.size() + vec2(size * 1.2, 6.0));
                let resp = ui.interact(r, ui.scope_id().with(("version", &p.id)), Sense::hover());
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, fill("arch.r_label", "{name}: {version} is live, for {long}", &[("name", &o.name), ("version", &l.version), ("long", &lasts(now.saturating_sub(l.time)))])));
                ui.painter().rect(r, 5.0, v.panel_fill, Stroke::new(1.2, color), egui::StrokeKind::Inside);
                ui.painter().circle_filled(pos2(r.left() + size * 0.55, r.center().y), size * 0.22, color);
                ui.painter().galley(pos2(r.left() + size * 0.95, r.top() + 3.0), g, v.text_color());
            }
        });
    }
}

/// Chooses an object or a team that something is about, or neither.
fn about_pick(ui: &mut Ui, salt: &str, m: &Model, object: &mut Option<Id>, team: &mut Option<Id>) {
    ui.allocate_ui(vec2(170.0, 24.0), |ui| {
        if object.is_some() {
            super::objects::tint(ui);
        }
        let all = super::objects::all_or(ui, object.as_ref(), || m.objects.values().filter(|o| o.kind.runs()).map(|o| (o.id.clone(), m.path_of(&o.id))).collect());
        match search_pick(ui, &format!("{salt} object"), t("arch.r_filter_object", "Only what's about one thing"), object.as_ref(), t("arch.r_any_object", "Everything"), all, false) {
            Some(Picked::One(o)) => *object = Some(o),
            Some(Picked::Nothing) => *object = None,
            _ => {}
        }
    });
    if m.teams.is_empty() {
        return;
    }
    let teams = m.teams.values().map(|t| (t.id.clone(), t.name.clone())).collect();
    narrow(ui, &format!("{salt} team"), t("arch.r_filter_team", "Only what a team owns"), team, t("arch.any_team", "Any team"), teams, 120.0);
}

/// Something that a mistake is about, as the server says it too.
fn trouble_word(s: &str) -> String {
    s.to_string()
}

fn short(v: f64) -> String {
    if v >= 10.0 || (v - v.round()).abs() < 0.05 { format!("{v:.0}") } else { format!("{v:.1}") }
}

/// The days of a part.
fn span(p: &Counted) -> String {
    let d = |t: i64| local(t).map(|d| d.format("%-d %b").to_string()).unwrap_or_default();
    format!("{} – {}", d(p.from), d(p.until))
}

fn time_field(ui: &mut Ui, label: &str, text: &mut String) {
    let odd = !text.trim().is_empty() && read_time(text).is_none();
    ui.label(RichText::new(label).size(12.0));
    let mut e = egui::TextEdit::singleline(text).desired_width(f32::INFINITY).hint_text("2027-01-31 14:30").margin(egui::Margin::symmetric(8, 5));
    if odd {
        e = e.text_color(bad(ui));
    }
    ui.add(e).widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, label));
}

/// One of the numbers, with how it was over time.
struct Tile {
    title: &'static str,
    value: Result<String, Missing>,
    about: String,
    /// Nothing where there's no number, which isn't the same as none.
    bars: Vec<Option<f64>>,
    say: fn(&Counted) -> String,
}

impl Tile {
    fn show(&self, ui: &mut Ui, size: egui::Vec2, parts: &[Counted]) {
        let (r, resp) = ui.allocate_exact_size(size, Sense::hover());
        let v = ui.visuals().clone();
        let said = match &self.value {
            Ok(s) => format!("{}: {s}. {}", self.title, self.about),
            Err(m) => format!("{}: {}", self.title, missing_word(*m)),
        };
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &said));
        ui.painter().rect(r, 8.0, v.extreme_bg_color, v.window_stroke, egui::StrokeKind::Inside);
        let r = r.shrink(12.0);
        cell(ui.painter(), r.with_max_y(r.top() + 16.0), self.title, v.weak_text_color(), 12.5);
        match &self.value {
            Ok(s) => {
                cell(ui.painter(), Rect::from_min_max(pos2(r.left(), r.top() + 20.0), pos2(r.right(), r.top() + 50.0)), s, v.text_color(), 24.0);
                cell(ui.painter(), Rect::from_min_max(pos2(r.left(), r.top() + 52.0), pos2(r.right(), r.top() + 68.0)), &self.about, v.weak_text_color(), 12.0);
            }
            // in place of a number that would say what nobody knows
            Err(m) => {
                let mut job = egui::text::LayoutJob::simple(missing_word(*m).into(), FontId::proportional(13.5), v.text_color(), r.width());
                job.wrap.max_rows = 3;
                let g = ui.painter().layout_job(job);
                ui.painter().galley(pos2(r.left(), r.top() + 22.0), g, v.text_color());
            }
        }
        let plot = Rect::from_min_max(pos2(r.left(), r.top() + 80.0), pos2(r.right(), r.bottom() - 16.0));
        ui.painter().hline(plot.x_range(), plot.bottom() + 0.5, Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color));
        let n = self.bars.len().max(1) as f32;
        let most = self.bars.iter().flatten().fold(0.0f64, |a, b| a.max(*b));
        let step = plot.width() / n;
        for (i, b) in self.bars.iter().enumerate() {
            let slot = Rect::from_min_size(pos2(plot.left() + step * i as f32, plot.top()), vec2(step, plot.height()));
            // the whole height can be pointed at, as low ones are hard to hit
            let resp = ui.interact(slot, ui.scope_id().with((self.title, i)), Sense::hover());
            if let Some(b) = b.filter(|_| most > 0.0) {
                let high = (b / most) as f32 * plot.height();
                let bar = Rect::from_min_max(pos2(slot.left() + 1.5, plot.bottom() - high.max(if b > 0.0 { 2.0 } else { 0.0 })), pos2(slot.right() - 1.5, plot.bottom()));
                let ink = accent(v.dark_mode);
                ui.painter().rect_filled(bar, egui::CornerRadius { nw: 3, ne: 3, sw: 0, se: 0 }, if resp.hovered() { ink } else { ink.gamma_multiply(0.8) });
            }
            if let Some(p) = parts.get(i) {
                resp.on_hover_text(format!("{}\n{}", span(p), (self.say)(p)));
            }
        }
        if let (Some(a), Some(z)) = (parts.first(), parts.last()) {
            let d = |t: i64| local(t).map(|d| d.format("%-d %b").to_string()).unwrap_or_default();
            let line = Rect::from_min_max(pos2(r.left(), plot.bottom() + 2.0), r.max);
            cell(ui.painter(), line, &d(a.from), v.weak_text_color(), 10.5);
            let g = ui.painter().layout_no_wrap(d(z.until), FontId::proportional(10.5), v.weak_text_color());
            ui.painter().galley(pos2(line.right() - g.size().x, line.center().y - g.size().y / 2.0), g, v.weak_text_color());
        }
    }
}

impl ReleaseDialog {
    /// What was written, or which time can't be read.
    fn read(&self) -> Result<Release, String> {
        let time = |s: &str, was: Option<i64>| -> Result<Option<i64>, String> {
            if s.trim().is_empty() {
                return Ok(None);
            }
            // it's only written to the minute, so what wasn't touched stays as it was
            if was.is_some_and(|w| written(w) == s) {
                return Ok(was);
            }
            read_time(s).map(Some).ok_or_else(|| fill("arch.r_odd_time", "“{time}” isn't a time. Write it as in 2027-01-31 14:30", &[("time", s)]))
        };
        let old = self.was.as_ref();
        let now = now_ms();
        let first = time(&self.time, old.map(|r| r.time).or(Some(self.release.time)))?.unwrap_or(now);
        let back = if self.release.status == ReleaseStatus::TakenBack { time(&self.back, old.and_then(|r| r.back))?.map(|b| b.max(first)) } else { None };
        Ok(Release { version: self.release.version.trim().into(), url: self.release.url.trim().into(), commit: self.release.commit.trim().into(), time: first, back, committed: time(&self.committed, old.and_then(|r| r.committed))?, ..self.release.clone() })
    }
}

fn ids(r: &Release) -> Vec<&Id> {
    r.objects.iter().map(|o| &o.id).collect()
}

/// A new one as a server is told of it.
fn new_body(r: &Release) -> Value {
    json!({
        "id": r.id, "version": r.version, "objects": ids(r), "environment": r.environment.id, "status": r.status, "time": r.time, "back": r.back, "notes": r.notes, "commit": r.commit, "committed": r.committed, "url": r.url,
    })
}

/// Only what's another now, as what it's about can be gone.
fn changed_body(was: &Release, r: &Release) -> Map<String, Value> {
    let mut out = Map::new();
    let mut put = |k: &str, other: bool, v: Value| if other { drop(out.insert(k.into(), v)) };
    put("version", was.version != r.version, json!(r.version));
    put("objects", was.objects != r.objects, json!(ids(r)));
    put("environment", was.environment.id != r.environment.id, json!(r.environment.id));
    put("status", was.status != r.status, json!(r.status));
    put("time", was.time != r.time || was.status != r.status, json!(r.time));
    put("back", was.back != r.back && r.back.is_some(), json!(r.back));
    put("notes", was.notes != r.notes, json!(r.notes));
    put("commit", was.commit != r.commit, json!(r.commit));
    put("committed", was.committed != r.committed, json!(r.committed));
    put("url", was.url != r.url, json!(r.url));
    out
}
