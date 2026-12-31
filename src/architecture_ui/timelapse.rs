//! The time-lapse: the versions of a project as a film on all of the window, with what's needed to go about in it and to take
//! it along as a file. It only reads the project.

use super::App;
use super::film::{Film, Moment, Paper, Sprite, Sprites};
use super::gif::Gif;
use super::motion::Amount;
use crate::app::Ask;
use crate::architecture::Id;
use crate::icons;
use crate::lang::{fill, t, visual};
use crate::model::Files;
use crate::ui::{accent, icon_button, with_keys};
use egui::{Color32, Context, Key, Painter, Pos2, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

/// Frames in a second of the file. A GIF counts hundredths, so it can't be just any number.
const EACH: u16 = 8;
const BAR: f32 = 58.0;
/// How large a file can be.
pub const SIZES: [[u32; 2]; 3] = [[960, 540], [1280, 720], [1920, 1080]];

/// The film that's on.
pub struct Timelapse {
    project: u64,
    film: Arc<Film>,
    moments: Vec<Moment>,
    files: Files,
    sprites: Sprites,
    dark: bool,
    pub at: f64,
    pub runs: bool,
    last: Option<f64>,
    /// It stood still for as long as somebody drags along the bar.
    held: bool,
    list: bool,
    making: Option<Making>,
}

/// A file that's being made.
enum Making {
    #[cfg(not(target_arch = "wasm32"))]
    Elsewhere { done: Arc<AtomicUsize>, all: usize, stop: Arc<AtomicBool>, comes: std::sync::mpsc::Receiver<Result<Vec<u8>, String>> },
    /// A page does everything in one place, a little in each frame.
    #[cfg(target_arch = "wasm32")]
    Here(Box<Maker>),
    Done(Vec<u8>),
    Failed(String),
}

/// What of the time-lapse outlives it.
#[derive(Default)]
pub struct Timelapses {
    pub shown: Option<Box<Timelapse>>,
    /// The versions that aren't told, by the project.
    hidden: HashMap<u64, HashSet<Id>>,
}

// -------------------------------------------------------------- on the screen

struct Screen<'a>(&'a Painter);

impl Paper for Screen<'_> {
    fn dots(&self) -> f32 {
        self.0.ctx().pixels_per_point()
    }

    fn picture(&mut self, s: &Rc<Sprite>, at: Pos2, larger: f32, alpha: f32) {
        let mut made = s.texture.borrow_mut();
        let texture = made.get_or_insert_with(|| {
            let image = egui::ColorImage::from_rgba_premultiplied([s.region.w as usize, s.region.h as usize], s.pixels.data());
            self.0.ctx().load_texture("film", image, egui::TextureOptions::LINEAR)
        });
        let size = vec2(s.region.w as f32, s.region.h as f32) * larger / self.dots();
        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        self.0.image(texture.id(), Rect::from_min_size(at, size), whole, Color32::from_white_alpha((alpha * 255.0).round() as u8));
    }

    fn line(&mut self, pts: &[Pos2], width: f32, color: Color32) {
        if pts.len() > 1 {
            self.0.add(Shape::line(pts.to_vec(), Stroke::new(width, color)));
        }
    }

    fn ring(&mut self, r: Rect, round: f32, width: f32, color: Color32) {
        self.0.rect_stroke(r, round, Stroke::new(width, color), StrokeKind::Outside);
    }

    fn area(&mut self, r: Rect, round: f32, color: Color32) {
        self.0.rect_filled(r, round, color);
    }
}

// ----------------------------------------------------------------- as a file

struct Picture(tiny_skia::Pixmap);

fn paint_of(c: Color32) -> tiny_skia::Paint<'static> {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    let mut p = tiny_skia::Paint { anti_alias: true, ..Default::default() };
    p.set_color_rgba8(r, g, b, a);
    p
}

