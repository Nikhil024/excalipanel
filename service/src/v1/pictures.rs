//! Pictures of diagrams and flows, drawn as the app draws them. Small ones are kept in memory for as long as nothing on them changes. No
//! landscape waits while one is drawn.

use super::call::At;
use super::{Answer, Call};
use crate::Service;
use crate::error::{Error, Result};
use crate::policy::Right;
use crate::store::digest;
use excalidraw_rs::architecture::dynamic::{self, Told};
use excalidraw_rs::architecture::picture::{self, Look, PADDING, Shown};
use excalidraw_rs::architecture::{Diagram, Flow, Id, Model, technologies};
use excalidraw_rs::export::{self, Paper, Settings};
use excalidraw_rs::geom::Bounds;
use excalidraw_rs::model::{Files, Scene};
use excalidraw_rs::raster::{self, Images};
use excalidraw_rs::{color, pdf};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize, Serializer};
use serde_json::json;
use std::collections::BTreeSet;
use std::sync::Arc;

/// So many dots a picture may have. Each takes 4 bytes while it's drawn.
const MOST_DOTS: f64 = 40e6;

/// The images that a diagram shows, and no others.
fn files(s: &Service, landscape: &str, m: &Model, d: &Diagram) -> Result<Files> {
    let drawn = d.under.iter().chain(&d.drawing).filter_map(|e| e.file_id.as_ref());
    let icons = d.placements.values().filter_map(|p| technologies::shown_on(m, m.meant(m.objects.get(&p.object)?))).filter(|t| t.custom).map(|t| &t.icon);
    let mut out = Files::new();
    for id in drawn.chain(icons).collect::<BTreeSet<&Id>>() {
        if let Some(f) = s.store.image(landscape, id)? {
            out.insert(id.clone(), Arc::new(f));
        }
    }
    Ok(out)
}

/// The elements of a diagram as they're to be seen.
pub fn scene(s: &Service, landscape: &str, m: &Model, d: &Diagram, shown: &Shown) -> Result<Scene> {
    Ok(picture::picture(m, d, &files(s, landscape, m, d)?, shown))
}

/// A flow as a diagram of its own.
pub fn told(s: &Service, landscape: &str, m: &Model, d: &Diagram, flow: &Flow, how: Told) -> Result<Option<Scene>> {
    Ok(dynamic::told(m, flow, how, &files(s, landscape, m, d)?))
}

fn bounds(s: &Scene, dark: bool) -> Bounds {
    let images = Images::default();
    let cx = raster::Context { dark, canvas: s.background(), files: &s.files, images: &images };
    raster::drawn_bounds(&s.elements, &cx).expand(PADDING)
}

/// How a picture is made: a width in pixels, or else a scale.
#[derive(Clone, Copy, Debug)]
pub struct How {
    pub dark: bool,
    pub background: bool,
    pub width: Option<f64>,
    pub scale: f64,
    pub editable: bool,
    pub paper: Paper,
    pub landscape: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Format {
    #[default]
    Png,
    Svg,
    Pdf,
}

impl Format {
    pub fn mime(self) -> &'static str {
        match self {
            Format::Png => "image/png",
            Format::Svg => "image/svg+xml",
            Format::Pdf => "application/pdf",
        }
    }

    pub fn ending(self) -> &'static str {
        match self {
            Format::Png => "png",
            Format::Svg => "svg",
            Format::Pdf => "pdf",
        }
    }
}

/// Draws it, or says why it can't be drawn.
pub fn draw(s: &Scene, title: &str, format: Format, h: &How) -> std::result::Result<Vec<u8>, String> {
    if s.elements.is_empty() {
        return Err("There's nothing on it.".into());
    }
    if format == Format::Pdf {
        let set = Settings { dark: h.dark, background: h.background, paper: h.paper, landscape: h.landscape, each_frame: false, padding: PADDING, ..Default::default() };
        let images = Images::default();
        let cx = raster::Context { dark: h.dark, canvas: s.background(), files: &s.files, images: &images };
        let pages = export::pages(&s.elements, title, &set, &cx)?;
        return Ok(pdf::pdf(&pages, title, set.page_size(), h.background, &cx));
    }
    let b = bounds(s, h.dark);
    let width = h.width.unwrap_or(b.width() * h.scale);
    if format == Format::Png && width * width * b.height() / b.width().max(1.0) > MOST_DOTS {
        return Err(picture::TOO_LARGE.into());
    }
    let look = Look { dark: h.dark, background: h.background, width, editable: h.editable };
    match format {
        Format::Png => picture::png(s, &look),
        _ => picture::svg(s, &look).map(String::into_bytes),
    }
}

// ----------------------------------------------------------------------- small ones

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum SmallFormat {
    #[default]
    Png,
    Svg,
}

/// How a small picture is to be. It's never larger than the diagram itself.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Small {
    /// In pixels, from 16 to 1024. Without it it's 320.
    width: Option<u32>,
    /// It fits into this as well. Without it it's as large as the width.
    height: Option<u32>,
    dark: Option<bool>,
    format: Option<SmallFormat>,
}

