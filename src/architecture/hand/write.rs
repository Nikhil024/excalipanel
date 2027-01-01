//! Writes the model as it's written by hand.

use super::names::{Found, Names};
use super::text::Y;
use super::{KEY, VERSION};
use crate::architecture::code::Place;
use crate::architecture::rules::{Check, in_order};
use crate::architecture::{
    Connection, Decision, DecisionStatus, Diagram, Direction, Graph, Id, Kind, Level, Link, Model, Object, ObjectKind, Placement, Route, Status, Step, StepKind, Words, draw_lines,
    redacted, shared_links, view,
};
use serde::Serialize;
use serde_json::Value;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

/// How the model is written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ways {
    /// Each thing has its id beside it, so that it can get another name and is still the same. Else only what nothing else tells apart.
    pub ids: bool,
    /// Without where things are on diagrams.
    pub without_places: bool,
    /// Without paths of this computer, mail addresses and links with keys.
    pub redact: bool,
}

pub struct Written {
    pub text: String,
    /// What there's no place for in it, and how much of that.
    pub omitted: Vec<(&'static str, usize)>,
}

/// All names there are, for what's referred to.
pub struct AllNames {
    /// What isn't on nodes, and the groups by themselves.
    pub things: Names,
    pub groups: Names,
    /// Nodes and what's on them.
    pub deployed: Names,
    pub diagrams: Names,
    pub flows: Names,
    pub tags: Names,
    /// Connections by what they're between.
    pub lines: HashMap<(Id, Id), Vec<(Id, String)>>,
    pub called: HashMap<String, Id>,
}

/// The names of what something is in, and its own.
fn path(m: &Model, o: &Object) -> Vec<String> {
    let mut out: Vec<String> = m.above(&o.id).iter().rev().filter(|a| a.kind != ObjectKind::Root).map(|a| a.name.clone()).collect();
    out.insert(0, if o.kind.is_deployed() { m.name_of(Kind::Environment, &o.domain) } else { m.name_of(Kind::Domain, &o.domain) });
    out.push(o.name.clone());
    out
}

impl AllNames {
    pub fn new(m: &Model) -> AllNames {
        let mut n = AllNames { things: Names::default(), groups: Names::default(), deployed: Names::default(), diagrams: Names::default(), flows: Names::default(), tags: Names::default(), lines: HashMap::new(), called: HashMap::new() };
        for o in m.objects.values().filter(|o| o.kind != ObjectKind::Root) {
            let (l, p) = match o.kind {
                ObjectKind::Group => {
                    let mut p = vec![o.name.clone()];
                    let mut up = o.group_parent.as_ref();
                    while let Some(g) = up.and_then(|g| m.objects.get(g)).filter(|_| p.len() < 100) {
                        p.insert(0, g.name.clone());
                        up = g.group_parent.as_ref();
                    }
                    p.insert(0, m.name_of(Kind::Domain, &o.domain));
                    (&mut n.groups, p)
                }
                k if k.is_deployed() => (&mut n.deployed, path(m, o)),
                _ => (&mut n.things, path(m, o)),
            };
            l.add(&o.id, p);
        }
        for d in m.diagrams.values() {
            let mut p = m.objects.get(&d.scope).map_or(vec![m.landscape.name.clone()], |o| if o.kind == ObjectKind::Root { vec![m.name_of(Kind::Domain, &o.domain)] } else { path(m, o) });
            p.push(d.name.clone());
            n.diagrams.add(&d.id, p);
        }
        for f in m.flows.values() {
            n.flows.add(&f.id, vec![m.name_of(Kind::Diagram, &f.diagram), f.name.clone()]);
        }
        for t in m.tags.values() {
            n.tags.add(&t.id, vec![m.name_of(Kind::TagGroup, &t.group), t.name.clone()]);
        }
        for c in m.connections.values() {
            n.lines.entry((c.from.clone(), c.to.clone())).or_default().push((c.id.clone(), crate::architecture::plain_name(&c.name)));
            n.called.insert(c.id.clone(), c.id.clone());
        }
        let ids = Ids::new(m);
        for (id, said) in &ids.0 {
            [&mut n.things, &mut n.groups, &mut n.deployed].into_iter().for_each(|l| if l.has(id) { l.call(id, said) });
            if m.connections.contains_key(id) {
                n.called.entry(said.clone()).or_insert_with(|| id.clone());
            }
        }
        n
    }

    /// An object of any kind but groups. Those that run somewhere only come if there's nothing else by that name.
    pub fn object(&self, s: &str, near: Option<&str>) -> Found {
        // what runs somewhere only has to do with others of these
        let (first, then) = if near.is_some_and(|n| self.deployed.has(n)) { (&self.deployed, &self.things) } else { (&self.things, &self.deployed) };
        match first.find(s, near) {
            Found::None => then.find(s, near),
            f => f,
        }
    }

    /// An object, or a connection if there's no object that's called so.
    pub fn either(&self, s: &str) -> Found {
        match self.object(s, None) {
            Found::None => self.line(s, None),
            f => f,
        }
    }

