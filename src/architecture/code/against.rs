//! What the model says against what's in the code, only from the names and places of files. Nothing in them is read, and nothing is run.
//!
//! **What's counted:** systems, apps, components and code of one's own that are there now, and stores that say where they are in the code.
//! People, groups and where things run aren't, nor what's external or in something external, what's only planned and what was removed.
//!
//! **What's found:** what says where it is, if there's a folder or a file at one of these places. What doesn't say it, if a folder in what
//! it's in has its name. And what has parts, if one of them is found. **The number** is how many of a hundred that are counted were found,
//! rounded down. What's in the code and not in the model is told of, and changes nothing about the number.

use super::tree::joined;
use super::{Owners, Place, Tree, has_places, number, places_of};
use crate::architecture::{Command, Graph, Id, Model, Object, ObjectKind, Record, Status, Subtype, plain_name};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

/// How much is told of what isn't in the model.
pub const MOST_NEW: usize = 500;
/// How far down something is looked for by its name, if it isn't known what folder it's in.
const DEEP: usize = 4;

/// By what something was found.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum By {
    Place,
    /// A folder or a file has its name.
    Name,
    /// Something in it was found.
    Parts,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum State {
    /// It says where it is, and there's nothing.
    Gone,
    /// It doesn't say where it is, and nothing has its name.
    Unknown,
    /// Its repository isn't looked at, so nobody knows. It isn't counted.
    NotLooked,
    Found(By),
}

impl State {
    /// As it's in JSON.
    pub fn id(self) -> &'static str {
        match self {
            State::Gone => "gone",
            State::Unknown => "unknown",
            State::NotLooked => "not-looked-at",
            State::Found(By::Place) => "found",
            State::Found(By::Name) => "found-by-name",
            State::Found(By::Parts) => "found-by-parts",
        }
    }
}

/// Something of the model, and what became of looking for it.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub object: Id,
    pub state: State,
    /// Where it was found or should be. Nothing if it isn't known.
    pub place: Option<Place>,
}

/// A folder that looks like something the model doesn't have.
#[derive(Clone, Debug, PartialEq)]
pub struct New {
    pub repository: Id,
    pub path: String,
    pub kind: ObjectKind,
    pub subtype: Option<Subtype>,
    pub name: String,
    /// What it'd be in, as far as that can be told.
    pub parent: Option<Id>,
    /// What it's told by: the file in it, or how many there are.
    pub by: String,
}

impl New {
    /// What it's called in `passed` of the landscape.
    pub fn key(&self) -> String {
        format!("{}:{}", self.repository, self.path)
    }
}

/// A place or a link to code that leads nowhere.
#[derive(Clone, Debug, PartialEq)]
pub struct Dead {
    pub object: Id,
    pub place: Place,
    /// The link that says so, unless it's a place of its own.
    pub link: Option<Id>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Against {
    pub found: usize,
    pub counted: usize,
    /// First what's gone, then what isn't known where it is, and then the others. In each by their names.
    pub rows: Vec<Row>,
    pub new: Vec<New>,
    /// Those that would be new, and were passed over with a reason.
    pub passed: Vec<New>,
    pub dead: Vec<Dead>,
    /// Whether there was more than what's looked at, so that something may only seem to be gone.
    pub cut: bool,
}

impl Against {
    pub fn number(&self) -> Option<u32> {
        number(self.found, self.counted)
    }
}

/// The words of a name, also of one like `OrderService`.
pub(super) fn words(s: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let c: Vec<char> = s.chars().collect();
    for (i, x) in c.iter().enumerate() {
        if !x.is_alphanumeric() {
            out.push(String::new());
            continue;
        }
        let begins = x.is_uppercase() && i > 0 && (c[i - 1].is_lowercase() || c.get(i + 1).is_some_and(|n| n.is_lowercase()) && c[i - 1].is_uppercase());
        if begins {
            out.push(String::new());
        }
        if let Some(w) = out.last_mut() {
            w.extend(x.to_lowercase());
        }
    }
    out.retain(|w| !w.is_empty());
    out
}

/// Words that folders have or leave out as they like.
const NOISE: [&str; 15] =
    ["app", "application", "service", "services", "server", "system", "module", "component", "library", "lib", "project", "the", "microservice", "svc", "package"];

/// The same name however it's written, and what's left of it without words that say nothing.
fn keys(s: &str) -> (String, String) {
    let w = words(s);
    let whole = w.concat();
    let single = |w: &String| if w.len() > 3 && w.ends_with('s') && !w.ends_with("ss") { w[..w.len() - 1].to_string() } else { w.clone() };
    let less: String = w.iter().filter(|w| !NOISE.contains(&w.as_str())).map(single).collect();
    (whole, less)
}

/// Folders by their names, to look them up.
struct Names<'a> {
    folders: HashMap<String, Vec<&'a str>>,
    loose: HashMap<String, Vec<&'a str>>,
    /// Files by theirs, without the ending.
    files: HashMap<String, Vec<&'a str>>,
}

