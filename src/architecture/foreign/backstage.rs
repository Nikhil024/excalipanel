//! Backstage's catalogue: systems, components, resources, APIs and groups, as YAML or as the JSON that its API gives.
//!
//! What a file refers to at an address is never fetched. Other files of the same folder are read if a `Location` names them.

use super::super::c4_mermaid::{Rel, Thing};
use super::super::hand::{Shelf, beside};
use super::super::import::parse_as;
use super::super::{ObjectKind, Relation, Status, Subtype, plain_name};
use super::{MOST_FILES, MOST_IN_ALL, Making};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};

/// An API, with what it's by. It becomes connections for now, and could be a contract at what provides it.
struct Api {
    name: String,
    /// `openapi`, `asyncapi`, `graphql`, `grpc` and the like.
    kind: String,
    providers: Vec<String>,
}

struct Entity {
    kind: String,
    id: String,
    v: Value,
    file: String,
    line: usize,
}

/// `[kind:][namespace/]name`, written the same way each time.
fn refer(s: &str, kind: &str, space: &str) -> String {
    let s = s.trim().to_lowercase();
    let (k, rest) = s.split_once(':').unwrap_or((kind, &s));
    let (n, name) = rest.split_once('/').unwrap_or((space, rest));
    format!("{k}:{n}/{name}")
}

fn text<'a>(v: &'a Value, way: &[&str]) -> &'a str {
    way.iter().try_fold(v, |v, k| v.get(k)).and_then(Value::as_str).unwrap_or_default().trim()
}

fn list(v: &Value, way: &[&str]) -> Vec<String> {
    let l = way.iter().try_fold(v, |v, k| v.get(k)).and_then(Value::as_array);
    l.into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect()
}

/// The words for how an API is asked.
fn technology(kind: &str) -> &'static str {
    match kind {
        "openapi" => "REST",
        "graphql" => "GraphQL",
        "grpc" => "gRPC",
        "asyncapi" => "AsyncAPI",
        "soap" | "wsdl" => "SOAP",
        _ => "",
    }
}

fn gathered(m: &mut Making, main: &str, shelf: &dyn Shelf) -> Vec<Entity> {
    let mut out: Vec<Entity> = vec![];
    // a folder with a file of it in each project has no list of these
    let mut next: Vec<String> = shelf.names().into_iter().filter(|n| n.ends_with("catalog-info.yaml") || n.ends_with("catalog-info.yml")).collect();
    next.sort_by(|a, b| b.cmp(a));
    next.push(main.into());
    let (mut seen, mut size) = (HashSet::new(), 0);
    while let Some(path) = next.pop() {
        if !seen.insert(path.clone()) {
            continue;
        }
        let text_of = match shelf.text(&path) {
            Ok(t) => t,
            Err(e) => {
                m.note(&path, 1, format!("“{path}” can't be read: {e}."));
                continue;
            }
        };
        size += text_of.len();
        if size > MOST_IN_ALL || seen.len() > MOST_FILES {
            m.wrong(&path, 1, "There's too much of it.");
            break;
        }
        let (v, lines) = match parse_as(&text_of, false, true) {
            Ok(v) => v,
            Err(e) => {
                m.wrong(&path, e.line.unwrap_or(1), e.message);
                continue;
            }
        };
        let docs: Vec<(Value, usize)> = v.as_array().into_iter().flatten().enumerate().flat_map(|(i, d)| {
            let line = lines.of(&format!("[{i}]")).unwrap_or(1);
            // what the API gives has them in a list
            match d.get("items").and_then(Value::as_array) {
                Some(l) => l.iter().map(|d| (d.get("entity").unwrap_or(d).clone(), line)).collect::<Vec<_>>(),
                None => vec![(d.get("entity").unwrap_or(d).clone(), line)],
            }
        }).collect();
        for (d, line) in docs {
            if d.is_null() {
                continue;
            }
            let kind = text(&d, &["kind"]).to_lowercase();
            let name = text(&d, &["metadata", "name"]);
            if !text(&d, &["apiVersion"]).contains("backstage.io/") {
                m.note(&path, line, format!("Something of the kind “{kind}” isn't of Backstage, so it isn't read."));
                continue;
            }
            if name.is_empty() {
                m.wrong(&path, line, "It has no `metadata.name`.");
                continue;
            }
            if kind == "location" {
                for t in list(&d, &["spec", "targets"]).into_iter().chain((!text(&d, &["spec", "target"]).is_empty()).then(|| text(&d, &["spec", "target"]).to_string())) {
                    match beside(&path, &t) {
                        Some(p) if shelf.text(&p).is_ok() => next.push(p),
                        _ => m.note(&path, line, format!("“{t}” isn't read, as addresses are never fetched and other files have to be given along.")),
                    }
                }
                continue;
            }
            let space = text(&d, &["metadata", "namespace"]);
            let id = refer(name, &kind, if space.is_empty() { "default" } else { space });
            out.push(Entity { kind, id, v: d, file: path.clone(), line });
        }
    }
    out
}

