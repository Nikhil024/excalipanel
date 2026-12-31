//! Lays out a report on pages. Nothing is cut off: what doesn't fit goes on on the next page.

use super::markdown::{Block, Span};
use super::picture::{self, Shown};
use super::report::{Bit, Piece, Report, said};
use super::{Kind, Model, Status, view};
use crate::color::{Rgba, resolve};
use crate::export::{Page, Paper, Settings};
use crate::geom::*;
use crate::model::Files;
use crate::pdf::{self, Mark, Way};
use crate::raster::{self, Context, Images};
use crate::shape::{Item, Paint, round_rect};
use crate::text;
use std::collections::BTreeMap;

const MARGIN: f64 = 54.0;
/// The font that's easy to read.
const FONT: i64 = 6;
const CODE: i64 = 8;
const LINE: f64 = 1.4;
const INK: Rgba = Rgba(0x1e, 0x1e, 0x1e, 255);
const WEAK: Rgba = Rgba(0x5c, 0x63, 0x6a, 255);
const BLUE: Rgba = Rgba(0x36, 0x4f, 0xc7, 255);
const RULE: Rgba = Rgba(0xde, 0xe2, 0xe6, 255);

/// Text of which parts lead somewhere.
#[derive(Clone, Default)]
struct Rich {
    text: String,
    /// By letters.
    links: Vec<(usize, usize, Target)>,
}

#[derive(Clone)]
enum Target {
    Web(String),
    Here(Kind, String),
}

struct Layout<'a> {
    r: &'a Report,
    size: (f64, f64),
    leaves: Vec<Vec<Mark>>,
    /// How far down the page it is.
    y: f64,
    chapters: Vec<(String, usize, f64, usize)>,
    places: BTreeMap<String, (usize, f64)>,
    /// Links to what's further on, whose page isn't known yet.
    later: Vec<(usize, Bounds, String)>,
}

fn line(a: Pt, b: Pt, color: Rgba) -> Mark {
    Mark::Shape { at: [0.0, 0.0], item: Item::Path { ops: vec![PathOp::M(a), PathOp::L(b)], paint: Paint::Stroke { color, width: 0.7, dash: None } } }
}

impl Rich {
    fn push(&mut self, s: &str, to: Option<Target>) {
        let from = self.text.chars().count();
        self.text.push_str(s);
        if let Some(t) = to {
            self.links.push((from, self.text.chars().count(), t));
        }
    }

    fn of_bits(l: &[Bit]) -> Rich {
        let mut r = Rich::default();
        for b in l {
            match b {
                Bit::Text(s) => r.push(s, None),
                Bit::To(k, i, s) => r.push(s, Some(Target::Here(*k, i.clone()))),
                Bit::Web(u, s) => r.push(s, Some(Target::Web(u.clone()))),
            }
        }
        r
    }

    fn of_spans(l: &[Span], redact: bool) -> Rich {
        let mut r = Rich::default();
        for s in l {
            let to = s.link.as_ref().and_then(|l| match super::mentions::read(l) {
                Some((k, i)) => Some(Target::Here(k, i)),
                None => super::report::web_address(l, redact).map(Target::Web),
            });
            r.push(&s.text, to);
        }
        r
    }
}

