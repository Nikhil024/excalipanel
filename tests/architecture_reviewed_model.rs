//! What a review of C4, motion and what the model tells found. Those that fail are of defects that are still open.

#[path = "support/random.rs"]
mod random;
#[path = "support/scale.rs"]
#[allow(dead_code)]
mod scale;
mod support;

use excalidraw_rs::architecture::shared::{self, Deed, Delta, Refusal, joined};
use excalidraw_rs::architecture::*;
use excalidraw_rs::model::Files;
use egui_kittest::kittest::NodeT;
use random::{Dice, anything};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use support::{H, Page, Queryable, folder, start_in};

fn put(kind: &str, v: Value) -> Command {
    Command::Put { record: serde_json::from_value(json!({ kind: v })).unwrap() }
}

fn patch(kind: Kind, id: &str, v: Value) -> Command {
    Command::Patch { kind, id: id.into(), fields: v.as_object().unwrap().clone() }
}

fn delete(kind: Kind, id: &str) -> Command {
    Command::Delete { kind, id: id.into() }
}

fn counter(name: String) -> impl FnMut() -> Id {
    let mut n = 0;
    move || {
        n += 1;
        format!("{name}{n}")
    }
}

/// How many times something random is tried. More of them can be asked for.
fn rounds(usual: u64) -> u64 {
    std::env::var("REVIEW_ROUNDS").ok().and_then(|n| n.parse().ok()).unwrap_or(usual)
}

fn from_seed() -> u64 {
    std::env::var("REVIEW_FROM").ok().and_then(|n| n.parse().ok()).unwrap_or(0)
}

fn dice(seed: u64) -> Dice {
    Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
}

/// Two domains; a shop with a website, an API and a database that run in Live and in Staging, and some of all else there is.
fn shop() -> Session {
    let mut s = Session::new(Project::empty("Acme", "Commerce"));
    let root = s.model().domains.values().next().unwrap().clone();
    let land = s.model().landscape.id.clone();
    let o = |id: &str, name: &str, kind: &str, parent: &str, domain: &str| put("object", json!({ "id": id, "name": name, "kind": kind, "parent": parent, "domain": domain }));
    let on = |id: &str, of: &str, node: &str, place: &str| put("object", json!({ "id": id, "name": "", "kind": "instance", "of": of, "parent": node, "domain": place }));
    let line = |id: &str, name: &str, a: &str, b: &str| put("connection", json!({ "id": id, "name": name, "from": a, "to": b }));
    let r = root.root.as_str();
    let all = vec![
        put("domain", json!({ "id": "ware", "name": "Warehouse", "root": "ware-root", "order": 1.0 })),
        put("object", json!({ "id": "ware-root", "name": "Warehouse", "kind": "root", "domain": "ware" })),
        o("ann", "Ann", "actor", r, &root.id), o("shop", "Shop", "system", r, &root.id), o("stock", "Stock", "system", "ware-root", "ware"),
        o("site", "Website", "app", "shop", &root.id), o("api", "API", "app", "shop", &root.id), o("db", "Orders", "store", "shop", &root.id), o("cart", "Cart", "component", "api", &root.id),
        o("price", "Price", "component", "api", &root.id), o("sum", "Sum", "code", "cart", &root.id), o("tax", "Tax", "code", "site", &root.id), o("desk", "Desk", "app", "stock", "ware"),
        o("core", "Core", "group", r, &root.id),
        put("team", json!({ "id": "t1", "name": "Orders" })), put("team", json!({ "id": "t2", "name": "Goods" })),
        put("tag-group", json!({ "id": "tg", "name": "Kinds" })), put("tag", json!({ "id": "tag1", "name": "Old", "group": "tg" })), put("tag", json!({ "id": "tag2", "name": "New", "group": "tg" })),
        put("technology", json!({ "id": "pg", "name": "PostgreSQL", "icon": "postgresql", "area": "data", "verdict": { "ring": "adopt", "reason": "Known" } })),
        put("technology", json!({ "id": "k8s", "name": "Kubernetes", "icon": "kubernetes" })),
        patch(Kind::Object, "db", json!({ "technologies": ["pg"], "icon": "pg", "subtype": "database", "teams": ["t1"] })), patch(Kind::Object, "shop", json!({ "groups": ["core"], "tags": ["tag1"] })),
        line("asks", "Asks", "ann", "shop"), line("tells", "Tells", "shop", "stock"), line("calls", "Calls", "site", "api"), line("keeps", "Reads and writes", "api", "db"), line("adds", "Adds", "cart", "price"),
        line("books", "Books", "api", "desk"), patch(Kind::Connection, "keeps", json!({ "relation": "reads-and-writes" })),
        put("environment", json!({ "id": "live", "name": "Live", "color": "#2f9e44" })), put("environment", json!({ "id": "staging", "name": "Staging", "order": 1.0 })),
        o("cloud", "Cloud", "node", "live", "live"), o("blue", "Blue", "node", "cloud", "live"), o("green", "Green", "node", "cloud", "live"), o("door", "Door", "infrastructure", "cloud", "live"),
        o("box", "Test box", "node", "staging", "staging"), patch(Kind::Object, "blue", json!({ "count": 3, "subtype": "cluster", "technologies": ["k8s"] })),
        on("site-1", "site", "blue", "live"), on("api-1", "api", "blue", "live"), on("site-2", "site", "green", "live"), on("api-2", "api", "green", "live"), on("db-1", "db", "cloud", "live"),
        on("desk-1", "desk", "cloud", "live"), on("site-t", "site", "box", "staging"),
        line("in-1", "Lets in", "door", "site-1"),
        put("diagram-group", json!({ "id": "maps", "name": "Maps", "scope": land })),
        put("diagram", json!({ "id": "all", "name": "All", "level": "landscape", "scope": land, "group": "maps", "key": { "x": 10.0, "y": 900.0 } })),
        put("diagram", json!({ "id": "context", "name": "Context", "level": "context", "scope": r })),
        put("diagram", json!({ "id": "apps", "name": "Apps", "level": "app", "scope": "shop", "order": 1.0 })),
        put("diagram", json!({ "id": "parts", "name": "Parts", "level": "component", "scope": "api" })),
        put("diagram", json!({ "id": "code", "name": "Code", "level": "code", "scope": "cart" })),
        put("diagram", json!({ "id": "where", "name": "Where", "level": "deployment", "scope": "shop", "environment": "live" })),
        put("diagram", json!({ "id": "test", "name": "Test", "level": "deployment", "scope": r, "environment": "staging" })),
        put("decision", json!({ "id": "adr", "number": 1, "title": "Take PostgreSQL", "objects": ["db"], "diagrams": ["apps"] })),
        put("contract", json!({ "id": "con", "name": "Orders API", "kind": "openapi", "version": "1", "text": "openapi: 3.0.0\npaths:\n  /orders:\n    get: {responses: {'200': {description: All}}}\n", "providers": ["api"], "consumers": ["site", "desk"], "servers": [{ "url": "https://api.example.com", "description": "Live" }] })),
        put("channel", json!({ "id": "chan", "name": "Orders placed", "broker": "kafka", "topic": "orders", "format": "json-schema", "schema": "{\"type\":\"object\",\"properties\":{\"id\":{\"type\":\"string\"}}}", "object": "db", "producers": ["api"], "consumers": ["desk"] })),
        put("document", json!({ "id": "doc", "title": "How orders work", "text": "The [API](record:object/api) keeps them, see [why](record:decision/adr) and [what](record:contract/con).", "tags": ["tag1"], "objects": ["api", "db"], "diagrams": ["apps"], "decisions": ["adr"], "attachments": { "file1": { "name": "a.txt", "size": 5 } } })),
        patch(Kind::Landscape, &land, json!({ "checks": { "limits": { "single-point": 3 }, "notes": { "alone:tax": { "team": "t1", "about": ["tax"], "left": { "reason": "So be it", "time": 5 } } } } })),
    ];
    s.run("Prepare", None, all).unwrap();
    for d in ["all", "context", "apps", "parts", "code", "where", "test"] {
        let c = filled(s.model(), &s.model().diagrams[d], &mut counter(format!("{d}-")));
        s.run("Fill", None, c).unwrap();
    }
    let steps = json!([{ "id": "s1", "kind": "message", "title": "Asks", "connection": "calls", "from": "site", "to": "api" }, { "id": "s2", "kind": "alternate", "paths": [{ "id": "p1", "name": "Yes", "steps": [{ "id": "s3", "kind": "process", "object": "db" }] }, { "id": "p2", "name": "No", "steps": [] }] }]);
    s.run("Tell", None, vec![put("flow", json!({ "id": "buy", "name": "Buy", "diagram": "apps", "steps": steps }))]).unwrap();
    s
}

const NAMES: [&str; 12] = ["", " ", "A", "Shop", "shop ", "API", "Ünïcode \u{1F980} name", "\u{5d0}\u{5d1}\u{5d2} \u{202e}x", "a:b\"c\" (d) %{e}", "Live", "Orders database", "x 2"];

/// Texts of contracts, some of which can't be read.
const SOURCES: [&str; 6] = [
    "", "openapi: 3.0.0\npaths:\n  /a:\n    get: {parameters: [{name: q, in: query, schema: {$ref: '#/components/schemas/A'}}]}\ncomponents: {schemas: {A: {allOf: [{$ref: '#/components/schemas/A'}]}}}\n",
    "syntax = \"proto3\"; message A { A a = 1; } service S { rpc Go (A) returns (A); }", "type Query { a(b: B): [A!]! } type A { a: A } input B { b: B }", "{\"tools\":[{\"name\":\"x\",\"inputSchema\":{\"type\":\"object\"}}]}", "{ [ \" \u{202e}",
];

