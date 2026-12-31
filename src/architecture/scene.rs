//! A diagram as elements, so that the editor can show and change it, and the changes as commands.
//!
//! The elements are made anew from the model after each change. Those for objects and connections have the ids of
//! what they stand for, and say so in `customData.excalipanel`. All others are the user's own drawing.

use super::overlay::{Overlay};
use super::{
    Command, Connection, Diagram, Direction, EdgeView, Id, Kind as Records, Model, Object, ObjectKind, Placement, Route,
    Status, Style, Words, depth_of_frame, fitted, forms, is_vague, kind_title, members, technologies,
};
pub use super::forms::{kind_path, path_of};
pub use super::key::{Entry, KEY_ID, Swatch, entries, key_place, key_size, with_key};
use crate::editor::{ArrowType, Editor, arrow_type, global_points, set_arrow_type, set_global_points};
use crate::geom::*;
use crate::model::{Binding, BoundRef, Element, Files, Kind, Roundness, Scene, new_id};
use crate::text;
use serde_json::{Map, Value, json};
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::sync::Arc;

/// The key in `customData`.
pub const KEY: &str = "excalipanel";
/// How large an object is at first.
pub const SIZE: [f64; 2] = [240.0, 150.0];
const GROUP_SIZE: [f64; 2] = [560.0, 380.0];
/// Of a node that has nothing on it yet.
const NODE_SIZE: [f64; 2] = [320.0, 230.0];
/// The side of the icon of a technology.
const ICON: f64 = 24.0;
pub(super) const FONT: i64 = 5;
/// What's left and right of the text in a tag and the like, and how far these are from each other.
const PILL: f64 = 8.0;
const BETWEEN: f64 = 6.0;
/// What the app itself keeps besides the fields of a placement or an edge.
pub(super) const OWN: [&str; 3] = ["groupIds", "frameId", "locked"];
pub(super) const INK: &str = "#1e1e1e";
pub(super) const FAINT: &str = "#495057";
/// The middle, but not quite, so that it's never treated as a corner.
const MIDDLE: Pt = [0.5001, 0.5001];

/// The size an object gets at first.
pub fn first_size(kind: ObjectKind) -> [f64; 2] {
    match kind {
        ObjectKind::Group => GROUP_SIZE,
        ObjectKind::Node => NODE_SIZE,
        _ => SIZE,
    }
}

/// Stroke and background of an object, as long as a diagram has no other. An instance has those of what it's of, which is for the
/// caller to give.
pub fn colors(o: &Object) -> (&'static str, &'static str) {
    if o.external {
        return ("#868e96", "#e9ecef");
    }
    match o.kind {
        ObjectKind::Actor => ("#e8590c", "#ffd8a8"),
        ObjectKind::App => ("#6741d9", "#d0bfff"),
        ObjectKind::Store => ("#2f9e44", "#b2f2bb"),
        ObjectKind::Component => ("#e67700", "#ffec99"),
        ObjectKind::Code => ("#0c8599", "#99e9f2"),
        ObjectKind::Infrastructure => ("#c2255c", "#fcc2d7"),
        ObjectKind::Group => ("#868e96", "transparent"),
        ObjectKind::Node => ("#495057", "transparent"),
        ObjectKind::System | ObjectKind::Root | ObjectKind::Instance => ("#1971c2", "#a5d8ff"),
    }
}

fn outside(external: bool, word: &str) -> String {
    match external {
        // short forms such as API stay as they are
        true if word.chars().nth(1).is_some_and(char::is_uppercase) => format!("External {word}"),
        true => format!("External {}", word[..1].to_lowercase() + &word[1..]),
        false => word.into(),
    }
}

/// What people call a kind, such as "External system" or "Container instance".
pub fn kind_name(m: &Model, o: &Object) -> String {
    let of = m.meant(o);
    let word = kind_title(of.kind, m.words());
    let external = of.external && !matches!(of.kind, ObjectKind::Group | ObjectKind::Root);
    let one = outside(external, &word);
    if o.kind == ObjectKind::Instance && of.kind != ObjectKind::Instance { format!("{one} instance") } else { one }
}

/// The same with what kind of an app or a store it is, such as "Web app". C4 has its own word before that.
pub fn type_name(m: &Model, o: &Object) -> String {
    let of = m.meant(o);
    let Some(s) = of.subtype.filter(|s| !is_vague(Some(*s))) else { return kind_name(m, o) };
    if m.words() == Words::C4 && !matches!(of.kind, ObjectKind::Code | ObjectKind::Node | ObjectKind::Infrastructure) {
        return format!("{}: {}", kind_name(m, o), s.name());
    }
    let one = outside(of.external, s.name());
    if o.kind == ObjectKind::Instance { format!("{one} instance") } else { one }
}

/// What's in brackets below a name: what it is, and what it's made with.
pub(super) fn type_line(m: &Model, o: &Object) -> String {
    let of = m.meant(o);
    let tech: Vec<&str> = of.technologies.iter().filter_map(|t| Some(m.technologies.get(t)?.name.as_str())).collect();
    let what = type_name(m, o);
    let apart = if what.contains(": ") { ", " } else { ": " };
    let line = if tech.is_empty() { what } else { format!("{what}{apart}{}", tech.join(", ")) };
    match o.count.filter(|c| *c > 1 && o.kind == ObjectKind::Node) {
        Some(c) => format!("[{line}] ×{c}"),
        None => format!("[{line}]"),
    }
}

/// How wide a frame has to be for its name, with what it is beside that.
pub(super) fn title_width(m: &Model, o: &Object) -> f64 {
    let mark = status_mark(o.status).map_or(0.0, |s| text::measure(FONT, 12.0, 1.25, s.0).0 + 2.0 * PILL + 14.0);
    text::measure(FONT, 20.0, 1.25, &o.name).0 + 8.0 + text::measure(FONT, 13.0, 1.25, &type_line(m, o)).0 + 34.0 + mark
}

/// How a status is shown: its name and colours, or nothing if it's live.
pub fn status_mark(s: Status) -> Option<(&'static str, &'static str, &'static str)> {
    match s {
        Status::Live => None,
        Status::Future => Some(("Future", "#1971c2", "#d0ebff")),
        Status::Deprecated => Some(("Deprecated", "#e67700", "#fff3bf")),
        Status::Removed => Some(("Removed", "#e03131", "#ffe3e3")),
    }
}

/// What can be read on a colour.
pub fn ink_on(color: &str) -> &'static str {
    let light = |c: crate::color::Rgba| c.3 < 128 || 0.299 * c.0 as f64 + 0.587 * c.1 as f64 + 0.114 * c.2 as f64 > 140.0;
    if crate::color::parse(color).is_none_or(light) { INK } else { "#ffffff" }
}

/// The id of the text with an object's or a connection's name.
pub fn name_id(id: &str) -> Id {
    format!("{id}-name")
}

/// What an element stands for.
#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    /// An object, by its placement.
    Node { placement: Id, object: Id },
    Edge { edge: Id, connection: Id },
    /// The name of one of these, or something else that's shown with it.
    Other,
}

fn mark(e: &Element) -> Option<&Map<String, Value>> {
    e.custom(KEY)?.as_object()
}

/// What an element that this app made stands for. Nothing for the user's own.
pub fn part(e: &Element) -> Option<Part> {
    let m = mark(e)?;
    let get = |k: &str| m.get(k).and_then(Value::as_str).map(String::from);
    if let (Some(object), Kind::Rectangle) = (get("object"), &e.kind) {
        return Some(Part::Node { placement: get("placement")?, object });
    }
    if let (Some(connection), Kind::Arrow) = (get("connection"), &e.kind) {
        return Some(Part::Edge { edge: get("edge")?, connection });
    }
    get("role").map(|_| Part::Other)
}

/// The placement or the edge that an element is shown for, also if it's only a part of it. Nothing for the user's own.
pub fn stands_with(e: &Element) -> Option<Id> {
    let m = mark(e)?;
    let own = ["placement", "edge", "of"].iter().find_map(|k| m.get(*k)?.as_str());
    own.map(Into::into).or_else(|| e.container_id.clone())
}

