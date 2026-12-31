//! What moves on a diagram: marks that drift along connections, objects that appear and glide, a camera that goes from one
//! view to another, and the rest that steps back while one object is looked at.
//!
//! All of it is only drawing. The model, the elements in the editor, what's undone, saved, exported and told to others is there
//! at once, as if nothing moved. This looks at that once in each frame, and shows how it gets there. Nothing is worked out or
//! painted again while all is at rest, or while nobody sees the window.

mod camera;
mod engine;
mod lines;
mod reach;
mod stage;
pub mod system;
mod through;

pub use engine::{Curve, Span, Values};
pub use lines::{Path, STILL, ink, marks};
pub(super) use lines::{Drift, Line, Look, Way, paint_drift, paint_glow, paint_line, paint_marks, tint};
pub use reach::{Reach, Side as ReachSide};
pub use through::{AWAY, HOP, Light};

use super::{App, Part};
use crate::app::Tool;
use crate::architecture::{Id, view};
use crate::geom::*;
use crate::lang::t;
use crate::model::Element;
use camera::{Glide, View};
use egui::{Color32, Context, Painter, Rect, Stroke, Ui};
use serde::{Deserialize, Serialize};
use stage::Stage;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::time::Duration;

/// How much moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Amount {
    Full,
    /// Only what's short and shows where something went.
    Little,
    None,
}

/// How long an object has to be selected for the rest to step back.
const PAUSE: f64 = 0.45;
const DIM: f64 = 0.28;
/// How strong the rest is then.
const REST: f64 = 0.34;
const FRAME: f64 = 1.0 / 30.0;
/// With more lines in view than this, only those that are looked at drift.
pub const MOST_LINES: usize = 300;
/// How long a new diagram takes to be there.
const COME: f64 = 0.34;

#[derive(Clone, Debug, PartialEq)]
struct Place {
    tab: usize,
    project: u64,
    diagram: Id,
}

#[derive(Default)]
pub struct Motion {
    /// What the computer is set to. Until it's asked nothing moves, which is so in tests.
    system: Option<Amount>,
    asked: Option<Receiver<Option<bool>>>,
    values: Values,
    cursors: Values,
    stage: Stage,
    lines: Vec<Line>,
    /// The elements and the state of the project that `lines` and `owners` are of.
    of: (Vec<Arc<Element>>, u64),
    owners: Vec<(Id, Id)>,
    place: Option<Place>,
    /// The scope of the diagram that's shown.
    scope: Id,
    glide: Option<Glide>,
    /// The place in the new diagram that stands for all of what was seen before it, and where that was on the screen.
    anchor: Option<(Bounds, Rect)>,
    /// What was in view when it was last painted.
    seen: Option<View>,
    come: Option<Span>,
    /// The elements of the diagram before this one.
    before: Vec<Id>,
    busy: bool,
    /// The one object that's selected, and since when.
    chosen: Option<(Id, f64)>,
    /// The object that the rest makes room for.
    focus: Option<Id>,
    reached: bool,
    near: HashSet<Id>,
    /// Those with a light around them, or that had one just now.
    halos: Vec<Id>,
    /// Whether the strengths changed in the last frame, as the last step of that has to be seen too.
    went: bool,
    hovered: Option<Id>,
    staged: Option<Vec<Arc<Element>>>,
    alphas: HashMap<Id, f64>,
    drifting: bool,
    pub(super) reach: Option<Reach>,
    light: Option<Light>,
    /// What's selected while nothing can be changed, so that it's noticed once that's something else.
    picked: Option<Id>,
    /// How many lines had marks on them in the last frame, for tests.
    pub drifted: usize,
}

impl Motion {
    /// What of the strength of an element is left.
    pub(crate) fn alpha(&self, id: &str) -> f64 {
        if self.alphas.is_empty() { 1.0 } else { self.alphas.get(id).copied().unwrap_or(1.0) }
    }

    /// Those to paint in place of the ones in the editor.
    pub(crate) fn staged(&mut self) -> Option<Vec<Arc<Element>>> {
        self.staged.take()
    }

