//! What people say about a shared landscape (N01 to N04): the markers on a diagram, what's open next to one, the page with all of them,
//! and what's not right with a landscape. The server keeps it. Nothing of it is in a project, so none goes along with a file or a copy.

use super::inspector::{head, pick};
use super::objects::{at_right, gap_word, looker, narrow, square};
use super::{App, Page};
use crate::architecture::inventory::{self, Filter};
use crate::architecture::score::About;
use crate::architecture::talk::{Anchor, CATEGORIES, Category, Message, Thread, mentioned, open_in, with_names};
use crate::architecture::{DraftStatus, Id, Kind, Model, Showing, plain_name};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::new_id;
use crate::shared::Trouble;
use crate::ui::{accent, bad, danger_item, first_button, icon_button, island, item, wrapped};
use egui::{Align2, Color32, Context, FontId, Key, Pos2, Rect, RichText, Sense, Ui, pos2, vec2};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::Receiver;

pub const TALK: &str = "M4 4 L16 4 L16 13 L10 13 L6 17 L6 13 L4 13 Z";
pub const HEALTH: &str = "M2 10 L6 10 L8 5 L12 15 L14 10 L18 10";
const WIDTH: f32 = 330.0;

/// Something for whoever is signed in, from any landscape of the server.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Notice {
    pub id: Id,
    pub landscape: Id,
    pub within: String,
    pub thread: Id,
    pub about: String,
    pub kind: String,
    pub by: String,
    pub text: String,
    pub time: i64,
    pub seen: bool,
    /// If it isn't about a comment, what it's about: `object`, `proposal`, `task` and so on, its id, and how many edits it was.
    #[serde(default)]
    pub what: String,
    #[serde(default)]
    pub item: Id,
    #[serde(default)]
    pub times: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub struct Reader {
    pub name: String,
    pub user: Id,
}

/// What a server has of this besides the landscape.
#[derive(Default)]
pub struct Talk {
    pub threads: BTreeMap<Id, Thread>,
    /// Those that are gone, as an answer may come after that.
    gone: BTreeSet<Id>,
    pub people: Vec<Reader>,
    pub inbox: Vec<Notice>,
    /// Whether it was heard of at all.
    pub known: bool,
}

impl Talk {
    /// The newer one stays, whatever comes first.
    pub fn take(&mut self, t: Thread) {
        if !self.gone.contains(&t.id) && self.threads.get(&t.id).is_none_or(|x| x.revision <= t.revision) {
            self.threads.insert(t.id.clone(), t);
        }
    }

    pub fn take_all(&mut self, all: Vec<Thread>) {
        let there: BTreeSet<Id> = all.iter().map(|t| t.id.clone()).collect();
        self.threads.retain(|i, _| there.contains(i));
        all.into_iter().for_each(|t| self.take(t));
        self.known = true;
    }

    pub fn forget(&mut self, id: &str) {
        self.threads.remove(id);
        self.gone.insert(id.into());
    }

    pub fn unseen(&self) -> usize {
        self.inbox.iter().filter(|n| !n.seen).count()
    }
}

/// A text that somebody writes, in which people are called by their names.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Writing {
    pub text: String,
    /// Who was picked for a name, if there are several.
    picked: Vec<Reader>,
}

impl Writing {
    /// As it's sent, with the ids of people.
    fn to_send(&self, people: &[Reader]) -> String {
        let same = |n: &str| people.iter().filter(|p| p.name == n).count();
        // only those who were picked can be meant if there are several of a name
        let mut all: Vec<&Reader> = self.picked.iter().chain(people.iter().filter(|p| same(&p.name) == 1)).collect();
        all.sort_by_key(|p| std::cmp::Reverse(p.name.len()));
        let mut out = String::new();
        let mut rest = self.text.as_str();
        while let Some(i) = rest.find('@') {
            let begins = rest[..i].chars().next_back().or(out.chars().next_back()).is_none_or(|c| !c.is_alphanumeric());
            out.push_str(&rest[..i]);
            let after = &rest[i + 1..];
            let hit = all.iter().find(|p| !p.name.is_empty() && after.strip_prefix(p.name.as_str()).is_some_and(|r| r.chars().next().is_none_or(|c| !c.is_alphanumeric())));
            match hit.filter(|_| begins) {
                Some(p) => {
                    out.push_str(&format!("<@{}>", p.user));
                    rest = &after[p.name.len()..];
                }
                None => {
                    out.push('@');
                    rest = after;
                }
            }
        }
        out + rest
    }

    /// What was sent, to be changed.
    fn of(m: &Message, t: &Thread) -> Writing {
        let picked = mentioned(&m.text).into_iter().filter_map(|u| Some(Reader { name: t.people.get(&u)?.clone(), user: u })).collect();
        Writing { text: with_names(&m.text, |u| t.people.get(u).cloned()), picked }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Open,
    Mentioned,
    Resolved,
    Inbox,
    Tasks,
}

/// Something that was asked for and isn't answered yet.
enum Doing {
    New,
    Answer,
    Edit,
    Delete(Id),
    Other,
}

#[derive(Default)]
pub struct Comments {
    pub tab: Tab,
    pub search: String,
    category: Option<Category>,
    /// What's shown at the side of the page.
    pub chosen: Option<Id>,
    /// What's open on the diagram.
    pub open: Option<Id>,
    /// A click is waited for that says where a new one goes.
    pub placing: bool,
    /// A new one that isn't sent yet.
    pub new: Option<(Anchor, Category, Writing)>,
    reply: Writing,
    /// The one that the answer is for.
    reply_to: Option<Id>,
    editing: Option<(Id, Writing)>,
    dragging: Option<(Id, Pos2)>,
    asked: Option<(Receiver<Result<Value, Trouble>>, Doing)>,
    problem: Option<String>,
    fresh: bool,
    /// To open once it's there, from a notice about another landscape.
    pub wanted: Option<Id>,
}

pub fn category_word(c: Category) -> &'static str {
    match c {
        Category::Comment => t("arch.c_comment", "Comment"),
        Category::Idea => t("arch.c_idea", "Idea"),
        Category::Question => t("arch.c_question", "Question"),
        Category::Inaccuracy => t("arch.c_inaccuracy", "Inaccuracy"),
        Category::Todo => t("arch.c_todo", "To-do"),
    }
}

pub(super) fn category_icon(c: Category) -> &'static str {
    match c {
        Category::Comment => TALK,
        Category::Idea => "M7 13 C3 9.5 5 3 10 3 C15 3 17 9.5 13 13 L13 15 L7 15 Z M8 17.5 L12 17.5",
        Category::Question => "M6.5 7 C6.5 2.5 13.5 2.5 13.5 7 C13.5 10 10 10 10 12.5 M10 16 L10 16.3",
        Category::Inaccuracy => "M10 3 L18 16.5 L2 16.5 Z M10 8 L10 12 M10 14.3 L10 14.5",
        Category::Todo => "M3 3 L17 3 L17 17 L3 17 Z M6 10 L9 13 L14 7",
    }
}