/// Elements of a drawing whose mark isn't one of this app's. They stay as they are.
pub fn strangers(d: &Diagram) -> Vec<Id> {
    let odd = |e: &&Element| e.custom(KEY).is_some() && part(e).is_none();
    d.under.iter().chain(&d.drawing).filter(odd).map(|e| e.id.clone()).collect()
}

fn number(s: &str) -> i64 {
    // the same each time, so that the lines don't change
    let mut h = std::hash::DefaultHasher::new();
    s.hash(&mut h);
    (h.finish() % (i32::MAX as u64 - 1)) as i64 + 1
}

pub(super) fn element(kind: Kind, id: Id, mark: Value) -> Element {
    let n = number(&id);
    let mut e = Element { id, kind, seed: n, version_nonce: n, ..Default::default() };
    e.set_custom(KEY, mark);
    e
}

pub(super) fn label(id: Id, s: &str, size: f64, mark: Value) -> Element {
    let mut t = element(Kind::Text, id, mark);
    (t.text, t.original_text) = (Some(s.into()), Some(s.into()));
    t.font_size = Some(size);
    t.font_family = Some(json!(FONT));
    t.text_align = Some("center".into());
    t.vertical_align = Some("middle".into());
    t.auto_resize = Some(true);
    t.line_height = Some(1.25);
    t
}

fn styled(e: &mut Element, s: &Option<Style>) {
    let Some(s) = s else { return };
    if let Some(v) = &s.stroke {
        e.stroke_color = v.clone();
    }
    if let Some(v) = &s.background {
        e.background_color = v.clone();
    }
    if let Some(v) = &s.fill_style {
        e.fill_style = v.clone();
    }
    if let Some(v) = s.stroke_width {
        e.stroke_width = v;
    }
    if let Some(v) = &s.stroke_style {
        e.stroke_style = v.clone();
    }
    if let Some(v) = s.roughness {
        e.roughness = v;
    }
    if let Some(v) = s.opacity {
        e.opacity = v;
    }
}

fn node(m: &Model, o: &Object, p: &Placement) -> [Element; 2] {
    let mut r = element(Kind::Rectangle, p.id.clone(), json!({ "placement": p.id, "object": o.id }));
    (r.x, r.y, r.width, r.height) = (p.x, p.y, p.width, p.height);
    let (stroke, background) = colors(m.meant(o));
    (r.stroke_color, r.background_color) = (stroke.into(), background.into());
    // nodes have the colour of their environment, to tell one from the other at a glance
    let place = m.environments.get(&o.domain).filter(|e| o.kind == ObjectKind::Node && !e.color.is_empty());
    if let Some(e) = place {
        r.stroke_color = e.color.clone();
    }
    r.roundness = Some(Roundness { kind: 3, value: None });
    let open = p.inside.as_ref().is_some_and(|i| i.open) || o.kind == ObjectKind::Node;
    if o.status == Status::Future || m.meant(o).status == Status::Future || o.kind == ObjectKind::Group {
        r.stroke_style = "dashed".into();
    }
    if open {
        r.background_color = "transparent".into();
        r.roughness = 0.0;
    }
    if o.status == Status::Removed {
        r.opacity = 60.0;
    }
    styled(&mut r, &p.style);
    let own = |k: &str| p.extra.get(k);
    r.group_ids = own("groupIds").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default();
    r.frame_id = own("frameId").and_then(Value::as_str).map(Into::into);
    r.locked = own("locked") == Some(&json!(true));
    let mut t = label(name_id(&p.id), &o.name, 20.0, json!({ "role": "name" }));
    t.stroke_color = INK.into();
    t.opacity = r.opacity;
    if o.kind == ObjectKind::Group || open {
        (t.text_align, t.vertical_align) = (Some("left".into()), Some("top".into()));
    }
    t.container_id = Some(r.id.clone());
    t.group_ids = r.group_ids.clone();
    t.frame_id = r.frame_id.clone();
    t.locked = r.locked;
    r.bound_elements = Some(vec![BoundRef { id: t.id.clone(), kind: "text".into() }]);
    [r, t]
}

/// Lines and circles on a grid of 20, for the kinds.
fn glyph(k: ObjectKind) -> (&'static [&'static [Pt]], &'static [[f64; 4]]) {
    match k {
        ObjectKind::Actor => {
            (&[&[[2.0, 19.0], [3.0, 14.0], [7.0, 11.5], [13.0, 11.5], [17.0, 14.0], [18.0, 19.0], [2.0, 19.0]]], &[[5.5, 0.5, 9.0, 9.0]])
        }
        ObjectKind::System => (&[&[[1.0, 1.0], [19.0, 1.0], [19.0, 19.0], [1.0, 19.0], [1.0, 1.0]], &[[6.0, 6.0], [14.0, 6.0], [14.0, 14.0], [6.0, 14.0], [6.0, 6.0]]], &[]),
        ObjectKind::App => (&[&[[1.0, 3.0], [19.0, 3.0], [19.0, 17.0], [1.0, 17.0], [1.0, 3.0]], &[[1.0, 7.5], [19.0, 7.5]]], &[]),
        ObjectKind::Store => (&[&[[2.0, 4.0], [2.0, 16.0], [5.0, 18.5], [10.0, 19.0], [15.0, 18.5], [18.0, 16.0], [18.0, 4.0]]], &[[2.0, 1.0, 16.0, 6.0]]),
        ObjectKind::Component => (
            &[&[[5.0, 1.0], [19.0, 1.0], [19.0, 19.0], [5.0, 19.0], [5.0, 1.0]], &[[1.0, 5.0], [8.0, 5.0], [8.0, 8.0], [1.0, 8.0], [1.0, 5.0]], &[[1.0, 12.0], [8.0, 12.0], [8.0, 15.0], [1.0, 15.0], [1.0, 12.0]]],
            &[],
        ),
        _ => (&[], &[]),
    }
}

/// As much of a text as fits, on so many lines.
fn cut(s: &str, size: f64, width: f64, lines: usize) -> String {
    let all = text::wrap(FONT, size, s.trim(), width);
    let mut l: Vec<&str> = all.lines().collect();
    if l.len() <= lines {
        return all;
    }
    l.truncate(lines);
    let mut last: String = l.pop().unwrap_or_default().trim_end().into();
    while !last.is_empty() && text::measure(FONT, size, 1.25, &format!("{last}…")).0 > width {
        last.pop();
    }
    l.into_iter().map(String::from).chain([format!("{}…", last.trim_end())]).collect::<Vec<_>>().join("\n")
}

/// A short text on a coloured ground, for the box or line `of`. Gives its width.
pub(super) fn pill(out: &mut Vec<Element>, of: &str, role: &str, s: &str, (ink, fill): (&str, &str), at: Pt, right: bool) -> f64 {
    let (w, h) = text::measure(FONT, 12.0, 1.25, s);
    let x = if right { at[0] - w - 2.0 * PILL } else { at[0] };
    let mark = |role: &str| json!({ "of": of, "role": role });
    let back = format!("{role}-back");
    // a rectangle only gets corners of a quarter of its height, so this is a line around it, with half circles at its ends
    let mut b = element(Kind::Line, format!("{of}-{back}"), mark(&back));
    let (w, h) = (w + 2.0 * PILL, h + 4.0);
    let r = h / 2.0;
    let end = |middle: f64, from: f64| (0..=12).map(move |i| (from + f64::from(i) * 15.0).to_radians()).map(move |a| [middle + r * a.cos(), at[1] + r + r * a.sin()]);
    let mut around: Vec<Pt> = end(x + w - r, -90.0).chain(end(x + r, 90.0)).collect();
    around.push(around[0]);
    set_global_points(&mut b, &around);
    (b.stroke_width, b.roughness) = (1.0, 0.0);
    b.fill_style = "solid".into();
    (b.stroke_color, b.background_color) = (ink.into(), fill.into());
    out.push(b);
    let mut t = label(format!("{of}-{role}"), s, 12.0, mark(role));
    (t.width, t.height) = (w - 2.0 * PILL, h - 4.0);
    [t.x, t.y] = [x + PILL, at[1] + 2.0];
    t.stroke_color = ink.into();
    out.push(t);
    w
}

