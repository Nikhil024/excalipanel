//! Rules, what breaks them, repositories and places for other programs, with the rights of each role (D01, D02).

mod support;
use excalidraw_rs::architecture::*;
use excalipanel_service::shown::Shown;
use excalipanel_service::v1::openapi;
use serde_json::{Value, json};
use support::*;

const EXPLORE: &str = include_str!("../../assets/architecture/templates/explore.excalipanel");

fn items(v: &Value) -> &Vec<Value> {
    v["items"].as_array().unwrap()
}

#[track_caller]
fn fits(v: &Value, schema: &str) {
    let mut s = json!({ "$ref": format!("#/components/schemas/{schema}") });
    s["components"] = openapi()["components"].clone();
    let j = jsonschema::draft202012::new(&s).unwrap();
    let wrong: Vec<String> = j.iter_errors(v).map(|e| format!("{} at {}", e, e.instance_path())).collect();
    assert!(wrong.is_empty(), "{schema}: {wrong:#?}\n{v:#}");
}

#[test]
fn rules_are_made_and_checked_by_programs() {
    let s = Server::start("v1-rules");
    let ann = s.user("Ann");
    let o = ann.organization("Acme");
    let l = ann.publish(&o, &Project::parse(EXPLORE).unwrap());
    let k = ann.program(&o, "Sync", "write", &[]);
    let at = |rest: &str| format!("/landscapes/{l}{rest}");
    let all = k.get(&at("/rules")).ok();
    assert_eq!(items(&all).len(), 6);
    items(&all).iter().for_each(|r| fits(r, "LandscapeRule"));
    assert_eq!(items(&all)[0]["name"], "Whatever runs has an owner", "in their order");
    let found = k.get(&at("/breaches")).ok();
    items(&found).iter().for_each(|b| fits(b, "Breach"));
    assert_eq!(items(&found).len(), 3);
    assert_eq!((items(&found)[0]["severity"].as_str(), items(&k.get(&at("/breaches?left=true")).ok()).len()), (Some("high"), 4));
    assert_eq!(items(&k.get(&at("/breaches?severity=high")).ok()).len(), 2);
    assert_eq!(k.get(&at("/breaches?rule=nothing")).status, 404);
    let sum = k.get(&at("/breaches/summary")).ok();
    fits(&sum, "RulesSummary");
    let states: Vec<&str> = sum["rules"].as_array().unwrap().iter().map(|r| r["state"].as_str().unwrap()).collect();
    assert_eq!(states, ["broken", "broken", "kept", "kept", "no-code", "no-code"], "a server has no files");

    // a new one, changed, with an exception that comes and goes
    let new = json!({ "id": "caption", "name": "Stores have a description", "why": "So that others know what's in there", "severity": "low", "check": { "kind": "has", "of": { "kinds": ["store"] }, "needs": ["description"] } });
    let a = k.send("POST", &at("/rules"), Some(new.clone()));
    assert_eq!(a.status, 201, "{}", a.text);
    assert_eq!(k.send("POST", &at("/rules"), Some(new)).status, 409);
    let of = |n: &str| items(&k.get(&at(&format!("/breaches?rule=caption{n}"))).ok()).len();
    let n = of("");
    assert!(n > 2);
    let first = items(&k.get(&at("/breaches?rule=caption")).ok())[0]["objects"][0]["id"].as_str().unwrap().to_string();
    k.send("PATCH", &at("/rules/caption"), Some(json!({ "except": { first.clone(): { "reason": "Says it all by its name" } } }))).ok();
    assert_eq!((of(""), of("&left=true")), (n - 1, n));
    k.send("PATCH", &at("/rules/caption"), Some(json!({ "except": { first: null }, "severity": "medium" }))).ok();
    assert_eq!(of(""), n);
    let r = k.get(&at("/rules/caption")).ok();
    assert_eq!((r["severity"].as_str(), r["why"].as_str(), r.get("except")), (Some("medium"), Some("So that others know what's in there"), None));
    // what can't be a rule is told, and changes nothing
    for wrong in [json!({ "check": { "kind": "dance" } }), json!({ "check": { "kind": "names", "like": "(" } }), json!({ "name": "" }), json!({ "colour": "red" })] {
        let a = k.send("PATCH", &at("/rules/caption"), Some(wrong.clone()));
        assert!((400..500).contains(&a.status), "{wrong} {} {}", a.status, a.text);
    }
    assert_eq!(k.get(&at("/rules/caption")).ok(), r);
    assert_eq!(k.send("DELETE", &at("/rules/caption"), None).status, 204);
    assert_eq!(k.get(&at("/rules/caption")).status, 404);
}

