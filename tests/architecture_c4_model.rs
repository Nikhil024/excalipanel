//! What C4 has besides systems, apps and components, in the model: the rules, what follows from what, and what's written and read.

use excalidraw_rs::architecture::dynamic::{self, Told};
use excalidraw_rs::architecture::overlay::{About, Facet, Overlay};
use excalidraw_rs::architecture::*;
use excalidraw_rs::model::Files;
use serde_json::json;
use std::collections::BTreeSet;
use std::sync::Arc;

fn put(kind: &str, v: serde_json::Value) -> Command {
    Command::Put { record: serde_json::from_value(json!({ kind: v })).unwrap() }
}

fn patch(kind: Kind, id: &str, v: serde_json::Value) -> Command {
    Command::Patch { kind, id: id.into(), fields: v.as_object().unwrap().clone() }
}

fn delete(kind: Kind, id: &str) -> Command {
    Command::Delete { kind, id: id.into() }
}

fn counter(name: &'static str) -> impl FnMut() -> Id {
    let mut n = 0;
    move || {
        n += 1;
        format!("{name}{n}")
    }
}

/// Two domains; a shop with a website, an API and a database, all of it running in Live, and some of it in Staging.
fn shop() -> Session {
    let mut s = Session::new(Project::empty("Acme", "Commerce"));
    let root = s.model().domains.values().next().unwrap().clone();
    let o = |id: &str, name: &str, kind: &str, parent: &str, domain: &str| put("object", json!({ "id": id, "name": name, "kind": kind, "parent": parent, "domain": domain }));
    let on = |id: &str, of: &str, name: &str, node: &str, place: &str| put("object", json!({ "id": id, "name": name, "kind": "instance", "of": of, "parent": node, "domain": place }));
    let line = |id: &str, name: &str, a: &str, b: &str| put("connection", json!({ "id": id, "name": name, "from": a, "to": b }));
    let r = root.root.as_str();
    let all = vec![
        put("domain", json!({ "id": "ware", "name": "Warehouse", "root": "ware-root", "order": 1.0 })),
        put("object", json!({ "id": "ware-root", "name": "Warehouse", "kind": "root", "domain": "ware" })),
        o("ann", "Ann", "actor", r, &root.id), o("shop", "Shop", "system", r, &root.id), o("stock", "Stock", "system", "ware-root", "ware"),
        o("site", "Website", "app", "shop", &root.id), o("api", "API", "app", "shop", &root.id), o("db", "Orders", "store", "shop", &root.id), o("cart", "Cart", "component", "api", &root.id),
        put("technology", json!({ "id": "pg", "name": "PostgreSQL", "icon": "postgresql" })),
        patch(Kind::Object, "db", json!({ "technologies": ["pg"], "tags": [] })),
        line("asks", "Asks", "ann", "shop"), line("tells", "Tells", "shop", "stock"), line("calls", "Calls", "site", "api"), line("keeps", "Reads and writes", "api", "db"),
        put("environment", json!({ "id": "live", "name": "Live", "color": "#2f9e44" })), put("environment", json!({ "id": "staging", "name": "Staging", "order": 1.0 })),
        o("cloud", "Cloud", "node", "live", "live"), o("blue", "Blue", "node", "cloud", "live"), o("green", "Green", "node", "cloud", "live"), o("door", "Door", "infrastructure", "cloud", "live"),
        o("box", "Test box", "node", "staging", "staging"),
        on("site-1", "site", "Website", "blue", "live"), on("api-1", "api", "API", "blue", "live"), on("site-2", "site", "Website", "green", "live"), on("api-2", "api", "API", "green", "live"), on("db-1", "db", "Orders", "cloud", "live"),
        on("site-t", "site", "Website", "box", "staging"),
        line("in-1", "Lets in", "door", "site-1"),
    ];
    s.run("Prepare", None, all).unwrap();
    s
}

fn does(s: &mut Session, c: Vec<Command>) -> ChangeSet {
    s.run("Change", None, c).unwrap_or_else(|e| panic!("{e:?}"))
}

/// The code and the words of why it can't be done.
fn why(s: &Session, c: Vec<Command>) -> (Code, String) {
    let e = would(s.model(), &c, 1).expect_err("it can't be done");
    (e.code, e.message)
}

fn diagram(s: &mut Session, id: &str, level: &str, scope: &str, environment: Option<&str>) -> Arc<Diagram> {
    does(s, vec![put("diagram", json!({ "id": id, "name": id, "level": level, "scope": scope, "environment": environment }))]);
    let c = filled(s.model(), &s.model().diagrams[id], &mut counter("p"));
    does(s, c);
    s.model().diagrams[id].clone()
}

fn on(m: &Model, d: &Diagram) -> BTreeSet<Id> {
    d.placements.values().map(|p| p.object.clone()).filter(|o| m.objects.contains_key(o)).collect()
}

fn set(l: &[&str]) -> BTreeSet<Id> {
    l.iter().map(|s| s.to_string()).collect()
}

