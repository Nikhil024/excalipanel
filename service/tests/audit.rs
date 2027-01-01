//! The log for admins (E03), and sending it on (E10): what's in it, who sees it, what's never in it, and that nothing gets lost on the way.

mod support;
use excalidraw_rs::architecture::shared::{Deed, Request};
use excalidraw_rs::architecture::*;
use excalidraw_rs::model::new_id;
use excalipanel_service::audit::{Rule, rule};
use excalipanel_service::stream;
use serde_json::{Value, json};
use std::sync::Arc;
use support::company::{Company, company, company_with};
use support::receiver::*;
use support::*;

fn log(c: &Company, q: &str) -> Vec<Value> {
    c.ann.get(&c.at(&format!("/audit{q}"))).ok()["entries"].as_array().unwrap().clone()
}

/// Like `Ann landscape.opened done`, the oldest first.
fn short(l: &[Value]) -> Vec<String> {
    l.iter().rev().map(|e| format!("{} {} {}", e["actor"]["name"].as_str().unwrap(), e["action"].as_str().unwrap(), e["outcome"].as_str().unwrap())).collect()
}

fn rename(u: &User, l: &str, to: &str) {
    let c = u.open(l);
    let shop = c.p.model.objects.values().find(|o| o.kind == ObjectKind::System).unwrap().id.clone();
    let deed = Deed::Change { draft: None, label: "Rename".into(), commands: vec![Command::Patch { kind: Kind::Object, id: shop, fields: json!({ "name": to }).as_object().unwrap().clone() }] };
    u.ask(l, &Request { id: new_id(), base: c.seq, deed }).ok();
}

fn csv(text: &str) -> Vec<Vec<String>> {
    let (mut rows, mut row, mut cell, mut quoted) = (vec![], vec![], String::new(), false);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => cell.extend(chars.next()),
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
    rows
}

/// Somebody signs in, looks, changes something and leaves: that's what the log says, in this order, and nothing else.
#[test]
fn the_log_says_what_somebody_did() {
    let c = company("audit-told");
    let before = c.ann.get(&c.at("/audit")).ok()["entries"][0]["number"].as_i64().unwrap();
    let new = |c: &Company| log(c, "").into_iter().filter(|e| e["number"].as_i64().unwrap() > before && e["action"] != "audit.read").collect::<Vec<_>>();
    // a real sign-in with a browser
    c.s.join(&c.o, &c.s.browser_user("Gina"), "editor", "edit");
    let (_, cookies) = c.s.browser(person("Gina"), "/sign-in");
    let gina = User { id: String::new(), token: cookies.iter().find(|k| k.0 == "excalipanel-session").unwrap().1.clone(), address: c.s.address.clone() };
    for _ in 0..3 {
        gina.open(&c.l);
    }
    rename(&gina, &c.l, "Counter");
    rename(&gina, &c.l, "Till");
    let export = gina.get(&format!("/landscapes/{}/file", c.l));
    assert_eq!(export.status, 200);
    assert_eq!(gina.send("PATCH", &c.at(&format!("/members/{}", c.cleo.id)), Some(json!({ "role": "admin" }))).status, 403);
    assert_eq!(gina.send("POST", "/sign-out", Some(json!({}))).status, 204);
    let l = new(&c);
    assert_eq!(short(&l), [
        "Gina session.started done", "Gina landscape.opened done", "Gina landscape.changed done", "Gina landscape.changed done", "Gina landscape.exported done", "Gina member.changed denied", "Gina session.ended done",
    ]);
    let at = |i: usize| &l[l.len() - 1 - i];
    // with when, from where, what exactly and in which state it was after it
    let seq = c.ann.open(&c.l).seq;
    assert_eq!((&at(2)["details"]["revision"], &at(3)["details"]["revision"], &at(3)["details"]["changed"]["object"]), (&json!(seq - 1), &json!(seq), &json!(1)));
    assert_eq!((at(1)["landscape"]["id"].as_str(), at(1)["time"].as_str(), at(1)["actor"]["by"].as_str()), (Some(c.l.as_str()), Some("2027-01-01T12:00:00.000Z"), Some("app")));
    assert_eq!((at(0)["actor"]["email"].as_str(), at(0)["details"]["with"].as_str()), (Some("gina@example.com"), Some("password-provider")));
    assert_eq!((at(5)["target"]["name"].as_str(), at(5)["details"]["role"].as_str(), at(5)["details"]["was"]["role"].as_str()), (Some("Cleo"), Some("admin"), Some("viewer")));
    // each change of the landscape is there once, with its number
    let all: i64 = c.s.s.store.db().query_row("SELECT count(*) FROM changes WHERE landscape = ?", [&c.l], |r| r.get(0)).unwrap();
    assert_eq!(log(&c, "?action=landscape.changed").len() as i64, all);
    // numbers have no holes
    let numbers: Vec<i64> = log(&c, "").iter().rev().map(|e| e["number"].as_i64().unwrap()).collect();
    assert!(numbers.windows(2).all(|w| w[1] == w[0] + 1), "{numbers:?}");
    // looking again after a while is noted again
    c.ben.open(&c.l);
    c.s.pass(11 * 60_000);
    c.ben.open(&c.l);
    assert_eq!(log(&c, &format!("?action=landscape.opened&actor={}", c.ben.id)).len(), 2);
}

