//! The versions of a project as a short film of one of its diagrams: what there is at a moment, and how that's drawn. A screen
//! and a picture both go by this, so what's exported is what was watched.

use super::motion::{Curve, Path, ink, round_of, tint};
use crate::architecture::{Connection, Id, Kind, Model, Object, ObjectKind, view};
use crate::geom::*;
use crate::lang::{fill_plain, plain};
use crate::model::{Element, Files, Kind as Shape};
use crate::raster::{self, Images, PixelRect};
use crate::shape;
use egui::{Color32, Pos2, Rect, pos2, vec2};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

/// No more than so many versions are told one by one. Those before them are how it starts.
pub const MOST: usize = 10;
/// The size that lengths are given for. They get larger along with the picture.
const WIDTH: f32 = 1280.0;
const HEIGHT: f32 = 720.0;
const OPENING: f64 = 1.7;
const ENDING: f64 = 4.5;
/// What's left of something that's gone.
const GHOST: f64 = 0.3;

const NEW: Color32 = Color32::from_rgb(0x2f, 0x9e, 0x44);
const OTHER: Color32 = Color32::from_rgb(0xf0, 0x8c, 0x00);
const GONE: Color32 = Color32::from_rgb(0xe0, 0x31, 0x31);

/// How a project was once.
pub struct Moment {
    /// Of the version. How it is now has none.
    pub id: Option<Id>,
    pub name: String,
    pub notes: String,
    pub author: String,
    pub time: i64,
    pub model: Arc<Model>,
}

/// What changed on the diagram from one moment to the next.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Count {
    pub objects: usize,
    pub connections: usize,
    pub changed: usize,
    pub removed: usize,
}

impl Count {
    fn all(&self) -> usize {
        self.objects + self.connections + self.changed + self.removed
    }
}

/// Something on the diagram, with all that's drawn for it.
struct Thing {
    elements: Vec<Arc<Element>>,
    line: Option<Path>,
    bounds: Bounds,
    /// Whether it's an object or a connection, and not only a frame or drawn.
    counts: bool,
    /// When it appears, if it's new.
    comes: Option<f64>,
    /// When it lights up for having changed.
    flashes: Option<f64>,
    /// Where its elements were before, by their ids.
    from: HashMap<Id, [f64; 4]>,
    was: Option<Path>,
}

struct Ghost {
    elements: Vec<Arc<Element>>,
    line: Option<Path>,
    bounds: Bounds,
    counts: bool,
    since: f64,
    /// If it's there again later.
    until: f64,
}

pub struct Chapter {
    pub version: Option<Id>,
    pub name: String,
    pub notes: String,
    pub about: String,
    pub count: Count,
    pub objects: usize,
    pub connections: usize,
    pub start: f64,
    pub length: f64,
    /// When what stays goes to its new place.
    glides: f64,
    things: Vec<Thing>,
    /// What to look at.
    look: Bounds,
    chips: Vec<(String, Color32)>,
}

pub struct Film {
    pub project: String,
    pub diagram: Id,
    pub diagram_name: String,
    pub chapters: Vec<Chapter>,
    pub length: f64,
    ghosts: Vec<Ghost>,
    background: String,
    range: String,
    /// The words of the card at the end, with their numbers.
    numbers: Vec<(usize, String)>,
    authors: String,
    objects: String,
    connections: String,
    changed: String,
    removed: String,
}

fn day(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms).map_or(String::new(), |d| d.with_timezone(&chrono::Local).format("%Y-%m-%d").to_string())
}

/// What of an object or a connection can be seen on a diagram. Where it is doesn't count.
fn print(m: &Model, d: &crate::architecture::Diagram, part: &str) -> Option<String> {
    let names = |k: Kind, l: &[Id]| l.iter().map(|i| m.name_of(k, i)).collect::<Vec<_>>();
    if let Some(p) = d.placements.get(part) {
        let o: &Object = m.objects.get(&p.object)?;
        let known = (names(Kind::Tag, &o.tags), names(Kind::Technology, &o.technologies), names(Kind::Team, &o.teams));
        return Some(format!("{:?}", (&o.name, o.kind, &o.subtype, o.count, &m.meant(o).name, o.external, o.status, &o.caption, &o.description, known)));
    }
    let c: &Connection = m.connections.get(&d.edges.get(part)?.connection)?;
    Some(format!("{:?}", (&c.name, &c.from, &c.to, &c.via, c.direction, c.relation, c.status, &c.description, names(Kind::Tag, &c.tags), names(Kind::Technology, &c.technologies))))
}

fn prints(m: &Model, diagram: &str) -> BTreeMap<Id, String> {
    let Some(d) = m.diagrams.get(diagram) else { return BTreeMap::new() };
    d.placements.keys().chain(d.edges.keys()).filter_map(|p| Some((p.clone(), print(m, d, p)?))).collect()
}

fn difference(m: &Model, d: &str, a: &BTreeMap<Id, String>, b: &BTreeMap<Id, String>) -> Count {
    let is_object = |i: &Id| m.diagrams.get(d).is_some_and(|d| d.placements.contains_key(i));
    let new = |o: bool| b.keys().filter(|i| !a.contains_key(*i) && is_object(i) == o).count();
    Count {
        objects: new(true),
        connections: new(false),
        changed: b.iter().filter(|(i, p)| a.get(*i).is_some_and(|q| q != *p)).count(),
        removed: a.keys().filter(|i| !b.contains_key(*i)).count(),
    }
}

