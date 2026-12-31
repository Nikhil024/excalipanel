//! A flow as a picture of its own: as the dynamic diagram of C4, with numbered lines between what takes part, and as a sequence
//! diagram. Both are only made to be looked at, from nothing but the flow and the model, so there's nothing to keep.

use super::c4_text::said_by;
use super::flows::{self, numbers};
use super::view::{FAINT, FONT, INK, SIZE, colors, element, label, project, type_line};
use super::{Diagram, Flow, Id, Kind as Records, Model, Object, ObjectKind, Placement, Step, StepKind};
use crate::editor::set_global_points;
use crate::geom::{Bounds, Pt, add, closest_on_segment, dist, mul, sub};
use crate::layout::{Direction, Plan, layered};
use crate::model::{Element, Files, Kind, Roundness, Scene};
use crate::text;
use serde_json::{Map, json};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

/// How a flow is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Told {
    /// On its diagram, with the numbers of the steps.
    #[default]
    OnDiagram,
    /// As the dynamic diagram of C4.
    Dynamic,
    Sequence,
}

const PURPLE: &str = "#5f3dc4";
/// Texts on lines are broken at about this width.
const WIDEST: f64 = 210.0;

fn mark(role: &str) -> serde_json::Value {
    json!({ "role": role })
}

struct Drawing {
    out: Vec<Element>,
    n: usize,
}

impl Drawing {
    fn id(&mut self, role: &str) -> Id {
        self.n += 1;
        format!("told-{role}-{}", self.n)
    }

    fn write(&mut self, s: &str, size: f64, at: Pt, color: &str, align: &str) -> [f64; 2] {
        let id = self.id("text");
        let mut t = label(id, s, size, mark("told"));
        let (w, h) = text::measure(FONT, size, 1.25, s);
        (t.width, t.height, t.stroke_color, t.text_align) = (w, h, color.into(), Some(align.into()));
        t.vertical_align = Some("top".into());
        [t.x, t.y] = at;
        self.out.push(t);
        [w, h]
    }

    fn line(&mut self, pts: &[Pt], dashed: bool, width: f64, color: &str) {
        let id = self.id("line");
        let mut e = element(Kind::Line, id, mark("told"));
        set_global_points(&mut e, pts);
        (e.stroke_width, e.roughness, e.stroke_color) = (width, 0.0, color.into());
        if dashed {
            e.stroke_style = "dashed".into();
        }
        self.out.push(e);
    }

    /// A line with a head at its end.
    fn arrow(&mut self, pts: &[Pt], dashed: bool) {
        self.line(pts, dashed, 2.0, FAINT);
        let [.., a, b] = pts else { return };
        let d = sub(*b, *a);
        let l = d[0].hypot(d[1]).max(1e-6);
        let (u, v) = (mul(d, 1.0 / l), [-d[1] / l, d[0] / l]);
        let back = sub(*b, mul(u, 11.0));
        self.line(&[add(back, mul(v, 6.0)), *b, sub(back, mul(v, 6.0))], false, 2.0, FAINT);
    }

    fn rect(&mut self, [x, y, w, h]: [f64; 4], stroke: &str, fill: &str, curve: f64) {
        let id = self.id("box");
        let mut e = element(Kind::Rectangle, id, mark("told"));
        (e.x, e.y, e.width, e.height) = (x, y, w, h);
        (e.stroke_color, e.background_color, e.fill_style) = (stroke.into(), fill.into(), "solid".into());
        (e.stroke_width, e.roughness) = (1.5, 0.0);
        e.roundness = (curve > 0.0).then_some(Roundness { kind: 3, value: Some(curve) });
        self.out.push(e);
    }

    /// A number on a coloured ground, with its middle there. Gives how wide it is.
    fn number(&mut self, s: &str, middle: Pt) -> f64 {
        let (w, h) = text::measure(FONT, 12.0, 1.25, s);
        let wide = (w + 12.0).max(22.0);
        self.rect([middle[0] - wide / 2.0, middle[1] - 11.0, wide, 22.0], "#ffffff", PURPLE, 11.0);
        self.write(s, 12.0, [middle[0] - w / 2.0, middle[1] - h / 2.0], "#ffffff", "center");
        wide
    }