fn last(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

impl<'a> Names<'a> {
    fn new(t: &'a Tree) -> Names<'a> {
        let mut n = Names { folders: HashMap::new(), loose: HashMap::new(), files: HashMap::new() };
        for (p, _) in t.folders().filter(|f| !f.0.is_empty()) {
            let (whole, less) = keys(last(p));
            n.folders.entry(whole).or_default().push(p);
            n.loose.entry(less).or_default().push(p);
        }
        for f in t.files.iter().filter(|f| is_source(f)) {
            let stem = last(f).split('.').next().unwrap_or_default();
            n.files.entry(words(stem).concat()).or_default().push(f);
        }
        n
    }

    /// The nearest to the top with this name in a folder. A folder that has the whole name goes before one that has most of it, and only for
    /// what's small a file does.
    fn find(&self, name: &str, within: &str, deep: usize, files: bool, taken: &HashSet<&str>) -> Option<&'a str> {
        let (whole, less) = keys(name);
        let start = if within.is_empty() { String::new() } else { format!("{within}/") };
        let best = |all: Option<&Vec<&'a str>>, loose: bool| {
            let fits = |p: &&&'a str| p.starts_with(&start) && p[start.len()..].matches('/').count() < deep && !(loose && taken.contains(**p));
            all.into_iter().flatten().filter(fits).min_by_key(|p| (p.matches('/').count(), **p)).copied()
        };
        if whole.is_empty() {
            return None;
        }
        best(self.folders.get(&whole), false)
            .or_else(|| if files { best(self.files.get(&whole), false) } else { None })
            .or_else(|| if less.len() > 1 { best(self.loose.get(&less), true) } else { None })
    }
}

/// Endings of what somebody writes programs in.
const SOURCE: [&str; 44] = [
    "rs", "go", "py", "js", "jsx", "mjs", "cjs", "ts", "tsx", "java", "kt", "kts", "scala", "groovy", "cs", "fs", "vb", "rb", "php", "c", "h", "cc", "cpp", "hpp", "cxx", "m", "mm",
    "swift", "dart", "ex", "exs", "erl", "hs", "ml", "clj", "lua", "pl", "r", "jl", "vue", "svelte", "sql", "zig", "elm",
];

pub(super) fn is_source(path: &str) -> bool {
    last(path).rsplit_once('.').is_some_and(|(_, e)| SOURCE.contains(&e.to_ascii_lowercase().as_str()))
}

/// Whether a file says that its folder is something that's built by itself.
fn is_manifest(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    matches!(n.as_str(), "package.json" | "cargo.toml" | "go.mod" | "pyproject.toml" | "setup.py" | "pom.xml" | "build.gradle" | "build.gradle.kts" | "gemfile" | "composer.json"
        | "mix.exs" | "pubspec.yaml" | "package.swift" | "dockerfile" | "containerfile")
        || n.ends_with(".csproj") || n.ends_with(".fsproj")
}