/// The icon of a technology, in place of that of the kind.
fn technology(icon: &technologies::Icon, of: &str, at: Pt) -> Vec<Element> {
    let new = |kind: Kind, role: &str| {
        let mut e = element(kind, format!("{of}-{role}"), json!({ "of": of, "role": role }));
        ([e.x, e.y], e.width, e.height) = (at, ICON, ICON);
        (e.stroke_width, e.roughness) = (1.0, 0.0);
        e
    };
    match icon {
        technologies::Icon::Picture(file) => {
            let mut e = new(Kind::Image, "icon");
            (e.file_id, e.scale) = (Some(file.clone()), Some([1.0, 1.0]));
            e.stroke_color = "transparent".into();
            e.extra.insert("status".into(), json!("saved"));
            vec![e]
        }
        technologies::Icon::Badge(letters, color) => {
            let mut b = new(Kind::Rectangle, "icon");
            (b.stroke_color, b.background_color, b.fill_style) = (color.to_string(), color.to_string(), "solid".into());
            b.roundness = Some(Roundness { kind: 3, value: None });
            let size = if letters.chars().count() > 2 { 9.5 } else { 13.0 };
            let mut t = label(format!("{of}-letters"), letters, size, json!({ "of": of, "role": "letters" }));
            (t.width, t.height) = text::measure(FONT, size, 1.25, letters);
            [t.x, t.y] = [at[0] + (ICON - t.width) / 2.0, at[1] + (ICON - t.height) / 2.0];
            t.stroke_color = "#ffffff".into();
            vec![b, t]
        }
    }
}

/// How large the mark is that says what kind of a connection a line is.
pub(super) const MARK: f64 = 22.0;

/// A round mark with an icon in it, around a place.
pub(super) fn relation_mark(r: super::Relation, of: &str, at: Pt) -> Vec<Element> {
    let new = |kind: Kind, role: &str| {
        let mut e = element(kind, format!("{of}-{role}"), json!({ "of": of, "role": role }));
        (e.stroke_width, e.roughness, e.stroke_color) = (1.0, 0.0, FAINT.into());
        e
    };
    let mut round = new(Kind::Ellipse, "relation");
    [round.x, round.y] = [at[0] - MARK / 2.0, at[1] - MARK / 2.0];
    (round.width, round.height) = (MARK, MARK);
    (round.background_color, round.fill_style) = ("#ffffff".into(), "solid".into());
    let mut out = vec![round];
    let k = 0.62;
    for (i, l) in forms::lines_of(r.path()).iter().enumerate() {
        let mut e = new(Kind::Line, &format!("relation{i}"));
        set_global_points(&mut e, &l.iter().map(|p| add(at, mul(sub(*p, [10.0, 10.0]), k))).collect::<Vec<_>>());
        e.stroke_width = 1.3;
        out.push(e);
    }
    out
}

/// What's shown on a connection besides its name: what kind it is next to that, and what it goes through, its technologies and
/// its tags in rows below.
fn line_details(m: &Model, c: &Connection, a: &Element, name: Option<&Element>) -> Vec<Element> {
    let mut rows: Vec<Vec<(String, String, String, String)>> = vec![];
    if a.custom(KEY).and_then(|k| k.get("lower")).is_some() {
        let ends = [&c.from, &c.to].map(|o| m.objects.get(o).map(|o| o.name.clone()).unwrap_or_default());
        rows.push(vec![("ends".into(), format!("{} to {}", ends[0], ends[1]), FAINT.into(), "#ffffff".into())]);
    }
    if let Some(v) = c.via.as_ref().and_then(|v| m.objects.get(v)) {
        let (ink, fill) = colors(m.meant(v));
        rows.push(vec![("via".into(), format!("via {}", v.name), ink.into(), fill.into())]);
    }
    let tech: Vec<&str> = c.technologies.iter().filter_map(|t| Some(m.technologies.get(t)?.name.as_str())).collect();
    if !tech.is_empty() {
        rows.push(vec![("type".into(), format!("[{}]", tech.join(", ")), FAINT.into(), "#ffffff".into())]);
    }
    let tag = |(i, t): (usize, &Arc<super::Tag>)| {
        let color = if t.color.is_empty() { "#e9ecef" } else { &t.color };
        (format!("tag{i}"), t.name.clone(), ink_on(color).to_string(), color.to_string())
    };
    let tags: Vec<_> = c.tags.iter().filter_map(|t| m.tags.get(t)).enumerate().map(tag).collect();
    rows.extend((!tags.is_empty()).then_some(tags));
    if rows.is_empty() && c.relation.is_none() {
        return vec![];
    }
    let (mid, mut y) = match name {
        Some(n) => (n.x + n.width / 2.0, n.y + n.height + 3.0),
        None => {
            let p = crate::editor::along(&crate::editor::global_line(a), 0.5);
            (p[0], p[1] - 10.0)
        }
    };
    let mut out = vec![];
    if let Some(r) = c.relation {
        let at = match name {
            Some(n) => [n.x - MARK / 2.0 - 4.0, n.y + n.height / 2.0],
            None => {
                // the rows make room for it
                let at = [mid, y + 10.0];
                y = at[1] + MARK / 2.0 + 3.0;
                at
            }
        };
        out.extend(relation_mark(r, &a.id, at));
    }
    for row in rows {
        let width: f64 = row.iter().map(|r| text::measure(FONT, 12.0, 1.25, &r.1).0 + 2.0 * PILL + BETWEEN).sum::<f64>() - BETWEEN;
        let mut x = mid - width / 2.0;
        for (role, s, ink, fill) in row {
            x += pill(&mut out, &a.id, &role, &s, (&ink, &fill), [x, y], false) + BETWEEN;
        }
        y += 23.0;
    }
    for e in &mut out {
        (e.locked, e.opacity) = (true, a.opacity);
    }
    out
}

/// What an instance has of a list, and what the thing has that it's an instance of. For all else that's the same one.
fn all_of<'a>(o: &'a Object, of: &'a Object, list: impl Fn(&'a Object) -> &'a Vec<Id>) -> Vec<&'a Id> {
    let own = list(o);
    let more = if o.kind == ObjectKind::Instance { &list(of)[..] } else { &[] };
    own.iter().chain(more.iter().filter(|t| !own.contains(t))).collect()
}

/// The domain of an object that isn't in the one the diagram is about.
fn elsewhere<'a>(m: &'a Model, d: &Diagram, o: &Object) -> Option<&'a str> {
    let here = &m.objects.get(&d.scope)?.domain;
    m.domains.get(&o.domain).filter(|x| x.id != *here).map(|x| x.name.as_str())
}

