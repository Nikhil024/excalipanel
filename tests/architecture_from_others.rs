//! D04: models that were written for Structurizr, LikeC4 and Backstage. The files are made up here, from what is said in public of these
//! formats. None of them is from any of these tools.

use excalidraw_rs::architecture::foreign::{Foreign, main_of, structurizr, unpacked, which};
use excalidraw_rs::architecture::hand::{Gone, Shelf, Source, alone};
use excalidraw_rs::architecture::*;
use excalidraw_rs::model::new_id;
use std::collections::BTreeMap;
use std::io::Write;

fn empty() -> Session {
    Session::new(Project::empty("Empty", "Main"))
}

fn looked(s: &Session, files: &dyn Shelf, main: &str) -> Import {
    read_import_from(s.model(), &s.project().id, &Source { main, shelf: files }, Known::Update, Gone::Keep, &mut new_id, 5)
}

fn taken(s: &mut Session, files: &dyn Shelf, main: &str) -> Import {
    let i = looked(s, files, main);
    assert!(i.issues.is_empty(), "{:#?}", i.issues);
    let all = i.finished(s.model(), &mut new_id, 5);
    s.run("Import", None, all).unwrap_or_else(|e| panic!("{e:?}"));
    // the same again changes nothing
    let again = looked(s, files, main);
    assert!(again.issues.is_empty() && again.is_empty(), "{:?}", again.rows.iter().filter(|r| r.action != Action::Keep).collect::<Vec<_>>());
    i
}

fn files(l: &[(&str, &str)]) -> BTreeMap<String, String> {
    l.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
}

/// All things as lines, to look at them together.
fn things(m: &Model) -> Vec<String> {
    let mut l: Vec<String> = m.objects.values().filter(|o| !matches!(o.kind, ObjectKind::Root)).map(|o| {
        let sub = o.subtype.map(|s| format!("/{}", s.id())).unwrap_or_default();
        let n = o.count.map(|n| format!(" x{n}")).unwrap_or_default();
        format!("{}{sub} {}{n}{}", serde_json::to_value(o.kind).unwrap().as_str().unwrap(), if o.kind.is_deployed() { format!("{}: {}", m.name_of(Kind::Environment, &o.domain), m.path_of(&o.id)) } else { m.path_of(&o.id) }, if o.external { " (external)" } else { "" })
    }).collect();
    l.sort();
    l
}

fn lines(m: &Model) -> Vec<String> {
    let mut l: Vec<String> = m.connections.values().map(|c| {
        let t: Vec<String> = c.technologies.iter().map(|t| m.name_of(Kind::Technology, t)).collect();
        format!("{} -> {}: {}{}", m.path_of(&c.from), m.path_of(&c.to), c.name, if t.is_empty() { String::new() } else { format!(" [{}]", t.join(", ")) })
    }).collect();
    l.sort();
    l
}

fn on<'a>(m: &'a Model, name: &str) -> (Vec<String>, &'a Diagram) {
    let d = m.diagrams.values().find(|d| d.name == name).unwrap_or_else(|| panic!("no diagram {name}: {:?}", m.diagrams.values().map(|d| &d.name).collect::<Vec<_>>()));
    let mut l: Vec<String> = d.placements.values().map(|p| m.name_of(Kind::Object, &p.object)).collect();
    l.sort();
    (l, d)
}

