//! What's at an object on a diagram besides the object itself: the buttons at its edges that lines are drawn from, and the
//! list of the diagrams inside it.

use super::dialogs::level_word;
use crate::app::{App, Tool};
use crate::architecture::view::Part;
use crate::architecture::{Id, Kind, ObjectKind};
use crate::geom::Pt;
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::ui::{accent, icon_button, island, item};
use egui::{Color32, Context, Key, Pos2, Rect, RichText, Sense, Ui, pos2, vec2};
use serde_json::{Value, json};

/// How far apart two clicks can be to count as one.
const TWICE: f64 = 0.5;
/// How long the pointer rests on the mark until the list is there.
const REST: f64 = 0.35;
/// How far the buttons are from the object, so that its sides can still be moved.
const AWAY: f32 = 27.0;

/// The diagrams inside an object, listed at its mark.
#[derive(Default)]
pub struct InsideList {
    /// The mark that the pointer is on, and since when.
    over: Option<(Id, f64)>,
    pub open: Option<Id>,
    /// Whether it was opened with the keyboard or a click, so that it doesn't go by where the pointer is.
    asked: bool,
    /// Whether the first one is to have the keyboard.
    fresh: bool,
}

impl App {
    /// A click on the name of what was selected already. It's for a new name, unless another one follows, which goes in.
    pub(crate) fn note_name_clicked(&mut self, text: &str, at: Pos2) -> bool {
        if !matches!(self.part_of_element(text), Some(Part::Other)) || self.selected_object().is_none() {
            return false;
        }
        self.architecture.name_clicked = Some((text.into(), at, self.canvas.time));
        true
    }