/// The diagram with most to tell over these moments.
fn best(all: &[&Moment]) -> Option<Id> {
    let diagrams: std::collections::BTreeSet<&Id> = all.iter().flat_map(|m| m.model.diagrams.keys()).collect();
    let score = |d: &Id| {
        let p: Vec<_> = all.iter().map(|m| prints(&m.model, d)).collect();
        // one that was made late is new as a whole then, which is no past to tell of
        let first = p.iter().position(|p| !p.is_empty()).unwrap_or(p.len());
        let changes: usize = p.windows(2).zip(&all[1..]).skip(first).map(|(w, m)| difference(&m.model, d, &w[0], &w[1]).all()).sum();
        // among those with as much, the one with more on it
        (changes, p.last().map_or(0, BTreeMap::len))
    };
    let scored: Vec<((usize, usize), &Id)> = diagrams.into_iter().map(|d| (score(d), d)).filter(|s| s.0.0 > 0).collect();
    scored.into_iter().max_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(a.1))).map(|s| s.1.clone())
}

fn place(e: &Element) -> [f64; 4] {
    [e.x, e.y, e.width, e.height]
}

impl Film {
    /// Nothing if there aren't two moments that differ in what's seen.
    pub fn new(project: &str, all: &[Moment], hidden: &HashSet<Id>, files: &Files) -> Option<Film> {
        let shown: Vec<&Moment> = all.iter().filter(|m| m.id.as_ref().is_none_or(|i| !hidden.contains(i))).collect();
        let late = &shown[shown.len().saturating_sub(MOST)..];
        let diagram = best(late)?;
        // what changed nothing that's seen isn't told, but is in the next
        let mut told: Vec<(&Moment, BTreeMap<Id, String>, Count)> = vec![];
        for m in late {
            let p = prints(&m.model, &diagram);
            let count = difference(&m.model, &diagram, told.last().map_or(&BTreeMap::new(), |l| &l.1), &p);
            if count.all() > 0 {
                told.push((m, p, count));
            }
        }
        if told.len() < 2 {
            return None;
        }
        let mut film = Film {
            project: project.into(),
            diagram_name: told.iter().rev().find_map(|x| Some(x.0.model.diagrams.get(&diagram)?.name.clone())).unwrap_or_default(),
            chapters: vec![],
            length: 0.0,
            ghosts: vec![],
            background: told.last().and_then(|x| x.0.model.diagrams.get(&diagram)?.background.clone()).unwrap_or_else(|| "#ffffff".into()),
            range: {
                let (a, b) = (day(told[0].0.time), day(told[told.len() - 1].0.time));
                if a == b { a } else { fill_plain("arch.from_day_to_day", "{from} to {to}", &[("from", &a), ("to", &b)]) }
            },
            numbers: vec![],
            authors: String::new(),
            objects: plain("arch.objects_low", "objects").into(),
            connections: plain("arch.connections_low", "connections").into(),
            changed: plain("arch.changed_one", "Changed").into(),
            removed: plain("arch.film_gone", "Removed").into(),
            diagram,
        };
        let mut before: BTreeMap<Id, Thing> = BTreeMap::new();
        for (i, (m, p, count)) in told.iter().enumerate() {
            let earlier = if i > 0 { &told[i - 1].1 } else { &BTreeMap::new() };
            before = film.add(m, p, earlier, *count, before, files);
        }
        let sum = |f: fn(&Count) -> usize| film.chapters.iter().skip(1).map(|c| f(&c.count)).sum::<usize>();
        let last = film.chapters.last().expect("at least two");
        film.numbers = vec![
            (film.chapters.len(), plain("arch.film_versions", "versions").into()),
            (last.objects, film.objects.clone()),
            (last.connections, film.connections.clone()),
            (sum(|c| c.objects + c.connections), plain("arch.film_added", "added since the first").into()),
            (sum(|c| c.changed), plain("arch.film_changed", "changed").into()),
            (sum(|c| c.removed), plain("arch.film_removed", "removed").into()),
        ];
        let mut authors: Vec<String> = told.iter().map(|x| x.0.author.trim().to_string()).filter(|a| !a.is_empty()).collect();
        authors.sort();
        authors.dedup();
        film.authors = authors.join(", ");
        film.length = last.start + last.length + ENDING;
        Some(film)
    }

