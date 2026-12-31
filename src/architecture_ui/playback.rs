//! Telling a flow: the bar at the bottom, and the numbers and highlights on the diagram. Nothing here changes the project.

use super::flows::{Chosen, about, along, badge_width, paint_badge, step_icon, step_name, step_word, trouble_text};
use crate::app::{App, Tool};
use crate::architecture::flows::{self, Along, Closed, Lit, Player};
use crate::architecture::overlay::Overlay;
use crate::architecture::{Flow, Id, Kind, Model, Step, StepKind};
use crate::editor::Ids;
use crate::geom::{Bounds, Pt, add};
use crate::icons;
use crate::keys::Action;
use crate::lang::{fill, t, visual};
use crate::shape;
use crate::ui::{bad, accent, first_button, icon_button, island, with_keys, wrapped};
use egui::{Align2, Color32, Context, Key, Pos2, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// A number with words after it.
const TITLES: &str = "O5.5 10 3.5 3.5 M11.5 7.5 L18 7.5 M11.5 12.5 L16 12.5";
/// How wide a title gets on the diagram.
const TITLE: f32 = 190.0;

/// What was there before the flow was told.
struct Before {
    diagram: Id,
    view: (Pt, f64),
    selected: Ids,
    trail: Vec<Id>,
    left: HashMap<Id, ((Pt, f64), Ids)>,
    only_looks: bool,
    overlay: Overlay,
}

/// A flow that's being told.
pub(crate) struct Playing {
    pub(super) player: Player,
    project: u64,
    /// Whether what the step shows is still to be brought in view.
    pub(super) look: bool,
    /// How large the diagram was before it was made smaller to have all in view, and how large it is since.
    smaller: Option<(f64, f64)>,
    /// How high the bar was the last time.
    height: f32,
    details: bool,
    names: bool,
    /// Whether the title of the step is next to its number on the diagram. With `all` it's those of all steps.
    titles: bool,
    /// Nothing is dimmed, and all numbers are the same.
    all: bool,
    pub(super) by_itself: super::autoplay::ByItself,
    before: Before,
}

/// A way on that was clicked.
type Move = Box<dyn FnOnce(&mut Player, &Model) -> bool>;

impl App {
    /// Tells a flow of the diagram in front, from its start or from a step.
    pub fn play_flow(&mut self, id: &str, at: Option<&str>) {
        self.settle();
        self.stop_flow(true);
        let (Some(s), Some(v)) = (self.session(), &self.arch) else { return };
        let (Some(diagram), Some(mut player)) = (v.diagram.clone(), Player::new(s.model(), id)) else { return };
        if at.is_some_and(|at| !player.jump(s.model(), at)) {
            return;
        }
        let before = Before {
            diagram,
            view: self.canvas.view(),
            selected: self.ed.selected.clone(),
            trail: v.trail.clone(),
            left: v.left.clone(),
            only_looks: self.view,
            overlay: self.architecture.filters.overlay.clone(),
        };
        let project = v.project;
        self.architecture.chooser = None;
        self.architecture.flows.playing = Some(Playing { player, project, look: true, smaller: None, height: 140.0, details: true, names: true, titles: true, all: false, by_itself: Default::default(), before });
        self.ed.selected.clear();
        self.tool = Tool::Select;
        self.view = true;
        self.follow_player();
    }

    /// Goes from writing a flow to playing it from the step that's chosen, and from playing it to the step that's told. Without a flow
    /// in front it plays the first one of the diagram.
    pub fn play_or_edit(&mut self) {
        if let Some(p) = &self.architecture.flows.playing {
            let (id, at) = (p.player.flow().to_string(), p.player.at().to_string());
            self.stop_flow(true);
            self.edit_flow(&id);
            return self.choose_step(&at);
        }
        let here = self.session().zip(self.diagram()).map(|(s, d)| super::flows::flows_of(s.model(), &d.id)).unwrap_or_default();
        let f = self.architecture.flows.editing.as_ref().and_then(|e| here.iter().find(|f| f.id == *e)).or(here.first()).cloned();
        let Some(f) = f else { return self.tell(t("arch.no_flow_here", "There's no flow on this diagram yet")) };
        if f.steps.is_empty() {
            self.edit_flow(&f.id);
            return self.tell(t("arch.no_steps_yet", "It has no steps yet"));
        }
        let at = match &self.architecture.flows.chosen {
            Some(Chosen::Step(s)) if flows::step(&f.steps, s).is_some() => Some(s.clone()),
            _ => None,
        };
        self.play_flow(&f.id, at.as_deref());
    }

    /// Whether a flow is being told.
    pub fn is_playing(&self) -> bool {
        self.architecture.flows.playing.is_some()
    }

    /// The step that's told now.
    pub fn told_step(&self) -> Option<Arc<Step>> {
        let p = self.architecture.flows.playing.as_ref()?;
        p.player.step(self.session()?.model()).cloned().map(Arc::new)
    }

    /// Ends telling a flow. With `back` the same is in view and selected as before it.
    pub fn stop_flow(&mut self, back: bool) {
        let Some(p) = self.architecture.flows.playing.take() else { return };
        self.view = p.before.only_looks;
        self.architecture.filters.reveal = false;
        if self.architecture.flows.editing.as_deref() == Some(p.player.flow()) {
            self.architecture.flows.chosen = Some(Chosen::Step(p.player.at().into()));
        }
        if !back || self.arch.as_ref().is_none_or(|v| v.project != p.project) {
            return;
        }
        let there = self.session().is_some_and(|s| s.model().diagrams.contains_key(&p.before.diagram));
        if !there {
            return;
        }
        // what was filtered before is again, whatever was done meanwhile
        self.architecture.filters.restore(p.before.overlay, p.project, &p.before.diagram);
        if self.arch.as_ref().and_then(|v| v.diagram.as_ref()) != Some(&p.before.diagram) {
            self.enter(&p.before.diagram);
        }
        if let Some(v) = &mut self.arch {
            (v.trail, v.left) = (p.before.trail, p.before.left);
        }
        self.canvas.show_at(p.before.view);
        self.ed.selected = p.before.selected.into_iter().filter(|i| self.ed.get(i).is_some()).collect();
    }

    /// Ends it if the user went elsewhere, or what it was at is gone.
    pub(super) fn look_after_playing(&mut self) {
        let Some(p) = &self.architecture.flows.playing else { return };
        let v = self.arch.as_ref().filter(|v| v.project == p.project);
        let valid = v.zip(self.session()).is_some_and(|(_, s)| p.player.is_valid(s.model()));
        let on = self.session().and_then(|s| Some(s.model().flows.get(p.player.flow())?.diagram.clone()));
        let here = valid && v.and_then(|v| v.diagram.clone()) == on;
        if !here {
            self.stop_flow(false);
        } else if self.page().is_some() || !self.view {
            self.stop_flow(true);
        }
    }

    /// Moves in the flow. Does nothing if that isn't possible.
    pub(super) fn move_player(&mut self, f: impl FnOnce(&mut Player, &Model) -> bool) {
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        if let Some(p) = &mut self.architecture.flows.playing
            && f(&mut p.player, &m)
        {
            p.look = true;
            p.by_itself.begin();
            self.follow_player();
        }
    }

    pub fn jump_to_step(&mut self, id: &str) {
        self.move_player(|p, m| p.jump(m, id));
    }

    /// Has the diagram of the flow that's told be in front.
    fn follow_player(&mut self) {
        let (Some(p), Some(s)) = (&self.architecture.flows.playing, self.session()) else { return };
        let Some(on) = s.model().flows.get(p.player.flow()).map(|f| f.diagram.clone()) else { return };
        if self.arch.as_ref().and_then(|v| v.diagram.as_ref()) != Some(&on) {
            self.show_diagram(&on);
            self.ed.selected.clear();
        }
    }

    pub(super) fn playing_key(&mut self, key: Key, physical: Option<Key>, m: egui::Modifiers) -> bool {
        if self.prefs.keys.find(key, physical, m) == Some(Action::PlayFlow) {
            self.play_or_edit();
            return true;
        }
        if m.is_none() {
            match key {
                Key::P => self.set_playing_by_itself(!self.plays_by_itself()),
                Key::Space if self.plays_by_itself() => self.set_playing_by_itself(false),
                Key::ArrowRight | Key::ArrowDown | Key::PageDown | Key::Space => self.move_player(|p, m| p.next(m)),
                Key::ArrowLeft | Key::ArrowUp | Key::PageUp => self.move_player(|p, _| p.previous()),
                Key::Enter => {
                    let follows = self.session().zip(self.architecture.flows.playing.as_ref()).is_some_and(|(s, p)| p.player.leads_to(s.model()).is_ok());
                    self.move_player(|p, m| if follows { p.follow(m) } else { p.next(m) });
                }
                Key::Escape => self.stop_flow(true),
                _ => return self.is_for_the_flow(key, physical, m),
            }
            return true;
        }
        self.is_for_the_flow(key, physical, m)
    }

    /// Only what doesn't get in the way works as always.
    fn is_for_the_flow(&self, key: Key, physical: Option<Key>, m: egui::Modifiers) -> bool {
        let a = self.prefs.keys.find(key, physical, m);
        a.is_none_or(|a| !a.works_in_view_mode() || matches!(a, Action::View | Action::Present | Action::Tool(_)))
    }

    // ---------------------------------------------------------------- bar

    pub(super) fn show_playback(&mut self, ctx: &Context, left: f32, right: f32) {
        self.run_flow(ctx);
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let Some(p) = &self.architecture.flows.playing else { return };
        let Some((f, s)) = m.flows.get(p.player.flow()).cloned().zip(p.player.step(&m).cloned()) else { return };
        let panel = if self.shows_flows() && !self.prefs.zen { super::flows::WIDTH + 12.0 } else { 0.0 };
        let room = ctx.content_rect().width() - left - right - panel;
        // what's at the bottom there is in the way of a wide one
        let low = if room < 1000.0 { -60.0 } else { -12.0 };
        let area = egui::Area::new(egui::Id::unique("playback")).anchor(Align2::CENTER_BOTTOM, vec2((left - right - panel) / 2.0, low));
        let shown = area.constrain(true).show(ctx, |ui| {
            island(ui).inner_margin(10).show(ui, |ui| {
                ui.set_width((room - 48.0).clamp(300.0, 560.0));
                ui.spacing_mut().item_spacing = vec2(4.0, 5.0);
                self.playback_bar(ui, &m, &f, &s);
            });
        });
        if let Some(p) = &mut self.architecture.flows.playing {
            p.height = shown.response.rect.height() - low;
        }
    }

    fn playback_bar(&mut self, ui: &mut Ui, m: &Model, f: &Arc<Flow>, s: &Step) {
        let numbers = flows::numbers(&f.steps);
        let Some(p) = &self.architecture.flows.playing else { return };
        let (has_next, has_previous) = (p.player.has_next(m), p.player.has_previous());
        let (details, names, titles, all) = (p.details, p.names, p.titles, p.all);
        ui.horizontal(|ui| {
            if icon_button(ui, icons::CHEVRON_BACK, &with_keys(t("arch.previous_step", "Previous step"), "Left"), false, has_previous, 30.0, "").clicked() {
                self.move_player(|p, _| p.previous());
            }
            if icon_button(ui, icons::CHEVRON, &with_keys(t("arch.next_step", "Next step"), "Right"), false, has_next, 30.0, "").clicked() {
                self.move_player(|p, m| p.next(m));
            }
            self.by_itself_buttons(ui, m, s);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 1.0;
                if icon_button(ui, icons::CLOSE, &with_keys(t("arch.stop_playing", "Stop playing"), "Escape"), false, true, 30.0, "").clicked() {
                    return self.stop_flow(true);
                }
                let back = with_keys(t("arch.to_its_steps", "Change its steps"), &self.keys(Action::PlayFlow));
                if !self.architecture.flows.playing.as_ref().is_some_and(|p| p.before.only_looks) && icon_button(ui, icons::PENCIL, &back, false, true, 30.0, "").clicked() {
                    return self.play_or_edit();
                }
                let toggles = [
                    (icons::EYE, t("arch.show_all_steps", "Show everything"), all),
                    (TITLES, t("arch.titles_there", "Titles on the diagram"), titles),
                    (icons::TEXT, t("arch.connection_names", "Names of connections"), names),
                    (icons::LEFT, t("arch.show_details", "Details"), details),
                ];
                for (i, (icon, label, on)) in toggles.into_iter().enumerate() {
                    if icon_button(ui, icon, label, on, true, 30.0, "").clicked()
                        && let Some(p) = &mut self.architecture.flows.playing
                    {
                        let which = [&mut p.all, &mut p.titles, &mut p.names, &mut p.details].into_iter().nth(i).expect("one of four");
                        *which = !*which;
                    }
                }
                ui.separator();
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    let number = &numbers[&s.id];
                    let (r, _) = ui.allocate_exact_size(vec2(badge_width(ui, number), 19.0), Sense::hover());
                    paint_badge(ui.painter(), r, number, true, ui.visuals());
                    ui.add_space(5.0);
                    let title = visual(&step_name(m, s));
                    let label = ui.add(egui::Label::new(RichText::new(&title).size(15.0).strong()).truncate());
                    label.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, fill("arch.now_at", "Now at {n}: {name}", &[("n", number), ("name", &title)])));
                });
            });
        });
        self.what_it_shows(ui, m, s, names);
        if let Some(x) = flows::trouble(m, f, s) {
            ui.colored_label(bad(ui), RichText::new(trouble_text(&s.kind, x)).size(12.5));
        }
        self.warn_of_filters(ui, m);
        if details && !s.detail.is_empty() {
            egui::ScrollArea::vertical().id_salt(&s.id).max_height(130.0).show(ui, |ui| {
                ui.set_width(ui.available_width());
                wrapped(ui, &s.detail, |t| t.size(13.5));
            });
        }
        self.ways_on(ui, m, f, s, &numbers);
    }

    /// The placements and edges that the step that's told is about.
    pub(super) fn parts_of_step(&self) -> Vec<Id> {
        let (Some(p), Some(s)) = (&self.architecture.flows.playing, self.session()) else { return vec![] };
        let m = s.model();
        let Some((f, s)) = m.flows.get(p.player.flow()).zip(p.player.step(m)) else { return vec![] };
        let lit = flows::lit(m, f, s);
        lit.placements.into_iter().chain(lit.edges.into_keys()).collect()
    }

    /// Tells if what the step is about can't be seen, and offers to show it for as long as the flow is told.
    fn warn_of_filters(&mut self, ui: &mut Ui, m: &Model) {
        let hidden = self.hidden_parts_of_step();
        let (Some(d), false) = (self.diagram(), hidden.is_empty()) else { return };
        let mut names: Vec<String> = hidden.iter().filter_map(|p| Some(m.name_of(Kind::Object, &d.placements.get(p)?.object))).collect();
        if names.is_empty() {
            names = hidden.iter().filter_map(|e| Some(super::connection_name(m, &d.edges.get(e)?.connection))).collect();
        }
        ui.horizontal(|ui| {
            let mut on = self.architecture.filters.reveal;
            if ui.checkbox(&mut on, t("arch.reveal", "Show what steps need")).on_hover_text(t("arch.reveal_about", "Only while the flow is told. The filters stay as they are.")).changed() {
                self.architecture.filters.reveal = on;
            }
            let text = fill("arch.step_hidden", "Filters hide {names}", &[("names", &names.join(", "))]);
            ui.add(egui::Label::new(RichText::new(text).size(12.5).color(bad(ui))).truncate());
        });
    }

    /// The kind of step, and who has to do with it.
    fn what_it_shows(&self, ui: &mut Ui, m: &Model, s: &Step, names: bool) {
        ui.horizontal(|ui| {
            let ink = ui.visuals().weak_text_color();
            let (r, _) = ui.allocate_exact_size(vec2(15.0, 15.0), Sense::hover());
            icons::paint(ui.painter(), r, step_icon(&s.kind), ink, 1.2);
            let mut text = step_word(&s.kind).to_string();
            let who = about(m, &s.kind);
            if !who.is_empty() && !matches!(s.kind, StepKind::Subflow { .. }) {
                text = format!("{text}  ·  {who}");
            }
            let along = along(m, &s.kind);
            if names && !along.is_empty() {
                text = format!("{text}  ·  {along}");
            }
            ui.add(egui::Label::new(RichText::new(visual(&text)).size(12.5).color(ink)).truncate());
        });
    }

    /// Where it can go on from here, other than just to the next step.
    fn ways_on(&mut self, ui: &mut Ui, m: &Model, f: &Arc<Flow>, s: &Step, numbers: &BTreeMap<Id, String>) {
        let Some(p) = &self.architecture.flows.playing else { return };
        let player = p.player.clone();
        let mut wanted: Option<Move> = None;
        let height = 28.0;
        if s.has_paths() {
            let parallel = matches!(s.kind, StepKind::Parallel { .. });
            let about = match parallel {
                true => t("arch.all_taken", "These happen at once. Look at them one by one:"),
                false if self.waits_for_a_choice() => t("arch.choose_to_go_on", "Choose one, and it goes on by itself:"),
                false => t("arch.one_taken", "One of these is taken:"),
            };
            ui.label(RichText::new(about).size(12.5).weak());
            ui.horizontal_wrapped(|ui| {
                for x in s.paths() {
                    let number = &numbers[&x.id];
                    let name = if x.name.is_empty() { t("arch.unnamed_path", "Path without a name").into() } else { x.name.clone() };
                    let seen = if parallel { player.has_seen(&x.id) } else { player.chosen(&s.id) == Some(&x.id) };
                    let text = RichText::new(format!("{number}  {}", visual(&name))).size(13.0);
                    let b = ui.add(egui::Button::new(text).selected(seen).min_size(vec2(0.0, height)));
                    b.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, seen, fill("arch.take_path", "Take {n}: {name}", &[("n", number), ("name", &name)])));
                    if b.clicked() {
                        let id = x.id.clone();
                        wanted = Some(Box::new(move |p, m| p.take(m, &id)));
                    }
                }
            });
        }
        if let StepKind::Subflow { flow } = &s.kind {
            match player.leads_to(m) {
                Ok(to) => {
                    let n = flows::all(&to.steps).len();
                    let first = to.steps.first().map(|s| step_name(m, s)).unwrap_or_default();
                    let steps = if n == 1 { t("arch.one_step", "1 step").into() } else { fill("arch.n_steps", "{n} steps", &[("n", &n.to_string())]) };
                    let on = m.name_of(Kind::Diagram, &to.diagram);
                    let values = [("name", &*to.name), ("diagram", &*on), ("steps", &*steps), ("first", &*first)];
                    let text = fill("arch.flow_preview", "“{name}” on the diagram “{diagram}” has {steps} and starts with “{first}”.", &values);
                    ui.label(RichText::new(text).size(13.0));
                    if !to.description.is_empty() {
                        wrapped(ui, &to.description, |t| t.size(12.5).weak());
                    }
                }
                Err(why) => {
                    let name = flow.as_ref().and_then(|f| m.flows.get(f)).map(|f| f.name.clone()).unwrap_or_default();
                    let text = match why {
                        Closed::Empty => fill("arch.flow_empty", "“{name}” has no steps yet, so it can only be skipped.", &[("name", &name)]),
                        Closed::Within => fill("arch.flow_within", "“{name}” is being told already, so it can only be skipped.", &[("name", &name)]),
                        // that's said above
                        Closed::Unset | Closed::Gone => String::new(),
                    };
                    if !text.is_empty() {
                        ui.label(RichText::new(text).size(13.0));
                    }
                }
            }
            ui.horizontal(|ui| {
                if player.leads_to(m).is_ok() && first_button(ui, t("arch.follow", "Follow it"), vec2(96.0, height)).clicked() {
                    wanted = Some(Box::new(|p, m| p.follow(m)));
                }
                let skip = egui::Button::new(t("arch.skip_it", "Skip it")).min_size(vec2(80.0, height));
                if ui.add_enabled(player.has_next(m), skip).clicked() {
                    wanted = Some(Box::new(|p, m| p.next(m)));
                }
            });
        }
        let within = player.parallel(m).cloned();
        let from = player.from().and_then(|id| m.flows.get(id)).cloned();
        if within.is_some() || from.is_some() {
            ui.horizontal_wrapped(|ui| {
                if let Some(x) = &within {
                    let on = flows::around(&f.steps, &s.id).into_iter().rfind(|a| a.0.id == x.id).map(|a| a.1);
                    if let Some(on) = on {
                        let name = if on.name.is_empty() { t("arch.unnamed_path", "Path without a name").into() } else { visual(&on.name) };
                        ui.label(RichText::new(format!("{}  {name}", numbers[&on.id])).size(12.5).weak());
                    }
                    let b = egui::Button::new(RichText::new(t("arch.rejoin", "Go on after these paths")).size(13.0)).min_size(vec2(0.0, height));
                    if ui.add(b).clicked() {
                        wanted = Some(Box::new(|p, m| p.rejoin(m)));
                    }
                }
                if let Some(x) = &from {
                    let label = fill("arch.return_to", "Return to “{name}”", &[("name", &x.name)]);
                    if ui.add(egui::Button::new(RichText::new(label).size(13.0)).min_size(vec2(0.0, height))).clicked() {
                        wanted = Some(Box::new(|p, m| p.come_back(m)));
                    }
                }
            });
        }
        if let Some(f) = wanted {
            self.move_player(f);
        }
    }

    // ------------------------------------------------------- on the canvas

    /// The numbers of the steps on the diagram, and what the one that's told is about. True while a flow is told, as the
    /// other marks aren't shown then.
    pub(super) fn show_flow_marks(&mut self, ui: &mut Ui) -> bool {
        let playing = self.architecture.flows.playing.is_some();
        if !playing && (!self.shows_flows() || self.canvas.busy()) {
            return false;
        }
        let Some(m) = self.session().map(|s| s.model().clone()) else { return playing };
        let told = self.architecture.flows.playing.as_ref().map(|p| p.player.flow().to_string());
        let Some(f) = told.or(self.architecture.flows.editing.clone()).and_then(|f| m.flows.get(&f).cloned()) else { return playing };
        let now = match (&self.architecture.flows.playing, &self.architecture.flows.chosen) {
            (Some(p), _) => Some(p.player.at().to_string()),
            (None, Some(Chosen::Step(id))) => Some(id.clone()),
            _ => None,
        };
        let step = now.as_deref().and_then(|id| flows::step(&f.steps, id));
        let mut lit = step.map(|s| flows::lit(&m, &f, s)).unwrap_or_default();
        if !self.architecture.filters.reveal {
            lit.placements.retain(|p| !self.is_veiled(p));
            lit.edges.retain(|e, _| !self.is_veiled(e));
        }
        if self.architecture.flows.playing.as_ref().is_some_and(|p| p.look) {
            self.bring_in_view(ui, &lit);
        }
        let (dims, names) = self.architecture.flows.playing.as_ref().map_or((false, true), |p| (!p.all, p.names));
        if !lit.is_empty() {
            // at the start and end that's the whole journey, where frames around all would be too much
            let frames = !step.is_some_and(|s| matches!(s.kind, StepKind::Introduction | StepKind::Conclusion));
            self.paint_lit(ui, &lit, frames, dims, names);
            if let Some(s) = step.filter(|_| playing) {
                self.paint_message(ui, &lit, s);
            }
        }
        // those of the starting steps count as well, where several start at once
        let mut on: Vec<Id> = now.into_iter().collect();
        if let Some(s) = step.filter(|s| s.has_paths()) {
            on.extend(starts(s));
        }
        if let Some(id) = self.show_badges(ui, &m, &f, &on) {
            if playing {
                self.jump_to_step(&id);
            } else {
                self.settle();
                self.ed.selected.clear();
                self.architecture.flows.chosen = Some(Chosen::Step(id));
            }
        }
        playing
    }

    /// Where something of the diagram is, with its name.
    fn bounds_of_part(&self, id: &str) -> Option<Bounds> {
        let name = self.ed.get(&crate::architecture::view::name_id(id)).map(|e| shape::scene_bounds(e));
        let own = shape::scene_bounds(self.ed.get(id)?);
        Some(name.map_or(own, |n| own.union(n)))
    }

    fn bring_in_view(&mut self, ui: &Ui, lit: &Lit) {
        let panel = if self.shows_flows() && !self.prefs.zen { super::flows::WIDTH + 12.0 } else { 0.0 };
        let all = lit.placements.iter().chain(lit.edges.keys()).filter_map(|i| self.bounds_of_part(i)).reduce(Bounds::union);
        let Some(p) = &mut self.architecture.flows.playing else { return };
        p.look = false;
        let (smaller, low) = (p.smaller.take(), p.height);
        let Some(b) = all.map(|b| b.expand(10.0)) else { return };
        let free = self.canvas.free_rect();
        let free = Rect::from_min_max(free.min + vec2(16.0, 60.0), pos2(free.right() - panel - 16.0, free.bottom() - low - 12.0));
        if !free.is_positive() {
            return;
        }
        let (mut scroll, now) = self.canvas.view();
        // as large as it was, unless the user has changed that since
        let wanted = smaller.filter(|s| s.1 == now).map_or(now, |s| s.0);
        let fits = (free.width() as f64 / b.width().max(1.0)).min(free.height() as f64 / b.height().max(1.0));
        let zoom = wanted.min(fits).max(0.1);
        let middle = free.center() - self.canvas.rect.min;
        for (i, m) in [middle.x as f64, middle.y as f64].into_iter().enumerate() {
            scroll[i] += m / now - m / zoom;
        }
        // no further than it has to go
        let at = free.translate(-self.canvas.rect.min.to_vec2());
        for (i, (from, to, a, z)) in [(b.x1, b.x2, at.left(), at.right()), (b.y1, b.y2, at.top(), at.bottom())].into_iter().enumerate() {
            let (first, last) = (from - a as f64 / zoom, to - z as f64 / zoom);
            scroll[i] = scroll[i].min(first).max(last);
        }
        self.canvas.set_view((scroll, zoom));
        if let Some(p) = self.architecture.flows.playing.as_mut().filter(|_| zoom < wanted) {
            p.smaller = Some((wanted, zoom));
        }
        ui.ctx().request_repaint();
    }

    /// Dims all but these, and paints them with an accent.
    fn paint_lit(&self, ui: &Ui, lit: &Lit, frames: bool, dims: bool, names: bool) {
        let color = accent(ui.visuals().dark_mode);
        let on_screen = |b: Bounds| Rect::from_two_pos(self.canvas.to_screen([b.x1, b.y1]), self.canvas.to_screen([b.x2, b.y2]));
        let boxes: Vec<Rect> = lit.placements.iter().filter_map(|p| self.ed.get(p)).map(|e| on_screen(shape::scene_bounds(e))).collect();
        if dims {
            let mut holes = boxes.clone();
            for e in lit.edges.keys().filter(|_| names) {
                let label = self.ed.get(&crate::architecture::view::name_id(e));
                holes.extend(label.map(|e| on_screen(shape::scene_bounds(e)).expand(2.0)));
            }
            let paper = if self.prefs.dark { Color32::from_rgb(0x12, 0x12, 0x12) } else { Color32::WHITE };
            veil(ui.painter(), self.canvas.rect.intersect(ui.clip_rect()), &holes, paper.gamma_multiply(0.72));
        }
        let zoom = self.canvas.zoom as f32;
        for r in boxes.into_iter().filter(|_| frames) {
            ui.painter().rect_stroke(r.expand(3.0), 8.0 * zoom.min(1.5), Stroke::new(2.5, color), egui::StrokeKind::Outside);
        }
        for (id, along) in &lit.edges {
            let Some(e) = self.ed.get(id) else { continue };
            let label = self.ed.get(&crate::architecture::view::name_id(id)).map(|e| on_screen(shape::scene_bounds(e)));
            let mut pts: Vec<Pos2> = shape::centerline(e).into_iter().map(|p| self.canvas.to_screen(add(p, [e.x, e.y]))).collect();
            if *along == Along::Backward {
                pts.reverse();
            }
            let stroke = Stroke::new((2.8 * zoom).clamp(1.8, 5.0), color);
            // not over the name of the line
            for run in outside(&pts, label.filter(|_| names || !dims)) {
                ui.painter().add(egui::Shape::line(run, stroke));
            }
            arrowhead(ui.painter(), &pts, (13.0 * zoom).clamp(8.0, 22.0), color);
            if *along == Along::Both {
                pts.reverse();
                arrowhead(ui.painter(), &pts, (13.0 * zoom).clamp(8.0, 22.0), color);
            }
        }
    }

    /// The numbers where the steps happen. Gives the one that was clicked.
    fn show_badges(&mut self, ui: &mut Ui, m: &Model, f: &Flow, on: &[Id]) -> Option<Id> {
        let numbers = flows::numbers(&f.steps);
        let (titles, all) = self.architecture.flows.playing.as_ref().map_or((false, false), |p| (p.titles, p.all));
        // what's written next to a number, which then has a row of its own
        let title = |id: &Id, room: f32| {
            let s = flows::step(&f.steps, id).filter(|_| titles && (all || on.contains(id)))?;
            let job = egui::text::LayoutJob::simple(visual(&step_name(m, s)), egui::FontId::proportional(12.5), ui.visuals().text_color(), room);
            let job = egui::text::LayoutJob { wrap: egui::text::TextWrapping { max_width: room, max_rows: 1, break_anywhere: true, ..Default::default() }, ..job };
            Some(ui.painter().layout_job(job))
        };
        let mut clicked = None;
        for (at, steps) in flows::on_canvas(m, f) {
            let Some(e) = self.ed.get(&at).filter(|e| !self.ed.is_veiled(e)).cloned() else { continue };
            let own: Vec<f32> = steps.iter().map(|s| badge_width(ui, &numbers[s])).collect();
            // at a line it's kept from covering what's at its ends, as far as it's still read then
            let room = if e.has_points() { (e.width as f32 * self.canvas.zoom as f32 - 50.0).clamp(90.0, TITLE) } else { TITLE };
            let titles: Vec<Option<Arc<egui::Galley>>> = steps.iter().map(|s| title(s, room)).collect();
            let widths: Vec<f32> = own.iter().zip(&titles).map(|(w, t)| w + t.as_ref().map_or(0.0, |t| t.size().x + 13.0)).collect();
            // in rows of a few, and those with a title by themselves
            let mut rows: Vec<Vec<usize>> = vec![];
            for i in 0..steps.len() {
                match rows.last_mut().filter(|r| r.len() < 5 && titles[i].is_none() && titles[r[0]].is_none()) {
                    Some(r) => r.push(i),
                    None => rows.push(vec![i]),
                }
            }
            let height = rows.len() as f32 * 21.0;
            let is_line = e.has_points();
            let (middle, mut y) = if is_line {
                let label = self.ed.get(&crate::architecture::view::name_id(&at)).map(|t| shape::scene_bounds(t));
                match label {
                    Some(b) => (self.canvas.to_screen([b.center()[0], b.y1]).x, self.canvas.to_screen([0.0, b.y1]).y - height - 3.0),
                    None => {
                        let pts: Vec<Pt> = shape::centerline(&e);
                        let p = self.canvas.to_screen(add(middle_of(&pts), [e.x, e.y]));
                        (p.x, p.y - height / 2.0)
                    }
                }
            } else {
                // across the top edge, at its left
                let p = self.canvas.to_screen([e.x, e.y]);
                let widest = rows.iter().map(|r| r.iter().map(|i| widths[*i] + 3.0).sum::<f32>()).fold(0.0, f32::max);
                (p.x + 8.0 + widest / 2.0, p.y - height + 9.0)
            };
            for row in rows {
                let mut x = middle - (row.iter().map(|i| widths[*i] + 3.0).sum::<f32>() - 3.0) / 2.0;
                for i in row {
                    let r = Rect::from_min_size(pos2(x, y), vec2(widths[i], 19.0));
                    x += widths[i] + 3.0;
                    let number = &numbers[&steps[i]];
                    let resp = ui.interact(r, egui::Id::unique(("step badge", &steps[i])), Sense::click());
                    let label = fill("arch.show_step", "Show step {n}", &[("n", number)]);
                    let whole = if titles[i].is_some() { format!("{label}: {}", flows::step(&f.steps, &steps[i]).map(|s| step_name(m, s)).unwrap_or_default()) } else { label };
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &whole));
                    let is_on = on.contains(&steps[i]);
                    if let Some(g) = &titles[i] {
                        let v = ui.visuals();
                        ui.painter().rect(r, 9.5, v.panel_fill, Stroke::new(1.2, if is_on { accent(v.dark_mode) } else { v.weak_text_color() }), egui::StrokeKind::Inside);
                        ui.painter().galley(pos2(r.left() + own[i] + 5.0, r.center().y - g.size().y / 2.0), g.clone(), v.text_color());
                    }
                    paint_badge(ui.painter(), r.with_max_x(r.left() + own[i]), number, is_on, ui.visuals());
                    if resp.hovered() {
                        ui.painter().rect_stroke(r.expand(1.5), r.height() / 2.0, Stroke::new(1.5, accent(ui.visuals().dark_mode)), egui::StrokeKind::Outside);
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    self.architecture.marks.push((steps[i].clone(), r));
                    let title = flows::step(&f.steps, &steps[i]).map(|s| visual(&step_name(m, s))).unwrap_or_default();
                    if resp.on_hover_text(title).clicked() {
                        clicked = Some(steps[i].clone());
                    }
                }
                y += 21.0;
            }
        }
        clicked
    }
}

