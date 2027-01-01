//! Pictures of boards, files of them, and what the objects are called that are on one. What somebody may not see of a landscape isn't told here
//! either, and a picture that's for several people has no names of objects in it at all.

use super::rights::seen;
use super::{MOST_ELEMENTS, scene_of};
use crate::error::{Error, Result};
use crate::orgs::caller;
use crate::policy::Right;
use crate::shown::clean_for;
use crate::Service;
use excalidraw_rs::architecture::picture::{self, Look};
use excalidraw_rs::board::reference::{Now, Reference, drawn, reference};
use excalidraw_rs::export::{self, Settings};
use excalidraw_rs::model::{FileData, Kind, Scene};
use excalidraw_rs::raster;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// How large a picture in a list is at most.
const SMALL: [f64; 2] = [480.0, 300.0];
/// A board with more on it than this has no picture in lists, as drawing one would keep others waiting.
const MOST_DRAWN: usize = 4000;
const MOST_ASKED: usize = 500;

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
    let mut files = std::mem::take(&mut s.files);
    let mut n = 0;
    for e in &mut s.elements {
        if e.kind != Kind::Image {
            continue;
        }
        let e = Arc::make_mut(e);
        let f = e.file_id.take().and_then(|i| files.get(&i).cloned());
        let Some((f, crop)) = f.and_then(|f| clean_for(&f, e.crop.as_ref(), Some([e.width.min(width), e.height.min(width)]))) else { continue };
        n += 1;
        let id = format!("picture-{n}");
        (e.file_id, e.crop) = (Some(id.clone()), crop);
        s.files.insert(id.clone(), Arc::new(FileData { id, ..f }));
    }
    files.clear();
    s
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
    let s = for_all(s, SMALL[0]);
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
    if s.elements.len() > MOST_ELEMENTS {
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

