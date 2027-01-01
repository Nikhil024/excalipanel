//! What a model's records are to each other, and whether they fit together.

use super::{
    Code, Diagram, Error, Id, Kind, Level, MAX_PATH_DEPTH, Model, Object, ObjectKind, Project, Record, Step, StepKind,
};
use super::{MOST_ATTACHED, MOST_ATTACHED_IN_ALL, MOST_IN_DOCUMENT, MOST_WRITTEN};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

/// A name as it's compared with others: neither case nor spaces make a difference.
pub fn plain_name(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

/// The kind that a name says it is, such as "Orders database".
pub fn known_word(name: &str) -> Option<ObjectKind> {
    let words = plain_name(name);
    let last = words.split(' ').next_back()?;
    Some(match last {
        "actor" | "person" | "user" | "customer" | "role" => ObjectKind::Actor,
        "system" | "platform" => ObjectKind::System,
        "app" | "application" | "container" | "service" | "microservice" | "website" | "frontend" | "backend" | "api" | "gateway" | "worker" | "function" | "job" => {
            ObjectKind::App
        }
        "store" | "database" | "db" | "queue" | "topic" | "bucket" | "cache" | "storage" | "table" => ObjectKind::Store,
        "component" | "module" | "package" | "library" => ObjectKind::Component,
        "class" | "interface" | "struct" | "enum" => ObjectKind::Code,
        "group" | "region" | "cluster" | "zone" | "boundary" => ObjectKind::Group,
        "node" | "cloud" | "server" | "runtime" => ObjectKind::Node,
        "balancer" | "firewall" | "dns" => ObjectKind::Infrastructure,
        _ => return None,
    })
}

/// Lookups that would be slow without an index. Made anew for each revision.
#[derive(Default, Debug, PartialEq)]
pub struct Graph {
    children: HashMap<Id, Vec<Id>>,
    outgoing: HashMap<Id, Vec<Id>>,
    incoming: HashMap<Id, Vec<Id>>,
    through: HashMap<Id, Vec<Id>>,
    diagrams: HashMap<Id, Vec<Id>>,
    object_in: HashMap<Id, Vec<Id>>,
    connection_in: HashMap<Id, Vec<Id>>,
    members: HashMap<Id, Vec<Id>>,
    instances: HashMap<Id, Vec<Id>>,
}

fn list<'a>(map: &'a HashMap<Id, Vec<Id>>, id: &str) -> &'a [Id] {
    map.get(id).map_or(&[], |v| v)
}

impl Graph {
    pub fn new(m: &Model) -> Graph {
        let mut g = Graph::default();
        fn put(map: &mut HashMap<Id, Vec<Id>>, k: &str, v: &str) {
            let l = map.entry(k.into()).or_default();
            if l.last().is_none_or(|l| l != v) {
                l.push(v.into());
            }
        }
        for o in m.objects.values() {
            if let Some(p) = &o.parent {
                put(&mut g.children, p, &o.id);
            }
            for group in o.groups.iter().chain(&o.group_parent) {
                put(&mut g.members, group, &o.id);
            }
            if let Some(of) = &o.of {
                put(&mut g.instances, of, &o.id);
            }
        }
        for l in g.children.values_mut() {
            l.sort_by_cached_key(|id| (m.objects[id].kind, plain_name(&m.objects[id].name)));
        }
        for c in m.connections.values() {
            put(&mut g.outgoing, &c.from, &c.id);
            put(&mut g.incoming, &c.to, &c.id);
            if let Some(v) = &c.via {
                put(&mut g.through, v, &c.id);
            }
        }
        for d in m.diagrams.values() {
            put(&mut g.diagrams, &d.scope, &d.id);
            for p in d.placements.values() {
                put(&mut g.object_in, &p.object, &d.id);
            }
            for e in d.edges.values() {
                put(&mut g.connection_in, &e.connection, &d.id);
            }
        }
        for l in g.diagrams.values_mut() {
            l.sort_by(|a, b| {
                let (a, b) = (&m.diagrams[a], &m.diagrams[b]);
                // those that look into it come first, as going into it leads to one of them
                let beside = |d: &Diagram| d.level == Level::Deployment;
                beside(a).cmp(&beside(b)).then(a.order.total_cmp(&b.order)).then_with(|| a.created.cmp(&b.created)).then_with(|| a.id.cmp(&b.id))
            });
        }
        g
    }

