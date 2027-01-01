//! Asks what shapes stand for that are only drawn, one by one.

use super::inspector::{Picked, parent_name, pick, search_pick};
use super::{App, ArchitectureDialog, kind_word, kinds_for, parent_for};
use crate::app::Dialog;
use crate::architecture::{Candidate, Choice, Id, Kind, Line, ObjectKind, candidates, convert_sketches, would};
use crate::embed;
use crate::lang::{fill, t, visual};
use crate::model::{Element, Scene, new_id, now_ms};
use crate::ui::{bad, first_button};
use egui::{Context, RichText, Ui, vec2};
use std::collections::HashMap;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct Shapes {
    pub found: Vec<Candidate>,
    pub lines: Vec<Line>,
    pub choices: HashMap<Id, Choice>,
    /// Whether arrows between objects become connections.
    pub connect: bool,
    pub problem: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum As {
    Sketch,
    New,
    Known,
}

impl App {
    /// Asks what the shapes on this diagram stand for: those that are selected, or all of them.
    pub fn ask_shapes(&mut self) {
        self.settle();
        let selected = self.ed.selected.clone();
        self.ask_what(|e| selected.is_empty() || selected.contains(&e.id));
    }

    fn ask_what(&mut self, which: impl Fn(&Element) -> bool) {
        let (Some(s), Some(d)) = (self.session(), self.diagram()) else { return self.tell_nowhere() };
        let drawn: Vec<Element> = d.under.iter().chain(&d.drawing).cloned().collect();
        let (mut found, lines) = candidates(s.model(), &d, &s.project().id, &drawn);
        found.retain(|c| drawn.iter().any(|e| e.id == c.element && which(e)));
        if found.is_empty() {
            return self.tell(t("arch.no_shapes", "There are no shapes with a text here that could be objects"));
        }
        // only what was an object of this project is taken for one at first
        let known = |c: &Candidate| c.was.clone().map_or(Choice::Sketch, Choice::Known);
        let choices = found.iter().map(|c| (c.element.clone(), known(c))).collect();
        let shapes = Shapes { found, lines, choices, connect: true, problem: None };
        self.dialog = Some(Dialog::Architecture(ArchitectureDialog::Shapes(shapes)));
    }

    /// Puts a drawing on the diagram as it is, and asks what its shapes stand for.
    pub fn bring_in(&mut self, ctx: &Context, path: &Path) {
        if self.has_nowhere_to_draw() {
            return self.tell_nowhere();
        }
        let read = if embed::can_have(path) {
            crate::app::read_file(path).map_err(|e| e.to_string()).and_then(|b| embed::drawing(&b).ok_or_else(|| "there's no drawing in it".into()))
        } else {
            crate::app::read_text(path).map_err(|e| e.to_string())
        };
        match read.and_then(|t| Scene::parse(&t)) {
            Ok(scene) => self.bring_in_scene(scene),
            Err(e) => self.say(ctx, crate::app::cant_open(&crate::app::file_name(path), &e)),
        }
    }

    /// The same with one that's read already.
    pub(super) fn bring_in_scene(&mut self, scene: Scene) {
        self.settle();
        let scene = self.only_drawn(scene);
        let before: Vec<Id> = self.ed.elements().iter().map(|e| e.id.clone()).collect();
        let at = self.canvas.view_center();
        self.ed.paste(&scene, at);
        self.settle();
        self.ask_what(|e| !before.contains(&e.id));
    }

    /// Has the marks of exported objects not be taken for the real ones, but remember what they were.
    fn only_drawn(&self, mut scene: Scene) -> Scene {
        use crate::architecture::view::KEY;
        let mut kept: HashMap<Id, serde_json::Value> = HashMap::new();
        for e in &scene.elements {
            if let Some(m) = e.custom(KEY).filter(|m| m.get("project").is_some() && ["object", "connection", "of"].iter().any(|k| m.get(*k).is_some())) {
                let mut m = m.clone();
                if let Some(o) = m.as_object_mut() {
                    // without this it's nothing that's on a diagram
                    o.remove("placement");
                    o.remove("edge");
                    o.remove("role");
                }
                kept.insert(e.id.clone(), m);
            }
        }
        super::loosen(&mut scene, |_| false);
        for e in &mut scene.elements {
            if let Some(m) = kept.remove(&e.id) {
                std::sync::Arc::make_mut(e).set_custom(KEY, m);
            }
        }
        scene
    }

    /// Returns whether it stays open.
    pub(super) fn shapes_dialog(&mut self, ui: &mut Ui, s: &mut Shapes) -> bool {
        ui.set_width(620.0);
        ui.heading(t("arch.shapes", "What do these shapes stand for?"));
        let about = "All of them stay sketches unless you say otherwise. A shape that has the same name as an object isn't taken for it.";
        ui.label(RichText::new(t("arch.shapes_about", about)).size(12.0).weak());
        ui.add_space(4.0);
        let (Some(m), Some(d)) = (self.session().map(|s| s.model().clone()), self.diagram()) else { return false };
        let usual = super::c4::usual_kind(d.level);
        let ways = [
            (As::Sketch, t("arch.stays_sketch", "Stays a sketch").to_string()),
            (As::New, t("arch.new_object", "New object").into()),
            (As::Known, t("arch.known_object", "Object in the model").into()),
        ];
        let kinds: Vec<(ObjectKind, String)> = kinds_for(d.level).into_iter().map(|k| (k, kind_word(k).to_string())).collect();
        ui.horizontal(|ui| {
            if ui.button(t("arch.all_new", "All new objects")).clicked() {
                // what's known to be one without having a name of its own stays that
                for c in s.found.iter().filter(|c| !c.text.is_empty()) {
                    let kind = c.kind.filter(|k| kinds.iter().any(|x| x.0 == *k)).unwrap_or(usual);
                    s.choices.insert(c.element.clone(), Choice::New { name: c.text.clone(), kind });
                }
                s.problem = None;
            }
            if ui.button(t("arch.all_sketches", "All stay sketches")).clicked() {
                s.choices.values_mut().for_each(|c| *c = Choice::Sketch);
                s.problem = None;
            }
        });
        ui.add_space(4.0);
        egui::ScrollArea::vertical().max_height(320.0).auto_shrink([false, true]).show(ui, |ui| {
            for c in &s.found {
                ui.push_id(&c.element, |ui| {
                    ui.horizontal(|ui| {
                        let name = match &c.was {
                            _ if !c.text.is_empty() => visual(&c.text),
                            Some(o) => visual(&m.name_of(Kind::Object, o)),
                            None => t("arch.no_text", "Without a text").to_string(),
                        };
                        ui.scope(|ui| {
                            ui.set_width(170.0);
                            ui.vertical(|ui| {
                                ui.add(egui::Label::new(RichText::new(name).size(13.0)).truncate());
                                if !c.alike.is_empty() {
                                    let like = fill("arch.alike", "Same name in the model: {count}", &[("count", &c.alike.len().to_string())]);
                                    ui.label(RichText::new(like).size(11.0).weak());
                                }
                            });
                        });
                        let choice = s.choices.entry(c.element.clone()).or_default();
                        let now = match choice {
                            Choice::Sketch => As::Sketch,
                            Choice::New { .. } => As::New,
                            Choice::Known(_) => As::Known,
                        };
                        ui.scope(|ui| {
                            ui.set_max_width(170.0);
                            let label = fill("arch.stands_for", "{name} is", &[("name", &c.text)]);
                            if let Some(w) = pick(ui, "as", &label, &now, &ways) {
                                *choice = match w {
                                    As::Sketch => Choice::Sketch,
                                    As::New => {
                                        let kind = c.kind.filter(|k| kinds.iter().any(|x| x.0 == *k)).unwrap_or(usual);
                                        Choice::New { name: c.text.clone(), kind }
                                    }
                                    As::Known => Choice::Known(c.was.clone().or_else(|| c.alike.first().cloned()).unwrap_or_default()),
                                };
                                s.problem = None;
                            }
                        });
                        match choice {
                            Choice::Sketch => {}
                            Choice::New { name, kind } => {
                                let e = ui.add(egui::TextEdit::singleline(name).desired_width(110.0));
                                e.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, fill("arch.name_for", "Name for {name}", &[("name", &c.text)])));
                                if let Some(k) = pick(ui, "kind", t("arch.type", "Type"), &kind.clone(), &kinds) {
                                    *kind = k;
                                }
                            }
                            Choice::Known(o) => {
                                let fits = m.objects.values().filter(|x| d.level.shows(x.kind) && x.id != d.scope && d.environment.as_ref().is_none_or(|e| x.domain == *e));
                                let all = fits.map(|x| (x.id.clone(), parent_name(&m, x))).collect();
                                let none = t("arch.choose_one", "Choose one");
                                if let Some(Picked::One(x)) = search_pick(ui, &format!("known {}", c.element), &fill("arch.object_for", "Object for {name}", &[("name", &c.text)]), Some(o), none, all, false) {
                                    *o = x;
                                    s.problem = None;
                                }
                            }
                        }
                    });
                });
            }
        });
        if !s.lines.is_empty() {
            let n = s.lines.len().to_string();
            ui.checkbox(&mut s.connect, fill("arch.arrows_connect", "Arrows between objects become connections ({count})", &[("count", &n)]));
        }
        if let Some(p) = &s.problem {
            ui.colored_label(bad(ui), visual(p));
        }
        ui.add_space(6.0);
        let mut keep = true;
        ui.horizontal(|ui| {
            let some = s.choices.values().any(|c| *c != Choice::Sketch);
            let unsaid = s.choices.values().any(|c| matches!(c, Choice::Known(o) if !m.objects.contains_key(o)));
            if ui.add_enabled_ui(some && !unsaid, |ui| first_button(ui, t("arch.make_objects", "Make objects"), vec2(120.0, 28.0)).clicked()).inner {
                let project = self.session().map(|s| s.project().id.clone()).unwrap_or_default();
                let commands = convert_sketches(&m, &d, &project, &s.choices, s.connect, &|k| parent_for(&m, &d, k), &mut new_id);
                match would(&m, &commands, now_ms()) {
                    Err(e) => s.problem = Some(e.message),
                    Ok(_) => {
                        keep = false;
                        self.carry_out("Make objects of shapes", commands);
                    }
                }
            }
            keep &= !ui.button(t("arch.leave_all", "Leave them all")).clicked();
        });
        keep
    }
}