/// What's shown on an object besides its name. Can't be selected, and follows it.
fn details(m: &Model, files: &Files, o: &Object, has_inside: bool, r: &Element, name: &Element) -> Vec<Element> {
    let mut out: Vec<Element> = vec![];
    let id = |role: &str| format!("{}-{role}", r.id);
    let mark = |role: &str| json!({ "of": r.id, "role": role });
    let finish = |mut e: Element| {
        e.locked = true;
        e.opacity = r.opacity;
        e.group_ids = r.group_ids.clone();
        e.frame_id = r.frame_id.clone();
        e
    };
    let text_at = |role: &str, s: &str, size: f64, color: &str, place: &dyn Fn(f64, f64) -> Pt| {
        let mut t = label(id(role), s, size, mark(role));
        (t.width, t.height) = text::measure(FONT, size, 1.25, s);
        [t.x, t.y] = place(t.width, t.height);
        t.stroke_color = color.into();
        t
    };
    let mid = r.x + r.width / 2.0;
    let inner = (r.width - 24.0).max(20.0);
    let bottom = r.y + r.height;
    // what's in a corner stays clear of its curve, which is smaller for a small box
    let curve = crate::shape::corner_radius(r.width.min(r.height), r);
    let (side, low) = (10.0 + curve * 0.25, 8.0 + curve * 0.0625);
    let lowest = bottom - low - 19.0;
    if let Some(s) = r.custom(KEY).and_then(|k| k.get("elsewhere")?.as_str()) {
        // above it, as everything inside is about the object itself
        let s = format!("in {}", cut(s, 12.0, inner, 1));
        out.push(text_at("domain", &s, 12.0, FAINT, &|_, h| [r.x + side, r.y - h - 8.0]));
    }
    // a frame has its name in the corner
    let frame = name.vertical_align.as_deref() == Some("top");
    if frame && o.kind != ObjectKind::Group {
        let at = [name.x + name.width + 8.0, name.y + name.height - 21.0];
        let what = if o.kind == ObjectKind::Node { type_line(m, o) } else { format!("[{}]", type_name(m, o)) };
        out.push(text_at("type", &what, 13.0, FAINT, &|_, _| at));
        if let Some((s, ink, fill)) = status_mark(o.status).filter(|_| o.kind == ObjectKind::Node) {
            pill(&mut out, &r.id, "status", s, (ink, fill), [r.x + r.width - side, r.y + low], true);
        }
        return out.into_iter().map(finish).collect();
    }
    // an instance shows what it's an instance of, with what's said about itself there first
    let of = m.meant(o);
    let form = of.subtype.map(|s| forms::form(s, [r.x, r.y, r.width, r.height], curve)).unwrap_or_default();
    if !frame {
        let caption = if o.caption.trim().is_empty() { &of.caption } else { &o.caption };
        // it's in the middle, so what takes room at one side takes it at both
        let taken = form.sides[0].max(form.sides[1]);
        let inner = if taken > 0.0 { (r.width - 2.0 * (taken + 4.0)).max(20.0) } else { inner };
        let y = name.y + name.height;
        let kind = text_at("type", &cut(&type_line(m, o), 13.0, inner, 1), 13.0, FAINT, &|w, _| [mid - w / 2.0, y + 1.0]);
        let y = kind.y + kind.height + 3.0;
        out.push(kind);
        // the lowest row is for tags
        let tags = !all_of(o, of, |o| &o.tags).is_empty() || !all_of(o, of, |o| &o.teams).is_empty();
        let room = bottom - y - if tags { low + 20.0 } else { 8.0 };
        let lines = (room / (14.0 * 1.25)).floor();
        if !caption.trim().is_empty() && lines >= 1.0 {
            let s = cut(caption, 14.0, inner, lines as usize);
            out.push(text_at("caption", &s, 14.0, INK, &|w, _| [mid - w / 2.0, y]));
        }
    }
    let down = if form.top > 0.0 { form.top + 6.0 } else { 10.0 + curve * 0.1 };
    let at = [r.x + 10.0 + curve * 0.15 + form.sides[0], r.y + down];
    let icon = technologies::shown_on(m, of).filter(|_| o.kind != ObjectKind::Group).and_then(|t| technologies::icon(t, files));
    out.extend(icon.iter().flat_map(|i| technology(i, &r.id, at)));
    // the type has an icon of its own, next to that of the technology
    let path = of.subtype.map(path_of).filter(|_| o.kind != ObjectKind::Group).or_else(|| Some(kind_path(of.kind)).filter(|p| !p.is_empty() && icon.is_none()));
    let (lines, rounds) = if icon.is_none() && path.is_none() { glyph(of.kind) } else { (&[][..], &[][..]) };
    let k = 0.9;
    let thin = |e: &mut Element| {
        (e.stroke_width, e.roughness) = (1.5, 0.0);
        e.stroke_color = r.stroke_color.clone();
    };
    for (i, l) in lines.iter().enumerate() {
        let role = format!("icon{i}");
        let mut e = element(Kind::Line, id(&role), mark(&role));
        set_global_points(&mut e, &l.iter().map(|p| add(at, mul(*p, k))).collect::<Vec<_>>());
        thin(&mut e);
        out.push(e);
    }
    for (i, [x, y, w, h]) in rounds.iter().enumerate() {
        let role = format!("round{i}");
        let mut e = element(Kind::Ellipse, id(&role), mark(&role));
        [e.x, e.y] = add(at, [x * k, y * k]);
        (e.width, e.height) = (w * k, h * k);
        thin(&mut e);
        out.push(e);
    }
    let beside = if icon.is_some() { ICON + 7.0 } else { 0.0 };
    for (i, l) in path.map(forms::lines_of).iter().flat_map(|l| l.iter()).enumerate() {
        let role = format!("kind{i}");
        let mut e = element(Kind::Line, id(&role), mark(&role));
        set_global_points(&mut e, &l.iter().map(|p| add(add(at, [beside, 2.0]), mul(*p, k))).collect::<Vec<_>>());
        thin(&mut e);
        out.push(e);
    }
    for (i, l) in form.lines.iter().enumerate() {
        let role = format!("form{i}");
        let mut e = element(Kind::Line, id(&role), mark(&role));
        set_global_points(&mut e, l);
        thin(&mut e);
        // it's a part of the outline
        (e.stroke_width, e.stroke_style) = (r.stroke_width.min(2.0), r.stroke_style.clone());
        out.push(e);
    }
    let (from_left, side) = (side + form.sides[0], side + form.sides[1]);
    let high = r.y + if form.top > 0.0 { form.top + 6.0 } else { low };
    let mut corner = r.x + r.width - side;
    if let Some((s, ink, fill)) = status_mark(o.status).or_else(|| status_mark(of.status)) {
        corner -= pill(&mut out, &r.id, "status", s, (ink, fill), [corner, high], true) + BETWEEN;
    }
    if let Some(c) = o.count.filter(|c| *c > 1) {
        pill(&mut out, &r.id, "count", &format!("×{c}"), (INK, "#ffffff"), [corner, high], true);
    }
    // tags from the left and teams from the right, and how many there's no room for. The way into it is at the right of these
    let (mut x, mut end) = (r.x + from_left, r.x + r.width - if has_inside && of.kind.level_inside().is_some() { side + 42.0 } else { side });
    let (tags, teams) = (all_of(o, of, |o| &o.tags), all_of(o, of, |o| &o.teams));
    let (tags, teams): (Vec<_>, Vec<_>) = (tags.into_iter().filter_map(|t| m.tags.get(t)).collect(), teams.into_iter().filter_map(|t| m.teams.get(t)).collect());
    let width = |s: &str| text::measure(FONT, 12.0, 1.25, s).0 + 2.0 * PILL + BETWEEN;
    let all: f64 = tags.iter().map(|t| width(&t.name)).chain(teams.iter().map(|t| width(&t.name))).sum();
    let mut room = end - x + BETWEEN - if all > end - x + BETWEEN { width("+9") } else { 0.0 };
    let mut fits = |s: &str| {
        let w = width(s);
        let fits = w <= room;
        room -= if fits { w } else { 0.0 };
        fits
    };
    let shown_tags = tags.iter().take_while(|t| fits(&t.name)).count();
    let shown_teams = teams.iter().take_while(|t| fits(&t.name)).count();
    for (i, t) in tags[..shown_tags].iter().enumerate() {
        let color = if t.color.is_empty() { "#e9ecef" } else { &t.color };
        x += pill(&mut out, &r.id, &format!("tag{i}"), &t.name, (ink_on(color), color), [x, lowest], false) + BETWEEN;
    }
    let left = tags.len() + teams.len() - shown_tags - shown_teams;
    if left > 0 {
        pill(&mut out, &r.id, "rest", &format!("+{left}"), (FAINT, "#ffffff"), [x, lowest], false);
    }
    for (i, t) in teams[..shown_teams].iter().enumerate() {
        let color = if t.color.is_empty() { FAINT } else { &t.color };
        end -= pill(&mut out, &r.id, &format!("team{i}"), &t.name, (color, "#ffffff"), [end, lowest], true) + BETWEEN;
    }
    out.into_iter().map(finish).collect()
}

