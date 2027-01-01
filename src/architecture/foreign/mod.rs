//! Models that are written down for other tools: Structurizr's DSL, LikeC4 and the catalogue of Backstage. They're read from what their
//! documentation says of the formats, and only with files that were made for the tests. What comes of it goes through the same import as all
//! else. Nothing in the files is run, and no address in them is ever asked.

mod backstage;
mod likec4;
mod structurizr;
mod structurizr_out;

pub use structurizr_out::structurizr;

use super::c4_mermaid::{C4, Rel, Thing, View, write_file};
use super::hand::Shelf;
use super::import::{Issue, MOST_ROWS};
use super::{ObjectKind, Subtype, plain_name, technologies};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::Read;

/// How many files there can be in all, how large all of them are together, and how large one is.
pub const MOST_FILES: usize = 2000;
pub const MOST_IN_ALL: usize = 32 << 20;
const MOST_IN_ONE: usize = 8 << 20;
/// How much all views can show together, and how many things can be looked at to find out what's on them. A short file can ask for a lot.
const MOST_SHOWN: usize = 500_000;
const MOST_WORK: usize = 100_000_000;
/// So many of the same are told by themselves before they're only counted.
const TOLD: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Foreign {
    Structurizr,
    LikeC4,
    Backstage,
}

impl Foreign {
    pub fn name(self) -> &'static str {
        match self {
            Foreign::Structurizr => "Structurizr",
            Foreign::LikeC4 => "LikeC4",
            Foreign::Backstage => "Backstage",
        }
    }
}

/// The first lines that say anything, without comments.
fn first_lines(text: &str) -> Vec<&str> {
    let mut out = vec![];
    let mut inside = false;
    for l in text.trim_start_matches('\u{feff}').lines().take(3000).map(str::trim) {
        if inside || l.starts_with("/*") {
            inside = !l.contains("*/");
        } else if !l.is_empty() && !l.starts_with("//") && !l.starts_with('#') {
            out.push(l);
        }
        if out.len() == 60 {
            break;
        }
    }
    out
}

/// Which tool a text is for, by how it looks.
pub fn which(name: &str, text: &str) -> Option<Foreign> {
    let ending = name.rsplit('.').next().unwrap_or_default().to_ascii_lowercase();
    if matches!(ending.as_str(), "c4" | "likec4") {
        return Some(Foreign::LikeC4);
    }
    let l = first_lines(text);
    if l.iter().find(|l| !l.starts_with('!')).is_some_and(|l| l.split_whitespace().next() == Some("workspace") && (l.ends_with('{') || l.contains('"') || l.contains(" extends "))) {
        return Some(Foreign::Structurizr);
    }
    if text.contains("backstage.io/") && text.contains("apiVersion") {
        let own = |l: &&str| l.trim_start_matches(['"', '-', ' ', '{', '[']).starts_with("apiVersion") && l.contains("backstage.io/");
        if l.iter().any(own) || text.trim_start().starts_with(['{', '[']) {
            return Some(Foreign::Backstage);
        }
    }
    let begins = |w: &str| l.first().is_some_and(|l| l.split(|c: char| c.is_whitespace() || c == '{').next() == Some(w));
    let block = |w: &str| l.iter().any(|l| l.strip_prefix(w).is_some_and(|r| r.trim_start().starts_with('{')));
    (["specification", "model", "views", "deployment", "global"].iter().any(|w| begins(w) && block(w))).then_some(Foreign::LikeC4)
}

/// What a file can be called that somebody's model is in.
fn is_text(name: &str) -> bool {
    let e = name.rsplit('.').next().unwrap_or_default().to_ascii_lowercase();
    matches!(e.as_str(), "dsl" | "c4" | "likec4" | "yaml" | "yml" | "json" | "mmd")
}

/// The texts of a ZIP. All else in it is passed over, and so is what leads out of it. The error is one line.
pub fn unpacked(bytes: &[u8]) -> Result<BTreeMap<String, String>, String> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|_| "This isn't a ZIP that can be read.".to_string())?;
    if z.len() > 20_000 {
        return Err("There are too many files in it.".into());
    }
    let (mut out, mut size) = (BTreeMap::new(), 0);
    for i in 0..z.len() {
        let Ok(mut f) = z.by_index(i) else { continue };
        let Some(name) = super::hand::beside("", &f.name().map(|n| n.into_owned()).unwrap_or_default()).filter(|n| f.is_file() && is_text(n) && !n.split('/').any(|p| p.starts_with('.') || p == "node_modules" || p == "__MACOSX")) else { continue };
        let mut b = vec![];
        // what it says of its size isn't trusted
        f.by_ref().take(MOST_IN_ONE as u64 + 1).read_to_end(&mut b).map_err(|_| format!("{name} in it is damaged."))?;
        size += b.len();
        if b.len() > MOST_IN_ONE || size > MOST_IN_ALL {
            return Err(format!("What's in it is larger than {} MB.", MOST_IN_ALL >> 20));
        }
        if out.len() >= MOST_FILES {
            return Err(format!("There are more than {MOST_FILES} files in it."));
        }
        if let Ok(t) = String::from_utf8(b) {
            out.insert(name, t);
        }
    }
    if out.is_empty() { Err("There's no file with a model in it.".into()) } else { Ok(out) }
}