    /// One more version. Gives what's on the diagram after it.
    fn add(&mut self, m: &Moment, now: &BTreeMap<Id, String>, was: &BTreeMap<Id, String>, count: Count, mut before: BTreeMap<Id, Thing>, files: &Files) -> BTreeMap<Id, Thing> {
        let first = self.chapters.is_empty();
        let start = self.chapters.last().map_or(0.0, |c| c.start + c.length);
        let scene = m.model.diagrams.get(&self.diagram).map(|d| view::project(&m.model, d, files)).unwrap_or_default();
        let mut order: Vec<Id> = vec![];
        let mut things: BTreeMap<Id, Thing> = BTreeMap::new();
        for e in &scene.elements {
            let of = view::stands_with(e).unwrap_or_else(|| e.id.clone());
            let old = before.get(&of).and_then(|b| b.elements.iter().find(|x| x.id == e.id));
            // the same picture is only made once
            let e = old.filter(|o| **o == *e).unwrap_or(e);
            let b = shape::scene_bounds(e);
            let line = (e.kind == Shape::Arrow && now.contains_key(&of) && !things.contains_key(&of)).then(|| Path::of(e));
            let is_group = |o: &str| m.model.objects.get(o).is_none_or(|o| o.kind == ObjectKind::Group);
            let counts = match view::part(e) {
                Some(view::Part::Node { object, .. }) => !is_group(&object),
                Some(view::Part::Edge { .. }) => true,
                _ => false,
            };
            match things.get_mut(&of) {
                Some(t) => {
                    t.bounds = t.bounds.union(b);
                    t.elements.push(e.clone());
                }
                None => {
                    order.push(of.clone());
                    things.insert(of, Thing { elements: vec![e.clone()], line, bounds: b, counts, comes: None, flashes: None, from: HashMap::new(), was: None });
                }
            }
        }
        // first the camera, then what goes, then what moves, then what comes
        let mut at = start + if first { OPENING } else { 0.45 };
        let gone: Vec<Id> = before.keys().filter(|i| !things.contains_key(*i)).cloned().collect();
        let mut look: Option<Bounds> = None;
        let mut see = |b: Bounds| look = Some(look.map_or(b, |l| l.union(b)));
        for i in &gone {
            let t = before.remove(i).expect("just listed");
            if was.contains_key(i) {
                see(t.bounds);
            }
            self.ghosts.push(Ghost { elements: t.elements, line: t.line, bounds: t.bounds, counts: t.counts, since: at, until: f64::INFINITY });
        }
        at += if gone.is_empty() { 0.0 } else { 0.9 };
        let glides = at;
        let mut moved = false;
        for (i, t) in &mut things {
            let Some(b) = before.get(i) else { continue };
            for e in &t.elements {
                if let Some(o) = b.elements.iter().find(|o| o.id == e.id).filter(|o| place(o) != place(e)) {
                    t.from.insert(e.id.clone(), place(o));
                    moved = true;
                }
            }
            t.was = b.line.clone().filter(|p| t.line.as_ref() != Some(p));
            moved |= t.was.is_some();
        }
        at += if moved { 0.7 } else { 0.0 };
        // objects from the left and the top, and each line once both of its ends are there
        let mut new: Vec<(bool, Id)> = order.iter().filter(|i| !before.contains_key(*i)).map(|i| (things[i].line.is_some(), i.clone())).collect();
        let place_of = |i: &Id| {
            let b = things[i].bounds;
            (b.x1 + b.y1 * 0.6, -b.width() * b.height())
        };
        new.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| place_of(&a.1).0.total_cmp(&place_of(&b.1).0)));
        let step = |n: usize, most: f64| if n > 1 { (most / n as f64).min(0.22) } else { 0.0 };
        let (boxes, lines) = (new.iter().filter(|n| !n.0).count(), new.iter().filter(|n| n.0).count());
        let mut end = at;
        for (n, (_, i)) in new.iter().filter(|n| !n.0).enumerate() {
            let when = at + n as f64 * step(boxes, 1.8);
            things.get_mut(i).expect("in it").comes = Some(when);
            end = when + 0.35;
        }
        at = if boxes > 0 { (at + step(boxes, 1.8) * boxes as f64 * 0.7 + 0.25).max(at) } else { at };
        for (n, (_, i)) in new.iter().filter(|n| n.0).enumerate() {
            let when = at + n as f64 * step(lines, 1.6);
            things.get_mut(i).expect("in it").comes = Some(when);
            end = when + 0.6;
        }
        for (_, i) in new.iter().filter(|n| now.contains_key(&n.1)) {
            see(things[i].bounds);
        }
        for g in &mut self.ghosts {
            // it may be there once more, or something else is where it was
            let id = g.elements.first().map(|e| view::stands_with(e).unwrap_or_else(|| e.id.clone()));
            let taken = |t: &&Thing| t.counts && t.bounds.expand(-6.0).intersects(&g.bounds);
            let back = id.and_then(|i| things.get(&i)).into_iter().chain(things.values().filter(taken)).filter_map(|t| t.comes);
            g.until = back.fold(g.until, f64::min);
        }
        let changed: Vec<&Id> = now.iter().filter(|(i, p)| was.get(*i).is_some_and(|q| q != *p)).map(|x| x.0).collect();
        for (n, i) in changed.iter().enumerate() {
            if let Some(t) = things.get_mut(*i) {
                see(t.bounds);
                let when = end + n as f64 * step(changed.len(), 0.8);
                t.flashes = Some(when);
            }
        }
        if !changed.is_empty() {
            end += step(changed.len(), 0.8) * changed.len() as f64 + 1.1;
        }
        let whole = things.values().map(|t| t.bounds).chain(self.ghosts.iter().map(|g| g.bounds)).reduce(Bounds::union).unwrap_or(Bounds::from_corners([0.0, 0.0], [600.0, 400.0]));
        let words = m.name.chars().count() + m.notes.chars().count();
        let read = (1.3 + words as f64 * 0.04).clamp(1.8, 6.0);
        let d = m.model.diagrams.get(&self.diagram);
        let author = m.author.trim();
        let about = if author.is_empty() { day(m.time) } else { format!("{} · {author}", day(m.time)) };
        let mut chips = vec![];
        for (n, key, one, many, color) in [
            (count.objects, "objects", plain("arch.plus_object", "+1 object"), "+{n} objects", NEW),
            (count.connections, "connections", plain("arch.plus_connection", "+1 connection"), "+{n} connections", NEW),
            (count.changed, "changed", plain("arch.one_changed", "1 changed"), "{n} changed", OTHER),
            (count.removed, "removed", plain("arch.one_removed", "1 removed"), "{n} removed", GONE),
        ] {
            if n > 0 {
                let text = if n == 1 { one.to_string() } else { fill_plain(&format!("arch.chip_{key}"), many, &[("n", &n.to_string())]) };
                chips.push((text, color));
            }
        }
        // in the order they're drawn
        let mut all: Vec<Thing> = vec![];
        let rank: HashMap<&Id, usize> = order.iter().enumerate().map(|(i, o)| (o, i)).collect();
        let mut listed: Vec<(&Id, &Thing)> = things.iter().collect();
        listed.sort_by_key(|t| rank[t.0]);
        all.extend(listed.into_iter().map(|(_, t)| t.again()));
        let objects = d.map_or(0, |d| d.placements.values().filter(|p| m.model.objects.get(&p.object).is_some_and(|o| o.kind != ObjectKind::Group)).count());
        self.chapters.push(Chapter {
            version: m.id.clone(),
            name: m.name.clone(),
            notes: m.notes.split_whitespace().collect::<Vec<_>>().join(" "),
            about,
            count,
            objects,
            connections: d.map_or(0, |d| d.edges.len()),
            start,
            length: (end - start + 0.6).max(read + if first { OPENING } else { 0.5 }),
            glides,
            things: all,
            look: if first { whole } else { look.unwrap_or(whole) },
            chips,
        });
        things
    }

    /// The chapter that's told at a time.
    pub fn chapter_at(&self, t: f64) -> usize {
        self.chapters.partition_point(|c| c.start <= t).saturating_sub(1)
    }

    /// When all of a chapter is there to be seen and at rest, for those who don't want it to move.
    pub fn still_of(&self, chapter: usize) -> f64 {
        let c = &self.chapters[chapter.min(self.chapters.len() - 1)];
        c.start + c.length - 0.01
    }

    /// Where the card at the end starts.
    pub fn end(&self) -> f64 {
        self.length - ENDING
    }

    fn whole(&self, chapter: usize) -> Bounds {
        let c = &self.chapters[chapter];
        let ghosts = self.ghosts.iter().filter(|g| g.since < c.start + c.length).map(|g| g.bounds);
        c.things.iter().map(|t| t.bounds).chain(ghosts).reduce(Bounds::union).unwrap_or(c.look)
    }
}

