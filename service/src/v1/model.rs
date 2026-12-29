//! Domains, objects and connections.

use super::call::by_name;
use super::records::{self, Exists};
use super::{Operation, op};
use crate::error::{Error, Result};
use axum::http::Method;
use excalidraw_rs::architecture::inventory::{Filter, Finder};
use excalidraw_rs::architecture::{Command, Domain, Graph, Id, Kind, Link, Model, Object, ObjectKind, Record, Status};
use schemars::JsonSchema;
use serde::Deserialize;
use std::collections::BTreeMap;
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
    /// Words in its name, caption or description.
    text: Option<String>,
    domain: Option<Id>,
    #[serde(rename = "type")]
    kind: Option<ObjectKind>,
    status: Option<Status>,
    external: Option<bool>,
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
    name: String,
    /// Not `root`, which only comes with a domain.
    #[serde(rename = "kind")]
    kind: ObjectKind,
    /// What it's in: a domain's root, a system, or an app or store. Without it it's in the first domain.
    parent: Option<Id>,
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

/// Lists replace the ones before. Another parent moves it, with all that's in it.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct ObjectFields {
    name: Option<String>,
    parent: Option<Id>,
    external: Option<bool>,
    status: Option<Status>,
    caption: Option<String>,
    description: Option<String>,
    links: Option<Vec<Link>>,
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

fn labelled(labels: &BTreeMap<String, String>, asked: &str) -> bool {
    match asked.split_once(':') {
        Some((k, v)) => labels.get(k).is_some_and(|x| x == v),
        None => labels.contains_key(asked),
    }
}

impl Which {
    fn find(&self, m: &Model) -> Result<Vec<Arc<Object>>> {
        let g = Graph::new(m);
        let f = Filter {
            text: self.text.clone().unwrap_or_default(),
            domain: self.domain.clone(),
            kind: self.kind,
            status: self.status,
            external: self.external,
            ..Default::default()
        };
        let finder = Finder::new(m, &g, &f);
        let has = |l: &[Id], w: &Option<Id>| w.as_ref().is_none_or(|w| l.contains(w));
        Ok(m.objects.values().filter(|o| {
            o.kind != ObjectKind::Root
                && finder.object(o)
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
                records::create(c, Kind::Object, n.id.as_deref(), &format!("Add {}", n.name), |m, id| {
                    let parent = n.parent.clone().map_or_else(|| first_root(m), Ok)?;
                    let domain = m.objects.get(&parent).map(|p| p.domain.clone()).unwrap_or_default();
                    let n = n.clone();
                    let o = Object {
                        id, parent: Some(parent), domain, name: n.name, kind: n.kind, external: n.external, status: n.status, caption: n.caption, description: n.description, links: n.links,
                        tags: n.tags, technologies: n.technologies, icon: n.icon, teams: n.teams, locked: n.locked, groups: n.groups, group_parent: n.group_parent, external_id: n.external_id,
                        handles: n.handles, labels: n.labels, ..Default::default()
                    };
                    Ok(vec![Command::Put { record: Record::Object(o.into()) }])
                })
            }),
        op(Method::PATCH, "/landscapes/{landscape}/objects/{object}", "objects.update", "Changes some fields of an object, or moves it").like(&["model/objects/update"]).body::<ObjectFields>().gives::<Object>().at()
            .does(|c| {
                let (l, id, mut fields) = (c.id("landscape")?, c.id("object")?, c.fields::<ObjectFields>()?);
                let parent = match fields.remove("parent") {
                    None => None,
                    Some(v) => Some(v.as_str().map(Id::from).ok_or_else(|| Error::Bad("An object is always in something.".into()))?),
                };
                c.change(&l, "Change an object", |m| {
                    records::found(m, Kind::Object, &id)?;
                    let moved = parent.into_iter().map(|parent| Command::Move { object: id.clone(), parent });
                    let patch = (!fields.is_empty()).then(|| Command::Patch { kind: Kind::Object, id: id.clone(), fields });
                    Ok(moved.chain(patch).collect())
                })?;
                let (v, r) = records::after(c, &l, Kind::Object, &id)?;
                Ok(super::Answer::json(v)?.of_revision(r))
            }),
        op(Method::DELETE, "/landscapes/{landscape}/objects/{object}", "objects.delete", "Deletes an object with all that's in it, and its connections").like(&["model/objects/delete"]).at()
            .does(|c| records::delete(c, Kind::Object, "object", "Delete an object")),
    ]
}
