//! The little window where something for a diagram is chosen: an object or a connection that's there already, or a
//! new one. Until then nothing is made, so there's nothing left if it's given up.

use super::{Carried, fields, kinds_for, parent_for};
use crate::app::App;
use crate::architecture::view::{self, Wish};
use crate::architecture::{
    Command, Connection, Diagram, EdgeView, Id, Kind, Level, Model, Object, ObjectKind, Placement, Record, draw_lines, frame_at, instance_of, known_word, plain_name, room_in, tried,
};
use crate::geom::*;
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::{new_id, now_ms};
use crate::ui::{bad, accent, island};
use egui::{Color32, Context, FontId, Key, Modifiers, Rect, RichText, Sense, Ui, pos2, vec2};
use serde_json::json;
use std::sync::Arc;

/// An end of a line: an object on the diagram, or one that the commands of the [`Goal`] put there.
#[derive(Clone, Debug, PartialEq)]
pub struct End {
    pub placement: Id,
    pub object: Id,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Goal {
    /// An object to put there.
    Object { at: Pt },
    /// The object at the other end of a line, which goes to `from` if `to_it`.
    Other { from: End, at: Pt, to_it: bool },
    /// The connection that a line stands for. `first` has to be done before it can be there.
    Connection { from: End, to: End, first: Vec<Command>, instead_of: Option<Id> },
}

/// Where the objects are that are on offer. What's new isn't any of these.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum From {
    /// On this diagram already.
    Here,
    /// Right in what the diagram is about.
    Inside,
    OtherDomains,
}

impl From {
    fn has(self, m: &Model, d: &Diagram, o: &Object, there: bool) -> bool {
        match self {
            From::Here => there,
            From::Inside => o.parent.as_ref() == Some(&d.scope),
            From::OtherDomains => m.objects.get(&d.scope).is_some_and(|s| s.domain != o.domain),
        }
    }
}

pub struct Chooser {
    pub goal: Goal,
    /// Only this kind, and what's new is of it.
    kind: Option<ObjectKind>,
    from: Option<From>,
    external: bool,
    pub text: String,
    at: usize,
    fresh: bool,
    problem: Option<String>,
}

impl Chooser {
    pub fn new(goal: Goal, kind: Option<ObjectKind>) -> Self {
        Chooser { goal, kind, from: None, external: false, text: String::new(), at: 0, fresh: true, problem: None }
    }
}

/// How well a name fits what's looked for. Lower is better.
pub(super) fn rank(name: &str, wanted: &str) -> Option<usize> {
    let at = name.find(wanted)?;
    Some(if name == wanted { 0 } else if at == 0 { 1 } else { 2 })
}

/// Where an object goes on a diagram, with its middle there.
pub(crate) fn placement(d: &Diagram, o: &Object, at: Pt) -> Placement {
    let [width, height] = view::first_size(o.kind);
    // a group goes behind the others, and so does a node
    let z = d.placements.values().map(|p| p.z);
    let z = if matches!(o.kind, ObjectKind::Group | ObjectKind::Node) { z.fold(0.0, f64::min) - 1.0 } else { z.fold(-1.0, f64::max) + 1.0 };
    Placement { id: new_id(), object: o.id.clone(), x: (at[0] - width / 2.0).round(), y: (at[1] - height / 2.0).round(), width, height, z, ..Default::default() }
}

/// The place nearest to this one where nothing is yet.
fn free_place(d: &Diagram, near: Pt) -> Pt {
    let [w, h] = view::SIZE;
    let taken = |c: Pt| {
        d.placements.values().any(|p| {
            c[0] - w / 2.0 < p.x + p.width + 30.0 && c[0] + w / 2.0 + 30.0 > p.x && c[1] - h / 2.0 < p.y + p.height + 30.0 && c[1] + h / 2.0 + 30.0 > p.y
        })
    };
    let mut all: Vec<(i32, i32)> = (-8..=8).flat_map(|x| (-8..=8).map(move |y| (x, y))).collect();
    all.sort_by_key(|(x, y)| (x * x * 3 + y * y * 2, *y < 0, *x < 0));
    let place = |(x, y): (i32, i32)| [near[0] + x as f64 * (w + 60.0), near[1] + y as f64 * (h + 60.0)];
    all.into_iter().map(place).find(|c| !taken(*c)).unwrap_or(near)
}

