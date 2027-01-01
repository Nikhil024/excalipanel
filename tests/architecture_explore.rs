//! The example to explore: an online store with a past, a proposal and decisions, so that there's something to see on every page.
//!
//! With `EXCALIPANEL_GOLDEN` set, its file is made anew of the online store and what happened to it.

mod support;

use excalidraw_rs::architecture::delivery::{self, Named, Release, ReleaseStatus};
use excalidraw_rs::architecture::memory::{self, Memory, MemoryKind, Now};
use excalidraw_rs::architecture::shared::{Deed, carry_out};
use excalidraw_rs::architecture_ui::{TEMPLATES, Template};
use excalidraw_rs::model::{FileData, new_id, now_ms};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use support::*;

const DAY: i64 = 86_400_000;
/// When the file says it is. It's moved to today when it's opened.
const THEN: i64 = 1_782_900_000_000;

fn example() -> &'static Template {
    TEMPLATES.iter().find(|t| t.key == "explore").unwrap()
}

fn put(kind: Kind, v: Value) -> Command {
    let record = match kind {
        Kind::Object => Record::Object(Arc::new(serde_json::from_value(v).unwrap())),
        Kind::Connection => Record::Connection(Arc::new(serde_json::from_value(v).unwrap())),
        Kind::Environment => Record::Environment(Arc::new(serde_json::from_value(v).unwrap())),
        Kind::Technology => Record::Technology(Arc::new(serde_json::from_value(v).unwrap())),
        Kind::Diagram => Record::Diagram(Arc::new(serde_json::from_value(v).unwrap())),
        _ => Record::Decision(Arc::new(serde_json::from_value(v).unwrap())),
    };
    Command::Put { record }
}

fn patch(kind: Kind, id: &str, v: Value) -> Command {
    Command::Patch { kind, id: id.into(), fields: v.as_object().unwrap().clone() }
}

/// What everything is called now, by the short names that the online store has for it.
struct Ids(HashMap<String, Id>);

impl Ids {
    /// An id that nothing else is called. It has to be, as each of them is replaced wherever it stands in the file.
    fn of(&mut self, name: &str) -> Id {
        self.0.entry(name.into()).or_insert_with(new_id).clone()
    }

    fn place(&mut self, d: &str, o: &str, x: f64, y: f64, z: f64) -> Command {
        let v = json!({ "id": self.of(&format!("{d}-{o}")), "object": self.of(o), "x": x, "y": y, "width": 260.0, "height": 170.0, "z": z });
        Command::Place { diagram: self.of(d), placement: serde_json::from_value(v).unwrap() }
    }

    fn line(&mut self, d: &str, c: &str, a: &str, b: &str) -> Command {
        let v = json!({ "id": self.of(&format!("{d}-{c}")), "connection": self.of(c), "from": self.of(&format!("{d}-{a}")), "to": self.of(&format!("{d}-{b}")) });
        Command::Show { diagram: self.of(d), edge: serde_json::from_value(v).unwrap() }
    }
}

/// Has a new diagram with all that belongs on it.
fn full(m: &Model, before: &[Command], v: Value) -> Vec<Command> {
    let new = put(Kind::Diagram, v.clone());
    let after = tried(m, &[before, std::slice::from_ref(&new)].concat(), 0).unwrap_or_else(|e| panic!("{e:?}"));
    let mut out = vec![new];
    out.extend(filled(&after, &after.diagrams[v["id"].as_str().unwrap()], &mut new_id));
    out.extend(refit(&tried(m, &[before, &out].concat(), 0).unwrap()));
    out
}

/// What kinds of apps there are, where they run, what the price check is made of, and all of it at once.
fn deeper(i: &mut Ids, m: &Model) -> Vec<(&'static str, Vec<Command>)> {
    let kinds = [
        ("front", "web-app"), ("desk", "web-app"), ("ordering", "service"), ("catalogue", "service"), ("intake", "service"), ("stock", "service"), ("handheld", "mobile-app"),
        ("catalogue-db", "database"), ("order-db", "database"), ("stock-db", "database"), ("goods", "search"), ("events", "topic"),
    ];
    let mut all = vec![("Say what kinds of apps these are", kinds.iter().map(|(o, s)| patch(Kind::Object, &i.of(o), json!({ "subtype": s }))).collect())];

    // where it runs
    let mut now = vec![
        put(Kind::Technology, json!({ "id": i.of("tech-kubernetes"), "name": "Kubernetes", "icon": "kubernetes" })),
        put(Kind::Technology, json!({ "id": i.of("tech-docker"), "name": "Docker", "icon": "docker" })),
        put(Kind::Environment, json!({ "id": i.of("live"), "name": "Live", "color": "#2f9e44", "description": "What customers use." })),
        put(Kind::Environment, json!({ "id": i.of("staging"), "name": "Staging", "color": "#1971c2", "order": 1.0, "description": "Every change is here for a day before it goes live." })),
    ];
    let mut node = |i: &mut Ids, id: &str, name: &str, kind: &str, subtype: &str, parent: &str, place: &str, tech: Option<&str>, count: Option<u32>| {
        let tech: Vec<Id> = tech.iter().map(|t| i.of(t)).collect();
        now.push(put(Kind::Object, json!({ "id": i.of(id), "name": name, "kind": kind, "subtype": subtype, "parent": i.of(parent), "domain": i.of(place), "technologies": tech, "count": count })));
    };
    node(i, "frankfurt", "Frankfurt", "node", "region", "live", "live", None, None);
    node(i, "door", "Front door", "infrastructure", "load-balancer", "frankfurt", "live", None, None);
    node(i, "shop-cluster", "Shop cluster", "node", "cluster", "frankfurt", "live", Some("tech-kubernetes"), None);
    node(i, "data-server", "Data server", "node", "server", "frankfurt", "live", None, Some(2));
    node(i, "warehouse-server", "Warehouse server", "node", "server", "live", "live", None, None);
    node(i, "handhelds", "Handhelds", "node", "other", "live", "live", None, Some(12));
    node(i, "test-server", "Test server", "node", "server", "staging", "staging", None, None);
    node(i, "test-containers", "Containers", "node", "container-runtime", "test-server", "staging", Some("tech-docker"), None);
    let runs = [
        ("front", "shop-cluster", 3), ("ordering", "shop-cluster", 3), ("catalogue", "shop-cluster", 2), ("desk", "shop-cluster", 1), ("order-db", "data-server", 1), ("catalogue-db", "data-server", 1),
        ("goods", "data-server", 1), ("events", "data-server", 1), ("intake", "warehouse-server", 1), ("stock", "warehouse-server", 1), ("stock-db", "warehouse-server", 1), ("handheld", "handhelds", 1),
        ("front", "test-containers", 1), ("ordering", "test-containers", 1), ("catalogue", "test-containers", 1), ("order-db", "test-server", 1), ("catalogue-db", "test-server", 1), ("events", "test-server", 1),
    ];
    for (of, on, count) in runs {
        let place = if on.starts_with("test") { "staging" } else { "live" };
        let count = Some(count).filter(|c| *c > 1);
        now.push(put(Kind::Object, json!({ "id": i.of(&format!("{of}-{place}")), "name": m.objects[&i.of(of)].name, "kind": "instance", "of": i.of(of), "parent": i.of(on), "domain": i.of(place), "count": count })));
    }
    now.push(put(Kind::Connection, json!({ "id": i.of("lets-in"), "name": "Passes requests on", "from": i.of("door"), "to": i.of("front-live") })));
    let live = full(m, &now, json!({ "id": i.of("d-live"), "name": "The store, live", "level": "deployment", "scope": i.of("store"), "environment": i.of("live"), "order": 1.0 }));
    let staging = full(m, &now, json!({ "id": i.of("d-staging"), "name": "The store on staging", "level": "deployment", "scope": i.of("store"), "environment": i.of("staging"), "order": 2.0 }));
    now.extend(live.into_iter().chain(staging));
    all.push(("Say where the store runs", now));

    // the code of one component
    let mut now = vec![];
    let code = [
        ("k-check", "PriceCheck", "class", "Adds a basket up, and refuses one that changed", "PriceCheck.kt", 14), ("k-list", "PriceList", "interface", "What goods cost right now", "PriceList.kt", 6),
        ("k-stored", "StoredPrices", "class", "Reads prices once a minute", "StoredPrices.kt", 11), ("k-discount", "Discount", "enum", "None, some percent, or a fixed amount", "Discount.kt", 3),
        ("k-total", "total", "function", "All lines, less the discount", "PriceCheck.kt", 58), ("k-line", "BasketLine", "struct", "Goods and how many of them", "Basket.kt", 9),
    ];
    for (id, name, subtype, caption, file, line) in code {
        let link = json!({ "id": new_id(), "name": format!("{file}:{line}"), "url": format!("./orders/src/prices/{file}") });
        now.push(put(Kind::Object, json!({ "id": i.of(id), "name": name, "kind": "code", "subtype": subtype, "caption": caption, "parent": i.of("prices"), "domain": i.of("selling"), "technologies": [i.of("tech-kotlin")], "links": [link] })));
    }
    for (id, a, b, name) in [("k1", "k-check", "k-list", "Asks for prices"), ("k2", "k-stored", "k-list", "Implements"), ("k3", "k-check", "k-total", "Calls"), ("k4", "k-total", "k-line", "Adds up"), ("k5", "k-total", "k-discount", "Takes off")] {
        now.push(put(Kind::Connection, json!({ "id": i.of(id), "name": name, "from": i.of(a), "to": i.of(b) })));
    }
    let d = full(m, &now, json!({ "id": i.of("d-code"), "name": "Code of the price check", "level": "code", "scope": i.of("prices") }));
    now.extend(d);
    all.push(("Show the code of the price check", now));

    // and all of it at once
    let id = i.of("d-landscape");
    let mut now = full(m, &[], json!({ "id": id, "name": "Everything we have", "level": "landscape", "scope": m.landscape.id }));
    let after = tried(m, &now, 0).unwrap();
    now.push(patch(Kind::Diagram, &id, json!({ "key": view::key_place(&after.diagrams[&id]) })));
    all.push(("Draw the whole landscape", now));
    all
}

