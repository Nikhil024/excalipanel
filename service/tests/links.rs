//! Links: who makes them, and when they work (S02, S04, S05, and what S06 needs of the server).

mod support;
use excalidraw_rs::architecture::shared::Deed;
use excalidraw_rs::architecture::*;
use excalipanel_service::links::{SESSION, TRIES, WINDOW};
use serde_json::{Value, json};
use support::*;

struct Acme {
    s: Server,
    o: Id,
    l: Id,
    ann: User,
    ben: User,
    cleo: User,
    dan: User,
}

fn acme(name: &str) -> Acme {
    let s = Server::start(name);
    let [ann, ben, cleo, dan] = ["Ann", "Ben", "Cleo", "Dan"].map(|n| s.user(n));
    let o = ann.organization("Acme");
    let l = ann.landscape(&o);
    s.join(&o, &ben, "editor", "edit");
    s.join(&o, &cleo, "viewer", "view");
    let a = Acme { s, o, l, ann, ben, cleo, dan };
    a.settings(json!({ "links": true }));
    a
}

impl Acme {
    fn settings(&self, v: Value) {
        self.ann.send("PATCH", &format!("/organizations/{}", self.o), Some(json!({ "settings": v }))).ok();
    }

    fn links(&self) -> String {
        format!("/landscapes/{}/links", self.l)
    }

    /// Makes a link, and gives its id and its secret part.
    fn link(&self, v: Value) -> (Id, String) {
        let v = self.ann.send("POST", &self.links(), Some(v)).ok();
        (v["link"]["id"].as_str().unwrap().into(), token(&v))
    }

    fn change(&self, id: &str, v: Value) -> Answer {
        self.ann.send("PATCH", &format!("{}/{id}", self.links()), Some(v))
    }

    fn visit(&self, token: &str, path: &str) -> Answer {
        visit(&self.s, token, path, None)
    }

    fn enter(&self, token: &str, password: &str, from: &str) -> Answer {
        let body = json!({ "password": password }).to_string();
        http("POST", &format!("{}/view/{token}/password", self.s.address), &[("x-forwarded-for", from)], Some(("application/json", body.as_bytes())))
    }
}

fn token(v: &Value) -> String {
    let a = v["address"].as_str().unwrap();
    a.split("/view/").nth(1).unwrap().split('#').next().unwrap().into()
}

fn visit(s: &Server, token: &str, path: &str, session: Option<&str>) -> Answer {
    let h: Vec<(&str, &str)> = session.map(|x| ("x-excalipanel-link", x)).into_iter().collect();
    http("GET", &format!("{}/view/{token}{path}", s.address), &h, None)
}

fn landscape() -> Value {
    json!({ "what": { "kind": "landscape" } })
}

/// S02: whoever may share makes links, and nobody else does anything with them.
#[test]
fn only_those_who_may_share_have_to_do_with_links() {
    let a = acme("who");
    let (id, t) = a.link(landscape());
    let one = format!("{}/{id}", a.links());
    let ways: [(&str, &str, Option<Value>); 6] = [
        ("GET", &a.links(), None),
        ("POST", &a.links(), Some(landscape())),
        ("PATCH", &one, Some(json!({ "name": "Mine" }))),
        ("POST", &format!("{one}/rotate"), None),
        ("POST", &format!("{one}/view"), Some(json!({}))),
        ("DELETE", &one, None),
    ];
    // an editor only once the organization lets them, a viewer never, and somebody else isn't told that it's there
    for (u, status) in [(&a.ben, 403), (&a.cleo, 403), (&a.dan, 404)] {
        for (m, p, b) in &ways {
            assert_eq!(u.send(m, p, b.clone()).status, status, "{m} {p}");
        }
        assert_eq!(u.send("DELETE", &a.links(), None).status, status);
    }
    a.settings(json!({ "editorsShare": true }));
    a.ann.send("PATCH", &format!("/organizations/{}/members/{}", a.o, a.cleo.id), Some(json!({ "everywhere": "edit" }))).ok();
    assert_eq!(a.cleo.send("POST", &a.links(), Some(landscape())).status, 403, "a viewer doesn't get to by a grant");
    let v = a.ben.send("POST", &a.links(), Some(landscape())).ok();
    assert_eq!(v["link"]["madeBy"], "Ben");
    let l = a.ben.get(&a.links()).ok();
    assert_eq!((l["on"].as_bool(), l["links"].as_array().unwrap().len()), (Some(true), 2));
    // having a link gives no right to anything else, and nobody signs in with one
    for path in [format!("/api/landscapes/{}/project", a.l), format!("/api{}", a.links())] {
        for h in [("authorization", format!("Bearer {t}")), ("cookie", format!("excalipanel-session={t}")), ("x-excalipanel-link", t.clone())] {
            assert_eq!(http("GET", &format!("{}{path}", a.s.address), &[(h.0, &h.1)], None).status, 401);
        }
    }
    // a link of another landscape isn't found by way of this one
    let other = a.ann.landscape(&a.o);
    for (m, p) in [("PATCH", ""), ("POST", "/rotate"), ("POST", "/view"), ("DELETE", "")] {
        assert_eq!(a.ann.send(m, &format!("/landscapes/{other}/links/{id}{p}"), Some(json!({}))).status, 404);
    }
    assert_eq!(a.visit(&t, "/model").status, 200);
}

