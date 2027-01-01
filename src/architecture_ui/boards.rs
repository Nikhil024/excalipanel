//! Boards that are open (D10): what others do there and where they are, what waits to be sent, and the objects of landscapes that are on them. They're
//! drawn on like any other drawing. How it travels is in `crate::shared::board`, and how it's put together in `crate::board`.

use super::sharing::{CLOUD, Link, Person, avatar, host};
use super::{App, ArchitectureDialog};
use crate::app::Dialog;
use crate::board::mirror::{Mirror, Writing, in_order};
use crate::board::reference::{Now, Reference, reference};
use crate::board::steps::Steps;
use crate::canvas::Canvas;
use crate::editor::{Editor, Snapshot};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::{FileData, Files, Scene};
use crate::shared::board::{BoardInfo, Line, Said, fetch, image, info};
use crate::shared::{Account, Trouble, asking};
use crate::ui::{accent, bad, danger_item, first_button, icon_button, island, item};
use egui::{Align2, Context, FontId, Rect, RichText, Sense, Ui, vec2};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::Receiver;
use std::time::Duration;
use web_time::Instant;

type Id = String;
type Coming<T> = Receiver<Result<T, Trouble>>;

/// How long it's believed what objects are called.
const NAMES: Duration = Duration::from_secs(60);

/// A board that's open in a tab.
pub struct OpenBoard {
    pub account: Account,
    pub id: Id,
    /// The database of the server that this is a copy of.
    of: String,
    pub info: BoardInfo,
    pub mirror: Mirror,
    line: Option<Line>,
    pub link: Link,
    /// When to try once more after there was no answer.
    again: Option<Instant>,
    /// By the window that they're in.
    pub here: BTreeMap<Id, Person>,
    /// Images that are on both sides, or were asked for.
    images: BTreeSet<Id>,
    /// What the objects on it are called, for whoever is signed in.
    pub names: BTreeMap<Reference, Now>,
    named: Option<(Instant, u64)>,
    /// The state that was written down last, and when.
    kept: Option<(u64, u64)>,
    kept_at: Instant,
    /// How long that took.
    keeping: Duration,
    told: Option<(Value, Instant)>,
}

/// What came with opening one.
struct Opened {
    info: BoardInfo,
    whole: crate::board::mirror::Whole,
    files: Files,
}

/// A board that's to be brought into a landscape, once that's there.
struct Bringing {
    server: String,
    landscape: Id,
    board: Id,
    coming: Option<Coming<Scene>>,
}

/// What goes on that has to do with boards, whichever is in front.
#[derive(Default)]
pub struct Boards {
    opening: Option<(Coming<Opened>, Account, Id)>,
    bringing: Option<Bringing>,
    /// Whether the address of the page says that one is to be opened.
    pub(crate) list: super::boards_window::List,
    /// What a page shows after the board is gone, or a file instead of a tab.
    lost: Vec<(String, Snapshot, Files)>,
}

enum Ended {
    Gone,
    SignedOut,
    /// What was done here can't be done there, for this reason.
    Refused(String),
}

impl OpenBoard {
    fn files_used(ed: &Editor) -> BTreeSet<Id> {
        ed.elements().iter().filter_map(|e| e.file_id.clone()).collect()
    }

    /// The server keeps an image only for as long as something shows it there. One that's here and isn't shown there is sent again if it's needed.
    fn let_go_of_images(&mut self, ed: &Editor) {
        let there = self.mirror.images();
        self.images.retain(|i| there.contains(i) || !ed.scene.files.contains_key(i));
    }

    fn reconnect(&mut self, ctx: &Context) {
        let l = Line::open(ctx, self.account.clone(), &self.id, self.mirror.seq, &self.of);
        l.asked(self.mirror.asked());
        (self.line, self.link) = (Some(l), Link::Connecting);
        self.mirror.got_no_answer();
    }