/// How far the `i`th of several lines between the same two objects bends to the side.
fn bend(i: usize, n: usize, route: Route, length: f64) -> f64 {
    let own = if route == Route::Curved { (length * 0.1).clamp(8.0, 40.0) } else { 0.0 };
    if n < 2 { own } else { (i as f64 - (n - 1) as f64 / 2.0) * 56.0 }
}

fn arrow_kind(r: Route) -> ArrowType {
    match r {
        Route::Curved => ArrowType::Round,
        Route::Straight => ArrowType::Sharp,
        Route::Orthogonal => ArrowType::Elbow,
    }
}

fn route(t: ArrowType) -> Route {
    match t {
        ArrowType::Round => Route::Curved,
        ArrowType::Sharp => Route::Straight,
        ArrowType::Elbow => Route::Orthogonal,
    }
}

fn heads(d: Direction) -> (Option<String>, Option<String>) {
    let head = || Some("arrow".to_string());
    match d {
        Direction::Outgoing => (None, head()),
        Direction::None => (None, None),
        Direction::Both => (head(), head()),
    }
}

/// `side` is how many lines come before it between the same two, and how many there are.
fn edge(c: &Connection, v: &EdgeView, from: &Placement, to: &Placement, side: (usize, usize)) -> (Element, Option<Element>) {
    let mut mark = json!({ "edge": v.id, "connection": c.id });
    if v.lower {
        mark["lower"] = json!(true);
    }
    let mut a = element(Kind::Arrow, v.id.clone(), mark);
    a.stroke_color = FAINT.into();
    if v.lower {
        a.stroke_style = "dotted".into();
    }
    match c.status {
        Status::Future => a.stroke_style = "dashed".into(),
        Status::Removed => a.opacity = 60.0,
        _ => {}
    }
    styled(&mut a, &v.style);
    let middle = |p: &Placement| [p.x + p.width / 2.0, p.y + p.height / 2.0];
    let (s, e) = (middle(from), middle(to));
    if v.points.len() > 1 {
        set_global_points(&mut a, &v.points.iter().map(|p| add(*p, [v.x, v.y])).collect::<Vec<_>>());
    } else {
        // the side is the same for both directions
        let (p, q) = if from.id < to.id { (s, e) } else { (e, s) };
        let d = sub(q, p);
        let length = d[0].hypot(d[1]).max(1.0);
        let by = bend(side.0, side.1, v.route, length);
        let mid = add(mul(add(s, e), 0.5), mul([d[1] / length, -d[0] / length], by));
        let pts = if by == 0.0 || v.route == Route::Orthogonal { vec![s, e] } else { vec![s, mid, e] };
        set_global_points(&mut a, &pts);
    }
    set_arrow_type(&mut a, arrow_kind(v.route));
    (a.start_arrowhead, a.end_arrowhead) = heads(c.direction);
    let bind = |id: &str, p: Option<Pt>, usual: Pt| {
        Some(Binding { element_id: id.into(), fixed_point: Some(p.unwrap_or(usual)), mode: "orbit".into() })
    };
    // lines beside each other also end beside each other
    let shift = |p: &Placement| if side.1 > 1 { (side.0 as f64 - (side.1 - 1) as f64 / 2.0) * 24.0 / p.width.max(p.height) } else { 0.0 };
    let flat = (e[0] - s[0]).abs() > (e[1] - s[1]).abs();
    let aim = |p: &Placement| {
        let k = shift(p).clamp(-0.4, 0.4);
        if flat { [MIDDLE[0], MIDDLE[1] + k] } else { [MIDDLE[0] + k, MIDDLE[1]] }
    };
    a.start_binding = bind(&from.id, v.start, aim(from));
    a.end_binding = bind(&to.id, v.end, aim(to));
    let t = (!c.name.trim().is_empty()).then(|| {
        let mut t = label(name_id(&v.id), &c.name, 16.0, json!({ "role": "name" }));
        t.container_id = Some(v.id.clone());
        t.opacity = a.opacity;
        t.extra.insert("labelPosition".into(), json!(v.label_at));
        a.bound_elements = Some(vec![BoundRef { id: t.id.clone(), kind: "text".into() }]);
        t
    });
    (a, t)
}

/// Placements from the back to the front.
pub fn in_order(d: &Diagram) -> Vec<&Placement> {
    let mut l: Vec<&Placement> = d.placements.values().collect();
    l.sort_by(|a, b| a.z.total_cmp(&b.z));
    l
}

/// The same with frames behind all else, the outer ones first.
fn from_the_back<'a>(m: &Model, d: &'a Diagram) -> Vec<&'a Placement> {
    let frames = depth_of_frame(m, d);
    let mut l = in_order(d);
    l.sort_by_key(|p| frames.get(&p.id).copied().unwrap_or(usize::MAX));
    l
}

/// The elements that show a diagram. The same diagram always gives the same ones.
pub fn project(m: &Model, d: &Diagram, files: &Files) -> Scene {
    project_as(m, d, files, &Overlay::default())
}

/// The same with a key that also tells of what's in focus, and of nothing that's hidden.
pub fn project_as(m: &Model, d: &Diagram, files: &Files, look: &Overlay) -> Scene {
    let mut s = projected(m, d, files);
    if look.by_owner {
        super::ownership::paint(m, d, &mut s.elements, &stands_with);
    }
    if let Some(k) = &d.key {
        s.elements.extend(super::key::elements(m, d, look, [k.x, k.y]).into_iter().map(|mut e| {
            (e.version, e.version_nonce, e.updated) = (1, e.seed, 1);
            Arc::new(e)
        }));
    }
    s
}

/// Only the key of a diagram, for a picture.
pub fn key_of(m: &Model, d: &Diagram, look: &Overlay, keep_marks: bool) -> Vec<Arc<Element>> {
    let Some(k) = &d.key else { return vec![] };
    let own = super::key::elements(m, d, look, [k.x, k.y]).into_iter().map(|mut e| {
        e.locked = false;
        if !keep_marks {
            e.forget_custom(KEY);
        }
        Arc::new(e)
    });
    own.collect()
}