/// Things that somebody could do, by what the app itself has for it. With `sure`, the model must take them.
fn deed(m: &Model, d: &mut Dice, mark: &str) -> Option<(&'static str, bool, Vec<Command>)> {
    let n = d.roll(100_000);
    let name = NAMES[d.roll(NAMES.len())].split_whitespace().collect::<Vec<_>>().join(" ");
    let name = name.as_str();
    let id = format!("{mark}-n");
    let mut new_id = counter(format!("{mark}-"));
    let object = |d: &mut Dice| d.any(&m.objects).filter(|o| o.kind != ObjectKind::Root).cloned();
    let of_kind = |d: &mut Dice, f: &dyn Fn(ObjectKind) -> bool| {
        let all: Vec<&Arc<Object>> = m.objects.values().filter(|o| f(o.kind)).collect();
        (!all.is_empty()).then(|| all[d.roll(all.len())].clone())
    };
    let place = |d: &mut Dice| -> Option<(Id, Id)> {
        if d.roll(3) == 0 {
            return d.any(&m.environments).map(|e| (e.id.clone(), e.id.clone()));
        }
        of_kind(d, &|k| k == ObjectKind::Node).map(|n| (n.id.clone(), n.domain.clone()))
    };
    let planned = |p: Plan| p.blocked.is_empty().then_some(p.commands);
    let kinds = ["actor", "system", "app", "store", "component", "code", "group", "node", "infrastructure", "instance"];
    let subtypes = Subtype::ALL;
    Some(match d.roll(57) {
        0 => ("environment", false, vec![put("environment", json!({ "id": id, "name": format!("{name}{}", n % 5), "order": (n % 7) as f64 - 3.0, "color": "#2f9e44" }))]),
        1 | 2 => {
            let (p, e) = place(d)?;
            let kind = if n.is_multiple_of(3) { "infrastructure" } else { "node" };
            ("node", false, vec![put("object", json!({ "id": id, "name": format!("{name}{}", n % 9), "kind": kind, "parent": p, "domain": e }))])
        }
        3 | 4 => {
            let (what, node) = (of_kind(d, &|k| k.runs())?, of_kind(d, &|k| k == ObjectKind::Node)?);
            ("instance", true, vec![Command::Put { record: Record::Object(Arc::new(instance_of(m, &what.id, &node.id, id)?)) }])
        }
        5 => ("no environment", false, vec![delete(Kind::Environment, &d.any(&m.environments)?.id)]),
        6 | 7 => {
            let o = of_kind(d, &|k| k.is_deployed())?;
            ("node moves", false, planned(relocate(m, &o.id, &place(d)?.0, 1))?)
        }
        8 => ("moves", true, planned(relocate(m, &object(d)?.id, &d.any(&m.objects)?.id.clone(), 1))?),
        9 | 10 => {
            let kind: ObjectKind = serde_json::from_value(json!(kinds[d.roll(kinds.len())])).unwrap();
            let parent = if n.is_multiple_of(2) { Some(d.any(&m.objects)?.id.clone()) } else { None };
            ("another kind", true, planned(convert(m, &object(d)?.id, kind, parent.as_deref(), 1))?)
        }
        11 => ("connection", false, vec![put("connection", json!({ "id": id, "name": name, "from": object(d)?.id, "to": object(d)?.id, "via": if n.is_multiple_of(4) { Some(object(d)?.id.clone()) } else { None }, "relation": Relation::ALL[n % Relation::ALL.len()].id() }))]),
        12 => {
            let r = [json!(null), json!("calls"), json!("publishes-to"), json!("extends")][n % 4].clone();
            ("relation", true, vec![patch(Kind::Connection, &d.any(&m.connections)?.id, json!({ "relation": r, "direction": (["none", "both", "outgoing"][n % 3]), "status": (["live", "removed", "future", "deprecated"][n % 4]) }))])
        }
        13 => ("type", false, vec![patch(Kind::Object, &object(d)?.id, json!({ "subtype": if n.is_multiple_of(5) { json!(null) } else { json!(subtypes[n % subtypes.len()]) } }))]),
        14 => ("count", false, vec![patch(Kind::Object, &of_kind(d, &|k| k.is_deployed())?.id, json!({ "count": ([json!(null), json!(0), json!(1), json!(4_294_967_295u32)][n % 4].clone()) }))]),
        15 => ("of", false, vec![patch(Kind::Object, &of_kind(d, &|k| k == ObjectKind::Instance)?.id, json!({ "of": object(d)?.id }))]),
        16 => ("name", false, vec![patch(Kind::Object, &object(d)?.id, json!({ "name": name }))]),
        17 => ("words", true, vec![patch(Kind::Landscape, &m.landscape.id, json!({ "words": (["app", "c4"][n % 2]) }))]),
        18 | 19 => {
            let level = ["landscape", "context", "app", "component", "code", "deployment"][d.roll(6)];
            let scope = if level == "landscape" { m.landscape.id.clone() } else { d.any(&m.objects)?.id.clone() };
            let environment = if level == "deployment" { d.any(&m.environments).map(|e| e.id.clone()) } else { None };
            ("diagram", false, vec![put("diagram", json!({ "id": id, "name": format!("D{n}"), "level": level, "scope": scope, "environment": environment, "order": n as f64 }))])
        }
        20..=22 => {
            let x = d.any(&m.diagrams)?;
            let c = match n % 3 {
                0 | 1 => filled(m, x, &mut new_id),
                _ => arranged(m, x).into_iter().collect(),
            };
            ("filled", true, c)
        }
        23 => ("joined up", true, joined_up(m, d.any(&m.diagrams)?, &mut new_id)),
        24 if m.objects.len() < 90 => {
            let e = d.any(&m.environments)?;
            ("environment copied", false, copied_environment(m, &e.id, &format!("Copy {n}"), &mut new_id)?.1)
        }
        25 | 26 if m.objects.len() < 90 => {
            let all: Vec<Id> = (0..1 + n % 5).filter_map(|_| object(d)).map(|o| o.id.clone()).collect::<BTreeSet<_>>().into_iter().collect();
            ("clones", true, clones(m, &all, &m.connections.keys().cloned().collect::<Vec<_>>(), &mut new_id).0)
        }
        27 if m.objects.len() < 90 => ("duplicate", true, inventory::duplicate(m, &Graph::new(m), &[object(d)?.id.clone()], &mut new_id).ok()?.0),
        28 => ("diagram copied", true, vec![Command::Put { record: Record::Diagram(Arc::new(copy_of(m, d.any(&m.diagrams)?, &mut new_id))) }]),
        29 if m.objects.len() < 60 && n.is_multiple_of(5) => ("all of it again", true, copied_into(m, m, &mut new_id).0),
        30 => ("diagram moves", true, planned(move_diagram(m, &d.any(&m.diagrams)?.id.clone(), &d.any(&m.objects)?.id.clone(), 1))?),
        31 => ("retarget", true, planned(retarget(m, &d.any(&m.connections)?.id.clone(), &object(d)?.id, &object(d)?.id, 1))?),
        32 | 33 => {
            let x = d.any(&m.diagrams)?;
            let p = d.any(&x.placements)?;
            if p.inside.as_ref().is_some_and(|i| i.open) { ("closed", true, close(m, x, &p.id)) } else if can_open(m, x, p) { ("opened", !m.is_within(&x.scope, &p.object), open(m, x, &p.id, &mut new_id)) } else { return None }
        }
        34 => {
            let key = format!("alone:{}", object(d)?.id);
            let v = [json!(null), json!({ "team": d.any(&m.teams).map(|t| t.id.clone()), "about": [object(d)?.id] }), json!({ "left": { "reason": name, "time": n } })][n % 3].clone();
            ("checks", true, vec![patch(Kind::Landscape, &m.landscape.id, json!({ "checks": { "notes": { key: v }, "limits": { "ring": n % 3, "many-in": n % 300 } } }))])
        }
        35 => ("verdict", true, vec![patch(Kind::Technology, &d.any(&m.technologies)?.id, json!({ "verdict": ([json!(null), json!({ "ring": "hold", "reason": name })][n % 2].clone()), "area": ([json!(null), json!("languages")][n % 2].clone()) }))]),
        36 => ("key", true, vec![patch(Kind::Diagram, &d.any(&m.diagrams)?.id, json!({ "key": ([json!(null), json!({ "x": n, "y": -5 })][n % 2].clone()) }))]),
        37 => ("goes", false, vec![delete([Kind::Technology, Kind::Team, Kind::TagGroup, Kind::DiagramGroup, Kind::Flow, Kind::Domain][n % 6], match n % 6 { 0 => &d.any(&m.technologies)?.id, 1 => &d.any(&m.teams)?.id, 2 => &d.any(&m.tag_groups)?.id, 3 => &d.any(&m.diagram_groups)?.id, 4 => &d.any(&m.flows)?.id, _ => &d.any(&m.domains)?.id })]),
        38 => ("belongs", false, vec![patch(Kind::Object, &object(d)?.id, json!({ "teams": [d.any(&m.teams)?.id], "technologies": [d.any(&m.technologies)?.id], "external": n.is_multiple_of(2) }))]),
        40 => ("contract", true, vec![put("contract", json!({ "id": id, "name": format!("{name}c"), "kind": ContractKind::ALL[n % 5], "text": SOURCES[n % SOURCES.len()], "providers": [object(d)?.id] }))]),
        41 => ("channel", true, vec![put("channel", json!({ "id": id, "name": format!("{name}c"), "broker": Broker::ALL[n % Broker::ALL.len()], "topic": name, "producers": [object(d)?.id], "consumers": [object(d)?.id] }))]),
        42 => {
            let o = object(d)?;
            ("document", true, vec![put("document", json!({ "id": id, "title": format!("{name}d"), "text": format!("{name} {} and {}", mentions::written(&o.name, Kind::Object, &o.id), mentions::written("it", Kind::Diagram, &d.any(&m.diagrams)?.id)), "objects": [o.id], "diagrams": [d.any(&m.diagrams)?.id] }))])
        }
        43 | 44 => {
            let (c, a, b) = (d.any(&m.contracts)?, object(d)?.id.clone(), object(d)?.id.clone());
            let v = [json!({ "text": SOURCES[n / 7 % SOURCES.len()] }), json!({ "consumers": if a == b { vec![a.clone()] } else { vec![a.clone(), b] } }), json!({ "providers": [], "version": name }), json!({ "description": mentions::written(name, Kind::Object, &a) })][n % 4].clone();
            ("contract is", true, vec![patch(Kind::Contract, &c.id, v)])
        }
        45 | 46 => {
            let (c, a) = (d.any(&m.channels)?, object(d)?.id.clone());
            let v = [json!({ "object": a }), json!({ "object": null }), json!({ "producers": [a] }), json!({ "consumers": [] }), json!({ "topic": name, "broker": "nats" })][n % 5].clone();
            ("channel is", true, vec![patch(Kind::Channel, &c.id, v)])
        }
        47 | 48 => {
            let (c, a) = (d.any(&m.documents)?, object(d)?.id.clone());
            let v = [json!({ "text": format!("{} {name}", mentions::written(name, Kind::Contract, &d.any(&m.contracts).map_or("gone".into(), |c| c.id.clone()))) }), json!({ "objects": [a] }), json!({ "decisions": [], "tags": [] }), json!({ "attachments": { format!("f{}", n % 3): { "name": "x.png", "size": n } } }), json!({ "attachments": { "file1": null } })][n % 5].clone();
            ("document is", true, vec![patch(Kind::Document, &c.id, v)])
        }
        49 => match n % 3 {
            0 => ("contract goes", true, vec![delete(Kind::Contract, &d.any(&m.contracts)?.id)]),
            1 => ("channel goes", true, vec![delete(Kind::Channel, &d.any(&m.channels)?.id)]),
            _ => ("document goes", true, vec![delete(Kind::Document, &d.any(&m.documents)?.id)]),
        },
        50 => {
            let all = channels::told(m, &mut new_id);
            if all.is_empty() {
                return None;
            }
            ("channels of it", true, channels::taken(all.iter()))
        }
        51 => {
            let set = &rules::SETS[n % rules::SETS.len()];
            let all: serde_json::Map<_, _> = rules::from_set(set.key, None, m.landscape.rules.values(), &mut new_id).into_iter().map(|(id, r)| (id, json!(r))).collect();
            ("rules of a collection", true, vec![patch(Kind::Landscape, &m.landscape.id, json!({ "rules": all }))])
        }
        52 => {
            // what a folder with a few apps in it has more than the model
            let r = m.landscape.code.repositories.keys().next()?.clone();
            let files: Vec<String> = (0..4).flat_map(|i| [format!("apps/part{}/package.json", (n + i) % 9), format!("apps/part{}/src/a.ts", (n + i) % 9)]).collect();
            let a = code::against(m, &BTreeMap::from([(r, Arc::new(code::Tree::new(files)))]));
            ("taken from the code", true, code::taken(m, &Graph::new(m), &a.new, &BTreeMap::new(), &mut new_id).0)
        }
        53 => ("repository goes", true, code::without_repository(m, m.landscape.code.repositories.keys().next()?)),
        54 => ("anything", false, vec![anything(m, d, mark)?]),
        // what runs somewhere is something, is left out, or nobody knows any more
        55 => {
            let (e, key) = (d.any(&m.environments)?.id.clone(), format!("shop/deployment/part{}", n % 4));
            let tie = match n % 3 {
                0 => None,
                1 => Some(runs::Tie { left: Some("So be it".into()), ..Default::default() }),
                _ => Some(runs::Tie { of: Some(of_kind(d, &|k| k.runs())?.id.clone()), ..Default::default() }),
            };
            ("what runs is something", true, vec![runs::say(&e, &key, tie)])
        }
        // and it's taken over as something new
        _ => {
            let (e, system) = (d.any(&m.environments)?.id.clone(), of_kind(d, &|k| k == ObjectKind::System)?.id.clone());
            let t: runs::Thing = serde_json::from_value(json!({ "kind": "deployment", "namespace": "shop", "name": format!("run{n}"), "wanted": n % 5 })).unwrap();
            let of = if n.is_multiple_of(2) { runs::As::New { name: format!("Runs {n}"), system, store: n.is_multiple_of(4) } } else { runs::As::Object(of_kind(d, &|k| k.runs())?.id.clone()) };
            ("taken over from a cluster", false, runs::taken_over(m, &e, &t, &of, None, &mut new_id)?.0)
        }
    })
}

/// The whole of a model and its file: it's whole, it's read as it's written, and it says the oldest version that has room for it.
fn whole(p: &Project, what: &str) {
    assert_eq!(p.model.problems(), vec![], "{what}");
    let text = p.to_file();
    let again = Project::parse(&text).unwrap_or_else(|e| panic!("{what}: {e}"));
    assert!(again.model == p.model, "{what}: it's read as something else");
    assert!(again.to_file() == text, "{what}: it's written as something else");
}