    /// Takes what the server tells. `notes` is what's said about it.
    fn hear(&mut self, ed: &mut Editor, canvas: &mut Canvas) -> Option<Ended> {
        let mut ended = None;
        while let Some(said) = self.line.as_ref().and_then(Line::next) {
            let mut odd = vec![];
            let writing = canvas.editing.as_mut().map(|t| Writing { id: &t.id, text: &mut t.text });
            match said {
                Said::Info(i) => {
                    self.mirror.can_change = i.may("change");
                    self.info = *i;
                    (self.kept, self.named) = (None, None);
                }
                Said::Online => (self.link, self.again) = (Link::Online, None),
                Said::Offline(why) => {
                    self.link = Link::Offline(why);
                    self.mirror.got_no_answer();
                    self.here.clear();
                }
                Said::News(n) => {
                    odd = self.mirror.take(&n, ed, writing);
                    if !n.gone.is_empty() {
                        self.let_go_of_images(ed);
                    }
                }
                Said::Whole(w, done) => {
                    self.of = w.of.clone();
                    odd = self.mirror.take_whole(&w, &done, ed, writing);
                    self.let_go_of_images(ed);
                    self.kept = None;
                }
                Said::Done(id, seq) => self.mirror.was_done(&id, seq),
                Said::Late(id, seq) => self.mirror.was_late(&id, seq),
                Said::Refused(id, why) => {
                    self.mirror.was_late(&id, 0);
                    ended = Some(Ended::Refused(why));
                }
                Said::Unanswered => {
                    self.mirror.got_no_answer();
                    self.again = Some(Instant::now() + Duration::from_secs(3));
                }
                Said::NoImage(id) => drop(self.images.remove(&id)),
                Said::Image(f) => {
                    for e in ed.elements().iter().filter(|e| e.file_id.as_ref() == Some(&f.id)) {
                        canvas.draw_anew(&e.id);
                    }
                    ed.scene.files.insert(f.id.clone(), Arc::new(*f));
                    self.kept = None;
                }
                Said::Presence(v) => match Person::told(&v) {
                    (at, None) => drop(self.here.remove(&at)),
                    (at, Some(p)) if self.line.as_ref().is_some_and(|l| l.at != at) => drop(self.here.insert(at, p)),
                    _ => {}
                },
                Said::References(all) => self.names.extend(all),
                Said::NoAccess => ended = Some(Ended::Gone),
                Said::SignedOut => ended = Some(Ended::SignedOut),
            }
            if !odd.is_empty() {
                for id in odd {
                    if let Some(text) = ed.get(&id).map(|e| e.source_text().to_string()) {
                        ed.set_text(&id, &text);
                    }
                }
                if canvas.editing.is_none() {
                    ed.leave_as_is();
                }
            }
            if ended.is_some() {
                break;
            }
        }
        self.here.retain(|_, p| p.is_here());
        // also what's done only after they were told, such as the end of a text
        if ended.is_none() && self.link == Link::Online && !self.mirror.can_change && self.mirror.waiting(ed) > 0 {
            ended = Some(Ended::Refused(t("board.only_look_now", "You may only look at this board now.").into()));
        }
        ended
    }

    /// Sends what's next, asks for what's missing, and keeps a copy on this computer now and then.
    fn tell(&mut self, ed: &Editor, shelf: Option<&crate::shared::Shelf>) {
        let changes = ed.together.as_ref().map_or(0, |s| s.changes);
        if self.link == Link::Online
            && let Some(l) = &self.line
        {
            if self.again.is_none_or(|t| Instant::now() >= t)
                && let Some(c) = self.mirror.to_send(ed)
            {
                // what it shows comes first
                let shown: BTreeSet<Id> = c.elements.iter().filter_map(|e| e["fileId"].as_str().map(Id::from)).collect();
                for i in shown {
                    if !self.images.contains(&i)
                        && let Some(f) = ed.scene.files.get(&i)
                    {
                        l.put_image(f.clone());
                        self.images.insert(i);
                    }
                }
                self.again = None;
                l.asked(self.mirror.asked());
                l.change(c);
            }
            if self.named.is_none_or(|(at, n)| at.elapsed() > NAMES || n != changes) {
                let missing: Vec<Id> = Self::files_used(ed).into_iter().filter(|i| !ed.scene.files.contains_key(i) && !self.images.contains(i)).collect();
                if !missing.is_empty() {
                    self.images.extend(missing.iter().cloned());
                    l.get_images(missing);
                }
                let old = self.named.is_none_or(|n| n.0.elapsed() > NAMES);
                let all: BTreeSet<Reference> = ed.elements().iter().filter_map(|e| reference(e)).filter(|r| old || !self.names.contains_key(r)).collect();
                if !all.is_empty() {
                    l.references(all.into_iter().take(500).collect());
                }
                self.named = Some((if old { Instant::now() } else { self.named.map_or_else(Instant::now, |n| n.0) }, changes));
            }
        }
        let state = (changes, self.mirror.seq);
        // a large one less often, so that it takes no more than a thirtieth of the time
        if self.kept != Some(state) && self.kept_at.elapsed() > Duration::from_millis(700).max(self.keeping * 30) {
            let began = Instant::now();
            self.keep(ed, shelf);
            (self.kept, self.kept_at, self.keeping) = (Some(state), Instant::now(), began.elapsed());
        }
    }

