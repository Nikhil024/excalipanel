//! What somebody found who tried to break single sign-on and the log without having written them. Each test is a way in, out or around that there was.

mod support;
use excalidraw_rs::architecture::Id;
use excalidraw_rs::model::new_id;
use excalipanel_service::stream;
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::sync::Arc;
use std::time::{Duration, Instant};
use support::company::{Company, company, company_with};
use support::receiver::*;
use support::saml::*;
use support::*;

fn says(c: &Company, idp: &SamlIdp, name: &str) -> Says {
    idp.says(&c.s, &c.o, &format!("{}@example.com", name.to_lowercase()), name)
}

fn sso(c: &Company, v: Value) -> Answer {
    c.ann.send("PATCH", &c.at("/sso"), Some(v))
}

fn rules(groups: Value) -> Value {
    json!({ "rules": { "days": 7, "join": true, "role": "viewer", "everywhere": "view", "groups": groups } })
}

fn log(c: &Company, q: &str) -> Vec<Value> {
    c.ann.get(&c.at(&format!("/audit{q}"))).ok()["entries"].as_array().unwrap().clone()
}

fn comes(c: &Company, x: &Says) -> Result<Id, u16> {
    c.s.by_sso(&c.o, x).map(|u| u.id).map_err(|e| e.status)
}

fn sent(c: &Company, xml: &str, relay: &str) -> (u16, Duration) {
    use base64::Engine;
    let form = serde_urlencoded::to_string([("SAMLResponse", base64::engine::general_purpose::STANDARD.encode(xml)), ("RelayState", relay.into())]).unwrap();
    let begun = Instant::now();
    let a = http("POST", &format!("{}/saml/{}/acs", c.s.address, c.o), &[], Some(("application/x-www-form-urlencoded", form.as_bytes())));
    (a.status, begun.elapsed())
}

/// A small XML that would take gigabytes is refused before it's read, by whomever and wherever it comes.
#[test]
fn a_small_answer_doesnt_take_all_memory() {
    let peak = || {
        let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
        s.lines().find_map(|l| l.strip_prefix("VmRSS:")?.split_whitespace().next()?.parse::<u64>().ok()).unwrap_or(0) / 1024
    };
    let c = company("bomb");
    c.with_sso();
    let names: String = (0..30_000).map(|i| format!(" xmlns:a{i:x}=\"b\"")).collect();
    let tangled = format!("<r{names}>{}</r>", "<a xmlns:z=\"c\"/>".repeat(28_000));
    let wide = format!("<r{}/>", (0..60_000).map(|i| format!(" a{i:05x}=\"\"")).collect::<String>());
    let deep = format!("{}{}", "<a>".repeat(50_000), "</a>".repeat(50_000));
    let spread = format!("<r>{}</r>", (0..60).fold(String::new(), |s, i| format!("<a{}>{s}</a>", (0..19).map(|k| format!(" xmlns:b{i}_{k}=\"c\"")).collect::<String>())));
    let before = peak();
    for xml in [&tangled, &wide, &deep, &spread] {
        // to nobody's question, and to a real one
        for relay in ["nothing".to_string(), c.s.set_out(&format!("/sign-in/saml/{}", c.o), "").unwrap().relay] {
            let (status, took) = sent(&c, xml, &relay);
            assert!(status < 500 && took < Duration::from_secs(4), "{status} {took:?}");
        }
        assert_eq!(c.ann.send("PUT", &c.at("/sso/next"), Some(json!({ "metadata": xml }))).status, 400);
    }
    assert!(peak() < before + 300, "{before} MB, and then {} MB", peak());
}

/// Whoever hangs up right after asking is in the log all the same.
#[test]
fn hanging_up_hides_nothing() {
    let c = company("hang-up");
    let member = c.at(&format!("/members/{}", c.cleo.id));
    let one = |q: &str| c.s.s.store.db().query_row(q, [], |r| r.get::<_, i64>(0)).unwrap();
    let role = || c.s.s.store.db().query_row("SELECT role FROM members WHERE user = ?", [&c.cleo.id], |r| r.get::<_, String>(0)).unwrap();
    let mut done = 0;
    for i in 0..60 {
        // it isn't done if it didn't even arrive, so it's always the other one that's asked for
        let to = if role() == "viewer" { "admin" } else { "viewer" };
        let before = one("SELECT count(*) FROM audit WHERE action = 'member.changed'");
        let body = format!("{{\"role\":\"{to}\"}}");
        let mut s = std::net::TcpStream::connect(c.s.address.trim_start_matches("http://")).unwrap();
        s.set_nodelay(true).unwrap();
        s.write_all(format!("PATCH /api{member} HTTP/1.1\r\nhost: x\r\nauthorization: Bearer {}\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{body}", c.ann.token, body.len()).as_bytes()).unwrap();
        std::thread::sleep(Duration::from_millis(i % 6));
        let _ = s.shutdown(std::net::Shutdown::Both);
        drop(s);
        std::thread::sleep(Duration::from_millis(120));
        if role() == to {
            done += 1;
            assert_eq!(one("SELECT count(*) FROM audit WHERE action = 'member.changed'"), before + 1, "after {} ms", i % 6);
        }
    }
    assert!(done > 5, "{done}");
}