const WORKSPACE: &str = r#"
// made up for this test
!const ORG "Example"
workspace "Lamps" "All that sells lamps" {
    !identifiers hierarchical
    !docs docs
    !script groovy {
        println "this is never run"
    }
    model {
        properties {
            "structurizr.groupSeparator" "/"
        }
        shopper = person "Shopper" "Buys lamps"
        group "${ORG}" {
            shop = softwareSystem "Lamp shop" "Sells lamps" {
                group "Front" {
                    web = container "Web" "What shoppers see" "TypeScript, React" "Browser"
                }
                api = container "API" "Does the work" "Go" {
                    prices = component "Prices" "Knows what things cost" "Go"
                    orders = component "Orders" {
                        technology "Go"
                        -> prices "Asks"
                    }
                    url https://github.com/example/lamps/tree/main/api
                    !docs more
                }
                db = container "Database" "" "PostgreSQL"
                jobs = container "Jobs" "" "" "Queue,Slow"
                web -> api "Asks for prices" "JSON/HTTPS"
                api -> db "Stores orders"
                api.orders -> db "Reads and writes" {
                    tags "Risky" "Slow"
                    url https://example.com/orders
                }
            }
        }
        bank = softwareSystem "Bank" "Takes the money" "External"
        shopper -> shop.web "Looks at lamps"
        shop.api -> bank "Asks for money" "HTTPS"
        shop.api -> bank "Gives money back"
        shop -> shop.web "Has it"

        deploymentEnvironment "Live" {
            deploymentNode "Cloud" "" "Amazon Web Services" {
                balancer = infrastructureNode "Balancer" "Spreads the load"
                nodes = deploymentNode "Cluster" "" "Kubernetes" "" 3 {
                    webs = containerInstance shop.web
                    apis = containerInstance shop.api
                    containerInstance shop.api
                }
                balancer -> webs "Sends on"
                webs -> apis "Asks"
            }
        }
    }
    views {
        systemLandscape "everything" {
            include *
            autolayout lr
        }
        systemContext shop "context" "Who uses the shop" {
            include *
            exclude bank
        }
        container shop "inside" {
            title "Inside the shop"
            include *
            exclude "shop.api -> bank"
        }
        component shop.api {
            include *
        }
        dynamic shop "buying" "Buying a lamp" {
            shopper -> shop.web "Chooses a lamp"
            1: shop.web -> shop.api "Orders it"
            shop.api -> shop.web "Says that it's on its way"
        }
        deployment shop "Live" "live" {
            include *
        }
        filtered "context" include "Risky"
        styles {
            element "Browser" {
                shape WebBrowser
            }
        }
        theme https://example.com/theme.json
    }
}
"#;

