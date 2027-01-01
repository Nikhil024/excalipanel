//! Pictures of boards, files of them, and what the objects are called that are on one. What somebody may not see of a landscape isn't told here
//! either, and a picture that's for several people has no names of objects in it at all.

use super::rights::seen;
use super::{MOST_ELEMENTS, MOST_IMAGES, scene_of};
use crate::error::{Error, Result};
use crate::orgs::caller;
use crate::policy::Right;
use crate::shown::clean_for;
use crate::Service;
use excalidraw_rs::architecture::picture::{self, Look};
use excalidraw_rs::board::reference::{Now, Reference, drawn, reference};
use excalidraw_rs::export::{self, Settings};
use excalidraw_rs::model::{Crop, Element, FileData, Kind, Scene};
use excalidraw_rs::raster;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

/// How large a picture in a list is at most.
const SMALL: [f64; 2] = [480.0, 300.0];
/// A board with more on it than this has no picture in lists, as drawing one would keep others waiting.
const MOST_DRAWN: usize = 4000;
const MOST_ASKED: usize = 500;
/// Each letter is drawn as a shape of its own. With more of them a picture would take long to draw, and be too large for whoever gets it.
const MOST_LETTERS: usize = 60_000;
/// How many letters of one text there are in a small picture, where nobody can read them anyway.
const SOME_LETTERS: usize = 1000;
/// So much of images at most is in one picture, and so many different ones. The rest isn't shown.
const MOST_OF_IMAGES: usize = 64 << 20;

/// What a picture shows, for whoever keeps some.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Small,
    Whole,
}

impl Service {
    /// What objects are called now, for somebody.
    pub fn references(&self, organization: &str, user: &str, all: &[Reference]) -> Result<Vec<Now>> {
        if all.len() > MOST_ASKED {
            return Err(Error::Bad(format!("At most {MOST_ASKED} at once.")));
        }
        let wanted: BTreeSet<&String> = all.iter().map(|r| &r.landscape).collect();
        let mut may = BTreeSet::new();
        {
            let db = self.store.db();
            for l in wanted {
                match caller(&db, l, user) {
                    // one of somewhere else can only be there by mistake, or by somebody who tries something
                    Ok(c) if c.organization == organization && c.may(Right::Browse) => drop(may.insert(l)),
                    Ok(_) | Err(Error::NotFound | Error::Sso(_) | Error::Place | Error::NotAllowed(_)) => {}
                    Err(e) => return Err(e),
                }
            }
        }
        let mut names: BTreeMap<&Reference, Now> = BTreeMap::new();
        for l in may {
            let of: Vec<&Reference> = all.iter().filter(|r| r.landscape == *l).collect();
            let found = self.hub.look(l, |x| {
                let m = &x.project().model;
                let within = m.landscape.name.clone();
                of.iter().map(|r| match m.objects.get(&r.object) {
                    Some(o) => { let of = m.meant(o); Now::There { name: if o.name.is_empty() { of.name.clone() } else { o.name.clone() }, kind: o.kind, within: within.clone() } }
                    None => Now::Gone { within: within.clone() },
                }).collect::<Vec<_>>()
            })?;
            names.extend(of.into_iter().zip(found));
        }
        Ok(all.iter().map(|r| names.get(r).cloned().unwrap_or(Now::Hidden)).collect())
    }

    /// A board as a file of somebody's own. Objects of landscapes are boxes with their names there, as far as they may know these.
    pub fn board_file(&self, board: &str, user: &str) -> Result<(String, String)> {
        let (b, s) = self.board_scene(board, user)?;
        let all: Vec<Reference> = s.elements.iter().filter_map(|e| reference(e)).collect::<BTreeSet<_>>().into_iter().take(MOST_ASKED).collect();
        let now: BTreeMap<Reference, Now> = all.iter().cloned().zip(self.references(&b.organization, user, &all)?).collect();
        Ok((b.name, drawn(&s, |r| now.get(r).cloned()).to_file()))
    }

    /// A small picture of a board, for a list. Nothing if there's nothing on it.
    pub fn board_picture(&self, board: &str, user: &str, dark: bool) -> Result<Option<Arc<Vec<u8>>>> {
        let b = seen(&self.store.db(), board, user, Right::Browse)?.board;
        let png = self.board_gate.picture((format!("{} {}", b.id, b.seq), "small".into(), dark), || {
            let s = scene_of(&self.store.db(), &b.id)?;
            small(&s, dark)
        })?;
        Ok((!png.is_empty()).then_some(png))
    }
}

