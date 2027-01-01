//! D01 and D02: what's in the code against what's in the model, and rules for both. All of it without an interface.

#[path = "support/random.rs"]
mod random;
#[path = "support/scale.rs"]
#[allow(dead_code)]
mod scale;

use excalidraw_rs::architecture::code::*;
use excalidraw_rs::architecture::findings::Severity;
use excalidraw_rs::architecture::hand::{Gone, Source as Files, alone, read};
use excalidraw_rs::architecture::radar::{Ring, Verdicts};
use excalidraw_rs::architecture::rules::{self, Check, Counted, Except, LineNeed, Need, Outcome, Rule, SETS, Source, State as Came, What, Which, check_code, check_model, from_set, told};
use excalidraw_rs::architecture::*;
use excalidraw_rs::folder;
use excalidraw_rs::model::new_id;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

/// A model as it's written by hand.
fn model(text: &str) -> Session {
    let mut s = Session::new(Project::empty("Empty", "Main"));
    let i = read(s.model(), &Files { main: "m", shelf: &alone("m", &format!("excalipanel: 1\n{text}")) }, Known::Update, Gone::Keep, &mut new_id, 5);
    assert!(i.issues.is_empty(), "{:#?}", i.issues);
    s.run("Import", None, i.commands).unwrap();
    s
}

fn tree(l: &[&str]) -> Arc<Tree> {
    Arc::new(Tree::new(l.iter().map(|s| s.to_string()).collect()))
}

fn trees(m: &Model, l: &[(&str, Arc<Tree>)]) -> BTreeMap<Id, Arc<Tree>> {
    l.iter().map(|(n, t)| (repository_named(m, n).expect("it's in there"), t.clone())).collect()
}

/// Each thing with what became of it.
fn told_rows(m: &Model, a: &Against) -> Vec<String> {
    let mut l: Vec<String> = a.rows.iter().map(|r| format!("{} {}{}", m.path_of(&r.object), r.state.id(), r.place.as_ref().map(|p| format!(" {}", p.told())).unwrap_or_default())).collect();
    l.sort();
    l
}