    /// A connection, by what it's between and its name if there are several: `A -> B: Asks`.
    pub fn line(&self, s: &str, near: Option<&str>) -> Found {
        if let Some(id) = s.trim().strip_prefix('#').and_then(|i| self.called.get(i)) {
            return Found::One(id.clone());
        }
        let mut told = Found::None;
        for (i, _) in s.match_indices(ARROW).take(20) {
            let Found::One(from) = self.object(&s[..i], near) else { continue };
            let rest = &s[i + ARROW.len()..];
            let ends = std::iter::once((rest, None)).chain(rest.match_indices(": ").take(20).map(|(j, _)| (&rest[..j], Some(&rest[j + 2..]))));
            for (to, name) in ends {
                let Found::One(to) = self.object(to, near) else { continue };
                let all = self.lines.get(&(from.clone(), to)).map_or(&[][..], Vec::as_slice);
                let name = name.map(crate::architecture::plain_name);
                match &all.iter().filter(|l| name.as_ref().is_none_or(|n| *n == l.1)).collect::<Vec<_>>()[..] {
                    [one] => return Found::One(one.0.clone()),
                    [] => {}
                    l => told = Found::Several(l.iter().take(6).map(|l| format!("{s}: {}", l.1)).collect()),
                }
            }
        }
        told
    }
}

pub const ARROW: &str = " -> ";

/// What the ids are written as: that of the file that something came from, if it's the only one that has it.
struct Ids(HashMap<Id, String>);

impl Ids {
    fn new(m: &Model) -> Ids {
        let mut n: HashMap<&str, usize> = HashMap::new();
        let all = || m.objects.values().map(|o| (&o.id, &o.external_id)).chain(m.connections.values().map(|c| (&c.id, &c.external_id)));
        for (id, e) in all() {
            *n.entry(id).or_default() += 1;
            if let Some(e) = e.as_ref().filter(|e| *e != id) {
                *n.entry(e).or_default() += 1;
            }
        }
        let fine = |e: &&String| n.get(e.as_str()) == Some(&1) && e.trim() == e.as_str() && !e.is_empty();
        Ids(all().map(|(id, e)| (id.clone(), e.as_ref().filter(fine).unwrap_or(id).clone())).collect())
    }

    fn of(&self, id: &str) -> String {
        self.0.get(id).cloned().unwrap_or_else(|| id.into())
    }
}

type Fields = Vec<(String, Y)>;

struct Writer<'a> {
    m: &'a Model,
    g: Graph,
    how: Ways,
    names: AllNames,
    ids: Ids,
    /// Those whose id is written as something refers to them by it.
    needed: RefCell<HashSet<Id>>,
    omitted: RefCell<BTreeMap<&'static str, usize>>,
}

fn word(v: impl Serialize) -> Y {
    Y::text(serde_json::to_value(v).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default())
}

fn yes() -> Y {
    Y::Plain("true".into())
}

fn whole(n: impl std::fmt::Display) -> Y {
    Y::Plain(n.to_string())
}

/// JSON as it is.
fn from_json(v: &Value) -> Y {
    match v {
        Value::Null => Y::Nothing,
        Value::String(s) => Y::text(s),
        Value::Array(l) => Y::List(l.iter().map(from_json).collect()),
        Value::Object(o) => Y::Map(o.iter().map(|(k, v)| (k.clone(), from_json(v))).collect()),
        v => Y::Plain(v.to_string()),
    }
}

/// Things by their names, or as a list if two of them would be under the same one or one has no name.
fn by_name(all: Vec<(String, Fields)>) -> Y {
    let mut seen = HashSet::new();
    let fine = all.iter().all(|(n, _)| !n.trim().is_empty() && n.len() < 400 && seen.insert(crate::architecture::plain_name(n)));
    if fine {
        return Y::Map(all.into_iter().map(|(n, f)| (n, short(f))).collect());
    }
    Y::List(all.into_iter().map(|(n, f)| Y::Map([vec![("name".to_string(), Y::text(n))], f].concat())).collect())
}

/// Something with nothing but a caption is only that.
fn short(mut f: Fields) -> Y {
    match &f[..] {
        [] => Y::Nothing,
        [(k, Y::Text(_))] if k == "caption" => f.remove(0).1,
        _ => Y::Map(f),
    }
}

impl<'a> Writer<'a> {
    fn say(&self, s: &str) -> String {
        if self.how.redact { redacted(s) } else { s.into() }
    }

    fn omit(&self, what: &'static str, n: usize) {
        if n > 0 {
            *self.omitted.borrow_mut().entry(what).or_default() += n;
        }
    }

    fn put(&self, f: &mut Fields, k: &str, s: &str) {
        if !s.is_empty() {
            f.push((k.into(), Y::text(self.say(s))));
        }
    }

    fn id(&self, f: &mut Fields, id: &str) {
        if self.how.ids || self.needed.borrow().contains(id) {
            f.push(("id".into(), Y::text(self.ids.of(id))));
        }
    }

    /// The name of something in one of these lists. If it's only told by its id, that's written there too.
    fn short(&self, l: &Names, id: &str, near: Option<&str>) -> String {
        let (s, by_id) = l.short(id, near);
        if !by_id {
            return s;
        }
        self.needed.borrow_mut().insert(id.into());
        format!("#{}", self.ids.of(id))
    }

