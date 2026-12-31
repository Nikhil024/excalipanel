//! The key of a diagram: what its shapes, colours and lines mean. It has just what's on that diagram, so it's never kept, only
//! where it is.

use super::overlay::{About, Overlay, Seen};
use super::view::{FAINT, FONT, INK, colors, element, kind_name, label, pill, status_mark, type_name};
use super::{Diagram, Direction, Id, Level, Model, Object, ObjectKind, Relation, Status, Words, forms};
use crate::editor::set_global_points;
use crate::geom::Pt;
use crate::model::{Element, Kind, Roundness};
use crate::text;
use serde_json::json;
use std::collections::BTreeSet;
use std::sync::Arc;

/// The element that the key is moved and taken off by.
pub const KEY_ID: &str = "diagram-key";
const ROW: f64 = 30.0;
const PAD: f64 = 16.0;
const HEAD: f64 = 34.0;
/// How wide what's shown is, and how far the words are from it.
const SHOWN: f64 = 46.0;
const GAP: f64 = 12.0;
/// More than this are in two columns.
const HIGHEST: usize = 9;

/// How something in the key looks.
#[derive(Clone, Debug, PartialEq)]
pub enum Swatch {
    /// A box in these colours, with the icon of what it is.
    Box { stroke: String, fill: String, icon: Option<&'static str>, dashed: bool, faint: bool, frame: bool },
    /// A line, with whether it has an arrowhead at the start and at the end.
    Line { style: &'static str, heads: [bool; 2], faint: bool },
    /// What's written on a coloured ground: a status or a tag. The words are in it, and what it is comes next to it.
    Chip { text: String, ink: String, fill: String },
    /// The mark on a line that says what kind of a connection it is.
    Mark(Relation),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub words: String,
    pub swatch: Swatch,
}

fn icon_of(m: &Model, o: &Object) -> Option<&'static str> {
    let of = m.meant(o);
    match of.subtype {
        Some(s) => Some(forms::path_of(s)),
        None => Some(forms::kind_path(of.kind)).filter(|p| !p.is_empty()),
    }
}

/// What a diagram has that needs to be told, the shapes first. What's hidden by `look` isn't told, and what's in focus there is.
pub fn entries(m: &Model, d: &Diagram, look: &Overlay) -> Vec<Entry> {
    let seen = look.on(m, d);
    let hidden = |id: &Id| seen.get(id) == Some(&Seen::Hidden);
    let mut out: Vec<Entry> = vec![];
    let mut put = |e: Entry| if !out.iter().any(|o| o.words == e.words) { out.push(e) };
    let mut on: Vec<(&super::Placement, &Arc<Object>)> = d.placements.values().filter(|p| !hidden(&p.id)).filter_map(|p| Some((p, m.objects.get(&p.object)?))).collect();
    on.sort_by_cached_key(|(_, o)| {
        let of = m.meant(o);
        (o.kind == ObjectKind::Group, !d.level.kinds().contains(&o.kind), o.kind, of.external, of.kind, of.subtype, o.id.clone())
    });
    // the colours are those of the owners then, and say nothing about what something is
    let colors = |o: &Object| if look.by_owner { ("#868e96", "#f1f3f5") } else { colors(o) };
    let plain = |stroke: &str, fill: &str| Swatch::Box { stroke: stroke.into(), fill: fill.into(), icon: None, dashed: false, faint: false, frame: false };
    for (p, o) in &on {
        let open = p.inside.as_ref().is_some_and(|i| i.open);
        let (stroke, fill) = colors(m.meant(o));
        match o.kind {
            ObjectKind::Group => put(Entry { words: "Group".into(), swatch: Swatch::Box { stroke: stroke.into(), fill: "transparent".into(), icon: None, dashed: true, faint: false, frame: true } }),
            ObjectKind::Node => {
                let color = m.environments.get(&o.domain).filter(|e| !e.color.is_empty()).map_or(stroke, |e| &e.color);
                put(Entry { words: kind_name(m, o), swatch: Swatch::Box { stroke: color.into(), fill: "transparent".into(), icon: None, dashed: false, faint: false, frame: true } });
            }
            _ if open => {
                let words = format!("{}, with what's in it", kind_name(m, o));
                put(Entry { words, swatch: Swatch::Box { stroke: stroke.into(), fill: "transparent".into(), icon: None, dashed: false, faint: false, frame: true } });
            }
            _ => put(Entry { words: type_name(m, o), swatch: Swatch::Box { stroke: stroke.into(), fill: fill.into(), icon: icon_of(m, o), dashed: false, faint: false, frame: false } }),
        }
    }
    // statuses, by how they look on a box
    let statuses: BTreeSet<usize> = on.iter().filter(|(_, o)| o.kind != ObjectKind::Group).flat_map(|(_, o)| [o.status, m.meant(o).status]).map(|s| s as usize).collect();
    for s in [Status::Future, Status::Deprecated, Status::Removed].into_iter().filter(|s| statuses.contains(&(*s as usize))) {
        let Some((name, ink, fill)) = status_mark(s) else { continue };
        let words = match s {
            Status::Future => "Isn't there yet, with a dashed outline",
            Status::Deprecated => "Is still there, but on its way out",
            _ => "No longer runs, and is faint",
        };
        put(Entry { words: words.into(), swatch: Swatch::Chip { text: name.into(), ink: ink.into(), fill: fill.into() } });
    }
    // lines
    let lines: Vec<_> = d.edges.values().filter(|e| !hidden(&e.id)).filter_map(|e| Some((e, m.connections.get(&e.connection)?))).collect();
    let word = if d.level == Level::Deployment { "Connection of what runs there" } else if m.words() == Words::C4 { "Relationship" } else { "Connection" };
    let line = |style: &'static str, heads: [bool; 2], faint: bool| Swatch::Line { style, heads, faint };
    let direct = |s: Status| lines.iter().any(|(e, c)| !e.lower && c.status == s);
    if lines.iter().any(|(e, c)| !e.lower && matches!(c.status, Status::Live | Status::Deprecated) && c.direction == Direction::Outgoing) {
        put(Entry { words: word.into(), swatch: line("solid", [false, true], false) });
    }
    if lines.iter().any(|(_, c)| c.direction == Direction::Both) {
        put(Entry { words: "Goes both ways".into(), swatch: line("solid", [true, true], false) });
    }
    if lines.iter().any(|(_, c)| c.direction == Direction::None) {
        put(Entry { words: "Without a direction".into(), swatch: line("solid", [false, false], false) });
    }
    if lines.iter().any(|(e, c)| e.lower && c.status != Status::Future) {
        put(Entry { words: "Between things inside of these".into(), swatch: line("dotted", [false, true], false) });
    }
    if lines.iter().any(|(_, c)| c.status == Status::Future) {
        put(Entry { words: "Isn't connected yet".into(), swatch: line("dashed", [false, true], false) });
    }
    if direct(Status::Removed) {
        put(Entry { words: "No longer connected".into(), swatch: line("solid", [false, true], true) });
    }
    let kinds: BTreeSet<Relation> = lines.iter().filter_map(|(_, c)| c.relation).collect();
    for r in kinds {
        put(Entry { words: r.name().into(), swatch: Swatch::Mark(r) });
    }
    if look.by_owner {
        let teams: BTreeSet<(String, String)> = on.iter().flat_map(|(_, o)| super::ownership::owners(m, m.meant(o)).0).filter_map(|t| m.teams.get(t)).map(|t| (t.name.clone(), super::ownership::color_of(t))).collect();
        for (text, fill) in teams {
            out.push(Entry { words: "Owns what has this colour".into(), swatch: Swatch::Chip { text, ink: super::view::ink_on(&fill).into(), fill } });
        }
    }
    // what's looked at
    for f in &look.focus {
        let (text, color, words) = match f.about {
            About::Tag => match m.tags.get(&f.value) {
                Some(t) => (t.name.clone(), t.color.clone(), m.tag_groups.get(&t.group).map_or("In focus".into(), |g| format!("{}, in focus", g.name))),
                None => continue,
            },
            About::Technology => match m.technologies.get(&f.value) {
                Some(t) => (t.name.clone(), String::new(), "Technology, in focus".into()),
                None => continue,
            },
            About::Team => match m.teams.get(&f.value) {
                Some(t) => (t.name.clone(), t.color.clone(), "Team, in focus".into()),
                None => continue,
            },
            About::Status | About::Type | About::Relation => continue,
        };
        let fill = if color.is_empty() { "#e9ecef".to_string() } else { color };
        out.push(Entry { words, swatch: Swatch::Chip { text, ink: super::view::ink_on(&fill).into(), fill } });
    }
    if out.is_empty() {
        out.push(Entry { words: "Nothing is on this diagram yet".into(), swatch: plain("#868e96", "transparent") });
    }
    out
}

fn chip_width(s: &str) -> f64 {
    text::measure(FONT, 12.0, 1.25, s).0 + 16.0
}

fn width_of(e: &Entry) -> f64 {
    let shown = if let Swatch::Chip { text, .. } = &e.swatch { chip_width(text).max(SHOWN) } else { SHOWN };
    shown + GAP + text::measure(FONT, 14.0, 1.25, &e.words).0
}

/// The rows of each column, and how wide these are.
fn columns(all: &[Entry]) -> Vec<(usize, f64)> {
    let n = all.len();
    let high = if n > HIGHEST { n.div_ceil(2) } else { n };
    all.chunks(high.max(1)).map(|c| (c.len(), c.iter().map(width_of).fold(0.0, f64::max))).collect()
}

/// How large the key of a diagram is.
pub fn key_size(m: &Model, d: &Diagram, look: &Overlay) -> Pt {
    let c = columns(&entries(m, d, look));
    let title = text::measure(FONT, 16.0, 1.25, TITLE).0;
    let wide = c.iter().map(|c| c.1).sum::<f64>() + 28.0 * (c.len().max(1) - 1) as f64;
    [wide.max(title) + 2.0 * PAD, HEAD + c.iter().map(|c| c.0).max().unwrap_or(0) as f64 * ROW + PAD * 0.7]
}

const TITLE: &str = "Key";

/// The key as elements, with its top left corner at a place. All but the box around it go along with that.
pub(super) fn elements(m: &Model, d: &Diagram, look: &Overlay, at: Pt) -> Vec<Element> {
    let all = entries(m, d, look);
    let mut n = 0;
    let mut out: Vec<Element> = vec![];
    let mut id = |role: &str| {
        n += 1;
        (format!("{KEY_ID}-{role}{n}"), json!({ "of": KEY_ID, "role": role }))
    };
    let mut back = element(Kind::Rectangle, KEY_ID.into(), json!({ "role": "key", "at": at }));
    [back.x, back.y] = at;
    [back.width, back.height] = key_size(m, d, look);
    (back.stroke_color, back.background_color, back.fill_style) = ("#adb5bd".into(), "#ffffff".into(), "solid".into());
    (back.stroke_width, back.roughness) = (1.0, 0.0);
    back.roundness = Some(Roundness { kind: 3, value: Some(10.0) });
    out.push(back);
    let write = |out: &mut Vec<Element>, id: (String, serde_json::Value), s: &str, size: f64, at: Pt, color: &str| {
        let mut t = label(id.0, s, size, id.1);
        (t.width, t.height) = text::measure(FONT, size, 1.25, s);
        [t.x, t.y] = at;
        t.text_align = Some("left".into());
        t.stroke_color = color.into();
        out.push(t);
    };
    write(&mut out, id("title"), TITLE, 16.0, [at[0] + PAD, at[1] + 10.0], FAINT);
    let (mut x, mut from) = (at[0] + PAD, 0);
    for (rows, wide) in columns(&all) {
        for (i, e) in all[from..from + rows].iter().enumerate() {
            let y = at[1] + HEAD + i as f64 * ROW;
            let middle = y + ROW / 2.0;
            let mut words_at = x + SHOWN + GAP;
            match &e.swatch {
                Swatch::Box { stroke, fill, icon, dashed, faint, frame } => {
                    let (i, mark) = id("box");
                    let mut b = element(Kind::Rectangle, i, mark);
                    (b.x, b.y, b.width, b.height) = (x, middle - 11.0, SHOWN, 22.0);
                    (b.stroke_color, b.background_color, b.fill_style) = (stroke.clone(), fill.clone(), "solid".into());
                    (b.stroke_width, b.roughness) = (1.5, 0.0);
                    b.roundness = Some(Roundness { kind: 3, value: Some(if *frame { 3.0 } else { 6.0 }) });
                    if *dashed {
                        b.stroke_style = "dashed".into();
                    }
                    if *faint {
                        b.opacity = 60.0;
                    }
                    out.push(b);
                    for l in icon.map(forms::lines_of).iter().flat_map(|l| l.iter()) {
                        let (i, mark) = id("icon");
                        let mut e = element(Kind::Line, i, mark);
                        let k = 0.7;
                        set_global_points(&mut e, &l.iter().map(|p| [x + SHOWN / 2.0 - 7.0 + p[0] * k, middle - 7.0 + p[1] * k]).collect::<Vec<_>>());
                        (e.stroke_width, e.roughness, e.stroke_color) = (1.2, 0.0, stroke.clone());
                        out.push(e);
                    }
                }
                Swatch::Line { style, heads, faint } => {
                    let (i, mark) = id("line");
                    let mut l = element(Kind::Line, i, mark);
                    set_global_points(&mut l, &[[x, middle], [x + SHOWN, middle]]);
                    (l.stroke_width, l.roughness, l.stroke_color, l.stroke_style) = (2.0, 0.0, FAINT.into(), (*style).into());
                    l.opacity = if *faint { 60.0 } else { 100.0 };
                    out.push(l);
                    for (on, tip, way) in [(heads[0], x, 1.0), (heads[1], x + SHOWN, -1.0)] {
                        if on {
                            let (i, mark) = id("head");
                            let mut h = element(Kind::Line, i, mark);
                            set_global_points(&mut h, &[[tip + way * 8.0, middle - 5.0], [tip, middle], [tip + way * 8.0, middle + 5.0]]);
                            (h.stroke_width, h.roughness, h.stroke_color) = (2.0, 0.0, FAINT.into());
                            h.opacity = if *faint { 60.0 } else { 100.0 };
                            out.push(h);
                        }
                    }
                }
                Swatch::Mark(r) => {
                    let (i, _) = id("line");
                    let mut all = super::view::relation_mark(*r, KEY_ID, [x + SHOWN / 2.0, middle]);
                    for e in &mut all {
                        e.id = format!("{i}-{}", e.id);
                    }
                    out.extend(all);
                }
                Swatch::Chip { text, ink, fill } => {
                    let w = pill(&mut out, KEY_ID, &format!("chip{from}-{i}"), text, (ink, fill), [x, middle - 9.5], false);
                    words_at = x + w.max(SHOWN) + GAP;
                }
            }
            let h = text::measure(FONT, 14.0, 1.25, &e.words).1;
            write(&mut out, id("words"), &e.words, 14.0, [words_at, middle - h / 2.0], INK);
        }
        x += wide + 28.0;
        from += rows;
    }
    for e in out.iter_mut().skip(1) {
        e.locked = true;
    }
    out
}

/// The key among elements, with all of it where its box is now.
pub(super) fn carried(all: &[Arc<Element>]) -> Vec<Arc<Element>> {
    let Some(back) = all.iter().find(|e| e.id == KEY_ID && super::view::part(e).is_some()) else { return vec![] };
    let was = back.custom(super::view::KEY).and_then(|m| serde_json::from_value::<Pt>(m.get("at")?.clone()).ok()).unwrap_or([back.x, back.y]);
    let by = [back.x - was[0], back.y - was[1]];
    let mut out = vec![];
    for e in all.iter().filter(|e| e.id == KEY_ID || e.part_of() == Some(KEY_ID)) {
        let mut e = e.clone();
        // what's drawn of a chip has the name of the key in its mark as well
        if by != [0.0; 2] {
            let x = Arc::make_mut(&mut e);
            if x.id == KEY_ID {
                x.set_custom(super::view::KEY, json!({ "role": "key", "at": [x.x, x.y] }));
            } else {
                (x.x, x.y) = (x.x + by[0], x.y + by[1]);
            }
        }
        out.push(e);
    }
    out
}

/// A diagram with a key below what's on it, unless it has one already.
pub fn with_key(d: &Diagram) -> Diagram {
    let mut d = d.clone();
    if d.key.is_none() {
        d.key = Some(key_place(&d));
    }
    d
}

/// Where a key goes at first: at the left, below all else.
pub fn key_place(d: &Diagram) -> super::KeyPlace {
    let b = d.placements.values().fold(None, |b: Option<[f64; 2]>, p| Some(b.map_or([p.x, p.y + p.height], |b| [b[0].min(p.x), b[1].max(p.y + p.height)])));
    let drawn = d.under.iter().chain(&d.drawing).map(crate::shape::scene_bounds);
    let b = drawn.fold(b, |b, e| Some(b.map_or([e.x1, e.y2], |b| [b[0].min(e.x1), b[1].max(e.y2)])));
    // lines can go around below everything
    let lines = d.edges.values().flat_map(|e| e.points.iter().map(|p| p[1] + e.y)).fold(f64::NEG_INFINITY, f64::max);
    let [x, y] = b.unwrap_or([0.0, 0.0]);
    super::KeyPlace { x: x.round(), y: (y.max(lines) + 50.0).round(), extra: Default::default() }
}