/// Where things are in two repositories, how much of it was found in the last months, and some rules.
fn coded(m: &Model) -> Vec<Command> {
    let of = |name: &str| m.objects.values().find(|o| o.name == name && !o.kind.is_deployed()).unwrap_or_else(|| panic!("no {name}")).id.clone();
    let (shop, warehouse) = ("rK2vQm8LxT4nBc7YhZp1d", "wT9sHb3NfE6jUq1XaRk5o");
    let places: [(&str, &str, &str, Option<u32>); 20] = [
        ("Store", shop, "", None), ("Storefront", shop, "storefront", None), ("Catalogue service", shop, "catalogue", None), ("Order service", shop, "orders", None), ("Range desk", shop, "range-desk", None),
        ("Price check", shop, "orders/src/prices", None), ("Checkout", shop, "orders/src/checkout", None), ("Payment client", shop, "orders/src/payment", None), ("Outbox", shop, "orders/src/outbox/Outbox.kt", Some(14)),
        ("Catalogue database", shop, "catalogue/migrations", None), ("PriceCheck", shop, "orders/src/prices/PriceCheck.kt", Some(14)), ("total", shop, "orders/src/prices/PriceCheck.kt", Some(58)),
        ("PriceList", shop, "orders/src/prices/PriceList.kt", Some(6)), ("StoredPrices", shop, "orders/src/prices/StoredPrices.kt", Some(11)), ("BasketLine", shop, "orders/src/prices/Basket.kt", Some(9)),
        ("Discount", shop, "orders/src/prices/Discount.kt", Some(3)), ("Warehouse system", warehouse, "", None), ("Order intake", warehouse, "cmd/intake", None), ("Stock service", warehouse, "cmd/stock", None),
        ("Picking app", warehouse, "apps/picking", None),
    ];
    let mut out: Vec<Command> = places.iter().map(|(name, r, path, line)| patch(Kind::Object, &of(name), json!({ "places": [{ "repository": r, "path": path, "line": line }] }))).collect();
    let days = [("2026-03-02", 9, 18), ("2026-03-30", 11, 19), ("2026-05-04", 14, 21), ("2026-06-01", 17, 21), ("2026-06-22", 18, 22)].map(|(d, found, counted)| (d.to_string(), json!({ "found": found, "counted": counted })));
    let rule = |n: f64, name: &str, why: &str, severity: &str, check: Value| json!({ "name": name, "why": why, "severity": severity, "check": check, "order": n });
    let mut held = rule(3.0, "Nothing new with what is on hold", "What is on hold is looked after until it is gone, and no more is made with it.", "medium", json!({ "kind": "made-with", "of": { "kinds": ["app"] }, "rings": ["hold"] }));
    held["except"] = json!({ of("Range desk"): { "reason": "It is written anew with Next.js until autumn. See the radar.", "author": "Ann", "time": THEN - 9 * DAY } });
    let fields = json!({
        "code": {
            "repositories": { shop: { "name": "shop", "url": "https://github.com/example/shop" }, warehouse: { "name": "warehouse", "url": "https://github.com/example/warehouse" } },
            "days": serde_json::Map::from_iter(days),
            "passed": { format!("{shop}:tools/load-test"): { "reason": "It only puts load on the test server, and nobody deploys it.", "author": "Ben", "time": THEN - 30 * DAY } },
        },
        "rules": {
            "n4Gx7PdVwJq2MsLk9RbYt": rule(1.0, "Whatever runs has an owner", "When something is down at night, it has to be clear whom to call.", "high", json!({ "kind": "has", "of": { "kinds": ["app", "store"], "external": false }, "needs": ["owner"] })),
            "c8Zt1HfRmUe5KaXo3WvQj": rule(2.0, "Pages only use services", "A page that reads a store by itself breaks whenever that store changes, and nobody is told.", "medium", json!({ "kind": "uses", "from": { "kinds": ["app"], "subtypes": ["web-app", "mobile-app"] }, "to": { "kinds": ["store"] } })),
            "q6Lb9YsDgCi4TnPz2ExFm": held,
            "h3Vk8JrNaWo7BuSd5GyTc": rule(4.0, "A database belongs to one system", "With two of them nobody can change a table any more.", "medium", json!({ "kind": "shared", "of": { "kinds": ["store"], "subtypes": ["database"] }, "most": 1 })),
            "e5Mw2QxKpHt9ZlFj1CnRv": rule(5.0, "No keys in the code", "Whoever can read the repository could use them.", "high", json!({ "kind": "text", "files": "**/*.{kt,go,ts,tsx,yaml}", "never": "(?i)(api[_-]?key|secret)\\s*[:=]\\s*[\"'][A-Za-z0-9_-]{16,}" })),
            "a7Rf4UbLyOi6XsVe8DhGp": rule(6.0, "Prices know nothing of pages", "They are worked out the same way for the storefront and for whoever calls.", "low", json!({ "kind": "imports", "files": "orders/src/prices/**", "paths": "orders/src/{checkout,payment}/**" })),
        },
    });
    out.push(patch(Kind::Landscape, &m.landscape.id, fields));
    out
}

