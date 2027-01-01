//! Webhooks (I14 to I16): who manages them, where they may lead, and that each change is told once, in order, and by whom it says.

mod support;
use excalidraw_rs::architecture::shared::Deed;
use excalidraw_rs::architecture::*;
use excalipanel_service::hooks::{AGAIN, FAMILIES};
use excalipanel_service::v1::openapi;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use support::company::*;
use support::receiver::*;
use support::*;

const MINUTE: i64 = 60 * 1000;

struct Place {
    c: Company,
    r: Receiver,
    book: Arc<Book>,
    /// A key for admins.
    k: Program,
}

/// The example with the ids that are in its file.
fn landscape(u: &User, o: &str) -> Id {
    u.publish(o, &Project::parse(include_str!("../../assets/architecture/checkout.excalipanel")).unwrap())
}

fn place(name: &str) -> Place {
    let (r, book) = (Receiver::start(), Arc::new(Book::default()));
    let mut c = company_with(name, |c| sending(c, &[&r.origin, "http://hooks.example.com", &format!("http://hooks.example.com:{}", r.port)], &book));
    c.l = landscape(&c.ann, &c.o);
    let k = c.ann.program(&c.o, "Admin", "admin", &[]);
    Place { c, r, book, k }
}

impl Place {
    /// Adds a webhook, and gives its id and its secret.
    fn hook(&self, path: &str, events: &[&str], landscapes: Option<&[&str]>) -> (String, String) {
        let h = self.k.send("POST", "/webhooks", Some(json!({ "name": format!("To {path}"), "url": self.r.at(path), "events": events, "landscapes": landscapes }))).ok();
        (text(&h["id"]), text(&h["secret"]))
    }
    fn rename(&self, to: &str) {
        self.c.ann.open(&self.c.l).does(rename("shop", to)).ok();
    }
    fn send(&self) -> usize {
        self.c.s.send_events()
    }
    fn got(&self) -> Vec<Got> {
        self.send();
        self.r.take()
    }
    fn change(&self, id: &str, v: Value) -> Answer {
        self.k.send("PATCH", &format!("/webhooks/{id}"), Some(v))
    }
    fn events(&self, query: &str) -> Vec<Value> {
        self.k.get(&format!("/webhook-events{query}")).ok()["items"].as_array().unwrap().clone()
    }
}

#[track_caller]
fn text(v: &Value) -> String {
    v.as_str().unwrap().into()
}

fn kinds(l: &[Got]) -> Vec<&str> {
    l.iter().map(Got::kind).collect()
}

fn names(l: &[Got]) -> Vec<&str> {
    l.iter().map(|g| g.json["data"]["record"]["name"].as_str().unwrap_or_default()).collect()
}

/// Checks something against a schema of the description.
#[track_caller]
fn fits(v: &Value, schema: &Value) {
    let mut s = schema.clone();
    s["components"] = openapi()["components"].clone();
    let j = jsonschema::draft202012::new(&s).unwrap();
    let wrong: Vec<String> = j.iter_errors(v).map(|e| format!("{e} at {}", e.instance_path())).collect();
    assert!(wrong.is_empty(), "{wrong:#?}\n{v:#}");
}

// -------------------------------------------------------------------- I14, managing them

#[test]
fn an_admin_manages_them_by_page_and_by_key() {
    let a = place("hooks-manage");
    let (ann, at) = (&a.c.ann, a.c.at("/webhooks"));
    let new = |name: &str| json!({ "name": name, "url": a.r.at("/in?of=1"), "events": ["object.deleted", "connection", "object.created", "connection.deleted"] });
    // on the page
    let made = ann.send("POST", &at, Some(new("Page"))).ok();
    let secret = text(&made["secret"]);
    assert!(secret.starts_with("whsec_") && secret.len() == 50, "{secret}");
    // by a key, and the same for both
    let by_key = a.k.send("POST", "/webhooks", Some(new("Key")));
    assert_eq!(by_key.status, 201);
    let mut by_key = by_key.json;
    let second = text(&by_key["secret"].take());
    by_key.as_object_mut().unwrap().remove("secret");
    let listed = ann.get(&at).ok()["webhooks"].clone();
    assert_eq!(listed, a.k.get("/webhooks").ok()["items"]);
    assert_eq!((listed[0]["name"].as_str(), &listed[0], listed[1]["name"].as_str()), (Some("Key"), &by_key, Some("Page")));
    assert_eq!((&by_key["events"], &by_key["landscapes"], &by_key["active"], &by_key["madeBy"]), (&json!(["object.created", "object.deleted", "connection"]), &Value::Null, &json!(true), &json!("Admin")));
    fits(&by_key, &json!({ "$ref": "#/components/schemas/HookInfo" }));
    // changing one field leaves the others
    let id = text(&by_key["id"]);
    let b = a.change(&id, json!({ "name": "Renamed" })).ok();
    assert_eq!((b["name"].as_str(), &b["url"], &b["events"]), (Some("Renamed"), &by_key["url"], &by_key["events"]));
    assert_eq!(a.change(&id, json!({ "landscapes": [a.c.l] })).ok()["landscapes"], json!([a.c.l]));
    assert_eq!(a.change(&id, json!({ "name": "Again" })).ok()["landscapes"], json!([a.c.l]));
    assert_eq!(a.change(&id, json!({ "landscapes": null })).ok()["landscapes"], Value::Null);
    let third = text(&a.k.send("POST", &format!("/webhooks/{id}/secret"), Some(json!({ "hours": 1 }))).ok()["secret"]);
    assert_ne!(second, third);
    // no secret is anywhere but in the answer that gave it
    a.rename("Shop 2");
    a.k.send("DELETE", "/landscapes/none/objects/none", None);
    let everything = [a.k.get("/webhooks").text, a.k.get(&format!("/webhooks/{id}")).text, ann.get(&at).text, a.k.get("/webhook-events").text].concat();
    let mut files = vec![];
    for f in std::fs::read_dir(&a.c.s.data).unwrap() {
        files.extend(std::fs::read(f.unwrap().path()).unwrap());
    }
    let raw = |s: &str| { use base64::Engine; base64::engine::general_purpose::STANDARD.decode(&s[6..]).unwrap() };
    for s in [&secret, &second, &third] {
        assert!(!everything.contains(&s[6..]) && !everything.contains("salt"));
        assert!(!files.windows(43).any(|w| w == &s.as_bytes()[6..49]) && !files.windows(32).any(|w| w == raw(s)), "a secret is in a file");
    }
    assert_eq!(a.k.send("DELETE", &format!("/webhooks/{id}"), None).status, 204);
    assert_eq!((a.k.get(&format!("/webhooks/{id}")).status, a.k.send("DELETE", &format!("/webhooks/{id}"), None).status), (404, 404));
}

#[test]
fn what_makes_no_sense_is_refused() {
    let a = place("hooks-wrong");
    let ok = json!({ "name": "x", "url": a.r.at("/"), "events": ["object"] });
    let with = |k: &str, v: Value| { let mut o = ok.clone(); o[k] = v; o };
    for bad in [
        with("name", json!(" ")), with("events", json!([])), with("events", json!(["objects"])), with("events", json!(["object", "object.gone"])), with("events", json!(["team"])), with("events", json!(["violation.changed"])), with("form", json!("slack")), with("form", json!("carrier-pigeon")),
        with("landscapes", json!([])), with("landscapes", json!(["nothing"])), with("active", json!(true)), with("secret", json!("mine")),
    ] {
        assert_eq!(a.k.send("POST", "/webhooks", Some(bad.clone())).status, 400, "{bad}");
    }
    let (id, _) = a.hook("/", &["object"], None);
    for bad in [json!({ "url": "http://example.com" }), json!({ "events": [] }), json!({ "landscapes": [] }), json!({ "organization": "x" })] {
        assert_eq!(a.change(&id, bad.clone()).status, 400, "{bad}");
    }
    assert_eq!(a.k.send("POST", &format!("/webhooks/{id}/secret"), Some(json!({ "hours": 169 }))).status, 400);
    for q in ["?state=lost", "?limit=0", "?cursor=!", "?hook=1"] {
        assert_eq!(a.k.get(&format!("/webhook-events{q}")).status, 400, "{q}");
    }
    assert_eq!(a.k.get("/webhooks").ok()["items"].as_array().unwrap().len(), 1);
}