/// What kind of a store a resource is, by its type.
fn stored(kind: &str) -> Option<Option<Subtype>> {
    super::store_word(kind).or_else(|| match kind {
        k if k.contains("s3") || k.contains("disk") || k.contains("volume") => Some(Some(Subtype::FileStorage)),
        k if k.contains("sql") || k.contains("dynamo") || k.contains("table") => Some(Some(Subtype::Database)),
        k if k.contains("search") || k.contains("elastic") => Some(Some(Subtype::Search)),
        k if k.contains("kafka") => Some(Some(Subtype::Topic)),
        k if k.contains("redis") => Some(Some(Subtype::Cache)),
        _ => None,
    })
}

/// The system that all are in that say none.
const NOWHERE: &str = "without a system";

pub fn read(m: &mut Making, main: &str, shelf: &dyn Shelf) {
    let all = gathered(m, main, shelf);
    let kinds: HashMap<&str, &str> = all.iter().map(|e| (e.id.as_str(), e.kind.as_str())).collect();
    let mut twice = HashSet::new();
    let mut apis: BTreeMap<String, Api> = BTreeMap::new();
    let teams: HashMap<String, String> = all.iter().filter(|e| e.kind == "group").map(|e| (e.id.clone(), title(e))).collect();
    let domains: HashMap<String, (String, String)> = all.iter().filter(|e| e.kind == "domain").map(|e| (e.id.clone(), (title(e), text(&e.v, &["metadata", "description"]).to_string()))).collect();
    let mut nowhere = None;
    // systems first, as all else can be in one
    for pass in 0..3 {
        for e in &all {
            let space = e.id.split_once(':').and_then(|x| x.1.split_once('/')).map_or("default", |x| x.0);
            let step = match e.kind.as_str() {
                "system" => 0,
                "component" if !text(&e.v, &["spec", "subcomponentOf"]).is_empty() => 2,
                "component" | "resource" => 1,
                "api" | "group" | "domain" => {
                    if pass == 0 && e.kind == "api" {
                        apis.insert(e.id.clone(), Api { name: title(e), kind: text(&e.v, &["spec", "type"]).to_lowercase(), providers: vec![] });
                    }
                    continue;
                }
                "user" => {
                    if pass == 0 {
                        m.note(&e.file, e.line, "People of teams aren't taken over. Who's in a team is up to the server.");
                    }
                    continue;
                }
                k => {
                    if pass == 0 {
                        m.note(&e.file, e.line, format!("“{}” is of the kind “{k}”, which has no place here.", title(e)));
                    }
                    continue;
                }
            };
            if step != pass {
                continue;
            }
            if !twice.insert(e.id.as_str()) {
                m.wrong(&e.file, e.line, format!("“{}” is there twice.", e.id));
                continue;
            }
            let said = text(&e.v, &["spec", "type"]).to_lowercase();
            let life = text(&e.v, &["spec", "lifecycle"]).to_lowercase();
            let mut t = Thing { name: title(e), text: text(&e.v, &["metadata", "description"]).split_whitespace().collect::<Vec<_>>().join(" "), tags: list(&e.v, &["metadata", "tags"]), line: e.line, file: e.file.clone(), ..Default::default() };
            match life.as_str() {
                "deprecated" => t.status = Some(Status::Deprecated),
                "" | "production" => {}
                l => t.tags.push(l.into()),
            }
            let owner = text(&e.v, &["spec", "owner"]);
            if !owner.is_empty() {
                let id = refer(owner, "group", space);
                if id.starts_with("user:") {
                    m.note(&e.file, e.line, format!("“{}” is owned by one person, and owners are teams here.", t.name));
                } else {
                    t.teams.push(teams.get(&id).cloned().unwrap_or_else(|| super::super::code::name_from(id.rsplit('/').next().unwrap_or_default())));
                }
            }
            for (k, name) in [("backstage.io/source-location", "Code"), ("backstage.io/view-url", "Page")] {
                let u = e.v.pointer(&format!("/metadata/annotations/{}", k.replace('/', "~1"))).and_then(Value::as_str).unwrap_or_default();
                let u = u.strip_prefix("url:").unwrap_or(u).trim();
                if u.starts_with("https://") || u.starts_with("http://") {
                    t.links.push((name.into(), u.into()));
                }
            }
            if let Some(s) = e.v.pointer("/metadata/annotations/github.com~1project-slug").and_then(Value::as_str).filter(|s| s.matches('/').count() == 1 && !t.links.iter().any(|l| l.1.contains(*s))) {
                t.links.push(("Repository".into(), format!("https://github.com/{s}")));
            }
            for l in e.v.pointer("/metadata/links").and_then(Value::as_array).into_iter().flatten() {
                let u = text(l, &["url"]);
                if u.starts_with("https://") || u.starts_with("http://") {
                    t.links.push((text(l, &["title"]).into(), u.into()));
                }
            }
            if e.kind == "system" {
                t.kind = ObjectKind::System;
                let d = text(&e.v, &["spec", "domain"]);
                if !d.is_empty() {
                    let (name, about) = domains.get(&refer(d, "domain", space)).cloned().unwrap_or_else(|| (super::super::code::name_from(d.rsplit(['/', ':']).next().unwrap_or(d)), String::new()));
                    t.domain = Some(format!("domain {}", plain_name(&name)));
                    m.domains.insert(name, about);
                }
                m.put(&e.id, t);
                continue;
            }
            let within = text(&e.v, &["spec", "subcomponentOf"]);
            let up = if within.is_empty() { None } else { Some(refer(within, "component", space)).filter(|u| m.things.get(u).is_some_and(|t| t.kind == ObjectKind::App)) };
            if let Some(u) = up {
                (t.kind, t.parent) = (ObjectKind::Component, Some(u));
                m.put(&e.id, t);
                continue;
            }
            let s = text(&e.v, &["spec", "system"]);
            let system = (!s.is_empty()).then(|| refer(s, "system", space));
            let known = system.clone().filter(|s| m.things.contains_key(s));
            let system = known.unwrap_or_else(|| {
                match system {
                    // it's named and has no file of its own here
                    Some(s) => {
                        let name = super::super::code::name_from(s.rsplit('/').next().unwrap_or_default());
                        m.note(&e.file, e.line, format!("The system “{name}” isn't in the files, so it only has its name."));
                        m.put(&s, Thing { name, kind: ObjectKind::System, line: e.line, file: e.file.clone(), ..Default::default() });
                        s
                    }
                    None => {
                        nowhere.get_or_insert_with(|| {
                            m.note(&e.file, e.line, "What says no system is in one that's called “Without a system”. Move it to where it belongs.");
                            m.put(NOWHERE, Thing { name: "Without a system".into(), kind: ObjectKind::System, line: e.line, file: e.file.clone(), ..Default::default() });
                        });
                        NOWHERE.into()
                    }
                }
            });
            t.parent = Some(system);
            (t.kind, t.subtype) = if e.kind == "resource" {
                match stored(&said) {
                    Some(s) => (ObjectKind::Store, s),
                    None => {
                        m.note(&e.file, e.line, format!("“{}” is a resource of the type “{said}”, which is an app here. Change that if it's something else.", t.name));
                        (ObjectKind::App, None)
                    }
                }
            } else {
                (ObjectKind::App, match said.as_str() {
                    "website" | "web" | "frontend" => Some(Subtype::WebApp),
                    "service" | "backend" => Some(Subtype::Service),
                    "job" | "worker" | "cronjob" => Some(Subtype::Job),
                    "cli" => Some(Subtype::CommandLine),
                    "mobile" | "app" => Some(Subtype::MobileApp),
                    _ => None,
                })
            };
            if said == "library" {
                t.tags.push(said);
            }
            m.put(&e.id, t);
        }
    }
    // some without a domain are in one of their own, once others say theirs
    if !m.domains.is_empty() {
        let left: Vec<String> = m.things.iter().filter(|(_, t)| t.kind == ObjectKind::System && t.domain.is_none()).map(|t| t.0.clone()).collect();
        if !left.is_empty() {
            m.domains.insert("Other systems".into(), String::new());
            left.iter().for_each(|i| if let Some(t) = m.things.get_mut(i) { t.domain = Some("domain other systems".into()) });
        }
    }
    connections(m, &all, &kinds, apis);
}