pub(super) fn category_color(c: Category) -> Color32 {
    match c {
        Category::Comment => Color32::from_rgb(0x4c, 0x6e, 0xf5),
        Category::Idea => Color32::from_rgb(0x2b, 0x8a, 0x3e),
        Category::Question => Color32::from_rgb(0x86, 0x2e, 0x9c),
        Category::Inaccuracy => Color32::from_rgb(0xc9, 0x2a, 0x2a),
        Category::Todo => Color32::from_rgb(0xb3, 0x5c, 0x00),
    }
}

impl App {
    pub(super) fn talk(&self) -> Option<&Talk> {
        self.shared().map(|x| &x.talk)
    }

    fn talk_mut(&mut self) -> Option<&mut Talk> {
        self.shared_mut().map(|x| &mut x.talk)
    }

    /// The proposal that's looked at. Nothing for what's now, and `None` where there's nothing to say something about.
    fn talked_about(&self) -> Option<Option<Id>> {
        match self.session()?.showing() {
            Showing::Current => Some(None),
            Showing::Draft(d) => Some(Some(d.clone())),
            _ => None,
        }
    }

    /// The pages there are for what's in front.
    pub(super) fn pages(&self) -> Vec<Page> {
        let mut all = Page::ALL.to_vec();
        if self.shared().is_some() {
            all.push(Page::Comments);
        }
        all
    }

    // ---------------------------------------------------------------- asking the server

    fn say_there(&mut self, ctx: &Context, doing: Doing, method: &'static str, path: &str, body: Value) {
        let Some(x) = self.shared() else { return };
        if self.architecture.comments.asked.is_some() {
            return;
        }
        let (a, path) = (x.account.clone(), format!("/landscapes/{}/threads{path}", x.landscape));
        let r = crate::shared::asking(ctx, move || async move { a.ask(method, &path, Some(&body)).await });
        self.architecture.comments.problem = None;
        self.architecture.comments.asked = Some((r, doing));
    }

    pub(super) fn look_after_comments(&mut self, ctx: &Context) {
        if let Some(w) = self.architecture.comments.wanted.clone()
            && self.talk().is_some_and(|t| t.known)
        {
            self.architecture.comments.wanted = None;
            self.show_thread(ctx, &w);
        }
        let Some(r) = self.architecture.comments.asked.as_ref().and_then(|a| a.0.try_recv().ok()) else { return };
        let (_, doing) = self.architecture.comments.asked.take().expect("just seen");
        match r {
            Ok(v) => {
                let made: Option<Thread> = serde_json::from_value(v).ok();
                if let (Some(t), Some(x)) = (&made, self.talk_mut()) {
                    x.take(t.clone());
                }
                let c = &mut self.architecture.comments;
                match doing {
                    Doing::New => {
                        c.new = None;
                        c.open = made.map(|t| t.id);
                    }
                    Doing::Answer => c.reply = Writing::default(),
                    Doing::Edit => c.editing = None,
                    Doing::Delete(id) => {
                        [&mut c.open, &mut c.chosen].into_iter().filter(|o| o.as_ref() == Some(&id)).for_each(|o| *o = None);
                        if let Some(x) = self.talk_mut() {
                            x.forget(&id);
                        }
                    }
                    Doing::Other => {}
                }
            }
            // what was written stays, so that nobody writes it twice
            Err(e) => self.architecture.comments.problem = Some(match e {
                Trouble::Away(e) => fill("arch.not_sent", "It isn't sent: {why}", &[("why", &e)]),
                e => e.to_string(),
            }),
        }
    }

    pub(super) fn change_thread(&mut self, ctx: &Context, id: &str, v: Value) {
        self.say_there(ctx, Doing::Other, "PATCH", &format!("/{id}"), v);
    }

    /// Something for the user was looked at.
    pub(super) fn note_seen(&mut self, ctx: &Context, thread: Option<&str>) {
        let Some(x) = self.shared_mut() else { return };
        let mut some = false;
        for n in x.talk.inbox.iter_mut().filter(|n| !n.seen && thread.is_none_or(|t| n.thread == t)) {
            (n.seen, some) = (true, true);
        }
        if some {
            // older apps weren't shown what isn't about comments, so it has to be said that this one was
            let (a, v) = (x.account.clone(), json!({ "thread": thread, "all": true }));
            drop(crate::shared::asking(ctx, move || async move { a.ask("POST", "/inbox", Some(&v)).await }));
        }
    }

    // ------------------------------------------------------------------- getting there

    /// Opens one next to its marker, wherever that is.
    pub fn show_thread(&mut self, ctx: &Context, id: &str) {
        self.note_seen(ctx, Some(id));
        let Some(t) = self.talk().and_then(|x| x.threads.get(id).cloned()) else {
            return self.tell(t("arch.comment_gone", "This comment isn't there any more"));
        };
        let to = t.anchor.draft.clone().map_or(Showing::Current, Showing::Draft);
        let there = self.session().and_then(|s| t.anchor.place(s.model_of(&to)?));
        let Some(place) = there.filter(|_| t.resolved.is_none()) else {
            // it has no marker to go to
            self.turn_to(Page::Comments);
            let c = &mut self.architecture.comments;
            (c.chosen, c.tab) = (Some(id.into()), if t.resolved.is_some() { Tab::Resolved } else { Tab::Open });
            return;
        };
        if !self.show_state(to) {
            return;
        }
        self.show_diagram(&t.anchor.diagram);
        self.turn_to(Page::Diagram);
        let c = &mut self.architecture.comments;
        (c.open, c.new, c.placing, c.problem) = (Some(id.into()), None, false, None);
        self.architecture.comments_to = Some(place);
    }

    pub fn begin_comment(&mut self) {
        self.settle();
        if self.talked_about().is_none() {
            return self.tell(t("arch.comment_past", "Versions stay as they were. Comment on how it's now, or on a proposal"));
        }
        self.ed.selected.clear();
        let c = &mut self.architecture.comments;
        (c.placing, c.open, c.new) = (!c.placing, None, None);
    }

    /// What's under a place on the diagram: the smallest object there, or only the place.
    fn anchor_at(&self, at: [f64; 2]) -> Option<Anchor> {
        let (d, draft) = (self.diagram()?, self.talked_about()?);
        let on = d.placements.values().filter(|p| at[0] >= p.x && at[1] >= p.y && at[0] <= p.x + p.width && at[1] <= p.y + p.height && p.width > 0.0 && p.height > 0.0);
        let on = on.min_by(|a, b| (a.width * a.height).total_cmp(&(b.width * b.height)));
        Some(match on {
            Some(p) => Anchor { diagram: d.id.clone(), draft, object: Some(p.object.clone()), x: (at[0] - p.x) / p.width, y: (at[1] - p.y) / p.height },
            None => Anchor { diagram: d.id.clone(), draft, object: None, x: at[0], y: at[1] },
        })
    }