    fn scene(self, more: Vec<Arc<Element>>, files: Files) -> Scene {
        let mut app_state = Map::new();
        app_state.insert("viewBackgroundColor".into(), json!("#ffffff"));
        let own = self.out.into_iter().map(|mut e| {
            // nothing of it is anybody's to change
            e.locked = true;
            e.forget_custom(super::view::KEY);
            (e.version, e.version_nonce, e.updated) = (1, e.seed, 1);
            Arc::new(e)
        });
        Scene { elements: more.into_iter().chain(own).collect(), files, app_state }
    }
}

fn on_one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The two that a message goes between, if both are there.
fn ends(m: &Model, s: &Step) -> Option<(Id, Id)> {
    match &s.kind {
        StepKind::Message { from: Some(a), to: Some(b), .. } if a != b && m.objects.contains_key(a) && m.objects.contains_key(b) => Some((a.clone(), b.clone())),
        _ => None,
    }
}

/// What takes part in the steps, in the order it first has something to do.
fn people(m: &Model, steps: &[&Step]) -> Vec<Id> {
    let mut out: Vec<Id> = vec![];
    let mut put = |id: &Id| if m.objects.contains_key(id) && !out.contains(id) { out.push(id.clone()) };
    for s in steps {
        match &s.kind {
            StepKind::Process { object: Some(o) } => put(o),
            StepKind::Message { from: Some(a), to: Some(b), .. } if m.objects.contains_key(a) && m.objects.contains_key(b) => {
                put(a);
                put(b);
            }
            _ => {}
        }
    }
    out
}

/// What's written on lines and in boxes, each step on lines of its own.
fn written(l: &[(String, String)], width: f64) -> String {
    let one = |(n, s): &(String, String)| text::wrap(FONT, 14.0, &if s.is_empty() { format!("{n}.") } else { format!("{n}. {s}") }, width);
    l.iter().map(one).collect::<Vec<_>>().join("\n")
}

