//! What goes to other programs and comes from them.

use excalidraw_rs::architecture::*;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

const YAML: &str = include_str!("data/architecture/exchange/shop.yaml");

fn counter(prefix: &'static str) -> impl FnMut() -> Id {
    let mut n = 0;
    move || {
        n += 1;
        format!("{prefix}{n}")
    }
}

fn read(m: &Model, text: &str, known: Known) -> Import {
    // other ids each time
    let n = m.objects.len();
    let mut next = counter("n");
    read_import(m, "project", text, known, &mut || format!("{n}-{}", next()), 7)
}

fn apply(m: &Model, i: &Import) -> Model {
    assert!(i.issues.is_empty(), "{:#?}", i.issues);
    let after = tried(m, &i.commands, 7).unwrap();
    assert!(after.problems().is_empty(), "{:?}", after.problems());
    after
}

fn empty() -> Model {
    Project::empty("Acme", "Main").model
}

/// The same model in JSON.
fn as_json() -> String {
    json!({
        "format": "excalipanel-model", "version": 1, "name": "Shop",
        "domains": [{ "id": "commerce", "name": "Commerce", "description": "Selling things" }, { "id": "money", "name": "Money" }],
        "tagGroups": [{ "id": "risk", "name": "Risk", "tags": [{ "id": "high", "name": "High", "color": "#ffc9c9" }] }],
        "technologies": [{ "id": "rust", "name": "Rust", "url": "https://www.rust-lang.org" }],
        "teams": [{ "id": "payments", "name": "Payments" }],
        "objects": [
            { "id": "api", "name": "API", "type": "container", "parent": "shop", "technologies": ["rust"], "tags": ["high"], "groups": ["eu"] },
            { "id": "shop", "name": "Shop", "type": "system", "domain": "commerce", "caption": "Sells things", "teams": ["payments"],
              "links": [{ "name": "Code", "url": "https://example.com/shop" }] },
            { "id": "eu", "name": "EU", "type": "group", "domain": "commerce" },
            { "id": "bank", "name": "Bank", "type": "system", "domain": "money", "external": true, "status": "future" },
            { "id": "topic", "name": "No", "type": "queue", "parent": "shop" },
        ],
        "connections": [{ "id": "pays", "name": "Pays", "from": "api", "to": "bank", "via": "topic", "direction": "both", "tags": ["high"],
                          "description": "Every order,\none by one\n" }],
    })
    .to_string()
}

/// X02: YAML and JSON give the same, and all of it is one batch.
#[test]
fn yaml_and_json_are_read_alike() {
    let m = empty();
    let (a, b) = (read(&m, YAML, Known::Update), read(&m, &as_json(), Known::Update));
    assert_eq!(a.commands, b.commands);
    let after = apply(&m, &a);
    let find = |n: &str| after.objects.values().find(|o| o.name == n).unwrap();
    let (api, shop, bank, topic) = (find("API"), find("Shop"), find("Bank"), find("No"));
    assert_eq!((api.kind, api.parent.as_ref(), &api.domain), (ObjectKind::App, Some(&shop.id), &shop.domain));
    assert_eq!((topic.kind, bank.external, bank.status), (ObjectKind::Store, true, Status::Future));
    assert_eq!(after.domains[&bank.domain].name, "Money");
    assert_eq!(after.name_of(Kind::Object, &api.groups[0]), "EU");
    assert_eq!(after.name_of(Kind::Tag, &api.tags[0]), "High");
    assert_eq!(shop.external_id.as_deref(), Some("shop"));
    let c = after.connections.values().next().unwrap();
    assert_eq!((c.direction, c.via.as_ref(), c.description.as_str()), (Direction::Both, Some(&topic.id), "Every order,\none by one\n"));
    assert_eq!(a.created.len(), 5);
    assert!(a.rows.iter().all(|r| r.action == Action::New));
}

