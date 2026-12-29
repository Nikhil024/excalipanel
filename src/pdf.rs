//! PDF export: a page for each slide, drawn with lines and curves, so it's sharp at any size.

use crate::color::{self, Rgba};
use crate::export::{Page, shown_part};
use crate::geom::*;
use crate::model::Element;
use crate::raster::{self, Context};
use crate::shape::{self, Item, Paint};
use std::collections::{BTreeSet, HashMap};
use std::fmt::Write as _;
use std::io::Write as _;

/// A pixel of the web is 1/96 of an inch, a unit here 1/72.
const UNIT: f64 = 0.75;
/// What readers can take.
const LARGEST: f64 = 14400.0;

// the first objects of the file
const CATALOG: usize = 1;
const PAGES: usize = 2;
const RESOURCES: usize = 3;
const INFO: usize = 4;

struct Doc<'a> {
    cx: &'a Context<'a>,
    /// Object 1 is the first one.
    objects: Vec<Vec<u8>>,
    /// The objects of the images, by file.
    images: HashMap<String, Option<usize>>,
    forms: Vec<usize>,
    alphas: BTreeSet<u8>,
}

fn real(v: f64) -> String {
    let s = format!("{v:.5}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

fn point(p: Pt) -> String {
    format!("{:.2} {:.2}", p[0], p[1])
}

fn matrix(m: [f64; 6]) -> String {
    m.map(real).join(" ") + " cm\n"
}

fn rect(b: Bounds) -> String {
    format!("{} {:.2} {:.2} re\n", point([b.x1, b.y1]), b.width(), b.height())
}

fn path(ops: &[PathOp]) -> String {
    let mut out = String::new();
    let (mut at, mut start) = ([0.0, 0.0], [0.0, 0.0]);
    for op in ops {
        let _ = match *op {
            PathOp::M(p) => writeln!(out, "{} m", point(p)),
            PathOp::L(p) => writeln!(out, "{} l", point(p)),
            // there are only cubic curves
            PathOp::Q(c, p) => {
                let (a, b) = (lerp(at, c, 2.0 / 3.0), lerp(p, c, 2.0 / 3.0));
                writeln!(out, "{} {} {} c", point(a), point(b), point(p))
            }
            PathOp::C(a, b, p) => writeln!(out, "{} {} {} c", point(a), point(b), point(p)),
            PathOp::Z => writeln!(out, "h"),
        };
        match *op {
            PathOp::M(p) => (at, start) = (p, p),
            PathOp::L(p) | PathOp::Q(_, p) | PathOp::C(_, _, p) => at = p,
            PathOp::Z => at = start,
        }
    }
    out
}

fn rgb(c: Rgba) -> String {
    [c.0, c.1, c.2].map(|v| real(v as f64 / 255.0)).join(" ")
}

impl Doc<'_> {
    fn add(&mut self, object: impl Into<Vec<u8>>) -> usize {
        self.objects.push(object.into());
        self.objects.len()
    }

    fn raw_stream(&mut self, about: &str, data: &[u8]) -> usize {
        let mut o = format!("<< {about} /Length {} >>\nstream\n", data.len()).into_bytes();
        o.extend(data);
        o.extend(b"\nendstream");
        self.add(o)
    }

    fn stream(&mut self, about: &str, data: &[u8]) -> usize {
        let mut z = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::default());
        z.write_all(data).expect("it's in memory");
        let data = z.finish().expect("it's in memory");
        self.raw_stream(&format!("{about} /Filter /FlateDecode"), &data)
    }

    fn alpha(&mut self, a: u8) -> String {
        if a == 255 {
            return String::new();
        }
        self.alphas.insert(a);
        format!("/G{a} gs\n")
    }

    fn image(&mut self, file: &str) -> Option<usize> {
        if let Some(i) = self.images.get(file) {
            return *i;
        }
        let i = self.make_image(file);
        self.images.insert(file.into(), i);
        i
    }

    fn make_image(&mut self, file: &str) -> Option<usize> {
        let about = |w: u32, h: u32, space: &str| {
            format!("/Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace /{space} /BitsPerComponent 8")
        };
        let bytes = self.cx.files.get(file)?.bytes()?;
        // photos stay as they are
        if let Some((w, h, colors)) = raster::plain_jpeg(&bytes) {
            let about = about(w, h, if colors == 1 { "DeviceGray" } else { "DeviceRGB" });
            return Some(self.raw_stream(&format!("{about} /Filter /DCTDecode"), &bytes));
        }
        let p = self.cx.images.get(file, self.cx.files)?;
        let (w, h) = (p.width(), p.height());
        let pixels: Vec<_> = p.pixels().iter().map(|c| c.demultiply()).collect();
        let mut more = String::new();
        if pixels.iter().any(|c| c.alpha() < 255) {
            let mask: Vec<u8> = pixels.iter().map(|c| c.alpha()).collect();
            let mask = self.stream(&about(w, h, "DeviceGray"), &mask);
            more = format!(" /SMask {mask} 0 R");
        }
        let colors: Vec<u8> = pixels.iter().flat_map(|c| [c.red(), c.green(), c.blue()]).collect();
        Some(self.stream(&(about(w, h, "DeviceRGB") + &more), &colors))
    }

    fn item(&mut self, item: &Item) -> String {
        match item {
            Item::Path { ops, paint } => match *paint {
                Paint::Fill { color, .. } | Paint::Stroke { color, .. } if color.3 == 0 => String::new(),
                Paint::Fill { color, even_odd } => {
                    let how = if even_odd { "f*" } else { "f" };
                    format!("q\n{}{} rg\n{}{how}\nQ\n", self.alpha(color.3), rgb(color), path(ops))
                }
                Paint::Stroke { color, width, dash } => {
                    let dash = dash.map_or(String::new(), |d| format!("[{} {}] 0 d\n", real(d[0]), real(d[1])));
                    let how = format!("{} RG\n{} w\n{dash}", rgb(color), real(width));
                    format!("q\n{}{how}{}S\nQ\n", self.alpha(color.3), path(ops))
                }
            },
            Item::Image { file, w, h, scale, crop, radius } => {
                let outline = path(&shape::round_rect(*w, *h, *radius));
                let Some(i) = self.image(file) else {
                    let grey = Rgba(0xce, 0xd4, 0xda, 160);
                    return format!("q\n{}{} rg\n{outline}f\nQ\n", self.alpha(grey.3), rgb(grey));
                };
                let mut out = format!("q\n{outline}W n\n");
                let side = |s: f64, l: f64| if s < 0.0 { (-1.0, l) } else { (1.0, 0.0) };
                let ((sx, x), (sy, y)) = (side(scale[0], *w), side(scale[1], *h));
                out += &matrix([sx, 0.0, 0.0, sy, x, y]);
                // all of it is a square of 1 by 1 with its bottom at 0
                let [px, py, pw, ph] = shown_part(crop);
                let (iw, ih) = (w / pw, h / ph);
                out += &matrix([iw, 0.0, 0.0, -ih, -px * iw, ih - py * ih]);
                out + &format!("/X{i} Do\nQ\n")
            }
        }
    }

    /// An element where it is on the page.
    fn element(&mut self, e: &Element, page: &Page) -> String {
        let at = |b: Bounds| b.translate([-page.bounds.x1, -page.bounds.y1]);
        let mut out = String::from("q\n");
        if let Some(f) = page.elements.iter().find(|f| e.frame_id.as_ref() == Some(&f.id)) {
            out += &format!("{}W n\n", rect(at(shape::unrotated_bounds(f))));
        }
        if let Some(hole) = raster::label_hole(e, &page.elements) {
            out += &format!("{}{}W* n\n", rect(at(page.bounds)), rect(at(hole)));
        }
        let c = shape::local_bounds(e).center();
        let (s, k) = e.angle.sin_cos();
        let o = [e.x - page.bounds.x1, e.y - page.bounds.y1];
        out += &matrix([k, s, -s, k, c[0] - (c[0] * k - c[1] * s) + o[0], c[1] - (c[0] * s + c[1] * k) + o[1]]);
        for i in &shape::draw(e, self.cx.dark, self.cx.canvas) {
            out += &self.item(i);
        }
        out += "Q\n";
        if e.opacity >= 100.0 {
            return out;
        }
        // overlapping strokes of one element mustn't add up
        let b = at(page.bounds);
        let about = format!(
            "/Type /XObject /Subtype /Form /BBox [0 0 {} {}] /Group << /S /Transparency >> /Resources {RESOURCES} 0 R",
            real(b.x2), real(b.y2)
        );
        let form = self.stream(&about, out.as_bytes());
        self.forms.push(form);
        let alpha = self.alpha((e.opacity.clamp(0.0, 100.0) * 2.55) as u8);
        format!("q\n{alpha}/X{form} Do\nQ\n")
    }

    fn page(&mut self, page: &Page, size: Option<(f64, f64)>, background: Option<Rgba>) -> usize {
        let (w, h) = (page.bounds.width().max(1.0), page.bounds.height().max(1.0));
        let k = UNIT.min(LARGEST / w.max(h));
        // in the middle of the paper, as large as it can be there
        let (pw, ph) = size.unwrap_or((w * k, h * k));
        let k = if size.is_none() { k } else { (pw / w).min(ph / h) };
        let mut s = String::from("/R gs\n");
        if let Some(c) = background {
            s += &format!("q\n{}{} rg\n0 0 {} {} re f\nQ\n", self.alpha(c.3), rgb(c), real(pw), real(ph));
        }
        // here y grows upwards
        s += &matrix([k, 0.0, 0.0, -k, (pw - w * k) / 2.0, (ph + h * k) / 2.0]);
        s += &format!("0 0 {} {} re W n\n", real(w), real(h));
        for e in &page.elements {
            s += &self.element(e, page);
        }
        let content = self.stream("", s.as_bytes());
        self.add(format!(
            "<< /Type /Page /Parent {PAGES} 0 R /MediaBox [0 0 {} {}] /Resources {RESOURCES} 0 R /Contents {content} 0 R >>",
            real(pw), real(ph)
        ))
    }
}