    fn keep(&self, ed: &Editor, shelf: Option<&crate::shared::Shelf>) {
        if let Some(s) = shelf {
            s.keep_board(&self.account, &self.info, self.mirror.kept(ed), &ed.scene.files, &self.of);
        }
    }

    /// Whether something isn't at the server yet.
    pub fn is_quiet(&mut self, ed: &Editor) -> bool {
        self.link == Link::Online && !self.mirror.flying && self.mirror.waiting(ed) == 0
    }
}

impl App {
    /// Takes what servers tell about boards, and sends what's to be sent. Called for each frame, whatever is in front.
    pub(super) fn look_after_boards(&mut self, ctx: &Context) {
        self.hear_opening(ctx);
        self.look_after_bringing(ctx);
        self.hear_board_list(ctx);
        let lost = std::mem::take(&mut self.architecture.boards.lost);
        for (name, elements, files) in lost {
            self.keep_for_oneself(&name, elements, files);
        }
        let mut ended: Vec<(Id, Ended)> = vec![];
        let shelf = self.architecture.sharing.shelf.take();
        let mut any = false;
        if self.board.is_some() && !self.canvas.busy() {
            self.keep_changes();
        }
        self.each_board(&mut |b, ed, canvas, _| {
            any = true;
            // what others do waits while somebody holds something, and is joined with what comes of that
            if canvas.holds() {
                return;
            }
            if let Some(e) = b.hear(ed, canvas) {
                return ended.push((b.id.clone(), e));
            }
            b.tell(ed, shelf.as_ref());
        });
        self.architecture.sharing.shelf = shelf;
        for (id, e) in ended {
            self.board_ended(&id, e);
        }
        if any {
            self.tell_where_on_board(ctx);
            ctx.request_repaint_after(Duration::from_millis(1000));
        }
    }

    fn board_ended(&mut self, id: &str, e: Ended) {
        let Some(i) = (0..self.tabs_len()).find(|i| self.tab_board(*i).is_some_and(|b| b.id == id)) else { return };
        let signed_out = matches!(e, Ended::SignedOut);
        if signed_out && crate::IN_A_PAGE {
            // what's on the screen and what isn't sent yet stays, for when they're back
            self.each_board(&mut |b, _, _, _| {
                b.line = None;
                b.link = Link::Offline(t("arch.not_signed_in", "You aren't signed in any more").into());
                b.here.clear();
            });
            self.architecture.sharing.gone = true;
            return;
        }
        if i == self.front_tab() {
            // what's being written belongs to what was done
            self.settle();
        }
        let mut waits = 0;
        let (mut name, mut account, mut mine) = (String::new(), Account::default(), None);
        self.each_board(&mut |b, ed, _, _| {
            if b.id != id {
                return;
            }
            waits = b.mirror.waiting(ed);
            (name, account) = (b.info.name.clone(), b.account.clone());
            if !signed_out && waits > 0 {
                let files = ed.scene.files.clone();
                mine = Some((b.mirror.give_up(ed), files));
            }
        });
        if let Some((elements, files)) = mine {
            self.architecture.boards.lost.push((fill("board.mine", "{name}, mine", &[("name", &name)]), elements, files));
        }
        if let Ended::Refused(why) = e {
            // the board is as the others have it, and what couldn't be done is in a drawing of one's own
            return self.tell(visual(&format!("{why} {}", t("board.kept_mine", "What you did and couldn't be sent is in a drawing of your own now."))));
        }
        self.show_tab(i);
        if signed_out && waits > 0 {
            self.keep_boards();
        } else {
            self.shelf().forget_board(&account, id);
            // or closing it would write it down again
            if let Some(b) = &mut self.board {
                b.kept = None;
                b.of = String::new();
            }
        }
        self.board = self.board.take().filter(|_| signed_out && waits > 0);
        self.drop_tab(self.front_tab());
        let text = match (signed_out, waits) {
            (true, 0) => fill("arch.signed_out_of", "You aren't signed in at {server} any more, so “{name}” was closed", &[("server", &host(&account.server)), ("name", &name)]),
            (true, n) => fill("arch.signed_out_waits", "You aren't signed in at {server} any more. What you did in “{name}” and couldn't be sent ({n}) waits until you sign in again", &[("server", &host(&account.server)), ("name", &name), ("n", &n.to_string())]),
            _ => fill("arch.no_access_any_more", "“{name}” isn't there any more, or you can't look at it any more", &[("name", &name)]),
        };
        if crate::IN_A_PAGE {
            self.architecture.sharing.over = Some(text);
            return;
        }
        self.tell(text);
    }