/// What can be put on a diagram and fits the text, the best first. With each, whether it's there already.
pub(crate) fn matches(m: &Model, d: &Diagram, wanted: &str, kind: Option<ObjectKind>) -> Vec<(Arc<Object>, bool)> {
    let wanted = plain_name(wanted);
    let above: Vec<Id> = m.above(&d.scope).iter().map(|o| o.id.clone()).collect();
    let fits = |o: &&Arc<Object>| {
        d.level.shows(o.kind)
            && d.environment.as_ref().is_none_or(|e| o.domain == *e)
            && o.id != d.scope
            && !above.contains(&o.id)
            && kind.is_none_or(|k| k == o.kind)
    };
    let mut l: Vec<_> = m
        .objects
        .values()
        .filter(fits)
        .filter_map(|o| {
            let there = d.placements.values().any(|p| p.object == o.id);
            let own = o.parent.as_ref() == Some(&d.scope);
            Some(((rank(&plain_name(&o.name), &wanted)?, there, !own, plain_name(&o.name), o.id.clone()), o.clone(), there))
        })
        .collect();
    l.sort_by(|a, b| a.0.cmp(&b.0));
    l.into_iter().map(|(_, o, there)| (o, there)).collect()
}

/// What can be chosen, one below the other.
enum Row {
    Object(Arc<Object>, bool),
    NewObject(ObjectKind),
    /// Something that isn't on a node here yet.
    NewInstance(Arc<Object>),
    /// Whether it goes the other way, and the line that shows it here already.
    Connection(Arc<Connection>, bool, Option<Id>),
    NewConnection,
    /// Has the connection whose line was moved go there, on all diagrams.
    Retarget(Id, crate::architecture::Plan),
}

impl App {
    /// The window for a line that was drawn.
    pub(super) fn chooser_for(&self, w: Wish) -> Option<Chooser> {
        let d = self.diagram()?;
        let end = |id: &str| Some(End { placement: id.into(), object: d.placements.get(id)?.object.clone() });
        Some(match w {
            Wish::ConnectNew { from, at, to_it } => Chooser::new(Goal::Other { from: end(&from)?, at, to_it }, None),
            Wish::Connect { from, to, instead_of } => {
                let mut c = Chooser::new(Goal::Connection { from: end(&from)?, to: end(&to)?, first: vec![], instead_of: None }, None);
                if let (Some(e), Goal::Connection { instead_of: i, .. }) = (instead_of, &mut c.goal) {
                    let connection = &d.edges.get(&e)?.connection;
                    c.text = self.session()?.model().connections.get(connection)?.name.clone();
                    *i = Some(e);
                }
                c
            }
        })
    }

    /// Asks for an object of a kind, or of any, to put on the diagram. Without a place it goes where there's room.
    pub fn ask_object(&mut self, kind: Option<ObjectKind>, at: Option<Pt>) {
        self.settle();
        let Some(d) = self.diagram() else { return };
        if self.view {
            return;
        }
        let at = at.unwrap_or_else(|| free_place(&d, self.canvas.view_center()));
        self.tool = crate::app::Tool::Select;
        self.architecture.chooser = Some(Chooser::new(Goal::Object { at }, kind));
    }

    /// The same for a kind, unless it belongs on another diagram.
    pub fn ask_kind(&mut self, kind: ObjectKind) {
        match self.diagram() {
            Some(d) if kinds_for(d.level).contains(&kind) => self.ask_object(Some(kind), None),
            Some(d) => self.tell(wrong_place(&d, kind)),
            None => self.tell_nowhere(),
        }
    }

    /// Asks what the selected object is to be connected to.
    pub fn ask_other_end(&mut self) {
        self.ask_other_end_at(None);
    }

    /// The same, with a place for something new.
    pub(super) fn ask_other_end_at(&mut self, at: Option<Pt>) {
        self.settle();
        let (Some(d), Some(crate::architecture::view::Part::Node { placement, object })) = (self.diagram(), self.selected_part()) else {
            return self.tell(t("arch.select_first", "Select an object first"));
        };
        if !self.view {
            let at = at.map_or_else(|| free_place(&d, self.canvas.view_center()), |p| free_place(&d, p));
            self.architecture.chooser = Some(Chooser::new(Goal::Other { from: End { placement, object }, at, to_it: false }, None));
        }
    }

