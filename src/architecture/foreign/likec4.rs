//! LikeC4: elements of kinds that everybody makes up, in each other, with connections, views and where they run. All files of a folder
//! are one model.
//!
//! Which level something is on here goes by what it's in, and by the word for its kind: `actor` is a person, `db` keeps data, and
//! `domain` holds others together.

use super::super::c4_mermaid::{Rel, Thing, View};
use super::super::hand::Shelf;
use super::super::{Level, ObjectKind, Subtype, plain_name};
use super::{MOST_FILES, MOST_IN_ALL, MOST_ROWS, Making, store_technology, store_word};
use std::collections::{BTreeMap, HashMap, HashSet};

const MOST_TOKENS: usize = 2_000_000;
const DEEP: usize = 60;

/// Its name, its kind, what it's in, what it's of, and what's said of it.
type Deployed = (String, String, Option<String>, Option<String>, Thing);

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Word(String),
    Text(String),
    /// `#name`, without the sign.
    Tag(String),
    /// An arrow, with the kind between if there's one.
    Arrow(String),
    /// The same the other way round.
    Back,
    Sign(char),
}

#[derive(Clone, Debug)]
struct Token {
    t: Tok,
    line: usize,
    file: usize,
}

fn tokens(m: &mut Making, name: &str, file: usize, s: &str, out: &mut Vec<Token>) {
    let c: Vec<char> = s.chars().collect();
    let (mut i, mut line) = (0, 1);
    let is_word = |x: char| x.is_alphanumeric() || matches!(x, '_' | '-' | '.' | '*' | '/' | '@' | '%');
    while i < c.len() {
        if out.len() > MOST_TOKENS {
            return m.wrong(name, line, "There's too much in it.");
        }
        let at = line;
        let x = c[i];
        let next = c.get(i + 1).copied().unwrap_or(' ');
        let mut put = |t: Tok| out.push(Token { t, line: at, file });
        match x {
            '\n' => {
                line += 1;
                i += 1;
            }
            x if x.is_whitespace() => i += 1,
            '/' if next == '/' => {
                while i < c.len() && c[i] != '\n' {
                    i += 1;
                }
            }
            '/' if next == '*' => {
                i += 2;
                while i < c.len() && !(c[i] == '*' && c.get(i + 1) == Some(&'/')) {
                    line += usize::from(c[i] == '\n');
                    i += 1;
                }
                i += 2;
            }
            '\'' | '"' => {
                let long = next == x && c.get(i + 2) == Some(&x);
                let n = if long { 3 } else { 1 };
                i += n;
                let mut t = String::new();
                let mut closed = false;
                while i < c.len() {
                    if c[i] == '\\' && c.get(i + 1).is_some_and(|y| matches!(y, '\'' | '"' | '\\')) {
                        t.push(c[i + 1]);
                        i += 2;
                        continue;
                    }
                    if c[i..].iter().take(n).filter(|y| **y == x).count() == n && c.len() - i >= n {
                        i += n;
                        closed = true;
                        break;
                    }
                    line += usize::from(c[i] == '\n');
                    t.push(c[i]);
                    i += 1;
                }
                if !closed {
                    return m.wrong(name, at, "The text that begins here never ends.");
                }
                put(Tok::Text(if long { even(&t) } else { t }));
            }
            '#' => {
                let from = i + 1;
                i += 1;
                while i < c.len() && (c[i].is_alphanumeric() || matches!(c[i], '_' | '-')) {
                    i += 1;
                }
                put(Tok::Tag(c[from..i].iter().collect()));
            }
            '-' if next == '>' => {
                i += 2;
                put(Tok::Arrow(String::new()));
            }
            '<' if next == '-' => {
                i += if c.get(i + 2) == Some(&'>') { 3 } else { 2 };
                put(Tok::Back);
            }
            '-' if next == '[' => {
                let from = i + 2;
                while i < c.len() && c[i] != ']' && c[i] != '\n' {
                    i += 1;
                }
                let kind = c[from.min(i)..i].iter().collect::<String>().trim().to_string();
                i += 1;
                if c.get(i) == Some(&'-') && c.get(i + 1) == Some(&'>') {
                    i += 2;
                }
                put(Tok::Arrow(kind));
            }
            x if is_word(x) => {
                let from = i;
                while i < c.len() && is_word(c[i]) && !(c[i] == '-' && matches!(c.get(i + 1), Some('>' | '['))) && !(c[i] == '/' && matches!(c.get(i + 1), Some('/' | '*'))) {
                    i += 1;
                }
                if i == from {
                    i += 1;
                }
                // an address goes on behind its colon
                if c.get(i) == Some(&':') && c.get(i + 1) == Some(&'/') && c.get(i + 2) == Some(&'/') {
                    while i < c.len() && !c[i].is_whitespace() {
                        i += 1;
                    }
                }
                put(Tok::Word(c[from..i].iter().collect()));
            }
            x => {
                i += 1;
                put(Tok::Sign(x));
            }
        }
    }
}

/// A text of several lines without what all of them begin with.
fn even(s: &str) -> String {
    let lines: Vec<&str> = s.lines().collect();
    let least = lines.iter().filter(|l| !l.trim().is_empty()).map(|l| l.len() - l.trim_start().len()).min().unwrap_or(0);
    lines.iter().map(|l| l.get(least..).unwrap_or("").trim_end()).collect::<Vec<_>>().join("\n").trim().to_string()
}

/// What's said of kinds, by their names.
#[derive(Default)]
struct Kinds {
    shapes: HashMap<String, String>,
    technologies: HashMap<String, String>,
}

/// Something that was found, before it's known what it is here.
struct Element {
    kind: String,
    parent: Option<String>,
    t: Thing,
    children: usize,
}

struct Later {
    from: Option<String>,
    /// What it's named by, and from where.
    a: String,
    b: String,
    within: Option<String>,
    r: Rel,
}