/// The lines, as what they stand for and what they're drawn between.
fn lines(m: &Model, d: &Diagram) -> BTreeSet<(String, String, String)> {
    d.edges.values().map(|e| (m.connections[&e.connection].id.clone(), d.placements[&e.from].object.clone(), d.placements[&e.to].object.clone())).collect()
}

fn line(a: &str, b: &str, c: &str) -> (String, String, String) {
    (a.into(), b.into(), c.into())
}

#[test]
fn a_landscape_diagram_is_of_all_domains() {
    let mut s = shop();
    let land = s.model().landscape.id.clone();
    let d = diagram(&mut s, "all", "landscape", &land, None);
    assert_eq!(on(s.model(), &d), set(&["ann", "shop", "stock"]));
    assert_eq!(lines(s.model(), &d), [line("asks", "ann", "shop"), line("tells", "shop", "stock")].into());
    // nothing overlaps
    let all: Vec<&Placement> = d.placements.values().collect();
    for (i, a) in all.iter().enumerate() {
        assert!(all[i + 1..].iter().all(|b| a.x + a.width <= b.x || b.x + b.width <= a.x || a.y + a.height <= b.y || b.y + b.height <= a.y));
    }
    assert!(filled(s.model(), &d, &mut counter("q")).is_empty(), "it's full");
    // it has no apps, and it's of nothing else
    let place = |o: &str| Command::Place { diagram: "all".into(), placement: Placement { id: "new".into(), object: o.into(), width: 10.0, height: 10.0, ..Default::default() } };
    assert_eq!(why(&s, vec![place("api")]).0, Code::WrongTarget);
    assert_eq!(why(&s, vec![place("cloud")]).0, Code::WrongTarget);
    let (code, text) = why(&s, vec![put("diagram", json!({ "id": "x", "name": "X", "level": "app", "scope": land }))]);
    assert_eq!(code, Code::WrongTarget);
    assert!(text.contains("landscape diagram"), "{text}");
    // without the domain what was in it is gone from there too, and the diagram stays
    does(&mut s, vec![delete(Kind::Domain, "ware")]);
    assert_eq!(on(s.model(), &s.model().diagrams["all"]), set(&["ann", "shop"]));
}

#[test]
fn code_is_in_a_component_or_right_in_an_app() {
    let mut s = shop();
    let d = s.model().objects["api"].domain.clone();
    let code = |id: &str, name: &str, parent: &str| put("object", json!({ "id": id, "name": name, "kind": "code", "subtype": "class", "parent": parent, "domain": d }));
    does(&mut s, vec![code("basket", "Basket", "cart"), code("page", "Page", "site")]);
    assert!(s.model().code_beside_components().is_empty());
    does(&mut s, vec![code("main", "Main", "api")]);
    assert_eq!(s.model().code_beside_components().iter().map(|o| o.id.as_str()).collect::<Vec<_>>(), ["main"], "that's for the health check");
    assert_eq!(why(&s, vec![code("x", "X", "shop")]).0, Code::WrongTarget);
    assert_eq!(why(&s, vec![code("x", "basket", "cart")]).0, Code::DuplicateName);
    assert_eq!(why(&s, vec![patch(Kind::Object, "basket", json!({ "subtype": "database" }))]).0, Code::InvalidField);
    let c = diagram(&mut s, "inside", "code", "cart", None);
    assert_eq!(on(s.model(), &c), set(&["basket"]));
    assert_eq!(why(&s, vec![put("diagram", json!({ "id": "y", "name": "Y", "level": "code", "scope": "shop" }))]).0, Code::WrongTarget);
    // what's drawn in between is what code in there is connected with
    does(&mut s, vec![put("connection", json!({ "id": "reads", "name": "Reads", "from": "basket", "to": "db" }))]);
    let g = Graph::new(s.model());
    assert!(dependencies(s.model(), &g, "api").iter().any(|d| d.connection.id == "reads" && d.lower), "it's one of the app too");
}

#[test]
fn instances_follow_what_they_are_of() {
    let mut s = shop();
    let names = |s: &Session| ["api-1", "api-2"].map(|i| s.model().objects[i].name.clone());
    does(&mut s, vec![patch(Kind::Object, "api", json!({ "name": "Gateway" }))]);
    assert_eq!(names(&s), ["Gateway", "Gateway"]);
    // that isn't noted for each of them
    let e = s.project().journal.last().unwrap();
    assert_eq!(e.changes.iter().map(|c| c.subject.id.as_str()).collect::<Vec<_>>(), ["api"], "{:?}", e.changes);
    assert!(s.undo().is_some() || s.model().objects["api"].name == "API");
    assert_eq!(names(&s), ["API", "API"]);
    let (_, text) = why(&s, vec![patch(Kind::Object, "api-1", json!({ "name": "Mine" }))]);
    assert!(text.contains("Rename that"), "{text}");
    // whatever name one comes with, it's called like the app
    does(&mut s, vec![put("object", json!({ "id": "api-t", "name": "?", "kind": "instance", "of": "api", "parent": "box", "domain": "staging" }))]);
    assert_eq!(s.model().objects["api-t"].name, "API");
    // without the app there are no instances, and it says so
    let set = does(&mut s, vec![delete(Kind::Object, "api")]);
    let gone: BTreeSet<&str> = set.changes.iter().filter(|c| c.after.is_none()).map(|c| c.id.as_str()).collect();
    assert!(["api", "cart", "api-1", "api-2", "api-t", "calls", "keeps"].iter().all(|i| gone.contains(i)), "{gone:?}");
    s.undo();
    assert!(s.model().objects.contains_key("api-2"));
    // an environment takes its nodes along, and leaves the apps
    does(&mut s, vec![delete(Kind::Environment, "live")]);
    assert!(s.model().objects.contains_key("api") && !s.model().objects.contains_key("cloud") && !s.model().objects.contains_key("api-1") && s.model().objects.contains_key("site-t"));
}