/// Everything that's worked out from a model, for whatever would panic or never end.
fn looked_at(m: &Model) {
    let (g, files) = (Graph::new(m), Files::new());
    let _ = findings::findings(m, &g, None);
    let _ = compared(m, &g, None);
    let _ = ownership::map(m, None, true);
    let _ = radar::radar(m, None, radar::By::Use, &Default::default());
    for d in m.diagrams.values() {
        let _ = view::project(m, d, &files);
        let _ = mermaid_of(m, d);
        let _ = picture::picture(m, d, &files, &picture::Shown { key: true, ..Default::default() });
    }
    for f in m.flows.values() {
        for how in [dynamic::Told::Dynamic, dynamic::Told::Sequence] {
            let _ = dynamic::told(m, f, how, &files);
        }
        let _ = mermaid_dynamic(m, f);
    }
    for o in m.objects.keys() {
        let _ = runs_on(m, &g, o);
        let _ = m.total_count(o);
    }
    let _ = report::report(m, &g, &Scope::Landscape, false).map(|r| (r.markdown(), r.html(m, &files)));
    let _ = objects_csv(m, &g, &Scope::Landscape, false);
    let _ = rules::check_model(m, &g, &Default::default());
    let _ = (hand::write(m, hand::Ways::default()), foreign::structurizr(m, &g, true));
    let p = Project { model: m.clone(), ..Project::empty("", "") };
    for o in m.objects.keys() {
        let _ = brief::page(&p, &g, o, &Default::default());
    }
    for r in m.landscape.code.repositories.keys() {
        let _ = brief::codeowners(m, r, "acme");
        let _ = brief::why(&p, &g, r, "src/3", Some(4));
    }
    let _ = connections_csv(m, &g, &Scope::Landscape, true);
    let _ = (contracts_csv(m, &Scope::Landscape, true), channels_csv(m, &Scope::Landscape, false), mentions::lost(m), channels::told(m, &mut counter("t".into())));
    let all: Vec<_> = m.contracts.values().collect();
    for c in &all {
        let _ = c.outline();
        let _ = written_told::compared(all[0], c);
    }
}

#[test]
fn whatever_is_done_can_be_undone_and_is_read_again() {
    let (mut done, mut refused) = (BTreeMap::<&str, usize>::new(), BTreeMap::<&str, usize>::new());
    for seed in 1..=rounds(40) {
        let mut d = dice(seed + from_seed());
        let mut s = shop();
        let mut past = vec![s.model().clone()];
        for i in 0..40 {
            let Some((what, sure, c)) = deed(s.model(), &mut d, &format!("r{i}")) else { continue };
            let before = s.model().clone();
            match s.run(what, None, c.clone()) {
                Ok(set) => {
                    *done.entry(what).or_default() += 1;
                    if !set.changes.is_empty() {
                        past.push(s.model().clone());
                    }
                }
                Err(e) => {
                    *refused.entry(what).or_default() += 1;
                    assert!(!sure, "seed {seed}, step {i}, {what}: {e:?}\n{c:?}");
                    assert!(*s.model() == before, "seed {seed}, step {i}, {what}: refused, and something changed");
                }
            }
            assert_eq!(s.model().problems(), vec![], "seed {seed}, step {i}, {what}");
        }
        whole(s.project(), &format!("seed {seed}"));
        looked_at(s.model());
        for (i, m) in past.iter().enumerate().rev().skip(1) {
            let label = s.can_undo().map(String::from);
            s.undo().unwrap();
            assert!(s.model() == m, "seed {seed}: undoing step {i} ({label:?}) isn't what was there");
            assert!(**s.graph() == Graph::new(s.model()));
        }
        for (i, m) in past.iter().enumerate().skip(1) {
            s.redo().unwrap();
            assert!(s.model() == m, "seed {seed}: redoing step {i}");
        }
    }
    eprintln!("done {done:?}\nrefused {refused:?}");
}

fn without_times(m: &Model) -> Value {
    fn walk(v: &mut Value) {
        match v {
            Value::Object(o) => {
                o.retain(|k, _| !matches!(k.as_str(), "updated" | "created" | "transitions"));
                o.values_mut().for_each(walk);
            }
            Value::Array(l) => l.iter_mut().for_each(walk),
            _ => {}
        }
    }
    let mut v = serde_json::to_value(m).unwrap();
    walk(&mut v);
    v
}

fn some_deeds(s: &mut Session, d: &mut Dice, n: usize, mark: &str) {
    for i in 0..n {
        if let Some((what, _, c)) = deed(s.model(), d, &format!("{mark}{i}")) {
            let _ = s.run(what, None, c);
        }
    }
}

#[test]
fn whatever_two_sides_did_a_merge_is_whole_and_can_be_decided() {
    let (mut merged, mut clashes, mut known) = (0, 0, 0);
    for seed in 1..=rounds(40) {
        let mut d = dice(seed + from_seed());
        let mut s = shop();
        let n = d.roll(8);
        some_deeds(&mut s, &mut d, n, "b");
        let before = s.model().clone();
        let id = s.new_draft("Other", "");
        s.show(Showing::Draft(id.clone())).unwrap();
        let n = 1 + d.roll(12);
        some_deeds(&mut s, &mut d, n, "d");
        s.show(Showing::Current).unwrap();
        // nobody else did anything, so it's what the draft is
        let draft = s.draft(&id).unwrap().clone();
        let alone = merge::merge(&draft, s.model(), &Default::default());
        assert!(alone.conflicts.is_empty(), "seed {seed}: {:?}", alone.conflicts);
        assert!(without_times(&alone.model) == without_times(&draft.model), "seed {seed}: a draft alone isn't what comes out");
        let n = 1 + d.roll(12);
        some_deeds(&mut s, &mut d, n, "l");
        let mut choices = merge::Choices::new();
        for turn in 0..30 {
            let m = merge::merge(&draft, s.model(), &choices);
            let wrong = m.model.problems();
            // see `an_environment_that_is_deleted_in_a_proposal_can_go_with_what_came_since`
            if wrong.first().is_some_and(|e| e.code == Code::MissingReference && e.field == "domain") {
                known += 1;
                break;
            }
            assert_eq!(wrong, vec![], "seed {seed}, turn {turn}: {choices:?}");
            assert!(!m.conflicts.iter().any(|c| c.name.is_empty() && matches!(c.clash, merge::Clash::Invalid(_)) && c.at.kind == Kind::Landscape), "seed {seed}: {:?}", m.conflicts);
            let open: Vec<_> = m.conflicts.iter().filter(|c| c.choice.is_none()).map(|c| c.at.clone()).collect();
            if open.is_empty() {
                merged += 1;
                clashes += m.conflicts.len();
                let again = Project::parse(&Project { model: m.model.clone(), ..s.project().clone() }.to_file()).unwrap();
                assert!(again.model == m.model);
                break;
            }
            assert!(turn < 29, "seed {seed}: there's no way to decide {open:?}");
            for at in open {
                let side = if d.roll(2) == 0 { merge::Side::Draft } else { merge::Side::Latest };
                choices.insert(at, if turn > 12 { merge::Side::Latest } else { side });
            }
        }
        // what a copy elsewhere gets told leads to the same
        let mut there = Project { model: before.clone(), ..s.project().clone() };
        let delta = Delta::between(&there, s.project());
        let delta: Delta = serde_json::from_str(&serde_json::to_string(&delta).unwrap()).unwrap();
        delta.apply(&mut there).unwrap();
        assert!(there.model == *s.model(), "seed {seed}: a copy isn't the same after it's told");
    }
    eprintln!("merged {merged}, with {clashes} conflicts, and {known} that can't be for a reason that's known");
}

/// All objects and connections by what they're called and where they are, without ids.
fn told_plainly(m: &Model) -> BTreeSet<String> {
    let path = |id: &str| {
        let o = &m.objects[id];
        let node = if o.kind == ObjectKind::Instance { format!("{}/instance", m.nodes_of(id)) } else { String::new() };
        format!("{}/{}{node}", m.place_name(&o.domain), m.path_of(id)).split_whitespace().collect::<Vec<_>>().join(" ")
    };
    let mut out: BTreeSet<String> = BTreeSet::new();
    for o in m.objects.values().filter(|o| o.kind != ObjectKind::Root) {
        let names = |k: Kind, l: &[Id]| l.iter().map(|t| m.name_of(k, t)).collect::<Vec<_>>();
        out.insert(format!("{:?} {} {:?} {:?} {} {:?} {:?} {:?} {:?} {:?} {:?}", o.kind, path(&o.id), o.subtype, o.count, o.external, o.status, o.caption, o.of.as_ref().map(|x| path(x)), names(Kind::Tag, &o.tags), names(Kind::Technology, &o.technologies), names(Kind::Team, &o.teams)));
    }
    for c in m.connections.values() {
        out.insert(format!("{:?} {} {} {:?} {:?} {:?} {:?}", c.name, path(&c.from), path(&c.to), c.via.as_ref().map(|v| path(v)), c.direction, c.relation, c.status));
    }
    let objects = |l: &[Id]| l.iter().map(|o| path(o)).collect::<Vec<_>>();
    out.extend(m.contracts.values().map(|c| format!("{} {:?} {} {:?} {:?} {:?}", c.name, c.kind, c.version, c.text, objects(&c.providers), objects(&c.consumers))));
    out.extend(m.channels.values().map(|c| format!("{} {:?} {} {:?} {:?} {:?} {:?}", c.name, c.broker, c.topic, c.schema, c.object.as_ref().map(|o| path(o)), objects(&c.producers), objects(&c.consumers))));
    // decisions aren't in the format, and diagrams aren't read from it, so there's only what a link to one is called
    out.extend(m.documents.values().map(|c| format!("{} {:?} {:?}", c.title, mentions::as_names(m, &markdown::with_links(&c.text, &mut |label, a| (a.starts_with("record:decision") || a.starts_with("record:diagram")).then(|| label.to_string()))), objects(&c.objects))));
    out
}

#[test]
fn what_goes_out_as_our_format_comes_back_the_same() {
    for seed in 1..=rounds(40) {
        let mut d = dice(seed + from_seed());
        let mut s = shop();
        let n = d.roll(25);
        some_deeds(&mut s, &mut d, n, "x");
        let m = s.model().clone();
        let x = Export { model: &m, project: &s.project().id, revision: 1, label: String::new(), scope: Scope::Landscape, redact: false, time: 1 }.run().unwrap();
        let text = serde_json::to_string(&x).unwrap();
        // into itself nothing changes
        let i = read_import(&m, &s.project().id, &text, Known::Update, &mut counter("i".into()), 1);
        assert!(i.issues.is_empty(), "seed {seed}: {:?}", i.issues);
        assert!(i.is_empty(), "seed {seed}: reading one's own changes {:?}", i.commands);
        // and an empty one gets all of it
        let empty = { let mut m = Project::empty("Other", "x").model; let id = m.domains.keys().next().unwrap().clone(); Arc::make_mut(m.domains.get_mut(&id).unwrap()).name = "Nothing here".into(); m };
        let i = read_import(&empty, "", &text, Known::Update, &mut counter("j".into()), 1);
        assert!(i.issues.is_empty(), "seed {seed}: {:?}", i.issues);
        let after = tried(&empty, &i.commands, 1).unwrap();
        assert_eq!(after.problems(), vec![], "seed {seed}");
        let (a, b) = (told_plainly(&m), told_plainly(&after));
        let differs: Vec<_> = a.symmetric_difference(&b).collect();
        assert!(differs.is_empty(), "seed {seed}: {differs:#?}");
    }
}

/// A proposal that deletes an environment, while something new is put on a node of it.
#[test]
fn an_environment_that_is_deleted_in_a_proposal_can_go_with_what_came_since() {
    let mut s = shop();
    let id = s.new_draft("No more staging", "");
    s.show(Showing::Draft(id.clone())).unwrap();
    s.run("Delete", None, vec![delete(Kind::Environment, "staging")]).unwrap();
    s.show(Showing::Current).unwrap();
    let new = instance_of(s.model(), "api", "box", "api-t".into()).unwrap();
    s.run("Run it there", None, vec![Command::Put { record: Record::Object(Arc::new(new)) }]).unwrap();
    let draft = s.draft(&id).unwrap().clone();
    let open = merge::merge(&draft, s.model(), &Default::default());
    assert_eq!(open.model.problems(), vec![]);
    let choices: merge::Choices = open.conflicts.iter().map(|c| (c.at.clone(), merge::Side::Draft)).collect();
    let m = merge::merge(&draft, s.model(), &choices);
    assert!(m.is_ready(), "all is decided: {:?}", m.conflicts);
    assert_eq!(m.model.problems(), vec![], "it's said to go, and what's on it goes along");
    s.merge_draft(&id, &choices, (s.project().revision, draft.revision)).unwrap();
}