/// X02: the second time it's known what's there already.
#[test]
fn the_same_file_is_read_again() {
    let m = empty();
    let after = apply(&m, &read(&m, YAML, Known::Update));
    let again = read(&after, YAML, Known::Update);
    assert!(again.commands.is_empty(), "{:#?}", again.commands);
    assert!(again.rows.iter().all(|r| r.action == Action::Keep));
    // changed in the file and here
    let mut c = after.clone();
    let shop = c.objects.values().find(|o| o.name == "Shop").unwrap().id.clone();
    Arc::make_mut(c.objects.get_mut(&shop).unwrap()).status = Status::Deprecated;
    let other = YAML.replace("name: Shop\n    type", "name: Store\n    type").replace("caption: Sells things", "caption: Sells more");
    let skip = read(&c, &other, Known::Keep);
    assert!(skip.commands.is_empty() && skip.issues.is_empty());
    let update = read(&c, &other, Known::Update);
    let n = apply(&c, &update);
    let o = &n.objects[&shop];
    assert_eq!((o.name.as_str(), o.caption.as_str()), ("Store", "Sells more"));
    assert_eq!(o.status, Status::Deprecated, "what the file says nothing about stays");
    assert_eq!(n.objects.len(), c.objects.len());
    // something new next to what's known
    let more = format!("{YAML}objects2: []\n");
    assert!(!read(&c, &more, Known::Update).issues.is_empty());
    let more = YAML.replace("connections:\n", "  - { id: web, name: Web, type: app, parent: shop }\nconnections:\n");
    let i = read(&c, &more, Known::Keep);
    assert_eq!(i.created.len(), 1);
    assert_eq!(apply(&c, &i).objects.values().find(|o| o.name == "Web").unwrap().parent.as_ref(), Some(&shop));
}

/// X01 and X02: whatever is wrong is said with its place, and nothing is done.
#[test]
fn mistakes_are_told_with_their_place() {
    let m = empty();
    let issue = |text: &str, path: &str, words: &str| {
        let i = read(&m, text, Known::Update);
        assert!(i.commands.is_empty(), "nothing is done: {path}");
        let found = i.issues.iter().find(|x| x.path == path && x.message.contains(words));
        assert!(found.is_some(), "{path} {words}: {:#?}", i.issues);
        found.unwrap().line
    };
    let with = |from: &str, to: &str| {
        let s = YAML.replacen(from, to, 1);
        assert_ne!(s, YAML);
        s
    };
    let line = issue(&with("parent: shop\n    technologies", "parent: shp\n    technologies"), "objects[0].parent", "`shp`");
    let there = YAML.lines().position(|l| l.contains("parent: shop")).unwrap() + 1;
    assert_eq!(line, Some(there));
    issue(&with("to: bank", "to: nobody"), "connections[0].to", "`nobody`");
    issue(&with("tags: [high]\n    groups", "tags: [low]\n    groups"), "objects[0].tags[0]", "`low`");
    issue(&with("type: container", "type: thing"), "objects[0]", "unknown variant");
    issue(&with("caption: Sells", "captoin: Sells"), "objects[1]", "captoin");
    issue(&with("id: bank\n    name", "id: shop\n    name"), "objects[3].id", "twice");
    issue(&with("name: Bank", "name: Shop\n    domain: commerce"), "", "twice");
    issue(&with("version: 1", "version: 3"), "version", "newer");
    issue(&with("excalipanel-model", "something"), "format", "excalipanel-model");
    issue("{ \"format\": ", "", "valid JSON");
    issue("a: [1, 2", "", "valid YAML");
    issue("just a text", "", "no model");
    issue("", "", "no model");
    issue("a: &x [1]\nb: *x", "", "aliases");
    issue(&format!("a: {}{}", "[".repeat(60), "]".repeat(60)), "", "nested");
    issue(&Project::empty("A", "B").to_file(), "", "Open it");
    issue(&with("url: \"https://example.com/shop\"", "url: \"javascript:alert(1)\""), "objects[1].links[0].url", "can't be a link");
    // the same rules as for all changes
    issue(&with("type: container", "type: component"), "objects[0].parent", "can't be in");
    issue(&with("name: \"No\"", "name: api"), "objects[0].name", "already has");
    issue(&with("to: bank", "to: shop"), "connections[0].to", "inside of");
    // round and round
    let circle = "format: excalipanel-model\nversion: 1\nobjects:\n  - {id: a, name: A, type: app, parent: b}\n  - {id: b, name: B, type: app, parent: a}\n";
    issue(circle, "objects[0].parent", "inside itself");
    let groups = "format: excalipanel-model\nversion: 1\nobjects:\n  - {id: a, name: A, type: group, groupParent: b}\n  - {id: b, name: B, type: group, groupParent: a}\n";
    issue(groups, "objects[0].groupParent", "inside itself");
    let many = format!("format: excalipanel-model\nversion: 1\nobjects:\n{}", "  - {id: a, name: A}\n".repeat(MOST_ROWS + 1));
    issue(&many, "objects", "more than");
}