/// Roles, keys, links, webhooks, imports by programs and what assistants do: each is in there with whoever did it.
#[test]
fn all_kinds_of_things_are_noted() {
    let c = company("audit-kinds");
    let ann = &c.ann;
    ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "links": true, "assistants": "write" } }))).ok();
    ann.send("PATCH", &c.at(&format!("/members/{}", c.ben.id)), Some(json!({ "role": "viewer" })));
    ann.send("DELETE", &c.at(&format!("/members/{}", c.cleo.id)), None);
    let p = ann.program(&c.o, "Nightly", "admin", &[]);
    let link = ann.send("POST", &format!("/landscapes/{}/links", c.l), Some(json!({ "name": "For Bob", "what": { "kind": "landscape" }, "password": "correct horse" }))).ok();
    let token = link["address"].as_str().unwrap().rsplit('/').next().unwrap().to_string();
    let at = format!("{}/view/{token}", c.s.address);
    http("POST", &format!("{at}/password"), &[], Some(("application/json", br#"{"password":"wrong"}"#)));
    let session = http("POST", &format!("{at}/password"), &[], Some(("application/json", br#"{"password":"correct horse"}"#))).ok()["session"].as_str().unwrap().to_string();
    assert_eq!(http("GET", &format!("{at}/model"), &[("x-excalipanel-link", &session)], None).status, 200);
    let o = p.send("POST", &format!("/landscapes/{}/objects", c.l), Some(json!({ "name": "Billing", "kind": "system" }))).ok();
    assert!(o["id"].is_string());
    assert_eq!(p.get(&format!("/landscapes/{}/objects", c.l)).status, 200);
    assert_eq!(p.get(&format!("/landscapes/{}/objects.csv", c.l)).status, 200);
    let l = log(&c, "");
    for (who, action, outcome) in [
        ("Ann", "organization.changed", "done"), ("Ann", "member.changed", "done"), ("Ann", "member.removed", "done"), ("Ann", "key.created", "done"), ("Ann", "link.created", "done"),
        ("Somebody with a link", "link.unlocked", "denied"), ("Somebody with a link", "link.opened", "done"), ("Nightly (program)", "landscape.changed", "done"), ("Nightly (program)", "landscape.read", "done"),
        ("Nightly (program)", "landscape.exported", "done"),
    ] {
        let name = who.trim_end_matches(" (program)");
        assert!(l.iter().any(|e| e["actor"]["name"] == name && e["action"] == action && e["outcome"] == outcome), "{who} {action} {outcome}: {:#?}", short(&l));
    }
    let of = |a: &str| l.iter().find(|e| e["action"] == a).unwrap();
    assert_eq!((&of("member.changed")["details"], &of("member.removed")["target"]["name"]), (&json!({ "role": "viewer", "was": { "role": "editor", "everywhere": "edit" } }), &json!("Cleo")));
    assert_eq!((&of("link.created")["details"]["password"], &of("link.opened")["target"]["name"]), (&json!(true), &json!("For Bob")));
    assert_eq!((of("landscape.read")["actor"]["kind"].as_str(), of("landscape.read")["actor"]["by"].as_str()), (Some("program"), Some("api")));
}

/// Only admins of the organization see it, and no key does. Nobody sees what's done elsewhere, or who a stranger is.
#[test]
fn others_dont_see_it() {
    let c = company("audit-apart");
    for p in ["/audit", "/audit.csv", "/audit/stream"] {
        assert_eq!(c.each("GET", &c.at(p), None), [200, 403, 403, 404], "{p}");
    }
    let l = c.dan.landscape(&c.other);
    c.dan.open(&l);
    assert_eq!(c.dan.get(&format!("/landscapes/{}/project", c.l)).status, 404);
    assert_eq!(c.eve.get(&c.at("/people")).status, 404);
    let text = json!(log(&c, "")).to_string();
    assert!(!text.contains(&c.other) && !text.contains(&l) && !text.contains("Dan") && !text.contains("eve@"), "{text}");
    let strange: Vec<Value> = log(&c, "?actor=outsider");
    assert_eq!(short(&strange)[2..], ["Somebody who isn't a member landscape.opened denied", "Somebody who isn't a member people.read denied"]);
    // Ben tried, and that's in there too
    assert!(log(&c, &format!("?actor={}&outcome=denied", c.ben.id)).iter().any(|e| e["action"] == "audit.read"));
    // the key of an admin isn't one
    let p = c.ann.program(&c.o, "Nosy", "admin", &[]);
    let auth = format!("Bearer {}", p.key);
    assert_eq!(http("GET", &format!("{}/api{}", c.s.address, c.at("/audit")), &[("authorization", &auth)], None).status, 401);
}

/// What lets somebody in is nowhere in it: not in what's shown, not in the table, and not in the database.
#[test]
fn secrets_are_never_in_it() {
    let c = company_with("audit-secrets", |c| sending(c, &["https://hooks.example.com"], &Arc::new({
        let b = Book::default();
        b.says("hooks.example.com", &[&["127.0.0.1"]]);
        b
    })));
    let l = format!("/landscapes/{}/links", c.l);
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "links": true, "integrations": true } }))).ok();
    let password = "hunter2-hunter2";
    let link = c.ann.send("POST", &l, Some(json!({ "name": "=HYPERLINK(\"http://evil.example\")", "what": { "kind": "landscape" }, "password": password }))).ok();
    let id = link["link"]["id"].as_str().unwrap();
    c.ann.send("PATCH", &format!("{l}/{id}"), Some(json!({ "password": "another-password" }))).ok();
    let key = c.ann.send("POST", &c.at("/keys"), Some(json!({ "name": "password=abcdef123456", "level": "read" }))).ok();
    let hook = c.ann.send("POST", &c.at("/webhooks"), Some(json!({ "name": "Chat", "url": "https://hooks.example.com/services/T000/B000/very-secret-path", "events": ["object"] }))).ok();
    let new = c.ann.send("POST", &c.at(&format!("/keys/{}/rotate", key["id"].as_str().unwrap())), Some(json!({ "hours": 1 }))).ok();
    let stream = c.ann.send("PUT", &c.at("/audit/stream"), Some(json!({ "url": "https://hooks.example.com/siem/token-in-path" }))).ok();
    c.invite(&c.ann, json!({ "emails": ["hal@example.com"], "role": "viewer", "everywhere": "view", "grants": {} })).ok();
    let table = c.ann.get(&c.at("/audit.csv"));
    assert!(log(&c, "?action=webhook.created").iter().any(|e| e["target"]["name"] == "Chat"));
    assert_eq!((table.status, table.header("content-type"), table.header("content-disposition").unwrap().contains("audit-log-2027-01-01.csv")), (200, Some("text/csv; charset=utf-8"), true));
    let kept: String = c.s.s.store.db().query_row("SELECT group_concat(name || COALESCE(target_name, '') || details || action) FROM audit", [], |r| r.get(0)).unwrap();
    let shown = json!(log(&c, "")).to_string();
    let token = |v: &Value, k: &str| v[k].as_str().unwrap().to_string();
    let address = token(&link, "address").rsplit('/').next().unwrap().to_string();
    for secret in [password, "another-password", "abcdef123456", "very-secret-path", "token-in-path", &token(&key, "key"), &token(&new, "key"), &token(&hook, "secret"), &token(&stream, "secret"), &address, &c.ann.token] {
        for (what, text) in [("the table", &table.text), ("the database", &kept), ("the page", &shown)] {
            assert!(!text.contains(secret), "{secret} is in {what}");
        }
    }
    // it's a table that others can read, and nothing in it is a formula
    let rows = csv(&table.text);
    assert_eq!((rows[0].len(), rows[0][0].as_str(), rows[0][9].as_str()), (17, "number", "action"));
    assert!(rows.iter().all(|r| r.len() == 17) && rows.iter().flatten().all(|c| !c.starts_with(['=', '+', '@'])));
    let made = rows.iter().find(|r| r[9] == "link.created").unwrap();
    assert_eq!((made[13].as_str(), made[3].as_str(), made[5].as_str()), ("'=HYPERLINK(\"http://evil.example\")", "Ann", "ann@example.com"));
    assert!(rows.iter().any(|r| r[9] == "webhook.created" && r[16].contains("https://hooks.example.com")));
    // and it has all of what's shown, besides that it was asked for
    assert_eq!(rows.len() - 1, log(&c, "").len() - 1);
}