fn drawn_between(m: &Model, d: &str, connection: &str) -> BTreeSet<(Id, Id)> {
    let d = &m.diagrams[d];
    d.edges.values().filter(|e| e.connection == connection).map(|e| (d.placements[&e.from].object.clone(), d.placements[&e.to].object.clone())).collect()
}

/// What a proposal deletes is used since, so it stays. On a deployment diagram one connection has a line for each two instances.
#[test]
fn all_lines_come_back_with_what_stays() {
    let mut s = shop();
    let id = s.new_draft("Without the API", "");
    s.show(Showing::Draft(id.clone())).unwrap();
    s.run("Delete", None, vec![delete(Kind::Object, "api")]).unwrap();
    s.show(Showing::Current).unwrap();
    let new = instance_of(s.model(), "api", "box", "api-t".into()).unwrap();
    s.run("Run it in Staging", None, vec![Command::Put { record: Record::Object(Arc::new(new)) }]).unwrap();
    let before = drawn_between(s.model(), "where", "calls");
    assert_eq!(before.len(), 2);
    let m = merge::merge(s.draft(&id).unwrap(), s.model(), &Default::default());
    assert!(m.model.objects.contains_key("api"), "nobody said that it goes");
    assert_eq!(drawn_between(&m.model, "where", "calls"), before, "it's as it was");
}

/// Both sides put on a diagram what belongs there, and one of them has an instance more.
#[test]
fn lines_that_both_drew_do_not_take_others_along() {
    let mut lost = vec![];
    for n in 0..20 {
        let mut s = shop();
        s.run("Empty", None, vec![put("diagram", json!({ "id": "live2", "name": "Live 2", "level": "deployment", "scope": "shop", "environment": "live" }))]).unwrap();
        let id = s.new_draft("More", "");
        s.show(Showing::Draft(id.clone())).unwrap();
        let nodes = ["cloud", "green"];
        for (i, o) in ["site", "api"].into_iter().enumerate() {
            let new = instance_of(s.model(), o, nodes[n % 2], format!("more-{i}")).unwrap();
            s.run("Run more", None, vec![Command::Put { record: Record::Object(Arc::new(new)) }]).unwrap();
        }
        // ids are random, so their order is any
        let mut a = counter(format!("{}a", (n * 7) % 10));
        let c = filled(s.model(), &s.model().diagrams["live2"], &mut a);
        s.run("Fill", None, c).unwrap();
        let mine = drawn_between(s.model(), "live2", "calls");
        s.show(Showing::Current).unwrap();
        let mut b = counter(format!("{}b", (n * 3) % 10));
        let c = filled(s.model(), &s.model().diagrams["live2"], &mut b);
        s.run("Fill", None, c).unwrap();
        let theirs = drawn_between(s.model(), "live2", "calls");
        let m = merge::merge(s.draft(&id).unwrap(), s.model(), &Default::default());
        assert_eq!(m.model.problems(), vec![]);
        let both = drawn_between(&m.model, "live2", "calls");
        assert!(["more-0", "more-1"].iter().all(|o| m.model.diagrams["live2"].placements.values().any(|p| p.object == *o)), "what they're between is there");
        lost.extend(mine.union(&theirs).filter(|l| !both.contains(*l)).cloned());
    }
    assert!(lost.is_empty(), "lines that somebody drew are gone: {lost:?}");
}

/// A deployment diagram is written as Mermaid and read again. Its environment has to be the same one.
#[test]
fn mermaid_says_which_environment_it_is() {
    let mut s = shop();
    for (name, e) in [("Staging", "staging"), ("Staging of the shop", "staging"), ("What runs where", "staging"), ("Where", "live")] {
        s.run("Rename", None, vec![patch(Kind::Diagram, "test", json!({ "name": name, "environment": "staging" }))]).unwrap();
        let d = if e == "live" { "where" } else { "test" };
        let text = format!("```mermaid\n{}```\n\n```mermaid\n{}```\n", mermaid_of(s.model(), &s.model().diagrams["apps"]), mermaid_of(s.model(), &s.model().diagrams[d]));
        let empty = Project::empty("Other", "Other").model;
        let i = read_import(&empty, "", &text, Known::Update, &mut counter("j".into()), 1);
        assert!(i.issues.is_empty(), "{:?}", i.issues);
        let after = tried(&empty, &i.commands, 1).unwrap();
        let names: Vec<_> = after.environments.values().map(|e| e.name.clone()).collect();
        assert_eq!(names, [s.model().environments[e].name.clone()], "“{name}”: {}", mermaid_of(s.model(), &s.model().diagrams[d]).lines().nth(1).unwrap());
    }
}

