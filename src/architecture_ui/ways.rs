//! The connections of an object at its side, and the two ends of a connection to choose anew.

use super::App;
use super::inspector::{Picked, connection_name, head, parent_name, search_pick};
use super::relations::Asked;
use super::table::cell;
use crate::architecture::Way;
use crate::architecture::{Command, Connection, Dependency, Diagram, EdgeView, Graph, Id, Kind, Model, ObjectKind, dependencies, retarget, through};
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::{new_id, now_ms};
use crate::ui::accent;
use egui::{Rect, RichText, Sense, Ui, pos2, vec2};
use std::collections::HashMap;
use std::sync::Arc;

/// Which connections of an object are listed at its side. That's the same for all objects.
#[derive(Clone, Copy)]
pub struct Ways {
    direct: bool,
    lower: bool,
    incoming: bool,
    outgoing: bool,
}

impl Default for Ways {
    fn default() -> Self {
        Ways { direct: true, lower: true, incoming: true, outgoing: true }
    }
}

impl Ways {
    fn has(&self, d: &Dependency) -> bool {
        (if d.lower { self.lower } else { self.direct }) && (self.incoming && d.incoming || self.outgoing && d.outgoing)
    }
}

/// What there is about an object, each connection once. Those that only go through it come last.
pub(super) fn all_ways(m: &Model, g: &Graph, object: &str) -> Vec<Dependency> {
    let mut all = dependencies(m, g, object);
    let mut via = through(m, g, object);
    via.retain(|d| d.incoming && d.far == d.connection.from);
    all.extend(via);
    all
}

/// What was worked out for the object at the side.
pub(super) struct Known {
    object: Id,
    state: u64,
    graph: Arc<Graph>,
    diagram: Option<Arc<Diagram>>,
    all: Vec<Dependency>,
    /// The ways of each connection on the diagram.
    routes: HashMap<Id, Vec<Way>>,
}

impl Known {
    fn is_of(&self, g: &Arc<Graph>, d: Option<&Arc<Diagram>>) -> bool {
        Arc::ptr_eq(&self.graph, g) && self.diagram.as_ref().map(Arc::as_ptr) == d.map(Arc::as_ptr)
    }
}

