//! What's in front of a project, be it how it is now, a version or a proposal, and the page with all that was done to it.

use super::dialogs::field;
use super::inspector::{Picked, head, parent_name, pick, search_pick};
use super::objects::{at_right, looker, nothing_here, square};
use super::table::{cell, ground};
use super::{App, ArchitectureDialog, Page};
use crate::app::Dialog;
use crate::architecture::history::{self, Difference, How, differences};
use crate::architecture::{DraftStatus, FieldChange, Id, JournalEntry, Kind, ObjectKind, Session, Showing, Version, last_of, plain_name};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::ui::{BAD, bad, accent, danger_item, first_button, icon_button, item};
use egui::{Color32, RichText, Sense, Ui, vec2};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

pub(super) const CLOCK: &str = "O10 10 7.5 7.5 M10 5.5 L10 10 L13.2 12";
pub(super) const PROPOSAL: &str = "O5.5 4.5 2 2 O5.5 15.5 2 2 O14.5 8 2 2 M5.5 6.5 L5.5 13.5 M5.5 11.5 C5.5 8.5 9 8 12.5 8";
const FLAG: &str = "M5 17.5 L5 3 L15 3 L12.5 6.5 L15 10 L5 10";
const BACK: &str = "M4 4 L4 8.5 L8.5 8.5 M4.4 8.3 C6 5 9 3.6 12 4.4 C15.4 5.3 17 8.4 16.3 11.7 C15.5 15 12.2 16.8 9 16";

pub(super) const ADDED: Color32 = Color32::from_rgb(0x2f, 0x9e, 0x44);
pub(super) const CHANGED: Color32 = Color32::from_rgb(0x1c, 0x7e, 0xd6);
pub(super) const REMOVED: Color32 = Color32::from_rgb(0xe0, 0x31, 0x31);

/// What a difference is painted with.
pub(super) fn color_of(h: How) -> Color32 {
    match h {
        How::Added => ADDED,
        How::Changed => CHANGED,
        How::Removed => REMOVED,
    }
}

pub(super) fn how_word(h: How) -> &'static str {
    match h {
        How::Added => t("arch.new", "New"),
        How::Changed => t("arch.changed_one", "Changed"),
        How::Removed => t("arch.removed", "Deleted"),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Which {
    #[default]
    All,
    Versions,
    Changes,
}

/// What a click on a difference does.
pub(super) type Leads<'a> = &'a dyn Fn(&mut App, &Difference);

/// A line of the history page, by its place in the project.
#[derive(Clone, Copy, Debug)]
pub enum Row {
    Version(usize),
    Entry(usize),
}

/// What the page remembers.
#[derive(Default)]
pub struct HistoryPage {
    pub search: String,
    pub which: Which,
    /// Only what was done to this.
    pub about: Option<(Kind, Id)>,
    /// A version or an entry.
    pub chosen: Option<Id>,
    /// The object that a version is compared for, instead of all of it.
    part: Option<Id>,
}

/// What's asked about versions.
#[derive(Clone, Debug)]
pub enum HistoryDialog {
    Keep { id: Option<Id>, name: String, notes: String, fresh: bool },
    Revert { id: Id, reason: String, fresh: bool, problem: Option<String> },
    Delete { id: Id },
}

/// A name for somebody who didn't say theirs.
pub(super) fn who(author: &str) -> String {
    if author.trim().is_empty() { t("arch.somebody", "Somebody").into() } else { author.into() }
}

pub(super) fn when(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms).map_or(String::new(), |d| {
        let d = d.with_timezone(&chrono::Local);
        format!("{} {}", super::overview::ago(ms), d.format("%H:%M"))
    })
}

fn kind_word_of(s: &str) -> String {
    match (s, history::kind_from(s)) {
        ("version", _) => t("arch.version", "Version").into(),
        ("draft", _) => t("arch.proposal", "Proposal").into(),
        (_, Some(k)) => kind_word(k).into(),
        (s, None) => s.into(),
    }
}

pub(super) fn kind_word(k: Kind) -> &'static str {
    match k {
        Kind::Landscape => t("arch.landscape", "Landscape"),
        Kind::Domain => t("arch.domain", "Domain"),
        Kind::Object => t("arch.object", "Object"),
        Kind::Connection => t("arch.connection", "Connection"),
        Kind::Diagram => t("arch.diagram", "Diagram"),
        Kind::DiagramGroup => t("arch.diagram_group", "Group of diagrams"),
        Kind::Flow => t("arch.flow", "Flow"),
        Kind::TagGroup => t("arch.tag_group", "Tag group"),
        Kind::Tag => t("arch.tag", "Tag"),
        Kind::Technology => t("arch.technology", "Technology"),
        Kind::Team => t("arch.team", "Team"),
        Kind::Decision => t("arch.decision", "Decision"),
        Kind::Environment => t("arch.environment", "Environment"),
        Kind::Contract => t("arch.contract", "Contract"),
        Kind::Channel => t("arch.channel", "Channel"),
        Kind::Document => t("arch.document", "Document"),
    }
}

/// A field as people call it.
pub(super) fn field_word(f: &str) -> String {
    let first = f.split('.').next().unwrap_or_default();
    // what somebody said about one thing that runs, whose name can have dots as well
    if let Some(thing) = f.strip_prefix("ties.") {
        return thing.rsplit('/').next().unwrap_or_default().into();
    }
    match first {
        "ties" => t("arch.k_tab_runs", "What runs").into(),
        "name" | "title" => t("arch.name", "Name").into(),
        "kind" => t("arch.type", "Type").into(),
        "parent" => t("arch.parent", "Part of").into(),
        "subtype" => t("arch.kind_of_it", "Kind of it").into(),
        "of" => t("arch.instance_of", "Instance of").into(),
        "count" => t("arch.count", "How many").into(),
        "environment" => t("arch.environment", "Environment").into(),
        "key" => t("arch.key", "Key").into(),
        "words" => t("arch.words", "Words for kinds").into(),
        "checks" => t("arch.findings", "Findings").into(),
        "places" => t("arch.in_code", "In the code").into(),
        "code" => t("arch.code_page", "Code").into(),
        "rules" => t("arch.rules", "Rules").into(),
        "area" => t("arch.area", "Part of the radar").into(),
        "verdict" => t("arch.verdict", "Decision").into(),
        "caption" => t("arch.caption", "Caption").into(),
        "description" => t("arch.description", "Description").into(),
        "status" => t("arch.status", "Status").into(),
        "tags" => t("arch.tags", "Tags").into(),
        "teams" => t("arch.teams", "Teams").into(),
        "technologies" => t("arch.technologies", "Technologies").into(),
        "links" => t("arch.links", "Links").into(),
        "text" => t("arch.contract_as_text", "Text").into(),
        "schema" => t("arch.message", "Message").into(),
        "format" => t("arch.message_format", "Format of the messages").into(),
        "topic" => t("arch.topic", "Topic or queue").into(),
        "broker" => t("arch.broker", "Broker").into(),
        "servers" => t("arch.servers", "Servers").into(),
        "attachments" => t("arch.attached", "Attached files").into(),
        "providers" => t("arch.who_offers", "Who offers it").into(),
        "consumers" => t("arch.who_uses", "Who uses it").into(),
        "producers" => t("arch.who_puts_in", "Who puts messages in").into(),
        "file" => t("arch.contract_file", "Read from").into(),
        "object" => t("arch.on_diagrams_as", "On diagrams as").into(),
        "docs" => t("arch.its_docs", "Address of its documentation").into(),
        "news" => t("arch.its_news", "Address of what's new").into(),
        "groups" => t("arch.groups", "Groups").into(),
        "from" | "to" => t("arch.ends", "Ends").into(),
        "via" => t("arch.via", "Goes through").into(),
        "direction" => t("arch.direction", "Direction").into(),
        "relation" => t("arch.relation", "Kind of connection").into(),
        "external" => t("arch.external", "External").into(),
        "placements" => t("arch.layout", "Layout").into(),
        "edges" => t("arch.line", "Line").into(),
        "drawing" | "under" => t("arch.drawn", "What's drawn").into(),
        "steps" => t("arch.steps", "Steps").into(),
        "" => String::new(),
        f => {
            // as it's in the file, in words
            let mut out = String::new();
            for c in f.chars() {
                if c.is_uppercase() {
                    out.push(' ');
                }
                out.extend(c.to_lowercase());
            }
            let mut c = out.chars();
            c.next().map_or(String::new(), |a| a.to_uppercase().collect::<String>() + c.as_str())
        }
    }
}