/// Without what only whoever edits it needs, and with images no larger than they're seen.
fn for_all(s: &Scene, width: f64) -> Scene {
    let mut s = drawn(s, |_| None);
    let files = std::mem::take(&mut s.files);
    // the same image can be on a board thousands of times
    let mut made: HashMap<String, Option<(String, Option<Crop>)>> = HashMap::new();
    let mut size = 0;
    for e in &mut s.elements {
        if e.kind != Kind::Image {
            continue;
        }
        let e = Arc::make_mut(e);
        let Some(f) = e.file_id.take().and_then(|i| files.get(&i).cloned()) else { continue };
        let shown = [e.width.min(width), e.height.min(width)];
        let (n, room) = (made.len(), size < MOST_OF_IMAGES && made.len() < MOST_IMAGES as usize);
        let it = made.entry(format!("{} {:?} {:?}", f.id, e.crop, shown.map(f64::round))).or_insert_with(|| {
            let (f, crop) = clean_for(&f, e.crop.as_ref(), Some(shown)).filter(|_| room)?;
            size += f.data_url.len();
            let id = format!("picture-{n}");
            s.files.insert(id.clone(), Arc::new(FileData { id: id.clone(), ..f }));
            Some((id, crop))
        });
        if let Some((id, crop)) = it {
            (e.file_id, e.crop) = (Some(id.clone()), crop.clone());
        }
    }
    s
}

/// How much there is to draw, as if all of it were letters. `line` is how many of these a line of a hatched area is like, or nothing
/// if it isn't drawn here but only written down, which is far less.
fn letters(s: &Scene, line: usize) -> usize {
    let of = |e: &Element| {
        let words = match e.kind {
            Kind::Text | Kind::StickyNote => e.shown_text().len(),
            Kind::Frame => e.title().len(),
            _ => 0,
        };
        let across = e.width.hypot(e.height);
        let hatched = e.fill_style != "solid" && e.background_color != "transparent";
        let lines = if hatched { (across / (e.stroke_width * 4.0).max(0.1)).min(6000.0) as usize } else { 0 };
        let dashes = if e.stroke_style == "solid" { 0 } else { (across / 8.0).min(1e6) as usize / 40 };
        words + (if line == 0 { lines / 3 } else { lines * line }) + dashes + e.points.len() / 10
    };
    s.elements.iter().map(|e| of(e)).sum()
}

fn bounds(s: &Scene, dark: bool) -> excalidraw_rs::geom::Bounds {
    let images = raster::Images::default();
    let cx = raster::Context { dark, canvas: s.background(), files: &s.files, images: &images };
    raster::drawn_bounds(&s.elements, &cx)
}

fn small(s: &Scene, dark: bool) -> Result<Vec<u8>> {
    if s.elements.is_empty() || s.elements.len() > MOST_DRAWN {
        return Ok(vec![]);
    }
    let mut s = for_all(s, SMALL[0]);
    for e in &mut s.elements {
        let long = |t: &Option<String>| t.as_ref().is_some_and(|t| t.len() > SOME_LETTERS);
        if long(&e.text) || long(&e.name) {
            let e = Arc::make_mut(e);
            for t in [&mut e.text, &mut e.name].into_iter().flatten() {
                *t = t.chars().take(SOME_LETTERS).collect();
            }
        }
    }
    // before it's found out how large it is, which draws all of it as well
    if letters(&s, 8) > 4 * MOST_LETTERS {
        // plain areas and lines take no time
        for e in s.elements.iter_mut().filter(|e| e.fill_style != "solid" || e.stroke_style != "solid") {
            let e = Arc::make_mut(e);
            (e.fill_style, e.stroke_style) = ("solid".into(), "solid".into());
        }
        if letters(&s, 8) > 4 * MOST_LETTERS {
            return Ok(vec![]);
        }
    }
    let b = bounds(&s, dark);
    let (w, h) = (b.width().max(1.0), b.height().max(1.0));
    if !(w * h).is_finite() {
        return Ok(vec![]);
    }
    let width = (w * (SMALL[1] / h).min(SMALL[0] / w).min(1.0)).clamp(2.0, SMALL[0]);
    picture::png(&s, &Look { dark, background: true, width, editable: false }).or(Ok(vec![]))
}

/// The whole of a board as a picture that can be made larger, for whoever has a link. Objects of landscapes have no names there.
pub(super) fn large(s: &Scene, dark: bool) -> Result<String> {
    if s.elements.len() > MOST_ELEMENTS || letters(s, 0) > MOST_LETTERS {
        return Err(Error::Conflict("There's too much on this board to be shown here.".into()));
    }
    if s.elements.is_empty() {
        let c = excalidraw_rs::color::resolve(s.background(), dark).css();
        return Ok(format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 400 300\" width=\"400\" height=\"300\"><rect width=\"100%\" height=\"100%\" fill=\"{c}\"/></svg>\n"));
    }
    let s = for_all(s, 2400.0);
    let set = Settings { scale: 1.0, background: true, dark, padding: picture::PADDING, ..Default::default() };
    export::svg(&s.elements, &s.files, s.background(), &set, None).map_err(Error::Broken)
}