/// The steps that the paths of a step start with.
fn starts(s: &Step) -> Vec<Id> {
    let first = s.paths().iter().filter_map(|p| p.steps.first());
    first.flat_map(|s| std::iter::once(s.id.clone()).chain(starts(s))).collect()
}

/// The point halfway along a line.
fn middle_of(pts: &[Pt]) -> Pt {
    let length: f64 = pts.windows(2).map(|w| crate::geom::dist(w[0], w[1])).sum();
    let mut left = length / 2.0;
    for w in pts.windows(2) {
        let l = crate::geom::dist(w[0], w[1]);
        if left <= l && l > 0.0 {
            return crate::geom::lerp(w[0], w[1], left / l);
        }
        left -= l;
    }
    pts.first().copied().unwrap_or_default()
}

/// Covers a part of the screen, but for some places. It's one mesh, as pieces would have seams.
fn veil(p: &egui::Painter, all: Rect, holes: &[Rect], color: Color32) {
    let cuts = |from: f32, to: f32, more: Vec<f32>| {
        let mut l: Vec<f32> = more.into_iter().filter(|v| *v > from && *v < to).chain([from, to]).collect();
        l.sort_by(f32::total_cmp);
        l.dedup();
        l
    };
    let xs = cuts(all.left(), all.right(), holes.iter().flat_map(|h| [h.left(), h.right()]).collect());
    let ys = cuts(all.top(), all.bottom(), holes.iter().flat_map(|h| [h.top(), h.bottom()]).collect());
    let mut mesh = egui::Mesh::default();
    for y in ys.windows(2) {
        for x in xs.windows(2) {
            let cell = Rect::from_min_max(pos2(x[0], y[0]), pos2(x[1], y[1]));
            if !holes.iter().any(|h| h.contains(cell.center())) {
                mesh.add_colored_rect(cell, color);
            }
        }
    }
    p.add(egui::Shape::mesh(mesh));
}