/// A value in one line.
pub(super) fn value_text(v: &Option<Value>) -> String {
    let one = |v: &Value| match v {
        Value::String(s) => s.split_whitespace().collect::<Vec<_>>().join(" "),
        Value::Number(n) => n.as_f64().map_or(n.to_string(), |n| format!("{}", (n * 10.0).round() / 10.0)),
        v => v.to_string(),
    };
    match v {
        None | Some(Value::Null) => t("arch.no_value", "nothing").into(),
        Some(Value::String(s)) if s.trim().is_empty() => t("arch.no_value", "nothing").into(),
        Some(Value::Array(l)) if l.is_empty() => t("arch.no_value", "nothing").into(),
        Some(Value::Array(l)) => l.iter().map(|v| match v {
            Value::Object(o) => o.get("name").or(o.get("url")).or(o.get("title")).map_or("...".into(), one),
            v => one(v),
        }).collect::<Vec<_>>().join(", "),
        Some(Value::Object(o)) => {
            let mut all: Vec<String> = o.iter().filter(|(k, _)| !matches!(k.as_str(), "z" | "connection" | "object")).map(|(k, v)| format!("{k} {}", one(v))).collect();
            if let Some(n) = o.get("object").or(o.get("connection")) {
                all.insert(0, one(n));
            }
            all.join(", ")
        }
        Some(v) => one(v),
    }
}

/// From what to what, or only that it changed where that would be too long.
pub(super) fn change_text(c: &FieldChange) -> String {
    if let Some(name) = c.extra.get("of").and_then(Value::as_str) {
        let v = [("name", name)];
        let keys: Vec<&String> = [&c.before, &c.after].into_iter().flatten().filter_map(Value::as_object).flat_map(|o| o.keys()).collect();
        return match (&c.before, &c.after) {
            (None, Some(_)) => fill("arch.was_put_on", "{name} was put on it", &v),
            (Some(_), None) => fill("arch.was_taken_off", "{name} was taken off", &v),
            _ if keys.iter().all(|k| matches!(k.as_str(), "x" | "y")) => fill("arch.was_moved", "{name} was moved", &v),
            _ if keys.iter().all(|k| matches!(k.as_str(), "x" | "y" | "width" | "height")) => fill("arch.was_sized", "{name} was sized", &v),
            _ => fill("arch.was_changed_on", "{name} looks different", &v),
        };
    }
    match (&c.before, &c.after) {
        (None, None) => t("arch.was_changed", "was changed").into(),
        _ if c.field.starts_with("drawing") || c.field.starts_with("under") || c.field == "steps" && c.before == c.after => t("arch.was_changed", "was changed").into(),
        (a, b) => fill("arch.from_to_value", "{a} is now {b}", &[("a", &value_text(a)), ("b", &value_text(b))]),
    }
}

fn op_text(e: &JournalEntry) -> String {
    let name = e.subject.as_ref().map(|s| s.name.clone()).unwrap_or_default();
    let is = |k: &str| e.subject.as_ref().is_some_and(|s| s.kind == k);
    match e.op.as_str() {
        "version" => fill("arch.kept_version", "Kept the version “{name}”", &[("name", &name)]),
        "draft" => fill("arch.started_proposal", "Started the proposal “{name}”", &[("name", &name)]),
        "archive" => fill("arch.archived_proposal", "Archived the proposal “{name}”", &[("name", &name)]),
        "reopen" => fill("arch.reopened_proposal", "Took up the proposal “{name}” again", &[("name", &name)]),
        "delete" if is("version") => fill("arch.deleted_version", "Deleted the version “{name}”", &[("name", &name)]),
        "delete" if is("draft") => fill("arch.deleted_proposal", "Deleted the proposal “{name}”", &[("name", &name)]),
        "undo" => fill("arch.undid", "Undid: {what}", &[("what", &e.detail)]),
        "redo" => fill("arch.redid", "Did again: {what}", &[("what", &e.detail)]),
        _ if !e.detail.is_empty() => e.detail.clone(),
        _ => name,
    }
}

fn op_icon(e: &JournalEntry) -> &'static str {
    match e.op.as_str() {
        "version" => FLAG,
        "draft" | "archive" | "reopen" | "merge" => PROPOSAL,
        "undo" | "revert" => BACK,
        "create" => icons::PLUS,
        "delete" => icons::DELETE,
        _ => icons::PENCIL,
    }
}

/// The name of what's shown, with the word for it.
pub(super) fn showing_name(s: &Session, w: &Showing) -> String {
    match w {
        Showing::Current => t("arch.as_it_is", "As it is now").into(),
        Showing::Version(id) => s.version(id).map(|v| v.name.clone()).unwrap_or_default(),
        Showing::Draft(id) => s.draft(id).map(|d| d.name.clone()).unwrap_or_default(),
        Showing::Base(id) => s.draft(id).map(|d| fill("arch.before_name", "Before “{name}”", &[("name", &d.name)])).unwrap_or_default(),
    }
}