    pub(super) fn comment_button(&mut self, ui: &mut Ui) {
        if self.shared().is_none() || !self.may("comment") {
            return;
        }
        let on = self.architecture.comments.placing;
        if icon_button(ui, TALK, t("arch.comment_here", "Comment on something"), on, true, 28.0, "").clicked() {
            self.begin_comment();
        }
    }

    /// How many comments are open on the diagram, with a list of them.
    pub(super) fn open_comments_button(&mut self, ui: &mut Ui, diagram: &str) {
        let (Some(x), Some(draft)) = (self.talk(), self.talked_about()) else { return };
        let mut all: Vec<Thread> = x.threads.values().filter(|t| t.resolved.is_none() && t.anchor.diagram == diagram && t.anchor.draft == draft).cloned().collect();
        if all.is_empty() {
            return;
        }
        all.sort_by_key(|t| (std::cmp::Reverse(t.pinned), std::cmp::Reverse(t.last()), t.id.clone()));
        let n = all.len().to_string();
        let label = if all.len() == 1 { t("arch.one_open_here", "1 open comment on this diagram").into() } else { fill("arch.n_open_here", "{n} open comments on this diagram", &[("n", &n)]) };
        let (r, resp) = ui.allocate_exact_size(vec2(22.0 + 7.0 * n.len() as f32, 28.0), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
        let v = ui.visuals();
        let ink = accent(v.dark_mode);
        let round = Rect::from_center_size(r.center(), vec2(r.width() - 2.0, 18.0));
        ui.painter().rect(round, 9.0, if resp.hovered() || resp.has_focus() { v.widgets.active.bg_fill } else { v.panel_fill }, egui::Stroke::new(1.2, ink), egui::StrokeKind::Inside);
        ui.painter().text(round.center(), Align2::CENTER_CENTER, &n, FontId::proportional(12.0), ink);
        let resp = resp.on_hover_text(&label);
        let mut to = None;
        egui::Popup::menu(&resp).show(|ui| {
            ui.set_width(320.0);
            ui.label(RichText::new(&label).size(12.5).strong());
            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                for th in &all {
                    let text = th.messages.first().map(|m| with_names(&m.text, |u| th.people.get(u).cloned())).unwrap_or_default().replace('\n', " ");
                    let by = th.messages.first().map(|m| m.name.clone()).unwrap_or_default();
                    let about = format!("{}  ·  {by}  ·  {}", th.about, super::overview::ago(th.last()));
                    if row(ui, category_icon(th.category), category_color(th.category), &text, &about, false, th.pinned).clicked() {
                        to = Some(th.id.clone());
                        ui.close();
                    }
                }
            });
        });
        if let Some(id) = to {
            self.show_thread(&ui.ctx().clone(), &id);
        }
    }

    // --------------------------------------------------------------------- on a diagram

    pub(super) fn show_comments(&mut self, ctx: &Context) {
        self.look_after_comments(ctx);
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let (Some(d), Some(draft)) = (self.diagram().map(|d| d.id.clone()), self.talked_about()) else { return };
        if self.shared().is_none() || self.architecture.flows.playing.is_some() {
            return;
        }
        if let Some(p) = self.architecture.comments_to.take() {
            let b = crate::geom::Bounds::from_corners([p[0] - 60.0, p[1] - 60.0], [p[0] + 60.0, p[1] + 60.0]);
            if !self.canvas.shows(&b) {
                self.canvas.center_at(p);
            }
        }
        if ctx.input(|i| i.key_pressed(Key::Escape)) && !egui::Popup::is_any_open(ctx) {
            let c = &mut self.architecture.comments;
            (c.placing, c.open) = (false, None);
            if c.new.as_ref().is_some_and(|n| n.2.text.trim().is_empty()) {
                c.new = None;
            }
        }
        if self.architecture.comments.placing {
            self.place_comment(ctx);
        }
        let here: Vec<(Thread, Pos2)> = self.talk().map(|x| {
            let all = x.threads.values().filter(|t| t.resolved.is_none() && t.anchor.diagram == d && t.anchor.draft == draft);
            all.filter_map(|t| Some((t.clone(), self.canvas.to_screen(t.anchor.place(&m)?)))).collect()
        }).unwrap_or_default();
        let open = self.architecture.comments.open.clone();
        let (mut beside, mut there) = (None, vec![]);
        let seen = self.canvas.rect;
        for (th, at) in here.iter().filter(|h| seen.contains(h.1)) {
            let held = self.architecture.comments.dragging.clone().filter(|x| x.0 == th.id);
            let at = held.as_ref().map_or(*at, |h| h.1);
            let on = open.as_ref() == Some(&th.id);
            let resp = marker(ctx, th, at, on);
            if on {
                beside = Some(at);
            }
            // what's pinned is to be read without a click
            let top = th.anchor.object.as_ref().and_then(|o| {
                let d = self.diagram()?;
                let p = d.placements.values().find(|p| p.object == *o)?;
                Some(self.canvas.to_screen([p.x, p.y]).y)
            });
            let told = th.pinned && !on && held.is_none() && pinned_text(ctx, th, at, top.unwrap_or(at.y), seen, &mut there);
            if resp.clicked() || told {
                let c = &mut self.architecture.comments;
                (c.open, c.new, c.placing, c.problem) = (if on { None } else { Some(th.id.clone()) }, None, false, None);
                self.note_seen(ctx, Some(&th.id));
            }
            if self.may_settle(th) {
                if resp.dragged() {
                    self.architecture.comments.dragging = Some((th.id.clone(), at + resp.drag_delta()));
                }
                if resp.drag_stopped()
                    && let Some((id, at)) = self.architecture.comments.dragging.take()
                    && let Some(a) = self.anchor_at(self.canvas.to_scene(at))
                {
                    // it's seen there at once
                    if let Some(x) = self.talk_mut().and_then(|x| x.threads.get_mut(&id)) {
                        x.anchor = a.clone();
                    }
                    self.change_thread(ctx, &id, json!({ "anchor": a }));
                }
            }
        }
        if let Some((a, c, _)) = &self.architecture.comments.new
            && a.diagram == d && a.draft == draft
            && let Some(at) = a.place(&m).map(|p| self.canvas.to_screen(p))
        {
            let new = Thread { id: "new".into(), category: *c, ..Default::default() };
            marker(ctx, &new, at, true);
            self.beside(ctx, at, |app, ui| app.new_comment(ui));
        } else if let (Some(id), Some(at)) = (open, beside) {
            self.beside(ctx, at, |app, ui| app.thread_view(ui, &id, true));
        }
    }

    fn place_comment(&mut self, ctx: &Context) {
        let r = self.canvas.rect;
        let area = egui::Area::new(egui::Id::unique("comment goes")).order(egui::Order::Background).fixed_pos(r.min).constrain(false);
        let resp = area.show(ctx, |ui| ui.allocate_rect(r, Sense::click())).inner.on_hover_cursor(egui::CursorIcon::Crosshair);
        egui::Area::new(egui::Id::unique("comment hint")).order(egui::Order::Foreground).anchor(Align2::CENTER_TOP, vec2(0.0, crate::ui::TOP + self.canvas.bar + 60.0)).interactable(false).show(ctx, |ui| {
            island(ui).show(ui, |ui| ui.label(t("arch.comment_where", "Click what your comment is about, or an empty place. Escape gives it up")));
        });
        if resp.clicked()
            && let Some(p) = resp.interact_pointer_pos()
            && let Some(a) = self.anchor_at(self.canvas.to_scene(p))
        {
            let c = &mut self.architecture.comments;
            (c.placing, c.fresh, c.problem) = (false, true, None);
            c.new = Some((a, Category::Comment, Writing::default()));
        }
    }

    /// Something next to a marker, where there's room.
    fn beside(&mut self, ctx: &Context, at: Pos2, show: impl FnOnce(&mut App, &mut Ui)) {
        let screen = self.canvas.free_rect();
        let x = if at.x + 34.0 + WIDTH + 24.0 < screen.right() { at.x + 34.0 } else { at.x - WIDTH - 34.0 };
        egui::Area::new(egui::Id::unique("comment")).order(egui::Order::Middle).fixed_pos(pos2(x, at.y - 40.0)).constrain_to(screen.shrink(6.0)).show(ctx, |ui| {
            island(ui).inner_margin(10).show(ui, |ui| {
                ui.set_width(WIDTH);
                show(self, ui);
            });
        });
    }

    fn may_settle(&self, t: &Thread) -> bool {
        self.may("comment") && (self.shared().is_some_and(|x| t.author() == Some(&x.account.user)) || self.may("change"))
    }

    fn new_comment(&mut self, ui: &mut Ui) {
        let Some((anchor, mut category, mut w)) = self.architecture.comments.new.clone() else { return };
        let people = self.talk().map(|x| x.people.clone()).unwrap_or_default();
        let ctx = ui.ctx().clone();
        let all: Vec<(Category, String)> = CATEGORIES.iter().map(|c| (*c, category_word(*c).to_string())).collect();
        if let Some(c) = pick(ui, "category", t("arch.category", "Category"), &category, &all) {
            category = c;
        }
        ui.add_space(3.0);
        let fresh = std::mem::take(&mut self.architecture.comments.fresh);
        let send = write_box(ui, "new comment", &mut w, &people, t("arch.write_comment", "Write a comment. @ mentions somebody"), fresh);
        self.architecture.comments.new = Some((anchor.clone(), category, w.clone()));
        self.trouble(ui);
        ui.horizontal(|ui| {
            let busy = self.architecture.comments.asked.is_some();
            let ready = !w.text.trim().is_empty() && !busy;
            if ui.add_enabled_ui(ready, |ui| first_button(ui, t("arch.send_comment", "Send"), vec2(76.0, 26.0)).clicked()).inner || send && ready {
                self.say_there(&ctx, Doing::New, "POST", "", json!({ "id": new_id(), "anchor": anchor, "category": category, "text": w.to_send(&people) }));
            }
            if ui.button(t("buttons.cancel", "Cancel")).clicked() {
                self.architecture.comments.new = None;
            }
        });
    }

    fn trouble(&self, ui: &mut Ui) {
        if let Some(p) = &self.architecture.comments.problem {
            let red = bad(ui);
            wrapped(ui, &visual(p), |t| t.color(red).size(12.5));
        }
    }

    /// All that was said to one thing, and a place for more.
    fn thread_view(&mut self, ui: &mut Ui, id: &str, on_diagram: bool) {
        let Some(t0) = self.talk().and_then(|x| x.threads.get(id).cloned()) else { return };
        let ctx = ui.ctx().clone();
        let (me, admin) = (self.shared().map(|x| x.account.user.clone()).unwrap_or_default(), self.may("manage"));
        let people = self.talk().map(|x| x.people.clone()).unwrap_or_default();
        let (busy, settle, comment) = (self.architecture.comments.asked.is_some(), self.may_settle(&t0), self.may("comment"));
        let mut patch = None;
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(18.0, 24.0), Sense::hover());
            icons::paint(ui.painter(), square(r.center().x, r, 16.0), category_icon(t0.category), category_color(t0.category), 1.4);
            ui.label(RichText::new(category_word(t0.category)).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                if on_diagram && icon_button(ui, icons::CLOSE, t("buttons.close", "Close"), false, true, 24.0, "").clicked() {
                    self.architecture.comments.open = None;
                }
                let b = icon_button(ui, icons::MORE, t("arch.about_comment", "More about this comment"), false, true, 24.0, "");
                egui::Popup::menu(&b).show(|ui| {
                    ui.set_width(190.0);
                    if on_diagram && item(ui, t("arch.all_comments", "All comments"), "") {
                        self.turn_to(Page::Comments);
                        let c = &mut self.architecture.comments;
                        (c.tab, c.chosen) = (Tab::Open, Some(id.into()));
                    }
                    if settle {
                        if item(ui, if t0.pinned { t("arch.unpin_comment", "Don't keep it at the top") } else { t("arch.pin_comment", "Keep it at the top") }, "") {
                            patch = Some(json!({ "pinned": !t0.pinned }));
                        }
                        if self.there().is_some() && t0.task.is_none() && item(ui, t("arch.make_task", "Make it a task"), "") {
                            patch = Some(json!({ "task": {} }));
                        }
                        ui.separator();
                        for c in CATEGORIES.iter().filter(|c| **c != t0.category) {
                            if item(ui, &fill("arch.make_it", "Make it: {category}", &[("category", category_word(*c))]), "") {
                                patch = Some(json!({ "category": c }));
                            }
                        }
                    }
                    if comment && (admin || t0.messages.iter().all(|m| m.user == me)) {
                        ui.separator();
                        if danger_item(ui, t("arch.delete_comment", "Delete all of it")) {
                            self.say_there(&ctx, Doing::Delete(id.into()), "DELETE", &format!("/{id}"), json!({}));
                        }
                    }
                });
                let (icon, label) = if t0.resolved.is_some() { (icons::UNDO, t("arch.reopen_comment", "Open it again")) } else { ("M3 10.5 L8 15.5 L17 5", t("arch.resolve_comment", "Resolve")) };
                if comment && icon_button(ui, icon, label, false, !busy, 24.0, "").clicked() {
                    patch = Some(json!({ "resolved": t0.resolved.is_none() }));
                }
            });
        });
        if let Some(v) = patch {
            self.change_thread(&ctx, id, v);
        }
        self.task_line(ui, &t0, settle && !busy);
        if let Some(at) = t0.resolved {
            let who = t0.resolved_by.clone().unwrap_or_default();
            ui.label(RichText::new(visual(&fill("arch.resolved_by", "Resolved {when} by {who}", &[("when", &super::history::when(at)), ("who", &who)]))).size(12.0).weak());
        }
        // what's written stays in sight, however much was said. On the page all of it scrolls
        let said = |a: &mut App, ui: &mut Ui| {
            for m in &t0.messages {
                ui.push_id(&m.id, |ui| a.message_view(ui, &t0, m, &me, admin, &people));
            }
        };
        if on_diagram {
            egui::ScrollArea::vertical().max_height(300.0).min_scrolled_height(300.0).stick_to_bottom(true).show(ui, |ui| said(self, ui));
        } else {
            said(self, ui);
        }
        if !comment {
            return;
        }
        ui.add_space(5.0);
        let c = &mut self.architecture.comments;
        if c.reply_to.as_deref() != Some(id) {
            (c.reply_to, c.reply, c.problem) = (Some(id.into()), Writing::default(), None);
        }
        let mut w = std::mem::take(&mut c.reply);
        let send = write_box(ui, "answer", &mut w, &people, t("arch.write_answer", "Answer. @ mentions somebody"), false);
        let ready = !w.text.trim().is_empty() && !busy;
        let press = !w.text.is_empty() && ui.add_enabled_ui(ready, |ui| first_button(ui, t("arch.answer", "Answer"), vec2(80.0, 26.0)).clicked()).inner;
        if ready && (press || send) {
            self.say_there(&ctx, Doing::Answer, "POST", &format!("/{id}/messages"), json!({ "id": new_id(), "text": w.to_send(&people) }));
        }
        self.architecture.comments.reply = w;
        self.trouble(ui);
    }

    fn message_view(&mut self, ui: &mut Ui, th: &Thread, m: &Message, me: &str, admin: bool, people: &[Reader]) {
        let ctx = ui.ctx().clone();
        ui.add_space(5.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            super::sharing::avatar(ui, &m.user, &m.name, 18.0);
            ui.label(RichText::new(visual(&m.name)).size(12.5).strong());
            let mut about = super::history::when(m.time);
            if m.edited.is_some() {
                about = format!("{about}, {}", t("arch.edited", "edited"));
            }
            ui.label(RichText::new(about).size(11.5).weak());
            let first = th.id == m.id;
            if m.user == me || admin && !first {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let b = icon_button(ui, icons::MORE, t("arch.about_message", "More about what was said"), false, true, 20.0, "");
                    egui::Popup::menu(&b).show(|ui| {
                        ui.set_width(130.0);
                        if m.user == me && item(ui, t("arch.edit_message", "Edit"), "") {
                            self.architecture.comments.editing = Some((m.id.clone(), Writing::of(m, th)));
                        }
                        if !first && danger_item(ui, t("arch.delete", "Delete")) {
                            self.say_there(&ctx, Doing::Other, "DELETE", &format!("/{}/messages/{}", th.id, m.id), json!({}));
                        }
                    });
                });
            }
        });
        match self.architecture.comments.editing.clone().filter(|e| e.0 == m.id) {
            None => wrapped(ui, &visual(&with_names(&m.text, |u| th.people.get(u).cloned())), |t| t.size(13.5)),
            Some((id, mut w)) => {
                let send = write_box(ui, "edit", &mut w, people, "", false);
                let mut keep = true;
                ui.horizontal(|ui| {
                    let ready = !w.text.trim().is_empty() && self.architecture.comments.asked.is_none();
                    if ui.add_enabled_ui(ready, |ui| first_button(ui, t("arch.keep_edit", "Save"), vec2(64.0, 24.0)).clicked()).inner || send && ready {
                        self.say_there(&ctx, Doing::Edit, "PATCH", &format!("/{}/messages/{id}", th.id), json!({ "text": w.to_send(people) }));
                    }
                    keep = !ui.button(t("buttons.cancel", "Cancel")).clicked();
                });
                self.architecture.comments.editing = keep.then_some((id, w));
            }
        }
    }

    // -------------------------------------------------------------------------- the page

    fn listed_threads(&self, m: &Model, tab: Tab) -> Vec<Thread> {
        let (Some(x), Some(me)) = (self.talk(), self.shared().map(|x| x.account.user.clone())) else { return vec![] };
        let (domain, c) = (self.chosen_domain(), &self.architecture.comments);
        let wanted = plain_name(&c.search);
        let fits = |t: &&Thread| {
            let on = match tab {
                Tab::Open => t.resolved.is_none(),
                Tab::Mentioned => t.resolved.is_none() && t.mentions(&me),
                Tab::Resolved => t.resolved.is_some(),
                Tab::Inbox | Tab::Tasks => false,
            };
            let text = || t.messages.iter().map(|m| format!("{} {}", m.name, with_names(&m.text, |u| t.people.get(u).cloned()))).collect::<Vec<_>>().join(" ");
            on && c.category.is_none_or(|c| c == t.category)
                && domain.as_ref().is_none_or(|d| t.anchor.domain(m).is_some_and(|x| x == d))
                && (wanted.is_empty() || plain_name(&format!("{} {}", t.about, text())).contains(&wanted))
        };
        let mut all: Vec<Thread> = x.threads.values().filter(fits).cloned().collect();
        all.sort_by_key(|t| (std::cmp::Reverse(t.pinned), std::cmp::Reverse(t.last()), t.id.clone()));
        all
    }

    pub(super) fn comments_page(&mut self, ui: &mut Ui) {
        self.look_after_comments(&ui.ctx().clone());
        let Some(m) = self.session().map(|s| s.current().clone()) else { return };
        let Some(unseen) = self.talk().map(Talk::unseen) else {
            ui.label(RichText::new(t("arch.comments_shared", "Comments are for landscapes on a server")).weak());
            return;
        };
        ui.horizontal_wrapped(|ui| {
            let count = |tab| self.listed_threads(&m, tab).len();
            let all = [
                (Tab::Open, fill("arch.tab_open", "Open ({n})", &[("n", &count(Tab::Open).to_string())])),
                (Tab::Mentioned, fill("arch.tab_mentioned", "Mentioned ({n})", &[("n", &count(Tab::Mentioned).to_string())])),
                (Tab::Resolved, fill("arch.tab_resolved", "Resolved ({n})", &[("n", &count(Tab::Resolved).to_string())])),
                (Tab::Tasks, fill("arch.tab_tasks", "Tasks ({n})", &[("n", &self.my_tasks().to_string())])),
                (Tab::Inbox, fill("arch.tab_inbox", "For you ({n})", &[("n", &unseen.to_string())])),
            ];
            for (tab, name) in all {
                if ui.selectable_label(self.architecture.comments.tab == tab, name).clicked() {
                    (self.architecture.comments.tab, self.architecture.comments.chosen) = (tab, None);
                }
            }
            ui.add_space(8.0);
            // the other two have their own, or none
            if !matches!(self.architecture.comments.tab, Tab::Inbox | Tab::Tasks) {
                looker(ui, &mut self.architecture.comments.search, t("arch.search_comments", "Search comments..."));
                let words: Vec<(Category, String)> = CATEGORIES.iter().map(|c| (*c, category_word(*c).to_string())).collect();
                narrow(ui, "f category", t("arch.category_filter", "Filter by category"), &mut self.architecture.comments.category, t("arch.any_category", "Any category"), words, 124.0);
                ui.scope(|ui| {
                    ui.set_max_width(160.0);
                    self.domain_pick(ui, "domain of comments");
                });
            }
            if self.architecture.comments.tab == Tab::Inbox && unseen > 0 {
                at_right(ui, 120.0, |ui| {
                    if ui.button(t("arch.all_seen", "All seen")).clicked() {
                        self.note_seen(&ui.ctx().clone(), None);
                    }
                });
            }
        });
        ui.add_space(4.0);
        if self.architecture.comments.tab == Tab::Inbox {
            self.mails_line(ui);
            return self.inbox_list(ui);
        }
        if self.architecture.comments.tab == Tab::Tasks {
            return self.tasks_part(ui, &m);
        }
        self.split(ui, |a, ui| a.comment_list(ui, &m), |a, ui| match a.architecture.comments.chosen.clone() {
            Some(id) => a.comment_details(ui, &m, &id),
            None => {
                ui.label(RichText::new(t("arch.choose_comment", "Click a comment to read all of it. A double click goes to where it is.")).weak());
            }
        });
    }

    /// One in a line of a list about something else. Tells whether it was clicked.
    pub(super) fn comment_line(&self, ui: &mut Ui, id: &str) -> bool {
        let Some(th) = self.talk().and_then(|x| x.threads.get(id)) else { return false };
        let text = th.messages.first().map(|m| format!("{}: {}", m.name, with_names(&m.text, |u| th.people.get(u).cloned()))).unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" ");
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 21.0), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &text));
        let v = ui.visuals();
        if resp.hovered() || resp.has_focus() {
            ui.painter().rect_filled(r, 5.0, v.widgets.inactive.bg_fill);
        }
        icons::paint(ui.painter(), square(r.left() + 29.0, r, 12.0), category_icon(th.category), category_color(th.category), 1.3);
        super::table::cell(ui.painter(), r.with_min_x(r.left() + 40.0).with_max_x(r.right() - 4.0), &visual(&text), v.text_color(), 12.0);
        resp.clicked()
    }

    fn comment_list(&mut self, ui: &mut Ui, m: &Model) {
        let all = self.listed_threads(m, self.architecture.comments.tab);
        if all.is_empty() {
            ui.label(RichText::new(if self.talk().is_some_and(|x| x.known) { t("arch.no_comments", "There are none here") } else { t("arch.asking", "Asking the server…") }).weak());
        }
        let ctx = ui.ctx().clone();
        egui::ScrollArea::vertical().auto_shrink(false).show_rows(ui, 48.0, all.len(), |ui, seen| {
            for th in &all[seen] {
                let first = th.messages.first();
                let text = first.map(|m| with_names(&m.text, |u| th.people.get(u).cloned())).unwrap_or_default().replace('\n', " ");
                let gone = self.session().is_none_or(|s| s.model_of(&th.anchor.draft.clone().map_or(Showing::Current, Showing::Draft)).and_then(|m| th.anchor.place(m)).is_none());
                let mut about = format!("{}  ·  {}  ·  {}", th.about, first.map(|m| m.name.as_str()).unwrap_or_default(), super::overview::ago(th.last()));
                if th.messages.len() > 1 {
                    about = format!("{about}  ·  {}", fill("arch.n_answers", "answers: {n}", &[("n", &(th.messages.len() - 1).to_string())]));
                }
                if gone {
                    about = format!("{about}  ·  {}", t("arch.anchor_gone", "what it was on is gone"));
                }
                let on = self.architecture.comments.chosen.as_ref() == Some(&th.id);
                let resp = row(ui, category_icon(th.category), category_color(th.category), &text, &about, on, th.pinned);
                if resp.double_clicked() {
                    self.show_thread(&ctx, &th.id);
                } else if resp.clicked() {
                    self.architecture.comments.chosen = Some(th.id.clone());
                    self.note_seen(&ctx, Some(&th.id));
                }
            }
        });
    }

    pub(super) fn comment_details(&mut self, ui: &mut Ui, m: &Model, id: &str) {
        let Some(th) = self.talk().and_then(|x| x.threads.get(id).cloned()) else { return };
        let ctx = ui.ctx().clone();
        let to = th.anchor.draft.clone().map_or(Showing::Current, Showing::Draft);
        let there = self.session().is_some_and(|s| s.model_of(&to).is_some_and(|m| th.anchor.place(m).is_some()));
        ui.label(RichText::new(visual(&th.about)).size(17.0));
        let mut on = m.diagrams.get(&th.anchor.diagram).map(|d| d.name.clone()).unwrap_or_default();
        if let Some(d) = th.anchor.draft.as_ref().and_then(|d| self.session()?.draft(d)) {
            on = fill("arch.on_in_proposal", "{diagram}, in the proposal {proposal}", &[("diagram", &on), ("proposal", &d.name)]);
            if d.status != DraftStatus::InProgress {
                on = format!("{on} ({})", t("arch.closed", "closed"));
            }
        }
        if !there {
            wrapped(ui, t("arch.anchor_gone_about", "What this was on isn't there any more. It can still be read and answered."), |t| t.size(12.5).weak());
        } else if th.resolved.is_none() && Self::way(ui, icons::DIAGRAM, &visual(&fill("arch.show_on", "Show on {name}", &[("name", &on)])), true) {
            return self.show_thread(&ctx, id);
        }
        ui.add_space(4.0);
        self.thread_view(ui, id, false);
    }

    fn inbox_list(&mut self, ui: &mut Ui) {
        let all = self.talk().map(|x| x.inbox.clone()).unwrap_or_default();
        if all.is_empty() {
            ui.label(RichText::new(t("arch.nothing_for_you", "Nobody mentioned you or answered you yet, and nothing that you follow was changed")).weak());
        }
        let ctx = ui.ctx().clone();
        let here = self.shared().map(|x| (x.account.server.clone(), x.landscape.clone())).unwrap_or_default();
        egui::ScrollArea::vertical().auto_shrink(false).show_rows(ui, 48.0, all.len(), |ui, seen| {
            for n in &all[seen] {
                let v = [("who", &*n.by), ("about", &*n.about)];
                let other = !n.what.is_empty();
                let title = match n.kind.as_str() {
                    _ if other => super::following::told_line(n, false),
                    "mention" => fill("arch.n_mention", "{who} mentioned you, about {about}", &v),
                    "reply" => fill("arch.n_reply", "{who} answered, about {about}", &v),
                    _ => fill("arch.n_resolved", "{who} resolved a comment about {about}", &v),
                };
                let text = if n.what.is_empty() || matches!(n.what.as_str(), "task" | "proposal") { n.text.replace('\n', " ") } else { super::following::fields_line(n) };
                let about = format!("{}  ·  {}  ·  {text}", n.within, super::overview::ago(n.time));
                let ink = if n.seen { ui.visuals().weak_text_color() } else { accent(ui.visuals().dark_mode) };
                let icon = super::following::icon_of(&n.what).unwrap_or(TALK);
                if row(ui, icon, ink, &title, &about, false, !n.seen).clicked() {
                    if other && n.what != "task" {
                        self.open_told(&ctx, n);
                    } else if n.landscape == here.1 {
                        self.show_thread(&ctx, &n.thread);
                    } else {
                        self.architecture.comments.wanted = Some(n.thread.clone());
                        self.open_shared(&ctx, &here.0, &n.landscape);
                    }
                }
            }
        });
    }

    // ------------------------------------------------------------------------- how it is

    /// What isn't right with a landscape, or isn't known, with a way to each of it.
    pub(super) fn health_page(&mut self, ui: &mut Ui) {
        self.look_after_comments(&ui.ctx().clone());
        let Some((m, g)) = self.session().map(|s| (s.model().clone(), s.graph().clone())) else { return };
        let ctx = ui.ctx().clone();
        if let Some(d) = self.health_diagram() {
            return self.diagram_health(ui, &d);
        }
        let domain = self.chosen_domain();
        ui.scope(|ui| {
            ui.set_max_width(200.0);
            self.domain_pick(ui, "domain of the health");
        });
        ui.add_space(6.0);
        let scores = self.scores(&domain.clone().map_or(About::All, About::Domain));
        let mut to = None;
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let width = ((ui.available_width() - 30.0) / 2.0).min(460.0);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 30.0;
                ui.vertical(|ui| {
                    ui.set_width(width);
                    if let Some(s) = &scores {
                        self.complete_part(ui, s);
                        ui.add_space(4.0);
                    }
                    self.findings_way(ui);
                    for (kind, title) in [(Kind::Object, t("arch.objects", "Objects")), (Kind::Connection, t("arch.connections", "Connections"))] {
                        let gaps = inventory::gaps(&m, &g, kind, domain.as_ref());
                        let n: usize = gaps.iter().map(|g| g.1).sum();
                        ui.label(RichText::new(title).size(15.0).strong());
                        if n == 0 {
                            ui.label(RichText::new(t("arch.all_known", "Nothing is missing")).weak());
                        }
                        for (gap, n) in gaps.into_iter().filter(|g| g.1 > 0) {
                            if Self::way(ui, icons::PENCIL, &format!("{}: {n}", gap_word(gap)), true) {
                                let mut f = Filter::default();
                                gap.set(&mut f, true);
                                to = Some((if kind == Kind::Object { Page::Objects } else { Page::Connections }, f));
                            }
                        }
                        ui.add_space(10.0);
                    }
                    self.deployment_health(ui, &m, &g, domain.as_deref());
                });
                ui.vertical(|ui| {
                    ui.set_width(width);
                    if let Some(s) = &scores {
                        self.right_part(ui, s);
                        ui.add_space(8.0);
                    }
                    ui.label(RichText::new(t("arch.said_about_it", "What people say")).size(15.0).strong());
                    let Some(x) = self.talk() else {
                        wrapped(ui, t("arch.comments_shared", "Comments are for landscapes on a server"), |t| t.weak());
                        return;
                    };
                    let mut open: Vec<Thread> = open_in(x.threads.values(), &m, domain.as_deref()).cloned().collect();
                    open.sort_by_key(|t| std::cmp::Reverse(t.last()));
                    let (known, all) = (x.known, open.len());
                    ui.label(RichText::new(if known { fill("arch.n_open", "Open: {n}", &[("n", &all.to_string())]) } else { t("arch.asking", "Asking the server…").into() }).weak());
                    let mut show = None;
                    for c in [Category::Inaccuracy, Category::Question, Category::Todo, Category::Idea, Category::Comment] {
                        let l: Vec<&Thread> = open.iter().filter(|t| t.category == c).collect();
                        if l.is_empty() {
                            continue;
                        }
                        head(ui, &format!("{}: {}", category_word(c), l.len()));
                        for th in l.iter().take(if c.is_a_problem() { 8 } else { 3 }) {
                            let text = th.messages.first().map(|m| with_names(&m.text, |u| th.people.get(u).cloned())).unwrap_or_default().replace('\n', " ");
                            if row(ui, category_icon(c), category_color(c), &text, &th.about, false, false).clicked() {
                                show = Some(th.id.clone());
                            }
                        }
                    }
                    if let Some(id) = show {
                        self.show_thread(&ctx, &id);
                    }
                    if all > 0 && ui.button(t("arch.all_comments", "All comments")).clicked() {
                        (self.architecture.comments.tab, self.architecture.comments.chosen) = (Tab::Open, None);
                        self.turn_to(Page::Comments);
                    }
                });
            });
            Self::how_scored(ui);
        });
        if let Some((page, f)) = to {
            self.show_rows(page, f);
        }
    }
}