#[test]
fn a_workspace_of_structurizr_becomes_a_model() {
    let mut s = empty();
    assert_eq!(which("", WORKSPACE), Some(Foreign::Structurizr));
    let i = taken(&mut s, &alone("workspace.dsl", WORKSPACE), "workspace.dsl");
    assert_eq!(i.from, Some(Foreign::Structurizr));
    let m = s.model();
    assert_eq!(things(m), [
        "actor Shopper", "app Lamp shop / API", "app/web-app Lamp shop / Web", "component Lamp shop / API / Orders", "component Lamp shop / API / Prices", "group Example", "group Front",
        "infrastructure Live: Cloud / Balancer", "instance Live: Cloud / Cluster / API", "instance Live: Cloud / Cluster / API", "instance Live: Cloud / Cluster / Web", "node Live: Cloud", "node Live: Cloud / Cluster x3",
        "store Lamp shop / Database", "store/queue Lamp shop / Jobs", "system Bank (external)", "system Lamp shop",
    ]);
    assert_eq!(lines(m), [
        "Cloud / Balancer -> Cloud / Cluster / Web: Sends on", "Lamp shop / API -> Bank: Asks for money [HTTPS]", "Lamp shop / API -> Bank: Gives money back", "Lamp shop / API -> Lamp shop / Database: Stores orders",
        "Lamp shop / API / Orders -> Lamp shop / API / Prices: Asks", "Lamp shop / API / Orders -> Lamp shop / Database: Reads and writes", "Lamp shop / Web -> Lamp shop / API: Asks for prices [JSON/HTTPS]", "Shopper -> Lamp shop / Web: Looks at lamps",
    ]);
    let risky = m.connections.values().find(|c| c.name == "Reads and writes").unwrap();
    assert_eq!((risky.tags.len(), risky.links[0].url.as_str()), (2, "https://example.com/orders"));
    let api = m.objects.values().find(|o| o.name == "API" && o.kind == ObjectKind::App).unwrap();
    assert_eq!((api.caption.as_str(), api.links[0].url.as_str(), api.external_id.as_deref()), ("Does the work", "https://github.com/example/lamps/tree/main/api", Some("shop.api")));
    // what's known of technologies comes with them
    assert!(m.technologies.values().any(|t| t.name == "PostgreSQL" && !t.icon.is_empty()));

    assert_eq!(on(m, "System landscape").0, ["Bank", "Lamp shop", "Shopper"]);
    assert_eq!(on(m, "Who uses the shop").0, ["Lamp shop", "Shopper"]);
    let (l, d) = on(m, "Inside the shop");
    assert_eq!((l.join(", "), d.level), ("API, Bank, Database, Jobs, Shopper, Web".into(), Level::App));
    assert!(!d.edges.values().any(|e| m.connections[&e.connection].name.contains("money")), "that was left out");
    assert_eq!(on(m, "API").0, ["Database", "Orders", "Prices", "Web", "Bank"].map(String::from).to_vec().tap_sorted());
    let f = m.flows.values().next().unwrap();
    assert_eq!((f.name.as_str(), f.steps.len()), ("Buying a lamp", 3));
    assert!(matches!(&f.steps[2].kind, StepKind::Message { response: true, connection: Some(_), .. }));
    assert_eq!(on(m, "Lamp shop (Live)").1.level, Level::Deployment);

    // what isn't taken over is told, with its line and why
    let told: Vec<(usize, &str)> = i.notes.iter().map(|n| (n.line.unwrap_or(0), n.message.as_str())).collect();
    for (line, what) in [(6, "`!docs` isn't read"), (7, "`!script` isn't run"), (11, "`properties` aren't taken over"), (44, "is between something and what it's in"), (55, "isn't taken over: between groups"), (83, "`filtered`"), (89, "`theme` isn't taken over")] {
        assert!(told.iter().any(|(l, m)| (*l as i64 - line).abs() <= 1 && m.contains(what)), "{line} {what}: {told:#?}");
    }
}

trait Sorted {
    fn tap_sorted(self) -> Self;
}
impl Sorted for Vec<String> {
    fn tap_sorted(mut self) -> Self {
        self.sort();
        self
    }
}

#[test]
fn a_workspace_that_changed_is_brought_up_to_date() {
    let mut s = empty();
    taken(&mut s, &alone("workspace.dsl", WORKSPACE), "workspace.dsl");
    let api = s.model().objects.values().find(|o| o.external_id.as_deref() == Some("shop.api")).unwrap().id.clone();
    let n = s.model().connections.len();
    let new = WORKSPACE.replace("container \"API\" \"Does the work\"", "container \"Backend\" \"Does all of the work\"").replace("\"Stores orders\"", "\"Keeps orders\"");
    let i = taken(&mut s, &alone("workspace.dsl", &new), "workspace.dsl");
    assert_eq!((s.model().objects[&api].name.as_str(), s.model().objects[&api].caption.as_str(), s.model().connections.len()), ("Backend", "Does all of the work", n));
    assert!(s.model().connections.values().any(|c| c.name == "Keeps orders"));
    assert!(i.rows.iter().filter(|r| r.action == Action::New && r.kind != Kind::Diagram).count() == 0, "{:?}", i.rows.iter().filter(|r| r.action == Action::New).collect::<Vec<_>>());
}