    fn object_ref(&self, id: &str, near: Option<&str>) -> String {
        let Some(o) = self.m.objects.get(id) else { return format!("#{id}") };
        match o.kind {
            ObjectKind::Group => {
                let s = self.short(&self.names.groups, id, near);
                // where it could be anything, others come first
                if self.names.object(&s, near) == Found::None { s } else { self.by_id(id) }
            }
            k if k.is_deployed() => {
                let s = self.short(&self.names.deployed, id, near);
                // an app of the same name would be taken for it
                if self.names.object(&s, near) == Found::One(id.into()) { s } else { self.by_id(id) }
            }
            _ => {
                let s = self.short(&self.names.things, id, near);
                if near.is_none() || self.names.object(&s, near) == Found::One(id.into()) { s } else { self.by_id(id) }
            }
        }
    }

    fn by_id(&self, id: &str) -> String {
        self.needed.borrow_mut().insert(id.into());
        format!("#{}", self.ids.of(id))
    }

    fn line_ref(&self, id: &str) -> String {
        let Some(c) = self.m.connections.get(id) else { return format!("#{id}") };
        let ends = format!("{}{ARROW}{}", self.object_ref(&c.from, None), self.object_ref(&c.to, None));
        let named = format!("{ends}: {}", c.name.trim());
        let is = |s: &String| !s.contains('\n') && self.names.line(s, None) == Found::One(id.into());
        [ends, named].into_iter().find(is).unwrap_or_else(|| self.by_id(id))
    }

    fn named(&self, kind: Kind, ids: &[Id]) -> Y {
        Y::List(ids.iter().filter(|i| self.m.get(kind, i).is_some()).map(|i| Y::text(self.m.name_of(kind, i))).collect())
    }

    fn tags(&self, f: &mut Fields, l: &[Id]) {
        if !l.is_empty() {
            f.push(("tags".into(), Y::List(l.iter().filter(|t| self.m.tags.contains_key(*t)).map(|t| Y::text(self.names.tags.short(t, None).0)).collect())));
        }
    }

    fn links(&self, f: &mut Fields, l: &[Link]) {
        let all: Vec<(String, String)> = if self.how.redact { shared_links(l).into_iter().map(|l| (l.name, l.url)).collect() } else { l.iter().map(|l| (l.name.clone(), l.url.clone())).collect() };
        self.omit("private links", l.len() - all.len());
        if !all.is_empty() {
            f.push(("links".into(), Y::List(all.into_iter().map(|(n, u)| if n.is_empty() || n.len() > 400 { Y::text(u) } else { Y::Map(vec![(n, Y::text(u))]) }).collect())));
        }
    }

    fn places(&self, f: &mut Fields, places: &[Place]) {
        let all = &self.m.landscape.code.repositories;
        let l: Vec<&Place> = places.iter().filter(|p| all.contains_key(&p.repository)).collect();
        self.omit("places in repositories that are gone", places.len() - l.len());
        let one = |p: &Place| {
            let plain = p.branch.is_empty() && !p.path.is_empty() && all.len() == 1 && all.contains_key(&p.repository);
            if plain && crate::architecture::code::typed(&p.told()).is_some_and(|t| t == (p.path.clone(), p.line)) {
                return Y::text(p.told());
            }
            let mut f: Fields = vec![];
            f.push(("repository".into(), Y::text(all.get(&p.repository).map_or(p.repository.clone(), |r| r.name.clone()))));
            f.extend((!p.branch.is_empty()).then(|| ("branch".to_string(), Y::text(&p.branch))));
            f.extend((!p.path.is_empty()).then(|| ("path".to_string(), Y::text(&p.path))));
            f.extend(p.line.map(|l| ("line".to_string(), whole(l))));
            Y::Map(f)
        };
        match &l[..] {
            [] => {}
            [p] if matches!(one(p), Y::Text(_)) => f.push(("at".into(), one(p))),
            l => f.push(("at".into(), Y::List(l.iter().map(|p| one(p)).collect()))),
        }
    }

    fn status(&self, f: &mut Fields, s: Status) {
        if s != Status::Live {
            f.push(("status".into(), word(s)));
        }
    }

    /// All that's said of an object, without what's in it.
    fn object(&self, o: &Object) -> Fields {
        let mut f: Fields = vec![];
        self.id(&mut f, &o.id);
        self.omit("labels of other programs", o.labels.len());
        self.omit("unknown fields", o.extra.len());
        if let Some(s) = o.subtype {
            f.push(("kind".into(), word(s)));
        }
        if let Some(n) = o.count.filter(|_| o.kind == ObjectKind::Node) {
            f.push(("count".into(), whole(n)));
        }
        if o.external {
            f.push(("external".into(), yes()));
        }
        self.status(&mut f, o.status);
        self.put(&mut f, "caption", &o.caption);
        self.put(&mut f, "description", &o.description);
        match &o.teams[..] {
            [] => {}
            [t] if self.m.teams.contains_key(t) => f.push(("owner".into(), Y::text(self.m.name_of(Kind::Team, t)))),
            l => f.push(("owner".into(), self.named(Kind::Team, l))),
        }
        if !o.technologies.is_empty() {
            f.push(("technologies".into(), self.named(Kind::Technology, &o.technologies)));
        }
        if let Some(i) = o.icon.as_ref().filter(|i| self.m.technologies.contains_key(*i)) {
            f.push(("icon".into(), Y::text(self.m.name_of(Kind::Technology, i))));
        }
        self.tags(&mut f, &o.tags);
        if !o.groups.is_empty() {
            f.push(("groups".into(), Y::List(o.groups.iter().map(|g| Y::text(self.short(&self.names.groups, g, None))).collect())));
        }
        self.links(&mut f, &o.links);
        self.places(&mut f, &o.places);
        if o.locked {
            f.push(("locked".into(), yes()));
        }
        if !o.handles.is_empty() {
            f.push(("handles".into(), Y::List(o.handles.iter().map(Y::text).collect())));
        }
        let mut uses: Vec<&Arc<Connection>> = self.g.outgoing(&o.id).iter().filter_map(|c| self.m.connections.get(c)).collect();
        uses.sort_by_cached_key(|c| (self.m.path_of(&c.to).to_lowercase(), c.name.to_lowercase(), c.id.clone()));
        if !uses.is_empty() {
            f.push(("uses".into(), Y::List(uses.into_iter().map(|c| self.line(c, &o.id)).collect())));
        }
        f
    }

