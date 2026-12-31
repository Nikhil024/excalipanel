//! D03: the whole model as YAML that people write by hand, in one file or several.

#[path = "support/random.rs"]
mod random;
#[path = "support/scale.rs"]
#[allow(dead_code)]
mod scale;

use excalidraw_rs::architecture::hand::{Gone, Shelf, Source, Ways, alone, read, write};
use excalidraw_rs::architecture::*;
use random::{Dice, anything};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

const EXPLORE: &str = include_str!("../assets/architecture/templates/explore.excalipanel");

fn empty() -> Session {
    Session::new(Project::empty("Empty", "Main"))
}

fn counted() -> impl FnMut() -> Id {
    let mut n = 0;
    move || {
        n += 1;
        format!("n{n}")
    }
}

fn looked(s: &Session, files: &dyn Shelf, main: &str, gone: Gone) -> Import {
    read(s.model(), &Source { main, shelf: files }, Known::Update, gone, &mut excalidraw_rs::model::new_id, 5)
}

fn fine(s: &mut Session, text: &str, gone: Gone) -> Import {
    let i = looked(s, &alone("shop.yaml", text), "shop.yaml", gone);
    assert!(i.issues.is_empty(), "{:#?}\n{text}", i.issues);
    s.run("Import", None, i.commands.clone()).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    i
}

fn wrong(s: &Session, text: &str) -> Vec<(Option<usize>, String)> {
    let i = looked(s, &alone("shop.yaml", text), "shop.yaml", Gone::Keep);
    assert!(i.commands.is_empty() || !i.issues.is_empty(), "nothing is wrong with\n{text}");
    i.issues.into_iter().map(|i| (i.line, i.message)).collect()
}

const SHOP: &str = "\
excalipanel: 1
name: Shop
description: |
  All that sells things.
  And more.
domain: Commerce
teams: [Payments, Orders]
tags:
  Risk:
    High: \"#ffc9c9\"
    Low:
technologies:
  Rust: { ring: adopt, why: We know it }
  Own thing:
    description: Made here
repositories:
  Shop:
    url: https://github.com/example/shop
groups:
  Europe:
    groups:
      Germany:
people:
  Shopper: Buys things
systems:
  Shop:
    caption: Sells things
    owner: Orders
    tags: [High]
    groups: [Germany]
    at: services
    uses:
      - Bank/API: Pays
    apps:
      Web:
        kind: web-app
        technologies: [React, Rust]
        uses:
          - API: Asks for prices
          - to: Orders
            name: Tells of an order
            relation: publishes-to
            via: Events
      API:
        description: |-
          Does the work.

          # Not a comment
        at: [services/api, { path: lib/api.rs, line: 12, branch: next }]
        components:
          Prices:
            code:
              Price:
                kind: class
      Orders:
    stores:
      Events:
        kind: queue
  Bank:
    external: true
    apps:
      API:
environments:
  Live:
    color: \"#b2f2bb\"
    infrastructure:
      Balancer:
        kind: load-balancer
        uses:
          - Cluster: Sends on
    nodes:
      Cloud:
        kind: cloud
        nodes:
          Cluster:
            count: 3
            technologies: [Kubernetes]
            runs:
              - Web: 2
              - Shop/API
              - of: Orders
                description: Only one
diagrams:
  Who uses it:
    shows:
      - Shopper: [0, 0]
      - Shop: [400, 0]
      - Commerce/Bank: [800, 0, 260, 140]
  Inside the shop:
    of: Shop
    shows: [Web, Shop/API, Orders, Events]
    lines:
      - Web -> Shop/API
  Where it runs:
    level: deployment
    of: Shop
    shows: [Live/Cloud, Cluster, Live/Cloud/Cluster/Web, Cluster/API]
flows:
  Buying:
    on: Inside the shop
    description: From the first click on
    steps:
      - introduction: Somebody wants a lamp
      - Web -> Shop/API: Asks for the price
      - in: Shop/API
        title: Works it out
      - { from: Shop/API, to: Web, answer: true, title: Says it }
      - either:
          - path: It's bought
            steps:
              - Web -> Orders
          - path: It isn't
            steps:
              - information: They leave
                detail: That's sad
      - flow: Paying
  Paying:
    on: Inside the shop
    steps: []
decisions:
  Use Rust:
    status: accepted
    date: 2026-12-31
    context: We needed something
    about: [Shop/API, Web]
    diagrams: [Inside the shop]
  Use React:
    number: 7
    decisions: [1]