    /// What's right in an object, by kind and name.
    pub fn children(&self, id: &str) -> &[Id] {
        list(&self.children, id)
    }
    /// The connections that start at it.
    pub fn outgoing(&self, id: &str) -> &[Id] {
        list(&self.outgoing, id)
    }
    pub fn incoming(&self, id: &str) -> &[Id] {
        list(&self.incoming, id)
    }
    /// The connections that go through it.
    pub fn through(&self, id: &str) -> &[Id] {
        list(&self.through, id)
    }
    /// The diagrams that look into it, the one it leads to first, and then those of where it runs.
    pub fn diagrams(&self, scope: &str) -> &[Id] {
        list(&self.diagrams, scope)
    }
    /// The same without those of where it runs, as these don't tell what's inside.
    pub fn inside<'a>(&'a self, m: &Model, scope: &str) -> &'a [Id] {
        let all = self.diagrams(scope);
        let n = all.iter().position(|d| m.diagrams.get(d).is_some_and(|d| d.level == Level::Deployment)).unwrap_or(all.len());
        &all[..n]
    }
    /// The instances of a system, an app or a store.
    pub fn instances(&self, of: &str) -> &[Id] {
        list(&self.instances, of)
    }
    /// The diagrams an object is on.
    pub fn shown_in(&self, object: &str) -> &[Id] {
        list(&self.object_in, object)
    }
    /// The diagrams a connection is on.
    pub fn drawn_in(&self, connection: &str) -> &[Id] {
        list(&self.connection_in, connection)
    }
    /// The objects and groups that are in a group.
    pub fn members(&self, group: &str) -> &[Id] {
        list(&self.members, group)
    }

    /// An object and all that's in it, itself first.
    pub fn with_inside(&self, id: &str) -> Vec<Id> {
        let mut all = vec![id.to_string()];
        let mut i = 0;
        while i < all.len() {
            let more = self.children(&all[i]).to_vec();
            all.extend(more);
            i += 1;
        }
        all
    }
}

/// The same by any way to look up objects. Nothing whole is in more than three others, so it only goes on to end at a cycle.
fn within<'a>(id: &str, outer: &str, get: impl Fn(&str) -> Option<&'a Arc<Object>>) -> bool {
    let mut next = get(id).and_then(|o| o.parent.as_deref());
    for _ in 0..1000 {
        match next {
            Some(p) if p == id => return false,
            Some(p) if p == outer => return get(p).is_some(),
            Some(p) => next = get(p).and_then(|o| o.parent.as_deref()),
            None => return false,
        }
    }
    false
}

/// How deep objects can be in each other. Groups can too, and nothing real comes close.
pub const MOST_INSIDE: usize = 100;

impl Model {
    /// What an object is in, the nearest first. Ends at a cycle, should there be one.
    pub fn above(&self, id: &str) -> Vec<Arc<Object>> {
        let mut out: Vec<Arc<Object>> = vec![];
        // hardly anything is this deep, and looking through a few is quicker than keeping a set
        let mut seen: HashSet<Id> = HashSet::new();
        let mut next = self.objects.get(id).and_then(|o| o.parent.clone());
        while let Some(o) = next.and_then(|p| self.objects.get(&p)) {
            if out.len() == 24 {
                seen = out.iter().map(|a| a.id.clone()).collect();
            }
            let again = if seen.is_empty() { out.iter().any(|a| a.id == o.id) } else { !seen.insert(o.id.clone()) };
            if o.id == id || again {
                break;
            }
            out.push(o.clone());
            next = o.parent.clone();
        }
        out
    }

    /// Whether an object is the other one, or somewhere in it.
    pub fn is_within(&self, id: &str, outer: &str) -> bool {
        id == outer || within(id, outer, |i| self.objects.get(i))
    }

    /// An object's name with those it's in, such as "Shop / API". Without the domain.
    pub fn path_of(&self, id: &str) -> String {
        let above = self.above(id);
        let names = above.iter().rev().filter(|o| o.kind != ObjectKind::Root).map(|o| o.name.as_str());
        let own = self.objects.get(id).map_or("", |o| o.name.as_str());
        names.chain([own]).collect::<Vec<_>>().join(" / ")
    }

    /// What people know a record by.
    pub fn name_of(&self, kind: Kind, id: &str) -> String {
        match self.get(kind, id) {
            Some(r) => self.title(&r),
            None => id.into(),
        }
    }

    pub fn title(&self, r: &Record) -> String {
        match r {
            Record::Landscape(r) => r.name.clone(),
            Record::Domain(r) => r.name.clone(),
            Record::Object(r) if r.kind == ObjectKind::Root => {
                self.domains.get(&r.domain).map_or(String::new(), |d| d.name.clone())
            }
            Record::Environment(r) => r.name.clone(),
            Record::Object(r) => r.name.clone(),
            Record::Connection(r) if r.name.is_empty() => {
                format!("{} to {}", self.name_of(Kind::Object, &r.from), self.name_of(Kind::Object, &r.to))
            }
            Record::Connection(r) => r.name.clone(),
            Record::Diagram(r) => r.name.clone(),
            Record::DiagramGroup(r) => r.name.clone(),
            Record::Flow(r) => r.name.clone(),
            Record::TagGroup(r) => r.name.clone(),
            Record::Tag(r) => r.name.clone(),
            Record::Technology(r) => r.name.clone(),
            Record::Team(r) => r.name.clone(),
            Record::Decision(r) => r.title.clone(),
            Record::Contract(r) => r.name.clone(),
            Record::Channel(r) => r.name.clone(),
            Record::Document(r) => r.title.clone(),
        }
    }

    /// A contract, a channel or a document by its name.
    pub(super) fn records_named(&self, kind: Kind, name: &str) -> Option<Record> {
        let name = plain_name(name);
        match kind {
            Kind::Contract => self.contracts.values().find(|c| plain_name(&c.name) == name).cloned().map(Record::Contract),
            Kind::Channel => self.channels.values().find(|c| plain_name(&c.name) == name).cloned().map(Record::Channel),
            Kind::Document => self.documents.values().find(|d| plain_name(&d.title) == name).cloned().map(Record::Document),
            _ => None,
        }
    }