    fn line(&self, c: &Connection, from: &str) -> Y {
        let to = self.object_ref(&c.to, Some(from));
        let mut f: Fields = vec![];
        self.id(&mut f, &c.id);
        if let Some(v) = &c.via {
            f.push(("via".into(), Y::text(self.object_ref(v, Some(from)))));
        }
        if c.direction != Direction::Outgoing {
            f.push(("direction".into(), word(c.direction)));
        }
        if let Some(r) = c.relation {
            f.push(("relation".into(), word(r)));
        }
        self.status(&mut f, c.status);
        self.put(&mut f, "description", &c.description);
        if !c.technologies.is_empty() {
            f.push(("technologies".into(), self.named(Kind::Technology, &c.technologies)));
        }
        self.tags(&mut f, &c.tags);
        self.links(&mut f, &c.links);
        if !c.handles.is_empty() {
            f.push(("handles".into(), Y::List(c.handles.iter().map(Y::text).collect())));
        }
        self.omit("labels of other programs", c.labels.len());
        self.omit("unknown fields", c.extra.len());
        let plain = !super::read::LINE_FIELDS.contains(&to.as_str());
        if f.is_empty() && plain {
            return if c.name.is_empty() { Y::text(to) } else { Y::Map(vec![(to, Y::text(self.say(&c.name)))]) };
        }
        let mut all: Fields = vec![("to".into(), Y::text(to))];
        self.put(&mut all, "name", &c.name);
        all.extend(f);
        Y::Map(all)
    }

    /// An object with all that's in it, below lists for each kind.
    fn with_inside(&self, o: &Object, deep: usize) -> Fields {
        let mut f = self.object(o);
        if deep > 60 {
            return f;
        }
        for (kind, word) in super::read::INSIDE {
            let all: Vec<&Arc<Object>> = self.g.children(&o.id).iter().filter_map(|c| self.m.objects.get(c)).filter(|c| c.kind == *kind).collect();
            if all.is_empty() {
                continue;
            }
            let y = match kind {
                ObjectKind::Instance => Y::List(all.into_iter().map(|c| self.instance(c)).collect()),
                _ => by_name(all.into_iter().map(|c| (self.say(&c.name), self.with_inside(c, deep + 1))).collect()),
            };
            f.push((word.to_string(), y));
        }
        f
    }

    fn instance(&self, o: &Object) -> Y {
        let of = o.of.as_ref().map(|i| self.object_ref(i, None)).unwrap_or_default();
        let f = self.object(o);
        let plain = !super::read::FIELDS.contains(&of.as_str());
        match (f.is_empty() && plain, o.count) {
            (true, None) => Y::text(of),
            (true, Some(n)) => Y::Map(vec![(of, whole(n))]),
            _ => Y::Map([vec![("of".to_string(), Y::text(of))], o.count.map(|n| ("count".to_string(), whole(n))).into_iter().collect(), f].concat()),
        }
    }

    fn groups(&self, domain: &str, up: Option<&Id>, deep: usize) -> Vec<(String, Fields)> {
        let of = |o: &&Arc<Object>| o.kind == ObjectKind::Group && o.domain == domain && o.group_parent.as_ref() == up;
        // one whose own is in another domain is written as if it had none
        let top = |o: &&Arc<Object>| up.is_none() && o.kind == ObjectKind::Group && o.domain == domain && o.group_parent.as_ref().is_some_and(|g| self.m.objects.get(g).is_none_or(|g| g.domain != domain));
        let mut all: Vec<&Arc<Object>> = self.m.objects.values().filter(|o| of(o) || top(o)).collect();
        all.sort_by_cached_key(|o| (o.name.to_lowercase(), o.id.clone()));
        all.into_iter().map(|o| {
            let mut f = self.object(o);
            if top(&o) {
                f.push(("in".into(), Y::text(o.group_parent.as_ref().map(|g| self.short(&self.names.groups, g, None)).unwrap_or_default())));
            }
            let inside = if deep < 60 { self.groups(domain, Some(&o.id), deep + 1) } else { vec![] };
            if !inside.is_empty() {
                f.push(("groups".into(), by_name(inside)));
            }
            (self.say(&o.name), f)
        }).collect()
    }