/// Where a click leads.
#[derive(Clone, Debug, PartialEq)]
pub enum Way {
    /// A page of the web, or a mail address.
    Web(String),
    /// Another page of this, with how far down it is.
    Leaf(usize, f64),
}

/// Something on a page of a document. All is in points, down from its top left.
pub enum Mark {
    /// A line of text that can be searched and copied. `at` is where its letters stand.
    Text { at: Pt, font: i64, size: f64, color: Rgba, text: String },
    Shape { at: Pt, item: Item },
    /// A drawing, as large as it can be in there.
    Drawing { within: Bounds, page: Page },
    Link { area: Bounds, to: Way },
}

/// How often it's painted doesn't matter: a glyph is in the file once.
#[derive(Default)]
struct Letters {
    /// The font and the code of each glyph with what it stands for.
    known: HashMap<(usize, u16, String), (usize, usize)>,
    /// What's drawn, how far it goes on, and the letters, of all glyphs of each font.
    fonts: Vec<Vec<(String, f64, String)>>,
}

/// How many glyphs a font has at most.
const FULL: usize = 250;

impl Letters {
    fn code(&mut self, s: crate::text::Sign) -> (usize, usize) {
        let key = (s.key.0, s.key.1, s.letters.clone());
        if let Some(c) = self.known.get(&key) {
            return *c;
        }
        if self.fonts.last().is_none_or(|f| f.len() >= FULL) {
            self.fonts.push(vec![]);
        }
        let n = self.fonts.len() - 1;
        let f = &mut self.fonts[n];
        // here y grows upwards
        let up = |p: Pt| [p[0] * 1000.0, -p[1] * 1000.0];
        let ops: Vec<PathOp> = s.outline.iter().map(|o| match *o {
            PathOp::M(a) => PathOp::M(up(a)),
            PathOp::L(a) => PathOp::L(up(a)),
            PathOp::Q(a, b) => PathOp::Q(up(a), up(b)),
            PathOp::C(a, b, c) => PathOp::C(up(a), up(b), up(c)),
            PathOp::Z => PathOp::Z,
        }).collect();
        let points = ops.iter().flat_map(|o| match *o {
            PathOp::M(a) | PathOp::L(a) => vec![a],
            PathOp::Q(a, b) => vec![a, b],
            PathOp::C(a, b, c) => vec![a, b, c],
            PathOp::Z => vec![],
        });
        let b = Bounds::from_points(points);
        let b = if b.is_empty() { [0.0; 4] } else { [b.x1, b.y1, b.x2, b.y2] };
        let width = s.advance * 1000.0;
        let drawn = format!("{} 0 {} d1\n{}{}", real(width), b.map(|v| real(v.round())).join(" "), path(&ops), if ops.is_empty() { "" } else { "f\n" });
        f.push((drawn, width, s.letters));
        let c = (n, f.len() - 1);
        self.known.insert(key, c);
        c
    }