    fn by_id(&self) -> HashMap<&str, &Arc<Object>> {
        self.objects.iter().map(|(id, o)| (id.as_str(), o)).collect()
    }

    pub fn is_environment(&self, id: &str) -> bool {
        self.environments.contains_key(id)
    }

    /// Everything that's wrong with it, the most basic first. A model that's in use has nothing.
    pub fn problems(&self) -> Vec<Error> {
        let mut c = Check { m: self, at: self.by_id(), found: vec![], about: About::Ids };
        c.ids();
        c.about = About::Domains;
        c.domains();
        c.about = About::Objects;
        c.objects();
        c.about = About::Connections;
        c.connections();
        c.about = About::Diagrams;
        self.diagrams.values().for_each(|d| c.diagram(d));
        // those of landscape diagrams are in no object
        self.diagram_groups.values().filter(|g| g.scope != self.landscape.id).for_each(|g| {
            c.there(&g.id, &g.name, "scope", Kind::Object, &g.scope);
        });
        c.about = About::Rest;
        c.names();
        c.flows();
        c.rest();
        // what's missing is said before what it leads to
        c.found.sort_by_key(|(about, e)| match (about, e.code) {
            (About::Objects, Code::Cycle) => (About::Domains, 1, 0),
            (a, Code::MissingReference) => (*a, 0, 0),
            (a, Code::WrongTarget) => (*a, 1, 0),
            (a, Code::AlreadyPlaced) => (*a, 2, 0),
            (a, _) => (*a, 3, 0),
        });
        c.found.into_iter().map(|(_, e)| e).collect()
    }

    /// References that lead nowhere, though what they're in is still of use. They're only warned about.
    pub fn dangling(&self) -> Vec<Error> {
        let mut c = Check { m: self, at: self.by_id(), found: vec![], about: About::Rest };
        c.limits();
        for o in self.objects.values() {
            if let Some(t) = &o.icon {
                c.there(&o.id, &o.name, "icon", Kind::Technology, t);
            }
        }
        for d in self.diagrams.values() {
            for (object, landing) in &d.landings {
                let leads = self.objects.contains_key(object)
                    && self.diagrams.get(landing).is_some_and(|l| l.scope == *object);
                if !leads {
                    let text = format!("“{}” leads to a diagram that isn't there.", d.name);
                    c.no(Code::MissingReference, &d.id, &format!("landings.{object}"), text);
                }
            }
        }
        for f in self.flows.values() {
            c.targets(&f.id, &f.name, &f.steps);
        }
        for d in self.decisions.values() {
            c.all_there(&d.id, &d.title, "objects", Kind::Object, &d.objects);
            c.all_there(&d.id, &d.title, "diagrams", Kind::Diagram, &d.diagrams);
            c.all_there(&d.id, &d.title, "decisions", Kind::Decision, &d.decisions);
        }
        c.found.into_iter().map(|(_, e)| e).collect()
    }
}

impl Project {
    /// The same for all of a project, with its images.
    pub fn dangling(&self) -> Vec<Error> {
        let mut found = self.model.dangling();
        let mut no = |id: &str, field: String, message: String| {
            found.push(Error { code: Code::MissingReference, id: id.into(), field, message });
        };
        for t in self.model.technologies.values() {
            if t.custom && !self.files.contains_key(&t.icon) {
                no(&t.id, "icon".into(), format!("The icon of “{}” isn't there.", t.name));
            }
        }
        for d in self.model.diagrams.values() {
            for (list, all) in [("under", &d.under), ("drawing", &d.drawing)] {
                for e in all {
                    if e.file_id.as_ref().is_some_and(|f| !self.files.contains_key(f)) {
                        no(&d.id, format!("{list}.{}.fileId", e.id), format!("An image on “{}” isn't there.", d.name));
                    }
                }
            }
        }
        found
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum About {
    Ids,
    Domains,
    Objects,
    Connections,
    Diagrams,
    Rest,
}

struct Check<'a> {
    m: &'a Model,
    /// The objects again, as each is looked for many times in a large model.
    at: HashMap<&'a str, &'a Arc<Object>>,
    found: Vec<(About, Error)>,
    about: About,
}

impl Check<'_> {
    fn is_within(&self, id: &str, outer: &str) -> bool {
        id == outer || within(id, outer, |i| self.at.get(i).copied())
    }