    /// What's right in a domain.
    fn domain(&self, id: &str, root: &str) -> Fields {
        let mut f: Fields = vec![];
        let groups = self.groups(id, None, 0);
        if !groups.is_empty() {
            f.push(("groups".into(), by_name(groups)));
        }
        for (kind, word) in [(ObjectKind::Actor, "people"), (ObjectKind::System, "systems")] {
            let all = self.g.children(root).iter().filter_map(|c| self.m.objects.get(c)).filter(|c| c.kind == kind);
            let all: Vec<(String, Fields)> = all.map(|c| (self.say(&c.name), self.with_inside(c, 0))).collect();
            if !all.is_empty() {
                f.push((word.into(), by_name(all)));
            }
        }
        f
    }

    fn diagram(&self, d: &Diagram) -> Fields {
        let m = self.m;
        let mut f: Fields = vec![];
        let scope = m.objects.get(&d.scope);
        if d.level != Level::Context {
            f.push(("level".into(), word(d.level)));
        }
        match scope {
            Some(o) if o.kind == ObjectKind::Root => {
                if m.domains.len() > 1 || d.level == Level::Deployment {
                    f.push(("domain".into(), Y::text(m.name_of(Kind::Domain, &o.domain))));
                }
            }
            Some(o) => f.push(("of".into(), Y::text(self.object_ref(&o.id, None)))),
            None => {}
        }
        if let Some(e) = &d.environment {
            f.push(("environment".into(), Y::text(m.name_of(Kind::Environment, e))));
        }
        if let Some(g) = d.group.as_ref().and_then(|g| m.diagram_groups.get(g)) {
            f.push(("group".into(), Y::text(&g.name)));
        }
        self.put(&mut f, "description", &d.description);
        self.omit("drawn elements", d.drawing.len() + d.under.len());
        self.omit("looks of things on diagrams", d.placements.values().filter(|p| p.style.is_some()).count() + d.edges.values().filter(|e| e.style.is_some()).count());
        self.omit("lines bent by hand", d.edges.values().filter(|e| !e.points.is_empty()).count());
        self.omit("diagrams that something leads to", d.landings.len());
        let shows: Vec<Y> = view::in_order(d).into_iter().map(|p| self.placement(p)).collect();
        if !shows.is_empty() {
            f.push(("shows".into(), Y::List(shows)));
        }
        let object = |p: &Id| d.placements.get(p).map(|p| p.object.clone()).unwrap_or_default();
        let usual: BTreeSet<(Id, Id, Id)> = {
            let bare = Diagram { edges: BTreeMap::new(), ..d.clone() };
            let mut n = 0;
            let all = draw_lines(m, &bare, &|_| true, &mut || { n += 1; format!("\u{1}{n}") });
            all.into_iter().filter_map(|c| if let crate::architecture::Command::Show { edge, .. } = c { Some((edge.connection, edge.from, edge.to)) } else { None }).collect()
        };
        let now: BTreeSet<(Id, Id, Id)> = d.edges.values().map(|e| (e.connection.clone(), e.from.clone(), e.to.clone())).collect();
        if usual != now || now.len() != d.edges.len() || d.edges.values().any(|e| e.route != Route::Curved) {
            let mut all: Vec<_> = d.edges.values().map(|e| {
                let line = self.line_ref(&e.connection);
                let c = m.connections.get(&e.connection);
                let (from, to) = (object(&e.from), object(&e.to));
                let mut f: Fields = vec![("line".into(), Y::text(&line))];
                if c.is_none_or(|c| c.from != from) {
                    f.push(("from".into(), Y::text(self.object_ref(&from, None))));
                }
                if c.is_none_or(|c| c.to != to) {
                    f.push(("to".into(), Y::text(self.object_ref(&to, None))));
                }
                if e.route != Route::Curved {
                    f.push(("route".into(), word(e.route)));
                }
                (line.clone(), if f.len() == 1 { Y::text(line) } else { Y::Map(f) })
            }).collect();
            all.sort_by_cached_key(|(l, y)| (l.to_lowercase(), format!("{y:?}")));
            f.push(("lines".into(), Y::List(all.into_iter().map(|l| l.1).collect())));
        }
        f
    }

    fn placement(&self, p: &Placement) -> Y {
        let name = self.object_ref(&p.object, None);
        let kind = self.m.objects.get(&p.object).map(|o| o.kind).unwrap_or_default();
        let open = p.inside.as_ref().is_some_and(|i| i.open);
        let usual = view::first_size(kind) == [p.width, p.height];
        let mut at = vec![Y::number(p.x), Y::number(p.y)];
        if !usual {
            at.extend([Y::number(p.width), Y::number(p.height)]);
        }
        let place = (!self.how.without_places).then_some(Y::List(at));
        let plain = !["object", "at", "open"].contains(&name.as_str());
        match place {
            None if !open => Y::text(name),
            Some(at) if !open && plain => Y::Map(vec![(name, at)]),
            at => Y::Map([vec![("object".to_string(), Y::text(name))], at.map(|a| ("at".to_string(), a)).into_iter().collect(), if open { vec![("open".to_string(), yes())] } else { vec![] }].concat()),
        }
    }

    fn steps(&self, l: &[Step], deep: usize) -> Y {
        Y::List(l.iter().map(|s| self.step(s, deep)).collect())
    }