impl Layout<'_> {
    fn bottom(&self) -> f64 {
        self.size.1 - MARGIN - 14.0
    }

    fn width(&self) -> f64 {
        self.size.0 - 2.0 * MARGIN
    }

    fn turn(&mut self) {
        self.leaves.push(vec![]);
        self.y = MARGIN;
    }

    /// Goes to the next page if there's less than this left on it.
    fn need(&mut self, height: f64) {
        if self.y + height > self.bottom() && self.y > MARGIN {
            self.turn();
        }
    }

    fn put(&mut self, m: Mark) {
        self.leaves.last_mut().expect("there's always one").push(m);
    }

    /// Where the lines of a text are broken, each with the letter it starts with.
    fn broken(r: &Rich, font: i64, size: f64, width: f64) -> Vec<(usize, String)> {
        let source: Vec<char> = r.text.chars().collect();
        let mut at = 0;
        let mut out = vec![];
        for l in text::wrap(font, size, &r.text, width).split('\n') {
            // spaces where a line ends may be gone
            while let Some(c) = l.chars().next() && source.get(at).is_some_and(|s| *s != c && s.is_whitespace()) {
                at += 1;
            }
            out.push((at, l.to_string()));
            at += l.chars().count();
        }
        out
    }

    /// Writes one line at the place that it's at, with what's to be clicked in it.
    fn write(&mut self, x: f64, y: f64, width: f64, (from, s): &(usize, String), r: &Rich, (font, size, color): (i64, f64, Rgba)) {
        if s.trim().is_empty() {
            return;
        }
        let right = text::is_rtl(s);
        let wide = text::line_width(font, size, s);
        let x = if right { x + width - wide } else { x };
        self.put(Mark::Text { at: [x, y], font, size, color, text: s.clone() });
        let to = from + s.chars().count();
        let links: Vec<(usize, usize, Target)> = r.links.iter().filter(|l| l.0 < to && l.1 > *from).cloned().collect();
        if links.is_empty() {
            return;
        }
        let places = text::places(font, size, s, None).0;
        for (a, b, t) in links {
            let part = &places[a.max(*from) - from..b.min(to) - from];
            let (l, e) = part.iter().fold((f64::MAX, f64::MIN), |(l, e), p| (l.min(p.left), e.max(p.right)));
            if e <= l {
                continue;
            }
            self.put(line([x + l, y + 2.0], [x + e, y + 2.0], BLUE));
            let area = Bounds { x1: x + l, y1: y - size, x2: x + e, y2: y + 4.0 };
            match t {
                Target::Web(u) => self.put(Mark::Link { area, to: Way::Web(u) }),
                Target::Here(k, i) => {
                    if let Some(a) = self.r.anchor(k, &i) {
                        self.later.push((self.leaves.len() - 1, area, a.into()));
                    }
                }
            }
        }
    }

    fn paragraph(&mut self, r: &Rich, indent: f64, look: (i64, f64, Rgba)) {
        let size = look.1;
        let lines = Self::broken(r, look.0, size, self.width() - indent);
        // no line of it alone at the end of a page
        self.need(if lines.len() > 1 { 2.0 } else { 1.0 } * size * LINE);
        for l in &lines {
            self.need(size * LINE);
            let y = self.y + size;
            self.write(MARGIN + indent, y, self.width() - indent, l, r, look);
            self.y += size * LINE;
        }
    }

    fn heading(&mut self, title: &str, level: usize, anchor: Option<&str>, with: f64) {
        let size = [22.0, 17.0, 13.5, 12.0, 11.5, 11.0][level.min(5)];
        if level == 1 && self.y > MARGIN {
            self.y += 16.0;
        } else {
            self.y += 10.0;
        }
        // with some of what comes after it
        let r = Rich { text: title.into(), links: vec![] };
        let lines = Self::broken(&r, FONT, size, self.width()).len() as f64;
        self.need(lines * size * LINE + if level == 1 { 110.0 } else { 48.0 } + with);
        let here = (self.leaves.len() - 1, self.y);
        if level > 0 {
            self.chapters.push((title.into(), here.0, here.1, level));
        }
        if let Some(a) = anchor {
            self.places.insert(a.into(), here);
        }
        self.paragraph(&r, 0.0, (FONT, size, INK));
        if level == 1 {
            let y = self.y + 1.0;
            self.put(line([MARGIN, y], [self.size.0 - MARGIN, y], RULE));
            self.y += 5.0;
        }
        self.y += 3.0;
    }

    fn blocks(&mut self, l: &[Block], indent: f64) {
        let redact = self.r.redact;
        for b in l {
            match b {
                Block::Heading(_, s) => {
                    self.y += 3.0;
                    self.need(40.0);
                    self.paragraph(&Rich::of_spans(s, redact), indent, (FONT, 11.5, INK));
                }
                Block::Paragraph(s) => self.paragraph(&Rich::of_spans(s, redact), indent, (FONT, 10.0, INK)),
                Block::Quote(b) => {
                    let (leaf, top) = (self.leaves.len(), self.y);
                    self.blocks(b, indent + 12.0);
                    if self.leaves.len() == leaf {
                        let x = MARGIN + indent + 3.0;
                        self.put(line([x, top], [x, self.y - 3.0], WEAK));
                    }
                }
                Block::List(first, items) => {
                    for (i, item) in items.iter().enumerate() {
                        self.need(10.0 * LINE);
                        let sign = first.map_or("·".into(), |n| format!("{}.", n as usize + i));
                        let wide = if first.is_some() { 20.0 } else { 12.0 };
                        self.put(Mark::Text { at: [MARGIN + indent + 2.0, self.y + 10.0], font: FONT, size: 10.0, color: WEAK, text: sign });
                        self.blocks(item, indent + wide);
                        self.y -= 3.0;
                    }
                    self.y += 1.0;
                }
                Block::Code(s) => {
                    for l in s.lines() {
                        self.paragraph(&Rich { text: l.replace('\t', "    "), links: vec![] }, indent + 8.0, (CODE, 9.0, INK));
                    }
                }
                Block::Rule => {
                    self.need(10.0);
                    let y = self.y + 4.0;
                    self.put(line([MARGIN + indent, y], [self.size.0 - MARGIN, y], RULE));
                    self.y += 8.0;
                }
            }
            self.y += 4.0;
        }
    }

    fn table(&mut self, rows: &[Vec<Vec<Bit>>]) {
        let columns = rows[0].len();
        let widest = |c: usize| rows.iter().map(|r| text::line_width(FONT, 9.0, &said(&r[c]))).fold(20.0, f64::max) + 12.0;
        let mut widths: Vec<f64> = (0..columns).map(widest).collect();
        let all: f64 = widths.iter().sum();
        if all > self.width() {
            // the wide ones share what the narrow ones leave
            let fair = self.width() / columns as f64;
            let narrow: f64 = widths.iter().filter(|w| **w <= fair).sum();
            let wide: f64 = widths.iter().filter(|w| **w > fair).sum();
            let left = self.width() - narrow;
            widths.iter_mut().filter(|w| **w > fair).for_each(|w| *w *= left / wide);
        }
        self.y += 3.0;
        let cells_of = |r: &[Vec<Bit>]| {
            let cells: Vec<(Rich, Vec<(usize, String)>)> = r.iter().zip(&widths).map(|(c, w)| { let r = Rich::of_bits(c); let l = Self::broken(&r, FONT, 9.0, w - 10.0); (r, l) }).collect();
            let height = cells.iter().map(|c| c.1.len()).max().unwrap_or(1) as f64 * 9.0 * LINE + 4.0;
            (cells, height)
        };
        let title = cells_of(&rows[0]);
        for (i, row) in rows.iter().enumerate() {
            let (cells, height) = cells_of(row);
            if self.y + height + if i == 0 { 24.0 } else { 0.0 } > self.bottom() && self.y > MARGIN {
                self.turn();
                if i > 0 {
                    // the titles are on each page
                    self.row(&title.0, &widths, title.1, true);
                }
            }
            self.row(&cells, &widths, height, i == 0);
        }
        self.y += 6.0;
    }

    fn row(&mut self, cells: &[(Rich, Vec<(usize, String)>)], widths: &[f64], height: f64, title: bool) {
        // one that's higher than a page goes on on the next
        let mut x = MARGIN;
        let (start, leaf) = (self.y, self.leaves.len() - 1);
        let mut last = (leaf, start + height);
        for ((r, lines), w) in cells.iter().zip(widths) {
            (self.y, last) = (start, last);
            let mut on = leaf;
            for l in lines {
                if self.y + 9.0 * LINE > self.bottom() {
                    on += 1;
                    if on == self.leaves.len() {
                        self.leaves.push(vec![]);
                    }
                    self.y = MARGIN;
                }
                let tail = self.leaves.split_off(on + 1);
                self.write(x, self.y + 11.0, w - 10.0, l, r, (FONT, 9.0, if title { WEAK } else { INK }));
                self.leaves.extend(tail);
                self.y += 9.0 * LINE;
            }
            if on > last.0 || on == last.0 && self.y + 4.0 > last.1 {
                last = (on, self.y + 4.0);
            }
            x += w;
        }
        self.y = last.1;
        let y = self.y - 1.0;
        self.put(line([MARGIN, y], [MARGIN + widths.iter().sum::<f64>(), y], RULE));
    }

    /// The colours of what's on a diagram, and what they mean.
    fn legend(&mut self, m: &Model, d: &super::Diagram) {
        // one that's on the diagram says all of it
        if d.key.is_some() {
            return;
        }
        let mut all: Vec<(String, String, String, bool)> = vec![];
        for e in view::entries(m, d, &Default::default()) {
            match e.swatch {
                view::Swatch::Box { stroke, fill, dashed, .. } => {
                    // what's external looks the same, whatever it is
                    let name = if e.words.starts_with("External") { "External".to_string() } else { e.words };
                    if !all.iter().any(|a| a.0 == name) {
                        all.push((name, stroke, fill, dashed));
                    }
                }
                view::Swatch::Chip { text, .. } if text == "Future" => all.push((text, "#1e1e1e".into(), "#ffffff".into(), true)),
                _ => {}
            }
        }
        if d.placements.is_empty() {
            all.clear();
        }
        if !all.iter().any(|a| a.0 == "Future") && d.edges.values().filter_map(|e| m.connections.get(&e.connection)).any(|c| c.status == Status::Future) {
            all.push(("Future".into(), "#1e1e1e".into(), "#ffffff".into(), true));
        }
        let mut x = MARGIN;
        self.need(16.0);
        for (name, stroke, fill, dashed) in all {
            let w = text::line_width(FONT, 8.5, &name) + 32.0;
            if x + w > self.size.0 - MARGIN {
                (x, self.y) = (MARGIN, self.y + 14.0);
                self.need(16.0);
            }
            let at = [x, self.y + 2.0];
            let ops = round_rect(14.0, 9.0, 2.0);
            self.put(Mark::Shape { at, item: Item::Path { ops: ops.clone(), paint: Paint::Fill { color: resolve(&fill, false), even_odd: false } } });
            self.put(Mark::Shape { at, item: Item::Path { ops, paint: Paint::Stroke { color: resolve(&stroke, false), width: 0.9, dash: dashed.then_some([2.5, 2.0]) } } });
            self.put(Mark::Text { at: [x + 18.0, self.y + 9.5], font: FONT, size: 8.5, color: WEAK, text: name });
            x += w;
        }
        self.y += 18.0;
    }

    /// What's on a diagram, where that is, and how high it gets.
    fn drawn(&self, m: &Model, d: &super::Diagram, files: &Files) -> Option<(crate::model::Scene, Bounds, f64)> {
        let s = picture::picture(m, d, files, &Shown::default());
        if s.elements.is_empty() {
            return None;
        }
        let images = Images::default();
        let cx = Context { dark: false, canvas: "#ffffff", files: &s.files, images: &images };
        let bounds = raster::drawn_bounds(&s.elements, &cx).expand(12.0);
        // no larger than it was drawn, and no higher than most of a page
        let k = (self.width() / bounds.width()).min((self.size.1 - 2.0 * MARGIN) * 0.72 / bounds.height()).min(0.75);
        let height = bounds.height() * k;
        Some((s, bounds, height))
    }

    fn picture(&mut self, m: &Model, d: &super::Diagram, files: &Files) {
        let Some((s, bounds, height)) = self.drawn(m, d, files) else {
            return self.paragraph(&Rich { text: "There's nothing on this diagram yet.".into(), links: vec![] }, 0.0, (FONT, 10.0, WEAK));
        };
        self.y += 4.0;
        self.need(height + 24.0);
        let within = Bounds { x1: MARGIN, y1: self.y, x2: MARGIN + self.width(), y2: self.y + height };
        self.put(Mark::Drawing { within, page: Page { name: String::new(), bounds, elements: s.elements } });
        self.y += height + 6.0;
        self.legend(m, d);
    }
}