/// It's found by what, who, where, when and how it went, goes on for as long as it's long, and is kept for as long as the organization wants.
#[test]
fn it_can_be_searched_and_is_forgotten_in_time() {
    let c = company("audit-kept");
    for i in 0..60 {
        rename(&c.ben, &c.l, &format!("Name {i}"));
    }
    let v = c.ann.get(&c.at("/audit?action=landscape")).ok();
    assert_eq!((v["entries"].as_array().unwrap().len(), v["days"].as_i64()), (50, Some(90)));
    assert!(v["actors"].as_array().unwrap().iter().any(|a| a["name"] == "Ben") && v["actions"].as_array().unwrap().contains(&json!("landscape.changed")));
    let rest = c.ann.get(&c.at(&format!("/audit?action=landscape&before={}", v["next"]))).ok();
    assert!(rest["entries"][0]["number"].as_i64() < v["next"].as_i64() && rest["next"].is_null());
    assert_eq!(log(&c, &format!("?actor={}&action=landscape.changed", c.ann.id)).len(), 0);
    assert!(log(&c, &format!("?landscape={}&actor={}", c.l, c.ben.id)).len() == 50 && log(&c, "?landscape=another").is_empty());
    assert!(log(&c, &format!("?since={}", START + 1)).is_empty() && log(&c, &format!("?until={START}")).is_empty() && log(&c, "?outcome=failed").is_empty());
    // nothing that's in there can be changed, also not by mistake
    assert!(c.s.s.store.db().execute("UPDATE audit SET name = 'Somebody else'", []).is_err());
    // not too short, so that nobody gets rid of what they did
    let keep = |d: i64| c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "auditDays": d } })));
    assert_eq!((keep(7).status, keep(100_000).status, keep(30).status), (400, 400, 200));
    c.s.pass(29 * DAY);
    assert_eq!(c.s.s.forget_audit().unwrap(), 0);
    c.s.pass(2 * DAY);
    assert!(c.s.s.forget_audit().unwrap() > 60);
    let ann = c.s.user("Ann");
    let left = ann.get(&c.at("/audit")).ok()["entries"].clone();
    assert_eq!(left.as_array().unwrap().len(), 1, "only that she signed in just now: {left}");
    assert!(left[0]["number"].as_i64().unwrap() > 60, "it goes on counting");
}

