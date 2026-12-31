//! The first page of a landscape: what's pinned, what was opened and changed last, and what's used most.

use super::diagrams::Wanted;
use super::inspector::{parent_name, pick};
use super::{App, Page};
use crate::architecture::score::About;
use crate::architecture::{Day, Diagram, Id, Range, Tally, Usage, amounts};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::ui::{accent, icon_button};
use egui::{Color32, FontId, Rect, RichText, Sense, Ui, pos2, vec2};
use std::collections::BTreeMap;
use std::sync::Arc;
use web_time::Instant;

/// What this user did with all projects, by their ids.
#[derive(Default)]
pub struct Local {
    pub(crate) projects: BTreeMap<Id, Usage>,
    pub(super) range: Range,
}

/// Today, where the user is.
pub fn today() -> Day {
    use chrono::Datelike;
    // the first of January 1970 is day 719163 there
    (chrono::Local::now().date_naive().num_days_from_ce() - 719_163) as Day
}

fn file(dir: &std::path::Path) -> std::path::PathBuf {
    dir.join("projects.json")
}

impl Local {
    /// What's known of a project.
    pub fn of(&self, project: &str) -> Usage {
        self.projects.get(project).cloned().unwrap_or_default()
    }

    pub(crate) fn read(dir: Option<&std::path::Path>) -> Local {
        let text = dir.and_then(|d| std::fs::read_to_string(file(d)).ok());
        Local { projects: text.and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default(), range: Range::default() }
    }
}

impl App {
    pub(super) fn usage(&self) -> Usage {
        let id = self.session().map(|s| s.project().id.clone()).unwrap_or_default();
        self.architecture.local.projects.get(&id).cloned().unwrap_or_default()
    }

    fn with_usage(&mut self, f: impl FnOnce(&mut Usage)) {
        let Some(id) = self.session().map(|s| s.project().id.clone()) else { return };
        self.with_usage_of(id, f);
    }

    /// The same for a project that needn't be in front.
    pub(super) fn with_usage_of(&mut self, id: Id, f: impl FnOnce(&mut Usage)) {
        f(self.architecture.local.projects.entry(id).or_default());
        if let Some(d) = self.data_folder()
            && let Ok(text) = serde_json::to_vec(&self.architecture.local.projects)
            && let Err(e) = crate::app::write_file(&file(&d), &text)
        {
            eprintln!("couldn't write what was opened: {e}");
        }
    }

    /// Notes that something was opened. That's nothing that's done to the project.
    pub(super) fn note_opened(&mut self, id: &str) {
        self.tell_opened(id);
        self.with_usage(|u| u.opened.add(id, today(), crate::model::now_ms()));
    }

    pub(super) fn note_changed(&mut self, ids: &[Id]) {
        if !ids.is_empty() {
            self.with_usage(|u| ids.iter().for_each(|id| u.changed.add(id, today(), crate::model::now_ms())));
        }
    }

    pub fn is_pinned(&self, id: &str) -> bool {
        self.pins().iter().any(|p| p == id)
    }

    /// What's pinned: for everybody on a server, and in a file for whoever uses this computer.
    pub fn pins(&self) -> Vec<Id> {
        self.shared().and_then(|x| x.pins.clone()).unwrap_or_else(|| self.usage().pins)
    }

    /// Whether whoever is here can say what's pinned.
    pub(super) fn may_pin(&self) -> bool {
        self.shared().is_none_or(|x| x.pins.is_none() || x.info.may("change"))
    }

    pub fn toggle_pin(&mut self, id: &str) {
        if self.shared().is_some_and(|x| x.pins.is_some()) {
            return self.pin_for_all(id, None, self.is_pinned(id));
        }
        self.with_usage(|u| u.toggle_pin(id));
    }

    fn move_pin(&mut self, id: &str, before: Option<&str>) {
        if self.shared().is_some_and(|x| x.pins.is_some()) {
            return self.pin_for_all(id, before, false);
        }
        self.with_usage(|u| u.move_pin(id, before));
    }