#[test]
fn where_things_run_has_its_rules() {
    let s = shop();
    let i = |of: &str, parent: &str, place: &str| vec![put("object", json!({ "id": "n", "name": "n", "kind": "instance", "of": of, "parent": parent, "domain": place }))];
    for (c, words) in [
        (i("ann", "blue", "live"), "has no instances"), (i("cart", "blue", "live"), "has no instances"), (i("api", "live", "live"), "on a node"), (i("api", "door", "live"), "can't be in"),
        (i("api", "blue", "staging"), "isn't in the environment of"), (vec![patch(Kind::Object, "api", json!({ "count": 2 }))], "no count"), (vec![patch(Kind::Object, "blue", json!({ "count": 0 }))], "at least one"),
        (vec![put("connection", json!({ "id": "c", "from": "site-1", "to": "api-1" }))], "themselves"), (vec![put("connection", json!({ "id": "c", "from": "door", "to": "api" }))], "isn't in an environment"),
        (vec![put("connection", json!({ "id": "c", "from": "door", "to": "box" }))], "from one environment to another"), (vec![put("environment", json!({ "id": "e", "name": "live" }))], "already an environment"),
        (vec![put("object", json!({ "id": "n", "name": "Blue", "kind": "node", "parent": "cloud", "domain": "live" }))], "already has"),
    ] {
        let (_, text) = why(&s, c);
        assert!(text.contains(words), "{words}: {text}");
    }
    // a node can go into another one, with what's on it
    let mut s = s;
    does(&mut s, vec![Command::Move { object: "blue".into(), parent: "green".into() }]);
    assert_eq!(s.model().nodes_of("api-1"), "Cloud / Green / Blue");
    does(&mut s, vec![Command::Move { object: "blue".into(), parent: "live".into() }]);
    assert_eq!(s.model().objects["blue"].parent.as_deref(), Some("live"));
}

#[test]
fn lines_between_instances_are_those_of_the_model() {
    let mut s = shop();
    let d = diagram(&mut s, "where", "deployment", "shop", Some("live"));
    assert_eq!(on(s.model(), &d), set(&["cloud", "blue", "green", "door", "site-1", "api-1", "site-2", "api-2", "db-1"]));
    // each site with the API next to it, both of these with the only database
    let expected = [line("calls", "site-1", "api-1"), line("calls", "site-2", "api-2"), line("keeps", "api-1", "db-1"), line("keeps", "api-2", "db-1"), line("in-1", "door", "site-1")];
    assert_eq!(lines(s.model(), &d), expected.into());
    assert_eq!(s.model().connections.len(), 5, "nothing is copied");
    // nodes go around what's on them
    let place = |o: &str| d.placements.values().find(|p| p.object == o).unwrap();
    for (inner, outer) in [("site-1", "blue"), ("api-1", "blue"), ("blue", "cloud"), ("db-1", "cloud"), ("door", "cloud")] {
        let (i, o) = (place(inner), place(outer));
        assert!(i.x > o.x && i.y > o.y && i.x + i.width < o.x + o.width && i.y + i.height < o.y + o.height, "{inner} in {outer}");
    }
    assert!(refit(s.model()).is_empty());
    // without the connection there's none of its lines
    does(&mut s, vec![delete(Kind::Connection, "calls")]);
    assert_eq!(s.model().diagrams["where"].edges.len(), 3);
    s.undo();
    // the same is written the same
    let text = s.text();
    let again = Session::read(&text).unwrap();
    assert_eq!((again.model(), again.text()), (s.model(), text));
}

