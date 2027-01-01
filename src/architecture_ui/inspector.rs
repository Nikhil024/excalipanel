//! What's known of the selected object or connection, to be changed. It's the same on every diagram, except for what
//! says that it's only for this one.

use super::{fields, kind_word};
use crate::app::App;
use crate::architecture::view::{Part, name_id};
use crate::architecture::{Command, Direction, EdgeView, Id, Kind, Object, ObjectKind, Route, Status, would};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::now_ms;
use crate::ui::{bad, danger_item, icon_button};
use egui::{RichText, Ui, vec2};
use serde_json::{Value, json};
use std::sync::Arc;

/// A short text that's longer than this isn't one any more. How much of it is seen depends on the box.
const CAPTION: usize = 120;

/// The field that's being typed in.
struct Typing {
    kind: Kind,
    id: Id,
    field: &'static str,
    text: String,
}

#[derive(Default)]
pub struct Inspector {
    typing: Option<Typing>,
    /// What was wrong with what was typed last, and where.
    problem: Option<(Id, &'static str, String)>,
    /// Whether the look on this diagram is shown as well.
    look: bool,
    /// Whether it's the connections of an object that are shown, and which of them.
    pub(super) connections: bool,
    pub(super) ways: super::ways::Ways,
    pub(super) known_ways: Option<super::ways::Known>,
}

impl Inspector {
    pub(super) fn is_typing(&self) -> bool {
        self.typing.is_some()
    }
}

pub fn status_word(s: Status) -> &'static str {
    match s {
        Status::Live => t("arch.live", "Live"),
        Status::Future => t("arch.future", "Future"),
        Status::Deprecated => t("arch.deprecated", "Deprecated"),
        Status::Removed => t("arch.status_removed", "Removed"),
    }
}

pub(super) const STATUSES: [Status; 4] = [Status::Live, Status::Future, Status::Deprecated, Status::Removed];

pub(super) fn head(ui: &mut Ui, s: &str) {
    ui.add_space(3.0);
    ui.label(RichText::new(s).size(12.0));
}

/// A list to choose from. Gives what was chosen if it's something else than now.
pub(super) fn pick<T: PartialEq + Clone>(ui: &mut Ui, id: &str, label: &str, now: &T, all: &[(T, String)]) -> Option<T> {
    let mut chosen = now.clone();
    let shown = all.iter().find(|a| a.0 == *now).map_or(String::new(), |a| a.1.clone());
    let b = egui::ComboBox::from_id_salt(id).width(ui.available_width()).truncate().selected_text(shown.clone()).show_ui(ui, |ui| {
        for (v, name) in all {
            ui.selectable_value(&mut chosen, v.clone(), name);
        }
    });
    b.response.widget_info(|| {
        let mut w = egui::WidgetInfo::labeled(egui::Role::ComboBox, true, label);
        w.current_text_value = Some(shown.clone());
        w
    });
    (chosen != *now).then_some(chosen)
}

/// What was chosen in [`search_pick`].
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Picked {
    One(Id),
    Nothing,
    /// Something with this name, which isn't there yet.
    New(String),
    /// The same, where it's asked first what it belongs to.
    NewIn(String),
}

/// A button with what's chosen now, that opens a list with a search. `nothing` is what's there without a choice, and
/// `new` whether something that isn't in the list can be made.
pub(super) fn search_pick(
    ui: &mut Ui,
    salt: &str,
    label: &str,
    now: Option<&Id>,
    nothing: &str,
    all: Vec<(Id, String)>,
    new: bool,
) -> Option<Picked> {
    pick_from(ui, salt, label, now, nothing, all, (new, true))
}

/// The same as [`pick_from`] for something new that belongs to one of several, with `elsewhere` for the line that asks which.
pub(super) fn pick_placed(ui: &mut Ui, salt: &str, label: &str, all: Vec<(Id, String)>, elsewhere: &str) -> Option<Picked> {
    pick_as(ui, salt, label, None, label, all, (true, false), Some(elsewhere))
}

/// The same, where `clears` is whether nothing can be chosen as well. If not, it's only what the button says.
pub(super) fn pick_from(
    ui: &mut Ui,
    salt: &str,
    label: &str,
    now: Option<&Id>,
    nothing: &str,
    all: Vec<(Id, String)>,
    how: (bool, bool),
) -> Option<Picked> {
    pick_as(ui, salt, label, now, nothing, all, how, None)
}

