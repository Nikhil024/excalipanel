//! What a link shows. From a model and what the link is for, a new model is made with only what the link may have, field by field.
//! All that a browser gets is made from this one, so nothing else can be in there: the texts, the pictures, and what's found.
//!
//! It's a list of what goes in, never of what's left out. A field that comes to the model later isn't shown until it's put here.

use crate::error::{Error, Result};
use crate::shown_written::{self, Beside, Written};
use crate::store::digest;
use base64::Engine;
use excalidraw_rs::architecture::flows::{self, Along, Trouble};
use excalidraw_rs::architecture::report::web_address;
use excalidraw_rs::architecture::{
    Connection, Diagram, DiagramGroup, Direction, Domain, EdgeView, Environment, Flow, Graph, Id, Inside, KeyPlace, Kind, Landscape, Level, Link, Model, Object, ObjectKind, Path,
    Placement, Scope, Status, Step, StepKind, Style, Tag, TagGroup, Team, Technology, markdown, mentions, redacted, technologies, view,
};
use excalidraw_rs::export::{self, Settings};
use excalidraw_rs::model::{Crop, Element, FileData, Files, Kind as DrawnKind};
use excalidraw_rs::raster::{self, Images};
use excalidraw_rs::text;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

/// Which model a link shows, said to whoever looks at it. Nothing if it's how things are now.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub enum Label {
    Version { name: String, time: i64 },
    Proposal { name: String },
}

/// How much is told of an object or a connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Told {
    /// Only its name, as a diagram writes it on a line that goes to something inside of what it shows.
    Name,
    /// What's written on a diagram: also the caption, technologies, tags, teams and status.
    Drawn,
    /// Also what's written about it, and its links.
    All,
}

/// Names for records that only this link has. They can't be used anywhere else, and tell nothing about the real ids, which can have
/// words in them if they come from another program.
#[derive(Clone, Debug)]
pub(crate) struct Names(String);

impl Names {
    fn of(&self, parts: &[&str]) -> String {
        let mut h = Sha256::new();
        for p in [self.0.as_str()].iter().chain(parts) {
            h.update((p.len() as u64).to_le_bytes());
            h.update(p.as_bytes());
        }
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(&h.finalize()[..12])
    }

    pub(crate) fn record(&self, id: &str) -> String {
        self.of(&["record", id])
    }

    /// A placement or an edge, or a step or path of a flow. These are only unique in what they're in.
    fn part(&self, of: &str, id: &str) -> String {
        self.of(&["part", of, id])
    }
}

/// All that whoever has a link can get at.
pub struct Shown {
    /// Of the whole of it, to tell whether something that this link shows was changed. It says nothing else.
    pub print: String,
    /// What the browser is sent, as JSON.
    pub json: String,
    /// What's needed to begin with, before the rest is asked for.
    pub about: String,
    model: Model,
    names: Names,
    diagrams: BTreeMap<String, Id>,
    projection: Projection,
}

// --------------------------------------------------------------- what's in it

#[derive(Default)]
struct Allowed {
    domains: BTreeSet<Id>,
    objects: BTreeMap<Id, Told>,
    connections: BTreeMap<Id, Told>,
    diagrams: BTreeSet<Id>,
    flows: BTreeSet<Id>,
    written: Written,
}

impl Allowed {
    fn object(&mut self, id: &str, t: Told) {
        self.objects.entry(id.into()).and_modify(|n| *n = t.max(*n)).or_insert(t);
    }
}

/// What a link may have. This is the only place where that's decided.
///
/// - A landscape, a domain and an object have all that's in them, and the diagrams that look into these. On such a diagram there can be
///   things from elsewhere. Of these there's only what's written on it
/// - A diagram has what's on it, and its flows. A flow has its diagram with what's on it, and no other flow
/// - With `inside`, a diagram also has what's inside of the things on it, and a flow those that it leads to
fn allowed(m: &Model, what: &Scope, inside: bool) -> Option<Allowed> {
    let mut a = Allowed::default();
    let real = |o: &Object| o.kind != ObjectKind::Root;
    let within = |a: &mut Allowed, fits: &dyn Fn(&Object) -> bool| {
        m.objects.values().filter(|o| real(o) && fits(o)).for_each(|o| a.object(&o.id, Told::All));
        a.diagrams.extend(m.diagrams.values().filter(|d| m.objects.get(&d.scope).is_some_and(|o| fits(o))).map(|d| d.id.clone()));
    };
    // of these diagrams all is told of what's on them, wherever it's from
    let mut whole: BTreeSet<Id> = BTreeSet::new();
    match what {
        Scope::Landscape => {
            within(&mut a, &|_| true);
            a.diagrams.extend(m.diagrams.values().filter(|d| d.scope == m.landscape.id).map(|d| d.id.clone()));
            a.domains.extend(m.domains.keys().cloned());
        }
        Scope::Domain(d) => {
            m.domains.get(d)?;
            within(&mut a, &|o| o.domain == *d);
            a.domains.insert(d.clone());
        }
        Scope::Object(id) => {
            m.objects.get(id).filter(|o| real(o))?;
            within(&mut a, &|o| m.is_within(&o.id, id));
        }
        Scope::Diagram(id) => {
            let d = m.diagrams.get(id)?;
            whole.insert(id.clone());
            if inside {
                let on: BTreeSet<&str> = d.placements.values().map(|p| p.object.as_str()).filter(|o| m.objects.get(*o).is_some_and(|o| real(o))).collect();
                within(&mut a, &|o| on.contains(o.id.as_str()) || m.above(&o.id).iter().any(|x| on.contains(x.id.as_str())));
            }
        }
        Scope::Flow(id) => {
            m.flows.get(id)?;
            let mut next = vec![id.clone()];
            while let Some(f) = next.pop().and_then(|f| m.flows.get(&f)) {
                if !a.flows.insert(f.id.clone()) {
                    continue;
                }
                whole.insert(f.diagram.clone());
                let leads = flows::all(&f.steps).into_iter().filter_map(|s| if let StepKind::Subflow { flow } = &s.kind { flow.clone() } else { None });
                next.extend(leads.filter(|_| inside));
            }
        }
    }
    a.diagrams.extend(whole.iter().filter(|d| m.diagrams.contains_key(*d)).cloned());
    if !matches!(what, Scope::Flow(_)) {
        a.flows = m.flows.values().filter(|f| a.diagrams.contains(&f.diagram)).map(|f| f.id.clone()).collect();
    }
    for d in a.diagrams.clone().iter().filter_map(|d| m.diagrams.get(d)) {
        let t = if whole.contains(&d.id) { Told::All } else { Told::Drawn };
        d.placements.values().filter(|p| m.objects.get(&p.object).is_some_and(|o| real(o))).for_each(|p| a.object(&p.object, t));
    }
    // what an instance says on a diagram is that of what it's an instance of
    for (id, t) in a.objects.clone() {
        if let Some(of) = m.objects.get(&id).and_then(|o| o.of.as_ref()).filter(|of| m.objects.contains_key(*of)) {
            a.object(of, t.min(Told::Drawn));
        }
    }
    // a diagram by itself doesn't tell of connections that somebody left off it
    let undrawn = !matches!(what, Scope::Flow(_)) && (inside || !matches!(what, Scope::Diagram(_)));
    let all = |a: &Allowed, id: &str| undrawn && a.objects.get(id) == Some(&Told::All);
    let on_it: BTreeSet<&str> = if let Scope::Diagram(d) = what { m.diagrams[d].placements.values().map(|p| p.object.as_str()).collect() } else { BTreeSet::new() };
    let left_off = |c: &Connection| on_it.contains(c.from.as_str()) && on_it.contains(c.to.as_str());
    for c in m.connections.values().filter(|c| all(&a, &c.from) && all(&a, &c.to) && !left_off(c)).cloned().collect::<Vec<_>>() {
        a.connections.insert(c.id.clone(), Told::All);
    }
    for d in a.diagrams.clone().iter().filter_map(|d| m.diagrams.get(d)) {
        for e in d.edges.values() {
            let Some(c) = m.connections.get(&e.connection) else { continue };
            let t = if whole.contains(&d.id) { Told::All } else { Told::Drawn };
            a.connections.entry(c.id.clone()).and_modify(|n| *n = t.max(*n)).or_insert(t);
            // it's written on the line where these lead
            let named = c.via.iter().chain([&c.from, &c.to].into_iter().filter(|_| e.lower));
            named.for_each(|o| a.object(o, Told::Name));
        }
    }
    Some(a)
}

