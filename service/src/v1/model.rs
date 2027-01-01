//! Domains, objects and connections, what depends on what, and tables of them.

use super::call::by_name;
use super::labels::{bring, bring_for};
use super::records::{self, Exists, Kept};
use super::{Answer, Call, Operation, op};
use crate::error::{Error, Result};
use crate::keys::Meter;
use crate::policy::Right;
use crate::suggest;
use axum::http::Method;
use excalidraw_rs::architecture::code::Place;
use excalidraw_rs::architecture::context::About;
use excalidraw_rs::architecture::inventory::{Filter, Finder, Want};
use excalidraw_rs::architecture::{
    Code, Command, Connection, Direction, Domain, Error as Wrong, Graph, Id, Kind, Link, Model, Object, ObjectKind, Cell, Environment, Record, Relation, Scope, Status, Subtype, compared, connections_csv, dependencies,
    dependencies_json, objects_csv_at, plain_name, plan, retarget, tools::effect,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewDomain {
    id: Option<Id>,
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    handles: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct DomainFields {
    name: Option<String>,
    description: Option<String>,
    handles: Option<Vec<String>>,
    order: Option<f64>,
}

/// What an object has to match. Without any it's all of them.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct Which {
    /// Words in its name or caption.
    text: Option<String>,
    domain: Option<Id>,
    #[serde(rename = "type")]
    kind: Option<ObjectKind>,
    status: Option<Status>,
    external: Option<bool>,
    /// What kind of an app, a store, code or a node it is.
    subtype: Option<Subtype>,
    /// Where it runs, for nodes and what's on them.
    environment: Option<Id>,
    /// What it's an instance of.
    of: Option<Id>,
    /// What it's directly in.
    parent: Option<Id>,
    tag: Option<Id>,
    technology: Option<Id>,
    team: Option<Id>,
    /// What an app that looks at code calls it.
    handle: Option<String>,
    /// What it's called where it was imported from.
    external_id: Option<String>,
    /// A label that it has, as `name` or `name:value`.
    label: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewObject {
    id: Option<Id>,
    /// An instance always has the name of what it's an instance of, whatever is said here.
    name: String,
    /// Not `root`, which only comes with a domain.
    #[serde(rename = "kind")]
    kind: ObjectKind,
    /// What kind of an app, a store, code or a node it is. Which ones fit goes by `kind`.
    subtype: Option<Subtype>,
    /// What it's in: a domain's root, a system, an app or store, or a component. Without it it's in the first domain. A node or
    /// infrastructure is in an environment or on another node, and an instance is on a node.
    parent: Option<Id>,
    /// The system, app or store that an instance is one of.
    of: Option<Id>,
    /// How many of a node or an instance there are.
    count: Option<u32>,
    #[serde(default)]
    external: bool,
    #[serde(default)]
    status: Status,
    #[serde(default)]
    caption: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    links: Vec<Link>,
    /// Where it is in the code.
    #[serde(default)]
    places: Vec<Place>,
    #[serde(default)]
    tags: Vec<Id>,
    #[serde(default)]
    technologies: Vec<Id>,
    icon: Option<Id>,
    #[serde(default)]
    teams: Vec<Id>,
    #[serde(default)]
    locked: bool,
    #[serde(default)]
    groups: Vec<Id>,
    group_parent: Option<Id>,
    external_id: Option<String>,
    #[serde(default)]
    handles: Vec<String>,
    #[serde(default)]
    labels: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct Adapt {
    /// Whether diagrams change to fit another kind or parent: what can't be on one any more is taken off, and a diagram that can't be there goes.
    adapt: Option<bool>,
}

/// Lists replace the ones before, and labels are changed one by one. Another parent moves it, with all that's in it.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct ObjectFields {
    name: Option<String>,
    kind: Option<ObjectKind>,
    subtype: Option<Subtype>,
    count: Option<u32>,
    parent: Option<Id>,
    external: Option<bool>,
    status: Option<Status>,
    caption: Option<String>,
    description: Option<String>,
    links: Option<Vec<Link>>,
    places: Option<Vec<Place>>,
    tags: Option<Vec<Id>>,
    technologies: Option<Vec<Id>>,
    icon: Option<Id>,
    teams: Option<Vec<Id>>,
    locked: Option<bool>,
    groups: Option<Vec<Id>>,
    group_parent: Option<Id>,
    external_id: Option<String>,
    handles: Option<Vec<String>>,
    labels: Option<BTreeMap<String, Option<String>>>,
}

/// What a connection has to match. Without any it's all of them.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct WhichConnection {
    /// Words in its name, or in that of what it connects.
    text: Option<String>,
    /// One that either end is in.
    domain: Option<Id>,
    /// The object it starts from, or what that is in.
    from: Option<Id>,
    /// The object it leads to, or what that is in.
    to: Option<Id>,
    /// What it goes through.
    via: Option<Id>,
    /// An object that either end is, or is in.
    within: Option<Id>,
    /// What kind of a connection it is.
    relation: Option<Relation>,
    status: Option<Status>,
    tag: Option<Id>,
    technology: Option<Id>,
    /// What an app that looks at code calls it.
    handle: Option<String>,
    /// What it's called where it was imported from.
    external_id: Option<String>,
    /// A label that it has, as `name` or `name:value`.
    label: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewConnection {
    id: Option<Id>,
    /// What's written on it. Can be empty.
    #[serde(default)]
    name: String,
    from: Id,
    to: Id,
    /// What it goes through, such as a queue.
    via: Option<Id>,
    #[serde(default)]
    direction: Direction,
    /// What kind of a connection it is, if that's to be said.
    relation: Option<Relation>,
    #[serde(default)]
    status: Status,
    #[serde(default)]
    description: String,
    #[serde(default)]
    links: Vec<Link>,
    #[serde(default)]
    tags: Vec<Id>,
    #[serde(default)]
    technologies: Vec<Id>,
    external_id: Option<String>,
    #[serde(default)]
    handles: Vec<String>,
    #[serde(default)]
    labels: BTreeMap<String, String>,
}

/// Lists replace the ones before, and labels are changed one by one. With another end it's led there on diagrams that show that, and
/// taken off the others.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct ConnectionFields {
    name: Option<String>,
    from: Option<Id>,
    to: Option<Id>,
    via: Option<Id>,
    direction: Option<Direction>,
    relation: Option<Relation>,
    status: Option<Status>,
    description: Option<String>,
    links: Option<Vec<Link>>,
    tags: Option<Vec<Id>>,
    technologies: Option<Vec<Id>>,
    external_id: Option<String>,
    handles: Option<Vec<String>>,
    labels: Option<BTreeMap<String, Option<String>>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum DependencyDirection {
    /// What needs the object.
    Incoming,
    /// What the object needs.
    Outgoing,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichDependency {
    /// Without it both. What goes both ways, or has no direction, is in either.
    direction: Option<DependencyDirection>,
    /// `false` leaves out what only something in the object is connected with.
    inside: Option<bool>,
}

/// Something that an object is connected with, as it's seen from there.
#[derive(Serialize, JsonSchema)]
struct Dependency {
    #[schemars(with = "Connection")]
    connection: Kept<Connection>,
    /// The other end.
    object: Id,
    /// What that's called.
    name: String,
    kind: ObjectKind,
    incoming: bool,
    outgoing: bool,
    /// What in the object has the connection, if it isn't the object itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    inside: Option<Id>,
}

/// What a table is about: one of these with all that's in it, or without any the whole landscape.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct TablePart {
    domain: Option<Id>,
    object: Option<Id>,
    diagram: Option<Id>,
    flow: Option<Id>,
}

impl TablePart {
    fn scope(self) -> Result<Scope> {
        let mut all = [self.domain.map(Scope::Domain), self.object.map(Scope::Object), self.diagram.map(Scope::Diagram), self.flow.map(Scope::Flow)].into_iter().flatten();
        match (all.next(), all.next()) {
            (None, _) => Ok(Scope::Landscape),
            (Some(s), None) => Ok(s),
            _ => Err(Error::Bad("It's either a domain, an object, a diagram or a flow.".into())),
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SuggestDescription {
    /// Only tells what would be sent, and sends nothing.
    #[serde(default)]
    preview: bool,
    /// Domains of which nothing is sent.
    #[serde(default)]
    without_domains: BTreeSet<Id>,
}

/// It isn't in the model. If it's of use, change the connection with it.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct SuggestedDescription {
    /// Nothing if the model says too little, or for a preview.
    description: Option<String>,
    /// The AI model that's asked.
    model: String,
    /// All that was sent, or would be.
    sent: Vec<String>,
}

fn labelled(labels: &BTreeMap<String, String>, asked: &str) -> bool {
    match asked.split_once(':') {
        Some((k, v)) => labels.get(k).is_some_and(|x| x == v),
        None => labels.contains_key(asked),
    }
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewEnvironment {
    id: Option<Id>,
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    color: String,
    /// Without it it's the last one.
    order: Option<f64>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct EnvironmentFields {
    name: Option<String>,
    description: Option<String>,
    color: Option<String>,
    order: Option<f64>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichDeployment {
    /// Only what's of this domain.
    domain: Option<Id>,
    /// `true` for only what's missing in an environment while it's in another one.
    missing: Option<bool>,
}

/// Something that can run, and where it does.
#[derive(Serialize, JsonSchema)]
struct Deployment {
    object: Id,
    name: String,
    kind: ObjectKind,
    /// For each environment, in their order.
    environments: Vec<RunsIn>,
}

#[derive(Serialize, JsonSchema)]
struct RunsIn {
    environment: Id,
    state: Running,
    /// The instances of it, or of what it's in.
    instances: Vec<Id>,
}

#[derive(Clone, Copy, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum Running {
    Runs,
    /// Only with the whole of what it's in.
    Within,
    /// It isn't there, but is in another environment.
    Missing,
    /// It isn't said for any environment.
    Unknown,
}

fn deployments(c: &Call) -> Result<Answer> {
    let (l, w) = (c.id("landscape")?, c.query::<WhichDeployment>()?);
    let (all, r) = c.model(&l, |m| {
        let places = m.environments_in_order();
        let rows = compared(m, &Graph::new(m), w.domain.as_deref()).into_iter().filter(|x| w.missing.is_none_or(|w| w == x.cells.contains(&Cell::Missing)));
        Ok(rows.filter_map(|x| {
            let o = m.objects.get(&x.object)?;
            let environments = places.iter().zip(x.cells).map(|(e, c)| {
                let (state, instances) = match c {
                    Cell::Runs(l) => (Running::Runs, l),
                    Cell::Within(l) => (Running::Within, l),
                    Cell::Missing => (Running::Missing, vec![]),
                    Cell::Nowhere => (Running::Unknown, vec![]),
                };
                RunsIn { environment: e.id.clone(), state, instances }
            }).collect();
            Some((by_name(&m.path_of(&o.id), &o.id), Deployment { object: o.id.clone(), name: o.name.clone(), kind: o.kind, environments }))
        }).collect::<Vec<_>>())
    })?;
    Ok(c.page(all)?.of_revision(r))
}

impl Which {
    fn find(&self, m: &Model) -> Result<Vec<Arc<Object>>> {
        let g = Graph::new(m);
        let f = Filter {
            text: self.text.clone().unwrap_or_default(),
            domain: self.domain.clone(),
            kind: self.kind,
            subtype: self.subtype,
            status: self.status,
            external: self.external,
            ..Default::default()
        };
        let finder = Finder::new(m, &g, &f);
        let has = |l: &[Id], w: &Option<Id>| w.as_ref().is_none_or(|w| l.contains(w));
        Ok(m.objects.values().filter(|o| {
            o.kind != ObjectKind::Root
                && finder.object(o)
                && self.environment.as_ref().is_none_or(|e| o.domain == *e)
                && self.of.as_ref().is_none_or(|of| o.of.as_ref() == Some(of))
                && self.parent.as_ref().is_none_or(|p| o.parent.as_ref() == Some(p))
                && has(&o.tags, &self.tag)
                && has(&o.technologies, &self.technology)
                && has(&o.teams, &self.team)
                && has(&o.handles, &self.handle)
                && self.external_id.as_ref().is_none_or(|e| o.external_id.as_ref() == Some(e))
                && self.label.as_ref().is_none_or(|l| labelled(&o.labels, l))
        }).cloned().collect())
    }
}

impl WhichConnection {
    fn find(&self, m: &Model) -> Vec<Arc<Connection>> {
        let g = Graph::new(m);
        let want = |id: &Option<Id>| id.clone().map_or(Want::Any, Want::One);
        let f = Filter {
            text: self.text.clone().unwrap_or_default(),
            domain: self.domain.clone(),
            status: self.status,
            tag: want(&self.tag),
            technology: want(&self.technology),
            within: self.within.clone(),
            from: self.from.clone(),
            to: self.to.clone(),
            via: want(&self.via),
            relation: self.relation.map_or(Want::Any, |r| Want::One(r.id().into())),
            ..Default::default()
        };
        let finder = Finder::new(m, &g, &f);
        m.connections.values().filter(|c| {
            finder.connection(c)
                && self.handle.as_ref().is_none_or(|h| c.handles.contains(h))
                && self.external_id.as_ref().is_none_or(|e| c.external_id.as_ref() == Some(e))
                && self.label.as_ref().is_none_or(|l| labelled(&c.labels, l))
        }).cloned().collect()
    }
}

/// Changes a connection, with what its diagrams need for that.
fn change_connection(c: &Call) -> Result<Answer> {
    let (l, id, mut fields) = (c.id("landscape")?, c.id("connection")?, c.fields::<ConnectionFields>()?);
    let mut end = |f: &str| match fields.remove(f) {
        None => Ok(None),
        Some(v) => v.as_str().map(|v| Some(Id::from(v))).ok_or_else(|| Error::Bad("A connection always has two ends.".into())),
    };
    let (from, to) = (end("from")?, end("to")?);
    c.change(&l, "Change a connection", |m| {
        let now = m.connections.get(&id).ok_or(Error::NotFound)?;
        records::labels_after(&now.labels, &fields)?;
        let mut all = bring_for(c, &l, m, &mut fields)?;
        if from.is_some() || to.is_some() {
            let p = retarget(m, &id, from.as_ref().unwrap_or(&now.from), to.as_ref().unwrap_or(&now.to), c.s.now());
            if let Some(e) = p.blocked.into_iter().next() {
                return Err(e.into());
            }
            all.extend(p.commands);
        }
        if !fields.is_empty() {
            all.push(Command::Patch { kind: Kind::Connection, id: id.clone(), fields });
        }
        Ok(all)
    })?;
    let (v, r) = records::after(c, &l, Kind::Connection, &id)?;
    Ok(Answer::json(v)?.of_revision(r))
}

fn depends(c: &Call) -> Result<Answer> {
    let (l, id, q) = (c.id("landscape")?, c.id("object")?, c.query::<WhichDependency>()?);
    let (all, r) = c.model(&l, |m| {
        m.objects.get(&id).filter(|o| o.kind != ObjectKind::Root).ok_or(Error::NotFound)?;
        let fits = |d: &excalidraw_rs::architecture::Dependency| q.direction.is_none_or(|w| if w == DependencyDirection::Incoming { d.incoming } else { d.outgoing }) && (q.inside != Some(false) || !d.lower);
        let found = dependencies(m, &Graph::new(m), &id).into_iter().filter(fits);
        Ok(found.filter_map(|d| {
            let far = m.objects.get(&d.far)?;
            // direct ones first
            let at = format!("{}{}", u8::from(d.lower), by_name(&format!("{} {}", plain_name(&m.path_of(&d.far)), plain_name(&d.connection.name)), &d.connection.id));
            let inside = d.lower.then_some(d.near);
            Some((at, Dependency { name: far.name.clone(), kind: far.kind, object: d.far, incoming: d.incoming, outgoing: d.outgoing, inside, connection: Kept(d.connection) }))
        }).collect::<Vec<_>>())
    })?;
    Ok(c.page(all)?.of_revision(r))
}

/// Gives something of a part of the model as a file. As with all that's given to others, addresses of people and links with keys are left out.
fn table(c: &Call, mime: &'static str, name: &str, f: impl Fn(&Model, &Graph, &Scope) -> Option<Vec<u8>>) -> Result<Answer> {
    let (l, scope) = (c.id("landscape")?, c.query::<TablePart>()?.scope()?);
    c.may(&l, Right::Export)?;
    // it can take a moment, which nobody who changes something should wait for
    let (m, r) = c.model(&l, |m| Ok(m.clone()))?;
    Ok(Answer::file(mime, name, f(&m, &Graph::new(&m), &scope).ok_or(Error::NotFound)?).of_revision(r))
}

/// Where the landscape that's asked about is, for people who may see it.
fn at_landscape(c: &Call) -> String {
    format!("{}/landscapes/{}", c.s.config.address, c.id("landscape").unwrap_or_default())
}

/// What an AI would write about a connection. Who may, and whether the organization wants that, comes before anything else, so that's
/// the same whatever is asked about.
fn suggest(c: &Call) -> Result<Answer> {
    let (l, id, want) = (c.id("landscape")?, c.id("connection")?, c.body::<SuggestDescription>()?);
    c.may(&l, Right::Change)?;
    let allowed = |model: Option<&str>| {
        let p = c.s.ai_policy(&l, &c.key.id, model)?;
        if p.allowed { Ok(()) } else { Err(Error::NotAllowed(p.why)) }
    };
    allowed(None)?;
    let ai = c.s.config.ai.as_ref().ok_or_else(|| Error::Conflict("This server has no AI to ask. Whoever runs it can set one up.".into()))?;
    allowed(Some(ai.model()))?;
    let (m, r) = c.model(&l, |m| Ok(m.clone()))?;
    records::found(&m, Kind::Connection, &id)?;
    if let Some(d) = want.without_domains.iter().find(|d| !m.domains.contains_key(*d)) {
        return Err(Error::Bad(format!("There's no domain {d} to leave out.")));
    }
    let about = About { connections: vec![id.clone()], ..Default::default() };
    let asked = suggest::Asked::about(&m, &about, &want.without_domains)?;
    let mut out = SuggestedDescription { description: None, model: ai.model().into(), sent: asked.texts() };
    if !want.preview {
        // right before anything goes out, as in the app
        allowed(Some(ai.model()))?;
        out.description = ai.suggest(&asked)?.into_iter().find(|s| s.id == id && s.field == "description").map(|s| s.text);
    }
    Ok(Answer::json(out)?.of_revision(r))
}

/// Where something new goes if it isn't said.
fn first_root(m: &Model) -> Result<Id> {
    let first = m.domains.values().min_by(|a, b| a.order.total_cmp(&b.order).then_with(|| by_name(&a.name, &a.id).cmp(&by_name(&b.name, &b.id))));
    first.map(|d| d.root.clone()).ok_or(Error::NotFound)
}

pub fn operations() -> Vec<Operation> {
    vec![
        // --------------------------------------------------------------- domains
        op(Method::GET, "/landscapes/{landscape}/domains", "domains.list", "Lists the domains by name").like(&["domains/list"]).lists::<Domain>().at()
            .does(|c| records::list(c, |m| Ok(m.domains.values().cloned().collect()), |d: &Domain| (&d.name, &d.id))),
        op(Method::GET, "/landscapes/{landscape}/domains/{domain}", "domains.get", "Gives a domain").like(&["domains/get"]).gives::<Domain>().at()
            .does(|c| records::get(c, Kind::Domain, "domain")),
        op(Method::GET, "/landscapes/{landscape}/domains/{domain}/exists", "domains.exists", "Whether there's a domain").like(&["domains/exists"]).gives::<Exists>().at()
            .does(|c| records::exists(c, Kind::Domain, "domain")),
        op(Method::POST, "/landscapes/{landscape}/domains", "domains.create", "Adds a domain").like(&["domains/create"]).body::<NewDomain>().gives::<Domain>().at()
            .does(|c| {
                let n: NewDomain = c.body()?;
                let root = c.new_id();
                records::create(c, Kind::Domain, n.id.as_deref(), &format!("Add {}", n.name), |m, id| {
                    let order = m.domains.values().map(|d| d.order).fold(0.0, f64::max) + 1.0;
                    let r = Object { id: root.clone(), name: n.name.clone(), kind: ObjectKind::Root, domain: id.clone(), ..Default::default() };
                    let d = Domain { id, name: n.name.clone(), root, description: n.description.clone(), handles: n.handles.clone(), order, ..Default::default() };
                    Ok(vec![Command::Put { record: Record::Domain(d.into()) }, Command::Put { record: Record::Object(r.into()) }])
                })
            }),
        op(Method::PATCH, "/landscapes/{landscape}/domains/{domain}", "domains.update", "Changes some fields of a domain").like(&["domains/update"]).body::<DomainFields>().gives::<Domain>().at()
            .does(|c| records::update::<DomainFields>(c, Kind::Domain, "domain", "Change a domain")),
        op(Method::DELETE, "/landscapes/{landscape}/domains/{domain}", "domains.delete", "Deletes a domain with all that's in it").like(&["domains/delete"]).at()
            .does(|c| records::delete(c, Kind::Domain, "domain", "Delete a domain")),
        // --------------------------------------------------------- where things run
        op(Method::GET, "/landscapes/{landscape}/environments", "environments.list", "Lists the environments that things run in, by name").lists::<Environment>().at()
            .does(|c| records::list(c, |m| Ok(m.environments.values().cloned().collect()), |e: &Environment| (&e.name, &e.id))),
        op(Method::GET, "/landscapes/{landscape}/environments/{environment}", "environments.get", "Gives an environment").gives::<Environment>().at()
            .does(|c| records::get(c, Kind::Environment, "environment")),
        op(Method::GET, "/landscapes/{landscape}/environments/{environment}/exists", "environments.exists", "Whether there's an environment").gives::<Exists>().at()
            .does(|c| records::exists(c, Kind::Environment, "environment")),
        op(Method::POST, "/landscapes/{landscape}/environments", "environments.create", "Adds an environment, such as Live or Staging").body::<NewEnvironment>().gives::<Environment>().at()
            .does(|c| {
                let n: NewEnvironment = c.body()?;
                records::create(c, Kind::Environment, n.id.as_deref(), &format!("Add {}", n.name), |m, id| {
                    let order = n.order.unwrap_or_else(|| m.environments.values().map(|e| e.order + 1.0).fold(0.0, f64::max));
                    let e = Environment { id, name: n.name.clone(), description: n.description.clone(), color: n.color.clone(), order, ..Default::default() };
                    Ok(vec![Command::Put { record: Record::Environment(e.into()) }])
                })
            }),
        op(Method::PATCH, "/landscapes/{landscape}/environments/{environment}", "environments.update", "Changes some fields of an environment").body::<EnvironmentFields>().gives::<Environment>().at()
            .does(|c| records::update::<EnvironmentFields>(c, Kind::Environment, "environment", "Change an environment")),
        op(Method::DELETE, "/landscapes/{landscape}/environments/{environment}", "environments.delete", "Deletes an environment with its nodes, what runs on them and its diagrams").at()
            .does(|c| records::delete(c, Kind::Environment, "environment", "Delete an environment")),
        op(Method::GET, "/landscapes/{landscape}/deployments", "deployments.list", "Lists what runs in which environment, and what's missing in one").query::<WhichDeployment>().lists::<Deployment>().at()
            .does(deployments),
        // --------------------------------------------------------------- objects
        op(Method::GET, "/landscapes/{landscape}/objects", "objects.list", "Lists objects by name").like(&["model/objects/list"]).query::<Which>().lists::<Object>().at()
            .does(|c| {
                let w: Which = c.query()?;
                records::list(c, |m| w.find(m), |o: &Object| (&o.name, &o.id))
            }),
        op(Method::GET, "/landscapes/{landscape}/objects/{object}", "objects.get", "Gives an object").like(&["model/objects/get"]).gives::<Object>().at()
            .does(|c| records::get(c, Kind::Object, "object")),
        op(Method::POST, "/landscapes/{landscape}/objects", "objects.create", "Adds an object to the model").like(&["model/objects/create"]).body::<NewObject>().gives::<Object>().at()
            .does(|c| {
                let n: NewObject = c.body()?;
                records::labels(&n.labels)?;
                let l = c.id("landscape")?;
                records::create(c, Kind::Object, n.id.as_deref(), &format!("Add {}", n.name), |m, id| {
                    let parent = n.parent.clone().map_or_else(|| first_root(m), Ok)?;
                    // without it there's no domain either, and that isn't what was sent
                    let missing = || Wrong { code: Code::MissingReference, message: format!("“{}” is in something that isn't there.", n.name), id: id.clone(), field: "parent".into() };
                    let domain = m.objects.get(&parent).map(|p| p.domain.clone()).or_else(|| m.environments.get(&parent).map(|e| e.id.clone())).ok_or_else(missing)?;
                    let n = n.clone();
                    let b = bring(c, &l, m, &n.technologies, &n.teams)?;
                    let o = Object {
                        id, parent: Some(parent), domain, name: n.name, kind: n.kind, subtype: n.subtype, of: n.of, count: n.count, external: n.external, status: n.status, caption: n.caption, description: n.description, links: n.links, places: n.places,
                        tags: n.tags, technologies: b.all(n.technologies), icon: n.icon.map(|i| b.one(m, i)), teams: n.teams, locked: n.locked, groups: n.groups, group_parent: n.group_parent, external_id: n.external_id,
                        handles: n.handles, labels: n.labels, ..Default::default()
                    };
                    Ok(b.commands.into_iter().chain([Command::Put { record: Record::Object(o.into()) }]).collect())
                })
            }),
        op(Method::PATCH, "/landscapes/{landscape}/objects/{object}", "objects.update", "Changes some fields of an object, moves it, or makes it another kind").like(&["model/objects/update"]).query::<Adapt>().body::<ObjectFields>().gives::<Object>().at()
            .does(|c| {
                let (l, id, mut fields) = (c.id("landscape")?, c.id("object")?, c.fields::<ObjectFields>()?);
                let parent = match fields.remove("parent") {
                    None => None,
                    Some(v) => Some(v.as_str().map(Id::from).ok_or_else(|| Error::Bad("An object is always in something.".into()))?),
                };
                let fits = parent.is_none() && !fields.contains_key("kind");
                let adapt = c.query::<Adapt>()?.adapt == Some(true);
                c.change(&l, "Change an object", |m| {
                    let now = m.objects.get(&id).ok_or(Error::NotFound)?;
                    records::labels_after(&now.labels, &fields)?;
                    let brought = bring_for(c, &l, m, &mut fields)?;
                    let moved = parent.into_iter().map(|parent| Command::Move { object: id.clone(), parent });
                    let patch = (!fields.is_empty()).then(|| Command::Patch { kind: Kind::Object, id: id.clone(), fields });
                    let all: Vec<Command> = brought.into_iter().chain(moved).chain(patch).collect();
                    if fits {
                        return Ok(all);
                    }
                    // what it's on may not fit any more, which the app tells before it does it
                    let p = plan(m, all, c.s.now());
                    if let Some(e) = p.blocked.into_iter().next() {
                        return Err(e.into());
                    }
                    if !adapt && !p.effects.is_empty() {
                        let l: Vec<String> = p.effects.iter().map(effect).collect();
                        return Err(Error::Conflict(format!("More would change with it: {}. Ask with adapt=true to have that.", l.join("; "))));
                    }
                    Ok(p.commands)
                })?;
                let (v, r) = records::after(c, &l, Kind::Object, &id)?;
                Ok(super::Answer::json(v)?.of_revision(r))
            }),
        op(Method::DELETE, "/landscapes/{landscape}/objects/{object}", "objects.delete", "Deletes an object with all that's in it, and its connections").like(&["model/objects/delete"]).at()
            .does(|c| records::delete(c, Kind::Object, "object", "Delete an object")),
        op(Method::GET, "/landscapes/{landscape}/objects/{object}/dependencies", "objects.dependencies", "Lists what an object needs and what needs it").like(&["model/objects/dependencies-list"])
            .query::<WhichDependency>().lists::<Dependency>().at().does(depends),
        // ----------------------------------------------------------- connections
        op(Method::GET, "/landscapes/{landscape}/connections", "connections.list", "Lists connections by name").like(&["model/connections/list"]).query::<WhichConnection>().lists::<Connection>().at()
            .does(|c| {
                let w: WhichConnection = c.query()?;
                records::list(c, |m| Ok(w.find(m)), |x: &Connection| (&x.name, &x.id))
            }),
        op(Method::GET, "/landscapes/{landscape}/connections/{connection}", "connections.get", "Gives a connection").like(&["model/connections/get"]).gives::<Connection>().at()
            .does(|c| records::get(c, Kind::Connection, "connection")),
        op(Method::POST, "/landscapes/{landscape}/connections", "connections.create", "Connects two objects").like(&["model/connections/create"]).body::<NewConnection>().gives::<Connection>().at()
            .does(|c| {
                let n: NewConnection = c.body()?;
                records::labels(&n.labels)?;
                let l = c.id("landscape")?;
                records::create(c, Kind::Connection, n.id.as_deref(), &if n.name.is_empty() { "Add a connection".into() } else { format!("Add {}", n.name) }, |m, id| {
                    let n = n.clone();
                    let b = bring(c, &l, m, &n.technologies, &[])?;
                    let x = Connection {
                        id, name: n.name, from: n.from, to: n.to, via: n.via, direction: n.direction, relation: n.relation, status: n.status, description: n.description, links: n.links, tags: n.tags,
                        technologies: b.all(n.technologies), external_id: n.external_id, handles: n.handles, labels: n.labels, ..Default::default()
                    };
                    Ok(b.commands.into_iter().chain([Command::Put { record: Record::Connection(x.into()) }]).collect())
                })
            }),
        op(Method::PATCH, "/landscapes/{landscape}/connections/{connection}", "connections.update", "Changes some fields of a connection, or what it connects").like(&["model/connections/update"])
            .body::<ConnectionFields>().gives::<Connection>().at().does(change_connection),
        op(Method::DELETE, "/landscapes/{landscape}/connections/{connection}", "connections.delete", "Deletes a connection").like(&["model/connections/delete"]).at()
            .does(|c| records::delete(c, Kind::Connection, "connection", "Delete a connection")),
        op(Method::POST, "/landscapes/{landscape}/connections/{connection}/suggest-description", "connections.suggest", "Has an AI suggest a description. The model stays as it is")
            // it costs whoever runs the server something
            .counts_as(Meter::Export)
            .like(&["model/connections/generate-description"]).body::<SuggestDescription>().gives::<SuggestedDescription>().at().does(suggest),
        // ---------------------------------------------------------------- tables
        op(Method::GET, "/landscapes/{landscape}/objects.csv", "objects.csv", "Gives a table with a row for each object").like(&["model/objects/export/csv"]).counts_as(Meter::Export)
            .query::<TablePart>().gives_file(&["text/csv"]).at().does(|c| table(c, "text/csv", "objects.csv", |m, g, s| objects_csv_at(m, g, s, true, Some(&at_landscape(c))).map(String::into_bytes))),
        op(Method::GET, "/landscapes/{landscape}/connections.csv", "connections.csv", "Gives a table with a row for each connection").like(&["model/connections/export/csv"]).counts_as(Meter::Export)
            .query::<TablePart>().gives_file(&["text/csv"]).at().does(|c| table(c, "text/csv", "connections.csv", |m, g, s| connections_csv(m, g, s, true).map(String::into_bytes))),
        op(Method::GET, "/landscapes/{landscape}/dependencies.json", "objects.dependenciesJson", "Gives what each object needs and what needs it, all at once")
            .like(&["model/objects/export/dependencies-json"]).counts_as(Meter::Export).query::<TablePart>().gives_file(&["application/json"]).at()
            .does(|c| table(c, "application/json", "dependencies.json", |m, g, s| serde_json::to_vec_pretty(&dependencies_json(m, g, s, true)?).ok())),
    ]
}