/// What can be shown: how it is now, the proposals that are open, the last versions, and `now` whatever it is.
pub(super) fn states(s: &Session, now: &Showing) -> Vec<(Showing, String)> {
    let p = s.project();
    let mut all = vec![(Showing::Current, t("arch.as_it_is", "As it is now").to_string())];
    let word = |w: &str, n: &str| format!("{w}: {}", visual(n));
    for d in p.drafts.iter().filter(|d| d.status == DraftStatus::InProgress || matches!(now, Showing::Draft(i) | Showing::Base(i) if *i == d.id)) {
        all.push((Showing::Draft(d.id.clone()), word(t("arch.proposal", "Proposal"), &d.name)));
    }
    if let Showing::Base(i) = now {
        all.push((now.clone(), visual(&showing_name(s, &Showing::Base(i.clone())))));
    }
    for v in p.versions.iter().rev().enumerate().filter(|(i, v)| *i < 12 || *now == Showing::Version(v.id.clone())).map(|v| v.1) {
        all.push((Showing::Version(v.id.clone()), word(t("arch.version", "Version"), &v.name)));
    }
    all
}

/// Paints a frame around what differs, and says at the pointer how.
fn frame(p: &egui::Painter, r: egui::Rect, h: How, zoom: f32) {
    let c = color_of(h);
    p.rect_stroke(r.expand(5.0), 9.0 * zoom.clamp(0.5, 1.5), egui::Stroke::new(2.5, c), egui::StrokeKind::Outside);
    let sign = match h {
        How::Added => icons::PLUS,
        How::Changed => icons::PENCIL,
        How::Removed => icons::DELETE,
    };
    let at = r.right_top() + vec2(2.0, -2.0);
    p.circle_filled(at, 9.0, c);
    icons::paint(p, egui::Rect::from_center_size(at, vec2(11.0, 11.0)), sign, Color32::WHITE, 1.6);
}

impl App {
    /// The marks on what differs, over the diagram.
    pub(super) fn show_differences(&mut self, ui: &mut Ui) {
        if !self.architecture.marks_changes || self.canvas.busy() || self.is_playing() {
            return;
        }
        let zoom = self.canvas.zoom as f32;
        for (id, h) in self.differing_parts() {
            let Some(e) = self.ed.get(&id).filter(|e| !self.ed.is_veiled(e)) else { continue };
            let on_screen = |b: crate::geom::Bounds| egui::Rect::from_two_pos(self.canvas.to_screen([b.x1, b.y1]), self.canvas.to_screen([b.x2, b.y2]));
            if e.has_points() {
                let pts: Vec<egui::Pos2> = crate::shape::centerline(e).into_iter().map(|p| self.canvas.to_screen(crate::geom::add(p, [e.x, e.y]))).collect();
                ui.painter().add(egui::Shape::line(pts, egui::Stroke::new(9.0 * zoom.clamp(0.4, 1.2), color_of(h).gamma_multiply(0.28))));
                if let Some(l) = self.ed.get(&crate::architecture::view::name_id(&id)) {
                    frame(ui.painter(), on_screen(crate::shape::scene_bounds(l)).shrink(2.0), h, zoom);
                }
            } else {
                frame(ui.painter(), on_screen(crate::shape::scene_bounds(e)), h, zoom);
            }
        }
    }

    /// Has all tabs of the project show how it is now, a version or a proposal.
    pub fn show_state(&mut self, s: Showing) -> bool {
        self.settle();
        self.stop_flow(true);
        if self.session().is_none_or(|x| *x.showing() == s) {
            return self.arch.is_some();
        }
        let done = self.session_mut().expect("checked").show(s);
        if let Err(e) = done {
            self.tell(visual(&e.message));
            return false;
        }
        self.ed.selected.clear();
        self.architecture.chooser = None;
        self.architecture.writing = None;
        self.look_after_showing();
        self.find_a_diagram();
        self.refresh_view();
        true
    }

    /// All tabs go along when something else is shown, each once it's in front.
    pub(super) fn sync_showing(&mut self) {
        let now = self.session().map(|s| s.showing().clone());
        if now.is_some_and(|n| self.arch.as_ref().is_some_and(|v| v.shown_in != n)) {
            self.find_a_diagram();
        }
    }

    /// The tab in front may have shown one that isn't in what's shown now.
    pub(super) fn find_a_diagram(&mut self) {
        let Some(s) = self.session() else { return };
        let Some(v) = &self.arch else { return };
        let there = |d: &Id| s.model().diagrams.contains_key(d);
        let showing = s.showing().clone();
        // the one it had before comes back with what it's in
        let to = match (&v.diagram, &v.missed) {
            (_, Some(m)) if there(m) => Some(m.clone()),
            (Some(d), _) if there(d) => {
                let v = self.arch.as_mut().expect("checked");
                (v.shown_in, v.state) = (showing, None);
                return;
            }
            _ => super::first_diagram(s.model()),
        };
        let missed = v.missed.clone().filter(|m| Some(m) != to.as_ref()).or(v.diagram.clone().filter(|d| !there(d)));
        let page = v.page;
        let v = self.arch.as_mut().expect("checked");
        (v.missed, v.shown_in, v.diagram, v.state) = (missed, showing, None, None);
        if let Some(d) = to {
            self.enter(&d);
            self.arch.as_mut().expect("checked").page = page;
        }
    }

    /// What can't be changed is only looked at.
    pub(crate) fn look_after_showing(&mut self) {
        let locked = self.is_locked();
        let a = &mut self.architecture;
        if locked && a.looked.is_none() {
            a.looked = Some(self.view);
        }
        if locked {
            self.view = true;
        } else if let Some(before) = a.looked.take() {
            self.view = before;
        }
        if let Some(p) = self.arch.as_ref().map(|v| v.project).and_then(|p| self.projects.iter_mut().find(|x| x.key == p)) {
            // a server knows who somebody is
            let own = p.shared.as_ref().map_or(&self.prefs.author, |s| &s.account.name);
            if p.session.author != *own {
                p.session.author = own.clone();
            }
        }
    }

    /// Whether only looking can't be turned off, as this was once so, or is closed.
    pub(crate) fn is_locked(&self) -> bool {
        self.session().is_some_and(|s| s.is_read_only()) || self.board.as_ref().is_some_and(|b| !b.info.may("change"))
    }

    /// The list of what can be shown: now, the proposals that are open, and the last versions.
    pub(super) fn state_pick(&mut self, ui: &mut Ui) {
        let Some(s) = self.session() else { return };
        let now = s.showing().clone();
        let all = states(s, &now);
        if all.len() < 2 {
            return;
        }
        if let Some(s) = pick(ui, "shown state", t("arch.shown_state", "What's shown"), &now, &all) {
            self.show_state(s);
        }
    }