    /// Puts what was dragged onto the canvas there.
    pub(super) fn put_down(&mut self, what: Carried, at: Pt) {
        match what {
            Carried::Kind(k) => self.ask_object(Some(k), Some(at)),
            Carried::Object(id) => {
                let (Some(o), Some(d)) = (self.session().and_then(|s| s.model().objects.get(&id).cloned()), self.diagram()) else { return };
                // something of the model that's let go over a node runs there from then on
                if d.level == Level::Deployment && o.kind.runs() {
                    return self.place_instance(&d, &o, at);
                }
                if d.scope == id || !d.level.shows(o.kind) {
                    return self.tell(wrong_place(&d, o.kind));
                }
                if d.environment.as_ref().is_some_and(|e| *e != o.domain) {
                    return self.tell(t("arch.other_environment", "That's in another environment than this diagram shows"));
                }
                self.place_object(&id, at)
            }
        }
    }

    /// The node that something new goes on: the one at that place, or that's selected, or the only one on the diagram.
    fn node_for(&self, d: &Diagram, at: Pt) -> Option<Id> {
        let m = self.session()?.model();
        let is_node = |id: &Id| m.objects.get(id).is_some_and(|o| o.kind == ObjectKind::Node);
        let selected = self.selected_object().and_then(|o| if o.kind == ObjectKind::Node { Some(o.id.clone()) } else { o.parent.clone().filter(is_node) });
        let on: Vec<Id> = d.placements.values().map(|p| p.object.clone()).filter(is_node).collect();
        frame_at(m, d, at).filter(is_node).or(selected.filter(|s| on.contains(s))).or_else(|| super::c4::only(&on))
    }

    /// Has something run on the node there, with the lines to what it's connected with.
    fn place_instance(&mut self, d: &Diagram, of: &Object, at: Pt) {
        match self.instance_commands(d, of, at) {
            Err(e) => self.tell(e),
            Ok((commands, new)) => {
                if self.carry_out(&format!("Run {}", of.name), commands) {
                    self.point_out(&new);
                }
            }
        }
    }

    /// What's to be done for that, with the placement that it makes.
    fn instance_commands(&self, d: &Diagram, of: &Object, at: Pt) -> Result<(Vec<Command>, Id), String> {
        let gone = || t("arch.needs_node", "That runs on a node. Add one first, and put it there").to_string();
        let m = self.session().map(|s| s.model()).ok_or_else(gone)?;
        let node = self.node_for(d, at).ok_or_else(gone)?;
        let o = instance_of(m, &of.id, &node, new_id()).ok_or_else(gone)?;
        let mut p = placement(d, &o, at);
        // if it wasn't dropped there, or something is there already, it goes next to what's on the node
        let taken = |o: &Placement| m.objects.get(&o.object).is_some_and(|x| x.kind != ObjectKind::Node) && (o.x - p.x).abs() < o.width.max(p.width) && (o.y - p.y).abs() < o.height.max(p.height);
        if (frame_at(m, d, at).as_ref() != Some(&node) || d.placements.values().any(taken))
            && let Some(c) = room_in(m, d, &node, [p.width, p.height])
        {
            (p.x, p.y) = ((c[0] - p.width / 2.0).round(), (c[1] - p.height / 2.0).round());
        }
        let new = p.id.clone();
        let mut commands = vec![Command::Put { record: Record::Object(Arc::new(o)) }, Command::Place { diagram: d.id.clone(), placement: p }];
        if let Ok(after) = tried(m, &commands, now_ms())
            && let Some(x) = after.diagrams.get(&d.id)
        {
            let own = |c: &Command| matches!(c, Command::Show { edge, .. } if edge.from == new || edge.to == new);
            commands.extend(draw_lines(&after, x, &|_| true, &mut new_id).into_iter().filter(own));
        }
        Ok((commands, new))
    }