    fn step(&self, s: &Step, deep: usize) -> Y {
        let mut f: Fields = vec![];
        self.omit("unknown fields", s.extra.len());
        let some = |o: &Option<Id>| o.as_ref().filter(|o| self.m.objects.contains_key(*o)).map(|o| self.object_ref(o, None));
        let title = self.say(&s.title);
        let said = |f: &mut Fields, k: &str| {
            f.push((k.into(), if title.is_empty() { Y::Nothing } else { Y::text(&title) }));
        };
        let mut told = true;
        match &s.kind {
            StepKind::Introduction => said(&mut f, "introduction"),
            StepKind::Information => said(&mut f, "information"),
            StepKind::Conclusion => said(&mut f, "conclusion"),
            StepKind::Process { object } => {
                f.push(("in".into(), some(object).map_or(Y::Nothing, Y::text)));
                told = false;
            }
            StepKind::Message { connection, from, to, response } => {
                let (a, b) = (some(from), some(to));
                let line = connection.as_ref().filter(|c| self.m.connections.contains_key(*c));
                // the only one there is between them, along or back, needn't be said
                let own = super::read::only_line(&self.names, self.m, from.as_ref(), to.as_ref(), *response);
                let usual = own.as_ref() == line && line.is_some();
                if let (Some(a), Some(b), true, false, true) = (&a, &b, usual, *response, s.detail.is_empty()) {
                    let way = format!("{a}{ARROW}{b}");
                    let whole = if title.is_empty() { way.clone() } else { format!("{way}: {title}") };
                    // the same way it's read
                    if super::read::told_way(&self.names, &whole) == Some((from.clone().unwrap_or_default(), to.clone().unwrap_or_default(), title.clone())) {
                        return if title.is_empty() { Y::text(way) } else { Y::Map(vec![(way, Y::text(&title))]) };
                    }
                }
                f.push(("from".into(), a.map_or(Y::Nothing, Y::text)));
                f.push(("to".into(), b.map_or(Y::Nothing, Y::text)));
                if !usual {
                    f.push(("line".into(), line.map_or(Y::Nothing, |c| Y::text(self.line_ref(c)))));
                }
                if *response {
                    f.push(("answer".into(), yes()));
                }
                told = false;
            }
            StepKind::Alternate { paths } | StepKind::Parallel { paths } => {
                let k = if matches!(s.kind, StepKind::Alternate { .. }) { "either" } else { "together" };
                let all: Vec<Y> = paths.iter().map(|p| {
                    self.omit("unknown fields", p.extra.len());
                    let steps = if deep < 20 { self.steps(&p.steps, deep + 1) } else { Y::List(vec![]) };
                    Y::Map(vec![("path".into(), Y::text(self.say(&p.name))), ("steps".into(), steps)])
                }).collect();
                f.push((k.into(), Y::List(all)));
                told = false;
            }
            StepKind::Subflow { flow } => {
                f.push(("flow".into(), flow.as_ref().filter(|i| self.m.flows.contains_key(*i)).map_or(Y::Nothing, |i| Y::text(self.short(&self.names.flows, i, None)))));
                told = false;
            }
        }
        if !told {
            self.put(&mut f, "title", &s.title);
        }
        self.put(&mut f, "detail", &s.detail);
        Y::Map(f)
    }

    fn decision(&self, d: &Decision) -> Fields {
        let mut f: Fields = vec![("number".into(), whole(d.number))];
        if d.status != DecisionStatus::Draft {
            f.push(("status".into(), word(d.status)));
        }
        f.extend(d.date.as_ref().map(|d| ("date".to_string(), Y::text(d))));
        if !self.how.redact {
            self.put(&mut f, "author", &d.author);
        }
        for (k, s) in [("summary", &d.summary), ("context", &d.context), ("decision", &d.decision), ("notes", &d.notes)] {
            self.put(&mut f, k, s);
        }
        self.links(&mut f, &d.links);
        let list = |k: &str, l: Vec<Y>| (!l.is_empty()).then(|| (k.to_string(), Y::List(l)));
        f.extend(list("about", d.objects.iter().filter(|o| self.m.objects.contains_key(*o)).map(|o| Y::text(self.object_ref(o, None))).collect()));
        f.extend(list("diagrams", d.diagrams.iter().filter(|o| self.m.diagrams.contains_key(*o)).map(|o| Y::text(self.short(&self.names.diagrams, o, None))).collect()));
        f.extend(list("decisions", d.decisions.iter().filter_map(|o| self.m.decisions.get(o)).map(|o| whole(o.number)).collect()));
        self.omit("unknown fields", d.extra.len());
        f
    }