fn put(m: &mut Model, r: Record) {
    let id = r.id().to_string();
    assert!(m.set(r.kind(), &id, Some(r)));
}

/// Two domains with a connection between them, an object by itself, and all that has to stay private.
fn sample() -> Model {
    let mut m = apply(&empty(), &read(&empty(), YAML, Known::Update));
    let id = |m: &Model, n: &str| m.objects.values().find(|o| o.name == n).unwrap().id.clone();
    let (shop, api, bank) = (id(&m, "Shop"), id(&m, "API"), id(&m, "Bank"));
    let main = m.domains.values().find(|d| d.name == "Main").unwrap().clone();
    put(&mut m, Record::Object(Arc::new(Object { id: "island".into(), name: "Island".into(), parent: Some(main.root.clone()), domain: main.id.clone(), ..Default::default() })));
    let mut o = Object::clone(&m.objects[&shop]);
    o.description = "Ask ann@example.com, or see C:\\work\\shop\\notes.txt and https://ann:pw@example.com/x".into();
    o.links.push(Link { id: "l1".into(), name: "Notes".into(), url: "/home/ann/notes.md".into(), extra: Default::default() });
    o.links.push(Link { id: "l2".into(), name: "Console".into(), url: "https://example.com/?api_key=abc123".into(), extra: Default::default() });
    o.links.push(Link { id: "l3".into(), name: "Mail".into(), url: "mailto:bob@example.com".into(), extra: Default::default() });
    o.extra.insert("comments".into(), json!(["Between us"]));
    put(&mut m, Record::Object(Arc::new(o)));
    put(&mut m, Record::Decision(Arc::new(Decision { id: "adr".into(), number: 1, title: "Secret plan".into(), author: "ann@example.com".into(), ..Default::default() })));
    put(&mut m, Record::Technology(Arc::new(Technology { id: "own".into(), name: "Ours".into(), icon: "file-1".into(), custom: true, ..Default::default() })));
    let scope = m.domains.values().find(|d| d.name == "Commerce").unwrap().root.clone();
    let place = |id: &str, o: &str, x: f64| Placement { id: id.into(), object: o.into(), x, y: 0.0, width: 200.0, height: 100.0, ..Default::default() };
    let c = m.connections.keys().next().unwrap().clone();
    let mut d = Diagram { id: "business".into(), name: "Business".into(), scope, ..Default::default() };
    d.placements = [("p1".to_string(), place("p1", &shop, 0.0)), ("p2".to_string(), place("p2", &bank, 400.0))].into();
    d.edges = [("e".to_string(), EdgeView { id: "e".into(), connection: c.clone(), from: "p1".into(), to: "p2".into(), lower: true, ..Default::default() })].into();
    d.drawing = vec![excalidraw_rs::model::Element { id: "drawn".into(), text: Some("Hidden sketch".into()), ..Default::default() }];
    put(&mut m, Record::Diagram(Arc::new(d)));
    let step = |id: &str, kind| Step { id: id.into(), title: "Pay".into(), detail: String::new(), kind, extra: Default::default() };
    let steps = vec![step("s1", StepKind::Process { object: Some(shop) }), step("s2", StepKind::Message { connection: Some(c), from: Some(api), to: Some(bank), response: false })];
    put(&mut m, Record::Flow(Arc::new(Flow { id: "flow".into(), name: "Paying".into(), diagram: "business".into(), steps, ..Default::default() })));
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    m
}

fn export(m: &Model, scope: Scope, redact: bool) -> Exchange {
    Export { model: m, project: "project", revision: 3, label: String::new(), scope, redact, time: 9 }.run().unwrap()
}