#[test]
fn environments_are_compared_and_copied() {
    let mut s = shop();
    let table = |m: &Model| compared(m, &Graph::new(m), None).into_iter().map(|c| (c.object, c.cells)).collect::<Vec<_>>();
    let t = table(s.model());
    let of = |o: &str| t.iter().find(|x| x.0 == o).unwrap().1.clone();
    assert_eq!(of("site"), [Cell::Runs(vec!["site-1".into(), "site-2".into()]), Cell::Runs(vec!["site-t".into()])]);
    assert_eq!(of("api")[1], Cell::Missing);
    assert_eq!(of("stock"), [Cell::Nowhere, Cell::Nowhere]);
    assert!(!t.iter().any(|x| x.0 == "shop" || x.0 == "ann"), "its parts run, and people don't");
    // the whole system on a node has its parts there too
    does(&mut s, vec![put("object", json!({ "id": "shop-t", "name": "", "kind": "instance", "of": "shop", "parent": "box", "domain": "staging" }))]);
    let t = table(s.model());
    assert_eq!(t.iter().find(|x| x.0 == "api").unwrap().1[1], Cell::Within(vec!["shop-t".into()]));
    let (id, c) = copied_environment(s.model(), "live", "Test", &mut counter("c")).unwrap();
    does(&mut s, c);
    let m = s.model();
    let count = |e: &str| m.objects.values().filter(|o| o.domain == e).count();
    assert_eq!((count(&id), m.environments[&id].name.as_str()), (count("live"), "Test"));
    assert_eq!(m.total_count("api-1"), 1);
    does(&mut s, vec![patch(Kind::Object, "cloud", json!({ "count": 2 })), patch(Kind::Object, "blue", json!({ "count": 3 })), patch(Kind::Object, "api-1", json!({ "count": 4 }))]);
    assert_eq!(s.model().total_count("api-1"), 24);
}

#[test]
fn a_copy_of_all_of_it_is_whole() {
    let mut s = shop();
    let land = s.model().landscape.id.clone();
    diagram(&mut s, "all", "landscape", &land, None);
    diagram(&mut s, "where", "deployment", "shop", Some("live"));
    does(&mut s, vec![put("diagram-group", json!({ "id": "maps", "name": "Maps", "scope": land })), patch(Kind::Diagram, "all", json!({ "group": "maps" }))]);
    let copy = s.project().duplicate("Copy", &mut counter("n"), 5);
    let m = &copy.model;
    assert_eq!(m.problems(), vec![]);
    let old: BTreeSet<&Id> = s.model().objects.keys().chain(s.model().diagrams.keys()).chain(s.model().environments.keys()).collect();
    assert!(m.objects.keys().chain(m.diagrams.keys()).chain(m.environments.keys()).all(|i| !old.contains(i)));
    assert!(m.diagrams.values().any(|d| d.scope == m.landscape.id && !d.placements.is_empty()));
    assert!(m.objects.values().filter(|o| o.kind == ObjectKind::Instance).all(|o| m.objects[o.of.as_ref().unwrap()].name == o.name));
    // into another landscape that has a Live of its own
    let (c, ids) = copied_into(s.model(), m, &mut counter("into"));
    does(&mut s, c);
    assert_eq!(s.model().environments.len(), 4);
    assert!(!ids.contains_key(&m.landscape.id), "the landscape itself isn't copied");
}

#[test]
fn proposals_merge_with_instances() {
    let mut s = shop();
    let d = s.new_draft("Rename", "");
    s.show(Showing::Draft(d.clone())).unwrap();
    does(&mut s, vec![patch(Kind::Object, "api", json!({ "caption": "Takes orders" })), patch(Kind::Object, "blue", json!({ "count": 2 }))]);
    s.show(Showing::Current).unwrap();
    // meanwhile it got another name, and another instance
    does(&mut s, vec![patch(Kind::Object, "api", json!({ "name": "Gateway" })), put("object", json!({ "id": "api-t", "name": "", "kind": "instance", "of": "api", "parent": "box", "domain": "staging" }))]);
    let draft = s.project().drafts.iter().find(|x| x.id == d).unwrap().clone();
    let m = merge::merge(&draft, s.model(), &Default::default());
    assert!(m.conflicts.is_empty(), "{:?}", m.conflicts);
    assert!(["api-1", "api-2", "api-t"].iter().all(|i| m.model.objects[*i].name == "Gateway"));
    assert_eq!((m.model.objects["api"].caption.as_str(), m.model.objects["blue"].count), ("Takes orders", Some(2)));
    assert!(m.model.problems().is_empty());
}

#[test]
fn a_kind_is_only_suggested() {
    let mut s = shop();
    assert_eq!(suggested(s.model(), &s.model().objects["db"]), Some(Subtype::Database));
    assert!(s.model().objects["db"].subtype.is_none());
    does(&mut s, vec![patch(Kind::Object, "db", json!({ "subtype": "database" }))]);
    assert_eq!(suggested(s.model(), &s.model().objects["db"]), None, "it's said now");
    // an instance looks like what it's of, and is found by it
    let m = s.model();
    assert_eq!(view::type_name(m, &m.objects["db-1"]), "Database instance");
    let look = Overlay { focus: [Facet::new(About::Type, "database")].into(), ..Default::default() };
    let fits: BTreeSet<Id> = m.objects.values().filter(|o| look.fits_object(m, o)).map(|o| o.id.clone()).collect();
    assert_eq!(fits, set(&["db", "db-1"]));
    // with another kind of object it doesn't fit any more
    does(&mut s, vec![patch(Kind::Object, "db", json!({ "kind": "app" }))]);
    assert_eq!(s.model().objects["db"].subtype, None);
}