    /// Lets the name be changed once nobody clicked again.
    pub(super) fn rename_clicked(&mut self, ui: &Ui) {
        let Some((text, at, since)) = self.architecture.name_clicked.clone() else { return };
        let (again, moved) = ui.input(|i| (i.pointer.any_pressed(), i.events.iter().any(|e| matches!(e, egui::Event::Key { pressed: true, .. } | egui::Event::Text(_)))));
        let stays = self.selected_object().is_some_and(|_| self.ed.get(&text).is_some_and(|t| t.container_id.as_ref().is_some_and(|c| self.ed.selected.contains(c))));
        if again || moved || !stays || self.canvas.busy() || self.canvas.editing.is_some() || self.dialog.is_some() {
            self.architecture.name_clicked = None;
        } else if self.canvas.time - since > TWICE {
            self.architecture.name_clicked = None;
            self.canvas.edit_text_from(&mut self.ed, &text, at);
        } else {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(60));
        }
    }

    /// Round buttons beside the selected object. A line begins at one that's dragged, and a click asks what it goes to.
    pub(super) fn show_plus(&mut self, ui: &mut Ui) {
        if std::mem::take(&mut self.architecture.from_edge) {
            self.tool = Tool::Select;
        }
        if self.view || self.tool != Tool::Select || self.canvas.editing.is_some() || self.architecture.chooser.is_some() {
            return;
        }
        let Some(Part::Node { placement, object }) = self.selected_part() else { return };
        let (Some(e), Some(o)) = (self.ed.get(&placement).cloned(), self.session().and_then(|s| s.model().objects.get(&object).cloned())) else { return };
        let (a, b) = (self.canvas.to_screen([e.x, e.y]), self.canvas.to_screen([e.x + e.width, e.y + e.height]));
        let r = Rect::from_two_pos(a, b);
        // around a small one there's no room for them
        if o.kind == ObjectKind::Group || r.width() < 60.0 || r.height() < 40.0 || self.architecture.motion.is_loose(&placement) {
            return;
        }
        let m = r.center();
        let name = [("name", &*o.name)];
        let sides = [
            (pos2(r.right(), m.y), vec2(1.0, 0.0), fill("arch.plus_right", "Connect {name}, from its right side", &name)),
            (pos2(m.x, r.bottom()), vec2(0.0, 1.0), fill("arch.plus_bottom", "Connect {name}, from below", &name)),
            (pos2(r.left(), m.y), vec2(-1.0, 0.0), fill("arch.plus_left", "Connect {name}, from its left side", &name)),
            (pos2(m.x, r.top()), vec2(0.0, -1.0), fill("arch.plus_top", "Connect {name}, from above", &name)),
        ];
        let mut begin = None;
        for (i, (edge, way, label)) in sides.into_iter().enumerate() {
            let at = edge + way * AWAY;
            let spot = Rect::from_center_size(at, vec2(22.0, 22.0));
            if !self.canvas.free_rect().contains_rect(spot) {
                continue;
            }
            let resp = ui.interact(spot, egui::Id::unique(("plus", &placement, i)), Sense::click_and_drag());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &label));
            let (hot, v) = (resp.hovered() || resp.has_focus(), ui.visuals());
            let ink = accent(v.dark_mode);
            let (ground, mark) = if hot { (ink, if v.dark_mode { Color32::from_rgb(0x12, 0x12, 0x12) } else { Color32::WHITE }) } else { (v.panel_fill, ink) };
            ui.painter().circle(at, if hot { 10.0 } else { 8.5 }, ground, egui::Stroke::new(1.2, ink));
            icons::paint(ui.painter(), Rect::from_center_size(at, vec2(13.0, 13.0)), icons::PLUS, mark, 1.8);
            self.architecture.marks.push((placement.clone(), spot));
            if resp.drag_started() {
                begin = Some((edge - way * 4.0, true));
            } else if resp.clicked() {
                begin = Some((edge + way * 150.0, false));
            }
            resp.on_hover_text(t("arch.plus_about", "Drag to what it's connected with, or click to choose that"));
        }
        match begin {
            Some((from, true)) => {
                // from here on it's a line like any other that's drawn
                let held = ui.input(|i| i.modifiers);
                self.architecture.from_edge = true;
                self.tool = Tool::Arrow;
                self.press_at(from, held, ui.input(|i| i.pointer.latest_pos()));
            }
            Some((to, false)) => {
                let at: Pt = self.canvas.to_scene(to);
                self.ask_other_end_at(Some(at));
            }
            None => {}
        }
    }

    /// Whether the pointer or the keyboard asks for the list at a mark.
    pub(super) fn note_mark(&mut self, ui: &Ui, resp: &egui::Response, placement: &str) {
        let now = self.canvas.time;
        let l = &mut self.architecture.inside_list;
        if resp.has_focus() && ui.input(|i| i.key_pressed(Key::ArrowDown)) || resp.secondary_clicked() {
            (l.open, l.asked, l.fresh) = (Some(placement.into()), true, true);
        }
        if !resp.hovered() {
            if l.over.as_ref().is_some_and(|o| o.0 == placement) {
                l.over = None;
            }
            return;
        }
        match &l.over {
            Some((p, since)) if p == placement => {
                if now - since > REST && l.open.as_deref() != Some(placement) {
                    (l.open, l.asked, l.fresh) = (Some(placement.into()), false, false);
                }
            }
            _ => l.over = Some((placement.into(), now)),
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(120));
    }

    /// The diagrams inside the object whose mark is at a place, with the one it leads to from here.
    pub(super) fn show_inside_list(&mut self, ctx: &Context, placement: &str, object: &str, mark: Rect) {
        if self.architecture.inside_list.open.as_deref() != Some(placement) {
            return;
        }
        let (Some(s), Some(d)) = (self.session(), self.diagram()) else { return };
        let m = s.model().clone();
        let Some(of) = m.objects.get(object).map(|o| m.meant(o).clone()) else { return };
        let inside = s.graph().inside(&m, &of.id).to_vec();
        if inside.is_empty() {
            self.architecture.inside_list.open = None;
            return;
        }
        let first = inside[0].clone();
        let chosen = d.landings.get(&of.id).filter(|l| inside.contains(l)).cloned();
        let leads = chosen.clone().unwrap_or_else(|| first.clone());
        let mut fresh = std::mem::take(&mut self.architecture.inside_list.fresh);
        let (mut go, mut lead, mut new) = (None, None, false);
        let area = egui::Area::new(egui::Id::unique("diagrams inside")).order(egui::Order::Foreground).fixed_pos(mark.left_bottom() + vec2(0.0, 2.0));
        let shown = area.constrain_to(ctx.content_rect().shrink(8.0)).show(ctx, |ui| {
            island(ui).inner_margin(8).show(ui, |ui| {
                ui.set_width(270.0);
                ui.spacing_mut().item_spacing.y = 2.0;
                let title = fill("arch.diagrams_inside", "Diagrams inside {name}", &[("name", &of.name)]);
                ui.add(egui::Label::new(RichText::new(title).size(12.5).strong()).truncate());
                egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                    for id in &inside {
                        let Some(x) = m.diagrams.get(id) else { continue };
                        let on = *id == leads;
                        let about = match (on, chosen.is_some()) {
                            (true, true) => format!("{} · {}", level_word(x.level), t("arch.opens_from_here", "Opens from here")),
                            (true, false) => format!("{} · {}", level_word(x.level), t("arch.opens_first", "Opens first")),
                            _ => level_word(x.level).to_string(),
                        };
                        ui.horizontal(|ui| {
                            let (r, resp) = ui.allocate_exact_size(vec2(236.0, 38.0), Sense::click());
                            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, format!("{}, {about}", x.name)));
                            let v = ui.visuals();
                            if on || resp.hovered() || resp.has_focus() {
                                ui.painter().rect_filled(r, 6.0, if on { v.widgets.active.bg_fill } else { v.widgets.inactive.bg_fill });
                            }
                            let line = |a: f32, b: f32| Rect::from_min_max(pos2(r.left() + 8.0, r.top() + a), pos2(r.right() - 6.0, r.top() + b));
                            super::table::cell(ui.painter(), line(2.0, 20.0), &visual(&x.name), v.text_color(), 13.0);
                            super::table::cell(ui.painter(), line(19.0, 36.0), &visual(&about), v.weak_text_color(), 11.5);
                            // not while the arrow that opened it is pressed, as that goes on to the next one
                            if fresh && !ui.input(|i| i.key_pressed(Key::ArrowDown)) {
                                fresh = false;
                                resp.request_focus();
                            }
                            if resp.clicked() {
                                go = Some(id.clone());
                            }
                            if !self.view && !on {
                                let label = fill("arch.lead_there", "Have it open {name} from this diagram", &[("name", &x.name)]);
                                if icon_button(ui, icons::STAR, &label, false, true, 24.0, "").clicked() {
                                    lead = Some(if *id == first { Value::Null } else { json!(id) });
                                }
                            }
                        });
                    }
                });
                if !self.view {
                    ui.separator();
                    new = item(ui, t("arch.new_diagram", "New diagram…"), "");
                }
            });
        });
        self.architecture.inside_list.fresh = fresh;
        // a way between the two that the pointer takes counts as being on them
        let near = shown.response.rect.union(mark).expand(6.0);
        let (p, pressed, given_up) = ctx.input(|i| (i.pointer.latest_pos(), i.pointer.any_pressed(), i.key_pressed(Key::Escape)));
        let left = p.is_some_and(|p| !near.contains(p)) && (pressed || !self.architecture.inside_list.asked);
        if left || given_up || go.is_some() || lead.is_some() || new {
            (self.architecture.inside_list.open, self.architecture.inside_list.over) = (None, None);
        }
        if new && let Some(level) = m.usual_level(&of.id) {
            self.ask_new_diagram(&of, level);
        } else if let Some(to) = lead {
            self.lead_to(&of.id, to);
        } else if let Some(id) = go {
            self.show_diagram(&id);
        }
    }

    /// Has going into an object from this diagram lead to one of those in there, or to the first.
    pub(super) fn lead_to(&mut self, object: &str, to: Value) {
        let Some(d) = self.diagram() else { return };
        let selected = self.ed.selected.clone();
        self.patch("Change where it leads", Kind::Diagram, &d.id, json!({ "landings": { object: to } }));
        self.ed.selected = selected;
    }
}