/// Which of several files to begin with: what was written by hand for this app, a workspace, or the first that's anything else.
pub fn main_of(files: &dyn Shelf) -> Option<String> {
    let mut all: Vec<(String, String)> = files.names().into_iter().filter(|n| is_text(n)).filter_map(|n| Some((n.clone(), files.text(&n).ok()?))).collect();
    all.sort_by_key(|(n, _)| (n.matches('/').count(), n.clone()));
    let hand = |n: &str, t: &str| super::hand::is_by_hand(t) && !n.is_empty();
    type Fits<'a> = &'a dyn Fn(&str, &str) -> bool;
    let order: [Fits; 6] = [
        &hand,
        &|n, t| n.ends_with("workspace.dsl") && which(n, t) == Some(Foreign::Structurizr),
        &|n, t| which(n, t) == Some(Foreign::Structurizr),
        &|n, t| which(n, t) == Some(Foreign::LikeC4),
        &|n, t| which(n, t) == Some(Foreign::Backstage),
        &|_, t| super::is_c4(t) || t.contains(super::FORMAT),
    ];
    order.iter().find_map(|f| all.iter().find(|(n, t)| f(n, t))).map(|a| a.0.clone())
}

/// Reads a text and what belongs to it.
pub(super) fn read(what: Foreign, main: &str, files: &dyn Shelf) -> C4 {
    let mut m = Making::default();
    match what {
        Foreign::Structurizr => structurizr::read(&mut m, main, files),
        Foreign::LikeC4 => likec4::read(&mut m, main, files),
        Foreign::Backstage => backstage::read(&mut m, main, files),
    }
    m.finished()
}

/// What's read so far.
#[derive(Default)]
struct Making {
    out: C4,
    things: BTreeMap<String, Thing>,
    order: Vec<String>,
    relations: Vec<Rel>,
    /// How often something of a kind wasn't taken over, by what's said of it.
    left: BTreeMap<String, usize>,
    /// The description of domains, by their names.
    domains: BTreeMap<String, String>,
    shown: usize,
    work: usize,
    /// Whether there's more than can be taken over, which is said once.
    full: bool,
}

impl Making {
    fn wrong(&mut self, file: &str, line: usize, message: impl Into<String>) {
        if self.out.issues.len() < 500 {
            self.out.issues.push(Issue { file: file.into(), line: Some(line), message: message.into(), ..Default::default() });
        }
    }

    /// Says that something isn't taken over, and why. The same is only told a few times.
    fn note(&mut self, file: &str, line: usize, message: impl Into<String>) {
        let message = message.into();
        // what's in quotes differs from one to the next
        let kind: String = message.split('“').enumerate().map(|(i, p)| if i == 0 { p } else { p.split_once('”').map_or(p, |p| p.1) }).collect();
        let n = self.left.entry(kind.clone()).or_default();
        *n += 1;
        if *n <= TOLD {
            self.out.notes.push(Issue { file: file.into(), line: Some(line), path: kind, message });
        }
    }

    fn put(&mut self, id: &str, t: Thing) {
        if self.things.len() >= MOST_ROWS {
            if self.things.len() == MOST_ROWS {
                self.wrong(&t.file.clone(), t.line, format!("There's more than {MOST_ROWS} things in it."));
            }
            return;
        }
        if self.things.insert(id.into(), t).is_none() {
            self.order.push(id.into());
        }
    }

    /// Says that there's too much of something. Nothing is imported then.
    fn too_much(&mut self, file: &str, line: usize, message: String) {
        if !std::mem::replace(&mut self.full, true) {
            self.wrong(file, line, message);
        }
    }

    /// Notes that so many things are looked at for a view. Gives false once that's too much.
    fn may_look(&mut self, file: &str, line: usize, n: usize) -> bool {
        self.work = self.work.saturating_add(n);
        if self.work > MOST_WORK {
            self.too_much(file, line, "There are too many views of too much in it.".into());
        }
        !self.full
    }

    /// Adds a diagram, unless all of them together show too much.
    fn show(&mut self, file: &str, line: usize, v: View) {
        self.shown += v.objects.len() + v.connections.len();
        if self.shown > MOST_SHOWN {
            return self.too_much(file, line, format!("All views together show more than {MOST_SHOWN} things."));
        }
        self.out.views.push(v);
    }

    /// Adds a connection. One without a name of its own is known by its ends, and by which of several between these it is.
    fn join(&mut self, id: Option<String>, mut r: Rel, count: &mut HashMap<(String, String), usize>) {
        if self.relations.len() >= MOST_ROWS {
            return self.too_much(&r.file, r.line, format!("There's more than {MOST_ROWS} connections in it."));
        }
        let n = count.entry((r.from.clone(), r.to.clone())).or_default();
        *n += 1;
        let own = if *n == 1 { format!("{} -> {}", r.from, r.to) } else { format!("{} -> {} #{n}", r.from, r.to) };
        r.id = id.unwrap_or(own);
        self.relations.push(r);
    }

