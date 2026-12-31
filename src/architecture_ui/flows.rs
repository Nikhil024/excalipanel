//! The panel with the flows of a diagram, and the steps of the one that's changed. `playback.rs` tells them.

use super::inspector::{Picked, connection_name, parent_name, search_pick};
use super::playback::Playing;
use super::{fields, from_to};
use crate::app::App;
use crate::architecture::flows::{self, Place, Suggestion, Trouble};
use crate::architecture::{Command, Flow, Id, Kind, Model, Record, Session, Step, StepKind, flow_text};
use crate::icons;
use crate::keys::Action;
use crate::lang::{fill, t, visual};
use crate::model::new_id;
use crate::ui::{BAD, bad, TOP, accent, danger_item, first_button, icon_button, island, item};
use egui::{Align2, Color32, Context, FontId, Key, Pos2, Rect, RichText, Sense, Ui, UiBuilder, pos2, vec2};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

pub(super) const WIDTH: f32 = 300.0;
const ROW: f32 = 28.0;
pub(super) const FLOWS: &str = "O4.5 5 2 2 O15.5 15 2 2 M6.5 5 L12.5 5 C17.5 5 17.5 10 12.5 10 L7.5 10 C2.5 10 2.5 15 7.5 15 L13.5 15";
const CHOICE: &str = "M2.5 10 L6 10 M6 10 C10 10 9 4.5 13 4.5 L17.5 4.5 M6 10 C10 10 9 15.5 13 15.5 L17.5 15.5";
const PARALLEL: &str = "M2.5 10 L7 10 M7 4 L7 16 M7 5 L17.5 5 M7 15 L17.5 15";
const GRIP: &str = "F O7.5 5 1.2 1.2 O12.5 5 1.2 1.2 O7.5 10 1.2 1.2 O12.5 10 1.2 1.2 O7.5 15 1.2 1.2 O12.5 15 1.2 1.2";

/// What's typed in: each belongs to a flow, and some to one of its steps or paths.
#[derive(Clone, Debug, PartialEq)]
enum Field {
    Name(Id),
    About(Id),
    Title(Id, Id),
    Detail(Id, Id),
    Path(Id, Id),
}

/// What of a flow the keys and buttons are about.
#[derive(Clone, Debug, PartialEq)]
pub enum Chosen {
    Step(Id),
    Path(Id),
}

#[derive(Default)]
pub struct Flows {
    pub open: bool,
    /// The flow whose steps are shown. All of the diagram are listed if there's none.
    pub editing: Option<Id>,
    pub chosen: Option<Chosen>,
    pub(crate) playing: Option<Playing>,
    typing: Option<(Field, String)>,
    /// The field that's to get the keyboard.
    wanted: Option<Field>,
    /// What's selected on the diagram, in the order it was.
    order: Vec<Id>,
    /// The step that's dragged to another place.
    dragged: Option<Id>,
    /// How high what's below the steps was, to leave room for it.
    below: f32,
}

impl Flows {
    pub(super) fn is_typing(&self) -> bool {
        self.typing.is_some()
    }
}

/// The kinds of steps there are, in the order they're offered.
fn kinds() -> [StepKind; 8] {
    [
        StepKind::Introduction,
        StepKind::Information,
        StepKind::Process { object: None },
        StepKind::Message { connection: None, from: None, to: None, response: false },
        flows::branch(false),
        flows::branch(true),
        StepKind::Subflow { flow: None },
        StepKind::Conclusion,
    ]
}

pub(super) fn step_word(k: &StepKind) -> &'static str {
    match k {
        StepKind::Introduction => t("arch.introduction", "Introduction"),
        StepKind::Information => t("arch.information", "Information"),
        StepKind::Conclusion => t("arch.conclusion", "Conclusion"),
        StepKind::Process { .. } => t("arch.process", "Process"),
        StepKind::Message { response: false, .. } => t("arch.message", "Message"),
        StepKind::Message { .. } => t("arch.response", "Response"),
        StepKind::Alternate { .. } => t("arch.alternate", "Choice of paths"),
        StepKind::Parallel { .. } => t("arch.parallel", "Parallel paths"),
        StepKind::Subflow { .. } => t("arch.subflow", "Another flow"),
    }
}

pub(super) fn step_icon(k: &StepKind) -> &'static str {
    match k {
        StepKind::Introduction => "M5 17.5 L5 3 L15.5 3 L13 6.7 L15.5 10.5 L5 10.5",
        StepKind::Information => "O10 10 7.3 7.3 M10 9 L10 14 M10 6 L10 6.5",
        StepKind::Conclusion => "O10 10 7.3 7.3 M6.5 10.3 L9 12.8 L13.7 7.5",
        StepKind::Process { .. } => "M3.5 3.5 L16.5 3.5 L16.5 16.5 L3.5 16.5 Z M7 10 L13 10 M10.5 7.5 L13 10 L10.5 12.5",
        StepKind::Message { response: false, .. } => icons::ARROW,
        StepKind::Message { .. } => icons::ARROW_BACK,
        StepKind::Alternate { .. } => CHOICE,
        StepKind::Parallel { .. } => PARALLEL,
        StepKind::Subflow { .. } => icons::OPEN_LINK,
    }
}

/// What a step is about, in words. Empty if that's nothing.
pub(super) fn about(m: &Model, k: &StepKind) -> String {
    let name = |o: &Option<Id>| o.as_ref().and_then(|o| m.objects.get(o)).map(|o| o.name.clone());
    match k {
        StepKind::Process { object } => name(object).unwrap_or_default(),
        StepKind::Message { from, to, .. } => match (name(from), name(to)) {
            (Some(a), Some(b)) => from_to(&a, &b),
            _ => String::new(),
        },
        StepKind::Subflow { flow } => flow.as_ref().and_then(|f| m.flows.get(f)).map(|f| f.name.clone()).unwrap_or_default(),
        _ => String::new(),
    }
}

/// The name of the connection that a step goes along.
pub(super) fn along(m: &Model, k: &StepKind) -> String {
    match k {
        StepKind::Message { connection: Some(c), .. } => m.connections.get(c).map(|c| c.name.clone()).unwrap_or_default(),
        _ => String::new(),
    }
}

/// What a step is called where there's one line for it.
pub(super) fn step_name(m: &Model, s: &Step) -> String {
    let about = about(m, &s.kind);
    match () {
        _ if !s.title.is_empty() => s.title.clone(),
        _ if about.is_empty() => step_word(&s.kind).into(),
        _ => match along(m, &s.kind) {
            c if c.is_empty() => about,
            c => format!("{about}: {c}"),
        },
    }
}

pub(super) fn trouble_text(k: &StepKind, x: Trouble) -> &'static str {
    match (x, k) {
        (Trouble::Unset, StepKind::Process { .. }) => t("arch.choose_object", "Choose the object it happens in"),
        (Trouble::Unset, StepKind::Subflow { .. }) => t("arch.choose_flow", "Choose the flow it leads to"),
        (Trouble::Unset, _) => t("arch.choose_connection", "Choose the connection it goes along"),
        (Trouble::Gone, StepKind::Process { .. }) => t("arch.object_gone", "Its object was deleted. Choose another one."),
        (Trouble::Gone, StepKind::Subflow { .. }) => t("arch.flow_gone", "The flow it leads to was deleted. Choose another one."),
        (Trouble::Gone, _) => t("arch.connection_gone", "Its connection was deleted. Choose another one."),
        (Trouble::NotHere, StepKind::Process { .. }) => t("arch.object_not_here", "Its object isn't on this diagram any more"),
        (Trouble::NotHere, _) => t("arch.connection_not_here", "Its connection isn't on this diagram any more"),
        (Trouble::Moved, _) => t("arch.connection_moved", "Its connection is between other objects now"),
        (Trouble::Itself, _) => t("arch.flow_itself", "A flow can't lead to itself"),
    }
}