rules:
  Every app has an owner:
    severity: high
    why: Somebody has to know
    kind: has
    of: { kinds: [app] }
    needs: owner
    except:
      - { what: Bank/API, because: It isn't ours }
  Nothing risky is used by the bank:
    severity: low
    kind: uses
    from: { groups: [Germany], tags: Risk/High }
    to: { objects: [Bank] }
    only: true
";

fn object<'a>(m: &'a Model, path: &str) -> &'a Object {
    m.objects.values().find(|o| m.path_of(&o.id) == path && !o.kind.is_deployed()).unwrap_or_else(|| panic!("there's no {path}"))
}

#[test]
fn a_model_is_written_by_hand() {
    let mut s = empty();
    let i = fine(&mut s, SHOP, Gone::Keep);
    assert!(i.by_hand);
    let m = s.model();
    assert_eq!((m.landscape.name.as_str(), m.landscape.description.as_str()), ("Shop", "All that sells things.\nAnd more.\n"));
    // the domain that was there and had nothing in it got the name
    assert_eq!(m.domains.values().map(|d| d.name.as_str()).collect::<Vec<_>>(), ["Commerce"]);
    let shop = object(m, "Shop");
    assert_eq!((shop.caption.as_str(), shop.teams.len(), shop.tags.len(), shop.groups.len(), shop.places[0].path.as_str()), ("Sells things", 1, 1, 1, "services"));
    let api = object(m, "Shop / API");
    assert_eq!(api.description, "Does the work.\n\n# Not a comment");
    assert_eq!((api.places[1].path.as_str(), api.places[1].line, api.places[1].branch.as_str()), ("lib/api.rs", Some(12), "next"));
    assert_eq!(object(m, "Shop / API / Prices / Price").subtype, Some(Subtype::Class));
    let react = m.technologies.values().find(|t| t.name == "React").expect("what the app knows comes by itself");
    assert!(!react.icon.is_empty() && !react.url.is_empty());
    assert_eq!(m.technologies.values().find(|t| t.name == "Rust").unwrap().verdict.as_ref().unwrap().reason, "We know it");
    // the nearest one of the name is meant
    let asks = m.connections.values().find(|c| c.name == "Asks for prices").unwrap();
    assert_eq!(asks.to, api.id);
    let pays = m.connections.values().find(|c| c.name == "Pays").unwrap();
    assert_eq!(m.path_of(&pays.to), "Bank / API");
    let tells = m.connections.values().find(|c| c.name == "Tells of an order").unwrap();
    assert_eq!((tells.relation, m.path_of(tells.via.as_ref().unwrap())), (Some(Relation::PublishesTo), "Shop / Events".into()));
    let runs: Vec<(String, Option<u32>)> = m.objects.values().filter(|o| o.kind == ObjectKind::Instance).map(|o| (o.name.clone(), o.count)).collect();
    assert_eq!(runs.len(), 3);
    assert!(runs.contains(&("Web".into(), Some(2))));
    let d = |n: &str| m.diagrams.values().find(|d| d.name == n).unwrap();
    assert_eq!((d("Who uses it").placements.len(), d("Inside the shop").edges.len(), d("Inside the shop").level), (3, 1, Level::App));
    let bank = d("Who uses it").placements.values().find(|p| p.object == object(m, "Bank").id).unwrap();
    assert_eq!([bank.x, bank.y, bank.width, bank.height], [800.0, 0.0, 260.0, 140.0]);
    assert_eq!(d("Where it runs").environment.as_ref(), m.environments.keys().next());
    let f = m.flows.values().find(|f| f.name == "Buying").unwrap();
    assert_eq!(f.steps.len(), 6);
    assert!(matches!(&f.steps[1].kind, StepKind::Message { connection: Some(c), response: false, .. } if *c == asks.id));
    assert!(matches!(&f.steps[3].kind, StepKind::Message { connection: Some(c), response: true, .. } if *c == asks.id));
    assert!(matches!(&f.steps[5].kind, StepKind::Subflow { flow: Some(x) } if m.flows[x].name == "Paying"));
    let decisions: Vec<_> = m.decisions.values().map(|d| (d.number, d.title.as_str(), d.objects.len(), d.decisions.len())).collect();
    assert!(decisions.contains(&(1, "Use Rust", 2, 0)) && decisions.contains(&(7, "Use React", 0, 1)), "{decisions:?}");
    assert_eq!(m.landscape.rules.len(), 2);
    let r = m.landscape.rules.values().find(|r| r.name.starts_with("Every")).unwrap();
    assert!(r.trouble(m).is_none() && r.except.contains_key(&object(m, "Bank / API").id));
}