    /// Whether an element isn't where it belongs yet, so that nothing is to be put on it.
    pub fn is_loose(&self, id: &str) -> bool {
        self.stage.is_loose(id)
    }

    /// The object that the rest steps back for now.
    pub fn focus(&self) -> Option<&Id> {
        self.focus.as_ref()
    }

    /// Whether something is on its way.
    pub fn is_under_way(&self, now: f64) -> bool {
        self.glide.is_some() || self.stage.is_moving() || self.values.is_moving(now) || self.come.is_some() || self.went
    }

    /// For tests: how strong the parts of an object or a line are seen because of what else is looked at or is new.
    pub fn strength_of(&self, id: &str) -> f64 {
        self.alpha(id)
    }

    pub fn glow_of(&self, line: &str) -> f64 {
        self.values.get(&format!("glow/{line}"), 0.0, f64::INFINITY)
    }

    /// What's gone, but still to be seen.
    pub fn leaving(&self) -> Vec<Id> {
        self.stage.ghosts(0.0).map(|g| g.0.clone()).collect()
    }

    /// Where something is that's on its way, as its place and size. Nothing if it isn't.
    pub fn seen_at(&self, id: &str, now: f64) -> Option<[f64; 4]> {
        self.stage.seen_at(id, now)
    }

    /// How strong a diagram is that's just coming. What was there before it goes first.
    fn coming(&self, now: f64) -> f64 {
        self.come.map_or(1.0, |s| Curve::Out.at((s.at(now) - 0.25) / 0.75))
    }

    fn stop(&mut self) {
        let old = std::mem::take(self);
        (self.system, self.asked, self.reach, self.light, self.picked) = (old.system, old.asked, old.reach, old.light, old.picked);
    }
}

impl App {
    pub fn motion(&self) -> Amount {
        self.prefs.motion.or(self.architecture.motion.system).unwrap_or(Amount::None)
    }

    /// Has motion be as the computer wants it, unless somebody chose something else here.
    pub fn follow_system_motion(&mut self) {
        let m = &mut self.architecture.motion;
        m.system.get_or_insert(Amount::Full);
        #[cfg(any(windows, target_arch = "wasm32"))]
        {
            m.system = Some(if system::wants_less() == Some(true) { Amount::Little } else { Amount::Full });
        }
        // it asks other programs, which may take a moment
        #[cfg(not(any(windows, target_arch = "wasm32")))]
        if m.asked.is_none() {
            let (to, from) = std::sync::mpsc::channel();
            std::thread::spawn(move || to.send(system::wants_less()));
            m.asked = Some(from);
        }
    }

    /// Once the app is looked at again, it may be another now.
    pub(crate) fn look_at_system_motion(&mut self, came_back: bool) {
        let m = &mut self.architecture.motion;
        if let Some(less) = m.asked.as_ref().and_then(|a| a.try_recv().ok()) {
            m.asked = None;
            m.system = Some(if less == Some(true) { Amount::Little } else { Amount::Full });
        }
        if came_back && m.system.is_some() {
            self.follow_system_motion();
        }
    }

    /// If something is seen at a point that's still on its way, the same point of it where it belongs.
    pub(crate) fn where_it_goes(&self, p: Pt) -> Pt {
        let (stage, now) = (&self.architecture.motion.stage, self.canvas.time);
        if !stage.is_moving() {
            return p;
        }
        let hit = self.ed.hit(p, 6.0 / self.canvas.zoom);
        for e in self.ed.elements().iter().rev() {
            match stage.seen_at(&e.id, now) {
                None if hit.as_ref() == Some(&e.id) => return p,
                // lines are too thin to go by where they're about
                Some([x, y, w, h]) if !e.has_points() && (x..x + w).contains(&p[0]) && (y..y + h).contains(&p[1]) => return sub(p, [x - e.x, y - e.y]),
                _ => {}
            }
        }
        p
    }

