//! Reads what somebody wrote by hand, and tells what it'd change and what's wrong with it, each with its file and line.

use super::names::{Found, Names};
use super::node::{Doc, Node};
use super::write::{ARROW, AllNames};
use super::{KEY, MOST_FILES, MOST_IN_ALL, Shelf, VERSION, beside};
use crate::architecture::code::{Glob, Place, repository_named, tidy, typed};
use crate::architecture::import::{Action, Import, Issue, Known, MOST_ROWS, Row, is_plain_link, parse_as};
use crate::architecture::rules::{Check, Except, Rule, What};
use crate::architecture::{
    Command, Connection, Decision, Diagram, DiagramGroup, Direction, Domain, EdgeView, Environment, Flow, Id, Inside, Kind, Level, Link, Model, Object, ObjectKind, Path, Placement, Record, Route, Step,
    StepKind, Tag, TagGroup, Team, Technology, domain_records, draw_lines, plain_name, plan, redacted, technologies, tried, view,
};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

mod views;

/// What to do with what's in the model and in none of the files.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Gone {
    #[default]
    Keep,
    /// It's taken out, but only if it isn't a lot of all there is. A file that was cut off would do much harm else.
    TakeOut,
    /// However much it is.
    Force,
}

/// From so many on, and from more than such a part of all of a kind, it's asked whether they're really to go.
const MANY: usize = 6;
const PART: usize = 4;

/// Where to begin, and the files there are.
pub struct Source<'a> {
    pub main: &'a str,
    pub shelf: &'a dyn Shelf,
}

/// The lists that something can have in it, with the kinds of what's in these.
pub const INSIDE: &[(ObjectKind, &str)] = &[
    (ObjectKind::App, "apps"), (ObjectKind::Store, "stores"), (ObjectKind::Component, "components"), (ObjectKind::Code, "code"), (ObjectKind::Infrastructure, "infrastructure"),
    (ObjectKind::Node, "nodes"), (ObjectKind::Instance, "runs"),
];

/// All that can be said of an object.
pub const FIELDS: &[&str] = &[
    "id", "name", "kind", "count", "external", "status", "caption", "description", "owner", "technologies", "icon", "tags", "groups", "links", "at", "locked", "handles", "uses", "in", "of", "apps",
    "stores", "components", "code", "infrastructure", "nodes", "runs",
];
/// And of a connection.
pub const LINE_FIELDS: &[&str] = &["id", "from", "to", "name", "via", "direction", "relation", "status", "description", "technologies", "tags", "links", "handles"];
const TOP: &[&str] = &[
    KEY, "include", "name", "description", "words", "domain", "first", "domains", "teams", "tags", "technologies", "repositories", "people", "systems", "groups", "apps", "stores", "components", "code",
    "connections", "environments", "diagrams", "flows", "decisions", "rules",
];

/// The connection that a step is about if nobody says so: the only one between the two, and back for an answer.
pub fn only_line(n: &AllNames, m: &Model, from: Option<&Id>, to: Option<&Id>, answer: bool) -> Option<Id> {
    let (a, b) = (from?.clone(), to?.clone());
    let all = |a: &Id, b: &Id| n.lines.get(&(a.clone(), b.clone())).map_or(&[][..], Vec::as_slice);
    let both = |l: &&(Id, String)| m.connections.get(&l.0).is_some_and(|c| c.direction == Direction::Both);
    let along: Vec<&Id> = if answer { all(&b, &a).iter().map(|l| &l.0).collect() } else { all(&a, &b).iter().chain(all(&b, &a).iter().filter(both)).map(|l| &l.0).collect() };
    match along[..] {
        [one] => Some(one.clone()),
        _ => None,
    }
}

/// What `A -> B: Something` says in a step.
pub fn told_way(n: &AllNames, s: &str) -> Option<(Id, Id, String)> {
    for (i, _) in s.match_indices(ARROW).take(20) {
        let Found::One(from) = n.object(&s[..i], None) else { continue };
        let rest = &s[i + ARROW.len()..];
        let ends = std::iter::once((rest, "")).chain(rest.match_indices(": ").take(20).map(|(j, _)| (&rest[..j], &rest[j + 2..])));
        for (to, title) in ends {
            if let Found::One(to) = n.object(to, None) {
                return Some((from, to, title.into()));
            }
        }
    }
    None
}

/// What something is in.
#[derive(Clone)]
enum Up<'a> {
    Domain(Id),
    /// A group in another one, with the domain of both.
    Group(Id, Id),
    Object(Id),
    Environment(Id),
    /// It's said by a name that isn't known yet.
    Waits(Node<'a>),
}

/// Something in a list, before it's known what it is in the model.
struct Item<'a> {
    kind: ObjectKind,
    name: String,
    n: Node<'a>,
    up: Up<'a>,
}

/// The same once it's known.
struct Known1<'a> {
    kind: ObjectKind,
    name: String,
    n: Node<'a>,
    parent: Id,
    domain: Id,
    group_parent: Option<Id>,
    old: Option<Arc<Object>>,
}

struct Reader<'a, 'b> {
    m: &'a Model,
    known: Known,
    new_id: &'b mut dyn FnMut() -> Id,
    time: i64,
    out: Import,
    commands: Vec<Command>,
    /// Where each record is written down.
    from: HashMap<Id, Node<'a>>,
    count: usize,
    technologies: HashMap<String, Id>,
    teams: HashMap<String, Id>,
    tags: Names,
    domains: HashMap<String, Id>,
    environments: HashMap<String, Id>,
    repositories: HashMap<String, Id>,
    /// What the domains are called, as it's written.
    domain_names: HashMap<Id, String>,
    /// Where each name in something is written down.
    told: HashMap<(Id, bool, String), String>,
    /// The roots of domains, also of new ones.
    roots: HashMap<Id, Id>,
    objects: BTreeMap<Id, Known1<'a>>,
    order: Vec<Id>,
    /// Lists that are whole: what they're in, and of which kind they are.
    whole: HashSet<(Id, ObjectKind)>,
    /// Kinds of records of which there's a list.
    listed: HashSet<Kind>,
    /// Objects whose connections are all written down, and whether all are.
    lined: HashSet<Id>,
    /// What something in the files refers to by its name.
    meant: HashSet<Id>,
}