// --------------------------------------------------------------- made anew

/// Says a longer text, with what it names and maybe with files.
type Long<'a> = &'a dyn Fn(&str, Option<&excalidraw_rs::architecture::Document>) -> String;

/// A text without addresses of people, places on somebody's computer, and links with keys.
fn say(s: &str) -> String {
    redacted(s)
}

fn style(s: &Option<Style>) -> Option<Style> {
    s.as_ref().map(|s| Style {
        stroke: s.stroke.clone(),
        background: s.background.clone(),
        fill_style: s.fill_style.clone(),
        stroke_width: s.stroke_width,
        stroke_style: s.stroke_style.clone(),
        roughness: s.roughness,
        opacity: s.opacity,
        extra: Default::default(),
    })
}

/// What's drawn by hand. It's only ever sent as lines and areas, so this is about what can be seen in it, and where it leads.
fn drawn(list: &[Element]) -> Vec<Element> {
    // nobody sees these, so nobody is told that they're there
    let seen = |e: &&Element| !e.is_deleted && e.opacity > 0.0;
    list.iter().filter(seen).map(|e| {
        let mut e = e.clone();
        // only what makes a difference to how it looks
        e.extra.retain(|k, v| ["labelPosition", "polygon", "baseFontSize", "baseHeight"].contains(&k.as_str()) && !v.is_string());
        (e.version, e.version_nonce, e.updated, e.locked) = (1, 0, 0, false);
        e.group_ids.clear();
        e.link = e.link.as_deref().and_then(|l| web_address(l, true));
        e.name = e.name.as_deref().map(say);
        // a text is drawn with line breaks, which can go through the middle of an address or a key. So it's looked at without them
        if let Some(t) = e.text.clone() {
            let first = e.original_text.clone().unwrap_or_else(|| t.clone());
            let joined = t.replace('\n', "");
            let (fine, fine_joined) = (say(&first), say(&joined));
            let split = fine_joined != joined && (fine == first || e.original_text.is_none());
            let whole = if split { fine_joined } else { fine };
            if whole != first {
                e.text = Some(text::wrap(e.font(), e.font_size.unwrap_or(20.0), &whole, e.width.max(40.0) + 1.0));
            } else {
                e.text = Some(say(&t));
            }
            e.original_text = Some(whole);
        }
        e
    }).collect()
}

fn step(s: &Step, a: &Allowed, long: Long) -> Step {
    let object = |o: &Option<Id>| o.clone().filter(|o| a.objects.contains_key(o));
    let on = |paths: &[Path]| paths.iter().map(|p| Path { id: p.id.clone(), name: say(&p.name), steps: p.steps.iter().map(|s| step(s, a, long)).collect(), extra: Default::default() }).collect();
    let kind = match &s.kind {
        StepKind::Introduction => StepKind::Introduction,
        StepKind::Information => StepKind::Information,
        StepKind::Conclusion => StepKind::Conclusion,
        StepKind::Process { object: o } => StepKind::Process { object: object(o) },
        StepKind::Message { connection, from, to, response } => {
            StepKind::Message { connection: connection.clone().filter(|c| a.connections.contains_key(c)), from: object(from), to: object(to), response: *response }
        }
        StepKind::Alternate { paths } => StepKind::Alternate { paths: on(paths) },
        StepKind::Parallel { paths } => StepKind::Parallel { paths: on(paths) },
        StepKind::Subflow { flow } => StepKind::Subflow { flow: flow.clone().filter(|f| a.flows.contains(f)) },
    };
    Step { id: s.id.clone(), title: say(&s.title), detail: long(&s.detail, None), kind, extra: Default::default() }
}