    fn rows(&self, c: &Chooser, d: &Diagram) -> Vec<Row> {
        let Some(s) = self.session() else { return vec![] };
        let m = s.model();
        let Goal::Connection { from, to, instead_of, .. } = &c.goal else {
            let not = if let Goal::Other { from, .. } = &c.goal { Some(&from.object) } else { None };
            let mut l: Vec<Row> = matches(m, d, &c.text, c.kind)
                .into_iter()
                .filter(|(o, _)| Some(&o.id) != not && (not.is_none() || o.kind != ObjectKind::Group))
                .filter(|(o, there)| c.from.is_none_or(|f| f.has(m, d, o, *there)))
                .map(|(o, there)| Row::Object(o, there))
                .collect();
            if d.level == Level::Deployment && matches!(c.goal, Goal::Object { .. }) && matches!(c.kind, None | Some(ObjectKind::Instance)) {
                l.extend(can_run(m, d, &c.text).into_iter().map(Row::NewInstance));
            }
            if !c.text.trim().is_empty() && c.kind != Some(ObjectKind::Instance) {
                // a word people use for one of the kinds tells which is meant
                let said = known_word(&c.text).map(|k| if d.level == Level::Deployment && k == ObjectKind::Group { ObjectKind::Node } else { k });
                let said = said.filter(|k| kinds_for(d.level).contains(k));
                l.push(Row::NewObject(c.kind.or(said).unwrap_or(super::c4::usual_kind(d.level))));
            }
            return l;
        };
        let wanted = plain_name(&c.text);
        let mut l: Vec<Row> = vec![];
        let moved = instead_of.as_ref().and_then(|e| m.connections.get(&d.edges.get(e)?.connection));
        if let Some(k) = moved.filter(|k| plain_name(&k.name) == wanted) {
            l.push(Row::Retarget(k.id.clone(), crate::architecture::retarget(m, &k.id, &from.object, &to.object, now_ms())));
        }
        for id in s.graph().outgoing(&from.object).iter().chain(s.graph().incoming(&from.object)) {
            let k = &m.connections[id];
            let (straight, back) = (k.from == from.object && k.to == to.object, k.from == to.object && k.to == from.object);
            let shown = d.edges.values().find(|e| e.connection == *id).map(|e| e.id.clone());
            // renaming what the moved line had is no search
            let fits = instead_of.is_some() || rank(&plain_name(&k.name), &wanted).is_some();
            if (straight || back) && fits && (shown.is_none() || shown != *instead_of) {
                l.push(Row::Connection(k.clone(), back, shown));
            }
        }
        l.push(Row::NewConnection);
        l
    }