    /// A line of text in a page whose y grows downwards.
    fn write(&mut self, at: Pt, font: i64, size: f64, color: Rgba, text: &str) -> String {
        let (signs, _) = crate::text::signs(font, text);
        let mut out = format!("BT\n{} rg\n", rgb(color));
        // the font that's on, and where the next glyph would come
        let mut now: Option<usize> = None;
        let mut next = 0.0;
        for s in signs {
            let ([x, y], advance) = (s.at, s.advance);
            let (f, code) = self.code(s);
            if now != Some(f) || y.abs() > 1e-6 || (x - next).abs() > 1e-6 {
                if now.is_some() {
                    out += "> Tj\n";
                }
                if now != Some(f) {
                    out += &format!("/F{f} {} Tf\n", real(size));
                }
                out += &format!("1 0 0 -1 {} {} Tm\n<", real(at[0] + x * size), real(at[1] + y * size));
                // what comes after one that's higher or lower is on the line again
                now = Some(f);
            }
            let _ = write!(out, "{code:02X}");
            next = if y.abs() > 1e-6 { f64::NAN } else { x + advance };
        }
        if now.is_some() {
            out += "> Tj\n";
        }
        out + "ET\n"
    }
}

fn in_hex(s: &str) -> String {
    s.encode_utf16().map(|c| format!("{c:04X}")).collect()
}