/// The model that's left of another. Things that aren't told of can still be in here if they hold others together, without a name
/// and with nothing said about them, so that a picture has its frames in the same order. They never get out.
fn made_anew(m: &Model, a: &Allowed, what: &Scope, beside: Beside, names: &Names) -> Model {
    // only what the link shows is named in a text
    let shows = |k: Kind, i: &str| match k {
        Kind::Object => a.objects.contains_key(i),
        Kind::Diagram => a.diagrams.contains(i),
        k => a.written.has(k, i),
    };
    let long = |s: &str, files: Option<&excalidraw_rs::architecture::Document>| shown_written::told(m, names, &shows, files, s);
    let say_long = |s: &str| long(s, None);
    let mut new = Model::default();
    // the words for kinds are on every diagram. The id is only there for diagrams of the whole landscape to refer to
    new.landscape = Arc::new(Landscape { id: m.landscape.id.clone(), words: m.landscape.words, ..Default::default() });
    if *what == Scope::Landscape {
        let l = &m.landscape;
        new.landscape = Arc::new(Landscape { id: l.id.clone(), words: l.words, name: say(&l.name), description: say_long(&l.description), default_domain: l.default_domain.clone(), ..Default::default() });
    }
    for d in m.domains.values().filter(|d| a.domains.contains(&d.id)) {
        let d = Domain { id: d.id.clone(), name: say(&d.name), root: d.root.clone(), description: say_long(&d.description), order: d.order, created: d.created, ..Default::default() };
        new.domains.insert(d.id.clone(), Arc::new(d));
    }
    let links = |l: &[Link]| l.iter().enumerate().filter_map(|(i, l)| Some(Link { id: i.to_string(), name: say(&l.name), url: web_address(&l.url, true)?, extra: Default::default() })).collect();
    let mut bones: Vec<Id> = vec![];
    for (id, t) in &a.objects {
        let Some(o) = m.objects.get(id) else { continue };
        let mut n = Object { id: o.id.clone(), name: say(&o.name), kind: o.kind, external: o.external, ..Default::default() };
        n.of = o.of.clone().filter(|_| *t >= Told::Drawn);
        if *t >= Told::Drawn {
            (n.parent, n.domain, n.status, n.caption) = (o.parent.clone(), o.domain.clone(), o.status, say(&o.caption));
            (n.subtype, n.count) = (o.subtype, o.count);
            (n.tags, n.technologies, n.icon, n.teams) = (o.tags.clone(), o.technologies.clone(), o.icon.clone(), o.teams.clone());
            (n.groups, n.group_parent) = (o.groups.clone(), o.group_parent.clone());
            bones.extend(o.parent.iter().chain(&o.groups).chain(&o.group_parent).cloned());
        }
        if *t == Told::All {
            (n.description, n.links) = (say_long(&o.description), links(&o.links));
        }
        new.objects.insert(id.clone(), Arc::new(n));
    }
    bones.extend(a.diagrams.iter().filter_map(|d| m.diagrams.get(d)).map(|d| d.scope.clone()));
    let mut passed: BTreeSet<Id> = BTreeSet::new();
    while let Some(id) = bones.pop() {
        let Some(o) = m.objects.get(&id).filter(|_| passed.insert(id.clone())) else { continue };
        bones.extend(o.parent.iter().chain(&o.group_parent).cloned());
        if a.objects.get(&id).is_some_and(|t| *t >= Told::Drawn) {
            continue;
        }
        let was = new.objects.get(&id).map(|k| (**k).clone()).unwrap_or(Object { id: id.clone(), kind: o.kind, ..Default::default() });
        let n = Object { parent: o.parent.clone(), group_parent: o.group_parent.clone(), domain: o.domain.clone(), ..was };
        new.objects.insert(id.clone(), Arc::new(n));
    }
    for (id, t) in &a.connections {
        let Some(c) = m.connections.get(id) else { continue };
        let mut n = Connection { id: c.id.clone(), name: say(&c.name), from: c.from.clone(), to: c.to.clone(), direction: c.direction, relation: c.relation, status: c.status, ..Default::default() };
        n.via = c.via.clone().filter(|v| a.objects.contains_key(v));
        (n.tags, n.technologies) = (c.tags.clone(), c.technologies.clone());
        if *t == Told::All {
            (n.description, n.links) = (say_long(&c.description), links(&c.links));
        }
        new.connections.insert(id.clone(), Arc::new(n));
    }
    for d in a.diagrams.iter().filter_map(|d| m.diagrams.get(d)) {
        let place = |p: &Placement| {
            let mut n = Placement { id: p.id.clone(), object: p.object.clone(), x: p.x, y: p.y, width: p.width, height: p.height, z: p.z, style: style(&p.style), ..Default::default() };
            // what a closed one remembers of its inside isn't on the diagram
            n.inside = p.inside.as_ref().filter(|i| i.open).map(|i| Inside { open: true, width: i.width, height: i.height, ..Default::default() });
            if let Some(f) = p.extra.get("frameId").filter(|f| f.is_string()) {
                n.extra.insert("frameId".into(), f.clone());
            }
            (p.id.clone(), n)
        };
        let line = |e: &EdgeView| {
            let n = EdgeView {
                id: e.id.clone(),
                connection: e.connection.clone(),
                from: e.from.clone(),
                to: e.to.clone(),
                x: e.x,
                y: e.y,
                points: e.points.clone(),
                start: e.start,
                end: e.end,
                route: e.route,
                label_at: e.label_at,
                lower: e.lower,
                style: style(&e.style),
                extra: Default::default(),
            };
            (e.id.clone(), n)
        };
        let n = Diagram {
            id: d.id.clone(),
            name: say(&d.name),
            description: say_long(&d.description),
            level: d.level,
            scope: d.scope.clone(),
            environment: d.environment.clone(),
            key: d.key.as_ref().map(|k| KeyPlace { x: k.x, y: k.y, extra: Default::default() }),
            group: d.group.clone().filter(|_| matches!(what, Scope::Landscape | Scope::Domain(_) | Scope::Object(_))),
            order: d.order,
            created: d.created,
            placements: d.placements.values().filter(|p| a.objects.contains_key(&p.object)).map(place).collect(),
            edges: d.edges.values().filter(|e| a.connections.contains_key(&e.connection)).map(line).collect(),
            drawing: drawn(&d.drawing),
            under: drawn(&d.under),
            background: d.background.clone(),
            landings: d.landings.iter().filter(|l| a.diagrams.contains(l.1)).map(|(o, d)| (o.clone(), d.clone())).collect(),
            ..Default::default()
        };
        if let Some(g) = n.group.as_ref().and_then(|g| m.diagram_groups.get(g)) {
            let g = DiagramGroup { id: g.id.clone(), name: say(&g.name), scope: g.scope.clone(), order: g.order, extra: Default::default() };
            new.diagram_groups.insert(g.id.clone(), Arc::new(g));
        }
        new.diagrams.insert(n.id.clone(), Arc::new(n));
    }
    for f in a.flows.iter().filter_map(|f| m.flows.get(f)) {
        let steps = f.steps.iter().map(|s| step(s, a, &long)).collect();
        let f = Flow { id: f.id.clone(), name: say(&f.name), diagram: f.diagram.clone(), description: say_long(&f.description), order: f.order, steps, created: f.created, ..Default::default() };
        new.flows.insert(f.id.clone(), Arc::new(f));
    }
    shown_written::put(m, &a.written, beside, &mut new, &|o| a.objects.get(o).is_some_and(|t| *t >= Told::Drawn), &long);
    let places: BTreeSet<&Id> = new.diagrams.values().filter_map(|d| d.environment.as_ref()).chain(new.objects.values().filter(|o| o.kind.is_deployed() && !o.domain.is_empty()).map(|o| &o.domain)).collect();
    for e in places.into_iter().filter_map(|e| m.environments.get(e)) {
        let e = Environment { id: e.id.clone(), name: say(&e.name), color: e.color.clone(), order: e.order, created: e.created, ..Default::default() };
        new.environments.insert(e.id.clone(), Arc::new(e));
    }
    // only those that something has
    let used = |of: &dyn Fn(&Object) -> Vec<Id>, on: &dyn Fn(&Connection) -> Vec<Id>| -> BTreeSet<Id> {
        new.objects.values().flat_map(|o| of(o)).chain(new.connections.values().flat_map(|c| on(c))).collect()
    };
    let (tags, techs) = (used(&|o| o.tags.clone(), &|c| c.tags.clone()), used(&|o| o.technologies.clone(), &|c| c.technologies.clone()));
    let teams = used(&|o| o.teams.clone(), &|_| vec![]);
    for t in tags.iter().filter_map(|t| m.tags.get(t)) {
        if let Some(g) = m.tag_groups.get(&t.group) {
            let g = TagGroup { id: g.id.clone(), name: say(&g.name), order: g.order, ..Default::default() };
            new.tag_groups.insert(g.id.clone(), Arc::new(g));
        }
        let t = Tag { id: t.id.clone(), name: say(&t.name), group: t.group.clone(), color: t.color.clone(), order: t.order, extra: Default::default() };
        new.tags.insert(t.id.clone(), Arc::new(t));
    }
    for t in techs.iter().filter_map(|t| m.technologies.get(t)) {
        let t = Technology { id: t.id.clone(), name: say(&t.name), icon: t.icon.clone(), custom: t.custom, ..Default::default() };
        new.technologies.insert(t.id.clone(), Arc::new(t));
    }
    for t in teams.iter().filter_map(|t| m.teams.get(t)) {
        let t = Team { id: t.id.clone(), name: say(&t.name), color: t.color.clone(), ..Default::default() };
        new.teams.insert(t.id.clone(), Arc::new(t));
    }
    new
}

// ------------------------------------------------------------- as it's sent

#[derive(Serialize)]
#[serde(rename_all = "kebab-case", tag = "block")]
pub(crate) enum Block {
    Heading { level: usize, text: Vec<Span> },
    Paragraph { text: Vec<Span> },
    Quote { inside: Vec<Block> },
    List { first: Option<u32>, items: Vec<Vec<Block>> },
    Code { code: String },
    Rule,
}

fn no(b: &bool) -> bool {
    !*b
}

/// A piece of text. The browser makes elements from these, and never reads HTML.
#[derive(Serialize)]
pub(crate) struct Span {
    text: String,
    #[serde(skip_serializing_if = "no")]
    strong: bool,
    #[serde(skip_serializing_if = "no")]
    emphasis: bool,
    #[serde(skip_serializing_if = "no")]
    struck: bool,
    #[serde(skip_serializing_if = "no")]
    code: bool,
    /// Only to a web page.
    #[serde(skip_serializing_if = "Option::is_none")]
    link: Option<String>,
    /// A record of this link that it names, and what kind that is.
    #[serde(skip_serializing_if = "Option::is_none")]
    to: Option<(String, String)>,
    /// An attached file.
    #[serde(skip_serializing_if = "Option::is_none")]
    file: Option<String>,
}

pub(crate) fn blocks(text: &str) -> Vec<Block> {
    fn spans(l: &[markdown::Span]) -> Vec<Span> {
        // the names are those of this link by now
        let to = |l: &str| l.strip_prefix("record:")?.split_once('/').map(|(k, i)| (k.to_string(), i.to_string()));
        l.iter().map(|s| Span { to: s.link.as_deref().and_then(to), file: s.link.as_deref().and_then(mentions::attached).map(String::from), text: s.text.clone(), strong: s.strong, emphasis: s.emphasis, struck: s.struck, code: s.code, link: s.link.as_deref().and_then(|l| web_address(l, true)) }).collect()
    }
    fn of(l: &[markdown::Block]) -> Vec<Block> {
        l.iter().map(|b| match b {
            markdown::Block::Heading(n, s) => Block::Heading { level: *n, text: spans(s) },
            markdown::Block::Paragraph(s) => Block::Paragraph { text: spans(s) },
            markdown::Block::Quote(l) => Block::Quote { inside: of(l) },
            markdown::Block::List(first, l) => Block::List { first: *first, items: l.iter().map(|l| of(l)).collect() },
            markdown::Block::Code(s) => Block::Code { code: s.clone() },
            markdown::Block::Rule => Block::Rule,
        }).collect()
    }
    of(&markdown::parse(text))
}