/// S02: a rename gets to a link that's open, and nothing tells who did it.
#[test]
fn a_link_follows_what_changes() {
    let a = acme("follows");
    let (_, t) = a.link(landscape());
    let e = a.s.watch(&t, None);
    let print = e.wait("ready")["print"].clone();
    assert_eq!(a.visit(&t, "/model").ok()["print"], print);
    let c = a.ben.open(&a.l);
    c.does(rename(&c.id("Shop"), "Corner shop")).ok();
    let new = e.wait("changed");
    assert_eq!(new.as_object().unwrap().keys().collect::<Vec<_>>(), ["print"], "nothing else is told");
    let m = a.visit(&t, "/model");
    assert_eq!(m.json["print"], new["print"]);
    assert!(m.text.contains("Corner shop") && !m.text.contains("\"Shop\""));
    // ids are of any letters, so only a whole word is somebody
    assert!(!m.text.split(|c: char| !c.is_alphanumeric() && c != '-' && c != '_').any(|w| w == "Ben"));
    // something that no link shows isn't even mentioned
    let c = a.ben.open(&a.l);
    let object = c.id("Corner shop");
    c.does(vec![patch(Kind::Object, &object, json!({ "externalId": "SAP-17", "locked": false }))]).ok();
    c.user.open(&a.l).ask(Deed::KeepVersion { id: None, name: "Quiet".into(), notes: String::new() }).ok();
    c.user.open(&a.l).ask(Deed::NewDraft { id: None, name: "Quiet".into(), description: String::new() }).ok();
    for n in ["presence", "thread", "notice", "comment"] {
        a.s.s.hub.tell(&a.l, n, json!({ "name": "Ben", "text": "Quiet" }), None);
    }
    assert!(e.is_quiet());
}

/// S02: revoking closes everything at once: what's asked for, pictures, and what's listened to.
#[test]
fn revoking_closes_everything() {
    let a = acme("revoke");
    let (id, t) = a.link(landscape());
    let (_, other) = a.link(landscape());
    let d = a.visit(&t, "/about").ok()["start"]["diagram"].as_str().unwrap().to_string();
    let paths = ["/about".to_string(), "/model".into(), format!("/diagrams/{d}"), format!("/diagrams/{d}?dark"), "/events".into()];
    for p in &paths[..4] {
        let r = a.visit(&t, p);
        assert_eq!((r.status, r.header("cache-control")), (200, Some("no-store")), "{p}");
    }
    let (e, still) = (a.s.watch(&t, None), a.s.watch(&other, None));
    e.wait("ready");
    still.wait("ready");
    assert_eq!(a.ann.send("DELETE", &format!("{}/{id}", a.links()), None).status, 204);
    e.wait("closed");
    assert_eq!(e.next().0, "end");
    for p in &paths {
        let r = a.visit(&t, p);
        assert_eq!((r.status, &r.json["error"]), (404, &json!("unknown")), "{p}");
    }
    // the same as for one that never was
    assert_eq!(a.visit(&t, "/model").json, a.visit("nothing-like-it", "/model").json);
    assert!(still.is_quiet(), "another link goes on");
    assert_eq!(a.visit(&other, "/model").status, 200);
    assert_eq!(a.ann.send("DELETE", &format!("{}/{id}", a.links()), None).status, 404);
    // and all of them together
    a.ann.send("DELETE", &a.links(), None);
    still.wait("closed");
    assert_eq!(a.visit(&other, "/model").status, 404);
}

