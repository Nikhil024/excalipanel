//! The list of boards of an organization, with a picture of each, and the windows for what's done with them.

use super::dialogs::field;
use super::inspector::pick;
use super::objects::looker;
use super::sharing::{SharingDialog, What};
use super::{App, ArchitectureDialog};
use crate::app::Dialog;
use crate::architecture::{Id, ObjectKind, plain_name};
use crate::board::reference::{Now, Reference};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::new_id;
use crate::raster;
use crate::shared::board::BoardInfo;
use crate::shared::{Account, Organization, Trouble, asking};
use crate::ui::{bad, danger_item, first_button, icon_button, item, wrapped};
use egui::{Context, Rect, RichText, Sense, Ui, pos2, vec2};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::mpsc::Receiver;

type Coming<T> = Receiver<Result<T, Trouble>>;
/// A board at one of its states, and whether it's dark.
type Which = (Id, u64, bool);
type Picture = Receiver<(Which, Option<Vec<u8>>)>;

const ROW: f32 = 66.0;
/// How many pictures are asked for at once, and how many are kept.
const AT_ONCE: usize = 3;
const MOST: usize = 300;

/// What's known of the boards of an organization.
#[derive(Default)]
pub struct List {
    listing: Option<Coming<Vec<BoardInfo>>>,
    of: Option<(String, Id, bool)>,
    pub all: Vec<BoardInfo>,
    /// Whether those that were deleted are shown.
    gone: bool,
    new: Option<New>,
    pictures: HashMap<Which, Option<egui::TextureHandle>>,
    coming: Vec<Picture>,
    /// Something was asked for, and what's to be done once it's there.
    doing: Option<(Coming<Value>, Then)>,
    found: Option<Coming<Vec<Found>>>,
}

#[derive(Clone, Debug, PartialEq)]
enum Then {
    Open,
    Again,
    Named,
}

#[derive(Clone, Debug, Default)]
struct New {
    /// The same for each try, so that there's never more than one.
    request: Id,
    name: String,
    folder: String,
    landscape: Option<Id>,
    drawing: bool,
    closed: bool,
    fresh: bool,
}

/// Something in a landscape that has the words.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Found {
    landscape: Id,
    #[serde(rename = "in")]
    within: String,
    target: Value,
    name: String,
    place: String,
}

/// The windows that aren't a list.
#[derive(Clone, Debug)]
pub enum BoardDialog {
    Name { name: String, folder: String, fresh: bool, problem: Option<String> },
    Delete { id: Id, name: String, problem: Option<String> },
    /// Looks for an object in all landscapes of the organization.
    Object { search: String, asked: String, found: Vec<Found>, fresh: bool, problem: Option<String> },
    /// Into which landscape a board is brought.
    Where { board: Id, server: String, problem: Option<String> },
    /// Which board is brought into the landscape in front.
    Which { search: String, problem: Option<String> },
}