/// What the organization decided on its radar counts where a landscape decided nothing itself.
#[test]
fn an_organization_decides_for_all() {
    let s = Server::start("v1-rules-shared");
    let ann = s.user("Ann");
    let o = ann.organization("Acme");
    let l = ann.landscape(&o);
    let k = ann.program(&o, "Admin", "admin", &[]);
    let at = |rest: &str| format!("/landscapes/{l}{rest}");
    k.send("POST", &at("/technologies"), Some(json!({ "id": "cobol", "name": "COBOL" }))).ok();
    k.send("POST", &at("/objects"), Some(json!({ "id": "books", "name": "Books", "kind": "system", "technologies": ["cobol"] }))).ok();
    k.send("POST", &at("/rules"), Some(json!({ "id": "hold", "name": "Nothing on hold", "severity": "high", "check": { "kind": "made-with", "rings": ["hold"] } }))).ok();
    assert_eq!(items(&k.get(&at("/breaches?rule=hold")).ok()).len(), 0);
    let a = k.send("POST", &format!("/organizations/{o}/technologies"), Some(json!({ "name": "Cobol", "ring": "hold", "why": "Nobody learns it" })));
    assert_eq!(a.status, 201, "{}", a.text);
    let b = k.get(&at("/breaches?rule=hold")).ok();
    assert_eq!(items(&b).len(), 1, "{b}");
}

#[test]
fn places_name_repositories() {
    let s = Server::start("v1-places");
    let ann = s.user("Ann");
    let o = ann.organization("Acme");
    let l = ann.landscape(&o);
    let k = ann.program(&o, "Sync", "write", &[]);
    let at = |rest: &str| format!("/landscapes/{l}{rest}");
    let r = k.send("PUT", &at("/repositories/shop"), Some(json!({ "name": "shop", "url": "https://github.com/example/shop" }))).ok();
    fits(&r, "LandscapeRepository");
    assert_eq!(k.send("PUT", &at("/repositories/other"), Some(json!({ "name": "Shop" }))).status, 409);
    assert!((400..500).contains(&k.send("PUT", &at("/repositories/other"), Some(json!({ "name": "Other", "url": "javascript:alert(1)" }))).status));
    let made = k.send("POST", &at("/objects"), Some(json!({ "id": "pay", "name": "Pay", "kind": "system", "places": [{ "repository": "shop", "path": "services/pay", "line": 3 }] })));
    assert_eq!(made.status, 201, "{}", made.text);
    fits(&made.json, "Object");
    assert_eq!(k.get(&at("/objects/pay")).ok()["places"][0]["path"], "services/pay");
    k.send("PATCH", &at("/objects/pay"), Some(json!({ "places": [{ "repository": "shop", "path": "pay" }] }))).ok();
    assert_eq!(k.get(&at("/objects/pay")).ok()["places"][0]["path"], "pay");
    assert_eq!(items(&k.get(&at("/repositories")).ok()).len(), 1);
    // it goes with all that says it's in there
    assert_eq!(k.send("DELETE", &at("/repositories/shop"), None).status, 204);
    assert!(k.get(&at("/objects/pay")).ok().get("places").is_none_or(|p| p.as_array().is_some_and(|p| p.is_empty())));
}

#[test]
fn only_who_may_sees_and_changes_them() {
    let s = Server::start("v1-rules-rights");
    let (ann, bob) = (s.user("Ann"), s.user("Bob"));
    let (o, p) = (ann.organization("Acme"), bob.organization("Other"));
    let l = ann.publish(&o, &Project::parse(EXPLORE).unwrap());
    let mine = bob.landscape(&p);
    let (reads, writes) = (ann.program(&o, "Reads", "read", &[&l]), ann.program(&o, "Writes", "write", &[&l]));
    let (elsewhere, others) = (ann.program(&o, "Second", "admin", &[&ann.landscape(&o)]), bob.program(&p, "Bob's", "admin", &[]));
    let at = |rest: &str| format!("/landscapes/{l}{rest}");
    let new = json!({ "name": "New", "severity": "low", "check": { "kind": "has", "needs": ["owner"] } });
    let rule = items(&reads.get(&at("/rules")).ok())[0]["id"].as_str().unwrap().to_string();
    let repository = items(&reads.get(&at("/repositories")).ok())[0]["id"].as_str().unwrap().to_string();
    let changes = [
        ("POST", "/rules".to_string(), Some(new.clone())), ("PATCH", format!("/rules/{rule}"), Some(json!({ "off": true }))), ("DELETE", format!("/rules/{rule}"), None),
        ("PUT", "/repositories/more".into(), Some(json!({ "name": "More" }))), ("DELETE", format!("/repositories/{repository}"), None),
    ];
    let before = s.s.store.seq(&l).unwrap();
    for (m, path, body) in &changes {
        assert_eq!(reads.send(m, &at(path), body.clone()).status, 403, "{m} {path}");
        for k in [&elsewhere, &others] {
            assert_eq!(k.send(m, &at(path), body.clone()).status, 404, "{m} {path}: they don't even know that it's there");
        }
    }
    for k in [&elsewhere, &others] {
        for path in ["/rules", "/breaches", "/breaches/summary", "/repositories", &format!("/rules/{rule}")] {
            let a = k.get(&at(path));
            assert_eq!(a.status, 404, "{path}");
            assert!(!a.text.contains("example/shop") && !a.text.contains("owner"), "{}", a.text);
        }
    }
    // another landscape doesn't lead there either
    assert_eq!(others.get(&format!("/landscapes/{mine}/rules/{rule}")).status, 404);
    assert_eq!(s.s.store.seq(&l).unwrap(), before);
    for (m, path, body) in &changes {
        let a = writes.send(m, &at(path), body.clone());
        assert!(a.status < 300, "{m} {path} {}", a.text);
    }
}

