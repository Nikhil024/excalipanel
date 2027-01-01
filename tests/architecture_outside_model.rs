//! What runs in a cluster held against the model, and dashboards: what's read, what's told of it, and that it holds for anything that comes.

#[allow(dead_code)]
#[path = "support/random.rs"]
mod random;

use excalidraw_rs::architecture::dashboards::{self, AnySource, COLUMNS, Dashboard, Facts, Measure, Said, Show, Source, Tile, Tone, Why};
use excalidraw_rs::architecture::delivery::{Named, Release};
use excalidraw_rs::architecture::runs::{self, As, Difference, Health, Look, MOST_THINGS, SeenBy, Standing, Thing, ThingKind, Tie, against};
use excalidraw_rs::architecture::*;
use random::Dice;
use serde_json::{Value, json};
use std::collections::HashMap;

fn put(kind: &str, v: Value) -> Command {
    Command::Put { record: serde_json::from_value(json!({ kind: v })).unwrap() }
}

fn counter() -> impl FnMut() -> Id {
    let mut n = 0;
    move || {
        n += 1;
        format!("new{n}")
    }
}

/// A shop with a website, an API, a worker and a database, of which all but the worker are on one node of Live.
fn shop() -> Session {
    let mut s = Session::new(Project::empty("Acme", "Commerce"));
    let root = s.model().domains.values().next().unwrap().clone();
    let o = |id: &str, name: &str, kind: &str, parent: &str| put("object", json!({ "id": id, "name": name, "kind": kind, "parent": parent, "domain": root.id }));
    let on = |id: &str, of: &str, count: Value| put("object", json!({ "id": id, "name": "", "kind": "instance", "of": of, "parent": "box", "domain": "live", "count": count }));
    let all = vec![
        o("shop", "Shop", "system", &root.root), o("site", "Website", "app", "shop"), o("api", "Order API", "app", "shop"), o("work", "Worker", "app", "shop"), o("db", "Orders", "store", "shop"),
        put("environment", json!({ "id": "live", "name": "Live" })), put("environment", json!({ "id": "test", "name": "Test", "order": 1.0 })),
        put("object", json!({ "id": "box", "name": "Box", "kind": "node", "parent": "live", "domain": "live" })),
        on("site-1", "site", json!(3)), on("api-1", "api", Value::Null), on("db-1", "db", Value::Null),
    ];
    s.run("Prepare", None, all).unwrap();
    s
}

const SEEN: &str = r#"{ "apiVersion": "v1", "kind": "List", "items": [
  { "apiVersion": "apps/v1", "kind": "Deployment",
    "metadata": { "name": "website", "namespace": "shop", "annotations": { "kubectl.kubernetes.io/last-applied-configuration": "{\"env\":\"PASSWORD=annotated\"}" } },
    "spec": { "replicas": 2, "selector": { "matchLabels": { "app": "web" } }, "template": { "metadata": { "labels": { "app": "web", "tier": "front" } },
      "spec": { "containers": [{ "name": "web", "image": "registry.example.com:5000/shop/website:v4.2.0@sha256:abc", "env": [{ "name": "TOKEN", "value": "hunter2" }] }], "volumes": [{ "secret": { "secretName": "s3cret" } }] } } },
    "status": { "readyReplicas": 1 } },
  { "kind": "StatefulSet", "metadata": { "name": "orders", "namespace": "shop" }, "spec": { "template": { "metadata": { "labels": { "app": "db" } }, "spec": { "containers": [{ "image": "postgres:17" }] } } }, "status": {} },
  { "kind": "DaemonSet", "metadata": { "name": "logs", "namespace": "shop" }, "spec": { "template": { "spec": { "containers": [{ "image": "logs:latest" }] } } }, "status": { "desiredNumberScheduled": 4, "numberReady": 4 } },
  { "kind": "CronJob", "metadata": { "name": "nightly", "namespace": "shop" }, "spec": { "suspend": true, "jobTemplate": { "spec": { "template": { "spec": { "containers": [{ "image": "tools:1" }] } } } } }, "status": {} },
  { "kind": "Service", "metadata": { "name": "web", "namespace": "shop" }, "spec": { "selector": { "app": "web", "tier": "front" }, "ports": [{ "port": 80 }] }, "status": { "loadBalancer": {} } },
  { "kind": "Service", "metadata": { "name": "mail", "namespace": "shop" }, "spec": { "type": "ExternalName", "externalName": "mail.example.com" } },
  { "kind": "Ingress", "metadata": { "name": "door", "namespace": "shop" }, "spec": { "rules": [{ "host": "shop.example.com", "http": { "paths": [{ "path": "/", "backend": { "service": { "name": "web", "port": { "number": 80 } } } }] } }] } },
  { "kind": "Secret", "metadata": { "name": "s3cret", "namespace": "shop" }, "data": { "password": "aHVudGVyMg==" } },
  { "kind": "Deployment", "metadata": { "name": "coredns", "namespace": "kube-system" }, "spec": {}, "status": {} }
] }"#;