/// S02: the organization turns links off, which closes them all, and nobody makes new ones.
#[test]
fn an_organization_turns_links_off() {
    let a = acme("off");
    let (id, t) = a.link(landscape());
    let e = a.s.watch(&t, None);
    e.wait("ready");
    a.settings(json!({ "links": false }));
    e.wait("closed");
    for p in ["/about", "/model", "/diagrams/x", "/events"] {
        assert_eq!(a.visit(&t, p).status, 404, "{p}");
    }
    assert_eq!(a.enter(&t, "whatever it is", "1.1.1.1").status, 404);
    assert_eq!(a.ann.send("POST", &a.links(), Some(landscape())).status, 403);
    assert_eq!(a.ann.send("POST", &format!("{}/{id}/rotate", a.links()), None).status, 403);
    // they're still listed, so that they can be revoked
    let l = a.ann.get(&a.links()).ok();
    assert_eq!((&l["on"], &l["links"][0]["state"]), (&json!(false), &json!("off")));
    // they're as they were once links are turned on again
    a.settings(json!({ "links": true }));
    assert_eq!(a.visit(&t, "/model").status, 200);
    // it's off to begin with
    let new = a.ann.organization("New");
    let l = a.ann.landscape(&new);
    assert_eq!(a.ann.send("POST", &format!("/landscapes/{l}/links"), Some(landscape())).status, 403);
    // a landscape that's deleted takes its links along
    let e = a.s.watch(&t, None);
    e.wait("ready");
    a.ann.send("DELETE", &format!("/landscapes/{}", a.l), None);
    e.wait("closed");
    assert_eq!(a.visit(&t, "/model").status, 404);
}

/// S02: the address is shown once, isn't kept, and can be made anew.
#[test]
fn an_address_is_shown_once() {
    let a = acme("once");
    let v = a.ann.send("POST", &a.links(), Some(json!({ "what": { "kind": "landscape" }, "name": "For the auditors" }))).ok();
    let (id, t) = (v["link"]["id"].as_str().unwrap().to_string(), token(&v));
    assert!(t.len() > 40 && v["embed"].as_str().unwrap().contains(&format!("/embed/{t}")));
    let l = a.ann.get(&a.links());
    assert!(!l.text.contains(&t) && l.text.contains("For the auditors"));
    a.s.s.store.db().execute_batch("PRAGMA wal_checkpoint(TRUNCATE)").unwrap();
    let kept = std::fs::read(a.s.data.join("server.db")).unwrap();
    let there = |w: &str| kept.windows(w.len()).any(|x| x == w.as_bytes());
    assert!(!there(&t) && there("For the auditors"));
    let e = a.s.watch(&t, None);
    e.wait("ready");
    let new = token(&a.ann.send("POST", &format!("{}/{id}/rotate", a.links()), None).ok());
    e.wait("closed");
    assert_eq!((a.visit(&t, "/model").status, a.visit(&new, "/model").status), (404, 200));
}

/// S02: a link can be for some time only, and says so when that's over.
#[test]
fn a_link_can_end() {
    let a = acme("ends");
    assert_eq!(a.ann.send("POST", &a.links(), Some(json!({ "what": { "kind": "landscape" }, "ends": START - 1 }))).status, 400);
    let (id, t) = a.link(json!({ "what": { "kind": "landscape" }, "ends": START + DAY }));
    assert_eq!(a.visit(&t, "/model").status, 200);
    a.s.pass(DAY);
    let r = a.visit(&t, "/model");
    assert_eq!((r.status, &r.json["error"]), (410, &json!("ended")));
    assert!(!r.text.contains("Checkout"));
    assert_eq!(a.ann.get(&a.links()).ok()["links"][0]["state"], "ended");
    a.change(&id, json!({ "ends": null })).ok();
    assert_eq!(a.visit(&t, "/model").status, 200);
}