/// Folders that are beside what's built.
const BESIDE: [&str; 27] = [
    "test", "tests", "testing", "__tests__", "e2e", "spec", "specs", "example", "examples", "sample", "samples", "demo", "demos", "doc", "docs", "fixtures", "mocks", "__mocks__", "scripts",
    "benches", "benchmark", "benchmarks", "tools", "hack", "assets", "static", "public",
];
/// Those in a program that say nothing about what it does.
const GENERAL: [&str; 46] = [
    "util", "utils", "helper", "helpers", "common", "shared", "types", "type", "styles", "style", "css", "config", "configs", "configuration", "constants", "i18n", "locales", "migrations",
    "migration", "seeds", "templates", "views", "images", "icons", "fonts", "generated", "gen", "proto", "resources", "bin", "main", "java", "kotlin", "scala", "properties", "hooks", "lib", "libs",
    "internal", "pkg", "src", "app", "macros", "exceptions", "errors", "dto",
];
/// Folders in which each folder is something by itself.
const EACH: [&str; 7] = ["apps", "services", "cmd", "functions", "lambdas", "microservices", "workers"];

fn is_beside(path: &str) -> bool {
    path.split('/').any(|p| p.starts_with('.') || BESIDE.contains(&p.to_ascii_lowercase().as_str()))
}

/// What's written with capitals throughout.
const SHORT: [&str; 18] = ["api", "ui", "db", "sdk", "cli", "http", "id", "ai", "ml", "etl", "bff", "crm", "erp", "sso", "pdf", "csv", "sms", "iam"];

/// A name for people: `orders-api` is "Orders API".
pub fn name_from(folder: &str) -> String {
    let w = words(folder);
    let one = |(i, w): (usize, &String)| match () {
        _ if SHORT.contains(&w.as_str()) => w.to_uppercase(),
        _ if i == 0 => w.chars().take(1).flat_map(char::to_uppercase).chain(w.chars().skip(1)).collect(),
        _ => w.clone(),
    };
    w.iter().enumerate().map(one).collect::<Vec<_>>().join(" ")
}

struct Looker<'a> {
    m: &'a Model,
    trees: &'a BTreeMap<Id, Arc<Tree>>,
    names: BTreeMap<&'a Id, Names<'a>>,
    /// The folders and files that something says it's at.
    at: BTreeMap<&'a Id, HashSet<&'a str>>,
}

/// Whether something is looked for in the code.
pub fn is_counted(m: &Model, o: &Object) -> bool {
    let mut up = Some(o);
    for _ in 0..100 {
        match up {
            Some(o) if o.external || matches!(o.status, Status::Removed | Status::Future) => return false,
            Some(o) => up = o.parent.as_ref().and_then(|p| m.objects.get(p)).map(|p| &**p),
            None => break,
        }
    }
    has_places(o.kind) && (o.kind != ObjectKind::Store || !places_of(m, o).is_empty())
}

/// Looks for what the model has, in the trees of the repositories that there's a folder for.
pub fn against(m: &Model, trees: &BTreeMap<Id, Arc<Tree>>) -> Against {
    let mut out = Against { cut: trees.values().any(|t| t.cut), ..Default::default() };
    if trees.is_empty() {
        return out;
    }
    let owners = Owners::new(m);
    let mut l = Looker { m, trees, names: trees.iter().map(|(r, t)| (r, Names::new(t))).collect(), at: BTreeMap::new() };
    for (r, t) in trees {
        l.at.insert(r, owners.paths(r).filter_map(|(p, _)| t.own(p)).collect());
    }
    let mut counted: Vec<&Arc<Object>> = m.objects.values().filter(|o| is_counted(m, o)).collect();
    counted.sort_by_key(|o| o.kind.depth());
    // where each is, or should be, from the outer ones to the inner ones
    let mut rows: HashMap<&Id, Row> = HashMap::new();
    for o in &counted {
        let row = l.look(o, &rows, &mut out.dead);
        rows.insert(&o.id, row);
    }
    // what has a part that was found is there too
    let found: Vec<&&Arc<Object>> = counted.iter().filter(|o| matches!(rows[&o.id].state, State::Found(_))).collect();
    for o in found {
        let mut up = o.parent.as_ref();
        while let Some(r) = up.and_then(|p| rows.get_mut(p)) {
            if r.state == State::Unknown {
                r.state = State::Found(By::Parts);
            }
            up = m.objects.get(&r.object).and_then(|o| o.parent.as_ref());
        }
    }
    l.new_ones(&owners, &rows, &mut out);
    out.rows = rows.into_values().collect();
    out.rows.sort_by_cached_key(|r| (r.state, plain_name(&m.path_of(&r.object)), r.object.clone()));
    out.found = out.rows.iter().filter(|r| matches!(r.state, State::Found(_))).count();
    out.counted = out.rows.iter().filter(|r| r.state != State::NotLooked).count();
    out
}