fn round_rect(r: Rect, round: f32) -> Option<tiny_skia::Path> {
    let k = round.min(r.width() / 2.0).min(r.height() / 2.0).max(0.0);
    let mut b = tiny_skia::PathBuilder::new();
    let (l, t, right, low) = (r.left(), r.top(), r.right(), r.bottom());
    b.move_to(l + k, t);
    b.line_to(right - k, t);
    // near enough to a circle
    let c = k * 0.4477;
    b.cubic_to(right - c, t, right, t + c, right, t + k);
    b.line_to(right, low - k);
    b.cubic_to(right, low - c, right - c, low, right - k, low);
    b.line_to(l + k, low);
    b.cubic_to(l + c, low, l, low - c, l, low - k);
    b.line_to(l, t + k);
    b.cubic_to(l, t + c, l + c, t, l + k, t);
    b.close();
    b.finish()
}

impl Paper for Picture {
    fn dots(&self) -> f32 {
        1.0
    }

    fn picture(&mut self, s: &Rc<Sprite>, at: Pos2, larger: f32, alpha: f32) {
        let exact = (larger - 1.0).abs() < 1e-4;
        let quality = if exact { tiny_skia::FilterQuality::Nearest } else { tiny_skia::FilterQuality::Bilinear };
        let paint = tiny_skia::PixmapPaint { opacity: alpha.clamp(0.0, 1.0), quality, ..Default::default() };
        let place = tiny_skia::Transform::from_row(larger, 0.0, 0.0, larger, at.x, at.y);
        self.0.draw_pixmap(0, 0, s.pixels.as_ref(), &paint, place, None);
    }

    fn line(&mut self, pts: &[Pos2], width: f32, color: Color32) {
        let [first, rest @ ..] = pts else { return };
        let mut b = tiny_skia::PathBuilder::new();
        b.move_to(first.x, first.y);
        rest.iter().for_each(|p| b.line_to(p.x, p.y));
        let stroke = tiny_skia::Stroke { width, line_join: tiny_skia::LineJoin::Round, ..Default::default() };
        if let Some(p) = b.finish() {
            self.0.stroke_path(&p, &paint_of(color), &stroke, Default::default(), None);
        }
    }

    fn ring(&mut self, r: Rect, round: f32, width: f32, color: Color32) {
        let stroke = tiny_skia::Stroke { width, ..Default::default() };
        if let Some(p) = round_rect(r.expand(width / 2.0), round + width / 2.0) {
            self.0.stroke_path(&p, &paint_of(color), &stroke, Default::default(), None);
        }
    }

    fn area(&mut self, r: Rect, round: f32, color: Color32) {
        if let Some(p) = round_rect(r, round) {
            self.0.fill_path(&p, &paint_of(color), tiny_skia::FillRule::Winding, Default::default(), None);
        }
    }
}

/// Makes the file, one frame after the other.
pub struct Maker {
    film: Arc<Film>,
    sprites: Sprites,
    size: [u32; 2],
    dark: bool,
    gif: Option<Gif>,
    next: usize,
}

impl Maker {
    pub fn new(film: Arc<Film>, files: Files, size: [u32; 2], dark: bool) -> Maker {
        Maker { film, sprites: Sprites::new(files), size, dark, gif: None, next: 0 }
    }

    pub fn frames(film: &Film) -> usize {
        (film.length * 100.0 / EACH as f64).ceil() as usize
    }

    /// The film at a time, as red, green, blue and strength of each dot.
    pub fn picture(&mut self, t: f64) -> Vec<u8> {
        let [w, h] = self.size;
        let mut p = Picture(tiny_skia::Pixmap::new(w, h).expect("it has a size"));
        self.film.draw(t, Rect::from_min_size(Pos2::ZERO, vec2(w as f32, h as f32)), &mut p, &mut self.sprites, self.dark);
        p.0.take()
    }

