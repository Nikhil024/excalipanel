//! A question about what's remembered. What comes closest by its words is there at once and needs nobody. If somebody set an AI service up, it can
//! put these together to an answer, with what would be sent shown first and a source for each statement.

use super::memory::{LOOK, kind_color, kind_icon_of};
use super::{App, ArchitectureDialog};
use crate::ai::{self, Question, Said};
use crate::app::{Dialog, Page as Preferences};
use crate::architecture::memory::{self, Memory, Now};
use crate::architecture::memory_asked::{self, Answered, MOST_QUESTION, Sent};
use crate::architecture::{Graph, Id, Model};
use crate::icons;
use crate::lang::{fill, fill_plain, plain, t, visual};
use crate::model::now_ms;
use crate::ui::{accent, bad, first_button, wrapped};
use egui::{RichText, ScrollArea, Sense, Ui, vec2};
use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::mpsc::Receiver;

const WIDTH: f32 = 640.0;
/// How many are listed for a question.
const MOST: usize = 12;

/// A question to a service, from its preview to what came of it.
pub struct Answering {
    project: u64,
    pub question: String,
    /// What's sent, for these memories and with these domains left out.
    made: Option<(Arc<Vec<Memory>>, BTreeSet<Id>, Sent)>,
    waiting: Option<Receiver<Result<String, String>>>,
    pub answer: Option<Answered>,
    pub problem: Option<String>,
}