#[test]
fn other_files_are_only_read_from_the_same_folder() {
    let f = files(&[
        ("workspace.dsl", "workspace extends base/base.dsl {\n  model {\n    !include parts\n    !include https://example.com/x.dsl\n    web -> pay \"Pays\"\n  }\n}\n"),
        ("base/base.dsl", "workspace \"Base\" {\n  model {\n    !include ../people.dsl\n  }\n}\n"),
        ("people.dsl", "ann = person \"Ann\"\n"),
        ("parts/a.dsl", "shop = softwareSystem \"Shop\" {\n  web = container \"Web\"\n}\n"),
        ("parts/b.dsl", "pay = softwareSystem \"Pay\"\nann -> shop \"Uses\"\n"),
    ]);
    let mut s = empty();
    let i = taken(&mut s, &f, "workspace.dsl");
    assert_eq!(things(s.model()), ["actor Ann", "app Shop / Web", "system Pay", "system Shop"]);
    assert_eq!(s.model().connections.len(), 2);
    assert!(i.notes.iter().any(|n| n.message.contains("isn't fetched") && n.line == Some(4) && n.file == "workspace.dsl"), "{:?}", i.notes);
    // what leads out of the folder isn't read, and neither is what isn't there
    for (what, says) in [("../../etc/passwd", "isn't in this folder"), ("/etc/passwd", "isn't in this folder"), ("nothing.dsl", "isn't there")] {
        let i = looked(&empty(), &files(&[("workspace.dsl", &format!("workspace {{\n  model {{\n    !include {what}\n  }}\n}}\n"))]), "workspace.dsl");
        assert!(i.commands.is_empty() && i.issues[0].line == Some(3) && i.issues[0].message.contains(says), "{:?}", i.issues);
    }
    // a file that includes itself ends
    let i = looked(&empty(), &files(&[("workspace.dsl", "workspace {\n  !include workspace.dsl\n}\n")]), "workspace.dsl");
    assert!(!i.issues.is_empty());
    let mut s = empty();
    let i = looked(&mut s, &alone("w.dsl", "workspace extends https://example.com/w.dsl {\n}\n"), "w.dsl");
    assert!(i.issues[0].message.contains("isn't fetched"));
}

#[test]
fn mistakes_in_a_workspace_are_told_with_their_line() {
    for (text, line, says) in [
        ("workspace {\n  model {\n    a = person \"A\"\n    a -> b \"Uses\"\n  }\n}\n", 4, "There's nothing called “b”"),
        ("workspace {\n  model {\n    a = person \"A\"\n    a = person \"B\"\n  }\n}\n", 4, "is in line 3 already"),
        ("workspace {\n  model {\n    w = container \"W\"\n  }\n}\n", 3, "has to be in a softwareSystem"),
        ("workspace {\n  model {\n    a = person \"A\"\n", 3, "aren't closed"),
        ("workspace {\n  model {\n  }\n}\n}\n", 5, "a `}` too many"),
        ("workspace {\n  model {\n    deploymentEnvironment \"L\" {\n      deploymentNode \"N\" {\n        containerInstance x\n      }\n    }\n  }\n}\n", 5, "“x” that could run there"),
    ] {
        let i = looked(&empty(), &alone("w.dsl", text), "w.dsl");
        assert!(i.issues.iter().any(|i| i.line == Some(line) && i.message.contains(says)), "{says}: {:?}", i.issues);
    }
}