    /// Shows it at what it's for.
    pub(super) fn show_chooser(&mut self, ctx: &Context) {
        let Some(mut c) = self.architecture.chooser.take() else { return };
        let (Some(d), None) = (self.diagram(), &self.dialog) else { return };
        let middle = |e: &End, first: &[Command]| {
            let new = first.iter().find_map(|c| match c {
                Command::Place { placement, .. } if placement.id == e.placement => Some(placement),
                _ => None,
            });
            d.placements.get(&e.placement).or(new).map_or(self.canvas.view_center(), |p| [p.x + p.width / 2.0, p.y + p.height / 2.0])
        };
        let (at, line) = match &c.goal {
            Goal::Object { at } => (*at, None),
            Goal::Other { from, at, .. } => (*at, Some((middle(from, &[]), *at))),
            Goal::Connection { from, to, first, .. } => {
                let (a, b) = (middle(from, first), middle(to, first));
                (mul(add(a, b), 0.5), Some((a, b)))
            }
        };
        let color = accent(ctx.global_style().visuals.dark_mode);
        let below = ctx.layer_painter(egui::LayerId::new(egui::Order::Background, egui::Id::unique("chooser line")));
        if let Some((a, b)) = line {
            let ends = [self.canvas.to_screen(a), self.canvas.to_screen(b)];
            below.extend(egui::Shape::dashed_line(&ends, egui::Stroke::new(2.0, color), 7.0, 5.0));
        } else {
            let r = Rect::from_center_size(self.canvas.to_screen(at), vec2(12.0, 12.0));
            icons::paint(&below, r, icons::PLUS, color, 2.0);
        }
        let place = self.canvas.to_screen(at) + vec2(14.0, 14.0);
        let mut done = false;
        let shown = egui::Area::new(egui::Id::unique("chooser"))
            .order(egui::Order::Foreground)
            .fixed_pos(place)
            .constrain_to(ctx.content_rect().shrink(8.0))
            .show(ctx, |ui| {
                island(ui).inner_margin(10).show(ui, |ui| {
                    ui.set_width(300.0);
                    done = self.choose_in(ui, &mut c, &d);
                });
            });
        let away = ctx.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !shown.response.rect.contains(p)));
        let given_up = ctx.input(|i| i.key_pressed(Key::Escape)) || (away && !c.fresh);
        c.fresh = false;
        if !done && !given_up {
            self.architecture.chooser = Some(c);
        }
    }

    fn choose_in(&mut self, ui: &mut Ui, c: &mut Chooser, d: &Diagram) -> bool {
        ui.spacing_mut().item_spacing = vec2(4.0, 6.0);
        let connection = matches!(c.goal, Goal::Connection { .. });
        let title = match &c.goal {
            Goal::Object { .. } => t("arch.add_object", "Add an object").to_string(),
            Goal::Other { to_it: false, .. } => t("arch.connect_to", "Connect to…").into(),
            Goal::Other { .. } => t("arch.connect_from", "Connect from…").into(),
            Goal::Connection { from, to, first, .. } => {
                let name = |e: &End| {
                    let new = first.iter().find_map(|c| match c {
                        Command::Put { record: Record::Object(o) } if o.id == e.object => Some(o.name.clone()),
                        _ => None,
                    });
                    new.or_else(|| Some(self.session()?.model().objects.get(&e.object)?.name.clone())).unwrap_or_default()
                };
                super::from_to(&name(from), &name(to))
            }
        };
        ui.add(egui::Label::new(RichText::new(title).size(14.0).strong()).truncate());
        let mut step = 0i32;
        ui.input_mut(|i| {
            step += i.consume_key(Modifiers::NONE, Key::ArrowDown) as i32;
            step -= i.consume_key(Modifiers::NONE, Key::ArrowUp) as i32;
        });
        let hint = if connection { t("arch.connection_name", "What does it do? For example: reads orders") } else { t("arch.find_or_name", "Find one, or name a new one") };
        let edit = crate::ui::search_box(ui, &mut c.text, hint, 300.0);
        let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        // Tab goes on to the choices below it
        if !edit.has_focus() && (c.fresh || ui.memory(|m| m.focused().is_none())) {
            edit.request_focus();
        }
        if edit.changed() {
            (c.at, c.problem) = (0, None);
        }
        if !connection && kinds_for(d.level).len() > 1 {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
                for k in kinds_for(d.level) {
                    if matches!(c.goal, Goal::Other { .. }) && k == ObjectKind::Group {
                        continue;
                    }
                    let on = c.kind == Some(k);
                    let b = ui.selectable_label(on, RichText::new(super::kind_word(k)).size(12.0));
                    if b.on_hover_text(super::guide::also_known_as(k)).clicked() {
                        c.kind = (!on).then_some(k);
                        c.at = 0;
                    }
                }
                if d.level != Level::Deployment {
                    ui.checkbox(&mut c.external, RichText::new(t("arch.external", "External")).size(12.0));
                }
            });
        }
        if !connection && d.level != Level::Deployment {
            self.where_from(ui, c, d);
        }
        let rows = self.rows(c, d);
        let n = rows.len();
        if n > 0 {
            c.at = (c.at.min(n - 1) as i32 + step).rem_euclid(n as i32) as usize;
        }
        let mut chosen = enter.then_some(c.at).filter(|i| *i < n);
        let m = self.session().map(|s| s.model().clone()).unwrap_or_default();
        egui::ScrollArea::vertical().max_height(230.0).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            for (i, row) in rows.iter().enumerate() {
                let r = row_in(ui, &m, d, row, c, i == c.at);
                if r.clicked() {
                    chosen = Some(i);
                }
                if step != 0 && i == c.at {
                    r.scroll_to_me(None);
                }
            }
        });
        if n == 0 {
            let none = t("arch.nothing_to_add", "Nothing here yet. Type a name to make something new.");
            ui.label(RichText::new(none).size(12.0).weak());
        }
        if matches!(&c.goal, Goal::Connection { instead_of: Some(_), .. }) {
            let effects = match rows.get(c.at) {
                Some(Row::Retarget(_, p)) => super::relations::effect_lines(&p.effects),
                _ => vec![t("arch.moved_line", "Other diagrams keep the connection as it was.").to_string()],
            };
            for e in effects {
                ui.label(RichText::new(e).size(12.0).weak());
            }
        }
        if let Some(p) = &c.problem {
            ui.colored_label(bad(ui), RichText::new(p).size(12.0));
        }
        match chosen.and_then(|i| rows.into_iter().nth(i)) {
            Some(row) => self.choose_row(c, d, row),
            None => false,
        }
    }

    /// The choices of where the objects on offer are, as far as there are any there.
    fn where_from(&self, ui: &mut Ui, c: &mut Chooser, d: &Diagram) {
        let Some(m) = self.session().map(|s| s.model()) else { return };
        let mut all = vec![(From::Here, t("arch.on_this_diagram", "On this diagram").to_string())];
        if m.objects.contains_key(&d.scope) {
            all.push((From::Inside, fill("arch.in_named", "In {name}", &[("name", &m.scope_name(&d.scope))])));
            if m.domains.len() > 1 {
                all.push((From::OtherDomains, t("arch.other_domains", "Other domains").into()));
            }
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
            for (f, name) in all {
                let on = c.from == Some(f);
                let name = if name.chars().count() > 24 { format!("{}…", name.chars().take(23).collect::<String>()) } else { name };
                let b = ui.selectable_label(on, RichText::new(visual(&name)).size(12.0));
                if b.on_hover_text(t("arch.only_from", "Only offers what's there")).clicked() {
                    (c.from, c.at) = ((!on).then_some(f), 0);
                }
            }
        });
    }

    /// Does what was chosen. Returns whether that was all.
    fn choose_row(&mut self, c: &mut Chooser, d: &Diagram, row: Row) -> bool {
        let name = c.text.split_whitespace().collect::<Vec<_>>().join(" ");
        let time = now_ms();
        match (row, c.goal.clone()) {
            (Row::Object(o, _), Goal::Object { at }) => {
                self.place_object(&o.id, at);
                true
            }
            (Row::NewInstance(of), Goal::Object { at }) => match self.instance_commands(d, &of, at) {
                Err(e) => {
                    c.problem = Some(e);
                    false
                }
                Ok((commands, new)) => {
                    if !self.attempt(c, &format!("Run {}", of.name), commands) {
                        return false;
                    }
                    self.point_out(&new);
                    true
                }
            },
            (Row::NewObject(kind), Goal::Object { at }) => {
                let Some((o, p)) = self.new_object(d, kind, &name, c.external, at, time) else { return true };
                let new = p.id.clone();
                let label = format!("Add {name}");
                let commands = vec![Command::Put { record: Record::Object(Arc::new(o)) }, Command::Place { diagram: d.id.clone(), placement: p }];
                if !self.attempt(c, &label, commands) {
                    return false;
                }
                self.point_out(&new);
                true
            }
            (row @ (Row::Object(..) | Row::NewObject(_)), Goal::Other { from, at, to_it }) => {
                let mut first = vec![];
                let other = match row {
                    Row::Object(o, _) => match d.placements.values().find(|p| p.object == o.id) {
                        Some(p) => End { placement: p.id.clone(), object: o.id.clone() },
                        None => {
                            let p = placement(d, &o, at);
                            let end = End { placement: p.id.clone(), object: o.id.clone() };
                            first.push(Command::Place { diagram: d.id.clone(), placement: p });
                            end
                        }
                    },
                    Row::NewObject(kind) => {
                        let Some((o, p)) = self.new_object(d, kind, &name, c.external, at, time) else { return true };
                        let end = End { placement: p.id.clone(), object: o.id.clone() };
                        first.push(Command::Put { record: Record::Object(Arc::new(o)) });
                        first.push(Command::Place { diagram: d.id.clone(), placement: p });
                        end
                    }
                    _ => return true,
                };
                // tell about a name that's taken now, not after the next question
                if let Some(e) = self.session().and_then(|s| crate::architecture::would(s.model(), &first, time).err()) {
                    c.problem = Some(e.message);
                    return false;
                }
                let (from, to) = if to_it { (other, from) } else { (from, other) };
                let next = Goal::Connection { from, to, first, instead_of: None };
                *c = Chooser::new(next, None);
                false
            }
            (Row::Retarget(id, plan), _) => {
                if let Some(e) = plan.blocked.first() {
                    c.problem = Some(e.message.clone());
                    return false;
                }
                let label = format!("Move {}", self.session().map(|s| s.model().name_of(Kind::Connection, &id)).unwrap_or_default());
                if !self.attempt(c, &label, plan.commands) {
                    return false;
                }
                self.show_where(Kind::Connection, &id, None);
                true
            }
            (Row::Connection(_, _, Some(line)), Goal::Connection { first, .. }) if first.is_empty() => {
                self.point_out(&line);
                true
            }
            (row @ (Row::Connection(..) | Row::NewConnection), Goal::Connection { from, to, first, instead_of }) => {
                let mut commands = first;
                let route = self.new_line();
                let edge = |connection: &str, a: &End, b: &End| EdgeView {
                    route,
                    id: new_id(),
                    connection: connection.into(),
                    from: a.placement.clone(),
                    to: b.placement.clone(),
                    ..Default::default()
                };
                let (e, label) = match row {
                    Row::Connection(k, back, _) => {
                        let e = if back { edge(&k.id, &to, &from) } else { edge(&k.id, &from, &to) };
                        (e, format!("Show {}", if k.name.is_empty() { "a connection" } else { &k.name }))
                    }
                    _ => {
                        // what's known of the one that was moved is the start for this one
                        let old = instead_of.as_ref().and_then(|e| self.session()?.model().connections.get(&d.edges.get(e)?.connection).cloned());
                        let base = old.map(|k| Connection { external_id: None, handles: vec![], labels: Default::default(), updated: 0, ..(*k).clone() }).unwrap_or_default();
                        let via = base.via.clone().filter(|v| *v != from.object && *v != to.object);
                        let k = Connection { id: new_id(), name: name.clone(), from: from.object.clone(), to: to.object.clone(), via, created: time, ..base };
                        let e = edge(&k.id, &from, &to);
                        commands.push(Command::Put { record: Record::Connection(Arc::new(k)) });
                        (e, "Connect".to_string())
                    }
                };
                if let Some(old) = instead_of {
                    commands.push(Command::Hide { diagram: d.id.clone(), edge: old });
                }
                let new = e.id.clone();
                commands.push(Command::Show { diagram: d.id.clone(), edge: e });
                if !self.attempt(c, &label, commands) {
                    return false;
                }
                self.ed.selected = [new].into();
                true
            }
            _ => true,
        }
    }

    /// Does it, or says in the window why it can't be.
    fn attempt(&mut self, c: &mut Chooser, label: &str, commands: Vec<Command>) -> bool {
        let wrong = self.session().and_then(|s| crate::architecture::would(s.model(), &commands, now_ms()).err());
        match wrong {
            Some(e) => {
                c.problem = Some(e.message);
                false
            }
            // it's asked about flows after this window is gone
            None => {
                self.carry_out_asking(label, commands);
                true
            }
        }
    }

    fn new_object(&mut self, d: &Diagram, kind: ObjectKind, name: &str, external: bool, at: Pt, time: i64) -> Option<(Object, Placement)> {
        let m = self.session()?.model();
        // a node goes in the one that's there, and else right in the environment
        let node = frame_at(m, d, at).filter(|n| kind.is_deployed() && m.objects.get(n).is_some_and(|o| kind.fits_in(o.kind)));
        let parent = node.or_else(|| parent_for(m, d, kind))?;
        let domain = m.objects.get(&parent).map_or_else(|| parent.clone(), |p| p.domain.clone());
        let o = Object { id: new_id(), name: name.into(), kind, parent: Some(parent), domain, external: external && kind != ObjectKind::Group && !kind.is_deployed(), created: time, ..Default::default() };
        let p = placement(d, &o, at);
        Some((o, p))
    }

    /// Turns a connection around, wherever it's shown.
    pub(super) fn turn_around(&mut self, id: &str) {
        let Some(s) = self.session() else { return };
        let Some(k) = s.model().connections.get(id).cloned() else { return };
        let mut commands = vec![Command::Patch { kind: Kind::Connection, id: id.into(), fields: fields(json!({ "from": k.to, "to": k.from })) }];
        for d in s.graph().drawn_in(id) {
            let d = &s.model().diagrams[d];
            for e in d.edges.values().filter(|e| e.connection == id) {
                let points: Vec<Pt> = e.points.iter().rev().copied().collect();
                let f = json!({ "edges": { &e.id: {
                    "from": e.to, "to": e.from, "start": e.end, "end": e.start,
                    "points": if points.is_empty() { serde_json::Value::Null } else { json!(points) },
                    "labelAt": 1.0 - e.label_at,
                }}});
                commands.push(Command::Patch { kind: Kind::Diagram, id: d.id.clone(), fields: fields(f) });
            }
        }
        self.carry_out_asking("Turn connection around", commands);
    }
}