    /// One more frame, or the file once there are no more.
    pub fn step(&mut self) -> Result<Option<Vec<u8>>, String> {
        let [w, h] = self.size.map(|n| n as usize);
        if self.gif.is_none() {
            // of each version what's there while it changes and after it, and the title and the numbers
            let film = self.film.clone();
            let inner = film.chapters.iter().enumerate().flat_map(|(i, c)| [film.still_of(i), c.start + c.length * 0.3, c.start + c.length * 0.55]);
            let times: Vec<f64> = inner.chain([0.8, film.length - 0.1]).collect();
            // every other dot of every other row tells enough
            let thin = |p: Vec<u8>| p.chunks_exact(w * 4).step_by(2).flat_map(|r| r.as_chunks::<4>().0.iter().step_by(2).flatten().copied().collect::<Vec<u8>>()).collect();
            let samples: Vec<Vec<u8>> = times.into_iter().map(|t| thin(self.picture(t))).collect();
            self.gif = Some(Gif::new(w, h, &samples)?);
        }
        if self.next < Maker::frames(&self.film) {
            let p = self.picture(self.next as f64 * EACH as f64 / 100.0);
            let last = self.next + 1 == Maker::frames(&self.film);
            self.next += 1;
            // the numbers stay for a moment before it starts over
            self.gif.as_mut().expect("just made").add(&p, if last { 150 } else { EACH })?;
            return Ok(None);
        }
        self.gif.take().expect("just made").finish().map(Some)
    }
}

// --------------------------------------------------------------- in the window