const NOTE: &str = "Start here\n1. Double-click Store to go inside\n2. Flows, up there: play \"Buy something\"\n3. Proposals: look at \"Gift cards\", and merge it\n4. History: compare with \"At launch\"\n5. Environments: see what runs where\n6. Change whatever you like. It's yours";

/// A file of what's written in it.
fn part(name: &str) -> Vec<u8> {
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/architecture/explore").join(name)).unwrap()
}

/// Has contracts, channels and documents of what's there: how things are, in the proposal, and as far as there was something, before the sale.
fn written(p: &mut Project) {
    let m = &p.model;
    let of = |name: &str| m.objects.values().filter(|o| o.of.is_none() && !o.kind.is_deployed()).find(|o| o.name == name).unwrap_or_else(|| panic!("{name}")).id.clone();
    let all = |l: &[&str]| l.iter().map(|n| of(n)).collect::<Vec<_>>();
    let text = |name: &str| String::from_utf8(part(name)).unwrap();
    let diagram = |name: &str| m.diagrams.values().find(|d| d.name == name).unwrap().id.clone();
    let decision = m.decisions.values().find(|d| d.number == 1).unwrap().id.clone();
    let contract = |id: &str, name: &str, kind, version: &str, file: &str, about: &str, providers: &[&str], consumers: &[&str]| Contract {
        id: id.into(), name: name.into(), kind, version: version.into(), description: about.into(), text: text(file), providers: all(providers), consumers: all(consumers), created: THEN - 80 * DAY, updated: THEN - 6 * DAY,
        ..Default::default()
    };
    let orders = Contract {
        servers: vec![Address { url: "https://orders.example.com/v1".into(), description: "Live".into(), extra: Default::default() }, Address { url: "https://orders.staging.example.com/v1".into(), description: "Staging".into(), extra: Default::default() }],
        ..contract("ExploreOrdersContract", "Orders", ContractKind::Openapi, "1.3", "orders-1.3.yaml", "Whoever wants to place an order goes through this.", &["Order service"], &["Storefront", "Catalogue service"])
    };
    let before = Contract { version: "1.2".into(), text: text("orders-1.2.yaml"), updated: THEN - 80 * DAY, ..orders.clone() };
    let contracts = [
        orders,
        contract("ExploreStockContract", "Stock", ContractKind::Grpc, "1", "stock.proto", "", &["Stock service"], &["Order intake"]),
        contract("ExploreGoodsContract", "Goods", ContractKind::Graphql, "", "catalogue.graphql", "The same for the store and for the people who set the range.", &["Catalogue service"], &["Storefront", "Range desk"]),
        contract("ExploreEventsContract", "What happens to orders", ContractKind::Asyncapi, "2", "order-events.yaml", "", &["Order service"], &["Order intake"]),
        contract("ExploreToolsContract", "Tools for shopping assistants", ContractKind::Mcp, "", "assistant-tools.json", "What an assistant of a customer can ask for. Nobody can order with it yet.", &["Catalogue service"], &[]),
    ];
    let schema = r#"{
  "type": "object",
  "required": ["number", "lines", "paidAt"],
  "properties": {
    "number": { "type": "string", "description": "The same as on the bill" },
    "paidAt": { "type": "string", "format": "date-time" },
    "lines": { "type": "array", "items": { "type": "object", "properties": { "article": { "type": "string" }, "many": { "type": "integer" } } } }
  }
}
"#;
    let channel = |id: &str, name: &str, broker, topic: &str, about: &str, object: Option<&str>, producers: &[&str], consumers: &[&str]| Channel {
        id: id.into(), name: name.into(), broker, topic: topic.into(), description: about.into(), object: object.map(of), producers: all(producers), consumers: all(consumers), created: THEN - 70 * DAY, updated: THEN - 20 * DAY, ..Default::default()
    };
    let channels = [
        Channel { format: MessageFormat::JsonSchema, schema: schema.into(), ..channel("ExplorePaidChannel", "Paid orders", Broker::Kafka, "store.orders.paid.v2", "Kept for two weeks, in the order they were paid in.", Some("Order events"), &["Order service"], &["Order intake", "Recommendations"]) },
        channel("ExplorePricesChannel", "Changed prices", Broker::Redis, "goods:prices", "Only the article number. Whoever needs the price asks for it.", None, &["Catalogue service"], &["Order service", "Recommendations"]),
    ];
    let mut document = |id: &str, title: &str, text: String, objects: &[&str], diagrams: Vec<Id>, files: &[(&str, &str)]| {
        let mut attachments = std::collections::BTreeMap::new();
        for (key, name) in files {
            let b = part(name);
            attachments.insert(key.to_string(), Attachment { name: name.to_string(), size: b.len() as u64, extra: Default::default() });
            let mut f = FileData::from_bytes(documents::type_of(name, &b), &b);
            (f.id, f.created) = (key.to_string(), THEN - 12 * DAY);
            p.files.insert(key.to_string(), Arc::new(f));
        }
        Document { id: id.into(), title: title.into(), text, objects: all(objects), diagrams, attachments, created: THEN - 12 * DAY, updated: THEN - 5 * DAY, ..Default::default() }
    };
    let name = |kind, id: &str, name: &str| mentions::written(name, kind, id);
    let object = |n: &str| name(Kind::Object, &of(n), n);
    let packing = format!(
        "A paid order comes to the {} by way of {}. The {} holds the goods then, and sends a pick list to the {}.\n\n## The shelves\n\n![The shelves and the desk](attachment:ExploreShelvesPicture)\n\n\
1. Take the list with the shortest walk first. [How long each one is](attachment:ExploreShelvesTable)\n2. Scan every article, or the {} doesn't know that it's gone.\n3. Print the label once the box is closed.\n\n\
Why the warehouse is never called by the store: {}.",
        object("Warehouse system"), name(Kind::Channel, "ExplorePaidChannel", "Paid orders"), object("Order intake"), object("Picking app"), object("Stock service"), name(Kind::Decision, &decision, "Tell of orders by events")
    );
    let label = format!(
        "The {} has no screen, so it's hard to tell what it wants.\n\n- **It blinks slowly**: there's no paper.\n- **It blinks fast**: the {} didn't answer. It tries again each minute, so wait for five.\n- **It's dark**: look whether somebody needed the socket.\n\n\
If a box has to go now, write the address by hand and set the order to sent. {} has the steps before this one.",
        object("Label printer"), object("Parcel carrier"), name(Kind::Document, "ExplorePackingDocument", "How an order is packed")
    );
    let change = format!(
        "Whoever uses {} has to do three things before the first of the month:\n\n1. Send a phone number with each new order.\n2. Take orders back with a cancellation, as deleting them is gone.\n3. Expect the state `cancelled`.\n\nThe {} does all of this already. The page of the contract lists everything that changed.",
        name(Kind::Contract, "ExploreOrdersContract", "Orders"), object("Storefront")
    );
    let documents = [
        document("ExplorePackingDocument", "How an order is packed", packing, &["Warehouse system", "Picking app"], vec![diagram("Inside the warehouse")], &[("ExploreShelvesPicture", "shelves.png"), ("ExploreShelvesTable", "shelves.csv")]),
        document("ExploreLabelDocument", "When a label doesn't print", label, &["Label printer", "Parcel carrier"], vec![], &[]),
        document("ExploreChangeDocument", "Moving to orders 1.3", change, &["Order service", "Storefront"], vec![diagram("Inside the store")], &[]),
    ];
    let put = |m: &mut Model, contracts: &[Contract]| {
        for r in contracts.iter().map(|c| Record::Contract(Arc::new(c.clone()))).chain(channels.iter().map(|c| Record::Channel(Arc::new(c.clone())))).chain(documents.iter().map(|d| Record::Document(Arc::new(d.clone())))) {
            let id = r.id().to_string();
            assert!(m.set(r.kind(), &id, Some(r)));
        }
    };
    put(&mut p.model, &contracts);
    for d in &mut p.drafts {
        put(Arc::make_mut(&mut d.base), &contracts);
        put(&mut d.model, &contracts);
    }
    let sale = p.versions.iter_mut().max_by_key(|v| v.time).unwrap();
    let _ = Arc::make_mut(&mut sale.model).set(Kind::Contract, &before.id.clone(), Some(Record::Contract(Arc::new(before))));
}