    /// What couldn't be sent becomes a drawing of one's own, so that it isn't lost.
    fn keep_for_oneself(&mut self, name: &str, elements: Snapshot, files: Files) {
        let scene = Scene { elements, files, app_state: Default::default() };
        if crate::IN_A_PAGE {
            let _ = crate::app::write_file(format!("{name}.excalidraw").replace(['/', '\\'], "-").as_ref(), scene.to_file().as_bytes());
            return;
        }
        self.push_tab();
        self.load(Editor::new(scene), None);
        self.ed.mark_unsaved();
    }

    fn tell_where_on_board(&mut self, ctx: &Context) {
        if self.home.open {
            return;
        }
        let pointer = ctx.input(|i| i.pointer.latest_pos()).filter(|p| self.canvas.rect.contains(*p));
        let point = pointer.map(|p| self.canvas.to_scene(p)).map(|[x, y]| [x.round(), y.round()]);
        let hidden = self.prefs.hide_presence;
        let Some(b) = self.board.as_deref_mut().filter(|b| b.link == Link::Online) else { return };
        let now = if hidden { json!({ "gone": true }) } else { json!({ "point": point }) };
        let late = |t: &Instant, s: f32| t.elapsed().as_secs_f32() > s;
        let due = match &b.told {
            None => !hidden,
            Some((v, at)) => *v != now && late(at, 0.12) || !hidden && late(at, 9.0),
        };
        if due {
            if let Some(l) = &b.line {
                l.place(now.clone());
            }
            b.told = Some((now, Instant::now()));
        } else if b.told.as_ref().is_some_and(|t| t.0 != now) {
            ctx.request_repaint_after(Duration::from_millis(130));
        }
    }

    // ------------------------------------------------------------- opening and closing

    /// Opens a board of a server. If there's a copy of it here, that's there at once, and brought up to date.
    pub fn open_board(&mut self, ctx: &Context, server: &str, board: &str) {
        if let Some(i) = (0..self.tabs_len()).find(|i| self.tab_board(*i).is_some_and(|b| b.id == board && b.account.server == server)) {
            self.dialog = None;
            return self.show_tab(i);
        }
        let Some(a) = self.shelf().account(server).cloned() else {
            return self.sharing_problem(t("arch.sign_in_first", "Sign in there first").into());
        };
        if let Some(s) = self.shelf().stored_board(&a, board) {
            let files: BTreeMap<Id, FileData> = serde_json::from_value(s.files).unwrap_or_default();
            let scene = Scene { elements: in_order(&s.kept.now), files: files.into_iter().map(|(i, f)| (i, Arc::new(f))).collect(), app_state: paper(&s.kept.now_paper) };
            let mirror = Mirror::again(&s.kept);
            self.dialog = None;
            return self.show_board_tab(ctx, a, s.info, Some(mirror), scene, s.kept.seq, s.of);
        }
        let (b, id) = (a.clone(), board.to_string());
        let answer = asking(ctx, move || async move {
            let info = info(&b, &id).await?;
            let (whole, _) = fetch(&b, &id, "").await?;
            let mut files = Files::new();
            let used: BTreeSet<&str> = whole.elements.iter().filter_map(|e| e["fileId"].as_str()).collect();
            for i in used {
                if let Some(f) = image(&b, &id, i).await? {
                    files.insert(i.into(), Arc::new(f));
                }
            }
            Ok(Opened { info, whole, files })
        });
        self.architecture.boards.opening = Some((answer, a, board.into()));
    }

    /// Whether one is on its way.
    pub(super) fn opens_board(&self) -> bool {
        self.architecture.boards.opening.is_some()
    }

