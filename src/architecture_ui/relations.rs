//! What belongs together: groups, the connections there could be on a diagram, objects that are opened there, copies,
//! and changes that come with others.

use super::inspector::{Picked, connection_name, parent_name, search_pick};
use super::{App, fields, kind_word};
use crate::app::Dialog;
use crate::architecture::view::Absorbed;
use crate::architecture::{
    self, Command, Diagram, EdgeView, Effect, Id, Kind, Object, ObjectKind, Placement, Plan, Record, convert,
};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::{new_id, now_ms};
use crate::ui::{bad, first_button, icon_button, wrapped};
use egui::{RichText, Ui, vec2};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;

/// A change that's asked about.
#[derive(Clone, Debug)]
pub struct Asked {
    pub title: String,
    /// What it's called in the history.
    pub label: String,
    /// What there is to know before.
    pub facts: Vec<String>,
    pub plan: Plan,
    /// What has to be chosen first.
    pub choice: Option<Choice>,
}

/// A place that's to be chosen, and the one that is.
#[derive(Clone, Debug)]
pub enum Choice {
    /// Where an object goes that's to be of another kind.
    Parent(Id, ObjectKind, Option<Id>),
    /// What a diagram is to look into.
    Diagram(Id, Option<Id>),
}

/// What a plan does besides, one line for each thing.
pub(super) fn effect_lines(all: &[Effect]) -> Vec<String> {
    let line = |e: &Effect| match e {
        Effect::TakenOff(o, d) => fill("arch.taken_off", "{name} is taken off {diagram}", &[("name", o), ("diagram", d)]),
        Effect::LineGone(c, d) => fill("arch.line_gone", "{name} is no longer drawn on {diagram}", &[("name", c), ("diagram", d)]),
        Effect::LineMoved(c, d) => fill("arch.line_moved", "{name} goes elsewhere on {diagram}", &[("name", c), ("diagram", d)]),
        Effect::LandingGone(o, d) => fill("arch.landing_gone", "Going into {name} on {diagram} opens the first one again", &[("name", o), ("diagram", d)]),
        Effect::FlowGone(f, d) => fill("arch.flow_gone_with", "The flow {name} is deleted with the diagram {diagram}", &[("name", f), ("diagram", d)]),
        Effect::DiagramGone(d) => fill("arch.diagram_gone", "The diagram {name} is deleted", &[("name", d)]),
    };
    all.iter().map(line).collect()
}

impl App {
    /// Makes a change if nothing else comes with it, and asks first if something does.
    pub(super) fn ask_plan(&mut self, a: Asked, always: bool) {
        if a.plan.effects.is_empty() && a.plan.blocked.is_empty() && !always && a.choice.is_none() {
            self.carry_out_asking(&a.label, a.plan.commands);
        } else {
            self.settle();
            self.dialog = Some(Dialog::Architecture(super::ArchitectureDialog::Plan(a)));
        }
    }

