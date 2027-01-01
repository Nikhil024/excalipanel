//! Structurizr's DSL. Read are the model with groups, tags and deployment, and those views that have a like here.
//!
//! Scripts, plugins and documentation in it are passed over. `!include` reads files of the same folder, and never an address.

use super::super::c4_mermaid::{Rel, Thing, View};
use super::super::hand::{Shelf, beside};
use super::super::{Level, ObjectKind, plain_name};
use super::{MOST_FILES, MOST_IN_ALL, Making, store_technology, store_word};
use std::collections::{BTreeMap, HashMap, HashSet};

const MOST_LINES: usize = 200_000;
/// How deep files can include others.
const DEEP: usize = 30;
/// How deep things can be in each other.
const INSIDE: usize = 60;

/// One line, in words. A text in quotes is one of them.
#[derive(Clone, Debug)]
struct Line {
    words: Vec<String>,
    /// Whether something begins after it that ends with a `}`.
    opens: bool,
    file: usize,
    line: usize,
}

struct Files<'a> {
    shelf: &'a dyn Shelf,
    names: Vec<String>,
    size: usize,
    constants: HashMap<String, String>,
}

/// The words of a line. Gives nothing for a line that says nothing.
fn words(s: &str) -> Vec<String> {
    let (mut out, mut now, mut quote, mut any) = (vec![], String::new(), false, false);
    let mut c = s.chars().peekable();
    while let Some(x) = c.next() {
        match x {
            '\\' if quote && c.peek() == Some(&'"') => now.extend(c.next()),
            '\\' if quote && c.peek() == Some(&'n') => {
                c.next();
                now.push('\n');
            }
            '"' => {
                quote = !quote;
                any = true;
            }
            x if x.is_whitespace() && !quote => {
                if any || !now.is_empty() {
                    out.push(std::mem::take(&mut now));
                }
                any = false;
            }
            x => now.push(x),
        }
    }
    if any || !now.is_empty() {
        out.push(now);
    }
    out
}

impl Files<'_> {
    fn filled(&self, s: &str) -> String {
        if !s.contains("${") {
            return s.into();
        }
        let (mut out, mut rest) = (String::new(), s);
        while let Some((before, after)) = rest.split_once("${") {
            out += before;
            match after.split_once('}').and_then(|(k, r)| Some((self.constants.get(k)?, r))) {
                Some((v, r)) if out.len() + v.len() < 200_000 => {
                    out += v;
                    rest = r;
                }
                _ => {
                    out += "${";
                    rest = after;
                }
            }
        }
        out + rest
    }

    /// The lines of a file, with those of the files that it includes in their place.
    fn lines(&mut self, m: &mut Making, path: &str, text: &str, deep: usize, out: &mut Vec<Line>) {
        let file = self.names.len();
        self.names.push(path.into());
        let mut inside = false;
        let mut block: Option<(usize, String, String)> = None;
        let mut whole = String::new();
        let mut from = 0;
        for (i, raw) in text.trim_start_matches('\u{feff}').lines().enumerate() {
            let n = i + 1;
            if out.len() > MOST_LINES {
                return m.wrong(path, n, format!("It has more than {MOST_LINES} lines."));
            }
            // a text of several lines
            if let Some((at, head, body)) = &mut block {
                if let Some((last, rest)) = raw.split_once("\"\"\"") {
                    *body += last;
                    let mut w = words(head);
                    w.push(body.trim().into());
                    let mut tail = words(rest);
                    let opens = tail.last().is_some_and(|t| t == "{");
                    if opens {
                        tail.pop();
                    }
                    w.extend(tail);
                    out.push(Line { words: w, opens, file, line: *at });
                    block = None;
                } else {
                    *body += raw.trim();
                    body.push('\n');
                }
                continue;
            }
            let mut l = raw.trim();
            if inside {
                match l.split_once("*/") {
                    Some((_, r)) => {
                        inside = false;
                        l = r.trim();
                    }
                    None => continue,
                }
            }
            if l.starts_with("/*") {
                match l.split_once("*/") {
                    Some((_, r)) => l = r.trim(),
                    None => {
                        inside = true;
                        continue;
                    }
                }
            }
            if whole.is_empty() {
                if l.is_empty() || l.starts_with("//") || l.starts_with('#') {
                    continue;
                }
                from = n;
            }
            if let Some(more) = l.strip_suffix('\\') {
                whole += more;
                whole.push(' ');
                if whole.len() > 200_000 {
                    return m.wrong(path, n, "This line is too long.");
                }
                continue;
            }
            let said = std::mem::take(&mut whole) + l;
            let text = self.filled(&said);
            // what's put in for constants counts too, as a few lines can become a lot
            self.size += text.len().saturating_sub(said.len());
            if self.size > MOST_IN_ALL {
                return m.wrong(path, n, format!("With its constants written out it's larger than {} MB.", MOST_IN_ALL >> 20));
            }
            if let Some((head, rest)) = text.split_once("\"\"\"")
                && !rest.contains("\"\"\"")
            {
                block = Some((from, head.to_string(), if rest.trim().is_empty() { String::new() } else { format!("{}\n", rest.trim()) }));
                continue;
            }
            let mut w = words(&text.replace("\"\"\"", "\""));
            let opens = w.last().is_some_and(|x| x == "{") && text.ends_with('{');
            if opens {
                w.pop();
            }
            match w.first().map(|x| x.to_lowercase()).as_deref() {
                Some("!const" | "!constant" | "!var") if w.len() > 2 => {
                    let v = w[2..].join(" ");
                    self.constants.insert(w[1].clone(), v);
                }
                Some("!include") if w.len() > 1 => self.include(m, path, &w[1], (from, deep), out),
                _ => out.push(Line { words: w, opens, file, line: from }),
            }
        }
        if let Some((at, ..)) = block {
            m.wrong(path, at, "The text that begins here never ends.");
        }
    }

    fn include(&mut self, m: &mut Making, by: &str, what: &str, (line, deep): (usize, usize), out: &mut Vec<Line>) {
        if what.contains("://") {
            return m.note(by, line, format!("“{what}” isn't fetched: addresses never are. Save it beside this file, and include that."));
        }
        let Some(path) = beside(by, what) else { return m.wrong(by, line, format!("“{what}” isn't in this folder, so it isn't read.")) };
        if deep >= DEEP || self.names.len() >= MOST_FILES {
            return m.wrong(by, line, "Too many files include others.");
        }
        let mut all = vec![path.clone()];
        if self.shelf.text(&path).is_err() {
            // a folder is all that's in it
            all = self.shelf.names().into_iter().filter(|n| n.strip_prefix(path.as_str()).is_some_and(|r| r.starts_with('/') && n.ends_with(".dsl"))).collect();
            all.sort();
        }
        if all.is_empty() {
            return m.wrong(by, line, format!("“{what}” isn't there. Give it along, in a folder or a ZIP with this file."));
        }
        for p in all {
            let Ok(t) = self.shelf.text(&p) else { continue };
            self.size += t.len();
            if self.size > MOST_IN_ALL {
                return m.wrong(by, line, format!("All files together are larger than {} MB.", MOST_IN_ALL >> 20));
            }
            self.lines(m, &p, &t, deep + 1, out);
        }
    }
}

