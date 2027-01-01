//! The format of architecture projects: what `docs/architecture` says, and what's read and written.

use excalidraw_rs::architecture::*;
use excalidraw_rs::model::{Element, FileData, Scene};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;

fn path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(name)
}

fn text(name: &str) -> String {
    std::fs::read_to_string(path(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn value(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

fn two_views() -> String {
    text("tests/data/architecture/two-views.excalipanel")
}

/// Checks JSON against the part of JSON Schema that the schemas use.
struct Checker {
    schema: Value,
    /// Whether a property that isn't in the schema is an error, unless it's called `later`.
    strict: bool,
    /// The properties that were there, as `definition.property`.
    seen: BTreeSet<String>,
    errors: Vec<String>,
}

impl Checker {
    fn new(strict: bool) -> Self {
        Self::of(1, strict)
    }
    fn of(version: u64, strict: bool) -> Self {
        let schema = value(&text(&format!("docs/architecture/schema-{version}.json")));
        Checker { schema, strict, seen: BTreeSet::new(), errors: vec![] }
    }
    fn run(mut self, v: &Value) -> Self {
        let mut root = self.schema.clone();
        for k in ["$schema", "$id", "title", "$defs"] {
            root.as_object_mut().unwrap().remove(k).unwrap_or_else(|| panic!("it has {k}"));
        }
        self.check(v, &root, "project", "");
        self
    }
    fn check(&mut self, v: &Value, schema: &Value, def: &str, at: &str) {
        let rules = schema.as_object().expect("a schema is an object");
        let mut fail = |what: String| self.errors.push(format!("{at}: {what}"));
        let min = |n: Option<f64>, rule: &Value| n.is_none_or(|n| n >= rule.as_f64().unwrap());
        let max = |n: Option<f64>, rule: &Value| n.is_none_or(|n| n <= rule.as_f64().unwrap());
        let count = v.as_array().map(|a| a.len() as f64);
        for (rule, arg) in rules {
            let ok = match rule.as_str() {
                "description" | "default" => true,
                "const" => v == arg,
                "enum" => arg.as_array().unwrap().contains(v),
                "type" => match arg.as_str().unwrap() {
                    "string" => v.is_string(),
                    "number" => v.is_number(),
                    "integer" => v.is_i64() || v.is_u64(),
                    "boolean" => v.is_boolean(),
                    "array" => v.is_array(),
                    "object" => v.is_object(),
                    t => panic!("the checker doesn't know the type {t}"),
                },
                "minLength" => min(v.as_str().map(|s| s.chars().count() as f64), arg),
                "minimum" => min(v.as_f64(), arg),
                "maximum" => max(v.as_f64(), arg),
                "minItems" => min(count, arg),
                "maxItems" => max(count, arg),
                "required" => {
                    let missing = |k: &&Value| v.is_object() && v.get(k.as_str().unwrap()).is_none();
                    !arg.as_array().unwrap().iter().any(|k| missing(&k))
                }
                "$ref" | "properties" | "items" | "additionalProperties" => true,
                r => panic!("the checker doesn't know the rule {r}"),
            };
            if !ok {
                fail(format!("{v} breaks {rule} {arg}"));
            }
        }
        if let Some(r) = rules.get("$ref") {
            let name = r.as_str().unwrap().strip_prefix("#/$defs/").expect("a definition in the same file");
            let next = self.schema["$defs"].get(name).unwrap_or_else(|| panic!("no definition {name}")).clone();
            self.check(v, &next, name, at);
        }
        if let (Some(items), Some(list)) = (rules.get("items"), v.as_array()) {
            for (i, v) in list.iter().enumerate() {
                self.check(v, items, def, &format!("{at}/{i}"));
            }
        }
        let Some(m) = v.as_object().filter(|_| rules.contains_key("type")) else { return };
        for (k, v) in m {
            let at = format!("{at}/{k}");
            if let Some(next) = rules.get("properties").and_then(|p| p.get(k)) {
                self.seen.insert(format!("{def}.{k}"));
                self.check(v, next, def, &at);
                continue;
            }
            if k == "later" {
                self.seen.insert(format!("{def}.later"));
                continue;
            }
            match rules.get("additionalProperties") {
                Some(Value::Bool(true)) => {}
                Some(next) => self.check(v, next, def, &at),
                None if self.strict => self.errors.push(format!("{at}: not in the schema")),
                None => {}
            }
        }
    }
}

/// Checks it against the version of the schema that it says it has.
#[track_caller]
fn agrees(v: &Value, strict: bool) {
    let c = Checker::of(v["schema"].as_u64().unwrap(), strict).run(v);
    assert!(c.errors.is_empty(), "{:#?}", c.errors);
}

#[test]
fn two_views_stay_the_same() {
    let before = two_views();
    let p = Project::parse(&before).unwrap();
    let after = p.to_file();
    assert_eq!(value(&before), value(&after), "nothing is lost, added or moved");
    let again = Project::parse(&after).unwrap();
    assert_eq!(p.model, again.model);
    assert_eq!(after, again.to_file(), "and it's written the same each time");

    let on = |diagram: &str, object: &str| {
        p.model.diagrams[diagram].placements.values().find(|p| p.object == object).map(|p| [p.x, p.y])
    };
    for o in ["shop", "bank"] {
        assert!(on("business", o).is_some() && on("support", o).is_some());
        assert_ne!(on("business", o), on("support", o), "the same object at different places");
    }
    assert!(on("business", "shopper").is_some());
    assert_eq!(on("support", "shopper"), None);
    let shared: BTreeSet<_> = p.model.diagrams.values().flat_map(|d| d.edges.values()).map(|e| &e.connection).collect();
    assert_eq!(shared.len(), 1);
    assert_eq!(p.model.connections[*shared.first().unwrap()].name, "Authorizes payment");
}

#[test]
fn two_views_agree_with_the_schema() {
    let v = value(&two_views());
    agrees(&v, true);
    agrees(&value(&Project::parse(&two_views()).unwrap().to_file()), true);

    // the checker notices what's wrong
    for (at, wrong) in [
        ("/type", json!("excalidraw")),
        ("/schema", json!(2)),
        ("/revision", json!(-1)),
        ("/model/landscape", json!({ "id": "landscape" })),
        ("/model/objects/shop/kind", json!("server")),
        ("/model/objects/shop/name", json!(null)),
        ("/model/connections/authorizes/id", json!("")),
        ("/model/diagrams/business/camera/scroll", json!([1.0])),
        ("/model/diagrams/support/edges/support-authorizes/labelAt", json!(1.5)),
    ] {
        let mut v = v.clone();
        *v.pointer_mut(at).unwrap_or_else(|| panic!("{at} is there")) = wrong;
        assert_eq!(Checker::new(false).run(&v).errors.len(), 1, "{at}");
    }
}

/// Something that a newer app may have added.
fn later() -> Map<String, Value> {
    json!({ "later": { "deep": [1, null, { "x": 0.5 }] } }).as_object().unwrap().clone()
}

fn s(s: &str) -> String {
    s.into()
}

fn map<T>(list: impl IntoIterator<Item = (Id, T)>) -> BTreeMap<Id, T> {
    list.into_iter().collect()
}

/// A model with every field of every record in use. A field that's added has to be added here to compile.
fn full_model() -> Model {
    let extra = later();
    let links = || vec![Link { id: s("l"), name: s("Code"), url: s("https://example.com"), extra: later() }];
    let style = || {
        Some(Style {
            stroke: Some(s("#1971c2")),
            background: Some(s("#a5d8ff")),
            fill_style: Some(s("hachure")),
            stroke_width: Some(4.0),
            stroke_style: Some(s("dashed")),
            roughness: Some(0.0),
            opacity: Some(50.0),
            extra: later(),
        })
    };
    let step = |id: &str, kind| Step { id: s(id), title: s("Title"), detail: s("*Detail*"), kind, extra: later() };
    let path = |id: &str, steps| Path { id: s(id), name: s("Path"), steps, extra: later() };
    let id = |i: &str| Some(s(i));
    let message = StepKind::Message { connection: id("c"), from: id("bank"), to: id("shop"), response: true };
    let object = Object {
        id: s("shop"),
        name: s("Shop"),
        kind: ObjectKind::App,
        subtype: Some(Subtype::WebApp),
        of: id("bank"),
        count: Some(2),
        parent: id("root"),
        domain: s("d"),
        external: true,
        status: Status::Future,
        caption: s("Sells"),
        description: s("# Shop"),
        places: vec![code::Place { repository: s("repo"), branch: s("next"), path: s("services/shop/main.rs"), line: Some(12), extra: later() }],
        links: links(),
        tags: vec![s("t")],
        technologies: vec![s("rust")],
        icon: id("rust"),
        teams: vec![s("team")],
        locked: true,
        groups: vec![s("g")],
        group_parent: id("g"),
        external_id: Some(s("erp-1")),
        handles: vec![s("repo:shop")],
        labels: [(s("cmdb"), s("4711"))].into(),
        created: 1,
        updated: 2,
        extra: extra.clone(),
    };
    let connection = Connection {
        id: s("c"),
        name: s("Pays"),
        from: s("shop"),
        to: s("bank"),
        via: id("queue"),
        direction: Direction::Both,
        relation: Some(Relation::Calls),
        status: Status::Deprecated,
        description: s("Text"),
        links: links(),
        tags: vec![s("t")],
        technologies: vec![s("rust")],
        external_id: Some(s("erp-2")),
        handles: vec![s("repo:a -> b")],
        labels: [(s("cmdb"), s("4711"))].into(),
        created: 1,
        updated: 2,
        extra: extra.clone(),
    };
    let edge = EdgeView {
        id: s("e"),
        connection: s("c"),
        from: s("p"),
        to: s("q"),
        x: 1.0,
        y: 2.0,
        points: vec![[0.0, 0.0], [10.0, 5.5]],
        start: Some([0.5, 1.0]),
        end: Some([0.5, 0.0]),
        route: Route::Straight,
        label_at: 0.25,
        lower: true,
        style: style(),
        extra: extra.clone(),
    };
    let inner = Placement { id: s("q"), object: s("web"), width: 1.0, height: 1.0, ..Default::default() };
    let inside = Inside {
        open: true,
        width: 5.0,
        height: 6.0,
        placements: map([(s("q"), inner)]),
        edges: map([(s("e"), edge.clone())]),
        extra: extra.clone(),
    };
    let placement = Placement {
        id: s("p"),
        object: s("shop"),
        x: 1.5,
        y: -2.0,
        width: 3.0,
        height: 4.0,
        z: 5.0,
        style: style(),
        inside: Some(inside),
        extra: extra.clone(),
    };
    let drawn = |kind: &str| {
        let v = json!({ "id": kind, "type": kind, "points": [[0, 0], [5, 5]], "customData": { "a": 1 }, "later": 2 });
        vec![Element::from_json(&v).unwrap()]
    };
    let diagram = Diagram {
        id: s("dia"),
        name: s("Diagram"),
        description: s("Text"),
        level: Level::App,
        scope: s("shop"),
        environment: id("live"),
        group: id("dg"),
        order: 1.5,
        placements: map([(s("p"), placement)]),
        edges: map([(s("e"), edge)]),
        drawing: drawn("freedraw"),
        under: drawn("something-new"),
        background: Some(s("#fff9db")),
        key: Some(KeyPlace { x: 1.0, y: 2.5, extra: later() }),
        camera: Some(Camera { scroll: [1.0, 2.0], zoom: 0.5, extra: later() }),
        landings: map([(s("shop"), s("dia"))]),
        created: 1,
        updated: 2,
        extra: extra.clone(),
    };
    let steps = vec![
        step("1", StepKind::Introduction),
        step("2", StepKind::Information),
        step("3", StepKind::Process { object: id("shop") }),
        step("4", message),
        step("5", StepKind::Alternate {
            paths: vec![
                path("a", vec![step("6", StepKind::Parallel { paths: vec![path("b", vec![])] })]),
                path("c", vec![step("7", StepKind::Process { object: None })]),
            ],
        }),
        step("8", StepKind::Subflow { flow: id("f") }),
        step("9", StepKind::Conclusion),
    ];
    let flow = Flow {
        id: s("f"),
        name: s("Flow"),
        diagram: s("dia"),
        description: s("Text"),
        order: 1.0,
        steps,
        created: 1,
        updated: 2,
        extra: extra.clone(),
    };
    let decision = Decision {
        id: s("adr"),
        number: 1,
        title: s("Use a queue"),
        status: DecisionStatus::Superseded,
        summary: s("Text"),
        context: s("Text"),
        decision: s("Text"),
        notes: s("Text"),
        date: Some(s("2026-12-29")),
        author: s("Ann"),
        links: links(),
        objects: vec![s("shop")],
        diagrams: vec![s("dia")],
        drafts: vec![s("draft")],
        decisions: vec![s("adr-0")],
        transitions: vec![Transition { status: DecisionStatus::Accepted, author: s("Ann"), time: 2, extra: later() }],
        created: 1,
        updated: 2,
        extra: extra.clone(),
    };
    let domain = Domain {
        handles: vec![s("repo:")],
        id: s("d"),
        name: s("Domain"),
        root: s("root"),
        description: s("Text"),
        order: 1.0,
        created: 1,
        updated: 2,
        extra: extra.clone(),
    };
    let landscape = Landscape {
        id: s("land"),
        name: s("Landscape"),
        description: s("Text"),
        default_domain: id("d"),
        words: Words::C4,
        checks: findings::Checks {
            limits: [("many-in".to_string(), 9)].into(),
            notes: [("ring:shop".to_string(), findings::Note { team: id("team"), left: Some(findings::Left { reason: s("Fine"), author: s("Ann"), time: 1, extra: later() }), about: vec![s("shop")], extra: later() })].into(),
            extra: later(),
        },
        code: code::CodeNotes {
            repositories: [("repo".to_string(), code::Repository { name: s("shop"), url: s("https://github.com/example/shop"), branch: s("trunk"), extra: later() })].into(),
            days: [("2026-12-29".to_string(), code::Day { found: 3, counted: 4, extra: later() })].into(),
            passed: [("repo:tools".to_string(), code::Passed { reason: s("Only for tests"), author: s("Ann"), time: 1, extra: later() })].into(),
            extra: later(),
        },
        rules: [(
            "rule".to_string(),
            rules::Rule {
                name: s("Apps have an owner"),
                why: s("Somebody has to be called"),
                severity: findings::Severity::High,
                off: true,
                check: rules::Check::Known(rules::What::Has { of: rules::Which { kinds: vec![ObjectKind::App], teams: vec![s("team")], ..Default::default() }, needs: vec![rules::Need::Owner] }.into()),
                except: [("shop".to_string(), rules::Except { reason: s("Fine"), author: s("Ann"), time: 1, extra: later() })].into(),
                from: s("basics/owner"),
                order: 1.0,
                extra: later(),
            },
        )]
        .into(),
        created: 1,
        updated: 2,
        extra: extra.clone(),
    };
    let diagram_group = DiagramGroup { id: s("dg"), name: s("Group"), scope: s("shop"), order: 1.0, extra: later() };
    let tag_group = TagGroup { id: s("tg"), name: s("Risk"), icon: s("warning"), order: 1.0, extra: later() };
    let tag =
        Tag { id: s("t"), name: s("High"), group: s("tg"), color: s("#e03131"), order: 1.0, extra: later() };
    let technology = Technology {
        docs: "https://docs.example.com".into(),
        news: "https://example.com/news".into(),
        id: s("rust"),
        name: s("Rust"),
        description: s("Text"),
        url: s("https://example.com"),
        icon: s("picture"),
        custom: true,
        area: Some(radar::Area::Data),
        verdict: Some(radar::Verdict { ring: radar::Ring::Hold, reason: s("Slow"), author: s("Ann"), time: 1, extra: later() }),
        extra: extra.clone(),
    };
    let team =
        Team { id: s("team"), name: s("Payments"), color: s("#2f9e44"), description: s("Text"), extra: later() };
    let environment = Environment {
        id: s("live"),
        name: s("Live"),
        description: s("Text"),
        color: s("#2f9e44"),
        order: 1.0,
        ties: BTreeMap::from([
            (s("shop/deployment/web"), runs::Tie { of: Some(s("shop")), extra: later(), ..Default::default() }), (s("shop/daemonset/agent"), runs::Tie { left: Some(s("It only watches")), extra: later(), ..Default::default() }),
        ]),
        created: 1,
        updated: 2,
        extra: later(),
    };
    let contract = Contract {
        id: s("con"), name: s("Orders API"), kind: ContractKind::Grpc, version: s("2.1"), description: s("Text"), text: s("message A {}"), file: s("api/orders.proto"), read: 3, url: s("https://example.com/orders"),
        servers: vec![Address { url: s("https://api.example.com"), description: s("Live"), extra: later() }], providers: vec![s("shop")], consumers: vec![s("shop")], created: 1, updated: 2, extra: later(),
    };
    let channel = Channel {
        id: s("cha"), name: s("Orders"), broker: Broker::Kafka, topic: s("orders.placed"), format: MessageFormat::Avro, schema: s("\"string\""), description: s("Text"), object: id("shop"),
        producers: vec![s("shop")], consumers: vec![s("shop")], created: 1, updated: 2, extra: later(),
    };
    let document = Document {
        id: s("doc"), title: s("How to deploy"), text: s("Text"), tags: vec![s("t")], objects: vec![s("shop")], diagrams: vec![s("dia")], decisions: vec![s("adr")],
        attachments: [(s("picture"), Attachment { name: s("a.png"), size: 3, extra: later() })].into(), created: 1, updated: 2, extra: later(),
    };
    fn one<T>(id: &str, v: T) -> Shared<T> {
        BTreeMap::from([(id.into(), Arc::new(v))]).into()
    }
    Model {
        landscape: Arc::new(landscape),
        domains: one("d", domain),
        objects: one("shop", object),
        connections: one("c", connection),
        diagrams: one("dia", diagram),
        diagram_groups: one("dg", diagram_group),
        flows: one("f", flow),
        tag_groups: one("tg", tag_group),
        tags: one("t", tag),
        technologies: one("rust", technology),
        teams: one("team", team),
        decisions: one("adr", decision),
        environments: one("live", environment),
        contracts: one("con", contract),
        channels: one("cha", channel),
        documents: one("doc", document),
        extra,
    }
}

fn full_project() -> Project {
    let model = full_model();
    let mut picture = FileData::from_bytes("image/png", &[1, 2, 3]);
    picture.id = s("picture");
    picture.extra = later();
    let version = Version {
        id: s("v"),
        name: s("First"),
        notes: s("Text"),
        author: s("Ann"),
        time: 1,
        revision: 3,
        model: Arc::new(model.clone()),
        extra: later(),
    };
    let draft = Draft {
        id: s("draft"),
        name: s("Queue"),
        description: s("Text"),
        author: s("Ann"),
        status: DraftStatus::Archived,
        contributors: vec![s("Ann")],
        base_revision: 3,
        base: Arc::new(model.clone()),
        revision: 4,
        model: model.clone(),
        created: 1,
        updated: 2,
        extra: later(),
    };
    let subject = || Subject { kind: s("object"), id: s("shop"), name: s("Shop"), extra: later() };
    let change = FieldChange {
        subject: subject(),
        field: s("name"),
        before: Some(json!("Shop")),
        after: Some(json!("Checkout")),
        extra: later(),
    };
    let entry = JournalEntry {
        id: s("j"),
        time: 1,
        author: s("Ann"),
        revision: 4,
        op: s("edit"),
        subject: Some(subject()),
        detail: s("Text"),
        changes: vec![change],
        extra: later(),
    };
    Project {
        id: s("project"),
        revision: 4,
        model,
        files: BTreeMap::from([(s("picture"), Arc::new(picture))]),
        versions: vec![version],
        drafts: vec![draft],
        journal: vec![entry],
        releases: vec![delivery::Release {
            id: s("r-1"), version: s("4.2.0"), objects: vec![delivery::Named { extra: later(), ..delivery::Named::of("shop", "Shop") }], environment: delivery::Named::of("live", "Live"), status: delivery::ReleaseStatus::TakenBack, time: 3, back: Some(4), notes: s("Went wrong"),
            author: s("Ann"), source: delivery::ReportedBy::Github, commit: s("9f2c1e7"), committed: Some(2), url: s("https://example.com/4.2.0"), created: 3, updated: 4, extra: later(),
        }],
        memories: vec![memory::Memory {
            id: s("m-1"), kind: memory::MemoryKind::Pitfall, title: s("It sleeps at night"), text: s("See [[Shop]]."), about: vec![memory::Seen { id: s("shop"), name: s("Shop"), print: s("01234567.89abcdef.01234567"), extra: later() }], author: s("Ann"), program: true,
            created: 1, updated: 3, confirmed: 2, confirmed_by: s("Ben"), times: 1, replaced_by: Some(s("m-2")), session: Some(s("s-1")), extra: later(),
        }],
        looks: vec![runs::Look {
            id: s("look"), environment: s("live"), cluster: s("home"), by: runs::SeenBy::Kubectl, time: 5, more: true, extra: later(), things: vec![runs::Thing {
                kind: runs::ThingKind::Ingress, namespace: s("shop"), name: s("web"), images: vec![s("web:1.0")], wanted: Some(2), ready: Some(1), off: true, leads: vec![s("shop/service/web")], at: vec![s("shop.example.com")], extra: later(),
            }],
        }],
        dashboards: vec![dashboards::Dashboard {
            id: s("board"), name: s("At a glance"), in_links: true, order: 1.0, created: 1, updated: 2, extra: later(), tiles: vec![dashboards::Tile {
                title: s("Objects"), x: 1, y: 2, w: 3, h: 2, unit: s("ms"), look: Some(1.0), bad: Some(2.0), extra: later(),
                ..dashboards::Tile::new(s("tile"), dashboards::Source::Own { measure: dashboards::Measure::Objects, domain: Some(s("business")), environment: Some(s("live")), weeks: Some(4) }, dashboards::Show::Status)
            }],
        }],
        schedule: Some(Schedule { on: true, last: Some(s("2026-12-25")), extra: later(), ..Default::default() }),
        extra: later(),
    }
}

#[test]
fn every_field_is_in_the_schema_and_survives() {
    let p = full_project();
    let v = value(&p.to_file());
    let c = Checker::of(3, true).run(&v);
    assert!(c.errors.is_empty(), "{:#?}", c.errors);

    // the schema has nothing that isn't written, and all records can hold what's unknown
    let schema = value(&text("docs/architecture/schema-3.json"));
    let mut defs = schema["$defs"].as_object().unwrap().clone();
    defs.insert("project".into(), schema);
    for (name, def) in &defs {
        for k in def.get("properties").and_then(Value::as_object).into_iter().flat_map(|m| m.keys()) {
            assert!(c.seen.contains(&format!("{name}.{k}")), "{name}.{k} is in the schema, but isn't written");
        }
        assert!(def.get("properties").is_none() || c.seen.contains(&format!("{name}.later")), "{name}");
    }

    let again = Project::parse(&p.to_file()).unwrap();
    assert_eq!(p.model, again.model);
    assert_eq!(p.versions, again.versions);
    assert_eq!(p.drafts, again.drafts);
    assert_eq!(p.journal, again.journal);
    assert_eq!(p.releases, again.releases);
    assert_eq!(p.memories, again.memories);
    assert_eq!((&p.looks, &p.dashboards), (&again.looks, &again.dashboards));
    assert_eq!(p.extra, again.extra, "without `type` and `schema`");
    assert_eq!(v, value(&again.to_file()));
}

#[test]
fn defaults_are_left_out() {
    let p = Project::parse(
        r#"{"type":"excalipanel","schema":1,"id":"p","revision":0,"model":{"landscape":{"id":"l","name":"L"},
        "connections":{"c":{"id":"c","from":"a","to":"b","direction":"outgoing","status":"live","tags":[],"via":null}},
        "flows":{"f":{"id":"f","name":"F","diagram":"d","steps":[{"id":"s","kind":"message","response":false}]}}}}"#,
    )
    .unwrap();
    let v = value(&p.to_file());
    assert_eq!(v["model"]["connections"]["c"], json!({ "id": "c", "from": "a", "to": "b" }));
    let step = &p.model.flows["f"].steps[0];
    assert!(step.extra.is_empty(), "what the kind knows isn't kept twice");
    assert_eq!(v["model"]["flows"]["f"]["steps"][0], json!({ "id": "s", "kind": "message" }));
    assert!(v.get("versions").is_none() && v.get("files").is_none());
    assert_eq!(EdgeView::default().label_at, 0.5);
}

#[test]
fn newer_schemas_are_refused() {
    let mut v = value(&two_views());
    v["schema"] = json!(SCHEMA + 1);
    assert_eq!(Project::parse(&v.to_string()).unwrap_err(), ReadError::Newer(4));
    // also if nothing else in it makes sense to this version
    let odd = r#"{"schema": 7, "model": [], "type": "excalipanel"}"#;
    assert_eq!(Project::parse(odd).unwrap_err(), ReadError::Newer(7));
    for bad in [json!(0), json!("1"), json!(1.5), json!(null)] {
        v["schema"] = bad;
        assert!(matches!(Project::parse(&v.to_string()), Err(ReadError::Malformed(_))), "{}", v["schema"]);
    }
}

/// The version that a project with a change to it is written as.
fn written(change: impl FnOnce(&mut Model)) -> u64 {
    let mut p = Project::parse(&two_views()).unwrap();
    change(&mut p.model);
    let v = value(&p.to_file());
    agrees(&v, true);
    v["schema"].as_u64().unwrap()
}

#[test]
fn only_what_is_new_makes_a_file_of_the_next_schema() {
    // apps of before still open what has nothing new in it
    assert_eq!(written(|_| ()), 1);
    assert_eq!(written(|m| Arc::make_mut(m.objects.get_mut("shop").unwrap()).caption = s("Sells")), 1);
    // and say that they're too old for the rest, in place of losing it
    assert_eq!(written(|m| Arc::make_mut(m.objects.get_mut("shop").unwrap()).kind = ObjectKind::Code), 2);
    assert_eq!(written(|m| Arc::make_mut(m.objects.get_mut("shop").unwrap()).subtype = Some(Subtype::Api)), 2);
    assert_eq!(written(|m| Arc::make_mut(&mut m.landscape).words = Words::C4), 2);
    assert_eq!(written(|m| Arc::make_mut(m.diagrams.get_mut("business").unwrap()).key = Some(KeyPlace::default())), 2);
    assert_eq!(written(|m| Arc::make_mut(m.diagrams.get_mut("business").unwrap()).level = Level::Landscape), 2);
    assert_eq!(written(|m| drop(m.environments.insert(s("live"), Arc::new(Environment { id: s("live"), name: s("Live"), ..Default::default() })))), 2);
    // and the third for what's written next to the objects
    assert_eq!(written(|m| drop(m.contracts.insert(s("c"), Arc::new(Contract { id: s("c"), name: s("C"), ..Default::default() })))), 3);
    assert_eq!(written(|m| drop(m.channels.insert(s("c"), Arc::new(Channel { id: s("c"), name: s("C"), ..Default::default() })))), 3);
    assert_eq!(written(|m| drop(m.documents.insert(s("c"), Arc::new(Document { id: s("c"), title: s("C"), ..Default::default() })))), 3);
    // releases came later than that
    let mut p = Project::parse(&two_views()).unwrap();
    p.releases.push(delivery::Release { id: s("r"), environment: delivery::Named::of("live", ""), ..Default::default() });
    let v = value(&p.to_file());
    agrees(&v, true);
    assert_eq!(v["schema"], json!(3));
    // and so did memories
    let mut p = Project::parse(&two_views()).unwrap();
    p.memories.push(memory::Memory { id: s("m"), title: s("M"), ..Default::default() });
    let v = value(&p.to_file());
    agrees(&v, true);
    assert_eq!(v["schema"], json!(3));
    // and what runs and dashboards later than these
    for what in ["looks", "dashboards"] {
        let mut v = value(&two_views());
        v[what] = if what == "looks" { json!([{ "id": "l", "environment": "live", "cluster": "home", "time": 1, "things": [] }]) } else { json!([{ "id": "d", "name": "D" }]) };
        let v = value(&Project::parse(&v.to_string()).unwrap().to_file());
        agrees(&v, true);
        assert_eq!((v["schema"].as_u64(), v[what].as_array().map(Vec::len)), (Some(3), Some(1)));
    }
    // what's only in a version or a proposal counts too
    let mut p = Project::parse(&two_views()).unwrap();
    let mut m = p.model.clone();
    Arc::make_mut(&mut m.landscape).words = Words::C4;
    p.versions.push(Version { id: s("v"), name: s("V"), notes: s(""), author: s(""), time: 0, revision: 0, model: Arc::new(m), extra: Map::new() });
    assert_eq!(value(&p.to_file())["schema"], json!(2));
    let again = Project::parse(&p.to_file()).unwrap();
    assert_eq!(again.versions, p.versions);
}

#[test]
fn drawings_are_not_projects() {
    let mut scene = Scene::default();
    scene.elements.push(Arc::new(Element::default()));
    let drawing = scene.to_file();
    assert_eq!(Project::parse(&drawing).unwrap_err(), ReadError::NotProject(Some("excalidraw".into())));
    // not even with a project's things in it
    let mut v = value(&drawing);
    v["schema"] = json!(1);
    v["model"] = value(&two_views())["model"].clone();
    assert!(matches!(Project::parse(&v.to_string()), Err(ReadError::NotProject(_))));
    assert!(Scene::parse(&two_views()).is_err(), "and projects aren't drawings");

    assert_eq!(Project::parse("[1, 2]").unwrap_err(), ReadError::NotProject(None));
    assert_eq!(Project::parse("{}").unwrap_err(), ReadError::NotProject(None));
    assert!(matches!(Project::parse("Hello"), Err(ReadError::NotJson(_))));
    let whole = two_views();
    assert!(matches!(Project::parse(&whole[..whole.len() / 2]), Err(ReadError::NotJson(_))));
    assert!(Project::parse(&format!("\u{feff}{whole}")).is_ok());
}

#[test]
fn what_cannot_be_kept_is_refused() {
    let bad = |from: &str, to: &str, with: &str| {
        let t = two_views();
        assert!(t.contains(from), "{from}");
        match Project::parse(&t.replacen(from, to, 1)) {
            Err(ReadError::Malformed(e)) => assert!(e.contains(with), "{e}"),
            r => panic!("{with}: {:?}", r.map(|p| p.id)),
        }
    };
    // ids that are there twice, which most readers would take the last of
    bad(r#""shopper": {"#, r#""shop": {"#, "`shopper` is stored as `shop`");
    let shop = r#""shop": {"id": "shop", "name": "", "kind": "app", "domain": "d"}"#;
    bad(r#""objects": {"#, &format!(r#""objects": {{ {shop},"#), "`shop` is there twice");
    let placed = r#""business-shop": {"id": "business-shop", "object": "", "x": 0, "y": 0, "width": 1, "height": 1}"#;
    bad(r#""placements": {"#, &format!(r#""placements": {{ {placed},"#), "`business-shop` is there twice");
    bad("\"kind\": \"actor\"", "\"kind\": \"robot\"", "robot");
    bad("\"from\": \"shop\",", "", "from");
    // a drawing leaves out what it can't read, but here it would be gone with the next save
    bad("\"type\": \"text\"", "\"typ\": \"text\"", "note");
    bad("\"model\": {", "\"files\": {\"a\": {\"id\": \"a\"}}, \"model\": {", "mimeType");
}

#[test]
fn invalid_projects_say_what_to_expect() {
    let expected = value(&text("tests/data/architecture/invalid/expected.json"));
    let expected = expected.as_object().unwrap();
    let contract = text("docs/architecture/contract.md");
    let mut files = BTreeSet::new();
    for f in std::fs::read_dir(path("tests/data/architecture/invalid")).unwrap() {
        let f = f.unwrap().path();
        if f.extension().is_some_and(|e| e == "excalipanel") {
            files.insert(f.file_stem().unwrap().to_str().unwrap().to_string());
        }
    }
    assert_eq!(files, expected.keys().cloned().collect(), "each has its entry");
    for (name, e) in expected {
        let t = text(&format!("tests/data/architecture/invalid/{name}.excalipanel"));
        agrees(&value(&t), true);
        let p = Project::parse(&t).unwrap_or_else(|e| panic!("{name}: {e}"));
        serde_json::from_value::<Code>(e["code"].clone()).unwrap_or_else(|e| panic!("{name}: {e}"));
        let id = e["id"].as_str().unwrap();
        assert!(Kind::ALL.iter().any(|k| p.model.get(*k, id).is_some()), "{name}: {id} is in it");
        assert!(contract.contains(&format!("`{name}`")), "{name} is in the contract");
    }
}

#[test]
fn any_record_can_be_taken_and_put_back() {
    let full = full_model();
    let ids = ["land", "d", "shop", "c", "dia", "dg", "f", "tg", "t", "rust", "team", "adr", "live", "con", "cha", "doc"];
    assert_eq!(ids.len(), Kind::ALL.len());
    let mut m = Model::default();
    for (kind, id) in Kind::ALL.iter().zip(ids) {
        let r = full.get(*kind, id).unwrap_or_else(|| panic!("{kind:?}"));
        assert_eq!((r.kind(), r.id()), (*kind, id));
        assert_eq!(full.get(*kind, "other"), None);
        assert_eq!(serde_json::from_value::<Record>(json!(r)).unwrap(), r);
        assert!(json!(r).get(json!(kind).as_str().unwrap()).is_some(), "named by its kind");
        assert!(!m.set(*kind, "other", Some(r.clone())), "an id that isn't its own");
        let wrong = if *kind == Kind::Tag { Kind::Team } else { Kind::Tag };
        assert!(!m.set(wrong, id, Some(r.clone())));
        assert!(m.set(*kind, id, Some(r)));
    }
    m.extra = full.extra.clone();
    assert_eq!(m, full);
    for (kind, id) in Kind::ALL.iter().zip(ids) {
        assert_eq!(m.set(*kind, id, None), *kind != Kind::Landscape);
        assert_eq!(m.get(*kind, id).is_some(), *kind == Kind::Landscape);
    }
    assert_eq!(full.objects.len(), 1, "a copy of a model is on its own");
}

#[test]
fn commands_are_as_documented() {
    let contract = text("docs/architecture/contract.md");
    let mut blocks = contract.split("```json\n").skip(1).map(|b| b.split("```").next().unwrap());
    let mut find = |what: &str| value(blocks.find(|b| b.contains(what)).unwrap_or_else(|| panic!("{what}")));

    let asked = find("\"commands\"");
    let t: Transaction = serde_json::from_value(asked.clone()).unwrap();
    assert_eq!(json!(t), asked);
    let ops: BTreeSet<_> = asked["commands"].as_array().unwrap().iter().map(|c| c["op"].as_str().unwrap()).collect();
    assert_eq!(ops, ["delete", "hide", "move", "patch", "place", "put", "show", "unplace"].into());

    let done = find("\"changes\"");
    let c: ChangeSet = serde_json::from_value(done.clone()).unwrap();
    assert_eq!(json!(c), done);

    let refused = find("\"code\"");
    let e: Error = serde_json::from_value(refused.clone()).unwrap();
    assert_eq!(e.code, Code::MissingReference);
    assert_eq!(json!(e), refused);
}

/// What the program is built of is also there when the image is built, as that only gets what `.dockerignore` lets in.
#[test]
fn the_image_gets_all_that_is_built_in() {
    let root = path("").canonicalize().unwrap();
    let lines = std::fs::read_to_string(root.join(".dockerignore")).unwrap();
    let (allowed, not): (Vec<&str>, Vec<&str>) = lines.lines().filter(|l| !l.is_empty() && !l.starts_with('#') && *l != "*").partition(|l| l.starts_with('!'));
    let mut next = vec![root.join("src"), root.join("service/src"), root.join("cli/src")];
    let mut found = 0;
    while let Some(p) = next.pop() {
        if p.is_dir() {
            next.extend(std::fs::read_dir(&p).unwrap().map(|e| e.unwrap().path()));
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&p) else { continue };
        for part in text.split("include_").skip(1).filter_map(|r| r.strip_prefix("str!(\"").or(r.strip_prefix("bytes!(\""))) {
            let file = p.parent().unwrap().join(part.split('"').next().unwrap());
            let Ok(file) = file.canonicalize() else { continue };
            let file = file.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
            let under = |a: &&str| file == *a || file.starts_with(&format!("{a}/"));
            assert!(allowed.iter().any(|a| under(&&a[1..])) && !not.iter().any(under), "{file} doesn't get into the image");
            found += 1;
        }
    }
    assert!(found > 20, "{found}");
}