/// Strangers don't fill the log, and have no words in it. What's sent doesn't keep anything out of it either.
#[test]
fn the_log_is_nobodys_to_write() {
    let c = company("fill");
    let count = |c: &Company| c.s.s.store.db().query_row("SELECT count(*), max(length(details)) FROM audit WHERE organization = ?", [&c.o], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))).unwrap();
    let many: serde_json::Map<String, Value> = (0..4000).map(|i| (format!("k{i}"), json!(1))).collect();
    let before = count(&c).0;
    for _ in 0..30 {
        assert_eq!(c.eve.send("POST", &c.at("/invitations"), Some(json!({ "name": "Ann is a thief", "settings": many }))).status, 422);
        assert_eq!(c.ben.send("POST", &c.at("/invitations"), Some(json!({ "name": "Ann is a thief", "settings": many }))).status, 422);
    }
    assert_eq!(count(&c).0, before + 2, "once for each of them");
    assert!(count(&c).1 < 9000, "and never long");
    assert_eq!(log(&c, "?actor=outsider")[0]["details"], json!({}));
    c.with_sso();
    let before = count(&c).0;
    for i in 0..20 {
        let a = c.s.set_out(&format!("/sign-in/saml/{}", c.o), "").unwrap();
        let no = format!("<samlp:Response xmlns:samlp=\"{PROTOCOL}\" ID=\"_1\" Version=\"2.0\"><samlp:Status><samlp:StatusCode Value=\"x:Denied\"/><samlp:StatusMessage>Account of ben@example.com was disabled for theft, case {i}</samlp:StatusMessage></samlp:Status></samlp:Response>");
        let (b, _) = c.s.bring(&c.o, &no, &a);
        assert!(b.text.contains(&format!("case {i}")), "whoever is refused reads it");
    }
    assert_eq!(count(&c).0, before + 1);
    assert_eq!(log(&c, "?action=session.refused")[0]["details"]["why"], "The identity provider said no.");
    // blanks after it, or no length at all
    let auth = format!("Bearer {}", c.ann.token);
    let pad = " ".repeat(70_000);
    let patch = |path: String, body: &str| http("PATCH", &format!("{}/api{path}", c.s.address), &[("authorization", &auth)], Some(("application/json", format!("{body}{pad}").as_bytes()))).status;
    assert_eq!(patch(c.at(""), r#"{"settings":{"auditDays":30,"links":true}}"#), 200);
    assert_eq!(patch(c.at(&format!("/members/{}", c.ben.id)), r#"{"role":"admin"}"#), 204);
    assert_eq!(patch(c.at("/sso"), &rules(json!([])).to_string()), 200);
    let d = |a: &str| log(&c, &format!("?action={a}"))[0]["details"].clone();
    assert_eq!(d("organization.changed")["settings"], json!({ "auditDays": 30, "links": true }));
    assert_eq!((d("member.changed")["role"].clone(), d("member.changed")["was"]["role"].clone()), (json!("admin"), json!("editor")));
    assert_eq!(d("sso.changed")["rules"]["join"], true);
    // only what's different now, whatever was sent
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "auditDays": 30, "ai": true } }))).ok();
    assert_eq!(d("organization.changed")["settings"], json!({ "ai": true }));
}