/// All that can be asked for is thought of: what changes something and nobody named is found here.
#[test]
fn nothing_that_can_be_asked_for_is_forgotten() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut seen = 0;
    let method = |m: &str| axum::http::Method::from_bytes(m.to_uppercase().as_bytes()).unwrap();
    for f in std::fs::read_dir(&dir).unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == "rs")) {
        let text = std::fs::read_to_string(&f).unwrap();
        for r in text.split(".route(\"").skip(1) {
            let path = r.split('"').next().unwrap();
            let line = r.lines().next().unwrap();
            for m in ["get", "post", "put", "patch", "delete"].iter().filter(|m| line.contains(&format!("{m}("))) {
                seen += 1;
                // these say about themselves whether they're below /api
                let whole = if ["/view", "/embed", "/viewer", "/health", "/sign-in", "/saml", "/oauth", "/.well-known", "/mcp", "/admin", "/v1", "/incoming", "/digest"].iter().any(|p| path.starts_with(p)) { path.to_string() } else { format!("/api{path}") };
                assert_ne!(rule(&method(m), &whole), Rule::Do("other"), "{m} {path} in {}", f.display());
            }
        }
    }
    let doc = excalipanel_service::v1::openapi();
    for (path, l) in doc["paths"].as_object().unwrap() {
        for m in l.as_object().unwrap().keys().filter(|m| ["get", "post", "put", "patch", "delete"].contains(&m.as_str())) {
            seen += 1;
            let r = rule(&method(m), &format!("/api/v1{path}"));
            assert_ne!(r, Rule::Do("other"), "{m} {path}");
            // that an agent is still at it only moves a time, every few minutes
            assert!(m == "get" || r != Rule::Skip || path.contains("/jobs") || path.ends_with("/work-sessions/{session}/beat"), "{m} {path} isn't noted");
        }
    }
    assert!(seen > 230, "{seen}");
}