fn made() -> Project {
    let store = TEMPLATES.iter().find(|t| t.key == "commerce").unwrap().project();
    let mut i = Ids(HashMap::new());
    // the same, with an id for each thing that can't be taken for a word
    let mut p = store.duplicate("Online store, to explore", &mut new_id, THEN - 90 * DAY);
    // what each one is called now, by where it is
    let (a, b): (Vec<_>, Vec<_>) = (named(&store.model), named(&p.model));
    for (name, id) in &a {
        i.0.insert(id.clone(), b.iter().find(|(n, _)| n == name).unwrap_or_else(|| panic!("{name}")).1.clone());
    }
    // its card in the list needs one that stays the same
    let first: Id = "ExploreStoreWarehouse".into();
    let json = serde_json::to_string(&p).unwrap().replace(&i.of("d-context"), &first);
    p = serde_json::from_str(&json).unwrap();
    i.0.insert("d-context".into(), first.clone());
    Arc::make_mut(&mut p.model.landscape).description = "Begin here. A store that has been worked on for months: with versions to compare, a proposal and decisions.".into();
    let d = Arc::make_mut(p.model.diagrams.get_mut(&first).unwrap());
    d.drawing = serde_json::from_value(json!([{ "id": new_id(), "type": "text", "x": 60.0, "y": 720.0, "width": 430.0, "height": 175.0, "text": NOTE, "originalText": NOTE, "fontSize": 20, "fontFamily": 5, "textAlign": "left", "verticalAlign": "top", "strokeColor": "#1971c2", "lineHeight": 1.25, "autoResize": true }])).unwrap();
    let more = deeper(&mut i, &p.model);
    let mut s = Session::new(p);
    // versions, proposals and notes of the journal are always of now, so it's written down when they were to be
    let mut when: Vec<i64> = vec![];
    let mut go = |days: i64, who: &str, d: Deed| {
        carry_out(&mut s, &d, who, THEN - days * DAY).unwrap_or_else(|e| panic!("{e:?}"));
        when.resize(s.project().journal.len(), THEN - days * DAY);
        s.model().clone()
    };
    let change = |label: &str, commands: Vec<Command>| Deed::Change { draft: None, label: label.into(), commands };

    go(62, "Ann", Deed::KeepVersion { id: Some(new_id()), name: "At launch".into(), notes: "What went live, before anything was added.".into() });
    let planned = "Shows goods that others bought along with what's in the basket. Planned for the summer.";
    go(48, "Ben", change("Plan recommendations", vec![
        put(Kind::Object, json!({ "id": i.of("suggest"), "name": "Recommendations", "kind": "app", "parent": i.of("store"), "domain": i.of("selling"), "status": "future", "caption": "Other goods that fit", "description": planned, "teams": [i.of("team-store")] })),
        put(Kind::Connection, json!({ "id": i.of("promotes"), "name": "Sets what is promoted", "from": i.of("desk"), "to": i.of("suggest"), "status": "future" })),
        put(Kind::Connection, json!({ "id": i.of("learns"), "name": "Reads goods", "from": i.of("suggest"), "to": i.of("catalogue-db"), "status": "future" })),
        i.place("d-store", "suggest", 1020.0, 1050.0, 11.0),
        i.line("d-store", "promotes", "desk", "suggest"),
        i.line("d-store", "learns", "suggest", "catalogue-db"),
    ]));
    let about = "Turns a basket into an order, and is the only one that knows what an order costs.\n\n## What it promises\n\n- An order is only accepted once its payment is\n- Goods are held for 15 minutes until then\n- Every paid order is told exactly once\n\n## If it's down\n\nCustomers can look around, but not buy. The warehouse goes on with what it has. Call the **Orders** team, day and night.";
    go(41, "Ann", change("Describe the order service", vec![patch(Kind::Object, &i.of("ordering"), json!({ "description": about }))]));
    for (days, (label, commands)) in [38, 37, 36, 35].into_iter().zip(more) {
        go(days, "Ann", change(label, commands));
    }
    go(33, "Ben", change("The carrier prints labels by itself", vec![patch(Kind::Object, &i.of("labels"), json!({ "status": "deprecated", "description": "The carrier prints labels when it picks parcels up from autumn on. Then this goes." }))]));
    go(30, "Ann", Deed::KeepVersion { id: Some(new_id()), name: "Before the spring sale".into(), notes: "Recommendations are planned, and the label printer is on its way out.".into() });
    let day = |n: i64| chrono::DateTime::from_timestamp_millis(THEN - n * DAY).unwrap().format("%Y-%m-%d").to_string();
    let at = |status: &str, who: &str, n: i64| json!({ "status": status, "author": who, "time": THEN - n * DAY });
    go(24, "Ann", change("Add decision 1", vec![put(Kind::Decision, json!({
        "id": new_id(), "number": 1, "title": "Tell of orders by events", "status": "accepted", "date": day(24), "author": "Ann",
        "summary": "The store writes paid orders to a stream, and never calls the warehouse.",
        "context": "The warehouse is closed at night, and is often updated then. Orders failed whenever it was away.",
        "decision": "The order service writes each paid order to **Order events**. Whoever needs orders reads them there, at their own speed.",
        "notes": "Two weeks of orders are kept, so a new reader can catch up.",
        "objects": [i.of("ordering"), i.of("events"), i.of("intake")], "diagrams": [i.of("d-store")],
        "transitions": [at("draft", "Ann", 27), at("accepted", "Ann", 24)], "created": THEN - 27 * DAY, "updated": THEN - 24 * DAY,
    }))]));
    go(12, "Ben", change("Add decision 2", vec![put(Kind::Decision, json!({
        "id": new_id(), "number": 2, "title": "Run the search ourselves, or buy it?", "author": "Ben",
        "summary": "Still open. Finding goods gets slow with more than a million of them.",
        "context": "The goods index takes a day of work each month. A service would cost about as much as that, and knows other languages.",
        "decision": "Not decided yet. Try both with the goods of the spring sale first.",
        "objects": [i.of("goods"), i.of("front")], "diagrams": [i.of("d-store")],
        "transitions": [at("draft", "Ben", 12)], "created": THEN - 12 * DAY, "updated": THEN - 12 * DAY,
    }))]));
    // what's worth a look: two services that need each other, besides a printer that goes and is still asked for labels
    let ring = [("asks-prices", "Asks for prices", "ordering", "catalogue", "calls"), ("asks-sells", "Asks what sells", "catalogue", "ordering", "calls")];
    let mut commands: Vec<Command> = ring.iter().map(|(id, name, a, b, r)| put(Kind::Connection, json!({ "id": i.of(id), "name": name, "from": i.of(a), "to": i.of(b), "relation": r }))).collect();
    for ((id, _, a, b, _), at) in ring.iter().zip([0.3, 0.3]) {
        let Command::Show { diagram, mut edge } = i.line("d-store", id, a, b) else { unreachable!() };
        edge.label_at = at;
        commands.push(Command::Show { diagram, edge });
    }
    let m = go(10, "Ben", change("The two services ask each other", commands));
    let kinds = m.connections.values().filter(|c| c.name != "Hands over orders" && c.status == Status::Live).filter_map(|c| Some(patch(Kind::Connection, &c.id, json!({ "relation": likely(&m, c)? })))).collect();
    let m = go(9, "Ann", change("Say what kinds of connections these are", kinds));
    let decided = [
        ("Kotlin", "adopt", "All three teams know it, and it's what our services are made with."), ("PostgreSQL", "adopt", "One kind of database is enough to look after."),
        ("Apache Kafka", "adopt", "See decision 1."), ("Next.js", "trial", "The storefront is made with it. The range desk is next if that goes well."),
        ("OpenSearch", "assess", "Decision 2 is still open: we may buy a search."), ("Vue.js", "hold", "Two ways to make pages are one too many. New ones are made with Next.js."),
    ];
    let verdicts = decided.iter().map(|(name, ring, reason)| {
        let t = m.technologies.values().find(|t| t.name == *name).unwrap_or_else(|| panic!("no {name}"));
        patch(Kind::Technology, &t.id, json!({ "verdict": { "ring": ring, "reason": reason, "author": "Ann", "time": THEN - 8 * DAY } }))
    }).collect();
    go(8, "Ann", change("Decide about technologies", verdicts));
    // so that there's something that nobody owns
    go(8, "Ben", change("The warehouse system waits for an owner", vec![patch(Kind::Object, &i.of("warehouse"), json!({ "teams": [] }))]));
    go(8, "Ann", change("Say where it is in the code, and what's to be so", coded(&m)));
    let why = "Customers asked for them before every holiday. A partner makes the codes, so we don't have to keep money for others.";
    go(5, "Ben", Deed::NewDraft { id: Some(i.of("proposal")), name: "Gift cards".into(), description: why.into() });
    let commands = vec![
        put(Kind::Object, json!({ "id": i.of("gifts"), "name": "Gift cards", "kind": "app", "parent": i.of("store"), "domain": i.of("selling"), "status": "future", "caption": "Sells and redeems them", "tags": [i.of("t-payment")], "technologies": [i.of("tech-kotlin")], "teams": [i.of("team-orders")] })),
        put(Kind::Object, json!({ "id": i.of("partner"), "name": "Gift card partner", "kind": "system", "parent": i.of("r-selling"), "domain": i.of("selling"), "external": true, "status": "future", "caption": "Makes the codes", "tags": [i.of("t-payment")] })),
        put(Kind::Connection, json!({ "id": i.of("sold"), "name": "Paid gift cards", "from": i.of("events"), "to": i.of("gifts"), "status": "future" })),
        put(Kind::Connection, json!({ "id": i.of("codes"), "name": "Orders codes", "from": i.of("gifts"), "to": i.of("partner"), "status": "future", "technologies": [i.of("tech-rest")] })),
        i.place("d-store", "gifts", 1500.0, 740.0, 12.0),
        i.place("d-store", "partner", 1980.0, 740.0, 13.0),
        i.line("d-store", "sold", "events", "gifts"),
        i.line("d-store", "codes", "gifts", "partner"),
        patch(Kind::Object, &i.of("pay"), json!({ "caption": "Takes cards and gift cards" })),
    ];
    go(4, "Ben", Deed::Change { draft: Some(i.of("proposal")), label: "Add gift cards".into(), commands });
    assert!(refit(s.model()).is_empty());
    let mut p = s.project().clone();
    for (e, t) in p.journal.iter_mut().zip(&when) {
        e.time = *t;
    }
    let first = |id: &str| p.journal.iter().find(|e| e.subject.as_ref().is_some_and(|s| s.id == id)).unwrap().time;
    p.versions.iter_mut().for_each(|v| v.time = first(&v.id));
    for d in &mut p.drafts {
        (d.created, d.updated) = (first(&d.id), *when.last().unwrap());
    }
    written(&mut p);
    p.releases = releases(&p.model);
    p.memories = memories(&p.model);
    p
}