    /// What's deeper than anybody needs. A file that has it is still opened with all that's in it, but nothing can make it so.
    fn limits(&mut self) {
        type Up = fn(&Object) -> Option<&Id>;
        let ways: [(&str, Up); 2] = [("parent", |o| o.parent.as_ref()), ("groupParent", |o| o.group_parent.as_ref())];
        for (field, up) in ways {
            // how many each is in, from the top down
            let mut deep: HashMap<&str, usize> = HashMap::new();
            for o in self.m.objects.values().filter(|o| up(o).is_some()) {
                let mut way: Vec<&str> = vec![];
                let mut now = Some(o.id.as_str());
                let mut from = 0;
                // one that isn't there, or that's in itself, is told of elsewhere
                while let Some(id) = now.filter(|id| self.at.contains_key(id) && way.len() <= self.at.len()) {
                    if let Some(n) = deep.get(id) {
                        from = n + 1;
                        break;
                    }
                    way.push(id);
                    now = up(self.at[id]).map(String::as_str);
                }
                deep.extend(way.into_iter().rev().enumerate().map(|(i, id)| (id, from + i)));
            }
            for o in self.m.objects.values().filter(|o| deep.get(o.id.as_str()).is_some_and(|n| *n > MOST_INSIDE)) {
                self.no(Code::InvalidField, &o.id, field, format!("“{}” would be in more than {MOST_INSIDE} others.", o.name));
            }
        }
        let m = self.m;
        let texts = m.contracts.values().map(|c| (&c.id, &c.name, "text", &c.text, MOST_WRITTEN));
        let texts = texts.chain(m.channels.values().map(|c| (&c.id, &c.name, "schema", &c.schema, MOST_WRITTEN)));
        let texts = texts.chain(m.documents.values().map(|d| (&d.id, &d.title, "text", &d.text, MOST_IN_DOCUMENT)));
        for (id, name, field, _, most) in texts.filter(|t| t.3.len() > t.4).collect::<Vec<_>>() {
            self.no(Code::InvalidField, id, field, format!("The text of “{name}” would be larger than {} kB.", most >> 10));
        }
        let mut all = 0u64;
        for d in m.documents.values() {
            let size = d.attachments.values().map(|a| a.size).fold(0, u64::saturating_add);
            all = all.saturating_add(size);
            if d.attachments.values().any(|a| a.size > MOST_ATTACHED) {
                self.no(Code::InvalidField, &d.id, "attachments", format!("A file at “{}” is larger than {} MB.", d.title, MOST_ATTACHED >> 20));
            } else if size > 0 && all > MOST_ATTACHED_IN_ALL {
                self.no(Code::InvalidField, &d.id, "attachments", format!("All attached files together would be larger than {} MB.", MOST_ATTACHED_IN_ALL >> 20));
            }
        }
    }

    fn no(&mut self, code: Code, id: &str, field: &str, message: String) {
        self.found.push((self.about, Error { code, id: id.into(), field: field.into(), message }));
    }

    fn name(&mut self, id: &str, name: &str, what: &str) {
        if name.trim().is_empty() {
            self.no(Code::EmptyName, id, "name", format!("A {what} needs a name."));
        }
    }

    fn there(&mut self, id: &str, who: &str, field: &str, kind: Kind, wanted: &str) -> bool {
        let is = if kind == Kind::Object { self.at.contains_key(wanted) } else { self.m.get(kind, wanted).is_some() };
        if !is {
            let kind = serde_json::to_value(kind).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default();
            self.no(Code::MissingReference, id, field, format!("“{who}” refers to {} {kind} that isn't there ({wanted}).", if kind.starts_with(['a', 'e', 'i', 'o']) { "an" } else { "a" }));
        }
        is
    }

    fn all_there(&mut self, id: &str, who: &str, field: &str, kind: Kind, wanted: &[Id]) {
        for w in wanted {
            self.there(id, who, field, kind, w);
        }
    }

    fn ids(&mut self) {
        let m = self.m;
        let mut seen: HashSet<&str> = HashSet::from([m.landscape.id.as_str()]);
        let all = m.domains.keys().chain(m.objects.keys()).chain(m.connections.keys()).chain(m.diagrams.keys());
        let all = all.chain(m.environments.keys()).chain(m.diagram_groups.keys()).chain(m.flows.keys()).chain(m.tag_groups.keys()).chain(m.tags.keys());
        let all = all.chain(m.contracts.keys()).chain(m.channels.keys()).chain(m.documents.keys());
        for id in all.chain(m.technologies.keys()).chain(m.teams.keys()).chain(m.decisions.keys()) {
            if !seen.insert(id) {
                self.no(Code::DuplicateId, id, "id", format!("Two records have the id {id}."));
            }
        }
    }

    fn domains(&mut self) {
        let l = &self.m.landscape;
        self.name(&l.id, &l.name, "landscape");
        if self.m.domains.is_empty() {
            self.no(Code::MissingReference, &l.id, "domains", "A landscape needs a domain.".into());
        }
        if let Some(d) = &l.default_domain {
            self.there(&l.id, &l.name, "defaultDomain", Kind::Domain, d);
        }
        let mut roots = HashSet::new();
        for d in self.m.domains.values() {
            self.name(&d.id, &d.name, "domain");
            match self.m.objects.get(&d.root) {
                None => {
                    self.there(&d.id, &d.name, "root", Kind::Object, &d.root);
                }
                Some(r) if r.kind != ObjectKind::Root || r.domain != d.id => {
                    let text = format!("“{}” can't be the root of the domain “{}”.", r.name, d.name);
                    self.no(Code::WrongTarget, &d.id, "root", text);
                }
                Some(r) => {
                    roots.insert(r.id.as_str());
                }
            }
        }
        self.about = About::Objects;
        for o in self.m.objects.values().filter(|o| o.kind == ObjectKind::Root && !roots.contains(o.id.as_str())) {
            if self.m.domains.contains_key(&o.domain) {
                self.no(Code::WrongTarget, &o.id, "domain", format!("The domain already has another root than {}.", o.id));
            }
        }
    }