impl Thing {
    fn again(&self) -> Thing {
        Thing { elements: self.elements.clone(), line: self.line.clone(), bounds: self.bounds, counts: self.counts, comes: self.comes, flashes: self.flashes, from: self.from.clone(), was: self.was.clone() }
    }
}

// ----------------------------------------------------------------- drawing

/// What a film is drawn on. All is in points.
pub trait Paper {
    /// Pixels in a point.
    fn dots(&self) -> f32;
    /// A picture with its top left there, so many times as large as it is in pixels.
    fn picture(&mut self, s: &Rc<Sprite>, at: Pos2, larger: f32, alpha: f32);
    fn line(&mut self, pts: &[Pos2], width: f32, color: Color32);
    fn ring(&mut self, r: Rect, round: f32, width: f32, color: Color32);
    fn area(&mut self, r: Rect, round: f32, color: Color32);
}

/// The picture of an element at a size.
pub struct Sprite {
    pub pixels: tiny_skia::Pixmap,
    pub region: PixelRect,
    pub scale: f64,
    /// The scale that was wanted, which is larger if that's too large for one picture.
    wanted: f64,
    /// What a screen has made of it.
    pub texture: std::cell::RefCell<Option<egui::TextureHandle>>,
}

/// The pictures that were made, and the words. They're kept as long as they're used.
#[derive(Default)]
pub struct Sprites {
    all: HashMap<usize, (Arc<Element>, Rc<Sprite>, u64)>,
    words: HashMap<String, Arc<Element>>,
    images: Images,
    files: Files,
    round: u64,
    /// How many dots a picture has at most to each side.
    pub most: u32,
}

impl Sprites {
    pub fn new(files: Files) -> Sprites {
        Sprites { files, most: 6000, ..Default::default() }
    }

    /// Lets go of what wasn't used for a while.
    fn next(&mut self) {
        self.round += 1;
        let now = self.round;
        if now.is_multiple_of(64) {
            self.all.retain(|_, s| now - s.2 < 200);
        }
    }

    /// An element at a scale. While the camera moves the one at hand will do, so that nothing stutters.
    fn of(&mut self, e: &Arc<Element>, scale: f64, still: bool, dark: bool, hole: Option<Bounds>, canvas: &str) -> Option<Rc<Sprite>> {
        let key = Arc::as_ptr(e) as usize;
        let round = self.round;
        if let Some(s) = self.all.get_mut(&key) {
            let near = s.1.wanted / scale;
            if near == 1.0 || !still && (0.45..2.2).contains(&near) {
                s.2 = round;
                return Some(s.1.clone());
            }
        }
        let d = shape::draw(e, dark, canvas);
        let ink = raster::ink_bounds(e, &d);
        if ink.is_empty() {
            return None;
        }
        let (wanted, most) = (scale, self.most.clamp(16, 6000));
        let scale = scale.min((most - 3) as f64 / ink.width().max(ink.height()));
        let (x, y) = ((ink.x1 * scale).floor() as i64 - 1, (ink.y1 * scale).floor() as i64 - 1);
        let (x2, y2) = ((ink.x2 * scale).ceil() as i64 + 1, (ink.y2 * scale).ceil() as i64 + 1);
        let region = PixelRect { x, y, w: (x2 - x).clamp(1, most as i64) as u32, h: (y2 - y).clamp(1, most as i64) as u32 };
        let cx = raster::Context { dark, canvas, files: &self.files, images: &self.images };
        let pixels = raster::render_element(e, &d, scale, region, hole, &cx)?;
        let s = Rc::new(Sprite { pixels, region, scale, wanted, texture: Default::default() });
        self.all.insert(key, (e.clone(), s.clone(), round));
        Some(s)
    }