/// What was brought where in the four months until the last change: first to where it's tried, and a day or so later to customers. None is after that change, as
/// it's what the example is moved to today by.
fn releases(m: &Model) -> Vec<Release> {
    const HOUR: i64 = DAY / 24;
    let named = |n: &str| m.objects.values().find(|o| o.name == n && o.kind != ObjectKind::Instance).map(|o| Named::of(o.id.clone(), o.name.clone())).unwrap_or_else(|| panic!("no {n}"));
    let place = |n: &str| m.environments.values().find(|e| e.name == n).map(|e| Named::of(e.id.clone(), e.name.clone())).unwrap_or_else(|| panic!("no {n}"));
    let (staging, live) = (place("Staging"), place("Live"));
    // what, which versions, how many days there are between two and until the last one, and how many hours it takes until it's tried and until it's live
    let lines = [
        ("Storefront", "4.", 12, 13, 6, 1, 4, 22), ("Order service", "2.", 31, 7, 11, 5, 7, 40), ("Catalogue service", "3.", 5, 9, 13, 9, 9, 66),
        ("Picking app", "1.", 8, 5, 21, 12, 20, 96), ("Stock service", "1.", 20, 6, 17, 3, 11, 48), ("Range desk", "0.", 9, 4, 25, 15, 6, 30),
    ];
    // such as they look, and of nothing that there is
    let hash = |t: i64| [3u64, 5, 7].map(|k| format!("{:016x}", (t as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(k as u32 * 9).wrapping_mul(k * 0x0100_0000_01b3))).concat()[..40].to_string();
    let mut out = vec![];
    for (what, major, first, many, apart, left, tried, waits) in lines {
        for n in 0..many {
            // working hours, and not the same each time
            let time = THEN - 4 * DAY - (left + apart * (many - 1 - n)) * DAY - ((n * 5 + first) % 7) * HOUR - 2 * HOUR;
            let commit = time - (waits + (n * 13) % 29) * HOUR;
            let version = format!("{major}{}.0", first + n);
            let one = |environment: &Named, time: i64, status: ReleaseStatus| Release {
                id: String::new(), version: version.clone(), objects: vec![named(what)], environment: environment.clone(), status, time, author: if n % 3 == 1 { "Ben" } else { "Ann" }.into(), commit: hash(time),
                committed: Some(commit), created: time, updated: time, ..Default::default()
            };
            out.push(one(&staging, commit + tried * HOUR, ReleaseStatus::Live));
            // some are only told by whoever remembers, and then nobody knows the commit
            let r = one(&live, time, ReleaseStatus::Live);
            match (what, n) {
                ("Storefront", 4) => {
                    out.push(Release { status: ReleaseStatus::Failed, notes: "The pages came up without pictures.".into(), ..r.clone() });
                    out.push(Release { version: format!("{major}{}.1", first + n), time: time + 3 * HOUR, updated: time + 3 * HOUR, created: time + 3 * HOUR, committed: Some(time + 2 * HOUR), notes: "Pictures are found again.".into(), ..r });
                }
                ("Order service", 3) => out.push(Release { status: ReleaseStatus::TakenBack, back: Some(time + 50 * HOUR / 60), updated: time + 50 * HOUR / 60, notes: "Orders with two addresses were refused.".into(), ..r }),
                ("Picking app", 2) => out.push(Release { status: ReleaseStatus::Failed, notes: "Half of the handhelds didn't start it.".into(), ..r }),
                ("Range desk", _) => out.push(Release { commit: String::new(), committed: None, ..r }),
                // the last one is still being looked at
                ("Storefront", 12) => {}
                _ => out.push(r),
            }
        }
    }
    let last = THEN - 4 * DAY;
    let r = Release { version: "3.14.0".into(), objects: vec![named("Catalogue service"), named("Goods index")], environment: live.clone(), status: ReleaseStatus::UnderWay, time: last - HOUR, author: "Ann".into(), created: last - HOUR, updated: last - HOUR, notes: "Goods are found by what they're made of too.\n\nThe index is built anew, which takes until the evening.".into(), ..Default::default() };
    out.push(r);
    out.sort_by_key(|r| r.time);
    for (i, r) in out.iter_mut().enumerate() {
        r.id = format!("ExploreRelease{i:04}Store");
    }
    out
}

/// What people and agents noted. One was replaced by a newer one, what one is about changed since, and some name things that aren't there yet.
fn memories(m: &Model) -> Vec<Memory> {
    use MemoryKind::*;
    let g = Graph::new(m);
    let now = Now::new(m, &g);
    let seen = |n: &str| now.seen(&m.objects.values().filter(|o| o.name == n && o.kind != ObjectKind::Instance).min_by_key(|o| m.above(&o.id).len()).unwrap_or_else(|| panic!("no {n}")).id).unwrap();
    // what, days before the last change, who, whether that's a program, the title, more, and what it's about
    type One<'a> = (&'a str, MemoryKind, i64, &'a str, bool, &'a str, &'a str, &'a [&'a str]);
    let all: [One; 19] = [
        ("TwicePaid", Pitfall, 9, "Ben", false, "A payment that timed out may still have gone through", "Ask the payment provider with the number of the order before you try again. Without that a customer pays twice.\n\nThe provider keeps the number for **24 hours**. See [[Tell of orders by events]].", &["Payment client", "Payment provider"]),
        ("OutboxOrder", Pitfall, 21, "Coding agent", true, "Events of one order have to stay in their order", "The [[Outbox]] sends them one after the other for each order. Sending several at once makes the [[Warehouse system]] pack what was taken back.", &["Outbox", "Order events"]),
        ("PriceRounding", Pitfall, 33, "Ann", false, "Prices are rounded once, at the end", "Rounding each line gives another sum than the receipt. All of it is in [[PriceCheck]].", &["Price check"]),
        ("PickingOffline", Pitfall, 48, "Ben", false, "The handhelds lose the network between the racks", "Whatever the app does has to work for ten minutes without it, and be sent later.", &["Picking app"]),
        ("LabelQueue", Pitfall, 70, "Ann", false, "The label printer forgets what waits when it's turned off", "Labels have to be asked for again then. There's a page for that: [[When a label doesn't print]].", &["Label printer"]),
        ("GoodsIndexRebuild", Pitfall, 15, "Coding agent", true, "Building the goods index anew takes 40 minutes", "Until it's done, goods are missing in the search. Build it beside the old one and change over at the end.", &["Goods index", "Catalogue service"]),
        ("MigrationsTwoSteps", Convention, 12, "Ann", false, "A column is only dropped one release after nobody uses it", "So that the version before can still be brought back. It's written down in [[How we change databases]].", &["Order database", "Catalogue database"]),
        ("ErrorsForPeople", Convention, 40, "Ben", false, "Errors that customers see say what they can do", "Never what went wrong inside. The texts are in the storefront and not in the services.", &["Storefront"]),
        ("TestsWithContainers", Convention, 26, "Coding agent", true, "Tests use a real database in a container", "Made up ones hid two mistakes in how dates are kept.", &["Order service", "Catalogue service"]),
        ("NamesOfEvents", Convention, 55, "Ann", false, "Events are called by what happened, in the past", "`order.paid` and not `pay-order`. What's in them is in [[What happens to orders]].", &["Order events"]),
        ("FlagsGoAway", Convention, 62, "Ben", false, "Switches for something new are gone after two releases", "Who adds one writes down when it goes. The list is in [[Switches that are on]].", &[]),
        ("WhoToAsk", Note, 18, "Ann", false, "The warehouse is asked before its systems are changed in December", "Nothing is brought there between the first Advent and the sixth of January.", &["Warehouse system"]),
        ("StockIsLate", Note, 30, "Ann", false, "How much there is of something is up to a minute late", "The storefront shows *few left* from five on for that.", &["Stock service", "Storefront"]),
        ("OldRangeDesk", Note, 90, "Ben", false, "The range desk runs beside what came before it", "Until all range managers use it. See [[Turning off the old range tool]].", &["Range desk"]),
        ("CarrierLimits", Note, 44, "Coding agent", true, "The parcel carrier takes 600 parcels in one call", "More are refused as a whole.", &["Parcel carrier"]),
        ("CarrierLimitsOld", Note, 120, "Ben", false, "The parcel carrier takes 200 parcels in one call", "More are refused as a whole.", &["Parcel carrier"]),
        ("GoodsHoldTime", Note, 8, "Coding agent", true, "Goods are held for 15 minutes while somebody pays", "After that they're for others again, and the payment has to begin anew.", &["Goods hold", "Checkout"]),
        ("RecommendationsSoon", Note, 25, "Ann", false, "Recommendations only get what was bought, and no names", "That was agreed on with those who look after data protection.", &["Recommendations"]),
        ("WhereLogsAre", Note, 35, "Ben", false, "Logs are kept for 30 days and have the number of the order in them", "", &[]),
    ];
    let last = THEN - 4 * DAY;
    all.iter().map(|(id, kind, days, author, program, title, text, about)| {
        let time = last - days * DAY;
        let mut r = Memory {
            id: format!("ExploreMemory{id}"), kind: *kind, title: title.to_string(), text: text.to_string(), about: about.iter().map(|n| seen(n)).collect(), author: author.to_string(), program: *program, created: time, updated: time, confirmed: time,
            confirmed_by: author.to_string(), ..Default::default()
        };
        match *id {
            "CarrierLimitsOld" => r.replaced_by = Some("ExploreMemoryCarrierLimits".into()),
            // said again by others since
            "TwicePaid" => (r.created, r.times, r.confirmed_by) = (time - 80 * DAY, 3, "Coding agent".into()),
            // what it's connected with was something else then
            "StockIsLate" | "RecommendationsSoon" => r.about[0].print = { let p: Vec<&str> = r.about[0].print.split('.').collect(); format!("{}.0a1b2c3d.{}", p[0], p[2]) },
            _ => {}
        }
        r
    }).collect()
}

/// All that can be referred to, by a name that stays when ids are renewed: what it's called, and where it is.
fn named(m: &Model) -> Vec<(String, Id)> {
    let mut out: Vec<(String, Id)> = vec![];
    let name = |o: &Id| m.objects.get(o).map(|o| format!("{:?} {} {}", o.kind, o.name, m.place_name(&o.domain))).unwrap_or_default();
    out.extend(m.environments.values().map(|e| (format!("environment {}", e.name), e.id.clone())));
    out.extend(m.domains.values().map(|d| (format!("domain {}", d.name), d.id.clone())));
    out.extend(m.objects.keys().map(|o| (format!("object {}", name(o)), o.clone())));
    let line = |c: &Connection| format!("{} from {} to {}", c.name, name(&c.from), name(&c.to));
    out.extend(m.connections.values().map(|c| (format!("connection {}", line(c)), c.id.clone())));
    out.extend(m.tags.values().map(|t| (format!("tag {}", t.name), t.id.clone())));
    out.extend(m.teams.values().map(|t| (format!("team {}", t.name), t.id.clone())));
    out.extend(m.technologies.values().map(|t| (format!("technology {}", t.name), t.id.clone())));
    for d in m.diagrams.values() {
        out.push((format!("diagram {}", d.name), d.id.clone()));
        out.extend(d.placements.values().map(|p| (format!("on {} {}", d.name, name(&p.object)), p.id.clone())));
        out.extend(d.edges.values().map(|e| (format!("on {} {}", d.name, line(&m.connections[&e.connection])), e.id.clone())));
    }
    out
}

fn ids(p: &Project) -> HashSet<Id> {
    let models = [&p.model].into_iter().chain(p.versions.iter().map(|v| &*v.model)).chain(p.drafts.iter().flat_map(|d| [&*d.base, &d.model]));
    let mut out: HashSet<Id> = models.flat_map(|m| named(m).into_iter().map(|(_, id)| id).chain(m.decisions.keys().cloned())).collect();
    out.extend([p.id.clone(), p.model.landscape.id.clone()]);
    out.extend(p.versions.iter().map(|v| v.id.clone()).chain(p.drafts.iter().map(|d| d.id.clone())));
    out
}

#[test]
fn it_has_something_of_everything() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/architecture/templates/explore.excalipanel");
    // with `releases` or `memories` only these are made anew, and all else stays what it was called
    match std::env::var("EXCALIPANEL_GOLDEN").as_deref() {
        Ok("releases") => {
            let mut p = Project::parse(&std::fs::read_to_string(&file).unwrap()).unwrap();
            p.releases = releases(&p.model);
            std::fs::write(&file, p.to_file() + "\n").unwrap();
        }
        Ok("memories") => {
            let mut p = Project::parse(&std::fs::read_to_string(&file).unwrap()).unwrap();
            p.memories = memories(&p.model);
            std::fs::write(&file, p.to_file() + "\n").unwrap();
        }
        Ok(_) => std::fs::write(&file, made().to_file() + "\n").unwrap(),
        Err(_) => {}
    }
    // only these anew, with all else as it is
    if std::env::var_os("EXCALIPANEL_GOLDEN_WRITTEN").is_some() {
        let mut p = Project::parse(&std::fs::read_to_string(&file).unwrap()).unwrap();
        written(&mut p);
        std::fs::write(&file, p.to_file() + "\n").unwrap();
    }
    let p = Project::parse(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert!(p.model.problems().is_empty() && p.dangling().is_empty(), "{:?} {:?}", p.model.problems(), p.dangling());
    assert_eq!([p.versions.len(), p.drafts.len(), p.model.decisions.len(), p.model.flows.len(), p.model.diagrams.len()], [2, 1, 2, 2, 8]);
    assert_eq!(p.model.environments.len(), 2);
    assert_eq!([p.model.contracts.len(), p.model.channels.len(), p.model.documents.len(), p.files.len()], [5, 2, 3, 2]);
    assert!(p.model.contracts.values().all(|c| c.outline().is_ok_and(|o| o.notes.is_empty())) && mentions::lost(&p.model).is_empty());
    for l in [Level::Landscape, Level::Context, Level::App, Level::Component, Level::Code, Level::Deployment] {
        assert!(p.model.diagrams.values().any(|d| d.level == l && !d.placements.is_empty()), "{l:?}");
    }
    for s in [Status::Live, Status::Future, Status::Deprecated] {
        assert!(p.model.objects.values().any(|o| o.status == s), "{s:?}");
    }
    // and something for the pages about how it's put together
    let g = Graph::new(&p.model);
    let found: Vec<_> = findings::findings(&p.model, &g, None).iter().map(|f| (f.rule, f.severity)).collect();
    assert_eq!(found, [(findings::Rule::Ring, findings::Severity::High), (findings::Rule::StillNeeded, findings::Severity::Medium)]);
    assert_eq!(p.model.technologies.values().filter(|t| t.verdict.is_some()).count(), 6);
    let o = rules::check_model(&p.model, &g, &Default::default());
    assert_eq!((o.open().count(), o.breaches.len(), p.model.landscape.rules.len()), (3, 4, 6), "{:?}", o.breaches);
    assert_eq!((p.model.landscape.code.repositories.len(), p.model.landscape.code.days.len()), (2, 5));
    assert_eq!(p.model.objects.values().filter(|o| !o.places.is_empty()).count(), 20);
    assert!(p.model.connections.values().filter_map(|c| c.relation).collect::<std::collections::BTreeSet<_>>().len() > 5);
    let owned = ownership::map(&p.model, None, false);
    assert!(owned.between.len() >= 3 && owned.teams.iter().any(|t| t.team.is_none()));
    // for the page about releases there's one of each state but planned, and something to say for all four numbers
    let about = delivery::About { environment: delivery::main_environment(&p.model).unwrap(), objects: None, until: THEN - 4 * DAY, weeks: 13 };
    let n = delivery::numbers(&p.model, &p.releases, &about);
    assert!(n.often().is_ok() && n.lead().is_ok() && n.wrong().is_ok_and(|w| w > 0.0 && w < 0.2) && n.mended().is_ok(), "{n:?}");
    assert!(p.releases.iter().all(|r| delivery::trouble(r, THEN - 4 * DAY).is_none()));
    // and for those of memories: each kind, one that was replaced, some to look at, and names that lead nowhere yet
    let (now, l) = (Now::new(&p.model, &g), &p.memories);
    assert!(l.iter().all(|r| memory::trouble(r).is_none()) && MemoryKind::ALL.iter().all(|k| l.iter().filter(|r| r.kind == *k).count() > 4));
    assert_eq!((l.iter().filter(|r| r.replaced_by.is_some()).count(), l.iter().filter(|r| now.look(r, THEN).is_needed()).count()), (1, 2), "made anew with EXCALIPANEL_GOLDEN=memories after the model was changed");
    let map = memory::map(&p.model, l, &(0..l.len()).collect::<Vec<_>>(), &memory::Names::new(&p.model, l));
    assert_eq!(map.nowhere.iter().map(|n| n.0.as_str()).collect::<Vec<_>>(), ["How we change databases", "Switches that are on", "Turning off the old range tool"]);
    assert!(p.journal.len() >= 6 && p.versions.iter().all(|v| !v.notes.is_empty()));
}

/// Two of them have nothing to do with each other, and each is as if it had been worked on until today.
#[test]
fn each_is_ones_own_and_of_today() {
    let file = example().project();
    let (a, b) = (example().instantiate(), example().instantiate());
    let (x, y, z) = (ids(&a), ids(&b), ids(&file));
    assert!(x.len() == z.len() && x.is_disjoint(&y) && x.is_disjoint(&z) && y.is_disjoint(&z));
    for p in [&a, &b] {
        assert!(p.model.problems().is_empty() && p.dangling().is_empty());
        assert_eq!(p.drafts[0].base.problems(), vec![]);
        let ago = |t: i64| (now_ms() - t) / DAY;
        assert_eq!(p.versions.iter().map(|v| ago(v.time)).collect::<Vec<_>>(), [58, 26], "the last change was four days before the file says it is, and is of now");
        assert_eq!(ago(p.journal.last().unwrap().time), 1, "the proposal was begun a day before its last change");
        let one = p.model.decisions.values().find(|d| d.number == 1).unwrap();
        let made = chrono::NaiveDate::parse_from_str(one.date.as_ref().unwrap(), "%Y-%m-%d").unwrap();
        let today = chrono::DateTime::from_timestamp_millis(now_ms()).unwrap().date_naive();
        assert!((19..=21).contains(&(today - made).num_days()), "{made}");
        let kept = chrono::NaiveDate::parse_from_str(p.model.landscape.code.days.keys().last().unwrap(), "%Y-%m-%d").unwrap();
        assert!((3..=8).contains(&(today - kept).num_days()), "{kept}");
    }
    // the same but for that: what's in it is what's in the file
    assert_eq!(named(&a.model).iter().map(|n| &n.0).collect::<HashSet<_>>(), named(&file.model).iter().map(|n| &n.0).collect::<HashSet<_>>());
    // and it stays whole when it's saved
    let again = Session::read(&a.to_file()).unwrap();
    assert_eq!((again.project().versions.len(), again.project().drafts.len()), (2, 1));
}

/// What C4 has besides systems, apps and components.
#[test]
fn it_shows_all_of_c4() {
    for dark in [false, true] {
        let mut h = start_in(None, None);
        push(&mut h, "Architecture examples");
        h.run_steps(20);
        push(&mut h, "Online store, to explore");
        h.run_steps(5);
        h.state_mut().prefs.dark = dark;
        let name = |n: &str| format!("{n}{}", if dark { "-dark" } else { "" });
        for (d, n) in [("Everything we have", "600-a-landscape-diagram"), ("The store, live", "601-a-deployment-diagram"), ("The store on staging", "602-the-same-on-staging"), ("Code of the price check", "603-code"), ("Inside the store", "604-kinds-of-apps")] {
            show(&mut h, d);
            h.state_mut().canvas.reset();
            h.run_steps(6);
            shot(&mut h, &name(n));
        }
    }
}

/// As somebody does it who has just got the app.
#[test]
fn it_can_be_explored() {
    let mut h = start_in(None, None);
    push(&mut h, "Architecture examples");
    h.run_steps(20);
    shot(&mut h, "460-an-example-to-explore");
    push(&mut h, "Online store, to explore");
    h.run_steps(10);
    let s = h.state().session().unwrap();
    assert_eq!((s.project().versions.len(), s.project().drafts.len()), (2, 1));
    let proposal = s.project().drafts[0].id.clone();
    shot(&mut h, "461-start-here");
    show(&mut h, "Inside the store");
    h.run_steps(5);
    let f = model(&h).flows.values().find(|f| f.name == "Buy something").unwrap().id.clone();
    h.state_mut().show_flow(&f, None);
    h.run_steps(5);
    shot(&mut h, "462-a-flow");
    h.state_mut().open_draft(&proposal);
    h.run_steps(10);
    assert!(model(&h).objects.values().any(|o| o.name == "Gift card partner"));
    shot(&mut h, "463-a-proposal");
    // it merges, as nothing else touched the same
    let s = h.state_mut().session_mut().unwrap();
    let d = s.project().drafts[0].clone();
    let merged = s.merged(&d.id, &Default::default()).unwrap();
    assert!(merged.is_ready() && merged.model.objects.values().any(|o| o.name == "Gift cards"));
}