#[test]
fn the_key_has_what_is_there() {
    let mut s = shop();
    let d = diagram(&mut s, "apps", "app", "shop", None);
    let names = |m: &Model, look: &Overlay| view::entries(m, &m.diagrams["apps"], look).into_iter().map(|e| e.words).collect::<Vec<_>>();
    let none = Overlay::default();
    assert_eq!(names(s.model(), &none), ["App", "Store", "Connection"]);
    does(&mut s, vec![patch(Kind::Object, "db", json!({ "subtype": "database", "status": "future" })), patch(Kind::Connection, "keeps", json!({ "status": "future" }))]);
    let now = names(s.model(), &none);
    assert!(now.iter().any(|t| t == "Database") && now.iter().any(|t| t.contains("dashed outline")) && !now.iter().any(|t| t == "Store"), "{now:?}");
    let land = s.model().landscape.id.clone();
    does(&mut s, vec![patch(Kind::Landscape, &land, json!({ "words": "c4" }))]);
    let now = names(s.model(), &none);
    assert!(now.iter().any(|t| t == "Container") && now.iter().any(|t| t == "Relationship"), "{now:?}");
    let look = Overlay { focus: [Facet::status(Status::Future)].into(), ..Default::default() };
    assert!(names(s.model(), &look).len() >= now.len(), "what's in focus is told as well");
    let k = view::key_place(&d);
    assert!(d.placements.values().all(|p| p.y + p.height < k.y), "it's below all else");
    assert_eq!(s.model().schema(), 2);
}

#[test]
fn it_goes_out_and_comes_back() {
    let mut s = shop();
    diagram(&mut s, "where", "deployment", "shop", Some("live"));
    let m = s.model().clone();
    // our own format
    let x = Export { model: &m, project: "p", revision: 1, label: String::new(), scope: Scope::Landscape, redact: false, time: 1 }.run().unwrap();
    let text = serde_json::to_string(&x).unwrap();
    assert!(text.contains("\"version\":2") && text.contains("\"environments\""));
    let empty = Project::empty("Other", "Other").model;
    let i = read_import(&empty, "", &text, Known::Update, &mut counter("i"), 1);
    assert!(i.issues.is_empty(), "{:?}", i.issues);
    let after = tried(&empty, &i.commands, 1).unwrap();
    let count = |m: &Model, k: ObjectKind| m.objects.values().filter(|o| o.kind == k).count();
    for k in [ObjectKind::App, ObjectKind::Node, ObjectKind::Infrastructure, ObjectKind::Instance] {
        assert_eq!(count(&after, k), count(&m, k), "{k:?}");
    }
    assert_eq!(after.environments.len(), 2);
    // Mermaid
    let text = mermaid_of(&m, &m.diagrams["where"]);
    assert!(text.starts_with("C4Deployment") && text.contains("Deployment_Node(") && text.contains("Container"), "{text}");
    // by itself nobody knows what system these are in
    let i = read_import(&empty, "", &text, Known::Update, &mut counter("j"), 1);
    assert!(i.issues.iter().all(|i| i.message.contains("isn't in any system")) && !i.issues.is_empty(), "{:?}", i.issues);
    diagram(&mut s, "apps", "app", "shop", None);
    let text = format!("```mermaid\n{}```\n\n```mermaid\n{text}```\n", mermaid_of(s.model(), &s.model().diagrams["apps"]));
    let i = read_import(&empty, "", &text, Known::Update, &mut counter("j"), 1);
    assert!(i.issues.is_empty(), "{:?}\n{text}", i.issues);
    let after = tried(&empty, &i.finished(&empty, &mut counter("k"), 1), 1).unwrap();
    assert_eq!([ObjectKind::App, ObjectKind::Store, ObjectKind::Instance, ObjectKind::Infrastructure].map(|k| count(&after, k)), [2, 1, 5, 1], "{text}");
    assert_eq!(after.connections.values().filter(|c| c.name == "Calls").count(), 1);
    assert!(after.environments.values().any(|e| e.name == "Live"));
    // tables have them in columns of their own, behind those there were
    let g = Graph::new(&m);
    let csv = objects_csv(&m, &g, &Scope::Landscape, false).unwrap();
    let (first, rest) = csv.split_once('\n').unwrap();
    assert!(first.trim_end().ends_with("subtype,environment,instance_of,count,link"), "{first}");
    assert!(rest.lines().any(|l| l.contains("api-1") && l.contains("Live")), "{rest}");
    // documentation tells of it
    let r = report::report(&m, &g, &Scope::Landscape, false).unwrap();
    let md = r.markdown();
    assert!(md.contains("Deployment") && md.contains("Runs on") && md.contains("Cloud / Blue"), "{md}");
}