/// Where a line from the middle of a box leaves it.
fn leaves(b: [f64; 4], to: Pt) -> Pt {
    let c = [(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0];
    let d = sub(to, c);
    let (hw, hh) = ((b[2] - b[0]) / 2.0 + 5.0, (b[3] - b[1]) / 2.0 + 5.0);
    let k = (hw / d[0].abs().max(1e-6)).min(hh / d[1].abs().max(1e-6)).min(1.0);
    add(c, mul(d, k))
}

/// A flow as C4's dynamic diagram: a line between two that something goes between, with all that does, numbered. What goes back has a
/// line of its own. Paths are told of below.
pub fn dynamic(m: &Model, f: &Flow, files: &Files) -> Scene {
    let steps = flows::all(&f.steps);
    let numbers = numbers(&f.steps);
    let on = people(m, &steps);
    let mut d = Drawing { out: vec![], n: 0 };
    let mut works: BTreeMap<Id, Vec<(String, String)>> = BTreeMap::new();
    type Written = Vec<(String, String)>;
    type Between = ((usize, usize), [Written; 2], [bool; 2]);
    // for each two the steps there and back, by the way the first one goes
    let mut lines: Vec<Between> = vec![];
    let at = |id: &Id| on.iter().position(|o| o == id);
    for s in &steps {
        let n = numbers[&s.id].clone();
        match &s.kind {
            StepKind::Process { object: Some(o) } if m.objects.contains_key(o) => works.entry(o.clone()).or_default().push((n, on_one_line(&s.title))),
            StepKind::Message { response, .. } => {
                let Some((a, b)) = ends(m, s).and_then(|(a, b)| Some((at(&a)?, at(&b)?))) else { continue };
                let i = lines.iter().position(|l| l.0 == (a, b) || l.0 == (b, a)).unwrap_or_else(|| {
                    lines.push(((a, b), [vec![], vec![]], [true, true]));
                    lines.len() - 1
                });
                let back = usize::from(lines[i].0 != (a, b));
                lines[i].1[back].push((n, on_one_line(&said_by(m, s))));
                lines[i].2[back] &= *response;
            }
            _ => {}
        }
    }
    // what happens in something is written in its box
    let mut shown = m.clone();
    let mut sizes: Vec<Pt> = vec![];
    for id in &on {
        let mut size = SIZE;
        if let Some(w) = works.get(id)
            && let Some(o) = shown.objects.get_mut(id)
        {
            let s = written(w, SIZE[0] - 40.0);
            size[1] += (s.lines().count() as f64 - 1.0).max(0.0) * 17.5 + 8.0;
            Arc::make_mut(o).caption = s;
        }
        sizes.push(size);
    }
    let texts: Vec<[String; 2]> = lines.iter().map(|l| [written(&l.1[0], WIDEST), written(&l.1[1], WIDEST)]).collect();
    let size_of = |s: &str| if s.is_empty() { [0.0; 2] } else { let (w, h) = text::measure(FONT, 14.0, 1.25, s); [w + 10.0, h + 6.0] };
    const BESIDE: f64 = 26.0;
    let labels: Vec<Pt> = texts.iter().map(|[a, b]| {
        let (a, b) = (size_of(a), size_of(b));
        let gap = if a[0] > 0.0 && b[0] > 0.0 { BESIDE } else { 0.0 };
        [a[0] + b[0] + gap, a[1].max(b[1])]
    }).collect();
    let edges: Vec<(usize, usize)> = lines.iter().map(|l| l.0).collect();
    let l = layered(&Plan { sizes: &sizes, edges: &edges, labels: &labels, direction: Direction::Down, gap: 90.0, pins: &[] });
    let boxes: Vec<[f64; 4]> = l.centers.iter().zip(&sizes).map(|(c, s)| [c[0] - s[0] / 2.0, c[1] - s[1] / 2.0, c[0] + s[0] / 2.0, c[1] + s[1] / 2.0]).collect();
    let mut on_it = Diagram { id: f.diagram.clone(), ..Default::default() };
    for (i, id) in on.iter().enumerate() {
        let b = boxes[i];
        let p = Placement { id: id.clone(), object: id.clone(), x: b[0], y: b[1], width: b[2] - b[0], height: b[3] - b[1], z: i as f64, ..Default::default() };
        on_it.placements.insert(id.clone(), p);
    }
    let drawn = project(&shown, &on_it, files);
    for (i, ((a, b), _, answers)) in lines.iter().enumerate() {
        let middle = l.labels[i].unwrap_or_else(|| mul(add(l.centers[*a], l.centers[*b]), 0.5));
        let both = !texts[i][0].is_empty() && !texts[i][1].is_empty();
        let (one, two) = (size_of(&texts[i][0]), size_of(&texts[i][1]));
        let whole = one[0] + two[0] + if both { BESIDE } else { 0.0 };
        for back in 0..2 {
            let s = &texts[i][back];
            if s.is_empty() {
                continue;
            }
            let own = if back == 0 { one } else { two };
            // side by side if there are two
            let x = if !both { middle[0] } else if back == 0 { middle[0] - whole / 2.0 + own[0] / 2.0 } else { middle[0] + whole / 2.0 - own[0] / 2.0 };
            let c = [x, middle[1]];
            let (from, to) = if back == 0 { (*a, *b) } else { (*b, *a) };
            let mut way: Vec<Pt> = if both { vec![c] } else { l.bends[i].clone() };
            if !both && way.iter().all(|p| dist(*p, middle) > 1.0) {
                // the line has to go through its text, which is on one of its parts
                let ends = [vec![l.centers[*a]], way.clone(), vec![l.centers[*b]]].concat();
                let off = |w: &[Pt]| dist(middle, closest_on_segment(middle, w[0], w[1]));
                let k = ends.windows(2).enumerate().min_by(|x, y| off(x.1).total_cmp(&off(y.1))).map_or(0, |w| w.0);
                way.insert(k, middle);
            }
            if back == 1 {
                way.reverse();
            }
            let shift = |end: usize| if both { (c[0] - l.centers[end][0]).clamp(-SIZE[0] * 0.38, SIZE[0] * 0.38) } else { 0.0 };
            let start = |end: usize, next: Pt| {
                let b = boxes[end];
                if both {
                    let y = if next[1] > l.centers[end][1] { b[3] + 5.0 } else { b[1] - 5.0 };
                    [l.centers[end][0] + shift(end), y]
                } else {
                    leaves(b, next)
                }
            };
            let (first, last) = (way.first().copied().unwrap_or(l.centers[to]), way.last().copied().unwrap_or(l.centers[from]));
            let mut pts = vec![start(from, first)];
            pts.extend(way);
            pts.push(start(to, last));
            d.arrow(&pts, answers[back]);
            d.rect([c[0] - own[0] / 2.0, c[1] - own[1] / 2.0, own[0], own[1]], "transparent", "#ffffff", 0.0);
            d.write(s, 14.0, [c[0] - own[0] / 2.0 + 5.0, c[1] - own[1] / 2.0 + 3.0], INK, "center");
        }
    }
    let all = boxes.iter().fold(Bounds::EMPTY, |b, x| b.union(Bounds::from_corners([x[0], x[1]], [x[2], x[3]])));
    let all = d.out.iter().fold(all, |b, e| b.union(crate::shape::scene_bounds(e)));
    let (left, top, low) = if all.is_empty() { (0.0, 0.0, 0.0) } else { (all.x1, all.y1, all.y2) };
    d.write(&on_one_line(&f.name), 22.0, [left, top - 74.0], INK, "left");
    let of = m.name_of(Records::Diagram, &f.diagram);
    d.write(&format!("[Dynamic diagram: {}]", on_one_line(&of)), 14.0, [left, top - 44.0], FAINT, "left");
    // what the numbers alone don't say
    let mut y = low + 34.0;
    let mut tell = |n: &str, s: String, deep: f64| {
        let s = text::wrap(FONT, 14.0, &s, 560.0);
        d.write(n, 14.0, [left + deep, y], PURPLE, "left");
        y += d.write(&s, 14.0, [left + deep + text::measure(FONT, 14.0, 1.25, n).0 + 10.0, y], INK, "left")[1] + 6.0;
    };
    for s in &steps {
        let n = &numbers[&s.id];
        let title = on_one_line(&s.title);
        let with = |what: &str| if title.is_empty() { what.to_string() } else { format!("{title}: {}", what[..1].to_lowercase() + &what[1..]) };
        match &s.kind {
            StepKind::Alternate { .. } => tell(n, with("One of these paths"), 0.0),
            StepKind::Parallel { .. } => tell(n, with("All of these at once"), 0.0),
            StepKind::Subflow { flow: Some(to) } if m.flows.contains_key(to) => tell(n, format!("Goes on with the flow “{}”", on_one_line(&m.name_of(Records::Flow, to))), 0.0),
            _ => {}
        }
        for p in s.paths() {
            tell(&numbers[&p.id], if p.name.trim().is_empty() { "Without a name".into() } else { on_one_line(&p.name) }, 22.0);
        }
    }
    let Scene { elements, files, .. } = drawn;
    let elements = elements.into_iter().map(|mut e| {
        let x = Arc::make_mut(&mut e);
        x.locked = true;
        x.forget_custom(super::view::KEY);
        e
    });
    d.scene(elements.collect(), files)
}

// ----------------------------------------------------------------- sequence

const HEAD_WIDE: f64 = 170.0;
const HEAD_HIGH: f64 = 74.0;
/// The room beside a frame for the one inside of it.
const INSET: f64 = 12.0;

struct Lanes<'a> {
    m: &'a Model,
    numbers: BTreeMap<Id, String>,
    who: Vec<Id>,
    /// The middle of each lane.
    x: Vec<f64>,
    /// The left and right end of all.
    ends: [f64; 2],
    y: f64,
    d: Drawing,
}

