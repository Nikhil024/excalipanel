//! Who works on what just now: the page with the sessions of agents, what of these there is at an object, and a mark on diagrams that can be turned
//! off. A shared landscape has them on its server. Those that work on a file of this computer are only known here, see `work_kept.rs`.

use super::beside::{Then, What};
use super::inspector::head;
use super::knowledge::shade;
use super::objects::{looker, nothing_here};
use super::written::Line;
use super::{App, Page};
use crate::architecture::delivery::called;
use crate::architecture::memory::LINK;
use crate::architecture::work::{self, SILENCE, Work, WorkState};
use crate::architecture::{Id, Kind, Model, ObjectKind, mentions, plain_name};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::now_ms;
use crate::ui::{icon_button, wrapped};
use crate::work_kept;
use egui::{Context, FontId, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};
use serde_json::json;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

/// A machine with two eyes.
pub(super) const AGENT: &str = "M4 7.5 L16 7.5 L16 16.5 L4 16.5 Z M10 7.5 L10 4.5 O10 3.5 1 1 O7.5 11.3 .9 .9 O12.5 11.3 .9 .9 M7.5 14 L12.5 14 M4 10.5 L2 10.5 L2 13.5 L4 13.5 M16 10.5 L18 10.5 L18 13.5 L16 13.5";
const AT_WORK: &str = "#7048e8";

type Stamp = Option<(SystemTime, u64)>;

#[derive(Default)]
pub struct AtWork {
    pub search: String,
    pub chosen: Option<Id>,
    /// Whether diagrams don't say where somebody is at work.
    pub not_on_diagrams: bool,
    /// Those of a file: which project they're of, what tells whether there's something new, and when that's looked at next.
    local: Option<(Id, Stamp, f64, Arc<Vec<Work>>)>,
    /// The marks that were shown in the last frame, for tests.
    pub marked: Vec<(Id, String)>,
}

fn state_word(s: WorkState) -> &'static str {
    match s {
        WorkState::Working => t("arch.w_working", "at work"),
        WorkState::Done => t("arch.w_done", "done"),
        WorkState::GivenUp => t("arch.w_given_up", "given up"),
        WorkState::Silent => t("arch.w_silent", "not heard of"),
    }
}

impl App {
    /// The sessions of a project that's open, whatever is in front.
    pub(crate) fn work_of(&self, i: usize) -> Vec<Work> {
        let p = &self.projects[i];
        match &p.shared {
            Some(x) => x.beside.work.as_ref().map(|w| w.to_vec()).unwrap_or_default(),
            None => self.data_folder().map(|d| work_kept::read(&d, &p.session.project().id)).unwrap_or_default(),
        }
    }

    /// Those of the project in front, if they're known yet.
    pub(super) fn work(&mut self) -> Option<Arc<Vec<Work>>> {
        if self.shared().is_some() {
            let b = self.beside_mut()?;
            if b.work.is_none() && !b.no_memories {
                b.want(What::Work);
            }
            return b.work.clone();
        }
        let (id, now) = (self.session()?.project().id.clone(), self.canvas.time);
        let Some(d) = self.data_folder() else { return Some(Arc::default()) };
        let a = &mut self.architecture.at_work;
        if let Some((of, stamp, next, l)) = &mut a.local
            && *of == id
        {
            if now < *next && *next - now < 3.0 {
                return Some(l.clone());
            }
            *next = now + 2.0;
            let is = work_kept::stamp(&d, &id);
            if is != *stamp {
                (*stamp, *l) = (is, Arc::new(work_kept::read(&d, &id)));
            }
            return Some(l.clone());
        }
        let l = Arc::new(work_kept::read(&d, &id));
        a.local = Some((id.clone(), work_kept::stamp(&d, &id), now + 2.0, l.clone()));
        Some(l)
    }

    pub(super) fn knows_work(&mut self, id: &str) -> bool {
        self.work().is_some_and(|l| l.iter().any(|w| w.id == id))
    }

    pub fn show_work(&mut self, id: &str) {
        self.turn_to(Page::Agents);
        self.architecture.at_work.search.clear();
        self.architecture.at_work.chosen = Some(id.into());
        self.architecture.jump_to_chosen = true;
    }