/// Only admins of the organization, and keys that are for admins of all of it, have anything to do with them.
#[test]
fn nobody_else_gets_at_them() {
    let a = place("hooks-rights");
    let (id, _) = a.hook("/", &["object"], None);
    a.rename("Shop 2");
    a.send();
    let event = text(&a.events("")[0]["id"]);
    let new = || Some(json!({ "name": "x", "url": a.r.at("/"), "events": ["object"] }));
    let all = [
        ("GET", "".to_string(), None), ("POST", "".into(), new()), ("PATCH", format!("/{id}"), Some(json!({ "active": false }))), ("DELETE", format!("/{id}"), None),
        ("POST", format!("/{id}/secret"), Some(json!({}))), ("POST", format!("/{id}/events/{event}/resend"), None),
    ];
    for (m, p, b) in &all {
        let page = a.c.at(&format!("/webhooks{p}"));
        for (u, status) in [(&a.c.ben, 403), (&a.c.cleo, 403), (&a.c.dan, 404), (&a.c.eve, 404)] {
            assert_eq!(u.send(m, &page, b.clone()).status, status, "{m} {page}");
        }
    }
    let other = landscape(&a.c.ann, &a.c.o);
    let revoked = a.c.ann.program(&a.c.o, "Old", "admin", &[]);
    a.c.ann.send("DELETE", &a.c.at(&format!("/keys/{}", revoked.id)), None);
    let keys = [
        (a.c.ann.program(&a.c.o, "Reads", "read", &[]), 403), (a.c.ann.program(&a.c.o, "Writes", "write", &[]), 403),
        // it would tell of landscapes that the key isn't for
        (a.c.ann.program(&a.c.o, "Some", "admin", &[&other]), 403), (revoked, 401),
    ];
    for (m, p, b) in all.iter().chain(&[("GET", format!("/{id}"), None)]) {
        for (k, status) in &keys {
            assert_eq!(k.send(m, &format!("/webhooks{p}"), b.clone()).status, *status, "{m} {p}");
        }
    }
    for (k, status) in &keys {
        assert_eq!(k.get("/webhook-events").status, *status);
    }
    // for the admin of another organization it's as if it weren't there
    let theirs = a.c.dan.program(&a.c.other, "Dan", "admin", &[]);
    let none = theirs.get("/webhooks/nothing").text;
    for (m, p, b) in all.iter().skip(2) {
        let x = theirs.send(m, &format!("/webhooks{p}"), b.clone());
        assert_eq!((x.status, &x.text), (404, &none), "{m} {p}");
    }
    assert_eq!((theirs.get("/webhooks").ok()["items"].clone(), theirs.get("/webhook-events").ok()["items"].clone()), (json!([]), json!([])));
    assert_eq!(theirs.get(&format!("/webhook-events?webhook={id}")).ok()["items"], json!([]));
    let x = theirs.send("POST", "/webhooks", Some(json!({ "name": "x", "url": a.r.at("/"), "events": ["object"], "landscapes": [a.c.l] })));
    let y = theirs.send("POST", "/webhooks", Some(json!({ "name": "x", "url": a.r.at("/"), "events": ["object"], "landscapes": ["nothing"] })));
    assert_eq!((x.status, x.text), (400, y.text));
    // nothing came of any of it
    assert_eq!(a.k.get("/webhooks").ok()["items"].as_array().unwrap().len(), 1);
    assert_eq!(a.k.get(&format!("/webhooks/{id}")).ok()["active"], true);
}

/// The acceptance test of I14.
#[test]
fn one_that_is_off_gets_nothing() {
    let a = place("hooks-off");
    let (id, _) = a.hook("/", &["object"], None);
    a.rename("One");
    assert_eq!(names(&a.got()), ["One"]);
    a.change(&id, json!({ "name": "Else", "url": a.r.at("/moved") })).ok();
    a.rename("Two");
    assert_eq!(a.got()[0].path, "/moved");
    // what's waiting when it's turned off stays here
    a.rename("Three");
    a.c.s.s.gather_events().unwrap();
    a.rename("Four");
    assert_eq!(a.change(&id, json!({ "active": false })).ok()["active"], false);
    a.rename("Five");
    assert!(a.got().is_empty());
    // on again, it begins with what comes then
    assert_eq!(a.change(&id, json!({ "active": true })).ok()["active"], true);
    assert!(a.got().is_empty());
    a.rename("Six");
    assert_eq!(names(&a.got()), ["Six"]);
    let states: Vec<_> = a.events("").iter().map(|e| (text(&e["name"]), text(&e["state"]))).collect();
    assert_eq!(states, [("Six", "delivered"), ("Four", "stopped"), ("Three", "stopped"), ("Two", "delivered"), ("One", "delivered")].map(|(a, b)| (a.to_string(), b.to_string())));
    // the organization can turn all of it off
    a.rename("Seven");
    a.c.s.s.gather_events().unwrap();
    let let_in = |on: bool| drop(a.c.ann.send("PATCH", &a.c.at(""), Some(json!({ "settings": { "integrations": on } }))).ok());
    let_in(false);
    a.rename("Eight");
    assert!(a.got().is_empty());
    assert_eq!(a.c.ann.send("POST", &a.c.at("/webhooks"), Some(json!({ "name": "x", "url": a.r.at("/"), "events": ["object"] }))).status, 409);
    let_in(true);
    assert!(a.got().is_empty());
    a.rename("Nine");
    assert_eq!(names(&a.got()), ["Nine"]);
    // and once it's deleted there's nothing left of it
    a.rename("Ten");
    a.c.s.s.gather_events().unwrap();
    assert_eq!(a.k.send("DELETE", &format!("/webhooks/{id}"), None).status, 204);
    assert!(a.got().is_empty() && a.events("").is_empty());
}