/// S04: a link to a version stays as it is, and never shows how things are now.
#[test]
fn a_version_stays_as_it_is() {
    let a = acme("version");
    a.ann.open(&a.l).ask(Deed::KeepVersion { id: None, name: "Q4".into(), notes: "Not for others".into() }).ok();
    let v = a.ann.open(&a.l).p.versions[0].id.clone();
    let (_, t) = a.link(json!({ "what": { "kind": "landscape" }, "source": { "kind": "version", "id": v } }));
    let (_, live) = a.link(landscape());
    let was = a.visit(&t, "/model");
    let e = a.s.watch(&t, None);
    e.wait("ready");
    assert_eq!((&was.json["label"]["kind"], &was.json["label"]["name"]), (&json!("version"), &json!("Q4")));
    assert!(!was.text.contains("Not for others"));
    let c = a.ann.open(&a.l);
    c.does(rename(&c.id("Shop"), "Corner shop")).ok();
    assert!(e.is_quiet());
    assert_eq!(a.visit(&t, "/model").json, was.json);
    assert!(a.visit(&live, "/model").text.contains("Corner shop"));
    // a new name for it is told
    a.ann.open(&a.l).ask(Deed::DescribeVersion { version: v.clone(), name: "Winter".into(), notes: String::new() }).ok();
    e.wait("changed");
    assert_eq!(a.visit(&t, "/model").json["label"]["name"], "Winter");
    a.ann.open(&a.l).ask(Deed::DeleteVersion { version: v.clone() }).ok();
    e.wait("closed");
    let d = was.json["start"]["diagram"].as_str().unwrap();
    for p in ["/about", "/model", &format!("/diagrams/{d}"), "/events"] {
        let r = a.visit(&t, p);
        assert_eq!((r.status, &r.json["error"]), (410, &json!("gone")), "{p}");
        assert!(r.text.contains("deleted") && !r.text.contains("shop") && !r.text.contains("Winter"));
    }
    assert_eq!(a.visit(&live, "/model").status, 200, "each link is by itself");
    // nobody makes one for what isn't there
    assert_eq!(a.ann.send("POST", &a.links(), Some(json!({ "what": { "kind": "landscape" }, "source": { "kind": "version", "id": v } }))).status, 400);
}

/// S04: a link to a proposal shows that and nothing else, for as long as it's worked on.
#[test]
fn a_proposal_is_shown_while_its_open() {
    let a = acme("draft");
    let draft = |name: &str| {
        a.ann.open(&a.l).ask(Deed::NewDraft { id: None, name: name.into(), description: "Only for us".into() }).ok();
        a.ann.open(&a.l).p.drafts.iter().find(|d| d.name == name).unwrap().id.clone()
    };
    let change = |d: &Id, to: &str| {
        let c = a.ann.open(&a.l);
        c.ask(Deed::Change { draft: Some(d.clone()), label: "Rename".into(), commands: rename(&c.id("Bank"), to) }).ok();
    };
    let link = |d: &Id| a.link(json!({ "what": { "kind": "landscape" }, "source": { "kind": "draft", "id": d } })).1;
    let gone = |t: &str| {
        let r = a.visit(t, "/model");
        assert_eq!((r.status, &r.json["error"]), (410, &json!("gone")));
        assert!(!r.text.contains("Bank") && !r.text.contains("Shop") && !r.text.contains("Split"), "{}", r.text);
    };
    let (merged, aside, deleted) = (draft("Split it"), draft("Put aside"), draft("Drop it"));
    let (m, x, d) = (link(&merged), link(&aside), link(&deleted));
    let (_, live) = a.link(landscape());
    let e = a.s.watch(&m, None);
    e.wait("ready");
    change(&merged, "Two banks");
    e.wait("changed");
    let v = a.visit(&m, "/model");
    assert_eq!(v.json["label"], json!({ "kind": "proposal", "name": "Split it" }));
    assert!(v.text.contains("Two banks") && !v.text.contains("Only for us") && !v.text.contains("Ann"));
    assert!(!a.visit(&live, "/model").text.contains("Two banks") && !a.visit(&x, "/model").text.contains("Two banks"));
    let c = a.ann.open(&a.l);
    let of = c.p.drafts.iter().find(|x| x.id == merged).unwrap().revision;
    c.ask(Deed::Merge { id: None, draft: merged.clone(), choices: vec![], reviewed: (c.p.revision, of) }).ok();
    e.wait("closed");
    gone(&m);
    assert!(a.visit(&live, "/model").text.contains("Two banks"), "it's how things are now, for those who may see that");
    a.ann.open(&a.l).ask(Deed::ArchiveDraft { draft: aside.clone(), archived: true }).ok();
    gone(&x);
    a.ann.open(&a.l).ask(Deed::ArchiveDraft { draft: aside, archived: false }).ok();
    assert_eq!(a.visit(&x, "/model").status, 200, "it's worked on again");
    a.ann.open(&a.l).ask(Deed::DeleteDraft { draft: deleted }).ok();
    gone(&d);
    let states: Vec<Value> = a.ann.get(&a.links()).ok()["links"].as_array().unwrap().iter().map(|l| l["state"].clone()).collect();
    assert_eq!(states.iter().filter(|s| **s == "gone").count(), 2);
}