fn minutes(s: f64) -> String {
    let s = s.max(0.0) as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

impl App {
    /// The project as it was in each of its versions, and as it is now.
    fn moments(&self) -> Vec<Moment> {
        let Some(s) = self.session() else { return vec![] };
        let p = s.project();
        let of = |v: &crate::architecture::Version| {
            Moment { id: Some(v.id.clone()), name: v.name.clone(), notes: v.notes.clone(), author: v.author.clone(), time: v.time, model: v.model.clone() }
        };
        let mut all: Vec<Moment> = p.versions.iter().map(of).collect();
        all.sort_by_key(|m| m.time);
        let time = p.journal.last().map_or_else(crate::model::now_ms, |e| e.time);
        let time = time.max(all.last().map_or(0, |m| m.time));
        all.push(Moment { id: None, name: t("arch.as_it_is", "As it is now").into(), notes: String::new(), author: String::new(), time, model: Arc::new(s.current().clone()) });
        all
    }

    /// Whether there's enough to tell.
    pub fn can_show_timelapse(&self) -> bool {
        self.session().is_some_and(|s| !s.project().versions.is_empty())
    }

    pub fn shows_timelapse(&self) -> bool {
        self.architecture.timelapse.shown.is_some()
    }

    pub fn timelapse(&mut self) -> Option<&mut Timelapse> {
        self.architecture.timelapse.shown.as_deref_mut()
    }

    /// Has the film start.
    pub fn show_timelapse(&mut self) {
        self.settle();
        self.stop_flow(true);
        let Some(project) = self.arch.as_ref().map(|v| v.project) else { return };
        let moments = self.moments();
        let files = self.session().map(|s| s.project().files.clone()).unwrap_or_default();
        let name = self.session().map(|s| s.model().landscape.name.clone()).unwrap_or_default();
        let hidden = self.architecture.timelapse.hidden.entry(project).or_default();
        hidden.retain(|h| moments.iter().any(|m| m.id.as_ref() == Some(h)));
        let film = Film::new(&name, &moments, hidden, &files).or_else(|| {
            // what was left out before may be just what's needed now
            hidden.clear();
            Film::new(&name, &moments, hidden, &files)
        });
        let Some(film) = film else {
            return self.tell(t("arch.not_enough_history", "There isn't enough to tell yet. It takes two versions with something else on a diagram"));
        };
        let runs = self.motion() == Amount::Full;
        self.architecture.timelapse.shown = Some(Box::new(Timelapse {
            project,
            film: Arc::new(film),
            moments,
            sprites: Sprites::new(files.clone()),
            files,
            dark: self.prefs.dark,
            at: 0.0,
            runs,
            last: None,
            held: false,
            list: false,
            making: None,
        }));
    }

    pub fn end_timelapse(&mut self) {
        if let Some(mut x) = self.architecture.timelapse.shown.take() {
            x.stop_making();
        }
    }

    /// Shows the film in place of the diagram, if it's on.
    pub(crate) fn timelapse_shown(&mut self, ui: &mut Ui) -> bool {
        let front = self.arch.as_ref().map(|v| v.project);
        let Some(mut x) = self.architecture.timelapse.shown.take() else { return false };
        if front != Some(x.project) {
            x.stop_making();
            return false;
        }
        let ctx = ui.ctx().clone();
        // what's told goes by this
        self.canvas.time = ctx.input(|i| i.time);
        if x.dark != self.prefs.dark {
            (x.dark, x.sprites) = (self.prefs.dark, Sprites::new(x.files.clone()));
        }
        x.sprites.most = ctx.input(|i| i.max_texture_side) as u32;
        let still = self.motion() != Amount::Full;
        let mut open = self.dialog.is_some() || self.files.is_some() || x.keys(&ctx);
        x.go_on(&ctx, still);
        let all = ui.max_rect();
        let bar = Rect::from_min_max(pos2(all.left(), all.bottom() - BAR), all.max);
        let area = all.with_max_y(bar.top());
        let at = if still { x.film.still_of(x.film.chapter_at(x.at)).max(if x.at >= x.film.end() { x.film.length } else { 0.0 }) } else { x.at };
        x.film.draw(at, area, &mut Screen(&ui.painter_at(area)), &mut x.sprites, self.prefs.dark);
        let seen = ui.interact(area, ui.scope_id().with("film"), Sense::click());
        seen.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, fill("arch.film_of", "Time-lapse of {name}", &[("name", &x.film.diagram_name)])));
        if seen.clicked() {
            x.play(!x.runs);
        }
        ui.painter().rect_filled(bar, 0.0, ui.visuals().panel_fill);
        ui.painter().hline(bar.x_range(), bar.top(), ui.visuals().widgets.noninteractive.bg_stroke);
        let may = self.shared().is_none_or(|s| s.info.may("export"));
        let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(bar.shrink2(vec2(14.0, 6.0))));
        let asked = x.controls(&mut inner, may);
        open &= !asked.close;
        if let Some(size) = asked.export {
            x.make(&ctx, size);
        }
        if asked.save {
            self.ask = Some(Ask::ExportFilm);
        }
        if x.list {
            self.version_list(&ctx, &mut x, bar);
        }
        if open {
            self.architecture.timelapse.shown = Some(x);
        } else {
            x.stop_making();
        }
        // such as whether to save before the window closes
        self.show_toast(&ctx);
        self.show_dialog(&ctx);
        true
    }

    /// Which versions are told. At least two have to be, or there'd be no film.
    fn version_list(&mut self, ctx: &Context, x: &mut Timelapse, bar: Rect) {
        let project = x.project;
        let mut hidden = self.architecture.timelapse.hidden.get(&project).cloned().unwrap_or_default();
        let before = hidden.clone();
        let mut close = false;
        let area = egui::Area::new(egui::Id::unique("told versions")).order(egui::Order::Foreground).pivot(egui::Align2::RIGHT_BOTTOM).fixed_pos(bar.right_top() + vec2(-14.0, -8.0));
        area.show(ctx, |ui| {
            crate::ui::island(ui).inner_margin(10).show(ui, |ui| {
                ui.set_width(300.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("arch.told_versions", "Versions in the film")).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        close = icon_button(ui, icons::CLOSE, t("arch.close_list", "Close the list"), false, true, 24.0, "").clicked();
                        if !hidden.is_empty() && ui.small_button(t("arch.show_all", "Show all")).clicked() {
                            hidden.clear();
                        }
                    });
                });
                ui.label(RichText::new(t("arch.told_about", "What changed in one that's left out is told with the next. The last 10 are told one by one.")).size(12.0).weak());
                egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                    for m in x.moments.iter().rev() {
                        let Some(id) = &m.id else { continue };
                        let mut on = !hidden.contains(id);
                        let label = egui::Checkbox::new(&mut on, visual(&m.name));
                        if ui.add(label).changed() {
                            if on { hidden.remove(id) } else { hidden.insert(id.clone()) };
                        }
                    }
                });
            });
        });
        if close {
            x.list = false;
        }
        if hidden == before {
            return;
        }
        match Film::new(&x.film.project, &x.moments, &hidden, &x.files) {
            Some(f) => {
                x.stop_making();
                x.film = Arc::new(f);
                x.at = x.at.min(x.film.length);
                self.architecture.timelapse.hidden.insert(project, hidden);
            }
            None => self.tell(t("arch.two_needed", "At least two versions that differ have to stay")),
        }
    }

    /// The file that was made, for whoever chose a place for it.
    pub(crate) fn made_film(&mut self) -> Result<Vec<u8>, String> {
        match self.architecture.timelapse.shown.as_mut().and_then(|x| x.making.take()) {
            Some(Making::Done(b)) => {
                let kept = b.clone();
                if let Some(x) = &mut self.architecture.timelapse.shown {
                    x.making = Some(Making::Done(kept));
                }
                Ok(b)
            }
            _ => Err(t("arch.no_film", "The film isn't there any more").into()),
        }
    }
}