#[test]
fn it_is_told_of_what_was_chosen() {
    let a = place("hooks-filter");
    let other = landscape(&a.c.ann, &a.c.o);
    let (some, _) = a.hook("/some", &["object.changed"], Some(&[&other]));
    let (all, _) = a.hook("/all", &["connection", "object.created"], None);
    let on = |l: &str, c: Vec<Command>| a.c.ann.open(l).does(c).ok();
    on(&a.c.l, rename("shop", "A"));
    on(&other, rename("shop", "B"));
    on(&other, vec![patch(Kind::Connection, "buys", json!({ "name": "C" }))]);
    // also of landscapes that come later, but not of what they come with
    let later = landscape(&a.c.ann, &a.c.o);
    on(&later, vec![patch(Kind::Connection, "buys", json!({ "name": "D" }))]);
    let mut got: Vec<_> = a.got().iter().map(|g| (g.path.clone(), text(&g.json["data"]["record"]["name"]))).collect();
    got.sort();
    assert_eq!(got, [("/all", "C"), ("/all", "D"), ("/some", "B")].map(|(a, b)| (a.to_string(), b.to_string())));
    // what was changed before it was to know of a landscape isn't told later
    on(&a.c.l, rename("shop", "E"));
    a.change(&some, json!({ "landscapes": [a.c.l, other] })).ok();
    on(&a.c.l, rename("shop", "F"));
    assert_eq!(names(&a.got()), ["F"]);
    // and what's waiting isn't sent once it's not to know of it any more
    on(&a.c.l, rename("shop", "G"));
    on(&other, rename("shop", "H"));
    a.change(&some, json!({ "landscapes": [other] })).ok();
    assert_eq!(names(&a.got()), ["H"]);
    on(&other, vec![patch(Kind::Connection, "buys", json!({ "name": "I" }))]);
    a.change(&all, json!({ "events": ["domain"] })).ok();
    assert!(a.got().is_empty());
    // proposals are nobody's business until they're taken over
    let mut c = a.c.ann.open(&other);
    c.ask(Deed::NewDraft { id: Some("plan".into()), name: "Plan".into(), description: String::new() }).ok();
    c.refresh();
    c.ask(Deed::Change { draft: Some("plan".into()), label: "Change".into(), commands: rename("shop", "Planned") }).ok();
    assert!(a.got().is_empty());
}

// ----------------------------------------------------------------- where it may be sent

#[test]
fn it_never_leads_inside() {
    let a = place("hooks-inside");
    a.book.says("inside.example.com", &[&["10.0.0.7"]]);
    a.book.says("both.example.com", &[&["8.8.8.8", "127.0.0.1"]]);
    a.book.says("six.example.com", &[&["::1"]]);
    a.book.says("fine.example.com", &[&["8.8.8.8"]]);
    a.book.says("empty.example.com", &[&[]]);
    a.book.says("localhost", &[&["127.0.0.1"]]);
    let add = |url: &str| a.k.send("POST", "/webhooks", Some(json!({ "name": "x", "url": url, "events": ["object"] })));
    let port = a.r.port;
    for url in [
        "https://inside.example.com/".to_string(), "https://both.example.com/".into(), "https://six.example.com/".into(), "https://empty.example.com/".into(), "https://unknown.example.com/".into(),
        format!("https://127.0.0.1:{port}/"), format!("https://localhost:{port}/"), format!("http://localhost:{port}/"), "https://127.1/".into(), "https://2130706433/".into(), "https://0x7f000001/".into(),
        "https://0177.0.0.1/".into(), "https://[::1]/".into(), "https://[::ffff:127.0.0.1]/".into(), "https://[::ffff:a9fe:a9fe]/".into(), "https://169.254.169.254/latest/meta-data/".into(),
        "https://[fd00:ec2::254]/".into(), "https://10.1.2.3/".into(), "https://0/".into(), "https://１２７.0.0.1/".into(),
        "http://fine.example.com/".into(), "https://me:secret@fine.example.com/".into(), "https://fine.example.com/#x".into(), "ftp://fine.example.com/".into(), "file:///etc/passwd".into(),
        "https://".into(), "fine.example.com".into(), "".into(), format!("http://127.0.0.1:{}/", port ^ 1), format!("https://fine.example.com/{}", "x".repeat(2000)),
    ] {
        let x = add(&url);
        assert_eq!((x.status, x.json["error"].as_str()), (400, Some("bad-request")), "{url}: {}", x.text);
    }
    // whether a name is known inside can't be found out by trying
    let told = |h: &str| add(&format!("https://{h}/")).json["message"].as_str().unwrap().replace(h, "");
    assert_eq!(told("inside.example.com"), told("unknown.example.com"));
    // and somebody who may not add one doesn't have anything looked up
    let asked = a.book.asked.load(Ordering::SeqCst);
    let new = json!({ "name": "x", "url": "https://fine.example.com/", "events": ["object"] });
    a.c.ben.send("POST", &a.c.at("/webhooks"), Some(new.clone()));
    assert_eq!(a.book.asked.load(Ordering::SeqCst), asked);
    assert_eq!(a.k.send("POST", "/webhooks", Some(new)).status, 201);
    assert_eq!(a.r.count(), 0);
}

/// A name that stood for something outside when it was looked at can stand for something inside a moment later.
#[test]
fn a_name_that_changes_does_not_help() {
    let a = place("hooks-rebinding");
    let url = format!("https://turns.example.com:{}/", a.r.port);
    a.book.says("turns.example.com", &[&["8.8.8.8"], &["127.0.0.1"]]);
    let id = text(&a.k.send("POST", "/webhooks", Some(json!({ "name": "x", "url": url, "events": ["object"] }))).ok()["id"]);
    a.rename("One");
    a.send();
    assert_eq!(a.r.count(), 0);
    let e = a.events("").remove(0);
    assert_eq!((e["state"].as_str(), e["why"].as_str(), &e["status"], e["tries"].as_i64()), (Some("waiting"), Some("no-address"), &Value::Null, Some(1)));
    a.k.send("DELETE", &format!("/webhooks/{id}"), None);
    // it goes to the very address that was looked at: this name is only in the book, which is asked once each time
    a.book.says("hooks.example.com", &[&["127.0.0.1"], &["127.0.0.1"], &["127.0.0.99"]]);
    let url = format!("http://hooks.example.com:{}/", a.r.port);
    a.k.send("POST", "/webhooks", Some(json!({ "name": "x", "url": url, "events": ["object"] }))).ok();
    a.rename("Two");
    let asked = a.book.asked.load(Ordering::SeqCst);
    let got = a.got();
    assert_eq!((names(&got), a.book.asked.load(Ordering::SeqCst)), (vec!["Two"], asked + 1));
    assert_eq!(got[0].headers["host"], format!("hooks.example.com:{}", a.r.port).as_str());
}

#[test]
fn what_it_leads_to_is_not_followed_nor_shown() {
    let a = place("hooks-redirect");
    let (id, _) = a.hook("/first", &["object"], None);
    a.r.answers(&[302, 307, 500]);
    a.rename("One");
    for (n, status) in [302, 307, 500].iter().enumerate() {
        a.send();
        assert_eq!(a.r.take().iter().map(|g| g.path.as_str()).collect::<Vec<_>>(), ["/first"]);
        let e = a.events("").remove(0);
        assert_eq!((e["status"].as_i64(), e["why"].as_str()), (Some(*status), Some("answered")));
        a.c.s.pass(AGAIN[n]);
    }
    a.send();
    for t in [a.k.get("/webhook-events").text, a.k.get(&format!("/webhooks/{id}")).text, a.c.ann.get(&a.c.at("/webhook-events")).text] {
        assert!(!t.contains("nobody should see") && !t.contains("elsewhere"));
    }
    // with encryption it's asked who's there
    let own = format!("https://127.0.0.1:{}", a.r.port);
    let s = Server::with(folder("hooks-tls"), |c| sending(c, &[&own], &a.book));
    let zoe = s.user("Zoe");
    let o = zoe.organization("Z");
    let l = landscape(&zoe, &o);
    let k = zoe.program(&o, "Admin", "admin", &[]);
    k.send("POST", "/webhooks", Some(json!({ "name": "x", "url": own, "events": ["object"] }))).ok();
    zoe.open(&l).does(rename("shop", "Z")).ok();
    a.r.take();
    s.send_events();
    assert_eq!((a.r.count(), k.get("/webhook-events").ok()["items"][0]["why"].as_str()), (0, Some("no-connection")));
}

// ----------------------------------------------------------------- I15, what's told and how