    fn objects(&mut self) {
        let m = self.m;
        for o in m.objects.values() {
            let who = &o.name;
            if o.kind != ObjectKind::Root {
                self.name(&o.id, &o.name, o.kind.word());
            }
            let deployed = o.kind.is_deployed();
            self.there(&o.id, who, "domain", if deployed { Kind::Environment } else { Kind::Domain }, &o.domain);
            match o.parent.as_ref().map(|p| (p, self.at.get(p.as_str()).copied())) {
                None if o.kind == ObjectKind::Root => {}
                None => self.no(Code::MissingReference, &o.id, "parent", format!("“{who}” isn't in anything.")),
                // what's right in an environment has no object that it's in
                Some((p, None)) if matches!(o.kind, ObjectKind::Node | ObjectKind::Infrastructure) && m.is_environment(p) => {
                    if *p != o.domain {
                        self.no(Code::WrongTarget, &o.id, "domain", format!("“{who}” isn't in the environment “{}”.", m.place_name(p)));
                    }
                }
                Some((p, None)) if o.kind == ObjectKind::Instance && m.is_environment(p) => {
                    self.no(Code::WrongTarget, &o.id, "parent", format!("An instance of “{who}” has to be on a node of “{}”.", m.place_name(p)));
                }
                Some(_) if o.kind == ObjectKind::Root => {
                    self.no(Code::WrongTarget, &o.id, "parent", "A domain's root can't be in anything.".into());
                }
                Some((p, None)) => {
                    self.there(&o.id, who, "parent", Kind::Object, p);
                }
                Some((_, Some(_))) if self.goes_round(o, |o| o.parent.as_ref()) => {
                    self.no(Code::Cycle, &o.id, "parent", format!("“{who}” would be inside itself."));
                }
                Some((_, Some(p))) if !o.kind.fits_in(p.kind) => {
                    let text = format!("“{who}” is {}, which can't be in {}.", m.a(o.kind).to_lowercase(), m.a(p.kind).to_lowercase());
                    self.no(Code::WrongTarget, &o.id, "parent", text);
                }
                Some((_, Some(p))) if p.domain != o.domain => {
                    self.no(Code::WrongTarget, &o.id, "domain", format!("“{who}” isn't in the {} of “{}”.", if deployed { "environment" } else { "domain" }, p.name));
                }
                _ => {}
            }
            self.nature(o);
            self.all_there(&o.id, who, "tags", Kind::Tag, &o.tags);
            self.all_there(&o.id, who, "technologies", Kind::Technology, &o.technologies);
            self.all_there(&o.id, who, "teams", Kind::Team, &o.teams);
            for (field, g) in o.groups.iter().map(|g| ("groups", g)).chain(o.group_parent.iter().map(|g| ("groupParent", g))) {
                let is_group = m.objects.get(g).map(|g| g.kind == ObjectKind::Group);
                // groups are in others by `groupParent`, and only they are
                if is_group == Some(false) || is_group.is_some() && (o.kind == ObjectKind::Group) == (field == "groups") {
                    let text = format!("“{who}” can't be in the group “{}”.", m.name_of(Kind::Object, g));
                    self.no(Code::WrongTarget, &o.id, field, text);
                } else if is_group.is_none() {
                    self.there(&o.id, who, field, Kind::Object, g);
                }
            }
            if o.group_parent.is_some() && self.goes_round(o, |o| o.group_parent.as_ref()) {
                self.no(Code::Cycle, &o.id, "groupParent", format!("The group “{who}” would be inside itself."));
            }
        }
    }

    /// What kind of an app it is, what it's an instance of, and how many of it there are.
    fn nature(&mut self, o: &Object) {
        let (m, who) = (self.m, &o.name);
        if let Some(s) = o.subtype.filter(|s| !o.kind.subtypes().contains(s)) {
            self.no(Code::InvalidField, &o.id, "subtype", format!("{} can't be of the type “{}”.", m.a(o.kind), s.name()));
        }
        if o.count.is_some_and(|c| c == 0 || !matches!(o.kind, ObjectKind::Node | ObjectKind::Instance)) {
            let text = if o.count == Some(0) { "There has to be at least one of it.".into() } else { format!("{} has no count.", m.a(o.kind)) };
            self.no(Code::InvalidField, &o.id, "count", text);
        }
        match (&o.of, o.kind) {
            (None, ObjectKind::Instance) => self.no(Code::MissingReference, &o.id, "of", "An instance needs something that it's an instance of.".into()),
            (Some(of), ObjectKind::Instance) => match self.at.get(of.as_str()) {
                None => {
                    self.there(&o.id, who, "of", Kind::Object, of);
                }
                Some(x) if !x.kind.runs() => {
                    let text = format!("“{}” is {}, which has no instances.", x.name, m.a(x.kind).to_lowercase());
                    self.no(Code::WrongTarget, &o.id, "of", text);
                }
                _ => {}
            },
            (Some(_), _) => self.no(Code::InvalidField, &o.id, "of", format!("{} isn't an instance of anything.", m.a(o.kind))),
            _ => {}
        }
        if o.kind.is_deployed() && !o.groups.is_empty() {
            self.no(Code::WrongTarget, &o.id, "groups", format!("“{who}” is on a node or is one, so it can't be in a group."));
        }
    }

