//! Kinds of connections, decisions on technologies and findings on the server: over the API, for assistants, in public links, and in the app
//! with several people.

#[path = "../../tests/support/mod.rs"]
mod app;
mod desk;
mod support;
use app::Queryable;
use desk::{at_a_computer, is_quiet, open, team, until};
use excalidraw_rs::architecture::radar::{By, Ring};
use excalidraw_rs::architecture::shared::Deed;
use excalidraw_rs::architecture::*;
use excalidraw_rs::architecture_ui::Page;
use serde_json::{Value, json};
use support::company::*;
use support::*;

fn items(v: &Value) -> &Vec<Value> {
    v["items"].as_array().unwrap()
}

/// Three systems of which two need each other, and a store that all of them get at.
fn three(k: &Program, l: &str) {
    for (id, name, kind, parent, external) in [("till", "Till", "system", None, false), ("depot", "Depot", "system", None, false), ("lender", "Lender", "system", None, true), ("db", "Receipts", "store", Some("till"), false)] {
        k.send("POST", &format!("/landscapes/{l}/objects"), Some(json!({ "id": id, "name": name, "kind": kind, "parent": parent, "external": external, "caption": "Is there" }))).ok();
    }
    for (id, from, to, relation) in [("c1", "till", "depot", Some("calls")), ("c2", "depot", "till", None), ("c3", "lender", "db", Some("reads-from"))] {
        k.send("POST", &format!("/landscapes/{l}/connections"), Some(json!({ "id": id, "from": from, "to": to, "relation": relation }))).ok();
    }
}

#[test]
fn programs_say_and_ask_for_kinds_of_connections() {
    let c = company("insights-kinds");
    let (k, l) = (c.ann.program(&c.o, "Sync", "write", &[]), &c.l);
    three(&k, l);
    let at = format!("/landscapes/{l}/connections");
    assert_eq!(k.get(&format!("{at}/c1")).ok()["relation"], "calls");
    assert!(k.get(&format!("{at}/c2")).ok().get("relation").is_none(), "nothing is said for it");
    let n = |q: &str| items(&k.get(&format!("{at}?{q}")).ok()).len();
    assert_eq!((n("relation=calls"), n("relation=reads-from"), n("relation=extends")), (1, 1, 0));
    assert_eq!(k.get(&format!("{at}?relation=likes")).status, 400);
    k.send("PATCH", &format!("{at}/c2"), Some(json!({ "relation": "depends-on" }))).ok();
    assert_eq!(k.get(&format!("{at}/c2")).ok()["relation"], "depends-on");
    k.send("PATCH", &format!("{at}/c2"), Some(json!({ "relation": null }))).ok();
    assert!(k.get(&format!("{at}/c2")).ok().get("relation").is_none());
    assert_eq!(k.send("PATCH", &format!("{at}/c2"), Some(json!({ "relation": "likes" }))).status, 400);
    let csv = k.get(&format!("/landscapes/{l}/connections.csv")).text;
    assert!(csv.lines().next().unwrap().ends_with(",relation") && csv.lines().any(|x| x.contains("c1") && x.ends_with(",calls")), "{csv}");
}