/// X01: what could be private isn't in what's given away, and the file says that it's not all.
#[test]
fn what_is_given_away_has_nothing_private() {
    let m = sample();
    let text = serde_json::to_string(&export(&m, Scope::Landscape, true)).unwrap();
    for secret in ["example.com/?api_key", "abc123", "/home/ann", "C:\\\\work", "ann@example.com", "bob@", "ann:pw", "Between us", "Secret plan", "Hidden sketch", "file-1"] {
        assert!(!text.contains(secret), "{secret}");
    }
    assert!(text.contains("https://example.com/shop"), "what's public stays");
    let e: Exchange = serde_json::from_str(&text).unwrap();
    let left = |w: &str| e.omitted.iter().find(|o| o.what == w).map(|o| o.count);
    assert_eq!((left("private links"), left("decisions"), left("drawn elements"), left("pictures of technologies")), (Some(3), Some(1), Some(1), Some(1)));
    let shop = e.objects.iter().find(|o| o.name == "Shop").unwrap();
    assert_eq!(shop.description, "Ask (address left out), or see (path left out) and (link left out)");
    // unless that's wanted
    let all = serde_json::to_string(&export(&m, Scope::Landscape, false)).unwrap();
    assert!(all.contains("/home/ann") && all.contains("ann@example.com"));
    assert!(!all.contains("Hidden sketch") && !all.contains("Between us"), "these are never exported");
    assert!(Export { model: &m, project: "p", revision: 0, label: String::new(), scope: Scope::Object("nobody".into()), redact: true, time: 0 }.run().is_none());
}

/// X05 and X13: a scope has what's in it, and names what it refers to, but never more.
#[test]
fn scopes_have_what_is_in_them() {
    let m = sample();
    let id = |n: &str| m.objects.values().find(|o| o.name == n).unwrap().id.clone();
    let domain = |n: &str| m.domains.values().find(|d| d.name == n).unwrap().id.clone();
    let names = |e: &Exchange| {
        let mut l: Vec<String> = e.objects.iter().map(|o| o.name.clone()).collect();
        l.sort();
        l.join(" ")
    };
    let refs = |e: &Exchange| e.references.iter().map(|r| r.name.clone()).collect::<Vec<_>>().join(" ");
    let all = export(&m, Scope::Landscape, true);
    assert_eq!((names(&all).as_str(), all.references.len(), all.domains.len()), ("API Bank EU Island No Shop", 0, 3));
    assert_eq!((all.connections.len(), all.diagrams.len(), all.flows.len()), (1, 1, 1));
    let e = export(&m, Scope::Domain(domain("Commerce")), true);
    assert_eq!((names(&e).as_str(), refs(&e).as_str(), e.connections.len()), ("API EU No Shop", "Bank", 1), "the other end is only named");
    let e = export(&m, Scope::Domain(domain("Main")), true);
    assert_eq!((names(&e).as_str(), e.connections.len(), e.diagrams.len(), e.references.len()), ("Island", 0, 0, 0));
    assert!(e.teams.is_empty() && e.tag_groups.is_empty());
    let e = export(&m, Scope::Object(id("Shop")), true);
    assert_eq!((names(&e).as_str(), refs(&e).as_str()), ("API No Shop", "Bank EU"));
    let e = export(&m, Scope::Diagram("business".into()), true);
    assert_eq!((names(&e).as_str(), e.connections.len()), ("Bank Shop", 1));
    assert!(refs(&e).contains("API") && refs(&e).contains("No"), "the ends of the connection are in Shop: {}", refs(&e));
    assert!(!serde_json::to_string(&e).unwrap().contains("Island"));
    let e = export(&m, Scope::Flow("flow".into()), true);
    assert_eq!((names(&e).as_str(), e.flows.len(), e.diagrams.len()), ("API Bank Shop", 1, 1));
}

/// X05: an export can be read again, here and elsewhere. It isn't a project.
#[test]
fn exports_are_read_again() {
    let m = sample();
    let text = serde_json::to_string_pretty(&export(&m, Scope::Landscape, true)).unwrap();
    assert!(Project::parse(&text).is_err());
    let same = read(&m, &text, Known::Keep);
    assert!(same.commands.is_empty() && same.issues.is_empty(), "it's known here: {:?}", same.issues);
    assert_eq!(same.skipped, [("diagrams".to_string(), 1), ("flows".to_string(), 1)]);
    let other = empty();
    let i = read_import(&other, "another project", &text, Known::Update, &mut counter("z"), 7);
    let n = apply(&other, &i);
    assert_eq!((n.objects.len(), n.connections.len()), (m.objects.len(), m.connections.len()));
    let shape = |m: &Model| {
        let mut l: Vec<String> = m.objects.values().map(|o| format!("{:?} {} {}", o.kind, m.path_of(&o.id), m.domains[&o.domain].name)).collect();
        l.sort();
        l
    };
    assert_eq!(shape(&n), shape(&m));
}