/// What a step that isn't a message says, over all lanes.
fn note_of(m: &Model, s: &Step) -> Option<String> {
    let title = on_one_line(&s.title);
    let with = |what: &str| if title.is_empty() { what.to_string() } else { format!("{what}: {title}") };
    Some(match &s.kind {
        StepKind::Introduction => with("Introduction"),
        StepKind::Information => with("Information"),
        StepKind::Conclusion => with("Conclusion"),
        StepKind::Process { object } if object.as_ref().is_none_or(|o| !m.objects.contains_key(o)) => with("A process in something that isn't there"),
        StepKind::Message { .. } if ends(m, s).is_none() => with("A message between things that aren't there"),
        StepKind::Subflow { flow } => match flow.as_ref().and_then(|f| m.flows.get(f)) {
            Some(f) => with(&format!("Goes on with the flow “{}”", on_one_line(&f.name))),
            None => with("Another flow, which isn't there"),
        },
        _ => return None,
    })
}

fn message_text(m: &Model, s: &Step) -> String {
    on_one_line(&said_by(m, s))
}

fn room_right(m: &Model, s: &Step) -> f64 {
    text::measure(FONT, 14.0, 1.25, &text::wrap(FONT, 14.0, &on_one_line(&s.title), WIDEST)).0.max(if m.objects.is_empty() { 0.0 } else { 30.0 })
}