/// The acceptance test of I15, but for the libraries of others, which are in `libraries_can_tell`.
#[test]
fn each_change_is_told_and_signed() {
    let a = place("hooks-signed");
    let (id, secret) = a.hook("/", &["object", "connection"], None);
    let at = format!("/landscapes/{}/objects", a.c.l);
    let made = a.k.send("POST", &at, Some(json!({ "id": "stock", "name": "Stock", "kind": "system", "labels": { "cmdb": "4711" } })));
    let k = a.k.with("PATCH", &format!("{at}/stock"), Some(json!({ "name": "Stocks", "caption": "Counts" })), &[]);
    let ann = &a.c.ann;
    let wire = Connection { id: "asks-stock".into(), name: "Asks".into(), from: "shop".into(), to: "stock".into(), ..Default::default() };
    ann.open(&a.c.l).does(vec![Command::Put { record: Record::Connection(wire.into()) }]).ok();
    ann.open(&a.c.l).does(vec![patch(Kind::Connection, "asks-stock", json!({ "name": "Asks for more" }))]).ok();
    // with it goes the connection, both at once
    let gone = a.k.send("DELETE", &format!("{at}/stock"), None);
    assert_eq!(gone.status, 204);
    let got = a.got();
    assert_eq!(kinds(&got), ["object.created", "object.changed", "connection.created", "connection.changed", "connection.deleted", "object.deleted"]);
    let d = openapi();
    for g in &got {
        assert!(g.is_signed_with(&secret), "{g:?}");
        assert_eq!((g.timestamp, g.headers["content-type"].as_bytes(), g.headers["user-agent"].as_bytes()), (START / 1000, &b"application/json"[..], &b"Excalipanel"[..]));
        assert_eq!((g.json["timestamp"].as_str(), &g.json["data"]["landscape"], &g.json["data"]["organization"]), (Some("2027-01-01T12:00:00.000Z"), &json!(a.c.l), &json!(a.c.o)));
        assert!(g.id.starts_with("evt_") && g.id.len() == 36 && !g.body.contains(&secret[6..]));
        let family = g.kind().split('.').next().unwrap();
        fits(&g.json, &d["webhooks"][family]["post"]["requestBody"]["content"]["application/json"]["schema"]);
    }
    assert_eq!(got.iter().map(|g| &g.id).collect::<BTreeSet<_>>().len(), 6);
    let data = |i: usize| &got[i].json["data"];
    assert_eq!((data(0)["record"].clone(), data(0).get("before")), (made.json, None));
    assert_eq!((&data(1)["record"], &data(1)["before"]["name"], &data(1)["before"]["caption"]), (&k.json, &json!("Stock"), &Value::Null));
    assert_eq!((data(1)["revision"].to_string().as_str(), &data(1)["by"], &data(2)["by"]), (k.header("revision").unwrap(), &json!(a.k.id), &json!(ann.id)));
    assert_eq!((data(4)["revision"].clone(), &data(4)["id"], &data(5)["record"]["name"]), (data(5)["revision"].clone(), &data(4)["record"]["id"], &json!("Stocks")));
    // the history has all of them
    let all = a.events("");
    assert_eq!(all.len(), 6);
    fits(&json!({ "items": all }), &d["paths"]["/webhook-events"]["get"]["responses"]["200"]["content"]["application/json"]["schema"]);
    assert!(all.iter().all(|e| e["state"] == "delivered" && e["status"] == 204 && e["tries"] == 1 && e["webhook"] == json!(id)));
    assert_eq!(all.iter().rev().map(|e| text(&e["id"])).collect::<Vec<_>>(), got.iter().map(|g| g.id.clone()).collect::<Vec<_>>());
    assert_eq!(a.events("?type=object.deleted&state=delivered&limit=1").len(), 1);
    // page by page
    let (mut next, mut seen) = (String::new(), vec![]);
    loop {
        let v = a.k.get(&format!("/webhook-events?limit=4{next}")).ok();
        seen.extend(v["items"].as_array().unwrap().clone());
        let Some(n) = v["next"].as_str() else { break };
        next = format!("&cursor={n}");
    }
    assert_eq!(seen, all);
}

/// What wasn't kept isn't told, and neither is what changed nothing.
#[test]
fn what_fails_is_not_told() {
    let a = place("hooks-rollback");
    a.hook("/", &["object", "connection"], None);
    let mut c = a.c.ann.open(&a.c.l);
    // the second one can't be, so the first one isn't either
    let bad = c.does(vec![patch(Kind::Object, "shop", json!({ "name": "Half" })), Command::Delete { kind: Kind::Object, id: "nothing".into() }]);
    assert!(bad.status >= 400);
    assert!(a.k.with("PATCH", &format!("/landscapes/{}/objects/shop", a.c.l), Some(json!({ "name": "Shop" })), &[]).status < 300);
    assert_eq!(a.c.cleo.open(&a.c.l).does(rename("shop", "Not mine")).status, 403);
    assert!(a.got().is_empty() && a.events("").is_empty());
    // the same if it goes wrong at the very end, as it's kept
    a.c.s.s.store.db().execute_batch("CREATE TRIGGER no BEFORE UPDATE ON landscapes BEGIN SELECT RAISE(ABORT, 'no'); END").unwrap();
    assert_eq!(c.does(rename("shop", "Lost")).status, 500);
    end_trigger(&a.c.s.s.store.db(), "no", "landscapes");
    assert!(a.got().is_empty() && a.events("").is_empty());
    // whoever asks twice is told of once
    let r = c.change(rename("shop", "Kept"));
    let (x, y) = (a.c.ann.ask(&a.c.l, &r), a.c.ann.ask(&a.c.l, &r));
    assert_eq!(x.ok(), y.ok());
    assert_eq!(names(&a.got()), ["Kept"]);
    c.refresh();
    assert_eq!(c.p.model.objects["shop"].name, "Kept");
}

#[test]
fn it_is_tried_again_as_the_same_event() {
    let a = place("hooks-retry");
    let (id, secret) = a.hook("/", &["object"], None);
    a.rename("One");
    a.r.answers(&[500; 7]);
    let mut all = vec![];
    for wait in AGAIN {
        all.extend(a.got());
        let e = a.events("").remove(0);
        assert_eq!((e["state"].as_str(), e["next"].as_i64()), (Some("waiting"), Some(a.c.s.s.now() + wait)));
        // not a moment earlier
        a.c.s.pass(wait - 1);
        assert_eq!(a.send(), 0);
        a.c.s.pass(1);
    }
    let h = a.k.get(&format!("/webhooks/{id}")).ok();
    assert_eq!((h["failing"].as_i64(), h["why"].as_str(), h["waiting"].as_i64(), &h["worked"]), (Some(START), Some("answered"), Some(1), &Value::Null));
    all.extend(a.got());
    assert_eq!(all.len(), 8);
    assert!(AGAIN.windows(2).all(|w| w[0] < w[1]));
    for w in all.windows(2) {
        assert_eq!((&w[0].id, &w[0].body), (&w[1].id, &w[1].body));
        assert!(w[0].timestamp < w[1].timestamp && w[0].signature != w[1].signature && w[1].is_signed_with(&secret));
    }
    let h = a.k.get(&format!("/webhooks/{id}")).ok();
    assert_eq!((&h["failing"], &h["active"], h["worked"].as_i64()), (&Value::Null, &json!(true), Some(a.c.s.s.now())));
    // by hand it's also the same one, also after it arrived
    let again = |e: &str| a.k.send("POST", &format!("/webhooks/{id}/events/{e}/resend"), None);
    assert_eq!((again(&all[0].id).status, again(&all[0].id).status, again("evt_nothing").status), (204, 409, 404));
    let x = a.got();
    assert_eq!((x.len(), &x[0].id, &x[0].body), (1, &all[0].id, &all[0].body));
    assert_eq!(a.events("").len(), 1);
}

