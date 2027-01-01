//! What's known about objects and connections besides their names: technologies, tags, teams and links. It's the same
//! at the side of a diagram and at the side of a table, for one or for several.

use super::inspector::{Picked, head, pick, pick_from, search_pick};
use super::objects::{listed, square};
use super::table::cell;
use super::{ArchitectureDialog, Page, connection_name, fields, kind_icon, kind_word};
use crate::app::{App, Dialog};
use crate::architecture::inventory::{self, Filter, List, Uses};
use crate::architecture::technologies::{self, Icon};
use crate::architecture::view::ink_on;
use crate::architecture::{Command, Id, Kind, Model, Object, ObjectKind, Record, Tag, TagGroup, Team, Technology, would};
use crate::icons;
use crate::lang::{fill, fill_plain, t, visual};
use crate::model::{new_id, now_ms};
use crate::ui::{BAD, bad, accent, first_button, icon_button, wrapped};
use egui::{Color32, FontId, Key, Painter, Rect, RichText, Sense, Stroke, TextureHandle, Ui, pos2, vec2};
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;

/// What's asked for before something is done.
pub enum KnowledgeDialog {
    /// Tells what comes of it first.
    Change { title: String, about: String, comes: Vec<(String, Vec<String>)>, problem: Option<String>, button: String, label: String, commands: Vec<Command> },
    /// A tag with its group, or with a new group if there's no `group`. What's `on` gets it as well.
    NewTag { name: String, group: Option<Id>, new_group: String, on: Option<(Kind, Vec<Id>)>, fresh: bool, problem: Option<String> },
    /// Asks before something gets a technology that's odd there.
    Odd { name: String, about: &'static str, kind: Kind, ids: Vec<Id>, picked: Id },
    NewObject { name: String, kind: ObjectKind, parent: Id, fresh: bool, problem: Option<String> },
    /// The name and address of a link, which is new without an `id`.
    Link { kind: Kind, of: Id, id: Option<Id>, name: String, url: String, fresh: bool },
    /// Where a link leads, before it's opened.
    Open { link: String },
    /// Channels that the model has already.
    Channels(super::channels::Finding),
    /// Pages of Markdown to be taken over.
    Pages(super::pages_from::Pages),
}

/// A diagram with a line through it.
const OFF: &str = "M2.5 3.5 L9 3.5 L9 8 L2.5 8 Z M11 12 L17.5 12 L17.5 16.5 L11 16.5 Z M6 8 L6 14 L11 14 M16.5 2.5 L3.5 17.5";

/// The colours that new tags get, one after the other.
pub(super) const TAG_COLORS: [&str; 8] = ["#ffc9c9", "#a5d8ff", "#b2f2bb", "#ffec99", "#d0bfff", "#ffd8a8", "#99e9f2", "#fcc2d7"];
pub(super) const TEAM_COLORS: [&str; 6] = ["#1971c2", "#2f9e44", "#c2255c", "#6741d9", "#0c8599", "#846358"];

/// A colour of the model as it's seen in this theme.
pub(super) fn shade(css: &str, dark: bool) -> Color32 {
    let c = crate::color::resolve(css, dark);
    Color32::from_rgba_unmultiplied(c.0, c.1, c.2, c.3)
}

/// The ground and the ink of a tag.
pub(super) fn tag_colors(color: &str, dark: bool) -> (Color32, Color32) {
    let color = if color.is_empty() { "#e9ecef" } else { color };
    (shade(color, dark), shade(ink_on(color), dark))
}

/// The icon of a technology, ready to be painted.
#[derive(Clone)]
pub(super) enum Shown {
    Badge(String, Color32, Color32),
    Picture(TextureHandle),
}

impl Shown {
    pub fn paint(&self, p: &Painter, r: Rect, bright: bool) {
        let k = if bright { 1.0 } else { 0.45 };
        match self {
            Shown::Badge(letters, fill, ink) => {
                p.rect_filled(r, r.width() * 0.22, fill.gamma_multiply(k));
                let size = r.width() * if letters.chars().count() > 2 { 0.42 } else { 0.54 };
                p.text(r.center(), egui::Align2::CENTER_CENTER, letters, FontId::proportional(size), ink.gamma_multiply(k));
            }
            Shown::Picture(t) => {
                let all = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
                p.image(t.id(), r, all, Color32::WHITE.gamma_multiply(k));
            }
        }
    }
}

enum Did {
    Nothing,
    Clicked,
    Removed,
}

/// How a chip looks: its colours, its icon, and whether only some have it.
struct Chip<'a> {
    name: &'a str,
    colors: Option<(Color32, Color32)>,
    icon: Option<Shown>,
    /// How many of how many have it, if not all.
    some: Option<(usize, usize)>,
    lit: bool,
    about: String,
    removable: bool,
}