impl Lanes<'_> {
    fn lane(&self, id: &Id) -> Option<usize> {
        self.who.iter().position(|w| w == id)
    }

    /// Over which lanes something is that's told by these steps.
    fn span(&self, steps: &[Step]) -> Option<(usize, usize)> {
        let all: BTreeSet<usize> = flows::all(steps).into_iter().flat_map(|s| match &s.kind {
            StepKind::Process { object: Some(o) } => self.lane(o).into_iter().collect::<Vec<_>>(),
            _ => ends(self.m, s).into_iter().flat_map(|(a, b)| [self.lane(&a), self.lane(&b)]).flatten().collect(),
        }).collect();
        Some((*all.first()?, *all.last()?))
    }

    fn wide_note(&mut self, number: &str, s: &str, detail: &str, sides: [f64; 2], fill: &str) {
        let [l, r] = sides;
        let head = text::wrap(FONT, 14.0, s, r - l - 60.0);
        let more = cut_lines(&text::wrap(FONT, 12.0, &on_one_line(&super::markdown::plain(detail)), r - l - 60.0), 4);
        let h = text::measure(FONT, 14.0, 1.25, &head).1;
        let more_high = if more.is_empty() { 0.0 } else { text::measure(FONT, 12.0, 1.25, &more).1 + 4.0 };
        let high = h + more_high + 16.0;
        self.d.rect([l, self.y, r - l, high], "#ced4da", fill, 6.0);
        self.d.number(number, [l + 20.0, self.y + 8.0 + 9.0]);
        self.d.write(&head, 14.0, [l + 44.0, self.y + 8.0], INK, "left");
        if !more.is_empty() {
            self.d.write(&more, 12.0, [l + 44.0, self.y + 12.0 + h], FAINT, "left");
        }
        self.y += high + 18.0;
    }

    /// What's known besides, below a line.
    fn detail(&mut self, s: &Step, l: f64, width: f64) {
        let words = on_one_line(&super::markdown::plain(&s.detail));
        if words.is_empty() {
            return;
        }
        let t = cut_lines(&text::wrap(FONT, 12.0, &words, width.max(150.0)), 3);
        let (w, h) = text::measure(FONT, 12.0, 1.25, &t);
        // lanes don't go through it
        self.d.rect([l - 3.0, self.y - 1.0, w + 6.0, h + 2.0], "transparent", "#ffffff", 0.0);
        self.d.write(&t, 12.0, [l, self.y], FAINT, "left");
        self.y += h + 6.0;
    }

    fn tell(&mut self, steps: &[Step], depth: usize) {
        for s in steps {
            let n = self.numbers[&s.id].clone();
            if let Some(words) = note_of(self.m, s) {
                let by = depth as f64 * INSET;
                let fill = if matches!(s.kind, StepKind::Subflow { .. }) { "#e5dbff" } else { "#fff9db" };
                self.wide_note(&n, &words, &s.detail, [self.ends[0] + by, self.ends[1] - by], fill);
                continue;
            }
            match &s.kind {
                StepKind::Process { object } => {
                    let Some(i) = object.as_ref().and_then(|o| self.lane(o)) else { continue };
                    let x = self.x[i];
                    let t = text::wrap(FONT, 14.0, &on_one_line(&s.title), WIDEST);
                    let (w, h) = if t.trim().is_empty() { (0.0, 0.0) } else { text::measure(FONT, 14.0, 1.25, &t) };
                    let high = h.max(26.0);
                    let top = self.y + 4.0;
                    self.d.arrow(&[[x, top], [x + 34.0, top], [x + 34.0, top + high], [x + 3.0, top + high]], false);
                    self.d.number(&n, [x, top]);
                    if w > 0.0 {
                        self.d.rect([x + 42.0, top + (high - h) / 2.0 - 1.0, w + 6.0, h + 2.0], "transparent", "#ffffff", 0.0);
                        self.d.write(&t, 14.0, [x + 45.0, top + (high - h) / 2.0], INK, "left");
                    }
                    self.y = top + high + 8.0;
                    self.detail(s, x + 45.0, WIDEST);
                    self.y += 14.0;
                }
                StepKind::Message { response, connection, .. } => {
                    let Some((a, b)) = ends(self.m, s).and_then(|(a, b)| Some((self.lane(&a)?, self.lane(&b)?))) else { continue };
                    let (from, to) = (self.x[a], self.x[b]);
                    let via = connection.as_ref().and_then(|c| self.m.connections.get(c)?.via.clone()).map(|v| self.m.name_of(Records::Object, &v)).map_or(String::new(), |v| format!(" (via {})", on_one_line(&v)));
                    let (l, r) = (from.min(to), from.max(to));
                    let t = text::wrap(FONT, 14.0, format!("{}{via}", message_text(self.m, s)).trim(), (r - l - 50.0).max(110.0));
                    let (w, h) = if t.trim().is_empty() { (0.0, 0.0) } else { text::measure(FONT, 14.0, 1.25, &t) };
                    let badge = 26.0;
                    if w > 0.0 {
                        let at = (l + r) / 2.0 - w / 2.0 + if from < to { badge / 2.0 } else { -badge / 2.0 };
                        self.d.rect([at - 3.0, self.y - 1.0, w + 6.0, h + 2.0], "transparent", "#ffffff", 0.0);
                        self.d.write(&t, 14.0, [at, self.y], INK, "center");
                    }
                    self.y += h.max(8.0) + 8.0;
                    let way = if from < to { 1.0 } else { -1.0 };
                    self.d.arrow(&[[from, self.y], [to - 3.0 * way, self.y]], *response);
                    self.d.number(&n, [from, self.y]);
                    self.y += 12.0;
                    self.detail(s, l + 18.0, r - l - 36.0);
                    self.y += 16.0;
                }
                StepKind::Alternate { paths } | StepKind::Parallel { paths } => {
                    let parallel = matches!(s.kind, StepKind::Parallel { .. });
                    let deep = flows::depth(std::slice::from_ref(s)) as f64;
                    let (l, r) = match self.span(std::slice::from_ref(s)) {
                        Some((i, k)) => (self.x[i] - 50.0 - INSET * deep, self.x[k] + 50.0 + INSET * deep),
                        None => (self.ends[0], self.ends[1]),
                    };
                    // what's in it can be wider than its lanes
                    let steps = flows::all(std::slice::from_ref(s));
                    let own = steps.iter().filter_map(|s| if let StepKind::Process { object: Some(o) } = &s.kind { Some(self.x[self.lane(o)?] + 58.0 + room_right(self.m, s)) } else { None });
                    let r = own.fold(r, f64::max);
                    let notes = steps.iter().skip(1).any(|s| note_of(self.m, s).is_some());
                    let by = depth as f64 * INSET;
                    let (l, r) = if notes { (self.ends[0] + by - 6.0, self.ends[1] - by + 6.0) } else { (l.max(self.ends[0] - 6.0), r) };
                    let top = self.y;
                    let word = if parallel { "All at once" } else { "One of these" };
                    let title = on_one_line(&s.title);
                    let head = if title.is_empty() { word.to_string() } else { format!("{word}: {title}") };
                    let head = text::wrap(FONT, 13.0, &head, (r - l - 60.0).max(100.0));
                    let (hw, hh) = text::measure(FONT, 13.0, 1.25, &head);
                    self.d.rect([l, top, hw + 56.0, hh + 12.0], "#adb5bd", if parallel { "#d3f9d8" } else { "#ffe8cc" }, 0.0);
                    self.d.number(&n, [l + 22.0, top + hh / 2.0 + 6.0]);
                    self.d.write(&head, 13.0, [l + 44.0, top + 6.0], INK, "left");
                    self.y = top + hh + 22.0;
                    for (i, p) in paths.iter().enumerate() {
                        if i > 0 {
                            self.d.line(&[[l, self.y], [r, self.y]], true, 1.5, "#adb5bd");
                            self.y += 10.0;
                        }
                        let name = on_one_line(&p.name);
                        let words = format!("{}{}", self.numbers[&p.id], if name.is_empty() { String::new() } else { format!("  {name}") });
                        let words = text::wrap(FONT, 13.0, &words, (r - l - 24.0).max(100.0));
                        let (w, h) = text::measure(FONT, 13.0, 1.25, &words);
                        self.d.rect([l + 9.0, self.y - 1.0, w + 6.0, h + 2.0], "transparent", "#ffffff", 0.0);
                        self.d.write(&words, 13.0, [l + 12.0, self.y], PURPLE, "left");
                        self.y += h + 12.0;
                        self.tell(&p.steps, depth + 1);
                        if p.steps.is_empty() {
                            self.y += 8.0;
                        }
                    }
                    let frame = [l, top, r - l, self.y - top];
                    self.d.rect(frame, "#adb5bd", "transparent", 0.0);
                    self.y += 20.0;
                }
                _ => {}
            }
        }
    }
}