/// Older apps read version 1 of the format, and nothing in there that they don't know.
#[test]
fn version_1_has_nothing_new_in_it() {
    let mut s = Session::new(Project::empty("Acme", "Shop"));
    s.run("Add", None, vec![put("technology", json!({ "id": "pg", "name": "PostgreSQL", "docs": "https://www.example.com/docs", "news": "https://www.example.com/news" }))]).unwrap();
    let x = Export { model: s.model(), project: "p", revision: 1, label: String::new(), scope: Scope::Landscape, redact: false, time: 1 }.run().unwrap();
    let v = serde_json::to_value(&x).unwrap();
    let old: Value = serde_json::from_str(&std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/architecture/exchange-1.json")).unwrap()).unwrap();
    let known = old["properties"]["technologies"]["items"]["properties"].as_object().unwrap();
    assert_eq!(old["properties"]["technologies"]["items"]["additionalProperties"], json!(false));
    if v["version"] == 1 {
        for k in v["technologies"][0].as_object().unwrap().keys() {
            assert!(known.contains_key(k), "version 1 has no `{k}`");
        }
    }
}

/// An app for AI takes a connection off a deployment diagram, where it's drawn for each two instances.
#[test]
fn a_connection_that_is_taken_off_is_off() {
    let s = shop();
    assert!(drawn_between(s.model(), "where", "calls").len() > 1);
    let changes = [json!({ "action": "take_off", "diagram": "where", "connections": ["calls"] })];
    let asked = tools::translated(s.model(), &changes, &mut counter("t".into()), 1).unwrap();
    let after = tried(s.model(), &asked.commands, 1).unwrap();
    assert_eq!(drawn_between(&after, "where", "calls"), BTreeSet::new());
}

/// A short file with a very long name for a table, and many keys in it.
#[test]
fn a_manifest_takes_no_more_than_its_size() {
    let file = |parts: usize, keys: usize| format!("[{}x]\n{}", "a.".repeat(parts), "b=1\n".repeat(keys));
    let time = |t: String| {
        let now = std::time::Instant::now();
        let _ = manifests::read("Cargo.toml", &t);
        now.elapsed().as_secs_f64()
    };
    // both are of about the same size
    let usual = time(file(5, 7_500)).max(0.001);
    let odd = time(file(5_000, 5_000));
    assert!(odd < usual * 20.0, "of two files with {} KB one takes {:.0} times as long, {odd:.1} s", file(5_000, 5_000).len() / 1000, odd / usual);
}

/// What a copy has of a project, but for the images, which are sent by themselves.
fn told(p: &Project) -> Value {
    let mut v = serde_json::to_value(p).unwrap();
    v.as_object_mut().unwrap().remove("files");
    v
}

/// On a shared landscape undo is a change like any other. Without others it's as it was before, and with others nothing of theirs is lost.
#[test]
fn anything_new_can_be_taken_back_on_a_shared_landscape() {
    let (mut all, mut refused) = (0, 0);
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();
    for seed in 1..=rounds(150) {
        let mut d = dice(seed + from_seed());
        let mut s = shop();
        let n = d.roll(6);
        some_deeds(&mut s, &mut d, n, "b");
        let was = s.model().clone();
        let Some((what, _, c)) = deed(&was, &mut d, "mine") else { continue };
        let Ok(set) = s.run(what, None, c) else { continue };
        if set.changes.is_empty() {
            continue;
        }
        all += 1;
        *kinds.entry(what).or_default() += 1;
        let done = s.model().clone();
        let alone = tried(&done, &shared::taking_back(&done, &set, false), 9).unwrap();
        assert_eq!(alone.problems(), vec![], "seed {seed}, {what}");
        assert_eq!(history::differences(&was, &alone), [], "seed {seed}, {what}");
        let again = tried(&alone, &shared::taking_back(&alone, &set, true), 9).unwrap();
        assert_eq!(history::differences(&done, &again), [], "seed {seed}, {what}, again");
        // and with somebody else in between
        let mut theirs = vec![];
        for i in 0..1 + d.roll(4) {
            if let Some((what, _, c)) = deed(s.model(), &mut d, &format!("theirs{i}"))
                && let Ok(x) = s.run(what, None, c)
            {
                theirs.extend(x.changes);
            }
        }
        let now = s.model().clone();
        if s.run("Undo", None, shared::taking_back(&now, &set, false)).is_err() {
            assert!(*s.model() == now);
            refused += 1;
            continue;
        }
        for c in theirs.iter().filter(|c| c.before.is_none() && !set.changes.iter().any(|m| m.id == c.id)) {
            let kept = s.model().get(c.kind, &c.id).is_some();
            assert!(kept || now.get(c.kind, &c.id).is_none(), "seed {seed}, {what}: something of theirs is gone");
        }
    }
    eprintln!("{all} changes, {refused} that couldn't be taken back after others: {kinds:?}");
}

// ------------------------------------------------------------- copies that are worked on

/// What a server does with a request, without one.
struct Hub {
    s: Session,
    seq: u64,
    log: Vec<Delta>,
    past: Vec<Project>,
    done: std::collections::HashMap<Id, usize>,
}

enum Said {
    Done,
    Nothing,
    No(String, Vec<shared::Overlap>),
}

impl Hub {
    fn new() -> Hub {
        let s = shop();
        Hub { seq: 0, log: vec![], past: vec![s.project().clone()], done: Default::default(), s }
    }

    fn ask(&mut self, who: &str, r: &shared::Request) -> Said {
        if self.done.contains_key(&r.id) {
            return Said::Done;
        }
        let before = self.s.project().clone();
        let time = 10_000 + self.seq as i64;
        let done: Result<(), Refusal> = match &r.deed {
            Deed::Change { draft, label, commands } if r.base != self.seq => {
                let of = |p: &Project| match draft {
                    None => Some(p.model.clone()),
                    Some(d) => p.drafts.iter().find(|x| x.id == *d).map(|x| x.model.clone()),
                };
                match (of(&self.past[r.base as usize]), of(&before)) {
                    (Some(base), Some(now)) => {
                        let d = draft.as_ref().and_then(|d| before.drafts.iter().find(|x| x.id == *d).cloned());
                        joined(&base, d.as_ref(), &now, commands, who, time).and_then(|m| {
                            if let Some(d) = draft {
                                self.s.show(Showing::Draft(d.clone()))?;
                            }
                            let done = self.s.become_model(m, label, who, time).map(drop);
                            self.s.show(Showing::Current)?;
                            Ok(done?)
                        })
                    }
                    _ => Err(Error { code: Code::NotFound, message: "gone".into(), id: String::new(), field: String::new() }.into()),
                }
            }
            d => shared::carry_out(&mut self.s, d, who, time).map_err(Refusal::Wrong),
        };
        if let Err(e) = done {
            self.s = Session::new(before);
            return match e {
                Refusal::Wrong(e) => Said::No(e.message, vec![]),
                Refusal::Both(l) => Said::No("both".into(), l),
            };
        }
        let mut d = Delta::between(&before, self.s.project());
        if d.is_empty() {
            return Said::Nothing;
        }
        self.seq += 1;
        (d.seq, d.request, d.author) = (self.seq, r.id.clone(), who.into());
        self.done.insert(r.id.clone(), self.log.len());
        self.log.push(serde_json::from_str(&serde_json::to_string(&d).unwrap()).unwrap());
        self.past.push(self.s.project().clone());
        Said::Done
    }
}

fn copy_of_hub(h: &Hub) -> Session {
    let mut s = Session::mirrored(h.s.project().clone(), h.seq);
    s.mirror_mut().unwrap().can_change = true;
    s
}

/// Sends one, and takes what comes of it. The answer can get lost on the way.
fn send(h: &mut Hub, s: &mut Session, who: &str, lost: bool) {
    let Some(r) = s.mirror_mut().unwrap().to_send() else { return };
    let said = h.ask(who, &serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap());
    if lost {
        return;
    }
    match said {
        // what it did comes with the other changes, in order, unless that was before all of it was loaded again
        Said::Done if h.done[&r.id] < s.mirror().unwrap().seq as usize => s.was_done(&r.id),
        Said::Done => {}
        Said::Nothing => s.was_done(&r.id),
        Said::No(why, both) => s.was_refused(&r.id, &why, both, 1),
    }
}

fn hear(h: &Hub, s: &mut Session, most: usize) {
    let from = s.mirror().unwrap().seq as usize;
    for d in h.log[from..].iter().take(most) {
        s.take_delta(d).unwrap();
    }
}


/// Three people work at once, with answers that are late or lost, breaks and restarts. In the end all have the same.
#[test]
fn copies_with_new_things_end_up_the_same() {
    let (mut sent, mut aside, mut undone) = (0, 0, 0);
    for seed in 1..=rounds(15) {
        let mut d = dice(seed + from_seed());
        let mut h = Hub::new();
        let mut all: Vec<(String, Session)> = (0..3).map(|i| (format!("P{i}"), copy_of_hub(&h))).collect();
        for n in 0..60 {
            let who = d.roll(3);
            let away = d.roll(4) == 0;
            let (name, s) = &mut all[who];
            match d.roll(12) {
                0..=4 => {
                    let draft = s.project().drafts.iter().find(|d| d.status == DraftStatus::InProgress).map(|d| d.id.clone());
                    if let Some(x) = draft.filter(|_| d.roll(4) == 0) {
                        s.show(Showing::Draft(x)).unwrap();
                    }
                    if let Some((_, _, c)) = deed(s.model(), &mut d, &format!("{name}{n}")) {
                        let _ = s.run(&format!("{name} {n}"), None, c);
                    }
                    s.show(Showing::Current).unwrap();
                }
                5 => undone += usize::from(s.undo().is_some()),
                6 => drop(s.redo()),
                7 if n % 5 == 0 => drop(s.new_draft(&format!("Try {n}"), "")),
                8 | 9 if !away => {
                    let lost = d.roll(4) == 0;
                    send(&mut h, s, name, lost);
                }
                10 if n % 7 == 0 => {
                    let kept = serde_json::to_string(&s.mirror().unwrap().kept()).unwrap();
                    let before: Model = serde_json::from_value(serde_json::to_value(s.model()).unwrap()).unwrap();
                    let mut again = Session::mirrored_again(serde_json::from_str(&kept).unwrap());
                    again.mirror_mut().unwrap().can_change = true;
                    assert_eq!(history::differences(&before, again.model()), [], "{seed}/{n}: something is another after a restart");
                    *s = again;
                }
                _ if !away => {
                    let most = d.roll(4);
                    hear(&h, s, most);
                }
                _ => {}
            }
            assert_eq!(all[who].1.model().problems(), vec![], "{seed}/{n}");
        }
        for _ in 0..200 {
            for (name, s) in &mut all {
                hear(&h, s, 1000);
                send(&mut h, s, name, false);
            }
            if all.iter().all(|a| a.1.mirror().unwrap().waiting() == 0 && a.1.mirror().unwrap().seq == h.seq) {
                break;
            }
        }
        for (name, s) in &all {
            let m = s.mirror().unwrap();
            assert_eq!((m.waiting(), m.seq), (0, h.seq), "{seed}: {name} is done");
            assert!(told(s.project()) == told(h.s.project()), "{seed}: {name} has something else");
            aside += m.aside.len();
        }
        sent += h.seq;
    }
    eprintln!("{sent} changes, {aside} put aside, {undone} taken back");
}

/// So many nodes in each other, the way a file made by hand can have them.
fn nested(n: usize) -> Project {
    let mut p = Project::empty("Deep", "Main");
    let root = p.model.domains.values().next().unwrap().root.clone();
    let set = |m: &mut Model, r: Record| { let (k, id) = (r.kind(), r.id().to_string()); assert!(m.set(k, &id, Some(r))); };
    let m = &mut p.model;
    set(m, serde_json::from_value(json!({ "environment": { "id": "live", "name": "Live" } })).unwrap());
    let mut places = serde_json::Map::new();
    for i in 0..n {
        let parent = if i == 0 { "live".into() } else { format!("n{}", i - 1) };
        set(m, serde_json::from_value(json!({ "object": { "id": format!("n{i}"), "name": format!("Node {i}"), "kind": "node", "parent": parent, "domain": "live" } })).unwrap());
        places.insert(format!("p{i}"), json!({ "id": format!("p{i}"), "object": format!("n{i}"), "x": i, "y": i, "width": 100, "height": 100 }));
    }
    set(m, serde_json::from_value(json!({ "diagram": { "id": "d", "name": "Where", "level": "deployment", "scope": root, "environment": "live", "placements": places } })).unwrap());
    p
}

/// Files come from others, so nothing in one may end the app. With `REVIEW_DEEP=600` it takes minutes, as each change looks at all nodes
/// against all others, up to the top.
#[test]
fn nodes_deep_in_each_other_do_no_harm() {
    let n = std::env::var("REVIEW_DEEP").ok().and_then(|n| n.parse().ok()).unwrap_or(120);
    let start = std::time::Instant::now();
    let took = |what: &str| eprintln!("{n} deep, {what}: {:.2} s", start.elapsed().as_secs_f64());
    let p = Project::parse(&nested(n).to_file()).unwrap();
    took("read");
    let mut s = Session::new(p);
    assert_eq!(s.model().problems(), vec![]);
    took("checked");
    let _ = s.run("Rename", None, vec![patch(Kind::Object, "n0", json!({ "name": "First" }))]).unwrap();
    took("renamed");
    let _ = view::project(s.model(), &s.model().diagrams["d"], &Files::new());
    took("shown");
    let c = arranged(s.model(), &s.model().diagrams["d"]);
    took("arranged");
    s.run("Arrange", None, c.into_iter().collect()).unwrap();
    looked_at(s.model());
    took("all else");
}

fn ms(f: impl FnOnce()) -> f64 {
    let t = std::time::Instant::now();
    f();
    t.elapsed().as_secs_f64() * 1000.0
}

/// A landscape with 5,000 objects of which all apps and stores run on 200 nodes.
fn large() -> Session {
    let mut p = scale::project(5000);
    let mut c = vec![put("environment", json!({ "id": "live", "name": "Live" }))];
    for i in 0..200 {
        let parent = if i < 10 { "live".into() } else { format!("n{}", i % 10) };
        c.push(put("object", json!({ "id": format!("n{i}"), "name": format!("Node {i}"), "kind": "node", "parent": parent, "domain": "live" })));
    }
    let apps: Vec<Id> = p.model.objects.values().filter(|o| matches!(o.kind, ObjectKind::App | ObjectKind::Store)).map(|o| o.id.clone()).collect();
    for (i, a) in apps.iter().enumerate() {
        c.push(put("object", json!({ "id": format!("i{i}"), "name": "", "kind": "instance", "of": a, "parent": format!("n{}", 10 + i % 190), "domain": "live" })));
    }
    let root = p.model.domains["d0"].root.clone();
    c.push(put("diagram", json!({ "id": "where", "name": "Where", "level": "deployment", "scope": root, "environment": "live" })));
    c.push(put("diagram", json!({ "id": "all", "name": "All", "level": "landscape", "scope": p.model.landscape.id })));
    p.model = tried(&p.model, &c, 1).unwrap();
    assert_eq!(p.model.problems(), vec![]);
    Session::new(p)
}

/// Only to be looked at: `cargo test --test review_phase6_app how_long -- --ignored --nocapture`.
#[test]
#[ignore]
fn how_long_large_ones_take() {
    let mut s = large();
    let m = s.model().clone();
    let g = Graph::new(&m);
    eprintln!("objects {}, instances {}", m.objects.len(), m.objects.values().filter(|o| o.kind == ObjectKind::Instance).count());
    eprintln!("graph {:.1} ms", ms(|| drop(Graph::new(&m))));
    eprintln!("problems {:.1} ms", ms(|| drop(m.problems())));
    eprintln!("compared {:.1} ms", ms(|| drop(compared(&m, &g, None))));
    eprintln!("findings {:.1} ms", ms(|| drop(findings::findings(&m, &g, None))));
    let wall = m.diagrams["wall"].clone();
    eprintln!("routes_on the wall ({} on it) {:.1} ms", wall.placements.len(), ms(|| drop(m.routes_on(&wall))));
    eprintln!("belongs on an empty deployment diagram {:.1} ms", ms(|| drop(belongs_on(&m, &m.diagrams["where"]))));
    for d in ["all", "where"] {
        let mut c = vec![];
        eprintln!("fill {d} {:.1} ms", ms(|| c = filled(&m, &m.diagrams[d], &mut counter(format!("{d}-")))));
        eprintln!("done {d} {:.1} ms", ms(|| drop(s.run("Fill", None, c).unwrap())));
        let m = s.model().clone();
        let x = m.diagrams[d].clone();
        eprintln!("{d} has {} objects and {} lines", x.placements.len(), x.edges.len());
        eprintln!("routes_on {d} {:.1} ms", ms(|| drop(m.routes_on(&x))));
        eprintln!("project {d} {:.1} ms", ms(|| drop(view::project(&m, &x, &Files::new()))));
        eprintln!("key of {d} {:.1} ms", ms(|| drop(view::key_place(&x))));
        eprintln!("a caption {:.1} ms", ms(|| drop(s.run("Say", None, vec![patch(Kind::Object, "o1", json!({ "caption": d }))]).unwrap())));
        eprintln!("a move {:.1} ms", ms(|| drop(s.run("Move", None, vec![patch(Kind::Diagram, d, json!({ "placements": { x.placements.keys().next_back().unwrap().clone(): { "x": 5.0 } } }))]).unwrap())));
    }
}

const PAGES: [Page; 25] = [
    Page::Overview, Page::Diagrams, Page::Objects, Page::Connections, Page::Dependencies, Page::Viewer, Page::Environments, Page::Flows, Page::Tags, Page::Technologies, Page::Radar,
    Page::Teams, Page::Ownership, Page::Decisions, Page::Drafts, Page::History, Page::Findings, Page::Health, Page::Comments, Page::Import, Page::Told, Page::Contracts, Page::Channels, Page::Documents, Page::Diagram,
];

fn opened(name: &str, p: &Project) -> Option<H> {
    use excalidraw_rs::architecture_ui::motion::Amount;
    let mut h = start_in(None, None);
    h.ctx.add_font_provider(Arc::new(egui_system_font_provider::SystemFontProvider::new()));
    h.input_mut().max_texture_side = Some(8_192);
    h.state_mut().prefs.motion = Some(Amount::Full);
    h.state_mut().prefs.skip_first_steps = true;
    let file = folder(&format!("review-{name}")).join("it.excalipanel");
    std::fs::write(&file, p.to_file()).unwrap();
    let ctx = h.ctx.clone();
    h.state_mut().open_path(&ctx, &file);
    h.run_steps(3);
    h.state().session().is_some().then_some(h)
}

/// See `the_name_of_a_line_stays_where_it_is_when_it_is_selected`.
fn with_names_in_the_middle(p: &Project) -> Project {
    let mut p = p.clone();
    for d in p.model.diagrams.values_mut() {
        Arc::make_mut(d).edges.values_mut().for_each(|e| e.label_at = 0.5);
    }
    p
}

/// Goes to every page and every diagram, and looks at everything on it.
fn all_looked_at(h: &mut H) {
    let before = h.state().session().unwrap().project().to_file();
    for p in PAGES {
        h.state_mut().turn_to(p);
        h.run_steps(4);
    }
    let m = h.state().session().unwrap().model().clone();
    let written = m.contracts.keys().map(|i| (Kind::Contract, i)).chain(m.channels.keys().map(|i| (Kind::Channel, i))).chain(m.documents.keys().map(|i| (Kind::Document, i)));
    for (kind, id) in written {
        h.state_mut().show_written(kind, id);
        h.run_steps(3);
        use excalidraw_rs::architecture_ui::contracts::Tab;
        for tab in [Tab::Text, Tab::Changes, Tab::About, Tab::Contents] {
            if kind == Kind::Contract {
                h.state_mut().architecture.contracts.tab = tab;
                h.run_steps(3);
            }
        }
    }
    for f in m.flows.keys() {
        for how in [dynamic::Told::Dynamic, dynamic::Told::Sequence] {
            h.state_mut().show_told(f, how);
            h.run_steps(4);
        }
    }
    for d in m.diagrams.values() {
        h.state_mut().show_diagram(&d.id);
        h.run_steps(8);
        for e in d.placements.keys().chain(d.edges.keys()).take(12) {
            h.state_mut().point_out(e);
            h.run_steps(4);
        }
    }
    for o in m.objects.keys().take(20) {
        h.state_mut().show_reach(o, excalidraw_rs::architecture_ui::motion::ReachSide::Both);
        h.run_steps(3);
    }
    h.state_mut().end_reach();
    h.state_mut().show_timelapse();
    h.run_steps(20);
    h.state_mut().end_timelapse();
    h.run_steps(3);
    let without_views = |t: &str| -> Value {
        let mut v: Value = serde_json::from_str(t).unwrap();
        fn walk(v: &mut Value) {
            if let Value::Object(o) = v {
                o.remove("camera");
                o.values_mut().for_each(walk);
            }
        }
        walk(&mut v);
        v
    };
    let s = h.state().session().unwrap();
    let done: Vec<_> = s.project().journal.iter().skip(serde_json::from_str::<Value>(&before).unwrap()["journal"].as_array().map_or(0, Vec::len)).map(|e| (&e.detail, e.changes.iter().map(|c| (&c.field, &c.before, &c.after)).take(3).collect::<Vec<_>>())).collect();
    assert!(without_views(&s.project().to_file()) == without_views(&before), "it was only looked at, and that changed it: {done:?}");
}

#[test]
fn odd_names_do_no_harm_on_any_page() {
    let odd = ["\u{1F469}\u{200d}\u{1F4BB}\u{1F980}".to_string(), "\u{202e}\u{5d0}\u{5d1}\u{5d2} \u{627}\u{644}".into(), "x".repeat(10_000), "a b ".repeat(2_500), "{name} %{e} {count}".into(), "<b>&amp;\"'`".into(), "e\u{301}\u{301}\u{301}".repeat(300), "1".into()];
    let mut s = shop();
    let m = s.model().clone();
    let mut c = vec![];
    for (i, o) in m.objects.values().filter(|o| !matches!(o.kind, ObjectKind::Root | ObjectKind::Instance)).enumerate() {
        c.push(patch(Kind::Object, &o.id, json!({ "name": format!("{}{i}", odd[i % odd.len()]), "caption": odd[(i + 1) % odd.len()], "description": odd[(i + 2) % odd.len()] })));
    }
    for (i, x) in m.connections.values().enumerate() {
        c.push(patch(Kind::Connection, &x.id, json!({ "name": odd[i % odd.len()] })));
    }
    for (i, x) in m.environments.values().enumerate() {
        c.push(patch(Kind::Environment, &x.id, json!({ "name": odd[i + 1], "color": "nothing" })));
    }
    for (i, x) in m.teams.values().enumerate() {
        c.push(patch(Kind::Team, &x.id, json!({ "name": odd[i], "color": "" })));
    }
    for (i, x) in m.technologies.values().enumerate() {
        c.push(patch(Kind::Technology, &x.id, json!({ "name": odd[i + 2], "verdict": { "ring": "hold", "reason": odd[2] } })));
    }
    for (i, x) in m.diagrams.values().enumerate() {
        c.push(patch(Kind::Diagram, &x.id, json!({ "name": odd[i % odd.len()], "key": { "x": 0, "y": 900 } })));
    }
    for (kind, id, title) in [(Kind::Contract, "con", "name"), (Kind::Channel, "chan", "name"), (Kind::Document, "doc", "title")] {
        c.push(patch(kind, id, json!({ title: odd[2] })));
    }
    c.push(patch(Kind::Channel, "chan", json!({ "topic": odd[1], "description": odd[3] })));
    c.push(patch(Kind::Document, "doc", json!({ "text": format!("{} {}", odd.join("\n\n"), mentions::written(&odd[2], Kind::Object, "api")), "attachments": { "file1": { "name": odd[2], "size": MOST_ATTACHED } } })));
    c.push(patch(Kind::Object, "blue", json!({ "count": u32::MAX })));
    c.push(patch(Kind::Object, "api-1", json!({ "count": u32::MAX })));
    s.run("Odd", None, c).unwrap();
    let before = s.model().clone();
    s.keep_version(&odd[2], &odd[0]);
    s.run("Less", None, vec![delete(Kind::Object, "db")]).unwrap();
    assert!(before != *s.model());
    looked_at(s.model());
    whole(s.project(), "odd names");
    // see `a_large_count_stays_when_it_is_looked_at`
    s.run("Fewer", None, vec![patch(Kind::Object, "blue", json!({ "count": 99_999 })), patch(Kind::Object, "api-1", json!({ "count": 99_999 }))]).unwrap();
    let mut h = opened("odd", &with_names_in_the_middle(s.project())).unwrap();
    all_looked_at(&mut h);
}

#[test]
fn empty_ones_do_no_harm_on_any_page() {
    let mut s = Session::new(Project::empty("E", "D"));
    let (land, root) = (s.model().landscape.id.clone(), s.model().domains.values().next().unwrap().root.clone());
    s.run("Add", None, vec![
        put("environment", json!({ "id": "live", "name": "Live" })), put("environment", json!({ "id": "other", "name": "Other" })),
        put("diagram", json!({ "id": "a", "name": "A", "level": "landscape", "scope": land, "key": { "x": 0, "y": 0 } })),
        put("diagram", json!({ "id": "b", "name": "B", "level": "deployment", "scope": root, "environment": "live" })),
        put("flow", json!({ "id": "f", "name": "F", "diagram": "a", "steps": [] })), put("team", json!({ "id": "t", "name": "T" })), put("technology", json!({ "id": "x", "name": "X" })),
    ]).unwrap();
    s.keep_version("V", "");
    looked_at(s.model());
    let mut h = opened("empty", s.project()).unwrap();
    all_looked_at(&mut h);
}

/// Numbers of a file that's made by hand. Whatever can be opened can be looked at.
#[test]
fn huge_and_tiny_numbers_do_no_harm() {
    for (i, n) in [json!(1e9), json!(-1e9), json!(1e-300), json!(1e12)].into_iter().enumerate() {
        let mut s = shop();
        let mut c = vec![];
        for d in s.model().diagrams.values() {
            let p = d.placements.keys().next_back().unwrap();
            c.push(patch(Kind::Diagram, &d.id, json!({ "placements": { p: { "x": n } }, "key": { "x": n, "y": n }, "order": n, "camera": { "scroll": [n, n], "zoom": n } })));
        }
        c.push(patch(Kind::Environment, "live", json!({ "order": n })));
        let mut m = tried(s.model(), &c, 1).unwrap();
        if i == 2 {
            let d = Arc::make_mut(m.diagrams.get_mut("where").unwrap());
            d.placements.values_mut().for_each(|p| (p.width, p.height) = (1e-300, 1e-300));
        }
        let mut p = s.project().clone();
        p.model = m;
        if !p.model.problems().is_empty() {
            continue;
        }
        s = Session::new(p);
        let _ = s.run("Say", None, vec![patch(Kind::Object, "api", json!({ "name": "Other" }))]);
        looked_at(s.model());
        let Some(mut h) = opened(&format!("numbers-{i}"), s.project()) else { continue };
        for d in s.model().diagrams.keys() {
            h.state_mut().show_diagram(d);
            h.run_steps(6);
        }
        for p in PAGES {
            h.state_mut().turn_to(p);
            h.run_steps(2);
        }
    }
}

/// Going everywhere and pointing at everything is no change of a project.
#[test]
fn looking_changes_nothing() {
    let mut s = shop();
    s.keep_version("First", "");
    s.run("Rename", None, vec![patch(Kind::Object, "api", json!({ "name": "Gateway" }))]).unwrap();
    let mut h = opened("looks", &with_names_in_the_middle(s.project())).unwrap();
    all_looked_at(&mut h);
    let mut p = excalidraw_rs::architecture_ui::example();
    p.model.landscape = Arc::new(Landscape { words: Words::C4, ..(*p.model.landscape).clone() });
    let mut h = opened("looks-2", &with_names_in_the_middle(&p)).unwrap();
    all_looked_at(&mut h);
}

/// A number of nodes that a program or a file gave, and that somebody only looks at.
#[test]
fn a_large_count_stays_when_it_is_looked_at() {
    let mut s = shop();
    s.run("Count", None, vec![patch(Kind::Object, "blue", json!({ "count": 250_000 }))]).unwrap();
    let mut h = opened("count", s.project()).unwrap();
    h.state_mut().show_diagram("where");
    h.run_steps(5);
    let p = s.model().diagrams["where"].placements.values().find(|p| p.object == "blue").unwrap().id.clone();
    h.state_mut().point_out(&p);
    h.run_steps(5);
    assert_eq!(h.state().selected_object().unwrap().id, "blue");
    assert_eq!(h.state().session().unwrap().model().objects["blue"].count, Some(250_000), "undo has {:?}", h.state().session().unwrap().can_undo());
}

/// Arranging puts the names of lines where there's room. Selecting such a line isn't moving its name.
#[test]
fn the_name_of_a_line_stays_where_it_is_when_it_is_selected() {
    let s = shop();
    let d = s.model().diagrams["where"].clone();
    let e = d.edges.values().find(|e| (e.label_at * 20.0).fract().abs() > 0.01 && !s.model().connections[&e.connection].name.is_empty()).expect("one that's in between");
    let mut h = opened("name-of-line", s.project()).unwrap();
    h.state_mut().show_diagram("where");
    h.run_steps(5);
    h.state_mut().point_out(&e.id);
    h.run_steps(5);
    let now = h.state().session().unwrap();
    assert_eq!((now.model().diagrams["where"].edges[&e.id].label_at, now.can_undo()), (e.label_at, None));
}

/// Only to be looked at, like `how_long_large_ones_take`.
#[test]
#[ignore]
fn how_long_frames_of_large_ones_take() {
    let mut s = large();
    for d in ["all", "where"] {
        let c = filled(s.model(), &s.model().diagrams[d], &mut counter(format!("{d}-")));
        s.run("Fill", None, c).unwrap();
    }
    let mut h = opened("large", s.project()).unwrap();
    let two = |h: &mut H, what: String| {
        let first = ms(|| h.run_steps(2)) / 2.0;
        h.run_steps(4);
        let mut all: Vec<f64> = (0..5).map(|_| ms(|| h.step())).collect();
        all.sort_by(f64::total_cmp);
        eprintln!("{what}: at first {first:.0} ms, then {:.1} ms", all[2]);
    };
    for p in PAGES {
        h.state_mut().turn_to(p);
        two(&mut h, format!("{p:?}"));
    }
    for d in ["all", "where", "wall"] {
        h.state_mut().show_diagram(d);
        two(&mut h, format!("diagram {d}"));
        h.state_mut().canvas.reset();
        two(&mut h, format!("diagram {d}, reset"));
        let at = s.model().diagrams[d].placements.values().find(|p| s.model().objects[&p.object].kind != ObjectKind::Node).unwrap().id.clone();
        h.state_mut().point_out(&at);
        h.run_steps(40);
        two(&mut h, format!("diagram {d}, one selected"));
        let tab = h.query_all_by_label_contains("Connections (").next().map(|n| n.rect().center());
        if let Some(at) = tab {
            support::click(&mut h, at);
            two(&mut h, format!("diagram {d}, its connections at the side"));
            let tab = h.get_by_label("Details").rect().center();
            support::click(&mut h, tab);
        }
    }
}

/// What's typed as a count counts when it's left, and not when the node is looked at the next time.
#[test]
fn a_typed_count_is_not_kept_for_later() {
    use egui::accesskit::Role;
    let s = shop();
    let mut h = opened("typed", s.project()).unwrap();
    h.state_mut().show_diagram("where");
    h.run_steps(5);
    let on = |o: &str| s.model().diagrams["where"].placements.values().find(|p| p.object == o).unwrap().clone();
    let count = |h: &H, o: &str| h.state().session().unwrap().model().objects[o].count;
    h.state_mut().point_out(&on("green").id);
    h.run_steps(40);
    let spin = h.get_all_by_role(Role::SpinButton).next().expect("how many there are").rect().center();
    support::click(&mut h, spin);
    support::key(&mut h, egui::Key::A, support::CTRL);
    support::write(&mut h, "7");
    // somewhere else, without Enter
    let api = on("api-1");
    let at = h.state().canvas.to_screen([api.x + api.width / 2.0, api.y + api.height * 0.9]);
    support::click(&mut h, at);
    h.run_steps(40);
    assert_eq!(h.state().selected_object().unwrap().id, "api-1");
    let after = count(&h, "green");
    h.state_mut().point_out(&on("db-1").id);
    h.run_steps(20);
    h.state_mut().point_out(&on("green").id);
    h.run_steps(20);
    assert_eq!(count(&h, "green"), after, "it was only looked at again. What was typed counted then: {after:?}");
    assert_eq!(after, Some(7), "what was typed is lost");
}

/// A file in which somebody changed some values by hand: other ids, odd numbers, lists that are shorter, and things that are gone.
fn spoiled(text: &str, d: &mut Dice, times: usize) -> String {
    let mut v: Value = serde_json::from_str(text).unwrap();
    let mut ids: Vec<String> = vec![];
    fn collect(v: &Value, ids: &mut Vec<String>) {
        match v {
            Value::Object(o) => { ids.extend(o.get("id").and_then(Value::as_str).map(String::from)); o.values().for_each(|v| collect(v, ids)); }
            Value::Array(l) => l.iter().for_each(|v| collect(v, ids)),
            _ => {}
        }
    }
    collect(&v, &mut ids);
    for _ in 0..times {
        // one at a time, so that no place is used after what it's in was changed
        let mut n = 0;
        fn count(v: &Value, n: &mut usize) { *n += 1; match v { Value::Object(o) => o.values().for_each(|v| count(v, n)), Value::Array(l) => l.iter().for_each(|v| count(v, n)), _ => {} } }
        count(&v, &mut n);
        let mut at = d.roll(n);
        fn nth<'a>(v: &'a mut Value, at: &mut usize) -> Option<&'a mut Value> {
            if *at == 0 { return Some(v); }
            *at -= 1;
            match v {
                Value::Object(o) => o.values_mut().find_map(|v| nth(v, at)),
                Value::Array(l) => l.iter_mut().find_map(|v| nth(v, at)),
                _ => None,
            }
        }
        let Some(x) = nth(&mut v, &mut at) else { continue };
        let k = d.roll(1000);
        match x {
            Value::String(s) => *s = match k % 4 { 0 => String::new(), 1 => "\u{202e}\u{1F980}".repeat(k), _ => ids[d.roll(ids.len())].clone() },
            Value::Number(_) => *x = [json!(0), json!(-1), json!(1e12), json!(4_294_967_295u32), json!(0.5), json!(-1e-12)][k % 6].clone(),
            Value::Object(o) if !o.is_empty() => { let key = o.keys().nth(k % o.len()).unwrap().clone(); o.remove(&key); }
            Value::Array(l) if !l.is_empty() => { let n = k % l.len(); if k.is_multiple_of(2) { l.truncate(n) } else { let c = l[n].clone(); l.push(c) } }
            Value::Bool(b) => *b = !*b,
            _ => {}
        }
    }
    v.to_string()
}