/// One thing of a list, that can be clicked and taken away.
fn chip(ui: &mut Ui, c: &Chip) -> Did {
    let text = match c.some {
        Some((n, of)) => format!("{}  {n}/{of}", visual(c.name)),
        None => visual(c.name),
    };
    let ink = c.colors.filter(|_| c.some.is_none()).map_or(ui.visuals().text_color(), |c| c.1);
    let before = if c.icon.is_some() { 24.0 } else { 8.0 };
    let after = if c.removable { 22.0 } else { 8.0 };
    let room = ui.max_rect().width() - before - after;
    let mut job = egui::text::LayoutJob::simple_singleline(text, FontId::proportional(12.5), ink);
    job.wrap = egui::text::TextWrapping::truncate_at_width(room);
    let g = ui.painter().layout_job(job);
    let (r, resp) = ui.allocate_exact_size(vec2(before + g.size().x + after, 23.0), Sense::click());
    let label = match c.some {
        Some((n, of)) => fill("arch.some_have_it", "{name}, on {count} of {all}", &[("name", c.name), ("count", &n.to_string()), ("all", &of.to_string())]),
        None => c.name.to_string(),
    };
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, c.lit, &label));
    let v = ui.visuals();
    let quiet = v.widgets.inactive.bg_fill;
    let ground = c.colors.map_or(quiet, |c| c.0);
    let edge = if c.lit { accent(v.dark_mode) } else { ink.gamma_multiply(if resp.hovered() { 0.5 } else { 0.16 }) };
    match c.some {
        // only an outline in its colour
        Some(_) => ui.painter().rect(r, 6.0, v.panel_fill, Stroke::new(1.5, ground), egui::StrokeKind::Inside),
        None => ui.painter().rect(r, 6.0, ground, Stroke::new(if c.lit { 1.8 } else { 1.0 }, edge), egui::StrokeKind::Inside),
    };
    if let Some(i) = &c.icon {
        i.paint(ui.painter(), square(r.left() + 13.0, r, 15.0), true);
    }
    ui.painter().galley(pos2(r.left() + before, r.center().y - g.size().y / 2.0), g, ink);
    let mut did = Did::Nothing;
    if c.removable {
        let at = square(r.right() - 11.0, r, 11.0);
        let off = ui.interact(at.expand(4.0), resp.id.with("off"), Sense::click());
        let label = fill("arch.take_away", "Remove {name}", &[("name", c.name)]);
        off.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
        icons::paint(ui.painter(), at, icons::CLOSE, ink.gamma_multiply(if off.hovered() { 1.0 } else { 0.6 }), 1.3);
        if off.on_hover_text(label).clicked() {
            did = Did::Removed;
        }
    }
    let resp = if c.about.is_empty() { resp } else { resp.on_hover_text(&c.about) };
    if resp.clicked() { Did::Clicked } else { did }
}

/// A field that adds what's typed in it with Enter, or with the button after it.
pub(super) fn add_field(ui: &mut Ui, id: &str, label: &str) -> Option<String> {
    let key = egui::Id::unique(("add field", id));
    let mut text = ui.data(|d| d.get_temp::<String>(key)).unwrap_or_default();
    let mut out = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let edit = egui::TextEdit::singleline(&mut text).id(key).hint_text(label).desired_width(ui.available_width() - 50.0);
        let edit = ui.add(edit.margin(egui::Margin::symmetric(6, 4)));
        edit.widget_info(|| {
            let mut w = egui::WidgetInfo::text_edit(true, &text, &text, "");
            w.label = Some(label.into());
            w
        });
        let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        let add = ui.add_enabled(!text.trim().is_empty(), egui::Button::new(t("arch.add", "Add")));
        add.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{}: {label}", t("arch.add", "Add"))));
        if (enter || add.clicked()) && !text.trim().is_empty() {
            out = Some(text.split_whitespace().collect::<Vec<_>>().join(" "));
            text.clear();
            // for the next one
            edit.request_focus();
        }
    });
    ui.data_mut(|d| d.insert_temp(key, text));
    out
}

/// Names of a kind, to tell a new one from those there are.
pub(super) fn is_taken<'a>(name: &str, mut all: impl Iterator<Item = &'a String>) -> bool {
    let name = crate::architecture::plain_name(name);
    all.any(|n| crate::architecture::plain_name(n) == name)
}

pub(super) fn new_tag(m: &Model, name: &str, group: Option<&Id>) -> (Id, Vec<Command>) {
    let mut commands = vec![];
    let group = group.cloned().or_else(|| inventory::tags_in_order(m).first().map(|g| g.0.id.clone())).unwrap_or_else(|| {
        let g = TagGroup { id: new_id(), name: t("arch.first_tag_group", "General").into(), icon: "tag".into(), ..Default::default() };
        let id = g.id.clone();
        commands.push(Command::Put { record: Record::TagGroup(Arc::new(g)) });
        id
    });
    let order = m.tags.values().filter(|t| t.group == group).map(|t| t.order + 1.0).fold(0.0, f64::max);
    let color = TAG_COLORS[m.tags.len() % TAG_COLORS.len()].to_string();
    let tag = Tag { id: new_id(), name: name.into(), group, color, order, ..Default::default() };
    let id = tag.id.clone();
    commands.push(Command::Put { record: Record::Tag(Arc::new(tag)) });
    (id, commands)
}

/// What there is to do for a tag in a group, or in a new one of that name, that these get.
fn new_tag_in(m: &Model, name: &str, group: Option<&Id>, new_group: &str, on: Option<&(Kind, Vec<Id>)>) -> Result<Vec<Command>, String> {
    let one_line = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let (name, new_group) = (one_line(name), one_line(new_group));
    if name.is_empty() || group.is_none() && new_group.is_empty() {
        return Err(t("arch.needs_name", "It needs a name").into());
    }
    let taken = |name: &str| fill("arch.taken", "There's already one called “{name}”", &[("name", name)]);
    let mut commands = vec![];
    let group = match group {
        Some(g) if is_taken(&name, m.tags.values().filter(|t| t.group == *g).map(|t| &t.name)) => return Err(taken(&name)),
        Some(g) => g.clone(),
        None if is_taken(&new_group, m.tag_groups.values().map(|g| &g.name)) => return Err(taken(&new_group)),
        None => {
            let order = m.tag_groups.values().map(|g| g.order + 1.0).fold(0.0, f64::max);
            let g = TagGroup { id: new_id(), name: new_group, icon: "tag".into(), order, ..Default::default() };
            let id = g.id.clone();
            commands.push(Command::Put { record: Record::TagGroup(Arc::new(g)) });
            id
        }
    };
    let (id, more) = new_tag(m, &name, Some(&group));
    commands.extend(more);
    if let Some((kind, ids)) = on {
        commands.extend(inventory::assign(m, *kind, ids, List::Tags, &id, true));
    }
    Ok(commands)
}

pub(super) fn new_team(m: &Model, name: &str) -> (Id, Command) {
    let color = TEAM_COLORS[m.teams.len() % TEAM_COLORS.len()].to_string();
    let team = Team { id: new_id(), name: name.into(), color, ..Default::default() };
    (team.id.clone(), Command::Put { record: Record::Team(Arc::new(team)) })
}