struct ViewSaid {
    title: String,
    scope: Option<String>,
    include: Vec<Vec<Tok>>,
    exclude: Vec<Vec<Tok>>,
    steps: Vec<(String, String, String, bool)>,
    dynamic: bool,
    deployed: bool,
    id: String,
    extends: Option<String>,
    line: usize,
    file: usize,
}

struct Reader<'m> {
    m: &'m mut Making,
    names: Vec<String>,
    t: Vec<Token>,
    i: usize,
    kinds: Kinds,
    all: BTreeMap<String, Element>,
    order: Vec<String>,
    /// What the ends of their names stand for, if only one ends like that.
    ends: HashMap<String, Option<String>>,
    later: Vec<Later>,
    views: Vec<ViewSaid>,
    /// Nodes and what runs on them: the kind of each, what it's in, and what it's of.
    deployed: Vec<Deployed>,
    deployed_lines: Vec<Later>,
}

pub fn read(m: &mut Making, main: &str, shelf: &dyn Shelf) {
    let mut names = vec![main.to_string()];
    let is = |n: &str| n.ends_with(".c4") || n.ends_with(".likec4");
    let mut more: Vec<String> = shelf.names().into_iter().filter(|n| is(n) && n != main).collect();
    more.sort();
    names.extend(more);
    let mut t = vec![];
    let mut size = 0;
    for (i, n) in names.iter().enumerate() {
        let text = match shelf.text(n) {
            Ok(t) => t,
            Err(e) => return m.wrong(n, 1, format!("It can't be read: {e}.")),
        };
        size += text.len();
        if size > MOST_IN_ALL || i >= MOST_FILES {
            return m.wrong(n, 1, "There's too much of it.");
        }
        tokens(m, n, i, &text, &mut t);
    }
    if !m.out.issues.is_empty() {
        return;
    }
    let mut r = Reader { m, names, t, i: 0, kinds: Kinds::default(), all: BTreeMap::new(), order: vec![], ends: HashMap::new(), later: vec![], views: vec![], deployed: vec![], deployed_lines: vec![] };
    r.top();
    r.levels();
    r.connect();
    r.run_where();
    r.look();
}