#[test]
fn one_that_keeps_failing_is_turned_off() {
    let a = place("hooks-give-up");
    let (id, _) = a.hook("/", &["object"], None);
    a.r.answers(&[503; 8]);
    a.rename("One");
    a.rename("Two");
    a.c.mail();
    for wait in AGAIN {
        a.send();
        assert_eq!(a.k.get(&format!("/webhooks/{id}")).ok()["active"], true);
        a.c.s.pass(wait);
    }
    // the second waited for the first all the time
    assert_eq!(a.r.count(), 7);
    a.send();
    assert_eq!(a.r.take().len(), 8);
    let h = a.k.get(&format!("/webhooks/{id}")).ok();
    assert_eq!((&h["active"], h["offWhy"].as_str(), h["waiting"].as_i64()), (&json!(false), Some("failing"), Some(0)));
    let states = |a: &Place| a.events("").iter().map(|e| text(&e["state"])).collect::<Vec<_>>();
    assert_eq!(states(&a), ["stopped", "failed"]);
    let mail = a.c.mail();
    assert_eq!((mail.len(), mail[0].to.as_str()), (1, "ann@example.com"));
    assert!(mail[0].subject.contains("turned off") && mail[0].text.contains("/programs") && !mail[0].text.contains("Two"));
    // by hand it goes once it's on again
    let e = text(&a.events("?state=failed")[0]["id"]);
    let again = |id: &str| a.k.send("POST", &format!("/webhooks/{id}/events/{e}/resend"), None).status;
    assert_eq!(again(&id), 409);
    assert_eq!(a.change(&id, json!({ "active": true })).ok()["offWhy"], Value::Null);
    assert_eq!(again(&id), 204);
    assert_eq!(names(&a.got()), ["One"]);
    // by hand it's tried once, holds up nothing, and turns nothing off
    a.r.answers(&[500, 204]);
    assert_eq!(again(&id), 204);
    a.send();
    a.rename("Three");
    assert_eq!(names(&a.got()), ["One", "Three"]);
    assert_eq!((states(&a), a.k.get(&format!("/webhooks/{id}")).ok()["active"].clone()), (vec!["delivered".into(), "stopped".into(), "failed".into()], json!(true)));
    // whoever says that they're gone isn't asked again
    a.r.answers(&[410]);
    a.rename("Four");
    a.send();
    let h = a.k.get(&format!("/webhooks/{id}")).ok();
    assert_eq!((&h["active"], h["offWhy"].as_str()), (&json!(false), Some("gone")));
    a.c.s.pass(DAY);
    assert_eq!(a.send(), 0);
    // what's old is forgotten
    a.c.s.pass(31 * DAY);
    assert_eq!((a.c.s.s.forget_events().unwrap(), a.events("").len()), (4, 0));
}

/// An event that somebody can't take is given up, and the ones after it come through.
#[test]
fn one_event_that_fails_does_not_stop_the_others_for_good() {
    let a = place("hooks-poison");
    let other = landscape(&a.c.ann, &a.c.o);
    let (id, _) = a.hook("/", &["object"], None);
    a.r.answers(&[400]);
    a.rename("One");
    a.rename("Two");
    a.send();
    // another landscape doesn't wait for it
    a.c.ann.open(&other).does(rename("shop", "Elsewhere")).ok();
    assert_eq!(names(&a.got()), ["One", "Elsewhere"]);
    for wait in &AGAIN[..6] {
        a.r.answers(&[400]);
        a.c.s.pass(*wait);
        a.send();
    }
    a.r.answers(&[400]);
    a.c.s.pass(AGAIN[6]);
    a.r.take();
    assert_eq!(names(&a.got()), ["One", "Two"]);
    assert_eq!(a.k.get(&format!("/webhooks/{id}")).ok()["active"], true);
}

#[test]
fn a_secret_can_be_changed_without_a_gap() {
    let a = place("hooks-secret");
    let (id, old) = a.hook("/", &["object"], None);
    let change = |hours: u32| text(&a.k.send("POST", &format!("/webhooks/{id}/secret"), Some(json!({ "hours": hours }))).ok()["secret"]);
    let new = change(2);
    a.rename("One");
    let g = a.got().remove(0);
    assert!(g.is_signed_with(&old) && g.is_signed_with(&new) && g.signature.split(' ').count() == 2);
    a.c.s.pass(2 * 60 * MINUTE);
    a.rename("Two");
    let g = a.got().remove(0);
    assert!(!g.is_signed_with(&old) && g.is_signed_with(&new));
    let last = change(0);
    a.rename("Three");
    let g = a.got().remove(0);
    assert!(!g.is_signed_with(&new) && g.is_signed_with(&last));
    // asking twice doesn't tell it twice, as it would have to be kept for that
    let once = [("idempotency-key", "one")];
    let body = json!({ "name": "Twice", "url": a.r.at("/twice"), "events": ["object"] });
    let (x, y) = (a.k.with("POST", "/webhooks", Some(body.clone()), &once), a.k.with("POST", "/webhooks", Some(body), &once));
    assert_eq!((x.status, y.status, y.header("idempotent-replay"), &x.json["id"], y.json.get("secret")), (201, 201, Some("true"), &y.json["id"], None));
    assert!(x.json["secret"].is_string());
    let kept: Vec<u8> = a.c.s.s.store.db().query_row("SELECT body FROM answers WHERE request = 'one'", [], |r| r.get(0)).unwrap();
    assert!(!String::from_utf8(kept).unwrap().contains("whsec_"));
}

/// Copies of the database can't sign, and a server without the file that belongs to it says so instead of sending what nobody can check.
#[test]
fn a_backup_does_not_sign() {
    let mut a = place("hooks-backup");
    let (id, _) = a.hook("/", &["object"], None);
    a.rename("One");
    a.c.s.s.gather_events().unwrap();
    let there = folder("hooks-backup-there");
    excalipanel_service::backups::write(&a.c.s.s.store, &there.join("server.db")).unwrap();
    a.c.s.go_on_with(there.clone());
    assert_eq!(a.got().len(), 0);
    let h = a.k.get(&format!("/webhooks/{id}")).ok();
    assert_eq!((&h["active"], h["offWhy"].as_str()), (&json!(false), Some("secret-gone")));
    assert_eq!(a.change(&id, json!({ "active": true })).status, 409);
    let new = text(&a.k.send("POST", &format!("/webhooks/{id}/secret"), Some(json!({}))).ok()["secret"]);
    a.change(&id, json!({ "active": true })).ok();
    a.rename("Two");
    let got = a.got();
    assert!(got.len() == 1 && got[0].is_signed_with(&new));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(there.join("webhooks.key")).unwrap().permissions().mode() & 0o777, 0o600);
    }
}

// ------------------------------------------------------------------ many, and all at once