/// S05: before the password nothing is told, not even what it's called, and a new password ends what was let in with the old one.
#[test]
fn a_password_comes_first() {
    let a = acme("password");
    let v = a.ann.send("POST", &a.links(), Some(json!({ "what": { "kind": "landscape" }, "password": "correct horse", "hosts": ["https://wiki.example.com"] }))).ok();
    let (id, t) = (v["link"]["id"].as_str().unwrap().to_string(), token(&v));
    assert!(!v["embed"].as_str().unwrap().contains("Checkout"), "the code for a page doesn't say it either");
    assert_eq!((&v["link"]["password"], v.to_string().contains("horse"), v.to_string().contains("argon2")), (&json!(true), false, false));
    for p in ["", "/about", "/model", "/diagrams/x", "/events"] {
        let r = a.visit(&t, p);
        assert_eq!(r.status, if p.is_empty() { 200 } else { 401 }, "{p}");
        for w in ["Checkout", "Shop", "Commerce", "Acme"] {
            assert!(!r.text.contains(w) && !format!("{:?}", r.headers).contains(w), "{p}: {w}");
        }
    }
    let r = a.enter(&t, "wrong horse", "1.1.1.1");
    assert_eq!((r.status, &r.json["error"], r.header("cache-control")), (401, &json!("wrong-password"), Some("no-store")));
    let r = a.enter(&t, "correct horse", "1.1.1.1");
    let s = r.clone().ok()["session"].as_str().unwrap().to_string();
    assert_eq!(r.header("set-cookie"), None);
    let m = visit(&a.s, &t, "/model", Some(&s));
    assert!(m.status == 200 && m.text.contains("Checkout example"));
    assert_eq!(visit(&a.s, &t, "/model", Some("something else")).status, 401);
    // it's for this link only
    let (_, other) = a.link(json!({ "what": { "kind": "landscape" }, "password": "correct horse" }));
    assert_eq!(visit(&a.s, &other, "/model", Some(&s)).status, 401);
    let e = a.s.watch(&t, Some(&s));
    e.wait("ready");
    a.change(&id, json!({ "password": "battery staple" })).ok();
    e.wait("closed");
    assert_eq!(visit(&a.s, &t, "/model", Some(&s)).status, 401);
    assert_eq!(a.enter(&t, "correct horse", "1.1.1.1").status, 401);
    let s = a.enter(&t, "battery staple", "1.1.1.1").ok()["session"].as_str().unwrap().to_string();
    // it ends by itself
    a.s.pass(SESSION - 1);
    assert_eq!(visit(&a.s, &t, "/model", Some(&s)).status, 200);
    a.s.pass(1);
    assert_eq!(visit(&a.s, &t, "/model", Some(&s)).status, 401);
    // and with a new address
    let s = a.enter(&t, "battery staple", "1.1.1.1").ok()["session"].as_str().unwrap().to_string();
    let new = token(&a.ann.send("POST", &format!("{}/{id}/rotate", a.links()), None).ok());
    assert_eq!(visit(&a.s, &new, "/model", Some(&s)).status, 401);
    // without one it's open, and other changes leave it as it is
    a.change(&id, json!({ "name": "Other" })).ok();
    assert_eq!(a.visit(&new, "/model").status, 401);
    a.change(&id, json!({ "password": null })).ok();
    assert_eq!(a.visit(&new, "/model").status, 200);
    assert_eq!(a.enter(&new, "battery staple", "1.1.1.1").status, 404, "there's none to enter");
    assert_eq!(a.change(&id, json!({ "password": "short" })).status, 400);
}