#[derive(Serialize)]
struct PLink {
    name: String,
    url: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PDomain {
    id: String,
    name: String,
    description: Vec<Block>,
}

#[derive(Serialize)]
struct PEnvironment {
    id: String,
    name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    color: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PObject {
    id: String,
    name: String,
    kind: ObjectKind,
    /// In words, such as "External system".
    word: String,
    /// What it's an instance of, and how many of it there are.
    #[serde(skip_serializing_if = "Option::is_none")]
    of: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    count: Option<u32>,
    /// The nearest that it's in, of what's shown. If there's none, it's at the top.
    #[serde(skip_serializing_if = "Option::is_none")]
    parent: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    domain: Option<String>,
    /// Where it runs, for a node and what's on it.
    #[serde(skip_serializing_if = "Option::is_none")]
    environment: Option<String>,
    status: Status,
    caption: String,
    description: Vec<Block>,
    links: Vec<PLink>,
    tags: Vec<String>,
    technologies: Vec<String>,
    teams: Vec<String>,
    groups: Vec<String>,
    /// Whether it belongs to what the link is for. Else there's only what's written on a diagram.
    whole: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PConnection {
    id: String,
    name: String,
    /// An object, if there's more to be seen of it than its name.
    #[serde(skip_serializing_if = "Option::is_none")]
    from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    to: Option<String>,
    from_name: String,
    to_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    via: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    via_name: Option<String>,
    direction: Direction,
    /// What kind of a connection it is, in words.
    #[serde(skip_serializing_if = "Option::is_none")]
    relation: Option<&'static str>,
    status: Status,
    description: Vec<Block>,
    links: Vec<PLink>,
    tags: Vec<String>,
    technologies: Vec<String>,
    whole: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PPlacement {
    id: String,
    object: String,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    /// Whether it's a frame around others.
    frame: bool,
    /// The diagram that going into it leads to.
    #[serde(skip_serializing_if = "Option::is_none")]
    into: Option<String>,
}

#[derive(Serialize)]
struct PEdge {
    id: String,
    connection: String,
    from: String,
    to: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PDiagram {
    id: String,
    name: String,
    description: Vec<Block>,
    level: Level,
    /// The object it looks into, or the domain, if that's shown.
    #[serde(skip_serializing_if = "Option::is_none")]
    object: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    domain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    environment: Option<String>,
    group: String,
    placements: Vec<PPlacement>,
    edges: Vec<PEdge>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PPath {
    id: String,
    number: String,
    name: String,
    steps: Vec<PStep>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PStep {
    id: String,
    number: String,
    title: String,
    detail: Vec<Block>,
    kind: &'static str,
    /// The names of what it's about: one object, or the two that a message goes between.
    who: Vec<String>,
    /// The name of the connection of a message.
    along: String,
    #[serde(skip_serializing_if = "no")]
    response: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    paths: Vec<PPath>,
    #[serde(skip_serializing_if = "Option::is_none")]
    flow: Option<String>,
    /// Why it can't be shown: `unset`, `gone`, or `elsewhere` for what isn't for this link.
    #[serde(skip_serializing_if = "Option::is_none")]
    trouble: Option<&'static str>,
    /// The placements it's about, and the edges with which way it goes: `forward`, `backward` or `both`.
    placements: Vec<String>,
    edges: BTreeMap<String, &'static str>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PFlow {
    id: String,
    name: String,
    diagram: String,
    description: Vec<Block>,
    steps: Vec<PStep>,
    /// The placements and edges that have numbers, each with its steps.
    marks: Vec<(String, Vec<String>)>,
}

/// A tag, a technology or a team.
#[derive(Serialize)]
struct PFacet {
    id: String,
    name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    group: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    color: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Start {
    #[serde(skip_serializing_if = "Option::is_none")]
    diagram: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    flow: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    object: Option<String>,
}

/// All that's sent to a browser, besides pictures.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Projection {
    print: String,
    title: String,
    /// What the link is for: `landscape`, `domain`, `object`, `diagram` or `flow`.
    what: &'static str,
    description: Vec<Block>,
    #[serde(skip_serializing_if = "Option::is_none")]
    label: Option<Label>,
    /// Whether some other page may have it in a frame.
    embeds: bool,
    start: Start,
    domains: Vec<PDomain>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    environments: Vec<PEnvironment>,
    objects: Vec<PObject>,
    connections: Vec<PConnection>,
    diagrams: Vec<PDiagram>,
    flows: Vec<PFlow>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    contracts: Vec<shown_written::PContract>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    channels: Vec<shown_written::PChannel>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    documents: Vec<shown_written::PDocument>,
    tags: Vec<PFacet>,
    technologies: Vec<PFacet>,
    teams: Vec<PFacet>,
}

/// A colour in the way browsers read it, or none. Whatever else was typed isn't passed on.
fn color(c: &str) -> String {
    excalidraw_rs::color::parse(c).map(|c| c.css()).unwrap_or_default()
}

struct Maker<'a> {
    m: &'a Model,
    /// As it's kept, only to tell why a step can't be shown.
    whole: &'a Model,
    g: Graph,
    a: &'a Allowed,
    names: &'a Names,
}

impl Maker<'_> {
    fn id(&self, id: &str) -> String {
        self.names.record(id)
    }

    fn ids(&self, l: &[Id], there: impl Fn(&str) -> bool) -> Vec<String> {
        l.iter().filter(|i| there(i)).map(|i| self.id(i)).collect()
    }

    fn known(&self, id: &str) -> bool {
        self.a.objects.get(id).is_some_and(|t| *t >= Told::Drawn)
    }

    /// For what's told of an object at all.
    fn name(&self, id: &str) -> String {
        self.m.objects.get(id).filter(|_| self.a.objects.contains_key(id)).map(|o| o.name.clone()).unwrap_or_default()
    }

    fn around(&self, o: &Object) -> Option<String> {
        let above: Vec<Id> = match o.kind {
            ObjectKind::Group => o.group_parent.iter().flat_map(|g| self.m.groups_above(g)).collect(),
            _ => self.m.above(&o.id).iter().map(|o| o.id.clone()).collect(),
        };
        above.iter().find(|p| self.known(p)).map(|p| self.id(p))
    }

    fn object(&self, o: &Object) -> PObject {
        let m = self.m;
        let whole = self.a.objects.get(&o.id) == Some(&Told::All);
        // what something from elsewhere is in is only told where a diagram shows both
        let on = |d: &Diagram, id: &str| d.placements.values().any(|p| self.id(&p.object) == id);
        let me = self.id(&o.id);
        let together = |other: &str| self.g.shown_in(&o.id).iter().filter_map(|d| m.diagrams.get(d)).any(|d| on(d, &me) && on(d, other));
        PObject {
            id: self.id(&o.id),
            name: o.name.clone(),
            kind: o.kind,
            word: view::type_name(m, o),
            of: o.of.as_ref().filter(|of| self.known(of)).map(|of| self.id(of)),
            count: o.count,
            parent: self.around(o).filter(|p| whole || together(p)),
            domain: Some(&o.domain).filter(|d| m.domains.contains_key(*d)).map(|d| self.id(d)),
            environment: Some(&o.domain).filter(|e| m.environments.contains_key(*e)).map(|e| self.id(e)),
            status: o.status,
            caption: o.caption.clone(),
            description: blocks(&o.description),
            links: o.links.iter().map(|l| PLink { name: l.name.clone(), url: l.url.clone() }).collect(),
            tags: self.ids(&o.tags, |t| m.tags.contains_key(t)),
            technologies: self.ids(&o.technologies, |t| m.technologies.contains_key(t)),
            teams: self.ids(&o.teams, |t| m.teams.contains_key(t)),
            groups: self.ids(&o.groups, |g| self.known(g) && (whole || together(&self.id(g)))),
            whole,
        }
    }

    fn connection(&self, c: &Connection) -> PConnection {
        let m = self.m;
        let at = |o: &Id| Some(o).filter(|o| self.known(o)).map(|o| self.id(o));
        PConnection {
            id: self.id(&c.id),
            name: c.name.clone(),
            from: at(&c.from),
            to: at(&c.to),
            from_name: self.name(&c.from),
            to_name: self.name(&c.to),
            via: c.via.as_ref().and_then(at),
            via_name: c.via.as_ref().map(|v| self.name(v)).filter(|n| !n.is_empty()),
            direction: c.direction,
            relation: c.relation.map(|r| r.name()),
            status: c.status,
            description: blocks(&c.description),
            links: c.links.iter().map(|l| PLink { name: l.name.clone(), url: l.url.clone() }).collect(),
            tags: self.ids(&c.tags, |t| m.tags.contains_key(t)),
            technologies: self.ids(&c.technologies, |t| m.technologies.contains_key(t)),
            whole: self.a.connections.get(&c.id) == Some(&Told::All),
        }
    }

    /// Where going into an object leads, of what this link has.
    fn into(&self, d: &Diagram, object: &str) -> Option<String> {
        let chosen = d.landings.get(object).filter(|l| self.m.diagrams.contains_key(*l));
        // into an instance is into what it's an instance of
        let of = self.m.objects.get(object).map_or(object, |o| self.m.meant(o).id.as_str());
        chosen.or_else(|| self.g.inside(self.m, of).iter().find(|i| **i != d.id)).map(|i| self.id(i))
    }

    fn diagram(&self, d: &Diagram) -> PDiagram {
        let m = self.m;
        let mut places: Vec<&Placement> = view::in_order(d);
        let is_frame = |p: &Placement| m.objects.get(&p.object).is_some_and(|o| excalidraw_rs::architecture::is_boundary(o, p));
        // frames are behind what's in them
        places.sort_by(|a, b| is_frame(b).cmp(&is_frame(a)).then_with(|| if is_frame(a) { (b.width * b.height).total_cmp(&(a.width * a.height)) } else { std::cmp::Ordering::Equal }));
        let root = m.objects.get(&d.scope).filter(|o| o.kind == ObjectKind::Root).map(|o| &o.domain);
        PDiagram {
            id: self.id(&d.id),
            name: d.name.clone(),
            description: blocks(&d.description),
            level: d.level,
            object: Some(&d.scope).filter(|o| self.known(o)).map(|o| self.id(o)),
            domain: root.filter(|d| m.domains.contains_key(*d)).map(|d| self.id(d)),
            environment: d.environment.as_ref().filter(|e| m.environments.contains_key(*e)).map(|e| self.id(e)),
            group: d.group.as_ref().and_then(|g| m.diagram_groups.get(g)).map(|g| g.name.clone()).unwrap_or_default(),
            placements: places.into_iter().map(|p| PPlacement {
                id: self.names.part(&d.id, &p.id),
                object: self.id(&p.object),
                x: p.x,
                y: p.y,
                width: p.width,
                height: p.height,
                frame: is_frame(p),
                into: self.into(d, &p.object),
            }).collect(),
            edges: d.edges.values().map(|e| PEdge { id: self.names.part(&d.id, &e.id), connection: self.id(&e.connection), from: self.names.part(&d.id, &e.from), to: self.names.part(&d.id, &e.to) }).collect(),
        }
    }

    fn step(&self, f: &Flow, s: &Step, numbers: &BTreeMap<Id, String>) -> PStep {
        let lit = flows::lit(self.m, f, s);
        let (mut who, mut along, mut answers) = (vec![], String::new(), false);
        let kind = match &s.kind {
            StepKind::Introduction => "introduction",
            StepKind::Information => "information",
            StepKind::Conclusion => "conclusion",
            StepKind::Process { object } => {
                who.extend(object.iter().map(|o| self.name(o)));
                "process"
            }
            StepKind::Message { connection, from, to, response } => {
                who.extend(from.iter().chain(to).map(|o| self.name(o)));
                along = connection.as_ref().and_then(|c| self.m.connections.get(c)).map(|c| c.name.clone()).unwrap_or_default();
                answers = *response;
                "message"
            }
            StepKind::Alternate { .. } => "alternate",
            StepKind::Parallel { .. } => "parallel",
            StepKind::Subflow { .. } => "subflow",
        };
        let was = self.whole.flows.get(&f.id).and_then(|w| flows::step(&w.steps, &s.id).and_then(|s| flows::trouble(self.whole, w, s)));
        let trouble = flows::trouble(self.m, f, s).map(|_| match was {
            Some(Trouble::Unset) => "unset",
            // whether it's gone or only elsewhere is nobody's business here
            None | Some(Trouble::Gone | Trouble::NotHere) => "elsewhere",
            Some(Trouble::Moved) => "moved",
            Some(Trouble::Itself) => "itself",
        });
        PStep {
            id: self.names.part(&f.id, &s.id),
            number: numbers[&s.id].clone(),
            title: s.title.clone(),
            detail: blocks(&s.detail),
            kind,
            who: who.into_iter().filter(|n| !n.is_empty()).collect(),
            along,
            response: answers,
            paths: s.paths().iter().map(|p| PPath {
                id: self.names.part(&f.id, &p.id),
                number: numbers[&p.id].clone(),
                name: p.name.clone(),
                steps: p.steps.iter().map(|s| self.step(f, s, numbers)).collect(),
            }).collect(),
            flow: if let StepKind::Subflow { flow: Some(to) } = &s.kind { Some(self.id(to)) } else { None },
            trouble,
            placements: lit.placements.iter().map(|p| self.names.part(&f.diagram, p)).collect(),
            edges: lit.edges.iter().map(|(e, a)| {
                let way = match a {
                    Along::Forward => "forward",
                    Along::Backward => "backward",
                    Along::Both => "both",
                };
                (self.names.part(&f.diagram, e), way)
            }).collect(),
        }
    }

    fn flow(&self, f: &Flow) -> PFlow {
        let numbers = flows::numbers(&f.steps);
        PFlow {
            id: self.id(&f.id),
            name: f.name.clone(),
            diagram: self.id(&f.diagram),
            description: blocks(&f.description),
            steps: f.steps.iter().map(|s| self.step(f, s, &numbers)).collect(),
            marks: flows::on_canvas(self.m, f).into_iter().map(|(at, l)| (self.names.part(&f.diagram, &at), l.iter().map(|s| self.names.part(&f.id, s)).collect())).collect(),
        }
    }

    /// The diagrams in the order of the domains and of what they look into.
    fn diagrams(&self) -> Vec<&Arc<Diagram>> {
        let m = self.m;
        let mut l: Vec<&Arc<Diagram>> = m.diagrams.values().collect();
        let first = m.landscape.default_domain.as_ref();
        l.sort_by_cached_key(|d| {
            let domain = m.objects.get(&d.scope).map(|o| &o.domain);
            let order = domain.and_then(|d| m.domains.get(d)).map_or(0.0, |d| d.order);
            let at = self.g.diagrams(&d.scope).iter().position(|i| *i == d.id);
            // numbers that aren't whole are kept in order by their bits
            (d.level, domain != first, (order * 1e6) as i64, domain.cloned(), d.scope.clone(), at)
        });
        l
    }
}

impl Shown {
    /// Nothing if what the link is for isn't in the model.
    pub fn new(m: &Model, what: &Scope, inside: bool, label: Option<Label>, embeds: bool, salt: &str) -> Option<Shown> {
        Shown::with(m, what, inside, Beside::default(), label, embeds, salt)
    }

    /// The same with what there is besides objects and diagrams.
    pub fn with(m: &Model, what: &Scope, inside: bool, beside: Beside, label: Option<Label>, embeds: bool, salt: &str) -> Option<Shown> {
        let mut a = allowed(m, what, inside)?;
        a.written = Written::new(m, beside, &|o| a.objects.get(o) == Some(&Told::All), &a.diagrams);
        let names = Names(salt.into());
        let model = made_anew(m, &a, what, beside, &names);
        let (contracts, channels, documents) = shown_written::sent(&model, &names);
        let x = Maker { m: &model, whole: m, g: Graph::new(&model), a: &a, names: &names };
        let sorted = x.diagrams();
        let first = |scope: &dyn Fn(&Diagram) -> bool| sorted.iter().find(|d| scope(d)).map(|d| names.record(&d.id));
        let mut start = Start { diagram: None, flow: None, object: None };
        let (title, word, about) = match what {
            Scope::Landscape => {
                start.diagram = first(&|_| true);
                (model.landscape.name.clone(), "landscape", model.landscape.description.clone())
            }
            Scope::Domain(d) => {
                start.diagram = first(&|_| true);
                (model.domains[d].name.clone(), "domain", model.domains[d].description.clone())
            }
            Scope::Object(o) => {
                start.object = Some(names.record(o));
                start.diagram = first(&|d| d.scope == *o).or_else(|| first(&|_| true));
                (model.objects[o].name.clone(), "object", String::new())
            }
            Scope::Diagram(d) => {
                start.diagram = Some(names.record(d));
                (model.diagrams[d].name.clone(), "diagram", String::new())
            }
            Scope::Flow(f) => {
                start.flow = Some(names.record(f));
                start.diagram = model.flows.get(f).map(|f| names.record(&f.diagram));
                (model.flows[f].name.clone(), "flow", String::new())
            }
        };
        let mut objects: Vec<&Arc<Object>> = model.objects.values().filter(|o| x.known(&o.id)).collect();
        objects.sort_by_cached_key(|o| (o.kind, o.name.to_lowercase(), o.id.clone()));
        let mut connections: Vec<&Arc<Connection>> = model.connections.values().collect();
        connections.sort_by_cached_key(|c| (c.name.to_lowercase(), c.id.clone()));
        let mut domains: Vec<&Arc<Domain>> = model.domains.values().collect();
        domains.sort_by(|a, b| a.order.total_cmp(&b.order).then(a.created.cmp(&b.created)).then_with(|| a.id.cmp(&b.id)));
        let mut flows: Vec<&Arc<Flow>> = model.flows.values().collect();
        flows.sort_by(|a, b| a.order.total_cmp(&b.order).then(a.created.cmp(&b.created)).then_with(|| a.id.cmp(&b.id)));
        let mut tags: Vec<&Arc<Tag>> = model.tags.values().collect();
        let group = |t: &Tag| model.tag_groups.get(&t.group).cloned();
        tags.sort_by(|a, b| {
            let of = |t: &Tag| group(t).map_or((0.0, String::new()), |g| (g.order, g.id.clone()));
            let (x, y) = (of(a), of(b));
            x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)).then(a.order.total_cmp(&b.order)).then_with(|| a.name.cmp(&b.name))
        });
        let by_name = |mut l: Vec<PFacet>| {
            l.sort_by_cached_key(|f| (f.name.to_lowercase(), f.id.clone()));
            l
        };
        let mut projection = Projection {
            print: String::new(),
            title,
            what: word,
            description: blocks(&about),
            label,
            embeds,
            start,
            domains: domains.into_iter().map(|d| PDomain { id: x.id(&d.id), name: d.name.clone(), description: blocks(&d.description) }).collect(),
            environments: model.environments_in_order().iter().map(|e| PEnvironment { id: x.id(&e.id), name: e.name.clone(), color: color(&e.color) }).collect(),
            objects: objects.into_iter().map(|o| x.object(o)).collect(),
            connections: connections.into_iter().map(|c| x.connection(c)).collect(),
            diagrams: sorted.iter().map(|d| x.diagram(d)).collect(),
            flows: flows.into_iter().map(|f| x.flow(f)).collect(),
            contracts,
            channels,
            documents,
            tags: tags.into_iter().map(|t| PFacet { id: x.id(&t.id), name: t.name.clone(), group: group(t).map(|g| g.name.clone()).unwrap_or_default(), color: color(&t.color) }).collect(),
            technologies: by_name(model.technologies.values().map(|t| PFacet { id: x.id(&t.id), name: t.name.clone(), group: String::new(), color: String::new() }).collect()),
            teams: by_name(model.teams.values().map(|t| PFacet { id: x.id(&t.id), name: t.name.clone(), group: String::new(), color: color(&t.color) }).collect()),
        };
        let json = |v: &Projection| serde_json::to_vec(v).expect("plain data");
        // the drawing isn't in what's sent, so it's looked at as well
        // but not at what only holds things together, as a change of that is nobody's business
        let held: Vec<_> = model.objects.values().filter(|o| x.known(&o.id)).map(|o| (&o.id, model.above(&o.id).len(), &o.icon, &o.groups)).collect();
        let own = serde_json::to_vec(&(model.diagrams.values().map(|d| &**d).collect::<Vec<_>>(), held)).expect("plain data");
        // what's in a contract is asked for by itself, but it's a change all the same
        let texts: String = model.contracts.values().map(|c| digest(c.text.as_bytes())).collect();
        let (a, b) = (digest(&json(&projection)), digest(&own));
        let mut of = vec!["print", &a, &b];
        of.extend(Some(texts.as_str()).filter(|t| !t.is_empty()));
        projection.print = names.of(&of);
        let about = serde_json::json!({ "title": projection.title, "what": projection.what, "label": projection.label, "embeds": embeds, "start": projection.start }).to_string();
        let diagrams = model.diagrams.keys().map(|d| (names.record(d), d.clone())).collect();
        let json = String::from_utf8(json(&projection)).expect("JSON is text");
        Some(Shown { print: projection.print.clone(), json, about, model, names, diagrams, projection })
    }

    /// What's in a contract of it, by the name that this link has for that.
    pub fn contract(&self, name: &str) -> Result<String> {
        self.model.contracts.values().find(|c| self.names.record(&c.id) == name).map(|c| shown_written::contents(c)).ok_or(Error::NotFound)
    }

    /// The id and the name of a file that's attached to a document of it.
    pub fn file(&self, name: &str) -> Result<(Id, String)> {
        let all = self.model.documents.values().flat_map(|d| &d.attachments);
        all.into_iter().find(|(i, _)| self.names.record(i) == name).map(|(i, a)| (i.clone(), a.name.clone())).ok_or(Error::NotFound)
    }

    /// The model that's left, for tests to compare with.
    pub fn model(&self) -> &Model {
        &self.model
    }

    /// A picture of one of its diagrams, by the name this link has for it. `image` gives those that a picture needs. Each element has
    /// the name of the placement or edge it's of as `data-p`, and what it is of that as `data-r`.
    pub fn picture(&self, name: &str, dark: bool, image: &dyn Fn(&str) -> Result<Option<FileData>>) -> Result<String> {
        let d = self.diagrams.get(name).and_then(|d| self.model.diagrams.get(d)).ok_or(Error::NotFound)?;
        let mut d = (**d).clone();
        let mut files = Files::new();
        let mut n = 0;
        only_in_frames(&mut d);
        for e in d.under.iter_mut().chain(&mut d.drawing) {
            let Some(id) = e.file_id.clone() else { continue };
            n += 1;
            let Some((f, crop)) = image(&id)?.and_then(|f| clean_for(&f, e.crop.as_ref(), Some([e.width, e.height]))) else {
                e.file_id = None;
                continue;
            };
            let id = format!("picture-{n}");
            (e.file_id, e.crop) = (Some(id.clone()), crop);
            files.insert(id.clone(), Arc::new(FileData { id, ..f }));
        }
        let on: BTreeSet<&Id> = d.placements.values().filter_map(|p| self.model.objects.get(&p.object)).filter_map(|o| technologies::shown_on(&self.model, self.model.meant(o))).filter(|t| t.custom).map(|t| &t.icon).collect();
        for id in on {
            if let Some((f, _)) = image(id)?.and_then(|f| clean_for(&f, None, Some([64.0, 64.0]))) {
                files.insert(id.clone(), Arc::new(FileData { id: id.clone(), ..f }));
            }
        }
        let s = view::project(&self.model, &d, &files);
        let mark = |e: &Element| {
            let Some(part) = view::stands_with(e).filter(|_| view::part(e).is_some()) else { return String::new() };
            let role = match view::part(e) {
                Some(view::Part::Node { .. }) => "box",
                Some(view::Part::Edge { .. }) => "line",
                _ => e.custom(view::KEY).and_then(|m| m.get("role")?.as_str()).unwrap_or("other"),
            };
            // these are words of the app, and nothing that anybody typed
            let role: String = role.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').collect();
            format!("data-p=\"{}\" data-r=\"{role}\"", self.names.part(&d.id, &part))
        };
        let set = Settings { scale: 1.0, background: true, dark, padding: excalidraw_rs::architecture::picture::PADDING, ..Default::default() };
        if s.elements.is_empty() {
            let c = excalidraw_rs::color::resolve(s.background(), dark).css();
            return Ok(format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 400 300\" width=\"400\" height=\"300\" data-at=\"0 0\"><rect width=\"100%\" height=\"100%\" fill=\"{c}\"/></svg>\n"));
        }
        export::svg_marked(&s.elements, &s.files, s.background(), &set, None, Some(&mark)).map_err(Error::Broken)
    }
}

// ----------------------------------------------------------------- images

/// Leaves out what a frame hides: things outside of it, and the parts of images that stick out.
fn only_in_frames(d: &mut Diagram) {
    use excalidraw_rs::shape;
    let named: BTreeSet<String> = d.under.iter().chain(&d.drawing).filter_map(|e| e.frame_id.clone()).collect();
    let frames: HashMap<String, excalidraw_rs::geom::Bounds> = d.under.iter().chain(&d.drawing).filter(|e| named.contains(&e.id)).map(|e| (e.id.clone(), shape::unrotated_bounds(e))).collect();
    for l in [&mut d.under, &mut d.drawing] {
        l.retain_mut(|e| {
            let Some(f) = e.frame_id.as_ref().and_then(|f| frames.get(f)) else { return true };
            let b = shape::scene_bounds(e);
            if b.x2 <= f.x1 || b.y2 <= f.y1 || b.x1 >= f.x2 || b.y1 >= f.y2 {
                return false;
            }
            let inside = b.x1 >= f.x1 && b.y1 >= f.y1 && b.x2 <= f.x2 && b.y2 <= f.y2;
            if e.kind == DrawnKind::Image && !inside && e.angle == 0.0 && e.width > 0.0 && e.height > 0.0 {
                let c = e.crop.clone().unwrap_or(Crop { x: 0.0, y: 0.0, width: e.width, height: e.height, natural_width: e.width, natural_height: e.height });
                let (x1, y1, x2, y2) = (b.x1.max(f.x1), b.y1.max(f.y1), b.x2.min(f.x2), b.y2.min(f.y2));
                let scale = e.scale.unwrap_or([1.0, 1.0]);
                // how much is gone at the side where the image itself begins, which is another one if it's turned over
                let (dx, dy) = (if scale[0] < 0.0 { b.x2 - x2 } else { x1 - b.x1 }, if scale[1] < 0.0 { b.y2 - y2 } else { y1 - b.y1 });
                let (kx, ky) = (c.width / e.width, c.height / e.height);
                e.crop = Some(Crop { x: c.x + dx * kx, y: c.y + dy * ky, width: (x2 - x1) * kx, height: (y2 - y1) * ky, ..c });
                (e.x, e.y, e.width, e.height, e.roundness) = (x1, y1, x2 - x1, y2 - y1, None);
            }
            true
        });
    }
}

/// Images with more dots than this aren't shown, as each of these takes 4 bytes of memory.
pub const MOST_DOTS: u64 = 50_000_000;

/// An image as others may have it: nothing in it but what's seen. Programs put names, places and whole drawings into them, and an
/// image that was cropped still has all of it. Nothing if it can't be read.
pub fn clean(f: &FileData, crop: Option<&Crop>) -> Option<(FileData, Option<Crop>)> {
    clean_for(f, crop, None)
}

/// The same for a place that it's shown at, with how large it is there. It gets no more dots than can be seen, also from close by.
pub fn clean_for(f: &FileData, crop: Option<&Crop>, shown: Option<[f64; 2]>) -> Option<(FileData, Option<Crop>)> {
    let bytes = f.bytes()?;
    // a packed vector image could be of any size
    if bytes.starts_with(&[0x1f, 0x8b]) {
        return None;
    }
    let vector = f.mime_type.contains("svg");
    let dots = if vector { None } else { Some(image::ImageReader::new(std::io::Cursor::new(&bytes)).with_guessed_format().ok()?.into_dimensions().ok()?) };
    if dots.is_some_and(|(w, h)| w as u64 * h as u64 > MOST_DOTS) {
        return None;
    }
    let crop = crop.filter(|c| [c.width, c.height, c.natural_width, c.natural_height].iter().all(|v| *v > 0.0));
    let most = |v: f64| (v * 3.0).clamp(512.0, 2400.0);
    // how much smaller something of a size can be
    let by = |w: f64, h: f64| shown.map_or(1.0, |[x, y]| (most(x) / w).max(most(y) / h).min(1.0));
    let fits = dots.is_some_and(|(w, h)| by(w as f64, h as f64) > 0.8);
    let bare = || match f.mime_type.as_str() {
        "image/png" => bare_png(&bytes).filter(|b| !has_rubbed_out(b)).map(|b| FileData::from_bytes("image/png", &b)),
        "image/jpeg" if raster::plain_jpeg(&bytes).is_some() => bare_jpeg(&bytes).map(|b| FileData::from_bytes("image/jpeg", &b)),
        _ => None,
    };
    if crop.is_none() && fits
        && let Some(b) = bare()
    {
        return Some((b, None));
    }
    let id = "it".to_string();
    let files: Files = [(id.clone(), Arc::new(f.clone()))].into_iter().collect();
    let p = Images::default().get(&id, &files)?;
    let Some(c) = crop else { return Some((written(&p, by(p.width() as f64, p.height() as f64))?, None)) };
    // whole pixels that have all of what's seen, and the crop again within these
    let (kx, ky) = (p.width() as f64 / c.natural_width, p.height() as f64 / c.natural_height);
    let (x1, y1) = ((c.x * kx).floor().clamp(0.0, p.width() as f64 - 1.0), (c.y * ky).floor().clamp(0.0, p.height() as f64 - 1.0));
    let (x2, y2) = (((c.x + c.width) * kx).ceil().clamp(x1 + 1.0, p.width() as f64), ((c.y + c.height) * ky).ceil().clamp(y1 + 1.0, p.height() as f64));
    let part = p.clone_rect(tiny_skia::IntRect::from_ltrb(x1 as i32, y1 as i32, x2 as i32, y2 as i32)?)?;
    let crop = Crop { x: c.x - x1 / kx, y: c.y - y1 / ky, width: c.width, height: c.height, natural_width: (x2 - x1) / kx, natural_height: (y2 - y1) / ky };
    Some((written(&part, by(part.width() as f64, part.height() as f64))?, Some(crop)))
}

/// Dots as a file, `by` times as large. A large one without holes is a photo, more or less, so it's a JPEG.
fn written(p: &tiny_skia::Pixmap, by: f64) -> Option<FileData> {
    let plain: Vec<u8> = p.pixels().iter().flat_map(|c| { let c = c.demultiply(); [c.red(), c.green(), c.blue(), c.alpha()] }).collect();
    let mut i = image::DynamicImage::ImageRgba8(image::RgbaImage::from_raw(p.width(), p.height(), plain)?);
    if by < 1.0 {
        let to = |v: u32| ((v as f64 * by).round() as u32).max(1);
        i = i.resize_exact(to(p.width()), to(p.height()), image::imageops::FilterType::Triangle);
    }
    let mut out = std::io::Cursor::new(vec![]);
    let whole = p.pixels().iter().all(|c| c.alpha() == 255);
    if whole && i.width() * i.height() > 300_000 {
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 88).encode_image(&i.to_rgb8()).ok()?;
        return Some(FileData::from_bytes("image/jpeg", out.get_ref()));
    }
    i.write_to(&mut out, image::ImageFormat::Png).ok()?;
    Some(FileData::from_bytes("image/png", out.get_ref()))
}

/// Whether there's still a colour where nothing is seen any more.
fn has_rubbed_out(png: &[u8]) -> bool {
    // the kinds of dots that can't have holes
    if matches!(png.get(25), Some(0 | 2)) {
        return false;
    }
    image::load_from_memory(png).is_ok_and(|i| i.to_rgba8().pixels().any(|p| p[3] == 0 && p.0[..3] != [0; 3]))
}

/// Only the parts of a PNG that are for showing it. Nothing if it's turned by a note, or isn't whole.
fn bare_png(b: &[u8]) -> Option<Vec<u8>> {
    const SHOWN: [&[u8; 4]; 9] = [b"IHDR", b"PLTE", b"IDAT", b"IEND", b"tRNS", b"gAMA", b"cHRM", b"sRGB", b"sBIT"];
    let mut out = b.get(..8).filter(|h| *h == b"\x89PNG\r\n\x1a\n")?.to_vec();
    let mut at = 8;
    loop {
        let len = u32::from_be_bytes(b.get(at..at + 4)?.try_into().ok()?) as usize;
        let name: &[u8; 4] = b.get(at + 4..at + 8)?.try_into().ok()?;
        let part = b.get(at..at.checked_add(len)?.checked_add(12)?)?;
        if name == b"eXIf" {
            return None;
        }
        if SHOWN.contains(&name) {
            out.extend_from_slice(part);
        }
        if name == b"IEND" {
            return Some(out);
        }
        at += part.len();
    }
}

/// The same for a JPEG: no notes, no small copies of it, and nothing after its end.
fn bare_jpeg(b: &[u8]) -> Option<Vec<u8>> {
    let mut out = b.get(..2).filter(|h| *h == [0xff, 0xd8])?.to_vec();
    let mut at = 2;
    loop {
        if *b.get(at)? != 0xff {
            return None;
        }
        let kind = *b.get(at + 1)?;
        match kind {
            0xff => {
                at += 1;
                continue;
            }
            0xd9 => {
                out.extend([0xff, 0xd9]);
                return Some(out);
            }
            _ => {}
        }
        let len = u16::from_be_bytes(b.get(at + 2..at + 4)?.try_into().ok()?) as usize;
        let part = b.get(at..at + 2 + len)?;
        // it begins with how large a dot is, and there can be a small copy of it in there too
        if kind == 0xe0 && part.get(4..9) == Some(b"JFIF\0") && part.len() >= 18 {
            out.extend([0xff, 0xe0, 0, 16]);
            out.extend_from_slice(&part[4..16]);
            out.extend([0, 0]);
        }
        // what tells which colours there are
        let shown = !matches!(kind, 0xe0..=0xed | 0xef | 0xfe);
        if shown {
            out.extend_from_slice(part);
        }
        at += part.len();
        if kind == 0xda {
            // the image itself, up to the next mark
            let from = at;
            while !(*b.get(at)? == 0xff && !matches!(*b.get(at + 1)?, 0x00 | 0xd0..=0xd7 | 0xff)) {
                at += 1;
            }
            out.extend_from_slice(&b[from..at]);
        }
    }
}

// ------------------------------------------------------- the view in an address

/// What somebody wants others to see first. With the ids that the landscape has.
#[derive(Clone, Debug, Default, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct View {
    pub diagram: Option<Id>,
    /// The object or connection that's selected.
    pub select: Option<Id>,
    pub flow: Option<Id>,
    pub step: Option<Id>,
    /// The point of the diagram that's in the middle, and how large it is, 1 being as drawn.
    pub camera: Option<[f64; 3]>,
    pub focus: Vec<Wanted>,
    pub hide: Vec<Wanted>,
    pub dark: Option<bool>,
}