/// What was clicked below the film.
#[derive(Default)]
struct Asked {
    close: bool,
    save: bool,
    export: Option<[u32; 2]>,
}

impl Timelapse {
    pub fn film(&self) -> &Film {
        &self.film
    }

    pub fn play(&mut self, on: bool) {
        if on && self.at >= self.film.length {
            self.at = 0.0;
        }
        (self.runs, self.last) = (on, None);
    }

    /// Goes to a version.
    pub fn jump(&mut self, chapter: usize) {
        if let Some(c) = self.film.chapters.get(chapter) {
            self.at = c.start;
        }
    }

    /// How much of the file is made, from 0 to 1. Nothing if none is.
    pub fn progress(&self) -> Option<f32> {
        match self.making.as_ref()? {
            #[cfg(not(target_arch = "wasm32"))]
            Making::Elsewhere { done, all, .. } => Some(done.load(Ordering::Relaxed) as f32 / (*all).max(1) as f32),
            #[cfg(target_arch = "wasm32")]
            Making::Here(m) => Some(m.next as f32 / Maker::frames(&self.film).max(1) as f32),
            Making::Done(_) => Some(1.0),
            Making::Failed(_) => None,
        }
    }

    pub fn made(&self) -> Option<&[u8]> {
        if let Some(Making::Done(b)) = &self.making { Some(b) } else { None }
    }

    /// `true` as long as it stays open.
    fn keys(&mut self, ctx: &Context) -> bool {
        if egui::Popup::is_any_open(ctx) {
            return true;
        }
        for e in ctx.input(|i| i.events.clone()) {
            let egui::Event::Key { key, pressed: true, modifiers, .. } = e else { continue };
            if modifiers.command || modifiers.alt {
                continue;
            }
            let now = self.film.chapter_at(self.at);
            match key {
                Key::Escape if self.list => self.list = false,
                Key::Escape => return false,
                Key::Space => self.play(!self.runs),
                Key::ArrowRight | Key::PageDown => {
                    if now + 1 < self.film.chapters.len() { self.jump(now + 1) } else { self.at = self.film.end() }
                }
                Key::ArrowLeft | Key::PageUp => {
                    // to the start of this one first, as with music
                    let back = self.at - self.film.chapters[now].start < 1.0 || self.at >= self.film.end() && now + 1 < self.film.chapters.len();
                    self.jump(if back { now.saturating_sub(1) } else { now });
                }
                Key::Home => self.at = 0.0,
                Key::End => self.at = self.film.length,
                _ => {}
            }
        }
        true
    }