/// Without ids, times and what isn't written, to compare two models.
fn told(m: &Model) -> String {
    write(m, Ways::default()).text
}

#[test]
fn reading_it_again_changes_nothing() {
    let mut s = empty();
    fine(&mut s, SHOP, Gone::Keep);
    for text in [SHOP.to_string(), told(s.model()), write(s.model(), Ways { ids: true, ..Default::default() }).text] {
        for gone in [Gone::Keep, Gone::TakeOut, Gone::Force] {
            let i = looked(&s, &alone("shop.yaml", &text), "shop.yaml", gone);
            assert!(i.issues.is_empty() && i.commands.is_empty(), "{:#?}\n{:#?}\n{text}", i.issues, i.commands);
            assert!(i.rows.iter().all(|r| r.action == Action::Keep));
        }
    }
}

/// Reads what was written into the same model and into an empty one.
fn there_and_back(m: &Model, ways: Ways, what: &str) {
    let w = write(m, ways);
    let mut same = Session::new(Project { model: m.clone(), ..Project::empty("x", "y") });
    let i = looked(&same, &alone("a.yaml", &w.text), "a.yaml", Gone::TakeOut);
    assert!(i.issues.is_empty(), "{what}: {:#?}\n{}", i.issues, w.text);
    let changed = would(m, &i.commands, 5).unwrap();
    let told: Vec<Value> = changed.changes.iter().map(|c| merge_patch(&json!(c.before), &json!(c.after))).collect();
    assert!(told.is_empty(), "{what}: {told:#?}\n{}", w.text);
    let _ = same.run("Nothing", None, vec![]);
    // the domain that's there from the start is only taken over if it's the only one
    let mut other = empty();
    let i = looked(&other, &alone("a.yaml", &w.text), "a.yaml", Gone::Force);
    assert!(i.issues.is_empty(), "{what}: {:#?}\n{}", i.issues, w.text);
    other.run("Import", None, i.commands).unwrap_or_else(|e| panic!("{what}: {e:?}\n{}", w.text));
    let again = write(other.model(), ways).text;
    if !ways.ids {
        // only what has nothing but its id to tell it by is written otherwise
        let ids = |t: &str| t.contains("#") && t.lines().any(|l| l.trim_start().trim_start_matches("- ").starts_with("id:"));
        if !ids(&w.text) {
            assert_eq!(again, w.text, "{what}");
        }
    }
}

#[test]
fn whatever_is_in_a_model_is_the_same_again() {
    let p = Project::parse(EXPLORE).unwrap();
    for ways in [Ways::default(), Ways { ids: true, ..Default::default() }] {
        there_and_back(&p.model, ways, "the example");
    }
    let tries: u64 = std::env::var("EXCALIPANEL_TRIES").ok().and_then(|t| t.parse().ok()).unwrap_or(12);
    let only: Option<u64> = std::env::var("EXCALIPANEL_SEED").ok().and_then(|t| t.parse().ok());
    for seed in only.map_or(1..=tries, |s| s..=s) {
        let mut dice = Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let mut s = Session::new(p.clone());
        if seed % 2 == 0 {
            s = empty();
            // the same each time
            let mut n = seed;
            let i = read(s.model(), &Source { main: "a", shelf: &alone("a", SHOP) }, Known::Update, Gone::Keep, &mut || { n = n.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(11); format!("{n:016x}") }, 5);
            s.run("Import", None, i.commands).unwrap();
        }
        for i in 0..150 {
            if let Some(c) = anything(s.model(), &mut dice, &format!("r{i}")) {
                let _ = s.run("Something", None, vec![c]);
            }
            // names that are hard to write
            if i % 9 == 0 {
                let names = ["a: b", "- x", "#1", "yes", "1.10", "A/B", "A -> B", "to", "null", "x # y", "“q”", "[a]", "{b}", "'", "name", "a, b", "*", "&c", "C++", "@d", "100"];
                let ids: Vec<&Id> = s.model().objects.values().filter(|o| !matches!(o.kind, ObjectKind::Root | ObjectKind::Instance)).map(|o| &o.id).collect();
                if ids.is_empty() {
                    break;
                }
                let fields = json!({ "name": names[dice.roll(names.len())], "caption": names[dice.roll(names.len())], "description": format!("{}\n\n  {}", names[dice.roll(names.len())], names[dice.roll(names.len())]) });
                let id = ids[dice.roll(ids.len())].clone();
                let _ = s.run("Name", None, vec![Command::Patch { kind: Kind::Object, id, fields: fields.as_object().unwrap().clone() }]);
            }
            if i % 50 == 49 {
                there_and_back(s.model(), Ways { ids: i % 100 == 99, ..Default::default() }, &format!("seed {seed}, step {i}"));
            }
        }
    }
}