const SHOP: &str = "\
repositories:
  Shop: { url: https://github.com/example/shop }
  Bank: { url: https://github.com/example/bank }
people: [Shopper]
systems:
  Shop:
    apps:
      Web app: { at: apps/web }
      Orders API:
      Prices service: { at: services/pricing-old }
      Planned: { status: future }
      Notes:
        links: [https://github.com/example/shop/blob/main/services/notes/main.go#L3]
        components: [Reader, Writer]
    stores:
      Database:
      Schema: { at: { repository: Shop, path: db/schema.sql } }
  Bank: { at: { repository: Bank } }
  Post: { external: true, apps: [Sorter] }
";

fn shop() -> Session {
    model(&SHOP.replace("at: apps/web", "at: { repository: Shop, path: apps/web }").replace("at: services/pricing-old", "at: { repository: Shop, path: services/pricing-old }"))
}

const FILES: [&str; 16] = [
    "README.md", "apps/web/package.json", "apps/web/src/index.html", "apps/web/src/cart/cart.ts", "apps/web/src/cart/total.ts", "apps/web/src/utils/a.ts", "apps/web/src/utils/b.ts", "services/orders-api/go.mod", "services/orders-api/main.go",
    "services/notes/main.go", "services/notes/internal/reader/a.go", "services/notes/internal/reader/b.go", "services/mail/Dockerfile", "services/mail/main.py", "db/schema.sql", "docs/example/package.json",
];

#[test]
fn what_the_model_says_is_looked_for_in_the_code() {
    let s = shop();
    let m = s.model();
    let a = against(m, &trees(m, &[("Shop", tree(&FILES))]));
    assert_eq!(told_rows(m, &a), [
        "Bank not-looked-at", "Shop / Notes / Reader found-by-name services/notes/internal/reader", "Shop / Notes / Writer unknown", "Shop / Notes found services/notes/main.go:3",
        "Shop / Orders API found-by-name services/orders-api", "Shop / Prices service gone services/pricing-old", "Shop / Schema found db/schema.sql", "Shop / Web app found apps/web", "Shop found-by-name /",
    ]);
    // people, what's external, what's planned, stores that don't say where they are and what isn't looked at don't count
    assert_eq!((a.found, a.counted, a.number()), (6, 8, Some(75)));
    let new: Vec<(String, ObjectKind, Option<Subtype>, String)> = a.new.iter().map(|n| (n.path.clone(), n.kind, n.subtype, n.name.clone())).collect();
    assert_eq!(new, [
        ("services/mail".into(), ObjectKind::App, Some(Subtype::Service), "Mail".to_string()), ("apps/web/src/cart".into(), ObjectKind::Component, None, "Cart".into()),
    ]);
    assert_eq!(a.dead.iter().map(|d| d.place.path.as_str()).collect::<Vec<_>>(), ["services/pricing-old"]);
    // the first ones are those to do something about
    assert_eq!(a.rows[0].state, State::Gone);
    // nothing chosen says nothing
    assert_eq!(against(m, &BTreeMap::new()), Against::default());
    assert_eq!(number(0, 0), None);
    assert_eq!((number(999, 1000), number(1, 3)), (Some(99), Some(33)));
}

#[test]
fn what_is_not_in_the_model_is_added_where_it_belongs() {
    let mut s = shop();
    let t = trees(s.model(), &[("Shop", tree(&FILES))]);
    let a = against(s.model(), &t);
    let (web, shop) = (a.new.iter().find(|n| n.name == "Cart").unwrap(), a.new.iter().find(|n| n.name == "Mail").unwrap());
    assert_eq!(s.model().path_of(web.parent.as_ref().unwrap()), "Shop / Web app");
    assert_eq!(s.model().name_of(Kind::Object, shop.parent.as_ref().unwrap()), "Shop", "the repository has the name of the system");
    let system = s.model().objects.values().find(|o| o.name == "Shop").unwrap().id.clone();
    let parents = BTreeMap::from([(shop.key(), system)]);
    let (commands, made) = taken(s.model(), s.graph(), &a.new, &parents, &mut new_id);
    s.run("Add", None, commands).unwrap();
    let m = s.model();
    assert_eq!(made.iter().map(|i| m.path_of(i)).collect::<Vec<_>>(), ["Shop / Mail", "Shop / Web app / Cart"]);
    assert_eq!(m.objects[&made[0]].places[0].path, "services/mail");
    let again = against(m, &t);
    assert!(again.new.is_empty() && again.number().unwrap() > 75, "{:?}", again.new);
    // and once more without a parent: it's a system
    s.undo().unwrap();
    let (commands, made) = taken(s.model(), s.graph(), &[New { parent: None, ..a.new[0].clone() }], &BTreeMap::new(), &mut new_id);
    s.run("Add", None, commands).unwrap();
    assert_eq!(s.model().objects[&made[0]].kind, ObjectKind::System);
}

#[test]
fn what_is_passed_over_stays_away_with_all_that_is_in_it() {
    let mut s = shop();
    let id = repository_named(s.model(), "Shop").unwrap();
    let l = s.model().landscape.id.clone();
    let f = json!({ "code": { "passed": { format!("{id}:services/mail"): { "reason": "It goes next month" }, format!("{id}:apps/web/src"): { "reason": "Too small" } } } });
    s.run("Pass over", None, vec![Command::Patch { kind: Kind::Landscape, id: l, fields: f.as_object().unwrap().clone() }]).unwrap();
    let a = against(s.model(), &trees(s.model(), &[("Shop", tree(&FILES))]));
    assert_eq!((a.new.len(), a.passed.len()), (0, 2));
}

#[test]
fn a_file_belongs_to_the_most_inner_thing_that_has_it() {
    let s = model("repositories: [R]\nsystems:\n  Shop:\n    at: { repository: R }\n    apps:\n      API:\n        at: src/api\n        components:\n          Orders:\n            at: src/api/orders\n            code:\n              Save: { at: \"src/api/orders/save.rs:10\" }\n              Load: { at: \"src/api/orders/save.rs:40\" }\n          Twin: { at: src/api/orders }\n");
    let m = s.model();
    let o = Owners::new(m);
    let r = repository_named(m, "R").unwrap();
    let of = |p: &str, l: Option<u32>| { let mut v: Vec<String> = o.of(&r, p, l).iter().map(|i| m.name_of(Kind::Object, i)).collect(); v.sort(); v.join(", ") };
    assert_eq!(of("README.md", None), "Shop");
    assert_eq!(of("src/api/main.rs", None), "API");
    assert_eq!(of("src/apis/main.rs", None), "Shop");
    assert_eq!(of("src/api/orders/x/y.rs", None), "Orders, Twin");
    assert_eq!(of("src/api/orders/save.rs", Some(12)), "Save");
    assert_eq!(of("src/api/orders/save.rs", Some(50)), "Load");
    assert_eq!(of("src/api/orders/save.rs", None), "Load, Save");
    assert!(o.of("other", "src/api/main.rs", None).is_empty());
}

#[test]
fn places_go_with_an_object_and_not_with_a_copy() {
    let mut s = model("repositories: [R]\nsystems:\n  Shop: { at: { repository: R, path: shop } }\n");
    let id = s.model().objects.values().find(|o| o.name == "Shop").unwrap().id.clone();
    let (c, new) = clones(s.model(), std::slice::from_ref(&id), &[], &mut new_id);
    s.run("Copy", None, c).unwrap();
    assert!(s.model().objects[&new[&id]].places.is_empty());
    // into another landscape its repository comes along, unless that's there already
    let other = Project::empty("Other", "Main").model;
    let (c, ids) = copied_into(&other, s.model(), &mut new_id);
    let after = tried(&other, &c, 1).unwrap();
    let p = &after.objects[&ids[&id]].places[0];
    assert_eq!(after.landscape.code.repositories[&p.repository].name, "R");
    let (c, ids) = copied_into(&after, s.model(), &mut new_id);
    let twice = tried(&after, &c, 1).unwrap();
    assert_eq!((twice.landscape.code.repositories.len(), &twice.objects[&ids[&id]].places[0].repository), (1, &p.repository));
    let whole = Project { model: s.model().clone(), ..Project::empty("x", "y") }.duplicate("Copy", &mut new_id, 1);
    assert_eq!(whole.model.landscape.code.repositories.len(), 1);
}

// --------------------------------------------------------------------------------- rules

fn rule(s: &mut Session, name: &str, what: Value) -> Id {
    let id = new_id();
    let r = json!({ "name": name, "severity": "high", "check": what });
    let l = s.model().landscape.id.clone();
    s.run("Add a rule", None, vec![Command::Patch { kind: Kind::Landscape, id: l, fields: json!({ "rules": { id.clone(): r } }).as_object().unwrap().clone() }]).unwrap();
    assert!(s.model().landscape.rules[&id].what().is_some(), "{name} isn't understood");
    id
}

fn looked(s: &Session) -> Outcome {
    check_model(s.model(), s.graph(), &Verdicts::new())
}

/// What a rule finds, as texts.
fn finds(s: &mut Session, what: Value) -> Vec<String> {
    let id = rule(s, "Some rule", what);
    let o = looked(s);
    let mut l: Vec<String> = o.breaches.iter().filter(|b| b.rule == id).map(|b| b.text.plain()).collect();
    l.sort();
    assert_eq!(o.states[&id], if l.is_empty() { Came::Kept } else { Came::Broken(l.len()) });
    s.undo().unwrap();
    l
}

const TOWN: &str = "\
teams: [A]
tags: { Zone: { Public: , Inner: } }
technologies:
  PHP: { ring: hold }
  Go: { ring: adopt }
groups: [EU]
people:
  Ann: { uses: [{ Shop/Web: Buys }] }
systems:
  Shop:
    owner: A
    tags: [Public]
    description: Sells
    apps:
      Web: { technologies: [PHP], uses: [Shop/API, Bank/Data], kind: web-app }
      API: { technologies: [Go], uses: [{ Shop/Data: Stores }], components: { Core: { code: [Thing] } } }
    stores:
      Data: { kind: database, uses: [Bank/Core] }
  Bank:
    groups: [EU]
    apps:
      Core: { uses: [Shop/API] }
    stores:
      Data: { kind: database }
  Card: { external: true, uses: [{ Bank/Core: Pays }] }
  old thing: { status: removed, uses: [Bank] }
";

#[test]
fn rules_find_what_they_say_and_nothing_else() {
    let mut s = model(TOWN);
    let m = s.model().clone();
    let id = |k: Kind, n: &str| match k {
        Kind::Tag => m.tags.values().find(|t| t.name == n).unwrap().id.clone(),
        Kind::TagGroup => m.tag_groups.values().find(|t| t.name == n).unwrap().id.clone(),
        Kind::Team => m.teams.values().next().unwrap().id.clone(),
        Kind::Technology => m.technologies.values().find(|t| t.name == n).unwrap().id.clone(),
        _ => m.objects.values().find(|o| m.path_of(&o.id) == n).unwrap().id.clone(),
    };
    let s = &mut s;
    // names
    assert_eq!(finds(s, json!({ "kind": "names", "like": "^[A-Z]" })), Vec::<String>::new(), "what was removed isn't looked at");
    assert_eq!(finds(s, json!({ "kind": "names", "like": "a", "not": true, "of": { "kinds": ["system"] } })), ["The name “Bank” looks like a", "The name “Card” looks like a"]);
    // what may use what: a connection of an app is one of its system towards others
    assert_eq!(finds(s, json!({ "kind": "uses", "from": { "kinds": ["system"], "tags": [id(Kind::Tag, "Public")] }, "to": { "kinds": ["store"] } })), ["“Shop” uses “Bank / Data”"]);
    assert_eq!(finds(s, json!({ "kind": "uses", "from": { "kinds": ["app"], "subtypes": ["web-app"] }, "to": { "kinds": ["app"], "objects": [id(Kind::Object, "Shop")] }, "only": true })), ["“Shop / Web” uses “Bank / Data”, which isn't one of those that it may use"]);
    // what's inside of it may use each other
    assert_eq!(finds(s, json!({ "kind": "uses", "from": { "objects": [id(Kind::Object, "Shop")] }, "to": { "objects": [id(Kind::Object, "Bank / Data")] }, "only": true })), ["“Shop / Data” uses “Bank / Core”, which isn't one of those that it may use"]);
    assert_eq!(finds(s, json!({ "kind": "uses", "from": { "external": true }, "to": { "groups": [id(Kind::Object, "EU")] } })), ["“Card” uses “Bank / Core”"]);
    // stores
    assert_eq!(finds(s, json!({ "kind": "shared", "of": { "kinds": ["store"] }, "most": 1 })), ["“Bank / Data” is used by 2 systems, and 1 may: Bank, Shop", "“Shop / Data” is used by 2 systems, and 1 may: Bank, Shop"]);
    assert!(finds(s, json!({ "kind": "shared", "of": { "kinds": ["store"] }, "most": 2 })).is_empty());
    // what's said of things
    assert_eq!(finds(s, json!({ "kind": "has", "of": { "kinds": ["system", "app"], "external": false }, "needs": ["owner"] })), ["“Bank / Core” has no owner", "“Bank” has no owner"], "what's in something owned has that owner");
    assert_eq!(finds(s, json!({ "kind": "has", "of": { "kinds": ["system"], "teams": [id(Kind::Team, "")] }, "needs": ["description", "caption", "link", "tag", "place", "diagram", "technology"] })).len(), 5);
    assert_eq!(finds(s, json!({ "kind": "lines-have", "needs": ["name"], "from": { "kinds": ["app"], "objects": [id(Kind::Object, "Shop")] } })), ["The connection from “Shop / Web” to “Bank / Data” has no name", "The connection from “Shop / Web” to “Shop / API” has no name"]);
    // what's used from outside has a tag
    assert_eq!(finds(s, json!({ "kind": "tagged", "of": { "usedFromOutside": true, "kinds": ["system"] }, "group": id(Kind::TagGroup, "Zone") })), ["“Bank” has no tag of these: Zone"]);
    // technologies
    assert_eq!(finds(s, json!({ "kind": "made-with", "rings": ["hold"] })), ["“Shop / Web” is made with PHP, which is on hold"]);
    assert_eq!(finds(s, json!({ "kind": "made-with", "technologies": [id(Kind::Technology, "Go")], "only": true })), ["“Shop / Web” is made with PHP, which isn't one of those that it may be"]);
    // rings, between systems and within one
    assert_eq!(finds(s, json!({ "kind": "no-rings", "of": { "kinds": ["system"] } })), ["These need each other in a ring: Bank → Shop → Bank"]);
    assert!(finds(s, json!({ "kind": "no-rings", "of": { "kinds": ["component"] } })).is_empty());
    // how deep and how much
    assert_eq!(finds(s, json!({ "kind": "levels", "of": { "kinds": ["system"] }, "most": 3 })), ["“Shop” goes 4 levels down, and 3 are wanted. The last one is “Shop / API / Core / Thing”"]);
    assert_eq!(finds(s, json!({ "kind": "at-most", "of": { "kinds": ["system"] }, "what": "parts", "most": 2 })), ["“Shop” has 3 parts, and 2 are wanted at most"]);
    assert_eq!(finds(s, json!({ "kind": "at-most", "of": { "kinds": ["app"] }, "what": "used-by", "most": 1 })), ["“Bank / Core” is used by 2 others, and 1 are wanted at most", "“Shop / API” is used by 2 others, and 1 are wanted at most"]);
    assert_eq!(Counted::default(), Counted::Parts);
    assert_eq!(LineNeed::Name as u8, 0);
}

#[test]
fn exceptions_have_a_reason_and_rules_can_be_off() {
    let mut s = model(TOWN);
    let r = rule(&mut s, "Owners", json!({ "kind": "has", "of": { "kinds": ["system", "app"], "external": false }, "needs": ["owner"] }));
    assert_eq!(looked(&s).states[&r], Came::Broken(2));
    let bank = s.model().objects.values().find(|o| o.name == "Bank").unwrap().id.clone();
    let l = s.model().landscape.id.clone();
    let patch = |v: Value| vec![Command::Patch { kind: Kind::Landscape, id: l.clone(), fields: json!({ "rules": { r.clone(): v } }).as_object().unwrap().clone() }];
    // what's in it is excepted as well
    s.run("Except", None, patch(json!({ "except": { bank.clone(): { "reason": "It's sold next month", "author": "Ann", "time": 1 } } }))).unwrap();
    let o = looked(&s);
    assert_eq!((o.states[&r].clone(), o.breaches.len(), o.open().count()), (Came::Kept, 2, 0));
    assert_eq!(o.breaches[0].except.as_ref().unwrap().reason, "It's sold next month");
    s.run("Off", None, patch(json!({ "off": true }))).unwrap();
    let o = looked(&s);
    assert_eq!((o.states[&r].clone(), o.breaches.len()), (Came::Off, 0));
}

#[test]
fn a_rule_about_something_that_is_gone_says_so_and_nothing_else() {
    let mut s = model(TOWN);
    let tag = s.model().tags.values().find(|t| t.name == "Public").unwrap().id.clone();
    let r = rule(&mut s, "Public things", json!({ "kind": "has", "of": { "tags": [tag] }, "needs": ["owner"] }));
    s.run("Delete", None, vec![Command::Delete { kind: Kind::Tag, id: tag }]).unwrap();
    // without the tag it'd be about everything
    let o = looked(&s);
    assert!(matches!(&o.states[&r], Came::Unclear(t) if t.plain().contains("gone")) && o.breaches.is_empty());
    s.undo().unwrap();
    assert_eq!(looked(&s).states[&r], Came::Kept);
    for (what, says) in [(json!({ "kind": "names", "like": "(" }), "can't be understood"), (json!({ "kind": "has", "needs": [] }), "doesn't say yet"), (json!({ "kind": "text", "files": "{a", "never": "x" }), "Kept")] {
        let id = rule(&mut s, "x", what);
        let o = looked(&s);
        let t = format!("{:?}", o.states[&id]);
        assert!(says == "Kept" || t.contains("Unclear"), "{t}");
        s.undo().unwrap();
    }
}

#[test]
fn a_rule_of_a_newer_app_is_kept_and_not_told() {
    let mut p = model(TOWN).project().clone();
    let new = json!({ "kind": "phase-of-the-moon", "full": true });
    let more = json!({ "kind": "names", "like": "a", "loudly": true });
    let l = Arc::make_mut(&mut p.model.landscape);
    for (id, v) in [("a", &new), ("b", &more)] {
        l.rules.insert(id.into(), serde_json::from_value(json!({ "name": id, "severity": "low", "check": v, "volume": 3 })).unwrap());
    }
    let p = Project::parse(&p.to_file()).unwrap();
    assert!(matches!(&p.model.landscape.rules["a"].check, Check::Newer(v) if *v == new));
    assert!(matches!(&p.model.landscape.rules["b"].check, Check::Newer(v) if *v == more), "what it doesn't know isn't lost");
    assert_eq!(p.model.landscape.rules["b"].extra["volume"], 3);
    let s = Session::new(p);
    let o = looked(&s);
    assert!(matches!(&o.states["a"], Came::Unclear(t) if t.plain().contains("newer version")));
}

fn code(s: &Session, files: &[(&str, &str)]) -> Outcome {
    let m = s.model();
    let all: HashMap<String, String> = files.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    let t = Arc::new(Tree::new(all.keys().cloned().collect()));
    let read = |_: &Id, p: &str| all.get(p).cloned().filter(|t| t != "\0").ok_or("isn't text");
    check_code(m, &[Source { repository: "r".into(), tree: t, only: None }], &read, &AtomicBool::new(false))
}

#[test]
fn rules_about_code_say_the_file_and_the_line() {
    let mut s = model("systems: [A]\n");
    let files = [
        ("src/ui/page.ts", "import { x } from '../db/pool';\nimport _ from 'lodash/fp';\nconst password = \"correct horse battery\";\n"),
        ("src/ui/menu.ts", "import { page } from './page';\nimport React from 'react';\n"),
        ("src/db/pool.ts", "// Copyright Us\nexport const x = 1;\n"),
        ("src/Bad Name.ts", "\n"),
        ("logo.png", "\0"),
    ];
    let mut find = |what: Value| -> Vec<String> {
        let id = rule(&mut s, "Rule", what);
        let o = code(&s, &files);
        let l = o.breaches.iter().filter(|b| b.rule == id).map(|b| { let (_, f, l) = b.file.clone().unwrap(); format!("{f}:{} {}", l.unwrap_or(0), b.text.plain()) }).collect();
        s.undo().unwrap();
        l
    };
    assert_eq!(find(json!({ "kind": "imports", "files": "src/ui/**", "paths": "src/db/**" })), ["src/ui/page.ts:1 src/ui/page.ts imports ../db/pool, which is src/db/pool.ts"]);
    assert_eq!(find(json!({ "kind": "imports", "files": "src/ui/**", "paths": "src/core/**", "only": true })), ["src/ui/page.ts:1 src/ui/page.ts imports ../db/pool, which is src/db/pool.ts"], "what's beside it is fine");
    assert_eq!(find(json!({ "kind": "imports", "modules": ["lodash"] })), ["src/ui/page.ts:2 src/ui/page.ts imports lodash/fp"]);
    assert_eq!(find(json!({ "kind": "imports", "modules": ["reac"] })), Vec::<String>::new());
    assert_eq!(find(json!({ "kind": "imports", "modules": ["reac*"] })).len(), 1);
    let secret = find(json!({ "kind": "text", "files": "*.ts", "never": "(?i)password\\s*=\\s*\"" }));
    assert_eq!(secret.len(), 1);
    assert!(secret[0].starts_with("src/ui/page.ts:3 ") && !secret[0].contains("horse"), "what's in the file isn't told: {secret:?}");
    assert_eq!(find(json!({ "kind": "text", "files": "src/db/*.ts", "always": "Copyright" })), Vec::<String>::new());
    assert_eq!(find(json!({ "kind": "text", "files": "src/ui/*.ts", "always": "Copyright" })).len(), 2);
    assert_eq!(find(json!({ "kind": "file-names", "files": "*.ts", "like": "\\s", "not": true })), ["src/Bad Name.ts:0 The name “Bad Name.ts” looks like \\s"]);
    // what was looked at, and what wasn't
    rule(&mut s, "Rule", json!({ "kind": "text", "never": "x" }));
    let o = code(&s, &files);
    assert_eq!((o.files, o.left_out["isn't text"].clone()), (5, (1, vec!["logo.png".to_string()])));
    // without any code it isn't said that they're kept
    let id = s.model().landscape.rules.keys().next().unwrap().clone();
    assert_eq!(looked(&s).states[&id], Came::NoCode);
    let both = looked(&s).and(code(&s, &files));
    assert!(matches!(both.states[&id], Came::Broken(_)));
}

#[test]
fn exceptions_for_code_are_files() {
    let mut s = model("systems: [A]\n");
    let id = rule(&mut s, "No x", json!({ "kind": "text", "never": "x" }));
    let l = s.model().landscape.id.clone();
    let f = json!({ "rules": { id.clone(): { "except": { "old/**": { "reason": "Nobody touches it" } } } } });
    s.run("Except", None, vec![Command::Patch { kind: Kind::Landscape, id: l, fields: f.as_object().unwrap().clone() }]).unwrap();
    let o = code(&s, &[("old/a.c", "x"), ("new/a.c", "x")]);
    assert_eq!((o.states[&id].clone(), o.breaches.len(), o.open().count()), (Came::Broken(1), 2, 1));
}

#[test]
fn the_collections_are_kept_by_a_good_example_and_broken_by_a_bad_one() {
    let mut s = model(TOWN);
    let l = s.model().landscape.id.clone();
    for set in &SETS {
        let new = from_set(set.key, None, s.model().landscape.rules.values(), &mut new_id);
        let f: serde_json::Map<String, Value> = new.into_iter().map(|(id, r)| (id, json!(r))).collect();
        s.run("Add", None, vec![Command::Patch { kind: Kind::Landscape, id: l.clone(), fields: json!({ "rules": f }).as_object().unwrap().clone() }]).unwrap();
    }
    let n: usize = SETS.iter().map(|s| s.rules.len()).sum();
    assert_eq!(s.model().landscape.rules.len(), n);
    let bad = code(&s, &[
        ("src/domain/order.ts", "import { q } from '../db/pool';\n"), ("src/pages/a.ts", "import { q } from '../db/pool';\nconst apiKey = 'a9s8d7f6g5h4j3k2';\n  debugger;\n"), ("src/db/pool.ts", "<<<<<<< HEAD\n"),
        ("key.txt", "-----BEGIN RSA PRIVATE KEY-----\n"), ("src/net.go", "InsecureSkipVerify: true\n"), ("src/a b.py", "import tests.fixtures\n"), ("src/lib/x.py", "from tests.fixtures import a\n"), ("tests/fixtures/__init__.py", ""),
    ]);
    let o = looked(&s).and(bad);
    let kept: Vec<&str> = o.states.iter().filter(|(_, x)| !matches!(x, Came::Broken(_))).map(|(id, _)| s.model().landscape.rules[id].from.as_str()).collect();
    assert_eq!(kept.len(), 5, "{kept:?}");
    let good = code(&s, &[("src/domain/order.ts", "export const a = 1;\n"), ("src/pages/a.ts", "import { a } from '../domain/order';\nconst password = process.env.PASSWORD;\n"), ("src/db/pool.ts", "import { a } from '../domain/order';\n")]);
    assert!(good.breaches.is_empty(), "{:?}", good.breaches.iter().map(|b| b.text.plain()).collect::<Vec<_>>());
}

#[test]
fn others_can_read_what_was_found() {
    let mut s = model(TOWN);
    let r = rule(&mut s, "Everything has an owner, 100%", json!({ "kind": "has", "of": { "kinds": ["system"], "external": false }, "needs": ["owner"] }));
    let o = looked(&s);
    let place = |_: &Id| Some(("docs/model.yaml".to_string(), 12));
    let items = told::items(s.model(), &o, &place);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].check, "everything-has-an-owner-100");
    let v = told::sarif(&items, "1.0", "model.yaml");
    assert_eq!((v["version"].as_str(), v["runs"][0]["results"][0]["locations"][0]["physicalLocation"]["region"]["startLine"].as_u64()), (Some("2.1.0"), Some(12)));
    assert_eq!(v["runs"][0]["tool"]["driver"]["rules"][0]["id"], v["runs"][0]["results"][0]["ruleId"]);
    let g = told::github(&items, "model.yaml");
    assert_eq!(g, "::error file=docs/model.yaml,line=12,title=Everything has an owner%2C 100%25::“Bank” has no owner\n");
    let l = told::gitlab(&items, "model.yaml");
    assert_eq!((l[0]["severity"].as_str(), l[0]["location"]["lines"]["begin"].as_u64(), l[0]["fingerprint"].as_str().unwrap().len()), (Some("critical"), Some(12), 32));
    // the same each time, so that it's known again
    assert_eq!(told::items(s.model(), &looked(&s), &place)[0].print(), items[0].print());
    let _ = r;
}

#[test]
fn rules_and_places_merge_field_by_field() {
    let mut s = model("repositories: [R]\nsystems: [A]\n");
    let r = rule(&mut s, "Names", json!({ "kind": "names", "like": "A" }));
    let (l, a) = (s.model().landscape.id.clone(), s.model().objects.values().find(|o| o.name == "A").unwrap().id.clone());
    let repo = s.model().landscape.code.repositories.keys().next().unwrap().clone();
    let d = s.new_draft("Other", "");
    let run = |s: &mut Session, kind: Kind, id: &Id, v: Value| s.run("Change", None, vec![Command::Patch { kind, id: id.clone(), fields: v.as_object().unwrap().clone() }]).map(drop).unwrap();
    s.show(Showing::Draft(d.clone())).unwrap();
    run(&mut s, Kind::Landscape, &l, json!({ "rules": { r.clone(): { "why": "So" } }, "code": { "repositories": { repo.clone(): { "url": "https://github.com/a/b" } } } }));
    run(&mut s, Kind::Object, &a, json!({ "places": [{ "repository": repo, "path": "a" }] }));
    s.show(Showing::Current).unwrap();
    run(&mut s, Kind::Landscape, &l, json!({ "rules": { r.clone(): { "severity": "low" }, "new": { "name": "N", "severity": "low", "check": { "kind": "names", "like": "x" } } }, "code": { "days": { "2026-12-31": { "found": 1, "counted": 2 } } } }));
    run(&mut s, Kind::Object, &a, json!({ "places": [{ "repository": repo, "path": "b" }] }));
    let merged = s.merged(&d, &Default::default()).unwrap();
    assert!(merged.conflicts.is_empty(), "{:?}", merged.conflicts);
    let m = merged.model;
    let x = &m.landscape.rules[&r];
    assert_eq!((x.why.as_str(), x.severity, m.landscape.rules.len()), ("So", Severity::Low, 2));
    assert_eq!((m.landscape.code.repositories[&repo].url.as_str(), m.landscape.code.days.len()), ("https://github.com/a/b", 1));
    assert_eq!(m.objects[&a].places.len(), 2);
}

#[test]
fn files_without_any_of_it_are_as_they_were() {
    let text = include_str!("data/architecture/two-views.excalipanel");
    let p = Project::parse(text).unwrap();
    let out = p.to_file();
    assert!(!out.contains("\"places\"") && !out.contains("\"rules\"") && !out.contains("\"code\": {"));
    // and with it the schema stays: an older app keeps what it doesn't know
    let s = model("repositories: [R]\nsystems:\n  A: { at: { repository: R } }\n");
    assert_eq!(s.model().schema(), 1);
}

#[test]
fn whatever_is_done_to_a_model_rules_are_told() {
    for seed in 1..=8u64 {
        let mut dice = random::Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let mut s = model(TOWN);
        let l = s.model().landscape.id.clone();
        let mut all: serde_json::Map<String, Value> = serde_json::Map::new();
        for set in &SETS {
            all.extend(from_set(set.key, None, std::iter::empty(), &mut new_id).into_iter().map(|(id, r)| (id, json!(r))));
        }
        let tag = s.model().tags.keys().next().unwrap().clone();
        let group = s.model().objects.values().find(|o| o.kind == ObjectKind::Group).unwrap().id.clone();
        let w = Which { tags: vec![tag], groups: vec![group], ..Default::default() };
        all.insert("w".into(), json!(Rule { except: BTreeMap::from([("x".into(), Except { reason: "r".into(), ..Default::default() })]), ..Rule::new("W", Severity::Low, What::Uses { from: w.clone(), to: w, only: true, relations: vec![] }) }));
        s.run("Rules", None, vec![Command::Patch { kind: Kind::Landscape, id: l, fields: json!({ "rules": all }).as_object().unwrap().clone() }]).unwrap();
        for i in 0..200 {
            if let Some(c) = random::anything(s.model(), &mut dice, &format!("r{i}")) {
                let _ = s.run("Something", None, vec![c]);
            }
            if i % 20 == 0 {
                let o = looked(&s);
                let keys: std::collections::BTreeSet<&String> = o.breaches.iter().map(|b| &b.key).collect();
                assert_eq!(keys.len(), o.breaches.len(), "each has a key of its own");
                assert_eq!(o, looked(&s), "it's the same each time");
                assert!(o.breaches.iter().all(|b| b.objects.iter().all(|x| s.model().objects.contains_key(x)) && b.connections.iter().all(|x| s.model().connections.contains_key(x))));
                assert_eq!(o.states.len(), s.model().landscape.rules.len());
            }
        }
        // back to the start
        while s.undo().is_some() {}
        assert!(s.model().landscape.rules.is_empty());
    }
}

struct Dir(PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// How long it takes for a repository with 50,000 files and a model with 5,000 objects. The numbers in the documentation are from a run
/// of this.
#[test]
fn it_is_quick_for_large_repositories() {
    let dir = Dir(std::env::temp_dir().join(format!("excalipanel-large-{}", std::process::id())));
    let body = "import { a } from '../part1/file2';\nimport React from 'react';\nexport function work(x: number) {\n  return x * 2; // nothing of note\n}\n".repeat(12);
    for app in 0..100 {
        for part in 0..10 {
            let d = dir.0.join(format!("services/service-{app}/src/part{part}"));
            std::fs::create_dir_all(&d).unwrap();
            for f in 0..50 {
                std::fs::write(d.join(format!("file{f}.ts")), &body).unwrap();
            }
        }
        std::fs::write(dir.0.join(format!("services/service-{app}/package.json")), "{}").unwrap();
    }
    std::fs::write(dir.0.join(".gitignore"), "dist\n*.log\n/out/\n").unwrap();
    let mut p = scale::project(5000);
    let l = Arc::make_mut(&mut p.model.landscape);
    l.code.repositories.insert("r".into(), Repository { name: "R".into(), ..Default::default() });
    for set in &SETS {
        l.rules.extend(from_set(set.key, None, std::iter::empty(), &mut new_id));
    }
    for (n, o) in p.model.objects.values_mut().filter(|o| o.kind == ObjectKind::App).enumerate() {
        Arc::make_mut(o).places = vec![Place { repository: "r".into(), path: format!("services/service-{}", n % 120), ..Default::default() }];
    }
    let time = |what: &str, most: u128, f: &mut dyn FnMut() -> usize| {
        let mut all: Vec<_> = (0..3).map(|_| { let t = Instant::now(); let n = f(); (t.elapsed(), n) }).collect();
        all.sort();
        println!("{what}: {:.0} ms for {}", all[1].0.as_secs_f64() * 1000.0, all[1].1);
        assert!(all[0].0.as_millis() < most, "{what} took {:?}", all[0].0);
    };
    let stop = AtomicBool::new(false);
    time("looking through the folder", 20_000, &mut || folder::look(&dir.0, &stop).unwrap().files.len());
    let t = Arc::new(folder::look(&dir.0, &stop).unwrap());
    let all = BTreeMap::from([("r".to_string(), t.clone())]);
    let g = Graph::new(&p.model);
    time("the model against it", 20_000, &mut || against(&p.model, &all).rows.len());
    time("whose the files are", 20_000, &mut || { let o = Owners::new(&p.model); t.files.iter().filter(|f| !o.of("r", f, None).is_empty()).count() });
    time("rules about the model", 20_000, &mut || check_model(&p.model, &g, &Verdicts::new()).breaches.len());
    let read = |_: &Id, f: &str| folder::text(&dir.0, f);
    time("rules about the code", 60_000, &mut || check_code(&p.model, &[Source { repository: "r".into(), tree: t.clone(), only: None }], &read, &stop).files);
}

#[test]
fn something_in_a_file_never_stops_it() {
    let mut s = model("systems: [A]\n");
    rule(&mut s, "Slow", json!({ "kind": "text", "never": "(a+)+$" }));
    let long = "a".repeat(400_000) + "b";
    let t = Instant::now();
    let o = code(&s, &[("a.js", &long), ("b.js", &"import 'x';".repeat(20_000)), ("ä.js", &"ä".repeat(5000))]);
    assert!(t.elapsed().as_secs() < 20 && o.files == 3);
    // so many that nobody reads them
    rule(&mut s, "Much", json!({ "kind": "text", "never": "." }));
    let many: Vec<(String, String)> = (0..400).map(|i| (format!("{i}.txt"), "x\n".repeat(200))).collect();
    let o = code(&s, &many.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect::<Vec<_>>());
    assert!(o.cut && o.breaches.len() == rules::MOST_BREACHES);
    assert_eq!(Ring::Hold.id(), "hold");
    assert_eq!(Need::Owner as u8, 0);
}