/// A report on pages of a size, which lie on their long side if they're `landscape`.
pub fn pdf(r: &Report, m: &Model, files: &Files, paper: Paper, landscape: bool) -> Vec<u8> {
    let paper = if paper == Paper::AsDrawn { Paper::A4 } else { paper };
    let size = Settings { paper, landscape, ..Default::default() }.page_size().expect("paper has a size");
    let mut l = Layout { r, size, leaves: vec![vec![]], y: MARGIN, chapters: vec![], places: BTreeMap::new(), later: vec![] };
    l.heading(&r.title, 0, None, 0.0);
    for s in [&r.about, &r.source].into_iter().filter(|s| !s.is_empty()) {
        l.paragraph(&Rich { text: s.clone(), links: vec![] }, 0.0, (FONT, 11.0, WEAK));
    }
    for s in &r.sections {
        let anchor = s.about.as_ref().and_then(|(k, i)| r.anchor(*k, i));
        // a picture is on the same page as its name
        let shown = s.body.iter().find_map(|p| if let Piece::Picture(d) = p { m.diagrams.get(d) } else { None });
        let with = shown.and_then(|d| l.drawn(m, d, files)).map_or(0.0, |d| d.2 + 40.0);
        l.heading(&s.title, s.level, anchor, with.min(size.1 * 0.7));
        for p in &s.body {
            match p {
                Piece::Line(b) => {
                    l.paragraph(&Rich::of_bits(b), 0.0, (FONT, 10.0, WEAK));
                    l.y += 3.0;
                }
                Piece::Written(b) => l.blocks(b, 0.0),
                Piece::Facts(all) => {
                    for (k, v) in all {
                        let indent = 84.0;
                        l.need(10.0 * LINE);
                        l.put(Mark::Text { at: [MARGIN, l.y + 10.0], font: FONT, size: 9.5, color: WEAK, text: (*k).into() });
                        l.paragraph(&Rich::of_bits(v), indent, (FONT, 10.0, INK));
                    }
                    l.y += 5.0;
                }
                Piece::Table(rows) => l.table(rows),
                Piece::Picture(d) => {
                    if let Some(d) = m.diagrams.get(d) {
                        l.picture(m, d, files);
                    }
                }
                Piece::Steps(steps) => {
                    for (depth, n, t, detail) in steps {
                        let indent = (*depth as f64 * 12.0).min(l.width() * 0.4);
                        l.need(10.0 * LINE);
                        l.put(Mark::Text { at: [MARGIN + indent, l.y + 10.0], font: FONT, size: 10.0, color: WEAK, text: n.clone() });
                        let wide = text::line_width(FONT, 10.0, n) + 8.0;
                        l.paragraph(&Rich { text: t.clone(), links: vec![] }, indent + wide.max(22.0), (FONT, 10.0, INK));
                        l.blocks(detail, indent + wide.max(22.0));
                    }
                    l.y += 4.0;
                }
            }
        }
    }
    for (leaf, area, to) in std::mem::take(&mut l.later) {
        if let Some((on, y)) = l.places.get(&to) {
            l.leaves[leaf].push(Mark::Link { area, to: Way::Leaf(*on, *y) });
        }
    }
    let count = l.leaves.len();
    for (i, leaf) in l.leaves.iter_mut().enumerate() {
        let y = size.1 - MARGIN + 12.0;
        let page = format!("{} / {count}", i + 1);
        let w = text::line_width(FONT, 8.5, &page);
        let name = text::wrap(FONT, 8.5, &r.title.replace('\n', " "), size.0 - 2.0 * MARGIN - 80.0);
        leaf.push(Mark::Text { at: [MARGIN, y], font: FONT, size: 8.5, color: WEAK, text: name.lines().next().unwrap_or_default().into() });
        leaf.push(Mark::Text { at: [size.0 - MARGIN - w, y], font: FONT, size: 8.5, color: WEAK, text: page });
    }
    let images = Images::default();
    let cx = Context { dark: false, canvas: "#ffffff", files, images: &images };
    pdf::document(&l.leaves, size, &r.title, &l.chapters, &cx)
}
