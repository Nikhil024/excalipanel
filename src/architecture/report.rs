//! What's written about a part of a model, to be read by people and by programs. It's put together once, and then written as
//! Markdown, as a web page, as text for language models or as a PDF, so that all of these have the same in them.
//!
//! What's outside of the part is only named where something inside leads to it, and nothing else of it is in here.

use super::links::{self, Target};
use super::markdown::{self, Block, Span};
use super::mentions;
use super::picture::{self, Look, Shown};
use super::{Decision, DecisionStatus, Direction, Graph, Id, Kind, Link, Model, Object, ObjectKind, Scope, Status, Step, StepKind, exchange, flows, plain_name, select, view};
use crate::export::escape;
use crate::model::Files;
use base64::Engine;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;

/// A piece of a line.
#[derive(Clone, Debug, PartialEq)]
pub enum Bit {
    Text(String),
    /// Something else in here, by its record.
    To(Kind, Id, String),
    /// A page or a mail address.
    Web(String, String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Line(Vec<Bit>),
    /// What the user wrote.
    Written(Vec<Block>),
    /// What something is, and the value.
    Facts(Vec<(&'static str, Vec<Bit>)>),
    /// The first row has the titles.
    Table(Vec<Vec<Vec<Bit>>>),
    /// A diagram.
    Picture(Id),
    /// The steps of a flow: how deep they are, their number, title and details.
    Steps(Vec<(usize, String, String, Vec<Block>)>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    /// From 1 for a chapter.
    pub level: usize,
    pub title: String,
    /// What it's about, if that's one record.
    pub about: Option<(Kind, Id)>,
    pub body: Vec<Piece>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Report {
    pub title: String,
    /// What part it is of what.
    pub about: String,
    /// Which version, proposal or revision it tells of.
    pub source: String,
    pub sections: Vec<Section>,
    /// Those that are only named, as something in here leads to them.
    pub outside: Vec<(Kind, Id, String)>,
    /// How each record is called in addresses.
    anchors: BTreeMap<(Kind, Id), String>,
    pub redact: bool,
}

fn text(s: impl Into<String>) -> Vec<Bit> {
    vec![Bit::Text(s.into())]
}

pub fn status_name(s: Status) -> &'static str {
    match s {
        Status::Live => "Live",
        Status::Future => "Future",
        Status::Deprecated => "Deprecated",
        Status::Removed => "Removed",
    }
}

pub fn decision_status_name(s: DecisionStatus) -> &'static str {
    match s {
        DecisionStatus::Draft => "Draft",
        DecisionStatus::Accepted => "Accepted",
        DecisionStatus::Rejected => "Rejected",
        DecisionStatus::Superseded => "Superseded",
        DecisionStatus::Deprecated => "Deprecated",
    }
}

/// Whether a decision is told of a part. What's still thought about, or was turned down, is private.
fn is_told(d: &Decision, s: &super::Selection, scope: &Scope, redact: bool) -> bool {
    let about = d.objects.iter().any(|o| s.objects.contains(o)) || d.diagrams.iter().any(|x| s.diagrams.contains(x));
    (*scope == Scope::Landscape || about) && !(redact && matches!(d.status, DecisionStatus::Draft | DecisionStatus::Rejected))
}

/// Only letters, digits and lines, so that it's the same in every format.
fn slug(s: &str) -> String {
    let mut out = String::new();
    for c in plain_name(s).chars() {
        if c.is_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

pub(super) struct Maker<'a> {
    pub m: &'a Model,
    g: &'a Graph,
    pub redact: bool,
    pub here: BTreeSet<(Kind, Id)>,
    outside: BTreeMap<(Kind, Id), String>,
    /// The flows that tell of each.
    told: HashMap<Id, Vec<Id>>,
}

impl Maker<'_> {
    pub fn say(&self, s: &str) -> String {
        if self.redact { exchange::redacted(s) } else { s.into() }
    }

    pub fn name(&self, kind: Kind, id: &str) -> String {
        let n = match kind {
            Kind::Connection => self.m.connections.get(id).map(|c| c.name.clone()).unwrap_or_default(),
            _ => self.m.name_of(kind, id),
        };
        let n = self.say(&n);
        if n.trim().is_empty() { "Without a name".into() } else { n }
    }

    /// Leads there if it's in here. Else it's named, and noted as something outside.
    fn to(&mut self, kind: Kind, id: &str) -> Bit {
        let (key, name) = ((kind, id.to_string()), self.name(kind, id));
        if self.here.contains(&key) {
            return Bit::To(kind, id.into(), name);
        }
        self.outside.insert(key, name.clone());
        Bit::Text(name)
    }

    pub fn all(&mut self, kind: Kind, ids: &[Id]) -> Vec<Bit> {
        let mut out = vec![];
        for id in ids {
            if !out.is_empty() {
                out.push(Bit::Text(", ".into()));
            }
            let b = self.to(kind, id);
            out.push(b);
        }
        out
    }

    pub fn written(&mut self, s: &str) -> Option<Piece> {
        let s = self.say(&if self.redact { markdown::without_local_links(s) } else { s.into() });
        if s.trim().is_empty() {
            return None;
        }
        let mut b = markdown::parse(&s);
        for (k, i) in mentions::of(&s) {
            // so that it's among what's outside if it isn't in here
            if mentions::name(self.m, k, &i).is_some() && !self.is_private(k, &i) {
                self.to(k, &i);
            }
        }
        // what others mustn't know of has no name here either
        let name = |k: Kind, i: &str| mentions::name(self.m, k, i).map(|n| if self.is_private(k, i) { "something that isn't in here".into() } else { self.say(&n) });
        mentions::resolve(&mut b, &name, &|n| n.into());
        Some(Piece::Written(b))
    }

    /// What's still thought about, or was turned down.
    fn is_private(&self, kind: Kind, id: &str) -> bool {
        kind == Kind::Decision && self.redact && !self.here.contains(&(kind, id.to_string()))
    }

    fn links(&self, l: &[Link]) -> Vec<Vec<Bit>> {
        l.iter().filter_map(|l| web_address(&l.url, self.redact).map(|to| vec![Bit::Web(to.clone(), self.say(if l.name.trim().is_empty() { &to } else { &l.name }))])).collect()
    }

    pub fn known(&self, kind: Kind, ids: &[Id]) -> String {
        ids.iter().map(|i| self.name(kind, i)).collect::<Vec<_>>().join(", ")
    }

    fn connections(&mut self, id: &str) -> Option<Piece> {
        let mut all = super::dependencies(self.m, self.g, id);
        all.retain(|d| self.here.contains(&(Kind::Connection, d.connection.id.clone())));
        if all.is_empty() {
            return None;
        }
        // which part of it that is only matters if there are any
        let parts = all.iter().any(|d| d.lower);
        let mut rows = vec![["Connection", "Direction", "With", "Of"][..if parts { 4 } else { 3 }].iter().map(|s| text(*s)).collect::<Vec<_>>()];
        for d in all {
            let way = match d.connection.direction {
                Direction::Both => "both ways",
                Direction::None => "no direction",
                _ if d.outgoing => "out",
                _ => "in",
            };
            let (c, far, near) = (self.to(Kind::Connection, &d.connection.id), self.to(Kind::Object, &d.far), self.to(Kind::Object, &d.near));
            let mut row = vec![vec![c], text(way), vec![far]];
            if parts {
                row.push(if d.lower { vec![near] } else { vec![] });
            }
            rows.push(row);
        }
        Some(Piece::Table(rows))
    }

    fn object(&mut self, o: &Object, level: usize) -> Section {
        let m = self.m;
        let mut facts: Vec<(&'static str, Vec<Bit>)> = vec![("Type", text(view::type_name(m, o)))];
        if let Some(of) = &o.of {
            let b = self.to(Kind::Object, of);
            facts.push(("Instance of", vec![b]));
        }
        if let Some(c) = o.count.filter(|c| *c > 1) {
            let all = m.total_count(&o.id);
            facts.push(("Count", text(if all > u64::from(c) { format!("{c}, and {all} in all") } else { c.to_string() })));
        }
        if o.kind != ObjectKind::Group {
            facts.push(("Status", text(status_name(o.status))));
        }
        match o.parent.as_ref().and_then(|p| m.objects.get(p)) {
            Some(p) if p.kind != ObjectKind::Root => {
                let b = self.to(Kind::Object, &p.id);
                facts.push(("Part of", vec![b]));
            }
            _ if o.kind.is_deployed() => facts.push(("Environment", text(self.say(&m.place_name(&o.domain))))),
            _ => facts.push(("Domain", text(self.name(Kind::Domain, &o.domain)))),
        }
        for (name, kind, ids) in [("Technologies", Kind::Technology, &o.technologies), ("Tags", Kind::Tag, &o.tags), ("Owned by", Kind::Team, &o.teams)] {
            if !ids.is_empty() {
                facts.push((name, text(self.known(kind, ids))));
            }
        }
        if !o.groups.is_empty() {
            facts.push(("Groups", self.all(Kind::Object, &o.groups)));
        }
        let on: Vec<Id> = self.g.shown_in(&o.id).iter().filter(|d| self.here.contains(&(Kind::Diagram, (*d).clone()))).cloned().collect();
        if !on.is_empty() {
            facts.push(("Shown on", self.all(Kind::Diagram, &on)));
        }
        let told: Vec<Id> = self.told.get(&o.id).into_iter().flatten().filter(|f| self.here.contains(&(Kind::Flow, (*f).clone()))).cloned().collect();
        if !told.is_empty() {
            facts.push(("Told in", self.all(Kind::Flow, &told)));
        }
        let runs: Vec<Id> = super::runs_on(m, self.g, &o.id).into_iter().filter(|i| m.objects[i].of.as_ref() == Some(&o.id) && self.here.contains(&(Kind::Object, i.clone()))).collect();
        for i in runs {
            let count = m.total_count(&i);
            let mut at = vec![Bit::Text(format!("{}: ", self.say(&m.place_name(&m.objects[&i].domain)))), Bit::To(Kind::Object, i.clone(), self.say(&m.nodes_of(&i)))];
            at.extend((count > 1).then(|| Bit::Text(format!(", {count} of it"))));
            facts.push(("Runs on", at));
        }
        self.parts_in(&o.id, &mut facts);
        for l in self.links(&o.links) {
            facts.push(("Link", l));
        }
        let mut body = vec![];
        if !o.caption.trim().is_empty() {
            body.push(Piece::Line(text(self.say(&o.caption))));
        }
        body.push(Piece::Facts(facts));
        body.extend(self.written(&o.description));
        if o.kind != ObjectKind::Group {
            body.extend(self.connections(&o.id));
        }
        Section { level, title: self.name(Kind::Object, &o.id), about: Some((Kind::Object, o.id.clone())), body }
    }

    fn steps(&mut self, all: &[Step], numbers: &BTreeMap<Id, String>, depth: usize, out: &mut Vec<(usize, String, String, Vec<Block>)>) {
        for s in all {
            let mut title = self.say(&s.title);
            let about = match &s.kind {
                StepKind::Process { object: Some(o) } => format!("in {}", self.name_or_gone(Kind::Object, o)),
                StepKind::Message { connection, from, to, response } => {
                    let end = |x: &Option<Id>, me: &mut Self| x.as_ref().map_or("?".into(), |x| me.name_or_gone(Kind::Object, x));
                    let (a, b) = (end(from, self), end(to, self));
                    let along = connection.as_ref().map(|c| self.name_or_gone(Kind::Connection, c)).map_or(String::new(), |c| format!(", {c}"));
                    format!("{a} to {b}{along}{}", if *response { ", response" } else { "" })
                }
                StepKind::Subflow { flow: Some(f) } => format!("goes on in the flow {}", self.name_or_gone(Kind::Flow, f)),
                StepKind::Alternate { .. } => "one of these paths".into(),
                StepKind::Parallel { .. } => "all of these at once".into(),
                StepKind::Introduction => "introduction".into(),
                StepKind::Conclusion => "conclusion".into(),
                _ => String::new(),
            };
            if title.trim().is_empty() {
                title = about;
            } else if !about.is_empty() {
                title = format!("{title} ({about})");
            }
            let detail = self.written(&s.detail).map_or(vec![], |p| if let Piece::Written(b) = p { b } else { vec![] });
            out.push((depth, numbers[&s.id].clone(), title, detail));
            for p in s.paths() {
                let name = if p.name.trim().is_empty() { "Path without a name".into() } else { self.say(&p.name) };
                out.push((depth + 1, numbers[&p.id].clone(), name, vec![]));
                self.steps(&p.steps, numbers, depth + 2, out);
            }
        }
    }

    fn name_or_gone(&mut self, kind: Kind, id: &str) -> String {
        if self.m.get(kind, id).is_none() {
            return "something that was deleted".into();
        }
        match self.to(kind, id) {
            Bit::Text(s) | Bit::To(_, _, s) | Bit::Web(_, s) => s,
        }
    }
}

/// Where a link leads if that's for others too: a page, or an address of a person unless these are left out.
pub fn web_address(link: &str, redact: bool) -> Option<String> {
    match links::target(link) {
        Target::Web(u) if !redact || exchange::redacted(&u) == u => Some(u),
        Target::Mail(u) if !redact => Some(u),
        _ => None,
    }
}

/// Puts together what's known about a part of a model. Nothing if there's no such part.
pub fn report(m: &Model, g: &Graph, scope: &Scope, redact: bool) -> Option<Report> {
    let s = select(m, scope)?;
    let keys = |k: Kind, l: &BTreeSet<Id>| l.iter().map(move |i| (k, i.clone())).collect::<Vec<_>>();
    let mut here: BTreeSet<(Kind, Id)> = BTreeSet::new();
    for (k, l) in [(Kind::Object, &s.objects), (Kind::Connection, &s.connections), (Kind::Diagram, &s.diagrams), (Kind::Flow, &s.flows)] {
        here.extend(keys(k, l));
    }
    let mut decisions: Vec<_> = m.decisions.values().filter(|d| is_told(d, &s, scope, redact)).collect();
    decisions.sort_by_key(|d| (d.number, &d.id));
    here.extend(decisions.iter().map(|d| (Kind::Decision, d.id.clone())));
    here.extend(super::report_written::told_of(m, scope, &s.objects, &s.diagrams));
    if *scope == Scope::Landscape {
        here.extend(m.environments.keys().map(|e| (Kind::Environment, e.clone())));
    }
    let mut x = Maker { m, g, redact, here, outside: BTreeMap::new(), told: super::inventory::all_told(m) };
    let landscape = x.say(&m.landscape.name);
    let (title, about, words) = match scope {
        Scope::Landscape => (landscape, "The whole landscape".to_string(), m.landscape.description.clone()),
        Scope::Domain(d) => (x.name(Kind::Domain, d), format!("A domain of {landscape}"), m.domains[d].description.clone()),
        Scope::Object(o) => (x.name(Kind::Object, o), format!("A part of {landscape}, with what's in it"), String::new()),
        Scope::Diagram(d) => (x.name(Kind::Diagram, d), format!("A diagram of {landscape}"), String::new()),
        Scope::Flow(f) => (x.name(Kind::Flow, f), format!("A flow of {landscape}"), String::new()),
    };
    let mut sections = vec![];
    if let Some(p) = x.written(&words) {
        sections.push(Section { level: 1, title: "About".into(), about: None, body: vec![p] });
    }
    let chapter = |title: &str| Section { level: 1, title: title.into(), about: None, body: vec![] };
    let mut diagrams: Vec<_> = s.diagrams.iter().filter_map(|d| m.diagrams.get(d)).collect();
    diagrams.sort_by_cached_key(|d| (d.level.depth(), m.path_of(&d.scope), d.order.to_bits(), plain_name(&d.name), d.id.clone()));
    if !diagrams.is_empty() {
        sections.push(chapter("Diagrams"));
    }
    for d in diagrams {
        let of = match m.objects.get(&d.scope) {
            Some(o) if o.kind == ObjectKind::Root => format!("Of the domain {}", x.name(Kind::Domain, &o.domain)),
            Some(o) => format!("What's in {}", x.name_or_gone(Kind::Object, &o.id)),
            None if d.scope == m.landscape.id => "Of the whole landscape".into(),
            None => String::new(),
        };
        let of = match &d.environment {
            Some(e) => format!("Where {} runs in {}", x.say(&m.scope_name(&d.scope)), x.say(&m.place_name(e))),
            None => of,
        };
        let mut body = vec![Piece::Line(text(of))];
        body.extend(x.written(&d.description));
        body.push(Piece::Picture(d.id.clone()));
        let mut on: Vec<Id> = d.placements.values().map(|p| p.object.clone()).collect::<BTreeSet<_>>().into_iter().collect();
        on.sort_by_cached_key(|o| plain_name(&m.name_of(Kind::Object, o)));
        if !on.is_empty() {
            let l = x.all(Kind::Object, &on);
            body.push(Piece::Facts(vec![("Shows", l)]));
        }
        sections.push(Section { level: 2, title: x.name(Kind::Diagram, &d.id), about: Some((Kind::Diagram, d.id.clone())), body });
    }
    // each below what it's in, and that by the domain
    let (deployed, mut objects): (Vec<_>, Vec<_>) = s.objects.iter().filter_map(|o| m.objects.get(o)).partition(|o| o.kind.is_deployed());
    objects.sort_by_cached_key(|o| {
        let d = m.domains.get(&o.domain);
        (d.map(|d| (d.order.to_bits(), plain_name(&d.name))), o.kind == ObjectKind::Group, plain_name(&m.path_of(&o.id)), o.id.clone())
    });
    if !objects.is_empty() {
        sections.push(chapter("Objects"));
    }
    for o in objects {
        let depth = m.above(&o.id).iter().filter(|a| s.objects.contains(&a.id)).count();
        let made = x.object(o, (2 + depth).min(5));
        sections.push(made);
    }
    // where all of it runs, each node with what's on it
    let environments: Vec<_> = m.environments_in_order().into_iter().filter(|e| *scope == Scope::Landscape || deployed.iter().any(|o| o.domain == e.id)).collect();
    if !environments.is_empty() {
        sections.push(chapter("Deployment"));
    }
    for e in environments {
        let mut body = vec![];
        body.extend(x.written(&e.description));
        let missing: Vec<Id> = super::compared(m, g, None).into_iter().filter(|c| s.objects.contains(&c.object)).filter(|c| {
            c.cells.get(m.environments_in_order().iter().position(|o| o.id == e.id).unwrap_or(usize::MAX)) == Some(&super::Cell::Missing)
        }).map(|c| c.object).collect();
        if !missing.is_empty() {
            let l = x.all(Kind::Object, &missing);
            body.push(Piece::Facts(vec![("Missing here", l)]));
        }
        sections.push(Section { level: 2, title: x.name(Kind::Environment, &e.id), about: Some((Kind::Environment, e.id.clone())), body });
        let mut on: Vec<_> = deployed.iter().filter(|o| o.domain == e.id).collect();
        on.sort_by_cached_key(|o| (plain_name(&m.path_of(&o.id)), o.id.clone()));
        for o in on {
            let depth = m.above(&o.id).len();
            let made = x.object(o, (3 + depth).min(5));
            sections.push(made);
        }
    }
    let mut all: Vec<_> = s.flows.iter().filter_map(|f| m.flows.get(f)).collect();
    all.sort_by_cached_key(|f| (plain_name(&f.name), f.id.clone()));
    if !all.is_empty() {
        sections.push(chapter("Flows"));
    }
    for f in all {
        let on = x.to(Kind::Diagram, &f.diagram);
        let mut body = vec![Piece::Facts(vec![("On the diagram", vec![on])])];
        body.extend(x.written(&f.description));
        let mut steps = vec![];
        x.steps(&f.steps, &flows::numbers(&f.steps), 0, &mut steps);
        if !steps.is_empty() {
            body.push(Piece::Steps(steps));
        }
        sections.push(Section { level: 2, title: x.name(Kind::Flow, &f.id), about: Some((Kind::Flow, f.id.clone())), body });
    }
    let mut connections: Vec<_> = s.connections.iter().filter_map(|c| m.connections.get(c)).collect();
    connections.sort_by_cached_key(|c| (plain_name(&c.name), m.path_of(&c.from), c.id.clone()));
    if !connections.is_empty() {
        sections.push(chapter("Connections"));
    }
    for c in connections {
        let (a, b) = (x.to(Kind::Object, &c.from), x.to(Kind::Object, &c.to));
        let word = match c.direction {
            Direction::Both => " to and from ",
            Direction::None => " with ",
            _ => " to ",
        };
        let mut facts = vec![("Between", vec![a, Bit::Text(word.into()), b]), ("Status", text(status_name(c.status)))];
        if let Some(r) = c.relation {
            facts.push(("Kind", text(r.name())));
        }
        if let Some(v) = &c.via {
            let v = x.to(Kind::Object, v);
            facts.push(("Goes through", vec![v]));
        }
        for (name, kind, ids) in [("Technologies", Kind::Technology, &c.technologies), ("Tags", Kind::Tag, &c.tags)] {
            if !ids.is_empty() {
                facts.push((name, text(x.known(kind, ids))));
            }
        }
        for l in x.links(&c.links) {
            facts.push(("Link", l));
        }
        let mut body = vec![Piece::Facts(facts)];
        body.extend(x.written(&c.description));
        sections.push(Section { level: 2, title: x.name(Kind::Connection, &c.id), about: Some((Kind::Connection, c.id.clone())), body });
    }
    x.written_chapters(&mut sections);
    if !decisions.is_empty() {
        sections.push(chapter("Decisions"));
    }
    for d in decisions {
        let mut facts = vec![("Status", text(decision_status_name(d.status)))];
        for (name, s) in [("Date", d.date.clone().unwrap_or_default()), ("Author", d.author.clone())] {
            if !s.trim().is_empty() {
                facts.push((name, text(x.say(&s))));
            }
        }
        for (name, kind, ids) in [("Objects", Kind::Object, &d.objects), ("Diagrams", Kind::Diagram, &d.diagrams)] {
            let there: Vec<Id> = ids.iter().filter(|i| m.get(kind, i).is_some()).cloned().collect();
            if !there.is_empty() {
                let l = x.all(kind, &there);
                facts.push((name, l));
            }
        }
        // others are only named if they're in here themselves, and proposals never are
        let earlier: Vec<Id> = d.decisions.iter().filter(|i| x.here.contains(&(Kind::Decision, i.to_string()))).cloned().collect();
        if !earlier.is_empty() {
            let l = x.all(Kind::Decision, &earlier);
            facts.push(("Earlier decisions", l));
        }
        for l in x.links(&d.links) {
            facts.push(("Link", l));
        }
        let title = format!("{}. {}", d.number, x.name(Kind::Decision, &d.id));
        sections.push(Section { level: 2, title, about: Some((Kind::Decision, d.id.clone())), body: vec![Piece::Facts(facts)] });
        for (title, s) in [("", &d.summary), ("Context", &d.context), ("Decision", &d.decision), ("Notes", &d.notes)] {
            if let Some(p) = x.written(s) {
                if title.is_empty() {
                    sections.last_mut().expect("just added").body.push(p);
                } else {
                    sections.push(Section { level: 3, title: title.into(), about: None, body: vec![p] });
                }
            }
        }
    }
    let outside: Vec<(Kind, Id, String)> = x.outside.into_iter().map(|((k, i), n)| (k, i, n)).collect();
    if !outside.is_empty() {
        let mut names: Vec<&String> = outside.iter().map(|o| &o.2).collect();
        names.sort();
        names.dedup();
        let names = names.into_iter().map(|n| vec![Block::Paragraph(vec![Span { text: n.clone(), ..Default::default() }])]).collect();
        let about = Piece::Line(text("Something in here leads to these. Nothing else is said about them, as they're in another part."));
        sections.push(Section { level: 1, title: "Not in here".into(), about: None, body: vec![about, Piece::Written(vec![Block::List(None, names)])] });
    }
    let mut anchors = BTreeMap::new();
    let mut taken: BTreeSet<String> = BTreeSet::new();
    // where to go on for those with the same title, as there can be hundreds of them
    let mut last: BTreeMap<String, usize> = BTreeMap::new();
    for s in &sections {
        let Some(key) = &s.about else { continue };
        let word = match key.0 {
            Kind::Object => "object",
            Kind::Connection => "connection",
            Kind::Diagram => "diagram",
            Kind::Decision => "decision",
            Kind::Environment => "environment",
            Kind::Contract => "contract",
            Kind::Channel => "channel",
            Kind::Document => "document",
            _ => "flow",
        };
        let first = format!("{word}-{}", slug(&s.title)).trim_end_matches('-').to_string();
        let mut n = last.get(&first).map_or(1, |n| n + 1);
        let mut name = if n == 1 { first.clone() } else { format!("{first}-{n}") };
        while !taken.insert(name.clone()) {
            n += 1;
            name = format!("{first}-{n}");
        }
        last.insert(first, n);
        anchors.insert(key.clone(), name);
    }
    Some(Report { title, about, source: String::new(), sections, outside, anchors, redact })
}

/// A name that Markdown leaves as it is.
fn bare(s: &str) -> String {
    let mut out = String::new();
    for c in s.replace(['\n', '\r'], " ").chars() {
        match c {
            '<' => out.push_str("&lt;"),
            '&' => out.push_str("&amp;"),
            '\\' | '`' | '*' | '_' | '[' | ']' | '#' | '|' | '~' | '>' | '!' => {
                out.push('\\');
                out.push(c);
            }
            c => out.push(c),
        }
    }
    // a number or a sign at the start would make a list of it
    let digits = out.chars().take_while(char::is_ascii_digit).count();
    if digits > 0 && out[digits..].starts_with(['.', ')']) {
        out.insert(digits, '\\');
    } else if out.starts_with(['-', '+', '=']) {
        out.insert(0, '\\');
    }
    out
}

/// An address inside of the brackets of a link.
fn address(u: &str) -> String {
    u.replace('(', "%28").replace(')', "%29").replace('<', "%3C").replace('>', "%3E").replace(' ', "%20").replace('\\', "%5C")
}

impl Report {
    /// The address of a record in here, without the sign before it.
    pub fn anchor(&self, kind: Kind, id: &str) -> Option<&str> {
        self.anchors.get(&(kind, id.to_string())).map(|s| s.as_str())
    }

    /// Where a link in a text leads: to something else in here, or to a page.
    pub(super) fn way(&self, link: &str) -> Option<String> {
        match mentions::read(link) {
            Some((k, i)) => self.anchor(k, &i).map(|a| format!("#{a}")),
            None => web_address(link, self.redact),
        }
    }

    /// All records that there's something about.
    pub fn records(&self) -> BTreeSet<(Kind, Id)> {
        self.anchors.keys().cloned().collect()
    }

    // ------------------------------------------------------------ Markdown

    fn md_bits(&self, l: &[Bit]) -> String {
        let one = |b: &Bit| match b {
            Bit::Text(s) => bare(s),
            Bit::To(k, i, s) => format!("[{}](#{})", bare(s), self.anchor(*k, i).unwrap_or_default()),
            Bit::Web(u, s) => format!("[{}]({})", bare(s), address(u)),
        };
        // only the very start of a line can be taken for something else
        l.iter().map(one).collect()
    }

    fn md_spans(&self, l: &[Span]) -> String {
        let mut out = String::new();
        for s in l {
            if s.code {
                let n = 1 + s.text.split(|c| c != '`').map(str::len).max().unwrap_or(0);
                let _ = write!(out, "{0} {1} {0}", "`".repeat(n), s.text);
                continue;
            }
            let mut t = bare(&s.text);
            for (on, sign) in [(s.struck, "~~"), (s.emphasis, "*"), (s.strong, "**")] {
                if on && !t.trim().is_empty() {
                    // the signs have to be next to a letter
                    let (a, b) = (t.len() - t.trim_start().len(), t.trim_end().len());
                    t = format!("{}{sign}{}{sign}{}", &t[..a], &t[a..b], &t[b..]);
                }
            }
            match s.link.as_ref().and_then(|l| self.way(l)) {
                Some(u) => drop(write!(out, "[{t}]({})", address(&u))),
                None => out.push_str(&t),
            }
        }
        out
    }

    fn md_blocks(&self, l: &[Block], indent: &str, out: &mut String) {
        for b in l {
            match b {
                // the headings of the report are its own
                Block::Heading(_, s) => drop(write!(out, "{indent}**{}**\n\n", self.md_spans(s).trim_matches('*'))),
                Block::Paragraph(s) => drop(write!(out, "{indent}{}\n\n", self.md_spans(s).replace('\n', &format!("  \n{indent}")))),
                Block::Quote(b) => self.md_blocks(b, &format!("{indent}> "), out),
                Block::List(first, items) => {
                    for (i, item) in items.iter().enumerate() {
                        let sign = first.map_or("- ".into(), |n| format!("{}. ", n as usize + i));
                        let mut inner = String::new();
                        self.md_blocks(item, "", &mut inner);
                        let pad = " ".repeat(sign.len());
                        for (n, line) in inner.trim_end().lines().enumerate() {
                            let line = if n == 0 { format!("{sign}{line}") } else if line.is_empty() { String::new() } else { format!("{pad}{line}") };
                            let _ = writeln!(out, "{indent}{line}");
                        }
                    }
                    let _ = writeln!(out, "{}", indent.trim_end());
                }
                Block::Code(s) => {
                    let n = 3.max(1 + s.split(|c| c != '`').map(str::len).max().unwrap_or(0));
                    let fence = "`".repeat(n);
                    let _ = writeln!(out, "{indent}{fence}");
                    for l in s.lines() {
                        let _ = writeln!(out, "{indent}{l}");
                    }
                    let _ = write!(out, "{indent}{fence}\n\n");
                }
                Block::Rule => drop(write!(out, "{indent}---\n\n")),
            }
        }
    }

    pub fn markdown(&self) -> String {
        let mut out = format!("# {}\n\n{}\n\n", bare(&self.title), bare(&self.about));
        if !self.source.is_empty() {
            let _ = write!(out, "{}\n\n", bare(&self.source));
        }
        for s in &self.sections {
            if let Some(a) = s.about.as_ref().and_then(|(k, i)| self.anchor(*k, i)) {
                let _ = write!(out, "<a id=\"{a}\"></a>\n\n");
            }
            let _ = write!(out, "{} {}\n\n", "#".repeat(s.level + 1), bare(&s.title));
            for p in &s.body {
                match p {
                    Piece::Line(l) => drop(write!(out, "{}\n\n", self.md_bits(l))),
                    Piece::Written(b) => self.md_blocks(b, "", &mut out),
                    Piece::Facts(l) => {
                        for (k, v) in l {
                            let _ = writeln!(out, "- **{k}:** {}", self.md_bits(v));
                        }
                        out.push('\n');
                    }
                    Piece::Table(rows) => {
                        for (i, r) in rows.iter().enumerate() {
                            let _ = writeln!(out, "| {} |", r.iter().map(|c| self.md_bits(c)).collect::<Vec<_>>().join(" | "));
                            if i == 0 {
                                let _ = writeln!(out, "|{}", " --- |".repeat(r.len()));
                            }
                        }
                        out.push('\n');
                    }
                    Piece::Picture(_) => {}
                    Piece::Steps(l) => {
                        for (depth, n, t, detail) in l {
                            let pad = "  ".repeat(*depth);
                            let _ = writeln!(out, "{pad}- {} {}", bare(n), bare(t));
                            if !detail.is_empty() {
                                out.push('\n');
                                self.md_blocks(detail, &format!("{pad}  "), &mut out);
                            }
                        }
                        out.push('\n');
                    }
                }
            }
        }
        out.trim_end().to_string() + "\n"
    }

    // -------------------------------------------------------------- llms.txt

    /// As proposed at <https://llmstxt.org>: a title, what it is, and lists. It's short: what's written about things is
    /// cut after its first paragraph.
    pub fn llms(&self) -> String {
        let mut out = format!("# {}\n\n> {}. Objects are C4: actors, systems, apps and stores, and components.\n", flat(&self.title), flat(&self.about));
        if self.sections.iter().any(|s| s.about.as_ref().is_some_and(|a| a.0 == Kind::Environment)) {
            out += "> Nodes are where something runs, in an environment, and an instance is a system, an app or a store as it runs on one.\n";
        }
        if !self.source.is_empty() {
            let _ = write!(out, "\n{}\n", flat(&self.source));
        }
        for s in &self.sections {
            let Some((kind, _)) = &s.about else {
                let _ = write!(out, "\n## {}\n\n", flat(&s.title));
                for p in &s.body {
                    match p {
                        Piece::Line(l) => drop(writeln!(out, "{}", flat(&said(l)))),
                        Piece::Written(b) => {
                            for b in b {
                                let sign = if matches!(b, Block::List(..)) { "- " } else { "" };
                                for l in lines_of(b) {
                                    let _ = writeln!(out, "{sign}{}", flat(&l));
                                }
                            }
                        }
                        _ => {}
                    }
                }
                continue;
            };
            let mut about: Vec<String> = vec![];
            let mut more = vec![];
            for p in &s.body {
                match p {
                    Piece::Line(l) => about.insert(0, flat(&said(l))),
                    Piece::Facts(l) => about.extend(l.iter().filter(|f| f.0 != "Link").map(|(k, v)| format!("{}: {}", k.to_lowercase(), flat(&said(v))))),
                    Piece::Written(b) => about.extend(b.iter().find_map(|b| if let Block::Paragraph(s) = b { Some(flat(&s.iter().map(|s| s.text.as_str()).collect::<String>())) } else { None })),
                    Piece::Table(rows) if *kind == Kind::Object => {
                        for r in rows.iter().skip(1) {
                            more.push(format!("{}, {} {}", flat(&said(&r[0])), flat(&said(&r[1])), flat(&said(&r[2]))));
                        }
                    }
                    Piece::Steps(l) => more.extend(l.iter().map(|(_, n, t, _)| format!("{n} {}", flat(t)))),
                    _ => {}
                }
            }
            let _ = writeln!(out, "- {}: {}", flat(&s.title), about.join("; "));
            for l in more {
                let _ = writeln!(out, "  - {l}");
            }
        }
        out
    }

    // ------------------------------------------------------------------ HTML

    fn html_bits(&self, l: &[Bit]) -> String {
        let one = |b: &Bit| match b {
            Bit::Text(s) => escape(s),
            Bit::To(k, i, s) => format!("<a href=\"#{}\">{}</a>", escape(self.anchor(*k, i).unwrap_or_default()), escape(s)),
            Bit::Web(u, s) => format!("<a href=\"{}\" rel=\"noopener noreferrer\">{}</a>", escape(u), escape(s)),
        };
        l.iter().map(one).collect()
    }

    fn html_spans(&self, l: &[Span]) -> String {
        let mut out = String::new();
        for s in l {
            let mut t = escape(&s.text).replace('\n', "<br>");
            for (on, tag) in [(s.code, "code"), (s.struck, "s"), (s.emphasis, "em"), (s.strong, "strong")] {
                if on {
                    t = format!("<{tag}>{t}</{tag}>");
                }
            }
            match s.link.as_ref().and_then(|l| self.way(l)) {
                Some(u) => drop(write!(out, "<a href=\"{}\" rel=\"noopener noreferrer\">{t}</a>", escape(&u))),
                None => out.push_str(&t),
            }
        }
        out
    }

    fn html_blocks(&self, l: &[Block]) -> String {
        let mut out = String::new();
        for b in l {
            let _ = match b {
                Block::Heading(_, s) => writeln!(out, "<p class=\"h\">{}</p>", self.html_spans(s)),
                Block::Paragraph(s) => writeln!(out, "<p>{}</p>", self.html_spans(s)),
                Block::Quote(b) => writeln!(out, "<blockquote>{}</blockquote>", self.html_blocks(b)),
                Block::List(first, items) => {
                    let (open, close) = first.map_or(("<ul>".into(), "</ul>"), |n| (format!("<ol start=\"{n}\">"), "</ol>"));
                    let items: String = items.iter().map(|i| format!("<li>{}</li>", self.html_blocks(i))).collect();
                    writeln!(out, "{open}{items}{close}")
                }
                Block::Code(s) => writeln!(out, "<pre><code>{}</code></pre>", escape(s)),
                Block::Rule => writeln!(out, "<hr>"),
            };
        }
        out
    }

    /// A page that needs nothing else, and does nothing: no scripts, and nothing is fetched.
    pub fn html(&self, m: &Model, files: &Files) -> String {
        let mut out = format!(
            "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data:; style-src 'unsafe-inline'\">\n<meta name=\"viewport\" content=\"width=device-width\">\n<title>{0}</title>\n<style>{STYLE}</style>\n</head>\n<body>\n<main>\n<h1>{0}</h1>\n<p class=\"about\">{1}</p>\n",
            escape(&self.title),
            escape(&self.about)
        );
        if !self.source.is_empty() {
            let _ = writeln!(out, "<p class=\"about\">{}</p>", escape(&self.source));
        }
        out += "<nav>\n";
        for s in self.sections.iter().filter(|s| s.about.as_ref().is_none_or(|a| a.0 != Kind::Connection)) {
            match s.about.as_ref().and_then(|(k, i)| self.anchor(*k, i)) {
                Some(a) => drop(writeln!(out, "<a class=\"l{}\" href=\"#{}\">{}</a>", s.level, escape(a), escape(&s.title))),
                None => drop(writeln!(out, "<b>{}</b>", escape(&s.title))),
            }
        }
        out += "</nav>\n";
        for s in &self.sections {
            let id = s.about.as_ref().and_then(|(k, i)| self.anchor(*k, i)).map_or(String::new(), |a| format!(" id=\"{}\"", escape(a)));
            let _ = writeln!(out, "<h{0}{id}>{1}</h{0}>", s.level + 1, escape(&s.title));
            for p in &s.body {
                let _ = match p {
                    Piece::Line(l) => writeln!(out, "<p>{}</p>", self.html_bits(l)),
                    Piece::Written(b) => writeln!(out, "<div class=\"written\">{}</div>", self.html_blocks(b)),
                    Piece::Facts(l) => writeln!(out, "<dl>{}</dl>", l.iter().map(|(k, v)| format!("<dt>{k}</dt><dd>{}</dd>", self.html_bits(v))).collect::<String>()),
                    Piece::Table(rows) => {
                        let row = |r: &Vec<Vec<Bit>>, tag: &str| format!("<tr>{}</tr>", r.iter().map(|c| format!("<{tag}>{}</{tag}>", self.html_bits(c))).collect::<String>());
                        writeln!(out, "<table><thead>{}</thead><tbody>{}</tbody></table>", row(&rows[0], "th"), rows[1..].iter().map(|r| row(r, "td")).collect::<String>())
                    }
                    Piece::Picture(d) => {
                        let svg = m.diagrams.get(d).and_then(|d| picture::svg(&picture::picture(m, d, files, &Shown::default()), &Look { width: 1000.0, ..Default::default() }).ok());
                        match svg {
                            Some(svg) => {
                                let data = base64::engine::general_purpose::STANDARD.encode(svg);
                                writeln!(out, "<img alt=\"{}\" src=\"data:image/svg+xml;base64,{data}\">", escape(&s.title))
                            }
                            None => writeln!(out, "<p class=\"about\">There's nothing on this diagram yet.</p>"),
                        }
                    }
                    Piece::Steps(l) => {
                        let one = |(depth, n, t, d): &(usize, String, String, Vec<Block>)| format!("<li style=\"margin-left:{}em\"><b>{}</b> {}{}</li>", depth * 2, escape(n), escape(t), self.html_blocks(d));
                        writeln!(out, "<ul class=\"steps\">{}</ul>", l.iter().map(one).collect::<String>())
                    }
                };
            }
        }
        out + "</main>\n</body>\n</html>\n"
    }
}

const STYLE: &str = ":root{color-scheme:light dark}body{font:16px/1.55 system-ui,sans-serif;margin:0;color:light-dark(#1e1e1e,#e3e3e8);background:light-dark(#fff,#121212)}main{max-width:52rem;margin:0 auto;padding:2rem 1.2rem 6rem}h1{font-size:2rem;margin:0}h2{font-size:1.5rem;margin:2.6rem 0 .6rem;padding-top:1rem;border-top:1px solid light-dark(#dee2e6,#3a3a42)}h3,h4,h5,h6{margin:1.8rem 0 .3rem;font-size:1.12rem}a{color:light-dark(#4b48c8,#a8a5ff)}.about{color:light-dark(#5c636a,#a0a0aa)}nav{columns:2;margin:1.5rem 0;font-size:.92rem}nav a,nav b{display:block;break-inside:avoid}nav b{margin-top:.5rem}.l3{padding-left:1rem}.l4{padding-left:2rem}.l5{padding-left:3rem}dl{display:grid;grid-template-columns:max-content 1fr;gap:.15rem 1rem;margin:.4rem 0}dt{color:light-dark(#5c636a,#a0a0aa)}dd{margin:0}table{border-collapse:collapse;width:100%;font-size:.94rem;margin:.6rem 0}th,td{text-align:left;padding:.3rem .5rem;border-bottom:1px solid light-dark(#dee2e6,#3a3a42)}img{max-width:100%;height:auto;background:#fff;border:1px solid light-dark(#dee2e6,#3a3a42);border-radius:8px}pre{overflow:auto;padding:.7rem;background:light-dark(#f1f3f5,#232329);border-radius:6px}.h{font-weight:600}.steps{list-style:none;padding:0}blockquote{margin:.5rem 0;padding-left:1rem;border-left:3px solid light-dark(#dee2e6,#3a3a42)}";

fn flat(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Only what's written, without where it leads.
pub fn said(l: &[Bit]) -> String {
    l.iter().map(|b| match b { Bit::Text(s) | Bit::To(_, _, s) | Bit::Web(_, s) => s.as_str() }).collect()
}

/// The lines of a block, without their looks.
fn lines_of(b: &Block) -> Vec<String> {
    match b {
        Block::Heading(_, s) | Block::Paragraph(s) => vec![s.iter().map(|s| s.text.as_str()).collect()],
        Block::Quote(b) => b.iter().flat_map(lines_of).collect(),
        Block::List(_, l) => l.iter().flatten().flat_map(lines_of).collect(),
        Block::Code(s) => s.lines().map(Into::into).collect(),
        Block::Rule => vec![],
    }
}