/// What's open while going through the lines.
#[derive(Clone, Debug, PartialEq)]
enum In {
    /// Only what's in it counts, such as `workspace` and `model`.
    Plain,
    Archetypes,
    Archetype(String),
    /// An object by its id.
    Thing(String),
    /// Something with an id that isn't one here, such as a view.
    Relation(usize),
    Environment(String),
    Views,
    View(usize),
    Properties,
    /// How things look, by the word for them: a tag.
    Styles,
    Style(String),
    /// All in it is passed over.
    Left,
}

#[derive(Clone, Debug, Default)]
struct Archetype {
    base: String,
    description: String,
    technology: String,
    tags: Vec<String>,
}

#[derive(Debug, Default)]
struct Wanted {
    kind: String,
    scope: String,
    environment: String,
    title: String,
    include: Vec<(Vec<String>, usize)>,
    exclude: Vec<(Vec<String>, usize)>,
    steps: Vec<(String, String, String)>,
    file: usize,
}

struct Reader<'m> {
    m: &'m mut Making,
    names: Vec<String>,
    /// What an identifier stands for.
    known: HashMap<String, String>,
    /// The longest identifier of each thing, and what the ends of these stand for if only one ends like that.
    paths: HashMap<String, String>,
    ends: HashMap<String, Option<String>>,
    hierarchical: bool,
    archetypes: HashMap<String, Archetype>,
    open: Vec<In>,
    count: HashMap<(String, String), usize>,
    /// Connections that name something that may only come later: with what they're in.
    later: Vec<(Line, Option<String>, Option<String>)>,
    views: Vec<Wanted>,
    /// How a tag is drawn, if it says anything about what has it.
    shapes: HashMap<String, String>,
    /// What each instance is of, once that's known, and how many of it are on a node.
    instances: Vec<(String, String, Line)>,
    runs: HashMap<(String, String), usize>,
}

/// Tags that everything has, which say nothing.
const USUAL: [&str; 11] =
    ["element", "person", "software system", "container", "component", "relationship", "deployment node", "infrastructure node", "container instance", "software system instance", "asynchronous"];

pub fn read(m: &mut Making, main: &str, shelf: &dyn Shelf) {
    let text = match shelf.text(main) {
        Ok(t) => t,
        Err(e) => return m.wrong(main, 1, format!("It can't be read: {e}.")),
    };
    let mut f = Files { shelf, names: vec![], size: text.len(), constants: HashMap::new() };
    let mut lines = vec![];
    f.lines(m, main, &text, 0, &mut lines);
    // what it extends comes first
    let extends = lines.iter().find(|l| l.words.first().is_some_and(|w| w == "workspace") && l.words.get(1).is_some_and(|w| w == "extends")).cloned();
    if let Some(l) = extends {
        let what = l.words.get(2).cloned().unwrap_or_default();
        if what.contains("://") {
            m.wrong(main, l.line, format!("It extends “{what}”, which isn't fetched: addresses never are. Save that beside this file, and name it here."));
        } else {
            let mut before = vec![];
            f.include(m, main, &what, (l.line, 1), &mut before);
            lines = [before, lines].concat();
        }
    }
    let mut r = Reader {
        m, names: f.names, known: HashMap::new(), paths: HashMap::new(), ends: HashMap::new(), hierarchical: false, archetypes: HashMap::new(), open: vec![], count: HashMap::new(), later: vec![], views: vec![], shapes: HashMap::new(),
        instances: vec![], runs: HashMap::new(),
    };
    r.hierarchical = lines.iter().any(|l| matches!(&l.words[..], [a, b, ..] if a.eq_ignore_ascii_case("!identifiers") && b.eq_ignore_ascii_case("hierarchical")));
    for l in &lines {
        r.line(l);
        if r.m.out.issues.len() >= 100 {
            return;
        }
    }
    if !r.open.is_empty()
        && let Some(l) = lines.last()
    {
        let n = r.open.len();
        let (file, line) = (r.names[l.file].clone(), l.line);
        r.m.wrong(&file, line, format!("{n} of the braces that were opened aren't closed."));
    }
    r.connect();
    r.kinds();
    r.look();
}

/// A name as an id, where nobody gave one.
fn slug(s: &str) -> String {
    plain_name(s).replace(['/', ' '], "-")
}

fn is_arrow(w: &str) -> bool {
    w == "->" || w.starts_with("--") && w.ends_with("->")
}