fn sending_company(name: &str, r: &Receiver) -> Company {
    let origin = r.origin.clone();
    company_with(name, move |c| sending(c, &[&origin], &Arc::default()))
}

fn send(c: &Company) -> usize {
    runtime().block_on(stream::send(c.s.s.clone(), false)).unwrap()
}

fn numbers(l: &[Got]) -> Vec<i64> {
    l.iter().flat_map(|g| g.json["entries"].as_array().unwrap()).map(|e| e["number"].as_i64().unwrap()).collect()
}

/// E10: signing in, looking and changing arrive in order, signed. While the other side is away nothing is lost, also not if the server ends.
#[test]
fn the_log_gets_to_where_its_collected() {
    let r = Receiver::start();
    let mut c = sending_company("stream", &r);
    let at = c.at("/audit/stream");
    assert_eq!(c.each("PUT", &at, Some(json!({ "url": r.at("/siem") }))), [200, 403, 403, 404]);
    c.ann.send("DELETE", &at, None);
    assert_eq!(c.ann.send("PUT", &at, Some(json!({ "url": "https://127.0.0.1/siem" }))).status, 400, "only what's outside");
    let secret = c.ann.send("PUT", &at, Some(json!({ "url": r.at("/siem") }))).ok()["secret"].as_str().unwrap().to_string();
    // to see whether it gets there
    assert_eq!(c.ann.send("POST", &format!("{at}/test"), Some(json!({}))).ok()["arrived"], true);
    let t = r.take();
    assert!(t[0].json["type"] == "audit.test" && t[0].is_signed_with(&secret) && t[0].json["entries"] == json!([]));
    send(&c);
    r.take();
    // a session
    let ben = c.s.user("Ben");
    ben.open(&c.l);
    rename(&ben, &c.l, "Till");
    send(&c);
    let l = r.take();
    let told: Vec<(String, String)> = l.iter().flat_map(|g| g.json["entries"].as_array().unwrap().clone()).filter(|e| e["actor"]["name"] == "Ben").map(|e| (e["action"].as_str().unwrap().into(), e["actor"]["id"].as_str().unwrap().into())).collect();
    assert_eq!(told, ["session.started", "landscape.opened", "landscape.changed"].map(|a| (a.to_string(), c.ben.id.clone())));
    assert!(l.iter().all(|g| g.is_signed_with(&secret) && g.path == "/siem" && g.json["organization"] == c.o.as_str()));
    // what's told is what's in the log
    let of_log: Vec<Value> = log(&c, "").into_iter().rev().collect();
    let sent = &l.last().unwrap().json["entries"];
    assert!(sent.as_array().unwrap().iter().all(|e| of_log.contains(e)));

    // it fails for a while, and the server ends in between
    let last = numbers(&l).pop().unwrap();
    r.answers(&[500, 503, 500]);
    rename(&ben, &c.l, "One");
    send(&c);
    let v = c.ann.get(&at).ok()["stream"].clone();
    assert_eq!((v["why"].as_str(), v["status"].as_i64(), v["at"].as_i64(), v["failing"].is_i64()), (Some("answered"), Some(500), Some(last), true));
    assert_eq!(send(&c), 0, "it waits first");
    rename(&ben, &c.l, "Two");
    c.s.pass(10_000);
    assert_eq!(send(&c), 1);
    // it was sent, but the server ended before it could note that
    c.s.pass(60_000);
    c.s.s.store.db().execute("UPDATE audit_streams SET taken = ?", [c.s.s.now()]).unwrap();
    let data = c.s.data.clone();
    c.s.go_on_with(data);
    assert_eq!(send(&c), 0, "somebody could still be at it");
    rename(&ben, &c.l, "Three");
    c.s.pass(61_000);
    send(&c);
    c.s.pass(5 * 60_000);
    send(&c);
    let l = r.take();
    let arrived = l.last().unwrap();
    assert_eq!(l.iter().filter(|g| g.id == l[0].id).count(), l.iter().filter(|g| g.json["entries"] == l[0].json["entries"]).count(), "the same again has the same id");
    let got = numbers(std::slice::from_ref(arrived));
    assert_eq!(got[0], last + 1);
    assert!(got.windows(2).all(|w| w[1] == w[0] + 1), "{got:?}");
    let names: Vec<i64> = arrived.json["entries"].as_array().unwrap().iter().filter(|e| e["action"] == "landscape.changed").map(|e| e["details"]["revision"].as_i64().unwrap()).collect();
    assert_eq!(names.len(), 3);
    let v = c.ann.get(&at).ok()["stream"].clone();
    assert_eq!((&v["failing"], &v["lost"]), (&Value::Null, &json!(0)));
}

