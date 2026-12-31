//! A flow that tells itself: when it goes on, and the message that travels along the line of the step it's at.

use super::App;
use super::motion::{Amount, Curve, Path, paint_halo, paint_marks};
use crate::architecture::flows::{Along, Lit};
use crate::architecture::{Model, Step, StepKind};
use crate::geom::Bounds;
use crate::icons;
use crate::lang::{fill, t};
use crate::shape;
use crate::ui::{accent, icon_button, with_keys};
use egui::{Color32, Context, Pos2, Rect, RichText, Stroke, Ui, vec2};
use std::time::Duration;

pub const SPEEDS: [f64; 4] = [0.5, 1.0, 1.5, 2.0];

/// How far a flow is in telling itself.
#[derive(Clone, Debug)]
pub(crate) struct ByItself {
    pub runs: bool,
    pub speed: f64,
    /// How much of its time the step has been there, in seconds at the usual speed.
    pub spent: f64,
    last: Option<f64>,
    /// Since when the step is there. Nothing before it was painted.
    pub since: Option<f64>,
    /// Somebody has to say which way it goes on.
    pub asks: bool,
}

impl Default for ByItself {
    fn default() -> Self {
        ByItself { runs: false, speed: 1.0, spent: 0.0, last: None, since: None, asks: false }
    }
}

impl ByItself {
    /// Another step is told now.
    pub fn begin(&mut self) {
        (self.spent, self.last, self.since) = (0.0, None, None);
        // a choice was made
        self.runs |= std::mem::take(&mut self.asks);
    }
}

/// How long a step is there: for its message to travel, and to be read.
pub fn time_for(m: &Model, s: &Step) -> f64 {
    let travels = if matches!(s.kind, StepKind::Message { .. } | StepKind::Parallel { .. }) { 1.2 } else { 0.4 };
    let words = super::flows::step_name(m, s).chars().count() + s.detail.chars().count();
    (travels + 1.0 + words as f64 * 0.045).clamp(1.8, 12.0)
}

/// How long a message is on its way over a line of that length on the screen.
fn travel_time(length: f64) -> f64 {
    (length / 300.0).clamp(0.7, 1.5)
}

impl App {
    /// Has the flow that's told go on by itself, or stop doing so.
    pub fn set_playing_by_itself(&mut self, on: bool) {
        let ended = self.architecture.flows.playing.as_ref().zip(self.session()).is_some_and(|(p, s)| !p.player.has_next(s.model()));
        if on && ended {
            // from the start once more
            let first = self.architecture.flows.playing.as_ref().and_then(|p| Some(self.session()?.model().flows.get(p.player.flow())?.steps.first()?.id.clone()));
            if let Some(f) = first {
                self.jump_to_step(&f);
            }
        }
        if let Some(p) = &mut self.architecture.flows.playing {
            (p.by_itself.runs, p.by_itself.last, p.by_itself.asks) = (on, None, false);
        }
    }

    /// Whether it does.
    pub fn plays_by_itself(&self) -> bool {
        self.architecture.flows.playing.as_ref().is_some_and(|p| p.by_itself.runs)
    }

    /// Whether it waits for somebody to choose a path.
    pub fn waits_for_a_choice(&self) -> bool {
        self.architecture.flows.playing.as_ref().is_some_and(|p| p.by_itself.asks)
    }

    pub fn set_flow_speed(&mut self, speed: f64) {
        if let Some(p) = &mut self.architecture.flows.playing {
            p.by_itself.speed = speed;
        }
    }

    /// Goes on if it's time for that. A choice is for whoever looks.
    pub(super) fn run_flow(&mut self, ctx: &Context) {
        let now = self.canvas.time;
        let Some(m) = self.session().map(|s| s.model().clone()) else { return };
        let busy = egui::Popup::is_any_open(ctx) || self.dialog.is_some();
        let moves = self.motion() != Amount::None;
        let Some(p) = self.architecture.flows.playing.as_mut().filter(|p| p.by_itself.runs) else { return };
        let Some(step) = p.player.step(&m).cloned() else { return };
        let b = &mut p.by_itself;
        // a window that wasn't seen for a while doesn't jump ahead
        let by = b.last.map_or(0.0, |l| (now - l).clamp(0.0, 0.5));
        b.last = Some(now);
        if !busy {
            b.spent += by * b.speed;
        }
        let left = (time_for(&m, &step) - b.spent) / b.speed;
        if left > 1e-6 {
            // the bar below shows how far it is
            let wait = if moves { left.min(1.0 / 30.0) } else { left.min(0.5) };
            return ctx.request_repaint_after(Duration::from_secs_f64(wait));
        }
        if matches!(step.kind, StepKind::Alternate { .. }) {
            (b.runs, b.asks) = (false, true);
        } else if p.player.leads_to(&m).is_ok() {
            self.move_player(|p, m| p.follow(m));
        } else if p.player.has_next(&m) {
            self.move_player(|p, m| p.next(m));
        } else {
            b.runs = false;
        }
        ctx.request_repaint();
    }