/// Reads a table as RFC 4180 has it.
fn csv(text: &str) -> Vec<BTreeMap<String, String>> {
    let (mut rows, mut row, mut cell, mut quoted) = (vec![], vec![], String::new(), false);
    let mut chars = text.trim_start_matches('\u{feff}').chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => cell.push(chars.next().unwrap()),
            '"' => quoted = !quoted,
            ',' if !quoted => row.push(std::mem::take(&mut cell)),
            '\r' if !quoted => {}
            '\n' if !quoted => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
            }
            c => cell.push(c),
        }
    }
    let head: Vec<String> = rows.remove(0);
    rows.into_iter().map(|r| {
        assert_eq!(r.len(), head.len());
        head.iter().cloned().zip(r).collect()
    }).collect()
}

/// X06: names of all sorts survive, nothing is calculated, and each connection has its row.
#[test]
fn tables_are_safe_to_open() {
    let mut m = sample();
    let odd = [("a", "Käufer, 顧客 \"VIP\""), ("b", "=HYPERLINK(\"http://x\")"), ("c", "+1"), ("d", "@sum"), ("e", "Two\nlines")];
    let root = m.domains.values().find(|d| d.name == "Main").unwrap().clone();
    for (id, name) in odd {
        put(&mut m, Record::Object(Arc::new(Object { id: id.into(), name: name.into(), parent: Some(root.root.clone()), domain: root.id.clone(), ..Default::default() })));
    }
    for id in ["k1", "k2"] {
        put(&mut m, Record::Connection(Arc::new(Connection { id: id.into(), name: "Same".into(), from: "a".into(), to: "b".into(), ..Default::default() })));
    }
    let g = Graph::new(&m);
    let text = objects_csv(&m, &g, &Scope::Landscape, true).unwrap();
    let rows = csv(&text);
    assert_eq!(rows.len(), m.objects.values().filter(|o| o.parent.is_some()).count());
    for (id, name) in odd {
        let r = rows.iter().find(|r| r["id"] == id).unwrap();
        let safe = if name.starts_with(['=', '+', '@']) { format!("'{name}") } else { name.to_string() };
        assert_eq!(r["name"], safe);
    }
    let shop = rows.iter().find(|r| r["name"] == "Shop").unwrap();
    assert_eq!((shop["teams"].as_str(), shop["links"].as_str(), shop["domain"].as_str()), ("Payments", "Code <https://example.com/shop>", "Commerce"));
    assert!(!text.contains("abc123") && !text.contains("excalipanel://"));
    let lines = csv(&connections_csv(&m, &g, &Scope::Landscape, true).unwrap());
    assert_eq!(lines.iter().filter(|r| r["name"] == "Same").count(), 2);
    let pays = lines.iter().find(|r| r["name"] == "Pays").unwrap();
    assert_eq!((pays["sender"].as_str(), pays["receiver_type"].as_str(), pays["via"].as_str()), ("Shop / API", "External system", "Shop / No"));
}