    fn hear_opening(&mut self, ctx: &Context) {
        let Some(r) = self.architecture.boards.opening.as_ref().and_then(|o| o.0.try_recv().ok()) else { return };
        let (_, account, _) = self.architecture.boards.opening.take().expect("just seen");
        match r {
            Ok(o) => {
                self.dialog = None;
                self.architecture.sharing.over = None;
                let scene = Scene { elements: in_order(&o.whole.elements), files: o.files, app_state: paper(&o.whole.paper) };
                self.show_board_tab(ctx, account, o.info, None, scene, o.whole.seq, o.whole.of);
            }
            Err(e) if crate::IN_A_PAGE => self.architecture.sharing.over = Some(e.to_string()),
            Err(e) => self.trouble_with_server(e),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn show_board_tab(&mut self, ctx: &Context, account: Account, info: BoardInfo, mirror: Option<Mirror>, scene: Scene, seq: u64, of: String) {
        self.make_room();
        let mut ed = Editor::new(scene);
        ed.together = Some(Box::<Steps>::default());
        // what's completed on opening isn't something that anybody did
        let mut mirror = mirror.unwrap_or_else(|| Mirror::of(seq, &ed));
        mirror.can_change = info.may("change");
        self.load(ed, None);
        if let Some(r) = self.recovery.take() {
            // it's kept in its own way
            r.end();
        }
        // those that were put there without a connection still have to be sent
        let images = mirror.images().into_iter().filter(|i| self.ed.scene.files.contains_key(i)).collect();
        let mut b = OpenBoard {
            id: info.id.clone(), account, of, info, mirror, line: None, link: Link::Connecting, again: None, here: BTreeMap::new(), images, names: BTreeMap::new(), named: None, kept: None,
            kept_at: Instant::now(), keeping: Duration::ZERO, told: None,
        };
        b.reconnect(ctx);
        self.board = Some(Box::new(b));
        self.canvas.reset();
    }

    /// A board's tab is closed. What wasn't sent yet waits for the next time.
    pub(crate) fn close_board(&mut self, i: usize) {
        let Some(id) = self.tab_board(i).map(|b| b.id.clone()) else { return };
        let shelf = self.architecture.sharing.shelf.take();
        let mut waits = None;
        self.each_board(&mut |b, ed, _, _| {
            if b.id == id && !b.of.is_empty() {
                b.keep(ed, shelf.as_ref());
                waits = Some((b.mirror.waiting(ed), b.info.name.clone())).filter(|w| w.0 > 0);
            }
        });
        self.architecture.sharing.shelf = shelf;
        if let Some((n, name)) = waits {
            self.tell(fill("arch.closed_unsent", "What you did in “{name}” and isn't sent yet ({n}) is kept here, and sent when you open it again", &[("name", &name), ("n", &n.to_string())]));
        }
    }

    pub(super) fn keep_boards(&self) {
        let Some(s) = &self.architecture.sharing.shelf else { return };
        for i in 0..self.tabs_len() {
            if let Some((b, ed)) = self.tab_drawing(i).filter(|x| !x.0.of.is_empty()) {
                b.keep(ed, Some(s));
            }
        }
    }

    pub(super) fn boards_signed_in(&mut self, a: &Account) {
        let mut others = vec![];
        self.each_board(&mut |b, ed, _, _| {
            if b.account.server == a.server {
                if b.account.user != a.user {
                    // nor is what wasn't sent yet
                    b.mirror.give_up(ed);
                    others.push(b.id.clone());
                } else {
                    b.account = a.clone();
                    b.line = None;
                }
            }
        });
        // what somebody else had open here isn't for whoever signed in now
        others.iter().for_each(|i| self.board_ended(i, Ended::Gone));
    }

    pub(super) fn reconnect_boards(&mut self, ctx: &Context) {
        self.each_board(&mut |b, _, _, _| {
            if b.line.is_none() {
                b.reconnect(ctx);
            }
        });
    }

    pub(super) fn connect_boards_now(&mut self) {
        self.each_board(&mut |b, _, _, _| {
            b.again = None;
            if let Some(l) = &b.line {
                l.hurry.store(true, Ordering::Relaxed);
            }
        });
    }

    /// Nothing of them is kept, so nothing is said of that either.
    pub(super) fn close_boards_of(&mut self, server: &str) {
        while let Some(i) = (0..self.tabs_len()).find(|i| self.tab_board(*i).is_some_and(|b| b.account.server == server)) {
            self.show_tab(i);
            self.board = None;
            self.drop_tab(self.front_tab());
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub(super) fn boards_unsent(&mut self) -> usize {
        let mut n = 0;
        self.each_board(&mut |b, ed, _, _| n += b.mirror.waiting(ed));
        n + usize::from(self.board.is_some() && self.canvas.editing.is_some())
    }

    // ------------------------------------------------------------------- on the screen

    /// Pointers of others, and what the objects are called that are on it.
    pub(super) fn show_on_board(&mut self, ui: &Ui) {
        let Some(b) = &self.board else { return };
        let there: Vec<(Id, Person)> = b.here.iter().map(|p| (p.0.clone(), p.1.clone())).collect();
        let family = crate::ui::font_family(5);
        for e in self.ed.elements() {
            let Some(r) = reference(e) else { continue };
            let b = self.board.as_ref().expect("it's in front");
            let (name, about) = Now::words(b.names.get(&r));
            let at = crate::shape::unrotated_bounds(e);
            let (from, to) = (self.canvas.to_screen([at.x1, at.y1]), self.canvas.to_screen([at.x2, at.y2]));
            let area = Rect::from_two_pos(from, to).shrink(6.0 * self.canvas.zoom as f32);
            if !self.canvas.rect.intersects(area) || area.width() < 12.0 {
                continue;
            }
            let c = crate::color::resolve(&e.stroke_color, self.prefs.dark);
            let ink = egui::Color32::from_rgba_unmultiplied(c.0, c.1, c.2, (c.3 as f64 * e.opacity / 100.0) as u8);
            let gone = matches!(b.names.get(&r), Some(Now::Gone { .. }));
            let line = |s: &str, size: f64, down: f32, ink: egui::Color32| {
                let mut job = egui::text::LayoutJob::simple_singleline(visual(s), FontId::new((size * self.canvas.zoom) as f32, family.clone()), ink);
                job.wrap = egui::text::TextWrapping::truncate_at_width(area.width());
                let g = ui.painter().layout_job(job);
                let p = area.center() + vec2(-g.size().x / 2.0, down * self.canvas.zoom as f32 - g.size().y / 2.0);
                ui.painter().with_clip_rect(self.canvas.rect).galley(p, g, ink);
            };
            line(&name, 20.0, -10.0, if gone { bad(ui) } else { ink });
            line(&about, 14.0, 16.0, ink.gamma_multiply(0.75));
        }
        self.paint_cursors(ui, &there);
    }

    /// The bar of a board: how it is with the server, who's there, and what can be done with it. And where the object leads that's selected.
    pub(super) fn show_board(&mut self, ctx: &Context, left: f32, right: f32) {
        if self.board.is_none() {
            return;
        }
        self.look_after_showing();
        if self.prefs.zen {
            return;
        }
        let top = crate::ui::TOP + self.canvas.bar + 12.0;
        // at the other side than colors and fonts
        let (align, x) = if self.prefs.toolbar == crate::app::Toolbar::Left { (Align2::LEFT_TOP, left + 12.0) } else { (Align2::RIGHT_TOP, -12.0 - right) };
        egui::Area::new(egui::Id::unique("board")).anchor(align, vec2(x, top)).constrain(true).show(ctx, |ui| island(ui).show(ui, |ui| self.board_bar(ui)));
        self.show_leads(ctx);
    }

    fn board_bar(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let waits = self.board.as_mut().map_or(0, |b| b.mirror.waiting(&self.ed));
        let Some(b) = self.board.as_deref() else { return };
        let (text, more, fine) = match &b.link {
            Link::Online if waits > 0 => (t("arch.sending", "Sending…").to_string(), String::new(), true),
            Link::Online if !b.info.may("change") => (t("board.only_look", "Only to look at").into(), String::new(), true),
            Link::Online => (t("arch.shared_online", "Shared, all is sent").into(), String::new(), true),
            Link::Connecting => (t("arch.connecting", "Connecting…").into(), String::new(), true),
            Link::Offline(why) => (if waits > 0 { fill("arch.offline_waits", "Not connected, unsent: {n}", &[("n", &waits.to_string())]) } else { t("arch.offline", "Not connected").into() }, why.clone(), false),
        };
        let about = fill("arch.shared_about", "{server}, as {name}", &[("server", &host(&b.account.server)), ("name", &b.account.name)]);
        let mut people: Vec<Person> = b.here.values().cloned().collect();
        people.sort_by(|a, b| (&a.name, &a.user).cmp(&(&b.name, &b.user)));
        people.dedup_by(|a, b| a.user == b.user);
        let (mut again, mut to) = (false, None);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let ink = if fine { accent(ui.visuals().dark_mode) } else { bad(ui) };
            let (r, _) = ui.allocate_exact_size(vec2(18.0, 26.0), Sense::hover());
            icons::paint(ui.painter(), Rect::from_center_size(r.center(), vec2(16.0, 16.0)), CLOUD, ink, 1.4);
            ui.label(RichText::new(visual(&text)).size(12.5)).on_hover_text(if more.is_empty() { visual(&about) } else { visual(&format!("{about}\n{more}")) });
            if !fine {
                again = ui.small_button(t("arch.try_now", "Try now")).clicked();
            }
            for p in people.iter().take(5) {
                let resp = avatar(ui, &p.user, &p.name, 22.0);
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, fill("arch.who_is_here", "{name} is here", &[("name", &p.name)])));
                if resp.on_hover_text(visual(&fill("arch.go_where", "Go to where {name} is", &[("name", &p.name)]))).clicked() {
                    to = p.point;
                }
            }
            if people.len() > 5 {
                ui.label(RichText::new(format!("+{}", people.len() - 5)).size(12.0));
            }
            let b = icon_button(ui, icons::MORE, t("board.what", "What to do with this board"), false, true, 26.0, "");
            egui::Popup::menu(&b).show(|ui| {
                ui.set_width(230.0);
                self.board_entries(ui, &ctx);
            });
        });
        if again {
            self.connect_now();
        }
        if let Some(p) = to {
            self.canvas.center_at(p);
        }
    }