    /// Says what's shown if that isn't how it is now, and what can be done with it.
    pub(super) fn state_strip(&mut self, ui: &mut Ui) {
        if self.has_strip() && self.session().is_some_and(|s| *s.showing() == Showing::Current) {
            return self.closed_strip(ui);
        }
        let Some(s) = self.session().filter(|s| *s.showing() != Showing::Current) else { return };
        let showing = s.showing().clone();
        let (icon, name, about) = match &showing {
            Showing::Version(id) => {
                let Some(v) = s.version(id) else { return };
                let about = fill("arch.version_about", "{when} by {who}, revision {n}. It can't be changed.", &[("when", &when(v.time)), ("who", &who(&v.author)), ("n", &v.revision.to_string())]);
                (FLAG, v.name.clone(), about)
            }
            Showing::Draft(id) | Showing::Base(id) => {
                let Some(d) = s.draft(id) else { return };
                let n = self.differences_of(&format!("draft {id} {}", d.revision), |s| s.draft(id).map(|d| differences(&d.base, &d.model))).len();
                let about = match (&showing, d.status) {
                    (Showing::Base(_), _) => t("arch.base_about", "How it was when this proposal was started").to_string(),
                    (_, DraftStatus::Merged) => t("arch.merged_about", "It was merged, so it can't be changed").into(),
                    (_, DraftStatus::Archived) => t("arch.archived_about", "It's archived, so it can't be changed").into(),
                    _ if n == 1 => t("arch.one_change", "1 change").into(),
                    _ => fill("arch.n_changes", "{n} changes", &[("n", &n.to_string())]),
                };
                (PROPOSAL, showing_name(s, &showing), about)
            }
            Showing::Current => return,
        };
        let mut to = None;
        let long = name.chars().count() > 44;
        let short = if long { name.chars().take(42).chain("...".chars()).collect() } else { name.clone() };
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(5.0, 3.0);
            let (r, _) = ui.allocate_exact_size(vec2(18.0, 26.0), Sense::hover());
            icons::paint(ui.painter(), square(r.center().x, r, 16.0), icon, accent(ui.visuals().dark_mode), 1.4);
            let n = ui.add(egui::Label::new(RichText::new(visual(&short)).size(13.5).strong()).extend());
            if long {
                n.on_hover_text(visual(&name));
            }
            ui.label(RichText::new(about).size(12.0).weak());
            match &showing {
                Showing::Version(id) => {
                    if self.may("replace") && ui.button(t("arch.go_back_to", "Go back to this…")).clicked() {
                        self.ask_revert(id);
                    }
                }
                Showing::Draft(id) | Showing::Base(id) => {
                    let after = matches!(showing, Showing::Draft(_));
                    if ui.selectable_label(!after, t("arch.before", "Before")).clicked() && after {
                        to = Some(Showing::Base(id.clone()));
                    }
                    if ui.selectable_label(after, t("arch.proposed", "Proposed")).clicked() && !after {
                        to = Some(Showing::Draft(id.clone()));
                    }
                    if ui.button(t("arch.changes", "Changes")).clicked() {
                        self.show_draft_page(id);
                    }
                    let open = self.session().and_then(|s| s.draft(id)).is_some_and(|d| d.status == DraftStatus::InProgress);
                    let held = self.merge_held(id);
                    let b = |ui: &mut Ui| ui.add_enabled(held.is_none(), egui::Button::new(t("arch.merge", "Merge…"))).on_disabled_hover_text(visual(held.as_deref().unwrap_or_default()));
                    if open && self.may("change") && b(ui).clicked() {
                        self.ask_merge(id);
                    }
                }
                Showing::Current => {}
            }
            let mut marks = self.architecture.marks_changes;
            if ui.checkbox(&mut marks, t("arch.mark_changes", "Mark what differs")).changed() {
                self.architecture.marks_changes = marks;
            }
            if ui.button(t("arch.back_to_now", "Back to now")).clicked() {
                to = Some(Showing::Current);
            }
        });
        if let Some(s) = to {
            self.show_state(s);
        }
    }

    /// Works out differences once for a key.
    pub(super) fn differences_of(&self, key: &str, f: impl FnOnce(&Session) -> Option<Vec<Difference>>) -> Arc<Vec<Difference>> {
        let key = format!("{:?} {key}", self.session().map(Session::number));
        if let Some(d) = self.architecture.differed.borrow().get(&key) {
            return d.clone();
        }
        let d = Arc::new(self.session().and_then(f).unwrap_or_default());
        let mut all = self.architecture.differed.borrow_mut();
        if all.len() > 24 {
            all.clear();
        }
        all.insert(key, d.clone());
        d
    }

    /// The parts of the diagram in front that differ: for a proposal from what it started from, for a version from now.
    pub(super) fn differing_parts(&self) -> BTreeMap<Id, How> {
        let mut out = BTreeMap::new();
        let (Some(s), Some(d)) = (self.session().filter(|_| self.architecture.marks_changes), self.diagram()) else { return out };
        let list: Arc<Vec<Difference>> = match s.showing() {
            Showing::Current => return out,
            Showing::Draft(id) | Showing::Base(id) => {
                let Some(x) = s.draft(id) else { return out };
                self.differences_of(&format!("draft {id} {}", x.revision), |s| s.draft(id).map(|d| differences(&d.base, &d.model)))
            }
            Showing::Version(id) => {
                self.differences_of(&format!("version {id} {}", s.project().revision), |s| s.version(id).map(|v| differences(&v.model, s.current())))
            }
        };
        let of = |k: Kind, id: &str| list.iter().find(|x| x.kind == k && x.id == id).map(|x| x.how);
        let moved: Vec<(Id, How)> = list.iter().filter(|x| x.kind == Kind::Diagram && x.id == d.id).flat_map(|x| &x.fields).filter_map(|f| {
            let id = f.field.strip_prefix("placements.").or(f.field.strip_prefix("edges."))?;
            let how = match (&f.before, &f.after) {
                (None, Some(_)) => How::Added,
                (Some(_), None) => How::Removed,
                _ => How::Changed,
            };
            Some((id.to_string(), how))
        }).collect();
        for p in d.placements.values() {
            out.extend(of(Kind::Object, &p.object).map(|h| (p.id.clone(), h)));
        }
        for e in d.edges.values() {
            out.extend(of(Kind::Connection, &e.connection).map(|h| (e.id.clone(), h)));
        }
        for (id, h) in moved.into_iter().filter(|m| d.placements.contains_key(&m.0) || d.edges.contains_key(&m.0)) {
            out.entry(id).or_insert(h);
        }
        out
    }

    // -------------------------------------------------------------- the page

    /// Opens the page with only what was done to something.
    pub fn show_history_of(&mut self, kind: Kind, id: &str) {
        self.turn_to(Page::History);
        self.architecture.history = HistoryPage { about: Some((kind, id.into())), ..Default::default() };
    }

    pub fn ask_keep_version(&mut self) {
        if !self.may("change") {
            return self.tell_no_right();
        }
        self.settle();
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::History(HistoryDialog::Keep { id: None, name: String::new(), notes: String::new(), fresh: true })));
    }

    pub fn ask_revert(&mut self, id: &str) {
        if !self.may("replace") {
            return self.tell_no_right();
        }
        self.settle();
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::History(HistoryDialog::Revert { id: id.into(), reason: String::new(), fresh: true, problem: None })));
    }

    pub(super) fn history_page(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            looker(ui, &mut self.architecture.history.search, t("arch.search_history", "Search the history..."));
            ui.scope(|ui| {
                ui.set_max_width(200.0);
                let all = [
                    (Which::All, t("arch.all_history", "Versions and changes").to_string()),
                    (Which::Versions, t("arch.only_versions", "Only versions").into()),
                    (Which::Changes, t("arch.only_changes", "Only changes").into()),
                ];
                if let Some(w) = pick(ui, "f history", t("arch.history_filter", "Filter the history"), &self.architecture.history.which.clone(), &all) {
                    self.architecture.history.which = w;
                }
            });
            if let Some((k, id)) = self.architecture.history.about.clone() {
                let name = self.session().and_then(|s| history::name_in(s.current(), &id)).or_else(|| self.name_then(k, &id)).unwrap_or_default();
                let label = fill("arch.only_about", "Only {name}", &[("name", &name)]);
                if ui.button(RichText::new(format!("{label}   ×")).size(12.5)).on_hover_text(t("arch.show_all", "Show all")).clicked() {
                    self.architecture.history.about = None;
                }
            }
            at_right(ui, 230.0, |ui| {
                if self.may("change") && first_button(ui, t("arch.keep_version", "Keep a version…"), vec2(130.0, 28.0)).clicked() {
                    self.ask_keep_version();
                }
                if self.can_show_timelapse() && ui.add(egui::Button::new(t("arch.timelapse", "Time-lapse")).min_size(vec2(0.0, 28.0))).clicked() {
                    self.show_timelapse();
                }
            });
        });
        ui.add_space(4.0);
        self.split(ui, Self::history_list, Self::history_details);
    }

    /// What something that's gone was called.
    fn name_then(&self, kind: Kind, id: &str) -> Option<String> {
        let s = self.session()?;
        let e = history::of(&s.project().journal, kind, id);
        e.iter().flat_map(|e| e.subject.iter().chain(e.changes.iter().map(|c| &c.subject))).find(|s| s.id == id).map(|s| s.name.clone())
    }

    /// What's in the list, the latest first. It's only looked through again if something changed.
    fn history_rows(&self) -> Arc<Vec<Row>> {
        let Some(s) = self.session() else { return Default::default() };
        let (p, h) = (s.project(), &self.architecture.history);
        let key = format!("{} {} {} {:?} {:?} {}", s.number(), s.state(), p.journal.len(), h.which, h.about, h.search);
        if let (k, rows) = &*self.architecture.history_rows.borrow()
            && *k == key
        {
            return rows.clone();
        }
        let wanted = plain_name(&h.search);
        let mut rows: Vec<(i64, usize, Row)> = vec![];
        if h.which != Which::Changes && h.about.is_none() {
            let fits = |v: &Version| plain_name(&format!("{} {} {}", v.name, v.notes, v.author)).contains(&wanted);
            rows.extend(p.versions.iter().enumerate().filter(|(_, v)| fits(v)).map(|(i, v)| (v.time, i, Row::Version(i))));
        }
        if h.which != Which::Versions {
            let about = |e: &JournalEntry| h.about.as_ref().is_none_or(|(k, id)| history::is_about(e, *k, id));
            let fits = |e: &JournalEntry| {
                wanted.is_empty() || plain_name(&format!("{} {}", op_text(e), e.author)).contains(&wanted) || e.changes.iter().any(|c| plain_name(&c.subject.name).contains(&wanted))
            };
            // a version is a row by itself already
            let known: std::collections::HashSet<&str> = p.versions.iter().filter(|_| h.which == Which::All && h.about.is_none()).map(|v| v.id.as_str()).collect();
            let twice = |e: &JournalEntry| e.op == "version" && e.subject.as_ref().is_some_and(|s| known.contains(s.id.as_str()));
            let some = p.journal.iter().enumerate().filter(|(_, e)| about(e) && fits(e) && !twice(e));
            rows.extend(some.map(|(i, e)| (e.time, i, Row::Entry(i))));
        }
        rows.sort_by_key(|r| std::cmp::Reverse((r.0, r.1)));
        let rows = Arc::new(rows.into_iter().map(|r| r.2).collect::<Vec<_>>());
        *self.architecture.history_rows.borrow_mut() = (key, rows.clone());
        rows
    }

    /// How many entries are about something.
    pub(super) fn history_count(&self, kind: Kind, id: &str) -> usize {
        let Some(s) = self.session() else { return 0 };
        let key = format!("{} {} {} {kind:?} {id}", s.number(), s.state(), s.project().journal.len());
        let mut known = self.architecture.history_count.borrow_mut();
        if known.0 != key {
            *known = (key, s.project().journal.iter().filter(|e| history::is_about(e, kind, id)).count());
        }
        known.1
    }

    fn history_list(&mut self, ui: &mut Ui) {
        let rows = self.history_rows();
        let Some(s) = self.session() else { return };
        let p = s.project();
        let none = p.versions.is_empty() && p.journal.is_empty();
        if rows.is_empty() {
            let about = (t("arch.no_history", "Nothing happened yet"), t("arch.no_history_about", "Every change is noted here from now on. Keep a version to be able to look at it, and to go back."));
            if nothing_here(ui, none, about) {
                self.architecture.history = HistoryPage::default();
            }
            return;
        }
        let height = 40.0;
        let chosen = self.architecture.history.chosen.clone();
        let mut now = None;
        ui.spacing_mut().item_spacing.y = 1.0;
        egui::ScrollArea::vertical().auto_shrink(false).show_rows(ui, height, rows.len(), |ui, seen| {
            for row in &rows[seen] {
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width() - 10.0, height), Sense::hover());
                let (id, icon, name, about, strong) = match row {
                    Row::Version(i) => {
                        let v = &p.versions[*i];
                        (&v.id, FLAG, fill("arch.version_named", "Version “{name}”", &[("name", &v.name)]), format!("{} · {}", when(v.time), who(&v.author)), true)
                    }
                    Row::Entry(i) => {
                        let e = &p.journal[*i];
                        (&e.id, op_icon(e), op_text(e), format!("{} · {}", when(e.time), who(&e.author)), false)
                    }
                };
                let resp = ground(ui, r, id, &name, chosen.as_ref() == Some(id));
                let v = ui.visuals();
                let ink = if strong { accent(v.dark_mode) } else { v.weak_text_color() };
                icons::paint(ui.painter(), square(r.left() + 16.0, r, 16.0), icon, ink, 1.3);
                let line = |top: f32, bottom: f32| egui::Rect::from_min_max(egui::pos2(r.left() + 32.0, r.top() + top), egui::pos2(r.right() - 8.0, r.top() + bottom));
                cell(ui.painter(), line(2.0, 21.0), &visual(&name), v.text_color(), 13.5);
                cell(ui.painter(), line(20.0, 37.0), &visual(&about), v.weak_text_color(), 11.5);
                if resp.clicked() {
                    now = Some(id.clone());
                }
            }
        });
        if now.is_some() {
            self.architecture.history.chosen = now;
        }
    }

    fn history_details(&mut self, ui: &mut Ui) {
        let Some(s) = self.session() else { return };
        let chosen = self.architecture.history.chosen.clone();
        let version = chosen.as_ref().and_then(|c| s.version(c)).cloned();
        let entry = chosen.as_ref().and_then(|c| s.project().journal.iter().find(|e| e.id == *c)).cloned();
        match (version, entry) {
            (Some(v), _) => self.about_version(ui, &v),
            (_, Some(e)) => self.about_entry(ui, &e),
            _ => {
                ui.add_space(10.0);
                ui.label(RichText::new(t("arch.choose_history", "Click a version or a change to see what it was.")).weak());
                ui.add_space(10.0);
                self.schedule_part(ui);
                head(ui, t("arch.your_name", "Your name"));
                let e = ui.add(egui::TextEdit::singleline(&mut self.prefs.author).desired_width(f32::INFINITY).margin(egui::Margin::symmetric(6, 4)));
                e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, t("arch.your_name", "Your name")));
                if e.lost_focus() {
                    self.save_preferences();
                }
                ui.label(RichText::new(t("arch.your_name_about", "It's noted with what you change from now on, in the file of the project.")).size(12.0).weak());
            }
        }
    }

    fn schedule_part(&mut self, ui: &mut Ui) {
        if !self.may("manage") {
            return;
        }
        let Some(s) = self.session() else { return };
        let mut plan = s.schedule();
        let was = plan.clone();
        let last = last_of(s.project());
        head(ui, t("arch.by_itself", "Versions by themselves"));
        ui.checkbox(&mut plan.on, t("arch.once_a_week", "Keep one once a week"));
        if plan.on {
            ui.horizontal(|ui| {
                let days = [
                    t("arch.monday", "Monday"), t("arch.tuesday", "Tuesday"), t("arch.wednesday", "Wednesday"), t("arch.thursday", "Thursday"), t("arch.friday", "Friday"),
                    t("arch.saturday", "Saturday"), t("arch.sunday", "Sunday"),
                ];
                let days: Vec<(u32, String)> = days.iter().enumerate().map(|(i, d)| (i as u32, d.to_string())).collect();
                ui.scope(|ui| {
                    ui.set_max_width(120.0);
                    if let Some(d) = pick(ui, "weekday", t("arch.weekday", "Day of the week"), &plan.weekday, &days) {
                        plan.weekday = d;
                    }
                });
                let hours: Vec<(u32, String)> = (0..24).map(|h| (h, format!("{h:02}:00"))).collect();
                ui.scope(|ui| {
                    ui.set_max_width(80.0);
                    if let Some(h) = pick(ui, "hour", t("arch.hour", "Hour"), &plan.hour, &hours) {
                        plan.hour = h;
                    }
                });
            });
            let now = crate::architecture::now();
            if (plan.weekday, plan.hour, plan.on) != (was.weekday, was.hour, was.on) {
                plan.begin(&now);
            }
            let next = plan.next(&now).map(|d| d.format("%Y-%m-%d %H:%M").to_string()).unwrap_or_default();
            ui.label(RichText::new(fill("arch.next_version", "Next: {when}", &[("when", &next)])).size(12.0));
            let last = last.map_or(t("arch.never", "never").to_string(), when);
            ui.label(RichText::new(fill("arch.last_version", "Last: {when}", &[("when", &last)])).size(12.0));
            ui.label(RichText::new(t("arch.schedule_about", "If the app is closed then, it's made the next time you open this project.")).size(12.0).weak());
        }
        if plan != was
            && let Some(s) = self.session_mut()
        {
            s.set_schedule(plan);
        }
    }

    /// Looks at once whether a version is due, and not only after a while.
    pub fn architecture_look_again(&mut self) {
        self.architecture.next_look = 0.0;
    }

    /// Keeps the version that's due by the schedule of the project in front. A project with nothing unsaved is saved with it,
    /// so that it isn't made again.
    pub(crate) fn keep_scheduled(&mut self) {
        if self.shared().is_some() {
            // the server does that, whoever has it open
            return;
        }
        let Some(s) = self.session_mut() else { return };
        let was_clean = !s.is_dirty();
        let path = s.path.clone();
        let name = |d: &str| fill("arch.week_of", "Weekly, {day}", &[("day", d)]);
        if s.keep_due(&crate::architecture::now(), name).is_none() {
            return;
        }
        let Some(p) = path.filter(|_| was_clean) else { return };
        if !self.file_is_as_known() {
            // nobody asked for it to be saved, so it never writes over what somebody else did
            let text = t("arch.changed_elsewhere", "This week's version was kept, but isn't saved: something else changed the file since. Look at it before you save.");
            return self.tell(text);
        }
        if let Err(e) = self.write_project(&p) {
            self.tell(fill("arch.version_not_saved", "This week's version was kept, but couldn't be saved: {why}", &[("why", &e.to_string())]));
        }
    }

    fn about_version(&mut self, ui: &mut Ui, v: &Version) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("arch.version", "Version")).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !self.may("change") {
                    return;
                }
                let b = icon_button(ui, icons::MORE, t("arch.more", "More"), false, true, 26.0, "");
                egui::Popup::menu(&b).show(|ui| {
                    ui.set_width(180.0);
                    let ask = |d: HistoryDialog| Some(Dialog::Architecture(ArchitectureDialog::History(d)));
                    if item(ui, t("arch.name_and_notes", "Name and notes…"), "") {
                        self.dialog = ask(HistoryDialog::Keep { id: Some(v.id.clone()), name: v.name.clone(), notes: v.notes.clone(), fresh: true });
                    }
                    if danger_item(ui, t("arch.delete_version", "Delete version…")) {
                        self.dialog = ask(HistoryDialog::Delete { id: v.id.clone() });
                    }
                });
            });
        });
        ui.label(RichText::new(visual(&v.name)).size(17.0));
        let about = fill("arch.kept_by", "Kept {when} by {who}, at revision {n}", &[("when", &when(v.time)), ("who", &who(&v.author)), ("n", &v.revision.to_string())]);
        ui.label(RichText::new(about).size(12.0).weak());
        if !v.notes.trim().is_empty() {
            crate::ui::wrapped(ui, &visual(&v.notes), |t| t);
        }
        ui.horizontal(|ui| {
            if first_button(ui, t("arch.look_at_it", "Look at it"), vec2(96.0, 26.0)).clicked() && self.show_state(Showing::Version(v.id.clone())) {
                self.turn_to(Page::Diagram);
            }
            if self.may("replace") && ui.add(egui::Button::new(t("arch.go_back_to", "Go back to this…")).min_size(vec2(0.0, 26.0))).clicked() {
                self.ask_revert(&v.id);
            }
        });
        let Some(s) = self.session() else { return };
        let revision = s.project().revision;
        head(ui, t("arch.compared_for", "What changed since then"));
        let m = s.current().clone();
        let mut all: Vec<(Id, String)> = m.objects.values().chain(v.model.objects.values()).filter(|o| !matches!(o.kind, ObjectKind::Root | ObjectKind::Group)).map(|o| (o.id.clone(), parent_name(&m, o))).collect();
        all.sort();
        all.dedup_by(|a, b| a.0 == b.0);
        let part = self.architecture.history.part.clone().filter(|p| all.iter().any(|a| a.0 == *p));
        match search_pick(ui, "version part", t("arch.for_what", "For what"), part.as_ref(), t("arch.in_all_of_it", "In all of it"), all, false) {
            Some(Picked::One(o)) => self.architecture.history.part = Some(o),
            Some(Picked::Nothing) => self.architecture.history.part = None,
            _ => {}
        }
        let (old, id) = (v.model.clone(), v.id.clone());
        match part {
            None => {
                let l = self.differences_of(&format!("version {id} {revision}"), |s| Some(differences(&old, s.current())));
                self.difference_list(ui, &l, None);
            }
            Some(o) => {
                let list = |which: fn(history::Part) -> Vec<Difference>, n: usize| {
                    // all three are worked out at once, and kept
                    self.differences_of(&format!("part {id} {revision} {o} {n}"), |_| {
                        let p = history::part(&old, &m, &o);
                        for (i, l) in [&p.own, &p.across, &p.shared].into_iter().enumerate().filter(|(i, _)| *i != n) {
                            self.differences_of(&format!("part {id} {revision} {o} {i}"), |_| Some(l.clone()));
                        }
                        Some(which(p))
                    })
                };
                let lists = [
                    (t("arch.part_own", "In it"), list(|p| p.own, 0)),
                    (t("arch.part_across", "Connections that go out of it"), list(|p| p.across, 1)),
                    (t("arch.part_shared", "What others use as well"), list(|p| p.shared, 2)),
                ];
                for (title, l) in lists {
                    ui.add_space(4.0);
                    ui.label(RichText::new(format!("{title} ({})", l.len())).size(12.5).strong());
                    if !l.is_empty() {
                        self.difference_list(ui, &l, None);
                    }
                }
                let about = t("arch.part_about", "That's only to look at. You can go back with the whole landscape, but not with a part of it, as the rest was made for how that is now.");
                ui.label(RichText::new(about).size(12.0).weak());
            }
        }
    }

    /// One line for each, with what changed of it. With `to`, a click leads there.
    pub(super) fn difference_list(&mut self, ui: &mut Ui, all: &[Difference], to: Option<Leads>) {
        self.difference_list_with(ui, all, to, &HashMap::new());
    }

    /// The same with the comments there are at each of them, which a click leads to.
    pub(super) fn difference_list_with(&mut self, ui: &mut Ui, all: &[Difference], to: Option<Leads>, comments: &HashMap<Id, Vec<Id>>) {
        const MOST: usize = 150;
        if all.is_empty() {
            ui.label(RichText::new(t("arch.no_difference", "Nothing differs")).size(12.5).weak());
        }
        let (mut wanted, mut talked) = (None, None);
        for d in all.iter().take(MOST) {
            let name = if d.name.trim().is_empty() { t("arch.unnamed", "Without a name").into() } else { d.name.clone() };
            let label = format!("{}: {name}, {}", how_word(d.how), kind_word(d.kind));
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 23.0), if to.is_some() { Sense::click() } else { Sense::hover() });
            resp.widget_info(|| egui::WidgetInfo::labeled(if to.is_some() { egui::Role::Button } else { egui::Role::Label }, true, &label));
            let v = ui.visuals();
            if to.is_some() && resp.hovered() {
                ui.painter().rect_filled(r, 5.0, v.widgets.inactive.bg_fill);
            }
            let icon = match d.how {
                How::Added => icons::PLUS,
                How::Changed => icons::PENCIL,
                How::Removed => icons::DELETE,
            };
            icons::paint(ui.painter(), square(r.left() + 9.0, r, 13.0), icon, color_of(d.how), 1.4);
            let kind = ui.painter().layout_no_wrap(kind_word(d.kind).to_lowercase(), egui::FontId::proportional(11.0), v.weak_text_color());
            ui.painter().galley(egui::pos2(r.right() - kind.size().x - 4.0, r.center().y - kind.size().y / 2.0), kind.clone(), v.weak_text_color());
            let ink = if d.how == How::Removed { v.weak_text_color() } else { v.text_color() };
            cell(ui.painter(), r.with_min_x(r.left() + 21.0).with_max_x(r.right() - kind.size().x - 10.0), &visual(&name), ink, 13.0);
            if resp.clicked() {
                wanted = Some(d.clone());
            }
            if d.how == How::Changed {
                field_lines(ui, &d.fields, 4);
            }
            for id in comments.get(&d.id).into_iter().flatten().take(5) {
                if self.comment_line(ui, id) {
                    talked = Some(id.clone());
                }
            }
        }
        if let Some(id) = talked {
            self.show_thread(&ui.ctx().clone(), &id);
        }
        if all.len() > MOST {
            ui.label(RichText::new(fill("arch.n_more", "{n} more", &[("n", &(all.len() - MOST).to_string())])).size(12.0).weak());
        }
        if let (Some(d), Some(f)) = (wanted, to) {
            f(self, &d);
        }
    }

    fn about_entry(&mut self, ui: &mut Ui, e: &JournalEntry) {
        ui.label(RichText::new(t("arch.change", "Change")).strong());
        crate::ui::wrapped(ui, &visual(&op_text(e)), |t| t.size(15.0));
        let about = fill("arch.done_by", "{when} by {who}, revision {n}", &[("when", &when(e.time)), ("who", &who(&e.author)), ("n", &e.revision.to_string())]);
        ui.label(RichText::new(about).size(12.0).weak());
        if let Some(Value::String(r)) = e.extra.get("reason") {
            crate::ui::wrapped(ui, &visual(&fill("arch.because", "Because: {why}", &[("why", r)])), |t| t);
        }
        if e.changes.is_empty() {
            return;
        }
        // those of one thing are below it
        let mut by: Vec<(&crate::architecture::Subject, Vec<&FieldChange>)> = vec![];
        for c in &e.changes {
            match by.iter_mut().find(|b| b.0.id == c.subject.id) {
                Some(b) => b.1.push(c),
                None => by.push((&c.subject, vec![c])),
            }
        }
        head(ui, &fill("arch.touched", "What it touched ({n})", &[("n", &by.len().to_string())]));
        for (s, fields) in by.iter().take(200) {
            let name = if s.name.trim().is_empty() { t("arch.unnamed", "Without a name").into() } else { s.name.clone() };
            ui.horizontal(|ui| {
                ui.label(RichText::new(visual(&name)).size(13.0));
                ui.label(RichText::new(kind_word_of(&s.kind).to_lowercase()).size(11.0).weak());
                let whole = fields.iter().find(|f| f.field.is_empty());
                if let Some(f) = whole {
                    let good = if ui.visuals().dark_mode { Color32::from_rgb(0x69, 0xdb, 0x7c) } else { Color32::from_rgb(0x23, 0x7b, 0x36) };
                    let (word, color) = if f.after.is_some() { (t("arch.new", "New"), good) } else { (t("arch.removed", "Deleted"), bad(ui)) };
                    ui.label(RichText::new(word).size(11.0).color(color));
                }
            });
            let own: Vec<FieldChange> = fields.iter().filter(|f| !f.field.is_empty()).map(|f| (*f).clone()).collect();
            field_lines(ui, &own, 12);
        }
        if let Some(n) = e.extra.get("more").and_then(Value::as_u64) {
            ui.label(RichText::new(fill("arch.more_not_noted", "{n} more aren't noted one by one", &[("n", &n.to_string())])).size(12.0).weak());
        }
    }

    // ----------------------------------------------------------- the windows

    /// Returns whether it stays open.
    pub(super) fn history_dialog(&mut self, ui: &mut Ui, d: &mut HistoryDialog) -> bool {
        let mut keep = true;
        match d {
            HistoryDialog::Keep { id, name, notes, fresh } => {
                ui.set_width(380.0);
                ui.heading(if id.is_some() { t("arch.name_and_notes_title", "Name and notes") } else { t("arch.keep_version_title", "Keep a version") });
                if id.is_none() {
                    ui.label(RichText::new(t("arch.keep_version_about", "All of the landscape is kept as it is now: objects, diagrams with their layout, flows and tags.")).size(12.5).weak());
                }
                field(ui, t("arch.name", "Name"), name, Some(fresh));
                ui.label(RichText::new(t("arch.notes", "Notes")).size(12.0));
                let e = ui.add(egui::TextEdit::multiline(notes).desired_rows(3).desired_width(f32::INFINITY).margin(egui::Margin::symmetric(8, 5)));
                e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, true, t("arch.notes", "Notes")));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let ready = !name.trim().is_empty();
                    if ui.add_enabled_ui(ready, |ui| first_button(ui, if id.is_some() { t("buttons.save", "Save") } else { t("arch.keep_it", "Keep it") }, vec2(90.0, 28.0)).clicked()).inner {
                        keep = false;
                        let (n, notes) = (name.split_whitespace().collect::<Vec<_>>().join(" "), notes.trim().to_string());
                        let id = id.clone();
                        if let Some(s) = self.session_mut() {
                            let new = match id {
                                Some(i) => s.describe_version(&i, &n, &notes).map(|_| i).ok(),
                                None => {
                                    let before = s.showing().clone();
                                    // it's of how things are now, whatever is looked at
                                    let i = s.keep_version(&n, &notes);
                                    debug_assert!(before == *s.showing());
                                    Some(i)
                                }
                            };
                            self.architecture.history.chosen = new;
                        }
                    }
                    keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
                });
            }
            HistoryDialog::Delete { id } => {
                let Some(v) = self.session().and_then(|s| s.version(id)).cloned() else { return false };
                ui.set_width(380.0);
                ui.heading(t("arch.delete_version_title", "Delete this version?"));
                crate::ui::wrapped(ui, &fill("arch.delete_version_about", "“{name}” can't be looked at any more, and there's no going back to it. How things are now stays as it is.", &[("name", &v.name)]), |t| t);
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.add_sized(vec2(90.0, 28.0), egui::Button::new(RichText::new(t("arch.delete", "Delete")).color(Color32::WHITE)).fill(BAD)).clicked() {
                        keep = false;
                        let done = self.session_mut().map(|s| s.delete_version(id));
                        self.after_showing(done.and_then(Result::err).map(|e| e.message));
                    }
                    keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
                });
            }
            HistoryDialog::Revert { id, reason, fresh, problem } => {
                let Some(v) = self.session().and_then(|s| s.version(id)).cloned() else { return false };
                ui.set_width(460.0);
                ui.heading(visual(&fill("arch.revert_title", "Go back to “{name}”?", &[("name", &v.name)])));
                let revision = self.session().map_or(0, |s| s.project().revision);
                let old = v.model.clone();
                let l = self.differences_of(&format!("back {id} {revision}"), |s| {
                    let mut l = differences(s.current(), &old);
                    // what was decided since stays
                    l.retain(|d| d.kind != Kind::Decision);
                    Some(l)
                });
                let count = |h: How| l.iter().filter(|d| d.how == h).count().to_string();
                let text = fill("arch.revert_counts", "This brings back {added}, changes {changed} and takes away {removed}:", &[("added", &count(How::Added)), ("changed", &count(How::Changed)), ("removed", &count(How::Removed))]);
                ui.label(RichText::new(text).size(13.0));
                egui::ScrollArea::vertical().max_height(230.0).show(ui, |ui| self.difference_list(ui, &l, None));
                ui.add_space(4.0);
                ui.label(RichText::new(t("arch.revert_about", "How it is now is kept as a version of its own first. Decisions and proposals stay as they are.")).size(12.0).weak());
                field(ui, t("arch.reason", "Why"), reason, Some(fresh));
                if let Some(p) = problem {
                    ui.colored_label(bad(ui), visual(p));
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let ready = !reason.trim().is_empty() && !l.is_empty();
                    if ui.add_enabled_ui(ready, |ui| first_button(ui, t("arch.go_back", "Go back"), vec2(90.0, 28.0)).clicked()).inner {
                        match self.session_mut().map(|s| s.revert(id, reason)) {
                            Some(Ok(_)) => {
                                keep = false;
                                self.after_showing(None);
                                self.tell(fill("arch.reverted", "It's as in “{name}” again", &[("name", &v.name)]));
                            }
                            Some(Err(e)) => *problem = Some(e.message),
                            None => keep = false,
                        }
                    }
                    keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
                });
            }
        }
        keep
    }

    /// Something else may be shown now, by itself.
    pub(super) fn after_showing(&mut self, problem: Option<String>) {
        self.look_after_showing();
        self.find_a_diagram();
        self.refresh_view();
        if let Some(p) = problem {
            self.tell(visual(&p));
        }
    }
}

/// What changed of something, in small lines below it.
pub(super) fn field_lines(ui: &mut Ui, all: &[FieldChange], most: usize) {
    for f in all.iter().take(most) {
        ui.horizontal(|ui| {
            ui.add_space(21.0);
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.label(RichText::new(field_word(&f.field)).size(11.5).weak());
            let text = visual(&change_text(f));
            ui.add(egui::Label::new(RichText::new(&text).size(11.5)).truncate()).on_hover_text(text);
        });
    }
    if all.len() > most {
        ui.horizontal(|ui| {
            ui.add_space(21.0);
            ui.label(RichText::new(fill("arch.n_more", "{n} more", &[("n", &(all.len() - most).to_string())])).size(11.5).weak());
        });
    }
}

#[cfg(test)]
mod tests {
    use super::field_word;

    #[test]
    fn what_runs_is_called_by_its_name() {
        assert_eq!(field_word("ties.store/deployment/mail-relay.v2"), "mail-relay.v2");
        assert_eq!(field_word("ties"), "What runs");
    }
}