fn cut_lines(s: &str, most: usize) -> String {
    let all: Vec<&str> = s.lines().collect();
    if all.len() <= most { s.into() } else { format!("{}…", all[..most].join("\n").trim_end()) }
}

/// A flow as a sequence diagram: a lane for each that takes part, and what goes from one to the other from the top down.
pub fn sequence(m: &Model, f: &Flow) -> Scene {
    let steps = flows::all(&f.steps);
    let who = people(m, &steps);
    let at: HashMap<&Id, usize> = who.iter().enumerate().map(|(i, w)| (w, i)).collect();
    // how far lanes are from each other: as far as what's written between them needs
    let mut gaps = vec![HEAD_WIDE + 40.0; who.len().saturating_sub(1)];
    let mut wanted: Vec<(usize, usize, f64)> = vec![];
    let mut last_room: f64 = 0.0;
    for s in &steps {
        if let StepKind::Process { object: Some(o) } = &s.kind
            && let Some(i) = at.get(o)
        {
            let need = room_right(m, s) + 70.0;
            if i + 1 < who.len() { wanted.push((*i, i + 1, need)) } else { last_room = last_room.max(need) }
        }
        if let Some((a, b)) = ends(m, s) {
            let (a, b) = (at[&a].min(at[&b]), at[&a].max(at[&b]));
            let w = text::measure(FONT, 14.0, 1.25, &message_text(m, s)).0;
            // longer ones are on several lines
            wanted.push((a, b, w.min(240.0) + 60.0));
        }
    }
    wanted.sort_by_key(|w| w.1 - w.0);
    for (a, b, need) in wanted {
        let now: f64 = gaps[a..b].iter().sum();
        if now < need {
            let more = (need - now) / (b - a) as f64;
            gaps[a..b].iter_mut().for_each(|g| *g += more);
        }
    }
    // frames in frames need room between lanes too
    let deep = flows::depth(&f.steps) as f64;
    let mut x = vec![];
    let mut now = HEAD_WIDE / 2.0;
    for i in 0..who.len() {
        x.push(now);
        now += gaps.get(i).copied().unwrap_or(0.0);
    }
    let first = x.first().map_or(0.0, |x| x - (HEAD_WIDE / 2.0).max(50.0 + INSET * deep) - 6.0);
    let last = x.last().map_or(420.0, |x| x + (HEAD_WIDE / 2.0).max(50.0 + INSET * deep).max(last_room) + 6.0);
    let last = last.max(first + 420.0);
    let mut l = Lanes { m, numbers: numbers(&f.steps), who: who.clone(), x: x.clone(), ends: [first, last], y: HEAD_HIGH + 34.0, d: Drawing { out: vec![], n: 0 } };
    l.tell(&f.steps, 0);
    let low = l.y + 6.0;
    let told = std::mem::take(&mut l.d.out);
    let mut d = l.d;
    d.write(&on_one_line(&f.name), 22.0, [first, -74.0], INK, "left");
    d.write(&format!("[Sequence diagram: {}]", on_one_line(&m.name_of(Records::Diagram, &f.diagram))), 14.0, [first, -44.0], FAINT, "left");
    for (id, x) in who.iter().zip(&x) {
        let o = &m.objects[id];
        d.line(&[[*x, HEAD_HIGH], [*x, low]], true, 1.5, "#adb5bd");
        head(m, o, *x, &mut d);
    }
    // lanes are behind what's told
    d.out.extend(told);
    d.scene(vec![], Files::default())
}

