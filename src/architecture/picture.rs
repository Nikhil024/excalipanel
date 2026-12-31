//! Diagrams as pictures: what's hidden isn't in them at all, and what's dimmed is dimmed. A flow can be shown on one, or
//! only one way through it.

use super::overlay::{Overlay, Seen};
use super::{Diagram, Flow, Id, Model, Step, flows, view};
use crate::export::{self, Settings};
use crate::geom::*;
use crate::model::{Element, Files, Kind, Roundness, Scene};
use crate::shape;
use crate::text;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// How much is left of what's dimmed.
const DIM: f64 = 0.22;
/// Wider pictures than this are more than programs open.
pub const WIDEST: f64 = 16_000.0;
pub const PADDING: f64 = 20.0;

/// What's to be seen of a diagram.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown {
    pub overlay: Overlay,
    /// A flow, whose steps get their numbers.
    pub flow: Option<Id>,
    /// Only the way over this path of it, and none beside it.
    pub path: Option<Id>,
    /// Whether there's a key even if the diagram has none.
    pub key: bool,
    /// Objects can be found again by the project they're from. It's for the user's own files.
    pub keep_marks: bool,
    pub project: Id,
}

/// The steps of a flow that are told on the way over a path. Without a path these are all.
pub fn on_the_way<'a>(f: &'a Flow, path: Option<&str>) -> Vec<&'a Step> {
    let Some(path) = path.filter(|p| flows::path(&f.steps, p).is_some()) else { return flows::all(&f.steps) };
    // the paths that lead to it, and for each step with a choice which one was taken
    let mut taken: BTreeMap<&str, &str> = BTreeMap::new();
    for s in flows::all(&f.steps) {
        for p in s.paths() {
            if p.id == path || flows::path(&p.steps, path).is_some() {
                taken.insert(&s.id, &p.id);
            }
        }
    }
    let told = |s: &&Step| flows::around(&f.steps, &s.id).iter().all(|(at, on)| !matches!(at.kind, super::StepKind::Alternate { .. }) || taken.get(at.id.as_str()).is_none_or(|t| *t == on.id));
    flows::all(&f.steps).into_iter().filter(told).collect()
}

fn badge(id: &str, s: &str, middle: Pt) -> [Element; 2] {
    let (w, h) = text::measure(5, 14.0, 1.25, s);
    let mut b = Element { id: format!("{id}-number-back"), kind: Kind::Rectangle, ..Default::default() };
    (b.width, b.height) = ((w + 14.0).max(24.0), 24.0);
    [b.x, b.y] = [middle[0] - b.width / 2.0, middle[1] - 12.0];
    (b.stroke_width, b.roughness, b.fill_style) = (1.0, 0.0, "solid".into());
    (b.stroke_color, b.background_color) = ("#ffffff".into(), "#5f3dc4".into());
    b.roundness = Some(Roundness { kind: 3, value: Some(12.0) });
    let mut t = Element { id: format!("{id}-number"), kind: Kind::Text, ..Default::default() };
    (t.width, t.height) = (w, h);
    [t.x, t.y] = [middle[0] - w / 2.0, middle[1] - h / 2.0];
    (t.text, t.original_text) = (Some(s.into()), Some(s.into()));
    (t.font_size, t.line_height, t.stroke_color) = (Some(14.0), Some(1.25), "#ffffff".into());
    t.font_family = Some(serde_json::json!(5));
    [b, t]
}

/// The elements that are seen of a diagram, and only these.
pub fn picture(m: &Model, d: &Diagram, files: &Files, what: &Shown) -> Scene {
    // the key comes last, as it only tells of what's seen
    let keyed = if what.key { Some(view::with_key(d)) } else { d.key.as_ref().map(|_| d.clone()) };
    let bare;
    let d = if d.key.is_some() {
        bare = Diagram { key: None, ..d.clone() };
        &bare
    } else {
        d
    };
    let mut s = super::as_drawing(m, d, files, &what.project, what.keep_marks);
    let parts: BTreeMap<Id, Id> = view::project(m, d, files).elements.iter().filter_map(|e| Some((e.id.clone(), view::stands_with(e)?))).collect();
    if what.overlay.by_owner {
        super::ownership::paint(m, d, &mut s.elements, &|e| parts.get(&e.id).cloned());
    }
    let mut seen = what.overlay.on(m, d);
    let flow = what.flow.as_ref().and_then(|f| m.flows.get(f)).filter(|f| f.diagram == d.id);
    let mut numbers: BTreeMap<Id, Vec<String>> = BTreeMap::new();
    if let Some(f) = flow {
        let all = flows::numbers(&f.steps);
        let mut told: BTreeSet<Id> = BTreeSet::new();
        let steps = on_the_way(f, what.path.as_deref());
        // the start and the end would show all of it
        for s in steps.iter().filter(|s| !s.has_paths() && !matches!(s.kind, super::StepKind::Introduction | super::StepKind::Conclusion)) {
            let lit = flows::lit(m, f, s);
            told.extend(lit.placements.iter().cloned().chain(lit.edges.keys().cloned()));
        }
        for (part, of) in flows::on_canvas(m, f) {
            let here: Vec<String> = of.iter().filter(|i| steps.iter().any(|s| s.id == **i)).map(|i| all[i].clone()).collect();
            if !here.is_empty() {
                numbers.insert(part, here);
            }
        }
        for p in d.placements.keys().chain(d.edges.keys()).filter(|p| !told.contains(*p)) {
            seen.entry(p.clone()).or_insert(Seen::Dimmed);
        }
    }
    let look = |e: &Element| parts.get(&e.id).and_then(|p| seen.get(p)).copied().unwrap_or_default();
    let ways = what.overlay.hidden_ways(m, d);
    let on_way = |e: &Element| e.id.strip_suffix("-via").or(e.id.strip_suffix("-via-back")).is_some_and(|i| ways.contains(i));
    let gone: BTreeSet<Id> = s.elements.iter().filter(|e| look(e) == Seen::Hidden || on_way(e)).map(|e| e.id.clone()).collect();
    for e in &mut s.elements {
        let dimmed = look(e) == Seen::Dimmed;
        let e = Arc::make_mut(e);
        e.opacity *= if dimmed { DIM } else { 1.0 };
    }
    take_out(&mut s, &|i| gone.contains(i));
    let mut on_top = vec![];
    for (part, n) in numbers.iter().filter(|(p, _)| seen.get(*p) != Some(&Seen::Hidden)) {
        let Some(e) = s.elements.iter().find(|e| e.id == *part) else { continue };
        let label = s.elements.iter().find(|t| t.id == view::name_id(part));
        let at = match label.filter(|_| e.has_points()) {
            Some(l) => [l.x + l.width / 2.0, l.y - 13.0],
            None if e.has_points() => shape::scene_bounds(e).center(),
            None => [e.x + 30.0, e.y],
        };
        on_top.extend(badge(part, &n.join(", "), at));
    }
    s.elements.extend(on_top.into_iter().map(Arc::new));
    if let Some(k) = keyed {
        s.elements.extend(view::key_of(m, &k, &what.overlay, what.keep_marks));
    }
    s
}