fn in_brackets(s: &str) -> String {
    s.replace('\\', "\\\\").replace('(', "\\(").replace(')', "\\)")
}

/// A document with pages of a size. The texts in it can be searched, copied and read aloud. `chapters` are listed at the
/// side of a reader, each with its page, how far down it is there, and how deep it is.
pub fn document(leaves: &[Vec<Mark>], (w, h): (f64, f64), title: &str, chapters: &[(String, usize, f64, usize)], cx: &Context) -> Vec<u8> {
    let mut d = Doc { cx, objects: vec![vec![]; INFO], images: HashMap::new(), forms: vec![], alphas: BTreeSet::new() };
    let mut letters = Letters::default();
    let mut made: Vec<(usize, String)> = vec![];
    // where the pages are is only known at the end
    let mut contents = vec![];
    for leaf in leaves {
        let mut s = format!("/R gs\n{}", matrix([1.0, 0.0, 0.0, -1.0, 0.0, h]));
        let mut links = vec![];
        for m in leaf {
            match m {
                Mark::Text { at, font, size, color, text } => s += &letters.write(*at, *font, *size, *color, text),
                Mark::Shape { at, item } => s += &format!("q\n{}{}Q\n", matrix([1.0, 0.0, 0.0, 1.0, at[0], at[1]]), d.item(item)),
                Mark::Drawing { within, page } => {
                    let (pw, ph) = (page.bounds.width().max(1.0), page.bounds.height().max(1.0));
                    let k = (within.width() / pw).min(within.height() / ph);
                    let (x, y) = (within.x1 + (within.width() - pw * k) / 2.0, within.y1 + (within.height() - ph * k) / 2.0);
                    s += &format!("q\n{}{}W n\n", matrix([k, 0.0, 0.0, k, x, y]), rect(Bounds { x1: 0.0, y1: 0.0, x2: pw, y2: ph }));
                    for e in &page.elements {
                        s += &d.element(e, page);
                    }
                    s += "Q\n";
                }
                Mark::Link { area, to } => links.push((*area, to.clone())),
            }
        }
        contents.push((d.stream("", s.as_bytes()), links));
    }
    // after all else, the pages have the next numbers one by one
    let mut annotations = vec![];
    let count: usize = contents.iter().map(|c| c.1.len()).sum();
    let first = d.objects.len() + count + 1;
    for (_, links) in &contents {
        let mut list = vec![];
        for (a, to) in links {
            let to = match to {
                Way::Web(u) => format!("/A << /S /URI /URI ({}) >>", in_brackets(&u.chars().flat_map(|c| if c.is_ascii() && !c.is_ascii_control() { vec![c] } else { url_code(c) }).collect::<String>())),
                Way::Leaf(i, y) => format!("/Dest [{} 0 R /XYZ 0 {} null]", first + i, real(h - y)),
            };
            list.push(format!("{} 0 R", d.add(format!("<< /Type /Annot /Subtype /Link /Border [0 0 0] /Rect [{} {} {} {}] {to} >>", real(a.x1), real(h - a.y2), real(a.x2), real(h - a.y1)))));
        }
        annotations.push(list.join(" "));
    }
    for ((content, _), links) in contents.iter().zip(&annotations) {
        let links = if links.is_empty() { String::new() } else { format!(" /Annots [{links}]") };
        let n = d.add(format!("<< /Type /Page /Parent {PAGES} 0 R /MediaBox [0 0 {} {}] /Resources {RESOURCES} 0 R /Contents {content} 0 R{links} >>", real(w), real(h)));
        made.push((n, format!("{n} 0 R")));
    }
    debug_assert!(made.first().is_none_or(|m| m.0 == first));
    let mut fonts = String::new();
    for (n, glyphs) in letters.fonts.iter().enumerate() {
        let procs: Vec<String> = glyphs.iter().enumerate().map(|(i, g)| format!("/g{i} {} 0 R", d.stream("", g.0.as_bytes()))).collect();
        let names: String = (0..glyphs.len()).map(|i| format!("/g{i} ")).collect();
        let widths: Vec<String> = glyphs.iter().map(|g| real(g.1)).collect();
        let mut map = String::from("/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CMapName /T def\n/CMapType 2 def\n1 begincodespacerange\n<00> <FF>\nendcodespacerange\n");
        let with: Vec<(usize, &String)> = glyphs.iter().enumerate().map(|(i, g)| (i, &g.2)).filter(|g| !g.1.is_empty()).collect();
        for part in with.chunks(100) {
            let _ = writeln!(map, "{} beginbfchar", part.len());
            for (i, s) in part {
                let _ = writeln!(map, "<{i:02X}> <{}>", in_hex(s));
            }
            map += "endbfchar\n";
        }
        map += "endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n";
        let map = d.stream("", map.as_bytes());
        let font = d.add(format!(
            "<< /Type /Font /Subtype /Type3 /FontBBox [0 0 0 0] /FontMatrix [0.001 0 0 0.001 0 0] /CharProcs << {} >> /Encoding << /Type /Encoding /Differences [0 {names}] >> /FirstChar 0 /LastChar {} /Widths [{}] /Resources << >> /ToUnicode {map} 0 R >>",
            procs.join(" "),
            glyphs.len() - 1,
            widths.join(" ")
        ));
        fonts += &format!("/F{n} {font} 0 R ");
    }
    // the chapters lead to each other, up, down and to the side
    let mut more = String::new();
    if !chapters.is_empty() {
        let root = d.objects.len() + 1;
        let number = |i: usize| root + 1 + i;
        // what each is in, and what's in it. The last one has those at the top
        let mut parents: Vec<Option<usize>> = vec![];
        let mut inside: Vec<Vec<usize>> = vec![vec![]; chapters.len() + 1];
        let mut open: Vec<usize> = vec![];
        for (i, c) in chapters.iter().enumerate() {
            while open.last().is_some_and(|o| chapters[*o].3 >= c.3) {
                open.pop();
            }
            parents.push(open.last().copied());
            inside[open.last().copied().unwrap_or(chapters.len())].push(i);
            open.push(i);
        }
        let mut beside = vec![(None, None); chapters.len()];
        for l in &inside {
            for (n, i) in l.iter().enumerate() {
                beside[*i] = (n.checked_sub(1).map(|n| l[n]), l.get(n + 1).copied());
            }
        }
        let ends = |l: &[usize]| match (l.first(), l.last()) {
            (Some(a), Some(b)) => format!("/First {} 0 R /Last {} 0 R /Count -{}", number(*a), number(*b), l.len()),
            _ => String::new(),
        };
        d.add(format!("<< /Type /Outlines {} >>", ends(&inside[chapters.len()]).replace("/Count -", "/Count ")));
        for (i, (name, leaf, y, _)) in chapters.iter().enumerate() {
            let mut s = format!("<< /Title <FEFF{}> /Parent {} 0 R /Dest [{} 0 R /XYZ 0 {} null] {}", in_hex(name), parents[i].map_or(root, number), made[*leaf].0, real(h - y), ends(&inside[i]));
            for (word, to) in [("Prev", beside[i].0), ("Next", beside[i].1)] {
                if let Some(n) = to {
                    s += &format!(" /{word} {} 0 R", number(n));
                }
            }
            d.add(s + " >>");
        }
        more = format!(" /Outlines {root} 0 R /PageMode /UseOutlines");
    }
    let made: Vec<String> = made.into_iter().map(|m| m.1).collect();
    d.finish(&made, title, &fonts, &more)
}