/// The marker of one, whose point is at a place.
fn marker(ctx: &Context, th: &Thread, at: Pos2, on: bool) -> egui::Response {
    let size = if on { 32.0 } else { 28.0 };
    let area = egui::Area::new(egui::Id::unique(("marker", &th.id))).order(egui::Order::Middle).fixed_pos(at - vec2(0.0, size)).constrain(false);
    area.show(ctx, |ui| {
        let (r, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click_and_drag());
        let by = th.messages.first().map(|m| m.name.clone()).unwrap_or_default();
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, fill("arch.marker", "{category} by {who} on {about}", &[("category", category_word(th.category)), ("who", &by), ("about", &th.about)])));
        let c = category_color(th.category);
        let radius = (size / 2.0) as u8;
        ui.painter().rect(r, egui::CornerRadius { nw: radius, ne: radius, se: radius, sw: 2 }, c, egui::Stroke::new(if on { 2.5 } else { 1.5 }, Color32::WHITE), egui::StrokeKind::Inside);
        icons::paint(ui.painter(), Rect::from_center_size(r.center(), vec2(15.0, 15.0)), category_icon(th.category), Color32::WHITE, 1.5);
        if th.messages.len() > 1 {
            let at = r.right_top() + vec2(-1.0, 3.0);
            ui.painter().circle(at, 8.0, Color32::WHITE, egui::Stroke::new(1.2, c));
            ui.painter().text(at, Align2::CENTER_CENTER, th.messages.len().min(99).to_string(), FontId::proportional(10.0), c);
        }
        resp
    }).inner
}