#[allow(clippy::too_many_arguments)]
fn pick_as(
    ui: &mut Ui,
    salt: &str,
    label: &str,
    now: Option<&Id>,
    nothing: &str,
    mut all: Vec<(Id, String)>,
    (new, clears): (bool, bool),
    elsewhere: Option<&str>,
) -> Option<Picked> {
    all.sort_by_cached_key(|a| crate::architecture::plain_name(&a.1));
    let shown = now.and_then(|n| all.iter().find(|a| a.0 == *n)).map_or(nothing.to_string(), |a| a.1.clone());
    let b = egui::Button::new(RichText::new(visual(&shown)).size(13.0)).truncate().right_text(RichText::new("+").weak());
    let b = ui.add_sized(vec2(ui.available_width(), 24.0), b);
    b.widget_info(|| {
        let mut w = egui::WidgetInfo::labeled(egui::Role::ComboBox, true, label);
        w.current_text_value = Some(shown.clone());
        w
    });
    let key = egui::Id::unique(("search pick", salt));
    if b.clicked() {
        ui.data_mut(|d| d.insert_temp(key, String::new()));
    }
    let mut out = None;
    egui::Popup::menu(&b).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        ui.set_width(230.0);
        let mut text: String = ui.data(|d| d.get_temp(key)).unwrap_or_default();
        let edit = crate::ui::search_box(ui, &mut text, t("arch.find", "Find..."), 230.0);
        if !edit.has_focus() {
            edit.request_focus();
        }
        let wanted = crate::architecture::plain_name(&text);
        let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
        let mut fits: Vec<_> = all.iter().filter(|a| crate::architecture::plain_name(&a.1).contains(&wanted)).collect();
        // those that start with it come first, and the one that's just it before them
        fits.sort_by_cached_key(|a| {
            let name = crate::architecture::plain_name(&a.1);
            if name == wanted { 0 } else { 1 + usize::from(!name.starts_with(&wanted)) }
        });
        let exact = all.iter().any(|a| crate::architecture::plain_name(&a.1) == wanted);
        egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
            if wanted.is_empty() && clears && !nothing.is_empty() && ui.selectable_label(now.is_none(), nothing).clicked() {
                out = Some(Picked::Nothing);
            }
            for a in &fits {
                if ui.selectable_label(now == Some(&a.0), visual(&a.1)).clicked() {
                    out = Some(Picked::One(a.0.clone()));
                }
            }
            let name = text.split_whitespace().collect::<Vec<_>>().join(" ");
            if new && !name.is_empty() && !exact {
                let make = fill("arch.create_this", "Create “{name}”", &[("name", &name)]);
                if ui.selectable_label(fits.is_empty(), make).clicked() || enter && fits.is_empty() {
                    out = Some(Picked::New(name));
                } else if let Some(line) = elsewhere
                    && ui.selectable_label(false, line.replace("{name}", &visual(&name))).clicked()
                {
                    out = Some(Picked::NewIn(name));
                }
            } else if fits.is_empty() {
                ui.label(RichText::new(t("search.noMatch", "No matches found...")).weak());
            }
        });
        if enter && out.is_none() && !wanted.is_empty() {
            out = fits.first().map(|a| Picked::One(a.0.clone()));
        }
        ui.data_mut(|d| d.insert_temp(key, text));
        if out.is_some() {
            ui.close();
        }
    });
    out
}

impl App {
    /// Text that's being typed is kept even if what it's about isn't shown any more.
    pub(crate) fn look_after_inspector(&mut self) {
        let about = match self.page() {
            Some(super::Page::Decisions) => self.architecture.decisions.chosen.clone(),
            Some(_) => self.chosen_row(),
            None => self.selected_part().map(|p| match p {
                Part::Node { object, .. } => object,
                Part::Edge { connection, .. } => connection,
                Part::Other => Id::new(),
            }),
        };
        if self.architecture.inspector.typing.as_ref().is_some_and(|t| Some(&t.id) != about.as_ref()) {
            self.finish_typing();
        }
    }

    /// Keeps what's typed in a field, unless it can't be. Then what was there stays.
    pub(crate) fn finish_typing(&mut self) {
        self.finish_flow_typing();
        let Some(t) = self.architecture.inspector.typing.take() else { return };
        self.keep_typed(t);
    }