fn projected(m: &Model, d: &Diagram, files: &Files) -> Scene {
    let mut all: Vec<Element> = d.under.clone();
    let members = members(m, d);
    for p in from_the_back(m, d) {
        if let Some(o) = m.objects.get(&p.object) {
            let mut n = node(m, o, p);
            // what's in something that says so needn't say it again, and groups only hold others together
            let told = |f: &Id| d.placements.get(f).and_then(|f| m.objects.get(&f.object)).is_some_and(|f| f.kind != ObjectKind::Group && f.domain == o.domain);
            let inside = members.iter().any(|(f, i)| i.contains(&p.id) && told(f));
            if let Some(name) = elsewhere(m, d, o).filter(|_| !inside && o.kind != ObjectKind::Group) {
                let mut mark = n[0].custom(KEY).cloned().unwrap_or_default();
                mark["elsewhere"] = json!(name);
                n[0].set_custom(KEY, mark);
            }
            let within: Vec<&Id> = members.iter().filter(|(_, i)| i.contains(&p.id)).map(|(b, _)| b).collect();
            if !within.is_empty() {
                let mut mark = n[0].custom(KEY).cloned().unwrap_or_default();
                mark["within"] = json!(within);
                n[0].set_custom(KEY, mark);
            }
            all.extend(n);
        }
    }
    let ends = |v: &EdgeView| if v.from < v.to { (v.from.clone(), v.to.clone()) } else { (v.to.clone(), v.from.clone()) };
    let mut beside: HashMap<(Id, Id), Vec<&Id>> = HashMap::new();
    for v in d.edges.values() {
        beside.entry(ends(v)).or_default().push(&v.id);
    }
    for v in d.edges.values() {
        let (Some(c), Some(from), Some(to)) =
            (m.connections.get(&v.connection), d.placements.get(&v.from), d.placements.get(&v.to))
        else {
            continue;
        };
        let l = &beside[&ends(v)];
        let (a, t) = edge(c, v, from, to, (l.iter().position(|i| **i == v.id).unwrap_or(0), l.len()));
        all.push(a);
        all.extend(t);
    }
    all.extend(d.drawing.iter().cloned());
    // nothing that's drawn may get lost for having an id twice
    let made: HashSet<Id> = all.iter().filter(|e| part(e).is_some()).map(|e| e.id.clone()).collect();
    let mut seen = HashSet::new();
    for e in &mut all {
        if (part(e).is_none() && made.contains(&e.id)) || !seen.insert(e.id.clone()) {
            e.id = format!("{}-drawn", e.id);
            while !seen.insert(e.id.clone()) {
                e.id.push('+');
            }
        }
    }
    // shapes also know the arrows at them
    let mut bound: HashMap<Id, Vec<Id>> = HashMap::new();
    for a in all.iter().filter(|e| e.kind == Kind::Arrow) {
        for b in [&a.start_binding, &a.end_binding].into_iter().flatten() {
            bound.entry(b.element_id.clone()).or_default().push(a.id.clone());
        }
    }
    for e in &mut all {
        let list = bound.get(&e.id).into_iter().flatten();
        for a in list.filter(|a| !e.bound_elements.iter().flatten().any(|b| b.id == **a)).cloned().collect::<Vec<_>>() {
            e.add_bound(&a, "arrow");
        }
    }
    let mut app_state = Map::new();
    app_state.insert("viewBackgroundColor".into(), json!(d.background.as_deref().unwrap_or("#ffffff")));
    let files: Files = {
        let mut used: HashSet<&str> = all.iter().filter_map(|e| e.file_id.as_deref()).collect();
        used.extend(technologies::pictures(m).map(String::as_str));
        files.iter().filter(|(id, _)| used.contains(id.as_str())).map(|(id, f)| (id.clone(), f.clone())).collect()
    };
    let mut scene = Scene { elements: all.into_iter().map(Arc::new).collect(), files, app_state };
    // the editor knows how to lay out names and where arrows end
    let mut ed = Editor::new(scene.clone());
    let changed = ed.elements().iter().filter(|e| matches!(part(e), Some(Part::Node { .. } | Part::Edge { .. })));
    ed.refresh(&changed.map(|e| e.id.clone()).collect());
    // the names of frames aren't in the way of round corners
    let frames: HashSet<Id> = members.into_keys().collect();
    let mut laid_out = ed.elements().to_vec();
    for t in laid_out.iter_mut().filter(|t| t.container_id.as_ref().is_some_and(|c| frames.contains(c))) {
        let t = Arc::make_mut(t);
        [t.x, t.y] = add([t.x, t.y], [11.0, 5.0]);
    }
    scene.elements = dress(m, &scene.files, &laid_out);
    for e in &mut scene.elements {
        if part(e).is_some() {
            let e = Arc::make_mut(e);
            (e.version, e.version_nonce, e.updated) = (1, e.seed, 1);
        }
    }
    scene
}

/// Gives the objects their details, in place of those they have.
pub fn dress(m: &Model, files: &Files, all: &[Arc<Element>]) -> Vec<Arc<Element>> {
    let names: HashMap<&str, &Arc<Element>> =
        all.iter().filter_map(|e| Some((e.container_id.as_deref()?, e))).collect();
    // these have a button in the corner that leads there
    let inside: HashSet<&Id> = m.objects.values().filter_map(|o| o.parent.as_ref()).chain(m.diagrams.values().map(|d| &d.scope)).collect();
    let mut out = Vec::with_capacity(all.len() + 16);
    let mut waiting: Vec<Arc<Element>> = vec![];
    let is_key = |e: &Element| e.id == KEY_ID || e.part_of() == Some(KEY_ID);
    for e in all.iter().filter(|e| !is_key(e) && (e.part_of().is_none() || part(e).is_none())) {
        let own = matches!(part(e), Some(Part::Other));
        if !own {
            out.append(&mut waiting);
        }
        out.push(e.clone());
        if own {
            // the name comes right after its object, and the details after the name
            out.append(&mut waiting);
        }
        if let Some(Part::Node { object, .. }) = part(e)
            && let (Some(o), Some(name)) = (m.objects.get(&object), names.get(e.id.as_str()))
        {
            waiting = details(m, files, o, inside.contains(&m.meant(o).id), e, name).into_iter().map(Arc::new).collect();
        }
        if let Some(Part::Edge { connection, .. }) = part(e)
            && let Some(c) = m.connections.get(&connection)
        {
            waiting = line_details(m, c, e, names.get(e.id.as_str()).map(|n| &***n)).into_iter().map(Arc::new).collect();
        }
    }
    out.append(&mut waiting);
    out.extend(super::key::carried(all));
    out
}

/// Has the frames go around what's in them while that's moved or sized.
pub fn fit_frames(m: &Model, d: &Diagram, all: &mut [Arc<Element>]) {
    let mut now = d.clone();
    now.placements.retain(|_, p| p.id.is_empty() || all.iter().any(|e| e.id == p.id));
    for e in all.iter() {
        if let Some(p) = now.placements.get_mut(&e.id) {
            (p.x, p.y, p.width, p.height) = (e.x, e.y, e.width, e.height);
        }
    }
    for (id, [x1, y1, x2, y2]) in fitted(m, &now) {
        let Some(i) = all.iter().position(|e| e.id == id) else { continue };
        let e = &all[i];
        if !far(e.x, x1) && !far(e.y, y1) && !far(e.width, x2 - x1) && !far(e.height, y2 - y1) {
            continue;
        }
        let by = [x1 - e.x, y1 - e.y];
        let e = Arc::make_mut(&mut all[i]);
        (e.x, e.y, e.width, e.height) = (x1, y1, x2 - x1, y2 - y1);
        // the name stays in its corner
        if let Some(t) = all.iter_mut().find(|t| t.container_id.as_ref() == Some(&id)) {
            let t = Arc::make_mut(t);
            [t.x, t.y] = add([t.x, t.y], by);
        }
    }
}

/// Something that takes a choice before it can be done.
#[derive(Clone, Debug, PartialEq)]
pub enum Wish {
    /// A line was drawn between two objects, or an end of the edge `instead_of` was moved.
    Connect { from: Id, to: Id, instead_of: Option<Id> },
    /// A line was drawn from an object to where nothing is.
    ConnectNew { from: Id, at: Pt, to_it: bool },
}

/// What was done to the elements of a diagram.
#[derive(Debug, Default)]
pub struct Absorbed {
    pub commands: Vec<Command>,
    pub wishes: Vec<Wish>,
    /// Copies of objects that are there already, by the ids of their elements, and of lines between them.
    pub copies: Vec<(Id, Id, Placement)>,
    pub copied_lines: Vec<(Id, EdgeView)>,
    /// What it's called in the history.
    pub label: String,
    /// Why some of it can't be kept.
    pub refused: Option<String>,
}

fn style_changes(was: &Element, now: &Element) -> Map<String, Value> {
    let mut m = Map::new();
    let mut put = |k: &str, differs: bool, v: Value| {
        if differs {
            m.insert(k.into(), v);
        }
    };
    put("stroke", was.stroke_color != now.stroke_color, json!(now.stroke_color));
    put("background", was.background_color != now.background_color, json!(now.background_color));
    put("fillStyle", was.fill_style != now.fill_style, json!(now.fill_style));
    put("strokeWidth", was.stroke_width != now.stroke_width, json!(now.stroke_width));
    put("strokeStyle", was.stroke_style != now.stroke_style, json!(now.stroke_style));
    put("roughness", was.roughness != now.roughness, json!(now.roughness));
    put("opacity", was.opacity != now.opacity, json!(now.opacity));
    m
}

/// Whether something was changed that a diagram has no place for.
fn is_lost(was: &Element, now: &Element) -> bool {
    let of = |e: &Element| (e.link.clone(), e.font_family.clone(), e.font_size, e.text_align.clone(), e.vertical_align.clone());
    was.angle != now.angle || of(was) != of(now) || (!was.is_linear() && was.roundness != now.roundness)
}

const NO_PLACE: &str = "That can't be changed on what's from the model.";

fn far(a: f64, b: f64) -> bool {
    (a - b).abs() > 1e-3
}