/// The text of a pinned one. It's above what the marker is on, so that it doesn't cover a name, with a line to the marker, and above
/// others that are there already. Tells whether it was clicked.
fn pinned_text(ctx: &Context, th: &Thread, at: Pos2, top: f32, seen: Rect, there: &mut Vec<Rect>) -> bool {
    const WIDE: f32 = 190.0;
    let text = th.messages.first().map(|m| with_names(&m.text, |u| th.people.get(u).cloned())).unwrap_or_default();
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.is_empty() {
        return false;
    }
    let v = ctx.global_style().visuals.clone();
    let mut job = egui::text::LayoutJob::simple(visual(&text), FontId::proportional(12.5), v.text_color(), WIDE);
    job.wrap.max_rows = 3;
    let g = ctx.fonts_mut(|f| f.layout_job(job));
    let size = g.size() + vec2(16.0, 10.0);
    let x = at.x.min(seen.right() - size.x - 8.0).max(seen.left() + 8.0);
    let mut r = Rect::from_min_size(pos2(x, top.min(at.y - 30.0) - 10.0 - size.y), size);
    while let Some(o) = there.iter().find(|o| o.intersects(r)) {
        r = r.translate(vec2(0.0, o.top() - 5.0 - r.bottom()));
    }
    there.push(r);
    let ink = category_color(th.category);
    let area = egui::Area::new(egui::Id::unique(("pinned text", &th.id))).order(egui::Order::Middle).constrain(false).fixed_pos(r.min);
    area.show(ctx, |ui| {
        let (r, resp) = ui.allocate_exact_size(size, Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, fill("arch.pinned_comment", "Pinned: {text}", &[("text", &text)])));
        ctx.layer_painter(ui.layer_id()).line_segment([pos2((at.x + 14.0).clamp(r.left() + 6.0, r.right() - 6.0), r.bottom()), at + vec2(14.0, -28.0)], egui::Stroke::new(1.2, ink));
        ui.painter().rect(r, 6.0, v.panel_fill, egui::Stroke::new(if resp.hovered() || resp.has_focus() { 2.0 } else { 1.2 }, ink), egui::StrokeKind::Inside);
        ui.painter().galley(r.min + vec2(8.0, 5.0), g, v.text_color());
        resp.clicked()
    })
    .inner
}