#[test]
fn flows_are_diagrams_of_their_own() {
    let p = excalidraw_rs::architecture_ui::example();
    let m = &p.model;
    let f = m.flows.values().max_by_key(|f| flows::all(&f.steps).len()).unwrap();
    let files = Files::new();
    let texts = |how: Told| dynamic::told(m, f, how, &files).unwrap().elements.iter().map(|e| e.source_text().replace('\n', " ")).filter(|t| !t.is_empty()).collect::<Vec<_>>();
    let (a, b) = (texts(Told::Dynamic), texts(Told::Sequence));
    for s in flows::all(&f.steps) {
        if let StepKind::Message { .. } = s.kind {
            assert!(a.iter().any(|t| t.contains(&s.title)), "{} in {a:?}", s.title);
            assert!(b.iter().any(|t| t.contains(&s.title)), "{} in {b:?}", s.title);
        }
    }
    assert!(dynamic::told(m, f, Told::OnDiagram, &files).is_none());
    let text = mermaid_dynamic(m, f);
    assert!(text.starts_with("C4Dynamic") && text.contains("Rel(web_shop, orders_api, \"3. "), "{text}");
    let i = read_import(&Project::empty("Other", "Other").model, "", &text, Known::Update, &mut counter("d"), 1);
    assert!(i.issues.is_empty(), "{:?}\n{text}", i.issues);
}

/// Files from before are written as they were, to the letter.
#[test]
fn what_uses_nothing_new_is_written_as_before() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/architecture/templates");
    let mut seen = 0;
    for f in std::fs::read_dir(dir).unwrap().map(|f| f.unwrap().path()).filter(|f| f.extension().is_some_and(|e| e == "excalipanel")) {
        let text = std::fs::read_to_string(&f).unwrap();
        if text.contains("\"schema\": 1,") {
            assert!(Project::parse(&text).unwrap().to_file().trim_end() == text.trim_end(), "{f:?}");
            seen += 1;
        }
    }
    assert!(seen >= 10, "{seen}");
}

/// What a team has locked, others don't change by way of what runs, and where it runs is for everybody.
#[test]
fn locks_hold_for_instances() {
    let mut s = shop();
    does(&mut s, vec![put("team", json!({ "id": "t", "name": "Orders" })), patch(Kind::Object, "api", json!({ "teams": ["t"], "locked": true }))]);
    let ask = |c: Vec<Command>| {
        let set = would(s.model(), &c, 1).unwrap();
        locks::locks(s.model(), &tried(s.model(), &c, 1).unwrap(), &set, &BTreeSet::new())
    };
    assert!(ask(vec![patch(Kind::Object, "api", json!({ "name": "Mine" }))]).is_err());
    assert!(ask(vec![patch(Kind::Object, "api-1", json!({ "count": 2 }))]).is_ok());
    assert!(ask(vec![patch(Kind::Object, "site", json!({ "name": "Front" }))]).is_ok(), "its instances follow without a word");
}

/// Whatever an environment is called, it's the same one once the diagram was read again.
#[test]
fn environments_with_odd_names_are_read_back() {
    let mut s = shop();
    diagram(&mut s, "where", "deployment", "shop", Some("staging"));
    diagram(&mut s, "apps", "app", "shop", None);
    let names = ["Live (EU)", "(EU) Live", "Live (EU) (2)", "a) b", "(", ":-)", "Live; \"old\" #1", "Live", "Stage-1", "%% environment: \"x\"", "\\\"", "Ünï (\u{1F980})"];
    for name in names {
        for title in ["Where", "Live", "Staging of the shop", "Where (Live)", name, "Where %% (x"] {
            let live = if name == "Live" { "Other" } else { "Live" };
            does(&mut s, vec![patch(Kind::Environment, "staging", json!({ "name": "Not yet" })), patch(Kind::Environment, "live", json!({ "name": live }))]);
            does(&mut s, vec![patch(Kind::Environment, "staging", json!({ "name": name })), patch(Kind::Diagram, "where", json!({ "name": title }))]);
            let m = s.model();
            let text = format!("```mermaid\n{}```\n\n```mermaid\n{}```\n", mermaid_of(m, &m.diagrams["apps"]), mermaid_of(m, &m.diagrams["where"]));
            let empty = Project::empty("Other", "Other").model;
            let i = read_import(&empty, "", &text, Known::Update, &mut counter("i"), 1);
            assert!(i.issues.is_empty(), "{:?}\n{text}", i.issues);
            let after = tried(&empty, &i.finished(&empty, &mut counter("j"), 1), 1).unwrap();
            assert_eq!(after.environments.values().map(|e| e.name.as_str()).collect::<Vec<_>>(), [name], "“{title}”\n{text}");
            // and it stays the same however often that's done
            let d = after.diagrams.values().find(|d| d.level == Level::Deployment).unwrap();
            let again = mermaid_of(&after, d);
            assert_eq!(again.lines().nth(1), text.lines().rfind(|l| l.trim_start().starts_with("title")), "the title doesn't get longer");
        }
    }
}