impl App {
    /// Whether the side of an object has what's known of it or its connections. The number is how many there are.
    pub(super) fn side_tabs(&mut self, ui: &mut Ui, n: usize) -> bool {
        let on = &mut self.architecture.inspector.connections;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.selectable_value(on, false, t("arch.details", "Details"));
            ui.selectable_value(on, true, fill("arch.connections_n", "Connections ({n})", &[("n", &n.to_string())]));
        });
        *on
    }

    /// The connections of an object, with a click to each and a way to have it on the diagram or not.
    pub(super) fn ways_part(&mut self, ui: &mut Ui, object: &str) {
        let Some((m, g)) = self.session().map(|s| (s.model().clone(), s.graph().clone())) else { return };
        let Some(id) = m.objects.get(object).map(|o| m.meant(o).id.clone()) else { return };
        let d = self.diagram().filter(|_| self.page().is_none());
        let now = self.session().map_or(0, |s| s.state());
        // it takes long on a large diagram, and is the same until something changes
        let known = self.architecture.inspector.known_ways.take().filter(|k| k.object == id && k.state == now && k.is_of(&g, d.as_ref()));
        let known = known.unwrap_or_else(|| {
            let all = all_ways(&m, &g, &id);
            let routes = d.iter().flat_map(|d| all.iter().map(|x| (x.connection.id.clone(), m.ways_on(d, &x.connection)))).collect();
            Known { object: id.clone(), state: now, graph: g.clone(), diagram: d.clone(), all, routes }
        });
        let all = &known.all;
        let ways = &mut self.architecture.inspector.ways;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
            for (on, name) in [
                (&mut ways.direct, t("arch.direct_ones", "Direct")),
                (&mut ways.lower, t("arch.lower_ones", "Of what's inside")),
                (&mut ways.incoming, t("arch.ways_in", "Incoming")),
                (&mut ways.outgoing, t("arch.ways_out", "Outgoing")),
            ] {
                ui.toggle_value(on, RichText::new(name).size(12.0));
            }
        });
        let ways = *ways;
        let shown: Vec<&Dependency> = all.iter().filter(|d| ways.has(d)).collect();
        if shown.len() < all.len() || all.is_empty() {
            let text = if all.is_empty() { t("arch.no_ways", "Nothing is connected with it yet").to_string() } else { fill("arch.found_of", "{count} of {all}", &[("count", &shown.len().to_string()), ("all", &all.len().to_string())]) };
            ui.label(RichText::new(text).size(12.0).weak());
        }
        let (mut to, mut commands) = (None, None);
        for x in shown {
            let c = &x.connection;
            let far = m.objects.get(&x.far).map(|o| o.name.clone()).unwrap_or_default();
            let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
            let name = connection_name(&m, &c.id);
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &name));
            let v = ui.visuals().clone();
            if resp.hovered() || resp.has_focus() {
                ui.painter().rect_filled(r, 5.0, v.widgets.inactive.bg_fill);
            }
            let icon = match (x.incoming, x.outgoing) {
                (true, true) => "M3 10 L17 10 M7 5.5 L3 10 L7 14.5 M13 5.5 L17 10 L13 14.5",
                (true, false) => icons::ARROW_BACK,
                _ => icons::ARROW,
            };
            let icon = if x.through { super::Page::Connections.icon() } else { icon };
            icons::paint(ui.painter(), Rect::from_center_size(pos2(r.left() + 11.0, r.center().y), vec2(14.0, 14.0)), icon, v.weak_text_color(), 1.3);
            // where things run it can be drawn between several
            let lines = known.routes.get(&c.id).filter(|l| !l.is_empty());
            let line = |a: f32, b: f32| Rect::from_min_max(pos2(r.left() + 24.0, r.top() + a), pos2(r.right() - if lines.is_some() { 26.0 } else { 4.0 }, r.top() + b));
            let title = if x.through { super::from_to(&m.name_of(Kind::Object, &c.from), &m.name_of(Kind::Object, &c.to)) } else { far };
            cell(ui.painter(), line(2.0, 21.0), &visual(&title), v.text_color(), 13.0);
            let mut about = if c.name.is_empty() { t("arch.unnamed", "Without a name").to_string() } else { c.name.clone() };
            if x.through {
                about += &format!(" · {}", t("arch.through_it", "through it"));
            } else if let Some(o) = c.via.as_ref().and_then(|o| m.objects.get(o)) {
                about += &format!(", via {}", o.name);
            }
            if x.lower {
                about += &format!(" · {}", m.name_of(Kind::Object, &x.near));
            }
            cell(ui.painter(), line(20.0, 38.0), &visual(&about), v.weak_text_color(), 11.5);
            if let (Some(lines), Some(d), false) = (lines, &d, self.view) {
                let on = lines.iter().any(|w| w.shown.is_some());
                let b = Rect::from_center_size(pos2(r.right() - 13.0, r.center().y), vec2(22.0, 22.0));
                let eye = ui.interact(b, resp.id.with("shown"), Sense::click());
                let label = if on { fill("arch.hide_here", "Take {name} off this diagram", &[("name", &name)]) } else { fill("arch.draw_here", "Show {name} on this diagram", &[("name", &name)]) };
                eye.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, &label));
                let ink = if on { accent(v.dark_mode) } else { v.text_color().gamma_multiply(if eye.hovered() || eye.has_focus() { 1.0 } else { 0.4 }) };
                icons::paint(ui.painter(), b.shrink(3.0), icons::EYE, ink, 1.3);
                if eye.on_hover_text(label).clicked() {
                    let hide = |w: &Way| Some(Command::Hide { diagram: d.id.clone(), edge: w.shown.clone()? });
                    let show = |w: &Way| {
                        let edge = EdgeView { id: new_id(), connection: c.id.clone(), from: w.from.clone(), to: w.to.clone(), lower: w.lower, route: self.new_line(), ..Default::default() };
                        Command::Show { diagram: d.id.clone(), edge }
                    };
                    commands = Some(if on { ("Hide a connection", lines.iter().filter_map(hide).collect::<Vec<_>>()) } else { ("Show a connection", lines.iter().map(show).collect()) });
                }
            }
            if resp.clicked() {
                to = Some(c.id.clone());
            }
        }
        self.architecture.inspector.known_ways = Some(known);
        if let Some((label, c)) = commands {
            let selected = self.ed.selected.clone();
            self.carry_out_asking(label, c);
            self.ed.selected = selected;
        } else if let Some(c) = to
            && (self.page().is_some() || !self.show_where(Kind::Connection, &c, None))
        {
            // it isn't drawn anywhere, or this isn't a diagram
            self.show_row(Kind::Connection, &c);
        }
    }

    /// The two ends of a connection, to have it begin or end elsewhere, wherever it's drawn.
    pub(super) fn ends_part(&mut self, ui: &mut Ui, c: &Connection) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let listed = egui::Popup::is_any_open(ui.ctx());
        let mut wanted = None;
        for (i, (label, now, other)) in [(t("arch.from", "From"), &c.from, &c.to), (t("arch.to", "To"), &c.to, &c.from)].into_iter().enumerate() {
            head(ui, label);
            // what's in an environment is only connected with others in there
            let deployed = m.objects.get(other).is_some_and(|o| o.kind.is_deployed());
            let place = m.objects.get(other).map(|o| o.domain.clone());
            let fits = |o: &&Arc<crate::architecture::Object>| {
                o.id == *now || listed && o.id != *other && !matches!(o.kind, ObjectKind::Root | ObjectKind::Group) && o.kind.is_deployed() == deployed && (!deployed || Some(&o.domain) == place.as_ref())
            };
            let all: Vec<(Id, String)> = m.objects.values().filter(fits).map(|o| (o.id.clone(), parent_name(&m, o))).collect();
            if let Some(Picked::One(o)) = search_pick(ui, if i == 0 { "from end" } else { "to end" }, label, Some(now), "", all, false).filter(|p| *p != Picked::One(now.clone())) {
                wanted = Some(if i == 0 { (o, c.to.clone()) } else { (c.from.clone(), o) });
            }
        }
        if let Some((from, to)) = wanted {
            let title = fill("arch.move_ends", "Have {name} go from {from} to {to}?", &[
                ("name", if c.name.is_empty() { t("arch.this_connection", "this connection") } else { &c.name }),
                ("from", &m.name_of(Kind::Object, &from)),
                ("to", &m.name_of(Kind::Object, &to)),
            ]);
            let plan = retarget(&m, &c.id, &from, &to, now_ms());
            let selected = self.ed.selected.clone();
            self.ask_plan(Asked { title, label: "Change the ends of a connection".into(), facts: vec![], plan, choice: None }, false);
            self.ed.selected = selected.into_iter().filter(|i| self.ed.get(i).is_some()).collect();
        }
    }
}