    /// How much moves, for the preferences.
    pub(crate) fn motion_choice(&mut self, ui: &mut Ui) {
        ui.strong(t("arch.motion", "Motion"));
        let mut now = self.prefs.motion;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            for (v, label) in [
                (None, t("arch.motion_system", "As the computer has it")),
                (Some(Amount::Full), t("arch.motion_full", "Full")),
                (Some(Amount::Little), t("arch.motion_little", "Little")),
                (Some(Amount::None), t("arch.motion_none", "None")),
            ] {
                ui.radio_value(&mut now, v, label);
            }
        });
        if now != self.prefs.motion {
            self.prefs.motion = now;
            self.save_preferences();
        }
        let about = match self.motion() {
            Amount::Full => t("arch.motion_full_about", "On diagrams, marks drift along connections, and what's added or moved glides to its place."),
            Amount::Little => t("arch.motion_little_about", "Only what's short, and shows where something went. Nothing drifts."),
            Amount::None => t("arch.motion_none_about", "All is where it belongs at once."),
        };
        crate::ui::wrapped(ui, about, |t| t.size(12.0).weak());
    }

    fn motion_place(&self) -> Option<Place> {
        let v = self.arch.as_ref()?;
        Some(Place { tab: self.front_tab(), project: v.project, diagram: v.diagram.clone()? })
    }

    // ------------------------------------------------------------ once a frame

    /// Before anything is done with the input: has the camera be where it is by now.
    pub(crate) fn begin_motion(&mut self, ctx: &Context) {
        let place = self.motion_place().filter(|_| self.motion() != Amount::None && self.page().is_none());
        let Some(place) = place else {
            self.canvas.arrive();
            self.canvas.left_behind.clear();
            if self.architecture.motion.place.is_some() {
                self.architecture.motion.stop();
            }
            return;
        };
        let now = self.canvas.time;
        let size = [self.canvas.rect.width() as f64, self.canvas.rect.height() as f64];
        let raw = self.canvas.placed();
        let m = &self.architecture.motion;
        let (seen, same) = (m.seen, m.place.as_ref() == Some(&place));
        let mut glide = m.glide.filter(|_| same);
        let (mut come, mut anchor) = (None, None);
        if !same {
            let known = m.place.as_ref().is_some_and(|p| (p.tab, p.project) == (place.tab, place.project));
            if let Some(seen) = seen.filter(|_| known) {
                come = Some(Span { start: now, length: COME });
                let way = self.way_between(seen, raw);
                glide = way.map(|w| Glide::new(w.0, raw, size, now));
                anchor = way.map(|w| w.1);
            }
        } else if let Some(seen) = seen.filter(|s| *s != raw && glide.is_none_or(|g| g.to != raw)) {
            // somewhere else, and not by somebody's hand
            let held = ctx.input(|i| i.pointer.any_down());
            let far = dist(seen.0, raw.0) * raw.1 > 2.0 || (seen.1 / raw.1 - 1.0).abs() > 0.005;
            glide = (!held && far).then(|| Glide::new(seen, raw, size, now));
        } else if let Some(g) = glide {
            use egui::Event::*;
            let has = |f: fn(&egui::Event) -> bool| ctx.input(|i| i.events.iter().any(f));
            let hand = has(|e| matches!(e, PointerButton { pressed: true, .. } | MouseWheel { .. } | Zoom(_) | Touch { .. }));
            if hand && self.canvas.pointer_over().is_some() {
                // it stays under the pointer
                self.canvas.set_view(seen.unwrap_or(raw));
                glide = None;
            } else if hand || has(|e| matches!(e, Key { pressed: true, .. } | Text(_))) {
                self.canvas.set_view(g.to);
                glide = None;
            }
        }
        if let Some(g) = glide {
            self.canvas.glide(g.at(now, size), g.to);
            glide = (!g.span.is_over(now)).then_some(g);
            if glide.is_none() {
                self.canvas.arrive();
            }
        }
        let scope = self.diagram().map(|d| d.scope.clone()).unwrap_or_default();
        let m = &mut self.architecture.motion;
        m.glide = glide;
        if !same {
            let all = self.ed.elements();
            m.before = m.stage.last().iter().map(|e| e.id.clone()).collect();
            m.stage.settle(all);
            m.values.clear();
            (m.place, m.scope, m.come, m.anchor) = (Some(place), scope, come, None);
            (m.chosen, m.focus, m.hovered) = (None, None, None);
        }
        m.come = m.come.filter(|s| !s.is_over(now));
        if m.come.is_none() {
            self.canvas.left_behind.clear();
        } else if let Some(b) = anchor {
            m.anchor = Some((b, on_canvas(&self.canvas, b)));
        }
    }

    /// The diagram before this one, for as long as that's coming. If one is in the other, it gets larger or smaller with it.
    fn paint_left_behind(&self, p: &Painter) {
        let m = &self.architecture.motion;
        let Some(s) = m.come else { return };
        let a = 1.0 - Curve::Both.at((s.at(self.canvas.time) / 0.65).min(1.0)) as f32;
        let place = |r: Rect| match m.anchor {
            Some((b, was)) => {
                let now = on_canvas(&self.canvas, b);
                let k = now.width() / was.width().max(1.0);
                Rect::from_min_size(now.min + (r.min - was.min) * k, r.size() * k)
            }
            None => r,
        };
        // in the order they were in
        for (texture, r, strength) in m.before.iter().filter_map(|id| self.canvas.left_behind.get(id)) {
            let all = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            p.image(texture.id(), place(*r), all, Color32::from_white_alpha((a * strength * 255.0).round() as u8));
        }
    }

    /// Where a diagram starts from if it's in an object of the one before, or the other way around.
    fn way_between(&self, seen: View, to: View) -> Option<(View, Bounds)> {
        let m = &self.architecture.motion;
        let d = self.diagram()?;
        let of = |all: &[Arc<Element>], object: &str| {
            let is = |e: &&Arc<Element>| matches!(view::part(e), Some(Part::Node { object: o, .. }) if o == object);
            all.iter().find(is).map(|e| crate::shape::scene_bounds(e))
        };
        let on = |b: Bounds, v: View| {
            let p = |x: f64, y: f64| self.canvas.rect.min + egui::vec2(((x - v.0[0]) * v.1) as f32, ((y - v.0[1]) * v.1) as f32);
            Rect::from_min_max(p(b.x1, b.y1), p(b.x2, b.y2)).translate(-self.canvas.rect.min.to_vec2())
        };
        let free = self.canvas.free_rect().translate(-self.canvas.rect.min.to_vec2());
        if !free.is_positive() {
            return None;
        }
        if let Some(b) = of(m.stage.last(), &d.scope) {
            return Some((camera::within(to, free, on(b, seen)), self.canvas.seen()));
        }
        // out of it again: it fills all, and gets smaller until it's back in its place
        let b = of(self.ed.elements(), &m.scope)?;
        Some((camera::within(to, on(b, to), free), b))
    }

    /// Before painting: what's to be seen, and how strong.
    pub(crate) fn stage_motion(&mut self, ctx: &Context) {
        let amount = self.motion();
        let now = self.canvas.time;
        self.look_after_reach();
        self.look_after_through(ctx);
        let reach = self.architecture.motion.reach.is_some() || self.architecture.motion.light.is_some();
        if self.architecture.motion.place.is_none() && !reach {
            if !self.architecture.motion.alphas.is_empty() {
                self.architecture.motion.stop();
            }
            return;
        }
        let Some(d) = self.diagram() else { return };
        let busy = self.canvas.busy();
        let state = self.session().map_or(0, |s| s.state());
        let leaves = self.tool != Tool::Eraser;
        let all = self.ed.elements();
        let m = &mut self.architecture.motion;
        if amount == Amount::None || busy || m.busy {
            m.stage.settle(all);
        } else {
            m.stage.sweep(now);
            m.stage.look(all, now, leaves);
        }
        m.busy = busy;
        let mut changed = false;
        if !stage::same(&m.of.0, all) || m.of.1 != state {
            m.lines = lines::lines(all, &d, std::mem::take(&mut m.lines));
            m.owners = all.iter().map(|e| (e.id.clone(), view::stands_with(e).unwrap_or_default())).collect();
            m.of = (all.to_vec(), state);
            changed = true;
        }
        let moves = self.architecture.motion.stage.is_moving();
        self.architecture.motion.staged = moves.then(|| self.architecture.motion.stage.elements(self.ed.elements(), now));
        changed |= self.look_after_focus(ctx, amount, changed);
        self.look_at_lines(amount, changed || moves);
    }

    /// The one object that's selected for a moment, if nothing else is going on.
    fn focused_now(&mut self, ctx: &Context, amount: Amount) -> Option<Id> {
        let now = self.canvas.time;
        let plain = amount != Amount::None
            && !self.canvas.busy()
            && (self.tool == Tool::Select || self.view)
            && self.dialog.is_none()
            && !self.is_playing()
            && self.architecture.motion.reach.is_none()
            && self.architecture.motion.light.is_none()
            && self.architecture.chooser.is_none()
            && self.overlay().is_empty()
            && !ctx.egui_wants_keyboard_input()
            && !ctx.input(|i| i.pointer.any_down());
        let one = match self.selected_part() {
            Some(Part::Node { placement, .. }) if plain => Some(placement),
            _ => None,
        };
        let m = &mut self.architecture.motion;
        if m.chosen.as_ref().map(|c| &c.0) != one.as_ref() {
            m.chosen = one.map(|o| (o, now));
        }
        let (id, since) = m.chosen.clone()?;
        let left = since + PAUSE - now;
        if left > 1e-6 {
            // from one to the next there's no going back and forth
            if m.focus.is_some() {
                return Some(id);
            }
            ctx.request_repaint_after(Duration::from_secs_f64(left));
            return None;
        }
        Some(id)
    }

    /// Has what isn't looked at step back. Gives whether another strength is needed than in the last frame.
    fn look_after_focus(&mut self, ctx: &Context, amount: Amount, changed: bool) -> bool {
        let now = self.canvas.time;
        let focus = self.focused_now(ctx, amount);
        let other = focus != self.architecture.motion.focus;
        let (levels, fresh) = if self.architecture.motion.light.is_some() { self.lit_parts() } else { self.reached_parts() };
        let m = &mut self.architecture.motion;
        let ended = levels.is_none() && std::mem::replace(&mut m.reached, levels.is_some());
        if m.went {
            m.values.drop_if(now, |k, to| to == if k.starts_with("dim/") || k.starts_with("reach/") { 1.0 } else { 0.0 });
        }
        if !(other || changed || fresh || ended) {
            return false;
        }
        m.reached = levels.is_some();
        if focus.is_none() && levels.is_none() && m.values.is_empty() {
            m.focus = None;
            return true;
        }
        if other || changed {
            m.near.clear();
            if let Some(f) = &focus {
                m.near.insert(f.clone());
                for l in m.lines.iter().filter(|l| l.ends.contains(f)) {
                    m.near.extend(l.ends.iter().cloned().chain([l.id.clone()]));
                }
                // what it's in, and what's in it
                let around: Vec<Bounds> = m.of.0.iter().filter(|e| m.near.contains(&e.id) && !e.has_points()).map(|e| crate::shape::scene_bounds(e)).collect();
                let own = m.of.0.iter().find(|e| e.id == *f).map(|e| crate::shape::scene_bounds(e));
                for e in m.of.0.iter().filter(|e| matches!(view::part(e), Some(Part::Node { .. }))) {
                    let b = crate::shape::scene_bounds(e);
                    if around.iter().any(|a| b.contains_bounds(a)) || own.is_some_and(|o| o.contains_bounds(&b)) {
                        m.near.insert(e.id.clone());
                    }
                }
                let within: Vec<Id> = m.lines.iter().filter(|l| own.is_some_and(|o| o.contains_bounds(&l.bounds))).map(|l| l.id.clone()).collect();
                m.near.extend(within);
            }
        }
        // it's over at once, or nearly, as something else is wanted then
        let length = match (amount, focus.is_some() || levels.is_some()) {
            (Amount::None, _) => 0.0,
            (_, true) => DIM,
            (_, false) => DIM * 0.4,
        };
        let parts: HashSet<&Id> = m.owners.iter().map(|o| &o.1).collect();
        for p in parts {
            let to = match (&levels, &focus) {
                (Some(l), _) => if l.contains_key(p) { 1.0 } else { REST * 0.6 },
                (None, Some(_)) => if m.near.contains(p) { 1.0 } else { REST },
                _ => 1.0,
            };
            m.values.send(&format!("dim/{p}"), 1.0, to, now, length, Curve::Out);
        }
        m.halos.retain(|h| m.values.knows(&format!("halo/{h}")));
        m.halos.extend(focus.iter().filter(|f| !m.halos.contains(f)).cloned().collect::<Vec<_>>());
        for h in &m.halos {
            let to = if Some(h) == focus.as_ref() { 1.0 } else { 0.0 };
            m.values.send(&format!("halo/{h}"), 0.0, to, now, length, Curve::Out);
        }
        for (id, n) in levels.iter().flatten().filter(|_| fresh) {
            let key = format!("reach/{id}");
            m.values.put(&key, 0.0);
            // what's further away lights up a little later
            m.values.send(&key, 0.0, 1.0, now + if length > 0.0 { *n as f64 * 0.09 } else { 0.0 }, length, Curve::Out);
        }
        m.focus = focus;
        true
    }

    /// Finds the line at the pointer, and works out how strong each element is.
    fn look_at_lines(&mut self, amount: Amount, changed: bool) {
        let now = self.canvas.time;
        let free = !self.canvas.busy() && self.dialog.is_none() && (self.tool == Tool::Select || self.view) && !self.is_playing();
        let pointer = self.canvas.pointer_over().filter(|_| free && amount != Amount::None).map(|p| self.canvas.to_scene(p));
        let reach = 7.0 / self.canvas.zoom;
        let playing = self.is_playing();
        let seen = self.canvas.view_bounds();
        let m = &mut self.architecture.motion;
        m.hovered = pointer.and_then(|p| {
            let near = m.lines.iter().filter(|l| l.bounds.expand(reach).contains(p)).map(|l| (l.path.distance(p), l)).filter(|d| d.0 <= reach);
            near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|d| d.1.id.clone())
        });
        if amount != Amount::None {
            for l in &m.lines {
                let on = m.hovered.as_ref() == Some(&l.id) || self.ed.selected.contains(&l.id) && !playing;
                m.values.send(&format!("glow/{}", l.id), 0.0, if on { 1.0 } else { 0.0 }, now, 0.16, Curve::Out);
            }
        }
        // those of a large diagram that aren't looked at stay still
        let drifts = amount == Amount::Full && !playing && m.lines.iter().filter(|l| l.bounds.intersects(&seen)).count() <= MOST_LINES;
        let fresh = drifts != m.drifting;
        m.drifting = drifts;
        let going = m.come.is_some() || m.values.is_moving(now) || m.stage.is_moving();
        let went = std::mem::replace(&mut m.went, going);
        if !(changed || fresh || going || went) {
            return;
        }
        m.alphas.clear();
        let come = m.coming(now);
        let dims = !m.values.is_empty();
        for (id, of) in &m.owners {
            let mut a = come * m.stage.strength(id, now);
            if dims {
                a *= m.values.get(&format!("dim/{of}"), 1.0, now);
            }
            if a < 1.0 {
                m.alphas.insert(id.clone(), a);
            }
        }
        for (id, a) in m.stage.ghosts(now) {
            m.alphas.insert(id.clone(), a);
        }
        for l in &m.lines {
            // these are painted here, and not from the picture of them
            if m.stage.is_loose(&l.id) || drifts && l.is_dashed() && !l.still && l.way != Way::Neither {
                m.alphas.insert(l.id.clone(), 0.0);
            }
        }
    }

    /// After the elements, and before what's over them.
    pub(crate) fn paint_motion(&mut self, ui: &Ui, painter: &Painter) {
        self.architecture.motion.drifted = 0;
        self.architecture.motion.seen = Some(self.canvas.placed());
        self.paint_left_behind(painter);
        self.paint_reach(ui, painter);
        self.paint_through(painter);
        if self.architecture.motion.place.is_none() {
            return;
        }
        let (now, dark, amount, playing) = (self.canvas.time, self.prefs.dark, self.motion(), self.is_playing());
        let c = &self.canvas;
        let seen = c.view_bounds();
        let m = &self.architecture.motion;
        let veil = |id: &str| self.ed.veil.get(id).copied().unwrap_or(1.0);
        let looked_at = |l: &Line| self.ed.selected.contains(&l.id) || m.hovered.as_ref() == Some(&l.id) || m.focus.as_ref().is_some_and(|f| l.ends.contains(f));
        let strong = |l: &Line| m.drifting || looked_at(l) && amount == Amount::Full && !playing;
        let (mut drifted, come) = (0, m.coming(now));
        let zoom = c.zoom as f32;
        for l in m.lines.iter().filter(|l| m.stage.is_loose(&l.id) || l.bounds.expand(20.0).intersects(&seen)) {
            let alpha = veil(&l.id) * come * m.values.get(&format!("dim/{}", l.id), 1.0, now) * l.e.opacity / 100.0;
            if alpha <= 0.02 {
                continue;
            }
            let look = Look { color: ink(&l.e.stroke_color, dark).gamma_multiply(alpha as f32), width: (l.e.stroke_width as f32 * zoom).max(0.6) };
            let glow = m.values.get(&format!("glow/{}", l.id), 0.0, now);
            let color = tint(&l.e.stroke_color, dark);
            if m.stage.is_loose(&l.id) {
                let path = m.stage.path_now(&l.e, now);
                let part = m.stage.drawn(&l.id, now).unwrap_or(1.0);
                let moved = path.as_ref().map(|p| l.gaps_on(p, |id| m.stage.off(id, now)));
                let (path, gaps) = (path.as_ref().unwrap_or(&l.path), moved.as_ref().unwrap_or(&l.gaps));
                paint_line(painter, c, path, &l.e, look, part, gaps, now * marks(&l.e.stroke_style).speed);
                continue;
            }
            let drifts = strong(l) && !l.still && l.way != Way::Neither && c.zoom >= 0.12;
            paint_glow(painter, c, &l.path, &l.gaps, color, glow * alpha);
            if l.is_dashed() {
                if m.drifting && !l.still && l.way != Way::Neither {
                    let way = if l.way == Way::Back { -1.0 } else { 1.0 };
                    paint_line(painter, c, &l.path, &l.e, Look { width: look.width * (1.0 + 0.4 * glow as f32), ..look }, 1.0, &l.gaps, way * now * marks(&l.e.stroke_style).speed);
                    drifted += 1;
                }
            } else if drifts && m.reach.is_none() && m.light.is_none() {
                paint_drift(painter, c, &Drift { line: l, color, alpha, strength: glow, now });
                drifted += 1;
            }
        }
        for e in m.halos.iter().filter_map(|h| self.ed.get(h)) {
            let a = m.values.get(&format!("halo/{}", e.id), 0.0, now);
            paint_halo(painter, c, e, tint(&e.stroke_color, dark), a as f32);
        }
        let under_way = m.is_under_way(now);
        self.architecture.motion.drifted += drifted;
        if !is_seen(ui.ctx()) {
            return;
        }
        if under_way {
            ui.ctx().request_repaint();
        } else if self.architecture.motion.drifted > 0 {
            ui.ctx().request_repaint_after(Duration::from_secs_f64(FRAME));
        }
    }

    /// Whether a cursor of somebody else isn't where it was told to be yet.
    pub(super) fn cursors_glide(&self) -> bool {
        self.architecture.motion.cursors.is_moving(self.canvas.time)
    }

    /// Where the cursor of somebody else is between two places it was told to be at.
    pub(super) fn gliding_cursor(&mut self, who: &str, at: Pt) -> Pt {
        if self.motion() == Amount::None {
            return at;
        }
        let now = self.canvas.time;
        let v = &mut self.architecture.motion.cursors;
        [("x", at[0]), ("y", at[1])].map(|(k, to)| {
            let key = format!("{k}/{who}");
            if !v.knows(&key) {
                v.put(&key, to);
            }
            v.send(&key, to, to, now, CURSOR, Curve::Out)
        })
    }
}