impl<'a> Looker<'a> {
    fn look(&self, o: &Object, before: &HashMap<&Id, Row>, dead: &mut Vec<Dead>) -> Row {
        let own = places_of(self.m, o);
        let row = |state, place| Row { object: o.id.clone(), state, place };
        if !own.is_empty() {
            let (mut found, mut gone) = (None, None);
            for (p, link) in own {
                let Some(t) = self.trees.get(&p.repository) else { continue };
                if t.has(&p.path) {
                    found = found.or(Some(p));
                } else {
                    dead.push(Dead { object: o.id.clone(), place: p.clone(), link });
                    gone = gone.or(Some(p));
                }
            }
            return match (found, gone) {
                (Some(p), _) => row(State::Found(By::Place), Some(p)),
                (None, Some(p)) => row(State::Gone, Some(p)),
                _ => row(State::NotLooked, None),
            };
        }
        // it should be in what the nearest one is that says or shows where it is
        let mut up = o.parent.as_ref();
        let mut around = None;
        while let Some(p) = up.and_then(|p| self.m.objects.get(p)) {
            match before.get(&p.id) {
                Some(Row { state: State::NotLooked, .. }) => return row(State::NotLooked, None),
                Some(Row { state: State::Found(_), place: Some(p), .. }) => {
                    around = Some(p);
                    break;
                }
                _ => {}
            }
            up = p.parent.as_ref();
        }
        let small = matches!(o.kind, ObjectKind::Component | ObjectKind::Code);
        let place = |r: &Id, path: &str| Some(Place { repository: r.clone(), path: path.into(), ..Default::default() });
        let none = HashSet::new();
        if let Some(p) = around {
            // beside a file that something begins in
            let file = self.trees.get(&p.repository).is_some_and(|t| t.is_file(&p.path));
            let within = if file { p.path.rsplit_once('/').map_or("", |x| x.0) } else { &p.path };
            let found = self.names.get(&p.repository).and_then(|n| n.find(&o.name, within, 12, small, self.at.get(&p.repository).unwrap_or(&none)));
            return match found {
                Some(f) => row(State::Found(By::Name), place(&p.repository, f)),
                None => row(State::Unknown, None),
            };
        }
        let found = self.names.iter().filter_map(|(r, n)| Some((n.find(&o.name, "", DEEP, false, self.at.get(r).unwrap_or(&none))?, *r)));
        match found.min_by_key(|(p, r)| (p.matches('/').count(), *p, *r)) {
            Some((p, r)) => row(State::Found(By::Name), place(r, p)),
            // the name of a system is often that of the repository
            None if o.kind == ObjectKind::System => {
                let name = keys(&o.name).0;
                let own = self.trees.keys().find(|r| self.m.landscape.code.repositories.get(*r).is_some_and(|r| keys(&r.name).0 == name));
                own.map_or(row(State::Unknown, None), |r| row(State::Found(By::Name), place(r, "")))
            }
            None => row(State::Unknown, None),
        }
    }