/// What others get by a link has no repositories, places or rules in it.
#[test]
fn links_tell_nothing_of_the_code() {
    let m = Project::parse(EXPLORE).unwrap().model;
    assert!(serde_json::to_string(&m).unwrap().contains("example/warehouse"));
    let x = Shown::new(&m, &Scope::Landscape, false, None, false, "salt").unwrap();
    for no in ["example/warehouse", "example/shop", "cmd/intake", "orders/src/payment", "Pages only use services", "load-test"] {
        assert!(!x.json.contains(no), "{no}");
    }
}

/// D03: a ZIP goes in, what's gone is taken out only if that's asked for, and it comes out again by hand.
#[test]
fn models_by_hand_go_in_and_out() {
    let s = Server::with(folder("v1-by-hand"), |c| c.limits = excalipanel_service::keys::Limits::parse("import=100").unwrap());
    let ann = s.user("Ann");
    let o = ann.organization("Acme");
    let l = ann.publish(&o, &Project::empty("Shop", "Main"));
    let k = ann.program(&o, "Build", "admin", &[&l]);
    let zip = |files: &[(&str, &str)]| excalidraw_rs::folder::zipped(&files.iter().map(|(n, t)| (n.to_string(), t.as_bytes().to_vec())).collect::<Vec<_>>()).unwrap();
    let auth = format!("Bearer {}", k.key);
    let send = |path: &str, body: &[u8]| http("POST", &format!("{}/api/v1/landscapes/{l}{path}", s.address), &[("authorization", &auth), ("idempotency-key", &format!("k{}", excalidraw_rs::model::new_id()))], Some(("text/plain", body)));
    let done = |a: Answer| {
        let mut j = a.json;
        for _ in 0..3000 {
            if j["state"] != "waiting" && j["state"] != "running" {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            j = k.get(&format!("/landscapes/{l}/jobs/{}", j["id"].as_str().unwrap())).ok();
        }
        j
    };
    let both = zip(&[("excalipanel.yaml", "excalipanel: 1\ninclude: apps.yaml\n"), ("apps.yaml", "systems:\n  Shop:\n    apps: [Web, API]\n")]);
    let found = send("/imports/check", &both).ok();
    assert_eq!((found["fine"].as_bool(), found["counts"]["new"].as_u64()), (Some(true), Some(3)), "{found}");
    assert_eq!(done(send("/imports", &both))["state"], "done");
    let fewer = "excalipanel: 1\nsystems:\n  Shop:\n    apps: [Web]\n";
    assert_eq!(send("/imports/check", fewer.as_bytes()).ok()["nothing"], true, "it stays, unless somebody says so");
    assert_eq!(send("/imports/check?rest=remove", fewer.as_bytes()).ok()["counts"]["gone"], 1);
    assert_eq!(done(send("/imports?rest=remove", fewer.as_bytes()))["state"], "done");
    let bad = zip(&[("excalipanel.yaml", "excalipanel: 1\ninclude: apps.yaml\n"), ("apps.yaml", "systems:\n  Shop:\n    uses: [Nowhere]\n")]);
    let found = send("/imports/check", &bad).ok();
    assert_eq!((found["fine"].as_bool(), found["issues"][0]["file"].as_str(), found["issues"][0]["line"].as_u64()), (Some(false), Some("apps.yaml"), Some(3)), "{found}");
    for (what, begins) in [("by-hand", "excalipanel: 1"), ("structurizr", "workspace ")] {
        let j = done(k.send("POST", &format!("/landscapes/{l}/exports"), Some(json!({ "format": what }))));
        assert_eq!(j["state"], "done", "{j}");
        let t = k.get(&format!("/landscapes/{l}/jobs/{}/result", j["id"].as_str().unwrap()));
        assert!(t.text.starts_with(begins) && t.text.contains("Web") && !t.text.contains("API"), "{}", t.text);
    }
    // the schema is for everybody, as the other one is
    let a = http("GET", &format!("{}/schemas/by-hand.json", s.address), &[], None);
    assert!(a.status == 200 && a.json["$id"] == "urn:excalipanel:by-hand:1", "{}", a.status);
}
