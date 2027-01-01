//! Tasks: comments that somebody has something to do about, until a day. They're done once the comment is resolved.

use super::comments::{category_color, row};
use super::inspector::{Picked, head, search_pick};
use super::objects::{count_line, looker, narrow, nothing_here};
use super::{App, Page};
use crate::architecture::talk::{Thread, by_day, day, with_names};
use crate::architecture::{Id, Model, plain_name};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::ui::{accent, bad, icon_button};
use egui::{RichText, Ui, vec2};
use serde_json::{Value, json};

pub(super) const TASK: &str = "M3 3 L17 3 L17 17 L3 17 Z M6 10 L9 13 L14 7";

/// What's listed of the tasks.
#[derive(Clone, Debug, PartialEq)]
pub struct TaskList {
    /// Whose: mine, nobody's, anybody's, or somebody's.
    pub whose: Whose,
    pub done: bool,
    pub search: String,
    pub object: Option<Id>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Whose {
    Mine,
    All,
    Nobody,
    One(Id),
}

impl Default for TaskList {
    fn default() -> Self {
        TaskList { whose: Whose::Mine, done: false, search: String::new(), object: None }
    }
}

/// The day that it is, as tasks have it.
fn today() -> String {
    crate::architecture::now().format("%Y-%m-%d").to_string()
}

/// A day as people say it, and whether it's over.
fn said(d: &str) -> (String, bool) {
    let now = today();
    let days = |s: &str| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").ok();
    let left = days(d).zip(days(&now)).map_or(0, |(a, b)| (a - b).num_days());
    let text = match left {
        0 => t("arch.due_today", "today").to_string(),
        1 => t("arch.due_tomorrow", "tomorrow").into(),
        -1 => t("arch.due_yesterday", "yesterday").into(),
        2..7 => fill("arch.due_in", "in {n} days", &[("n", &left.to_string())]),
        _ => days(d).map_or(d.to_string(), |x| x.format(if d[..4] == now[..4] { "%-d %b" } else { "%-d %b %Y" }).to_string()),
    };
    (text, left < 0)
}

impl App {
    fn tasks(&self) -> Vec<&Thread> {
        let mut all: Vec<&Thread> = self.talk().into_iter().flat_map(|x| x.threads.values()).filter(|x| x.task.is_some()).collect();
        all.sort_by_cached_key(|x| by_day(x));
        all
    }

    /// How many are open that are for whoever is signed in.
    pub(super) fn my_tasks(&self) -> usize {
        let me = self.shared().map(|x| x.account.user.clone());
        self.tasks().iter().filter(|x| x.resolved.is_none() && x.task.as_ref().and_then(|k| k.to.as_ref()) == me.as_ref()).count()
    }