    /// Folders that look like an app or a component, and that nothing in the model is at or has the name of.
    fn new_ones(&self, owners: &Owners, rows: &HashMap<&Id, Row>, out: &mut Against) {
        let m = self.m;
        let mut all = vec![];
        let mut found_at: HashMap<(&Id, &str), &Id> = HashMap::new();
        for (r, p) in rows.values().filter(|r| matches!(r.state, State::Found(_))).filter_map(|r| Some((r, r.place.as_ref()?))) {
            let e = found_at.entry((&p.repository, &p.path)).or_insert(&r.object);
            *e = (&r.object).min(*e);
        }
        // the most inner thing that was found by its name in a folder around this one
        let around_it = |r: &Id, path: &str| -> Option<Id> {
            let ways = path.match_indices('/').map(|(i, _)| &path[..i]).chain([path]).collect::<Vec<_>>();
            ways.into_iter().rev().chain([""]).find_map(|w| found_at.get(&(r, w))).map(|o| (*o).clone())
        };
        for (r, t) in self.trees {
            // where something of the model was found, in whatever way
            let mut known: HashSet<&str> = rows.values().filter_map(|x| x.place.as_ref()).filter(|p| p.repository == *r).map(|p| p.path.as_str()).collect();
            known.extend(owners.paths(r).map(|p| p.0.as_str()));
            // what's inside of these is somewhere in the model, so their folders are known as well
            let mut around: HashSet<&str> = HashSet::new();
            for (p, mut l) in owners.paths(r) {
                if l.any(|o| m.objects.get(o).is_some_and(|o| o.kind.depth() > 0)) {
                    around.extend(p.match_indices('/').map(|(i, _)| &p[..i]));
                }
            }
            let built: HashSet<&str> = t.folders().filter(|(p, _)| !is_beside(p) && t.names(p).any(is_manifest)).map(|f| f.0.as_str()).collect();
            let has_built: HashSet<&str> = built.iter().flat_map(|p| p.match_indices('/').map(|(i, _)| &p[..i]).chain((!p.is_empty()).then_some(""))).collect();
            let each = t.folders().filter(|(p, _)| p.rsplit_once('/').is_some_and(|(up, _)| EACH.contains(&last(up).to_ascii_lowercase().as_str())) && !is_beside(p));
            let each = each.map(|f| f.0.as_str()).filter(|p| !built.contains(p) && !has_built.contains(p) && t.within(p).iter().any(|f| is_source(f)));
            let apps: Vec<&str> = built.iter().copied().chain(each).filter(|p| {
                let own = t.names(p).any(is_source) || t.folder(&joined(p, "src")).is_some();
                !has_built.contains(p) || own && !p.is_empty()
            }).collect();
            for p in apps.iter().copied().filter(|p| !known.contains(p) && !around.contains(p)) {
                let owner = owners.of(r, p, None).into_iter().next().or_else(|| around_it(r, p));
                let owner = owner.and_then(|o| m.objects.get(&o));
                // what's in a component is of no concern
                if owner.is_some_and(|o| !matches!(o.kind, ObjectKind::System | ObjectKind::App)) {
                    continue;
                }
                let (kind, subtype) = guessed(t, p);
                let kind = match owner {
                    Some(o) if o.kind == ObjectKind::App => ObjectKind::Component,
                    _ => kind,
                };
                let by = t.names(p).find(|n| is_manifest(n)).map_or_else(|| files_told(t.within(p).len()), Into::into);
                let folder = if p.is_empty() { m.landscape.code.repositories.get(r).map_or("", |r| last(&r.name)) } else { last(p) };
                let subtype = subtype.filter(|s| kind.subtypes().contains(s));
                all.push(New { repository: r.clone(), path: p.into(), kind, subtype, name: name_from(folder), parent: owner.map(|o| o.id.clone()), by });
            }
            // the parts of those apps that are in the model
            let built_at: HashSet<&str> = apps.iter().copied().collect();
            let mut had: HashSet<String> = all.iter().filter(|a: &&New| a.repository == *r).map(|a| a.path.clone()).collect();
            for x in rows.values().filter(|x| matches!(x.state, State::Found(By::Place | By::Name))) {
                let Some(p) = x.place.as_ref().filter(|p| p.repository == *r && t.is_folder(&p.path)) else { continue };
                if m.objects.get(&x.object).is_none_or(|o| o.kind != ObjectKind::App) {
                    continue;
                }
                let top = source_of(t, &p.path);
                for name in t.folder(&top).into_iter().flat_map(|f| &f.folders) {
                    let at = joined(&top, name);
                    let low = name.to_ascii_lowercase();
                    let n = t.within(&at).iter().filter(|f| is_source(f)).count();
                    let is = n > 1 && !GENERAL.contains(&low.as_str()) && !BESIDE.contains(&low.as_str()) && !name.starts_with(['.', '_']);
                    if is && !known.contains(at.as_str()) && !around.contains(at.as_str()) && !built_at.contains(at.as_str()) && had.insert(at.clone()) {
                        all.push(New { repository: r.clone(), path: at, kind: ObjectKind::Component, subtype: None, name: name_from(name), parent: Some(x.object.clone()), by: files_told(n) });
                    }
                }
                if all.len() > MOST_NEW * 4 {
                    break;
                }
            }
        }
        all.sort_by(|a, b| (a.kind, &a.repository, &a.path).cmp(&(b.kind, &b.repository, &b.path)));
        let passed = &m.landscape.code.passed;
        // what's in a folder that was left out goes with it
        let is_passed = |n: &New| {
            let ways = n.path.match_indices('/').map(|(i, _)| &n.path[..i]).chain([n.path.as_str()]);
            ways.into_iter().any(|w| passed.contains_key(&format!("{}:{w}", n.repository)))
        };
        (out.passed, out.new) = all.into_iter().partition(is_passed);
        out.new.truncate(MOST_NEW);
        out.passed.truncate(MOST_NEW);
    }
}