/// Why something can't be on a diagram.
fn wrong_place(d: &Diagram, kind: ObjectKind) -> &'static str {
    match (d.level, kind.is_deployed()) {
        (Level::Deployment, false) => t("arch.only_deployed", "A deployment diagram has nodes, and what runs on them"),
        (_, true) => t("arch.only_on_deployment", "That belongs on a deployment diagram"),
        _ => t("arch.wrong_level", "That belongs on a diagram further down"),
    }
}

/// What could run on a node: the parts of what the diagram is about first, and what isn't in this environment before what is.
fn can_run(m: &Model, d: &Diagram, wanted: &str) -> Vec<Arc<Object>> {
    let wanted = plain_name(wanted);
    let there = |o: &Object| m.objects.values().any(|i| i.of.as_ref() == Some(&o.id) && d.environment.as_ref() == Some(&i.domain));
    let own = |o: &Object| m.is_within(&o.id, &d.scope);
    let all = m.objects.values().filter(|o| o.kind.runs());
    let mut l: Vec<_> = all.filter_map(|o| Some(((rank(&plain_name(&o.name), &wanted)?, !own(o), there(o), o.kind == ObjectKind::System, plain_name(&m.path_of(&o.id)), o.id.clone()), o.clone()))).collect();
    l.sort_by(|a, b| a.0.cmp(&b.0));
    l.into_iter().map(|x| x.1).collect()
}