fn look(text: &str) -> Look {
    Look { id: "look".into(), environment: "live".into(), cluster: "home".into(), by: SeenBy::File, time: 1_790_000_000_000, things: runs::read(text, &[]).unwrap().things, ..Default::default() }
}

fn of<'a>(a: &'a runs::Against, key: &str) -> &'a runs::Row {
    a.rows.iter().find(|r| r.things.iter().any(|i| a.things[*i].key() == key)).unwrap_or_else(|| panic!("{key} is in no row"))
}

fn release(version: &str, object: &str) -> Release {
    Release { id: format!("r{version}"), version: version.into(), objects: vec![Named::of(object, "")], environment: Named::of("live", "Live"), time: 1_780_000_000_000, ..Default::default() }
}

#[test]
fn only_names_images_and_counts_are_read() {
    let f = runs::read(SEEN, &[]).unwrap();
    assert!(f.is_live && !f.more);
    assert_eq!((f.things.len(), f.others), (7, 2), "a secret and what's the cluster's own are left");
    let all = serde_json::to_string(&f.things).unwrap();
    for no in ["hunter2", "aHVudGVyMg", "annotated", "s3cret", "TOKEN", "tier"] {
        assert!(!all.contains(no), "{no} isn't kept");
    }
    let t = |k: &str| f.things.iter().find(|t| t.key() == k).unwrap();
    assert_eq!((t("shop/deployment/website").wanted, t("shop/deployment/website").ready, t("shop/deployment/website").health()), (Some(2), Some(1), Health::Partly));
    // what isn't ready isn't said by a cluster, and there's one if it isn't said how many
    assert_eq!((t("shop/statefulset/orders").wanted, t("shop/statefulset/orders").ready, t("shop/statefulset/orders").health()), (Some(1), Some(0), Health::Down));
    assert_eq!(t("shop/daemonset/logs").health(), Health::Fine);
    assert_eq!(t("shop/cronjob/nightly").health(), Health::Off);
    assert_eq!(t("shop/service/web").leads, ["shop/deployment/website"]);
    assert_eq!((t("shop/ingress/door").leads.clone(), t("shop/ingress/door").at.clone()), (vec!["shop/service/web".to_string()], vec!["shop.example.com".to_string()]));
    // the cluster's own are there if they're asked for
    assert_eq!(runs::read(SEEN, &["kube-system".into()]).unwrap().things.len(), 1);
    // a cluster itself doesn't say of each what it is
    let own = r#"{"kind":"DeploymentList","metadata":{"continue":"next"},"items":[{"metadata":{"name":"a","namespace":"b"},"spec":{"replicas":0},"status":{}}]}"#;
    let mut r = runs::Reader::new(&[]);
    assert_eq!(r.json(own).unwrap().as_deref(), Some("next"));
    assert_eq!(r.done().things[0].health(), Health::Off);
}

#[test]
fn manifests_say_what_there_is_to_be() {
    let text = "# all\n---\napiVersion: apps/v1\nkind: Deployment\nmetadata: {name: website}\nspec:\n  replicas: 3\n  template:\n    metadata: {labels: {app: web}}\n    spec:\n      containers:\n      - image: web:1.0\n        env: [{name: A, value: hidden}]\n---\nkind: Service\nmetadata: {name: web}\nspec: {selector: {app: web}, ports: [{port: 8080}]}\n---\nkind: ConfigMap\ndata: {a: b}\n";
    let f = runs::read(text, &[]).unwrap();
    assert!(!f.is_live);
    assert_eq!(f.things.iter().map(Thing::key).collect::<Vec<_>>(), ["default/deployment/website", "default/service/web"]);
    assert_eq!((f.things[0].wanted, f.things[0].ready, f.things[0].health()), (Some(3), None, Health::Unknown));
    assert_eq!(f.things[1].leads, ["default/deployment/website"]);
    assert!(!serde_json::to_string(&f.things).unwrap().contains("hidden"));
    let e = runs::read("kind: Deployment\n---\na: [\n", &[]).unwrap_err();
    assert!(e.contains("line"), "{e}");
}

#[test]
fn several_files_can_be_of_both_kinds() {
    let one = |n: &str| format!("{{\n  \"kind\": \"Deployment\",\n  \"metadata\": {{\"name\": \"{n}\"}},\n  \"spec\": {{}}\n}}\n");
    // as they're put together if somebody chooses more than one
    let text = [one("a"), one("b"), "kind: Deployment\nmetadata: {name: c}\n".into(), "{kind: Deployment, metadata: {name: d}}\n".into()].join("\n---\n");
    assert_eq!(runs::read(&text, &[]).unwrap().things.iter().map(|t| t.name.clone()).collect::<Vec<_>>(), ["a", "b", "c", "d"]);
    assert!(runs::read(&[one("a"), "{\"kind\": ".into()].join("\n---\n"), &[]).is_err());
}