/// Where the small picture of something is.
#[derive(Clone, Debug, Serialize, JsonSchema)]
pub(super) struct Thumbnail {
    /// The diagram or the flow.
    pub id: Id,
    pub name: String,
    /// It's another one as soon as the picture looks different.
    pub print: String,
    /// The address of the picture on this server.
    pub path: String,
}

/// What tells one picture from another. In a landscape an image never becomes another one, so its id is enough there. Elsewhere it can be any.
fn print(landscape: &str, s: &Scene) -> String {
    let all: Vec<_> = s.elements.iter().map(|e| e.to_json()).collect();
    digest(json!([landscape, s.background(), all, s.files.keys().collect::<Vec<_>>()]).to_string().as_bytes())[..24].into()
}

/// A state of a landscape, to be drawn once nobody has to wait for it.
fn model(c: &Call, l: &str) -> Result<(Model, u64)> {
    c.may(l, Right::Export)?;
    c.model(l, |m| Ok(m.clone()))
}

/// A diagram, and the flow on it if it's that.
pub(super) type Pictured = (Arc<Diagram>, Option<Id>);

pub(super) fn small(c: &Call, of: impl FnOnce(&Model) -> Result<Pictured>) -> Result<Answer> {
    let (l, q): (_, Small) = (c.id("landscape")?, c.query()?);
    let (w, dark, svg) = (q.width.unwrap_or(320), q.dark.unwrap_or(false), q.format == Some(SmallFormat::Svg));
    let h = q.height.unwrap_or(w);
    if !(16..=1024).contains(&w) || !(16..=1024).contains(&h) {
        return Err(Error::Bad("A small picture is from 16 to 1024 pixels wide and high.".into()));
    }
    let (m, r) = model(c, &l)?;
    let (d, flow) = of(&m)?;
    let s = scene(&c.s, &l, &m, &d, &Shown { flow, ..Default::default() })?;
    let made = c.s.asked.small.picture((print(&l, &s), format!("{w}x{h} {svg}"), dark), || {
        if s.elements.is_empty() {
            return blank(&s, w, h, dark, svg);
        }
        let b = bounds(&s, dark);
        // a very long one is still so wide that something can be seen of it
        let width = f64::from(w).min(f64::from(h) * b.width() / b.height().max(1.0)).min(b.width()).max(16.0);
        let how = How { dark, background: true, width: Some(width), scale: 1.0, editable: false, paper: Paper::AsDrawn, landscape: false };
        draw(&s, &d.name, if svg { Format::Svg } else { Format::Png }, &how).map_err(Error::Broken)
    })?;
    let (mime, ending) = if svg { ("image/svg+xml", "svg") } else { ("image/png", "png") };
    Ok(Answer::file(mime, &format!("{}.{ending}", d.name), made.to_vec()).of_revision(r))
}

/// A diagram with nothing on it is still a picture.
fn blank(s: &Scene, w: u32, h: u32, dark: bool, svg: bool) -> Result<Vec<u8>> {
    let c = color::resolve(s.background(), dark);
    if svg {
        return Ok(format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\"><rect width=\"100%\" height=\"100%\" fill=\"{}\"/></svg>\n", c.css()).into_bytes());
    }
    let mut p = tiny_skia::Pixmap::new(w, h).ok_or_else(|| Error::Broken("a picture of no size".into()))?;
    p.fill(tiny_skia::Color::from_rgba8(c.0, c.1, c.2, c.3));
    p.encode_png().map_err(|e| Error::Broken(format!("a picture: {e}")))
}

/// One of a list. It's only looked at if it's on the page that was asked for.
struct Listed<'a> {
    c: &'a Call,
    l: &'a str,
    m: &'a Model,
    at: &'a str,
    d: Arc<Diagram>,
    flow: Option<Id>,
}

impl Serialize for Listed<'_> {
    fn serialize<S: Serializer>(&self, to: S) -> std::result::Result<S::Ok, S::Error> {
        use serde::ser::Error as _;
        let s = scene(&self.c.s, self.l, self.m, &self.d, &Shown { flow: self.flow.clone(), ..Default::default() }).map_err(S::Error::custom)?;
        let (id, name, kind) = match &self.flow {
            Some(f) => (f, self.m.flows.get(f).map(|f| f.name.clone()).unwrap_or_default(), "flows"),
            None => (&self.d.id, self.d.name.clone(), "diagrams"),
        };
        Thumbnail { id: id.clone(), name, print: print(self.l, &s), path: format!("/api/v1/landscapes/{}/{kind}/{id}/thumbnail{}", self.l, self.at) }.serialize(to)
    }
}

pub(super) fn list(c: &Call, of: impl FnOnce(&Model) -> Vec<(String, Arc<Diagram>, Option<Id>)>) -> Result<Answer> {
    let l = c.id("landscape")?;
    let (m, r) = model(c, &l)?;
    let at = match c.at()? {
        At { draft: Some(d), .. } => format!("?draft={d}"),
        At { version: Some(v), .. } => format!("?version={v}"),
        _ => String::new(),
    };
    let all: Vec<_> = of(&m).into_iter().map(|(k, d, flow)| (k, Listed { c, l: &l, m: &m, at: &at, d, flow })).collect();
    Ok(c.page(all)?.of_revision(r))
}