#[test]
fn an_id_beside_it_tells_another_name_from_another_thing() {
    let mut s = empty();
    fine(&mut s, "excalipanel: 1\nsystems:\n  Shop:\n    id: shop\n    apps:\n      Web:\n      API:\n        uses:\n          - Web\n", Gone::Keep);
    let (shop, web) = (object(s.model(), "Shop").id.clone(), object(s.model(), "Shop / Web").id.clone());
    // with the id it's the same one
    let i = fine(&mut s, "excalipanel: 1\nsystems:\n  Store:\n    id: shop\n", Gone::TakeOut);
    assert_eq!(i.rows.iter().map(|r| (r.name.as_str(), r.action)).collect::<Vec<_>>(), [("Store", Action::Update)]);
    assert_eq!(object(s.model(), "Store").id, shop);
    assert_eq!(object(s.model(), "Store / Web").id, web, "nothing was said of what's in it");
    // without, it's another one, and the old one stays unless it's to go
    fine(&mut s, "excalipanel: 1\nsystems:\n  Shop:\n", Gone::Keep);
    assert_ne!(object(s.model(), "Shop").id, shop);
    assert_eq!(object(s.model(), "Store").id, shop);
    // as it is when it's written with ids
    let text = write(s.model(), Ways { ids: true, ..Default::default() }).text.replace("Store:", "Other:");
    fine(&mut s, &text, Gone::TakeOut);
    assert_eq!(object(s.model(), "Other").id, shop);
    // the only connection between two things keeps being that one
    let c = s.model().connections.values().next().unwrap().id.clone();
    fine(&mut s, "excalipanel: 1\nconnections:\n  - Other/API -> Web: Asks\n", Gone::TakeOut);
    assert_eq!((s.model().connections.len(), s.model().connections[&c].name.as_str()), (1, "Asks"));
}

#[test]
fn only_what_a_list_would_have_is_taken_out() {
    let mut s = empty();
    fine(&mut s, "excalipanel: 1\nteams: [A, B]\npeople: [Ann]\nsystems:\n  Shop:\n    apps: [Web, API, Old]\n    stores: [Data]\n    uses:\n      - Bank\n  Bank:\n    apps: [Core]\n", Gone::Keep);
    let names = |s: &Session| { let mut l: Vec<String> = s.model().objects.values().filter(|o| o.kind != ObjectKind::Root).map(|o| s.model().path_of(&o.id)).collect(); l.sort(); l.join(", ") };
    // nothing is said of people, of stores and of what's in the bank
    let i = fine(&mut s, "excalipanel: 1\nteams: [A]\nsystems:\n  Shop:\n    apps: [Web, API]\n  Bank:\n", Gone::TakeOut);
    assert_eq!(names(&s), "Ann, Bank, Bank / Core, Shop, Shop / API, Shop / Data, Shop / Web");
    assert_eq!((s.model().teams.len(), s.model().connections.len()), (1, 1));
    assert_eq!(i.rows.iter().filter(|r| r.action == Action::Gone).count(), 2);
    // it's one step to undo
    s.undo().unwrap();
    assert!(names(&s).contains("Shop / Old") && s.model().teams.len() == 2);
    s.redo().unwrap();
    // an empty list says that there's none
    fine(&mut s, "excalipanel: 1\nsystems:\n  Shop:\n    stores: {}\n    uses: []\n  Bank:\n", Gone::TakeOut);
    assert!(!names(&s).contains("Data") && s.model().connections.is_empty());
    // and without being asked nothing goes
    fine(&mut s, "excalipanel: 1\nsystems: {}\n", Gone::Keep);
    assert!(names(&s).contains("Bank"));
}