#[test]
fn much_that_runs_is_held_against_much() {
    let mut s = shop();
    let root = s.model().domains.values().next().unwrap().clone();
    let all = (0..4000).flat_map(|i| [
        put("object", json!({ "id": format!("a{i}"), "name": format!("App {i}"), "kind": "app", "parent": "shop", "domain": root.id })),
        put("object", json!({ "id": format!("i{i}"), "name": "", "kind": "instance", "of": format!("a{i}"), "parent": "box", "domain": "live" })),
    ]).collect();
    s.run("Many", None, all).unwrap();
    // every second one runs, and the others are missing
    let things: Vec<Value> = (0..2000).map(|i| json!({ "kind": "deployment", "namespace": "shop", "name": format!("app-{}", i * 2) })).collect();
    let l = Look { things: serde_json::from_value(json!(things)).unwrap(), ..look(SEEN) };
    let t = std::time::Instant::now();
    let a = against(s.model(), "live", &[l], &[]);
    let took = t.elapsed();
    assert_eq!((a.count(Standing::Known), a.count(Standing::OnlyModel)), (2000, 2003));
    println!("{took:?}");
    assert!(took.as_millis() < 3000, "{took:?}");
}

#[test]
fn what_runs_is_held_against_the_model() {
    let s = shop();
    let l = look(SEEN);
    let a = against(s.model(), "live", std::slice::from_ref(&l), &[release("4.2.0", "site"), release("18.1", "db")]);
    // by its name, with what the model says otherwise
    let web = of(&a, "shop/deployment/website");
    assert_eq!((web.object.as_deref(), web.said, web.standing, web.health), (Some("site"), false, Standing::Different, Health::Partly));
    assert_eq!(web.differences, [Difference::Count { model: 3, runs: 2 }], "the version is the same, with a v or without");
    let db = of(&a, "shop/statefulset/orders");
    assert_eq!(db.differences, [Difference::Version { released: "18.1".into(), runs: "17".into() }], "nobody said how many there are");
    assert_eq!(of(&a, "shop/daemonset/logs").standing, Standing::OnlyRuns);
    assert_eq!(of(&a, "shop/service/mail").standing, Standing::OnlyRuns, "it leads to nothing that's here");
    assert!(!a.rows.iter().any(|r| r.things.iter().any(|i| a.things[*i].key() == "shop/service/web")), "a way to something is told with that");
    let api = a.rows.iter().find(|r| r.object.as_deref() == Some("api")).unwrap();
    assert_eq!(api.standing, Standing::OnlyModel);
    // nobody looked there, so nothing is missing
    assert!(against(s.model(), "test", &[l], &[]).rows.is_empty());
}

#[test]
fn what_somebody_says_about_it_counts_and_can_be_taken_back() {
    let mut s = shop();
    let l = look(SEEN);
    let now = |s: &Session| against(s.model(), "live", std::slice::from_ref(&l), &[]);
    s.run("Is the API", None, vec![runs::say("live", "shop/daemonset/logs", Some(Tie { of: Some("api".into()), ..Default::default() }))]).unwrap();
    s.run("Leave out", None, vec![runs::say("live", "shop/cronjob/nightly", Some(Tie { left: Some("Only tidies up".into()), ..Default::default() }))]).unwrap();
    assert_eq!((of(&now(&s), "shop/daemonset/logs").object.as_deref(), of(&now(&s), "shop/daemonset/logs").said), (Some("api"), true));
    assert_eq!(of(&now(&s), "shop/cronjob/nightly").left.as_deref(), Some("Only tidies up"));
    assert_eq!(s.project().schema(), 2, "an older app keeps that without knowing it");
    // another word takes the place of the first
    s.run("Leave it", None, vec![runs::say("live", "shop/daemonset/logs", Some(Tie { left: Some("No".into()), ..Default::default() }))]).unwrap();
    assert_eq!(s.model().environments["live"].ties["shop/daemonset/logs"], Tie { left: Some("No".into()), ..Default::default() });
    s.undo();
    // what's deleted isn't referred to any more
    s.run("Delete", None, vec![Command::Delete { kind: Kind::Object, id: "api".into() }]).unwrap();
    assert_eq!(s.model().environments["live"].ties.len(), 1);
    s.undo();
    assert_eq!(s.model().environments["live"].ties.len(), 2);
    // another environment begins without, as it's another cluster
    let (id, c) = copied_environment(s.model(), "live", "Copy", &mut counter()).unwrap();
    s.run("Copy", None, c).unwrap();
    assert!(s.model().environments[&id].ties.is_empty());
    // a copy of the whole says it about its own
    let p = s.project().duplicate("Other", &mut counter(), 5);
    let e = p.model.environments.values().find(|e| e.name == "Live").unwrap();
    assert_eq!(p.model.objects[e.ties["shop/daemonset/logs"].of.as_ref().unwrap()].name, "Order API");
    // and in the history it's told by the name
    assert!(serde_json::to_string(&s.project().journal).unwrap().contains("Order API"));
}