#[test]
fn files_that_somebody_spoiled_are_refused_or_do_no_harm() {
    let (mut read, mut refused) = (0, 0);
    for seed in 1..=rounds(400) {
        let mut d = dice(seed + from_seed());
        let mut s = shop();
        s.keep_version("V", "");
        let n = d.roll(5);
        some_deeds(&mut s, &mut d, n, "s");
        let times = 1 + d.roll(4);
        let text = spoiled(&s.project().to_file(), &mut d, times);
        match Session::read(&text) {
            Err(e) => { refused += 1; let _ = e.to_string(); }
            Ok(mut s) => {
                read += 1;
                looked_at(s.model());
                let before = s.model().clone();
                if let Some((what, _, c)) = deed(s.model(), &mut d, "after") {
                    let _ = s.run(what, None, c);
                }
                assert_eq!(s.model().problems(), vec![], "seed {seed}");
                if s.can_undo().is_some() {
                    s.undo();
                    assert!(*s.model() == before, "seed {seed}");
                }
                let again = Project::parse(&s.project().to_file()).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
                assert!(again.model == *s.model(), "seed {seed}");
            }
        }
    }
    eprintln!("{read} were read, {refused} refused");
}

#[test]
fn copies_of_a_landscape_have_all_of_it() {
    for seed in 1..=rounds(60) {
        let mut d = dice(seed + from_seed());
        let mut s = shop();
        let n = d.roll(25);
        some_deeds(&mut s, &mut d, n, "c");
        let copy = s.project().duplicate("Copy", &mut counter("n".into()), 5);
        whole(&copy, &format!("seed {seed}, a copy"));
        assert_eq!(told_plainly(s.model()), told_plainly(&copy.model), "seed {seed}");
        let lines = |m: &Model| m.diagrams.values().map(|d| (d.name.clone(), d.placements.len(), d.edges.len(), d.key.is_some())).collect::<Vec<_>>().into_iter().fold(BTreeMap::new(), |mut a: BTreeMap<_, usize>, x| { *a.entry(x).or_default() += 1; a });
        assert_eq!(lines(s.model()), lines(&copy.model), "seed {seed}");
        assert_eq!(s.model().environments.values().map(|e| &e.name).collect::<BTreeSet<_>>(), copy.model.environments.values().map(|e| &e.name).collect::<BTreeSet<_>>());
        assert_eq!((s.model().schema(), s.model().landscape.checks.notes.len()), (copy.model.schema(), copy.model.landscape.checks.notes.len()));
        let (sent, _) = for_a_server(s.project(), &[], true).unwrap();
        assert_eq!(sent.model.problems(), vec![], "seed {seed}, for a server");
        // two of it in one
        let c = copied_into(s.model(), &copy.model, &mut counter("into".into())).0;
        s.run("Import", None, c).unwrap_or_else(|e| panic!("seed {seed}: {e:?}"));
    }
}