/// Dan is in two organizations and comes in by the provider of one. What's his in the other isn't there.
#[test]
fn single_sign_on_ends_at_its_organization() {
    let c = company("alone");
    let idp = c.with_sso();
    c.s.join(&c.o, &c.dan, "viewer", "view");
    let l = c.dan.landscape(&c.other);
    c.dan.send("PATCH", &format!("/organizations/{}", c.other), Some(json!({ "settings": { "assistants": "write" } }))).ok();
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "assistants": "write" } }))).ok();
    for (o, name) in [(&c.other, "Helper of Other"), (&c.o, "Helper of Acme")] {
        let new = excalipanel_service::keys::NewKey { name: name.into(), level: excalipanel_service::keys::Level::Read, landscapes: None, days: None };
        c.s.s.add_assistant(o, &c.dan.id, &new).unwrap();
    }
    c.s.s.store.db().execute_batch(&format!("INSERT INTO threads (id, landscape, revision, anchor, about, category, created) VALUES ('t1','{l}',1,'{{}}','x','question',1);
        INSERT INTO threads (id, landscape, revision, anchor, about, category, created) VALUES ('t2','{}',1,'{{}}','x','question',1);
        INSERT INTO notices (id, user, landscape, thread, message, kind, by, created) VALUES ('n1','{d}','{l}','t1','t1','mention','{e}',1), ('n2','{d}','{}','t2','t2','mention','{e}',1);", c.l, c.l, d = c.dan.id, e = c.eve.id)).unwrap();
    let third = c.eve.organization("Third");
    c.s.s.store.db().execute("INSERT INTO join_requests (id, organization, user, words, created) VALUES ('j1', ?, ?, '', 1)", (&third, &c.dan.id)).unwrap();

    let dan = c.s.by_sso(&c.o, &says(&c, &idp, "Dan")).unwrap();
    assert_eq!(dan.id, c.dan.id);
    let names = |u: &User| u.get("/assistants").ok().as_array().unwrap().iter().map(|a| a["name"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert_eq!((names(&dan), names(&c.dan).len()), (vec!["Helper of Acme".to_string()], 2));
    for o in [&c.other, &third] {
        let p = format!("/organizations/{o}/first-steps");
        assert_eq!((dan.get(&p).status, dan.send("DELETE", &p, None).status), (404, 404));
    }
    assert_eq!(dan.send("POST", "/inbox", Some(json!({}))).status / 100, 2);
    let seen = |n: &str| c.s.s.store.db().query_row("SELECT seen IS NOT NULL FROM notices WHERE id = ?", [n], |r| r.get::<_, bool>(0)).unwrap();
    assert_eq!((seen("n1"), seen("n2")), (false, true));
    assert_eq!(dan.send("DELETE", &format!("/joinable/{third}"), None).status, 404);
    // where it's needed, a session of the other kind doesn't get these either
    c.s.prove(&c.o, &c.ann, &says(&c, &idp, "Ann"));
    sso(&c, json!({ "required": true, "recovery": [c.ann.id] })).ok();
    assert_eq!(c.dan.get(&c.at("/first-steps")).status, 403);
}

/// There's always an admin who gets in, also if single sign-on is turned off or its domain is lost for a while.
#[test]
fn an_admin_who_gets_in_is_always_left() {
    let c = company("left");
    let idp = c.with_sso();
    let admins = json!([{ "group": "admins", "role": "admin", "everywhere": "edit" }]);
    sso(&c, rules(admins)).ok();
    let own = c.s.browser_user("Hal");
    let hal = c.s.by_sso(&c.o, &says(&c, &idp, "Hal").with("groups", &["admins"])).unwrap();
    assert_ne!(hal.id, own.id);
    let ann = c.at(&format!("/members/{}", c.ann.id));
    // Hal only exists by single sign-on, so Ann has to stay, whoever asks
    assert_eq!((c.ann.send("DELETE", &ann, None).status, hal.send("PATCH", &ann, Some(json!({ "role": "viewer" }))).status), (409, 409));
    comes(&c, &says(&c, &idp, "Ann").with("groups", &[])).unwrap();
    assert_eq!(c.ann.get(&c.at("/sso")).status, 200, "her groups don't change that either");
    // it's turned off, and Hal comes in with the account that he has had for long. He's who he was in Acme
    sso(&c, json!({ "active": false })).ok();
    let (_, cookies) = c.s.browser(person("Hal"), "/sign-in");
    let again = User { id: own.id.clone(), token: cookies.iter().find(|k| k.0 == "excalipanel-session").unwrap().1.clone(), address: c.s.address.clone() };
    assert_eq!((again.get("/me").ok()["user"].as_str(), again.get(&c.at("/sso")).status), (Some(own.id.as_str()), 200));
    assert_eq!(c.ann.send("DELETE", &ann, None).status, 204, "now there's another one");
    // whoever runs the server can name one
    assert!(c.s.s.make_admin(&c.o, "nobody@example.com").is_err());
    c.s.s.make_admin(&c.o, "BEN@example.com").unwrap();
    assert_eq!(c.ben.get(&c.at("/sso")).status, 200);

    // a record that's gone for a while, and comes back
    let c = company("left-domain");
    let idp = c.with_sso();
    sso(&c, rules(json!([]))).ok();
    let was = c.dns.all.lock().unwrap().replace(Default::default());
    let days = |n: i64| (0..n).for_each(|_| {
        c.s.pass(DAY);
        c.s.s.look_at_domains().unwrap();
    });
    days(14);
    assert_eq!(comes(&c, &says(&c, &idp, "Hal")), Err(403));
    *c.dns.all.lock().unwrap() = was;
    days(2);
    assert!(comes(&c, &says(&c, &idp, "Hal")).is_ok());
}

/// Whoever was forgotten, left, or is called something else by now gets in again, as who they are.
#[test]
fn people_are_known_again() {
    let c = company("again");
    let idp = c.with_sso();
    sso(&c, rules(json!([]))).ok();
    let finn = comes(&c, &says(&c, &idp, "Finn")).unwrap();
    assert_eq!(c.ann.send("DELETE", &c.at(&format!("/sso/people/{finn}")), None).status, 204);
    let mut moved = says(&c, &idp, "Finn").with("email", &["finn.smith@example.com"]);
    moved.subject = "id-of-finn@example.com".into();
    assert_eq!(comes(&c, &moved), Ok(finn));
    // Gus left, and comes back by another provider that calls him the same
    let gus = c.s.by_sso(&c.o, &says(&c, &idp, "Gus")).unwrap();
    assert_eq!(gus.send("DELETE", &c.at(&format!("/members/{}", gus.id)), None).status, 204);
    let ben = c.s.by_sso(&c.o, &says(&c, &idp, "Ben")).unwrap();
    let new = SamlIdp::new("newacme");
    c.s.use_sso(&c.o, &c.ann, &new, &says(&c, &new, "Ann"));
    assert_eq!(ben.get(&c.at("/landscapes")).status, 404, "what the provider before said isn't worth anything now");
    assert_eq!(comes(&c, &says(&c, &new, "Gus")), Ok(gus.id));
    // the same provider calls people something else from now on. The trial says so, and then they're found by their address once more
    comes(&c, &says(&c, &new, "Ben")).unwrap();
    comes(&c, &says(&c, &new, "Ann")).unwrap();
    let mut x = says(&c, &new, "Ann");
    x.subject = "ann-anew".into();
    c.ann.send("PUT", &c.at("/sso/next"), Some(json!({ "metadata": new.metadata(), "name": "displayName" }))).ok();
    let a = c.s.set_out(&format!("/sign-in/saml/{}?try=1", c.o), &format!("excalipanel-session={}", c.ann.token)).unwrap();
    c.s.bring(&c.o, &x.answer(&a.id, c.s.s.now()), &a);
    let t = c.ann.get(&c.at("/sso")).ok()["tried"].clone();
    assert_eq!((&t["problem"], &t["anew"]), (&Value::Null, &json!(true)));
    c.ann.send("POST", &c.at("/sso/use"), Some(json!({}))).ok();
    let mut y = says(&c, &new, "Ben");
    y.subject = "ben-anew".into();
    assert_eq!((comes(&c, &y), comes(&c, &x)), (Ok(c.ben.id.clone()), Ok(c.ann.id.clone())));
}

/// An invitation gets somebody in once, whatever address they have here.
#[test]
fn an_invitation_works_once() {
    let c = company("once");
    let idp = c.with_sso();
    comes(&c, &says(&c, &idp, "Ben")).unwrap();
    let mut moved = says(&c, &idp, "Ben").with("email", &["benjamin@example.com"]);
    moved.subject = "id-of-ben@example.com".into();
    let out = || assert_eq!(c.ann.send("DELETE", &c.at(&format!("/members/{}", c.ben.id)), None).status, 204);
    out();
    assert_eq!(comes(&c, &moved), Err(403));
    c.invite(&c.ann, json!({ "emails": ["benjamin@example.com"], "role": "editor", "everywhere": "edit", "grants": {} })).ok();
    assert_eq!(comes(&c, &moved), Ok(c.ben.id.clone()));
    assert_eq!(c.ann.get(&c.at("/invitations")).ok()[0]["state"], "used");
    out();
    assert_eq!(comes(&c, &moved), Err(403));
}

/// Somebody who begins to sign in again and again only gets in their own way.
#[test]
fn nobody_takes_the_places_of_all() {
    let c = company("places");
    let idp = c.with_sso();
    let path = format!("/sign-in/saml/{}", c.o);
    let ask = |from: &str| http("GET", &format!("{}{path}", c.s.address), &[("x-forwarded-for", from)], None);
    let early = c.s.set_out(&path, "").unwrap();
    let mut s = std::net::TcpStream::connect(c.s.address.trim_start_matches("http://")).unwrap();
    s.set_nodelay(true).unwrap();
    let mut b = [0u8; 65536];
    for i in 0..1000 {
        s.write_all(format!("GET {path} HTTP/1.1\r\nhost: x\r\nx-forwarded-for: 203.0.113.9\r\n\r\n").as_bytes()).unwrap();
        let n = s.read(&mut b).unwrap();
        assert!(b[..n].starts_with(b"HTTP/1.1 303"), "{i}");
    }
    assert_eq!((ask("203.0.113.9").status, ask("198.51.100.1").status), (303, 303));
    let (b, _) = c.s.bring(&c.o, &says(&c, &idp, "Ben").answer(&early.id, c.s.s.now()), &early);
    assert_eq!(b.header("location"), Some("/"), "whoever was on the way before still gets in");
}

/// How many entries were forgotten before they could be sent is counted once, however often it's tried.
#[test]
fn what_was_lost_is_counted_once() {
    let r = Receiver::start();
    let origin = r.origin.clone();
    let c = company_with("lost", move |c| sending(c, &[&origin], &Arc::default()));
    let at = c.at("/audit/stream");
    let send = || runtime().block_on(stream::send(c.s.s.clone(), false)).unwrap();
    c.ann.send("PUT", &at, Some(json!({ "url": r.at("/siem") }))).ok();
    send();
    for n in ["A", "B", "C"] {
        c.ann.send("PATCH", &c.at(""), Some(json!({ "name": n, "settings": { "auditDays": 30 } }))).ok();
    }
    let waiting = c.ann.get(&at).ok()["stream"]["waiting"].as_i64().unwrap();
    c.s.pass(61 * DAY);
    c.s.s.forget_audit().unwrap();
    let ann = c.s.user("Ann");
    r.answers(&[500; 6]);
    for _ in 0..6 {
        send();
        c.s.pass(61 * 60_000);
    }
    assert_eq!(ann.get(&at).ok()["stream"]["lost"].as_i64(), Some(waiting));
    r.take();
    send();
    assert_eq!(r.take()[0].json["entries"][0]["action"], "session.started");
}

/// Pictures in the pages of others, following all changes, and a copy that arrives: these are looked at and done as well.
#[test]
fn quieter_ways_are_noted_too() {
    let c = company("quiet");
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "links": true } }))).ok();
    let link = c.ann.send("POST", &format!("/landscapes/{}/links", c.l), Some(json!({ "name": "Open", "what": { "kind": "landscape" } }))).ok();
    let at = format!("{}/view/{}", c.s.address, link["address"].as_str().unwrap().rsplit('/').next().unwrap());
    let d = http("GET", &format!("{at}/about"), &[], None).ok()["start"]["diagram"].as_str().unwrap().to_string();
    assert_eq!(http("GET", &format!("{at}/diagrams/{d}"), &[], None).status, 200);
    assert_eq!(log(&c, "?action=link.opened").len(), 1);
    c.cleo.listen(&c.l, 0).wait("ready");
    assert_eq!(log(&c, &format!("?actor={}&action=landscape.opened", c.cleo.id)).len(), 1);
    c.s.join(&c.other, &c.ann, "admin", "edit");
    c.ann.send("POST", &format!("/landscapes/{}/copy", c.l), Some(json!({ "to": c.other, "request": new_id(), "name": "A copy" }))).ok();
    let there = c.dan.get(&format!("/organizations/{}/audit?action=landscape.created", c.other)).ok()["entries"].clone();
    assert_eq!((there[0]["landscape"]["name"].as_str(), there[0]["actor"]["name"].as_str()), (Some("A copy"), Some("Ann")));
    assert!(!there.to_string().contains(&c.o) && !there.to_string().contains(&c.l), "where it's from isn't told");
}