/// S05: only so many tries, whoever makes them, and also if they're all made at once.
#[test]
fn tries_are_limited() {
    let a = acme("tries");
    let (_, t) = a.link(json!({ "what": { "kind": "landscape" }, "password": "correct horse" }));
    let (_, other) = a.link(json!({ "what": { "kind": "landscape" }, "password": "correct horse" }));
    let statuses: Vec<u16> = std::thread::scope(|s| {
        let all: Vec<_> = (0..12).map(|i| s.spawn({ let (a, t) = (&a, &t); move || a.enter(t, &format!("guess {i}"), "2.2.2.2").status })).collect();
        all.into_iter().map(|h| h.join().unwrap()).collect()
    });
    assert_eq!(statuses.iter().filter(|s| **s == 401).count(), TRIES);
    assert_eq!(statuses.iter().filter(|s| **s == 429).count(), 12 - TRIES);
    // the right one isn't let in either, so nobody finds out that it was right
    assert_eq!(a.enter(&t, "correct horse", "2.2.2.2").status, 429);
    // what somebody says that they come from doesn't count, only what the proxy adds
    assert_eq!(a.enter(&t, "correct horse", "9.9.9.9, 2.2.2.2").status, 429);
    // somebody else isn't kept out by it, and another link isn't either
    assert_eq!(a.enter(&t, "correct horse", "3.3.3.3").status, 200);
    assert_eq!(a.enter(&other, "correct horse", "2.2.2.2").status, 200);
    // many addresses of the same line count as one
    for i in 0..TRIES {
        assert_eq!(a.enter(&t, "no", &format!("2001:db8:1:2::{i}")).status, 401);
    }
    assert_eq!(a.enter(&t, "no", "2001:db8:1:2:ffff::1").status, 429);
    // from everywhere together there's a limit too
    let mut last = 0;
    for i in 0..70 {
        last = a.enter(&t, "no", &format!("4.4.4.{i}")).status;
    }
    assert_eq!(last, 429);
    a.s.pass(WINDOW);
    assert_eq!(a.enter(&t, "correct horse", "2.2.2.2").status, 200);
}

/// S05: a password is in no address, no log and no database, and no answer repeats it.
#[test]
fn passwords_are_nowhere() {
    let a = acme("nowhere");
    let secret = "correct horse battery";
    let (id, t) = a.link(json!({ "what": { "kind": "landscape" }, "password": secret }));
    a.enter(&t, secret, "1.1.1.1").ok();
    a.enter(&t, "almost right one", "1.1.1.1");
    a.s.s.store.db().execute_batch("PRAGMA wal_checkpoint(TRUNCATE)").unwrap();
    let kept = String::from_utf8_lossy(&std::fs::read(a.s.data.join("server.db")).unwrap()).into_owned();
    assert!(!kept.contains(secret) && !kept.contains("almost right one") && kept.contains("$argon2id$"));
    // requests that make no sense aren't repeated either
    let odd = [json!({ "password": [secret] }), json!({ "passwort": secret }), json!({ "password": { secret: 1 } }), json!({ "what": secret, "password": secret })];
    for v in odd {
        for r in [a.change(&id, v.clone()), a.ann.send("POST", &a.links(), Some(v.clone())), http("POST", &format!("{}/view/{t}/password", a.s.address), &[], Some(("application/json", v.to_string().as_bytes())))] {
            // the last one is fine for the visitor, who may send more than is looked at
            assert!((r.status >= 400 || r.json["session"].is_string() && v["password"] == secret) && !r.text.contains(secret), "{}", r.text);
        }
    }
    // it can't be given in the address
    assert_eq!(a.visit(&t, &format!("/model?password={}", secret.replace(' ', "%20"))).status, 401);
}