    fn board_entries(&mut self, ui: &mut Ui, ctx: &Context) {
        let Some(i) = self.board.as_ref().map(|b| b.info.clone()) else { return };
        let change = i.may("change");
        if change && item(ui, t("board.put_object", "Put an object of a landscape on it…"), "") {
            self.ask_object_for_board();
        }
        if item(ui, t("board.to_model", "Make objects of what's drawn…"), "") {
            self.ask_where_to_bring(ctx);
        }
        ui.separator();
        if change && item(ui, t("board.rename", "Name and folder…"), "") {
            self.ask_board_name();
        }
        if (i.manages || i.may("share")) && item(ui, t("board.share", "Who it's for, and links…"), "") {
            self.open_board_page();
        }
        if i.may("export") && item(ui, t("board.as_file", "Save a copy as a file…"), "") {
            self.ask_save_as();
        }
        let mut seen = !self.prefs.hide_presence;
        if ui.checkbox(&mut seen, t("arch.show_me", "Others see where I am")).changed() {
            self.prefs.hide_presence = !seen;
            self.save_preferences();
        }
        ui.separator();
        if item(ui, t("board.all", "All boards…"), "") {
            self.ask_boards(ctx);
        }
        if i.manages && danger_item(ui, t("board.delete", "Delete this board…")) {
            self.ask_delete_board(&i.id, &i.name);
        }
    }