pub(super) fn row(ui: &mut Ui, icon: &str, ink: Color32, title: &str, about: &str, on: bool, star: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, title));
    let v = ui.visuals();
    if on || resp.hovered() || resp.has_focus() {
        ui.painter().rect_filled(r, 6.0, if on { v.widgets.active.bg_fill } else { v.widgets.inactive.bg_fill });
    }
    icons::paint(ui.painter(), square(r.left() + 16.0, r, 17.0), icon, ink, 1.4);
    let line = |a: f32, b: f32| Rect::from_min_max(pos2(r.left() + 34.0, r.top() + a), pos2(r.right() - 24.0, r.top() + b));
    super::table::cell(ui.painter(), line(4.0, 24.0), &visual(title), v.text_color(), 13.5);
    super::table::cell(ui.painter(), line(23.0, 42.0), &visual(about), v.weak_text_color(), 12.0);
    if star {
        icons::paint(ui.painter(), square(r.right() - 13.0, r, 13.0), icons::STAR, ink, 1.4);
    }
    resp
}

/// A box to write in, that offers people after an @. Tells whether it's to be sent, which Ctrl+Enter does.
fn write_box(ui: &mut Ui, salt: &str, w: &mut Writing, people: &[Reader], hint: &str, fresh: bool) -> bool {
    let id = ui.make_persistent_id(salt);
    let has = ui.memory(|m| m.has_focus(id));
    let offered = if has { offers(ui.ctx(), id, &w.text, people) } else { None };
    // while there's somebody to pick, Tab does that
    let take = offered.is_some() && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Tab));
    let send = has && ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, Key::Enter));
    let edit = egui::TextEdit::multiline(&mut w.text).id(id).desired_rows(2).desired_width(f32::INFINITY).hint_text(hint).char_limit(9000).margin(egui::Margin::symmetric(8, 5));
    let resp = ui.add(edit);
    let label = if hint.is_empty() { t("arch.edit_message", "Edit") } else { hint };
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, label));
    if fresh {
        resp.request_focus();
    }
    let Some((from, to, l)) = offered else { return send };
    let mut picked = take.then(|| l[0].clone());
    for p in &l {
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, fill("arch.mention", "Mention {name}", &[("name", &p.name)])));
        let v = ui.visuals();
        if resp.hovered() || p == &l[0] {
            ui.painter().rect_filled(r, 5.0, v.widgets.inactive.bg_fill);
        }
        super::table::cell(ui.painter(), r.shrink2(vec2(8.0, 0.0)), &visual(&p.name), v.text_color(), 13.0);
        if resp.clicked() {
            picked = Some(p.clone());
        }
    }
    if let Some(p) = picked {
        let chars: Vec<char> = w.text.chars().collect();
        let before: String = chars[..from].iter().collect();
        let after: String = chars[to..].iter().collect();
        w.text = format!("{before}@{} {}", p.name, after.trim_start_matches(' '));
        let at = from + p.name.chars().count() + 2;
        w.picked.retain(|x| x.name != p.name);
        w.picked.push(p);
        if let Some(mut s) = egui::TextEdit::load_state(ui.ctx(), id) {
            s.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(at))));
            s.store(ui.ctx(), id);
        }
        ui.memory_mut(|m| m.request_focus(id));
    }
    send
}