/// Texts that are cut off or mixed up, for all that reads some.
#[test]
fn texts_that_are_cut_or_mixed_do_no_harm() {
    let s = shop();
    let m = s.model();
    let mut all: Vec<(String, String)> = m.diagrams.values().map(|d| ("c4".to_string(), mermaid_of(m, d))).collect();
    all.push(("c4".into(), mermaid_dynamic(m, &m.flows["buy"])));
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/architecture");
    fn files(d: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(d).unwrap().map(|e| e.unwrap().path()) {
            if e.is_dir() { files(&e, out) } else { out.push(e) }
        }
    }
    let mut found = vec![];
    files(&dir, &mut found);
    for f in found {
        let name = f.file_name().unwrap().to_string_lossy().to_string();
        if manifests::kind_of(&name).is_some() {
            all.push((name, std::fs::read_to_string(&f).unwrap()));
        }
    }
    let known: Vec<&str> = ["Cargo.toml", "go.mod", "pom.xml", "build.gradle", "Gemfile", "requirements.txt", "pyproject.toml", "a.csproj", "package.json"].to_vec();
    let empty = Project::empty("O", "O").model;
    let mut n = 0;
    for seed in 1..=rounds(1500) {
        let mut d = dice(seed + from_seed());
        let (name, text) = all[d.roll(all.len())].clone();
        let mut c: Vec<char> = text.chars().collect();
        for _ in 0..1 + d.roll(6) {
            if c.is_empty() { break }
            let (a, b) = (d.roll(c.len()), d.roll(c.len()));
            match d.roll(6) {
                0 => c.truncate(a),
                1 => c[a] = ['"', '(', ')', '{', '}', '\'', '\\', '\n', '\u{1F980}', '\u{d7}', '[', ']', '=', ',', '.', '<', '/', '\u{e9}'][d.roll(18)],
                2 => drop(c.remove(a)),
                3 => c.swap(a, b),
                4 => { let part: Vec<char> = c[a.min(b)..a.max(b)].iter().take(200).copied().collect(); let at = d.roll(c.len()); c.splice(at..at, part); }
                _ => c.insert(a, ['"', '(', '{', '\u{1F980}', '-', '\n'][d.roll(6)]),
            }
        }
        let text: String = c.into_iter().collect();
        n += 1;
        if name == "c4" {
            for m in [&empty, m] {
                let i = read_import(m, "", &text, Known::Update, &mut counter("i".into()), 1);
                if i.issues.is_empty() {
                    let all = i.finished(m, &mut counter("k".into()), 1);
                    if let Ok(after) = tried(m, &all, 1) {
                        // it's said before, and not by a model that isn't whole
                        assert!(after.problems().is_empty(), "seed {seed}: {:?}\n{text}", after.problems());
                    }
                }
            }
            for k in &known {
                let _ = manifests::read(k, &text);
            }
        } else {
            for k in known.iter().copied().chain([name.as_str()]) {
                let _ = manifests::read(k, &text);
            }
        }
    }
    eprintln!("{n} texts");
}

/// A flow can be on a deployment diagram, where a connection has several lines. A step that's made of one of them is about that one.
#[test]
fn a_step_of_a_flow_is_about_the_line_it_was_made_of() {
    let mut s = shop();
    let d = s.model().diagrams["where"].clone();
    let lines: Vec<Id> = d.edges.values().filter(|e| e.connection == "calls").map(|e| e.id.clone()).collect();
    assert_eq!(lines.len(), 2);
    let steps: Vec<Step> = lines.iter().enumerate().map(|(i, e)| {
        let flows::Suggestion::One(kind) = flows::suggest(s.model(), &d, std::slice::from_ref(e)) else { panic!("a line is enough") };
        Step { id: format!("s{i}"), title: "Asks".into(), detail: String::new(), kind, extra: Default::default() }
    }).collect();
    let f = Flow { id: "told".into(), name: "Told".into(), diagram: "where".into(), steps, ..Default::default() };
    s.run("Tell", None, vec![Command::Put { record: Record::Flow(Arc::new(f)) }]).unwrap();
    let f = &s.model().flows["told"];
    for (step, line) in f.steps.iter().zip(&lines) {
        assert_eq!(flows::trouble(s.model(), f, step), None, "the step was just made of {line}, and it's drawn");
        assert_eq!(flows::lit(s.model(), f, step).edges.keys().collect::<Vec<_>>(), [line]);
    }
}

/// Older apps say of a file of schema 1 that it's damaged if a group of diagrams is of the whole landscape, as they look for an object there.
#[test]
fn a_group_of_landscape_diagrams_needs_the_newer_schema() {
    let mut s = Session::new(Project::empty("Acme", "Shop"));
    let land = s.model().landscape.id.clone();
    s.run("Add", None, vec![put("diagram-group", json!({ "id": "maps", "name": "Maps", "scope": land })), put("diagram", json!({ "id": "all", "name": "All", "level": "landscape", "scope": land, "group": "maps" }))]).unwrap();
    s.run("Delete", None, vec![delete(Kind::Diagram, "all")]).unwrap();
    assert!(s.model().diagram_groups.contains_key("maps"));
    assert_eq!(s.model().schema(), 2);
}

/// What's drawn otherwise since the last version is told as a change.
#[test]
fn a_time_lapse_tells_of_kinds_and_counts() {
    use excalidraw_rs::architecture_ui::film::{Film, Moment};
    let mut s = shop();
    let moment = |s: &Session, n: usize| Moment { id: Some(format!("v{n}")), name: format!("V{n}"), notes: String::new(), author: String::new(), time: n as i64, model: Arc::new(s.model().clone()) };
    let mut all = vec![moment(&s, 0)];
    let picture = |s: &Session, d: &str| view::project(s.model(), &s.model().diagrams[d], &Files::new()).elements.iter().map(|e| (e.id.clone(), e.source_text().to_string())).collect::<Vec<_>>();
    let before = picture(&s, "where");
    s.run("Count", None, vec![patch(Kind::Object, "api-1", json!({ "count": 3 })), patch(Kind::Object, "green", json!({ "count": 4 }))]).unwrap();
    assert!(before != picture(&s, "where"), "it's seen on the diagram");
    all.push(moment(&s, 1));
    let film = Film::new("Acme", &all, &Default::default(), &Files::new());
    assert!(film.is_some_and(|f| f.chapters.last().unwrap().count.changed > 0), "the numbers on the diagram are others, and nothing is told of that");
}