/// The parts of a line that aren't below something.
fn outside(pts: &[Pos2], gap: Option<Rect>) -> Vec<Vec<Pos2>> {
    let Some(gap) = gap else { return vec![pts.to_vec()] };
    let mut out: Vec<Vec<Pos2>> = vec![vec![]];
    for w in pts.windows(2) {
        // fine enough for the edge of the gap to look straight
        let n = ((w[1] - w[0]).length() / 3.0).ceil().max(1.0) as usize;
        for i in 0..n {
            let p = w[0] + (w[1] - w[0]) * (i as f32 / n as f32);
            if !gap.contains(p) {
                out.last_mut().expect("never empty").push(p);
            } else if out.last().is_some_and(|l| !l.is_empty()) {
                out.push(vec![]);
            }
        }
    }
    if let (Some(l), Some(p)) = (out.last_mut(), pts.last()) {
        l.push(*p);
    }
    out.retain(|l| l.len() > 1);
    out
}

fn arrowhead(p: &egui::Painter, pts: &[Pos2], size: f32, color: Color32) {
    let Some(tip) = pts.last().copied() else { return };
    // far enough back for a bend right at the end not to turn it
    let Some(from) = pts.iter().rev().find(|q| q.distance(tip) >= size * 0.8).or(pts.first()).copied() else { return };
    let way = (tip - from).normalized();
    let across = vec2(-way.y, way.x) * size * 0.45;
    let back = tip - way * size;
    p.add(egui::Shape::convex_polygon(vec![tip, back + across, back - across], color, Stroke::NONE));
}