    /// Whose it is and until when, below what was said first. Whoever may can change that right there.
    pub(super) fn task_line(&mut self, ui: &mut Ui, th: &Thread, may: bool) {
        let Some(k) = &th.task else { return };
        let ctx = ui.ctx().clone();
        let mut wanted: Option<Value> = None;
        let open = th.resolved.is_none();
        let with = |to: Option<&Id>, d: Option<&str>| json!({ "to": to, "day": d });
        ui.add_space(3.0);
        egui::Frame::new().fill(ui.visuals().widgets.inactive.bg_fill).corner_radius(6).inner_margin(egui::Margin::symmetric(8, 6)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(16.0, 20.0), egui::Sense::hover());
                icons::paint(ui.painter(), egui::Rect::from_center_size(r.center(), vec2(14.0, 14.0)), TASK, accent(ui.visuals().dark_mode), 1.4);
                let word = if open { t("arch.is_task", "Task") } else { t("arch.is_done", "Task, done") };
                ui.label(RichText::new(word).size(12.5).strong());
                if !(may && open) {
                    let whose = if k.name.is_empty() { t("arch.nobodys", "nobody's yet").to_string() } else { visual(&k.name) };
                    let until = k.day.as_deref().map(|d| format!(", {}", said(d).0)).unwrap_or_default();
                    ui.label(RichText::new(format!("{whose}{until}")).size(12.5));
                    return;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if icon_button(ui, icons::CLOSE, t("arch.no_task", "Don't have it be a task"), false, true, 20.0, "").clicked() {
                        wanted = Some(Value::Null);
                    }
                });
            });
            if !(may && open) {
                return;
            }
            ui.horizontal(|ui| {
                let people: Vec<(Id, String)> = self.talk().map(|x| x.people.iter().map(|p| (p.user.clone(), p.name.clone())).collect()).unwrap_or_default();
                ui.allocate_ui(vec2(150.0, 24.0), |ui| match search_pick(ui, "task for", t("arch.task_for", "Whose task it is"), k.to.as_ref(), t("arch.nobodys_yet", "Nobody's yet"), people, false) {
                    Some(Picked::One(u)) => wanted = Some(with(Some(&u), k.day.as_deref())),
                    Some(Picked::Nothing) => wanted = Some(with(None, k.day.as_deref())),
                    _ => {}
                });
                if let Some(d) = day_field(ui, &th.id, k.day.as_deref()) {
                    wanted = Some(with(k.to.as_ref(), d.as_deref()));
                }
            });
            if let Some(d) = &k.day {
                let (text, late) = said(d);
                let ink = if late { bad(ui) } else { ui.visuals().weak_text_color() };
                ui.label(RichText::new(fill("arch.due", "Due {when}", &[("when", &text)])).size(12.0).color(ink));
            }
        });
        if let Some(v) = wanted {
            self.change_thread(&ctx, &th.id, json!({ "task": v }));
        }
    }

    /// The page with all of them.
    pub(super) fn tasks_part(&mut self, ui: &mut Ui, m: &Model) {
        let me = self.shared().map(|x| x.account.user.clone()).unwrap_or_default();
        let people: Vec<(Whose, String)> = {
            let mut l = vec![(Whose::Mine, t("arch.tasks_mine", "Mine").to_string()), (Whose::Nobody, t("arch.nobodys_yet", "Nobody's yet").into())];
            l.extend(self.talk().into_iter().flat_map(|x| &x.people).filter(|p| p.user != me).map(|p| (Whose::One(p.user.clone()), p.name.clone())));
            l
        };
        let mut f = std::mem::take(&mut self.architecture.tasks);
        ui.horizontal_wrapped(|ui| {
            looker(ui, &mut f.search, t("arch.search_tasks", "Search tasks..."));
            let mut whose = Some(f.whose.clone()).filter(|w| *w != Whose::All);
            narrow(ui, "f whose task", t("arch.whose_task", "Filter by whose it is"), &mut whose, t("arch.tasks_all", "Everybody's"), people, 130.0);
            f.whose = whose.unwrap_or(Whose::All);
            ui.checkbox(&mut f.done, t("arch.tasks_done", "Also what's done"));
            if let Some(o) = f.object.clone() {
                let label = fill("arch.only_task_about", "Only about {name}", &[("name", &m.name_of(crate::architecture::Kind::Object, &o))]);
                if ui.selectable_label(true, visual(&label)).clicked() {
                    f.object = None;
                }
            }
        });
        ui.add_space(4.0);
        let words = plain_name(&f.search);
        let first = |x: &Thread| x.messages.first().map(|m| with_names(&m.text, |u| x.people.get(u).cloned())).unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" ");
        let fits = |x: &&&Thread| {
            let to = x.task.as_ref().and_then(|k| k.to.as_ref());
            let whose = match &f.whose {
                Whose::All => true,
                Whose::Mine => to == Some(&me),
                Whose::Nobody => to.is_none(),
                Whose::One(u) => to == Some(u),
            };
            whose && (f.done || x.resolved.is_none()) && f.object.as_ref().is_none_or(|o| x.anchor.object.as_ref() == Some(o)) && (words.is_empty() || plain_name(&format!("{} {}", first(x), x.about)).contains(&words))
        };
        let all = self.tasks();
        let (n, rows): (usize, Vec<Thread>) = (all.len(), all.iter().filter(fits).map(|x| (*x).clone()).collect());
        self.architecture.tasks = f;
        self.split(ui, |a, ui| {
            count_line(ui, rows.len(), n, 0);
            if rows.is_empty() {
                let about = (t("arch.no_tasks", "There are no tasks"), t("arch.no_tasks_about", "Comment on something, and make a task of it in the menu of the comment."));
                if nothing_here(ui, n == 0, about) {
                    a.architecture.tasks = TaskList { whose: Whose::All, done: true, ..Default::default() };
                }
                return;
            }
            let ctx = ui.ctx().clone();
            egui::ScrollArea::vertical().auto_shrink(false).show_rows(ui, 48.0, rows.len(), |ui, seen| {
                for x in &rows[seen] {
                    if let Some(double) = a.task_row(ui, x, &first(x)) {
                        a.architecture.comments.chosen = Some(x.id.clone());
                        if double {
                            a.show_thread(&ctx, &x.id);
                        }
                    }
                }
            });
        }, |a, ui| match a.architecture.comments.chosen.clone().filter(|c| rows.iter().any(|x| x.id == *c)) {
            Some(id) => a.comment_details(ui, m, &id),
            None => {
                ui.label(RichText::new(t("arch.choose_task", "Click a task to read all of it. It's done once it's resolved.")).weak());
            }
        });
    }

    /// One in a list. Tells whether it was clicked, and whether twice.
    fn task_row(&self, ui: &mut Ui, x: &Thread, text: &str) -> Option<bool> {
        let k = x.task.clone().unwrap_or_default();
        let whose = if k.name.is_empty() { t("arch.nobodys", "nobody's yet").to_string() } else { k.name.clone() };
        let (until, late) = k.day.as_deref().map(said).unwrap_or((t("arch.no_day", "no day").into(), false));
        let done = x.resolved.is_some();
        let ink = if done { ui.visuals().weak_text_color() } else if late { bad(ui) } else { category_color(crate::architecture::talk::Category::Todo) };
        let until = if done { t("arch.task_is_done", "done").to_string() } else if late { fill("arch.late", "late: {when}", &[("when", &until)]) } else { until };
        let about = format!("{until}  ·  {whose}  ·  {}", x.about);
        let on = self.architecture.comments.chosen.as_ref() == Some(&x.id);
        let r = row(ui, if done { "M3 10.5 L8 15.5 L17 5" } else { TASK }, ink, text, &about, on, false);
        if r.double_clicked() { Some(true) } else { r.clicked().then_some(false) }
    }

    /// The open ones about an object, at its side.
    pub(super) fn tasks_of(&mut self, ui: &mut Ui, object: &str) {
        let l: Vec<Thread> = self.tasks().into_iter().filter(|x| x.resolved.is_none() && x.anchor.object.as_deref() == Some(object)).cloned().collect();
        if l.is_empty() {
            return;
        }
        head(ui, &fill("arch.tasks_n", "Tasks ({n})", &[("n", &l.len().to_string())]));
        let mut to = None;
        for x in l.iter().take(5) {
            let text = x.messages.first().map(|m| with_names(&m.text, |u| x.people.get(u).cloned())).unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" ");
            if self.task_row(ui, x, &text).is_some() {
                to = Some(x.id.clone());
            }
        }
        if l.len() > 5 && ui.button(t("arch.all_tasks_of", "All tasks about it")).clicked() {
            self.turn_to(Page::Comments);
            self.architecture.comments.tab = super::comments::Tab::Tasks;
            self.architecture.tasks = TaskList { whose: Whose::All, object: Some(object.into()), ..Default::default() };
        }
        if let Some(id) = to {
            self.show_thread(&ui.ctx().clone(), &id);
        }
    }
}