/// The number of a step, as it's shown on the diagram and in lists.
pub(super) fn paint_badge(p: &egui::Painter, r: Rect, text: &str, on: bool, v: &egui::Visuals) {
    let color = accent(v.dark_mode);
    let (back, ink) = match on {
        true => (color, if v.dark_mode { Color32::from_rgb(0x12, 0x12, 0x12) } else { Color32::WHITE }),
        false => (v.panel_fill, v.text_color()),
    };
    p.rect(r, r.height() / 2.0, back, egui::Stroke::new(1.2, color), egui::StrokeKind::Inside);
    p.text(r.center(), Align2::CENTER_CENTER, text, FontId::proportional(11.5), ink);
}

pub(super) fn badge_width(ui: &Ui, text: &str) -> f32 {
    let w = ui.painter().layout_no_wrap(text.into(), FontId::proportional(11.5), Color32::BLACK).size().x;
    (w + 11.0).max(19.0)
}

/// Text on one line that ends in dots if there's too much of it.
fn one_line(ui: &Ui, text: &str, size: f32, color: Color32, width: f32) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.into(), FontId::proportional(size), color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(10.0));
    ui.painter().layout_job(job)
}

/// The flows of a diagram in their order.
pub(super) fn flows_of(m: &Model, diagram: &str) -> Vec<Arc<Flow>> {
    let mut l: Vec<Arc<Flow>> = m.flows.values().filter(|f| f.diagram == diagram).cloned().collect();
    l.sort_by(|a, b| a.order.total_cmp(&b.order));
    l
}

/// Where a dragged step would go: how high on the screen, how far to the right, and the place.
type Slots = Vec<(Pos2, Place)>;

impl App {
    /// Whether the flows are where the side for an object otherwise is.
    pub(crate) fn shows_flows(&self) -> bool {
        self.architecture.flows.open && self.page().is_none() && self.diagram().is_some()
    }

    /// Shows or hides the panel. A flow that's being told goes on without it.
    pub fn open_flows(&mut self, open: bool) {
        self.settle();
        self.architecture.flows.open = open;
    }