    /// Words as an element, `size` points high and no wider than `width`.
    fn words(&mut self, s: &str, size: f32, color: &str, width: f32, lines: usize) -> Arc<Element> {
        let key = format!("{size} {color} {width} {lines} {s}");
        if let Some(e) = self.words.get(&key) {
            return e.clone();
        }
        let mut text = crate::text::wrap(6, size as f64, s, width as f64);
        if text.split('\n').count() > lines {
            let short: Vec<&str> = text.split('\n').take(lines).collect();
            text = short.join("\n").trim_end().to_string() + "…";
        }
        let (w, h) = crate::text::measure(6, size as f64, 1.3, &text);
        let mut e = Element { id: key.clone(), kind: Shape::Text, width: w, height: h, ..Default::default() };
        (e.text, e.original_text, e.stroke_color) = (Some(text.clone()), Some(text), color.into());
        (e.font_size, e.line_height, e.font_family) = (Some(size as f64), Some(1.3), Some(serde_json::json!(6)));
        let e = Arc::new(e);
        self.words.insert(key, e.clone());
        e
    }
}

/// One frame of a film, while it's drawn.
struct Shot<'a> {
    paper: &'a mut dyn Paper,
    sprites: &'a mut Sprites,
    dark: bool,
    canvas: &'a str,
    /// The point of the diagram at the top left of the area, and how large all is.
    scroll: Pt,
    zoom: f64,
    area: Rect,
    /// Points for each length that's given.
    k: f32,
    still: bool,
}

impl Shot<'_> {
    fn on(&self, p: Pt) -> Pos2 {
        self.area.min + vec2(((p[0] - self.scroll[0]) * self.zoom) as f32, ((p[1] - self.scroll[1]) * self.zoom) as f32)
    }

    fn rect(&self, b: Bounds) -> Rect {
        Rect::from_min_max(self.on([b.x1, b.y1]), self.on([b.x2, b.y2]))
    }

    fn blit(&mut self, e: &Arc<Element>, origin: Pos2, zoom: f64, alpha: f64, hole: Option<Bounds>, still: bool) {
        if alpha <= 0.004 {
            return;
        }
        let dots = self.paper.dots();
        let scale = zoom * dots as f64;
        let Some(s) = self.sprites.of(e, scale, still, self.dark, hole, self.canvas) else { return };
        let larger = (scale / s.scale) as f32;
        let snap = |v: f32| if still { (v * dots).round() / dots } else { v };
        let at = pos2(snap(origin.x), snap(origin.y)) + vec2(s.region.x as f32, s.region.y as f32) * larger / dots;
        let r = Rect::from_min_size(at, vec2(s.region.w as f32, s.region.h as f32) * larger / dots);
        if r.intersects(self.area) {
            self.paper.picture(&s, at, larger, alpha as f32);
        }
    }

    fn element(&mut self, e: &Arc<Element>, by: Pt, alpha: f64, hole: Option<Bounds>) {
        let at = self.on([e.x + by[0], e.y + by[1]]);
        let still = self.still;
        self.blit(e, at, self.zoom, alpha * e.opacity / 100.0, hole, still);
    }

    /// Words with a corner or their middle there. Gives where they are.
    #[allow(clippy::too_many_arguments)]
    fn words(&mut self, s: &str, at: Pos2, align: [f32; 2], size: f32, color: &str, width: f32, lines: usize, alpha: f64) -> Rect {
        let k = self.k;
        let e = self.sprites.words(s, size, color, width, lines);
        let r = Rect::from_min_size(at, vec2(e.width as f32, e.height as f32) * k);
        let r = r.translate(-vec2(r.width() * align[0], r.height() * align[1]));
        self.blit(&e, r.min, k as f64, alpha, None, true);
        r
    }

    fn halo(&mut self, r: Rect, round: f64, color: Color32, strength: f64) {
        let k = (self.zoom as f32).clamp(0.4, 1.5) * 1.4;
        let round = (round * self.zoom) as f32;
        self.paper.ring(r.expand(1.0 * k), round + 1.0 * k, 2.2 * k, color.gamma_multiply(0.85 * strength as f32));
        for i in 0..9 {
            let (u, by) = ((i as f32 + 0.5) / 9.0, (3.0 + i as f32 * 2.0) * k);
            self.paper.ring(r.expand(by), round + by, 2.0 * k + 0.6, color.gamma_multiply(0.26 * (1.0 - u) * (1.0 - u) * strength as f32));
        }
    }

    /// A line that's drawn from its start, or that goes to another place.
    fn line(&mut self, e: &Element, path: &Path, part: f64, alpha: f64, glow: f64) {
        let to = path.length() * part;
        let color = ink(&e.stroke_color, self.dark).gamma_multiply(alpha as f32);
        let width = ((e.stroke_width * self.zoom) as f32).max(0.7);
        let screen = |s: &Self, l: Vec<Pt>| l.into_iter().map(|p| s.on(p)).collect::<Vec<_>>();
        if glow > 0.0 {
            let pts = screen(self, path.part(0.0, to));
            for (w, a) in [(14.0, 0.10), (9.0, 0.16), (5.0, 0.28)] {
                self.paper.line(&pts, w * self.zoom as f32, NEW.gamma_multiply(a * (glow * alpha) as f32));
            }
        }
        let dash = match e.stroke_style.as_str() {
            "dashed" => Some((9.0, 18.0)),
            "dotted" => Some((1.5, 9.0)),
            _ => None,
        };
        match dash {
            Some((long, every)) => {
                let mut s = 0.0;
                while s < to {
                    let pts = screen(self, path.part(s, (s + long).min(to)));
                    self.paper.line(&pts, width, color);
                    s += every;
                }
            }
            None => {
                let pts = screen(self, path.part(0.0, to));
                self.paper.line(&pts, width, color);
            }
        }
        let size = 30f64.min(path.length() * 0.5);
        if to < size * 0.7 {
            return;
        }
        for (is, tip, from) in [(e.end_arrowhead.is_some(), to, to - size * 0.6), (e.start_arrowhead.is_some(), 0.0, size * 0.6)] {
            let (tip, from) = (path.point(tip), path.point(from));
            let d = dist(tip, from);
            if is && d > 0.0 {
                let base = add(tip, mul(sub(from, tip), size / d));
                for angle in [-20f64, 20.0] {
                    let pts = screen(self, vec![tip, rotate(base, tip, angle.to_radians())]);
                    self.paper.line(&pts, width, color);
                }
            }
        }
    }

    fn chip(&mut self, s: &str, at: Pos2, size: f32, color: Color32, alpha: f64) -> Rect {
        let k = self.k;
        let e = self.sprites.words(s, size, "#ffffff", 400.0, 1);
        let r = Rect::from_min_size(at, vec2(e.width as f32 + 16.0, e.height as f32 + 6.0) * k);
        self.paper.area(r, r.height() / 2.0, color.gamma_multiply(alpha as f32));
        // colours turn around in the dark, and white on a colour stays white
        let dark = std::mem::replace(&mut self.dark, false);
        self.blit(&e, r.min + vec2(8.0, 3.0) * k, k as f64, alpha, None, true);
        self.dark = dark;
        r
    }
}