#[test]
fn two_people_say_something_about_different_things() {
    let mut s = shop();
    let d = s.new_draft("Theirs", "");
    s.show(Showing::Draft(d.clone())).unwrap();
    s.run("In the proposal", None, vec![runs::say("live", "a/deployment/b", Some(Tie { of: Some("site".into()), ..Default::default() }))]).unwrap();
    s.show(Showing::Current).unwrap();
    s.run("Here", None, vec![runs::say("live", "a/deployment/c", Some(Tie { left: Some("So".into()), ..Default::default() }))]).unwrap();
    let draft = s.project().drafts.iter().find(|x| x.id == d).unwrap();
    let m = merge::merge(draft, s.model(), &Default::default());
    assert!(m.conflicts.is_empty(), "{:?}", m.conflicts);
    assert_eq!(m.model.environments["live"].ties.len(), 2);
}

#[test]
fn something_found_is_taken_over() {
    let mut s = shop();
    let l = look(SEEN);
    let a = against(s.model(), "live", std::slice::from_ref(&l), &[]);
    let t = &a.things[of(&a, "shop/daemonset/logs").things[0]];
    let node = runs::likely_node(s.model(), &a, t, "live");
    assert_eq!(node.as_deref(), Some("box"));
    let (c, id) = runs::taken_over(s.model(), "live", t, &As::New { name: "Log shipper".into(), system: "shop".into(), store: false }, node.as_deref(), &mut counter()).unwrap();
    s.run("Take over", None, c).unwrap();
    let a = against(s.model(), "live", std::slice::from_ref(&l), &[]);
    let r = of(&a, "shop/daemonset/logs");
    assert_eq!((r.standing, r.object.as_ref()), (Standing::Known, Some(&id)));
    assert_eq!(s.model().objects[&r.instances[0]].count, Some(4));
    // where there's no node yet, one is made
    let (c, _) = runs::taken_over(s.model(), "test", t, &As::Object("site".into()), None, &mut counter()).unwrap();
    let m = would(s.model(), &[c, vec![]].concat(), 5);
    assert!(m.is_err(), "ids that are there already are never taken twice");
    let mut n = 100;
    let (c, _) = runs::taken_over(s.model(), "test", t, &As::Object("site".into()), None, &mut || { n += 1; format!("x{n}") }).unwrap();
    s.run("There", None, c).unwrap();
    assert!(s.model().objects.values().any(|o| o.kind == ObjectKind::Node && o.domain == "test" && o.name == "Kubernetes"));
    // how many there are is taken over where that's clear
    let a = against(s.model(), "live", &[l], &[]);
    let c = runs::with_count(s.model(), of(&a, "shop/deployment/website")).unwrap();
    s.run("Count", None, vec![c]).unwrap();
    assert_eq!(s.model().objects["site-1"].count, Some(2));
}

#[test]
fn a_look_is_a_step_beside_the_model() {
    let mut s = shop();
    let before = s.project().to_file();
    let m = s.model().clone();
    s.keep_look("Look", look(SEEN)).unwrap();
    assert!(s.model() == &m && s.project().schema() == 3);
    // the same cluster later takes the place of it
    s.keep_look("Look", Look { id: "later".into(), time: 1_790_000_100_000, ..look(SEEN) }).unwrap();
    assert_eq!(s.project().looks.iter().map(|l| l.id.as_str()).collect::<Vec<_>>(), ["later"]);
    let read = Project::parse(&s.project().to_file()).unwrap();
    assert_eq!(read.looks, s.project().looks);
    s.undo();
    s.undo();
    assert_eq!(s.project().to_file(), before, "a file without one stays as it was, byte for byte");
    assert!(s.keep_look("Look", Look { cluster: " \u{202e} ".into(), ..look(SEEN) }).is_err());
    assert!(s.keep_look("Look", Look { time: 5, ..look(SEEN) }).is_err());
    // what was found in an environment that's gone goes with the next one
    s.keep_look("Look", look(SEEN)).unwrap();
    s.run("Delete", None, vec![Command::Delete { kind: Kind::Environment, id: "live".into() }]).unwrap();
    s.keep_look("Look", Look { environment: "test".into(), id: "t".into(), ..look(SEEN) }).unwrap();
    assert_eq!(s.project().looks.len(), 1);
}