/// How long a cursor takes from one place to the next. They're told a few times in a second.
const CURSOR: f64 = 0.25;

impl Line {
    pub(super) fn is_dashed(&self) -> bool {
        matches!(self.e.stroke_style.as_str(), "dashed" | "dotted")
    }
}

fn on_canvas(c: &crate::canvas::Canvas, b: Bounds) -> Rect {
    Rect::from_min_max(c.to_screen([b.x1, b.y1]), c.to_screen([b.x2, b.y2]))
}

/// Whether anybody can see the window. Where that isn't known, somebody can.
pub(super) fn is_seen(ctx: &Context) -> bool {
    ctx.input(|i| i.viewport().visible() != Some(false))
}

/// How round the corners of an element are.
pub(super) fn round_of(e: &Element) -> f64 {
    crate::shape::corner_radius(e.width.min(e.height), e)
}

/// A soft light around an object.
pub(super) fn paint_halo(p: &Painter, c: &crate::canvas::Canvas, e: &Element, color: Color32, strength: f32) {
    let zoom = c.zoom as f32;
    let k = zoom.clamp(0.4, 1.5);
    let (r, round) = (on_canvas(c, crate::shape::scene_bounds(e)), round_of(e) as f32 * zoom);
    p.rect_stroke(r.expand(1.0 * k), round + 1.0 * k, Stroke::new(1.6 * k, color.gamma_multiply(0.75 * strength)), egui::StrokeKind::Outside);
    // each a little weaker, close enough for no steps to be seen
    let n = 9;
    for i in 0..n {
        let u = (i as f32 + 0.5) / n as f32;
        let at = r.expand((3.0 + i as f32 * 2.0) * k);
        let line = Stroke::new(2.0 * k + 0.6, color.gamma_multiply(0.26 * (1.0 - u) * (1.0 - u) * strength));
        p.rect_stroke(at, round + (3.0 + i as f32 * 2.0) * k, line, egui::StrokeKind::Outside);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursors_of_others_glide_between_what_they_tell() {
        let mut app = App::new(&Context::default(), None, None);
        app.prefs.motion = Some(Amount::Little);
        let mut at = |time: f64, who: &str, to: Pt| {
            app.canvas.time = time;
            app.gliding_cursor(who, to)
        };
        assert_eq!(at(1.0, "ann", [100.0, 40.0]), [100.0, 40.0], "it doesn't come from anywhere at first");
        assert_eq!(at(2.0, "ann", [200.0, 40.0]), [100.0, 40.0]);
        assert_eq!(at(2.0, "bob", [0.0, 0.0]), [0.0, 0.0], "each has its own");
        assert_eq!(at(2.0 + CURSOR / 2.0, "ann", [200.0, 40.0]), [187.5, 40.0]);
        // told again on its way, it goes on from there
        assert_eq!(at(2.0 + CURSOR / 2.0, "ann", [100.0, 40.0]), [187.5, 40.0]);
        assert_eq!(at(3.0, "ann", [100.0, 40.0]), [100.0, 40.0]);
        app.prefs.motion = Some(Amount::None);
        app.canvas.time = 4.0;
        assert_eq!(app.gliding_cursor("ann", [500.0, 0.0]), [500.0, 0.0]);
    }

    #[test]
    fn it_follows_the_computer_unless_somebody_chose() {
        let mut app = App::new(&Context::default(), None, None);
        assert_eq!(app.motion(), Amount::None, "nothing moves until it's known, as in tests");
        app.architecture.motion.system = Some(Amount::Little);
        assert_eq!(app.motion(), Amount::Little);
        app.prefs.motion = Some(Amount::Full);
        assert_eq!(app.motion(), Amount::Full);
        let kept: crate::app::Preferences = serde_json::from_str(&serde_json::to_string(&app.prefs).unwrap()).unwrap();
        assert_eq!(kept.motion, Some(Amount::Full));
        assert_eq!(serde_json::from_str::<crate::app::Preferences>("{}").unwrap().motion, None);
    }
}
