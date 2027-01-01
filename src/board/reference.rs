//! Objects of a landscape on a board. All that the board has is which one it is. What it's called is asked for anew each time, by whoever looks:
//! so it's as it is now, and whoever may not see the landscape learns nothing of it, not even from a copy of the board.

use crate::architecture::ObjectKind;
use crate::architecture_ui::kind_word;
use crate::lang::t;
use crate::model::{Element, Kind, Scene};
use crate::{shape, text};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::sync::Arc;

const KEY: &str = "excalipanelObject";
pub const SIZE: [f64; 2] = [220.0, 90.0];
const NAME: f64 = 20.0;
const ABOUT: f64 = 14.0;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Reference {
    pub landscape: String,
    pub object: String,
}

/// What somebody may know of one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "state")]
pub enum Now {
    There {
        name: String,
        kind: ObjectKind,
        /// What the landscape is called.
        within: String,
    },
    /// It was deleted from a landscape that they may look at.
    Gone { within: String },
    /// They may not look at the landscape, or there's none. Which of these isn't told.
    Hidden,
}

impl Now {
    /// What's written on it: a line, and a smaller one below it.
    pub fn words(now: Option<&Now>) -> (String, String) {
        match now {
            Some(Now::There { name, kind, within }) => (name.clone(), format!("{} · {within}", kind_word(*kind))),
            Some(Now::Gone { within }) => (t("board.object_gone", "Not there any more").into(), within.clone()),
            Some(Now::Hidden) => (t("board.object", "An object").into(), t("board.object_hidden", "hidden from you").into()),
            None => (t("board.object", "An object").into(), t("board.object_asked", "of a landscape").into()),
        }
    }
}

pub fn reference(e: &Element) -> Option<Reference> {
    let r: Reference = serde_json::from_value(e.custom(KEY)?.clone()).ok()?;
    let fine = |i: &str| !i.is_empty() && i.len() <= 64 && i.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    (fine(&r.landscape) && fine(&r.object)).then_some(r)
}

/// A box for an object, with nothing on it that says which one.
pub fn place(e: &mut Element, r: &Reference) {
    e.kind = Kind::Rectangle;
    (e.width, e.height) = (SIZE[0], SIZE[1]);
    e.set_custom(KEY, json!(r));
}

/// A line that fits into a width, cut if it has to be.
fn fitting(s: &str, size: f64, width: f64) -> String {
    let wide = |s: &str| text::measure(5, size, text::default_line_height(5), s).0;
    let s: String = s.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(120).collect();
    if wide(&s) <= width {
        return s;
    }
    let mut all: Vec<char> = s.chars().collect();
    while all.len() > 1 && wide(&format!("{}…", all.iter().collect::<String>())) > width {
        all.pop();
    }
    format!("{}…", all.iter().collect::<String>().trim_end())
}

/// A drawing with what such boxes stand for written on them, as it's seen by whoever may know that. For pictures and files, which go elsewhere.
pub fn drawn(s: &Scene, now: impl Fn(&Reference) -> Option<Now>) -> Scene {
    let mut out = Scene { elements: Vec::with_capacity(s.elements.len()), files: s.files.clone(), app_state: s.app_state.clone() };
    for e in &s.elements {
        let Some(r) = reference(e) else {
            out.elements.push(e.clone());
            continue;
        };
        let mut b = (**e).clone();
        b.forget_custom(KEY);
        let c = shape::center(e);
        let (name, about) = Now::words(now(&r).as_ref());
        let group = crate::model::new_id();
        b.group_ids.insert(0, group.clone());
        let line = |s: &str, size: f64, down: f64| {
            let s = fitting(s, size, (e.width - 16.0).max(20.0));
            let height = text::default_line_height(5);
            let (w, h) = text::measure(5, size, height, &s);
            let mut l = Element::new(Kind::Text);
            (l.x, l.y, l.width, l.height) = (c[0] - w / 2.0, c[1] + down - h / 2.0, w, h);
            (l.text, l.original_text, l.font_size, l.line_height) = (Some(s.clone()), Some(s), Some(size), Some(height));
            (l.font_family, l.text_align) = (Some(5.into()), Some("center".into()));
            (l.stroke_color, l.opacity, l.frame_id, l.group_ids) = (e.stroke_color.clone(), e.opacity, e.frame_id.clone(), b.group_ids.clone());
            Arc::new(l)
        };
        let lines = [line(&name, NAME, -ABOUT * 0.7), line(&about, ABOUT, NAME * 0.8)];
        out.elements.push(Arc::new(b));
        out.elements.extend(lines);
    }
    out
}