    fn keep_typed(&mut self, t: Typing) {
        let Some(s) = self.session() else { return };
        // these can have Markdown, where lines mean something
        let has_lines = matches!(t.field, "description" | "context" | "decision" | "notes" | "text" | "schema");
        let text = if has_lines { if t.text.trim().is_empty() { String::new() } else { t.text } } else { t.text.split_whitespace().collect::<Vec<_>>().join(" ") };
        let Some(r) = s.model().get(t.kind, &t.id) else { return };
        let now = serde_json::to_value(&r).ok().and_then(|v| v.as_object()?.values().next()?.get(t.field).cloned());
        if now.as_ref().and_then(Value::as_str).unwrap_or_default() == text {
            return;
        }
        let name = s.model().title(&r);
        let mut f = serde_json::Map::new();
        f.insert(t.field.into(), if text.is_empty() && t.field != "name" { Value::Null } else { json!(text) });
        let c = vec![Command::Patch { kind: t.kind, id: t.id.clone(), fields: f }];
        match would(s.model(), &c, now_ms()) {
            Err(e) => {
                self.tell(visual(&e.message));
                self.architecture.inspector.problem = Some((t.id, t.field, e.message));
            }
            Ok(_) => {
                let label = if t.field == "name" { format!("Rename {name}") } else { format!("Edit {name}") };
                self.carry_out(&label, c);
            }
        }
    }