/// Whatever is cut off and whoever else sends, each change is told, and none that wasn't.
#[test]
fn nothing_is_lost_and_nothing_is_made_up() {
    let mut a = place("hooks-outbox");
    a.hook("/", &["object"], None);
    let l = a.c.l.clone();
    // the server is gone before it was told, once before it was put into the queue and once after that
    a.rename("One");
    let again = |a: &mut Place| { let d = a.c.s.data.clone(); a.c.s.go_on_with(d) };
    again(&mut a);
    a.rename("Two");
    a.c.s.s.gather_events().unwrap();
    again(&mut a);
    assert_eq!(names(&a.got()), ["One", "Two"]);
    // one was taken, and then nobody said what became of it
    a.rename("Three");
    a.c.s.s.gather_events().unwrap();
    a.c.s.s.store.db().execute("UPDATE deliveries SET taken = ?1, tries = 1, first = ?1 WHERE state = 'waiting'", [a.c.s.s.now()]).unwrap();
    assert_eq!(a.send(), 0);
    a.c.s.pass(MINUTE);
    assert_eq!(names(&a.got()), ["Three"]);
    // several change things while several send them
    a.r.takes(5);
    let done = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let senders: Vec<_> = (0..3).map(|_| {
        let (s, done) = (a.c.s.s.clone(), done.clone());
        runtime().spawn(async move {
            while !done.load(Ordering::SeqCst) {
                excalipanel_service::hooks::send(s.clone(), false).await.unwrap();
            }
        })
    }).collect();
    let writers: Vec<_> = (0..4).map(|w| {
        let (k, l) = (a.k.clone(), l.clone());
        std::thread::spawn(move || (0..10).for_each(|n| {
            k.send("POST", &format!("/landscapes/{l}/objects"), Some(json!({ "id": format!("o{w}-{n}"), "name": format!("O{w}-{n}"), "kind": "system" }))).ok();
        }))
    }).collect();
    writers.into_iter().for_each(|w| w.join().unwrap());
    done.store(true, Ordering::SeqCst);
    senders.into_iter().for_each(|s| runtime().block_on(s).unwrap());
    let got = a.got();
    let ids: BTreeSet<_> = got.iter().map(|g| text(&g.json["data"]["id"])).collect();
    assert_eq!((got.len(), ids.len()), (40, 40));
    let order: Vec<_> = got.iter().map(|g| g.json["data"]["revision"].as_u64().unwrap()).collect();
    assert!(order.is_sorted(), "{order:?}");
}

/// Somebody who's slow is only waited for by those who send to them.
#[test]
fn a_slow_one_does_not_hold_up_others() {
    let slow = Receiver::start();
    let (r, book) = (Receiver::start(), Arc::new(Book::default()));
    let mut c = company_with("hooks-slow", |c| sending(c, &[&r.origin, &slow.origin], &book));
    c.l = landscape(&c.ann, &c.o);
    let (mine, theirs) = (c.ann.program(&c.o, "Mine", "admin", &[]), c.dan.program(&c.other, "Theirs", "admin", &[]));
    slow.takes(1500);
    for n in 0..12 {
        mine.send("POST", "/webhooks", Some(json!({ "name": format!("Slow {n}"), "url": slow.at("/"), "events": ["object"] }))).ok();
    }
    mine.send("POST", "/webhooks", Some(json!({ "name": "Quick", "url": r.at("/mine"), "events": ["object"] }))).ok();
    theirs.send("POST", "/webhooks", Some(json!({ "name": "Quick", "url": r.at("/theirs"), "events": ["object"] }))).ok();
    let l = landscape(&c.dan, &c.other);
    c.ann.open(&c.l).does(rename("shop", "A")).ok();
    let begun = Instant::now();
    let going = runtime().spawn(excalipanel_service::hooks::send(c.s.s.clone(), true));
    while slow.count() == 0 {
        std::thread::sleep(Duration::from_millis(10));
    }
    for n in 0..5 {
        c.dan.open(&l).does(rename("shop", &format!("B{n}"))).ok();
    }
    while r.count() < 6 {
        assert!(begun.elapsed() < Duration::from_secs(10), "{} came", r.count());
        std::thread::sleep(Duration::from_millis(10));
    }
    // both got through while most of the slow ones still wait for their turn
    assert!(slow.count() <= 8, "{}", slow.count());
    let got = r.take();
    assert_eq!(names(&got.into_iter().filter(|g| g.path == "/theirs").collect::<Vec<_>>()), ["B0", "B1", "B2", "B3", "B4"]);
    while slow.count() < 12 {
        assert!(begun.elapsed() < Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(slow.most_at_once(), 4);
    going.abort();
}

/// So much at once that not all of it waits in the queue. The rest stays where it is until there's room.
#[test]
fn a_flood_waits_where_it_is() {
    let a = place("hooks-flood");
    let (id, _) = a.hook("/", &["object"], None);
    let put = |from: usize, to: usize| {
        let all = (from..to).map(|n| Command::Put { record: Record::Object(Object { id: format!("o{n}"), name: format!("O{n}"), kind: ObjectKind::System, parent: Some("r-commerce".into()), domain: "commerce".into(), ..Default::default() }.into()) });
        a.c.ann.open(&a.c.l).does(all.collect()).ok();
    };
    a.r.answers(&[500]);
    put(0, 600);
    a.send();
    put(600, 1200);
    a.c.s.s.gather_events().unwrap();
    put(1200, 1210);
    a.c.s.s.gather_events().unwrap();
    assert_eq!(a.k.get(&format!("/webhooks/{id}")).ok()["waiting"], 1200);
    a.c.s.pass(AGAIN[0]);
    a.send();
    // a large description isn't sent, but told of
    let long = "x".repeat(300_000);
    a.k.send("PATCH", &format!("/landscapes/{}/objects/shop", a.c.l), Some(json!({ "description": long }))).ok();
    a.send();
    let got = a.r.take();
    assert_eq!(got.len(), 1212);
    let ids: Vec<_> = got.iter().skip(1).map(|g| text(&g.json["data"]["id"])).collect();
    assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), 1211);
    let last = &got[1211];
    assert_eq!((&last.json["data"]["tooLarge"], last.json["data"].get("record"), &last.json["data"]["id"]), (&json!(true), None, &json!("shop")));
    assert!(last.body.len() < 1000);
    // the history doesn't grow without end
    a.c.s.s.store.db().execute(
        "WITH RECURSIVE c (x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM c WHERE x < 5000)
            INSERT INTO deliveries (hook, landscape, event, type, record, name, revision, time, body, due, state) SELECT ?, ?, 'evt_' || x, 'object.changed', 'x', '', 1, ?, '', 0, 'delivered' FROM c",
        (&id, &a.c.l, START),
    ).unwrap();
    assert_eq!((a.c.s.s.forget_events().unwrap(), a.c.s.s.forget_events().unwrap()), (1211, 0));
}

// ---------------------------------------------------------------------- I16, more of them