    /// Returns whether it stays open.
    pub(super) fn plan_dialog(&mut self, ui: &mut Ui, a: &mut Asked) -> bool {
        ui.set_width(420.0);
        ui.heading(visual(&a.title));
        let m = self.session().map(|s| s.model().clone()).unwrap_or_default();
        let list = |fits: &dyn Fn(&Object) -> bool| -> Vec<(Id, String)> {
            m.objects.values().filter(|p| fits(p)).map(|p| (p.id.clone(), parent_name(&m, p))).collect()
        };
        let none = t("arch.choose_one", "Choose one");
        match &mut a.choice {
            Some(Choice::Parent(object, kind, parent)) => {
                ui.label(RichText::new(t("arch.new_parent", "It has to be part of something else then")).size(13.0));
                let all = list(&|p| kind.fits_in(p.kind) && !m.is_within(&p.id, object));
                if let Some(Picked::One(p)) = search_pick(ui, "new parent", t("arch.parent", "Part of"), parent.as_ref(), none, all, false) {
                    a.plan = convert(&m, object, *kind, Some(&p), now_ms());
                    *parent = Some(p);
                }
            }
            Some(Choice::Diagram(id, to)) => {
                ui.label(RichText::new(t("arch.looks_into", "What it's to look into")).size(13.0));
                let now = m.diagrams.get(id).map(|d| d.scope.clone());
                let all = list(&|p| p.kind.level_inside().is_some() && now.as_ref() != Some(&p.id));
                if let Some(Picked::One(p)) = search_pick(ui, "new scope", t("arch.looks_into", "What it's to look into"), to.as_ref(), none, all, false) {
                    a.plan = architecture::move_diagram(&m, id, &p, now_ms());
                    *to = Some(p);
                }
            }
            None => {}
        }
        for f in &a.facts {
            wrapped(ui, &visual(f), |t| t);
        }
        let effects = effect_lines(&a.plan.effects);
        if !effects.is_empty() && a.plan.blocked.is_empty() {
            ui.add_space(4.0);
            ui.label(RichText::new(t("arch.also", "This comes with it")).strong().size(13.0));
        }
        egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
            if a.plan.blocked.is_empty() {
                for e in &effects {
                    ui.label(RichText::new(format!("·  {e}")).size(13.0));
                }
            }
            for e in &a.plan.blocked {
                ui.colored_label(bad(ui), visual(&e.message));
            }
        });
        let chosen = !matches!(a.choice, Some(Choice::Parent(_, _, None) | Choice::Diagram(_, None)));
        let ready = a.plan.blocked.is_empty() && chosen;
        ui.add_space(6.0);
        let mut keep = true;
        ui.horizontal(|ui| {
            let go = t("arch.do_it", "Do it");
            if ui.add_enabled_ui(ready, |ui| first_button(ui, go, vec2(90.0, 28.0)).clicked()).inner {
                keep = false;
                self.carry_out_asking(&a.label, a.plan.commands.clone());
            }
            keep &= !ui.button(t("buttons.cancel", "Cancel")).clicked();
        });
        keep
    }

    /// Makes an object another kind. It's asked where it goes if it can't stay.
    pub fn change_kind(&mut self, id: &str, kind: ObjectKind) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let Some(o) = m.objects.get(id) else { return };
        let stays = o.parent.as_ref().and_then(|p| m.objects.get(p)).is_some_and(|p| kind.fits_in(p.kind));
        let title = fill("arch.make_it", "Make {name} {kind}?", &[("name", &o.name), ("kind", &m.a(kind).to_lowercase())]);
        let facts = vec![fill("arch.before_after", "{name} is {kind} in {place} now", &[
            ("name", &o.name),
            ("kind", &m.a(o.kind).to_lowercase()),
            ("place", &o.parent.as_ref().and_then(|p| m.objects.get(p)).map(|p| parent_name(&m, p)).unwrap_or_default()),
        ])];
        let plan = if stays { convert(&m, id, kind, None, now_ms()) } else { Plan::default() };
        // what's inside is in the way wherever it goes
        let label = format!("Change type of {}", o.name);
        let choice = (!stays).then(|| Choice::Parent(o.id.clone(), kind, None));
        self.ask_plan(Asked { title, label, facts, plan, choice }, false);
    }

    /// Moves an object to another parent, with all that's in it.
    pub fn move_object(&mut self, id: &str, parent: &str) {
        let Some(s) = self.session() else { return };
        let (m, g) = (s.model().clone(), s.graph().clone());
        let Some(o) = m.objects.get(id) else { return };
        // nodes also go right into an environment
        let to = m.objects.get(parent).map(|p| (p.domain.clone(), parent_name(&m, p))).or_else(|| m.environments.get(parent).map(|e| (e.id.clone(), e.name.clone())));
        let Some((domain, place)) = to else { return };
        let plan = architecture::relocate(&m, id, parent, now_ms());
        let far = o.domain != domain && !o.kind.is_deployed();
        let mut facts = vec![];
        if far {
            let inside = g.with_inside(id);
            let lines = m.connections.values().filter(|c| inside.contains(&c.from) || inside.contains(&c.to)).count();
            let diagrams = m.diagrams.values().filter(|d| inside.contains(&d.scope)).count();
            let on: usize = m.diagrams.values().filter(|d| d.placements.values().any(|p| inside.contains(&p.object))).count();
            let count = [
                ("objects", inside.len()),
                ("connections", lines),
                ("diagrams", diagrams),
                ("shown", on),
            ]
            .map(|(k, n)| (k, n.to_string()));
            let values: Vec<(&str, &str)> = count.iter().map(|(k, n)| (*k, n.as_str())).collect();
            let en = "What moves: objects ({objects}), and the diagrams inside them ({diagrams}). What stays as it is: their connections ({connections}), and where they're shown (diagrams: {shown}).";
            facts.push(fill("arch.move_counts", en, &values));
        }
        let title = fill("arch.move_to", "Move {name} to {place}?", &[("name", &o.name), ("place", &place)]);
        self.ask_plan(Asked { title, label: format!("Move {}", o.name), facts, plan, choice: None }, far);
    }

    // --------------------------------------------------------------- copies

    /// Copies what's selected. Objects of the model become others, which have nothing to do with them from then on.
    pub fn duplicate_selected(&mut self) {
        self.keep_changes();
        self.architecture.cloning = self.arch.is_some();
        self.ed.duplicate(if self.arch.is_some() { [40.0, 40.0] } else { [10.0, 10.0] });
        if self.arch.is_some() {
            self.keep_changes();
            // there may have been nothing to copy
            self.architecture.cloning = false;
        }
    }

    /// Makes objects of the copies that were put on the diagram, instead of refusing them.
    pub(super) fn make_clones(&mut self, d: &Diagram, a: &mut Absorbed) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let objects: Vec<Id> = a.copies.iter().map(|c| c.0.clone()).collect();
        let elements: HashMap<Id, Id> = a.copies.iter().map(|(_, e, p)| (e.clone(), p.id.clone())).collect();
        let lines: Vec<(Id, EdgeView)> = a.copied_lines.iter().filter(|(_, v)| elements.contains_key(&v.from) && elements.contains_key(&v.to)).cloned().collect();
        let connections: Vec<Id> = lines.iter().map(|l| l.0.clone()).collect();
        let (commands, ids) = architecture::clones(&m, &objects, &connections, &mut new_id);
        a.commands.extend(commands);
        for (o, _, p) in a.copies.drain(..) {
            a.commands.push(Command::Place { diagram: d.id.clone(), placement: Placement { object: ids[&o].clone(), ..p } });
        }
        for (c, v) in lines {
            let Some(connection) = ids.get(&c).cloned() else { continue };
            let edge = EdgeView { id: new_id(), connection, from: elements[&v.from].clone(), to: elements[&v.to].clone(), ..v };
            a.commands.push(Command::Show { diagram: d.id.clone(), edge });
        }
        a.refused = None;
        a.label = if objects.len() == 1 { format!("Duplicate {}", m.name_of(Kind::Object, &objects[0])) } else { "Duplicate".into() };
    }

    // --------------------------------------------------------------- groups

    /// The groups that objects are in, to change that.
    pub(super) fn groups_section(&mut self, ui: &mut Ui, ids: &[Id]) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let objects: Vec<Arc<Object>> = ids.iter().filter_map(|i| m.objects.get(i).cloned()).filter(|o| o.kind != ObjectKind::Group).collect();
        if objects.is_empty() {
            return;
        }
        ui.add_space(3.0);
        ui.label(RichText::new(t("arch.groups", "Groups")).size(12.0));
        let groups: Vec<Arc<Object>> = m.objects.values().filter(|o| o.kind == ObjectKind::Group).cloned().collect();
        let count = |g: &Id| objects.iter().filter(|o| o.groups.contains(g)).count();
        let mut wanted: Option<(String, Vec<Command>)> = None;
        let here = self.diagram();
        for g in groups.iter().filter(|g| count(&g.id) > 0) {
            ui.horizontal(|ui| {
                let n = count(&g.id);
                let name = if n == objects.len() { visual(&g.name) } else { format!("{} ({n}/{})", visual(&g.name), objects.len()) };
                ui.add(egui::Label::new(RichText::new(name).size(13.0)).truncate());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let label = fill("arch.out_of_group", "Take out of {name}", &[("name", &g.name)]);
                    if icon_button(ui, icons::CLOSE, &label, false, true, 20.0, "").clicked() {
                        let c = objects.iter().filter(|o| o.groups.contains(&g.id)).map(|o| {
                            let left: Vec<&Id> = o.groups.iter().filter(|x| **x != g.id).collect();
                            Command::Patch { kind: Kind::Object, id: o.id.clone(), fields: fields(json!({ "groups": left })) }
                        });
                        wanted = Some((format!("Take out of {}", g.name), c.collect()));
                    }
                    let shown = here.as_ref().is_none_or(|d| d.placements.values().any(|p| p.object == g.id));
                    let label = fill("arch.show_frame", "Show the frame of {name}", &[("name", &g.name)]);
                    if !shown && icon_button(ui, icons::FRAME, &label, false, true, 20.0, "").clicked() {
                        wanted = here.as_ref().map(|d| {
                            let placement = super::choose::placement(d, g, self.canvas.view_center());
                            (format!("Add {}", g.name), vec![Command::Place { diagram: d.id.clone(), placement }])
                        });
                    }
                });
            });
        }
        let join = |g: &Id| -> Vec<Command> {
            let out = objects.iter().filter(|o| !o.groups.contains(g)).map(|o| {
                let all: Vec<&Id> = o.groups.iter().chain([g]).collect();
                Command::Patch { kind: Kind::Object, id: o.id.clone(), fields: fields(json!({ "groups": all })) }
            });
            out.collect()
        };
        let rest: Vec<(Id, String)> = groups.iter().filter(|g| count(&g.id) < objects.len()).map(|g| (g.id.clone(), group_name(&m, g))).collect();
        match search_pick(ui, "group", t("arch.add_to_group", "Add to a group"), None, t("arch.add_to_group", "Add to a group"), rest, true) {
            Some(Picked::One(g)) => wanted = Some((format!("Add to {}", m.name_of(Kind::Object, &g)), join(&g))),
            Some(Picked::New(name)) => {
                let (domain, root) = (objects[0].domain.clone(), m.domains.get(&objects[0].domain).map(|d| d.root.clone()));
                let g = Object { id: new_id(), name: name.clone(), kind: ObjectKind::Group, parent: root, domain, ..Default::default() };
                let mut c = vec![Command::Put { record: Record::Object(Arc::new(g.clone())) }];
                c.extend(join(&g.id));
                if let Some(d) = &here {
                    c.push(Command::Place { diagram: d.id.clone(), placement: super::choose::placement(d, &g, self.canvas.view_center()) });
                }
                wanted = Some((format!("Group as {name}"), c));
            }
            _ => {}
        }
        if let Some((label, c)) = wanted {
            let selected = self.ed.selected.clone();
            self.carry_out(&label, c);
            self.ed.selected = selected;
        }
    }

    /// What a group is in, and what's in it.
    pub(super) fn group_section(&mut self, ui: &mut Ui, id: &str) {
        let Some(s) = self.session() else { return };
        let (m, members) = (s.model().clone(), s.graph().members(id).to_vec());
        let Some(g) = m.objects.get(id) else { return };
        ui.add_space(3.0);
        ui.label(RichText::new(t("arch.in_group", "In the group")).size(12.0));
        // not in itself, however far down
        let fits = |o: &&Arc<Object>| o.kind == ObjectKind::Group && !m.groups_above(&o.id).iter().any(|a| a == id);
        let all: Vec<(Id, String)> = m.objects.values().filter(fits).map(|o| (o.id.clone(), group_name(&m, o))).collect();
        let to = match search_pick(ui, "group parent", t("arch.in_group", "In the group"), g.group_parent.as_ref(), t("arch.none", "None"), all, false) {
            Some(Picked::One(p)) => json!(p),
            Some(Picked::Nothing) => Value::Null,
            _ => json!(false),
        };
        if to != json!(false) {
            let c = Command::Patch { kind: Kind::Object, id: id.into(), fields: fields(json!({ "groupParent": to })) };
            self.carry_out(&format!("Move {}", g.name), vec![c]);
        }
        ui.add_space(3.0);
        let head = fill("arch.members", "In it: {count}", &[("count", &members.len().to_string())]);
        ui.label(RichText::new(head).size(12.0));
        for o in members.iter().filter_map(|i| m.objects.get(i)) {
            let b = egui::Button::new(RichText::new(visual(&o.name)).size(13.0)).truncate().frame(false);
            if ui.add(b).on_hover_text(kind_word(o.kind)).clicked() && !self.show_where(Kind::Object, &o.id, None) {
                self.tell(t("arch.on_none", "That isn't on any diagram"));
            }
        }
    }

    // --------------------------------------------------------- connections

    /// A button for all connections there could be on the diagram, to choose which are drawn.
    pub(super) fn connections_button(&mut self, ui: &mut Ui) {
        let Some(d) = self.diagram() else { return };
        let label = t("arch.shown_connections", "Connections on this diagram");
        let b = icon_button(ui, super::Page::Connections.icon(), label, false, !self.view, 28.0, "");
        let popup = egui::Popup::menu(&b).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
        let mut commands = vec![];
        popup.show(|ui| {
            let m = self.session().map(|s| s.model().clone()).unwrap_or_default();
            let all = m.routes_on(&d);
            ui.set_width(330.0);
            if all.is_empty() {
                ui.label(RichText::new(t("arch.no_routes", "Nothing on this diagram is connected yet.")).weak());
            }
            let show = |r: &architecture::Way| Command::Show {
                diagram: d.id.clone(),
                edge: EdgeView { id: new_id(), connection: r.connection.clone(), from: r.from.clone(), to: r.to.clone(), lower: r.lower, route: self.new_line(), ..Default::default() },
            };
            let hide = |r: &architecture::Way| r.shown.clone().map(|edge| Command::Hide { diagram: d.id.clone(), edge });
            egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                for lower in [false, true] {
                    let part: Vec<_> = all.iter().filter(|r| r.lower == lower).collect();
                    if part.is_empty() {
                        continue;
                    }
                    ui.horizontal(|ui| {
                        let name = if lower { t("arch.lower", "Between things inside") } else { t("arch.direct", "Between these objects") };
                        ui.label(RichText::new(name).strong().size(13.0));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let shown = part.iter().filter(|r| r.shown.is_some()).count();
                            let (say, on) = if shown < part.len() { (t("arch.show_all", "Show all"), true) } else { (t("arch.hide_all", "Hide all"), false) };
                            let b = ui.small_button(say);
                            let which = if lower { "inside" } else { "direct" };
                            b.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{say} {which}")));
                            if b.clicked() {
                                let c = part.iter().filter_map(|r| if on { r.shown.is_none().then(|| show(r)) } else { hide(r) });
                                commands = c.collect();
                            }
                        });
                    });
                    for r in part {
                        let mut on = r.shown.is_some();
                        // the same connection can be there for several instances, which only their nodes tell apart
                        let mut name = connection_name(&m, &r.connection);
                        if d.level == architecture::Level::Deployment {
                            let at = |p: &Id| d.placements.get(p).and_then(|p| m.above(&p.object).first().map(|n| n.name.clone())).unwrap_or_default();
                            name = format!("{name}, {}", super::from_to(&at(&r.from), &at(&r.to)));
                        }
                        if ui.checkbox(&mut on, RichText::new(visual(&name)).size(13.0)).changed() {
                            commands = if on { vec![show(r)] } else { hide(r).into_iter().collect() };
                        }
                    }
                    ui.add_space(4.0);
                }
            });
        });
        if !commands.is_empty() {
            let label = if matches!(commands[0], Command::Show { .. }) { "Show connections" } else { "Hide connections" };
            self.carry_out_asking(label, commands);
        }
    }

    // -------------------------------------------------------------- opening

    /// Whether an object is open on the diagram, or could be.
    pub(super) fn is_open(&self, placement: &str) -> Option<bool> {
        let (s, d) = (self.session()?, self.diagram()?);
        let p = d.placements.get(placement)?;
        if p.inside.as_ref().is_some_and(|i| i.open) {
            return Some(true);
        }
        architecture::can_open(s.model(), &d, p).then_some(false)
    }

    /// Shows what's in an object around it, or closes it again.
    pub fn toggle_open(&mut self, placement: &str) {
        self.settle();
        let (Some(s), Some(d)) = (self.session(), self.diagram()) else { return };
        let Some(name) = d.placements.get(placement).map(|p| s.model().name_of(Kind::Object, &p.object)) else { return };
        let c = match self.is_open(placement) {
            Some(true) => (format!("Close {name}"), architecture::close(s.model(), &d, placement)),
            Some(false) => (format!("Open {name}"), architecture::open(s.model(), &d, placement, &mut new_id)),
            None => return,
        };
        self.carry_out_asking(&c.0, c.1);
    }

    /// Puts all objects of the diagram in front in rows, by what needs what. It's one step to undo.
    pub fn arrange_diagram(&mut self) {
        self.settle();
        let (Some(s), Some(d)) = (self.session(), self.diagram()) else { return };
        if let Some(c) = architecture::arranged(s.model(), &d)
            && self.carry_out(&format!("Arrange {}", d.name), vec![c])
        {
            self.fit(false);
        }
    }
}

/// A group with those it's in.
pub(super) fn group_name(m: &architecture::Model, g: &Object) -> String {
    let above = g.group_parent.as_ref().map(|p| m.groups_above(p)).unwrap_or_default();
    let names: Vec<String> = above.iter().rev().filter_map(|a| m.objects.get(a)).map(|a| a.name.clone()).chain([g.name.clone()]).collect();
    names.join(" / ")
}