/// X07: the same numbers as on the page with the dependencies.
#[test]
fn dependencies_are_given_as_data() {
    let mut m = sample();
    let id = |m: &Model, n: &str| m.objects.values().find(|o| o.name == n).unwrap().id.clone();
    let (shop, api, bank) = (id(&m, "Shop"), id(&m, "API"), id(&m, "Bank"));
    for (i, a, b) in [("r1", &shop, &bank), ("r2", &bank, &shop)] {
        put(&mut m, Record::Connection(Arc::new(Connection { id: i.into(), from: a.clone(), to: b.clone(), ..Default::default() })));
    }
    let g = Graph::new(&m);
    let v = dependencies_json(&m, &g, &Scope::Landscape, false).unwrap();
    let v: Value = serde_json::from_str(&v.to_string()).unwrap();
    let of = |i: &str| v["objects"].as_array().unwrap().iter().find(|o| o["id"] == i).unwrap().clone();
    for o in v["objects"].as_array().unwrap() {
        let id = o["id"].as_str().unwrap();
        let mut seen: Vec<&str> = ["incoming", "outgoing"].iter().flat_map(|k| o[k].as_array().unwrap()).map(|c| c["connection"].as_str().unwrap()).collect();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), dependencies(&m, &g, id).iter().filter(|d| !d.lower).count(), "{id}");
        assert_eq!(o["counts"]["direct"], json!(seen.len()));
    }
    assert_eq!(of("island")["counts"], json!({ "direct": 0, "lower": 0 }));
    assert_eq!((of(&shop)["counts"]["direct"].clone(), of(&shop)["counts"]["lower"].clone()), (json!(2), json!(1)));
    assert_eq!(of(&shop)["lowerOutgoing"][0]["inside"], json!(api));
    assert_eq!(of(&id(&m, "No"))["through"].as_array().unwrap().len(), 1);
    let only = dependencies_json(&m, &g, &Scope::Object(shop), false).unwrap();
    assert_eq!(only["objects"].as_array().unwrap().len(), 3);
    assert!(only["references"].as_array().unwrap().iter().any(|r| r["id"] == json!(bank)));
}

/// X11: what's known of IcePanel's files is read, and what isn't is counted. These files were made for the test: whether
/// real ones are like that isn't known.
#[test]
fn icepanel_files_are_read_as_far_as_known() {
    let m = empty();
    let text = include_str!("data/architecture/exchange/icepanel-landscape.json");
    let i = read(&m, text, Known::Update);
    let n = apply(&m, &i);
    assert!(i.from_icepanel);
    // as many as there are, in the same places
    let count = |k: ObjectKind| n.objects.values().filter(|o| o.kind == k).count();
    assert_eq!((count(ObjectKind::System), count(ObjectKind::App), count(ObjectKind::Store), count(ObjectKind::Component), count(ObjectKind::Group)), (2, 1, 1, 1, 2));
    let find = |s: &str| n.objects.values().find(|o| o.external_id.as_deref() == Some(s)).unwrap();
    assert_eq!(n.path_of(&find("part").id), "Shop / API / Validator");
    assert_eq!((n.domains[&find("bank").domain].name.as_str(), find("bank").external, find("part").status), ("Money", true, Status::Future));
    assert_eq!((n.name_of(Kind::Object, &find("shop").groups[0]), n.name_of(Kind::Object, find("g1").group_parent.as_ref().unwrap())), ("EU".into(), "World".into()));
    assert_eq!((n.name_of(Kind::Tag, &find("shop").tags[0]), n.name_of(Kind::Technology, &find("api").technologies[0]), n.name_of(Kind::Team, &find("api").teams[0])), ("High".into(), "Rust".into(), "Payments".into()));
    assert_eq!(find("shop").links.len(), 1);
    let line = |s: &str| n.connections.values().find(|c| c.name == s).unwrap();
    assert_eq!(line("Pays").via.as_ref(), Some(&find("queue").id));
    assert_eq!((line("Pays").direction, line("Talks").direction, line("Knows").direction), (Direction::Outgoing, Direction::Both, Direction::None));
    let left = |k: &str| i.skipped.iter().find(|s| s.0 == k).map(|s| s.1);
    assert_eq!((left("diagrams"), left("flows")), (Some(2), Some(1)), "there's no layout");
    assert_eq!((left("modelObjects.icon"), left("links without an address"), left("technologies that aren't in the file")), (Some(1), Some(1), Some(1)));
    // files for its import are something else
    let i = read(&m, include_str!("data/architecture/exchange/icepanel-import.yaml"), Known::Update);
    let n = apply(&m, &i);
    assert_eq!((n.objects.values().filter(|o| o.parent.is_some()).count(), n.connections.len(), n.tags.len()), (3, 1, 1));
    // whatever is wrong stops all of it
    let broken = text.replace("\"targetId\": \"bank\", \"viaId\"", "\"targetId\": \"nobody\", \"viaId\"");
    let i = read(&m, &broken, Known::Update);
    assert!(i.commands.is_empty() && i.issues[0].message.contains("nobody"));
}