/// The fixtures of each kind of event are in `data/events`. `EXCALIPANEL_WRITE=1` writes them anew.
#[test]
fn there_is_an_example_of_each() {
    let a = place("hooks-families");
    let types = a.k.get("/webhook-events/types").ok();
    assert_eq!(types.as_array().unwrap().iter().map(|f| text(&f["name"])).collect::<Vec<_>>(), FAMILIES);
    a.hook("/", &FAMILIES, None);
    let put = |r: Record| Command::Put { record: r };
    let root = || Object { id: "r-new".into(), name: "".into(), kind: ObjectKind::Root, domain: "new-domain".into(), ..Default::default() };
    let made = vec![
        put(Record::Domain(Domain { id: "new-domain".into(), name: "Delivery".into(), root: "r-new".into(), order: 2.0, ..Default::default() }.into())),
        put(Record::Object(root().into())),
        put(Record::TagGroup(TagGroup { id: "new-tag-group".into(), name: "Places".into(), icon: "flag".into(), order: 2.0, ..Default::default() }.into())),
        put(Record::Tag(Tag { id: "new-tag".into(), name: "Europe".into(), group: "new-tag-group".into(), color: "#b2f2bb".into(), ..Default::default() }.into())),
        put(Record::Technology(Technology { id: "new-technology".into(), name: "Kafka".into(), url: "https://kafka.apache.org".into(), ..Default::default() }.into())),
        put(Record::Object(Object { id: "new-object".into(), name: "Parcels".into(), kind: ObjectKind::System, parent: Some("r-new".into()), domain: "new-domain".into(), tags: vec!["new-tag".into()], ..Default::default() }.into())),
        put(Record::Connection(Connection { id: "new-connection".into(), name: "Sends parcels".into(), from: "shop".into(), to: "new-object".into(), technologies: vec!["new-technology".into()], ..Default::default() }.into())),
        put(Record::DiagramGroup(DiagramGroup { id: "new-diagram-group".into(), name: "Overviews".into(), scope: "r-new".into(), ..Default::default() }.into())),
        put(Record::Diagram(Diagram { id: "new-diagram".into(), name: "Delivery".into(), level: Level::Context, scope: "r-new".into(), group: Some("new-diagram-group".into()), ..Default::default() }.into())),
        put(Record::Flow(Flow { id: "new-flow".into(), name: "Send a parcel".into(), diagram: "new-diagram".into(), ..Default::default() }.into())),
    ];
    let ask = |d: Deed| a.c.ann.open(&a.c.l).ask(d).ok();
    a.c.ann.open(&a.c.l).does(made).ok();
    ask(Deed::KeepVersion { id: Some("new-version".into()), name: "Before".into(), notes: "As it was".into() });
    let all = [Kind::Object, Kind::Connection, Kind::Domain, Kind::Diagram, Kind::DiagramGroup, Kind::Flow, Kind::Tag, Kind::TagGroup, Kind::Technology];
    for (k, f) in all.iter().zip(FAMILIES) {
        a.c.ann.open(&a.c.l).does(vec![patch(*k, &format!("new-{f}"), json!({ "name": format!("Another {f}") }))]).ok();
    }
    ask(Deed::DescribeVersion { version: "new-version".into(), name: "Before the move".into(), notes: "As it was".into() });
    ask(Deed::DeleteVersion { version: "new-version".into() });
    for (k, f) in [(Kind::Flow, "flow"), (Kind::Diagram, "diagram"), (Kind::DiagramGroup, "diagram-group"), (Kind::Connection, "connection"), (Kind::Object, "object"), (Kind::Tag, "tag"), (Kind::TagGroup, "tag-group"), (Kind::Technology, "technology"), (Kind::Domain, "domain")] {
        let x = a.c.ann.open(&a.c.l).does(vec![Command::Delete { kind: k, id: format!("new-{f}") }]);
        assert!(x.status < 300, "{f}: {}", x.text);
    }
    // what's beside it: a proposal of one, what another says about it, and a release
    ask(Deed::NewDraft { id: Some("new-proposal".into()), name: "Gift cards".into(), description: "Try them out".into() });
    let at = format!("/landscapes/{}", a.c.l);
    a.c.ann.send("PATCH", &format!("{at}/proposals/new-proposal"), Some(json!({ "ready": true }))).ok();
    let revision = a.c.ann.open(&a.c.l).p.drafts.iter().find(|d| d.id == "new-proposal").unwrap().revision;
    a.c.ben.send("POST", &format!("{at}/proposals/new-proposal/reviews"), Some(json!({ "id": "new-review", "verdict": "approve", "text": "Fine with me", "revision": revision }))).ok();
    ask(Deed::DeleteDraft { draft: "new-proposal".into() });
    ask(Deed::Change { draft: None, label: "Add an environment".into(), commands: vec![put(Record::Environment(Environment { id: "new-environment".into(), name: "Live".into(), ..Default::default() }.into()))] });
    a.c.ann.send("POST", &format!("{at}/releases"), Some(json!({ "id": "new-release", "version": "4.2.0", "objects": ["shop"], "environment": "Live", "time": "2026-12-31T10:00:00Z", "commit": "9f2c1e7", "committed": "2026-12-31T08:00:00Z" }))).ok();
    a.c.ann.send("PATCH", &format!("{at}/releases/new-release"), Some(json!({ "status": "taken-back", "back": "2026-12-31T11:00:00Z" }))).ok();
    a.c.ann.send("DELETE", &format!("{at}/releases/new-release"), None).ok();
    // one that's thought about isn't told until it's decided
    let d = Decision { id: "new-decision".into(), number: 9, title: "Send parcels ourselves".into(), context: "It's cheaper".into(), ..Default::default() };
    a.c.ann.open(&a.c.l).does(vec![put(Record::Decision(d.into()))]).ok();
    a.c.ann.open(&a.c.l).does(vec![patch(Kind::Decision, "new-decision", json!({ "status": "rejected" }))]).ok();
    a.c.ann.open(&a.c.l).does(vec![patch(Kind::Decision, "new-decision", json!({ "context": "It isn't cheaper after all" }))]).ok();
    a.c.ann.open(&a.c.l).does(vec![Command::Delete { kind: Kind::Decision, id: "new-decision".into() }]).ok();
    // what people say to each other only has where that is, unless somebody wants the words as well
    let on = a.c.ann.open(&a.c.l).p.model.diagrams.keys().next().unwrap().clone();
    for (id, task) in [("new-comment", false), ("new-task", true)] {
        a.c.ben.send("POST", &format!("{at}/threads"), Some(json!({ "id": id, "anchor": { "diagram": on, "x": 1.0, "y": 2.0 }, "text": "Is that so?" }))).ok();
        if task {
            a.c.ann.send("PATCH", &format!("{at}/threads/{id}"), Some(json!({ "task": { "to": a.c.ben.id, "day": "2027-02-01" } }))).ok();
        }
        a.c.ann.send("PATCH", &format!("{at}/threads/{id}"), Some(json!({ "resolved": true }))).ok();
        a.c.ann.send("DELETE", &format!("{at}/threads/{id}"), None).ok();
    }
    // a rule that's broken from one look to the next, and then kept again
    a.c.s.s.look_at_rules().unwrap();
    let l = a.c.ann.open(&a.c.l).p.model.landscape.id.clone();
    let rule = json!({ "name": "Systems say where they are in the code", "why": "So that nobody has to ask", "severity": "medium", "check": { "kind": "has", "of": { "kinds": ["system"], "objects": ["shop"] }, "needs": ["place"] } });
    a.c.ann.open(&a.c.l).does(vec![patch(Kind::Landscape, &l, json!({ "rules": { "new-violation": rule } }))]).ok();
    a.c.s.s.look_at_rules().unwrap();
    a.c.ann.open(&a.c.l).does(vec![patch(Kind::Landscape, &l, json!({ "rules": { "new-violation": null } }))]).ok();
    a.c.s.s.look_at_rules().unwrap();
    let got = a.got();
    // what something needs is told before it
    let model: Vec<&str> = kinds(&got).into_iter().filter(|k| !["proposal", "review", "release", "decision", "comment", "task", "violation"].contains(&k.split('.').next().unwrap())).collect();
    assert_eq!(model[..10], ["technology", "tag-group", "tag", "domain", "object", "object", "connection", "diagram-group", "diagram", "flow"].map(|f| format!("{f}.created")));
    let d = openapi();
    let at = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/events");
    let write = std::env::var_os("EXCALIPANEL_WRITE").is_some();
    if write {
        std::fs::create_dir_all(&at).unwrap();
    }
    for f in FAMILIES {
        for how in excalipanel_service::hooks::happens(f) {
            let kind = format!("{f}.{how}");
            let id = format!("new-{f}");
            // what breaks a rule has a name of its own
            let mine: Vec<_> = got.iter().filter(|g| g.kind() == kind && (g.json["data"]["id"] == json!(id) || f == "violation" && g.json["data"]["record"]["rule"] == json!(id))).collect();
            // that it's ready is one, and that it's approved is another. Several things can break one rule
            assert!(if f == "violation" { !mine.is_empty() } else { mine.len() == if kind == "proposal.changed" { 2 } else { 1 } }, "{kind}: {}", mine.len());
            let mut v = mine[mine.len() - 1].json.clone();
            fits(&v, &d["webhooks"][f]["post"]["requestBody"]["content"]["application/json"]["schema"]);
            // what's another one each time
            for k in ["user", "to"] {
                if v["data"]["record"][k].is_string() && (k == "user" || f == "task") {
                    v["data"]["record"][k] = json!("person-2");
                }
            }
            for (k, x) in [("organization", "organization-1"), ("landscape", "landscape-1"), ("by", "person-1")] {
                assert!(v["data"][k].is_string());
                v["data"][k] = json!(x);
            }
            let (file, text) = (at.join(format!("{kind}.json")), serde_json::to_string_pretty(&v).unwrap() + "\n");
            if write {
                std::fs::write(&file, &text).unwrap();
            }
            assert_eq!(std::fs::read_to_string(&file).unwrap_or_default(), text, "{kind}: write them anew with EXCALIPANEL_WRITE=1");
        }
    }
    assert!(!write, "written");
}