fn files_told(n: usize) -> String {
    if n == 1 { "1 file".into() } else { format!("{n} files") }
}

/// Where the parts of a program are: down through folders that have nothing else in them.
fn source_of(t: &Tree, app: &str) -> String {
    let ways = ["src/main/java", "src/main/kotlin", "src/main/scala", "src/app", "src", "internal", "app", "lib", "pkg"];
    let mut top = ways.iter().map(|w| joined(app, w)).find(|w| t.is_folder(w)).unwrap_or_else(|| app.into());
    for _ in 0..12 {
        match t.folder(&top) {
            Some(f) if f.files.is_empty() && f.folders.len() == 1 => top = joined(&top, &f.folders[0]),
            _ => break,
        }
    }
    top
}

/// What a folder seems to have in it: an app of some kind, or something that apps are made with.
fn guessed(t: &Tree, path: &str) -> (ObjectKind, Option<Subtype>) {
    let names: Vec<String> = t.names(path).map(str::to_ascii_lowercase).collect();
    let has = |n: &str| names.iter().any(|x| x == n);
    let starts = |n: &str| names.iter().any(|x| x.starts_with(n));
    let there = |p: &str| t.has(&joined(path, p));
    let up = path.rsplit_once('/').map_or("", |p| last(p.0)).to_ascii_lowercase();
    if there("AndroidManifest.xml") || there("android") && there("ios") || there("src/main/AndroidManifest.xml") || has("pubspec.yaml") {
        return (ObjectKind::App, Some(Subtype::MobileApp));
    }
    if ["next.config", "vite.config", "nuxt.config", "angular.json", "svelte.config", "astro.config"].iter().any(|n| starts(n)) || has("index.html") || there("public/index.html") || there("src/index.html") {
        return (ObjectKind::App, Some(Subtype::WebApp));
    }
    if matches!(up.as_str(), "functions" | "lambdas") {
        return (ObjectKind::App, Some(Subtype::Function));
    }
    let main = ["main.go", "main.rs", "main.py", "manage.py", "program.cs", "startup.cs", "server.js", "server.ts", "app.py", "wsgi.py", "config.ru"].iter().any(|n| has(n)) || there("src/main.rs")
        || there("src/server.ts") || there("src/main.ts");
    if has("dockerfile") || has("containerfile") || main || EACH.contains(&up.as_str()) {
        let subtype = match up.as_str() {
            "cmd" => None,
            "workers" => Some(Subtype::Job),
            _ if has("dockerfile") || has("containerfile") || matches!(up.as_str(), "services" | "microservices") => Some(Subtype::Service),
            _ => None,
        };
        return (ObjectKind::App, subtype);
    }
    if matches!(up.as_str(), "packages" | "libs" | "lib" | "crates" | "modules") {
        return (ObjectKind::Component, None);
    }
    (ObjectKind::App, None)
}