#[test]
fn a_file_that_was_cut_off_does_no_harm() {
    let mut s = empty();
    let whole: String = "excalipanel: 1\nsystems:\n".to_string() + &(0..20).map(|i| format!("  System {i}:\n    apps: [App]\n")).collect::<String>();
    fine(&mut s, &whole, Gone::Keep);
    let cut: String = whole.lines().take(12).map(|l| format!("{l}\n")).collect();
    let i = looked(&s, &alone("a.yaml", &cut), "a.yaml", Gone::TakeOut);
    assert!(i.commands.is_empty() && i.issues.len() == 1 && i.issues[0].message.contains("30 of 40"), "{:?}", i.issues);
    // a few can go
    let less: String = whole.lines().take(38).map(|l| format!("{l}\n")).collect();
    assert_eq!(fine(&mut s, &less, Gone::TakeOut).rows.iter().filter(|r| r.action == Action::Gone).count(), 2);
    // and all of it if it's meant
    fine(&mut s, &cut, Gone::Force);
    assert_eq!(s.model().objects.values().filter(|o| o.kind == ObjectKind::System).count(), 5);
}

#[test]
fn several_files_are_one_model() {
    let files: BTreeMap<String, String> = [
        ("arch/index.yaml", "excalipanel: 1\nname: All\ninclude: [teams.yaml, systems/*.yaml]\n"),
        ("arch/teams.yaml", "teams:\n  A:\n"),
        ("arch/systems/shop.yaml", "domain: Sales\ninclude: ../teams.yaml\nsystems:\n  Shop:\n    owner: A\n    uses:\n      - Bank: Pays\n"),
        ("arch/systems/bank.yaml", "domain: Money\nsystems:\n  Bank:\napps:\n  Web:\n    in: Shop\n"),
        ("arch/systems/notes.txt", "no: yaml"),
        ("secret.yaml", "teams: [No]\n"),
    ].map(|(a, b)| (a.to_string(), b.to_string())).into();
    let mut s = empty();
    let i = looked(&s, &files, "arch/index.yaml", Gone::Keep);
    assert!(i.issues.is_empty(), "{:?}", i.issues);
    assert!(i.rows.iter().any(|r| r.path == "arch/systems/shop.yaml:4" && r.name == "Shop"), "{:?}", i.rows);
    s.run("Import", None, i.commands).unwrap();
    let m = s.model();
    assert_eq!(m.name_of(Kind::Domain, &object(m, "Shop").domain), "Sales");
    assert_eq!(m.name_of(Kind::Domain, &object(m, "Bank").domain), "Money");
    assert_eq!(object(m, "Shop / Web").kind, ObjectKind::App);
    assert_eq!((m.teams.len(), m.connections.len()), (1, 1));

    // each mistake is told with its file and line
    let say = |more: &[(&str, &str)]| {
        let mut f = files.clone();
        f.extend(more.iter().map(|(a, b)| (a.to_string(), b.to_string())));
        looked(&empty(), &f, "arch/index.yaml", Gone::Keep).issues.into_iter().map(|i| format!("{}:{} {}", i.file, i.line.unwrap_or(0), i.message)).collect::<Vec<_>>()
    };
    let twice = say(&[("arch/systems/more.yaml", "domain: Sales\nsystems:\n\n  shop:\n")]);
    assert_eq!(twice.len(), 1);
    assert!(twice[0].starts_with("arch/systems/shop.yaml:4 ") && twice[0].contains("arch/systems/more.yaml:4") || twice[0].starts_with("arch/systems/more.yaml:4 "), "{twice:?}");
    for (path, text, at) in [
        ("arch/teams.yaml", "include: ../../secret.yaml\n", "arch/teams.yaml:1 This isn't a file in this folder"),
        ("arch/teams.yaml", "include: /etc/passwd\n", "arch/teams.yaml:1 This isn't a file in this folder"),
        ("arch/teams.yaml", "include:\n  - none.yaml\n", "arch/teams.yaml:2 arch/none.yaml can't be read"),
        ("arch/teams.yaml", "teams: [A\n", "arch/teams.yaml:"),
        ("arch/teams.yaml", "excalipanel: 2\nteams: [A]\n", "arch/teams.yaml:1 Version 2 is newer"),
        ("arch/teams.yaml", "teams: [A]\nteam: [B]\n", "arch/teams.yaml:2 There's nothing called `team` here. Is it `teams`?"),
    ] {
        let l = say(&[(path, text)]);
        assert!(l.iter().any(|l| l.starts_with(at)), "{at}: {l:?}");
    }
}