/// A technology of the catalog as it's in the model, or how it gets there.
pub(super) fn from_catalog(m: &Model, key: &str) -> Option<(Id, Option<Command>)> {
    let k = technologies::find(key)?;
    if let Some(t) = technologies::in_model(m, k) {
        return Some((t.id.clone(), None));
    }
    let id = new_id();
    Some((id.clone(), Some(Command::Put { record: Record::Technology(Arc::new(k.record(id))) })))
}

/// What the ids of those start with that are only in the catalog.
/// The same for one that an organization keeps on a server.
const THEIRS: &str = "theirs:";
const CATALOG: &str = "catalog:";

impl App {
    pub(super) fn technology_icon(&self, ctx: &egui::Context, t: &Technology) -> Option<Shown> {
        let files = &self.session()?.project().files;
        match technologies::icon(t, files)? {
            Icon::Badge(letters, color) => Some(Shown::Badge(letters, shade(color, self.prefs.dark), shade("#ffffff", self.prefs.dark))),
            Icon::Picture(file) => {
                if let Some(t) = self.architecture.pictures.borrow().get(&file) {
                    return Some(Shown::Picture(t.clone()));
                }
                let p = self.canvas.images.get(&file, files)?;
                let image = egui::ColorImage::from_rgba_premultiplied([p.width() as usize, p.height() as usize], p.data());
                let t = ctx.load_texture(&file, image, egui::TextureOptions::LINEAR);
                self.architecture.pictures.borrow_mut().insert(file, t.clone());
                Some(Shown::Picture(t))
            }
        }
    }

    /// A part of the side, for one or more objects, or for one or more connections.
    pub(super) fn knowledge(&mut self, ui: &mut Ui, kind: Kind, ids: &[Id]) {
        for list in [List::Technologies, List::Tags, List::Teams] {
            self.list_part(ui, kind, ids, list);
        }
        if let [id] = ids {
            if kind == Kind::Object {
                self.place_part(ui, id);
            }
            self.link_part(ui, kind, id);
        }
    }