/// What there's to do so that the model has these. What has no parent is put into `parent`, or is a system of its own in the domain that's
/// shown first. Gives the commands and the new ids. Something whose name is taken there gets a number.
pub fn taken(m: &Model, g: &Graph, all: &[New], parents: &BTreeMap<String, Id>, new_id: &mut dyn FnMut() -> Id) -> (Vec<Command>, Vec<Id>) {
    let (mut commands, mut made) = (vec![], vec![]);
    let domain = m.landscape.default_domain.as_ref().and_then(|d| m.domains.get(d)).or_else(|| m.domains.values().next());
    let mut names: HashSet<(Id, String)> = HashSet::new();
    let mut by_path: HashMap<(&Id, &str), (Id, ObjectKind)> = HashMap::new();
    for n in all {
        let said = parents.get(&n.key()).or(n.parent.as_ref()).and_then(|p| m.objects.get(p));
        let root = said.is_some_and(|p| p.kind == ObjectKind::Root);
        // something that's taken over with it can be what it's in
        let beside = n.path.rmatch_indices('/').find_map(|(i, _)| by_path.get(&(&n.repository, &n.path[..i]))).cloned();
        let (parent, kind) = match (said, beside) {
            (Some(p), _) if root => (p.id.clone(), ObjectKind::System),
            (_, Some((id, k))) if n.kind.fits_in(k) => (id, n.kind),
            (Some(p), _) if n.kind.fits_in(p.kind) => (p.id.clone(), n.kind),
            (Some(p), _) => match [ObjectKind::App, ObjectKind::Component, ObjectKind::Code].into_iter().find(|k| k.fits_in(p.kind)) {
                Some(k) => (p.id.clone(), k),
                None => continue,
            },
            _ => match domain {
                Some(d) => (d.root.clone(), ObjectKind::System),
                None => continue,
            },
        };
        let of = said.map_or_else(|| domain.map(|d| d.id.clone()).unwrap_or_default(), |p| p.domain.clone());
        // neither beside another one of that name, nor in one
        let mut above: Vec<String> = m.above(&parent).iter().map(|o| plain_name(&o.name)).collect();
        above.extend(m.objects.get(&parent).filter(|o| o.kind != ObjectKind::Root).map(|o| plain_name(&o.name)));
        let taken = |name: &str| names.contains(&(parent.clone(), name.into())) || above.iter().any(|a| a == name) || g.children(&parent).iter().any(|c| m.objects.get(c).is_some_and(|c| plain_name(&c.name) == name));
        let name = if n.name.is_empty() { "Code".to_string() } else { n.name.clone() };
        let name = if taken(&plain_name(&name)) { crate::architecture::free_name(&name, taken) } else { name };
        names.insert((parent.clone(), plain_name(&name)));
        let id = new_id();
        let o = Object {
            id: id.clone(), name, kind, parent: Some(parent), domain: of, subtype: n.subtype.filter(|s| kind.subtypes().contains(s)),
            places: vec![Place { repository: n.repository.clone(), path: n.path.clone(), ..Default::default() }],
            ..Default::default()
        };
        by_path.insert((&n.repository, &n.path), (id.clone(), kind));
        commands.push(Command::Put { record: Record::Object(Arc::new(o)) });
        made.push(id);
    }
    (commands, made)
}