// ------------------------------------------------------------- what others make of it

/// A program that's stopped along with the test.
struct Running(std::process::Child, std::sync::mpsc::Receiver<String>);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = (self.0.kill(), self.0.wait());
    }
}

impl Running {
    #[track_caller]
    fn says(&self, what: &str) -> String {
        let l = self.1.recv_timeout(Duration::from_secs(20)).unwrap_or_else(|_| panic!("it says nothing of {what}"));
        assert!(l.contains(what), "{l} instead of {what}");
        l
    }
}

fn run(dir: &std::path::Path, line: &str) -> std::process::Command {
    let mut c = std::process::Command::new("sh");
    c.current_dir(dir).args(["-c", line]);
    c
}

/// The other part of the acceptance test of I15: the examples in `examples/webhooks` take real events and check them with the libraries of
/// Standard Webhooks. It gets these libraries first, so it only runs when asked:
///
///     cargo test -p excalipanel-service --test v1_hooks -- --ignored
#[test]
#[ignore = "needs python3, node and a JDK with Maven, and gets packages"]
fn libraries_can_tell() {
    let at = folder("hooks-examples");
    let from = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/webhooks");
    assert!(run(&at, &format!("cp -r '{}'/. .", from.display())).status().unwrap().success());
    let all = [
        ("python", "python3 -m venv venv && venv/bin/pip -q install -r requirements.txt", "exec venv/bin/python receiver.py"),
        ("node", "npm install --silent --no-audit --no-fund", "exec node receiver.js"),
        ("java", "mvn -q compile dependency:build-classpath -Dmdep.outputFile=target/classpath", "exec java -Dstdout.encoding=UTF-8 -Dfile.encoding=UTF-8 -cp target/classes:$(cat target/classpath) Receiver"),
    ];
    let ports: Vec<u16> = all.iter().map(|_| std::net::TcpListener::bind("127.0.0.1:0").unwrap()).collect::<Vec<_>>().iter().map(|l| l.local_addr().unwrap().port()).collect();
    let (r, book) = (Receiver::start(), Arc::new(Book::default()));
    let mut inside: Vec<String> = ports.iter().map(|p| format!("http://127.0.0.1:{p}")).collect();
    inside.push(r.origin.clone());
    let mut c = company_with("hooks-libraries", |c| sending(c, &inside.iter().map(String::as_str).collect::<Vec<_>>(), &book));
    // the libraries look at the clock
    let real = excalidraw_rs::model::now_ms();
    c.s.time.store(real, Ordering::SeqCst);
    c.l = landscape(&c.ann, &c.o);
    let k = c.ann.program(&c.o, "Admin", "admin", &[]);
    let a = Place { c, r, book, k };
    for ((name, prepare, start), port) in all.iter().zip(&ports) {
        let dir = at.join(name);
        assert!(run(&dir, prepare).status().unwrap().success(), "{name} can't be prepared");
        // some are caught first, to be sent as somebody else would
        let (id, secret) = a.hook("/", &["object"], None);
        a.rename(&format!("Caught by {name}"));
        let caught = a.got().remove(0);
        a.c.s.time.store(real - 10 * MINUTE, Ordering::SeqCst);
        a.rename(&format!("Stale by {name}"));
        let stale = a.got().remove(0);
        a.c.s.time.store(real, Ordering::SeqCst);
        let mut child = run(&dir, &format!("{start} {port}")).env("WEBHOOK_SECRET", &secret).stdout(std::process::Stdio::piped()).spawn().unwrap();
        let (out, (send, get)) = (child.stdout.take().unwrap(), std::sync::mpsc::channel());
        std::thread::spawn(move || {
            use std::io::BufRead;
            std::io::BufReader::new(out).lines().map_while(Result::ok).for_each(|l| drop(send.send(l)));
        });
        let it = Running(child, get);
        it.says(&format!("listening on {port}"));
        // the server sends it, and once more by hand
        let to = format!("http://127.0.0.1:{port}");
        a.change(&id, json!({ "url": to })).ok();
        a.rename(&format!("Told to {name}, “ß”"));
        assert_eq!(a.send(), 1);
        let e = a.events("?limit=1").remove(0);
        assert_eq!((e["state"].as_str(), e["status"].as_i64()), (Some("delivered"), Some(204)), "{name}: {e}");
        assert!(it.says("object.changed").contains(&format!("Told to {name}, “ß”")));
        assert_eq!(a.k.send("POST", &format!("/webhooks/{id}/events/{}/resend", text(&e["id"])), None).status, 204);
        assert_eq!(a.send(), 1);
        it.says(&format!("again {}", text(&e["id"])));
        // with the next secret along, whoever has the one before can still tell
        a.k.send("POST", &format!("/webhooks/{id}/secret"), Some(json!({ "hours": 1 }))).ok();
        a.rename(&format!("Both for {name}"));
        assert_eq!(a.send(), 1);
        it.says("object.changed");
        // what isn't from here, isn't as it was, or is too old
        let post = |g: &Got, id: &str, signature: &str, body: &str| {
            let time = g.timestamp.to_string();
            http("POST", &to, &[("webhook-id", id), ("webhook-timestamp", &time), ("webhook-signature", signature)], Some(("application/json", body.as_bytes()))).status
        };
        assert_eq!(post(&caught, &caught.id, &caught.signature, &caught.body), 204, "{name}");
        it.says("object.changed");
        for (g, id, signature, body) in [
            (&caught, caught.id.as_str(), caught.signature.as_str(), caught.body.replace("Caught", "Forged")), (&caught, "evt_other", &caught.signature, caught.body.clone()),
            (&caught, &caught.id, "v1,AAAA", caught.body.clone()), (&stale, &stale.id, &stale.signature, stale.body.clone()),
        ] {
            assert_eq!(post(g, id, signature, &body), 400, "{name}");
            it.says("refused");
        }
        a.k.send("DELETE", &format!("/webhooks/{id}"), None);
        println!("{name}: verified, forged and stale ones refused, and a second one told from the first");
    }
    let _ = std::fs::remove_dir_all(&at);
}