/// What an object is in. The domain is only said if the diagram is about another one.
fn within(m: &Model, d: &Diagram, o: &Object) -> String {
    let above = m.above(&o.id);
    let mut l: Vec<&str> = above.iter().rev().filter(|o| o.kind != ObjectKind::Root).map(|o| o.name.as_str()).collect();
    let here = m.objects.get(&d.scope).map(|s| &s.domain);
    let domain = m.domains.get(&o.domain).filter(|x| Some(&x.id) != here);
    l.splice(0..0, domain.map(|x| x.name.as_str()));
    if l.is_empty() { String::new() } else { format!(" · {}", l.join(" / ")) }
}

fn row_in(ui: &mut Ui, m: &Model, d: &Diagram, row: &Row, c: &Chooser, lit: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
    let here = t("arch.on_this_diagram", "On this diagram");
    let name = c.text.split_whitespace().collect::<Vec<_>>().join(" ");
    let (icon, title, about): (&str, String, String) = match row {
        Row::Object(o, there) => {
            let within = within(m, d, o);
            let about = format!("{}{within}", view::type_name(m, o));
            (super::shown_icon(m, o), o.name.clone(), if *there { format!("{about} · {here}") } else { about })
        }
        Row::NewInstance(o) => {
            let within = within(m, d, o);
            (super::shown_icon(m, o), fill("arch.run_named", "Run {name} here", &[("name", &o.name)]), format!("{}{within}", view::type_name(m, o)))
        }
        Row::NewObject(k) => {
            let word = super::kind_word(*k).to_lowercase();
            let about = if c.external { t("arch.new_external", "New, external") } else { t("arch.new_in_model", "New in the model") };
            (icons::PLUS, fill("arch.create_named", "Create {kind} “{name}”", &[("kind", &word), ("name", &name)]), about.into())
        }
        Row::Connection(k, back, there) => {
            let title = if k.name.is_empty() { t("arch.unnamed", "Without a name").into() } else { k.name.clone() };
            let way = if *back { t("arch.other_way", "Goes the other way") } else { t("arch.in_the_model", "In the model already") };
            (if *back { icons::ARROW_BACK } else { icons::ARROW }, title, if there.is_some() { here.into() } else { way.into() })
        }
        Row::Retarget(id, p) => {
            let name = m.name_of(Kind::Connection, id);
            let count = p.commands.iter().filter(|c| matches!(c, Command::Patch { kind: Kind::Diagram, .. })).count();
            let about = match count {
                0 | 1 => t("arch.on_all", "Changes the connection itself").to_string(),
                n => fill("arch.on_so_many", "Changes the connection itself, on {count} diagrams", &[("count", &n.to_string())]),
            };
            (icons::ARROW, fill("arch.move_it", "Have “{name}” go there", &[("name", &name)]), about)
        }
        Row::NewConnection => {
            let title = match name.is_empty() {
                true => t("arch.new_unnamed", "New connection without a name").to_string(),
                false => fill("arch.new_connection", "New connection “{name}”", &[("name", &name)]),
            };
            (icons::PLUS, title, t("arch.new_in_model", "New in the model").into())
        }
    };
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, lit, &title));
    let v = ui.visuals();
    if lit || resp.hovered() {
        ui.painter().rect_filled(r, 6.0, if lit { v.widgets.active.bg_fill } else { v.widgets.inactive.bg_fill });
    }
    let at = Rect::from_center_size(pos2(r.left() + 16.0, r.center().y), vec2(17.0, 17.0));
    icons::paint(ui.painter(), at, icon, v.text_color(), 1.2);
    let line = |s: String, size: f32, color: Color32| {
        let mut job = egui::text::LayoutJob::simple_singleline(s, FontId::proportional(size), color);
        job.wrap = egui::text::TextWrapping::truncate_at_width(r.width() - 42.0);
        ui.painter().layout_job(job)
    };
    ui.painter().galley(pos2(r.left() + 32.0, r.top() + 2.0), line(visual(&title), 13.0, v.text_color()), v.text_color());
    let weak = v.weak_text_color();
    ui.painter().galley(pos2(r.left() + 32.0, r.top() + 18.0), line(visual(&about), 11.0, weak), weak);
    resp
}