fn url_code(c: char) -> Vec<char> {
    let mut b = [0; 4];
    c.encode_utf8(&mut b).bytes().flat_map(|b| format!("%{b:02X}").chars().collect::<Vec<_>>()).collect()
}

/// A PDF with pages of a size, or as large as what's on them.
pub fn pdf(pages: &[Page], title: &str, size: Option<(f64, f64)>, background: bool, cx: &Context) -> Vec<u8> {
    let mut d = Doc { cx, objects: vec![vec![]; INFO], images: HashMap::new(), forms: vec![], alphas: BTreeSet::new() };
    let background = background.then(|| color::resolve(cx.canvas, cx.dark));
    let made: Vec<String> = pages.iter().map(|p| format!("{} 0 R", d.page(p, size, background))).collect();
    d.finish(&made, title, "", "")
}

impl Doc<'_> {
    /// Puts all of it in a file.
    fn finish(mut self, made: &[String], title: &str, fonts: &str, more: &str) -> Vec<u8> {
        let d = &mut self;
        d.objects[CATALOG - 1] = format!("<< /Type /Catalog /Pages {PAGES} 0 R{more} >>").into();
        d.objects[PAGES - 1] = format!("<< /Type /Pages /Count {} /Kids [{}] >>", made.len(), made.join(" ")).into();
        let used = d.images.values().flatten().chain(&d.forms);
        let used: String = used.map(|i| format!("/X{i} {i} 0 R ")).collect();
        let alphas = d.alphas.iter().map(|a| {
            let v = real(*a as f64 / 255.0);
            format!("/G{a} << /ca {v} /CA {v} >> ")
        });
        // round ends and corners, for all lines
        let fonts = if fonts.is_empty() { String::new() } else { format!(" /Font << {fonts}>>") };
        let resources = format!("<< /XObject << {used}>> /ExtGState << {}/R << /LC 1 /LJ 1 >> >>{fonts} >>", alphas.collect::<String>());
        d.objects[RESOURCES - 1] = resources.into();
        let title: String = title.encode_utf16().map(|c| format!("{c:04X}")).collect();
        d.objects[INFO - 1] = format!("<< /Title <FEFF{title}> /Producer ({}) >>", crate::identity::NAME).into();

        let mut out = b"%PDF-1.5\n%\xe2\xe3\xcf\xd3\n".to_vec();
        let mut places = vec![];
        for (i, o) in d.objects.iter().enumerate() {
            places.push(out.len());
            let _ = writeln!(out, "{} 0 obj", i + 1);
            out.extend(o);
            out.extend(b"\nendobj\n");
        }
        let table = out.len();
        let _ = write!(out, "xref\n0 {}\n0000000000 65535 f \n", places.len() + 1);
        for p in &places {
            let _ = writeln!(out, "{p:010} 00000 n ");
        }
        let count = places.len() + 1;
        let _ = write!(out, "trailer\n<< /Size {count} /Root {CATALOG} 0 R /Info {INFO} 0 R >>\nstartxref\n{table}\n%%EOF\n");
        out
    }
}