#[test]
fn mistakes_are_told_with_their_line() {
    let s = empty();
    let base = "excalipanel: 1\nteams: [A]\nsystems:\n  Shop:\n    apps: [Web, API]\n  Bank:\n    apps: [API]\n";
    for (more, line, says) in [
        ("  X:\n    owner: B\n", 9, "There's no team called “B”."),
        ("  X:\n    uses: [API]\n", 9, "“API” could be Main/Bank/API or Main/Shop/API. Write which one."),
        ("  X:\n    uses: [Nothing]\n", 9, "There's nothing called “Nothing”."),
        ("  X:\n    status: dead\n", 9, "“dead” isn't live, future, deprecated or removed."),
        ("  X:\n    kind: database\n", 9, "“database” isn't a kind of system."),
        ("  X:\n    owners: A\n", 9, "There's nothing called `owners` here. Is it `owner`?"),
        ("  X:\n    links: [\"javascript:alert(1)\"]\n", 9, "`javascript:alert(1)` can't be a link."),
        ("  X:\n    at: src\n", 9, "There's no repository yet."),
        ("  X:\n    technologies: [Cobolt 99]\n", 9, "There's no technology called “Cobolt 99”."),
        ("  X:\n    external: perhaps\n", 9, "This has to be `true` or `false`."),
        ("  X:\n    in: Nowhere\n", 9, "There's nothing called “Nowhere”."),
        ("apps:\n  Alone:\n", 9, "It has to say what “Alone” is `in`"),
        ("connections:\n  - Web to API\n", 9, "“Web to API” doesn't say from where to where"),
        ("diagrams:\n  D:\n    shows: [Shop, Shop]\n", 10, "“Shop” is on it twice."),
        ("diagrams:\n  D:\n    shows:\n      - Shop: [1]\n", 11, "A place is `[x, y]`"),
        ("diagrams:\n  D:\n    shows: [Shop]\n    lines: [\"Web -> Shop/API\"]\n", 11, "There's nothing called “Web -> Shop/API”."),
        ("flows:\n  F:\n    steps: []\n", 9, "It has to say which diagram it's told `on`."),
        ("rules:\n  R:\n    kind: has\n    needs: [soul]\n", 9, "This rule can't be understood"),
        ("rules:\n  R:\n    kind: names\n    like: \"(\"\n", 9, "This rule can't be told"),
        ("decisions:\n  D:\n    date: yesterday\n", 10, "A date is written as in 2026-12-31."),
        ("  Shop:\n", 8, "`Shop` is there twice"),
        ("  shop:\n", 8, "“shop” is at shop.yaml:4 already."),
    ] {
        let l = wrong(&s, &format!("{base}{more}"));
        assert!(l.iter().any(|(at, m)| *at == Some(line) && m.contains(says)), "line {line} should say {says}: {l:?}");
    }
    assert!(wrong(&s, "excalipanel: 9\n")[0].1.contains("newer"));
    assert!(wrong(&s, "excalipanel: x\n")[0].1.contains("It has to begin with"));
    // several domains, and nobody says which
    let l = wrong(&s, "excalipanel: 1\ndomains: [A, B]\nsystems:\n  X:\n");
    assert_eq!((l[0].0, l[0].1.starts_with("There are several domains")), (Some(4), true), "{l:?}");
}

#[test]
fn what_others_made_of_a_file_is_never_a_way_to_stop_the_app() {
    let s = empty();
    let mut bad: Vec<String> = vec![
        "excalipanel: 1\nsystems: &a\n  X: *a\n".into(),
        format!("excalipanel: 1\nsystems:\n{}", (1..60).map(|i| format!("{}X{i}:\n", " ".repeat(i))).collect::<String>()),
        format!("excalipanel: 1\nsystems: {}", "[".repeat(5000)),
        "excalipanel: 1\nsystems:\n  ? [a]\n  : b\n".into(),
        "excalipanel: 1\nsystems: 5\nconnections: x\nflows: [1, [2]]\ndiagrams: {a: 1, b: [2]}\ndecisions: {x: y}\nrules: {a: b}\nenvironments: [[1]]\n".into(),
        "excalipanel: 1\ninclude: shop.yaml\n".into(),
        format!("excalipanel: 1\nrules:\n  R: {{ kind: names, like: '{}' }}\n", "(".repeat(900)),
        "excalipanel: 1\nsystems:\n  A: { apps: { B: { in: A/B } } }\n".into(),
        "excalipanel: 1\ngroups:\n  A: { in: B }\n  B: { in: A }\n".into(),
    ];
    // and pieces of a whole one
    bad.extend((0..SHOP.len()).step_by(97).filter(|i| SHOP.is_char_boundary(*i)).map(|i| SHOP[..i].to_string()));
    for (i, t) in bad.iter().enumerate() {
        let i_ = looked(&s, &alone("shop.yaml", t), "shop.yaml", Gone::TakeOut);
        if i_.issues.is_empty() {
            would(s.model(), &i_.commands, 1).unwrap_or_else(|e| panic!("{i}: {e:?}\n{t}"));
        }
    }
}