/// From 0 to 1 over a stretch of time.
fn part(t: f64, start: f64, length: f64) -> f64 {
    ((t - start) / length).clamp(0.0, 1.0)
}

impl Film {
    /// Where the camera is, and whether it rests.
    fn camera(&self, i: usize, t: f64, room: Rect) -> (Pt, f64, bool) {
        let fit = |b: Bounds, most: f64| {
            let b = b.expand(24.0);
            let zoom = (room.width() as f64 / b.width().max(1.0)).min(room.height() as f64 / b.height().max(1.0)).min(most);
            (b.center(), zoom)
        };
        let unit = self.unit(room);
        let of = |i: usize| {
            let whole = fit(self.whole(i), 1.3 * unit);
            if i == 0 {
                return whole;
            }
            // close enough to see it, and far enough to know where it is
            let near = fit(self.chapters[i].look.expand(90.0), 1.3 * unit);
            if near.1 < whole.1 * 1.12 { whole } else { (near.0, near.1.min(whole.1 * 1.4)) }
        };
        let end = self.end();
        let last = self.chapters.len() - 1;
        let (from, to, u) = if t >= end - 0.7 {
            (of(last), fit(self.whole(last), 1.3 * unit), part(t, end - 0.7, 0.7))
        } else if i > 0 {
            (of(i - 1), of(i), part(t, self.chapters[i].start, 0.6))
        } else {
            (of(0), of(0), 1.0)
        };
        let u = Curve::Both.at(u);
        let zoom = from.1 * (to.1 / from.1).powf(u);
        (lerp(from.0, to.0, u), zoom, u >= 1.0 || dist(from.0, to.0) < 0.01 && from.1 == to.1)
    }

    /// How large the words are for a room of that size.
    fn unit(&self, room: Rect) -> f64 {
        ((room.width() + 80.0) / WIDTH).min((room.height() + 200.0) / HEIGHT).max(0.3) as f64
    }

    /// Draws how it is at a time, into an area.
    pub fn draw(&self, t: f64, area: Rect, paper: &mut dyn Paper, sprites: &mut Sprites, dark: bool) {
        sprites.next();
        let t = t.clamp(0.0, self.length);
        let k = (area.width() / WIDTH).min(area.height() / HEIGHT);
        let i = self.chapter_at(t);
        let c = &self.chapters[i];
        let room = Rect::from_min_max(area.min + vec2(44.0, 98.0) * k, area.max - vec2(44.0, 132.0) * k);
        let (center, zoom, rests) = self.camera(i, t, room);
        let mid = room.center() - area.min;
        let scroll = sub(center, [mid.x as f64 / zoom, mid.y as f64 / zoom]);
        let ground = ink(&self.background, dark);
        paper.area(area, 0.0, ground);
        let mut s = Shot { paper, sprites, dark, canvas: &self.background, scroll, zoom, area, k, still: rests };
        for g in self.ghosts.iter().filter(|g| t >= g.since && t < g.until) {
            s.gone(g, t, &self.removed, t < c.start + c.length && g.since >= c.start);
        }
        let mut on_top: Vec<(&Thing, f64)> = vec![];
        for x in &c.things {
            s.thing(x, t, c);
            if let Some(f) = x.flashes.filter(|f| t > *f && t < f + 1.5) {
                on_top.push((x, f));
            }
        }
        for (x, f) in on_top {
            let u = part(t, f, 1.5);
            // there quickly, and gone slowly
            let strength = if u < 0.2 { u / 0.2 } else { 1.0 - Curve::Both.at((u - 0.2) / 0.8) };
            let name = x.elements.iter().find(|e| e.kind == Shape::Text).filter(|_| x.line.is_some());
            let r = s.rect(name.map_or(x.elements.first().map_or(x.bounds, |e| shape::scene_bounds(e)), |e| shape::scene_bounds(e).expand(3.0)));
            s.halo(r, name.map_or(x.elements.first().map_or(0.0, |e| round_of(e)), |_| 6.0), OTHER, strength);
            s.chip(&self.changed, r.right_top() + vec2(-30.0, -13.0) * k, 12.0, OTHER, strength);
        }
        self.captions(&mut s, i, t, ground);
        if t >= self.end() {
            self.card(&mut s, t, ground);
        }
    }