/// S06: only pages that were allowed can have a link in a frame, and nothing else gets into the header.
#[test]
fn only_allowed_pages_have_it_in_a_frame() {
    let a = acme("frames");
    let policy = |t: &str, p: &str| {
        let r = http("GET", &format!("{}/{p}/{t}", a.s.address), &[], None);
        assert_eq!(r.status, 200);
        let c = r.header("content-security-policy").unwrap().to_string();
        assert!(c.contains("default-src 'none'") && c.contains("script-src 'self';") && !c.contains("unsafe"));
        c.split("frame-ancestors ").nth(1).unwrap().to_string()
    };
    let (id, t) = a.link(landscape());
    assert_eq!((policy(&t, "view"), policy(&t, "embed"), policy("nothing", "embed")), ("'none'".into(), "'none'".into(), "'none'".into()));
    a.change(&id, json!({ "hosts": ["https://Wiki.example.com/", "https://*.atlassian.net", "http://localhost:3000", "https://wiki.example.com"] })).ok();
    let all = "https://wiki.example.com https://*.atlassian.net http://localhost:3000";
    assert_eq!((policy(&t, "view"), policy(&t, "embed")), (all.into(), all.into()));
    let odd = [
        "*", "https://*", "https://*.com", "https:", "http://wiki.example.com", "wiki.example.com", "https://a.example.com https://b.example.com", "https://a.example.com; script-src *",
        "https://a.example.com/path", "https://a.example.com\r\nx: y", "'self'", "data:", "https://a_b.example.com", "https://a.example.com:99999", "https://user@example.com", "https://*.*.example.com", "https://ex\u{e4}mple.com",
    ];
    for h in odd {
        assert_eq!(a.change(&id, json!({ "hosts": [h] })).status, 400, "{h}");
    }
    assert_eq!(policy(&t, "view"), all, "it's as before");
    // turned off or revoked, nobody has it in a frame
    a.settings(json!({ "links": false }));
    assert_eq!(policy(&t, "view"), "'none'");
}

/// S02: links are in the database that's kept, and still work after a restart.
#[test]
fn links_outlast_a_restart() {
    let a = acme("restart");
    let (_, t) = a.link(json!({ "what": { "kind": "landscape" }, "password": "correct horse" }));
    let s = a.enter(&t, "correct horse", "1.1.1.1").ok()["session"].as_str().unwrap().to_string();
    let before = visit(&a.s, &t, "/model", Some(&s)).ok();
    let again = Server::with(a.s.data.clone(), |_| {});
    assert_eq!(visit(&again, &t, "/model", Some(&s)).ok(), before);
    assert_eq!(visit(&again, &t, "/model", None).status, 401);
}

/// S02: what's asked for has to make sense.
#[test]
fn odd_links_arent_made() {
    let a = acme("odd");
    let p = a.ann.open(&a.l);
    let root = p.p.model.domains.values().next().unwrap().root.clone();
    let odd = [
        json!({}),
        json!({ "what": { "kind": "diagram", "id": "nope" } }),
        json!({ "what": { "kind": "object", "id": root } }),
        json!({ "what": { "kind": "landscape" }, "surprise": true }),
        json!({ "what": { "kind": "landscape" }, "source": { "kind": "draft", "id": "nope" } }),
        json!({ "what": { "kind": "landscape" }, "view": { "diagram": "nope" } }),
    ];
    for v in odd {
        assert_eq!(a.ann.send("POST", &a.links(), Some(v.clone())).status, 400, "{v}");
    }
    assert_eq!(a.ann.get(&a.links()).ok()["links"], json!([]));
}