/// Versions aren't looked at when a file is opened, so one that somebody spoiled is only met by what shows them.
#[test]
fn versions_that_are_not_whole_do_no_harm() {
    for seed in 1..=rounds(12) {
        let mut d = dice(seed + from_seed());
        let mut s = shop();
        s.keep_version("One", "");
        s.run("Rename", None, vec![patch(Kind::Object, "api", json!({ "name": "Gateway" }))]).unwrap();
        s.keep_version("Two", "");
        s.run("Less", None, vec![delete(Kind::Object, "site-2")]).unwrap();
        let mut p: Value = serde_json::from_str(&s.project().to_file()).unwrap();
        for v in p["versions"].as_array_mut().unwrap() {
            for _ in 0..6 {
                let other: Value = serde_json::from_str(&spoiled(&v["model"].to_string(), &mut d, 1)).unwrap();
                if serde_json::from_value::<Model>(other.clone()).is_ok() {
                    v["model"] = other;
                }
            }
            // nodes in a ring
            v["model"]["objects"]["cloud"]["parent"] = json!("blue");
        }
        let Ok(p) = Project::parse(&p.to_string()) else { continue };
        let Some(mut h) = opened(&format!("versions-{seed}"), &p) else { continue };
        h.state_mut().turn_to(Page::History);
        h.run_steps(6);
        h.state_mut().show_timelapse();
        h.run_steps(30);
        for i in 0..3 {
            if let Some(t) = h.state_mut().timelapse() {
                t.jump(i);
            }
            h.run_steps(20);
        }
        h.state_mut().end_timelapse();
        h.run_steps(2);
    }
}

/// A page or a diagram on which nothing moves asks for no other frame.
#[test]
fn all_is_at_rest_after_a_while() {
    let mut s = shop();
    s.keep_version("One", "");
    let mut h = opened("rest", s.project()).unwrap();
    let next = |h: &H| h.output().viewport_output.values().map(|v| v.repaint_delay).min().unwrap_or(std::time::Duration::MAX);
    let mut busy = vec![];
    for p in PAGES.into_iter().filter(|p| *p != Page::Diagram) {
        h.state_mut().turn_to(p);
        h.run_steps(120);
        if next(&h) < std::time::Duration::from_millis(900) {
            busy.push(format!("{p:?} {:?}", next(&h)));
        }
    }
    h.state_mut().prefs.motion = Some(excalidraw_rs::architecture_ui::motion::Amount::Little);
    for d in s.model().diagrams.keys() {
        h.state_mut().show_diagram(d);
        h.run_steps(120);
        if next(&h) < std::time::Duration::from_millis(900) {
            busy.push(format!("{d} {:?}", next(&h)));
        }
        let p = s.model().diagrams[d].placements.keys().next().unwrap().clone();
        h.state_mut().point_out(&p);
        h.run_steps(120);
        if next(&h) < std::time::Duration::from_millis(900) {
            busy.push(format!("{d}, one selected {:?}", next(&h)));
        }
    }
    assert!(busy.is_empty(), "{busy:?}");
}

/// While something glides to its place, a click on what's seen is a click on that.
#[test]
fn what_glides_is_found_where_it_is_seen() {
    let s = shop();
    let mut h = opened("glides", s.project()).unwrap();
    h.state_mut().show_diagram("apps");
    h.run_steps(60);
    let p = s.model().diagrams["apps"].placements.values().find(|p| p.object == "db").unwrap().clone();
    assert!(h.state_mut().carry_out("Move", vec![patch(Kind::Diagram, "apps", json!({ "placements": { &p.id: { "x": p.x + 900.0, "y": p.y + 300.0 } } }))]));
    h.run_steps(3);
    let now = h.state().canvas.time;
    let at = h.state().architecture.motion.seen_at(&p.id, now).expect("it's on its way");
    assert!((at[0] - p.x).abs() < 200.0, "{at:?}");
    let on_screen = h.state().canvas.to_screen([at[0] + at[2] / 2.0, at[1] + at[3] * 0.9]);
    support::click(&mut h, on_screen);
    assert_eq!(h.state().selected_object().map(|o| o.id.clone()).as_deref(), Some("db"), "it was seen there");
}

/// On a deployment diagram, what an instance needs is what the thing it's of needs.
#[test]
fn dependencies_of_an_instance_are_shown_where_it_runs() {
    let s = shop();
    let mut h = opened("reach", s.project()).unwrap();
    h.state_mut().show_diagram("where");
    h.run_steps(5);
    h.state_mut().show_reach("api-1", excalidraw_rs::architecture_ui::motion::ReachSide::Both);
    h.run_steps(5);
    let d = &s.model().diagrams["where"];
    let at = |o: &str| d.placements.values().find(|p| p.object == o).unwrap().id.clone();
    let lines: Vec<Id> = d.edges.values().filter(|e| e.from == at("api-1") || e.to == at("api-1")).map(|e| e.id.clone()).collect();
    assert!(!lines.is_empty());
    let levels = h.state().reach_levels();
    assert!(lines.iter().all(|l| levels.contains_key(l)), "lines at it {lines:?}, reached {levels:?}");
    assert_eq!(levels.get(&at("db-1")), Some(&1), "{levels:?}");
}

/// All of a diagram is copied to each other one, duplicated, and taken off, and all of that is taken back again.
#[test]
fn whole_diagrams_are_copied_duplicated_and_taken_off() {
    use egui::{Event, Key};
    let mut s = shop();
    let all: Vec<Id> = s.model().diagrams.keys().cloned().collect();
    for d in &all {
        s.run("Key", None, vec![patch(Kind::Diagram, d, json!({ "key": { "x": 0, "y": 2000 } }))]).unwrap();
    }
    let p = with_names_in_the_middle(s.project());
    let mut h = opened("copies", &p).unwrap();
    let mut other = opened("copies-2", &p.duplicate("Other", &mut counter("o".into()), 5)).unwrap();
    let plain = |h: &H| without_times(&{ let mut m = h.state().session().unwrap().model().clone(); for d in m.diagrams.values_mut() { Arc::make_mut(d).camera = None; } m });
    let show = |h: &mut H, d: &str| {
        h.state_mut().show_diagram(d);
        h.run_steps(4);
        support::press(h, Key::Escape);
    };
    let before = plain(&h);
    for from in &all {
        for to in &all {
            show(&mut h, from);
            support::key(&mut h, Key::A, support::CTRL);
            let text = h.state().ed.selection_scene().to_clipboard();
            show(&mut h, to);
            h.event(Event::Paste(text));
            h.run_steps(6);
            assert_eq!(h.state().session().unwrap().model().problems(), vec![], "{from} to {to}");
            h.state_mut().dialog = None;
            support::press(&mut h, Key::Escape);
            for _ in 0..5 {
                support::undo(&mut h);
            }
            assert!(plain(&h) == before, "{from} to {to}: undo leaves something");
        }
        for k in [Key::D, Key::Delete] {
            show(&mut h, from);
            support::key(&mut h, Key::A, support::CTRL);
            support::key(&mut h, k, if k == Key::D { support::CTRL } else { support::NONE });
            h.run_steps(6);
            assert_eq!(h.state().session().unwrap().model().problems(), vec![], "{from}, {k:?}");
            h.state_mut().dialog = None;
            for _ in 0..5 {
                support::undo(&mut h);
            }
            assert!(plain(&h) == before, "{from}, {k:?}: undo leaves something");
        }
    }
    // to another project
    let there = other.state().session().unwrap().model().diagrams.keys().cloned().collect::<Vec<_>>();
    for from in &all {
        show(&mut h, from);
        support::key(&mut h, Key::A, support::CTRL);
        let text = h.state().ed.selection_scene().to_clipboard();
        for to in &there {
            show(&mut other, to);
            other.event(Event::Paste(text.clone()));
            other.run_steps(4);
            let m = other.state().session().unwrap().model();
            assert_eq!(m.problems(), vec![], "{from} to another project's {to}");
            let again = Project::parse(&other.state().session().unwrap().project().to_file()).unwrap();
            assert!(again.model == *m);
        }
    }
}

/// Where things run is for everybody. A frame that gets wider for the name of a node is no change of somebody's diagram.
#[test]
fn a_node_can_be_renamed_beside_a_locked_system() {
    let mut s = shop();
    s.run("Lock", None, vec![patch(Kind::Object, "shop", json!({ "teams": ["t1"], "locked": true }))]).unwrap();
    let before = s.model().clone();
    let set = s.run("Rename", None, vec![patch(Kind::Object, "door", json!({ "name": "Gate" })), patch(Kind::Object, "blue", json!({ "count": 12, "name": "Blue, with a name that is somewhat longer than all that is on it, and longer still" }))]).unwrap();
    let e = locks::locks(&before, s.model(), &set, &BTreeSet::new());
    assert!(e.is_ok(), "nothing of the system was changed: {e:?}");
}

/// Where things run, one connection may be drawn between several. The eye at the side is about all of them.
#[test]
fn the_eye_is_about_all_lines_of_a_connection() {
    let s = shop();
    let d = &s.model().diagrams["where"];
    let lines = |d: &Diagram, c: &str| d.edges.values().filter(|e| e.connection == c).count();
    let (c, n) = d.edges.values().map(|e| (e.connection.clone(), lines(d, &e.connection))).max_by_key(|x| x.1).unwrap();
    assert!(n > 1, "one that's drawn several times");
    let edge = d.edges.values().find(|e| e.connection == c).unwrap();
    let (object, name) = (d.placements[&edge.from].object.clone(), s.model().connections[&c].name.clone());
    let mut h = opened("eye", s.project()).unwrap();
    h.state_mut().show_diagram("where");
    h.run_steps(5);
    assert!(h.state_mut().carry_out("Hide", vec![Command::Hide { diagram: "where".into(), edge: edge.id.clone() }]));
    let place = d.placements.values().find(|p| p.object == object).unwrap().id.clone();
    h.state_mut().point_out(&place);
    h.run_steps(5);
    let tab = h.query_all_by_label_contains("Connections (").next().expect("the tab at the side");
    tab.click();
    h.run_steps(5);
    let count = |h: &H| lines(&h.state().session().unwrap().model().diagrams["where"], &c);
    let press = |h: &mut H, word: &str| {
        let all: Vec<_> = h.query_all_by_label_contains(word).collect();
        let one = all.iter().find(|n| n.accesskit_node().label().is_some_and(|l| l.contains(&name) && l.contains("this diagram")));
        one.unwrap_or_else(|| panic!("no {word} for {name}")).click();
        drop(all);
        h.run_steps(5);
    };
    assert_eq!(count(&h), n - 1);
    press(&mut h, "Take ");
    assert_eq!(count(&h), 0, "all of them are off");
    press(&mut h, "Show ");
    assert_eq!(count(&h), n, "and on again, also the one that was off before");
}

/// A graphics card takes pictures up to a size, and a film's are no larger.
#[test]
fn a_film_goes_by_what_the_graphics_card_takes() {
    let mut s = shop();
    let moment = |s: &Session, n: usize| excalidraw_rs::architecture_ui::film::Moment { id: Some(format!("v{n}")), name: format!("V{n}"), notes: String::new(), author: String::new(), time: n as i64, model: Arc::new(s.model().clone()) };
    let first = moment(&s, 0);
    let big = s.model().diagrams["apps"].placements.values().next().unwrap().clone();
    let (big, object) = (big.id, big.object);
    s.run("Large", None, vec![patch(Kind::Diagram, "apps", json!({ "placements": { &big: { "width": 9000.0, "height": 200.0 } } })), patch(Kind::Object, &object, json!({ "name": "Large" }))]).unwrap();
    let film = excalidraw_rs::architecture_ui::film::Film::new("Acme", &[first, moment(&s, 1)], &Default::default(), &Files::new()).unwrap();
    for most in [256u32, 2048] {
        let mut sprites = excalidraw_rs::architecture_ui::film::Sprites::new(Files::new());
        sprites.most = most;
        let mut paper = Largest(0);
        for i in 0..12 {
            film.draw(film.length * i as f64 / 12.0, egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 900.0)), &mut paper, &mut sprites, false);
        }
        assert!((1..=most).contains(&paper.0), "{} for {most}", paper.0);
    }
}

/// Only notes how large the pictures are.
struct Largest(u32);

impl excalidraw_rs::architecture_ui::film::Paper for Largest {
    fn dots(&self) -> f32 {
        2.0
    }
    fn picture(&mut self, s: &std::rc::Rc<excalidraw_rs::architecture_ui::film::Sprite>, _: egui::Pos2, _: f32, _: f32) {
        self.0 = self.0.max(s.region.w).max(s.region.h);
    }
    fn line(&mut self, _: &[egui::Pos2], _: f32, _: egui::Color32) {}
    fn ring(&mut self, _: egui::Rect, _: f32, _: f32, _: egui::Color32) {}
    fn area(&mut self, _: egui::Rect, _: f32, _: egui::Color32) {}
}