fn inner(e: &Element) -> Vec<Pt> {
    let p = global_points(e);
    if p.len() > 2 { p[1..p.len() - 1].to_vec() } else { vec![] }
}

fn map(v: Value) -> Map<String, Value> {
    match v {
        Value::Object(m) => m,
        _ => Map::new(),
    }
}

/// Tells what was changed in the editor since `was` was projected, as commands for the model.
pub fn absorb(m: &Model, d: &Diagram, was: &Scene, now: &Scene) -> Absorbed {
    let mut out = Absorbed::default();
    let old: HashMap<&str, &Arc<Element>> = was.elements.iter().map(|e| (e.id.as_str(), e)).collect();
    let new: HashMap<&str, &Arc<Element>> = now.elements.iter().map(|e| (e.id.as_str(), e)).collect();
    let text_of = |all: &HashMap<&str, &Arc<Element>>, e: &Element| -> Option<String> {
        let t = all.get(e.bound_text_id()?)?;
        Some(t.source_text().split_whitespace().collect::<Vec<_>>().join(" "))
    };
    // whether the name has something that can't be kept
    let name_is_lost = |a: &Element, b: &Element| {
        let texts = a.bound_text_id().and_then(|t| old.get(t)).zip(b.bound_text_id().and_then(|t| new.get(t)));
        texts.is_some_and(|(a, b)| is_lost(a, b))
    };
    let mut label = "";
    let say = |s: &'static str, l: &mut &'static str| *l = if l.is_empty() || *l == s { s } else { "Edit diagram" };
    let mut fields = Map::new();
    let (mut placements, mut edges) = (Map::new(), Map::new());
    let mut unplaced: HashSet<&str> = HashSet::new();

    // objects
    for e in &was.elements {
        let Some(Part::Node { placement, object }) = part(e) else { continue };
        let Some(n) = new.get(e.id.as_str()) else {
            unplaced.insert(&e.id);
            out.commands.push(Command::Unplace { diagram: d.id.clone(), placement });
            say("Remove from diagram", &mut label);
            continue;
        };
        if is_lost(e, n) || name_is_lost(e, n) {
            out.refused = Some(NO_PLACE.into());
        }
        if Arc::ptr_eq(e, n) && text_of(&old, e) == text_of(&new, n) {
            continue;
        }
        let mut p = Map::new();
        for (k, a, b) in [("x", e.x, n.x), ("y", e.y, n.y)] {
            if far(a, b) {
                p.insert(k.into(), json!(b));
                say("Move", &mut label);
            }
        }
        for (k, a, b) in [("width", e.width, n.width), ("height", e.height, n.height)] {
            if far(a, b) {
                p.insert(k.into(), json!(b.abs().max(1.0)));
                label = "Resize";
            }
        }
        let style = style_changes(e, n);
        if !style.is_empty() {
            p.insert("style".into(), Value::Object(style));
            say("Restyle", &mut label);
        }
        if e.group_ids != n.group_ids {
            p.insert("groupIds".into(), if n.group_ids.is_empty() { Value::Null } else { json!(n.group_ids) });
            say("Group", &mut label);
        }
        if e.frame_id != n.frame_id {
            p.insert("frameId".into(), json!(n.frame_id));
        }
        if e.locked != n.locked {
            p.insert("locked".into(), if n.locked { json!(true) } else { Value::Null });
            say("Lock", &mut label);
        }
        if !p.is_empty() {
            placements.insert(placement, Value::Object(p));
        }
        let (a, b) = (text_of(&old, e), text_of(&new, n).unwrap_or_default());
        if a.as_deref() != Some(&b) {
            if b.is_empty() {
                out.refused = Some("An object needs a name.".into());
            } else if m.objects.get(&object).is_some_and(|o| o.kind == ObjectKind::Instance) {
                let of = m.objects.get(&object).map(|o| o.name.clone()).unwrap_or_default();
                out.refused = Some(format!("This is an instance of “{of}”. Rename that to rename all of them."));
            } else {
                out.commands.push(Command::Patch { kind: Records::Object, id: object, fields: map(json!({ "name": b })) });
                // the box may have grown for it
                label = "Rename";
            }
        }
    }
    // their order, front to back
    let order = |s: &Scene| -> Vec<Id> {
        s.elements.iter().filter(|e| old.contains_key(e.id.as_str()) && new.contains_key(e.id.as_str())).filter(|e| matches!(part(e), Some(Part::Node { .. }))).map(|e| e.id.clone()).collect()
    };
    let ordered = order(now);
    if order(was) != ordered {
        for (i, id) in ordered.iter().enumerate() {
            if d.placements.get(id).is_some_and(|p| p.z != i as f64) {
                let p = placements.entry(id.clone()).or_insert_with(|| json!({}));
                p["z"] = json!(i as f64);
            }
        }
        say("Reorder", &mut label);
    }

    // connections
    let mut only_line = false;
    let node_at = |b: &Option<Binding>| b.as_ref().filter(|b| d.placements.contains_key(&b.element_id)).map(|b| b.element_id.clone());
    for e in &was.elements {
        let Some(Part::Edge { edge, connection }) = part(e) else { continue };
        let Some(v) = d.edges.get(&edge) else { continue };
        if unplaced.contains(v.from.as_str()) || unplaced.contains(v.to.as_str()) {
            continue;
        }
        let Some(n) = new.get(e.id.as_str()) else {
            out.commands.push(Command::Hide { diagram: d.id.clone(), edge });
            say("Remove from diagram", &mut label);
            continue;
        };
        let (a, b) = (text_of(&old, e).unwrap_or_default(), text_of(&new, n).unwrap_or_default());
        let heads = |e: &Element| [e.start_arrowhead.clone(), e.end_arrowhead.clone()];
        let other_head = heads(e).into_iter().zip(heads(n)).any(|(a, b)| a.is_some() && b.is_some() && a != b);
        if is_lost(e, n) || name_is_lost(e, n) || other_head {
            out.refused = Some(NO_PLACE.into());
        }
        // a line goes where its objects go, so this only matters by itself
        only_line |= e.locked != n.locked || e.group_ids != n.group_ids || e.frame_id != n.frame_id;
        if Arc::ptr_eq(e, n) && a == b {
            continue;
        }
        let ends = (node_at(&n.start_binding), node_at(&n.end_binding));
        if ends != (Some(v.from.clone()), Some(v.to.clone())) {
            if v.lower {
                out.refused = Some("This connection is between things inside of these. Change it where they are.".into());
                continue;
            }
            if let (Some(from), Some(to)) = ends {
                out.wishes.push(Wish::Connect { from, to, instead_of: Some(edge) });
            } else {
                out.refused = Some("A connection has to go from one object to another.".into());
            }
            continue;
        }
        let mut p = Map::new();
        let (was_kind, now_kind) = (arrow_type(e), arrow_type(n));
        if was_kind != now_kind {
            p.insert("route".into(), serde_json::to_value(route(now_kind)).expect("plain data"));
            // a line that was worked out is worked out anew
            if now_kind == ArrowType::Elbow || v.points.is_empty() {
                p.insert("points".into(), Value::Null);
            }
            say("Change route", &mut label);
        }
        let shift = |id: &Id| Some([new.get(id.as_str())?.x - old.get(id.as_str())?.x, new.get(id.as_str())?.y - old.get(id.as_str())?.y]);
        let along = match (shift(&v.from), shift(&v.to)) {
            (Some(a), Some(b)) if !far(a[0], b[0]) && !far(a[1], b[1]) => a,
            _ => [0.0, 0.0],
        };
        let (i, j) = (inner(e), inner(n));
        let same = |by: Pt| i.len() == j.len() && i.iter().zip(&j).all(|(a, b)| !far(a[0] + by[0], b[0]) && !far(a[1] + by[1], b[1]));
        let moved_along = v.points.is_empty() && same(along);
        if now_kind != ArrowType::Elbow && was_kind != ArrowType::Elbow && !same([0.0, 0.0]) && !moved_along {
            if j.is_empty() {
                p.insert("points".into(), Value::Null);
            } else {
                p.insert("x".into(), json!(n.x));
                p.insert("y".into(), json!(n.y));
                p.insert("points".into(), json!(global_points(n).iter().map(|q| sub(*q, [n.x, n.y])).collect::<Vec<_>>()));
            }
            say("Move line", &mut label);
        }
        for (k, a, b) in [("start", &e.start_binding, &n.start_binding), ("end", &e.end_binding, &n.end_binding)] {
            let at = |b: &Option<Binding>| b.as_ref().and_then(|b| b.fixed_point).unwrap_or(MIDDLE);
            let (a, b) = (at(a), at(b));
            // where a line with corners ends follows from the shapes
            if now_kind != ArrowType::Elbow && was_kind != ArrowType::Elbow && (far(a[0], b[0]) || far(a[1], b[1])) {
                p.insert(k.into(), json!(b));
                say("Move line", &mut label);
            }
        }
        let place = |all: &HashMap<&str, &Arc<Element>>, e: &Element| {
            all.get(e.bound_text_id()?)?.extra.get("labelPosition").and_then(Value::as_f64)
        };
        if let (Some(a), Some(b)) = (place(&old, e), place(&new, n))
            && far(a, b)
        {
            p.insert("labelAt".into(), json!(b.clamp(0.0, 1.0)));
            say("Move label", &mut label);
        }
        let style = style_changes(e, n);
        if !style.is_empty() {
            p.insert("style".into(), Value::Object(style));
            say("Restyle", &mut label);
        }
        if !p.is_empty() {
            edges.insert(edge, Value::Object(p));
        }
        let mut c = Map::new();
        if a != b {
            c.insert("name".into(), json!(b));
            say("Rename", &mut label);
        }
        let (h, k) = ((e.start_arrowhead.is_some(), e.end_arrowhead.is_some()), (n.start_arrowhead.is_some(), n.end_arrowhead.is_some()));
        if h != k {
            match k {
                (true, false) => out.refused = Some("Turn the connection around to have it go the other way.".into()),
                _ => {
                    let d = [Direction::None, Direction::Outgoing, Direction::Both][usize::from(k.0) + usize::from(k.1)];
                    c.insert("direction".into(), serde_json::to_value(d).expect("plain data"));
                    say("Change direction", &mut label);
                }
            }
        }
        if !c.is_empty() {
            out.commands.push(Command::Patch { kind: Records::Connection, id: connection, fields: c });
        }
    }

    // the key
    if let Some(e) = was.elements.iter().find(|e| e.id == KEY_ID && part(e).is_some()) {
        match new.get(KEY_ID) {
            None => {
                fields.insert("key".into(), Value::Null);
                say("Take the key off", &mut label);
            }
            Some(n) if far(e.x, n.x) || far(e.y, n.y) => {
                fields.insert("key".into(), json!({ "x": n.x.round(), "y": n.y.round() }));
                say("Move the key", &mut label);
            }
            _ => {}
        }
    }

    // what's drawn
    let mut under: Vec<Element> = vec![];
    let mut over: Vec<Element> = vec![];
    let first = now.elements.iter().position(|e| old.contains_key(e.id.as_str()) && matches!(part(e), Some(Part::Node { .. })));
    let mut placed: HashSet<&str> = d.placements.values().map(|p| p.object.as_str()).collect();
    let mut dropped: HashSet<&str> = HashSet::new();
    for (i, e) in now.elements.iter().enumerate() {
        let known = old.contains_key(e.id.as_str());
        // even if its form was changed, which a diagram has no say in
        if known && (part(e).is_some() || part(old[e.id.as_str()]).is_some()) {
            continue;
        }
        if e.container_id.as_ref().is_some_and(|c| {
            dropped.contains(c.as_str()) || old.get(c.as_str()).is_some_and(|c| matches!(part(c), Some(Part::Node { .. } | Part::Edge { .. })))
        }) {
            continue;
        }
        let mut e = Element::clone(e);
        if !known {
            match part(&e) {
                // pasted from another diagram
                Some(Part::Node { object, .. }) if m.objects.contains_key(&object) => {
                    let id = now.elements[i].id.as_str();
                    dropped.insert(id);
                    let object = &m.objects[&object];
                    let z = d.placements.values().fold(0.0, |z: f64, p| z.max(p.z + 1.0));
                    let p = Placement {
                        id: new_id(),
                        object: object.id.clone(),
                        x: e.x,
                        y: e.y,
                        width: e.width.max(1.0),
                        height: e.height.max(1.0),
                        z,
                        ..Default::default()
                    };
                    if placed.insert(&object.id) {
                        out.commands.push(Command::Place { diagram: d.id.clone(), placement: p });
                        say("Add to diagram", &mut label);
                    } else {
                        out.refused = Some(format!("“{}” is already on this diagram.", object.name));
                        out.copies.push((object.id.clone(), id.into(), p));
                    }
                    continue;
                }
                Some(Part::Edge { connection, .. }) if m.connections.contains_key(&connection) => {
                    let end = |b: &Option<Binding>| b.as_ref().map(|b| b.element_id.clone()).unwrap_or_default();
                    let v = EdgeView { from: end(&e.start_binding), to: end(&e.end_binding), route: route(arrow_type(&e)), ..Default::default() };
                    out.copied_lines.push((connection, v));
                    dropped.insert(now.elements[i].id.as_str());
                    continue;
                }
                // details of what's known go with it, and those from another project are only drawn
                Some(Part::Other) if e.part_of().is_some_and(|o| old.contains_key(o) || dropped.contains(o)) => continue,
                Some(_) => {
                    if let Some(c) = e.extra.get_mut("customData").and_then(Value::as_object_mut) {
                        c.remove(KEY);
                    }
                    e.locked = false;
                }
                None if e.kind == Kind::Arrow => match (node_at(&e.start_binding), node_at(&e.end_binding)) {
                    (Some(from), Some(to)) => {
                        dropped.insert(now.elements[i].id.as_str());
                        out.wishes.push(Wish::Connect { from, to, instead_of: None });
                        continue;
                    }
                    (Some(from), None) if e.end_binding.is_none() => {
                        dropped.insert(now.elements[i].id.as_str());
                        let at = *global_points(&e).last().unwrap_or(&[e.x, e.y]);
                        out.wishes.push(Wish::ConnectNew { from, at, to_it: false });
                        continue;
                    }
                    (None, Some(to)) if e.start_binding.is_none() => {
                        dropped.insert(now.elements[i].id.as_str());
                        out.wishes.push(Wish::ConnectNew { from: to, at: [e.x, e.y], to_it: true });
                        continue;
                    }
                    _ => {}
                },
                None => {}
            }
        }
        if first.is_some_and(|f| i < f) { under.push(e) } else { over.push(e) }
    }
    let had = |l: &[Element]| -> HashSet<Id> { l.iter().map(|e| e.id.clone()).collect() };
    if first.is_none() {
        // without objects there's nothing to be behind of, so they stay where they were
        let behind = had(&d.under);
        (under, over) = over.into_iter().partition(|e| behind.contains(&e.id));
    }
    for (k, l, before) in [("under", under, &d.under), ("drawing", over, &d.drawing)] {
        if l != *before {
            fields.insert(k.into(), if l.is_empty() { Value::Null } else { l.iter().map(Element::to_json).collect() });
            say("Draw", &mut label);
        }
    }
    if was.background() != now.background() {
        fields.insert("background".into(), json!(now.background()));
        say("Change background", &mut label);
    }
    if !placements.is_empty() {
        fields.insert("placements".into(), Value::Object(placements));
    }
    if !edges.is_empty() {
        fields.insert("edges".into(), Value::Object(edges));
    }
    if !fields.is_empty() {
        // before anything is taken off, as it may be about that
        out.commands.insert(0, Command::Patch { kind: Records::Diagram, id: d.id.clone(), fields });
    }
    if only_line && out.commands.is_empty() {
        out.refused.get_or_insert(NO_PLACE.into());
    }
    out.label = label.into();
    out
}