    fn rules(&self) -> Vec<(String, Fields)> {
        let mut out = vec![];
        for (_, r) in in_order(self.m) {
            let Check::Known(what) = &r.check else {
                self.omit("rules of a newer version", 1);
                continue;
            };
            if r.is_adrift(self.m) {
                self.omit("rules about something that's gone", 1);
                continue;
            }
            let mut f: Fields = vec![("severity".into(), word(r.severity))];
            self.put(&mut f, "why", &r.why);
            f.extend(r.off.then(|| ("off".to_string(), yes())));
            let mut w = (**what).clone();
            for (k, id) in w.refers() {
                *id = match k {
                    Kind::Object => self.object_ref(id, None),
                    Kind::Tag => self.names.tags.short(id, None).0,
                    k => self.m.name_of(k, id),
                };
            }
            if let Y::Map(l) = from_json(&serde_json::to_value(&w).unwrap_or_default()) {
                f.push(("kind".into(), Y::text(what.id())));
                f.extend(l.into_iter().filter(|(k, _)| k != "kind"));
            }
            // a rule about files has no use for those of things, which can be there if it was about these before
            let there = |k: &str| what.is_of_code() != (self.m.connections.contains_key(k) || self.m.objects.contains_key(k));
            let mut except: Vec<(String, String)> = r.except.iter().filter(|e| there(e.0)).map(|(k, e)| {
                let of = if self.m.connections.contains_key(k) { Some(self.line_ref(k)).filter(|s| self.names.either(s) == Found::One(k.clone())).unwrap_or_else(|| self.by_id(k)) } else if self.m.objects.contains_key(k) { self.object_ref(k, None) } else { k.clone() };
                (of, self.say(&e.reason))
            }).collect();
            except.sort();
            let except: Vec<Y> = except.into_iter().map(|(of, why)| Y::Map(vec![("what".into(), Y::text(of)), ("because".into(), Y::text(why))])).collect();
            if !except.is_empty() {
                f.push(("except".into(), Y::List(except)));
            }
            self.put(&mut f, "set", &r.from);
            out.push((r.name.clone(), f));
        }
        out
    }