    pub(super) fn overview_page(&mut self, ui: &mut Ui) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let g = self.session().map(|s| s.graph().clone()).unwrap_or_default();
        let domain = self.chosen_domain();
        let fits = |d: &Diagram| domain.as_ref().is_none_or(|w| m.objects.get(&d.scope).is_some_and(|o| o.domain == *w));
        // flows are where their diagram is
        let find = |id: &Id| {
            let f = m.flows.get(id);
            let d = m.diagrams.get(f.map_or(id, |f| &f.diagram)).filter(|d| fits(d))?;
            let place = m.objects.get(&d.scope).map(|o| parent_name(&m, o)).unwrap_or_else(|| m.scope_name(&d.scope));
            Some(match f {
                Some(f) => Item { id: id.clone(), name: f.name.clone(), place: format!("{place} / {}", d.name), flow: true },
                None => Item { id: id.clone(), name: d.name.clone(), place, flow: false },
            })
        };
        let (u, pinned) = (self.usage(), self.pins());
        let started = Instant::now();
        let mut wanted = None;
        let mut open: Option<Id> = None;
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            self.offer_import(ui);
            if !m.landscape.description.is_empty() {
                ui.label(visual(&m.landscape.description));
                ui.add_space(6.0);
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                ui.scope(|ui| {
                    ui.set_max_width(190.0);
                    self.domain_pick(ui, "domain of the overview");
                });
                let [o, c, d] = amounts(&m, domain.as_deref()).map(|n| n.to_string());
                let en = "Objects: {objects}   Connections: {connections}   Diagrams: {diagrams}";
                ui.label(RichText::new(fill("arch.amounts", en, &[("objects", &o), ("connections", &c), ("diagrams", &d)])).weak());
                self.scores_line(ui, &domain.clone().map_or(About::All, About::Domain));
            });
            self.waiting_line(ui);
            ui.add_space(8.0);
            // the diagrams of all of it, which belong to no domain
            if domain.is_none() {
                let whole: Vec<Arc<Diagram>> = g.diagrams(&m.landscape.id).iter().filter_map(|d| m.diagrams.get(d)).cloned().collect();
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("arch.whole_landscape", "The whole landscape")).size(15.0).strong());
                    if !self.view && icon_button(ui, icons::PLUS, t("arch.new_landscape_diagram", "New landscape diagram"), false, true, 24.0, "").clicked() {
                        self.ask_landscape_diagram();
                    }
                });
                if whole.is_empty() {
                    let about = t("arch.no_landscape_diagram", "A landscape diagram has the people and systems of all domains, and what's between them.");
                    ui.label(RichText::new(about).size(13.0).weak());
                    if !self.view && ui.button(t("arch.first_landscape_diagram", "Make a landscape diagram")).clicked() {
                        self.ask_landscape_diagram();
                    }
                }
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
                    for d in &whole {
                        if let Some(w) = self.diagram_card(ui, &m, d, false, false, &started) {
                            wanted = Some(w);
                        }
                    }
                });
                ui.add_space(8.0);
            }
            let for_all = self.shared().is_some_and(|x| x.pins.is_some());
            ui.horizontal(|ui| {
                ui.label(RichText::new(t("arch.pinned", "Pinned")).size(15.0).strong());
                if for_all {
                    ui.label(RichText::new(t("arch.pinned_for_all", "For everybody here")).size(12.0).weak());
                }
            });
            let pins: Vec<Arc<Diagram>> = pinned.iter().filter_map(|p| m.diagrams.get(p)).filter(|d| fits(d)).cloned().collect();
            if pins.is_empty() && !pinned.iter().any(|p| m.flows.contains_key(p)) {
                let about = t("arch.no_pins", "Pin the diagrams you often need with the star on their card, and flows in their list.");
                ui.label(RichText::new(about).size(13.0).weak());
            }
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
                for d in &pins {
                    if let Some(w) = self.diagram_card(ui, &m, d, false, self.may_pin(), &started) {
                        wanted = Some(w);
                    }
                }
            });
            let flows: Vec<(Item, String)> = pinned.iter().filter(|p| m.flows.contains_key(*p)).filter_map(|p| Some((find(p)?, steps_text(&m.flows[p])))).collect();
            if !flows.is_empty() {
                ui.add_space(4.0);
                self.lines_of(ui, t("arch.pinned", "Pinned"), &flows, &mut open);
            }
            ui.add_space(10.0);
            let width = (ui.available_width() - 20.0) / 2.0;
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 20.0;
                for (title, tally) in [(t("arch.last_opened", "Opened last"), &u.opened), (t("arch.last_changed", "Changed last"), &u.changed)] {
                    ui.vertical(|ui| {
                        ui.set_width(width);
                        ui.label(RichText::new(title).size(15.0).strong());
                        let l: Vec<(Item, String)> = tally.last().iter().filter_map(|(id, at)| Some((find(id)?, ago(*at)))).take(6).collect();
                        self.lines_of(ui, title, &l, &mut open);
                    });
                }
            });
            ui.add_space(10.0);
            let all = self.everybody_in(self.architecture.local.range);
            ui.horizontal(|ui| {
                ui.label(RichText::new(t("arch.most_used", "Used most")).size(15.0).strong());
                ui.scope(|ui| {
                    ui.set_max_width(170.0);
                    if let Some(r) = pick(ui, "range", t("arch.time", "Time"), &self.architecture.local.range.clone(), &ranges()) {
                        self.architecture.local.range = r;
                    }
                });
                if self.shared().is_some() {
                    let who = if all.is_some() { t("arch.by_everybody", "By everybody") } else { t("arch.by_you", "Only by you, as the server didn't say yet") };
                    ui.label(RichText::new(who).size(12.0).weak());
                }
            });
            let (range, now) = (self.architecture.local.range, today());
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 20.0;
                let top = |tally: &Tally, one: &'static str, key: &'static str| -> Vec<(Item, String)> {
                    let l = tally.top(range, now).into_iter().filter_map(|(id, n)| Some((find(&id)?, fill(key, one, &[("count", &n.to_string())]))));
                    l.take(6).collect()
                };
                // with how many people that was, where it's known of everybody
                let of_all = |changed: bool, one: &'static str, key: &'static str| -> Option<Vec<(Item, String)>> {
                    let mut l: Vec<_> = all.as_ref()?.iter().map(|(id, u)| (id, if changed { (u.often.changed, u.changed_by) } else { (u.often.opened, u.viewers) })).filter(|x| x.1.0 > 0).collect();
                    l.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
                    let l = l.into_iter().filter_map(|(id, (n, people))| {
                        let times = fill(key, one, &[("count", &n.to_string())]);
                        let about = if people > 1 { fill("arch.times_by", "{times}, by {n} people", &[("times", &times), ("n", &people.to_string())]) } else { times };
                        Some((find(id)?, about))
                    });
                    Some(l.take(6).collect())
                };
                for (title, l) in [
                    (t("arch.most_opened", "Opened"), of_all(false, "Opened: {count}", "arch.opened_times").unwrap_or_else(|| top(&u.opened, "Opened: {count}", "arch.opened_times"))),
                    (t("arch.most_changed", "Changed"), of_all(true, "Changed: {count}", "arch.changed_times").unwrap_or_else(|| top(&u.changed, "Changed: {count}", "arch.changed_times"))),
                ] {
                    ui.vertical(|ui| {
                        ui.set_width(width);
                        ui.label(RichText::new(title).size(13.0));
                        self.lines_of(ui, title, &l, &mut open);
                    });
                }
            });
        });
        if ui.input(|i| !i.pointer.any_down()) {
            self.architecture.diagrams.held = None;
        }
        match (wanted, open) {
            (Some(Wanted::Before(id, before)), _) => self.move_pin(&id, Some(&before)),
            (Some(Wanted::Shift(id, forward)), _) if pinned.contains(&id) => {
                let at = pinned.iter().position(|p| *p == id).unwrap_or(0);
                let before = if forward { at.checked_sub(1) } else { Some(at + 2) }.and_then(|i| pinned.get(i)).cloned();
                if !forward || before.is_some() {
                    self.move_pin(&id, before.as_deref());
                }
            }
            (Some(w), _) => self.do_with_diagrams(&m, &g, w),
            (None, Some(id)) if m.flows.contains_key(&id) => self.show_flow(&id, None),
            (None, Some(d)) => self.show_diagram(&d),
            _ => {}
        }
    }

    fn lines_of(&mut self, ui: &mut Ui, list: &str, all: &[(Item, String)], open: &mut Option<Id>) {
        if all.is_empty() {
            ui.label(RichText::new(t("arch.nothing_yet", "Nothing yet")).size(13.0).weak());
        }
        ui.spacing_mut().item_spacing.y = 2.0;
        for (d, about) in all {
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{list}: {}, {about}", d.name)));
            let v = ui.visuals().clone();
            if resp.hovered() {
                ui.painter().rect_filled(r, 6.0, v.widgets.inactive.bg_fill);
            }
            icons::paint(ui.painter(), Rect::from_center_size(pos2(r.left() + 16.0, r.center().y), vec2(16.0, 16.0)), if d.flow { super::flows::FLOWS } else { icons::DIAGRAM }, accent(v.dark_mode), 1.2);
            let line = |s: String, size: f32, color: Color32, width: f32| {
                let mut job = egui::text::LayoutJob::simple_singleline(s, FontId::proportional(size), color);
                job.wrap = egui::text::TextWrapping::truncate_at_width(width);
                ui.painter().layout_job(job)
            };
            ui.painter().galley(pos2(r.left() + 32.0, r.top() + 3.0), line(visual(&d.name), 13.0, v.text_color(), r.width() - 190.0), v.text_color());
            let weak = v.weak_text_color();
            ui.painter().galley(pos2(r.left() + 32.0, r.top() + 20.0), line(visual(&d.place), 11.0, weak, r.width() - 190.0), weak);
            let g = line(about.clone(), 12.0, weak, 140.0);
            ui.painter().galley(pos2(r.right() - 10.0 - g.size().x, r.center().y - g.size().y / 2.0), g, weak);
            if resp.clicked() {
                *open = Some(d.id.clone());
            }
        }
    }

    /// The star on a card.
    pub(super) fn pin_button(&mut self, ui: &mut Ui, id: &str, name: &str) {
        let on = self.is_pinned(id);
        if !self.may_pin() {
            if on {
                // it's only told
                let (r, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
                let label = fill("arch.is_pinned", "{name} is pinned", &[("name", name)]);
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &label));
                icons::paint(ui.painter(), r.shrink(4.0), icons::STAR_FULL, ui.visuals().text_color(), 1.2);
            }
            return;
        }
        let label = if on { fill("arch.unpin", "Unpin {name}", &[("name", name)]) } else { fill("arch.pin", "Pin {name}", &[("name", name)]) };
        if icon_button(ui, if on { icons::STAR_FULL } else { icons::STAR }, &label, false, true, 24.0, "").clicked() {
            self.toggle_pin(id);
        }
    }

    /// Opens the first page of the landscape.
    pub fn show_overview(&mut self) {
        self.turn_to(Page::Overview);
    }
}

/// A diagram or a flow in a list.
struct Item {
    id: Id,
    name: String,
    place: String,
    flow: bool,
}

fn steps_text(f: &crate::architecture::Flow) -> String {
    match crate::architecture::flows::all(&f.steps).len() {
        1 => t("arch.one_step", "1 step").into(),
        n => fill("arch.n_steps", "{n} steps", &[("n", &n.to_string())]),
    }
}

pub(super) fn ranges() -> [(Range, String); 5] {
    [
        (Range::Today, t("arch.today", "Today").into()),
        (Range::Yesterday, t("arch.yesterday", "Yesterday").into()),
        (Range::Week, t("arch.week", "The last 7 days").into()),
        (Range::Month, t("arch.month", "The last 30 days").into()),
        (Range::All, t("arch.all_time", "All the time").into()),
    ]
}

pub(super) fn ago(at: i64) -> String {
    let then = std::time::UNIX_EPOCH + std::time::Duration::from_millis(at.max(0) as u64);
    crate::home::day(then)
}