    fn finished(mut self) -> C4 {
        for (kind, n) in &self.left {
            if *n > TOLD {
                self.out.notes.push(Issue { path: kind.clone(), message: format!("And {} more like this: {kind}", n - TOLD), ..Default::default() });
            }
        }
        for i in &mut self.out.notes {
            i.path = String::new();
        }
        self.unlike();
        // what can't be between two things here
        let things = &self.things;
        let mut left = vec![];
        self.relations.retain(|r| {
            let within = |a: &str, b: &str| { let mut up = Some(a.to_string()); for _ in 0..100 { match up { Some(u) if u == b => return true, Some(u) => up = things.get(&u).and_then(|t| t.parent.clone()), None => return false } } false };
            let bad = within(&r.from, &r.to) || within(&r.to, &r.from);
            if bad {
                left.push((r.file.clone(), r.line, format!("“{} -> {}” is between something and what it's in, which can't be connected here.", r.from, r.to)));
            }
            !bad
        });
        left.into_iter().for_each(|(f, l, m)| self.note(&f, l, m));
        if self.out.issues.is_empty() {
            write_file(&mut self.out, &self.order, &self.things, &self.relations);
            if !self.domains.is_empty() {
                self.out.file["domains"] = self.domains.iter().map(|(n, d)| serde_json::json!({ "id": format!("domain {}", plain_name(n)), "name": n, "description": d })).collect();
            }
        }
        self.out
    }

    /// Two things in the same place can't have the same name here, and nothing can have that of what it's in.
    fn unlike(&mut self) {
        let mut taken: HashSet<(String, bool, String)> = HashSet::new();
        for id in self.order.clone() {
            let Some(t) = self.things.get(&id) else { continue };
            if t.kind == ObjectKind::Instance {
                continue;
            }
            let group = t.kind == ObjectKind::Group;
            let place = if group { t.group_parent.clone() } else { t.parent.clone().or_else(|| t.environment.clone()) }.unwrap_or_default();
            let mut above = HashSet::new();
            let mut up = if group { t.group_parent.clone() } else { t.parent.clone() };
            for _ in 0..100 {
                let Some(p) = up.and_then(|u| self.things.get(&u)) else { break };
                above.insert(plain_name(&p.name));
                up = if group { p.group_parent.clone() } else { p.parent.clone() };
            }
            let own = plain_name(&t.name);
            let fine = |n: &str| !above.contains(n) && !taken.contains(&(place.clone(), group, n.to_string()));
            let (file, line, was) = (t.file.clone(), t.line, t.name.clone());
            if !fine(&own) {
                let name = super::free_name(&was, |n| !fine(n));
                taken.insert((place, group, plain_name(&name)));
                self.note(&file, line, format!("“{was}” is called “{name}” here, as something there already has its name."));
                if let Some(t) = self.things.get_mut(&id) {
                    t.name = name;
                }
            } else {
                taken.insert((place, group, own));
            }
        }
        // what runs somewhere has the name of what it's of
        let names: HashMap<String, String> = self.things.iter().map(|(i, t)| (i.clone(), t.name.clone())).collect();
        for t in self.things.values_mut().filter(|t| t.kind == ObjectKind::Instance) {
            if let Some(n) = t.of.as_ref().and_then(|o| names.get(o)) {
                t.name = n.clone();
            }
        }
    }
}

/// Whether a word says that something keeps or passes on data, and what kind of a store that is.
fn store_word(s: &str) -> Option<Option<Subtype>> {
    let words: BTreeSet<String> = plain_name(s).split(|c: char| !c.is_alphanumeric()).map(Into::into).collect();
    let has = |l: &[&str]| l.iter().any(|w| words.contains(*w));
    match () {
        _ if has(&["queue", "queues", "pipe"]) => Some(Some(Subtype::Queue)),
        _ if has(&["topic", "topics", "stream", "eventbus"]) => Some(Some(Subtype::Topic)),
        _ if has(&["cache"]) => Some(Some(Subtype::Cache)),
        _ if has(&["database", "databases", "db", "cylinder"]) => Some(Some(Subtype::Database)),
        _ if has(&["bucket", "buckets", "filesystem", "blob"]) => Some(Some(Subtype::FileStorage)),
        _ if has(&["storage", "store", "datastore"]) => Some(None),
        _ => None,
    }
}

/// The same by what it's made with. Only databases and what passes on messages say so.
fn store_technology(s: &str) -> Option<Option<Subtype>> {
    let of = |n: &str| {
        let k = technologies::CATALOG.iter().find(|k| plain_name(k.name) == plain_name(n))?;
        match k.category {
            "Database" => Some(None),
            "Messaging" => Some((k.key != "kafka").then_some(Subtype::Queue)),
            _ => None,
        }
    };
    s.split(',').find_map(|n| of(n.trim()))
}