    fn go_on(&mut self, ctx: &Context, still: bool) {
        let now = ctx.input(|i| i.time);
        if self.runs && !self.held {
            // a window that wasn't seen for a while goes on where it was
            self.at += self.last.map_or(0.0, |l| (now - l).clamp(0.0, 0.25));
            if self.at >= self.film.length {
                (self.at, self.runs) = (self.film.length, false);
            }
        }
        self.last = Some(now);
        if self.runs {
            ctx.request_repaint_after(Duration::from_secs_f64(if still { 0.2 } else { 1.0 / 60.0 }));
        }
        self.hear(ctx);
    }

    // ---------------------------------------------------------- the file

    fn stop_making(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(Making::Elsewhere { stop, .. }) = &self.making {
            stop.store(true, Ordering::Relaxed);
        }
        self.making = None;
    }

    pub fn make(&mut self, ctx: &Context, size: [u32; 2]) {
        self.stop_making();
        let (film, files, dark) = (self.film.clone(), self.files.clone(), self.dark);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let all = Maker::frames(&film);
            let (done, stop) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicBool::new(false)));
            let (to, comes) = std::sync::mpsc::channel();
            self.making = Some(Making::Elsewhere { done: done.clone(), all, stop: stop.clone(), comes });
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let mut m = Maker::new(film, files, size, dark);
                let made = loop {
                    if stop.load(Ordering::Relaxed) {
                        return;
                    }
                    match m.step() {
                        Ok(None) => done.store(m.next, Ordering::Relaxed),
                        Ok(Some(b)) => break Ok(b),
                        Err(e) => break Err(e),
                    }
                };
                let _ = to.send(made);
                ctx.request_repaint();
            });
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = ctx;
            self.making = Some(Making::Here(Box::new(Maker::new(film, files, size, dark))));
        }
    }

    fn hear(&mut self, ctx: &Context) {
        let made = match &mut self.making {
            #[cfg(not(target_arch = "wasm32"))]
            Some(Making::Elsewhere { comes, .. }) => {
                ctx.request_repaint_after(Duration::from_millis(150));
                comes.try_recv().ok()
            }
            #[cfg(target_arch = "wasm32")]
            Some(Making::Here(m)) => {
                let since = web_time::Instant::now();
                let mut out = None;
                while out.is_none() && since.elapsed() < Duration::from_millis(25) {
                    out = m.step().transpose();
                }
                ctx.request_repaint();
                out
            }
            _ => None,
        };
        match made {
            Some(Ok(b)) => self.making = Some(Making::Done(b)),
            Some(Err(e)) => self.making = Some(Making::Failed(e)),
            None => {}
        }
    }

    // ------------------------------------------------------- below the film

    fn controls(&mut self, ui: &mut Ui, may: bool) -> Asked {
        let mut out = Asked::default();
        let film = self.film.clone();
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let (icon, label) = if self.runs { (icons::PAUSE, t("arch.pause", "Pause")) } else { (icons::PLAY, t("arch.play", "Play")) };
            if icon_button(ui, icon, &with_keys(label, "Space"), false, true, 34.0, "").clicked() {
                self.play(!self.runs);
            }
            ui.label(RichText::new(format!("{} / {}", minutes(self.at), minutes(film.length))).size(12.5).monospace());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                out.close = icon_button(ui, icons::CLOSE, &with_keys(t("arch.end_film", "Close the time-lapse"), "Escape"), false, true, 32.0, "").clicked();
                if may {
                    self.export_part(ui, &mut out);
                }
                if icon_button(ui, super::filters::FILTER, t("arch.choose_versions", "Choose the versions"), self.list, true, 32.0, "").clicked() {
                    self.list = !self.list;
                }
                ui.separator();
                let now = film.chapter_at(self.at);
                if ui.available_width() > 420.0 {
                    for i in (0..film.chapters.len()).rev() {
                        let c = &film.chapters[i];
                        let on = i == now && self.at < film.end();
                        let b = ui.add(egui::Button::new(RichText::new((i + 1).to_string()).size(12.0)).selected(on).min_size(vec2(25.0, 25.0)));
                        b.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, fill("arch.to_version", "Go to {name}", &[("name", &c.name)])));
                        if b.on_hover_text(visual(&c.name)).clicked() {
                            self.jump(i);
                        }
                    }
                    ui.separator();
                }
                self.time_line(ui, &film);
            });
        });
        out
    }

    fn time_line(&mut self, ui: &mut Ui, film: &Film) {
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width() - 4.0, 30.0), Sense::click_and_drag());
        resp.widget_info(|| egui::WidgetInfo::slider(true, self.at, t("arch.film_time", "Time in the film")));
        let line = Rect::from_center_size(r.center(), vec2(r.width(), 4.0));
        let v = ui.visuals();
        let on = |t: f64| r.left() + r.width() * (t / film.length) as f32;
        let ink = accent(v.dark_mode);
        ui.painter().rect_filled(line, 2.0, v.weak_text_color().gamma_multiply(0.35));
        ui.painter().rect_filled(line.with_max_x(on(self.at)), 2.0, ink);
        for c in film.chapters.iter().skip(1).map(|c| c.start).chain([film.end()]) {
            let there = self.at >= c;
            ui.painter().vline(on(c), line.y_range().expand(3.0), Stroke::new(1.5, if there { ink } else { v.weak_text_color().gamma_multiply(0.7) }));
        }
        ui.painter().circle_filled(pos2(on(self.at), line.center().y), if resp.hovered() || resp.dragged() { 7.5 } else { 6.0 }, ink);
        if let Some(p) = resp.interact_pointer_pos().filter(|_| resp.is_pointer_button_down_on() || resp.clicked()) {
            self.at = ((p.x - r.left()) / r.width()).clamp(0.0, 1.0) as f64 * film.length;
        }
        self.held = resp.is_pointer_button_down_on();
    }

    fn export_part(&mut self, ui: &mut Ui, out: &mut Asked) {
        match &self.making {
            #[cfg(not(target_arch = "wasm32"))]
            Some(Making::Elsewhere { .. }) => self.making_part(ui),
            #[cfg(target_arch = "wasm32")]
            Some(Making::Here(_)) => self.making_part(ui),
            Some(Making::Done(b)) => {
                let label = fill("arch.save_film", "Save the GIF ({size} MB)…", &[("size", &format!("{:.1}", b.len() as f64 / 1e6))]);
                out.save = crate::ui::first_button(ui, &label, vec2(170.0, 28.0)).clicked();
            }
            _ => {
                let b = ui.add(egui::Button::new(t("arch.export_film", "Export as GIF…")).min_size(vec2(0.0, 28.0)));
                if let Some(Making::Failed(why)) = &self.making {
                    ui.label(RichText::new(why).size(12.0).color(crate::ui::bad(ui)));
                }
                egui::Popup::menu(&b).align(egui::RectAlign::TOP_END).show(|ui| {
                    ui.set_width(230.0);
                    for s in SIZES {
                        if crate::ui::item(ui, &format!("{} × {}", s[0], s[1]), "") {
                            out.export = Some(s);
                        }
                    }
                    ui.label(RichText::new(t("arch.film_made_here", "It's made on this computer, in the colours that are shown now.")).size(12.0).weak());
                });
            }
        }
    }

    fn making_part(&mut self, ui: &mut Ui) {
        if ui.button(t("arch.cancel", "Cancel")).clicked() {
            return self.stop_making();
        }
        let part = self.progress().unwrap_or(0.0);
        let bar = ui.add(egui::ProgressBar::new(part).desired_width(120.0).show_percentage());
        bar.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ProgressIndicator, true, t("arch.making_film", "Making the file")));
    }
}