#[test]
fn programs_ask_for_findings() {
    let c = company("insights-findings");
    let (k, reads, l) = (c.ann.program(&c.o, "Sync", "write", &[]), c.ann.program(&c.o, "Pipeline", "read", &[&c.l]), &c.l);
    assert_eq!(items(&reads.get(&format!("/landscapes/{l}/findings")).ok()).iter().filter(|f| f["severity"] == "high").count(), 0);
    three(&k, l);
    let at = format!("/landscapes/{l}/findings");
    let all = |q: &str| -> Vec<(String, String)> { items(&reads.get(&format!("{at}{q}")).ok()).iter().map(|f| (f["rule"].as_str().unwrap().into(), f["severity"].as_str().unwrap().into())).collect() };
    let high = all("?severity=high");
    assert_eq!(high, [("ring".to_string(), "high".to_string()), ("outside-at-data".into(), "high".into())]);
    assert_eq!(all("?rule=ring").len(), 1);
    let v = reads.get(&format!("{at}?rule=ring")).ok();
    let f = &items(&v)[0];
    assert_eq!((f["title"].as_str(), f["objects"].as_array().unwrap().len(), f["connections"].as_array().unwrap().len()), (Some("In a ring: Depot > Till > Depot"), 2, 2), "{f}");
    assert!(f["advice"].as_str().unwrap().len() > 20 && f["left"].is_null());
    // page by page it's the same
    let (mut paged, mut next) = (vec![], String::new());
    loop {
        let v = reads.get(&format!("{at}?limit=1{next}")).ok();
        paged.extend(items(&v).iter().map(|f| f["key"].as_str().unwrap().to_string()));
        let Some(n) = v["next"].as_str() else { break };
        next = format!("&cursor={n}");
    }
    assert_eq!(paged, items(&reads.get(&at).ok()).iter().map(|f| f["key"].as_str().unwrap().to_string()).collect::<Vec<_>>());
    // somebody leaves it as it is, and two people at once say something about two of them
    let (ann, ben) = (c.ann.open(l), c.ben.open(l));
    let landscape = ann.p.model.landscape.id.clone();
    let found = findings::findings(&ann.p.model, &Graph::new(&ann.p.model), None);
    let note = |rule: findings::Rule, why: &str| {
        let f = found.iter().find(|f| f.rule == rule).unwrap();
        let v = json!({ "checks": { "notes": { f.key.clone(): { "left": { "reason": why, "author": "Ann", "time": 5 }, "about": f.about } } } });
        vec![Command::Patch { kind: Kind::Landscape, id: landscape.clone(), fields: v.as_object().unwrap().clone() }]
    };
    ann.does(note(findings::Rule::Ring, "They're one thing")).ok();
    ben.does(note(findings::Rule::OutsideAtData, "Only until spring")).ok();
    assert_eq!(all("?severity=high"), []);
    let v = reads.get(&format!("{at}?severity=high&left=true")).ok();
    assert_eq!(items(&v).iter().map(|f| f["left"]["reason"].as_str().unwrap()).collect::<Vec<_>>(), ["They're one thing", "Only until spring"]);
    // whoever only looks can't
    let cleo = c.cleo.open(l);
    assert_eq!(c.cleo.ask(l, &cleo.request(Deed::Change { draft: None, label: "Leave it".into(), commands: note(findings::Rule::Ring, "x") })).status, 403);
    // with one more connection it's another ring
    k.send("POST", &format!("/landscapes/{l}/connections"), Some(json!({ "id": "c9", "from": "depot", "to": "till", "name": "Asks again" }))).ok();
    assert_eq!(all("?severity=high").len(), 1);
    // in a proposal it's as it would be: without the bank there's nothing of it at the database
    c.ann.open(l).ask(Deed::NewDraft { id: Some("plan".into()), name: "Plan".into(), description: String::new() }).ok();
    let without = vec![Command::Delete { kind: Kind::Connection, id: "c3".into() }];
    c.ann.ask(l, &c.ann.open(l).request(Deed::Change { draft: Some("plan".into()), label: "Leave it out".into(), commands: without })).ok();
    let outside = |q: &str| items(&reads.get(&format!("{at}?rule=outside-at-data&left=true{q}")).ok()).len();
    assert_eq!((outside(""), outside("&draft=plan")), (1, 0));
    // others don't get to see any of it
    assert_eq!(c.dan.program(&c.other, "Theirs", "admin", &[]).get(&at).status, 404);
    assert_eq!((reads.get(&format!("{at}?rule=nothing")).status, reads.get(&format!("{at}?domain=nothing")).status), (400, 404));
    // and in a report, for whoever asks for it
    let job = |v: Value| {
        let j = k.send("POST", &format!("/landscapes/{l}/exports"), Some(v));
        assert!(j.status < 300, "{}", j.text);
        let id = j.json["id"].as_str().unwrap().to_string();
        for _ in 0..500 {
            let a = k.get(&format!("/landscapes/{l}/jobs/{id}"));
            if a.json["state"] == "done" {
                return k.get(&format!("/landscapes/{l}/jobs/{id}/result")).text;
            }
            assert!(a.json["state"] != "failed", "{}", a.text);
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
        panic!("it's never done")
    };
    assert!(!job(json!({ "format": "markdown" })).contains("Findings"));
    assert!(job(json!({ "format": "markdown", "findings": true })).contains("Rings of dependencies"));
    assert_eq!(k.send("POST", &format!("/landscapes/{l}/exports"), Some(json!({ "format": "json", "findings": true }))).status, 400);
}

#[test]
fn an_organization_decides_about_technologies() {
    let c = company("insights-decides");
    let olga = c.s.user("Olga");
    let own = |u: &User| u.get(&c.at("/technologies")).ok()["own"].clone();
    let id = c.ann.send("POST", &c.at("/technologies"), Some(json!({ "name": "Ledger", "description": "Built by us", "area": "data", "ring": "trial", "why": "See how it goes" }))).ok()["id"].as_str().unwrap().to_string();
    let one = c.at(&format!("/technologies/{id}"));
    let t = own(&c.cleo)[0].clone();
    assert_eq!((t["area"].as_str(), t["verdict"]["ring"].as_str(), t["verdict"]["reason"].as_str(), t["verdict"]["author"].as_str()), (Some("data"), Some("trial"), Some("See how it goes"), Some("Ann")));
    assert!(t["verdict"]["time"].as_i64().unwrap() > 0);
    // only admins decide, and only something that there is
    let set = |u: &User, v: Value| u.send("PATCH", &one, Some(v)).status;
    assert_eq!((set(&c.ben, json!({ "ring": "hold" })), set(&c.cleo, json!({ "ring": "hold" })), set(&c.dan, json!({ "ring": "hold" }))), (403, 403, 404));
    assert_eq!((set(&c.ann, json!({ "ring": "love" })), set(&c.ann, json!({ "why": "Because" })), set(&c.ann, json!({ "area": "kitchen" }))), (400, 400, 400));
    // what's proposed for all has none of it, and isn't taken back by it
    assert_eq!(c.ann.send("POST", &format!("{one}/proposal"), Some(json!({ "consent": true }))).status, 204);
    assert_eq!(set(&c.ann, json!({ "ring": "hold", "why": "Too slow" })), 204);
    let p = olga.get("/proposals").ok();
    assert_eq!(p.as_array().unwrap().len(), 1);
    assert!(!p.to_string().contains("Too slow"));
    assert_eq!(olga.send("POST", &format!("/proposals/{}", p[0]["id"].as_str().unwrap()), Some(json!({ "accept": true }))).status, 204);
    let theirs = c.dan.get(&format!("/organizations/{}/technologies", c.other)).ok();
    assert!(theirs["common"][0].get("verdict").is_none() && !theirs.to_string().contains("Too slow"));
    assert_eq!(own(&c.ben)[0]["verdict"]["ring"], "hold");
    assert_eq!(set(&c.ann, json!({ "ring": "", "area": "" })), 204);
    assert!(own(&c.ben)[0].get("verdict").is_none() && own(&c.ben)[0].get("area").is_none());
    // the same with a key
    let k = c.ann.program(&c.o, "Radar", "admin", &[]);
    let v = k.send("PATCH", &c.at(&format!("/technologies/{id}")), Some(json!({ "ring": "adopt", "why": "It works" }))).ok();
    assert_eq!((v["verdict"]["ring"].as_str(), v["verdict"]["author"].as_str(), v["name"].as_str()), (Some("adopt"), Some("Radar"), Some("Ledger")));
    let v = k.send("PATCH", &c.at(&format!("/technologies/{id}")), Some(json!({ "ring": null }))).ok();
    assert!(v.get("verdict").is_none());
    let v = k.send("POST", &format!("/landscapes/{}/technologies", c.l), Some(json!({ "name": "Paper", "area": "infrastructure", "verdict": { "ring": "hold", "reason": "It burns" } }))).ok();
    assert_eq!((v["area"].as_str(), v["verdict"]["ring"].as_str()), (Some("infrastructure"), Some("hold")));
}

/// An admin decides for all from the radar of one landscape, and somebody else sees it there.
#[test]
fn the_radar_of_a_shared_landscape_has_what_the_organization_decided() {
    let t = team("insights-radar");
    let k = t.ann.program(&t.o, "Sync", "write", &[]);
    k.send("POST", &format!("/landscapes/{}/technologies", t.l), Some(json!({ "id": "kt", "name": "Kotlin" }))).ok();
    let mut ann = at_a_computer(&t.s, "Ann", None);
    open(&mut ann, &t.s, &t.l);
    until(&mut ann, "what the organization has", |h| h.state().shared().unwrap().talk.known);
    ann.state_mut().show_on_radar("kt");
    ann.run_steps(4);
    app::push(&mut ann, "For the whole organization");
    app::retype(&mut ann, "Why (for a new decision)", "All of us know it");
    app::push(&mut ann, "Adopt");
    until(&mut ann, "the answer", |h| h.state().shared().unwrap().technologies.iter().any(|t| t.verdict.is_some()));
    let kotlin = |h: &mut app::H| {
        h.state_mut().architecture.radar.by = By::Verdict;
        h.state_mut().radar_blips().iter().find(|b| b.name == "Kotlin").cloned().unwrap()
    };
    let b = kotlin(&mut ann);
    assert_eq!((b.ring, b.shared, b.verdict.unwrap().reason.as_str()), (Some(Ring::Adopt as usize), true, "All of us know it"));
    assert!(desk::model(&ann).technologies["kt"].verdict.is_none(), "it isn't this landscape's");
    app::shot(&mut ann, "728-for-the-whole-organization");
    let mut ben = at_a_computer(&t.s, "Ben", None);
    open(&mut ben, &t.s, &t.l);
    until(&mut ben, "what the organization has", |h| h.state().shared().unwrap().talk.known);
    ben.state_mut().turn_to(Page::Radar);
    let b = kotlin(&mut ben);
    assert_eq!((b.ring, b.verdict.unwrap().author.as_str()), (Some(0), "Ann"));
    ben.state_mut().show_on_radar("kt");
    ben.run_steps(3);
    assert!(ben.query_by_label("For the whole organization").is_none(), "only admins decide for all");
    // for this landscape he can, and that goes before it
    app::push(&mut ben, "Hold");
    until(&mut ben, "that it's sent", is_quiet);
    assert_eq!((kotlin(&mut ben).ring, kotlin(&mut ben).shared), (Some(3), false));
    until(&mut ann, "what Ben did", |h| desk::model(h).technologies["kt"].verdict.is_some());
    assert_eq!(kotlin(&mut ann).ring, Some(3));
}

