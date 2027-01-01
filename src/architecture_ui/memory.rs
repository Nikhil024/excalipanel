//! The page with memories: a list, a map and a question, and what's remembered at the side of each object. In a file they're a list beside the
//! model, and a shared landscape has them on its server.

use super::beside::{Then, What};
use super::dialogs::field;
use super::inspector::{Picked, head, pick, search_pick};
use super::knowledge::shade;
use super::objects::{at_right, looker, narrow, nothing_here};
use super::written::Line;
use super::{App, ArchitectureDialog, Page};
use crate::app::Dialog;
use crate::architecture::memory::{self, Alike, Heard, LINK, Leads, Look, Meant, Memory, MemoryKind, Names, Now, Recalled, State, Wanted, called};
use crate::architecture::{Graph, Id, Kind, Model, ObjectKind, Showing, markdown};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::{new_id, now_ms};
use crate::ui::{bad, danger_item, first_button, wrapped};
use egui::{Context, RichText, Ui, vec2};
use serde_json::{Value, json};
use std::sync::Arc;

/// A head with something in it.
pub(super) const MEMORY: &str = "M7 17.5 L7 15 C5.5 15 4.5 14.5 4.5 13 L4.5 11.5 L3 11 L4.7 7.8 C4.9 4.6 7.3 2.5 10.4 2.5 C14 2.5 16.5 5 16.5 8.3 C16.5 11 14.5 12.3 14.5 14 L14.5 17.5 M8.5 8.5 L10.3 10.3 L13 6.5";
const PITFALL: &str = "M10 3 L17.5 16.5 L2.5 16.5 Z M10 8 L10 12 M10 14 L10 14.4";
const CONVENTION: &str = "M4 3 L16 3 L16 17 L4 17 Z M6.5 7.5 L7.7 8.7 L9.7 6.3 M11.5 7.5 L13.7 7.5 M6.5 12.5 L7.7 13.7 L9.7 11.3 M11.5 12.5 L13.7 12.5";
/// What a memory looks like that somebody is to look at.
pub(super) const LOOK: &str = "#e8590c";

pub(super) fn kind_icon_of(k: MemoryKind) -> &'static str {
    match k {
        MemoryKind::Note => icons::NOTE,
        MemoryKind::Convention => CONVENTION,
        MemoryKind::Pitfall => PITFALL,
    }
}

pub(super) fn kind_color(k: MemoryKind) -> &'static str {
    match k {
        MemoryKind::Note => "#2f9e44",
        MemoryKind::Convention => "#1971c2",
        MemoryKind::Pitfall => "#e03131",
    }
}

pub(super) fn memory_word(k: MemoryKind) -> &'static str {
    match k {
        MemoryKind::Note => t("arch.mem_note", "Note"),
        MemoryKind::Convention => t("arch.mem_convention", "Convention"),
        MemoryKind::Pitfall => t("arch.mem_pitfall", "Pitfall"),
    }
}

fn kind_about(k: MemoryKind) -> &'static str {
    match k {
        MemoryKind::Note => t("arch.mem_note_about", "Something that's good to know"),
        MemoryKind::Convention => t("arch.mem_convention_about", "How it's usually done there"),
        MemoryKind::Pitfall => t("arch.mem_pitfall_about", "What goes wrong easily"),
    }
}