    /// The page of a board on its server, where it's decided whom it's for.
    fn open_board_page(&mut self) {
        if let Some(b) = &self.board {
            let at = format!("{}/boards/{}", if crate::IN_A_PAGE { "" } else { &b.account.server }, b.id);
            self.opened = Some(at.clone());
            if self.file_dialogs {
                let _ = crate::app::open_outside(&at);
            }
        }
    }

    /// Beside an object that's selected: what it is, and the way to it.
    fn show_leads(&mut self, ctx: &Context) {
        let one = if self.ed.selected.len() == 1 { self.ed.selection().into_iter().next() } else { None };
        let Some((e, r)) = one.and_then(|e| reference(&e).map(|r| (e, r))) else { return };
        if self.canvas.busy() || self.dialog.is_some() {
            return;
        }
        let Some(now) = self.board.as_ref().and_then(|b| b.names.get(&r)).cloned() else { return };
        let b = crate::shape::scene_bounds(&e);
        let at = self.canvas.to_screen([(b.x1 + b.x2) / 2.0, b.y2]) + vec2(0.0, 12.0);
        let mut go = false;
        egui::Area::new(egui::Id::unique("leads")).pivot(Align2::CENTER_TOP).fixed_pos(at).constrain_to(self.canvas.rect.shrink(8.0)).show(ctx, |ui| {
            island(ui).show(ui, |ui| {
                ui.horizontal(|ui| match &now {
                    Now::There { name, within, .. } => {
                        ui.label(RichText::new(visual(&fill("board.in_landscape", "{name} in {landscape}", &[("name", name), ("landscape", within)]))).size(13.0));
                        go = first_button(ui, t("board.go_to", "Go to it"), vec2(70.0, 24.0)).clicked();
                    }
                    Now::Gone { within } => drop(ui.label(RichText::new(visual(&fill("board.gone_from", "This was deleted from {landscape}", &[("landscape", within)]))).size(13.0).color(bad(ui)))),
                    Now::Hidden => drop(ui.label(RichText::new(t("board.hidden", "This is of a landscape that you can't look at")).size(13.0).weak())),
                });
            });
        });
        if go {
            self.go_to_object(ctx, &r);
        }
    }

    /// Opens the landscape that an object is in, and shows it there.
    pub fn go_to_object(&mut self, ctx: &Context, r: &Reference) {
        let Some(server) = self.board.as_ref().map(|b| b.account.server.clone()) else { return };
        #[cfg(target_arch = "wasm32")]
        {
            // in a tab of its own, as a page has one thing only
            let _ = (ctx, &server);
            let _ = crate::app::open_outside(format!("/edit/{}?object={}", r.landscape, r.object));
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.architecture.sharing.object_to_show = Some((r.landscape.clone(), r.object.clone()));
            self.open_shared(ctx, &server, &r.landscape);
        }
    }