fn clean(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn is_empty(v: &Value) -> bool {
    match v {
        Value::Null | Value::Bool(false) => true,
        Value::String(s) => s.is_empty(),
        Value::Array(l) => l.is_empty(),
        Value::Object(o) => o.is_empty(),
        _ => false,
    }
}

/// The fields that differ from how they are. What's empty is as if it weren't there.
fn differing(was: &Value, want: Vec<(&'static str, Value)>, usual: &[(&str, &str)]) -> Map<String, Value> {
    let is_usual = |k: &str, v: &Value| usual.iter().any(|(a, b)| *a == k && v == *b) || is_empty(v);
    let mut out = Map::new();
    for (k, v) in want {
        let old = was.get(k).cloned().unwrap_or(Value::Null);
        let same = old == v || is_usual(k, &old) && is_usual(k, &v) || matches!((&old, &v), (Value::String(a), Value::String(b)) if redacted(a) == *b);
        if !same {
            out.insert(k.into(), if is_usual(k, &v) { Value::Null } else { v });
        }
    }
    out
}

const USUAL: &[(&str, &str)] = &[("status", "live"), ("status", "draft"), ("direction", "outgoing"), ("words", "app")];

fn inner(r: &impl serde::Serialize) -> Value {
    serde_json::to_value(r).unwrap_or_default()
}

impl<'a> Reader<'a, '_> {
    fn wrong(&mut self, n: &Node, message: impl Into<String>) {
        let i = n.issue(message.into());
        // some are looked at twice
        if self.out.issues.len() < 1000 && !self.out.issues.iter().rev().take(100).any(|x| *x == i) {
            self.out.issues.push(i);
        }
    }

    fn row(&mut self, n: &Node, kind: Kind, name: &str, action: Action) {
        self.out.rows.push(Row { path: n.place(), kind, name: name.into(), action });
    }

    /// Notes where a record is written down. The second time it's an error.
    fn once(&mut self, n: &Node<'a>, id: &Id, name: &str) -> bool {
        self.count += 1;
        if self.count > MOST_ROWS {
            if self.count == MOST_ROWS + 1 {
                self.wrong(n, format!("There's more than {MOST_ROWS} things in it."));
            }
            return false;
        }
        if let Some(x) = self.from.get(id) {
            let place = x.place();
            self.wrong(n, format!("“{name}” is at {place} already. Each thing has one place."));
            return false;
        }
        self.from.insert(id.clone(), n.clone());
        true
    }

    fn patch(&mut self, kind: Kind, id: &Id, fields: Map<String, Value>) -> Action {
        if fields.is_empty() || self.known == Known::Keep {
            return Action::Keep;
        }
        self.commands.push(Command::Patch { kind, id: id.clone(), fields });
        Action::Update
    }

    fn add(&mut self, r: Record) {
        self.commands.push(Command::Put { record: r });
    }

    /// Says what can't be there, so that a mistake in writing isn't passed over.
    fn only(&mut self, n: &Node, known: &[&str]) {
        if let Some(o) = n.v.as_object() {
            for k in o.keys().filter(|k| !known.contains(&k.as_str())) {
                let near = known.iter().find(|w| w.len() > 3 && (w.starts_with(k.as_str()) || k.starts_with(*w)));
                let hint = near.map(|w| format!(" Is it `{w}`?")).unwrap_or_default();
                if let Some(x) = n.get(k) {
                    self.wrong(&x, format!("There's nothing called `{k}` here.{hint}"));
                }
            }
        }
    }

    fn text(&mut self, n: &Node, key: &str) -> Option<String> {
        let x = n.get(key)?;
        if x.is_nothing() {
            return Some(String::new());
        }
        match x.text() {
            Some(s) if s.len() > 100_000 => {
                self.wrong(&x, "This text is too long.");
                None
            }
            Some(s) => Some(s),
            None => {
                self.wrong(&x, "This has to be a text.");
                None
            }
        }
    }

    fn number(&mut self, n: &Node, key: &str) -> Option<u32> {
        let x = n.get(key)?;
        let v = x.text().and_then(|t| t.trim().parse::<u32>().ok()).filter(|v| *v > 0);
        if v.is_none() && !x.is_nothing() {
            self.wrong(&x, "This has to be a number from 1 on.");
        }
        v
    }

    fn flag(&mut self, n: &Node, key: &str) -> Option<bool> {
        let x = n.get(key)?;
        match x.text().as_deref() {
            Some("true" | "yes") => Some(true),
            Some("false" | "no") => Some(false),
            None if x.is_nothing() => Some(false),
            _ => {
                self.wrong(&x, "This has to be `true` or `false`.");
                None
            }
        }
    }

    /// One of some words.
    fn word<T: serde::de::DeserializeOwned>(&mut self, n: &Node, key: &str, what: &str) -> Option<Value> {
        let x = n.get(key)?;
        if x.is_nothing() {
            return Some(Value::Null);
        }
        let v = json!(x.text().unwrap_or_default().trim().replace(' ', "-").to_lowercase());
        if serde_json::from_value::<T>(v.clone()).is_ok() {
            return Some(v);
        }
        self.wrong(&x, format!("“{}” isn't {what}.", x.text().unwrap_or_default()));
        None
    }

    /// One value or a list of them.
    fn list(&mut self, n: &Node<'a>, key: &str) -> Option<Vec<(String, Node<'a>)>> {
        let x = n.get(key)?;
        if x.is_nothing() {
            return Some(vec![]);
        }
        if !x.is_list() {
            return match x.text() {
                Some(t) => Some(vec![(t, x)]),
                None => {
                    self.wrong(&x, "This has to be a list.");
                    None
                }
            };
        }
        let mut out = vec![];
        for i in x.items() {
            match i.text() {
                Some(t) => out.push((t, i)),
                None => self.wrong(&i, "This has to be a text."),
            }
        }
        Some(out)
    }

    /// The things in a list, however it's written: names with what's said of each, names alone, or parts with a `name`.
    fn things(&mut self, n: &Node<'a>) -> Vec<(String, Node<'a>)> {
        let mut out: Vec<(String, Node<'a>)> = vec![];
        if n.is_map() {
            out.extend(n.entries().into_iter().map(|(k, x)| (clean(k), x)));
        } else if n.is_list() {
            for i in n.items() {
                if let Some(t) = i.text() {
                    // nothing but its name is said, which isn't something about it
                    out.push((clean(&t), i.bare()));
                } else if let Some(t) = i.get("name").and_then(|x| x.text()) {
                    out.push((clean(&t), i));
                } else {
                    self.wrong(&i, "It has to have a `name`.");
                }
            }
        } else if !n.is_nothing() {
            self.wrong(n, "Names are expected here, each with what's said of it.");
        }
        out.retain(|(k, x)| {
            if k.is_empty() {
                self.wrong(x, "A name can't be empty.");
            }
            !k.is_empty()
        });
        out
    }

    fn refer(&mut self, n: &Node, s: &str, f: Found) -> Option<Id> {
        match f {
            Found::One(id) => {
                self.meant.insert(id.clone());
                return Some(id);
            }
            Found::None => self.wrong(n, format!("There's nothing called “{s}”.")),
            Found::Several(l) => self.wrong(n, format!("“{s}” could be {}. Write which one.", l.join(" or "))),
        }
        None
    }

    /// Something that's only known by its name, such as a team.
    fn plain(&mut self, n: &Node, s: &str, what: &str, of: fn(&Self) -> &HashMap<String, Id>) -> Option<Id> {
        let id = of(self).get(&plain_name(s)).cloned();
        self.meant.extend(id.clone());
        if id.is_none() {
            // after a few nobody needs a hint any more, and looking for it takes long where there are many
            let near = of(self).keys().take(if self.out.issues.len() < 50 { usize::MAX } else { 0 }).find(|k| k.chars().filter(|c| c.is_alphanumeric()).eq(plain_name(s).chars().filter(|c| c.is_alphanumeric()))).cloned();
            let hint = near.map(|n| format!(" Is it “{n}”?")).unwrap_or_default();
            self.wrong(n, format!("There's no {what} called “{s}”.{hint}"));
        }
        id
    }

    /// A technology. One that the app knows is added when it's used.
    fn technology(&mut self, n: &Node, s: &str) -> Option<Id> {
        /// Those of the catalog by their names and keys, as plain_name has them.
        static KNOWN: std::sync::LazyLock<HashMap<String, usize>> = std::sync::LazyLock::new(|| {
            let mut all = HashMap::new();
            technologies::CATALOG.iter().enumerate().for_each(|(i, k)| [plain_name(k.name), k.key.to_string()].into_iter().for_each(|n| { all.entry(n).or_insert(i); }));
            all
        });
        let plain = plain_name(s);
        if let Some(id) = self.technologies.get(&plain) {
            self.meant.insert(id.clone());
            return Some(id.clone());
        }
        if let Some(k) = KNOWN.get(&plain).map(|i| &technologies::CATALOG[*i]) {
            if let Some(id) = self.technologies.get(&plain_name(k.name)) {
                self.meant.insert(id.clone());
                return Some(id.clone());
            }
            let id = (self.new_id)();
            self.technologies.insert(plain_name(k.name), id.clone());
            self.technologies.insert(plain, id.clone());
            self.add(Record::Technology(Arc::new(k.record(id.clone()))));
            self.row(n, Kind::Technology, k.name, Action::New);
            return Some(id);
        }
        self.plain(n, s, "technology", |r| &r.technologies)
    }

    fn links(&mut self, n: &Node<'a>, was: &[Link]) -> Option<Value> {
        let x = n.get("links")?;
        let mut all: Vec<(String, String)> = vec![];
        let items = if x.is_list() { x.items() } else if x.is_nothing() { vec![] } else { vec![x.clone()] };
        for i in items {
            let link = match (i.text(), i.v.as_object()) {
                (Some(t), _) => (String::new(), t),
                (None, Some(o)) if o.contains_key("url") => (i.get("name").and_then(|n| n.text()).unwrap_or_default(), i.get("url").and_then(|n| n.text()).unwrap_or_default()),
                (None, Some(o)) if o.len() == 1 => o.iter().next().map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_string())).unwrap_or_default(),
                _ => {
                    self.wrong(&i, "A link is an address, or a name with an address behind it.");
                    continue;
                }
            };
            if !is_plain_link(&link.1) {
                self.wrong(&i, format!("`{}` can't be a link.", link.1.chars().take(60).collect::<String>()));
                continue;
            }
            all.push(link);
        }
        let same = |l: &[(String, String)]| l.len() == all.len() && l.iter().zip(&all).all(|(a, b)| a == b);
        let now: Vec<(String, String)> = was.iter().map(|l| (l.name.clone(), l.url.clone())).collect();
        let shared: Vec<(String, String)> = crate::architecture::shared_links(was).into_iter().map(|l| (l.name, l.url)).collect();
        if same(&now) || same(&shared) {
            return None;
        }
        let made: Vec<Link> = all.into_iter().map(|(name, url)| Link { id: (self.new_id)(), name, url, extra: Map::new() }).collect();
        Some(inner(&made))
    }

    fn places(&mut self, n: &Node<'a>, was: &[Place]) -> Option<Value> {
        let x = n.get("at")?;
        let items = if x.is_list() { x.items() } else if x.is_nothing() { vec![] } else { vec![x.clone()] };
        let mut all: Vec<Place> = vec![];
        for i in items {
            let mut p = Place::default();
            let mut fine = true;
            if let Some(t) = i.text() {
                match typed(&t) {
                    Some((path, line)) => (p.path, p.line) = (path, line),
                    None => fine = false,
                }
            } else {
                self.only(&i, &["repository", "branch", "path", "line"]);
                match tidy(&self.text(&i, "path").unwrap_or_default()) {
                    Some(path) => p.path = path,
                    None => fine = false,
                }
                p.branch = self.text(&i, "branch").unwrap_or_default();
                p.line = self.number(&i, "line");
            }
            if !fine {
                self.wrong(&i, "This isn't a place in a repository. It begins at the top of that, as in `services/api`.");
                continue;
            }
            let said = i.get("repository").and_then(|r| r.text());
            p.repository = match (said, self.repositories.len()) {
                (Some(r), _) => match self.repositories.get(&plain_name(&r)).cloned().or_else(|| repository_named(self.m, &r)) {
                    Some(id) => id,
                    None => {
                        self.wrong(&i, format!("There's no repository called “{r}”. They're listed below `repositories`."));
                        continue;
                    }
                },
                (None, 1) => self.repositories.values().next().cloned().unwrap_or_default(),
                (None, 0) => {
                    self.wrong(&i, "There's no repository yet. They're listed below `repositories`.");
                    continue;
                }
                _ => {
                    self.wrong(&i, "It has to say which `repository` it's in, as there are several.");
                    continue;
                }
            };
            all.push(p);
        }
        let bare = |l: &[Place]| l.iter().map(|p| (p.repository.clone(), p.branch.clone(), p.path.clone(), p.line)).collect::<Vec<_>>();
        // those in a repository that's gone aren't written, and stay
        let (known, gone): (Vec<Place>, Vec<Place>) = was.iter().cloned().partition(|p| self.m.landscape.code.repositories.contains_key(&p.repository));
        (bare(&known) != bare(&all)).then(|| inner(&[all, gone].concat()))
    }

    // ------------------------------------------------------------------------- what's of the whole

    fn landscape(&mut self, docs: &[Node<'a>]) {
        let m = self.m;
        let l = &m.landscape;
        let mut want: Vec<(&'static str, Value)> = vec![];
        for n in docs {
            for k in ["name", "description"] {
                if let Some(t) = self.text(n, k) {
                    let t = if k == "name" { clean(&t) } else { t };
                    if want.iter().any(|w| w.0 == k) {
                        self.wrong(&n.get(k).unwrap_or(n.clone()), format!("`{k}` is said in another file already."));
                    } else if k == "name" && t.is_empty() {
                        self.wrong(n, "The name can't be empty.");
                    } else {
                        want.push((k, json!(t)));
                    }
                }
            }
            if let Some(v) = self.word::<crate::architecture::Words>(n, "words", "`app` or `c4`") {
                want.push(("words", v));
            }
            if let Some(d) = self.text(n, "first").filter(|d| !d.is_empty()) {
                let at = n.get("first").unwrap_or(n.clone());
                if let Some(id) = self.plain(&at, &d, "domain", |r| &r.domains) {
                    want.push(("defaultDomain", json!(id)));
                }
            }
        }
        let f = differing(&inner(&**l), want, USUAL);
        if !f.is_empty() {
            let name = l.name.clone();
            let act = self.patch(Kind::Landscape, &l.id, f);
            if let Some(n) = docs.first() {
                self.row(n, Kind::Landscape, &name, act);
            }
        }
    }

    fn teams(&mut self, n: &Node<'a>) {
        self.listed.insert(Kind::Team);
        for (name, x) in self.things(n) {
            let old = self.teams.get(&plain_name(&name)).and_then(|t| self.m.teams.get(t)).cloned();
            let id = old.as_ref().map_or_else(&mut *self.new_id, |t| t.id.clone());
            if !self.once(&x, &id, &name) {
                continue;
            }
            self.teams.insert(plain_name(&name), id.clone());
            self.only(&x, &["name", "color", "description"]);
            let mut want = vec![("name", json!(name))];
            ["color", "description"].into_iter().for_each(|k| want.extend(self.text(&x, k).map(|t| (k, json!(t)))));
            let act = match old {
                Some(t) => { let f = differing(&inner(&*t), want, &[]); self.patch(Kind::Team, &id, f) }
                None => {
                    let get = |k: &str| want.iter().find(|w| w.0 == k).and_then(|w| w.1.as_str()).unwrap_or_default().to_string();
                    self.add(Record::Team(Arc::new(Team { id, name: name.clone(), color: get("color"), description: get("description"), ..Default::default() })));
                    Action::New
                }
            };
            self.row(&x, Kind::Team, &name, act);
        }
    }

    fn tags(&mut self, n: &Node<'a>, groups: &mut HashMap<String, Id>, tags: &mut Vec<(Id, Vec<String>)>) {
        self.listed.insert(Kind::TagGroup);
        let mut there: HashMap<(&str, String), &Arc<Tag>> = HashMap::new();
        let mut last: HashMap<&str, f64> = HashMap::new();
        for t in self.m.tags.values() {
            there.entry((&t.group, plain_name(&t.name))).or_insert(t);
            let l = last.entry(&t.group).or_default();
            *l = l.max(t.order + 1.0);
        }
        for (i, (name, x)) in self.things(n).into_iter().enumerate() {
            let old = groups.get(&plain_name(&name)).and_then(|g| self.m.tag_groups.get(g)).cloned();
            let id = old.as_ref().map_or_else(&mut *self.new_id, |t| t.id.clone());
            if !self.once(&x, &id, &name) {
                continue;
            }
            groups.insert(plain_name(&name), id.clone());
            let full = x.get("tags").filter(|t| t.is_map() || t.is_list());
            let icon = if full.is_some() { self.only(&x, &["name", "icon", "tags"]); self.text(&x, "icon") } else { None };
            let act = match &old {
                Some(g) => { let f = differing(&inner(&**g), [vec![("name", json!(name))], icon.map(|i| ("icon", json!(i))).into_iter().collect()].concat(), &[]); self.patch(Kind::TagGroup, &id, f) }
                None => {
                    let order = self.m.tag_groups.values().map(|g| g.order + 1.0).fold(0.0, f64::max) + i as f64;
                    self.add(Record::TagGroup(Arc::new(TagGroup { id: id.clone(), name: name.clone(), icon: icon.unwrap_or_default(), order, ..Default::default() })));
                    Action::New
                }
            };
            self.row(&x, Kind::TagGroup, &name, act);
            let list = full.unwrap_or_else(|| x.clone());
            for (j, (tag, t)) in self.things(&list).into_iter().enumerate() {
                let old = there.get(&(id.as_str(), plain_name(&tag))).copied().cloned();
                let tid = old.as_ref().map_or_else(&mut *self.new_id, |t| t.id.clone());
                if !self.once(&t, &tid, &tag) {
                    continue;
                }
                let color = match t.text() {
                    Some(c) => Some(c),
                    None => {
                        self.only(&t, &["name", "color"]);
                        self.text(&t, "color")
                    }
                };
                let act = match old {
                    Some(o) => { let f = differing(&inner(&*o), [vec![("name", json!(tag))], color.map(|c| ("color", json!(c))).into_iter().collect()].concat(), &[]); self.patch(Kind::Tag, &tid, f) }
                    None => {
                        let order = last.get(id.as_str()).copied().unwrap_or_default() + j as f64;
                        self.add(Record::Tag(Arc::new(Tag { id: tid.clone(), name: tag.clone(), group: id.clone(), color: color.unwrap_or_default(), order, ..Default::default() })));
                        tags.push((tid, vec![name.clone(), tag.clone()]));
                        Action::New
                    }
                };
                self.row(&t, Kind::Tag, &tag, act);
            }
        }
    }

    fn technology_list(&mut self, n: &Node<'a>) {
        self.listed.insert(Kind::Technology);
        for (name, x) in self.things(n) {
            let known = technologies::CATALOG.iter().find(|k| plain_name(k.name) == plain_name(&name));
            let old = self.technologies.get(&plain_name(&name)).and_then(|t| self.m.technologies.get(t)).cloned();
            let id = old.as_ref().map_or_else(&mut *self.new_id, |t| t.id.clone());
            if !self.once(&x, &id, &name) {
                continue;
            }
            self.technologies.insert(plain_name(&name), id.clone());
            self.only(&x, &["name", "description", "url", "docs", "news", "icon", "area", "ring", "why"]);
            let mut want = vec![("name", json!(name))];
            for k in ["description", "url", "docs", "news", "icon"] {
                if k == "icon" && old.as_ref().is_some_and(|t| t.custom) {
                    continue;
                }
                want.extend(self.text(&x, k).map(|t| (k, json!(t))));
            }
            want.extend(self.word::<crate::architecture::radar::Area>(&x, "area", "languages, frameworks, data or infrastructure").map(|v| ("area", v)));
            if let Some(ring) = self.word::<crate::architecture::radar::Ring>(&x, "ring", "adopt, trial, assess or hold") {
                let why = self.text(&x, "why");
                let was = old.as_ref().and_then(|t| t.verdict.clone());
                let same = was.as_ref().is_some_and(|v| json!(v.ring) == ring && why.as_ref().is_none_or(|w| *w == v.reason || redacted(&v.reason) == *w));
                if !same && !(ring.is_null() && was.is_none()) {
                    want.push(("verdict", if ring.is_null() { Value::Null } else { json!({ "ring": ring, "reason": why.unwrap_or_default(), "time": self.time }) }));
                }
            }
            let act = match old {
                Some(t) => { let f = differing(&inner(&*t), want, &[]); self.patch(Kind::Technology, &id, f) }
                None => {
                    let mut v = inner(&known.map_or_else(|| Technology { id: id.clone(), name: name.clone(), ..Default::default() }, |k| k.record(id.clone())));
                    if let Some(o) = v.as_object_mut() {
                        want.into_iter().filter(|w| !w.1.is_null()).for_each(|(k, v)| drop(o.insert(k.into(), v)));
                    }
                    if let Ok(t) = serde_json::from_value::<Technology>(v) {
                        self.add(Record::Technology(Arc::new(t)));
                    }
                    Action::New
                }
            };
            self.row(&x, Kind::Technology, &name, act);
        }
    }

    fn repository_list(&mut self, n: &Node<'a>, fields: &mut Map<String, Value>) {
        let all = &self.m.landscape.code.repositories;
        for (name, x) in self.things(n) {
            self.only(&x, &["name", "url", "branch"]);
            let url = self.text(&x, "url");
            let old = url.as_ref().filter(|u| !u.is_empty()).and_then(|u| repository_named(self.m, u)).or_else(|| all.iter().find(|r| plain_name(&r.1.name) == plain_name(&name)).map(|r| r.0.clone()));
            let id = old.clone().unwrap_or_else(&mut *self.new_id);
            if !self.once(&x, &id, &name) {
                continue;
            }
            if let Some(u) = url.as_ref().filter(|u| !u.is_empty() && crate::architecture::code::repository_address(u).is_none()) {
                self.wrong(&x, format!("`{}` isn't the address of a repository.", u.chars().take(60).collect::<String>()));
            }
            self.repositories.insert(plain_name(&name), id.clone());
            // one that was written without whoever signs in there is as it was
            let same = |u: &String| old.as_ref().and_then(|o| all.get(o)).is_some_and(|o| redacted(&o.url) != o.url && crate::architecture::code::repository_address(&o.url).as_ref() == Some(u));
            let url = url.filter(|u| !same(u));
            let mut want = vec![("name", json!(name))];
            want.extend(url.map(|u| ("url", json!(u))));
            want.extend(self.text(&x, "branch").map(|b| ("branch", json!(b))));
            let was = old.and_then(|o| all.get(&o)).map(inner).unwrap_or(json!({}));
            let f = differing(&was, want, &[]);
            let act = if f.is_empty() || self.known == Known::Keep && was != json!({}) { Action::Keep } else if was == json!({}) { Action::New } else { Action::Update };
            if act != Action::Keep {
                fields.insert(id, Value::Object(f));
            }
            self.row(&x, Kind::Landscape, &format!("Repository {name}"), act);
        }
    }

    fn domain_list(&mut self, n: &Node<'a>) -> Vec<(Id, Node<'a>)> {
        self.listed.insert(Kind::Domain);
        let mut out = vec![];
        for (name, x) in self.things(n) {
            let said = self.text(&x, "id").filter(|i| !i.trim().is_empty());
            let handles = self.list(&x, "handles").map(|l| l.into_iter().map(|h| h.0).collect::<Vec<_>>());
            let by_id = said.as_ref().and_then(|i| self.m.domains.get(i).or_else(|| self.m.domains.values().find(|d| d.handles.contains(i))));
            let old = by_id.or_else(|| self.m.domains.values().find(|d| plain_name(&d.name) == plain_name(&name))).cloned();
            self.only(&x, &["id", "name", "description", "handles", "people", "systems", "groups"]);
            let description = self.text(&x, "description");
            let (id, act) = match old {
                Some(d) => {
                    if !self.once(&x, &d.id, &name) {
                        continue;
                    }
                    let want = [vec![("name", json!(name))], description.map(|t| ("description", json!(t))).into_iter().collect(), handles.map(|h| ("handles", json!(h))).into_iter().collect()].concat();
                    let f = differing(&inner(&*d), want, &[]);
                    (d.id.clone(), self.patch(Kind::Domain, &d.id, f))
                }
                None => {
                    let id = self.new_domain(&name, description.unwrap_or_default(), handles.unwrap_or_default().into_iter().chain(said).collect());
                    self.from.insert(id.clone(), x.clone());
                    (id, Action::New)
                }
            };
            self.domains.insert(plain_name(&name), id.clone());
            self.domain_names.insert(id.clone(), name.clone());
            self.row(&x, Kind::Domain, &name, act);
            out.push((id, x));
        }
        out
    }

    fn new_domain(&mut self, name: &str, description: String, handles: Vec<String>) -> Id {
        let (id, root) = ((self.new_id)(), (self.new_id)());
        let order = self.m.domains.values().map(|d| d.order + 1.0).fold(0.0, f64::max) + self.roots.len() as f64;
        let [mut a, b] = domain_records(&id, &root, name, order);
        if let Record::Domain(d) = &mut a {
            let d: &mut Domain = Arc::make_mut(d);
            (d.description, d.handles) = (description, handles);
        }
        self.add(a);
        self.add(b);
        self.roots.insert(id.clone(), root);
        self.domains.insert(plain_name(name), id.clone());
        self.domain_names.insert(id.clone(), name.into());
        id
    }

    fn environment_list(&mut self, n: &Node<'a>, items: &mut Vec<Item<'a>>) {
        self.listed.insert(Kind::Environment);
        for (i, (name, x)) in self.things(n).into_iter().enumerate() {
            self.only(&x, &["id", "name", "color", "description", "nodes", "infrastructure"]);
            let by_id = self.text(&x, "id").and_then(|i| self.m.environments.get(&i));
            let old = by_id.or_else(|| self.environments.get(&plain_name(&name)).and_then(|e| self.m.environments.get(e))).cloned();
            let id = old.as_ref().map_or_else(&mut *self.new_id, |t| t.id.clone());
            if !self.once(&x, &id, &name) {
                continue;
            }
            self.environments.insert(plain_name(&name), id.clone());
            let mut want = vec![("name", json!(name))];
            ["color", "description"].into_iter().for_each(|k| want.extend(self.text(&x, k).map(|t| (k, json!(t)))));
            let act = match old {
                Some(t) => { let f = differing(&inner(&*t), want, &[]); self.patch(Kind::Environment, &id, f) }
                None => {
                    let get = |k: &str| want.iter().find(|w| w.0 == k).and_then(|w| w.1.as_str()).unwrap_or_default().to_string();
                    let order = self.m.environments.values().map(|e| e.order + 1.0).fold(0.0, f64::max) + i as f64;
                    self.add(Record::Environment(Arc::new(Environment { id: id.clone(), name: name.clone(), color: get("color"), description: get("description"), order, ..Default::default() })));
                    Action::New
                }
            };
            self.row(&x, Kind::Environment, &name, act);
            self.sections(&x, Up::Environment(id), &[ObjectKind::Infrastructure, ObjectKind::Node], items);
        }
    }

    // --------------------------------------------------------------------------- objects

    /// The lists in something, each with what's in it.
    fn sections(&mut self, n: &Node<'a>, up: Up<'a>, kinds: &[ObjectKind], items: &mut Vec<Item<'a>>) {
        for kind in kinds {
            let word = match kind {
                ObjectKind::Actor => "people",
                ObjectKind::System => "systems",
                ObjectKind::Group => "groups",
                k => INSIDE.iter().find(|i| i.0 == *k).map_or("", |i| i.1),
            };
            let Some(x) = n.get(word) else { continue };
            let there = match &up {
                Up::Domain(d) => self.roots.get(d).cloned(),
                Up::Object(o) | Up::Group(o, _) | Up::Environment(o) => Some(o.clone()),
                Up::Waits(_) => None,
            };
            if let Some(id) = there {
                self.whole.insert((id, *kind));
            }
            if *kind == ObjectKind::Instance {
                self.runs(&x, &up, items);
                continue;
            }
            for (name, i) in self.things(&x) {
                let up = match i.get("in") {
                    Some(at) => Up::Waits(at),
                    None => up.clone(),
                };
                items.push(Item { kind: *kind, name, n: i, up });
            }
        }
    }

    /// What runs on a node: names, with how many there are of each or what else there's to say.
    fn runs(&mut self, n: &Node<'a>, up: &Up<'a>, items: &mut Vec<Item<'a>>) {
        let all = if n.is_list() { n.items() } else if n.is_map() { n.entries().into_iter().map(|e| e.1).collect() } else if let Some(t) = n.text() {
            items.push(Item { kind: ObjectKind::Instance, name: t, n: n.clone(), up: up.clone() });
            return;
        } else { vec![] };
        for i in all {
            let name = match (i.text(), i.v.as_object()) {
                (Some(t), _) if n.is_list() => t,
                (None, Some(o)) if o.contains_key("of") => i.get("of").and_then(|x| x.text()).unwrap_or_default(),
                (None, Some(o)) if o.len() == 1 && n.is_list() => o.keys().next().cloned().unwrap_or_default(),
                _ => {
                    self.wrong(&i, "It's a name, a name with a number behind it, or has `of` in it.");
                    continue;
                }
            };
            items.push(Item { kind: ObjectKind::Instance, name, n: i, up: up.clone() });
        }
    }

    /// Finds out what each thing is in the model, from the outside in.
    fn place(&mut self, mut items: Vec<Item<'a>>) {
        let mut waiting: Vec<Item<'a>> = vec![];
        let mut runs: Vec<Item<'a>> = vec![];
        type Where<'a> = (&'a str, Option<&'a str>, String);
        let mut inside: HashMap<Where<'a>, Vec<&'a Arc<Object>>> = HashMap::new();
        for o in self.m.objects.values().filter(|o| !matches!(o.kind, ObjectKind::Root | ObjectKind::Instance)) {
            let group = o.group_parent.as_deref().filter(|_| o.kind == ObjectKind::Group);
            inside.entry((o.parent.as_deref().unwrap_or_default(), group, plain_name(&o.name))).or_default().push(o);
        }
        let mut called: HashMap<&str, &Arc<Object>> = HashMap::new();
        for o in self.m.objects.values().filter(|o| o.kind != ObjectKind::Root) {
            for h in &o.handles {
                called.entry(h).or_insert(o);
            }
        }
        for o in self.m.objects.values().filter(|o| o.kind != ObjectKind::Root) {
            called.extend(o.external_id.iter().map(|h| (h.as_str(), o)));
        }
        for _ in 0..40 {
            items.reverse();
            while let Some(i) = items.pop() {
                if i.kind == ObjectKind::Instance {
                    runs.push(i);
                    continue;
                }
                let mut group = None;
                let (parent, domain) = match &i.up {
                    Up::Domain(d) => (self.roots.get(d).cloned().unwrap_or_default(), d.clone()),
                    Up::Group(g, d) => {
                        group = Some(g.clone());
                        (self.roots.get(d).cloned().unwrap_or_default(), d.clone())
                    }
                    Up::Environment(e) => (e.clone(), e.clone()),
                    Up::Object(p) => (p.clone(), self.objects.get(p).map(|o| o.domain.clone()).or_else(|| self.m.objects.get(p).map(|o| o.domain.clone())).unwrap_or_default()),
                    Up::Waits(_) => {
                        waiting.push(i);
                        continue;
                    }
                };
                let told = self.told.insert((group.clone().unwrap_or_else(|| parent.clone()), i.kind == ObjectKind::Group, plain_name(&i.name)), i.n.place());
                if let Some(place) = told {
                    self.wrong(&i.n, format!("“{}” is at {place} already. Each thing has one place.", i.name));
                    continue;
                }
                let said = self.text(&i.n, "id").map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
                let by_id = said.as_ref().and_then(|s| called.get(s.as_str()).copied().or_else(|| self.m.objects.get(s)));
                let old = by_id.filter(|o| o.kind != ObjectKind::Root).or_else(|| {
                    let l = inside.get(&(parent.as_str(), group.as_deref(), plain_name(&i.name)));
                    // two things can have the same name only while something is wrong with the model
                    l.into_iter().flatten().copied().find(|o| (o.kind == ObjectKind::Group) == (i.kind == ObjectKind::Group) && !self.from.contains_key(&o.id))
                });
                let old = old.cloned();
                let id = old.as_ref().map_or_else(&mut *self.new_id, |o| o.id.clone());
                if !self.once(&i.n, &id, &i.name) {
                    continue;
                }
                let kinds: &[ObjectKind] = match i.kind {
                    ObjectKind::System => &[ObjectKind::App, ObjectKind::Store],
                    ObjectKind::App | ObjectKind::Store => &[ObjectKind::Component, ObjectKind::Code],
                    ObjectKind::Component => &[ObjectKind::Code],
                    ObjectKind::Group => &[ObjectKind::Group],
                    ObjectKind::Node => &[ObjectKind::Infrastructure, ObjectKind::Node, ObjectKind::Instance],
                    _ => &[],
                };
                self.whole.insert((group.clone().unwrap_or_else(|| parent.clone()), i.kind));
                let up = if i.kind == ObjectKind::Group { Up::Group(id.clone(), domain.clone()) } else { Up::Object(id.clone()) };
                let mut more = vec![];
                self.sections(&i.n, up, kinds, &mut more);
                items.extend(more.into_iter().rev());
                self.order.push(id.clone());
                self.objects.insert(id, Known1 { kind: i.kind, name: i.name, n: i.n, parent, domain, group_parent: group, old });
            }
            if waiting.is_empty() {
                break;
            }
            let (things, groups) = self.names_now();
            let before = waiting.len();
            for mut i in std::mem::take(&mut waiting) {
                let Up::Waits(at) = &i.up else { continue };
                let s = at.text().unwrap_or_default();
                let found = match i.kind {
                    ObjectKind::Actor | ObjectKind::System => self.domains.get(&plain_name(&s)).map(|d| Up::Domain(d.clone())),
                    ObjectKind::Group => match groups.find(&s, None) {
                        Found::One(g) => self.objects.get(&g).map(|o| o.domain.clone()).or_else(|| self.m.objects.get(&g).map(|o| o.domain.clone())).map(|d| Up::Group(g, d)),
                        _ => self.domains.get(&plain_name(&s)).map(|d| Up::Domain(d.clone())),
                    },
                    k => match things.find(&s, None) {
                        Found::One(p) => {
                            let kind = self.objects.get(&p).map(|o| o.kind).or_else(|| self.m.objects.get(&p).map(|o| o.kind)).unwrap_or_default();
                            if !k.fits_in(kind) {
                                let at = at.clone();
                                self.wrong(&at, format!("{} can't be in “{s}”, which is {}.", crate::architecture::a(k), crate::architecture::a(kind).to_lowercase()));
                                continue;
                            }
                            Some(Up::Object(p))
                        }
                        _ => None,
                    },
                };
                match found {
                    Some(up) => {
                        i.up = up;
                        items.push(i);
                    }
                    None => waiting.push(i),
                }
            }
            if items.is_empty() && waiting.len() == before {
                for i in waiting {
                    let Up::Waits(at) = &i.up else { continue };
                    let (at, s) = (at.clone(), at.text().unwrap_or_default());
                    let f = if matches!(i.kind, ObjectKind::Actor | ObjectKind::System | ObjectKind::Group) { Found::None } else { things.find(&s, None) };
                    self.refer(&at, &s, f);
                }
                break;
            }
        }
        self.instances(runs);
    }

    /// What runs where, once it's known what there is.
    fn instances(&mut self, runs: Vec<Item<'a>>) {
        if runs.is_empty() {
            return;
        }
        let (things, _) = self.names_now();
        let mut used: HashSet<Id> = HashSet::new();
        let mut there: HashMap<(&str, &str), Vec<&'a Arc<Object>>> = HashMap::new();
        for o in self.m.objects.values().filter(|o| o.kind == ObjectKind::Instance) {
            there.entry((o.parent.as_deref().unwrap_or_default(), o.of.as_deref().unwrap_or_default())).or_default().push(o);
        }
        for i in runs {
            let Up::Object(parent) = i.up else { continue };
            let Some(of) = self.refer(&i.n, &i.name.clone(), things.find(&i.name, None)) else { continue };
            let kind = self.objects.get(&of).map(|o| o.kind).or_else(|| self.m.objects.get(&of).map(|o| o.kind)).unwrap_or_default();
            if !kind.runs() {
                self.wrong(&i.n, format!("“{}” is {}, which doesn't run by itself. Systems, apps and stores do.", i.name, crate::architecture::a(kind).to_lowercase()));
                continue;
            }
            let said = if i.n.get("of").is_some() { self.text(&i.n, "id") } else { None };
            let by_id = said.and_then(|s| self.m.objects.values().find(|o| o.kind == ObjectKind::Instance && (o.external_id.as_ref() == Some(&s) || o.id == s)));
            let old = by_id.or_else(|| there.get(&(parent.as_str(), of.as_str())).into_iter().flatten().copied().find(|o| !used.contains(&o.id))).cloned();
            let id = old.as_ref().map_or_else(&mut *self.new_id, |o| o.id.clone());
            if !self.once(&i.n, &id, &i.name) {
                continue;
            }
            used.insert(id.clone());
            let domain = self.objects.get(&parent).map(|o| o.domain.clone()).or_else(|| self.m.objects.get(&parent).map(|o| o.domain.clone())).unwrap_or_default();
            let name = self.objects.get(&of).map(|o| o.name.clone()).unwrap_or_else(|| self.m.name_of(Kind::Object, &of));
            self.order.push(id.clone());
            // what it's of is kept where a group has the one it's in
            self.objects.insert(id, Known1 { kind: ObjectKind::Instance, name, n: i.n, parent, domain, group_parent: Some(of), old });
        }
    }

    /// The names of all things as they'll be, and those of the groups.
    fn names_now(&self) -> (Names, Names) {
        let (mut things, mut groups) = (Names::default(), Names::default());
        let get = |id: &Id| -> Option<(String, Id, Id, Option<Id>, ObjectKind)> {
            self.objects.get(id).map(|o| (o.name.clone(), o.parent.clone(), o.domain.clone(), o.group_parent.clone(), o.kind)).or_else(|| {
                self.m.objects.get(id).map(|o| (o.name.clone(), o.parent.clone().unwrap_or_default(), o.domain.clone(), o.group_parent.clone(), o.kind))
            })
        };
        for id in self.m.objects.keys().chain(self.objects.keys().filter(|i| !self.m.objects.contains_key(*i))) {
            let Some((name, parent, domain, group, kind)) = get(id) else { continue };
            if kind == ObjectKind::Root || kind.is_deployed() {
                continue;
            }
            let mut path = vec![name];
            let mut up = if kind == ObjectKind::Group { group } else { Some(parent) };
            while let Some((n, p, _, g, k)) = up.and_then(|u| get(&u)).filter(|x| x.4 != ObjectKind::Root && path.len() < 100) {
                path.insert(0, n);
                up = if k == ObjectKind::Group { g } else { Some(p) };
            }
            path.insert(0, self.domain_names.get(&domain).cloned().unwrap_or_default());
            let l = if kind == ObjectKind::Group { &mut groups } else { &mut things };
            l.add(id, path);
            if let Some(e) = self.m.objects.get(id).and_then(|o| o.external_id.as_ref()) {
                l.call(id, e);
            }
        }
        for (id, o) in &self.objects {
            if let Some(s) = o.n.get("id").and_then(|i| i.text()) {
                [&mut things, &mut groups].into_iter().for_each(|l| if l.has(id) { l.call(id, s.trim()) });
            }
        }
        (things, groups)
    }

    /// All that's said of each object.
    fn describe(&mut self) {
        let (_, groups) = self.names_now();
        for id in self.order.clone() {
            let Some(o) = self.objects.remove(&id) else { continue };
            let n = o.n.clone();
            let kind = o.kind;
            let mut want: Vec<(&'static str, Value)> = vec![];
            let instance = kind == ObjectKind::Instance;
            if !instance {
                want.push(("name", json!(o.name)));
                want.push(("kind", json!(kind)));
            }
            if let Some(t) = n.text().filter(|_| !instance) {
                want.push(("caption", json!(t)));
            }
            // `Web: 2` says how many there are
            let counted = instance && n.v.as_object().is_some_and(|m| m.len() == 1 && !m.contains_key("of"));
            if counted {
                let c = n.entries().first().and_then(|(_, x)| x.text()).and_then(|t| t.trim().parse::<u32>().ok()).filter(|c| *c > 0);
                match c {
                    Some(c) => want.push(("count", json!(c))),
                    None => self.wrong(&n, "Behind the name there's how many of it there are."),
                }
            } else if n.is_map() {
                self.object_fields(&n, kind, &o, &groups, &mut want);
            } else if !n.is_nothing() && n.text().is_none() {
                self.wrong(&n, "What's said of it is expected here, or a short text about it.");
            }
            let act = match &o.old {
                Some(x) => {
                    if kind == ObjectKind::Group {
                        want.push(("groupParent", json!(o.group_parent)));
                    }
                    let mut f = differing(&inner(&**x), want, USUAL);
                    // another word for the same kind of thing means nothing any more
                    if f.contains_key("kind") && !f.contains_key("subtype") && x.subtype.is_some_and(|s| !kind.subtypes().contains(&s)) {
                        f.insert("subtype".into(), Value::Null);
                    }
                    let mut act = self.patch(Kind::Object, &id, f);
                    if x.parent.as_ref() != Some(&o.parent) && self.known == Known::Update {
                        self.commands.push(Command::Move { object: id.clone(), parent: o.parent.clone() });
                        act = Action::Update;
                    }
                    act
                }
                None => {
                    let mut v = Map::from_iter([("id".to_string(), json!(id)), ("kind".into(), json!(kind)), ("parent".into(), json!(o.parent)), ("domain".into(), json!(o.domain)), ("name".into(), json!(o.name))]);
                    want.into_iter().filter(|w| !w.1.is_null()).for_each(|(k, x)| drop(v.insert(k.into(), x)));
                    match kind {
                        ObjectKind::Group => drop(o.group_parent.as_ref().map(|g| v.insert("groupParent".into(), json!(g)))),
                        ObjectKind::Instance => drop(v.insert("of".into(), json!(o.group_parent))),
                        _ => {}
                    }
                    if let Some(s) = n.get("id").and_then(|i| i.text()).filter(|s| !s.trim().is_empty() && !counted) {
                        v.insert("externalId".into(), json!(s.trim()));
                    }
                    match serde_json::from_value::<Object>(Value::Object(v)) {
                        Ok(x) => {
                            if !kind.is_deployed() {
                                self.out.created.push(id.clone());
                            }
                            self.add(Record::Object(Arc::new(x)));
                        }
                        Err(e) => self.wrong(&n, format!("{e}.")),
                    }
                    Action::New
                }
            };
            self.row(&n, Kind::Object, &o.name, act);
            self.objects.insert(id, o);
        }
    }

    fn object_fields(&mut self, n: &Node<'a>, kind: ObjectKind, o: &Known1<'a>, groups: &Names, want: &mut Vec<(&'static str, Value)>) {
        let mut known: Vec<&str> = FIELDS.iter().copied().filter(|f| !INSIDE.iter().any(|i| i.1 == *f) && !matches!(*f, "groups" | "of" | "count")).collect();
        known.extend(INSIDE.iter().filter(|i| i.0.fits_in(kind)).map(|i| i.1));
        match kind {
            ObjectKind::Instance => known.extend(["of", "count"]),
            ObjectKind::Node => known.push("count"),
            _ => known.push("groups"),
        }
        self.only(n, &known);
        for k in ["caption", "description"] {
            want.extend(self.text(n, k).map(|t| (k, json!(t))));
        }
        if let Some(v) = self.word::<crate::architecture::Subtype>(n, "kind", "a kind of it") {
            let fits = v.is_null() || serde_json::from_value(v.clone()).is_ok_and(|s| kind.subtypes().contains(&s));
            if fits {
                want.push(("subtype", v));
            } else if let Some(x) = n.get("kind") {
                let all: Vec<String> = kind.subtypes().iter().map(|s| s.id()).collect();
                let hint = if all.is_empty() { String::new() } else { format!(" There's {}.", all.join(", ")) };
                self.wrong(&x, format!("“{}” isn't a kind of {}.{hint}", x.text().unwrap_or_default(), kind.word()));
            }
        }
        if known.contains(&"count") && let Some(c) = self.number(n, "count") {
            want.push(("count", json!(c)));
        }
        for k in ["external", "locked"] {
            want.extend(self.flag(n, k).map(|t| (k, json!(t))));
        }
        want.extend(self.word::<crate::architecture::Status>(n, "status", "live, future, deprecated or removed").map(|v| ("status", v)));
        self.lists(n, want);
        if let Some(l) = self.list(n, "owner") {
            want.push(("teams", l.iter().filter_map(|(s, x)| self.plain(x, s, "team", |r| &r.teams)).collect()));
        }
        if let Some(s) = self.text(n, "icon") {
            let x = n.get("icon").unwrap_or(n.clone());
            want.push(("icon", if s.is_empty() { Value::Null } else { json!(self.technology(&x, &s)) }));
        }
        // of a group these are those that are in it
        if kind != ObjectKind::Group && let Some(l) = self.list(n, "groups") {
            want.push(("groups", l.iter().filter_map(|(s, x)| self.refer(x, s, groups.find(s, None))).collect()));
        }
        want.extend(self.links(n, o.old.as_ref().map_or(&[][..], |o| &o.links)).map(|v| ("links", v)));
        if n.get("at").is_some() && !crate::architecture::code::has_places(kind) {
            self.wrong(n, format!("{} isn't anywhere in the code.", crate::architecture::a(kind)));
        } else {
            want.extend(self.places(n, o.old.as_ref().map_or(&[][..], |o| &o.places)).map(|v| ("places", v)));
        }
        want.extend(self.list(n, "handles").map(|l| ("handles", l.into_iter().map(|h| json!(h.0)).collect())));
    }

    /// Technologies and tags, which connections have as well.
    fn lists(&mut self, n: &Node<'a>, want: &mut Vec<(&'static str, Value)>) {
        if let Some(l) = self.list(n, "technologies") {
            want.push(("technologies", l.iter().filter_map(|(s, x)| self.technology(x, s)).collect()));
        }
        if let Some(l) = self.list(n, "tags") {
            let ids: Vec<Id> = l.iter().filter_map(|(s, x)| { let f = self.tags.find(s, None); self.refer(x, s, f) }).collect();
            want.push(("tags", json!(ids)));
        }
    }

    // ----------------------------------------------------------------------- connections

    fn connections(&mut self, docs: &[Node<'a>], after: &AllNames) {
        // from where, and what's written there
        let mut all: Vec<(Option<Id>, Node<'a>, Option<&'a String>)> = vec![];
        for id in &self.order {
            let o = &self.objects[id];
            if o.n.is_map() && let Some(u) = o.n.get("uses") {
                self.lined.insert(id.clone());
                // also without the lines before each: `Bank: Has it paid`
                if u.v.as_object().is_some_and(|o| !o.keys().any(|k| LINE_FIELDS.contains(&k.as_str()))) {
                    all.extend(u.entries().into_iter().map(|(k, x)| (Some(id.clone()), x, Some(k))));
                    continue;
                }
                let l = if u.is_list() { u.items() } else if u.is_nothing() { vec![] } else { vec![u] };
                all.extend(l.into_iter().map(|x| (Some(id.clone()), x, None)));
            }
        }
        for n in docs {
            if let Some(c) = n.get("connections") {
                self.listed.insert(Kind::Connection);
                if !c.is_list() && !c.is_nothing() {
                    self.wrong(&c, "Connections are a list, such as `- Web -> API: Asks`.");
                }
                all.extend(c.items().into_iter().map(|x| (None, x, None)));
            }
        }
        struct Line<'a> {
            from: Id,
            to: Id,
            name: Option<String>,
            n: Node<'a>,
            full: bool,
            old: Option<Arc<Connection>>,
        }
        let mut lines: Vec<Line> = vec![];
        for (from, n, key) in all {
            let one = || n.v.as_object().filter(|o| o.len() == 1).and_then(|o| o.keys().next()).filter(|k| !LINE_FIELDS.contains(&k.as_str()));
            let (n, single) = match key.or_else(one) {
                Some(k) if key.is_some() => (n.clone(), Some((k, n.v))),
                Some(k) => { let x = n.get(k).unwrap_or(n.clone()); let v = x.v; (x, Some((k, v))) }
                None => (n, None),
            };
            let near = from.as_deref();
            let (ends, name, full) = if let Some((k, v)) = single {
                let name = v.as_str().map(String::from).or_else(|| v.is_null().then(String::new)).or_else(|| (v.is_number() || v.is_boolean()).then(|| v.to_string()));
                if name.is_none() {
                    self.wrong(&n, "Behind the name there's what it does, in one line. For more, write `to:` and the rest below each other.");
                    continue;
                }
                (self.ends(&n, from.clone(), k, after), name, false)
            } else if let Some(t) = n.text() {
                (self.ends(&n, from.clone(), &t, after), Some(String::new()), false)
            } else if n.is_map() {
                let to = n.get("to").and_then(|x| Some((x.text()?, x)));
                let a = match (from.clone(), n.get("from").and_then(|x| Some((x.text()?, x)))) {
                    (Some(f), None) => Some(f),
                    (None, Some((s, x))) => { let f = after.object(&s, None); self.refer(&x, &s, f) }
                    (Some(_), Some((_, x))) => {
                        self.wrong(&x, "It's from what it stands in, so `from` has no place here.");
                        None
                    }
                    (None, None) => {
                        self.wrong(&n, "It has to say `from` where it is.");
                        None
                    }
                };
                let b = match to {
                    Some((s, x)) => { let f = after.object(&s, near); self.refer(&x, &s, f) }
                    None => {
                        self.wrong(&n, "It has to say where `to`.");
                        None
                    }
                };
                self.only(&n, LINE_FIELDS);
                (a.zip(b), self.text(&n, "name"), true)
            } else {
                self.wrong(&n, "A connection is expected here.");
                continue;
            };
            let Some((from, to)) = ends else { continue };
            lines.push(Line { from, to, name: name.map(|n| clean(&n)), n, full, old: None });
        }
        // the ones that say who they are, then those of the same name, and then the only ones that are left
        let mut there: HashMap<(&str, &str), Vec<&'a Arc<Connection>>> = HashMap::new();
        let mut called: HashMap<&str, &'a Arc<Connection>> = HashMap::new();
        for c in self.m.connections.values() {
            there.entry((&c.from, &c.to)).or_default().push(c);
            called.extend(c.handles.iter().chain([&c.id]).chain(&c.external_id).map(|h| (h.as_str(), c)));
        }
        let mut taken: HashSet<Id> = HashSet::new();
        for l in lines.iter_mut().filter(|l| l.full) {
            if let Some(c) = l.n.get("id").and_then(|i| i.text()).and_then(|i| called.get(i.trim()).copied()) {
                taken.insert(c.id.clone());
                l.old = Some(c.clone());
            }
        }
        for l in lines.iter_mut().filter(|l| l.old.is_none()) {
            let name = plain_name(l.name.as_deref().unwrap_or_default());
            let same = there.get(&(l.from.as_str(), l.to.as_str())).into_iter().flatten().find(|c| !taken.contains(&c.id) && (plain_name(&c.name) == name || plain_name(&redacted(&c.name)) == name));
            if let Some(c) = same {
                taken.insert(c.id.clone());
                l.old = Some((*c).clone());
            }
        }
        let mut left: HashMap<(Id, Id), usize> = HashMap::new();
        lines.iter().filter(|l| l.old.is_none()).for_each(|l| *left.entry((l.from.clone(), l.to.clone())).or_default() += 1);
        for l in lines.iter_mut().filter(|l| l.old.is_none()) {
            if left.get(&(l.from.clone(), l.to.clone())) != Some(&1) {
                continue;
            }
            let rest: Vec<_> = there.get(&(l.from.as_str(), l.to.as_str())).into_iter().flatten().filter(|c| !taken.contains(&c.id)).collect();
            if let [one] = rest[..] {
                l.old = Some((*one).clone());
                taken.insert(one.id.clone());
            }
        }
        for l in lines {
            let id = l.old.as_ref().map_or_else(&mut *self.new_id, |c| c.id.clone());
            let told = l.name.clone().unwrap_or_default();
            if !self.once(&l.n, &id, &told) {
                continue;
            }
            let mut want: Vec<(&'static str, Value)> = vec![("from", json!(l.from)), ("to", json!(l.to))];
            want.extend(l.name.as_ref().map(|n| ("name", json!(n))));
            if l.full {
                let n = &l.n;
                want.extend(self.text(n, "description").map(|t| ("description", json!(t))));
                want.extend(self.word::<Direction>(n, "direction", "outgoing, both or none").map(|v| ("direction", v)));
                want.extend(self.word::<crate::architecture::Status>(n, "status", "live, future, deprecated or removed").map(|v| ("status", v)));
                want.extend(self.word::<crate::architecture::Relation>(n, "relation", "a kind of connection, such as calls or reads-from").map(|v| ("relation", v)));
                if let Some(s) = self.text(n, "via") {
                    let x = n.get("via").unwrap_or(n.clone());
                    let f = after.object(&s, Some(&l.from));
                    want.push(("via", if s.is_empty() { Value::Null } else { json!(self.refer(&x, &s, f)) }));
                }
                self.lists(n, &mut want);
                want.extend(self.links(n, l.old.as_ref().map_or(&[][..], |o| &o.links)).map(|v| ("links", v)));
                want.extend(self.list(n, "handles").map(|l| ("handles", l.into_iter().map(|h| json!(h.0)).collect())));
            }
            let act = match &l.old {
                Some(c) => { let f = differing(&inner(&**c), want, USUAL); self.patch(Kind::Connection, &id, f) }
                None => {
                    let mut v = Map::from_iter([("id".to_string(), json!(id))]);
                    want.into_iter().filter(|w| !w.1.is_null()).for_each(|(k, x)| drop(v.insert(k.into(), x)));
                    if let Some(s) = l.n.get("id").and_then(|i| i.text()).filter(|s| l.full && !s.trim().is_empty()) {
                        v.insert("externalId".into(), json!(s.trim()));
                    }
                    match serde_json::from_value::<Connection>(Value::Object(v)) {
                        Ok(c) => self.add(Record::Connection(Arc::new(c))),
                        Err(e) => self.wrong(&l.n, format!("{e}.")),
                    }
                    Action::New
                }
            };
            self.row(&l.n, Kind::Connection, &told, act);
        }
    }

    /// The two ends of something short: only the other one in what it's from, and both with an arrow else.
    fn ends(&mut self, n: &Node, from: Option<Id>, s: &str, names: &AllNames) -> Option<(Id, Id)> {
        if let Some(f) = from {
            let found = names.object(s, Some(&f));
            return Some((f, self.refer(n, s, found)?));
        }
        let mut told = None;
        for (i, _) in s.match_indices(ARROW).take(20) {
            let (a, b) = (names.object(&s[..i], None), names.object(&s[i + ARROW.len()..], None));
            if let (Found::One(a), Found::One(b)) = (&a, &b) {
                return Some((a.clone(), b.clone()));
            }
            told = told.or(Some((s[..i].to_string(), a, s[i + ARROW.len()..].to_string(), b)));
        }
        match told {
            Some((x, a, y, b)) => {
                let (a, b) = (self.refer(n, &x, a), self.refer(n, &y, b));
                a.zip(b)
            }
            None => {
                self.wrong(n, format!("“{s}” doesn't say from where to where, as in `Web{ARROW}API`."));
                None
            }
        }
    }
}

/// The files that belong to it, the first one first. Each is only there once, whoever names it.
fn gathered(source: &Source, out: &mut Import) -> Vec<Doc> {
    let mut docs: Vec<Doc> = vec![];
    let mut next: Vec<(String, Option<Issue>)> = vec![(source.main.to_string(), None)];
    let mut seen: HashSet<String> = HashSet::new();
    let (mut size, mut names) = (0, None);
    while let Some((path, by)) = next.pop() {
        if !seen.insert(path.clone()) {
            continue;
        }
        let whole = |message: String| Issue { file: path.clone(), message, ..Default::default() };
        if docs.len() >= MOST_FILES {
            out.issues.push(whole(format!("There are more than {MOST_FILES} files.")));
            break;
        }
        let text = match source.shelf.text(&path) {
            Ok(t) => t,
            Err(e) => {
                let mut i = by.unwrap_or_else(|| whole(String::new()));
                i.message = format!("{path} can't be read: {e}.");
                out.issues.push(i);
                continue;
            }
        };
        size += text.len();
        if size > MOST_IN_ALL {
            out.issues.push(whole(format!("All files together are larger than {} MB.", MOST_IN_ALL >> 20)));
            break;
        }
        let (value, lines) = match parse_as(&text, true, false) {
            Ok(v) => v,
            Err(e) => {
                out.issues.push(Issue { file: path.clone(), ..e });
                continue;
            }
        };
        let doc = Doc { name: path.clone(), value, lines };
        let n = Node::of(&doc);
        if !n.is_map() && !n.is_nothing() {
            out.issues.push(whole("There's no model in this file.".into()));
            continue;
        }
        if let Some(i) = n.get("include") {
            let mut more = vec![];
            for x in if i.is_list() { i.items() } else { vec![i] } {
                let Some(to) = x.text().and_then(|t| beside(&path, &t)) else {
                    out.issues.push(x.issue("This isn't a file in this folder. Files are named from where this one is, and none outside of the folder of the first.".into()));
                    continue;
                };
                if to.contains(['*', '?', '{', '[']) {
                    let all = names.get_or_insert_with(|| source.shelf.names());
                    let glob = match Glob::new(&to) {
                        Ok(g) => g,
                        Err(e) => {
                            out.issues.push(x.issue(format!("This can't be understood: {e}.")));
                            continue;
                        }
                    };
                    let yaml = |p: &&String| [".yaml", ".yml", ".json"].iter().any(|e| p.ends_with(e));
                    let mut some: Vec<String> = all.iter().filter(yaml).filter(|p| glob.fits(p) && **p != path).cloned().collect();
                    some.sort();
                    if some.is_empty() {
                        out.notes.push(x.issue("There's no file that this fits.".into()));
                    }
                    more.extend(some.into_iter().map(|p| (p, Some(x.issue(String::new())))));
                } else {
                    more.push((to, Some(x.issue(String::new()))));
                }
            }
            next.extend(more.into_iter().rev());
        }
        docs.push(doc);
    }
    docs
}

/// Reads a model from one file and all that it includes, and says what it'd change.
pub fn read(m: &Model, source: &Source, known: Known, gone: Gone, new_id: &mut dyn FnMut() -> Id, time: i64) -> Import {
    let mut out = Import::by_hand();
    let docs = gathered(source, &mut out);
    if !out.issues.is_empty() {
        return out;
    }
    // what's in the files is needed for longer than this is
    let nodes: Vec<Node> = docs.iter().map(Node::of).collect();
    let by = |l: &mut dyn Iterator<Item = (String, Id)>| -> HashMap<String, Id> { let mut h = HashMap::new(); for (k, v) in l { h.entry(k).or_insert(v); } h };
    let mut r = Reader {
        m, known, new_id, time, out, commands: vec![], from: HashMap::new(), count: 0,
        technologies: by(&mut m.technologies.values().map(|t| (plain_name(&t.name), t.id.clone()))),
        teams: by(&mut m.teams.values().map(|t| (plain_name(&t.name), t.id.clone()))),
        tags: Names::default(),
        domains: by(&mut m.domains.values().map(|t| (plain_name(&t.name), t.id.clone()))),
        environments: by(&mut m.environments.values().map(|t| (plain_name(&t.name), t.id.clone()))),
        repositories: by(&mut m.landscape.code.repositories.iter().map(|(id, r)| (plain_name(&r.name), id.clone()))),
        domain_names: m.domains.values().map(|d| (d.id.clone(), d.name.clone())).collect(), told: HashMap::new(),
        roots: m.domains.values().map(|d| (d.id.clone(), d.root.clone())).collect(),
        objects: BTreeMap::new(), order: vec![], whole: HashSet::new(), listed: HashSet::new(), lined: HashSet::new(), meant: HashSet::new(),
    };
    r.all(&nodes, gone);
    let places = r.from.iter().filter_map(|(id, n)| Some((id.clone(), (n.file().to_string(), n.line()?)))).collect();
    let mut out = r.out;
    out.places = places;
    out.commands = if out.issues.is_empty() { r.commands } else { vec![] };
    out.issues.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
    out
}