    /// In the way to the diagram.
    pub(super) fn flows_button(&mut self, ui: &mut Ui) {
        let Some(d) = self.diagram() else { return };
        ui.separator();
        let count = self.session().map_or(0, |s| s.model().flows.values().filter(|f| f.diagram == d.id).count());
        let open = self.architecture.flows.open;
        let label = t("arch.flows", "Flows");
        let v = ui.visuals();
        let shown = if count > 0 { format!("{label} ({count})") } else { label.into() };
        let text = ui.painter().layout_no_wrap(shown, FontId::proportional(13.0), v.text_color());
        let (r, resp) = ui.allocate_exact_size(vec2(text.size().x + 32.0, 28.0), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, open, label));
        let v = ui.visuals();
        if open || resp.hovered() || resp.has_focus() {
            let back = if open { v.widgets.active.bg_fill } else { v.widgets.inactive.bg_fill };
            ui.painter().rect_filled(r, 6.0, back);
        }
        icons::paint(ui.painter(), Rect::from_center_size(r.left_center() + vec2(14.0, 0.0), vec2(16.0, 16.0)), FLOWS, v.text_color(), 1.3);
        ui.painter().galley(pos2(r.left() + 26.0, r.center().y - text.size().y / 2.0), text, v.text_color());
        if resp.on_hover_text(t("arch.flows_about", "Tell what happens on this diagram, step by step")).clicked() {
            self.open_flows(!open);
        }
    }

    // ---------------------------------------------------------- changing

    /// Changes the steps of a flow as one step to undo. Nothing happens if `f` gives nothing.
    fn change_steps<R>(&mut self, label: &str, flow: &str, f: impl FnOnce(&Model, &mut Vec<Step>) -> Option<R>) -> Option<R> {
        self.settle();
        let m = self.session()?.model();
        let mut steps = m.flows.get(flow)?.steps.clone();
        let done = f(m, &mut steps)?;
        let steps = serde_json::to_value(steps).ok()?;
        let c = Command::Patch { kind: Kind::Flow, id: flow.into(), fields: fields(json!({ "steps": steps })) };
        self.carry_out(label, vec![c]).then_some(done)
    }

    fn patch_flow(&mut self, label: &str, flow: &str, f: Value) -> bool {
        self.carry_out(label, vec![Command::Patch { kind: Kind::Flow, id: flow.into(), fields: fields(f) }])
    }

    /// Adds a flow to the diagram in front and shows its steps.
    pub fn new_flow(&mut self) {
        self.settle();
        let (Some(d), Some(s)) = (self.diagram(), self.session()) else { return };
        let there = flows_of(s.model(), &d.id);
        let name = (there.len() + 1..)
            .map(|n| fill("arch.flow_n", "Flow {n}", &[("n", &n.to_string())]))
            .find(|n| !there.iter().any(|f| f.name == *n))
            .expect("some number is free");
        let order = there.last().map_or(0.0, |f| f.order + 1.0);
        let id = new_id();
        let f = Flow { id: id.clone(), name: name.clone(), diagram: d.id.clone(), order, ..Default::default() };
        if self.carry_out(&format!("Add flow {name}"), vec![Command::Put { record: Record::Flow(Arc::new(f)) }]) {
            self.edit_flow(&id);
            self.architecture.flows.wanted = Some(Field::Name(id));
        }
    }

    /// Shows the steps of a flow of the diagram in front.
    pub fn edit_flow(&mut self, id: &str) {
        self.settle();
        let f = &mut self.architecture.flows;
        (f.open, f.editing, f.chosen) = (true, Some(id.into()), None);
        self.note_opened(id);
    }

    pub(super) fn choose_step(&mut self, id: &str) {
        self.architecture.flows.chosen = Some(Chosen::Step(id.into()));
    }

    pub(super) fn duplicate_flow(&mut self, id: &str) {
        self.settle();
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let Some(f) = m.flows.get(id) else { return };
        let mut new = flows::copy(&m, f, &fill("arch.copy_of", "{name} (copy)", &[("name", &f.name)]));
        let all = flows_of(&m, &f.diagram);
        let next = all.iter().skip_while(|a| a.id != id).nth(1);
        new.order = next.map_or(f.order + 1.0, |n| (f.order + n.order) / 2.0);
        self.carry_out(&format!("Duplicate flow {}", f.name), vec![Command::Put { record: Record::Flow(Arc::new(new)) }]);
    }

    fn move_flow(&mut self, id: &str, up: bool) {
        self.settle();
        let (Some(d), Some(s)) = (self.diagram(), self.session()) else { return };
        let mut all = flows_of(s.model(), &d.id);
        let Some(i) = all.iter().position(|f| f.id == id) else { return };
        let to = if up { i.checked_sub(1) } else { Some(i + 1) };
        let Some(to) = to.filter(|t| *t < all.len()) else { return };
        let label = format!("Move flow {}", all[i].name);
        all.swap(i, to);
        // all of them, as several may have the same
        let patch = |(i, f): (usize, &Arc<Flow>)| Command::Patch { kind: Kind::Flow, id: f.id.clone(), fields: fields(json!({ "order": i as f64 })) };
        self.carry_out(&label, all.iter().enumerate().filter(|(i, f)| f.order != *i as f64).map(patch).collect());
    }

    pub(super) fn delete_flow(&mut self, id: &str) {
        self.settle();
        let Some(name) = self.session().and_then(|s| Some(s.model().flows.get(id)?.name.clone())) else { return };
        if self.carry_out_asking(&format!("Delete flow {name}"), vec![Command::Delete { kind: Kind::Flow, id: id.into() }]) {
            self.tell(fill("arch.flow_deleted", "Deleted the flow “{name}”. Undo brings it back.", &[("name", &name)]));
        }
    }

    /// What the next step would be about, going by the selection.
    pub fn suggested_step(&self) -> Suggestion {
        let (Some(s), Some(d)) = (self.session(), self.diagram()) else { return Suggestion::Nothing };
        flows::suggest(s.model(), &d, &self.architecture.flows.order)
    }

    /// Adds a step after the chosen one, or at the end of the chosen path or the flow. It's chosen then, and its title
    /// can be typed.
    pub fn add_step(&mut self, kind: StepKind) {
        self.settle();
        let Some(flow) = self.architecture.flows.editing.clone() else { return };
        let place = match self.architecture.flows.chosen.clone() {
            Some(Chosen::Step(id)) => Place::After(id),
            Some(Chosen::Path(id)) => Place::End(Some(id)),
            None => Place::End(None),
        };
        let label = format!("Add step: {}", step_word(&kind));
        let new = Step::new(kind);
        let id = new.id.clone();
        if self.change_steps(&label, &flow, |_, steps| flows::insert(steps, &place, new).then_some(())).is_none() {
            return self.tell(t("arch.too_deep", "Paths can't be inside each other any deeper"));
        }
        self.ed.selected.clear();
        let f = &mut self.architecture.flows;
        f.chosen = Some(Chosen::Step(id.clone()));
        f.wanted = Some(Field::Title(flow, id));
    }

    /// Adds what the selection suggests, or asks which connection it is if several fit.
    fn add_suggested(&mut self) {
        match self.suggested_step() {
            Suggestion::One(k) => self.add_step(k),
            Suggestion::Unconnected(k) => {
                self.add_step(k);
                self.tell(t("arch.no_connection", "There's no connection between these two on this diagram"));
            }
            Suggestion::Which(_) => self.tell(t("arch.which_first", "Choose which connection it goes along")),
            Suggestion::Nothing => self.add_step(StepKind::Information),
        }
    }

    /// Adds a step of a kind, about what's selected if that fits.
    fn add_kind(&mut self, k: StepKind) {
        match (k, self.suggested_step()) {
            (StepKind::Process { .. }, Suggestion::One(k @ StepKind::Process { .. })) => self.add_step(k),
            (StepKind::Message { .. }, Suggestion::One(StepKind::Message { .. }) | Suggestion::Which(_) | Suggestion::Unconnected(_)) => {
                self.add_suggested()
            }
            (k, _) => self.add_step(k),
        }
    }

    fn move_step(&mut self, flow: &str, id: &str, place: &Place) {
        let chosen = Chosen::Step(id.into());
        if self.change_steps("Move step", flow, |_, steps| flows::shift(steps, id, place).then_some(())).is_some() {
            self.architecture.flows.chosen = Some(chosen);
        }
    }

    fn duplicate_step(&mut self, flow: &str, id: &str) {
        if let Some(new) = self.change_steps("Duplicate step", flow, |m, steps| flows::duplicate(m, steps, id)) {
            self.architecture.flows.chosen = Some(Chosen::Step(new));
        }
    }

    /// Deletes a step with all that's on its paths, and chooses the one that takes its place.
    fn delete_step(&mut self, flow: &str, id: &str) {
        let next = self.change_steps("Delete step", flow, |_, steps| {
            let near = |up: bool| match flows::beside(steps, id, up) {
                Some(Place::Before(i) | Place::After(i)) => Some(i),
                _ => None,
            };
            let next = near(false).or(near(true));
            flows::remove(steps, id)?;
            Some(next)
        });
        if let Some(next) = next {
            self.architecture.flows.chosen = next.map(Chosen::Step);
        }
    }

    fn change_step_kind(&mut self, label: &str, flow: &str, id: &str, k: StepKind) {
        self.change_steps(label, flow, |_, steps| {
            flows::step_mut(steps, id)?.kind = k;
            Some(())
        });
    }

    // ------------------------------------------------------------- typing

    /// Keeps what's typed about a flow.
    pub(super) fn finish_flow_typing(&mut self) {
        let Some((field, text)) = self.architecture.flows.typing.take() else { return };
        let one = || text.split_whitespace().collect::<Vec<_>>().join(" ");
        let Some(m) = self.session().map(Session::model) else { return };
        let flow = match &field {
            Field::Name(f) | Field::About(f) | Field::Title(f, _) | Field::Detail(f, _) | Field::Path(f, _) => f.clone(),
        };
        let Some(f) = m.flows.get(&flow).cloned() else { return };
        match &field {
            Field::Name(_) if one().is_empty() => self.tell(t("arch.flow_needs_name", "A flow needs a name")),
            Field::Name(_) if one() != f.name => {
                self.patch_flow(&format!("Rename flow {}", f.name), &flow, json!({ "name": one() }));
            }
            Field::About(_) if text.trim_end() != f.description => {
                self.patch_flow(&format!("Edit flow {}", f.name), &flow, json!({ "description": text.trim_end() }));
            }
            Field::Title(_, id) if flows::step(&f.steps, id).is_some_and(|s| s.title != one()) => {
                self.change_steps("Edit step", &flow, |_, s| flows::step_mut(s, id).map(|s| s.title = one()));
            }
            Field::Detail(_, id) if flows::step(&f.steps, id).is_some_and(|s| s.detail != text.trim_end()) => {
                self.change_steps("Edit step", &flow, |_, s| flows::step_mut(s, id).map(|s| s.detail = text.trim_end().into()));
            }
            Field::Path(_, id) if flows::path(&f.steps, id).is_some_and(|p| p.name != one()) => {
                self.change_steps("Rename path", &flow, |_, s| flows::rename_path(s, id, &one()).then_some(()));
            }
            _ => {}
        }
    }

    /// A field for a text. It's kept when the field is left. True if that's by Enter, where there's only one line.
    fn flow_field(&mut self, ui: &mut Ui, field: Field, now: &str, label: &str, hint: &str, lines: usize) -> bool {
        let f = &mut self.architecture.flows;
        let mine = f.typing.as_ref().is_some_and(|t| t.0 == field);
        let mut text = if mine { f.typing.as_ref().expect("checked").1.clone() } else { now.to_string() };
        let edit = if lines > 1 { egui::TextEdit::multiline(&mut text).desired_rows(lines) } else { egui::TextEdit::singleline(&mut text) };
        let id = egui::Id::unique(("flow field", format!("{field:?}")));
        let edit = edit.id(id).hint_text(hint).desired_width(ui.available_width()).margin(egui::Margin::symmetric(6, 4));
        let edit = ui.add(edit);
        edit.widget_info(|| {
            let mut w = egui::WidgetInfo::text_edit(true, &text, &text, hint);
            w.label = Some(label.into());
            w
        });
        if self.architecture.flows.wanted.as_ref() == Some(&field) {
            self.architecture.flows.wanted = None;
            edit.request_focus();
            let all = egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(text.chars().count()));
            let mut state = egui::text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
            state.cursor.set_char_range(Some(all));
            state.store(ui.ctx(), id);
            return false;
        }
        if edit.has_focus() {
            if !mine {
                self.settle();
            }
            self.architecture.flows.typing = Some((field, text));
        } else if mine {
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                self.architecture.flows.typing = None;
            } else {
                self.finish_flow_typing();
                return lines == 1 && ui.input(|i| i.key_pressed(Key::Enter));
            }
        }
        false
    }

    // --------------------------------------------------------------- keys

    /// Keys for the steps, while nobody types and nothing on the diagram is selected. Returns whether it was one.
    fn step_key(&mut self, key: Key, m: egui::Modifiers) -> bool {
        let Some(flow) = self.architecture.flows.editing.clone().filter(|_| self.shows_flows() && !self.view) else { return false };
        // the field has lost the keyboard by now, but nothing else
        if key == Key::Escape && self.architecture.flows.typing.take().is_some() {
            return true;
        }
        if self.canvas.busy() {
            return false;
        }
        if key == Key::Enter && m.shift && !m.command && !m.alt {
            self.add_suggested();
            return true;
        }
        if !self.ed.selected.is_empty() {
            return false;
        }
        let Some(chosen) = self.architecture.flows.chosen.clone() else { return false };
        if key == Key::Escape {
            self.architecture.flows.chosen = None;
            return true;
        }
        let Chosen::Step(id) = chosen else { return false };
        let up = key == Key::ArrowUp;
        match key {
            _ if self.prefs.keys.find(key, None, m) == Some(Action::Duplicate) => self.duplicate_step(&flow, &id),
            Key::ArrowUp | Key::ArrowDown if m.alt && !m.command && !m.shift => {
                let to = self.session().and_then(|s| flows::beside(&s.model().flows.get(&flow)?.steps, &id, up));
                if let Some(to) = to {
                    self.move_step(&flow, &id, &to);
                }
            }
            Key::ArrowUp | Key::ArrowDown if m.is_none() => {
                let next = self.session().and_then(|s| {
                    let all = flows::all(&s.model().flows.get(&flow)?.steps);
                    let i = all.iter().position(|s| s.id == id)?;
                    all.get(if up { i.checked_sub(1)? } else { i + 1 }).map(|s| s.id.clone())
                });
                if let Some(n) = next {
                    self.architecture.flows.chosen = Some(Chosen::Step(n));
                }
            }
            Key::Delete | Key::Backspace if m.is_none() => self.delete_step(&flow, &id),
            Key::Enter if m.is_none() => self.architecture.flows.wanted = Some(Field::Title(flow, id)),
            _ => return false,
        }
        true
    }

    /// Whether a key was for the flows.
    pub(crate) fn flow_key(&mut self, ctx: &Context, e: &egui::Event) -> bool {
        let egui::Event::Key { key, physical_key, pressed: true, modifiers, .. } = e else {
            // nothing is pasted or cut while a flow is told
            return self.architecture.flows.playing.is_some();
        };
        // an open menu is what Escape closes first
        if self.arch.is_none() || (*key == Key::Escape && egui::Popup::is_any_open(ctx)) {
            return false;
        }
        if self.architecture.flows.playing.is_some() {
            return self.playing_key(*key, *physical_key, *modifiers);
        }
        self.step_key(*key, *modifiers)
    }

    // -------------------------------------------------------------- panel

    /// Keeps up with what else happens: other tabs and diagrams, undo, and what's selected.
    pub(super) fn look_after_flows(&mut self) {
        self.look_after_playing();
        let front = self.arch.as_ref().and_then(|v| v.diagram.clone());
        let there = |f: &Id| self.session().and_then(|s| s.model().flows.get(f)).filter(|f| Some(&f.diagram) == front.as_ref()).cloned();
        let editing = self.architecture.flows.editing.as_ref().and_then(there);
        let selected = self.ed.selected.clone();
        let f = &mut self.architecture.flows;
        if f.playing.is_none() {
            let gone = |c: &Chosen| match (c, &editing) {
                (Chosen::Step(id), Some(f)) => flows::step(&f.steps, id).is_none(),
                (Chosen::Path(id), Some(f)) => flows::path(&f.steps, id).is_none(),
                (_, None) => true,
            };
            if f.chosen.as_ref().is_some_and(gone) {
                f.chosen = None;
            }
            f.editing = editing.map(|f| f.id.clone());
        }
        f.order.retain(|i| selected.contains(i));
        let new: Vec<Id> = selected.into_iter().filter(|i| !f.order.contains(i)).collect();
        f.order.extend(new);
    }

    /// The panel, and what's shown while a flow is told.
    pub(super) fn show_flows(&mut self, ctx: &Context, left: f32, right: f32) {
        if self.shows_flows() && !self.prefs.zen {
            let top = TOP + self.canvas.bar + 12.0;
            let screen = ctx.content_rect();
            // what's at the bottom stays free if it's narrow
            let low = if screen.width() - left - right < 1050.0 { 116.0 } else { 12.0 };
            let height = (screen.height() - top - low - 18.0).max(160.0);
            let area = egui::Area::new(egui::Id::unique("flows")).anchor(Align2::RIGHT_TOP, vec2(-12.0 - right, top)).constrain(true);
            area.show(ctx, |ui| {
                island(ui).inner_margin(8).show(ui, |ui| {
                    ui.set_width(WIDTH - 16.0);
                    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                    self.flows_panel(ui, height);
                });
            });
        }
        if self.architecture.flows.playing.is_some() {
            self.show_playback(ctx, left, right);
        }
    }

    fn flows_panel(&mut self, ui: &mut Ui, height: f32) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let told = self.architecture.flows.playing.as_ref().map(|p| p.player.flow().to_string());
        match told.or(self.architecture.flows.editing.clone()).and_then(|f| m.flows.get(&f).cloned()) {
            Some(f) if self.view => self.read_flow(ui, &m, &f, height),
            Some(f) => self.edit_steps(ui, &m, &f, height),
            None => self.list_flows(ui, &m, height),
        }
    }

    fn close_flows(&mut self, ui: &mut Ui) {
        if icon_button(ui, icons::CLOSE, t("arch.close_flows", "Close flows"), false, true, 26.0, "").clicked() {
            self.open_flows(false);
        }
    }

    fn list_flows(&mut self, ui: &mut Ui, m: &Model, height: f32) {
        let Some(d) = self.diagram() else { return };
        let all = flows_of(m, &d.id);
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("arch.flows", "Flows")).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.close_flows(ui);
                if !self.view && icon_button(ui, icons::PLUS, t("arch.new_flow", "New flow"), false, true, 26.0, "").clicked() {
                    self.new_flow();
                }
            });
        });
        if all.is_empty() {
            ui.label(RichText::new(t("arch.no_flows", "A flow tells what happens on this diagram, one step after the other.")).weak());
            ui.add_space(4.0);
            if !self.view && first_button(ui, t("arch.first_flow", "Tell the first one"), vec2(ui.available_width(), 30.0)).clicked() {
                self.new_flow();
            }
            return;
        }
        egui::ScrollArea::vertical().max_height(height - 40.0).min_scrolled_height(height - 40.0).show(ui, |ui| {
            for (i, f) in all.iter().enumerate() {
                self.flow_row(ui, f, (i, all.len()));
            }
        });
    }

    fn flow_row(&mut self, ui: &mut Ui, f: &Arc<Flow>, (i, count): (usize, usize)) {
        let (r, row) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
        row.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &f.name));
        if row.hovered() || row.has_focus() {
            ui.painter().rect_filled(r, 6.0, ui.visuals().widgets.inactive.bg_fill);
        }
        let ink = ui.visuals().text_color();
        let n = flows::all(&f.steps).len();
        let steps = if n == 1 { t("arch.one_step", "1 step").into() } else { fill("arch.n_steps", "{n} steps", &[("n", &n.to_string())]) };
        let side = ui.painter().layout_no_wrap(steps, FontId::proportional(11.5), ui.visuals().weak_text_color());
        let end = r.right() - 32.0 - side.size().x;
        let name = one_line(ui, &visual(&f.name), 13.0, ink, end - r.left() - 40.0);
        ui.painter().galley(pos2(r.left() + 34.0, r.center().y - name.size().y / 2.0), name, ink);
        ui.painter().galley(pos2(end, r.center().y - side.size().y / 2.0), side, ink);
        let at = |x: f32| Rect::from_center_size(pos2(x, r.center().y), vec2(26.0, 26.0));
        let mut first = ui.new_child(UiBuilder::new().max_rect(at(r.left() + 16.0)));
        let play = fill("arch.play_flow", "Play {name}", &[("name", &f.name)]);
        if icon_button(&mut first, icons::PLAY, &play, false, n > 0, 26.0, "").clicked() {
            return self.play_flow(&f.id, None);
        }
        let mut last = ui.new_child(UiBuilder::new().max_rect(at(r.right() - 15.0)));
        let more = fill("arch.more_of", "More for {name}", &[("name", &f.name)]);
        let b = icon_button(&mut last, icons::MORE, &more, false, true, 26.0, "");
        egui::Popup::menu(&b).show(|ui| {
            ui.set_width(200.0);
            self.flow_entries(ui, f, Some((i, count)));
        });
        if row.clicked() {
            self.edit_flow(&f.id);
        }
    }

    /// What can be done with a flow. `place` is where it is in the list, if it's shown there.
    fn flow_entries(&mut self, ui: &mut Ui, f: &Arc<Flow>, place: Option<(usize, usize)>) {
        if !self.view && let Some((i, count)) = place {
            if item(ui, t("arch.rename", "Rename"), "") {
                self.edit_flow(&f.id);
                self.architecture.flows.wanted = Some(Field::Name(f.id.clone()));
            }
            if i > 0 && item(ui, t("arch.move_up", "Move up"), "") {
                self.move_flow(&f.id, true);
            }
            if i + 1 < count && item(ui, t("arch.move_down", "Move down"), "") {
                self.move_flow(&f.id, false);
            }
        }
        if !self.view && item(ui, t("arch.duplicate", "Duplicate"), "") {
            self.duplicate_flow(&f.id);
        }
        self.told_entries(ui, &f.id);
        self.copy_flow_entries(ui, &f.id);
        if !self.view && danger_item(ui, t("arch.delete_flow", "Delete flow")) {
            self.delete_flow(&f.id);
        }
    }

    /// A flow as text for something else, in each way there is.
    pub(super) fn copy_flow_entries(&mut self, ui: &mut Ui, id: &str) {
        type Write = fn(&Model, &Flow) -> String;
        let all: [(&str, Write); 4] = [
            (t("arch.copy_text", "Copy as text"), flow_text::outline),
            (t("arch.copy_c4_mermaid", "Copy as Mermaid C4Dynamic"), crate::architecture::mermaid_dynamic),
            (t("arch.copy_mermaid", "Copy as Mermaid"), flow_text::mermaid),
            (t("arch.copy_plantuml", "Copy as PlantUML"), flow_text::plantuml),
        ];
        for (label, write) in all {
            if item(ui, label, "") {
                self.settle();
                let text = self.session().and_then(|s| Some(write(s.model(), s.model().flows.get(id)?)));
                if let Some(text) = text {
                    ui.ctx().copy_text(text);
                    self.tell(t("arch.copied", "Copied"));
                }
            }
        }
    }

    /// The steps to read, and to go to while the flow is told.
    fn read_flow(&mut self, ui: &mut Ui, m: &Model, f: &Arc<Flow>, height: f32) {
        let playing = self.architecture.flows.playing.is_some();
        ui.horizontal(|ui| {
            if !playing && icon_button(ui, icons::CHEVRON_BACK, t("arch.all_flows", "All flows"), false, true, 26.0, "").clicked() {
                self.architecture.flows.editing = None;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.close_flows(ui);
                let more = t("arch.more_of_flow", "More for this flow");
                let b = icon_button(ui, icons::MORE, more, false, true, 26.0, "");
                egui::Popup::menu(&b).show(|ui| {
                    ui.set_width(200.0);
                    self.flow_entries(ui, f, None);
                });
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(RichText::new(visual(&f.name)).strong()).truncate());
                });
            });
        });
        let numbers = flows::numbers(&f.steps);
        let at = self.architecture.flows.playing.as_ref().map(|p| p.player.at().to_string());
        let mut go = None;
        egui::ScrollArea::vertical().max_height(height - 40.0).min_scrolled_height(height - 40.0).show(ui, |ui| {
            self.rows_to_read(ui, m, f, &f.steps, &numbers, at.as_deref(), 0.0, &mut go);
        });
        if let Some(id) = go {
            if playing { self.jump_to_step(&id) } else { self.play_flow(&f.id, Some(&id)) }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn rows_to_read(&self, ui: &mut Ui, m: &Model, f: &Flow, steps: &[Step], numbers: &BTreeMap<Id, String>, at: Option<&str>, indent: f32, go: &mut Option<Id>) {
        for s in steps {
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
            let on = at == Some(&s.id);
            if on && self.architecture.flows.playing.as_ref().is_some_and(|p| p.look) {
                ui.scroll_to_rect(r, None);
            }
            self.paint_step(ui, m, f, s, &numbers[&s.id], r.with_min_x(r.left() + indent), on, &resp);
            if resp.clicked() {
                *go = Some(s.id.clone());
            }
            for p in s.paths() {
                self.path_line(ui, &numbers[&p.id], &p.name, indent + 14.0);
                self.rows_to_read(ui, m, f, &p.steps, numbers, at, indent + 28.0, go);
            }
        }
    }

    fn path_line(&self, ui: &mut Ui, number: &str, name: &str, indent: f32) {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
        let ink = ui.visuals().weak_text_color();
        let text = if name.is_empty() { number.to_string() } else { format!("{number}  {}", visual(name)) };
        let g = one_line(ui, &text, 12.0, ink, r.width() - indent - 4.0);
        ui.painter().galley(pos2(r.left() + indent, r.center().y - g.size().y / 2.0), g, ink);
    }

    /// A step on one line: its number, kind and name, and whether something's wrong with it.
    #[allow(clippy::too_many_arguments)]
    fn paint_step(&self, ui: &Ui, m: &Model, f: &Flow, s: &Step, number: &str, r: Rect, on: bool, resp: &egui::Response) {
        let name = step_name(m, s);
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, fill("arch.step_n", "Step {n}: {name}", &[("n", number), ("name", &name)])));
        let v = ui.visuals();
        if on {
            ui.painter().rect_filled(r, 6.0, v.widgets.active.bg_fill);
        } else if resp.hovered() || resp.has_focus() {
            ui.painter().rect_filled(r, 6.0, v.widgets.inactive.bg_fill);
        }
        let mut x = r.left() + 4.0;
        let w = badge_width(ui, number);
        paint_badge(ui.painter(), Rect::from_min_size(pos2(x, r.center().y - 9.0), vec2(w, 18.0)), number, on, v);
        x += w + 5.0;
        icons::paint(ui.painter(), Rect::from_min_size(pos2(x, r.center().y - 7.5), vec2(15.0, 15.0)), step_icon(&s.kind), v.text_color(), 1.2);
        x += 20.0;
        let wrong = flows::trouble(m, f, s).is_some();
        let end = r.right() - if wrong { 24.0 } else { 6.0 };
        let g = one_line(ui, &visual(&name), 13.0, v.text_color(), end - x);
        ui.painter().galley(pos2(x, r.center().y - g.size().y / 2.0), g, v.text_color());
        if wrong {
            paint_warning(ui.painter(), pos2(r.right() - 13.0, r.center().y));
        }
    }

    // ------------------------------------------------------------ editing

    fn edit_steps(&mut self, ui: &mut Ui, m: &Model, f: &Arc<Flow>, height: f32) {
        let top = ui.cursor().top();
        ui.horizontal(|ui| {
            if icon_button(ui, icons::CHEVRON_BACK, t("arch.all_flows", "All flows"), false, true, 26.0, "").clicked() {
                self.settle();
                self.architecture.flows.editing = None;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.close_flows(ui);
                let b = icon_button(ui, icons::MORE, t("arch.more_of_flow", "More for this flow"), false, true, 26.0, "");
                egui::Popup::menu(&b).show(|ui| {
                    ui.set_width(200.0);
                    self.flow_entries(ui, f, None);
                });
                if icon_button(ui, icons::PLAY, t("arch.play", "Play"), false, !f.steps.is_empty(), 26.0, "").clicked() {
                    let at = match &self.architecture.flows.chosen {
                        Some(Chosen::Step(id)) => Some(id.clone()),
                        _ => None,
                    };
                    self.play_flow(&f.id, at.as_deref());
                }
                self.flow_field(ui, Field::Name(f.id.clone()), &f.name, t("arch.flow_name", "Name of the flow"), "", 1);
            });
        });
        let hint = t("arch.flow_about_hint", "What it's about");
        self.flow_field(ui, Field::About(f.id.clone()), &f.description, t("arch.flow_about", "About the flow"), hint, 1);
        self.troubles_line(ui, m, f);
        ui.add_space(2.0);
        let numbers = flows::numbers(&f.steps);
        let left = height - (ui.cursor().top() - top) - self.architecture.flows.below - 8.0;
        let mut slots: Slots = vec![];
        let out = egui::ScrollArea::vertical().max_height(left.max(80.0)).min_scrolled_height(left.max(80.0)).show(ui, |ui| {
            if f.steps.is_empty() {
                ui.label(RichText::new(t("arch.no_steps", "Select something on the diagram and add what happens there, or start with an introduction.")).weak());
            }
            // next to the bar for scrolling
            ui.set_max_width(ui.available_width() - 6.0);
            self.step_rows(ui, m, f, &f.steps, None, &numbers, 0.0, &mut slots);
        });
        self.drop_step(ui, f, slots, out.inner_rect);
        let start = ui.cursor().top();
        ui.separator();
        self.step_buttons(ui, m);
        self.architecture.flows.below = ui.cursor().top() - start;
    }

    /// Says how many steps have to be mended, and leads to the first.
    fn troubles_line(&mut self, ui: &mut Ui, m: &Model, f: &Arc<Flow>) {
        let all: Vec<(Id, Trouble)> = flows::troubles(m, f).into_iter().filter(|x| x.1 != Trouble::Unset).collect();
        let Some((first, _)) = all.first() else { return };
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(18.0, 20.0), Sense::hover());
            paint_warning(ui.painter(), r.center());
            let n = all.len().to_string();
            let text = if all.len() == 1 { t("arch.one_to_mend", "A step has to be mended").into() } else { fill("arch.n_to_mend", "{n} steps have to be mended", &[("n", &n)]) };
            ui.label(RichText::new(text).size(12.5));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button(t("arch.show_it", "Show")).clicked() {
                    self.settle();
                    self.ed.selected.clear();
                    self.architecture.flows.chosen = Some(Chosen::Step(first.clone()));
                }
            });
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn step_rows(&mut self, ui: &mut Ui, m: &Model, f: &Arc<Flow>, steps: &[Step], path: Option<&Id>, numbers: &BTreeMap<Id, String>, indent: f32, slots: &mut Slots) {
        for s in steps {
            slots.push((pos2(ui.cursor().left() + indent, ui.cursor().top() - 2.0), Place::Before(s.id.clone())));
            self.step_row(ui, m, f, s, &numbers[&s.id], indent);
            let count = s.paths().len();
            for (i, p) in s.paths().iter().enumerate() {
                self.path_row(ui, f, p, &numbers[&p.id], indent + 14.0, (i, count));
                if p.steps.is_empty() {
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::hover());
                    let ink = ui.visuals().weak_text_color();
                    let font = FontId::proportional(12.0);
                    ui.painter().text(r.left_center() + vec2(indent + 34.0, 0.0), Align2::LEFT_CENTER, t("arch.empty_path", "Nothing on this path yet"), font, ink);
                }
                self.step_rows(ui, m, f, &p.steps, Some(&p.id), numbers, indent + 28.0, slots);
            }
            if s.has_paths() {
                ui.horizontal(|ui| {
                    ui.add_space(indent + 14.0);
                    let b = egui::Button::new(RichText::new(t("arch.add_path", "Add path")).size(12.0)).frame(false);
                    if ui.add(b).clicked()
                        && let Some(id) = self.change_steps("Add path", &f.id, |_, steps| flows::add_path(steps, &s.id))
                    {
                        self.architecture.flows.chosen = Some(Chosen::Path(id.clone()));
                        self.architecture.flows.wanted = Some(Field::Path(f.id.clone(), id));
                    }
                });
            }
        }
        slots.push((pos2(ui.cursor().left() + indent, ui.cursor().top() - 2.0), Place::End(path.cloned())));
    }

    fn step_row(&mut self, ui: &mut Ui, m: &Model, f: &Arc<Flow>, s: &Step, number: &str, indent: f32) {
        let on = self.architecture.flows.chosen == Some(Chosen::Step(s.id.clone()));
        let (all, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
        let grip = Rect::from_min_size(pos2(all.left() + indent, all.top()), vec2(13.0, ROW));
        let r = all.with_min_x(grip.right());
        let id = egui::Id::unique(("step", &s.id));
        // next to the title only what's in front of it can be dragged
        let hot = if on { r.with_max_x(r.left() + badge_width(ui, number) + 28.0) } else { r };
        let resp = ui.interact(hot, id, Sense::click_and_drag());
        self.paint_step(ui, m, f, s, number, r, on, &resp);
        let hold = ui.interact(grip, id.with("grip"), Sense::drag());
        hold.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, fill("arch.move_step_n", "Move step {n}", &[("n", number)])));
        let ink = ui.visuals().weak_text_color();
        icons::paint(ui.painter(), Rect::from_center_size(grip.center(), vec2(13.0, 13.0)), GRIP, ink, 1.0);
        if hold.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
        if resp.drag_started() || hold.drag_started() {
            self.settle();
            self.architecture.flows.dragged = Some(s.id.clone());
        } else if resp.clicked() {
            self.settle();
            self.ed.selected.clear();
            self.architecture.flows.chosen = Some(Chosen::Step(s.id.clone()));
        }
        if !on {
            return;
        }
        if self.architecture.flows.wanted == Some(Field::Title(f.id.clone(), s.id.clone())) {
            ui.scroll_to_rect(all.expand2(vec2(0.0, 60.0)), None);
        }
        let mut inside = ui.new_child(UiBuilder::new().max_rect(r.with_min_x(hot.right()).shrink2(vec2(2.0, 2.0))));
        let kind = StepKind::clone(&s.kind);
        let hint = visual(&step_name(m, &Step { title: String::new(), ..Step::new(kind) }));
        let entered = self.flow_field(&mut inside, Field::Title(f.id.clone(), s.id.clone()), &s.title, t("arch.title", "Title"), &hint, 1);
        if entered {
            return self.add_suggested();
        }
        ui.horizontal(|ui| {
            ui.add_space(indent + 18.0);
            ui.vertical(|ui| self.step_details(ui, m, f, s));
        });
        ui.add_space(4.0);
    }

    /// What there is to change about the chosen step, below its line.
    fn step_details(&mut self, ui: &mut Ui, m: &Model, f: &Arc<Flow>, s: &Step) {
        if let Some(x) = flows::trouble(m, f, s) {
            if x == Trouble::Unset {
                ui.label(RichText::new(trouble_text(&s.kind, x)).size(12.0).weak());
            } else {
                ui.colored_label(bad(ui), RichText::new(trouble_text(&s.kind, x)).size(12.0));
            }
        }
        self.pick_target(ui, m, f, s);
        let hint = t("arch.details", "Details");
        // a long one scrolls by itself, so that the other steps stay near
        egui::ScrollArea::vertical().id_salt(("detail", &s.id)).max_height(150.0).min_scrolled_height(120.0).show(ui, |ui| {
            self.flow_field(ui, Field::Detail(f.id.clone(), s.id.clone()), &s.detail, hint, hint, 2);
        });
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 1.0;
            self.change_type(ui, f, s);
            for (up, icon, label) in [(true, icons::UP, t("arch.step_up", "Move step up")), (false, icons::DOWN, t("arch.step_down", "Move step down"))] {
                let to = flows::beside(&f.steps, &s.id, up);
                if icon_button(ui, icon, label, false, to.is_some(), 25.0, "").clicked()
                    && let Some(to) = to
                {
                    self.move_step(&f.id, &s.id, &to);
                }
            }
            if icon_button(ui, icons::DUPLICATE, t("arch.duplicate_step", "Duplicate step"), false, true, 25.0, "").clicked() {
                self.duplicate_step(&f.id, &s.id);
            }
            if s.has_paths() {
                let parallel = matches!(s.kind, StepKind::Parallel { .. });
                let (icon, label) = match parallel {
                    true => (CHOICE, t("arch.make_choice", "Only one path is taken")),
                    false => (PARALLEL, t("arch.make_parallel", "All paths are taken at once")),
                };
                if icon_button(ui, icon, label, false, true, 25.0, "").clicked() {
                    self.change_steps("Change kind of paths", &f.id, |_, steps| flows::set_parallel(steps, &s.id, !parallel).then_some(()));
                }
            } else {
                let all = [(false, CHOICE, t("arch.split_choice", "Add alternatives to this step")), (true, PARALLEL, t("arch.split_parallel", "Add something at the same time"))];
                for (parallel, icon, label) in all {
                    if icon_button(ui, icon, label, false, true, 25.0, "").clicked() {
                        let word = if parallel { "Add parallel path" } else { "Add alternative" };
                        match self.change_steps(word, &f.id, |_, steps| flows::split(steps, &s.id, parallel)) {
                            Some(id) => self.architecture.flows.chosen = Some(Chosen::Step(id)),
                            None => self.tell(t("arch.too_deep", "Paths can't be inside each other any deeper")),
                        }
                    }
                }
            }
            if icon_button(ui, icons::DELETE, t("arch.delete_step", "Delete step"), false, true, 25.0, "").clicked() {
                self.delete_step(&f.id, &s.id);
            }
        });
    }

    /// Makes another kind of step of one without paths. The title and details stay.
    fn change_type(&mut self, ui: &mut Ui, f: &Arc<Flow>, s: &Step) {
        if s.has_paths() {
            return;
        }
        let label = t("arch.step_type", "Type of step");
        let b = icon_button(ui, step_icon(&s.kind), label, false, true, 25.0, "");
        egui::Popup::menu(&b).show(|ui| {
            ui.set_width(170.0);
            for k in kinds().into_iter().filter(|k| !Step::new(k.clone()).has_paths()) {
                let same = std::mem::discriminant(&k) == std::mem::discriminant(&s.kind);
                if item(ui, step_word(&k), "") && !same {
                    self.change_step_kind("Change type of step", &f.id, &s.id, k);
                }
            }
        });
    }

    /// What the step is about, to be chosen from what fits.
    fn pick_target(&mut self, ui: &mut Ui, m: &Model, f: &Arc<Flow>, s: &Step) {
        let Some(d) = m.diagrams.get(&f.diagram) else { return };
        let salt = format!("target {}", s.id);
        match &s.kind {
            StepKind::Process { object } => {
                let all = d.placements.values().filter_map(|p| m.objects.get(&p.object)).map(|o| (o.id.clone(), parent_name(m, o))).collect();
                let label = t("arch.happens_in", "Happens in");
                if let Some(Picked::One(o)) = search_pick(ui, &salt, label, object.as_ref(), t("arch.choose", "Choose…"), all, false) {
                    self.change_step_kind("Choose object of step", &f.id, &s.id, StepKind::Process { object: Some(o) });
                }
                if let Some(o) = object.as_ref().filter(|_| flows::trouble(m, f, s) == Some(Trouble::NotHere))
                    && ui.button(t("arch.put_back", "Put it back on the diagram")).clicked()
                {
                    let at = self.canvas.view_center();
                    self.place_object(o, at);
                    self.ed.selected.clear();
                }
            }
            StepKind::Message { connection, from, to, response } => {
                let word = |e: &crate::architecture::EdgeView| (e.id.clone(), connection_name(m, &e.connection));
                let between = |e: &&crate::architecture::EdgeView| {
                    let ends = flows::ends(d, &e.id);
                    // those between the two that were selected, if that's all that's known
                    let known = connection.is_none() && from.is_some() && to.is_some();
                    let fits = ends.is_some_and(|(a, b)| (Some(&a), Some(&b)) == (from.as_ref(), to.as_ref()) || (Some(&b), Some(&a)) == (from.as_ref(), to.as_ref()));
                    !known || fits
                };
                let mut all: Vec<(Id, String)> = d.edges.values().filter(between).map(word).collect();
                if all.is_empty() {
                    all = d.edges.values().map(word).collect();
                }
                let now = connection.as_ref().and_then(|c| d.edges.values().find(|e| e.connection == *c)).map(|e| e.id.clone());
                let label = t("arch.goes_along", "Goes along");
                if let Some(Picked::One(e)) = search_pick(ui, &salt, label, now.as_ref(), t("arch.choose", "Choose…"), all, false)
                    && let Some(k) = flows::message(m, d, &e, from.as_deref())
                {
                    self.change_step_kind("Choose connection of step", &f.id, &s.id, k);
                }
                let gone = connection.as_ref().filter(|_| flows::trouble(m, f, s) == Some(Trouble::NotHere)).and_then(|c| m.connections.get(c));
                let place = |o: &Id| d.placements.values().find(|p| p.object == *o).map(|p| p.id.clone());
                if let Some((c, (from, to))) = gone.and_then(|c| Some((c, place(&c.from).zip(place(&c.to))?)))
                    && ui.button(t("arch.put_back", "Put it back on the diagram")).clicked()
                {
                    let edge = crate::architecture::EdgeView { id: new_id(), connection: c.id.clone(), from, to, route: self.new_line(), ..Default::default() };
                    self.carry_out(&format!("Show {}", c.name), vec![Command::Show { diagram: d.id.clone(), edge }]);
                }
                let who = about(m, &s.kind);
                if !who.is_empty() {
                    ui.add(egui::Label::new(RichText::new(who).size(12.0).weak()).truncate());
                }
                let mut answer = *response;
                let tip = t("arch.response_about", "It goes the other way, against the connection. The connection stays as it is.");
                if ui.checkbox(&mut answer, t("arch.is_response", "It's a response")).on_hover_text(tip).changed() {
                    let mut k = s.kind.clone();
                    flows::turn_around(&mut k);
                    self.change_step_kind(if answer { "Make a response" } else { "Make a message" }, &f.id, &s.id, k);
                }
            }
            StepKind::Subflow { flow } => {
                let name = |f: &Arc<Flow>| format!("{} ({})", f.name, m.name_of(Kind::Diagram, &f.diagram));
                let all = m.flows.values().filter(|o| o.id != f.id).map(|f| (f.id.clone(), name(f))).collect();
                let label = t("arch.leads_where", "Leads to");
                if let Some(Picked::One(to)) = search_pick(ui, &salt, label, flow.as_ref(), t("arch.choose", "Choose…"), all, false) {
                    self.change_step_kind("Choose flow of step", &f.id, &s.id, StepKind::Subflow { flow: Some(to) });
                }
            }
            _ => {}
        }
    }

    fn path_row(&mut self, ui: &mut Ui, f: &Arc<Flow>, p: &crate::architecture::Path, number: &str, indent: f32, (i, count): (usize, usize)) {
        let on = self.architecture.flows.chosen == Some(Chosen::Path(p.id.clone()));
        let (all, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
        let r = all.with_min_x(all.left() + indent);
        let ink = ui.visuals().text_color();
        let n = ui.painter().layout_no_wrap(number.into(), FontId::proportional(12.0), accent(ui.visuals().dark_mode));
        let start = r.left() + 5.0 + n.size().x + 6.0;
        if on {
            ui.painter().rect_filled(r, 6.0, ui.visuals().widgets.active.bg_fill);
        }
        ui.painter().galley(pos2(r.left() + 5.0, r.center().y - n.size().y / 2.0), n, ink);
        let inner = Rect::from_min_max(pos2(start, r.top()), pos2(r.right() - 28.0, r.bottom()));
        if on {
            let mut inside = ui.new_child(UiBuilder::new().max_rect(inner.shrink2(vec2(0.0, 1.0))));
            let hint = t("arch.path_hint", "When this path is taken");
            self.flow_field(&mut inside, Field::Path(f.id.clone(), p.id.clone()), &p.name, t("arch.path_name", "Name of the path"), hint, 1);
        } else {
            let resp = ui.interact(r.with_max_x(inner.right()), egui::Id::unique(("path", &p.id)), Sense::click());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, fill("arch.path_n", "Path {n}: {name}", &[("n", number), ("name", &p.name)])));
            if resp.hovered() || resp.has_focus() {
                ui.painter().rect_filled(inner, 6.0, ui.visuals().widgets.inactive.bg_fill);
            }
            let (text, ink) = match p.name.is_empty() {
                true => (t("arch.unnamed_path", "Path without a name").to_string(), ui.visuals().weak_text_color()),
                false => (visual(&p.name), ink),
            };
            let g = one_line(ui, &text, 12.5, ink, inner.width() - 4.0);
            ui.painter().galley(pos2(start, r.center().y - g.size().y / 2.0), g, ink);
            if resp.clicked() {
                self.settle();
                self.ed.selected.clear();
                self.architecture.flows.chosen = Some(Chosen::Path(p.id.clone()));
                self.architecture.flows.wanted = Some(Field::Path(f.id.clone(), p.id.clone()));
            }
        }
        let mut last = ui.new_child(UiBuilder::new().max_rect(Rect::from_center_size(pos2(r.right() - 13.0, r.center().y), vec2(24.0, 24.0))));
        let b = icon_button(&mut last, icons::MORE, &fill("arch.more_of_path", "More for path {n}", &[("n", number)]), false, true, 24.0, "");
        egui::Popup::menu(&b).show(|ui| {
            ui.set_width(180.0);
            if i > 0 && item(ui, t("arch.move_up", "Move up"), "") {
                self.change_steps("Move path", &f.id, |_, s| flows::move_path(s, &p.id, true).then_some(()));
            }
            if i + 1 < count && item(ui, t("arch.move_down", "Move down"), "") {
                self.change_steps("Move path", &f.id, |_, s| flows::move_path(s, &p.id, false).then_some(()));
            }
            if item(ui, t("arch.duplicate", "Duplicate"), "")
                && let Some(new) = self.change_steps("Duplicate path", &f.id, |m, s| flows::duplicate_path(m, s, &p.id))
            {
                self.architecture.flows.chosen = Some(Chosen::Path(new));
            }
            if danger_item(ui, t("arch.delete_path", "Delete path")) {
                self.change_steps("Delete path", &f.id, |_, s| flows::remove_path(s, &p.id));
            }
        });
    }

    /// Shows where the dragged step would go, and has it go there once it's let go.
    fn drop_step(&mut self, ui: &mut Ui, f: &Arc<Flow>, slots: Slots, seen: Rect) {
        let Some(id) = self.architecture.flows.dragged.clone() else { return };
        let Some(p) = ui.input(|i| i.pointer.latest_pos()) else { return };
        // near its ends the list moves along
        let edge = if p.y < seen.top() + 16.0 { 6.0 } else if p.y > seen.bottom() - 16.0 { -6.0 } else { 0.0 };
        if edge != 0.0 {
            ui.scroll_with_delta(vec2(0.0, edge));
            ui.ctx().request_repaint();
        }
        // several ends can be at the same height, so how far it's to the right counts a little
        let far = |s: &(Pos2, Place)| (s.0.y - p.y).abs() + (s.0.x + 20.0 - p.x).abs() * 0.12;
        let inside = |s: &&(Pos2, Place)| seen.expand(6.0).y_range().contains(s.0.y);
        let to = slots.iter().filter(inside).min_by(|a, b| far(a).total_cmp(&far(b))).filter(|_| seen.expand(30.0).contains(p));
        if let Some((at, _)) = to {
            let line = egui::Stroke::new(2.0, accent(ui.visuals().dark_mode));
            ui.painter().hline(at.x..=seen.right() - 4.0, at.y, line);
            ui.painter().circle_filled(*at, 3.0, line.color);
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        }
        if ui.input(|i| i.pointer.any_released() || !i.pointer.any_down()) {
            self.architecture.flows.dragged = None;
            if let Some((_, place)) = to {
                self.move_step(&f.id, &id, place);
            }
        }
    }

    /// What can be added: first what the selection suggests, then all kinds.
    fn step_buttons(&mut self, ui: &mut Ui, m: &Model) {
        let wide = ui.available_width();
        let keys = "Shift+Enter";
        match self.suggested_step() {
            Suggestion::One(k) => {
                let what = visual(&step_name(m, &Step::new(k.clone())));
                let label = fill("arch.add_this", "Add “{what}”", &[("what", &what)]);
                let shown = one_line(ui, &label, 13.0, Color32::BLACK, wide - 24.0);
                let text: String = shown.rows.iter().map(|r| r.text()).collect();
                let b = first_button(ui, &text, vec2(wide, 28.0));
                b.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
                if b.on_hover_text(format!("{label} - {keys}")).clicked() {
                    self.add_step(k);
                }
            }
            Suggestion::Which(all) => {
                ui.label(RichText::new(t("arch.which_connection", "Which connection does it go along?")).size(12.5).strong());
                for (edge, k) in all {
                    let connection = self.diagram().and_then(|d| Some(d.edges.get(&edge)?.connection.clone())).unwrap_or_default();
                    let word = step_word(&k);
                    let name = connection_name(m, &connection);
                    let b = egui::Button::new(RichText::new(visual(&name)).size(12.5)).truncate().right_text(RichText::new(word).size(11.0).weak());
                    let b = ui.add_sized(vec2(wide, 26.0), b);
                    b.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{word}: {name}")));
                    if b.clicked() {
                        self.add_step(k);
                    }
                }
            }
            _ => {}
        }
        ui.label(RichText::new(t("arch.add_a_step", "Add a step")).size(12.0).weak());
        egui::Grid::new("kinds of steps").num_columns(2).spacing(vec2(4.0, 2.0)).show(ui, |ui| {
            for (i, k) in kinds().into_iter().enumerate() {
                let (r, resp) = ui.allocate_exact_size(vec2((wide - 4.0) / 2.0, 26.0), Sense::click());
                let word = step_word(&k);
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, word));
                let v = ui.visuals();
                if resp.hovered() || resp.has_focus() {
                    ui.painter().rect_filled(r, 6.0, v.widgets.inactive.bg_fill);
                }
                icons::paint(ui.painter(), Rect::from_center_size(r.left_center() + vec2(14.0, 0.0), vec2(16.0, 16.0)), step_icon(&k), v.text_color(), 1.2);
                ui.painter().text(r.left_center() + vec2(28.0, 0.0), Align2::LEFT_CENTER, word, FontId::proportional(13.0), v.text_color());
                if resp.clicked() {
                    self.add_kind(k);
                }
                if i % 2 == 1 {
                    ui.end_row();
                }
            }
        });
    }
}

fn paint_warning(p: &egui::Painter, at: Pos2) {
    p.circle_filled(at, 7.5, BAD);
    p.text(at, Align2::CENTER_CENTER, "!", FontId::proportional(11.5), Color32::WHITE);
}