/// A day that's typed, or chosen from the next ones. Gives it once it's another one that can be: nothing within is none at all.
pub(super) fn day_field(ui: &mut Ui, salt: &str, now: Option<&str>) -> Option<Option<String>> {
    let key = egui::Id::unique(("day", salt));
    let mut text: String = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| now.unwrap_or_default().to_string());
    let label = t("arch.until_day", "Until when, as in 2027-01-31");
    // what can't be a day stays there, and says so
    let odd = !text.trim().is_empty() && day(&text).is_none();
    let mut edit = egui::TextEdit::singleline(&mut text);
    if odd {
        edit = edit.text_color(bad(ui));
    }
    let e = ui.add(edit.id(key.with("field")).desired_width(92.0).hint_text(t("arch.task_until", "until…")).margin(egui::Margin::symmetric(6, 4)));
    e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, label));
    let mut out = None;
    let b = icon_button(ui, icons::DOWN, t("arch.next_days", "One of the next days"), false, true, 22.0, "");
    egui::Popup::menu(&b).show(|ui| {
        ui.set_width(170.0);
        for (days, name) in [(0, t("arch.due_today", "today")), (1, t("arch.due_tomorrow", "tomorrow")), (7, t("arch.in_a_week", "in a week")), (14, t("arch.in_two_weeks", "in two weeks")), (30, t("arch.in_a_month", "in 30 days"))] {
            let d = (crate::architecture::now() + chrono::TimeDelta::days(days)).format("%Y-%m-%d").to_string();
            if crate::ui::item(ui, name, &d) {
                out = Some(Some(d));
            }
        }
        if now.is_some() && crate::ui::item(ui, t("arch.no_day_menu", "No day"), "") {
            out = Some(None);
        }
    });
    if out.is_some() {
        ui.data_mut(|d| d.remove::<String>(key));
        return out;
    }
    if e.has_focus() {
        ui.data_mut(|d| d.insert_temp(key, text));
        return None;
    }
    if !e.lost_focus() {
        return None;
    }
    let typed = text.trim();
    let fits = if typed.is_empty() { Some(None) } else { day(typed).map(Some) };
    match fits {
        Some(d) => {
            ui.data_mut(|x| x.remove::<String>(key));
            (d.as_deref() != now).then_some(d)
        }
        None => {
            ui.data_mut(|d| d.insert_temp(key, text));
            None
        }
    }
}