impl Reader<'_> {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.i).map(|t| &t.t)
    }

    fn after(&self, n: usize) -> Option<&Tok> {
        self.t.get(self.i + n).map(|t| &t.t)
    }

    fn next(&mut self) -> Option<Tok> {
        let t = self.t.get(self.i).map(|t| t.t.clone());
        self.i += 1;
        t
    }

    fn at(&self) -> (String, usize) {
        self.t.get(self.i.min(self.t.len().saturating_sub(1))).map_or((self.names[0].clone(), 1), |t| (self.names[t.file].clone(), t.line))
    }

    fn wrong(&mut self, s: impl Into<String>) {
        let (f, l) = self.at();
        self.m.wrong(&f, l, s);
    }

    fn note(&mut self, s: impl Into<String>) {
        let (f, l) = self.at();
        self.m.note(&f, l, s);
    }

    fn word(&mut self) -> String {
        match self.peek() {
            Some(Tok::Word(w) | Tok::Text(w)) => {
                let w = w.clone();
                self.i += 1;
                w
            }
            _ => String::new(),
        }
    }

    /// A text behind a word, with or without a colon between.
    fn said(&mut self) -> String {
        if self.peek() == Some(&Tok::Sign(':')) {
            self.i += 1;
        }
        self.word()
    }

    fn opens(&mut self) -> bool {
        let is = self.peek() == Some(&Tok::Sign('{'));
        self.i += usize::from(is);
        is
    }

    /// Passes over a block, whose brace was read already.
    fn skip(&mut self) {
        let mut deep = 1;
        while let Some(t) = self.next() {
            match t {
                Tok::Sign('{') => deep += 1,
                Tok::Sign('}') => {
                    deep -= 1;
                    if deep == 0 {
                        return;
                    }
                }
                _ => {}
            }
        }
        self.wrong("A brace that was opened isn't closed.");
    }

    fn skip_if_opens(&mut self) {
        if self.opens() {
            self.skip();
        }
    }

    fn top(&mut self) {
        while let Some(t) = self.next() {
            let Tok::Word(w) = t else { continue };
            match w.as_str() {
                "import" => {
                    self.note("What's imported from other projects isn't here, so it isn't known.");
                    while !matches!(self.peek(), None | Some(Tok::Text(_))) {
                        self.i += 1;
                    }
                    self.i += 1;
                }
                "specification" => {
                    if self.opens() {
                        self.specification();
                    }
                }
                "model" => {
                    if self.opens() {
                        self.elements(None, 0);
                    }
                }
                "views" => {
                    self.word();
                    if self.opens() {
                        self.all_views();
                    }
                }
                "deployment" => {
                    if self.opens() {
                        self.nodes(None, None, 0);
                    }
                }
                _ => self.skip_if_opens(),
            }
            if self.m.out.issues.len() > 100 {
                return;
            }
        }
    }

    fn specification(&mut self) {
        while let Some(t) = self.next() {
            match t {
                Tok::Sign('}') => return,
                Tok::Word(w) if matches!(w.as_str(), "element" | "deploymentNode") => {
                    let kind = self.word();
                    if !self.opens() {
                        continue;
                    }
                    let mut deep = 1;
                    while deep > 0 {
                        match self.next() {
                            Some(Tok::Sign('{')) => deep += 1,
                            Some(Tok::Sign('}')) => deep -= 1,
                            Some(Tok::Word(w)) if w == "shape" => {
                                let s = self.said();
                                self.kinds.shapes.insert(kind.clone(), s);
                            }
                            Some(Tok::Word(w)) if w == "technology" => {
                                let s = self.said();
                                self.kinds.technologies.insert(kind.clone(), s);
                            }
                            Some(_) => {}
                            None => return self.wrong("A brace that was opened isn't closed."),
                        }
                    }
                }
                Tok::Sign('{') => self.skip(),
                _ => {}
            }
        }
    }

    /// The texts and tags behind something: its name, what it does, what it's made with.
    fn texts(&mut self) -> (Vec<String>, Vec<String>) {
        let (mut texts, mut tags) = (vec![], vec![]);
        loop {
            match self.peek() {
                Some(Tok::Text(t)) => texts.push(t.clone()),
                Some(Tok::Tag(t)) => tags.push(t.clone()),
                Some(Tok::Sign(',')) if !tags.is_empty() => {}
                _ => return (texts, tags),
            }
            self.i += 1;
        }
    }

    fn put(&mut self, id: &str, e: Element) {
        if self.order.len() >= MOST_ROWS {
            return self.m.too_much(&e.t.file, e.t.line, format!("There's more than {MOST_ROWS} things in it."));
        }
        for (i, _) in id.match_indices('.') {
            self.ends.entry(id[i + 1..].into()).and_modify(|e| *e = None).or_insert_with(|| Some(id.into()));
        }
        if let Some(p) = e.parent.as_ref().and_then(|p| self.all.get_mut(p)) {
            p.children += 1;
        }
        self.all.insert(id.into(), e);
        self.order.push(id.into());
    }

    fn elements(&mut self, within: Option<String>, deep: usize) {
        if deep > DEEP {
            self.wrong("It's nested too deep.");
            return self.skip();
        }
        loop {
            let (file, line) = self.at();
            let Some(t) = self.next() else {
                return self.wrong("A brace that was opened isn't closed.");
            };
            match t {
                Tok::Sign('}') => return,
                Tok::Sign('{') => self.skip(),
                Tok::Tag(t) => {
                    if let Some(e) = within.as_ref().and_then(|w| self.all.get_mut(w)) {
                        e.t.tags.push(t);
                    }
                }
                // from what it's in
                Tok::Arrow(kind) => self.line(String::from("this"), kind, false, within.as_ref(), (file, line)),
                Tok::Back => self.line(String::from("this"), String::new(), true, within.as_ref(), (file, line)),
                Tok::Text(_) | Tok::Sign(_) => {}
                Tok::Word(w) => {
                    if let Some(Tok::Arrow(k)) = self.peek().cloned() {
                        self.i += 1;
                        self.line(w, k, false, within.as_ref(), (file, line));
                        continue;
                    }
                    if self.peek() == Some(&Tok::Back) {
                        self.i += 1;
                        self.line(w, String::new(), true, within.as_ref(), (file, line));
                        continue;
                    }
                    // `a .async b`
                    if let Some(Tok::Word(k)) = self.peek().cloned()
                        && let Some(k) = k.strip_prefix('.').filter(|k| !k.is_empty() && !k.contains(['.', '*']))
                        && matches!(self.after(1), Some(Tok::Word(_)))
                    {
                        self.i += 1;
                        self.line(w, k.into(), false, within.as_ref(), (file, line));
                        continue;
                    }
                    if self.field(&w, within.as_deref()) {
                        continue;
                    }
                    if w == "extend" {
                        let of = self.word();
                        let id = self.find(&of, None);
                        self.texts();
                        if self.opens() {
                            match id {
                                Some(id) => self.elements(Some(id), deep + 1),
                                None => {
                                    self.note(format!("“{of}” isn't known, so what's said of it isn't read."));
                                    self.skip();
                                }
                            }
                        }
                        continue;
                    }
                    // `name = kind 'Title'`, or `kind name 'Title'`
                    let (name, kind) = if self.peek() == Some(&Tok::Sign('=')) {
                        self.i += 1;
                        (w, self.word())
                    } else {
                        (self.word(), w)
                    };
                    if name.is_empty() || kind.is_empty() {
                        self.m.wrong(&file, line, "Something is expected here such as `shop = system 'Shop'`.");
                        self.skip_if_opens();
                        continue;
                    }
                    let id = within.as_ref().map_or(name.clone(), |w| format!("{w}.{name}"));
                    if let Some(e) = self.all.get(&id) {
                        let was = e.t.line;
                        self.m.wrong(&file, line, format!("“{name}” is in line {was} already."));
                        self.skip_if_opens();
                        continue;
                    }
                    let (texts, tags) = self.texts();
                    let title = texts.first().cloned().unwrap_or_else(|| super::super::code::name_from(&name));
                    let technology = texts.get(2).cloned().or_else(|| self.kinds.technologies.get(&kind).cloned()).unwrap_or_default();
                    let t = Thing { name: title.split_whitespace().collect::<Vec<_>>().join(" "), text: texts.get(1).cloned().unwrap_or_default(), technology, tags, line, file: file.clone(), ..Default::default() };
                    self.put(&id, Element { kind, parent: within.clone(), t, children: 0 });
                    if self.opens() {
                        self.elements(Some(id), deep + 1);
                    }
                }
            }
        }
    }

    /// Something that's said of what it's in. Gives false if it's none of these.
    fn field(&mut self, w: &str, within: Option<&str>) -> bool {
        if !matches!(self.peek(), Some(Tok::Text(_) | Tok::Sign(':' | '{') | Tok::Word(_))) {
            return false;
        }
        let texts = matches!(self.peek(), Some(Tok::Text(_) | Tok::Sign(':')));
        match w {
            "title" | "description" | "technology" | "summary" if texts => {
                let s = self.said();
                if let Some(e) = within.and_then(|i| self.all.get_mut(i)) {
                    match w {
                        "title" => e.t.name = s.split_whitespace().collect::<Vec<_>>().join(" "),
                        "technology" => e.t.technology = s,
                        // the longer one goes first
                        _ if e.t.text.len() < s.len() => e.t.text = s,
                        _ => {}
                    }
                }
            }
            "link" => {
                let url = self.said();
                let name = if let Some(Tok::Text(_)) = self.peek() { self.word() } else { String::new() };
                match within.and_then(|i| self.all.get_mut(i)) {
                    Some(e) if super::super::is_plain_link(&url) => e.t.links.push((name, url)),
                    _ => self.note(format!("“{url}” can't be a link here.")),
                }
            }
            "style" | "metadata" | "properties" if self.peek() == Some(&Tok::Sign('{')) => {
                self.i += 1;
                // the shape tells of databases and the like
                let from = self.i;
                self.skip();
                if w != "style" {
                    self.note(format!("`{w}` isn't taken over, as there's no place for it here."));
                } else if let Some(p) = (from..self.i.min(self.t.len())).find(|i| self.t[*i].t == Tok::Word("shape".into())) {
                    let s = self.t[p + 1..self.i.min(self.t.len())].iter().find_map(|t| if let Tok::Word(w) = &t.t { Some(w.clone()) } else { None });
                    if let (Some(e), Some(s)) = (within.and_then(|i| self.all.get_mut(i)), s) {
                        e.kind = format!("{} {s}", e.kind);
                    }
                }
            }
            "icon" | "notation" | "notes" if texts || w == "icon" => drop(self.said()),
            _ => return false,
        }
        true
    }

    /// A connection: what it leads to, what it says and what else is said of it.
    fn line(&mut self, a: String, kind: String, back: bool, within: Option<&String>, (file, line): (String, usize)) {
        let b = self.word();
        if b.is_empty() {
            return self.m.wrong(&file, line, "A connection has to lead somewhere.");
        }
        let (texts, mut tags) = self.texts();
        let mut r = Rel { name: texts.first().cloned().unwrap_or_default(), technology: texts.get(2).or(texts.get(1).filter(|_| texts.len() == 2)).cloned().unwrap_or_default(), line, file, ..Default::default() };
        if self.opens() {
            loop {
                match self.next() {
                    Some(Tok::Sign('}')) => break,
                    Some(Tok::Sign('{')) => self.skip(),
                    Some(Tok::Tag(t)) => tags.push(t),
                    Some(Tok::Word(w)) if matches!(w.as_str(), "title" | "technology" | "description") => {
                        let s = self.said();
                        match w.as_str() {
                            "title" => r.name = s,
                            "technology" => r.technology = s,
                            _ if r.name.is_empty() => r.name = s,
                            _ => {}
                        }
                    }
                    Some(Tok::Word(w)) if w == "link" => {
                        let url = self.said();
                        if super::super::is_plain_link(&url) {
                            r.links.push((String::new(), url));
                        }
                    }
                    Some(_) => {}
                    None => return self.wrong("A brace that was opened isn't closed."),
                }
            }
        }
        if !kind.is_empty() {
            tags.push(kind);
        }
        r.tags = tags;
        let (a, b) = if back { (b, a) } else { (a, b) };
        self.later.push(Later { from: None, a, b, within: within.cloned(), r });
    }

    /// What a name is of: in what it's in, then further out, and then anywhere if there's only one.
    fn find(&self, s: &str, near: Option<&str>) -> Option<String> {
        if matches!(s, "this" | "it") {
            return near.map(Into::into);
        }
        let mut at = near;
        while let Some(n) = at {
            let id = format!("{n}.{s}");
            if self.all.contains_key(&id) {
                return Some(id);
            }
            at = n.rsplit_once('.').map(|p| p.0);
        }
        if self.all.contains_key(s) {
            return Some(s.into());
        }
        self.ends.get(s).cloned().flatten()
    }

    /// What everything is here.
    fn levels(&mut self) {
        let words = |s: &str| -> HashSet<String> { super::super::code::name_from(s).to_lowercase().split(|c: char| !c.is_alphanumeric()).map(Into::into).collect() };
        let has = |w: &HashSet<String>, l: &[&str]| l.iter().any(|x| w.contains(*x));
        const PEOPLE: [&str; 9] = ["actor", "person", "user", "customer", "role", "persona", "people", "admin", "operator"];
        const HOLD: [&str; 12] = ["domain", "group", "boundary", "context", "area", "enterprise", "organization", "organisation", "department", "landscape", "zone", "subdomain"];
        for id in std::mem::take(&mut self.order) {
            self.order.push(id.clone());
            let Some(e) = self.all.get(&id) else { continue };
            let w = words(&e.kind);
            let shape = self.kinds.shapes.get(e.kind.split(' ').next().unwrap_or_default()).cloned().unwrap_or_default();
            // the nearest that's not only a group, and the nearest group
            let up = |mut p: Option<String>, group: bool| -> Option<String> {
                while let Some(id) = p {
                    if (self.m.things.get(&id)?.kind == ObjectKind::Group) == group {
                        return Some(id);
                    }
                    if group {
                        return None;
                    }
                    p = self.all.get(&id)?.parent.clone();
                }
                None
            };
            let parent = up(e.parent.clone(), false);
            let group = up(e.parent.clone(), true);
            let over = parent.as_ref().and_then(|p| self.m.things.get(p)).map(|t| t.kind);
            let person = has(&w, &PEOPLE) || shape == "person" || w.contains("person");
            let holds = has(&w, &HOLD) && !has(&w, &["system"]) && e.children > 0 && parent.is_none();
            let store = store_word(&e.kind).or_else(|| store_word(&shape)).or_else(|| store_technology(&e.t.technology));
            let mut t = e.t.clone();
            let kind = match over {
                None if holds => ObjectKind::Group,
                None if person => ObjectKind::Actor,
                None => ObjectKind::System,
                Some(_) if person => ObjectKind::Actor,
                Some(ObjectKind::System) if store.is_some() => ObjectKind::Store,
                Some(ObjectKind::System) => ObjectKind::App,
                Some(ObjectKind::App | ObjectKind::Store) => ObjectKind::Component,
                Some(ObjectKind::Component) => ObjectKind::Code,
                Some(_) => {
                    let (f, l, n) = (t.file.clone(), t.line, t.name.clone());
                    self.m.note(&f, l, format!("“{n}” is further down than there are levels here. It isn't taken over, and what leads to it leads to what it's in."));
                    continue;
                }
            };
            t.subtype = match kind {
                ObjectKind::Store => store.flatten(),
                ObjectKind::App if has(&w, &["web", "webapp", "website", "browser", "spa", "frontend", "ui"]) => Some(Subtype::WebApp),
                ObjectKind::App if has(&w, &["mobile", "ios", "android"]) => Some(Subtype::MobileApp),
                ObjectKind::App if has(&w, &["service", "microservice"]) => Some(Subtype::Service),
                ObjectKind::App if has(&w, &["api"]) => Some(Subtype::Api),
                _ => None,
            };
            if kind == ObjectKind::System && (store.is_some() || has(&w, &["container", "component", "app", "service"])) && e.children == 0 {
                let (f, l) = (t.file.clone(), t.line);
                self.m.note(&f, l, format!("“{}” is in nothing, so it's a system here. Move it into one if it's a part of that.", t.name));
            }
            t.external = w.contains("external") || t.tags.iter().any(|t| plain_name(t) == "external");
            t.tags.retain(|t| plain_name(t) != "external");
            t.kind = kind;
            if kind == ObjectKind::Group {
                t.group_parent = group;
            } else {
                t.groups = group.into_iter().collect();
                t.parent = parent.filter(|_| kind != ObjectKind::Actor);
            }
            self.m.put(&id, t);
        }
    }

    /// What's here for something: itself, or what it's in if that's further down than there are levels.
    fn here(&self, id: &str) -> Option<String> {
        let mut at = Some(id);
        while let Some(i) = at {
            if self.m.things.contains_key(i) {
                return Some(i.into());
            }
            at = i.rsplit_once('.').map(|p| p.0);
        }
        None
    }

    fn connect(&mut self) {
        let mut count = HashMap::new();
        for l in std::mem::take(&mut self.later) {
            let (a, b) = (l.from.or_else(|| self.find(&l.a, l.within.as_deref())), self.find(&l.b, l.within.as_deref()));
            let (Some(a), Some(b)) = (a.clone(), b.clone()) else {
                let what = if a.is_none() { l.a } else { l.b };
                self.m.wrong(&l.r.file, l.r.line, format!("There's nothing called “{what}”."));
                continue;
            };
            let (Some(from), Some(to)) = (self.here(&a), self.here(&b)) else { continue };
            if from == to {
                continue;
            }
            let group = |id: &str| self.m.things.get(id).is_some_and(|t| t.kind == ObjectKind::Group);
            if group(&from) || group(&to) {
                self.m.note(&l.r.file, l.r.line, format!("“{from} -> {to}” isn't taken over, as nothing can be connected with a group here."));
                continue;
            }
            self.m.join(None, Rel { from, to, ..l.r }, &mut count);
        }
    }

    // ----------------------------------------------------------------------------- where it runs

    fn nodes(&mut self, within: Option<String>, environment: Option<String>, deep: usize) {
        if deep > DEEP {
            self.wrong("It's nested too deep.");
            return self.skip();
        }
        loop {
            let (file, line) = self.at();
            let Some(t) = self.next() else { return self.wrong("A brace that was opened isn't closed.") };
            let mut w = match t {
                Tok::Sign('}') => return,
                Tok::Sign('{') => {
                    self.skip();
                    continue;
                }
                Tok::Word(w) => w,
                Tok::Arrow(_) => {
                    self.word();
                    self.texts();
                    self.skip_if_opens();
                    continue;
                }
                _ => continue,
            };
            if let Some(Tok::Arrow(_)) = self.peek() {
                self.i += 1;
                let b = self.word();
                let (texts, tags) = self.texts();
                self.skip_if_opens();
                let r = Rel { name: texts.first().cloned().unwrap_or_default(), tags, line, file, ..Default::default() };
                self.deployed_lines.push(Later { from: None, a: w, b, within: within.clone(), r });
                continue;
            }
            let texts = matches!(self.peek(), Some(Tok::Text(_) | Tok::Sign(':')));
            if texts && matches!(w.as_str(), "title" | "description" | "technology" | "summary" | "notation") || matches!(w.as_str(), "style" | "metadata" | "icon" | "link") {
                let s = if self.peek() == Some(&Tok::Sign('{')) { self.i += 1; self.skip(); String::new() } else { self.said() };
                if let Some(d) = within.as_ref().and_then(|i| self.deployed.iter_mut().rev().find(|d| d.0 == *i)) {
                    match w.as_str() {
                        "title" => d.4.name = s,
                        "description" | "summary" => d.4.text = s,
                        "technology" => d.4.technology = s,
                        _ => {}
                    }
                }
                continue;
            }
            let mut name = None;
            if self.peek() == Some(&Tok::Sign('=')) {
                self.i += 1;
                name = Some(std::mem::replace(&mut w, self.word()));
            }
            if w.eq_ignore_ascii_case("instanceOf") {
                let of = self.word();
                let id = format!("{}.{}", within.clone().unwrap_or_default(), name.unwrap_or_else(|| of.rsplit('.').next().unwrap_or(&of).to_string()));
                self.texts();
                self.deployed.push((id, "instance".into(), within.clone(), Some(of), Thing { line, file, environment: environment.clone(), ..Default::default() }));
                self.skip_if_opens();
                continue;
            }
            let name = name.unwrap_or_else(|| self.word());
            let (texts, tags) = self.texts();
            let title = texts.first().cloned().unwrap_or_else(|| super::super::code::name_from(&name));
            let id = within.as_ref().map_or(format!("deployment.{name}"), |w| format!("{w}.{name}"));
            let is_place = within.is_none() && ["env", "environment", "stage"].iter().any(|e| w.to_lowercase().contains(e));
            let own = if is_place { Some(title.clone()) } else { environment.clone().or(Some("Live".into())) };
            let kind = if is_place { "environment".into() } else { w };
            let t = Thing { name: title, text: texts.get(1).cloned().unwrap_or_default(), technology: texts.get(2).cloned().unwrap_or_default(), tags, line, file, environment: own.clone(), ..Default::default() };
            self.deployed.push((id.clone(), kind, within.clone(), None, t));
            if self.opens() {
                self.nodes(Some(id), own, deep + 1);
            }
        }
    }

    fn run_where(&mut self) {
        let all = std::mem::take(&mut self.deployed);
        let places: HashSet<String> = all.iter().filter(|d| d.1 == "environment").map(|d| d.0.clone()).collect();
        for (id, kind, parent, of, mut t) in all {
            if kind == "environment" {
                continue;
            }
            t.parent = parent.filter(|p| !places.contains(p));
            if let Some(o) = of {
                let found = self.find(&o, None).and_then(|i| self.here(&i)).filter(|i| self.m.things.get(i).is_some_and(|t| t.kind.runs()));
                let (Some(found), true) = (found, t.parent.is_some()) else {
                    self.m.note(&t.file, t.line, format!("“{o}” as it runs isn't taken over. It has to be a system, an app or a store, and on a node."));
                    continue;
                };
                (t.kind, t.name, t.of) = (ObjectKind::Instance, self.m.things[&found].name.clone(), Some(found));
            } else {
                let w = kind.to_lowercase();
                (t.kind, t.subtype) = match () {
                    _ if w.contains("balancer") || w == "lb" => (ObjectKind::Infrastructure, Some(Subtype::LoadBalancer)),
                    _ if w.contains("firewall") || w == "waf" => (ObjectKind::Infrastructure, Some(Subtype::Firewall)),
                    _ if w == "dns" => (ObjectKind::Infrastructure, Some(Subtype::Dns)),
                    _ if w.contains("cloud") => (ObjectKind::Node, Some(Subtype::Cloud)),
                    _ if w.contains("region") || w == "zone" => (ObjectKind::Node, Some(Subtype::Region)),
                    _ if w.contains("cluster") => (ObjectKind::Node, Some(Subtype::Cluster)),
                    _ if w == "vm" || w.contains("server") || w.contains("machine") => (ObjectKind::Node, Some(Subtype::Server)),
                    _ => (ObjectKind::Node, None),
                };
            }
            self.m.put(&id, t);
        }
        let mut count = HashMap::new();
        for l in std::mem::take(&mut self.deployed_lines) {
            let find = |s: &str| {
                let mut at = l.within.as_deref();
                while let Some(n) = at {
                    let id = format!("{n}.{s}");
                    if self.m.things.contains_key(&id) {
                        return Some(id);
                    }
                    at = n.rsplit_once('.').map(|p| p.0);
                }
                Some(format!("deployment.{s}")).filter(|i| self.m.things.contains_key(i))
            };
            match (find(&l.a), find(&l.b)) {
                (Some(from), Some(to)) if from != to && !(self.m.things[&from].kind == ObjectKind::Instance && self.m.things[&to].kind == ObjectKind::Instance) => {
                    self.m.join(None, Rel { from, to, ..l.r }, &mut count);
                }
                _ => self.m.note(&l.r.file, l.r.line, format!("“{} -> {}” isn't taken over: only nodes have connections of their own where things run.", l.a, l.b)),
            }
        }
    }

    // ----------------------------------------------------------------------------- views

    fn all_views(&mut self) {
        while let Some(t) = self.next() {
            let w = match t {
                Tok::Sign('}') => return,
                Tok::Sign('{') => {
                    self.skip();
                    continue;
                }
                Tok::Word(w) => w,
                _ => continue,
            };
            let (dynamic, deployed) = (w == "dynamic", w == "deployment");
            if dynamic || deployed {
                self.word();
            } else if w != "view" {
                // how things look, for all of them
                while !matches!(self.peek(), None | Some(Tok::Sign('{' | '}'))) {
                    self.i += 1;
                }
                self.skip_if_opens();
                continue;
            }
            let line = self.at().1;
            let file = self.t.get(self.i).map_or(0, |t| t.file);
            let mut v = ViewSaid { title: String::new(), scope: None, include: vec![], exclude: vec![], steps: vec![], dynamic, deployed, id: String::new(), extends: None, line, file };
            while let Some(Tok::Word(w)) = self.peek().cloned() {
                self.i += 1;
                match w.as_str() {
                    "of" => v.scope = Some(self.word()),
                    "extends" => v.extends = Some(self.word()),
                    _ => v.id = w,
                }
            }
            if self.opens() {
                self.in_view(&mut v, 0);
            }
            self.views.push(v);
        }
        self.wrong("A brace that was opened isn't closed.");
    }

    fn in_view(&mut self, v: &mut ViewSaid, deep: usize) {
        if deep > DEEP {
            self.wrong("It's nested too deep.");
            return self.skip();
        }
        loop {
            let line = self.at().1;
            let Some(t) = self.next() else { return self.wrong("A brace that was opened isn't closed.") };
            match t {
                Tok::Sign('}') => return,
                Tok::Sign('{') => self.skip(),
                Tok::Word(w) => match w.as_str() {
                    "title" => v.title = self.said(),
                    "description" => drop(self.said()),
                    "include" | "exclude" => {
                        // up to the next line that's something else, with commas between
                        let (mut all, mut now) = (vec![], vec![]);
                        let mut last = line;
                        while let Some(t) = self.t.get(self.i) {
                            let new = t.line != last && !matches!(now.last(), None | Some(Tok::Arrow(_))) && !matches!(t.t, Tok::Sign(',') | Tok::Arrow(_));
                            if new || matches!(t.t, Tok::Sign('}')) {
                                break;
                            }
                            last = t.line;
                            match &t.t {
                                Tok::Sign(',') => all.push(std::mem::take(&mut now)),
                                Tok::Sign('{') => {
                                    self.i += 1;
                                    self.skip();
                                    continue;
                                }
                                t => now.push(t.clone()),
                            }
                            self.i += 1;
                        }
                        all.push(now);
                        if w == "include" { &mut v.include } else { &mut v.exclude }.extend(all.into_iter().filter(|a| !a.is_empty()));
                    }
                    "parallel" => {
                        self.note("Steps that happen at once are told one after the other. Make them parallel in the flow.");
                        if self.opens() {
                            self.in_view(v, deep + 1);
                        }
                    }
                    "autoLayout" | "link" | "group" | "style" | "global" => {
                        while self.t.get(self.i).is_some_and(|t| t.line == line && !matches!(t.t, Tok::Sign('{' | '}'))) {
                            self.i += 1;
                        }
                        self.skip_if_opens();
                    }
                    w if v.dynamic && matches!(self.peek(), Some(Tok::Arrow(_) | Tok::Back)) => {
                        let back = self.next() == Some(Tok::Back);
                        let b = self.word();
                        let (texts, _) = self.texts();
                        self.skip_if_opens();
                        let says = texts.first().cloned().unwrap_or_default();
                        // `a <- b` is what comes back from b to a
                        v.steps.push(if back { (b, w.into(), says, true) } else { (w.into(), b, says, false) });
                    }
                    _ => {}
                },
                _ => {}
            }
        }
    }

    fn look(&mut self) {
        let mut views = std::mem::take(&mut self.views);
        // what one goes on from comes first
        let mut first: HashMap<String, usize> = HashMap::new();
        for (i, v) in views.iter().enumerate().filter(|v| v.1.extends.is_none()) {
            first.entry(v.id.clone()).or_insert(i);
        }
        for i in 0..views.len() {
            let Some(e) = views[i].extends.clone() else { continue };
            if let Some(&b) = first.get(&e) {
                let n = views[b].include.iter().chain(&views[b].exclude).map(|l| l.len() * 100).sum();
                let (file, line) = (self.names.get(views[i].file).cloned().unwrap_or_default(), views[i].line);
                if !self.m.may_look(&file, line, n) {
                    return;
                }
                let (include, exclude, scope) = (views[b].include.clone(), views[b].exclude.clone(), views[b].scope.clone());
                let v = &mut views[i];
                v.include = [include, std::mem::take(&mut v.include)].concat();
                v.exclude = [exclude, std::mem::take(&mut v.exclude)].concat();
                v.scope = v.scope.clone().or(scope);
            }
        }
        let mut beside: BTreeMap<String, HashSet<String>> = BTreeMap::new();
        for r in &self.m.relations {
            beside.entry(r.from.clone()).or_default().insert(r.to.clone());
            beside.entry(r.to.clone()).or_default().insert(r.from.clone());
        }
        let much = self.order.len() + self.m.relations.len();
        for v in views {
            let file = self.names.get(v.file).cloned().unwrap_or_default();
            if !self.m.may_look(&file, v.line, much) {
                return;
            }
            let scope = match &v.scope {
                Some(s) => match self.find(s, None).and_then(|i| self.here(&i)) {
                    Some(i) => Some(i),
                    None => {
                        self.m.note(&file, v.line, format!("A view is of “{s}”, which isn't known. It isn't taken over."));
                        continue;
                    }
                },
                None => None,
            };
            let title = if v.title.is_empty() { super::super::code::name_from(&v.id) } else { v.title.clone() };
            if v.deployed {
                let mut by: BTreeMap<String, Vec<String>> = BTreeMap::new();
                for (id, t) in &self.m.things {
                    if let Some(e) = &t.environment {
                        by.entry(e.clone()).or_default().push(id.clone());
                    }
                }
                let connections: Vec<String> = self.m.relations.iter().map(|r| r.id.clone()).collect();
                let one = by.len() == 1;
                for (e, on) in by {
                    let title = if one { title.clone() } else { format!("{title} ({e})") };
                    self.m.show(&file, v.line, View { title, level: Level::Deployment, scope: None, objects: on, connections: connections.clone(), environment: Some(e), steps: None });
                }
                self.m.note(&file, v.line, "What a view of where things run picks isn't read. All of the environment is on its diagram.");
                continue;
            }
            if v.dynamic {
                let mut steps = vec![];
                for (a, b, says, back) in &v.steps {
                    match (self.find(a, scope.as_deref()).and_then(|i| self.here(&i)), self.find(b, scope.as_deref()).and_then(|i| self.here(&i))) {
                        (Some(a), Some(b)) if a != b => steps.push((a, b, says.clone(), *back)),
                        _ => self.m.note(&file, v.line, format!("A step from “{a}” to “{b}” isn't taken over, as one of them isn't known.")),
                    }
                }
                if steps.is_empty() {
                    continue;
                }
                let objects = unique(steps.iter().flat_map(|s| [s.0.clone(), s.1.clone()]).collect());
                let on: HashSet<(String, String)> = steps.iter().map(|s| (s.0.clone(), s.1.clone())).collect();
                let connections = self.m.relations.iter().filter(|r| on.contains(&(r.from.clone(), r.to.clone())) || on.contains(&(r.to.clone(), r.from.clone()))).map(|r| r.id.clone()).collect();
                let level = level_for(self.m, &objects);
                let scope = scope.or_else(|| self.common(&objects, level));
                self.m.show(&file, v.line, View { title, level, scope, objects, connections, environment: None, steps: Some(steps) });
                continue;
            }
            let children = |s: &Self, id: Option<&str>| -> Vec<String> { s.order.iter().filter(|o| s.all.get(*o).is_some_and(|e| e.parent.as_deref() == id)).filter(|o| s.m.things.contains_key(*o)).cloned().collect() };
            // what's right beside something, as far out as it's told apart from what's shown
            let around = |s: &Self, ids: &[String]| -> Vec<String> {
                let (all, ups): (HashSet<&str>, HashSet<&str>) = (ids.iter().map(String::as_str).collect(), ids.iter().filter_map(|i| i.rsplit_once('.')).map(|p| p.0).collect());
                let within = |o: &str| all.contains(o) || o.match_indices('.').any(|(i, _)| all.contains(&o[..i]));
                let own: HashSet<String> = s.order.iter().filter(|o| within(o)).cloned().collect();
                own.iter().filter_map(|o| beside.get(o)).flatten().filter(|o| !own.contains(*o)).filter_map(|o| {
                    let mut now = o.clone();
                    // next to what's in the same thing, or out to the top
                    while let Some((up, _)) = now.rsplit_once('.') {
                        if ups.contains(up) || !s.m.things.contains_key(up) || s.m.things[up].kind == ObjectKind::Group {
                            break;
                        }
                        now = up.into();
                    }
                    s.here(&now)
                }).collect()
            };
            let picked = |s: &mut Self, list: &[Vec<Tok>], out: &mut Vec<String>| {
                let mut said: HashSet<(String, bool)> = HashSet::new();
                for p in list {
                    let word = |t: Option<&Tok>| if let Some(Tok::Word(w)) = t { Some(w.clone()) } else { None };
                    let arrows = p.iter().filter(|t| matches!(t, Tok::Arrow(_) | Tok::Back)).count();
                    let names: Vec<String> = p.iter().take_while(|t| !matches!(t, Tok::Word(w) if w == "where" || w == "with")).filter_map(|t| word(Some(t))).collect();
                    if p.iter().any(|t| matches!(t, Tok::Word(w) if w == "where")) || p.iter().any(|t| matches!(t, Tok::Sign('=' | '!'))) {
                        s.m.note(&file, v.line, format!("The view “{}” picks by a condition, which isn't read. Look at that diagram.", v.id));
                    }
                    // the same twice says no more than once, unless there's an arrow at it
                    for n in names.iter().filter(|n| said.insert((n.to_string(), arrows > 0 && names.len() == 1))) {
                        if (n.contains('*') || arrows > 0) && !s.m.may_look(&file, v.line, much) {
                            return;
                        }
                        match n.as_str() {
                            "*" => {
                                let own = children(s, scope.as_deref());
                                let own = if own.is_empty() { scope.iter().cloned().collect() } else { own };
                                if scope.is_some() {
                                    out.extend(around(s, &own));
                                }
                                out.extend(own);
                            }
                            n => {
                                let (base, how) = n.strip_suffix(".**").map(|b| (b, 2)).or_else(|| n.strip_suffix(".*").map(|b| (b, 1))).or_else(|| n.strip_suffix("._").map(|b| (b, 1))).unwrap_or((n, 0));
                                let Some(id) = s.find(base, scope.as_deref()) else {
                                    s.m.note(&file, v.line, format!("“{n}” in the view “{}” isn't known.", v.id));
                                    continue;
                                };
                                match how {
                                    0 => {
                                        let id = s.here(&id);
                                        if arrows > 0 && names.len() == 1 && let Some(i) = &id {
                                            out.extend(around(s, std::slice::from_ref(i)));
                                        }
                                        out.extend(id);
                                    }
                                    1 => out.extend(children(s, Some(&id))),
                                    _ => out.extend(s.order.iter().filter(|o| o.starts_with(&format!("{id}.")) && s.m.things.contains_key(*o)).cloned().collect::<Vec<_>>()),
                                }
                            }
                        }
                    }
                }
            };
            let (mut all, mut without) = (vec![], vec![]);
            picked(self, &v.include, &mut all);
            picked(self, &v.exclude, &mut without);
            let without: HashSet<String> = without.into_iter().collect();
            all.retain(|o| !without.contains(o));
            // a group goes around what's in it by itself
            let all = unique(all);
            if all.is_empty() {
                continue;
            }
            let level = scope.as_ref().and_then(|s| self.m.things.get(s)).and_then(|t| t.kind.level_inside()).unwrap_or_else(|| level_for(self.m, &all));
            let scope = scope.filter(|s| self.m.things.get(s).is_some_and(|t| t.kind.level_inside().is_some())).or_else(|| self.common(&all, level));
            let on: HashSet<&String> = all.iter().collect();
            let connections = self.m.relations.iter().filter(|r| on.contains(&r.from) && on.contains(&r.to)).map(|r| r.id.clone()).collect();
            self.m.show(&file, v.line, View { title, level, scope, objects: all, connections, environment: None, steps: None });
        }
    }

    /// What most of them are in, for a view that doesn't say what it looks into.
    fn common(&self, ids: &[String], level: Level) -> Option<String> {
        let mut n: BTreeMap<String, usize> = BTreeMap::new();
        for p in ids.iter().filter_map(|i| self.m.things.get(i)?.parent.clone()) {
            if self.m.things.get(&p).and_then(|t| t.kind.level_inside()) == Some(level) {
                *n.entry(p).or_default() += 1;
            }
        }
        n.into_iter().max_by_key(|x| x.1).map(|x| x.0)
    }
}

/// The level that shows most of them.
fn level_for(m: &Making, ids: &[String]) -> Level {
    let most = ids.iter().filter_map(|i| m.things.get(i)).map(|t| t.kind.depth()).max().unwrap_or(0);
    [Level::Context, Level::App, Level::Component, Level::Code][most.min(3)]
}

fn unique(l: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    l.into_iter().filter(|x| seen.insert(x.clone())).collect()
}