    /// A field for a text. It's kept once the field is left, or with Enter where there's only one line.
    pub(super) fn text_field(&mut self, ui: &mut Ui, (kind, id): (Kind, &str), field: &'static str, now: &str, label: &str, lines: usize) {
        head(ui, label);
        let i = &mut self.architecture.inspector;
        let mine = i.typing.as_ref().is_some_and(|t| t.id == id && t.field == field);
        let mut text = if mine { i.typing.as_ref().expect("checked").text.clone() } else { now.to_string() };
        let wrong = i.problem.as_ref().filter(|p| p.0 == id && p.1 == field).map(|p| p.2.clone());
        let width = ui.available_width();
        let at = egui::Id::unique(("field", id, field));
        // in these others can be named
        let names = lines > 1 && matches!(field, "description" | "context" | "decision" | "notes");
        let (edit, typed) = if names {
            self.naming_field(ui, at, &mut text, id, |s| egui::TextEdit::multiline(s).desired_rows(lines).desired_width(width).margin(egui::Margin::symmetric(6, 4)))
        } else {
            let edit = if lines > 1 { egui::TextEdit::multiline(&mut text).desired_rows(lines) } else { egui::TextEdit::singleline(&mut text) };
            let edit = ui.add(edit.id(at).desired_width(width).margin(egui::Margin::symmetric(6, 4)));
            let typed = edit.has_focus();
            (edit, typed)
        };
        edit.widget_info(|| {
            let mut w = egui::WidgetInfo::text_edit(true, &text, &text, "");
            w.label = Some(label.into());
            w
        });
        if typed {
            if edit.changed() {
                self.architecture.inspector.problem = None;
            }
            // whatever was typed elsewhere before is done
            if !mine {
                self.finish_typing();
            }
            self.architecture.inspector.typing = Some(Typing { kind, id: id.into(), field, text });
        } else if mine {
            let t = self.architecture.inspector.typing.take().expect("checked");
            if !ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.keep_typed(Typing { text, ..t });
            }
        }
        if let Some(p) = wrong {
            ui.colored_label(bad(ui), RichText::new(visual(&p)).size(12.0));
        }
    }

    /// How long the short text is by now, once that's worth knowing. Longer ones are kept, and only cut on diagrams. It's at the right of the
    /// field's name, so that nothing moves when it comes and goes.
    fn caption_length(&self, ui: &mut Ui, id: &str, kept: &str) {
        let typed = self.architecture.inspector.typing.as_ref().filter(|t| t.id == id && t.field == "caption");
        let n = typed.map_or(kept, |t| &t.text).trim().chars().count();
        let v = [("n", &*n.to_string()), ("most", &*CAPTION.to_string())];
        let shown = self.selected_part().and_then(|p| if let Part::Node { placement, .. } = p { self.ed.get(&format!("{placement}-caption")).cloned() } else { None });
        let cut = typed.is_none() && shown.is_some_and(|e| e.source_text().ends_with('…') && !kept.trim_end().ends_with('…'));
        let (text, about, ink) = if n > CAPTION {
            (fill("arch.caption_long", "Too long: {n} of {most}", &v), t("arch.caption_long_about", "That's too long for a diagram. It's kept, and cut there"), bad(ui))
        } else if cut {
            (t("arch.caption_cut", "Cut in this box").to_string(), t("arch.caption_cut_about", "Not all of it fits in the box on this diagram. Make that larger, or this shorter"), ui.visuals().weak_text_color())
        } else if typed.is_some() || n > CAPTION * 3 / 4 {
            (fill("arch.caption_length", "{n} of {most}", &v), t("arch.caption_length_about", "How many characters it has, and how many are enough for a diagram"), ui.visuals().weak_text_color())
        } else {
            return;
        };
        let row = egui::Rect::from_min_size(ui.cursor().min + vec2(0.0, 3.0), vec2(ui.available_width() - 6.0, 17.0));
        let right = egui::Layout::right_to_left(egui::Align::Center);
        let mut at = ui.new_child(egui::UiBuilder::new().max_rect(row).layout(right).id_salt("caption length"));
        at.label(RichText::new(text).size(12.0).color(ink)).on_hover_text(about);
    }

    pub(crate) fn inspector(&mut self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        self.assist_buttons(ui);
        match self.selected_part() {
            Some(Part::Node { object, placement }) => self.inspect_object(ui, &object, &placement),
            Some(Part::Edge { connection, edge }) => self.inspect_connection(ui, &connection, &edge),
            _ => self.inspect_many(ui),
        }
        ui.add_space(4.0);
        ui.separator();
        let open = self.architecture.inspector.look;
        let label = t("arch.look_here", "Look on this diagram");
        let b = egui::Button::new(RichText::new(label).size(13.0)).frame(false).right_text(RichText::new(if open { "–" } else { "+" }).weak());
        if ui.add_sized(vec2(ui.available_width(), 24.0), b).clicked() {
            self.architecture.inspector.look = !open;
        }
    }

    /// Whether the colours and lines are to be shown below.
    pub(crate) fn shows_look(&self) -> bool {
        self.architecture.inspector.look || !self.inspects()
    }

    /// Whether the side is about something of the model.
    pub(crate) fn inspects(&self) -> bool {
        let (o, c) = self.selected_parts();
        !o.is_empty() || !c.is_empty()
    }

    /// What several of them have in common.
    fn inspect_many(&mut self, ui: &mut Ui) {
        let (objects, connections) = self.selected_parts();
        self.many_fields(ui, &objects, &connections);
    }

    pub(super) fn many_fields(&mut self, ui: &mut Ui, objects: &[Id], connections: &[Id]) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let count = |n: usize, one: &'static str, many: &'static str| match n {
            0 => None,
            1 => Some(format!("1 {one}")),
            n => Some(format!("{n} {many}")),
        };
        let parts = [
            count(objects.len(), t("arch.one_object", "object"), t("arch.many_objects", "objects")),
            count(connections.len(), t("arch.one_connection", "connection"), t("arch.many_connections", "connections")),
        ];
        ui.label(RichText::new(parts.into_iter().flatten().collect::<Vec<_>>().join(", ")).strong());
        let mut now: Vec<Status> = objects.iter().filter_map(|o| Some(m.objects.get(o)?.status)).collect();
        now.extend(connections.iter().filter_map(|c| Some(m.connections.get(c)?.status)));
        let same = now.first().copied().filter(|s| now.iter().all(|n| n == s));
        let mut all: Vec<(Option<Status>, String)> = STATUSES.iter().map(|s| (Some(*s), status_word(*s).to_string())).collect();
        if same.is_none() {
            all.insert(0, (None, t("arch.mixed", "Mixed").into()));
        }
        head(ui, t("arch.status", "Status"));
        if let Some(Some(s)) = pick(ui, "status", t("arch.status", "Status"), &same, &all) {
            let patch = |kind: Kind, id: &Id| Command::Patch { kind, id: id.clone(), fields: fields(json!({ "status": s })) };
            let groups = |o: &&Id| m.objects.get(*o).is_some_and(|o| o.kind != ObjectKind::Group);
            let c = objects.iter().filter(groups).map(|o| patch(Kind::Object, o)).chain(connections.iter().map(|c| patch(Kind::Connection, c)));
            self.carry_out("Change status", c.collect());
        }
        self.groups_section(ui, objects);
        if connections.is_empty() {
            self.knowledge(ui, Kind::Object, objects);
        } else if objects.is_empty() {
            self.relation_of_many(ui, connections);
            self.knowledge(ui, Kind::Connection, connections);
        }
    }

    pub(super) fn patch(&mut self, label: &str, kind: Kind, id: &str, f: Value) {
        self.carry_out(label, vec![Command::Patch { kind, id: id.into(), fields: fields(f) }]);
    }

    fn inspect_object(&mut self, ui: &mut Ui, id: &str, placement: &str) {
        let Some(s) = self.session() else { return };
        let Some(o) = s.model().objects.get(id).cloned() else { return };
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), egui::Sense::hover());
            let named = self.session().map(|s| (super::shown_icon(s.model(), &o), crate::architecture::view::type_name(s.model(), &o)));
            let (icon, words) = named.unwrap_or_default();
            icons::paint(ui.painter(), r, icon, ui.visuals().text_color(), 1.3);
            ui.add(egui::Label::new(RichText::new(words).strong()).truncate());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.part_menu(ui, Kind::Object, id, placement);
                self.follow_icon(ui, id);
            });
        });
        if o.kind != ObjectKind::Group {
            let n = self.session().map_or(0, |s| super::ways::all_ways(s.model(), s.graph(), &s.model().meant(&o).id).len());
            if self.side_tabs(ui, n) {
                return self.ways_part(ui, id);
            }
        }
        self.object_fields(ui, id);
        self.references(ui, Kind::Object, id);
    }

    /// What can be changed of an object, wherever it's shown.
    pub(super) fn object_fields(&mut self, ui: &mut Ui, id: &str) {
        // whatever is only its owners' can be read, and no more
        let may = self.lock_part(ui, id);
        ui.add_enabled_ui(may, |ui| self.object_fields_open(ui, id));
        self.lock_choice(ui, id);
    }

    fn object_fields_open(&mut self, ui: &mut Ui, id: &str) {
        let Some(s) = self.session() else { return };
        let Some(o) = s.model().objects.get(id).cloned() else { return };
        let m = s.model().clone();
        // long lists are only made when they're looked at
        let listed = egui::Popup::is_any_open(ui.ctx());
        let of = (Kind::Object, id);
        let deployed = o.kind.is_deployed();
        if o.kind == ObjectKind::Instance {
            self.instance_section(ui, &o);
        } else {
            self.text_field(ui, of, "name", &o.name, t("arch.name", "Name"), 1);
        }
        if o.kind != ObjectKind::Group {
            self.caption_length(ui, id, &o.caption);
            self.text_field(ui, of, "caption", &o.caption, t("arch.caption", "Caption"), 2);
        }
        self.text_field(ui, of, "description", &o.description, t("arch.description", "Description"), 3);
        self.write_button(ui, Kind::Object, id);
        if !matches!(o.kind, ObjectKind::Group | ObjectKind::Instance) {
            let kinds: &[ObjectKind] = if deployed {
                &[ObjectKind::Node, ObjectKind::Infrastructure]
            } else {
                &[ObjectKind::Actor, ObjectKind::System, ObjectKind::App, ObjectKind::Store, ObjectKind::Component, ObjectKind::Code]
            };
            let kinds: Vec<_> = kinds.iter().map(|k| (*k, kind_word(*k).to_string())).collect();
            head(ui, t("arch.type", "Type"));
            if let Some(k) = pick(ui, "type", t("arch.type", "Type"), &o.kind, &kinds) {
                self.change_kind(id, k);
            }
            self.subtype_part(ui, &o);
        }
        if matches!(o.kind, ObjectKind::Node | ObjectKind::Instance) {
            self.count_part(ui, &o);
        }
        if o.kind == ObjectKind::Group {
            self.group_section(ui, id);
        } else if let Some(now) = &o.parent {
            let label = if deployed { t("arch.is_on", "Is on") } else { t("arch.parent", "Part of") };
            head(ui, label);
            let mut parents: Vec<(Id, String)> = m
                .objects
                .values()
                .filter(|p| (listed || p.id == *now) && o.kind.fits_in(p.kind) && !m.is_within(&p.id, id))
                .map(|p| (p.id.clone(), visual(&parent_name(&m, p))))
                .collect();
            // nodes can be right in an environment too
            let places = m.environments.values().filter(|_| matches!(o.kind, ObjectKind::Node | ObjectKind::Infrastructure)).filter(|e| listed || e.id == *now);
            parents.extend(places.map(|e| (e.id.clone(), visual(&e.name))));
            parents.sort_by(|a, b| a.1.cmp(&b.1));
            if let Some(p) = pick(ui, "parent", label, now, &parents) {
                self.move_object(id, &p);
            }
        }
        if o.kind != ObjectKind::Group {
            head(ui, t("arch.status", "Status"));
            if let Some(v) = pick(ui, "status", t("arch.status", "Status"), &o.status, &STATUSES.map(|s| (s, status_word(s).to_string()))) {
                self.patch(&format!("Change status of {}", o.name), Kind::Object, id, json!({ "status": v }));
            }
            let mut external = o.external;
            ui.add_space(3.0);
            if !deployed && ui.checkbox(&mut external, t("arch.external", "External")).on_hover_text(t("arch.external_about", "It isn't yours: others build or run it")).changed() {
                self.patch(&format!("Edit {}", o.name), Kind::Object, id, json!({ "external": external }));
            }
        }
        self.runs_section(ui, id);
        self.releases_section(ui, id);
        let none_kept = self.memory_section(ui, id);
        self.landing_section(ui, id);
        if !deployed {
            self.groups_section(ui, &[id.to_string()]);
        }
        if o.kind == ObjectKind::Code && !self.view {
            self.source_button(ui, &o);
        }
        self.knowledge(ui, Kind::Object, &[id.to_string()]);
        let through: Vec<(Id, String)> = {
            let l = self.session().map(|s| s.graph().through(id).to_vec()).unwrap_or_default();
            l.into_iter().map(|c| (c.clone(), connection_name(&m, &c))).collect()
        };
        if !through.is_empty() {
            head(ui, t("arch.through", "Connections through it"));
            for (c, name) in through {
                let b = egui::Button::new(RichText::new(visual(&name)).size(13.0)).truncate().frame(false);
                if ui.add(b).clicked() && !self.show_where(Kind::Connection, &c, None) {
                    self.tell(t("arch.on_none", "That isn't on any diagram"));
                }
            }
        }
        if o.kind != ObjectKind::Group {
            // an instance has those of what it's an instance of
            let c = self.session().map(|s| s.model().counts(s.graph(), &s.model().meant(&o).id)).unwrap_or_default();
            let (direct, lower) = (c.direct.to_string(), c.lower.to_string());
            let counts = fill("arch.counts", "Connections: {direct} direct, {lower} inside", &[("direct", &direct), ("lower", &lower)]);
            ui.label(RichText::new(counts).size(12.0).weak());
        }
        if none_kept {
            self.remember_button(ui, id);
        }
    }

    fn inspect_connection(&mut self, ui: &mut Ui, id: &str, edge: &str) {
        let Some(s) = self.session() else { return };
        let Some(c) = s.model().connections.get(id).cloned() else { return };
        let Some(d) = self.diagram() else { return };
        let Some(v) = d.edges.get(edge).cloned() else { return };
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("arch.connection", "Connection")).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| self.part_menu(ui, Kind::Connection, id, edge));
        });
        self.connection_fields(ui, id);
        ui.add_space(4.0);
        ui.separator();
        self.edge_fields(ui, &c.name, &d.id, &v);
        self.references(ui, Kind::Connection, id);
    }

    /// What can be changed of a connection, wherever it's shown.
    pub(super) fn connection_fields(&mut self, ui: &mut Ui, id: &str) {
        // it goes with what it goes out of
        let from = self.session().and_then(|s| s.model().connections.get(id)).map(|c| c.from.clone()).unwrap_or_default();
        let may = self.lock_part(ui, &from);
        ui.add_enabled_ui(may, |ui| self.connection_fields_open(ui, id));
    }

    fn connection_fields_open(&mut self, ui: &mut Ui, id: &str) {
        let Some(s) = self.session() else { return };
        let Some(c) = s.model().connections.get(id).cloned() else { return };
        self.text_field(ui, (Kind::Connection, id), "name", &c.name, t("arch.name", "Name"), 1);
        self.text_field(ui, (Kind::Connection, id), "description", &c.description, t("arch.description", "Description"), 3);
        self.write_button(ui, Kind::Connection, id);
        self.ends_part(ui, &c);
        head(ui, t("arch.direction", "Direction"));
        ui.horizontal(|ui| {
            let all = [
                (Direction::Outgoing, icons::ARROW, t("arch.one_way", "One way")),
                (Direction::Both, "M3 10 L17 10 M7 5.5 L3 10 L7 14.5 M13 5.5 L17 10 L13 14.5", t("arch.both_ways", "Both ways")),
                (Direction::None, icons::LINE, t("arch.no_direction", "No direction")),
            ];
            for (v, icon, label) in all {
                if icon_button(ui, icon, label, c.direction == v, true, 30.0, "").clicked() && c.direction != v {
                    self.patch("Change direction", Kind::Connection, id, json!({ "direction": v }));
                }
            }
            ui.separator();
            if icon_button(ui, icons::FLIP_X, t("arch.turn_around", "Turn around"), false, true, 30.0, "").clicked() {
                self.turn_around(id);
            }
        });
        self.relation_and_status(ui, &c);
        head(ui, t("arch.via", "Goes through"));
        let m = self.session().map(|s| s.model().clone()).unwrap_or_default();
        let listed = egui::Popup::is_any_open(ui.ctx());
        let fits = |o: &&Arc<Object>| {
            (listed || c.via.as_ref() == Some(&o.id)) && !matches!(o.kind, ObjectKind::Root | ObjectKind::Group | ObjectKind::Actor) && o.id != c.from && o.id != c.to
        };
        let all: Vec<(Id, String)> = m.objects.values().filter(fits).map(|o| (o.id.clone(), parent_name(&m, o))).collect();
        match search_pick(ui, "via", t("arch.via", "Goes through"), c.via.as_ref(), t("arch.nothing", "Nothing"), all, false) {
            Some(Picked::One(o)) => self.patch("Change what a connection goes through", Kind::Connection, id, json!({ "via": o })),
            Some(Picked::Nothing) => self.patch("Change what a connection goes through", Kind::Connection, id, json!({ "via": null })),
            _ => {}
        }
        self.knowledge(ui, Kind::Connection, &[id.to_string()]);
    }

    /// What's only so on one diagram.
    fn edge_fields(&mut self, ui: &mut Ui, name: &str, diagram: &str, v: &EdgeView) {
        let edge = v.id.as_str();
        ui.label(RichText::new(t("arch.only_here", "Only on this diagram")).size(12.0).weak());
        head(ui, t("arch.route", "Route"));
        let change = |label: &str, f: Value| (label.to_string(), json!({ "edges": { edge: f } }));
        let mut wanted = None;
        ui.horizontal(|ui| {
            let all = [
                (Route::Curved, icons::ARROW_ROUND, t("arch.curved", "Curved")),
                (Route::Straight, icons::ARROW_SHARP, t("arch.straight", "Straight")),
                (Route::Orthogonal, icons::ARROW_ELBOW, t("arch.orthogonal", "Orthogonal")),
            ];
            for (r, icon, label) in all {
                if icon_button(ui, icon, label, v.route == r, true, 30.0, "").clicked() && v.route != r {
                    wanted = Some(change("Change route", json!({ "route": r, "points": null })));
                }
            }
            ui.separator();
            let bent = !v.points.is_empty() || v.start.is_some() || v.end.is_some();
            if icon_button(ui, icons::UNDO, t("arch.reset_route", "Reset the line"), false, bent, 30.0, "").clicked() {
                wanted = Some(change("Reset line", json!({ "points": null, "x": null, "y": null, "start": null, "end": null })));
            }
        });
        if self.motion() == super::motion::Amount::Full {
            // it's kept with the line, as somebody may want one to be calm for all
            let mut moves = v.extra.get(super::motion::STILL).is_none_or(|s| s != true);
            if ui.checkbox(&mut moves, t("arch.marks_drift", "Marks drift along it")).changed() {
                wanted = Some(change("Change line", json!({ "still": if moves { Value::Null } else { json!(true) } })));
            }
        }
        if !name.is_empty() {
            head(ui, t("arch.label_position", "Place of the name"));
            let key = egui::Id::unique(("label at", edge));
            let mut at = ui.data(|d| d.get_temp::<f64>(key)).unwrap_or(v.label_at);
            ui.spacing_mut().slider_width = ui.available_width() - 12.0;
            let slider = ui.add(egui::Slider::new(&mut at, 0.0..=1.0).show_value(false).step_by(0.05).clamping(egui::SliderClamping::Never));
            slider.widget_info(|| egui::WidgetInfo::slider(true, at, t("arch.label_position", "Place of the name")));
            // one step for all of it, once it's let go. Where it is between two steps, it stays there until somebody moves it
            at = at.clamp(0.0, 1.0);
            if slider.dragged() {
                ui.data_mut(|d| d.insert_temp(key, at));
            } else {
                ui.data_mut(|d| d.remove::<f64>(key));
                if (at - v.label_at).abs() > 1e-6 {
                    wanted = Some(change("Move label", json!({ "labelAt": at })));
                }
            }
        }
        if let Some((label, f)) = wanted {
            self.patch(&label, Kind::Diagram, diagram, f);
        }
    }

    fn part_menu(&mut self, ui: &mut Ui, kind: Kind, id: &str, part: &str) {
        let name = t("arch.more", "More");
        let b = icon_button(ui, icons::MORE, name, false, true, 26.0, "");
        egui::Popup::menu(&b).show(|ui| {
            ui.set_width(200.0);
            self.part_entries(ui, kind, id, part);
        });
    }

    /// What can be done with an object or a connection. The menu on the canvas has these too.
    pub(crate) fn part_entries(&mut self, ui: &mut Ui, kind: Kind, id: &str, part: &str) {
        use crate::ui::item;
        if kind == Kind::Object {
            let o = self.session().and_then(|s| s.model().objects.get(id).cloned());
            let instance = o.as_ref().is_some_and(|o| o.kind == ObjectKind::Instance);
            let inside = |o: &Arc<Object>| self.session().is_some_and(|s| s.model().meant(o).kind.level_inside().is_some());
            if let Some(o) = o.filter(inside)
                && item(ui, t("arch.open_inside", "Go into it"), "")
            {
                return self.go_into(&o.id);
            }
            if let Some(open) = self.is_open(part) {
                let label = if open { t("arch.close_here", "Close it on this diagram") } else { t("arch.open_here", "Show what's inside here") };
                if item(ui, label, "") {
                    return self.toggle_open(part);
                }
            }
            if item(ui, t("arch.dependencies", "Dependencies"), "") {
                return self.show_dependencies(id);
            }
            if item(ui, t("arch.reach_here", "Show its dependencies here"), "") {
                return self.show_reach(id, super::motion::ReachSide::Both);
            }
            if item(ui, t("arch.duplicate", "Duplicate"), "Ctrl+D") {
                return self.duplicate_selected();
            }
            if !instance && item(ui, t("arch.rename", "Rename"), "Enter") {
                self.settle();
                return self.canvas.edit_text(&mut self.ed, &name_id(part));
            }
            if item(ui, t("arch.reset_size", "Reset size"), "") {
                self.reset_size(part);
            }
        } else if item(ui, t("arch.turn_around", "Turn around"), "") {
            self.turn_around(id);
        }
        if item(ui, t("arch.remove_from_diagram", "Remove from diagram"), "Del") {
            self.settle();
            self.ed.delete(&[part.to_string()].into());
        }
        if danger_item(ui, t("arch.delete_from_model", "Delete from the model…")) {
            self.ask_delete(kind, id);
        }
    }

    /// Back to the size new ones have, around the same middle.
    pub fn reset_size(&mut self, placement: &str) {
        self.settle();
        let (Some(d), Some(s)) = (self.diagram(), self.session()) else { return };
        let Some(p) = d.placements.get(placement) else { return };
        let Some(o) = s.model().objects.get(&p.object) else { return };
        let [w, h] = crate::architecture::view::first_size(o.kind);
        let f = json!({ "placements": { placement: { "x": p.x + (p.width - w) / 2.0, "y": p.y + (p.height - h) / 2.0, "width": w, "height": h } } });
        self.patch("Reset size", Kind::Diagram, &d.id.clone(), f);
    }
}

/// A connection by its name and what it's between.
pub(super) fn connection_name(m: &crate::architecture::Model, id: &str) -> String {
    let Some(c) = m.connections.get(id) else { return String::new() };
    let ends = super::from_to(&m.name_of(Kind::Object, &c.from), &m.name_of(Kind::Object, &c.to));
    if c.name.is_empty() { ends } else { format!("{} ({ends})", c.name) }
}

pub(super) fn parent_name(m: &crate::architecture::Model, p: &Arc<Object>) -> String {
    let domain = m.place_name(&p.domain);
    match p.kind {
        ObjectKind::Root => domain,
        _ => format!("{domain} / {}", m.path_of(&p.id)),
    }
}