/// Says below a picture which version or proposal it's of.
pub fn caption(s: &mut Scene, words: &str) {
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    let Some(b) = s.elements.iter().map(|e| shape::scene_bounds(e)).reduce(Bounds::union) else { return };
    let (w, h) = text::measure(5, 16.0, 1.25, &words);
    let mut t = Element { id: "source-of-picture".into(), kind: Kind::Text, x: b.x1, y: b.y2 + 24.0, width: w, height: h, ..Default::default() };
    (t.text, t.original_text) = (Some(words.clone()), Some(words));
    (t.font_size, t.line_height, t.stroke_color) = (Some(16.0), Some(1.25), "#5c636a".into());
    t.font_family = Some(serde_json::json!(5));
    s.elements.push(Arc::new(t));
}

/// Takes elements out of a drawing, with their images. Nothing that's left tells of them.
pub fn take_out(s: &mut Scene, gone: &dyn Fn(&str) -> bool) {
    s.elements.retain(|e| !gone(&e.id));
    for e in &mut s.elements {
        let tells = e.bound_elements.iter().flatten().any(|b| gone(&b.id)) || [&e.start_binding, &e.end_binding].into_iter().flatten().any(|b| gone(&b.element_id));
        if !tells {
            continue;
        }
        let e = Arc::make_mut(e);
        if let Some(l) = &mut e.bound_elements {
            l.retain(|b| !gone(&b.id));
        }
        for b in [&mut e.start_binding, &mut e.end_binding] {
            *b = b.take().filter(|b| !gone(&b.element_id));
        }
    }
    let used: BTreeSet<&String> = s.elements.iter().filter_map(|e| e.file_id.as_ref()).collect();
    s.files = s.files.iter().filter(|(id, _)| used.contains(*id)).map(|(id, f)| (id.clone(), f.clone())).collect();
}

/// How a picture is made.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub dark: bool,
    pub background: bool,
    /// In pixels.
    pub width: f64,
    /// Whether the drawing goes along, to go on with it in Excalidraw.
    pub editable: bool,
}

impl Default for Look {
    fn default() -> Self {
        Look { dark: false, background: true, width: 1600.0, editable: false }
    }
}

pub const TOO_LARGE: &str = "The picture would be too large. Choose a smaller width.";

fn settings(s: &Scene, look: &Look) -> Result<Settings, String> {
    if !(16.0..=WIDEST).contains(&look.width) {
        return Err(TOO_LARGE.into());
    }
    let images = crate::raster::Images::default();
    let cx = crate::raster::Context { dark: look.dark, canvas: s.background(), files: &s.files, images: &images };
    let b = crate::raster::drawn_bounds(&s.elements, &cx).expand(PADDING);
    // sizes are rounded up, so a hair less gives exactly this many
    let scale = (look.width - 1e-6) / b.width().max(1.0);
    // a very high one takes more memory than there may be
    if look.width * b.height() * scale > 120e6 {
        return Err(TOO_LARGE.into());
    }
    Ok(Settings { scale, background: look.background, dark: look.dark, padding: PADDING, ..Default::default() })
}

pub fn png(s: &Scene, look: &Look) -> Result<Vec<u8>, String> {
    let set = settings(s, look)?;
    let png = export::png(&s.elements, &s.files, s.background(), &set)?;
    Ok(if look.editable { crate::embed::into_png(png, &s.to_file()) } else { png })
}

pub fn svg(s: &Scene, look: &Look) -> Result<String, String> {
    let set = settings(s, look)?;
    let drawing = look.editable.then(|| s.to_file());
    export::svg(&s.elements, &s.files, s.background(), &set, drawing.as_deref())
}