    fn captions(&self, s: &mut Shot, i: usize, t: f64, ground: Color32) {
        let (area, k, c) = (s.area, s.k, &self.chapters[i]);
        let (ink, weak) = ("#1e1e1e", "#5c636a");
        let end = part(t, self.end() - 0.3, 0.4);
        let opening = if i == 0 { part(t, OPENING - 0.3, 0.3) } else { 1.0 };
        let a = part(t, c.start, 0.35).min(opening) * (1.0 - end);
        // what's drawn below doesn't get in the way of the words
        let (top, low) = (area.top() + 80.0 * k, area.bottom() - 114.0 * k);
        s.paper.area(area.with_max_y(top), 0.0, ground.gamma_multiply(0.93 * opening as f32));
        s.paper.area(area.with_min_y(low), 0.0, ground.gamma_multiply(0.93 * opening as f32));
        // without an edge where that begins
        let (steps, high) = (9, (2.0 * k).max(0.5));
        for i in 0..steps {
            let (by, a) = (i as f32 * high, 0.93 * (1.0 - (i as f32 + 0.5) / steps as f32).powf(1.5) * opening as f32);
            for y in [top + by, low - by - high] {
                s.paper.area(Rect::from_min_size(pos2(area.left(), y), vec2(area.width(), high)), 0.0, ground.gamma_multiply(a));
            }
        }
        let at = area.min + vec2(44.0, 24.0) * k;
        s.words(&format!("{} · {}", self.project, self.diagram_name), at, [0.0, 0.0], 14.0, weak, 700.0, 1, opening * (1.0 - end));
        let r = s.words(&c.name, at + vec2(0.0, 20.0) * k, [0.0, 0.0], 25.0, ink, 900.0, 1, a);
        s.words(&c.about, pos2(r.right() + 14.0 * k, r.bottom() - 7.0 * k), [0.0, 1.0], 13.5, weak, 400.0, 1, a);
        // which of how many
        let n = self.chapters.len();
        s.words(&format!("{} / {n}", i + 1), pos2(area.right() - 44.0 * k, at.y), [1.0, 0.0], 14.0, weak, 200.0, 1, opening * (1.0 - end));
        let mut x = area.left() + 44.0 * k;
        for (text, color) in c.chips.iter().filter(|_| i > 0) {
            let r = s.chip(text, pos2(x, area.bottom() - 112.0 * k), 13.0, *color, a);
            x = r.right() + 7.0 * k;
        }
        if !c.notes.is_empty() {
            s.words(&c.notes, pos2(area.left() + 44.0 * k, area.bottom() - 78.0 * k), [0.0, 0.0], 18.0, ink, 850.0, 2, a);
        }
        // how much there is by now, with what's just coming and without what was struck through
        let count = |line: bool| {
            let is = |e: Option<&Arc<Element>>| e.and_then(|e| view::part(e)).is_some_and(|p| matches!(p, view::Part::Edge { .. }) == line && p != view::Part::Other);
            let there = c.things.iter().filter(|x| x.counts && is(x.elements.first()) && x.comes.is_none_or(|w| t >= w)).count();
            there + self.ghosts.iter().filter(|g| g.counts && g.since >= c.start && t < g.since && g.since < c.start + c.length && is(g.elements.first())).count()
        };
        for (j, (n, word)) in [(count(false), &self.objects), (count(true), &self.connections)].into_iter().enumerate() {
            let at = pos2(area.right() - (44.0 + 130.0 * (1 - j) as f32) * k, area.bottom() - 84.0 * k);
            let r = s.words(&n.to_string(), at, [1.0, 0.0], 30.0, ink, 200.0, 1, opening * (1.0 - end));
            s.words(word, pos2(r.right(), r.bottom() - 2.0 * k), [1.0, 0.0], 13.0, weak, 200.0, 1, opening * (1.0 - end));
        }
        if i == 0 && t < OPENING {
            let a = part(t, 0.0, 0.35) * (1.0 - part(t, OPENING - 0.35, 0.3));
            let m = area.center();
            s.words(&self.project, m - vec2(0.0, 26.0) * k, [0.5, 0.5], 46.0, ink, 1100.0, 1, a);
            s.words(&self.diagram_name, m + vec2(0.0, 24.0) * k, [0.5, 0.5], 22.0, weak, 1000.0, 1, a);
            s.words(&self.range, m + vec2(0.0, 58.0) * k, [0.5, 0.5], 15.0, weak, 1000.0, 1, a);
        }
    }

    /// The end: what came of it, in numbers.
    fn card(&self, s: &mut Shot, t: f64, ground: Color32) {
        let (area, k) = (s.area, s.k);
        let (ink, weak) = ("#1e1e1e", "#5c636a");
        let a = part(t, self.end(), 0.5);
        s.paper.area(area, 0.0, ground.gamma_multiply(0.93 * a as f32));
        let m = area.center();
        s.words(&self.project, m - vec2(0.0, 150.0) * k, [0.5, 0.5], 38.0, ink, 1100.0, 1, a);
        s.words(&format!("{} · {}", self.diagram_name, self.range), m - vec2(0.0, 108.0) * k, [0.5, 0.5], 16.0, weak, 1000.0, 1, a);
        // one mark for each version
        let n = self.chapters.len();
        let accent = crate::ui::accent(s.dark);
        let wide = 620.0 * k;
        let at = |i: usize| pos2(m.x - wide / 2.0 + wide * i as f32 / (n - 1) as f32, m.y - 62.0 * k);
        let far = part(t, self.end() + 0.3, 1.2);
        s.paper.line(&[at(0), at(n - 1)], 2.0 * k, Color32::from_gray(140).gamma_multiply(0.45 * a as f32));
        s.paper.line(&[at(0), at(0) + (at(n - 1) - at(0)) * far as f32], 3.0 * k, accent.gamma_multiply(a as f32));
        for i in 0..n {
            let on = far >= i as f64 / (n - 1) as f64;
            let r = if on { 6.0 } else { 4.0 } * k;
            let color = if on { accent } else { Color32::from_gray(150) };
            s.paper.area(Rect::from_center_size(at(i), vec2(2.0, 2.0) * r), r, color.gamma_multiply(a as f32));
        }
        let u = Curve::Out.at(part(t, self.end() + 0.3, 1.3));
        let each = 170.0 * k;
        for (i, (n, word)) in self.numbers.iter().enumerate() {
            let x = m.x + (i as f32 - (self.numbers.len() - 1) as f32 / 2.0) * each;
            s.words(&((*n as f64 * u).round() as usize).to_string(), pos2(x, m.y + 14.0 * k), [0.5, 0.5], 40.0, ink, 200.0, 1, a);
            s.words(word, pos2(x, m.y + 50.0 * k), [0.5, 0.5], 13.5, weak, 165.0, 2, a);
        }
        if !self.authors.is_empty() {
            s.words(&self.authors, m + vec2(0.0, 118.0) * k, [0.5, 0.5], 15.0, weak, 900.0, 2, a);
        }
    }
}