    /// Puts an object of a landscape in the middle of what's seen.
    pub fn put_reference(&mut self, r: &Reference, now: Now) {
        let c = self.canvas.view_center();
        let mut e = self.ed.new_element(crate::model::Kind::Rectangle, c);
        crate::board::reference::place(&mut e, r);
        (e.x, e.y) = (c[0] - e.width / 2.0, c[1] - e.height / 2.0);
        // not on top of the last one
        while self.ed.elements().iter().any(|o| reference(o).is_some() && (o.x - e.x).abs() < 4.0 && (o.y - e.y).abs() < 4.0) {
            (e.x, e.y) = (e.x + 24.0, e.y + 24.0);
        }
        let id = self.ed.add(e);
        self.ed.selected = [id].into();
        self.tool = crate::app::Tool::Select;
        if let Some(b) = &mut self.board {
            b.names.insert(r.clone(), now);
        }
        self.keep_changes();
    }

    // ------------------------------------------------------------- into a landscape

    /// Has a board be brought into a landscape, which is opened first if it has to be.
    pub fn bring_board(&mut self, ctx: &Context, server: &str, landscape: &str, board: &str) {
        self.dialog = None;
        #[cfg(target_arch = "wasm32")]
        if self.shared().is_none_or(|x| x.landscape != landscape) {
            // the page of the landscape does it
            crate::web::go(&format!("/edit/{landscape}?board={board}"));
            return;
        }
        self.architecture.boards.bringing = Some(Bringing { server: server.into(), landscape: landscape.into(), board: board.into(), coming: None });
        if self.shared().is_none_or(|x| x.landscape != landscape) {
            self.open_shared(ctx, server, landscape);
        }
    }

    /// For a page that was opened for this.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn bring_once_open(&mut self, server: &str, landscape: &str, board: &str) {
        self.architecture.boards.bringing = Some(Bringing { server: server.into(), landscape: landscape.into(), board: board.into(), coming: None });
    }

    fn look_after_bringing(&mut self, ctx: &Context) {
        let Some(mut b) = self.architecture.boards.bringing.take() else { return };
        let there = self.shared().is_some_and(|x| x.landscape == b.landscape && x.account.server == b.server) && self.diagram().is_some();
        let Some(r) = &b.coming else {
            if there && self.dialog.is_none() {
                if self.has_nowhere_to_draw() || self.view || !self.may("change") {
                    return self.tell_no_right();
                }
                let a = self.shared().expect("just seen").account.clone();
                let id = b.board.clone();
                b.coming = Some(asking(ctx, move || async move {
                    let (w, _) = fetch(&a, &id, "").await?;
                    let mut files = Files::new();
                    for i in w.elements.iter().filter_map(|e| e["fileId"].as_str()).collect::<BTreeSet<_>>() {
                        if let Some(f) = image(&a, &id, i).await? {
                            files.insert(i.into(), Arc::new(f));
                        }
                    }
                    Ok(Scene { elements: in_order(&w.elements), files, app_state: Default::default() })
                }));
            }
            self.architecture.boards.bringing = Some(b);
            return;
        };
        let Ok(r) = r.try_recv() else {
            self.architecture.boards.bringing = Some(b);
            return;
        };
        if !there {
            return;
        }
        match r {
            Ok(mut s) => {
                let (landscape, project) = (b.landscape, self.session().map(|s| s.project().id.clone()).unwrap_or_default());
                for e in &mut s.elements {
                    // an object of this landscape is known to be that one. Of others there's only a box, whose name isn't for everybody here
                    if let Some(r) = reference(e).filter(|r| r.landscape == landscape) {
                        Arc::make_mut(e).set_custom(crate::architecture::view::KEY, json!({ "project": project, "object": r.object }));
                    }
                }
                if s.elements.is_empty() {
                    return self.tell(t("board.nothing_on_it", "There's nothing on this board"));
                }
                self.bring_in_scene(s);
            }
            Err(e) => self.tell(visual(&e.to_string())),
        }
    }

    pub(super) fn board_dialog_open(&mut self) -> Option<&mut super::boards_window::BoardDialog> {
        match &mut self.dialog {
            Some(Dialog::Architecture(ArchitectureDialog::Board(d))) => Some(d),
            _ => None,
        }
    }
}

fn paper(p: &str) -> serde_json::Map<String, Value> {
    if p.is_empty() { Default::default() } else { [("viewBackgroundColor".to_string(), Value::from(p))].into_iter().collect() }
}