const LIKEC4: &str = r#"
specification {
  element actor { style { shape person } }
  element system
  element container
  element component
  element database { style { shape storage } }
  element domain
  relationship async
  tag old
  deploymentNode environment
  deploymentNode vm
  color custom #FF0000
}
model {
  shopper = actor 'Shopper' 'Buys lamps'
  sales = domain 'Sales' {
    shop = system 'Lamp shop' {
      description 'Sells lamps'
      #old
      link https://example.com/shop 'Docs'
      metadata { team 'x' }
      web = container 'Web' {
        technology 'React'
        -> api 'Asks for prices'
      }
      api = container 'API' {
        description '''
          Does the work.
            And more.
        '''
        prices = component 'Prices' {
          price = component 'Price' {
            deep = component 'Too deep'
          }
        }
      }
      data = database 'Data' { technology 'PostgreSQL' }
      api -[async]-> data 'Stores orders' { technology 'SQL' }
    }
  }
  bank = system 'Bank' { #external }
  database lonely 'Lonely'
  shopper -> shop.web 'Looks at lamps'
  shop.api -> bank 'Asks for money'
  shop.api.prices.price.deep -> data 'Reads'
  extend sales.shop {
    jobs = container 'Jobs'
  }
}
"#;
const VIEWS: &str = r#"
views {
  view index {
    title 'Everything'
    include *
  }
  view inside of shop {
    title 'Inside'
    include *, -> bank
    exclude jobs
    autoLayout LeftRight
  }
  view some of shop { include web, api.*, * where tag is #old }
  dynamic view buying {
    title 'Buying'
    shopper -> web 'Chooses'
    web -> api 'Orders'
    web <- api 'Confirms'
  }
  deployment view live { title 'Live' include * }
}
deployment {
  environment live 'Live' {
    vm one 'First' {
      instanceOf shop.web
      apis = instanceOf shop.api
    }
    vm two 'Second' { instanceOf shop.data }
    one -> two 'Asks'
  }
}
"#;

#[test]
fn files_of_likec4_are_one_model() {
    assert_eq!(which("model.c4", "x"), Some(Foreign::LikeC4));
    assert_eq!(which("", LIKEC4), Some(Foreign::LikeC4));
    let f = files(&[("a/model.c4", LIKEC4), ("a/views.likec4", VIEWS), ("a/readme.md", "views {")]);
    let mut s = empty();
    let i = taken(&mut s, &f, "a/model.c4");
    let m = s.model();
    assert_eq!(things(m), [
        "actor Shopper", "app Lamp shop / API", "app Lamp shop / Jobs", "app Lamp shop / Web", "code Lamp shop / API / Prices / Price", "component Lamp shop / API / Prices", "group Sales",
        "instance Live: First / API", "instance Live: First / Web", "instance Live: Second / Data", "node/server Live: First", "node/server Live: Second", "store/database Lamp shop / Data", "system Bank (external)", "system Lamp shop",
        "system Lonely",
    ]);
    assert_eq!(lines(m), [
        "First -> Second: Asks", "Lamp shop / API -> Bank: Asks for money", "Lamp shop / API -> Lamp shop / Data: Stores orders [SQL]", "Lamp shop / API / Prices / Price -> Lamp shop / Data: Reads",
        "Lamp shop / Web -> Lamp shop / API: Asks for prices", "Shopper -> Lamp shop / Web: Looks at lamps",
    ]);
    let get = |n: &str| m.objects.values().find(|o| o.name == n && !o.kind.is_deployed()).unwrap();
    assert_eq!(get("API").caption, "Does the work.\n  And more.");
    assert_eq!((get("Lamp shop").tags.len(), get("Lamp shop").links[0].name.as_str(), get("Lamp shop").groups.len()), (1, "Docs", 1));
    assert_eq!(on(m, "Inside").0, ["API", "Bank", "Data", "Shopper", "Web"]);
    assert_eq!(on(m, "Everything").0, ["Bank", "Lonely", "Shopper"].map(String::from).to_vec().tap_sorted().into_iter().chain([] as [String; 0]).collect::<Vec<_>>().tap_with(m));
    let f = m.flows.values().next().unwrap();
    assert!(matches!(&f.steps[2].kind, StepKind::Message { response: true, connection: Some(_), .. }), "{:?}", f.steps[2]);
    let told: Vec<&str> = i.notes.iter().map(|n| n.message.as_str()).collect();
    for what in ["`metadata` isn't taken over", "“Too deep” is further down", "“Lonely” is in nothing", "picks by a condition", "All of the environment is on its diagram"] {
        assert!(told.iter().any(|t| t.contains(what)), "{what}: {told:#?}");
    }
    assert!(i.notes.iter().any(|n| n.file == "a/views.likec4"));
}

trait With {
    fn tap_with(self, m: &Model) -> Self;
}
impl With for Vec<String> {
    /// A group is around what's in it, so it's there as well.
    fn tap_with(mut self, m: &Model) -> Self {
        if m.diagrams.values().any(|d| d.name == "Everything" && d.placements.values().any(|p| m.name_of(Kind::Object, &p.object) == "Sales")) {
            self.push("Sales".into());
        }
        self.tap_sorted()
    }
}

#[test]
fn mistakes_in_likec4_are_told_with_their_line() {
    for (text, line, says) in [
        ("model {\n  a = system 'A'\n  a -> b 'x'\n}\n", 3, "There's nothing called “b”"),
        ("model {\n  a = system 'A'\n  a = system 'B'\n}\n", 3, "is in line 2 already"),
        ("model {\n  a = system 'A' {\n", 2, "isn't closed"),
        ("model {\n  a = system 'A\n}\n", 2, "never ends"),
    ] {
        let i = looked(&empty(), &alone("m.c4", text), "m.c4");
        assert!(i.issues.iter().any(|i| i.line == Some(line) && i.message.contains(says)), "{says}: {:?}", i.issues);
    }
}

const CATALOG: &str = "\
apiVersion: backstage.io/v1alpha1
kind: Domain
metadata:
  name: sales
  description: Sells things
spec:
  owner: team-shop
---
apiVersion: backstage.io/v1alpha1
kind: System
metadata:
  name: lamp-shop
  title: Lamp shop
  description: Sells lamps
  links:
    - url: https://example.com/shop
      title: Docs
spec:
  owner: group:default/team-shop
  domain: sales
---
apiVersion: backstage.io/v1alpha1
kind: Component
metadata:
  name: shop-web
  annotations:
    backstage.io/source-location: url:https://github.com/example/lamps/tree/main/web
  tags: [typescript]
spec:
  type: website
  lifecycle: production
  owner: team-shop
  system: lamp-shop
  consumesApis: [shop-api]
---
apiVersion: backstage.io/v1alpha1
kind: Component
metadata:
  name: shop-backend
  annotations:
    github.com/project-slug: example/lamps
spec:
  type: service
  lifecycle: deprecated
  owner: user:ann
  system: lamp-shop
  providesApis: [shop-api]
  dependsOn:
    - resource:orders-db
    - component:nobody-knows
---
apiVersion: backstage.io/v1alpha1
kind: Component
metadata:
  name: prices
spec:
  type: library
  owner: team-shop
  subcomponentOf: shop-backend
---
apiVersion: backstage.io/v1alpha1
kind: Resource
metadata:
  name: orders-db
spec:
  type: database
  owner: team-shop
  system: lamp-shop
---
apiVersion: backstage.io/v1alpha1
kind: Component
metadata:
  name: orphan
spec:
  type: cronjob
  lifecycle: experimental
  owner: others
---
apiVersion: backstage.io/v1alpha1
kind: API
metadata:
  name: shop-api
spec:
  type: openapi
  lifecycle: production
  owner: team-shop
  definition:
    $text: https://example.com/openapi.yaml
---
apiVersion: backstage.io/v1alpha1
kind: Group
metadata:
  name: team-shop
spec:
  type: team
  profile:
    displayName: The shop team
  children: []
---
apiVersion: backstage.io/v1alpha1
kind: User
metadata:
  name: ann
spec: {}
---
apiVersion: backstage.io/v1alpha1
kind: Location
metadata:
  name: more
spec:
  targets:
    - ./more/catalog.yaml
    - https://example.com/catalog.yaml
";
const MORE: &str = "\
apiVersion: backstage.io/v1alpha1
kind: Component
metadata:
  name: mailer
spec:
  type: service
  owner: team-shop
  system: mail
";

#[test]
fn a_catalogue_of_backstage_becomes_a_model() {
    assert_eq!(which("", CATALOG), Some(Foreign::Backstage));
    let mut s = empty();
    let f = files(&[("catalog-info.yaml", CATALOG), ("more/catalog.yaml", MORE)]);
    let i = taken(&mut s, &f, "catalog-info.yaml");
    let m = s.model();
    assert_eq!(things(m), [
        "app/job Without a system / Orphan", "app/service Lamp shop / Shop backend", "app/service Mail / Mailer", "app/web-app Lamp shop / Shop web", "component Lamp shop / Shop backend / Prices",
        "store/database Lamp shop / Orders DB", "system Lamp shop", "system Mail", "system Without a system",
    ]);
    assert_eq!(lines(m), ["Lamp shop / Shop backend -> Lamp shop / Orders DB: ", "Lamp shop / Shop web -> Lamp shop / Shop backend: Shop API [REST]"]);
    let get = |n: &str| m.objects.values().find(|o| o.name == n).unwrap();
    assert_eq!(m.name_of(Kind::Domain, &get("Lamp shop").domain), "Sales");
    assert_eq!(m.name_of(Kind::Domain, &get("Mail").domain), "Other systems");
    assert_eq!(m.name_of(Kind::Team, &get("Shop web").teams[0]), "The shop team");
    assert_eq!(get("Shop backend").status, Status::Deprecated);
    assert_eq!(get("Shop web").links[0].url, "https://github.com/example/lamps/tree/main/web");
    let told: Vec<String> = i.notes.iter().map(|n| n.message.clone()).collect();
    for what in ["`nobody-knows`", "People of teams", "owned by one person", "https://example.com/catalog.yaml", "The system “Mail” isn't in the files", "What 1 APIs look like"] {
        assert!(told.iter().any(|t| t.contains(&what.replace('`', ""))), "{what}: {told:#?}");
    }
    // and as the API of it gives it
    let v: Vec<serde_json::Value> = CATALOG.split("---\n").map(|d| yaml(d)).collect();
    for json in [serde_json::json!(v), serde_json::json!({ "items": v })] {
        let mut t = empty();
        taken(&mut t, &alone("catalog.json", &json.to_string()), "catalog.json");
        assert_eq!(things(t.model()).len(), things(m).len() - 2, "but for the other file");
    }
}

/// YAML as JSON, by way of a file of the model format that takes any map.
fn yaml(s: &str) -> serde_json::Value {
    // small enough to be read by hand here: two spaces for each level, lists of texts or of maps
    fn value(s: &str) -> serde_json::Value {
        let s = s.trim();
        match s {
            "{}" => serde_json::json!({}),
            "[]" => serde_json::json!([]),
            s if s.starts_with('[') => s[1..s.len() - 1].split(',').map(|x| serde_json::json!(x.trim())).collect(),
            s => serde_json::json!(s),
        }
    }
    fn block(l: &[&str], deep: usize) -> serde_json::Value {
        let pad = " ".repeat(deep);
        if l.first().is_some_and(|x| x.strip_prefix(&pad).is_some_and(|x| x.starts_with("- "))) {
            let mut out = vec![];
            let mut i = 0;
            while i < l.len() {
                let end = (i + 1..l.len()).find(|j| l[*j].starts_with(&format!("{pad}- "))).unwrap_or(l.len());
                let first = &l[i][deep + 2..];
                if first.contains(": ") {
                    let own: Vec<String> = std::iter::once(format!("{pad}  {first}")).chain(l[i + 1..end].iter().map(|x| x.to_string())).collect();
                    out.push(block(&own.iter().map(String::as_str).collect::<Vec<_>>(), deep + 2));
                } else {
                    out.push(value(first));
                }
                i = end;
            }
            return serde_json::json!(out);
        }
        let mut out = serde_json::Map::new();
        let mut i = 0;
        while i < l.len() {
            let end = (i + 1..l.len()).find(|j| !l[*j].starts_with(&format!("{pad} "))).unwrap_or(l.len());
            let (k, v) = l[i].trim().split_once(':').unwrap();
            out.insert(k.into(), if v.trim().is_empty() { block(&l[i + 1..end], deep + 2) } else { value(v) });
            i = end;
        }
        serde_json::Value::Object(out)
    }
    block(&s.lines().collect::<Vec<_>>(), 0)
}

fn zipped(l: &[(&str, &[u8])]) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
    for (n, b) in l {
        z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(b).unwrap();
    }
    z.finish().unwrap().into_inner()
}

#[test]
fn a_zip_is_read_within_limits() {
    let z = zipped(&[("x/workspace.dsl", b"workspace {\n  model {\n    !include people.dsl\n  }\n}\n"), ("x/people.dsl", b"a = person \"A\"\n"), ("x/picture.png", &[0, 1]), ("node_modules/a.yaml", b"a: b"), ("../../out.dsl", b"workspace \"no\" {")]);
    let f = unpacked(&z).unwrap();
    assert_eq!(f.keys().collect::<Vec<_>>(), ["x/people.dsl", "x/workspace.dsl"]);
    let main = main_of(&f).unwrap();
    assert_eq!(main, "x/workspace.dsl");
    let mut s = empty();
    taken(&mut s, &f, &main);
    assert_eq!(things(s.model()), ["actor A"]);
    // one that grows without end
    let big = vec![b' '; 9 << 20];
    assert!(unpacked(&zipped(&[("a.yaml", &big)])).unwrap_err().contains("larger than"));
    let many: Vec<(String, Vec<u8>)> = (0..5).map(|i| (format!("{i}.yaml"), vec![b' '; 8 << 20])).collect();
    assert!(unpacked(&zipped(&many.iter().map(|(a, b)| (a.as_str(), b.as_slice())).collect::<Vec<_>>())).unwrap_err().contains("larger than"));
    assert!(unpacked(b"PK\x03\x04 not really").is_err());
    assert!(unpacked(&zipped(&[("a.png", b"x")])).is_err());
}

#[test]
fn whatever_is_in_a_file_the_app_goes_on() {
    let s = empty();
    for (name, text) in [("w.dsl", WORKSPACE), ("m.c4", LIKEC4), ("v.c4", VIEWS), ("catalog-info.yaml", CATALOG)] {
        for step in [31usize, 53] {
            for i in (0..text.len()).step_by(step).filter(|i| text.is_char_boundary(*i)) {
                // cut off, and with a piece out of the middle
                let j = (i + 40..text.len()).find(|j| text.is_char_boundary(*j)).unwrap_or(text.len());
                for t in [text[..i].to_string(), format!("{}{}", &text[..i], &text[j..])] {
                    let l = looked(&s, &alone(name, &t), name);
                    if l.issues.is_empty() {
                        would(s.model(), &l.finished(s.model(), &mut new_id, 1), 1).unwrap_or_else(|e| panic!("{name} {i}: {e:?}\n{t}"));
                    }
                }
            }
        }
    }
    for t in ["{".repeat(100_000), "a = ".repeat(50_000), "a -> ".repeat(50_000), format!("model {}", "{ a = b ".repeat(20_000)), "'''".repeat(9999)] {
        looked(&s, &alone("x.c4", &t), "x.c4");
        looked(&s, &alone("x.dsl", &format!("workspace {{\n{t}")), "x.dsl");
    }
}

#[test]
fn what_is_written_for_structurizr_is_read_again() {
    let p = Project::parse(include_str!("../assets/architecture/templates/explore.excalipanel")).unwrap();
    let g = Graph::new(&p.model);
    let (text, left) = structurizr(&p.model, &g, true);
    assert!(text.starts_with("workspace ") && !left.is_empty());
    let mut s = empty();
    let i = looked(&s, &alone("w.dsl", &text), "w.dsl");
    assert!(i.issues.is_empty(), "{:?}\n{text}", i.issues);
    let all = i.finished(s.model(), &mut new_id, 5);
    s.run("Import", None, all).unwrap();
    let count = |m: &Model, k: &[ObjectKind]| m.objects.values().filter(|o| k.contains(&o.kind) && o.status != Status::Removed).count();
    for k in [&[ObjectKind::Actor][..], &[ObjectKind::System], &[ObjectKind::App, ObjectKind::Store], &[ObjectKind::Component], &[ObjectKind::Node]] {
        assert_eq!(count(s.model(), k), count(&p.model, k), "{k:?}");
    }
    assert!(!s.model().diagrams.is_empty());
}