#[test]
fn versions_of_images() {
    for (i, v) in [
        ("web:1.2", Some("1.2")), ("registry:5000/a/web", None), ("registry:5000/a/web:v2@sha256:0", Some("v2")), ("web:latest", None), ("web@sha256:0", None), ("", None), (":", None), ("a/b:", None),
    ] {
        assert_eq!(runs::version_of(i), v, "{i}");
    }
}

#[test]
fn anything_can_come_from_a_cluster() {
    let mut d = Dice(7);
    let words = [
        "{", "}", "[", "]", ":", ",", "\"kind\"", "\"Deployment\"", "\"List\"", "\"items\"", "\"metadata\"", "\"name\"", "\"spec\"", "\"replicas\"", "-1", "1e99", "99999999999", "null", "\"a\"", "\"status\"", "\"selector\"", "kind: Service\n", "---\n",
        "&a [*a]", "- ", "\u{202e}",
    ];
    for _ in 0..4000 {
        let text: String = (0..d.roll(40)).map(|_| words[d.roll(words.len())]).collect();
        let _ = runs::read(&text, &[]);
    }
    // wrong kinds of values are passed over, and what's beside them is still read
    let odd = r#"{"kind":"List","items":[{"kind":"Deployment","metadata":{"name":"a","labels":5},"spec":{"replicas":-3,"template":[1]},"status":"no"},{"kind":"Service","metadata":{"name":"b"},"spec":{"selector":[],"ports":{"a":1}}},{"kind":7}]}"#;
    assert_eq!(runs::read(odd, &[]).unwrap().things.len(), 2);
    let deep = format!("{}{}", r#"{"kind":"List","items":["#.repeat(5000), "]}".repeat(5000));
    assert!(runs::read(&deep, &[]).is_err());
    // many of them, each of which asks for all others
    let one = |i: usize| format!(r#"{{"kind":"Deployment","metadata":{{"name":"d{i}"}},"spec":{{"template":{{"metadata":{{"labels":{{"a":"b"}}}}}}}}}},{{"kind":"Service","metadata":{{"name":"s{i}"}},"spec":{{"selector":{{"a":"b"}}}}}}"#);
    let all: Vec<String> = (0..4000).map(one).collect();
    let t = std::time::Instant::now();
    let f = runs::read(&format!(r#"{{"kind":"List","items":[{}]}}"#, all.join(",")), &[]).unwrap();
    assert!(f.more && f.things.len() == MOST_THINGS);
    assert!(f.things.iter().all(|t| t.leads.len() <= 50));
    let took = t.elapsed();
    assert!(took.as_secs() < 20, "{took:?}");
}

#[test]
fn whatever_was_found_each_thing_is_told_once() {
    let mut d = Dice(11);
    for round in 0..150 {
        let mut s = shop();
        let names = ["website", "order-api", "worker", "orders", "shop", "shop-website", "x", "x-y"];
        let kinds = [ThingKind::Deployment, ThingKind::StatefulSet, ThingKind::DaemonSet, ThingKind::CronJob, ThingKind::Service, ThingKind::Ingress];
        let mut things: Vec<Thing> = (0..d.roll(12)).map(|_| Thing {
            kind: kinds[d.roll(6)], namespace: ["shop", "b"][d.roll(2)].into(), name: names[d.roll(names.len())].into(), images: vec![["a:1", "b", "c:2"][d.roll(3)].into()], wanted: [None, Some(0), Some(3), Some(u32::MAX)][d.roll(4)],
            ready: [None, Some(0), Some(3)][d.roll(3)], off: d.roll(5) == 0, leads: vec!["shop/deployment/website".into()], at: vec![], extra: Default::default(),
        }).collect();
        things.sort_by_key(Thing::key);
        things.dedup_by_key(|t| t.key());
        for t in &things {
            let tie = match d.roll(4) {
                0 => Tie { of: Some(["site", "api", "work", "db", "shop", "gone", "box"][d.roll(7)].into()), ..Default::default() },
                1 => Tie { left: Some("So".into()), ..Default::default() },
                _ => continue,
            };
            s.run("Say", None, vec![runs::say("live", &t.key(), Some(tie))]).unwrap();
        }
        let l = Look { things, ..look(r#"{"kind":"List","items":[]}"#) };
        let a = against(s.model(), "live", std::slice::from_ref(&l), &[release("1", "site")]);
        let mut seen: Vec<usize> = a.rows.iter().flat_map(|r| r.things.clone()).collect();
        seen.sort();
        let n = seen.len();
        seen.dedup();
        assert_eq!(n, seen.len(), "round {round}: none is told twice");
        for (i, t) in a.things.iter().enumerate().filter(|x| x.1.kind.is_work()) {
            assert!(seen.contains(&i), "round {round}: {} is told", t.key());
        }
        for r in &a.rows {
            assert_eq!(r.standing == Standing::Known, r.object.is_some() && r.differences.is_empty() && !r.things.is_empty(), "round {round}: {r:?}");
        }
        // taking it over leaves nothing to say that it's unknown
        for r in a.rows.iter().filter(|r| r.standing == Standing::OnlyRuns) {
            let t = &a.things[r.things[0]];
            if let Some((c, _)) = runs::taken_over(s.model(), "live", t, &As::Object("site".into()), None, &mut excalidraw_rs::model::new_id) {
                let m = tried(s.model(), &c, 9).unwrap();
                let after = against(&m, "live", std::slice::from_ref(&l), &[]);
                assert_eq!(of(&after, &t.key()).object.as_deref(), Some("site"));
            }
        }
    }
}

// --------------------------------------------------------------------------- dashboards

fn tile(id: &str, at: [u32; 4]) -> Tile {
    let own = Source::Own { measure: Measure::Objects, domain: None, environment: None, weeks: None };
    Tile { x: at[0], y: at[1], w: at[2], h: at[3], ..Tile::new(id.into(), own, Show::Number) }
}

fn overlap(l: &[Tile]) -> bool {
    l.iter().enumerate().any(|(i, a)| l[i + 1..].iter().any(|b| a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h))
}

#[test]
fn tiles_never_lie_over_each_other() {
    let mut d = Dice(3);
    for round in 0..3000 {
        let odd = [0, 1, 3, 11, 12, 40, u32::MAX];
        let mut l: Vec<Tile> = (0..d.roll(14)).map(|i| tile(&i.to_string(), [odd[d.roll(7)], odd[d.roll(7)], odd[d.roll(7)], odd[d.roll(7)]])).collect();
        dashboards::arrange(&mut l, None);
        for _ in 0..6 {
            assert!(!overlap(&l) && l.iter().all(|t| t.x + t.w <= COLUMNS && t.w > 0 && t.h > 0), "round {round}: {l:?}");
            let same = { let mut n = l.clone(); dashboards::arrange(&mut n, None); n };
            assert_eq!(same, l, "round {round}: what's in order stays as it is");
            if l.is_empty() {
                break;
            }
            let id = l[d.roll(l.len())].id.clone();
            let by = (d.roll(7) as i32 - 3, d.roll(3) as i32 - 1);
            match d.roll(3) {
                0 => dashboards::nudge(&mut l, &id, by, d.roll(2) == 0),
                1 => dashboards::add(&mut l, tile(&format!("n{round}"), [0, 0, 3, 2])),
                _ => {
                    let i = l.iter().position(|t| t.id == id).unwrap();
                    (l[i].x, l[i].y) = (odd[d.roll(7)], odd[d.roll(7)]);
                    dashboards::arrange(&mut l, Some(&id));
                }
            }
            if l.iter().enumerate().any(|(i, t)| l[i + 1..].iter().any(|o| o.id == t.id)) {
                break;
            }
        }
    }
}

#[test]
fn a_broken_dashboard_of_a_file_is_put_in_order_to_be_shown() {
    let b = |id: &str, tiles: Vec<Tile>| Dashboard { id: id.into(), name: id.into(), tiles, ..Default::default() };
    let fine = b("fine", vec![tile("a", [0, 0, 3, 2]), tile("b", [3, 5, 9, 12])]);
    let far = b("far", vec![tile("a", [u32::MAX, u32::MAX, u32::MAX, u32::MAX]), tile("b", [11, 0, 2, 0]), tile("b", [0, 0, 3, 2]), tile("c", [0, 0, 3, 2])]);
    let many = b("many", (0..5000).map(|i| tile(&i.to_string(), [0, 0, 12, 12])).collect());
    let all: Vec<Dashboard> = [fine.clone(), far, many].into_iter().chain((0..1000).map(|i| b(&i.to_string(), vec![]))).collect();
    let t = std::time::Instant::now();
    let s = dashboards::to_show(&all);
    assert!(t.elapsed().as_secs() < 5);
    assert_eq!(s[0], fine, "one that's in order stays as it is, with its gaps");
    assert_eq!((s.len(), s[1].tiles.len(), s[2].tiles.len()), (dashboards::MOST_BOARDS, 3, dashboards::MOST_TILES));
    assert!(s.iter().all(|d| !overlap(&d.tiles) && d.tiles.iter().all(|t| t.x + t.w <= COLUMNS && t.h > 0)));
}

#[test]
fn a_key_moves_a_tile_past_the_next_one() {
    let mut l = vec![tile("a", [0, 0, 4, 2]), tile("b", [0, 2, 4, 3]), tile("c", [0, 5, 4, 1]), tile("d", [4, 0, 4, 2])];
    let order = |l: &[Tile]| dashboards::in_order(l).into_iter().filter(|i| l[*i].x == 0).map(|i| l[i].id.clone()).collect::<Vec<_>>();
    dashboards::nudge(&mut l, "a", (0, 1), false);
    assert_eq!(order(&l), ["b", "a", "c"]);
    dashboards::nudge(&mut l, "a", (0, 1), false);
    assert_eq!(order(&l), ["b", "c", "a"]);
    dashboards::nudge(&mut l, "a", (0, 1), false);
    assert_eq!(order(&l), ["b", "c", "a"], "it's the last one");
    dashboards::nudge(&mut l, "a", (0, -1), false);
    dashboards::nudge(&mut l, "a", (0, -1), false);
    assert_eq!(order(&l), ["a", "b", "c"]);
    dashboards::nudge(&mut l, "d", (1, 0), false);
    assert_eq!(l.iter().find(|t| t.id == "d").unwrap().x, 5);
    dashboards::nudge(&mut l, "a", (2, 1), true);
    assert_eq!((l[0].w, l[0].h), (6, 3), "and what was beside it makes room");
    assert!(!overlap(&l));
}

fn say(s: &Session, source: Value, tasks: Option<&[talk::Thread]>) -> Said {
    let source: Source = serde_json::from_value(source).unwrap();
    let shared = HashMap::new();
    let f = Facts { model: s.model(), graph: s.graph(), releases: &s.project().releases, looks: &s.project().looks, tasks, shared: &shared, now: 1_790_000_000_000, today: "2026-09-21".into() };
    dashboards::own(&f, &source)
}

#[test]
fn a_landscape_has_numbers_of_its_own() {
    let mut s = shop();
    let own = |m: &str| json!({ "kind": "own", "measure": m });
    assert_eq!(say(&s, own("objects"), None).number, Some(5.0), "where it runs isn't counted");
    assert_eq!(say(&s, own("connections"), None).number, Some(0.0));
    assert_eq!(say(&s, own("broken-rules"), None).why, Some(Why::NoRules));
    assert_eq!(say(&s, own("in-code"), None).why, Some(Why::NoCode));
    assert_eq!(say(&s, own("tasks"), None).why, Some(Why::NoTasks));
    assert_eq!(say(&s, own("tasks"), Some(&[])).number, Some(0.0));
    assert_eq!(say(&s, own("runs"), None).why, Some(Why::NotLooked));
    assert!(matches!(say(&s, own("how-often"), None).why, Some(Why::Releases(_))));
    assert_eq!(say(&s, json!({ "kind": "own", "measure": "objects", "domain": "gone" }), None).why, Some(Why::Gone));
    s.keep_look("Look", look(SEEN)).unwrap();
    let r = say(&s, own("ready"), None);
    // one of two, none of one, and four of four
    assert_eq!((r.number, r.of), (Some(71.0), Some((5, 7))));
    assert_eq!(say(&s, own("runs"), None).number, Some(5.0));
    // one that's fine, and one that isn't
    let t = |look, bad| Tile { look, bad, ..Tile::new("t".into(), serde_json::from_value(own("ready")).unwrap(), Show::Status) };
    assert_eq!(dashboards::tone(&t(Some(90.0), Some(50.0)), &r), Some(Tone::Look));
    assert_eq!(dashboards::tone(&t(Some(90.0), Some(75.0)), &r), Some(Tone::Bad));
    assert_eq!(dashboards::tone(&t(Some(50.0), None), &r), Some(Tone::Fine));
    // how it was comes from the versions that were kept
    s.keep_version("One", "");
    let all = dashboards::from_versions(&s.project().versions, &serde_json::from_value(own("objects")).unwrap(), &HashMap::new());
    assert_eq!(all.iter().map(|p| p.1).collect::<Vec<_>>(), [5.0]);
}

#[test]
fn dashboards_are_in_the_file_and_can_be_taken_back() {
    let mut s = shop();
    let before = s.project().to_file();
    let d = Dashboard { id: "d".into(), name: " Overview\u{202e} ".into(), tiles: vec![tile("a", [0, 0, 20, 2]), tile("b", [0, 0, 3, 2])], ..Default::default() };
    s.put_dashboard("Add", d.clone()).unwrap();
    let kept = s.project().dashboards[0].clone();
    assert_eq!((kept.name.as_str(), kept.tiles[1].y, s.project().schema()), ("Overview", 2, 3));
    s.put_dashboard("Same", kept.clone()).unwrap();
    // a tile of a newer app is kept as it is
    let mut v = serde_json::to_value(&kept).unwrap();
    v["tiles"][0]["source"] = json!({ "kind": "weather", "town": "Somewhere" });
    s.put_dashboard("Newer", serde_json::from_value(v).unwrap()).unwrap();
    let p = Project::parse(&s.project().to_file()).unwrap();
    assert!(matches!(&p.dashboards[0].tiles[0].source, AnySource::Newer(v) if v["town"] == "Somewhere"));
    s.undo();
    s.undo();
    assert_eq!(s.project().to_file(), before);
    for bad in [
        json!({ "kind": "json", "address": "ftp://a", "path": "" }), json!({ "kind": "json", "address": "https://u:p@a/", "path": "" }), json!({ "kind": "json", "address": "https://a/", "path": "a[" }),
        json!({ "kind": "prometheus", "address": "https://a", "query": " " }), json!({ "kind": "own", "measure": "how-often", "weeks": 3 }),
    ] {
        let t = Tile { source: AnySource::Known(serde_json::from_value(bad.clone()).unwrap()), ..tile("a", [0, 0, 3, 2]) };
        assert!(dashboards::tidied(Dashboard { tiles: vec![t], ..d.clone() }).is_err(), "{bad}");
    }
    assert!(dashboards::tidied(Dashboard { tiles: vec![tile("a", [0, 0, 1, 1]), tile("a", [0, 0, 1, 1])], ..d }).is_err());
}

fn outside(source: Value, show: Show, text: &str) -> dashboards::Got {
    dashboards::answer(&Tile::new("t".into(), serde_json::from_value(source).unwrap(), show), text, 1000)
}

#[test]
fn what_other_programs_answer_is_read() {
    let p = || json!({ "kind": "prometheus", "address": "https://p", "query": "up{job=\"a b\"}", "hours": 1 });
    let t = Tile::new("t".into(), serde_json::from_value(p()).unwrap(), Show::Line);
    assert_eq!(dashboards::question(&t, 3_600_000_000).unwrap(), "https://p/api/v1/query_range?query=up%7Bjob%3D%22a%20b%22%7D&start=3596400&end=3600000&step=30");
    let one = r#"{"status":"success","data":{"resultType":"vector","result":[{"metric":{"__name__":"up","job":"web"},"value":[1000,"0.5"]}]}}"#;
    assert_eq!(outside(p(), Show::Number, one).number, Some(0.5));
    assert_eq!(outside(p(), Show::List, one).lines, [("job=web".to_string(), "0.5".to_string())]);
    let many = one.replace("]}}", ",{\"metric\":{},\"value\":[1,\"NaN\"]}]}}");
    assert!(outside(p(), Show::Number, &many).trouble.unwrap().contains("2 series"));
    let over = r#"{"status":"success","data":{"resultType":"matrix","result":[{"metric":{},"values":[[1,"1"],[2,"NaN"],[3,"4"]]}]}}"#;
    assert_eq!(outside(p(), Show::Line, over).past, [(1000, 1.0), (3000, 4.0)], "what's no number is a gap");
    assert!(outside(p(), Show::Number, r#"{"status":"error","error":"parse error"}"#).trouble.unwrap().contains("parse error"));
    assert!(outside(p(), Show::Number, r#"{"status":"success","data":{"resultType":"vector","result":[]}}"#).trouble.is_some(), "nothing isn't nought");
    let j = |path: &str| json!({ "kind": "json", "address": "https://j", "path": path });
    let v = r#"{"a":{"b.c":[{"n":1,"name":"One"},{"n":"2.5","name":"Two","count":7}]},"ok":true,"state":"up","line":[[1700000000,1],[1700000060000,3]]}"#;
    assert_eq!(outside(j(r#"a["b.c"][1].n"#), Show::Number, v).number, Some(2.5));
    assert_eq!(outside(j("ok"), Show::Status, v), dashboards::Got { number: Some(1.0), word: Some("true".into()), time: 1000, ..Default::default() });
    assert_eq!(outside(j("state"), Show::Number, v).word.as_deref(), Some("up"));
    assert_eq!(outside(j(r#"a["b.c"]"#), Show::List, v).lines, [("One".to_string(), String::new()), ("Two".to_string(), "7".to_string())]);
    assert_eq!(outside(j(r#"$.a["b.c"][*].name"#), Show::List, v).lines.len(), 2);
    assert_eq!(outside(j("line"), Show::Line, v).past, [(1_700_000_000_000, 1.0), (1_700_000_060_000, 3.0)]);
    for (path, show) in [("nowhere", Show::Number), ("a", Show::Number), ("line", Show::Number)] {
        assert!(outside(j(path), show, v).trouble.is_some(), "{path}");
    }
    assert!(outside(j("a"), Show::Number, "<html>").trouble.is_some());
    let mut d = Dice(5);
    let parts = ["a", ".", "[", "]", "*", "0", "\"", "'", "$", "é", "9999999999999999999999"];
    for _ in 0..5000 {
        let path: String = (0..d.roll(8)).map(|_| parts[d.roll(parts.len())]).collect();
        outside(j(&path), Show::ALL[d.roll(4)], v);
    }
}