#[derive(Clone, Debug, Deserialize, schemars::JsonSchema)]
pub struct Wanted {
    pub about: String,
    pub value: Id,
}

fn short(v: f64) -> String {
    let s = format!("{v:.3}");
    s.trim_end_matches('0').trim_end_matches('.').into()
}

impl Shown {
    /// What goes behind the `#` of an address for a view. Whatever isn't for this link can't be in it.
    pub fn fragment(&self, v: &View) -> Result<String> {
        let m = &self.model;
        let not_in = |what: &str| Error::Bad(format!("This link doesn't show the {what} that it's to begin with."));
        let mut out: Vec<String> = vec![];
        let flow = v.flow.as_ref().map(|f| m.flows.get(f).ok_or_else(|| not_in("flow"))).transpose()?;
        let diagram = v.diagram.as_ref().or(flow.map(|f| &f.diagram));
        if let Some(d) = diagram {
            m.diagrams.get(d).ok_or_else(|| not_in("diagram"))?;
            out.push(format!("d={}", self.names.record(d)));
        }
        if let Some(s) = &v.select {
            let told = self.projection.objects.iter().map(|o| &o.id).chain(self.projection.connections.iter().map(|c| &c.id)).any(|i| *i == self.names.record(s));
            if !told {
                return Err(not_in("object or connection"));
            }
            out.push(format!("s={}", self.names.record(s)));
        }
        if let Some(f) = flow {
            out.push(format!("f={}", self.names.record(&f.id)));
        }
        if let Some(s) = &v.step {
            let f = flow.filter(|f| flows::step(&f.steps, s).is_some()).ok_or_else(|| not_in("step"))?;
            out.push(format!("t={}", self.names.part(&f.id, s)));
        }
        if let Some([x, y, zoom]) = v.camera {
            if ![x, y, zoom].iter().all(|v| v.is_finite()) || zoom <= 0.0 {
                return Err(Error::Bad("The camera has to be a point and a zoom.".into()));
            }
            out.push(format!("v={},{},{}", short(x), short(y), short(zoom)));
        }
        for (key, l) in [("focus", &v.focus), ("hide", &v.hide)] {
            let mut all = vec![];
            for w in l {
                let there = match w.about.as_str() {
                    "tag" => m.tags.contains_key(&w.value),
                    "technology" => m.technologies.contains_key(&w.value),
                    "team" => m.teams.contains_key(&w.value),
                    "status" if ["live", "future", "deprecated", "removed"].contains(&w.value.as_str()) => {
                        all.push(format!("status:{}", w.value));
                        continue;
                    }
                    _ => false,
                };
                if !there {
                    return Err(not_in("filter"));
                }
                all.push(format!("{}:{}", w.about, self.names.record(&w.value)));
            }
            if !all.is_empty() {
                out.push(format!("{key}={}", all.join(",")));
            }
        }
        if let Some(d) = v.dark {
            out.push(format!("c={}", if d { "dark" } else { "light" }));
        }
        Ok(out.join("&"))
    }

    /// A text from beside the model, as this link may have it.
    pub fn note(&self, text: &str) -> serde_json::Value {
        serde_json::json!(blocks(&shown_written::told(&self.model, &self.names, &|k, i| self.name_for(k, i).is_some(), None, text)))
    }

    /// The name that this link has for a record, if it shows it.
    pub fn name_for(&self, kind: Kind, id: &str) -> Option<String> {
        self.model.get(kind, id).filter(|_| kind != Kind::Object || self.projection.objects.iter().any(|o| o.id == self.names.record(id))).map(|_| self.names.record(id))
    }

    /// The same for a placement or edge of a diagram, or a step or path of a flow.
    pub fn name_in(&self, of: &str, id: &str) -> String {
        self.names.part(of, id)
    }
}