    fn list_part(&mut self, ui: &mut Ui, kind: Kind, ids: &[Id], list: List) {
        let Some(s) = self.session() else { return };
        let m = s.model();
        // some can't have any
        let ids: Vec<Id> = ids.iter().filter(|id| list.of(m, kind, id).is_some()).cloned().collect();
        if ids.is_empty() {
            return;
        }
        let (title, add) = match list {
            List::Tags => (t("arch.tags", "Tags"), t("arch.add_tag", "Add a tag")),
            List::Technologies => (t("arch.technologies", "Technologies"), t("arch.add_technology", "Add a technology")),
            List::Teams => (t("arch.owned_by", "Owned by"), t("arch.add_team", "Add a team")),
        };
        let edit = !self.view;
        let all = inventory::shared(m, kind, &ids, list);
        if all.is_empty() && !edit {
            return;
        }
        head(ui, title);
        let object = if let ([id], Kind::Object) = (&ids[..], kind) { m.objects.get(id).cloned() } else { None };
        let main = object.as_ref().filter(|o| list == List::Technologies && o.technologies.len() > 1).and_then(|o| technologies::shown_on(m, o)).map(|t| t.id.clone());
        let (mut done, mut unfold) = (None, None);
        let mut chips = |ui: &mut Ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            for (id, n) in &all {
                let Some(m) = self.session().map(|s| s.model()) else { return };
                let (name, colors, icon) = match list {
                    List::Tags => m.tags.get(id).map(|t| (t.name.clone(), Some(tag_colors(&t.color, self.prefs.dark)), None)),
                    List::Teams => m.teams.get(id).map(|t| {
                        let ink = shade(if t.color.is_empty() { "#495057" } else { &t.color }, self.prefs.dark);
                        (t.name.clone(), Some((ui.visuals().panel_fill, ink)), None)
                    }),
                    List::Technologies => m.technologies.get(id).map(|t| (t.name.clone(), None, self.technology_icon(ui.ctx(), t))),
                }
                .unwrap_or_default();
                let some = (*n < ids.len()).then_some((*n, ids.len()));
                let about = match (some, &main) {
                    _ if !edit && !(list == List::Teams && some.is_none() && self.shared().is_some()) => String::new(),
                    (Some(_), _) => t("arch.give_to_all", "Click to give it to all of them").into(),
                    (None, Some(m)) if m == id => t("arch.is_icon", "Its icon is on the diagrams").into(),
                    (None, Some(_)) => t("arch.make_icon", "Click to have its icon on the diagrams").into(),
                    _ if list == List::Teams && self.shared().is_some() => t("arch.see_members", "Click to see who's in it").into(),
                    _ => String::new(),
                };
                let unfolds = list == List::Teams && some.is_none() && self.shared().is_some();
                let lit = main.as_ref() == Some(id) || unfolds && self.architecture.open_team.as_ref() == Some(id);
                match chip(ui, &Chip { name: &name, colors, icon, some, lit, about, removable: edit }) {
                    Did::Removed => done = Some((name, id.clone(), false)),
                    Did::Clicked if unfolds => unfold = Some(id.clone()),
                    Did::Clicked if edit && (some.is_some() || main.as_ref().is_some_and(|m| m != id)) => done = Some((name, id.clone(), true)),
                    _ => {}
                }
            }
        };
        if !all.is_empty() {
            ui.horizontal_wrapped(&mut chips);
        }
        if let Some(id) = unfold {
            let now = &mut self.architecture.open_team;
            *now = if now.as_ref() == Some(&id) { None } else { Some(id) };
        }
        if let Some(team) = self.architecture.open_team.clone().filter(|t| list == List::Teams && all.iter().any(|a| a.0 == *t)) {
            ui.indent("members", |ui| self.members_part(ui, &team, false));
        }
        if let Some((name, id, on)) = done {
            if let (true, Some(_), Some(o)) = (on, &main, &object) {
                return self.patch(&format!("Change icon of {}", o.name), Kind::Object, &o.id.clone(), json!({ "icon": id }));
            }
            let c = self.session().map(|s| inventory::assign(s.model(), kind, &ids, list, &id, on)).unwrap_or_default();
            self.carry_out(&if on { format!("Add {name}") } else { format!("Remove {name}") }, c);
            return;
        }
        if !edit {
            return;
        }
        let everywhere = |id: &Id| all.iter().any(|a| a.0 == *id && a.1 == ids.len());
        let offered = if egui::Popup::is_any_open(ui.ctx()) { self.offered(list).into_iter().filter(|a| !everywhere(&a.0)).collect() } else { vec![] };
        let salt = format!("add {list:?}");
        let picked = match list {
            List::Tags => super::inspector::pick_placed(ui, &salt, add, offered, t("arch.create_in_group", "Create “{name}” in another group…")),
            _ => pick_from(ui, &salt, add, None, add, offered, (true, false)),
        };
        match picked {
            Some(Picked::NewIn(name)) => self.ask_new_tag(&name, Some((kind, ids))),
            Some(p) => self.give(kind, &ids, list, p),
            None => {}
        }
    }

    /// What can be chosen for a list: what's in the model, and for technologies also what's in the catalog.
    fn offered(&self, list: List) -> Vec<(Id, String)> {
        let Some(m) = self.session().map(|s| s.model()) else { return vec![] };
        match list {
            List::Teams => {
                // those of an organization can own something in each of its landscapes
                let theirs = self.shared().map(|x| x.teams.iter().filter(|t| !m.teams.contains_key(&t.id)).map(|t| (t.id.clone(), t.name.clone())).collect::<Vec<_>>());
                m.teams.values().map(|t| (t.id.clone(), t.name.clone())).chain(theirs.into_iter().flatten()).collect()
            }
            List::Tags => {
                let twice = |t: &Tag| m.tags.values().filter(|o| crate::architecture::plain_name(&o.name) == crate::architecture::plain_name(&t.name)).count() > 1;
                let name = |t: &Tag| if twice(t) { format!("{} ({})", t.name, m.name_of(Kind::TagGroup, &t.group)) } else { t.name.clone() };
                m.tags.values().map(|t| (t.id.clone(), name(t))).collect()
            }
            List::Technologies => {
                let own = m.technologies.values().map(|t| (t.id.clone(), t.name.clone()));
                let known = technologies::CATALOG.iter().filter(|k| technologies::in_model(m, k).is_none());
                let theirs = self.shared().map(|x| x.technologies.iter().filter(|t| !m.technologies.contains_key(&t.id)).map(|t| (format!("{THEIRS}{}", t.id), t.name.clone())).collect::<Vec<_>>());
                own.chain(theirs.into_iter().flatten()).chain(known.map(|k| (format!("{CATALOG}{}", k.key), k.name.to_string()))).collect()
            }
        }
    }

    /// Asks for a new tag and the group it's in, which can be a new one too.
    pub(super) fn ask_new_tag(&mut self, name: &str, on: Option<(Kind, Vec<Id>)>) {
        self.settle();
        let group = self.session().and_then(|s| inventory::tags_in_order(s.model()).first().map(|g| g.0.id.clone()));
        let d = KnowledgeDialog::NewTag { name: name.into(), group, new_group: String::new(), on, fresh: true, problem: None };
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Knowledge(d)));
    }

    /// Why a technology that was chosen is odd on one of these, if it is.
    fn is_odd(&self, kind: Kind, ids: &[Id], picked: &str) -> Option<&'static str> {
        use technologies::Odd;
        let m = self.session()?.model();
        let key = picked.strip_prefix(CATALOG).or_else(|| Some(m.technologies.get(picked)?.icon.as_str()))?;
        let odd = match kind {
            Kind::Connection => technologies::odd_on(key, None),
            _ => ids.iter().filter_map(|i| m.objects.get(i)).find_map(|o| technologies::odd_on(key, Some(m.meant(o).kind))),
        }?;
        Some(match odd {
            Odd::AppsHaveIt => t("arch.odd_apps", "That's what apps are written in or with. A system usually has it on the apps inside it, where it can be told which one."),
            Odd::ItRunsThere => t("arch.odd_runs", "That's what things run on. Usually an app or a node has it, and not what it's made of."),
            Odd::NotAWay => t("arch.odd_way", "A connection usually has what's spoken on it, such as a protocol. What's at its ends has what that's made of."),
        })
    }

    /// Gives what was chosen, or something new, to all of these in one step. It's asked first if that's odd.
    pub(super) fn give(&mut self, kind: Kind, ids: &[Id], list: List, p: Picked) {
        if let (List::Technologies, Picked::One(id)) = (list, &p)
            && let Some(about) = self.is_odd(kind, ids, id)
        {
            self.settle();
            let name = id.strip_prefix(CATALOG).and_then(technologies::find).map(|k| k.name.to_string());
            let name = name.or_else(|| Some(self.session()?.model().name_of(Kind::Technology, id))).unwrap_or_default();
            let d = KnowledgeDialog::Odd { name, about, kind, ids: ids.to_vec(), picked: id.clone() };
            self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Knowledge(d)));
            return;
        }
        self.give_now(kind, ids, list, p);
    }

    fn give_now(&mut self, kind: Kind, ids: &[Id], list: List, p: Picked) {
        self.settle();
        let Some(m) = self.session().map(|s| s.model()) else { return };
        let mut commands = vec![];
        let (id, name) = match (p, list) {
            (Picked::Nothing | Picked::NewIn(_), _) => return,
            (Picked::One(id), List::Technologies) if id.starts_with(THEIRS) => return self.bring_technology(&id[THEIRS.len()..], kind, ids),
            (Picked::One(id), List::Teams) if !m.teams.contains_key(&id) => {
                let Some(t) = self.shared().and_then(|x| x.teams.iter().find(|t| t.id == id).cloned()) else { return };
                let name = t.name.clone();
                commands.push(Command::Put { record: Record::Team(Arc::new(t)) });
                (id, name)
            }
            (Picked::One(id), _) => match id.strip_prefix(CATALOG) {
                Some(key) => {
                    let Some((id, put)) = from_catalog(m, key) else { return };
                    commands.extend(put);
                    (id, technologies::find(key).map(|k| k.name.to_string()).unwrap_or_default())
                }
                None => {
                    let kind = [(List::Tags, Kind::Tag), (List::Technologies, Kind::Technology), (List::Teams, Kind::Team)].into_iter().find(|k| k.0 == list).map_or(Kind::Tag, |k| k.1);
                    let name = m.name_of(kind, &id);
                    (id, name)
                }
            },
            (Picked::New(name), List::Tags) => {
                let (id, c) = new_tag(m, &name, None);
                commands.extend(c);
                (id, name)
            }
            (Picked::New(name), List::Teams) => {
                let (id, c) = new_team(m, &name);
                commands.push(c);
                (id, name)
            }
            (Picked::New(name), List::Technologies) => {
                let t = Technology { id: new_id(), name: name.clone(), ..Default::default() };
                let id = t.id.clone();
                commands.push(Command::Put { record: Record::Technology(Arc::new(t)) });
                (id, name)
            }
        };
        commands.extend(inventory::assign(m, kind, ids, list, &id, true));
        self.carry_out(&format!("Add {name}"), commands);
    }

    /// The diagrams that something is on, each leading there.
    pub(super) fn references(&mut self, ui: &mut Ui, kind: Kind, id: &str) {
        let Some(s) = self.session() else { return };
        let on = if kind == Kind::Object { s.graph().shown_in(id) } else { s.graph().drawn_in(id) };
        let mut on = on.to_vec();
        on.sort_by_cached_key(|d| crate::architecture::plain_name(&s.model().name_of(Kind::Diagram, d)));
        let here = if self.page().is_none() { self.arch.as_ref().and_then(|v| v.diagram.clone()) } else { None };
        if kind == Kind::Object {
            self.tasks_of(ui, id);
        }
        let Some(s) = self.session() else { return };
        ui.add_space(4.0);
        let title = match &on[..] {
            [] => t("arch.gap_diagram", "On no diagram").to_string(),
            [d] if Some(d) == here.as_ref() => t("arch.on_one", "On this diagram only").into(),
            [_] => t("arch.on_a_single", "On 1 diagram").into(),
            _ => fill("arch.on_many", "On {count} diagrams", &[("count", &on.len().to_string())]),
        };
        ui.label(RichText::new(title).size(12.0).weak());
        if on.first() == here.as_ref() && on.len() == 1 {
            return self.more_about(ui, kind, id);
        }
        let names: Vec<String> = on.iter().map(|d| s.model().name_of(Kind::Diagram, d)).collect();
        let mut wanted = None;
        let height = 24.0;
        egui::ScrollArea::vertical().id_salt("references").max_height(height * 7.5).show_rows(ui, height, on.len(), |ui, seen| {
            for i in seen {
                let is_here = here.as_ref() == Some(&on[i]);
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), height), if is_here { Sense::hover() } else { Sense::click() });
                let label = fill("arch.show_on", "Show on {name}", &[("name", &names[i])]);
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, !is_here, &label));
                let v = ui.visuals();
                if resp.hovered() && !is_here {
                    ui.painter().rect_filled(r, 5.0, v.widgets.inactive.bg_fill);
                }
                let ink = if is_here { v.weak_text_color() } else { v.text_color() };
                icons::paint(ui.painter(), square(r.left() + 10.0, r, 14.0), icons::DIAGRAM, if is_here { ink } else { accent(v.dark_mode) }, 1.2);
                cell(ui.painter(), r.with_min_x(r.left() + 23.0), &visual(&names[i]), ink, 13.0);
                if resp.clicked() {
                    wanted = Some(on[i].clone());
                }
            }
        });
        if let Some(d) = wanted {
            self.show_where(kind, id, Some(&d));
        }
        self.more_about(ui, kind, id);
    }

    /// The flows and decisions about something, and what was done to it.
    fn more_about(&mut self, ui: &mut Ui, kind: Kind, id: &str) {
        if !self.shows_flows() {
            self.told_in_flows(ui, id);
        }
        self.decisions_about(ui, kind, id);
        self.written_about(ui, kind, id);
        let n = self.history_count(kind, id);
        if n > 0 && Self::way(ui, super::history::CLOCK, &fill("arch.history_n", "History ({n})", &[("n", &n.to_string())]), true) {
            self.show_history_of(kind, id);
        }
    }

    /// A line that leads somewhere else. The text is as it's seen.
    pub(super) fn way(ui: &mut Ui, icon: &str, text: &str, enabled: bool) -> bool {
        let sense = if enabled { Sense::click() } else { Sense::hover() };
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), sense);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, text));
        let v = ui.visuals();
        if enabled && (resp.hovered() || resp.has_focus()) {
            ui.painter().rect_filled(r, 5.0, v.widgets.inactive.bg_fill);
        }
        let ink = if enabled { v.text_color() } else { v.weak_text_color() };
        icons::paint(ui.painter(), square(r.left() + 10.0, r, 14.0), icon, ink, 1.2);
        cell(ui.painter(), r.with_min_x(r.left() + 23.0).with_max_x(r.right() - 14.0), text, ink, 13.0);
        if enabled {
            icons::paint(ui.painter(), square(r.right() - 8.0, r, 10.0), icons::CHEVRON, v.weak_text_color(), 1.2);
        }
        resp.clicked()
    }

    /// What's about the rows that are chosen in a table, and what can be done with them.
    pub(super) fn about_rows(&mut self, ui: &mut Ui, kind: Kind, ids: &[Id]) {
        let Some(s) = self.session() else { return };
        let m = s.model();
        match ids {
            [] => {
                ui.add_space(30.0);
                let about = t("arch.choose_row", "Click a row to see and change it. With Ctrl or Shift you choose several.");
                ui.label(RichText::new(about).weak());
            }
            [id] if kind == Kind::Object => {
                let Some(o) = m.objects.get(id).cloned() else { return };
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                    let named = self.session().map(|s| (super::shown_icon(s.model(), &o), crate::architecture::view::type_name(s.model(), &o)));
                    let (icon, words) = named.unwrap_or_default();
                    icons::paint(ui.painter(), r, icon, ui.visuals().text_color(), 1.3);
                    ui.label(RichText::new(words).strong());
                    self.row_buttons(ui, kind, ids);
                });
                if self.view { self.read_about(ui, kind, id, &o.name, &o.description) } else { self.object_fields(ui, id) }
                if self.view {
                    self.instance_section(ui, &o);
                    self.runs_section(ui, id);
                    self.releases_section(ui, id);
                    if self.memory_section(ui, id) {
                        self.remember_button(ui, id);
                    }
                }
                self.references(ui, kind, id);
                let Some(s) = self.session() else { return };
                let g = s.graph();
                let own = g.with_inside(id);
                let n = own.iter().flat_map(|o| g.outgoing(o).iter().chain(g.incoming(o))).collect::<std::collections::HashSet<_>>().len();
                let text = if n == 1 { t("arch.one_connection_long", "1 connection").to_string() } else { fill("arch.n_connections", "{count} connections", &[("count", &n.to_string())]) };
                if o.kind != ObjectKind::Group && Self::way(ui, Page::Connections.icon(), &text, n > 0) {
                    self.show_rows(Page::Connections, Filter { within: Some(id.clone()), ..Default::default() });
                }
            }
            [id] => {
                let Some(c) = m.connections.get(id).cloned() else { return };
                let name = connection_name(m, id);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("arch.connection", "Connection")).strong());
                    self.row_buttons(ui, kind, ids);
                });
                if let Some(r) = c.relation.filter(|_| self.view) {
                    ui.label(RichText::new(super::relation_word(r)).weak());
                }
                if self.view { self.read_about(ui, kind, id, &name, &c.description) } else { self.connection_fields(ui, id) }
                self.references(ui, kind, id);
                head(ui, t("arch.its_ends", "Its ends"));
                for end in [Some(&c.from), Some(&c.to), c.via.as_ref()].into_iter().flatten() {
                    let Some(o) = self.session().and_then(|s| s.model().objects.get(end).cloned()) else { continue };
                    if Self::way(ui, kind_icon(o.kind), &visual(&o.name), true) {
                        return self.show_row(Kind::Object, end);
                    }
                }
            }
            _ if self.view => {
                ui.label(RichText::new(fill("arch.selected", "{count} selected", &[("count", &ids.len().to_string())])).strong());
            }
            _ => {
                ui.horizontal(|ui| self.row_buttons(ui, kind, ids));
                if kind == Kind::Object {
                    self.many_fields(ui, ids, &[]);
                } else {
                    self.many_fields(ui, &[], ids);
                    self.via_of_many(ui, ids);
                }
            }
        }
    }

    /// What can be done with the rows that are chosen, at the end of the line above.
    fn row_buttons(&mut self, ui: &mut Ui, kind: Kind, ids: &[Id]) {
        let one = ids.first().filter(|_| kind == Kind::Object && ids.len() == 1);
        if self.view {
            if let Some(o) = one {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| self.follow_icon(ui, o));
            }
            return;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            if icon_button(ui, icons::DELETE, t("arch.delete_from_model", "Delete from the model…"), false, true, 26.0, "").clicked() {
                self.ask_delete_all(kind, ids);
            }
            if icon_button(ui, OFF, t("arch.off_all_diagrams", "Remove from all diagrams…"), false, true, 26.0, "").clicked() {
                self.ask_take_off(kind, ids);
            }
            if kind == Kind::Object && icon_button(ui, icons::DUPLICATE, t("arch.duplicate", "Duplicate"), false, true, 26.0, "").clicked() {
                self.duplicate_objects(ids);
            }
            if let Some(o) = one {
                self.follow_icon(ui, o);
            }
        });
    }

    /// What's known, without anything to change it with.
    fn read_about(&mut self, ui: &mut Ui, kind: Kind, id: &Id, name: &str, description: &str) {
        ui.label(RichText::new(visual(name)).size(16.0));
        let caption = self.session().and_then(|s| Some(s.model().objects.get(id)?.caption.clone())).unwrap_or_default();
        if !caption.is_empty() {
            wrapped(ui, &caption, |t| t);
        }
        self.knowledge(ui, kind, std::slice::from_ref(id));
        if !description.trim().is_empty() {
            self.write_button(ui, kind, id);
        }
    }

    /// What several connections go through.
    fn via_of_many(&mut self, ui: &mut Ui, ids: &[Id]) {
        let Some(m) = self.session().map(|s| s.model()) else { return };
        let mut now = ids.iter().filter_map(|c| Some(m.connections.get(c)?.via.clone()));
        let first = now.next().flatten();
        let same = now.all(|v| v == first);
        let own = |o: &&Arc<Object>| !matches!(o.kind, ObjectKind::Root | ObjectKind::Group | ObjectKind::Actor);
        let first = first.filter(|_| same);
        let all = super::objects::all_or(ui, first.as_ref(), || m.objects.values().filter(own).map(|o| listed(m, o)).collect());
        let nothing = if same { t("arch.nothing", "Nothing") } else { t("arch.mixed", "Mixed") };
        head(ui, t("arch.via", "Goes through"));
        let via = match search_pick(ui, "via", t("arch.via", "Goes through"), first.as_ref(), nothing, all, false) {
            Some(Picked::One(o)) => json!(o),
            Some(Picked::Nothing) => json!(null),
            _ => return,
        };
        let c = ids.iter().map(|id| Command::Patch { kind: Kind::Connection, id: id.clone(), fields: fields(json!({ "via": via })) });
        self.carry_out("Change what connections go through", c.collect());
    }

    // -------------------------------------------------- asking before things

    fn ask_change(&mut self, title: &str, about: String, changed: &str, ids: &[Id], (button, label): (&str, String), commands: Vec<Command>) {
        let Some(m) = self.session().map(|s| s.model()) else { return };
        let (comes, problem) = match would(m, &commands, now_ms()) {
            Err(e) => (vec![], Some(e.message)),
            Ok(set) => (super::dialogs::consequences(m, &set, ids, changed), None),
        };
        let d = KnowledgeDialog::Change { title: title.into(), about, comes, problem, button: button.into(), label, commands };
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Knowledge(d)));
    }

    /// Asks before these are deleted from the model, and tells what goes with them.
    pub fn ask_delete_all(&mut self, kind: Kind, ids: &[Id]) {
        self.settle();
        let Some(m) = self.session().map(|s| s.model()) else { return };
        if let ([id], Kind::Object | Kind::Connection | Kind::Diagram) = (ids, kind) {
            return self.ask_delete(kind, id);
        }
        let commands = inventory::delete_all(m, kind, ids);
        let title = t("arch.delete_for_good", "Delete from the model?");
        let button = t("arch.delete_everywhere", "Delete everywhere");
        let changed = t("arch.goes_off", "Taken off");
        if let [id] = ids {
            let name = m.name_of(kind, id);
            let about = fill_plain("arch.delete_label_about", "“{name}” is taken off everything that has it. What has it stays.", &[("name", &name)]);
            return self.ask_change(title, about, changed, ids, (button, format!("Delete {name}")), commands);
        }
        let n = ids.len().to_string();
        let names: Vec<String> = ids.iter().take(8).map(|id| if kind == Kind::Connection { connection_name(m, id) } else { m.name_of(kind, id) }).collect();
        let mut names = names.join(", ");
        if ids.len() > 8 {
            names += &fill("arch.and_more", ", and {count} more", &[("count", &(ids.len() - 8).to_string())]);
        }
        let about = fill_plain("arch.delete_all_about", "These {count} are deleted from every diagram: {names}.", &[("count", &n), ("names", &names)]);
        let what = if kind == Kind::Object { "objects" } else { "connections" };
        self.ask_change(title, about, t("arch.goes_changed", "Also changed"), ids, (button, format!("Delete {n} {what}")), commands);
    }

    /// The same before they're taken off all diagrams.
    pub fn ask_take_off(&mut self, kind: Kind, ids: &[Id]) {
        self.settle();
        let Some(m) = self.session().map(|s| s.model()) else { return };
        let commands = inventory::take_off(m, kind, ids);
        if commands.is_empty() {
            return self.tell(t("arch.on_none", "That isn't on any diagram"));
        }
        let what = match ids {
            [id] if kind == Kind::Connection => connection_name(m, id),
            [id] => m.name_of(kind, id),
            _ if kind == Kind::Object => format!("{} objects", ids.len()),
            _ => format!("{} connections", ids.len()),
        };
        let title = t("arch.take_off", "Remove from all diagrams?");
        let about = t("arch.take_off_about", "It stays in the model, with all that's known about it.").to_string();
        self.ask_change(title, about, "", ids, (t("arch.take_off_button", "Remove from diagrams"), format!("Remove {what} from diagrams")), commands);
    }

    /// Returns whether it stays open.
    pub(super) fn knowledge_dialog(&mut self, ui: &mut Ui, d: &mut KnowledgeDialog) -> bool {
        let cancel = |ui: &mut Ui| ui.button(t("buttons.cancel", "Cancel")).clicked();
        let mut keep = true;
        match d {
            KnowledgeDialog::Channels(f) => return self.channels_dialog(ui, f),
            KnowledgeDialog::Pages(x) => return self.pages_dialog(ui, x),
            KnowledgeDialog::Change { title, about, comes, problem, button, label, commands } => {
                ui.set_width(420.0);
                ui.heading(&**title);
                wrapped(ui, about, |t| t);
                if let Some(p) = problem {
                    ui.colored_label(bad(ui), visual(p));
                }
                super::dialogs::consequence_list(ui, comes);
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if problem.is_none() {
                        let b = egui::Button::new(RichText::new(&**button).color(Color32::WHITE)).fill(BAD);
                        if ui.add(b).clicked() {
                            keep = false;
                            self.carry_out(label, std::mem::take(commands));
                        }
                    }
                    keep &= !cancel(ui);
                });
            }
            KnowledgeDialog::Odd { name, about, kind, ids, picked } => {
                ui.set_width(400.0);
                ui.heading(visual(&fill("arch.odd_here", "{name} is unusual here", &[("name", name)])));
                wrapped(ui, about, |t| t);
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if first_button(ui, t("arch.add_anyway", "Add it anyway"), vec2(130.0, 28.0)).clicked() {
                        keep = false;
                        self.give_now(*kind, ids, List::Technologies, Picked::One(picked.clone()));
                    }
                    keep &= !cancel(ui);
                });
            }
            KnowledgeDialog::NewTag { name, group, new_group, on, fresh, problem } => {
                ui.set_width(360.0);
                ui.heading(t("arch.new_tag", "New tag"));
                let edit = super::dialogs::field(ui, t("arch.name", "Name"), name, Some(fresh));
                let Some(m) = self.session().map(|s| s.model().clone()) else { return false };
                let mut groups: Vec<(Option<Id>, String)> = inventory::tags_in_order(&m).into_iter().map(|g| (Some(g.0.id.clone()), visual(&g.0.name))).collect();
                groups.push((None, t("arch.a_new_group", "A new group").into()));
                head(ui, t("arch.tag_group", "Tag group"));
                if let Some(g) = pick(ui, "tag group", t("arch.tag_group", "Tag group"), group, &groups) {
                    *group = g;
                }
                let mut enter = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                if group.is_none() {
                    let edit = super::dialogs::field(ui, t("arch.group_name", "Name of the group"), new_group, None);
                    enter |= edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                }
                if let Some((_, ids)) = on.as_ref().filter(|o| !o.1.is_empty()) {
                    let n = ids.len().to_string();
                    let text = if ids.len() == 1 { t("arch.selected_gets_it", "What's selected gets it").to_string() } else { fill("arch.all_get_it", "All {n} that are selected get it", &[("n", &n)]) };
                    ui.label(RichText::new(text).size(12.0).weak());
                }
                if let Some(p) = problem {
                    ui.colored_label(bad(ui), visual(p));
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if first_button(ui, t("arch.create", "Create"), vec2(90.0, 28.0)).clicked() || enter {
                        match new_tag_in(&m, name, group.as_ref(), new_group, on.as_ref()) {
                            Err(e) => (*problem, *fresh) = (Some(e), true),
                            Ok(commands) => {
                                keep = false;
                                self.carry_out(&format!("Add tag {}", name.trim()), commands);
                            }
                        }
                    }
                    keep &= !cancel(ui);
                });
            }
            KnowledgeDialog::NewObject { name, kind, parent, fresh, problem } => {
                ui.set_width(360.0);
                ui.heading(t("arch.new_object", "New object"));
                let edit = super::dialogs::field(ui, t("arch.name", "Name"), name, Some(fresh));
                let kinds = [ObjectKind::Actor, ObjectKind::System, ObjectKind::App, ObjectKind::Store, ObjectKind::Component, ObjectKind::Code, ObjectKind::Group];
                head(ui, t("arch.type", "Type"));
                let other = pick(ui, "new kind", t("arch.type", "Type"), kind, &kinds.map(|k| (k, kind_word(k).to_string())));
                let Some(m) = self.session().map(|s| s.model()) else { return false };
                if let Some(k) = other {
                    *kind = k;
                    if !m.objects.get(parent).is_some_and(|p| k.fits_in(p.kind)) {
                        // the nearest that it can be in
                        let above = m.above(parent).into_iter().find(|o| k.fits_in(o.kind));
                        let first = || m.objects.values().filter(|o| k.fits_in(o.kind)).min_by_key(|o| m.path_of(&o.id)).cloned();
                        *parent = above.or_else(first).map(|o| o.id.clone()).unwrap_or_default();
                    }
                }
                head(ui, t("arch.parent", "Part of"));
                let fits = |o: &&Arc<Object>| kind.fits_in(o.kind);
                let now = Some(parent.clone()).filter(|p| !p.is_empty());
                let all = super::objects::all_or(ui, now.as_ref(), || m.objects.values().filter(fits).map(|o| listed(m, o)).collect());
                if let Some(Picked::One(p)) = pick_from(ui, "new parent", t("arch.parent", "Part of"), now.as_ref(), t("arch.no_parent", "There's nothing it can be in yet"), all, (false, false)) {
                    *parent = p;
                }
                if let Some(p) = problem {
                    ui.colored_label(bad(ui), visual(p));
                }
                let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if first_button(ui, t("arch.create", "Create"), vec2(90.0, 28.0)).clicked() || enter {
                        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
                        let domain = self.session().and_then(|s| Some(s.model().objects.get(parent)?.domain.clone())).unwrap_or_default();
                        let o = Object { id: new_id(), name: name.clone(), kind: *kind, parent: Some(parent.clone()), domain, ..Default::default() };
                        let id = o.id.clone();
                        let commands = vec![Command::Put { record: Record::Object(Arc::new(o)) }];
                        let wrong = self.session().and_then(|s| would(s.model(), &commands, now_ms()).err()).map(|e| e.message);
                        let wrong = if parent.is_empty() { Some(t("arch.no_parent", "There's nothing it can be in yet").into()) } else { wrong };
                        match wrong {
                            Some(e) => (*problem, *fresh) = (Some(e), true),
                            None => {
                                keep = false;
                                if self.carry_out(&format!("Add {name}"), commands) {
                                    self.show_row(Kind::Object, &id);
                                }
                            }
                        }
                    }
                    keep &= !cancel(ui);
                });
            }
            KnowledgeDialog::Link { .. } | KnowledgeDialog::Open { .. } => keep = self.link_dialog(ui, d),
        }
        keep
    }

    /// How much things are used in the domain that's chosen. Counted once for each change.
    pub(super) fn uses_now(&self) -> Arc<HashMap<Id, Uses>> {
        let domain = self.chosen_domain();
        let Some(s) = self.session() else { return Default::default() };
        let mut kept = self.architecture.uses.borrow_mut();
        match &*kept {
            Some((g, d, uses)) if Arc::ptr_eq(g, s.graph()) && *d == domain => uses.clone(),
            _ => {
                let uses = Arc::new(inventory::uses(s.model(), domain.as_ref()));
                *kept = Some((s.graph().clone(), domain, uses.clone()));
                uses
            }
        }
    }

    /// How much something is used, each number leading to what it counts.
    pub(super) fn use_ways(&mut self, ui: &mut Ui, id: &str, f: Filter) {
        let n = self.uses_now().get(id).copied().unwrap_or_default();
        head(ui, t("arch.used_by", "Used by"));
        let objects = if n.objects == 1 { t("arch.single_object", "1 object").to_string() } else { fill("arch.n_objects", "{count} objects", &[("count", &n.objects.to_string())]) };
        if Self::way(ui, Page::Objects.icon(), &objects, n.objects > 0) {
            return self.show_rows(Page::Objects, f);
        }
        let lines = if n.connections == 1 { t("arch.one_connection_long", "1 connection").to_string() } else { fill("arch.n_connections", "{count} connections", &[("count", &n.connections.to_string())]) };
        if Self::way(ui, Page::Connections.icon(), &lines, n.connections > 0) {
            self.show_rows(Page::Connections, f);
        }
    }
}