impl App {
    fn open_board_dialog(&mut self, d: BoardDialog) {
        self.settle();
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Board(Box::new(d))));
    }

    /// The account and the organization of what's in front, if it's on a server.
    fn board_place(&self) -> Option<(Account, Id)> {
        let board = self.board.as_ref().map(|b| (b.account.clone(), b.info.organization.clone()));
        board.or_else(|| self.shared().map(|x| (x.account.clone(), x.info.organization.clone())))
    }

    /// Opens the list of boards, of the organization in front if there's one.
    pub fn ask_boards(&mut self, ctx: &Context) {
        #[cfg(target_arch = "wasm32")]
        if let Some((_, o)) = self.board_place() {
            crate::web::go(&format!("/o/{o}/boards"));
            return;
        }
        let place = self.board_place();
        self.ask_sharing(ctx, What::Boards);
        if let (Some((a, o)), Some(d)) = (place, self.sharing_open()) {
            (d.at, d.organization) = (Some(a.server), Some(o));
        }
    }

    pub(super) fn ask_board_name(&mut self) {
        if let Some(i) = self.board.as_ref().map(|b| b.info.clone()) {
            self.open_board_dialog(BoardDialog::Name { name: i.name, folder: i.folder, fresh: true, problem: None });
        }
    }

    pub(super) fn ask_delete_board(&mut self, id: &str, name: &str) {
        self.open_board_dialog(BoardDialog::Delete { id: id.into(), name: name.into(), problem: None });
    }

    pub(super) fn ask_object_for_board(&mut self) {
        self.architecture.boards.list.found = None;
        self.open_board_dialog(BoardDialog::Object { search: String::new(), asked: String::new(), found: vec![], fresh: true, problem: None });
    }

    pub(super) fn ask_where_to_bring(&mut self, ctx: &Context) {
        let Some((b, a, o)) = self.board.as_ref().map(|b| (b.id.clone(), b.account.clone(), b.info.organization.clone())) else { return };
        self.list_landscapes(ctx, &a.server, &o);
        self.open_board_dialog(BoardDialog::Where { board: b, server: a.server, problem: None });
    }

    pub(super) fn ask_bring_board(&mut self) {
        self.architecture.boards.list.of = None;
        self.open_board_dialog(BoardDialog::Which { search: String::new(), problem: None });
    }

    fn list_boards(&mut self, ctx: &Context, a: &Account, organization: &str) {
        let gone = self.architecture.boards.list.gone;
        let wanted = (a.server.clone(), organization.to_string(), gone);
        let l = &mut self.architecture.boards.list;
        if l.of.as_ref() == Some(&wanted) {
            return;
        }
        if l.of.as_ref().is_none_or(|o| (&o.0, &o.1, o.2) != (&wanted.0, &wanted.1, wanted.2)) {
            l.all.clear();
        }
        l.of = Some(wanted);
        let (a, path) = (a.clone(), format!("/organizations/{organization}/boards{}", if gone { "?deleted=1" } else { "" }));
        l.listing = Some(asking(ctx, move || async move {
            let v = a.ask("GET", &path, None).await?;
            serde_json::from_value(v).map_err(|e| Trouble::Away(e.to_string()))
        }));
    }

    fn do_with_board(&mut self, ctx: &Context, a: &Account, method: &'static str, path: String, body: Option<Value>, then: Then) {
        let a = a.clone();
        let answer = asking(ctx, move || async move {
            let b = body.map(|b| b.to_string());
            let v = a.send(method, &path, b.as_ref().map(|b| ("application/json", b.as_bytes())), 300).await?;
            Ok(serde_json::from_slice(&v).unwrap_or_default())
        });
        self.architecture.boards.list.doing = Some((answer, then));
    }

    fn board_problem(&mut self, e: &Trouble) {
        let e = e.to_string();
        match self.board_dialog_open() {
            Some(BoardDialog::Name { problem, .. } | BoardDialog::Delete { problem, .. } | BoardDialog::Object { problem, .. } | BoardDialog::Where { problem, .. } | BoardDialog::Which { problem, .. }) => *problem = Some(e),
            None => self.sharing_problem(e),
        }
    }

    /// Takes what was asked for by these windows.
    pub(super) fn hear_board_list(&mut self, ctx: &Context) {
        let l = &mut self.architecture.boards.list;
        if let Some(r) = l.listing.as_ref().and_then(|r| r.try_recv().ok()) {
            l.listing = None;
            match r {
                Ok(all) => l.all = all,
                Err(e) => self.board_problem(&e),
            }
        }
        let l = &mut self.architecture.boards.list;
        let mut i = 0;
        while i < l.coming.len() {
            let Ok((which, png)) = l.coming[i].try_recv() else {
                i += 1;
                continue;
            };
            drop(l.coming.remove(i));
            let image = png.and_then(|b| raster::decode(&b)).map(|p| {
                let image = egui::ColorImage::from_rgba_premultiplied([p.width() as usize, p.height() as usize], p.data());
                // it's shown much smaller than it is
                ctx.load_texture("board", image, egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR })
            });
            if l.pictures.len() > MOST {
                l.pictures.clear();
            }
            l.pictures.insert(which, image);
        }
        if let Some(r) = l.found.as_ref().and_then(|r| r.try_recv().ok()) {
            l.found = None;
            match r {
                Ok(all) => {
                    if let Some(BoardDialog::Object { found, problem, .. }) = self.board_dialog_open() {
                        *found = all.into_iter().filter(|f| f.target["object"].is_string()).collect();
                        *problem = None;
                    }
                }
                Err(e) => self.board_problem(&e),
            }
        }
        let l = &mut self.architecture.boards.list;
        let Some(r) = l.doing.as_ref().and_then(|d| d.0.try_recv().ok()) else { return };
        let (_, then) = l.doing.take().expect("just seen");
        match r {
            Ok(v) => {
                l.of = None;
                match then {
                    Then::Open => {
                        l.new = None;
                        let at = self.sharing_open().and_then(|d| d.at.clone());
                        if let (Some(at), Some(id)) = (at, v["id"].as_str()) {
                            self.open_board(ctx, &at, id);
                        }
                    }
                    Then::Named => self.dialog = None,
                    Then::Again => {
                        if self.board_dialog_open().is_some() {
                            self.dialog = None;
                        }
                    }
                }
            }
            Err(e) => self.board_problem(&e),
        }
    }

    /// Which of the two the window lists.
    pub(super) fn landscapes_or_boards(&mut self, ui: &mut Ui, d: &mut SharingDialog, _: &Account, _: &Organization) {
        ui.horizontal(|ui| {
            for (what, name) in [(What::Choose, t("board.landscapes", "Landscapes")), (What::Boards, t("board.boards", "Boards"))] {
                let on = d.what == what;
                let b = ui.add(egui::Button::selectable(on, RichText::new(name).size(14.0)).min_size(vec2(96.0, 28.0)));
                if b.clicked() && !on {
                    (d.what, d.problem) = (what, None);
                    self.architecture.boards.list.of = None;
                }
            }
        });
    }

    pub(super) fn boards_window(&mut self, ui: &mut Ui, d: &mut SharingDialog, a: &Account, o: &Organization) {
        let ctx = ui.ctx().clone();
        self.list_boards(&ctx, a, &o.id);
        if self.architecture.boards.list.new.is_some() {
            return self.new_board(ui, a, o);
        }
        let may_make = o.role != "viewer";
        let gone = self.architecture.boards.list.gone;
        ui.horizontal(|ui| {
            looker(ui, &mut d.search, t("board.search", "Search boards..."));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if may_make && !gone && ui.add(egui::Button::new(t("board.new", "New board…")).min_size(vec2(0.0, 28.0))).clicked() {
                    let drawing = self.has_own_drawing();
                    let name = if drawing { self.document_name() } else { String::new() };
                    self.architecture.boards.list.new = Some(New { request: new_id(), name, drawing, fresh: true, ..Default::default() });
                }
            });
        });
        let busy = self.opens_board() || self.architecture.boards.list.doing.is_some();
        let wanted = plain_name(&d.search);
        let mut all = self.architecture.boards.list.all.clone();
        all.retain(|b| plain_name(&format!("{} {}", b.name, b.folder)).contains(&wanted));
        all.sort_by_cached_key(|b| (b.folder.is_empty(), plain_name(&b.folder), std::cmp::Reverse(b.changed), b.id.clone()));
        let none = all.is_empty() && self.architecture.boards.list.listing.is_none() && d.problem.is_none();
        let mut open = None;
        // always as high, so that nothing moves away from the mouse once the list is there
        egui::ScrollArea::vertical().max_height(340.0).auto_shrink([false, false]).show(ui, |ui| {
            if none {
                let text = if gone { t("board.none_deleted", "None was deleted in the last 30 days that you could have back") } else { t("board.none", "There are no boards here yet that you can look at. A board is a free drawing that several people draw on at once.") };
                wrapped(ui, text, |t| t.weak());
            }
            let mut folder = String::new();
            for b in &all {
                if b.folder != folder {
                    folder = b.folder.clone();
                    ui.add_space(4.0);
                    ui.label(RichText::new(if folder.is_empty() { t("board.no_folder", "In no folder").into() } else { visual(&folder) }).size(12.5).strong());
                }
                if self.board_row(ui, a, b, busy, gone) {
                    open = Some(b.id.clone());
                }
            }
        });
        let mut shown = gone;
        ui.horizontal(|ui| {
            if ui.checkbox(&mut shown, t("board.show_deleted", "Show those that were deleted")).changed() {
                self.architecture.boards.list.gone = shown;
            }
            if busy || self.architecture.boards.list.listing.is_some() {
                ui.add_space(12.0);
                ui.spinner();
                ui.label(if self.opens_board() { t("arch.opening", "Opening…") } else { t("arch.asking", "Asking the server…") });
            }
        });
        if let Some(b) = open {
            d.problem = None;
            self.open_board(&ctx, &a.server, &b);
        }
    }

    /// Whether what's in front is a drawing of one's own with something on it.
    fn has_own_drawing(&self) -> bool {
        self.arch.is_none() && self.board.is_none() && !self.home.open && !self.ed.elements().is_empty()
    }

    fn landscape_name(&self, id: &str) -> Option<String> {
        self.sharing_list().iter().find(|l| l.0 == id).map(|l| l.1.clone())
    }

    /// Gives whether it's to be opened.
    fn board_row(&mut self, ui: &mut Ui, a: &Account, b: &BoardInfo, busy: bool, gone: bool) -> bool {
        let ctx = ui.ctx().clone();
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, !busy, &b.name));
        let v = ui.visuals().clone();
        if resp.hovered() || resp.has_focus() {
            ui.painter().rect_filled(r, 6.0, v.widgets.inactive.bg_fill);
        }
        let frame = Rect::from_min_size(r.min + vec2(6.0, 5.0), vec2(90.0, ROW - 10.0));
        let dark = self.prefs.dark;
        let paper = crate::color::resolve("#ffffff", dark);
        ui.painter().rect_filled(frame, 4.0, egui::Color32::from_rgb(paper.0, paper.1, paper.2));
        ui.painter().rect_stroke(frame, 4.0, v.window_stroke, egui::StrokeKind::Outside);
        if let Some(Some(p)) = self.board_picture(&ctx, a, b, dark).filter(|_| ui.is_rect_visible(r)) {
            let k = (frame.width() / p.resolution_vec2().x).min(frame.height() / p.resolution_vec2().y).min(1.0);
            ui.painter().image(p.id(), Rect::from_center_size(frame.center(), p.resolution_vec2() * k), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), egui::Color32::WHITE);
        }
        let end = r.right() - if b.access == "edit" || gone { 44.0 } else { 8.0 };
        let line = |a: f32, b: f32| Rect::from_min_max(pos2(frame.right() + 12.0, r.top() + a), pos2(end, r.top() + b));
        super::table::cell(ui.painter(), line(8.0, 28.0), &visual(&b.name), v.text_color(), 14.0);
        let mut about = vec![fill("board.changed_by", "Changed {when} by {name}", &[("when", &super::overview::ago(b.changed)), ("name", &b.changed_by)])];
        if let Some(l) = b.landscape.as_ref().and_then(|l| self.landscape_name(l)) {
            about.insert(0, l);
        }
        if b.closed {
            about.push(t("board.only_some", "only for some").into());
        }
        if b.access == "view" {
            about.push(t("arch.only_to_look", "only to look at").into());
        }
        super::table::cell(ui.painter(), line(30.0, 50.0), &visual(&about.join(" · ")), v.weak_text_color(), 12.0);
        let mut more = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_center_size(pos2(r.right() - 22.0, r.center().y), vec2(28.0, 28.0))));
        if gone {
            if icon_button(&mut more, icons::UNDO, &fill("board.bring_back", "Have {name} back", &[("name", &b.name)]), false, !busy, 26.0, "").clicked() {
                self.do_with_board(&ctx, a, "POST", format!("/boards/{}/restore", b.id), Some(json!({})), Then::Again);
            }
            return false;
        }
        if b.access == "edit" {
            let m = icon_button(&mut more, icons::MORE, &fill("board.more_about", "More about {name}", &[("name", &b.name)]), false, !busy, 26.0, "");
            egui::Popup::menu(&m).show(|ui| {
                ui.set_width(180.0);
                if item(ui, t("board.make_copy", "Make a copy"), "") {
                    let body = json!({ "request": new_id(), "from": b.id, "folder": b.folder, "landscape": b.landscape, "closed": b.closed });
                    self.do_with_board(&ctx, a, "POST", format!("/organizations/{}/boards", b.organization), Some(body), Then::Again);
                }
                if b.manages && danger_item(ui, t("board.delete_this", "Delete it")) {
                    // it can be had back from the same list
                    self.do_with_board(&ctx, a, "DELETE", format!("/boards/{}", b.id), None, Then::Again);
                }
            });
        }
        resp.clicked() && !busy
    }

    /// The picture of a board, once it's there. Nothing in it is for a board with nothing on it.
    fn board_picture(&mut self, ctx: &Context, a: &Account, b: &BoardInfo, dark: bool) -> Option<Option<egui::TextureHandle>> {
        let l = &mut self.architecture.boards.list;
        let which = (b.id.clone(), b.revision, dark);
        if let Some(p) = l.pictures.get(&which) {
            return Some(p.clone());
        }
        if l.coming.len() < AT_ONCE && b.deleted.is_none() && !l.pictures.contains_key(&which) {
            // so that it's asked for once
            l.pictures.insert(which.clone(), None);
            let a = a.clone();
            l.coming.push(asking(ctx, move || async move {
                let png = a.send("GET", &format!("/boards/{}/picture{}", which.0, if which.2 { "?dark=1" } else { "" }), None, 60).await.ok().filter(|b| !b.is_empty());
                (which, png)
            }));
        }
        None
    }

    fn new_board(&mut self, ui: &mut Ui, a: &Account, o: &Organization) {
        let ctx = ui.ctx().clone();
        let Some(mut n) = self.architecture.boards.list.new.take() else { return };
        let mut fresh = std::mem::take(&mut n.fresh);
        field(ui, t("arch.name", "Name"), &mut n.name, Some(&mut fresh));
        field(ui, t("board.folder", "Folder, if it's to be in one"), &mut n.folder, None);
        let mut places: Vec<(Option<Id>, String)> = self.sharing_list().into_iter().filter(|l| l.2).map(|l| (Some(l.0), l.1)).collect();
        places.insert(0, (None, t("board.beside", "Beside the landscapes").into()));
        ui.label(RichText::new(t("board.where", "Where it is")).size(12.0));
        if let Some(l) = pick(ui, "board place", t("board.where", "Where it is"), &n.landscape, &places) {
            n.landscape = l;
        }
        if self.has_own_drawing() {
            ui.checkbox(&mut n.drawing, t("board.with_drawing", "With the drawing that's open. That stays as it is, and goes on by itself"));
        }
        ui.checkbox(&mut n.closed, t("board.only_me", "Only for me at first, and for admins"));
        let about = if n.closed {
            t("board.closed_about", "You can name others once it's there.")
        } else if n.landscape.is_some() {
            t("board.landscape_about", "Whoever may look at the landscape can look at it, and whoever may change that can draw on it.")
        } else {
            t("board.open_about", "Whoever may look at all landscapes of the organization can look at it, and whoever may change them can draw on it.")
        };
        wrapped(ui, about, |t| t.size(12.5).weak());
        ui.add_space(4.0);
        let busy = self.architecture.boards.list.doing.is_some() || self.opens_board();
        let mut keep = true;
        ui.horizontal(|ui| {
            if ui.add_enabled_ui(!n.name.trim().is_empty() && !busy, |ui| first_button(ui, t("arch.create", "Create"), vec2(90.0, 28.0)).clicked()).inner {
                let drawing = (n.drawing && self.has_own_drawing()).then(|| serde_json::from_str::<Value>(&self.ed.scene.to_file()).unwrap_or_default());
                let body = json!({ "request": n.request, "name": n.name, "folder": n.folder, "landscape": n.landscape, "closed": n.closed, "drawing": drawing });
                self.do_with_board(&ctx, a, "POST", format!("/organizations/{}/boards", o.id), Some(body), Then::Open);
            }
            keep = !ui.button(t("arch.back", "Back")).clicked();
            if busy {
                ui.spinner();
            }
        });
        if keep {
            self.architecture.boards.list.new = Some(n);
        }
    }

    // ------------------------------------------------------------------- the other windows

    /// Returns whether it stays open.
    pub(super) fn board_dialog(&mut self, ui: &mut Ui, d: &mut BoardDialog) -> bool {
        let ctx = ui.ctx().clone();
        ui.set_width(460.0);
        let busy = self.architecture.boards.list.doing.is_some();
        let trouble = |ui: &mut Ui, p: &Option<String>| {
            if let Some(p) = p {
                ui.colored_label(bad(ui), visual(p));
            }
        };
        let mut keep = true;
        match d {
            BoardDialog::Name { name, folder, fresh, problem } => {
                let Some((a, id)) = self.board.as_ref().map(|b| (b.account.clone(), b.id.clone())) else { return false };
                ui.heading(t("board.name_title", "Name and folder"));
                let e = field(ui, t("arch.name", "Name"), name, Some(fresh));
                field(ui, t("board.folder", "Folder, if it's to be in one"), folder, None);
                trouble(ui, problem);
                ui.add_space(6.0);
                let enter = e.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                ui.horizontal(|ui| {
                    let ready = !name.trim().is_empty() && !busy;
                    if ui.add_enabled_ui(ready, |ui| first_button(ui, t("buttons.save", "Save"), vec2(90.0, 28.0)).clicked()).inner || ready && enter {
                        self.do_with_board(&ctx, &a, "PATCH", format!("/boards/{id}"), Some(json!({ "name": name, "folder": folder })), Then::Named);
                    }
                    keep = !ui.button(t("buttons.cancel", "Cancel")).clicked();
                });
            }
            BoardDialog::Delete { id, name, problem } => {
                let Some(a) = self.board.as_ref().map(|b| b.account.clone()) else { return false };
                ui.heading(visual(&fill("board.delete_title", "Delete {name}?", &[("name", name)])));
                wrapped(ui, t("board.delete_about", "Nobody can open it any more, and links to it show nothing. For 30 days you can have it back from the list of boards."), |t| t);
                trouble(ui, problem);
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let b = egui::Button::new(RichText::new(t("board.delete_yes", "Delete it")).color(egui::Color32::WHITE)).fill(crate::ui::BAD);
                    if ui.add_enabled(!busy, b).clicked() {
                        self.do_with_board(&ctx, &a, "DELETE", format!("/boards/{id}"), None, Then::Again);
                    }
                    keep = !ui.button(t("buttons.cancel", "Cancel")).clicked();
                });
            }
            BoardDialog::Object { search, asked, found, fresh, problem } => {
                let Some((a, o)) = self.board_place() else { return false };
                ui.heading(t("board.object_title", "Put an object on the board"));
                wrapped(ui, t("board.object_about", "It shows what the object is called now, and leads to it. Whoever can't look at its landscape sees only that there's an object."), |t| t.size(12.5).weak());
                field(ui, t("board.object_search", "Part of its name"), search, Some(fresh));
                if search.trim() != asked.as_str() && self.architecture.boards.list.found.is_none() {
                    *asked = search.trim().into();
                    if asked.is_empty() {
                        found.clear();
                    }
                    if !asked.is_empty() {
                        let (b, path) = (a.clone(), format!("/organizations/{o}/search?q={}", in_address(asked)));
                        self.architecture.boards.list.found = Some(asking(&ctx, move || async move {
                            let v = b.ask("GET", &path, None).await?;
                            serde_json::from_value(v).map_err(|e| Trouble::Away(e.to_string()))
                        }));
                    }
                }
                trouble(ui, problem);
                let mut chosen = None;
                // always as high, so that nothing moves away from the mouse
                egui::ScrollArea::vertical().max_height(260.0).auto_shrink([false, false]).show(ui, |ui| {
                    for f in found.iter() {
                        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
                        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{}, {}", f.name, f.within)));
                        if resp.hovered() || resp.has_focus() {
                            ui.painter().rect_filled(r, 6.0, ui.visuals().widgets.inactive.bg_fill);
                        }
                        let line = |a: f32, b: f32| Rect::from_min_max(pos2(r.left() + 10.0, r.top() + a), pos2(r.right() - 8.0, r.top() + b));
                        super::table::cell(ui.painter(), line(2.0, 21.0), &visual(&f.name), ui.visuals().text_color(), 14.0);
                        super::table::cell(ui.painter(), line(20.0, 38.0), &visual(&format!("{} · {}", f.within, f.place)), ui.visuals().weak_text_color(), 12.0);
                        if resp.clicked() {
                            chosen = Some(f.clone());
                        }
                    }
                    if found.is_empty() && !asked.is_empty() && self.architecture.boards.list.found.is_none() {
                        ui.label(RichText::new(t("board.object_none", "Nothing is called that in the landscapes that you can look at")).weak());
                    }
                });
                if let Some(f) = chosen
                    && let Some(id) = object_of(&f.target)
                {
                    let r = Reference { landscape: f.landscape, object: id };
                    // what kind it is comes with the next answer
                    self.put_reference(&r, Now::There { name: f.name, kind: ObjectKind::App, within: f.within });
                    if let Some(b) = &mut self.board {
                        b.names.remove(&r);
                    }
                    return false;
                }
                ui.add_space(6.0);
                keep = !ui.button(t("buttons.cancel", "Cancel")).clicked();
            }
            BoardDialog::Where { board, server, problem } => {
                ui.heading(t("board.where_title", "Make objects of what's drawn"));
                wrapped(ui, t("board.where_about", "Choose a landscape. What's on the board is put onto the diagram that opens there, and you're asked what each shape stands for. The board stays as it is."), |t| t.size(12.5).weak());
                trouble(ui, problem);
                let all: Vec<_> = self.sharing_list().into_iter().filter(|l| l.2).collect();
                if all.is_empty() {
                    ui.label(RichText::new(if self.lists_landscapes() { t("arch.asking", "Asking the server…") } else { t("board.no_landscape", "There's no landscape that you can change") }).weak());
                }
                let mut to = None;
                egui::ScrollArea::vertical().max_height(260.0).auto_shrink([false, false]).show(ui, |ui| {
                    for (id, name, _) in &all {
                        if ui.add(egui::Button::new(visual(name)).min_size(vec2(ui.available_width(), 30.0))).clicked() {
                            to = Some(id.clone());
                        }
                    }
                });
                if let Some(l) = to {
                    self.bring_board(&ctx, server, &l, board);
                    return self.dialog.is_some();
                }
                ui.add_space(6.0);
                keep = !ui.button(t("buttons.cancel", "Cancel")).clicked();
            }
            BoardDialog::Which { search, problem } => {
                let Some((a, o)) = self.board_place() else { return false };
                let Some(landscape) = self.shared().map(|x| x.landscape.clone()) else { return false };
                self.architecture.boards.list.gone = false;
                self.list_boards(&ctx, &a, &o);
                ui.heading(t("board.which_title", "Bring in a board"));
                wrapped(ui, t("board.which_about", "What's on it is put onto this diagram, and you're asked what each shape stands for. The board stays as it is."), |t| t.size(12.5).weak());
                looker(ui, search, t("board.search", "Search boards..."));
                trouble(ui, problem);
                let wanted = plain_name(search);
                let all = self.architecture.boards.list.all.clone();
                if all.is_empty() {
                    ui.label(RichText::new(if self.architecture.boards.list.listing.is_some() { t("arch.asking", "Asking the server…") } else { t("board.none_here", "There are no boards that you can look at") }).weak());
                }
                let mut which = None;
                egui::ScrollArea::vertical().max_height(300.0).auto_shrink([false, false]).show(ui, |ui| {
                    for b in all.iter().filter(|b| plain_name(&b.name).contains(&wanted)) {
                        if self.board_row(ui, &a, &BoardInfo { access: String::new(), ..b.clone() }, false, false) {
                            which = Some(b.id.clone());
                        }
                    }
                });
                if let Some(b) = which {
                    self.bring_board(&ctx, &a.server, &landscape, &b);
                    return self.dialog.is_some();
                }
                ui.add_space(6.0);
                keep = !ui.button(t("buttons.cancel", "Cancel")).clicked();
            }
        }
        keep
    }
}

/// The object that something found is, as the search tells it.
fn object_of(target: &Value) -> Option<Id> {
    target["object"].as_str().map(Into::into)
}

/// A text as it can stand in an address.
fn in_address(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() { char::from(b).to_string() } else { format!("%{b:02X}") }).collect()
}