    fn goes_round<'a>(&'a self, o: &'a Object, up: impl Fn(&'a Object) -> Option<&'a Id>) -> bool {
        let mut seen = HashSet::from([o.id.as_str()]);
        let mut now = o;
        while let Some(p) = up(now).and_then(|p| self.at.get(p.as_str())) {
            if !seen.insert(&p.id) {
                return true;
            }
            now = p;
        }
        false
    }

    /// Things in the same place, or in each other, have different names. Groups only count among themselves.
    fn names(&mut self) {
        let m = self.m;
        let names: HashMap<&str, String> = m.objects.values().map(|o| (o.id.as_str(), plain_name(&o.name))).collect();
        let mut taken: HashMap<(&str, bool, &str), &Object> = HashMap::new();
        for g in m.diagram_groups.values() {
            self.name(&g.id, &g.name, "group");
        }
        // instances have the name of what they're of, and there can be several
        let named = |o: &&Arc<Object>| !matches!(o.kind, ObjectKind::Root | ObjectKind::Instance) && !names[o.id.as_str()].is_empty();
        for o in m.objects.values().filter(named) {
            let Some(parent) = &o.parent else { continue };
            let name = names[o.id.as_str()].as_str();
            let group = o.kind == ObjectKind::Group;
            let place = if group { o.group_parent.as_ref().unwrap_or(parent) } else { parent };
            if let Some(other) = taken.insert((place, group, name), o) {
                let place = m.objects.get(place).map_or_else(|| m.place_name(place), |p| m.title(&Record::Object(p.clone())));
                let text = format!("“{place}” already has {} called “{}”.", m.a(other.kind).to_lowercase(), o.name);
                self.no(Code::DuplicateName, &o.id, "name", text);
            }
            let mut up = self.at.get(parent.as_str());
            // it ends at a cycle, should there be one
            for _ in 0..1000 {
                match up.filter(|u| u.id != o.id) {
                    Some(u) if u.kind == ObjectKind::Root || names[u.id.as_str()] != name => up = u.parent.as_ref().and_then(|p| self.at.get(p.as_str())),
                    _ => break,
                }
            }
            if let Some(up) = up.filter(|u| u.id != o.id && names[u.id.as_str()] == name) {
                let text = format!("“{}” is in {} with the same name.", o.name, m.a(up.kind).to_lowercase());
                self.no(Code::EnclosingName, &o.id, "name", text);
            }
        }
        let mut domains = HashSet::new();
        for d in m.domains.values().filter(|d| !d.name.trim().is_empty()) {
            if !domains.insert(plain_name(&d.name)) {
                self.no(Code::DuplicateName, &d.id, "name", format!("There's already a domain called “{}”.", d.name));
            }
        }
        let mut environments = HashSet::new();
        for e in m.environments.values() {
            self.name(&e.id, &e.name, "environment");
            if !e.name.trim().is_empty() && !environments.insert(plain_name(&e.name)) {
                self.no(Code::DuplicateName, &e.id, "name", format!("There's already an environment called “{}”.", e.name));
            }
        }
    }

    fn connections(&mut self) {
        let m = self.m;
        for c in m.connections.values() {
            let who = m.title(&Record::Connection(c.clone()));
            for (field, end) in [("from", Some(&c.from)), ("to", Some(&c.to)), ("via", c.via.as_ref())] {
                let Some(end) = end else { continue };
                match self.at.get(end.as_str()) {
                    None => {
                        self.there(&c.id, &who, field, Kind::Object, end);
                    }
                    Some(o) if matches!(o.kind, ObjectKind::Root | ObjectKind::Group) => {
                        self.no(Code::WrongTarget, &c.id, field, format!("{} can't be connected.", m.a(o.kind)));
                    }
                    Some(o) if field == "via" && (o.id == c.from || o.id == c.to || o.kind == ObjectKind::Actor) => {
                        self.no(Code::WrongTarget, &c.id, field, format!("“{who}” can't go through “{}”.", o.name));
                    }
                    _ => {}
                }
            }
            if self.is_within(&c.from, &c.to) || self.is_within(&c.to, &c.from) {
                let text = if c.from == c.to {
                    "Something can't be connected to itself.".into()
                } else {
                    format!("“{who}” would connect something to what it's inside of.")
                };
                self.no(Code::WrongTarget, &c.id, "to", text);
            }
            self.deployed_ends(&c.id, &who, [Some(&c.from), Some(&c.to), c.via.as_ref()]);
            self.all_there(&c.id, &who, "tags", Kind::Tag, &c.tags);
            self.all_there(&c.id, &who, "technologies", Kind::Technology, &c.technologies);
        }
    }

    /// What's between things that run is that of what they're instances of. Only nodes have connections of their own, within their
    /// environment.
    fn deployed_ends(&mut self, id: &str, who: &str, [from, to, via]: [Option<&Id>; 3]) {
        let m = self.m;
        let at = |x: Option<&Id>| x.and_then(|x| self.at.get(x.as_str()).copied());
        let (Some(a), Some(b)) = (at(from), at(to)) else { return };
        let v = at(via);
        let is = |o: &Object| o.kind.is_deployed();
        if !is(a) && !is(b) {
            if let Some(v) = v.filter(|v| is(v)) {
                self.no(Code::WrongTarget, id, "via", format!("“{who}” can't go through “{}”, which is only in one environment.", v.name));
            }
            return;
        }
        let odd = [("from", a), ("to", b)].into_iter().chain(v.map(|v| ("via", v))).find(|(_, o)| !is(o));
        if let Some((field, o)) = odd {
            let text = format!("“{}” isn't in an environment. Connect a node with an instance of it.", o.name);
            self.no(Code::WrongTarget, id, field, text);
        } else if a.domain != b.domain || v.is_some_and(|v| v.domain != a.domain) {
            self.no(Code::WrongTarget, id, "to", format!("“{who}” would go from one environment to another."));
        } else if a.kind == ObjectKind::Instance && b.kind == ObjectKind::Instance {
            let text = format!("Instances have the connections of what they're of. Connect “{}” and “{}” themselves instead.", m.meant(a).name, m.meant(b).name);
            self.no(Code::WrongTarget, id, "to", text);
        }
    }

    fn diagram(&mut self, d: &Diagram) {
        let m = self.m;
        self.name(&d.id, &d.name, "diagram");
        match m.objects.get(&d.scope) {
            None if d.scope == m.landscape.id => {
                if d.level != Level::Landscape {
                    let text = format!("“{}” is of the whole landscape, so it can only be a landscape diagram.", d.name);
                    self.no(Code::WrongTarget, &d.id, "scope", text);
                }
            }
            None => {
                self.there(&d.id, &d.name, "scope", Kind::Object, &d.scope);
            }
            Some(o) if !o.kind.levels().contains(&d.level) => {
                let text = match o.kind.level_inside() {
                    None => format!("{} can't have diagrams of its own.", m.a(o.kind)),
                    Some(_) => format!("“{}” isn't of the level of the diagrams in “{}”.", d.name, o.name),
                };
                self.no(Code::WrongTarget, &d.id, "scope", text);
            }
            _ => {}
        }
        match &d.environment {
            Some(e) if d.level == Level::Deployment => {
                self.there(&d.id, &d.name, "environment", Kind::Environment, e);
            }
            Some(_) => self.no(Code::InvalidField, &d.id, "environment", format!("“{}” isn't a deployment diagram, so it has no environment.", d.name)),
            None if d.level == Level::Deployment => {
                self.no(Code::MissingReference, &d.id, "environment", format!("“{}” has to say which environment it shows.", d.name));
            }
            None => {}
        }
        if d.key.as_ref().is_some_and(|k| !k.x.is_finite() || !k.y.is_finite()) {
            self.no(Code::InvalidField, &d.id, "key", "A key needs a place.".into());
        }
        if let Some(g) = &d.group
            && self.there(&d.id, &d.name, "group", Kind::DiagramGroup, g)
            && m.diagram_groups[g].scope != d.scope
        {
            self.no(Code::WrongTarget, &d.id, "group", format!("“{}” is in a group of another place.", d.name));
        }
        let mut placed: BTreeMap<&str, &str> = BTreeMap::new();
        for p in d.placements.values() {
            let field = format!("placements.{}.object", p.id);
            if ![p.x, p.y, p.width, p.height, p.z].iter().all(|v| v.is_finite()) || p.width <= 0.0 || p.height <= 0.0 {
                self.no(Code::InvalidField, &d.id, &format!("placements.{}", p.id), "An object needs a size and a place.".into());
            }
            let Some(&o) = self.at.get(p.object.as_str()) else {
                self.there(&d.id, &d.name, &field, Kind::Object, &p.object);
                continue;
            };
            if o.id == d.scope || !d.level.shows(o.kind) {
                let text = format!("{} “{}” can't be on the diagram “{}”.", m.a(o.kind), o.name, d.name);
                self.no(Code::WrongTarget, &d.id, &field, text);
            } else if d.level == Level::Deployment && d.environment.as_ref().is_some_and(|e| *e != o.domain) {
                let text = format!("“{}” is in another environment than that of “{}”.", o.name, d.name);
                self.no(Code::WrongTarget, &d.id, &field, text);
            }
            if placed.insert(&p.object, &p.id).is_some() {
                self.no(Code::AlreadyPlaced, &d.id, &field, format!("“{}” is already on “{}”.", o.name, d.name));
            }
        }
        // on a deployment diagram a connection can be there for several instances
        let deployed = d.level == Level::Deployment;
        let mut drawn = BTreeSet::new();
        for e in d.edges.values() {
            let field = |f: &str| format!("edges.{}.{f}", e.id);
            let Some(c) = m.connections.get(&e.connection) else {
                self.there(&d.id, &d.name, &field("connection"), Kind::Connection, &e.connection);
                continue;
            };
            let name = m.title(&Record::Connection(c.clone()));
            let ends = [("from", &e.from, &c.from), ("to", &e.to, &c.to)].map(|(f, placement, object)| {
                let p = d.placements.get(placement);
                if p.is_none() {
                    let text = format!("“{name}” has an end that isn't on “{}”.", d.name);
                    self.no(Code::MissingReference, &d.id, &field(f), text);
                }
                let meant = |p: &super::Placement| self.at.get(p.object.as_str()).and_then(|o| o.of.clone()).filter(|_| deployed && self.at.get(object.as_str()).is_none_or(|x| !x.kind.is_deployed()));
                p.map(|p| match meant(p) {
                    Some(of) => (of == *object, self.is_within(object, &of)),
                    None => (p.object == *object, self.is_within(object, &p.object)),
                })
            });
            let [Some(from), Some(to)] = ends else { continue };
            let wrong = match e.lower {
                true if !from.1 => Some("from"),
                true if !to.1 || from.0 && to.0 => Some("to"),
                false if !from.0 => Some("from"),
                false if !to.0 => Some("to"),
                _ => None,
            };
            if let Some(f) = wrong {
                let text = format!("“{name}” is drawn between other objects than it connects.");
                self.no(Code::DetachedEdge, &d.id, &field(f), text);
            }
            if !drawn.insert((&e.connection, if deployed { Some((&e.from, &e.to)) } else { None })) {
                self.no(Code::AlreadyPlaced, &d.id, &field("connection"), format!("“{name}” is already on “{}”.", d.name));
            }
        }
    }

    fn flows(&mut self) {
        for f in self.m.flows.values() {
            self.name(&f.id, &f.name, "flow");
            self.there(&f.id, &f.name, "diagram", Kind::Diagram, &f.diagram);
            let mut seen = HashSet::new();
            self.steps(&f.id, &f.name, &f.steps, 0, &mut seen);
        }
    }

    fn steps<'a>(&mut self, id: &str, name: &str, steps: &'a [Step], depth: usize, seen: &mut HashSet<&'a str>) {
        if depth > MAX_PATH_DEPTH {
            return self.no(Code::InvalidField, id, "steps", format!("The paths of “{name}” are too deep."));
        }
        for s in steps {
            if !seen.insert(&s.id) {
                self.no(Code::DuplicateId, id, "steps", format!("Two steps of “{name}” have the id {}.", s.id));
            }
            if let StepKind::Alternate { paths } | StepKind::Parallel { paths } = &s.kind {
                for p in paths {
                    if !seen.insert(&p.id) {
                        self.no(Code::DuplicateId, id, "steps", format!("Two paths of “{name}” have the id {}.", p.id));
                    }
                    self.steps(id, name, &p.steps, depth + 1, seen);
                }
            }
        }
    }

    /// What steps are about.
    fn targets(&mut self, id: &str, name: &str, steps: &[Step]) {
        for s in steps {
            let field = |f: &str| format!("steps.{}.{f}", s.id);
            let mut one = |f: &str, kind: Kind, to: &Option<Id>| {
                if let Some(to) = to {
                    self.there(id, name, &field(f), kind, to);
                }
            };
            match &s.kind {
                StepKind::Process { object } => one("object", Kind::Object, object),
                StepKind::Message { connection, from, to, .. } => {
                    one("connection", Kind::Connection, connection);
                    one("from", Kind::Object, from);
                    one("to", Kind::Object, to);
                }
                StepKind::Subflow { flow } => one("flow", Kind::Flow, flow),
                StepKind::Alternate { paths } | StepKind::Parallel { paths } => {
                    paths.iter().for_each(|p| self.targets(id, name, &p.steps));
                }
                _ => {}
            }
        }
    }

    fn rest(&mut self) {
        let m = self.m;
        for g in m.tag_groups.values() {
            self.name(&g.id, &g.name, "tag group");
        }
        for t in m.tags.values() {
            self.name(&t.id, &t.name, "tag");
            self.there(&t.id, &t.name, "group", Kind::TagGroup, &t.group);
        }
        for t in m.technologies.values() {
            self.name(&t.id, &t.name, "technology");
        }
        for t in m.teams.values() {
            self.name(&t.id, &t.name, "team");
        }
        for d in m.decisions.values() {
            self.name(&d.id, &d.title, "decision");
            if d.decisions.contains(&d.id) {
                self.no(Code::Cycle, &d.id, "decisions", format!("“{}” can't refer to itself.", d.title));
            }
        }
        self.written();
    }

    /// Contracts, channels and documents. What they're about is let go of when it's deleted.
    fn written(&mut self) {
        let m = self.m;
        for c in m.contracts.values() {
            self.name(&c.id, &c.name, "contract");
            self.parties(&c.id, &c.name, [("providers", &c.providers), ("consumers", &c.consumers)]);
        }
        for c in m.channels.values() {
            self.name(&c.id, &c.name, "channel");
            self.parties(&c.id, &c.name, [("producers", &c.producers), ("consumers", &c.consumers)]);
            if let Some(o) = &c.object {
                self.parties(&c.id, &c.name, [("object", std::slice::from_ref(o))]);
            }
        }
        for d in m.documents.values() {
            self.name(&d.id, &d.title, "document");
            self.all_there(&d.id, &d.title, "tags", Kind::Tag, &d.tags);
            self.parties(&d.id, &d.title, [("objects", &d.objects)]);
            self.all_there(&d.id, &d.title, "diagrams", Kind::Diagram, &d.diagrams);
            self.all_there(&d.id, &d.title, "decisions", Kind::Decision, &d.decisions);
        }
    }

    /// The hidden top of a domain has no part in anything.
    fn parties<const N: usize>(&mut self, id: &str, who: &str, lists: [(&str, &[Id]); N]) {
        for (field, l) in lists {
            for o in l {
                if self.there(id, who, field, Kind::Object, o) && self.at[o.as_str()].kind == ObjectKind::Root {
                    self.no(Code::WrongTarget, id, field, format!("“{who}” can't be about the hidden top of a domain."));
                }
            }
        }
    }
}