impl Shot<'_> {
    fn thing(&mut self, x: &Thing, t: f64, c: &Chapter) {
        let since = x.comes.map(|w| t - w);
        if since.is_some_and(|s| s < 0.0) {
            return;
        }
        let glide = Curve::Both.at(part(t, c.glides, 0.6));
        if let Some(line) = &x.line {
            let e = &x.elements[0];
            let draws = since.map_or(1.0, |s| Curve::Both.at((s / 0.5).min(1.0)));
            let glow = since.map_or(0.0, |s| 1.0 - part(s, 0.5, 1.0));
            let on_way = x.was.as_ref().filter(|_| glide < 1.0).map(|w| w.toward(line, glide));
            if draws < 1.0 || on_way.is_some() {
                self.line(e, on_way.as_ref().unwrap_or(line), draws, 1.0, glow);
            } else {
                if glow > 0.0 {
                    let pts: Vec<Pos2> = line.part(0.0, line.length()).into_iter().map(|p| self.on(p)).collect();
                    for (w, a) in [(14.0, 0.10), (9.0, 0.16), (5.0, 0.28)] {
                        self.paper.line(&pts, w * self.zoom as f32, NEW.gamma_multiply(a * glow as f32));
                    }
                }
                let hole = raster::label_hole(e, &x.elements).map(|b| b.translate([-e.x, -e.y]));
                self.element(e, [0.0, 0.0], 1.0, hole);
            }
            let words = since.map_or(1.0, |s| part(s, 0.4, 0.3));
            for e in &x.elements[1..] {
                self.element(e, x.off(e, glide), words, None);
            }
            return;
        }
        let a = since.map_or(1.0, |s| Curve::Out.at((s / 0.35).min(1.0)));
        for e in &x.elements {
            let from = x.from.get(&e.id).filter(|_| glide < 1.0);
            match from {
                // its size changes too
                Some(f) if e.kind == Shape::Rectangle && (f[2] != e.width || f[3] != e.height) => {
                    let mut now = (**e).clone();
                    let to = place(e);
                    [now.x, now.y, now.width, now.height] = std::array::from_fn(|i| f[i] + (to[i] - f[i]) * glide);
                    self.element(&Arc::new(now), [0.0, 0.0], a, None);
                }
                _ => self.element(e, x.off(e, glide), a, None),
            }
        }
        if let Some(s) = since.filter(|s| *s < 1.5) {
            let e = &x.elements[0];
            let strength = (s / 0.25).min(1.0) * (1.0 - Curve::Both.at(part(s, 0.35, 1.15)));
            let (r, color) = (self.rect(shape::scene_bounds(e)), tint(&e.stroke_color, self.dark));
            if view::part(e).is_some() {
                self.halo(r, round_of(e), color, strength);
            }
        }
    }

    /// Something that isn't there any more: struck through, and then only faint.
    fn gone(&mut self, g: &Ghost, t: f64, word: &str, fresh: bool) {
        let strike = Curve::Both.at(part(t, g.since, 0.35));
        let leaves = 1.0 - part(t, g.until - 0.3, 0.3);
        let alpha = (1.0 + (GHOST - 1.0) * part(t, g.since + 0.3, 0.5)) * leaves;
        for e in &g.elements {
            let hole = raster::label_hole(e, &g.elements).map(|b| b.translate([-e.x, -e.y]));
            self.element(e, [0.0, 0.0], alpha, hole);
        }
        let stays = 1.0 - 0.55 * part(t, g.since + 1.2, 0.6);
        let width = (3.0 * self.zoom as f32).clamp(1.5, 5.0);
        let color = GONE.gamma_multiply((stays * leaves) as f32);
        let own = g.elements.first().map_or(g.bounds, |e| shape::scene_bounds(e));
        let (a, b) = match &g.line {
            Some(l) => {
                let m = l.point(l.length() / 2.0);
                (add(m, [-13.0, 13.0]), add(m, [13.0, -13.0]))
            }
            None => ([own.x1 + own.width() * 0.06, own.y1 + own.height() * 0.62], [own.x2 - own.width() * 0.06, own.y1 + own.height() * 0.38]),
        };
        let pts = [self.on(a), self.on(lerp(a, b, strike))];
        self.paper.line(&pts, width, color);
        if fresh && g.line.is_none() {
            let u = part(t, g.since + 0.3, 0.3) * (1.0 - part(t, g.since + 2.2, 0.5));
            let at = self.rect(own).right_top() + vec2(-46.0, -13.0) * self.k;
            self.chip(word, at, 12.0, GONE, u);
        }
    }
}

impl Thing {
    /// How far an element is from its place.
    fn off(&self, e: &Element, glide: f64) -> Pt {
        self.from.get(&e.id).filter(|_| glide < 1.0).map_or([0.0, 0.0], |f| mul(sub([f[0], f[1]], [e.x, e.y]), 1.0 - glide))
    }
}