/// Why one is to be looked at, in the language of the app.
pub(super) fn look_words(m: &Model, r: &Memory, l: &Look) -> String {
    use memory::Since::*;
    let what = |s: &memory::Since| match s {
        Gone => t("arch.is_gone", "gone"),
        Itself => t("arch.mem_since_itself", "what it is or says of itself"),
        Connections => t("arch.mem_since_connections", "what it's connected with"),
        Code => t("arch.mem_since_code", "where its code is"),
    };
    match l {
        Look::Fine => String::new(),
        Look::Old => t("arch.mem_old", "Nobody said for a year that it's still so").into(),
        Look::Replaced => t("arch.mem_replaced", "A newer one took its place").into(),
        Look::Changed(all) => all.iter().filter_map(|(i, s)| {
            let name = called(m, r.about.get(*i)?);
            Some(if s.contains(&Gone) {
                fill("arch.mem_is_gone", "{name} is gone", &[("name", &name)])
            } else {
                fill("arch.mem_changed", "{name} changed since: {what}", &[("name", &name), ("what", &s.iter().map(what).collect::<Vec<_>>().join(", "))])
            })
        }).collect::<Vec<_>>().join(". "),
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    List,
    Map,
    Ask,
}

type OfFile = ((u64, u64), Arc<Vec<Memory>>);

/// What everything on the page is worked out from. It's the same for as long as these are.
type From = (Arc<Vec<Memory>>, Arc<Graph>);

fn same(a: &From, b: &From) -> bool {
    Arc::ptr_eq(&a.0, &b.0) && Arc::ptr_eq(&a.1, &b.1)
}

/// What's known of all of them: whether each is to be looked at, and what the names in them lead to.
pub(super) struct Known {
    of: From,
    pub look: Vec<Look>,
    pub names: Names,
}

#[derive(Default)]
pub struct MemoryPage {
    pub tab: Tab,
    pub wanted: Wanted,
    pub chosen: Option<Id>,
    pub question: String,
    /// What was asked last, and what came closest.
    pub(super) found: Option<(From, String, Vec<Recalled>)>,
    known: Option<Arc<Known>>,
    listed: Option<(From, Wanted, Arc<Vec<usize>>)>,
    pub(super) mapped: Option<(From, Wanted, Arc<memory::MemoryMap>)>,
    read: Option<((From, Id), Vec<markdown::Block>)>,
    /// The ones of the file, by the state that it's in.
    of_file: Option<OfFile>,
}

impl MemoryPage {
    fn forget(&mut self) {
        let of_file = self.of_file.take();
        *self = MemoryPage { of_file, ..Default::default() };
    }
}

/// One that's written down or changed.
pub struct MemoryDialog {
    /// As it was. Nothing for a new one.
    was: Option<Memory>,
    pub memory: Memory,
    meant: Meant,
    fresh: bool,
    sent: bool,
    /// Those that say something like it, by their ids, once somebody wanted to keep it.
    pub near: Vec<(Id, String, Alike)>,
    pub problem: Option<String>,
}

fn text_id() -> egui::Id {
    egui::Id::unique("memory text")
}

impl App {
    /// All that's known, if it's here yet. A shared landscape is asked for them once they're needed.
    pub(super) fn memories(&mut self) -> Option<Arc<Vec<Memory>>> {
        if self.shared().is_some() {
            let b = self.beside_mut()?;
            if b.no_memories {
                return None;
            }
            if b.memories.is_none() {
                b.want(What::Memories);
            }
            return b.memories.clone();
        }
        let s = self.session()?;
        let at = (s.number(), s.state());
        if let Some((k, l)) = &self.architecture.memory.of_file
            && *k == at
        {
            return Some(l.clone());
        }
        // most changes are of something else, so what was worked out for these stays
        let now = &s.project().memories;
        let l = match &self.architecture.memory.of_file {
            Some((k, l)) if k.0 == at.0 && **l == *now => l.clone(),
            _ => Arc::new(now.clone()),
        };
        self.architecture.memory.of_file = Some((at, l.clone()));
        Some(l)
    }

    pub(super) fn memories_from(&mut self) -> Option<From> {
        let all = self.memories()?;
        Some((all, self.session()?.graph().clone()))
    }

    pub(super) fn known_memories(&mut self, of: &From) -> Arc<Known> {
        if let Some(k) = self.architecture.memory.known.as_ref().filter(|k| same(&k.of, of)) {
            return k.clone();
        }
        let Some(m) = self.session().map(|s| s.model().clone()) else { return Arc::new(Known { of: of.clone(), look: vec![], names: Names::new(&Model::default(), &[]) }) };
        let (now, time) = (Now::new(&m, &of.1), now_ms());
        let k = Arc::new(Known { of: of.clone(), look: of.0.iter().map(|r| now.look(r, time)).collect(), names: Names::new(&m, &of.0) });
        self.architecture.memory.known = Some(k.clone());
        k
    }

    fn listed_memories(&mut self, m: &Model, of: &From) -> Arc<Vec<usize>> {
        let w = &self.architecture.memory.wanted;
        if let Some((k, x, l)) = &self.architecture.memory.listed
            && same(k, of) && x == w
        {
            return l.clone();
        }
        let l = Arc::new(w.of(m, &Now::new(m, &of.1), &of.0, now_ms()));
        self.architecture.memory.listed = Some((of.clone(), w.clone(), l.clone()));
        l
    }

    /// Whether something can be noted here and now.
    pub(super) fn may_remember(&self) -> bool {
        match self.shared() {
            Some(x) => self.may("change") && !x.beside.no_memories,
            None => self.session().is_some_and(|s| *s.showing() == Showing::Current) && !self.view,
        }
    }

    pub fn ask_memory(&mut self, about: Vec<Id>, kind: MemoryKind) {
        self.settle();
        let Some(s) = self.session() else { return };
        let (m, g) = (s.current(), Graph::new(s.current()));
        let now = Now::new(m, &g);
        let memory = Memory { id: new_id(), kind, about: about.iter().filter_map(|i| now.seen(i)).collect(), ..Default::default() };
        self.open_memory(MemoryDialog { was: None, memory, meant: Meant::default(), fresh: true, sent: false, near: vec![], problem: None });
    }

    fn change_memory(&mut self, r: &Memory) {
        self.settle();
        self.open_memory(MemoryDialog { was: Some(r.clone()), memory: r.clone(), meant: Meant::default(), fresh: true, sent: false, near: vec![], problem: None });
    }

    /// Writes a newer one that takes the place of one.
    fn replace_memory(&mut self, r: &Memory) {
        self.settle();
        let memory = Memory { id: new_id(), kind: r.kind, title: r.title.clone(), text: r.text.clone(), about: self.as_now(&r.about), ..Default::default() };
        self.open_memory(MemoryDialog { was: None, memory, meant: Meant { replaces: Some(r.id.clone()), anyway: false }, fresh: true, sent: false, near: vec![], problem: None });
    }

    /// What one is about as that is now, as whoever writes a newer one says that it's right about that. What's gone stays as it was.
    fn as_now(&self, about: &[memory::Seen]) -> Vec<memory::Seen> {
        let Some(s) = self.session() else { return about.to_vec() };
        let g = Graph::new(s.current());
        let now = Now::new(s.current(), &g);
        about.iter().map(|x| now.seen(&x.id).unwrap_or_else(|| x.clone())).collect()
    }

    fn open_memory(&mut self, d: MemoryDialog) {
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Memory(Box::new(d))));
    }

    /// Has one be confirmed: whoever does that has looked at it.
    fn confirm_memory(&mut self, ctx: &Context, r: &Memory) {
        if self.shared().is_some() {
            return self.do_beside(ctx, "POST", &format!("/memories/{}/confirm", r.id), json!({}), Then::Again(What::Memories));
        }
        let Some(s) = self.session_mut() else { return };
        let (m, g) = (s.current().clone(), Graph::new(s.current()));
        let new = crate::memory_tools::again(&Now::new(&m, &g), r, &s.author.clone(), now_ms());
        if let Err(e) = s.change_memories(&format!("Confirm {}", r.title), vec![new], &[]) {
            self.tell(visual(&e.message));
        }
    }

    fn delete_memory(&mut self, ctx: &Context, r: &Memory) {
        self.architecture.memory.chosen = None;
        if self.shared().is_some() {
            return self.do_beside(ctx, "DELETE", &format!("/memories/{}", r.id), Value::Null, Then::Again(What::Memories));
        }
        let done = self.session_mut().map(|s| s.change_memories(&format!("Delete {}", r.title), vec![], std::slice::from_ref(&r.id)));
        if let Some(Err(e)) = done {
            self.tell(visual(&e.message));
        }
    }

    /// Shows one on its page, whatever was looked for there.
    pub fn show_memory(&mut self, id: &str) {
        self.turn_to(Page::Memory);
        self.architecture.memory.forget();
        self.architecture.memory.chosen = Some(id.into());
        // an old one is only in the list if that's asked for
        if self.memories().is_some_and(|l| l.iter().any(|r| r.id == id && r.replaced_by.is_some())) {
            self.architecture.memory.wanted.state = State::All;
        }
        self.architecture.jump_to_chosen = true;
    }

    /// Returns whether it stays open.
    pub(super) fn memory_dialog(&mut self, ui: &mut Ui, d: &mut MemoryDialog) -> bool {
        let Some((m, g)) = self.session().map(|s| (s.current().clone(), s.graph().clone())) else { return false };
        if d.sent && let Some(a) = self.came_back() {
            d.sent = false;
            match a {
                Ok(v) if v["similar"].as_array().is_some_and(|l| !l.is_empty()) => {
                    let one = |x: &Value| Some((Id::from(x["memory"]["id"].as_str()?), x["memory"]["title"].as_str()?.to_string(), serde_json::from_value(x["how"].clone()).ok()?));
                    d.near = v["similar"].as_array().into_iter().flatten().filter_map(one).collect();
                }
                Ok(v) => {
                    let kept = if v["memory"].is_object() { v["memory"].clone() } else { v.clone() };
                    let id = Id::from(kept["id"].as_str().unwrap_or(&d.memory.id));
                    if let Some(b) = self.beside_mut() {
                        b.hear("memory", &kept);
                        b.want_again(What::Memories);
                    }
                    self.architecture.memory.chosen = Some(id);
                    return false;
                }
                Err(e) => d.problem = Some(e),
            }
        }
        let before = (d.memory.title.clone(), d.memory.text.clone(), d.memory.kind, d.memory.about.len());
        ui.set_width(480.0);
        ui.heading(match (&d.was, &d.meant.replaces) {
            (Some(_), _) => t("arch.mem_edit_title", "Change this memory"),
            (_, Some(_)) => t("arch.mem_replace_title", "A newer one in its place"),
            _ => t("arch.mem_new_title", "Remember something"),
        });
        egui::ScrollArea::vertical().max_height((ui.ctx().content_rect().height() - 200.0).max(200.0)).show(ui, |ui| {
            ui.set_width(466.0);
            field(ui, t("arch.mem_title", "What it says, in a sentence"), &mut d.memory.title, Some(&mut d.fresh));
            head(ui, t("arch.type", "Type"));
            ui.horizontal(|ui| {
                for k in MemoryKind::ALL {
                    if super::canvas::word_button_on(ui, kind_icon_of(k), memory_word(k), d.memory.kind == k).on_hover_text(kind_about(k)).clicked() {
                        d.memory.kind = k;
                    }
                }
            });
            head(ui, t("arch.mem_more", "More about it"));
            let own = d.memory.id.clone();
            let e = self.naming_field(ui, text_id(), &mut d.memory.text, &own, |s| egui::TextEdit::multiline(s).desired_rows(6).desired_width(f32::INFINITY).margin(egui::Margin::symmetric(8, 5))).0;
            e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, true, t("arch.mem_more", "More about it")));
            wrapped(ui, t("arch.mem_text_about", "Markdown. Type # to name something of the model, or [[a name]] for anything, also if it isn't there yet. Others read it, so no passwords and nothing about a person."), |x| x.size(11.5).weak());
            head(ui, t("arch.mem_about", "What it's about"));
            let mut gone = None;
            for (i, o) in d.memory.about.iter().enumerate() {
                ui.horizontal(|ui| {
                    let there = m.objects.get(&o.id);
                    let (r, _) = ui.allocate_exact_size(vec2(18.0, 20.0), egui::Sense::hover());
                    icons::paint(ui.painter(), super::objects::square(r.center().x, r, 14.0), there.map_or(icons::DELETE, |o| super::shown_icon(&m, o)), ui.visuals().text_color(), 1.2);
                    ui.label(RichText::new(visual(&if there.is_some() { m.path_of(&o.id) } else { called(&m, o) })).size(13.0));
                    if crate::ui::icon_button(ui, icons::CLOSE, &fill("arch.mem_not_about", "It isn't about {name}", &[("name", &called(&m, o))]), false, true, 20.0, "").clicked() {
                        gone = Some(i);
                    }
                });
            }
            if let Some(i) = gone {
                d.memory.about.remove(i);
            }
            if d.memory.about.is_empty() {
                ui.label(RichText::new(t("arch.mem_about_all", "All of the landscape")).size(13.0).weak());
            }
            if d.memory.about.len() < memory::MOST_ABOUT {
                let label = t("arch.add_object", "Add an object");
                let all = super::objects::all_or(ui, None, || m.objects.values().filter(|o| !matches!(o.kind, ObjectKind::Root | ObjectKind::Instance) && !d.memory.about.iter().any(|x| x.id == o.id)).map(|o| (o.id.clone(), m.path_of(&o.id))).collect());
                if let Some(Picked::One(o)) = search_pick(ui, "memory object", label, None, label, all, false) {
                    d.memory.about.extend(Now::new(&m, &g).seen(&o));
                }
            }
        });
        if before != (d.memory.title.clone(), d.memory.text.clone(), d.memory.kind, d.memory.about.len()) {
            (d.problem, d.near) = (None, vec![]);
        }
        if let Some(p) = &d.problem {
            let red = bad(ui);
            wrapped(ui, &visual(p), |t| t.color(red).size(13.0));
        }
        ui.add_space(6.0);
        if !d.near.is_empty() {
            return self.near_memories(ui, d);
        }
        let mut keep = true;
        ui.horizontal(|ui| {
            if ui.add_enabled_ui(!d.sent, |ui| first_button(ui, t("buttons.save", "Save"), vec2(90.0, 28.0)).clicked()).inner {
                keep = !self.keep_memory(&ui.ctx().clone(), d);
            }
            keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
        });
        keep
    }

    /// What there is already that says something like it, and what's to become of that.
    fn near_memories(&mut self, ui: &mut Ui, d: &mut MemoryDialog) -> bool {
        let mut keep = true;
        ui.label(RichText::new(t("arch.mem_near", "There's something like it already")).strong());
        let mut instead = None;
        let all = self.memories().unwrap_or_default();
        for (id, title, how) in &d.near {
            ui.horizontal(|ui| {
                let room = ui.available_width().min(466.0) - 205.0;
                let why = match how {
                    Alike::Same => t("arch.mem_near_same", "says the same"),
                    Alike::Numbers => t("arch.mem_near_numbers", "only numbers in it are others"),
                    Alike::Similar => t("arch.mem_near_similar", "says something like it"),
                };
                ui.scope(|ui| {
                    ui.set_min_width(room);
                    ui.set_max_width(room);
                    ui.vertical(|ui| {
                        ui.add(egui::Label::new(RichText::new(visual(title)).size(13.0)).wrap());
                        ui.label(RichText::new(why).size(11.5).weak());
                    });
                });
                let old = all.iter().find(|r| r.id == *id);
                let named = |what: &str| format!("{what}: {title}");
                let b = ui.add_enabled(old.is_some_and(|r| r.replaced_by.is_none()), egui::Button::new(t("arch.mem_that_one", "That's enough")));
                b.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, named(t("arch.mem_that_one", "That's enough"))));
                if b.on_hover_text(t("arch.mem_that_one_about", "Confirms the one that's there, and adds nothing")).clicked()
                    && let Some(r) = old
                {
                    self.confirm_memory(&ui.ctx().clone(), r);
                    self.architecture.memory.chosen = Some(r.id.clone());
                    keep = false;
                }
                let b = ui.add_enabled(old.is_none_or(|r| r.replaced_by.is_none()), egui::Button::new(t("arch.mem_in_place", "In its place")));
                b.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, named(t("arch.mem_in_place", "In its place"))));
                if b.on_hover_text(t("arch.mem_in_place_about", "The older one stays, and says that this is newer")).clicked() {
                    instead = Some(id.clone());
                }
            });
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if let Some(id) = instead {
                // if it doesn't say what it's about, that's still what the older one is
                if d.memory.about.is_empty() && let Some(r) = all.iter().find(|r| r.id == id) {
                    d.memory.about = self.as_now(&r.about);
                }
                d.meant = Meant { replaces: Some(id), anyway: false };
                keep = !self.keep_memory(&ui.ctx().clone(), d);
            }
            if first_button(ui, t("arch.mem_both", "Keep both"), vec2(100.0, 28.0)).clicked() {
                d.meant.anyway = true;
                keep = !self.keep_memory(&ui.ctx().clone(), d);
            }
            keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
        });
        keep
    }

    /// Keeps what's written. Tells whether that's all, or else it's said why not.
    fn keep_memory(&mut self, ctx: &Context, d: &mut MemoryDialog) -> bool {
        (d.problem, d.near) = (None, vec![]);
        (d.memory.title, d.memory.text) = memory::tidied(&d.memory.title, &d.memory.text);
        if let Some((_, why)) = memory::trouble(&d.memory) {
            d.problem = Some(why);
            return false;
        }
        let about: Vec<&Id> = d.memory.about.iter().map(|s| &s.id).collect();
        if let Some(was) = &d.was {
            // only what was changed here goes on, as somebody can have changed or confirmed it since this was opened
            let (title, text, kind) = (was.title != d.memory.title, was.text != d.memory.text, was.kind != d.memory.kind);
            let other = !was.about.iter().map(|s| &s.id).eq(about.iter().copied());
            if !(title || text || kind || other) {
                return true;
            }
            if self.shared().is_some() {
                let v = json!({ "title": title.then_some(&d.memory.title), "text": text.then_some(&d.memory.text), "kind": kind.then_some(d.memory.kind), "about": other.then_some(about) });
                self.do_beside(ctx, "PATCH", &format!("/memories/{}", was.id), v, Then::Dialog);
                d.sent = true;
                return false;
            }
            let Some(s) = self.session_mut() else { return true };
            let Some(now) = s.project().memories.iter().find(|r| r.id == was.id).cloned() else {
                d.problem = Some(t("arch.mem_gone", "Somebody deleted it meanwhile").into());
                return false;
            };
            let pick = |other: bool, new: &String, now: String| if other { new.clone() } else { now };
            let r = Memory {
                title: pick(title, &d.memory.title, now.title), text: pick(text, &d.memory.text, now.text), kind: if kind { d.memory.kind } else { now.kind }, about: if other { d.memory.about.clone() } else { now.about },
                updated: now_ms(), ..now
            };
            d.problem = s.change_memories(&format!("Change {}", r.title), vec![r.clone()], &[]).err().map(|e| e.message);
            return d.problem.is_none();
        }
        if self.shared().is_some() {
            let v = json!({ "id": d.memory.id, "title": d.memory.title, "text": d.memory.text, "kind": d.memory.kind, "about": about, "replaces": d.meant.replaces, "anyway": d.meant.anyway });
            self.do_beside(ctx, "POST", "/memories", v, Then::Dialog);
            d.sent = true;
            return false;
        }
        let Some(s) = self.session_mut() else { return true };
        let new = Memory { author: s.author.clone(), ..d.memory.clone() };
        match s.remember(new, &d.meant) {
            Err(e) => d.problem = Some(e.message),
            Ok(Heard::Near(l)) => d.near = l.iter().filter_map(|x| { let r = s.project().memories.get(x.at)?; Some((r.id.clone(), r.title.clone(), x.how)) }).collect(),
            Ok(Heard::New(r) | Heard::Confirmed(r) | Heard::InPlaceOf(r, _)) => {
                self.architecture.memory.chosen = Some(r.id);
                return true;
            }
        }
        false
    }

    // -------------------------------------------------------------------------- the page

    pub(super) fn memory_page(&mut self, ui: &mut Ui) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        if self.shared().is_some_and(|x| x.beside.there == Some(false) || x.beside.no_memories) {
            ui.label(RichText::new(t("arch.mem_old_server", "This server is older and keeps no memories")).weak());
            return;
        }
        ui.horizontal_wrapped(|ui| {
            for (tab, icon, label) in [(Tab::List, icons::LEFT, t("arch.mem_tab_list", "List")), (Tab::Map, icons::POLYGON, t("arch.mem_tab_map", "Map")), (Tab::Ask, icons::SEARCH, t("arch.mem_tab_ask", "Ask"))] {
                if super::canvas::word_button_on(ui, icon, label, self.architecture.memory.tab == tab).clicked() {
                    self.architecture.memory.tab = tab;
                }
            }
            at_right(ui, 190.0, |ui| {
                if self.may_remember() && first_button(ui, t("arch.mem_new", "Remember something…"), vec2(180.0, 28.0)).clicked() {
                    let about = self.architecture.memory.wanted.object.clone().into_iter().collect();
                    self.ask_memory(about, self.architecture.memory.wanted.kind.unwrap_or_default());
                }
            });
        });
        ui.add_space(4.0);
        let Some(of) = self.memories_from() else {
            ui.label(RichText::new(t("arch.asking", "Asking the server…")).weak());
            return;
        };
        if of.0.is_empty() {
            let about = "Note what others need to know about a part and what the model has no place for: why something odd has to stay, how it's usually done, or what goes wrong easily. AI apps find it too.";
            nothing_here(ui, true, (t("arch.mem_none", "Nothing is remembered yet"), t("arch.mem_none_about", about)));
            return;
        }
        match self.architecture.memory.tab {
            Tab::List => {
                self.memory_filters(ui, &m, &of);
                let rows = self.listed_memories(&m, &of);
                self.list_and_page(ui, 380.0, |a, ui| a.memory_list(ui, &m, &of, &rows), |a, ui| a.about_memory(ui, &m, &of));
            }
            Tab::Map => {
                self.memory_filters(ui, &m, &of);
                let rows = self.listed_memories(&m, &of);
                self.memory_map(ui, &m, &of, &rows);
            }
            Tab::Ask => self.memory_question(ui, &m, &of),
        }
    }

    fn memory_filters(&mut self, ui: &mut Ui, m: &Model, of: &From) {
        let known = self.known_memories(of);
        let mut w = self.architecture.memory.wanted.clone();
        ui.horizontal_wrapped(|ui| {
            looker(ui, &mut w.text, t("arch.mem_search", "Search memories..."));
            narrow(ui, "f memory kind", t("arch.mem_filter_kind", "Filter by type"), &mut w.kind, t("arch.mem_any_kind", "Any type"), MemoryKind::ALL.iter().map(|k| (*k, memory_word(*k).to_string())).collect(), 120.0);
            ui.allocate_ui(vec2(180.0, 24.0), |ui| {
                if w.object.is_some() {
                    super::objects::tint(ui);
                }
                let all = super::objects::all_or(ui, w.object.as_ref(), || m.objects.values().filter(|o| !matches!(o.kind, ObjectKind::Root | ObjectKind::Instance)).map(|o| (o.id.clone(), m.path_of(&o.id))).collect());
                match search_pick(ui, "memory filter object", t("arch.mem_filter_object", "Only what's about one thing"), w.object.as_ref(), t("arch.r_any_object", "Everything"), all, false) {
                    Some(Picked::One(o)) => w.object = Some(o),
                    Some(Picked::Nothing) => w.object = None,
                    _ => {}
                }
            });
            let look = known.look.iter().filter(|l| l.is_needed()).count();
            ui.allocate_ui(vec2(200.0, 24.0), |ui| {
                if w.state != State::Current {
                    super::objects::tint(ui);
                }
                let all = [
                    (State::Current, t("arch.mem_current", "What counts now").to_string()), (State::Look, fill("arch.mem_to_look", "To look at again ({n})", &[("n", &look.to_string())])),
                    (State::Replaced, t("arch.mem_only_replaced", "Replaced by newer ones").into()), (State::All, t("arch.mem_all", "All of them").into()),
                ];
                if let Some(s) = pick(ui, "f memory state", t("arch.mem_filter_state", "Filter by state"), &w.state, &all) {
                    w.state = s;
                }
            });
        });
        ui.add_space(4.0);
        self.architecture.memory.wanted = w;
    }

    fn memory_list(&mut self, ui: &mut Ui, m: &Model, of: &From, rows: &[usize]) {
        let known = self.known_memories(of);
        if rows.is_empty() {
            if nothing_here(ui, false, ("", "")) {
                self.architecture.memory.wanted = Wanted::default();
            }
            return;
        }
        // those in view are few, but how long the list is has to be known
        let lines: Vec<Line> = rows.iter().map(|i| {
            let r = &of.0[*i];
            let about = if r.about.is_empty() { t("arch.mem_about_all", "All of the landscape").to_string() } else { r.about.iter().take(3).map(|s| called(m, s)).collect::<Vec<_>>().join(", ") };
            Line {
                id: r.id.clone(),
                icon: kind_icon_of(r.kind),
                name: r.title.clone(),
                about: format!("{about} · {}", fill("arch.mem_confirmed_when", "confirmed {when}", &[("when", &super::overview::ago(r.confirmed))])),
                word: match &known.look[*i] {
                    l if l.is_needed() => t("arch.mem_look", "look at it").into(),
                    Look::Replaced => t("arch.mem_old_word", "replaced").into(),
                    _ => String::new(),
                },
            }
        }).collect();
        if let Some(id) = self.line_list(ui, "memories", &lines, self.architecture.memory.chosen.clone().as_ref()) {
            self.architecture.memory.chosen = Some(id);
        }
    }

    /// All about the one that's chosen.
    pub(super) fn about_memory(&mut self, ui: &mut Ui, m: &Model, of: &From) {
        let chosen = self.architecture.memory.chosen.clone();
        let Some(i) = chosen.and_then(|c| of.0.iter().position(|r| r.id == c)) else {
            ui.add_space(30.0);
            ui.label(RichText::new(t("arch.mem_choose", "Click one to read it.")).weak());
            return;
        };
        let (r, known) = (of.0[i].clone(), self.known_memories(of));
        let look = &known.look[i];
        let dark = self.prefs.dark;
        let ctx = ui.ctx().clone();
        let mut go: Option<String> = None;
        egui::ScrollArea::vertical().id_salt("memory").auto_shrink(false).show(ui, |ui| {
            ui.set_width((ui.available_width() - 14.0).min(760.0));
            ui.horizontal(|ui| {
                let (at, _) = ui.allocate_exact_size(vec2(18.0, 18.0), egui::Sense::hover());
                icons::paint(ui.painter(), at, kind_icon_of(r.kind), shade(kind_color(r.kind), dark), 1.5);
                ui.label(RichText::new(memory_word(r.kind)).size(13.0)).on_hover_text(kind_about(r.kind));
            });
            ui.add(egui::Label::new(RichText::new(visual(&r.title)).size(20.0)).wrap());
            if *look != Look::Fine {
                self.look_strip(ui, m, &r, look, &mut go);
            }
            ui.add_space(4.0);
            let key = (of.clone(), r.id.clone());
            if self.architecture.memory.read.as_ref().is_none_or(|x| !(same(&x.0.0, &key.0) && x.0.1 == key.1)) {
                let nowhere = |n: &str| format!("*{n}* ({})", t("arch.mem_not_there", "not there yet"));
                let blocks = self.read_text(&memory::linked(&r.text, &known.names, &nowhere));
                self.architecture.memory.read = Some((key, blocks));
            }
            let with = self.attached_to(ui.ctx(), "");
            let blocks = &self.architecture.memory.read.as_ref().expect("just read").1;
            if let Some(l) = ui.push_id("text", |ui| super::docs::show_page(ui, blocks, &with)).inner {
                go = Some(l);
            }
            ui.add_space(8.0);
            ui.separator();
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            ui.scope(|ui| {
                ui.set_max_width(ui.available_width().min(460.0));
                head(ui, t("arch.mem_about", "What it's about"));
                if r.about.is_empty() {
                    ui.label(RichText::new(t("arch.mem_about_all", "All of the landscape")).size(13.0));
                }
                for s in &r.about {
                    let o = m.objects.get(&s.id);
                    let name = if o.is_some() { m.path_of(&s.id) } else { format!("{} ({})", called(m, s), t("arch.is_gone", "gone")) };
                    if Self::way(ui, o.map_or(icons::DELETE, |o| super::shown_icon(m, o)), &visual(&name), o.is_some()) {
                        go = Some(crate::architecture::mentions::address(Kind::Object, &s.id));
                    }
                }
                let old: Vec<&Memory> = of.0.iter().filter(|x| x.replaced_by.as_ref() == Some(&r.id)).collect();
                if !old.is_empty() {
                    head(ui, t("arch.mem_took_place", "It took the place of"));
                    for x in old {
                        if Self::way(ui, kind_icon_of(x.kind), &visual(&x.title), true) {
                            go = Some(format!("{LINK}{}", x.id));
                        }
                    }
                }
                let by = |who: &str| if who.trim().is_empty() { t("arch.mem_somebody", "somebody").to_string() } else { who.to_string() };
                ui.add_space(4.0);
                let first = fill(if r.program { "arch.mem_by_program" } else { "arch.mem_by" }, if r.program { "Written by {who}, a program, {when}" } else { "Written by {who} {when}" }, &[("who", &by(&r.author)), ("when", &super::history::when(r.created))]);
                wrapped(ui, &visual(&first), |x| x.size(12.0).weak());
                if r.times > 0 {
                    let again = fill("arch.mem_again", "Said again {n} times, last by {who} {when}", &[("n", &r.times.to_string()), ("who", &by(&r.confirmed_by)), ("when", &super::history::when(r.confirmed))]);
                    wrapped(ui, &visual(&again), |x| x.size(12.0).weak());
                }
                if let Some(s) = r.session.clone().filter(|s| self.knows_work(s))
                    && ui.link(RichText::new(t("arch.mem_from_session", "From the session of an agent")).size(12.0)).clicked()
                {
                    return self.show_work(&s);
                }
                if !self.may_remember() {
                    return;
                }
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    if r.replaced_by.is_none() {
                        if !look.is_needed() && ui.button(t("arch.mem_still", "It's still so")).on_hover_text(t("arch.mem_still_about", "Confirms it as of today, with what it's about as that is now")).clicked() {
                            self.confirm_memory(&ctx, &r);
                        }
                        if ui.button(t("arch.mem_newer", "A newer one in its place…")).clicked() {
                            self.replace_memory(&r);
                        }
                    }
                    if ui.button(t("arch.mem_change", "Change…")).clicked() {
                        self.change_memory(&r);
                    }
                });
                ui.separator();
                if danger_item(ui, t("arch.mem_delete", "Delete memory")) {
                    self.delete_memory(&ctx, &r);
                }
            });
        });
        if let Some(l) = go {
            self.follow_memory_link(&l);
        }
    }

    fn look_strip(&mut self, ui: &mut Ui, m: &Model, r: &Memory, look: &Look, go: &mut Option<String>) {
        let c = shade(if look.is_needed() { LOOK } else { "#868e96" }, self.prefs.dark);
        let ctx = ui.ctx().clone();
        egui::Frame::new().fill(c.gamma_multiply(0.12)).stroke(egui::Stroke::new(1.0, c.gamma_multiply(0.6))).corner_radius(6).inner_margin(8).show(ui, |ui| {
            ui.set_width(ui.available_width());
            wrapped(ui, &visual(&format!("{}.", look_words(m, r, look).trim_end_matches('.'))), |t| t.size(13.0));
            ui.horizontal(|ui| {
                if let Some(by) = &r.replaced_by && ui.button(t("arch.mem_go_newer", "Show the newer one")).clicked() {
                    *go = Some(format!("{LINK}{by}"));
                }
                if look.is_needed() && self.may_remember() && ui.button(t("arch.mem_still", "It's still so")).on_hover_text(t("arch.mem_still_about", "Confirms it as of today, with what it's about as that is now")).clicked() {
                    self.confirm_memory(&ctx, r);
                }
            });
        });
    }

    /// Goes where a name in a memory leads.
    pub(super) fn follow_memory_link(&mut self, link: &str) {
        match link.strip_prefix(LINK) {
            Some(id) => self.show_memory(id),
            None => self.follow_link(link),
        }
    }

    // --------------------------------------------------------------- at the side of an object

    /// What's remembered about an object, for the side of it, and who's at work there. Says if there's nothing, so that the button to
    /// write something comes at the end, and nobody has to scroll past a part that's empty.
    pub(super) fn memory_section(&mut self, ui: &mut Ui, id: &str) -> bool {
        self.work_section(ui, id);
        let (Some(m), Some(of)) = (self.session().map(|s| s.model().clone()), self.memories_from()) else { return false };
        let Some(o) = m.objects.get(id).map(|o| m.meant(o).clone()) else { return false };
        let some = if of.0.is_empty() { vec![] } else { memory::for_objects(&m, &of.0, std::slice::from_ref(&o.id), false) };
        let may = self.may_remember();
        if some.is_empty() {
            return may;
        }
        head(ui, t("arch.mem_section", "Remembered"));
        let known = self.known_memories(&of);
        let mut go = None;
        for i in some.iter().take(5) {
            let r = &of.0[*i];
            let look = known.look[*i].is_needed();
            let name = if look { format!("{} ({})", r.title, t("arch.mem_look", "look at it")) } else { r.title.clone() };
            if Self::way(ui, kind_icon_of(r.kind), &visual(&name), true) {
                go = Some(r.id.clone());
            }
        }
        ui.horizontal(|ui| {
            if some.len() > 5 && ui.small_button(fill("arch.mem_all_n", "All {n}", &[("n", &some.len().to_string())])).clicked() {
                self.turn_to(Page::Memory);
                self.architecture.memory.forget();
                self.architecture.memory.wanted.object = Some(o.id.clone());
            }
            if may && ui.small_button(t("arch.mem_new", "Remember something…")).clicked() {
                self.ask_memory(vec![o.id.clone()], MemoryKind::Note);
            }
        });
        if let Some(id) = go {
            self.show_memory(&id);
        }
        false
    }

    /// A way to remember something of an object that nothing is remembered of.
    pub(super) fn remember_button(&mut self, ui: &mut Ui, id: &str) {
        ui.add_space(4.0);
        if ui.small_button(t("arch.mem_new", "Remember something…")).clicked() {
            let about = self.session().and_then(|s| s.model().objects.get(id).map(|o| s.model().meant(o).id.clone()));
            self.ask_memory(about.into_iter().collect(), MemoryKind::Note);
        }
    }

    /// Those that fit what's looked for everywhere.
    pub(super) fn found_memories(&mut self, text: &str) -> Vec<crate::architecture::search::Hit> {
        let (Some(m), Some(all)) = (self.session().map(|s| s.model().clone()), self.memories()) else { return vec![] };
        memory::search(&m, &all, text)
    }

    /// Whether a name in a text leads somewhere, for the map.
    pub(super) fn leads(known: &Known, name: &str) -> Leads {
        known.names.find(name)
    }
}