/// Somebody deletes a domain in a proposal, and somebody else puts something into it meanwhile, also deeper inside.
#[test]
fn a_domain_that_is_deleted_in_a_proposal_can_go_with_what_came_since() {
    let mut s = shop();
    let id = s.new_draft("No warehouse", "");
    s.show(Showing::Draft(id.clone())).unwrap();
    does(&mut s, vec![delete(Kind::Domain, "ware")]);
    s.show(Showing::Current).unwrap();
    let o = |id: &str, kind: &str, parent: &str, domain: &str| put("object", json!({ "id": id, "name": id, "kind": kind, "parent": parent, "domain": domain }));
    does(&mut s, vec![o("shelves", "app", "stock", "ware"), o("mail", "system", "ware-root", "ware"), put("object", json!({ "id": "shelves-1", "name": "", "kind": "instance", "of": "shelves", "parent": "box", "domain": "staging" }))]);
    does(&mut s, vec![put("connection", json!({ "id": "new", "name": "Asks", "from": "api", "to": "shelves" }))]);
    let draft = s.draft(&id).unwrap().clone();
    let open = merge::merge(&draft, s.model(), &Default::default());
    assert!(open.model.problems().is_empty() && !open.is_ready());
    for side in [merge::Side::Draft, merge::Side::Latest] {
        let choices: merge::Choices = open.conflicts.iter().map(|c| (c.at.clone(), side)).collect();
        let m = merge::merge(&draft, s.model(), &choices);
        assert!(m.is_ready(), "{side:?}: {:?}", m.conflicts);
        assert_eq!(m.model.problems(), vec![], "{side:?}");
        let left = ["shelves", "mail", "shelves-1", "stock"].map(|i| m.model.objects.contains_key(i));
        assert_eq!(left, [side == merge::Side::Latest; 4], "{side:?}");
        assert_eq!(m.model.connections.contains_key("new"), side == merge::Side::Latest);
    }
}

/// A file with more than anybody needs is opened with all of it, and can be changed. Nothing can make one like that.
#[test]
fn what_is_too_much_is_kept_but_not_made() {
    let mut s = shop();
    // any number that a file can have is one that can be set
    does(&mut s, vec![patch(Kind::Object, "blue", json!({ "count": u32::MAX }))]);
    assert_eq!(why(&s, vec![patch(Kind::Object, "blue", json!({ "count": u64::from(u32::MAX) + 1 }))]).0, Code::InvalidField);
    let mut p = s.project().clone();
    // nodes in each other, more than there can be
    let deep = |i: usize, parent: String| json!({ "object": { "id": format!("n{i}"), "name": format!("N{i}"), "kind": "node", "parent": parent, "domain": "live" } });
    for i in 0..=MOST_INSIDE + 3 {
        let r: Record = serde_json::from_value(deep(i, if i == 0 { "live".into() } else { format!("n{}", i - 1) })).unwrap();
        assert!(p.model.set(Kind::Object, &format!("n{i}"), Some(r)));
    }
    let mut s = Session::read(&Session::new(p).text()).unwrap();
    assert_eq!((s.model().problems(), s.model().objects["blue"].count), (vec![], Some(u32::MAX)));
    does(&mut s, vec![patch(Kind::Object, "blue", json!({ "name": "Blue one" })), patch(Kind::Object, "n3", json!({ "caption": "Deep" }))]);
    assert_eq!(s.model().objects["blue"].count, Some(u32::MAX));
    // what's there already can be left as deep as it is, or come up, but nothing goes further down
    let new = |parent: &str| vec![put("object", json!({ "id": "new", "name": "New", "kind": "node", "parent": parent, "domain": "live" }))];
    let last = format!("n{}", MOST_INSIDE + 3);
    assert_eq!(why(&s, new(&last)).0, Code::InvalidField);
    assert_eq!(why(&s, vec![Command::Move { object: "cloud".into(), parent: format!("n{}", MOST_INSIDE - 1) }]).0, Code::InvalidField, "what's on it would be too deep");
    does(&mut s, new(&format!("n{}", MOST_INSIDE - 1)));
    does(&mut s, vec![Command::Move { object: "n50".into(), parent: "live".into() }]);
    assert!(s.model().dangling().is_empty());
}