impl App {
    pub(super) fn memory_question(&mut self, ui: &mut Ui, m: &Model, of: &(Arc<Vec<Memory>>, Arc<Graph>)) {
        let wide = ui.available_width().min(820.0);
        ui.set_max_width(wide);
        let mut ask = false;
        ui.horizontal(|ui| {
            let label = t("arch.mem_question", "What do you want to know?");
            let e = egui::TextEdit::singleline(&mut self.architecture.memory.question).desired_width((wide - 120.0).max(160.0)).hint_text(label).char_limit(MOST_QUESTION).font(egui::FontId::proportional(15.0)).margin(egui::Margin::symmetric(10, 7));
            let e = ui.add(e);
            e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, label));
            ask |= e.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            ask |= first_button(ui, t("arch.mem_ask", "Ask"), vec2(90.0, 32.0)).clicked();
        });
        let q = self.architecture.memory.question.trim().to_string();
        let known = self.known_memories(of);
        let old = self.architecture.memory.found.as_ref().is_some_and(|f| !(Arc::ptr_eq(&f.0.0, &of.0) && Arc::ptr_eq(&f.0.1, &of.1)));
        // one that was asked is asked again if something changed, and a new one when somebody wants that
        let again = self.architecture.memory.found.as_ref().filter(|_| old).map(|f| f.1.clone());
        if let Some(q) = ask.then(|| q.clone()).or(again).filter(|q| !q.is_empty()) {
            let l = memory::recall(m, &Now::new(m, &of.1), &of.0, &q, None, now_ms(), MOST);
            self.architecture.memory.found = Some((of.clone(), q, l));
        }
        let Some((_, asked, found)) = self.architecture.memory.found.clone() else {
            ui.add_space(10.0);
            wrapped(ui, t("arch.mem_ask_about", "It finds what comes closest by its words, on this computer. It doesn't know what words mean, so try another one if there's nothing."), |x| x.weak());
            return;
        };
        ui.add_space(6.0);
        if found.is_empty() {
            ui.label(RichText::new(t("arch.mem_nothing_found", "Nothing that's remembered has to do with that")).size(15.0));
            wrapped(ui, t("arch.mem_nothing_about", "None of the words are in any of them. Try others, or note it once you know."), |x| x.weak());
            return;
        }
        ui.horizontal(|ui| {
            ui.label(RichText::new(fill("arch.mem_closest", "What comes closest to “{question}”", &[("question", &asked)])).size(13.0).weak());
        });
        if self.prefs.architecture_ai.on && ui.button(t("arch.mem_answer", "Have it answered by AI…")).clicked() {
            let project = self.arch.as_ref().map_or(0, |v| v.project);
            self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Answer(Box::new(Answering { project, question: asked.clone(), made: None, waiting: None, answer: None, problem: None }))));
        }
        ui.add_space(4.0);
        let mut go = None;
        ScrollArea::vertical().id_salt("found memories").auto_shrink(false).show(ui, |ui| {
            for (n, f) in found.iter().enumerate() {
                let Some(r) = of.0.get(f.at) else { continue };
                if self.source(ui, m, n + 1, r, known.look.get(f.at).is_some_and(|l| l.is_needed())) {
                    go = Some(r.id.clone());
                }
            }
        });
        if let Some(id) = go {
            let found = self.architecture.memory.found.take();
            let question = self.architecture.memory.question.clone();
            self.show_memory(&id);
            // to come back to
            (self.architecture.memory.found, self.architecture.memory.question) = (found, question);
        }
    }

    /// One that something is known from, with its number. Gives whether it was clicked.
    fn source(&self, ui: &mut Ui, m: &Model, n: usize, r: &Memory, look: bool) -> bool {
        let dark = self.prefs.dark;
        let back = ui.painter().add(egui::Shape::Noop);
        let shown = ui.scope(|ui| {
            ui.set_width(ui.available_width() - 10.0);
            ui.add_space(5.0);
            ui.horizontal(|ui| {
                ui.add_space(6.0);
                ui.label(RichText::new(format!("{n}")).strong().color(accent(dark)));
                let (at, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                icons::paint(ui.painter(), at, kind_icon_of(r.kind), super::knowledge::shade(kind_color(r.kind), dark), 1.4);
                ui.add(egui::Label::new(RichText::new(visual(&r.title)).strong()).wrap().selectable(false));
            });
            ui.horizontal(|ui| {
                ui.add_space(44.0);
                ui.vertical(|ui| {
                    let text = crate::architecture::markdown::plain(&memory::as_text(m, &r.text)).split_whitespace().collect::<Vec<_>>().join(" ");
                    let short: String = text.chars().take(260).collect();
                    if !short.is_empty() {
                        ui.add(egui::Label::new(RichText::new(visual(&if short.len() < text.len() { short + "…" } else { short })).size(13.0)).wrap().selectable(false));
                    }
                    let about = if r.about.is_empty() { t("arch.mem_about_all", "All of the landscape").to_string() } else { r.about.iter().take(5).map(|s| memory::called(m, s)).collect::<Vec<_>>().join(", ") };
                    let when = fill("arch.mem_confirmed_when", "confirmed {when}", &[("when", &super::overview::ago(r.confirmed))]);
                    let who = if r.author.is_empty() { String::new() } else { format!(" · {}", r.author) };
                    ui.horizontal_wrapped(|ui| {
                        ui.add(egui::Label::new(RichText::new(visual(&format!("{about} · {when}{who}"))).size(11.5).weak()).selectable(false));
                        if look {
                            ui.add(egui::Label::new(RichText::new(t("arch.mem_sign_look", "To be looked at again")).size(11.5).color(super::knowledge::shade(LOOK, dark))).selectable(false));
                        }
                    });
                });
            });
            ui.add_space(5.0);
        });
        let resp = ui.interact(shown.response.rect, ui.scope_id().with(("source", n)), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{n}. {}", r.title)));
        if resp.hovered() || resp.has_focus() {
            ui.painter().set(back, egui::Shape::rect_filled(shown.response.rect, 6.0, ui.visuals().widgets.inactive.bg_fill));
        }
        resp.clicked()
    }

    /// Returns whether it stays open.
    pub(super) fn answer_dialog(&mut self, ui: &mut Ui, a: &mut Answering) -> bool {
        ui.set_width(WIDTH);
        ui.heading(t("arch.mem_answer_title", "An answer from what's remembered"));
        if self.arch.as_ref().map(|v| v.project) != Some(a.project) || !self.prefs.architecture_ai.on {
            return false;
        }
        let (Some(m), Some(of)) = (self.session().map(|s| s.model().clone()), self.memories_from()) else { return false };
        if let Some(r) = a.waiting.as_ref().and_then(|r| r.try_recv().ok()) {
            a.waiting = None;
            match (r, &a.made) {
                (Ok(s), Some((_, _, sent))) => match memory_asked::read(sent, &s) {
                    Some(x) => a.answer = Some(x),
                    None => a.problem = Some(plain("arch.useless_answer", "The answer can't be used. Try again, or choose another model.").to_string()),
                },
                (Err(e), _) => a.problem = Some(e),
                _ => {}
            }
        }
        if a.answer.is_some() {
            return self.answer_told(ui, &m, a);
        }
        let withheld = self.session().map(|s| self.prefs.architecture_ai.withheld(&s.project().id)).unwrap_or_default();
        if a.waiting.is_none() && a.made.as_ref().is_none_or(|x| !Arc::ptr_eq(&x.0, &of.0) || x.1 != withheld) {
            let now = Now::new(&m, &of.1);
            let found: Vec<usize> = memory::recall(&m, &now, &of.0, &a.question, None, now_ms(), 2 * memory_asked::MOST_SENT).iter().map(|r| r.at).collect();
            a.made = Some((of.0.clone(), withheld.clone(), memory_asked::sent(&m, &now, &of.0, &found, &a.question, &withheld, now_ms())));
        }
        let Some((_, _, sent)) = &a.made else { return false };
        let access = self.prefs.architecture_ai.access(&self.prefs.ai).and_then(|x| self.ai_may(a.project, Some(&x.model)).map(|()| x));
        let (waiting, nothing) = (a.waiting.is_some(), sent.sources.is_empty());
        if let Ok(to) = &access {
            let who = if self.prefs.architecture_ai.local { t("arch.this_computer", "a model on this computer") } else { to.service.name() };
            let s = fill_plain("arch.goes_to", "This goes to {service} at {address}, model {model}, and nothing else:", &[("service", who), ("address", &to.address), ("model", &to.model)]);
            wrapped(ui, &s, |t| t);
        }
        egui::Frame::new().fill(ui.visuals().extreme_bg_color).corner_radius(6).inner_margin(8).show(ui, |ui| {
            ui.set_width(WIDTH - 16.0);
            let told = |ui: &mut Ui, s: &str| ui.add(egui::Label::new(RichText::new(visual(s)).monospace().size(11.5)).selectable(true).wrap());
            ScrollArea::vertical().id_salt("goes out").max_height(300.0).auto_shrink([false, true]).show(ui, |ui| {
                told(ui, &sent.text);
                egui::CollapsingHeader::new(RichText::new(t("arch.what_its_told", "What it's told to do")).size(12.0)).id_salt("told").show(ui, |ui| told(ui, &memory_asked::system()));
            });
        });
        wrapped(ui, plain("arch.redacted", "Mail addresses, paths on this computer and links with a key were taken out. Look through the rest: names can be private too."), |t| t.size(12.0).weak());
        if sent.withheld > 0 {
            let s = fill_plain("arch.mem_withheld", "{n} are about domains that are left out, and stay here", &[("n", &sent.withheld.to_string())]);
            wrapped(ui, &s, |t| t.size(12.0).weak());
        }
        if let Some(e) = access.as_ref().err().or(a.problem.as_ref()).filter(|_| !waiting) {
            let red = bad(ui);
            wrapped(ui, e, |t| t.color(red));
        }
        ui.add_space(6.0);
        let mut keep = true;
        let question = Question { system: memory_asked::system(), said: vec![Said { by_user: true, text: sent.text.clone() }], picture: None };
        ui.horizontal(|ui| {
            if waiting {
                ui.spinner();
                ui.label(t("arch.waiting", "Waiting for the answer…"));
            } else {
                let label = if a.problem.is_some() { t("chat.retry", "Retry") } else { t("arch.send", "Send") };
                if ui.add_enabled_ui(access.is_ok() && !nothing, |ui| first_button(ui, label, vec2(100.0, 28.0)).clicked()).inner
                    && let Ok(to) = access.clone()
                {
                    a.problem = None;
                    // a server is asked once more, right before anything goes out
                    let there = self.shared().map(|x| (x.account.clone(), x.landscape.clone()));
                    a.waiting = Some(crate::shared::asking(ui.ctx(), move || async move {
                        if let Some((account, landscape)) = there {
                            super::sharing::ask_whether_ai_may(&account, &landscape, &to.model).await?;
                        }
                        ai::asked(&to, &question).await
                    }));
                }
                if access.is_err() && ui.button(t("labels.preferences", "Preferences")).clicked() {
                    self.open_preferences(&ui.ctx().clone(), Preferences::Ai);
                    keep = false;
                }
            }
            keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
        });
        keep
    }

    fn answer_told(&mut self, ui: &mut Ui, m: &Model, a: &Answering) -> bool {
        let (Some(x), Some((all, _, sent))) = (&a.answer, &a.made) else { return false };
        wrapped(ui, &visual(&a.question), |t| t.size(15.0).strong());
        let mut go = None;
        if x.statements.is_empty() {
            ui.add_space(6.0);
            wrapped(ui, t("arch.mem_no_answer", "What's remembered doesn't answer that."), |t| t);
        } else {
            wrapped(ui, plain("arch.mem_answered_about", "An AI wrote this from the memories below. They're what others noted, and can be wrong or old."), |t| t.size(12.0).weak());
        }
        ScrollArea::vertical().max_height(430.0).auto_shrink([false, true]).show(ui, |ui| {
            for (text, from) in &x.statements {
                ui.add_space(4.0);
                let numbers: Vec<String> = from.iter().map(|n| n.to_string()).collect();
                wrapped(ui, &format!("{} [{}]", visual(text), numbers.join(", ")), |t| t);
            }
            ui.add_space(8.0);
            ui.label(RichText::new(t("arch.mem_sources", "Sources")).strong().size(13.0));
            let used: BTreeSet<usize> = x.statements.iter().flat_map(|s| s.1.iter().copied()).collect();
            for (n, i) in sent.sources.iter().enumerate().map(|(n, i)| (n + 1, *i)).filter(|(n, _)| used.is_empty() || used.contains(n)) {
                let Some(r) = all.get(i) else { continue };
                if self.source(ui, m, n, r, false) {
                    go = Some(r.id.clone());
                }
            }
        });
        if x.without > 0 {
            let s = fill_plain("arch.mem_without", "Left out, as it named no source: {n}", &[("n", &x.without.to_string())]);
            wrapped(ui, &s, |t| t.size(12.0).weak());
        }
        ui.add_space(6.0);
        let mut keep = !first_button(ui, t("buttons.close", "Close"), vec2(90.0, 28.0)).clicked();
        if let Some(id) = go {
            self.show_memory(&id);
            keep = false;
        }
        keep
    }
}