/// From where to where a name is being written, and who it could be.
fn offers(ctx: &Context, id: egui::Id, text: &str, people: &[Reader]) -> Option<(usize, usize, Vec<Reader>)> {
    let at: usize = egui::TextEdit::load_state(ctx, id)?.cursor.char_range()?.primary.index.into();
    let chars: Vec<char> = text.chars().collect();
    let at = at.min(chars.len());
    let from = (0..at).rev().take(40).find(|i| chars[*i] == '@')?;
    if from > 0 && chars[from - 1].is_alphanumeric() || chars[from..at].contains(&'\n') {
        return None;
    }
    let wanted: String = chars[from + 1..at].iter().collect();
    // it's done already
    if people.iter().any(|p| wanted.starts_with(&format!("{} ", p.name))) {
        return None;
    }
    let wanted = plain_name(&wanted);
    let mut l: Vec<Reader> = people.iter().filter(|p| plain_name(&p.name).split(' ').enumerate().any(|(i, _)| plain_name(&p.name).splitn(i + 1, ' ').last().is_some_and(|r| r.starts_with(&wanted)))).cloned().collect();
    l.sort();
    l.truncate(5);
    (!l.is_empty()).then_some((from, at, l))
}

#[test]
fn names_become_people() {
    let r = |n: &str, u: &str| Reader { name: n.into(), user: u.into() };
    let people = [r("Ben", "b"), r("Ben Baker", "bb"), r("Eve", "e1"), r("Eve", "e2")];
    let w = |s: &str| Writing { text: s.into(), picked: vec![] }.to_send(&people);
    assert_eq!(w("@Ben Baker and @Ben, look"), "<@bb> and <@b>, look");
    assert_eq!(w("mail@Ben @Benno @Eve"), "mail@Ben @Benno @Eve");
    let two = Writing { text: "@Eve".into(), picked: vec![r("Eve", "e2")] };
    assert_eq!(two.to_send(&people), "<@e2>");
    let t = Thread { people: [("e2".to_string(), "Eve".to_string())].into(), ..Default::default() };
    let m = Message { text: "Ask <@e2>".into(), ..Default::default() };
    assert_eq!((Writing::of(&m, &t).text.as_str(), Writing::of(&m, &t).to_send(&people).as_str()), ("Ask @Eve", "Ask <@e2>"));
}