/// E10: each organization's goes to its own place. The secret can be changed without a gap, some of it can be left out, and it's told if it's stuck.
#[test]
fn streams_are_apart_and_looked_after() {
    let (r, q) = (Receiver::start(), Receiver::start());
    let (a, b) = (r.origin.clone(), q.origin.clone());
    let c = company_with("stream-apart", move |c| sending(c, &[&a, &b], &Arc::default()));
    let at = c.at("/audit/stream");
    let there = format!("/organizations/{}/audit/stream", c.other);
    let secret = c.ann.send("PUT", &at, Some(json!({ "url": r.at("/acme"), "actions": ["session", "landscape.changed"] }))).ok()["secret"].as_str().unwrap().to_string();
    let theirs = c.dan.send("PUT", &there, Some(json!({ "url": q.at("/other"), "all": true }))).ok()["secret"].as_str().unwrap().to_string();
    let l = c.dan.landscape(&c.other);
    rename(&c.dan, &l, "Theirs");
    c.ben.open(&c.l);
    rename(&c.ben, &c.l, "Ours");
    send(&c);
    let (ours, other) = (r.take(), q.take());
    assert!(ours.iter().all(|g| g.is_signed_with(&secret) && !g.is_signed_with(&theirs) && !g.body.contains(&c.other) && !g.body.contains("Dan")));
    assert!(other.iter().all(|g| g.is_signed_with(&theirs) && !g.body.contains(&c.o) && !g.body.contains("Ben")));
    assert_eq!(numbers(&other)[0], 1, "with what was there before");
    let kinds: Vec<Value> = ours.iter().flat_map(|g| g.json["entries"].as_array().unwrap().iter().map(|e| e["action"].clone()).collect::<Vec<_>>()).collect();
    assert_eq!(kinds, ["landscape.changed"], "what isn't wanted is left out");
    assert_eq!(c.ann.get(&at).ok()["stream"]["waiting"], 0);
    // both secrets count for a while
    let new = c.ann.send("POST", &format!("{at}/secret"), Some(json!({ "hours": 1 }))).ok()["secret"].as_str().unwrap().to_string();
    rename(&c.ben, &c.l, "Again");
    send(&c);
    let g = r.take();
    assert!(g[0].is_signed_with(&new) && g[0].is_signed_with(&secret));
    c.s.pass(61 * 60_000);
    rename(&c.ben, &c.l, "And again");
    send(&c);
    let g = r.take();
    assert!(g[0].is_signed_with(&new) && !g[0].is_signed_with(&secret));
    // at the same server it goes on with the same secret. Another one gets another
    assert_eq!(c.ann.send("PUT", &at, Some(json!({ "url": r.at("/moved"), "actions": ["landscape.changed"] }))).ok()["secret"], Value::Null);
    // it never gives up, and admins hear of it once
    c.mail();
    r.answers(&[500; 40]);
    rename(&c.ben, &c.l, "Stuck");
    for _ in 0..12 {
        send(&c);
        c.s.pass(61 * 60_000);
    }
    let m = c.mail();
    assert_eq!((m.len(), m[0].to.as_str(), m[0].subject.as_str()), (1, "ann@example.com", "The log of Acme isn't getting through"));
    // what isn't sent yet stays longer than the rest
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "auditDays": 30 } }))).ok();
    c.s.pass(31 * DAY);
    c.s.s.forget_audit().unwrap();
    r.take();
    r.answers(&[]);
    for _ in 0..40 {
        c.s.pass(61 * 60_000);
        send(&c);
    }
    let got = r.take();
    assert!(got.last().unwrap().body.contains("landscape.changed"));
    let ann = c.s.user("Ann");
    assert_eq!(ann.get(&at).ok()["stream"]["lost"], 0);
    // elsewhere it's another secret, as whoever was there before knows this one
    assert!(ann.send("PUT", &at, Some(json!({ "url": q.at("/acme") }))).ok()["secret"].is_string());
    assert_eq!(ann.send("DELETE", &at, None).status, 204);
    assert_eq!(ann.get(&at).ok()["stream"], Value::Null);
}