    /// Play, pause and how fast, in the bar of the flow.
    pub(super) fn by_itself_buttons(&mut self, ui: &mut Ui, m: &Model, s: &Step) {
        let Some(p) = &self.architecture.flows.playing else { return };
        let b = p.by_itself.clone();
        let (icon, label) = if b.runs { (icons::PAUSE, t("arch.pause", "Pause")) } else { (icons::PLAY, t("arch.play_by_itself", "Play by itself")) };
        let resp = icon_button(ui, icon, &with_keys(label, "P"), b.runs, true, 30.0, "");
        if b.runs || b.spent > 0.0 {
            // how much of the step is over
            let r = Rect::from_min_size(resp.rect.left_bottom() + vec2(4.0, -3.0), vec2(resp.rect.width() - 8.0, 2.0));
            let part = (b.spent / time_for(m, s)).clamp(0.0, 1.0) as f32;
            ui.painter().rect_filled(r, 1.0, ui.visuals().weak_text_color().gamma_multiply(0.35));
            ui.painter().rect_filled(Rect::from_min_size(r.min, vec2(r.width() * part, r.height())), 1.0, accent(ui.visuals().dark_mode));
        }
        if resp.clicked() {
            self.set_playing_by_itself(!b.runs);
        }
        let name = |v: f64| format!("{v}×");
        let speed = ui.add(egui::Button::new(RichText::new(name(b.speed)).size(12.5)).frame(false).min_size(vec2(32.0, 26.0)));
        speed.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, fill("arch.speed", "Speed: {n}", &[("n", &name(b.speed))])));
        egui::Popup::menu(&speed).align(egui::RectAlign::TOP).show(|ui| {
            ui.set_width(70.0);
            for v in SPEEDS {
                if ui.selectable_label(v == b.speed, name(v)).clicked() {
                    self.set_flow_speed(v);
                }
            }
        });
    }

    /// The message on its way, over the lines that the step is about.
    pub(super) fn paint_message(&mut self, ui: &Ui, lit: &Lit, s: &Step) {
        let now = self.canvas.time;
        let amount = self.motion();
        let Some(p) = self.architecture.flows.playing.as_mut() else { return };
        let speed = p.by_itself.speed;
        let since = *p.by_itself.since.get_or_insert(now);
        if amount == Amount::None || matches!(s.kind, StepKind::Introduction | StepKind::Conclusion | StepKind::Alternate { .. }) {
            return;
        }
        // the camera is there first
        let t = (now - since) * speed - 0.2;
        let color = accent(ui.visuals().dark_mode);
        let c = &self.canvas;
        let k = (c.zoom as f32).clamp(0.55, 1.4);
        let mut busy = false;
        let mut drifts = false;
        for (id, along) in &lit.edges {
            let Some(e) = self.ed.get(id) else { continue };
            let mut path = Path::of(e);
            if *along == Along::Backward {
                path = path.turned();
            }
            let length = path.length();
            let takes = travel_time(length * c.zoom);
            if t < takes {
                busy = true;
                let at = Curve::Both.at((t / takes).max(0.0)) * length;
                paint_token(ui, |s| c.to_screen(path.point(s)), at, k, color);
                continue;
            }
            let after = (t - takes) / 0.45;
            if after < 1.0 {
                busy = true;
                let tip = c.to_screen(path.point(length));
                let u = Curve::Out.at(after) as f32;
                ui.painter().circle_stroke(tip, (7.0 + 13.0 * u) * k, Stroke::new(2.0 * k, color.gamma_multiply(1.0 - u)));
            }
            if amount == Amount::Full {
                drifts = true;
                // in the direction it was sent, also against the arrow
                let on_it = |x: &&std::sync::Arc<crate::model::Element>| !x.has_points() && (x.part_of() == Some(id) || x.container_id.as_ref() == Some(id));
                let gaps: Vec<Bounds> = self.ed.elements().iter().filter(on_it).map(|x| shape::scene_bounds(x).expand(4.0)).collect();
                let light = if ui.visuals().dark_mode { Color32::from_rgb(0x20, 0x20, 0x24) } else { Color32::WHITE };
                let gentle = ((t - takes) / 0.6).clamp(0.0, 1.0);
                paint_marks(ui.painter(), c, &path, &path.within(&gaps), id, now, light, gentle * 0.9);
            }
        }
        if let StepKind::Process { .. } = s.kind {
            for p in &lit.placements {
                let Some(e) = self.ed.get(p) else { continue };
                let u = (t / 0.9).clamp(0.0, 1.0);
                if u < 1.0 {
                    busy = true;
                    paint_halo(ui.painter(), c, e, color, (u * std::f64::consts::PI).sin() as f32);
                }
            }
        }
        if busy {
            ui.ctx().request_repaint();
        } else if drifts && super::motion::is_seen(ui.ctx()) {
            ui.ctx().request_repaint_after(Duration::from_secs_f64(1.0 / 30.0));
        }
    }
}

/// What's sent, with where it just was fading behind it.
fn paint_token(ui: &Ui, on: impl Fn(f64) -> Pos2, at: f64, k: f32, color: Color32) {
    let p = ui.painter();
    let tail = 9;
    for i in (1..=tail).rev() {
        let s = at - i as f64 * 5.0;
        if s > 0.0 {
            let u = 1.0 - i as f32 / (tail + 1) as f32;
            p.circle_filled(on(s), 5.0 * k * (0.35 + 0.65 * u), color.gamma_multiply(0.30 * u));
        }
    }
    let c = on(at);
    p.circle_filled(c, 11.0 * k, color.gamma_multiply(0.16));
    p.circle(c, 6.5 * k, color, Stroke::new(2.0 * k, Color32::WHITE));
}