fn title(e: &Entity) -> String {
    let t = text(&e.v, &["metadata", "title"]);
    let t = if t.is_empty() && e.kind == "group" { text(&e.v, &["spec", "profile", "displayName"]) } else { t };
    if t.is_empty() { super::super::code::name_from(text(&e.v, &["metadata", "name"])) } else { t.split_whitespace().collect::<Vec<_>>().join(" ") }
}

fn connections(m: &mut Making, all: &[Entity], kinds: &HashMap<&str, &str>, mut apis: BTreeMap<String, Api>) {
    let space = |e: &Entity| e.id.split_once(':').and_then(|x| x.1.split_once('/')).map_or("default".to_string(), |x| x.0.to_string());
    for e in all.iter().filter(|e| m.things.contains_key(&e.id)) {
        for a in list(&e.v, &["spec", "providesApis"]) {
            let id = refer(&a, "api", &space(e));
            apis.entry(id.clone()).or_insert_with(|| Api { name: super::super::code::name_from(id.rsplit('/').next().unwrap_or_default()), kind: String::new(), providers: vec![] }).providers.push(e.id.clone());
        }
    }
    let mut count = HashMap::new();
    let mut seen: HashSet<(String, String, String)> = HashSet::new();
    for e in all.iter().filter(|e| kinds.contains_key(e.id.as_str())) {
        // so many can provide and use the same that it's more than anybody can have
        if m.full {
            break;
        }
        let mut join = |m: &mut Making, from: &str, to: &str, name: String, technology: &str, relation: Option<Relation>| {
            if !m.full && from != to && seen.insert((from.into(), to.into(), name.clone())) {
                m.join(Some(format!("{from} -> {to}{}{name}", if name.is_empty() { "" } else { ": " })), Rel { from: from.into(), to: to.into(), name, technology: technology.into(), relation, line: e.line, file: e.file.clone(), ..Default::default() }, &mut count);
            }
        };
        if !m.things.contains_key(&e.id) {
            continue;
        }
        for (k, along) in [("dependsOn", true), ("dependencyOf", false)] {
            for d in list(&e.v, &["spec", k]) {
                let other = refer(&d, "component", &space(e));
                if m.things.contains_key(&other) {
                    let (a, b) = if along { (e.id.as_str(), other.as_str()) } else { (other.as_str(), e.id.as_str()) };
                    join(m, a, b, String::new(), "", Some(Relation::DependsOn));
                } else {
                    m.note(&e.file, e.line, format!("“{d}”, which “{}” depends on, isn't in the files.", title(e)));
                }
            }
        }
        for a in list(&e.v, &["spec", "consumesApis"]) {
            let id = refer(&a, "api", &space(e));
            match apis.get(&id).filter(|x| !x.providers.is_empty()) {
                Some(x) => {
                    for p in x.providers.clone() {
                        join(m, &e.id, &p, x.name.clone(), technology(&x.kind), None);
                    }
                }
                None => m.note(&e.file, e.line, format!("Nobody in the files provides the API “{a}” that “{}” uses.", title(e))),
            }
        }
    }
    let unused = apis.values().filter(|a| !a.providers.is_empty()).count();
    if unused > 0
        && let Some(e) = all.iter().find(|e| e.kind == "api")
    {
        m.note(&e.file, e.line, format!("What {unused} APIs look like isn't taken over, only who uses whose. Their definitions stay where they are."));
    }
}