/// Hundreds of frames in each other are worked out in no time, nodes as well as groups.
#[test]
fn many_frames_in_each_other_are_no_trouble() {
    let mut p = shop().project().clone();
    let n = 600;
    let root = p.model.domains.values().find(|d| d.id != "ware").unwrap().clone();
    let set = |m: &mut Model, v: serde_json::Value| { let r: Record = serde_json::from_value(v).unwrap(); let (k, id) = (r.kind(), r.id().to_string()); assert!(m.set(k, &id, Some(r))) };
    let mut places = [serde_json::Map::new(), serde_json::Map::new()];
    for i in 0..n {
        let up = |w: &str, top: &str| if i == 0 { top.to_string() } else { format!("{w}{}", i - 1) };
        set(&mut p.model, json!({ "object": { "id": format!("n{i}"), "name": format!("N{i}"), "kind": "node", "parent": up("n", "live"), "domain": "live" } }));
        set(&mut p.model, json!({ "object": { "id": format!("g{i}"), "name": format!("G{i}"), "kind": "group", "parent": root.root, "domain": root.id, "groupParent": if i == 0 { None } else { Some(up("g", "")) } } }));
        for (w, l) in ["n", "g"].iter().zip(&mut places) {
            l.insert(format!("{w}p{i}"), json!({ "id": format!("{w}p{i}"), "object": format!("{w}{i}"), "x": i, "y": i, "width": 100, "height": 100 }));
        }
    }
    let [nodes, groups] = places;
    set(&mut p.model, json!({ "diagram": { "id": "deep", "name": "Deep", "level": "deployment", "scope": root.root, "environment": "live", "placements": nodes } }));
    set(&mut p.model, json!({ "diagram": { "id": "round", "name": "Round", "level": "context", "scope": root.root, "placements": groups } }));
    let start = std::time::Instant::now();
    let m = &p.model;
    assert_eq!(m.problems(), vec![]);
    let all = members(m, &m.diagrams["deep"]);
    assert_eq!((all["np0"].len(), all["np598"].len(), all["np599"].len()), (n - 1, 1, 0));
    assert_eq!(members(m, &m.diagrams["round"])["gp0"].len(), n - 1);
    let mut s = Session::new(p);
    let c = refit(s.model());
    does(&mut s, c);
    let c = arranged(s.model(), &s.model().diagrams["deep"]).into_iter().collect();
    does(&mut s, c);
    assert!(refit(s.model()).is_empty());
    for d in ["deep", "round"] {
        view::project(s.model(), &s.model().diagrams[d], &Files::new());
    }
    assert!(start.elapsed().as_secs() < 60, "{:?}", start.elapsed());
}

/// Filling is a single command, and does the same as putting one thing after the other.
#[test]
fn filling_is_one_command() {
    let mut s = shop();
    for (id, level, scope, place) in [("where", "deployment", "shop", Some("live")), ("apps", "app", "shop", None)] {
        does(&mut s, vec![put("diagram", json!({ "id": id, "name": id, "level": level, "scope": scope, "environment": place }))]);
        let c = filled(s.model(), &s.model().diagrams[id], &mut counter("p"));
        assert_eq!(c.len(), 1);
        does(&mut s, c);
        // with something new, what's on it already keeps its look
        let d = s.model().diagrams[id].clone();
        let (p, e) = (d.placements.values().next().unwrap().id.clone(), d.edges.values().next().unwrap().id.clone());
        does(&mut s, vec![patch(Kind::Diagram, id, json!({ "placements": { p.clone(): { "style": { "stroke": "#ff0000" } } }, "edges": { e.clone(): { "style": { "stroke": "#00ff00" } } } }))]);
        let new = if id == "apps" {
            let d = s.model().objects["api"].domain.clone();
            put("object", json!({ "id": "mail", "name": "Mail", "kind": "app", "parent": "shop", "domain": d }))
        } else {
            put("object", json!({ "id": "api-3", "name": "", "kind": "instance", "of": "api", "parent": "cloud", "domain": "live" }))
        };
        does(&mut s, vec![new]);
        let c = filled(s.model(), &s.model().diagrams[id], &mut counter("q"));
        does(&mut s, c);
        let now = &s.model().diagrams[id];
        assert_eq!(now.placements.len(), d.placements.len() + 1);
        assert_eq!((now.placements[&p].style.as_ref().unwrap().stroke.as_deref(), now.edges[&e].style.as_ref().unwrap().stroke.as_deref()), (Some("#ff0000"), Some("#00ff00")));
        assert!(refit(s.model()).is_empty() && s.model().problems().is_empty());
    }
}

/// What isn't only a frame that fits is still a change of a locked system's diagram.
#[test]
fn a_locked_diagram_is_only_let_alone_by_its_frames() {
    let mut s = shop();
    diagram(&mut s, "where", "deployment", "shop", Some("live"));
    does(&mut s, vec![put("team", json!({ "id": "t", "name": "Orders" })), patch(Kind::Object, "shop", json!({ "teams": ["t"], "locked": true }))]);
    let at = |o: &str| s.model().diagrams["where"].placements.values().find(|p| p.object == o).unwrap().id.clone();
    let (door, blue) = (at("door"), at("blue"));
    let ask = |c: Vec<Command>| {
        let mut n = Session::new(s.project().clone());
        let set = n.run("Try", None, c).unwrap();
        locks::locks(s.model(), n.model(), &set, &BTreeSet::new())
    };
    assert!(ask(vec![patch(Kind::Object, "blue", json!({ "name": "Blue, and with quite a lot more to say than there's room for in here, really" }))]).is_ok());
    assert!(ask(vec![patch(Kind::Diagram, "where", json!({ "placements": { door: { "x": 5.0 } } }))]).is_err());
    assert!(ask(vec![patch(Kind::Diagram, "where", json!({ "placements": { blue: { "style": { "stroke": "#ff0000" } } } }))]).is_err());
}