    /// Ends one for an agent that's gone, so that nobody waits for it.
    fn end_work(&mut self, ctx: &Context, id: &str) {
        if self.shared().is_some() {
            return self.do_beside(ctx, "POST", &format!("/work/{id}/end"), json!({}), Then::Again(What::Work));
        }
        let (Some(d), Some(p)) = (self.data_folder(), self.session().map(|s| s.project().id.clone())) else { return };
        let now = now_ms();
        let done = work_kept::change(&d, &p, now, |l| {
            if let Some(w) = l.iter_mut().find(|w| w.id == id && w.state == WorkState::Working) {
                (w.state, w.ended) = (WorkState::GivenUp, Some(now));
            }
            Ok(())
        });
        self.architecture.at_work.local = None;
        if let Err(e) = done {
            self.tell(e);
        }
    }

    // -------------------------------------------------------------------------- the page

    pub(super) fn agents_page(&mut self, ui: &mut Ui) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        if self.shared().is_some_and(|x| x.beside.there == Some(false) || x.beside.no_memories) {
            ui.label(RichText::new(t("arch.w_old_server", "This server is older and doesn't know who works on what")).weak());
            return;
        }
        let Some(all) = self.work() else {
            ui.label(RichText::new(t("arch.asking", "Asking the server…")).weak());
            return;
        };
        ui.ctx().request_repaint_after(Duration::from_secs(5));
        if all.is_empty() {
            let about = "An AI agent that works on the code can say here what it's about to do. Others see that, and it's told what it has to know. How to set that up is in the guide for AI apps.";
            nothing_here(ui, true, (t("arch.w_none", "No agent has said yet what it does"), t("arch.w_none_about", about)));
            return;
        }
        let now = now_ms();
        ui.horizontal_wrapped(|ui| {
            looker(ui, &mut self.architecture.at_work.search, t("arch.w_search", "Search what agents did..."));
            let n = all.iter().filter(|w| w.is_on(now)).count();
            let text = match n {
                0 => t("arch.w_nobody", "Nobody is at work now").to_string(),
                1 => t("arch.w_one", "1 is at work now").into(),
                n => fill("arch.w_n", "{n} are at work now", &[("n", &n.to_string())]),
            };
            ui.label(RichText::new(text).size(13.0));
            if self.shared().is_none() {
                ui.label(RichText::new(t("arch.w_here", "Only those on this computer are known here")).size(12.0).weak());
            }
        });
        ui.add_space(4.0);
        self.list_and_page(ui, 400.0, |a, ui| a.work_list(ui, &m, &all, now), |a, ui| a.about_work(ui, &m, &all, now));
    }

    fn work_list(&mut self, ui: &mut Ui, m: &Model, all: &[Work], now: i64) {
        let wanted = plain_name(&self.architecture.at_work.search);
        let words: Vec<&str> = wanted.split_whitespace().collect();
        let mut some: Vec<Work> = all.iter().filter(|w| words.is_empty() || {
            let names: Vec<String> = w.objects.iter().map(|o| called(m, o)).collect();
            let text = plain_name(&format!("{} {} {} {} {} {}", w.task, w.agent, w.by, w.summary, names.join(" "), w.left.join(" ")));
            words.iter().all(|x| text.contains(x))
        }).map(|w| w.clone().by_now(now)).collect();
        // those at work are above all others
        some.sort_by_key(|w| (w.state != WorkState::Working, std::cmp::Reverse(w.ended.unwrap_or(w.begun)), w.id.clone()));
        if some.is_empty() {
            if nothing_here(ui, false, ("", "")) {
                self.architecture.at_work.search.clear();
            }
            return;
        }
        let rows: Vec<Line> = some.iter().map(|w| {
            let names = w.objects.iter().take(3).map(|o| called(m, o)).collect::<Vec<_>>().join(", ");
            let when = match w.state {
                WorkState::Working => fill("arch.w_heard", "heard of {n} min ago", &[("n", &(now.saturating_sub(w.beat).max(0) / 60_000).to_string())]),
                _ => super::history::when(w.ended.unwrap_or(w.begun)),
            };
            Line {
                id: w.id.clone(), icon: AGENT, name: w.task.split_whitespace().collect::<Vec<_>>().join(" "),
                about: [w.agent.clone(), when, names].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · "),
                word: if w.alone && w.state == WorkState::Working { t("arch.w_alone", "alone").into() } else { state_word(w.state).into() },
            }
        }).collect();
        if let Some(id) = self.line_list(ui, "agents", &rows, self.architecture.at_work.chosen.clone().as_ref()) {
            self.architecture.at_work.chosen = Some(id);
        }
    }

    fn about_work(&mut self, ui: &mut Ui, m: &Model, all: &Arc<Vec<Work>>, now: i64) {
        let chosen = self.architecture.at_work.chosen.clone();
        let Some(w) = chosen.and_then(|c| all.iter().find(|w| w.id == c)).map(|w| w.clone().by_now(now)) else {
            ui.add_space(30.0);
            ui.label(RichText::new(t("arch.w_choose", "Click one to see what it does, what came of it and what it left to do.")).weak());
            return;
        };
        let on = w.state == WorkState::Working;
        let memories = self.memories().unwrap_or_default();
        let mut go: Option<String> = None;
        let mut proposal = None;
        egui::ScrollArea::vertical().id_salt("session").auto_shrink(false).show(ui, |ui| {
            ui.set_width((ui.available_width() - 14.0).min(760.0));
            ui.horizontal(|ui| {
                let (at, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
                icons::paint(ui.painter(), at, AGENT, if on { shade(AT_WORK, self.prefs.dark) } else { ui.visuals().weak_text_color() }, 1.3);
                let by = if w.by.is_empty() || w.by == w.agent { String::new() } else { format!(" ({})", w.by) };
                ui.label(RichText::new(visual(&format!("{}{by}", w.agent))).size(13.5));
                ui.label(RichText::new(state_word(w.state)).size(13.0).weak());
            });
            ui.add(egui::Label::new(RichText::new(visual(&w.task)).size(18.0)).wrap());
            let times = match (on, w.ended) {
                (true, _) => fill("arch.w_since", "Since {when}, last heard of {n} minutes ago", &[("when", &super::history::when(w.begun)), ("n", &(now.saturating_sub(w.beat).max(0) / 60_000).to_string())]),
                (_, end) => fill("arch.w_from_to", "From {from} until {to}", &[("from", &super::history::when(w.begun)), ("to", &super::history::when(end.unwrap_or(w.beat)))]),
            };
            ui.label(RichText::new(times).size(12.0).weak());
            if w.state == WorkState::Silent {
                wrapped(ui, &fill("arch.w_silent_about", "It ended by itself, as nothing was heard of it for {n} minutes.", &[("n", &(SILENCE / 60_000).to_string())]), |x| x.size(12.5).weak());
            }
            if on && w.alone {
                wrapped(ui, t("arch.w_alone_about", "It asked that no other agent works there meanwhile."), |x| x.size(12.5));
            }
            if !w.summary.is_empty() {
                ui.add_space(6.0);
                let blocks = self.read_text(&w.summary);
                let with = self.attached_to(ui.ctx(), "");
                if let Some(l) = ui.push_id("summary", |ui| super::docs::show_page(ui, &blocks, &with)).inner {
                    go = Some(l);
                }
            }
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            ui.scope(|ui| {
                ui.set_max_width(ui.available_width().min(460.0));
                if !w.left.is_empty() {
                    head(ui, t("arch.w_left", "Left to do"));
                    for l in &w.left {
                        wrapped(ui, &visual(&format!("·  {l}")), |x| x.size(13.5));
                    }
                }
                if !w.objects.is_empty() || !w.files.is_empty() {
                    head(ui, t("arch.w_works_on", "What it works on"));
                }
                for o in &w.objects {
                    let there = m.objects.get(&o.id);
                    let name = if there.is_some() { m.path_of(&o.id) } else { format!("{} ({})", called(m, o), t("arch.is_gone", "gone")) };
                    if Self::way(ui, there.map_or(icons::DELETE, |o| super::shown_icon(m, o)), &visual(&name), there.is_some()) {
                        go = Some(mentions::address(Kind::Object, &o.id));
                    }
                }
                for f in w.files.iter().take(20) {
                    ui.label(RichText::new(visual(f)).monospace().size(12.0));
                }
                if !w.decisions.is_empty() {
                    head(ui, t("arch.decisions", "Decisions"));
                    for d in &w.decisions {
                        let there = m.decisions.contains_key(&d.id);
                        if Self::way(ui, super::decisions::DECISION, &visual(&d.name), there) {
                            go = Some(mentions::address(Kind::Decision, &d.id));
                        }
                    }
                }
                let noted: Vec<(Id, String, Option<crate::architecture::memory::MemoryKind>)> = w.memories.iter().map(|n| { let r = memories.iter().find(|r| r.id == n.id); (n.id.clone(), r.map_or(n.name.clone(), |r| r.title.clone()), r.map(|r| r.kind)) }).collect();
                if !noted.is_empty() {
                    head(ui, t("arch.w_noted", "What it noted"));
                    for (id, name, kind) in &noted {
                        if Self::way(ui, kind.map_or(super::memory::MEMORY, Self::memory_icon), &visual(name), kind.is_some()) {
                            go = Some(format!("{LINK}{id}"));
                        }
                    }
                }
                if let Some(p) = &w.proposal {
                    head(ui, t("arch.w_proposal", "Its proposal"));
                    let there = self.session().is_some_and(|s| s.project().drafts.iter().any(|d| d.id == p.id));
                    if Self::way(ui, super::history::PROPOSAL, &visual(&p.name), there) {
                        proposal = Some(p.id.clone());
                    }
                }
                let may = self.shared().is_none_or(|_| self.may("change"));
                if on && may && !self.view {
                    ui.add_space(8.0);
                    if ui.button(t("arch.w_end", "End it")).on_hover_text(t("arch.w_end_about", "For an agent that's gone. It isn't stopped by that: others only aren't told of it any more")).clicked() {
                        self.end_work(&ui.ctx().clone(), &w.id);
                    }
                }
            });
        });
        if let Some(l) = go {
            self.follow_memory_link(&l);
        }
        if let Some(p) = proposal {
            self.turn_to(Page::Drafts);
            self.architecture.drafts.chosen = Some(p);
        }
    }

    // ------------------------------------------------------------- at the side, and on diagrams

    /// Who's at work on an object, and what those before left there.
    pub(super) fn work_section(&mut self, ui: &mut Ui, id: &str) {
        let (Some(m), Some(all)) = (self.session().map(|s| s.model().clone()), self.work()) else { return };
        if all.is_empty() {
            return;
        }
        let Some(o) = m.objects.get(id).map(|o| m.meant(o).id.clone()) else { return };
        let now = now_ms();
        let (on, over) = (work::at_object(&m, &all, &o, now), work::came_of(&m, &all, &o, 3));
        if on.is_empty() && over.is_empty() {
            return;
        }
        head(ui, t("arch.w_section", "Agents"));
        let mut go = None;
        for i in on.iter().take(5) {
            let w = &all[*i];
            if Self::way(ui, AGENT, &visual(&fill("arch.w_at_it", "{who}: {task}", &[("who", &w.agent), ("task", &w.task)])), true) {
                go = Some(w.id.clone());
            }
        }
        for i in over {
            let w = &all[i];
            let said = if w.summary.is_empty() { &w.task } else { &w.summary };
            let text = crate::architecture::markdown::plain(said).split_whitespace().collect::<Vec<_>>().join(" ");
            let text = format!("{}: {text}", super::overview::ago(w.ended.unwrap_or(w.beat)));
            let text = if w.left.is_empty() { text } else { format!("{text} ({})", fill("arch.w_left_n", "{n} left to do", &[("n", &w.left.len().to_string())])) };
            if Self::way(ui, super::history::CLOCK, &visual(&text), true) {
                go = Some(w.id.clone());
            }
        }
        if let Some(id) = go {
            self.show_work(&id);
        }
    }

    /// Turns the marks on diagrams on and off. It's only there if somebody is at work.
    pub(super) fn work_button(&mut self, ui: &mut Ui) {
        let now = now_ms();
        if self.work().is_none_or(|l| !l.iter().any(|w| w.is_on(now))) {
            return;
        }
        let on = !self.architecture.at_work.not_on_diagrams;
        if icon_button(ui, AGENT, t("arch.w_on_diagram", "Show where agents are at work"), on, true, 28.0, "").clicked() {
            self.architecture.at_work.not_on_diagrams = on;
        }
    }

    /// Says at each object who's at work there. It's a way to look at it: nothing of it is on the diagram itself.
    pub(super) fn show_work_marks(&mut self, ctx: &Context) {
        self.architecture.at_work.marked.clear();
        if self.architecture.at_work.not_on_diagrams || self.is_playing() {
            return;
        }
        let now = now_ms();
        let (Some(d), Some(m), Some(all)) = (self.diagram(), self.session().map(|s| s.model().clone()), self.work()) else { return };
        let on: Vec<&Work> = all.iter().filter(|w| w.is_on(now)).collect();
        if on.is_empty() {
            return;
        }
        // one may begin or fall silent without anybody touching this
        ctx.request_repaint_after(Duration::from_secs(5));
        let zoom = self.canvas.view().1 as f32;
        // smaller than this nobody can read it
        if zoom < 0.3 {
            return;
        }
        let here: HashSet<&Id> = d.placements.values().map(|p| &p.object).collect();
        let size = (12.0 * zoom).clamp(9.0, 15.0);
        let (seen, dark) = (self.canvas.rect, self.prefs.dark);
        let mut marks: Vec<(&crate::architecture::Placement, String, String)> = vec![];
        for p in d.placements.values() {
            let Some(o) = m.objects.get(&p.object).filter(|o| o.kind != ObjectKind::Group).map(|o| m.meant(o).id.clone()) else { continue };
            // what's in it is marked there if it's on the diagram as well
            let is = |x: &Id| *x == o || m.is_within(x, &o) && !here.contains(x) && !m.above(x).iter().take_while(|a| a.id != o).any(|a| here.contains(&a.id));
            let who: Vec<&&Work> = on.iter().filter(|w| w.objects.iter().any(|x| is(&x.id))).collect();
            let Some(first) = who.first() else { continue };
            let name: String = first.agent.chars().take(20).collect();
            let more = if who.len() > 1 { format!(" +{}", who.len() - 1) } else { String::new() };
            let about = who.iter().map(|w| fill("arch.w_at_it", "{who}: {task}", &[("who", &w.agent), ("task", &w.task)])).collect::<Vec<_>>().join("\n");
            marks.push((p, format!("{name}{more}"), about));
        }
        let mut go = None;
        let mut marked = vec![];
        let area = egui::Area::new(egui::Id::unique("who is at work")).order(egui::Order::Background).fixed_pos(seen.min).constrain(false);
        area.show(ctx, |ui| {
            ui.set_clip_rect(seen);
            for (p, name, about) in &marks {
                let corner = self.canvas.to_screen([p.x, p.y + p.height]);
                if !seen.expand(100.0).contains(corner) {
                    continue;
                }
                let v = ui.visuals().clone();
                let g = ui.painter().layout_no_wrap(visual(name), FontId::proportional(size), v.text_color());
                let r = Rect::from_min_size(pos2(corner.x + 4.0, corner.y - 4.0), g.size() + vec2(size * 2.1, 6.0));
                let resp = ui.interact(r, ui.scope_id().with(("at work", &p.id)), Sense::click());
                let object = m.name_of(Kind::Object, &p.object);
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, fill("arch.w_mark", "{object}: {who} is at work", &[("object", &object), ("who", name)])));
                let color = shade(AT_WORK, dark);
                ui.painter().rect(r, 5.0, v.panel_fill, Stroke::new(if resp.hovered() || resp.has_focus() { 2.2 } else { 1.3 }, color), egui::StrokeKind::Inside);
                icons::paint(ui.painter(), Rect::from_center_size(pos2(r.left() + size * 0.95, r.center().y), vec2(size, size) * 1.1), AGENT, color, 1.1);
                ui.painter().galley(pos2(r.left() + size * 1.75, r.top() + 3.0), g, v.text_color());
                marked.push((p.object.clone(), name.clone()));
                if resp.on_hover_text(visual(about)).clicked() {
                    go = on.iter().find(|w| about.starts_with(&fill("arch.w_at_it", "{who}: {task}", &[("who", &w.agent), ("task", &w.task)]))).map(|w| w.id.clone());
                }
            }
        });
        self.architecture.at_work.marked = marked;
        if let Some(id) = go {
            self.show_work(&id);
        }
    }
}