fn tags_of(l: &[String]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for t in l.iter().flat_map(|t| t.split(',')).map(|t| t.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|t| !t.is_empty()) {
        if !out.iter().any(|o| plain_name(o) == plain_name(&t)) {
            out.push(t);
        }
    }
    out
}

impl Reader<'_> {
    fn file(&self, l: &Line) -> String {
        self.names.get(l.file).cloned().unwrap_or_default()
    }

    fn note(&mut self, l: &Line, s: impl Into<String>) {
        let f = self.file(l);
        self.m.note(&f, l.line, s);
    }

    fn wrong(&mut self, l: &Line, s: impl Into<String>) {
        let f = self.file(l);
        self.m.wrong(&f, l.line, s);
    }

    /// The most inner object that's open.
    fn within(&self) -> Option<String> {
        self.open.iter().rev().find_map(|i| if let In::Thing(t) = i { Some(t.clone()) } else { None })
    }

    /// The group that something here is right in.
    fn group_now(&self) -> Option<String> {
        let last = self.open.iter().rev().find_map(|i| if let In::Thing(t) = i { Some(t) } else { None })?;
        self.m.things.get(last).is_some_and(|t| t.kind == ObjectKind::Group).then(|| last.clone())
    }

    fn environment(&self) -> Option<String> {
        self.open.iter().rev().find_map(|i| if let In::Environment(e) = i { Some(e.clone()) } else { None })
    }

    /// What an identifier is of. What's in something can be named from there without that.
    fn find(&self, s: &str, near: Option<&str>) -> Option<String> {
        let s = s.to_lowercase();
        let mut at = near.map(str::to_string);
        for _ in 0..100 {
            let Some(id) = at else { break };
            if let Some(k) = self.known.get(&format!("{}.{s}", self.path(&id))) {
                return Some(k.clone());
            }
            at = self.m.things.get(&id).and_then(|t| t.parent.clone());
        }
        // or the only one of that name, though it should say what it's in
        self.known.get(&s).cloned().or_else(|| self.ends.get(&s).filter(|_| self.hierarchical).cloned().flatten())
    }

    /// The identifiers of something and what it's in.
    fn path(&self, id: &str) -> String {
        self.paths.get(id).cloned().unwrap_or_default()
    }

    fn know(&mut self, own: String, id: &str) {
        let deep = |k: &str| k.matches('.').count();
        let was = self.known.insert(own.clone(), id.into());
        if let Some(w) = &was
            && self.paths.get(w) == Some(&own)
        {
            self.paths.remove(w);
        }
        for (i, _) in own.match_indices('.') {
            let e = self.ends.entry(own[i + 1..].into());
            e.and_modify(|e| *e = Some(id.to_string()).filter(|_| was.is_some() && e.is_some())).or_insert_with(|| Some(id.into()));
        }
        if self.paths.get(id).is_none_or(|p| (deep(p), p) < (deep(&own), &own)) {
            self.paths.insert(id.into(), own);
        }
    }

    fn line(&mut self, l: &Line) {
        let mut w = &l.words[..];
        if w.first().is_some_and(|x| x == "}") {
            if self.open.pop().is_none() {
                self.wrong(l, "There's a `}` too many.");
            }
            return;
        }
        let top = self.open.last().cloned().unwrap_or(In::Plain);
        let before = self.open.len();
        if before == INSIDE && l.opens {
            self.wrong(l, "It's nested too deep.");
        }
        if before >= INSIDE {
            return self.open.extend(l.opens.then_some(In::Left));
        }
        // an identifier in front of it
        let mut own = None;
        if w.len() > 2 && w[1] == "=" {
            own = Some(w[0].clone());
            w = &w[2..];
        } else if let Some((a, b)) = w.first().and_then(|x| x.split_once('=')).filter(|(a, b)| !a.is_empty() && !b.is_empty() && !a.contains('"')) {
            // written without spaces
            let more: Vec<String> = std::iter::once(b.to_string()).chain(w[1..].iter().cloned()).collect();
            let l = Line { words: [vec![a.to_string(), "=".into()], more].concat(), ..l.clone() };
            return self.line(&l);
        }
        let first = w.first().map(|x| x.to_lowercase()).unwrap_or_default();
        match top {
            In::Left | In::Properties => {}
            In::Styles => {
                if first == "element" {
                    self.open.push(In::Style(w.get(1).map(|t| plain_name(t)).unwrap_or_default()));
                }
            }
            In::Style(tag) => {
                if first == "shape" && let Some(s) = w.get(1) {
                    self.shapes.insert(tag, s.to_lowercase());
                }
            }
            In::Archetypes => {
                if let (Some(name), Some(_)) = (own, w.first()) {
                    let base = self.archetypes.get(&first).cloned().unwrap_or_else(|| Archetype { base: first.clone(), ..Default::default() });
                    self.archetypes.insert(name.to_lowercase(), base);
                    self.open.push(In::Archetype(name.to_lowercase()));
                }
            }
            In::Archetype(name) => {
                if let Some(a) = self.archetypes.get_mut(&name) {
                    match first.as_str() {
                        "technology" => a.technology = w.get(1).cloned().unwrap_or_default(),
                        "description" => a.description = w.get(1).cloned().unwrap_or_default(),
                        "tag" | "tags" => a.tags.extend(tags_of(&w[1..])),
                        _ => {}
                    }
                }
            }
            In::Views => self.view(l, &first, w),
            In::View(i) => self.in_view(l, i, &first, w),
            In::Relation(i) => match first.as_str() {
                "description" => self.m.relations[i].name = w.get(1).cloned().unwrap_or_default(),
                "technology" => self.m.relations[i].technology = w.get(1).cloned().unwrap_or_default(),
                "tags" | "tag" => {
                    let t = tags_of(&w[1..]);
                    self.m.relations[i].tags.extend(t);
                }
                "url" => self.m.relations[i].links.push((String::new(), w.get(1).cloned().unwrap_or_default())),
                "properties" | "perspectives" => {
                    self.note(l, format!("`{first}` aren't taken over, as there's no place for them here."));
                    self.open.push(In::Properties);
                }
                _ => {}
            },
            In::Plain | In::Thing(_) | In::Environment(_) => self.model(l, own, &first, w),
        }
        // each brace is closed again, whatever it was for
        if l.opens && self.open.len() == before {
            self.open.push(if w.is_empty() || matches!(first.as_str(), "workspace" | "model") { In::Plain } else { In::Left });
        } else if !l.opens && self.open.len() > before {
            self.open.truncate(before);
        }
    }

    fn model(&mut self, l: &Line, own: Option<String>, first: &str, w: &[String]) {
        let within = self.within();
        // a connection, from what it's in if it says nothing else
        if w.iter().position(|x| is_arrow(x)).is_some_and(|i| i < 2) {
            let line = Line { words: w.to_vec(), ..l.clone() };
            self.later.push((line, within, own));
            if l.opens {
                // what's said in the braces comes before it's known what it's between
                self.m.relations.push(Rel { line: l.line, file: self.file(l), ..Default::default() });
                let i = self.m.relations.len() - 1;
                if let Some(x) = self.later.last_mut() {
                    x.0.words.push(format!("\u{1}{i}"));
                }
                self.open.push(In::Relation(i));
            }
            return;
        }
        let a = self.archetypes.get(first).cloned();
        let word = a.as_ref().map_or(first.to_string(), |a| a.base.clone());
        let a = a.unwrap_or_default();
        let get = |i: usize| w.get(i).cloned().unwrap_or_default();
        let or = |s: String, o: &str| if s.is_empty() { o.to_string() } else { s };
        match word.as_str() {
            "workspace" | "model" => {}
            "archetypes" => self.open.push(In::Archetypes),
            "views" => self.open.push(In::Views),
            "configuration" => self.open.push(In::Left),
            "!identifiers" | "!impliedrelationships" | "name" if within.is_none() => {}
            "!docs" | "!adrs" | "!decisions" => self.note(l, format!("`{first}` isn't read. Documentation and decisions are written in the app.")),
            "!script" | "!plugin" | "!components" => {
                self.note(l, format!("`{first}` isn't run. Nothing in the file ever is, so what it would add is missing."));
                if l.opens {
                    self.open.push(In::Left);
                }
            }
            "!element" | "!ref" | "!extend" | "!relationship" => match self.find(&get(1), within.as_deref()) {
                Some(id) => self.open.push(In::Thing(id)),
                None => {
                    self.note(l, format!("“{}” isn't known, so what's said of it isn't read.", get(1)));
                    self.open.push(In::Left);
                }
            },
            "!elements" | "!relationships" => {
                self.note(l, format!("`{first}` picks things by an expression, which isn't read."));
                self.open.push(In::Left);
            }
            "group" | "enterprise" => {
                if self.environment().is_some() {
                    // nodes have no groups here
                    self.note(l, format!("The group “{}” isn't taken over, as what runs somewhere has no groups here. What's in it is.", get(1)));
                    self.open.push(In::Plain);
                    return;
                }
                let around = self.group_now();
                let id = format!("{}/{}", around.as_deref().unwrap_or("group"), slug(&get(1)));
                let t = Thing { name: get(1), kind: ObjectKind::Group, group_parent: around, line: l.line, file: self.file(l), ..Default::default() };
                if !self.m.things.contains_key(&id) {
                    self.m.put(&id, t);
                }
                self.open.push(In::Thing(id));
            }
            "person" | "softwaresystem" | "container" | "component" => {
                let kind = match word.as_str() {
                    "person" => ObjectKind::Actor,
                    "softwaresystem" => ObjectKind::System,
                    "container" => ObjectKind::App,
                    _ => ObjectKind::Component,
                };
                // containers and components have a technology before their tags
                let (technology, tags) = if kind.depth() > 0 { (get(3), &w[4.min(w.len())..]) } else { (String::new(), &w[3.min(w.len())..]) };
                let parent = self.open.iter().rev().find_map(|i| match i {
                    In::Thing(t) if self.m.things.get(t).is_some_and(|t| t.kind != ObjectKind::Group) => Some(t.clone()),
                    _ => None,
                });
                if kind.depth() > 0 && parent.as_ref().and_then(|p| self.m.things.get(p)).is_none_or(|p| p.kind.depth() + 1 != kind.depth()) {
                    return self.wrong(l, format!("“{}” has to be in a {}.", get(1), if kind == ObjectKind::App { "softwareSystem" } else { "container" }));
                }
                let t = Thing {
                    name: get(1).split_whitespace().collect::<Vec<_>>().join(" "), kind, parent, text: or(get(2), &a.description), technology: or(technology, &a.technology), tags: [a.tags.clone(), tags_of(tags)].concat(),
                    groups: self.group_now().into_iter().collect(), line: l.line, file: self.file(l), ..Default::default()
                };
                self.thing(l, own, t);
            }
            "element" => {
                self.note(l, format!("“{}” is an element of a kind of its own, which isn't one here.", get(1)));
                self.open.push(In::Left);
            }
            "deploymentenvironment" => self.open.push(In::Environment(get(1))),
            "deploymentgroup" => {}
            "deploymentnode" | "infrastructurenode" => {
                let Some(environment) = self.environment() else { return self.wrong(l, "A node has to be in a deploymentEnvironment.") };
                let kind = if word == "deploymentnode" { ObjectKind::Node } else { ObjectKind::Infrastructure };
                let parent = within.filter(|p| self.m.things.get(p).is_some_and(|p| p.kind == ObjectKind::Node));
                let count = if kind == ObjectKind::Node { how_many(&get(5)) } else { None };
                let t = Thing {
                    name: get(1).split_whitespace().collect::<Vec<_>>().join(" "), kind, parent, text: or(get(2), &a.description), technology: or(get(3), &a.technology), tags: [a.tags.clone(), tags_of(&w[4.min(w.len())..5.min(w.len())])].concat(),
                    environment: Some(environment), count, line: l.line, file: self.file(l), ..Default::default()
                };
                self.thing(l, own, t);
            }
            "softwaresysteminstance" | "containerinstance" | "instanceof" => {
                let (Some(environment), Some(node)) = (self.environment(), within.filter(|p| self.m.things.get(p).is_some_and(|p| p.kind == ObjectKind::Node))) else {
                    return self.wrong(l, "An instance has to be on a deploymentNode.");
                };
                let n = self.runs.entry((node.clone(), get(1).to_lowercase())).or_default();
                *n += 1;
                let id = format!("{node}/{}{}", get(1).to_lowercase(), if *n > 1 { format!(" {n}") } else { String::new() });
                self.instances.push((id.clone(), get(1), l.clone()));
                if let Some(o) = own {
                    self.name(&o, &id);
                }
                self.m.put(&id, Thing { name: get(1), kind: ObjectKind::Instance, parent: Some(node), environment: Some(environment), line: l.line, file: self.file(l), ..Default::default() });
                self.open.push(In::Thing(id));
            }
            // what's said of the thing that it's in
            "description" | "technology" | "tags" | "tag" | "url" | "instances" | "name" | "healthcheck" | "properties" | "perspectives" => {
                if matches!(first, "properties" | "perspectives" | "healthcheck") {
                    self.note(l, format!("`{first}` aren't taken over, as there's no place for them here."));
                    self.open.push(In::Properties);
                    return;
                }
                let Some(t) = within.and_then(|i| self.m.things.get_mut(&i)) else { return };
                match first {
                    "description" => t.text = get(1),
                    "technology" => t.technology = get(1),
                    "tags" | "tag" => t.tags.extend(tags_of(&w[1..])),
                    "url" => t.links.push((String::new(), get(1))),
                    "instances" => t.count = how_many(&get(1)),
                    _ => t.name = get(1),
                }
            }
            "" => {}
            w => self.note(l, format!("“{w}” isn't a word that's known, so it isn't read.")),
        }
    }

    /// Notes what an identifier stands for.
    fn name(&mut self, own: &str, id: &str) {
        let own = own.to_lowercase();
        if self.hierarchical {
            let up = self.m.things.get(id).and_then(|t| t.parent.clone()).or_else(|| self.within());
            let up = up.map(|p| self.path(&p)).filter(|p| !p.is_empty());
            self.know(up.map_or(own.clone(), |u| format!("{u}.{own}")), id);
        } else {
            self.know(own, id);
        }
    }

    fn thing(&mut self, l: &Line, own: Option<String>, t: Thing) {
        if t.name.is_empty() {
            return self.wrong(l, "It has no name.");
        }
        let up = t.parent.clone().or_else(|| t.environment.as_ref().map(|e| format!("environment {}", slug(e))));
        let own_id = own.as_ref().map(|o| o.to_lowercase());
        // the same id each time, so that it's found again: what it's called in the file, or else its name
        let id = match (&own_id, &up) {
            (Some(o), Some(u)) if self.hierarchical || t.kind.is_deployed() => format!("{u}.{o}"),
            (Some(o), _) => o.clone(),
            (None, Some(u)) => format!("{u}/{}", slug(&t.name)),
            (None, None) => slug(&t.name),
        };
        if self.m.things.contains_key(&id) {
            let was = self.m.things[&id].line;
            return self.wrong(l, format!("“{}” is in line {was} already.", own.unwrap_or(t.name)));
        }
        self.m.put(&id, t);
        if let Some(o) = own {
            self.name(&o, &id);
        }
        self.open.push(In::Thing(id));
    }

    /// Connections, once all that they can be between is there.
    fn connect(&mut self) {
        for (id, of, l) in std::mem::take(&mut self.instances) {
            match self.find(&of, None) {
                Some(o) if self.m.things.get(&o).is_some_and(|o| o.kind.runs()) => {
                    let name = self.m.things[&o].name.clone();
                    if let Some(t) = self.m.things.get_mut(&id) {
                        (t.of, t.name) = (Some(o), name);
                    }
                }
                _ => self.wrong(&l, format!("There's nothing called “{of}” that could run there.")),
            }
        }
        // those that had braces have a place already
        let held: Vec<Rel> = std::mem::take(&mut self.m.relations);
        for (l, within, own) in std::mem::take(&mut self.later) {
            let mut w = l.words.clone();
            let inside = w.last().and_then(|x| x.strip_prefix('\u{1}')).and_then(|x| x.parse::<usize>().ok());
            if inside.is_some() {
                w.pop();
            }
            let Some(at) = w.iter().position(|x| is_arrow(x)) else { continue };
            let a = self.archetypes.get(w[at].trim_start_matches('-').trim_end_matches("->")).cloned().unwrap_or_default();
            let from = if at == 0 || w[0].eq_ignore_ascii_case("this") { within.clone() } else { self.find(&w[0], within.as_deref()) };
            let said = w.get(at + 1).cloned().unwrap_or_default();
            let to = if said.eq_ignore_ascii_case("this") { within.clone() } else { self.find(&said, within.as_deref()) };
            let (Some(from), Some(to)) = (from.clone(), to.clone()) else {
                let what = if from.is_none() { w[0].clone() } else { said };
                self.wrong(&l, format!("There's nothing called “{what}”."));
                continue;
            };
            let kind = |id: &str| self.m.things.get(id).map(|t| t.kind).unwrap_or_default();
            if kind(&from) == ObjectKind::Group || kind(&to) == ObjectKind::Group || kind(&from) == ObjectKind::Instance && kind(&to) == ObjectKind::Instance {
                self.note(&l, format!("“{}” isn't taken over: between groups, and between two things as they run, there are no connections here.", w.join(" ")));
                continue;
            }
            let get = |i: usize| w.get(at + 1 + i).cloned().unwrap_or_default();
            let more = inside.and_then(|i| held.get(i)).cloned().unwrap_or_default();
            let or = |a: String, b: String| if a.is_empty() { b } else { a };
            let r = Rel {
                from, to, name: or(more.name, or(get(1), a.description)), technology: or(more.technology, or(get(2), a.technology)), tags: [a.tags, tags_of(&w[(at + 4).min(w.len())..]), more.tags].concat(),
                links: more.links, line: l.line, file: self.file(&l), ..Default::default()
            };
            let known = own.clone().filter(|o| !self.known.contains_key(&o.to_lowercase())).map(|o| format!("connection {}", o.to_lowercase()));
            self.m.join(known, r, &mut self.count);
        }
    }

    /// What tags and technologies say about what something is.
    fn kinds(&mut self) {
        let shapes = std::mem::take(&mut self.shapes);
        for t in self.m.things.values_mut() {
            let look = t.tags.iter().rev().find_map(|t| shapes.get(&plain_name(t)).cloned()).unwrap_or_default();
            if t.kind == ObjectKind::App {
                let by = t.tags.iter().find_map(|t| store_word(t)).or_else(|| store_word(&look)).or_else(|| store_technology(&t.technology));
                if let Some(s) = by {
                    (t.kind, t.subtype) = (ObjectKind::Store, s);
                } else {
                    t.subtype = match look.as_str() {
                        "webbrowser" => Some(super::Subtype::WebApp),
                        s if s.starts_with("mobiledevice") => Some(super::Subtype::MobileApp),
                        _ => None,
                    };
                }
            }
            t.external |= t.tags.iter().any(|t| matches!(plain_name(t).as_str(), "external" | "external system" | "external person" | "existing system"));
            t.tags.retain(|t| !USUAL.contains(&plain_name(t).as_str()) && !matches!(plain_name(t).as_str(), "external" | "external system" | "external person"));
        }
        self.m.relations.iter_mut().for_each(|r| r.tags.retain(|t| !USUAL.contains(&plain_name(t).as_str())));
    }

    // ----------------------------------------------------------------------------- views

    fn view(&mut self, l: &Line, first: &str, w: &[String]) {
        let get = |i: usize| w.get(i).cloned().unwrap_or_default();
        // the key comes after what it's of, and both can be missing
        let v = match first {
            "systemlandscape" => Wanted { kind: "landscape".into(), title: get(2), ..Default::default() },
            "systemcontext" | "container" | "component" => Wanted { kind: first.into(), scope: get(1), title: get(3), ..Default::default() },
            "dynamic" => Wanted { kind: "dynamic".into(), scope: get(1), title: get(3), ..Default::default() },
            "deployment" => Wanted { kind: "deployment".into(), scope: get(1), environment: get(2), title: get(4), ..Default::default() },
            "styles" => return self.open.push(In::Styles),
            "theme" | "themes" | "branding" | "terminology" | "properties" | "!script" | "!plugin" => {
                if first.starts_with('!') { self.note(l, format!("`{first}` isn't run. Nothing in the file ever is.")) } else if first != "properties" { self.note(l, format!("`{first}` isn't taken over. How things look is up to the app.")) }
                if l.opens {
                    self.open.push(In::Left);
                }
                return;
            }
            "filtered" | "image" | "custom" => {
                self.note(l, format!("Views of the kind `{first}` aren't taken over. For filters, there's Filters on each diagram."));
                if l.opens {
                    self.open.push(In::Left);
                }
                return;
            }
            _ => return,
        };
        self.views.push(Wanted { file: l.file, include: vec![], ..v });
        self.open.push(In::View(self.views.len() - 1));
    }

    fn in_view(&mut self, l: &Line, i: usize, first: &str, w: &[String]) {
        match first {
            "title" => self.views[i].title = w.get(1).cloned().unwrap_or_default(),
            "description" => {
                if self.views[i].title.is_empty() {
                    self.views[i].title = w.get(1).cloned().unwrap_or_default();
                }
            }
            "include" => self.views[i].include.push((w[1..].to_vec(), l.line)),
            "exclude" => self.views[i].exclude.push((w[1..].to_vec(), l.line)),
            // `{` by itself is one of several that happen at once
            "" if l.opens => {
                self.note(l, "Steps that happen at once are told one after the other. Make them parallel in the flow.");
                self.open.push(In::View(i));
            }
            _ => {
                let w = if first.ends_with(':') && first[..first.len() - 1].bytes().all(|b| b.is_ascii_digit()) { &w[1..] } else { w };
                if self.views[i].kind == "dynamic" && w.len() > 2 && is_arrow(&w[1]) {
                    self.views[i].steps.push((w[0].clone(), w[2].clone(), w.get(3).cloned().unwrap_or_default()));
                }
            }
        }
    }

    /// Makes diagrams of the views.
    fn look(&mut self) {
        let views = std::mem::take(&mut self.views);
        // who has to do with whom
        let mut beside: BTreeMap<String, HashSet<String>> = BTreeMap::new();
        for r in &self.m.relations {
            beside.entry(r.from.clone()).or_default().insert(r.to.clone());
            beside.entry(r.to.clone()).or_default().insert(r.from.clone());
        }
        let lines: HashSet<(String, String)> = self.m.relations.iter().map(|r| (r.from.clone(), r.to.clone())).collect();
        let much = self.m.order.len() + self.m.relations.len();
        let top = |s: &Self, id: &str| -> String {
            let mut now = id.to_string();
            while let Some(p) = s.m.things.get(&now).and_then(|t| t.parent.clone()) {
                now = p;
            }
            now
        };
        for v in views {
            let line = Line { words: vec![], opens: false, file: v.file, line: v.include.first().map_or(1, |i| i.1) };
            let (file, at) = (self.file(&line), line.line);
            if !self.m.may_look(&file, at, much) {
                return;
            }
            let scope = if v.scope == "*" || v.scope.is_empty() { None } else {
                match self.find(&v.scope, None) {
                    Some(s) => Some(s),
                    None => {
                        self.note(&line, format!("A view is of “{}”, which isn't known. It isn't taken over.", v.scope));
                        continue;
                    }
                }
            };
            let kind_of = |s: &Self, id: &str| s.m.things.get(id).map(|t| t.kind).unwrap_or_default();
            let level = match v.kind.as_str() {
                "container" => Level::App,
                "component" => Level::Component,
                "deployment" => Level::Deployment,
                "dynamic" => match scope.as_ref().map(|s| kind_of(self, s)) {
                    Some(ObjectKind::System) => Level::App,
                    Some(_) => Level::Component,
                    None => Level::Context,
                },
                _ => Level::Context,
            };
            // people and systems next to something, or what's in the same system for a closer look
            let near = |s: &Self, id: &str| -> HashSet<String> {
                let own: HashSet<&String> = s.m.things.keys().filter(|t| *t == id || s.is_within(t, id)).collect();
                own.iter().filter_map(|o| beside.get(*o)).flatten().filter(|o| !own.contains(o)).map(|o| top(s, o)).collect()
            };
            let mut all: Vec<String> = vec![];
            if v.kind == "dynamic" {
                let mut steps = vec![];
                for (a, b, text) in &v.steps {
                    match (self.find(a, scope.as_deref()), self.find(b, scope.as_deref())) {
                        (Some(a), Some(b)) => {
                            all.extend([a.clone(), b.clone()]);
                            // against the way of the only connection it's an answer
                            let along = lines.contains(&(a.clone(), b.clone()));
                            let back = lines.contains(&(b.clone(), a.clone()));
                            steps.push((a, b, text.clone(), back && !along));
                        }
                        _ => self.note(&line, format!("A step from “{a}” to “{b}” isn't taken over, as one of them isn't known.")),
                    }
                }
                let on: HashSet<(String, String)> = steps.iter().map(|s| (s.0.clone(), s.1.clone())).collect();
                let connections = self.m.relations.iter().filter(|r| on.contains(&(r.from.clone(), r.to.clone())) || on.contains(&(r.to.clone(), r.from.clone()))).map(|r| r.id.clone()).collect();
                self.m.show(&file, at, View { title: v.title, level, scope, objects: unique(all), connections, environment: None, steps: Some(steps) });
                continue;
            }
            if v.kind == "deployment" {
                let own = |t: &Thing| t.environment.as_deref().is_some_and(|e| plain_name(e) == plain_name(&v.environment));
                let fits = |s: &Self, t: &Thing| match (&scope, &t.of) {
                    (Some(sc), Some(of)) => of == sc || s.is_within(of, sc),
                    _ => t.kind != ObjectKind::Instance || scope.is_none(),
                };
                let mut on: Vec<String> = self.m.order.iter().filter(|i| self.m.things.get(*i).is_some_and(|t| own(t) && fits(self, t))).cloned().collect();
                if scope.is_some() {
                    // nodes with nothing of it on them say nothing about it
                    let holds: HashSet<String> = on.iter().filter(|i| kind_of(self, i) == ObjectKind::Instance).flat_map(|i| self.above(i)).collect();
                    on.retain(|i| kind_of(self, i) != ObjectKind::Node || holds.contains(i));
                }
                if on.is_empty() {
                    self.note(&line, format!("A view shows “{}”, where nothing runs. It isn't taken over.", v.environment));
                    continue;
                }
                let title = if v.title.is_empty() { format!("{} ({})", scope.as_ref().and_then(|s| self.m.things.get(s)).map_or("All", |t| &t.name), v.environment) } else { v.title.clone() };
                let connections = self.m.relations.iter().map(|r| r.id.clone()).collect();
                self.m.show(&file, at, View { title, level, scope, objects: on, connections, environment: Some(v.environment.clone()), steps: None });
                continue;
            }
            let usual = |s: &Self| -> Vec<String> {
                let outer = |t: &Thing| matches!(t.kind, ObjectKind::Actor | ObjectKind::System);
                match &scope {
                    None => s.m.order.iter().filter(|i| s.m.things.get(*i).is_some_and(outer)).cloned().collect(),
                    Some(sc) if level == Level::Context => std::iter::once(sc.clone()).chain(near(s, sc)).collect(),
                    Some(sc) => {
                        let own: Vec<String> = s.m.order.iter().filter(|i| s.m.things.get(*i).is_some_and(|t| t.parent.as_ref() == Some(sc))).cloned().collect();
                        let mut out = own.clone();
                        for o in s.m.order.iter().filter(|i| *i == sc || s.is_within(i, sc)) {
                            for n in beside.get(o).into_iter().flatten().filter(|n| *n != sc && !s.is_within(n, sc)) {
                                // for components those beside its app are apps, and all others are people and systems
                                let up = s.above(n);
                                let sister = if level == Level::Component { up.iter().chain([n]).find(|u| s.m.things.get(*u).is_some_and(|t| t.parent.is_some() && t.parent == s.m.things.get(sc).and_then(|t| t.parent.clone()))) } else { None };
                                out.push(sister.cloned().unwrap_or_else(|| top(s, n)));
                            }
                        }
                        out
                    }
                }
            };
            let mut unknown = vec![];
            // the same twice says no more than once
            let mut said: HashSet<&str> = HashSet::new();
            for (w, n) in &v.include {
                let text = w.join(" ");
                if text.contains("->") && !self.m.may_look(&file, *n, much) {
                    return;
                }
                if w.len() == 3 && is_arrow(&w[1]) || text.contains("->") {
                    // what's around something
                    let mid = text.trim().trim_start_matches("->").trim_end_matches("->").trim().to_string();
                    match self.find(&mid, scope.as_deref()).filter(|_| !mid.contains("->")) {
                        Some(id) => {
                            all.push(id.clone());
                            all.extend(near(self, &id));
                        }
                        None => for x in text.split("->").map(str::trim).filter(|x| *x != "*" && !x.is_empty()) {
                            all.extend(self.find(x, scope.as_deref()));
                        },
                    }
                    continue;
                }
                for x in w.iter().filter(|x| said.insert(x)) {
                    if (x.starts_with('*') || x.contains("==")) && !self.m.may_look(&file, *n, much) {
                        return;
                    }
                    match x.as_str() {
                        "*" | "*?" => all.extend(usual(self)),
                        x => match self.find(x, scope.as_deref()) {
                            Some(id) if kind_of(self, &id) == ObjectKind::Group => {
                                if !self.m.may_look(&file, *n, much) {
                                    return;
                                }
                                let inside: Vec<String> = self.m.order.iter().filter(|i| self.m.things.get(*i).is_some_and(|t| t.groups.contains(&id))).cloned().collect();
                                all.extend(inside);
                            }
                            Some(id) => all.push(id),
                            None => match by_expression(self.m, x) {
                                Some(l) => all.extend(l),
                                None => unknown.push((x.to_string(), *n)),
                            },
                        },
                    }
                }
            }
            let mut without: HashSet<String> = HashSet::new();
            said.clear();
            let mut lines: Vec<(Option<String>, Option<String>)> = vec![];
            for (w, n) in &v.exclude {
                let text = w.join(" ");
                if let Some((a, b)) = text.split_once("->") {
                    lines.push((self.find(a.trim(), scope.as_deref()), self.find(b.trim(), scope.as_deref())));
                    continue;
                }
                for x in w.iter().filter(|x| said.insert(x)) {
                    if x.contains("==") && !self.m.may_look(&file, *n, much) {
                        return;
                    }
                    match self.find(x, scope.as_deref()) {
                        Some(id) => drop(without.insert(id)),
                        None => match by_expression(self.m, x) {
                            Some(l) => without.extend(l),
                            None => unknown.push((x.to_string(), *n)),
                        },
                    }
                }
            }
            for (x, n) in unknown {
                let l = Line { words: vec![], opens: false, file: v.file, line: n };
                self.note(&l, format!("“{x}” picks what's on a view in a way that isn't read. Look at that diagram."));
            }
            all.retain(|o| !without.contains(o));
            let all = unique(all);
            let on: HashSet<&String> = all.iter().collect();
            if !self.m.may_look(&file, at, lines.len().saturating_mul(self.m.relations.len())) {
                return;
            }
            let dropped = |r: &Rel| lines.iter().any(|(a, b)| a.as_ref().is_none_or(|a| *a == r.from) && b.as_ref().is_none_or(|b| *b == r.to));
            let connections = self.m.relations.iter().filter(|r| on.contains(&r.from) && on.contains(&r.to) && !dropped(r)).map(|r| r.id.clone()).collect();
            let title = if v.title.is_empty() && v.kind == "landscape" { "System landscape".into() } else { v.title.clone() };
            // where a system stands is a diagram of the domain
            let scope = scope.clone().filter(|_| level != Level::Context);
            let title = if title.is_empty() && level == Level::Context { v.scope.clone() } else { title };
            let title = self.find(&title, None).filter(|_| title == v.scope).and_then(|s| self.m.things.get(&s)).map(|t| t.name.clone()).unwrap_or(title);
            self.m.show(&file, at, View { title, level, scope, objects: all, connections, environment: None, steps: None });
        }
    }

    fn above(&self, id: &str) -> Vec<String> {
        let mut out = vec![];
        let mut now = self.m.things.get(id).and_then(|t| t.parent.clone());
        while let Some(p) = now.filter(|_| out.len() < 100) {
            now = self.m.things.get(&p).and_then(|t| t.parent.clone());
            out.push(p);
        }
        out
    }

    fn is_within(&self, id: &str, outer: &str) -> bool {
        self.above(id).iter().any(|a| a == outer)
    }
}