fn head(m: &Model, o: &Object, x: f64, d: &mut Drawing) {
    let (stroke, fill) = colors(m.meant(o));
    let actor = o.kind == ObjectKind::Actor;
    d.rect([x - HEAD_WIDE / 2.0, 0.0, HEAD_WIDE, HEAD_HIGH], stroke, fill, if actor { HEAD_HIGH / 2.0 } else { 8.0 });
    let name = cut_lines(&text::wrap(FONT, 15.0, &on_one_line(&o.name), HEAD_WIDE - 20.0), 2);
    let what = cut_lines(&text::wrap(FONT, 11.0, &type_line(m, o), HEAD_WIDE - 20.0), if name.contains('\n') { 1 } else { 2 });
    let (w, h) = text::measure(FONT, 15.0, 1.25, &name);
    let (tw, th) = text::measure(FONT, 11.0, 1.25, &what);
    let top = (HEAD_HIGH - h - th - 2.0) / 2.0;
    d.write(&name, 15.0, [x - w / 2.0, top], INK, "center");
    d.write(&what, 11.0, [x - tw / 2.0, top + h + 2.0], FAINT, "center");
}

/// A flow in one of these ways, without its diagram.
pub fn told(m: &Model, f: &Flow, how: Told, files: &Files) -> Option<Scene> {
    match how {
        Told::OnDiagram => None,
        Told::Dynamic => Some(dynamic(m, f, files)),
        Told::Sequence => Some(sequence(m, f)),
    }
}