#[test]
fn what_is_private_stays_here_and_comes_back_all_the_same() {
    let mut s = empty();
    fine(&mut s, "excalipanel: 1\nsystems:\n  Shop:\n    description: Ask ann@example.com, see /home/ann/notes/shop.md\n    links: [/home/ann/x.md, https://example.com]\n", Gone::Keep);
    let w = write(s.model(), Ways { redact: true, ..Default::default() });
    assert!(!w.text.contains("ann") && w.omitted.contains(&("private links", 1)), "{}", w.text);
    let i = looked(&s, &alone("a.yaml", &w.text), "a.yaml", Gone::TakeOut);
    assert!(i.issues.is_empty() && i.commands.is_empty(), "{:?}", i.commands);
}

/// Connections by the names of what's used, without a list. That's how most people write it at first.
#[test]
fn what_is_used_can_be_a_list_of_names() {
    let mut s = empty();
    fine(&mut s, "excalipanel: 1\nsystems:\n  Bank:\n  Post:\n  Shop:\n    uses:\n      Bank: Has it paid\n      Post:\n", Gone::Keep);
    let mut told: Vec<(String, String)> = s.model().connections.values().map(|c| (s.model().path_of(&c.to), c.name.clone())).collect();
    told.sort();
    assert_eq!(told, [("Bank".into(), "Has it paid".into()), ("Post".to_string(), String::new())]);
    assert_eq!(wrong(&s, "excalipanel: 1\nsystems:\n  Shop:\n    uses:\n      Bank: x\n      Nowhere: asks\n"), [(Some(6), "There's nothing called “Nowhere”.".into())]);
}

#[test]
fn others_formats_are_still_told_apart() {
    let m = empty().model().clone();
    let own = "format: excalipanel-model\nversion: 1\ndomains:\n  - { id: a, name: A }\n";
    let i = read_import(&m, "", own, Known::Update, &mut counted(), 0);
    assert!(i.issues.is_empty() && !i.by_hand);
    let i = read_import(&m, "", "excalipanel: 1\nsystems: [A]\n", Known::Update, &mut counted(), 0);
    assert!(i.by_hand && i.created.len() == 1);
    let v: Value = json!({ "excalipanel": 1, "systems": { "A": { "apps": ["B"] } } });
    let i = read_import(&m, "", &v.to_string(), Known::Update, &mut counted(), 0);
    assert!(i.by_hand && i.created.len() == 2, "{:?}", i.issues);
}

/// How long it takes with 5,000 objects. The numbers in the documentation are from a run of this.
#[test]
fn it_is_quick_for_large_models() {
    let p = scale::project(5000);
    let t = std::time::Instant::now();
    let w = write(&p.model, Ways::default());
    println!("written: {} ms, {} KB", t.elapsed().as_millis(), w.text.len() / 1024);
    let s = Session::new(Project { model: p.model.clone(), ..Project::empty("x", "y") });
    let t = std::time::Instant::now();
    let i = looked(&s, &alone("a.yaml", &w.text), "a.yaml", Gone::TakeOut);
    println!("read into the same: {} ms", t.elapsed().as_millis());
    assert!(i.issues.is_empty(), "{:?}", &i.issues[..i.issues.len().min(5)]);
    assert!(i.commands.is_empty(), "{:?}", &i.commands[..i.commands.len().min(3)]);
    let t = std::time::Instant::now();
    let i = looked(&empty(), &alone("a.yaml", &w.text), "a.yaml", Gone::Keep);
    println!("read into an empty one: {} ms", t.elapsed().as_millis());
    assert!(i.issues.is_empty());
    assert!(t.elapsed().as_secs() < 60);
    let _ = Arc::new(());
}