/// Such as `element.tag==Database` or `element.type==Person`.
fn by_expression(m: &Making, s: &str) -> Option<Vec<String>> {
    let (k, v) = s.split_once("==")?;
    let v = plain_name(v.trim_matches('"'));
    let of = |f: &dyn Fn(&Thing) -> bool| m.order.iter().filter(|i| m.things.get(*i).is_some_and(f)).cloned().collect();
    match k.trim().to_lowercase().as_str() {
        "element.tag" => Some(of(&|t| t.tags.iter().any(|x| plain_name(x) == v) || v == "external" && t.external)),
        "element.type" => Some(of(&|t| match v.as_str() {
            "person" => t.kind == ObjectKind::Actor,
            "softwaresystem" => t.kind == ObjectKind::System,
            "container" => matches!(t.kind, ObjectKind::App | ObjectKind::Store),
            "component" => t.kind == ObjectKind::Component,
            _ => false,
        })),
        "element.technology" => Some(of(&|t| plain_name(&t.technology) == v)),
        _ => None,
    }
}

fn unique(l: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    l.into_iter().filter(|x| seen.insert(x.clone())).collect()
}

/// `4`, or the first of `1..N`.
fn how_many(s: &str) -> Option<u32> {
    s.split("..").next()?.trim().parse().ok().filter(|n| *n > 1)
}