    fn all(&self) -> Fields {
        let m = self.m;
        let l = &m.landscape;
        let mut f: Fields = vec![(KEY.into(), whole(VERSION))];
        self.put(&mut f, "name", &l.name);
        self.put(&mut f, "description", &l.description);
        if l.words != Words::App {
            f.push(("words".into(), word(l.words)));
        }
        let mut domains: Vec<_> = m.domains.values().collect();
        domains.sort_by(|a, b| a.order.total_cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
        let simple = matches!(&domains[..], [d] if d.description.is_empty() && d.handles.is_empty() && !self.how.ids);
        if simple {
            f.push(("domain".into(), Y::text(self.say(&domains[0].name))));
        } else if let Some(d) = l.default_domain.as_ref().and_then(|d| m.domains.get(d)).filter(|d| d.id != domains[0].id) {
            f.push(("first".into(), Y::text(self.say(&d.name))));
        }
        let mut list = |k: &str, all: Vec<(String, Fields)>| if !all.is_empty() {
            // names alone are a list of these
            let y = if all.iter().all(|a| a.1.is_empty() && !a.0.trim().is_empty()) { Y::List(all.into_iter().map(|a| Y::text(a.0)).collect()) } else { by_name(all) };
            f.push((k.into(), y));
        };
        let mut teams: Vec<_> = m.teams.values().collect();
        teams.sort_by_cached_key(|t| (t.name.to_lowercase(), t.id.clone()));
        list("teams", teams.into_iter().map(|t| {
            let mut f = vec![];
            self.put(&mut f, "color", &t.color);
            self.put(&mut f, "description", &t.description);
            (self.say(&t.name), f)
        }).collect());
        list("tags", crate::architecture::inventory::tags_in_order(m).into_iter().map(|(g, tags)| {
            let own = |t: &str| if t.is_empty() { Y::Nothing } else { Y::text(t) };
            let tags: Vec<(String, Y)> = tags.iter().map(|t| (self.say(&t.name), own(&t.color))).collect();
            let plain = g.icon.is_empty() && !tags.iter().any(|t| matches!(t.0.as_str(), "icon" | "tags" | "name"));
            let mut f: Fields = vec![];
            if plain {
                return (self.say(&g.name), if tags.is_empty() { vec![("tags".into(), Y::Map(vec![]))] } else { tags });
            }
            self.put(&mut f, "icon", &g.icon);
            f.push(("tags".into(), Y::Map(tags)));
            (self.say(&g.name), f)
        }).collect());
        let mut technologies: Vec<_> = m.technologies.values().collect();
        technologies.sort_by_cached_key(|t| (t.name.to_lowercase(), t.id.clone()));
        let used: HashSet<&Id> = m.objects.values().flat_map(|o| o.technologies.iter().chain(&o.icon)).chain(m.connections.values().flat_map(|c| &c.technologies)).collect();
        list("technologies", technologies.into_iter().filter_map(|t| {
            let known = crate::architecture::technologies::CATALOG.iter().find(|k| crate::architecture::plain_name(k.name) == crate::architecture::plain_name(&t.name));
            let mut f: Fields = vec![];
            let same = known.map(|k| k.record(t.id.clone()));
            // what the catalog says needn't be written
            let mut own = |k: &str, v: &str, usual: &dyn Fn(&crate::architecture::Technology) -> String| if same.as_ref().map(usual).as_deref().unwrap_or_default() != v { f.push((k.into(), Y::text(self.say(v)))) };
            own("description", &t.description, &|k| k.description.clone());
            own("url", &t.url, &|k| k.url.clone());
            own("docs", &t.docs, &|k| k.docs.clone());
            own("news", &t.news, &|k| k.news.clone());
            if t.custom {
                self.omit("pictures of technologies", 1);
            } else {
                own("icon", &t.icon, &|k| k.icon.clone());
            }
            f.extend(t.area.map(|a| ("area".to_string(), word(a))));
            if let Some(v) = &t.verdict {
                f.push(("ring".into(), word(v.ring)));
                self.put(&mut f, "why", &v.reason);
            }
            // something of the catalog that's used comes by itself
            if f.is_empty() && same.is_some() && used.contains(&t.id) { None } else { Some((self.say(&t.name), f)) }
        }).collect());
        let mut repositories: Vec<_> = l.code.repositories.values().collect();
        repositories.sort_by_cached_key(|r| (crate::architecture::plain_name(&r.name), r.name.clone()));
        let repositories: Vec<_> = repositories.into_iter().map(|r| {
            let mut f = vec![];
            // without whoever signs in there, which a repository is known by all the same
            let own = crate::architecture::code::repository_address(&r.url).filter(|_| self.how.redact && redacted(&r.url) != r.url);
            self.put(&mut f, "url", own.as_ref().unwrap_or(&r.url));
            self.put(&mut f, "branch", &r.branch);
            (r.name.clone(), f)
        }).collect();
        list("repositories", repositories);
        if simple {
            f.extend(self.domain(&domains[0].id, &domains[0].root));
        } else {
            let all = domains.iter().map(|d| {
                let mut f: Fields = vec![];
                if self.how.ids {
                    f.push(("id".into(), Y::text(&d.id)));
                }
                self.put(&mut f, "description", &d.description);
                if !d.handles.is_empty() {
                    f.push(("handles".into(), Y::List(d.handles.iter().map(Y::text).collect())));
                }
                f.extend(self.domain(&d.id, &d.root));
                (self.say(&d.name), f)
            }).collect();
            f.push(("domains".into(), by_name(all)));
        }
        let mut list = |k: &str, all: Vec<(String, Fields)>| if !all.is_empty() { f.push((k.into(), by_name(all))) };
        list("environments", m.environments_in_order().iter().map(|e| {
            let mut f = vec![];
            if self.how.ids {
                f.push(("id".into(), Y::text(&e.id)));
            }
            self.put(&mut f, "color", &e.color);
            self.put(&mut f, "description", &e.description);
            for (kind, word) in [(ObjectKind::Infrastructure, "infrastructure"), (ObjectKind::Node, "nodes")] {
                let mut all: Vec<&Arc<Object>> = m.objects.values().filter(|o| o.kind == kind && o.parent.as_ref() == Some(&e.id)).collect();
                all.sort_by_cached_key(|o| (o.name.to_lowercase(), o.id.clone()));
                if !all.is_empty() {
                    f.push((word.into(), by_name(all.into_iter().map(|o| (self.say(&o.name), self.with_inside(o, 0))).collect())));
                }
            }
            (self.say(&e.name), f)
        }).collect());
        let mut diagrams: Vec<_> = m.diagrams.values().collect();
        diagrams.sort_by_cached_key(|d| (d.level, m.path_of(&d.scope).to_lowercase(), d.order as i64, d.name.to_lowercase(), d.id.clone()));
        list("diagrams", diagrams.iter().map(|d| {
            let mut f: Fields = vec![];
            if self.how.ids || self.needed.borrow().contains(&d.id) {
                f.push(("id".into(), Y::text(&d.id)));
            }
            f.extend(self.diagram(d));
            (self.say(&d.name), f)
        }).collect());
        let mut flows: Vec<_> = m.flows.values().collect();
        flows.sort_by(|a, b| a.order.total_cmp(&b.order).then_with(|| (a.name.to_lowercase(), &a.id).cmp(&(b.name.to_lowercase(), &b.id))));
        list("flows", flows.iter().map(|x| {
            let mut f: Fields = vec![];
            if self.how.ids || self.needed.borrow().contains(&x.id) {
                f.push(("id".into(), Y::text(&x.id)));
            }
            f.push(("on".into(), Y::text(self.short(&self.names.diagrams, &x.diagram, None))));
            self.put(&mut f, "description", &x.description);
            f.push(("steps".into(), self.steps(&x.steps, 0)));
            (self.say(&x.name), f)
        }).collect());
        let mut decisions: Vec<_> = m.decisions.values().collect();
        decisions.sort_by(|a, b| (a.number, &a.id).cmp(&(b.number, &b.id)));
        list("decisions", decisions.iter().map(|d| (self.say(&d.title), self.decision(d))).collect());
        list("rules", self.rules());
        let checks = &l.checks;
        self.omit("limits for findings and what was said about them", checks.limits.len() + checks.notes.len());
        self.omit("days with how much was in the code", l.code.days.len());
        self.omit("folders left out of the model", l.code.passed.len());
        self.omit("unknown fields", l.extra.len() + m.extra.len());
        f
    }
}

/// The whole model as a text.
pub fn write(m: &Model, how: Ways) -> Written {
    let mut w = Writer { m, g: Graph::new(m), how, names: AllNames::new(m), ids: Ids::new(m), needed: RefCell::default(), omitted: RefCell::default() };
    let mut all = w.all();
    // what's referred to by its id has to have it, and that may be written before
    if !how.ids && !w.needed.borrow().is_empty() {
        w.omitted = RefCell::default();
        all = w.all();
    }
    let omitted = w.omitted.into_inner().into_iter().collect();
    Written { text: Y::Map(all).to_string(), omitted }
}
