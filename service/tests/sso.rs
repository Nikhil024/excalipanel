//! Single sign-on (E01): who gets in by it, what they get, what's made up or meant for others, and that nobody is locked out.

mod support;
use excalidraw_rs::model::new_id;
use samael_crypto::KeySpec;
use serde_json::{Value, json};
use std::sync::Mutex;
use support::company::{Company, company, company_with};
use support::saml::*;
use support::*;

fn says(c: &Company, idp: &SamlIdp, name: &str) -> Says {
    idp.says(&c.s, &c.o, &format!("{}@example.com", name.to_lowercase()), name)
}

fn sso(c: &Company, v: Value) -> Answer {
    c.ann.send("PATCH", &c.at("/sso"), Some(v))
}

/// Has it be needed, with Ann as the one who gets in without it.
fn need(c: &Company, idp: &SamlIdp) {
    assert!(c.s.prove(&c.o, &c.ann, &says(c, idp, "Ann")).0.header("location").is_some());
    sso(c, json!({ "required": true, "recovery": [c.ann.id] })).ok();
}

/// It's set up and tried before anybody depends on it. Then members come in as who they are, others only if they may, and none of another domain.
#[test]
fn people_come_in_by_the_provider_of_their_company() {
    let c = company("sso-in");
    let (idp, at) = (SamlIdp::new("acme"), c.at("/sso"));
    // only for admins
    assert_eq!(c.each("GET", "/organizations/none/sso", None)[0], 404);
    assert_eq!(c.each("GET", &at, None), [200, 403, 403, 404]);
    assert_eq!(c.each("PUT", &format!("{at}/next"), Some(json!({ "metadata": idp.metadata() }))), [200, 403, 403, 404]);
    let v = c.ann.get(&at).ok();
    assert_eq!((v["next"]["entity"].as_str(), v["next"]["url"].as_str(), &v["active"], &v["now"]), (Some(idp.entity.as_str()), Some(idp.url.as_str()), &json!(false), &Value::Null));
    assert_eq!(v["next"]["certificates"][0]["ends"], START + 400 * DAY);
    // not before somebody got through
    assert_eq!(c.ann.send("POST", &format!("{at}/use"), Some(json!({}))).status, 409);
    assert_eq!(c.s.set_out(&format!("/sign-in/saml/{}", c.o), "").unwrap_err().status, 409, "nobody signs in with it yet");
    let trial = |u: &User, x: &Says| {
        let a = c.s.set_out(&format!("/sign-in/saml/{}?try=1", c.o), &format!("excalipanel-session={}", u.token)).unwrap();
        c.s.bring(&c.o, &x.answer(&a.id, c.s.s.now()), &a)
    };
    assert_eq!(c.s.set_out(&format!("/sign-in/saml/{}?try=1", c.o), &format!("excalipanel-session={}", c.ben.token)).unwrap_err().status, 403);
    // a trial says what's wrong, and signs nobody in
    let mut wrong = says(&c, &idp, "Ann");
    wrong.audience = "https://elsewhere.example".into();
    let (b, cookies) = trial(&c.ann, &wrong);
    assert_eq!((b.header("location"), cookies.iter().any(|k| k.0 == "excalipanel-session")), (Some(format!("/o/{}/sign-in", c.o).as_str()), false));
    assert!(c.ann.get(&at).ok()["tried"]["problem"].as_str().unwrap().contains("entity ID"));
    trial(&c.ann, &says(&c, &idp, "Ann"));
    let t = c.ann.get(&at).ok()["tried"].clone();
    assert!(t["problem"].as_str().unwrap().contains("isn't an address at a domain of yours"), "{t}");
    assert_eq!(c.ann.send("POST", &format!("{at}/use"), Some(json!({}))).status, 409);
    c.own_domain("example.com");
    trial(&c.ann, &says(&c, &idp, "Ann").with("team", &["Core", "Web"]));
    let t = c.ann.get(&at).ok()["tried"].clone();
    assert_eq!((&t["problem"], &t["said"]["email"], &t["said"]["attributes"]["team"]), (&Value::Null, &json!("ann@example.com"), &json!(["Core", "Web"])));
    // what's changed after it has to be tried again
    c.ann.send("PUT", &format!("{at}/next"), Some(json!({ "metadata": idp.metadata(), "groups": "team" }))).ok();
    assert_eq!(c.ann.send("POST", &format!("{at}/use"), Some(json!({}))).status, 409);
    trial(&c.ann, &says(&c, &idp, "Ann"));
    assert_eq!(c.ann.send("POST", &format!("{at}/use"), Some(json!({}))).ok()["active"], true);

    // Ben is who he was, with a session that counts here alone
    let ben = c.s.by_sso(&c.o, &says(&c, &idp, "Ben")).unwrap();
    assert_eq!(ben.id, c.ben.id);
    let me = ben.get("/me").ok();
    assert_eq!((&me["alone"], &me["canAddOrganizations"], me["organizations"].as_array().unwrap().len()), (&json!(true), &json!(false), 1));
    assert_eq!(ben.open(&c.l).p.model.landscape.name, c.ben.open(&c.l).p.model.landscape.name);
    // somebody of another domain, whatever the provider says, and somebody whom nobody knows
    let out = |x: &Says| c.s.by_sso(&c.o, x).unwrap_err();
    let far = out(&idp.says(&c.s, &c.o, "mallory@evil.example", "Mallory"));
    assert_eq!((far.status, far.text.contains("isn&#39;t an address") || far.text.contains("isn't an address")), (403, true));
    assert_eq!(out(&idp.says(&c.s, &c.o, "ben@example.com.evil.example", "Ben")).status, 403);
    assert_eq!(out(&says(&c, &idp, "Finn")).status, 403);
    let users: i64 = c.s.s.store.db().query_row("SELECT count(*) FROM users WHERE issuer LIKE 'saml:%'", [], |r| r.get(0)).unwrap();
    assert_eq!(users, 0, "nothing is left of those who didn't get in");
    // whoever was invited gets what was meant for them, and others once that's allowed
    c.invite(&c.ann, json!({ "emails": ["gina@example.com"], "role": "editor", "everywhere": "none", "grants": { c.l.clone(): "edit" } })).ok();
    let gina = c.s.by_sso(&c.o, &says(&c, &idp, "Gina")).unwrap();
    let of = |id: &str| c.ann.get(&c.at("/people")).ok().as_array().unwrap().iter().find(|p| p["user"] == id).cloned().unwrap();
    assert_eq!((&of(&gina.id)["role"], &of(&gina.id)["grants"][&c.l], &of(&gina.id)["name"]), (&json!("editor"), &json!("edit"), &json!("Gina")));
    sso(&c, json!({ "rules": { "days": 7, "join": true, "role": "viewer", "everywhere": "view", "groups": [] } })).ok();
    let finn = c.s.by_sso(&c.o, &says(&c, &idp, "Finn")).unwrap();
    assert_eq!((&of(&finn.id)["role"], &of(&finn.id)["everywhere"]), (&json!("viewer"), &json!("view")));
    // the next time they're known by what the provider calls them, also with another address
    let mut moved = says(&c, &idp, "Finn").with("email", &["finn.smith@example.com"]);
    moved.subject = "id-of-finn@example.com".into();
    assert_eq!(c.s.by_sso(&c.o, &moved).unwrap().id, finn.id);
    // and whoever has that address after them isn't them
    c.s.by_sso(&c.o, &says(&c, &idp, "Ben")).unwrap();
    let mut other = says(&c, &idp, "Ben");
    other.subject = "somebody-else".into();
    assert_eq!(out(&other).status, 403);
    c.ann.send("DELETE", &c.at(&format!("/sso/people/{}", c.ben.id)), None);
    assert_eq!(c.s.by_sso(&c.o, &other).unwrap().id, c.ben.id, "an admin says that it's still him");
    // whoever was taken out isn't back by the provider alone
    c.ann.send("DELETE", &c.at(&format!("/members/{}", finn.id)), None);
    assert_eq!((finn.get(&c.at("/landscapes")).status, out(&moved).status), (404, 403));
}

/// Answers that are made up, changed, old, or meant for somebody else are worth nothing.
#[test]
fn answers_that_arent_for_this_are_refused() {
    let c = company("sso-forged");
    let idp = c.with_sso();
    let evil = SamlIdp { pair: Pair::new(400), ..idp.clone() };
    let start = format!("/sign-in/saml/{}", c.o);
    let begin = || c.s.set_out(&start, "").unwrap();
    let now = || c.s.s.now();
    let got_in = |x: &(Answer, Vec<(String, String)>)| x.1.iter().any(|k| k.0 == "excalipanel-session" && !k.1.is_empty());
    let good = says(&c, &idp, "Ben");

    // each way of signing that's supported
    for signs in [Signs::Assertion, Signs::Response, Signs::Both] {
        let x = Says { signs, ..good.clone() };
        assert!(c.s.by_sso(&c.o, &x).is_ok());
    }
    type Change = fn(&mut Says);
    let wrongs: [(&str, Change, &str); 15] = [
        ("not signed", |x| x.signs = Signs::Nothing, "isn't signed"),
        ("for another server", |x| x.audience = "https://other.example".into(), "somebody else"),
        ("by another provider", |x| x.issuer = "https://evil.example/idp".into(), "not from the provider"),
        ("sent elsewhere", |x| x.recipient = "https://other.example/acs".into(), "isn't meant for this server"),
        ("too old", |x| (x.from, x.until) = (-20 * 60_000, -10 * 60_000), "doesn't count at this time"),
        ("from the future", |x| (x.from, x.until) = (20 * 60_000, 30 * 60_000), "doesn't count at this time"),
        ("to another request", |x| x.to = Some("_another".into()), "isn't meant for this server"),
        ("another name each time", |x| x.format = "urn:oasis:names:tc:SAML:2.0:nameid-format:transient", "transient"),
        ("no address", |x| (x.subject, _) = ("somebody".into(), x.attributes.clear()), "doesn't tell the mail address"),
        ("two addresses in one", |x| (x.subject, x.attributes[0].1) = ("somebody".into(), vec!["ben@example.com,eve@evil.example".into()]), "doesn't tell the mail address"),
        ("a condition that nobody knows", |x| x.more = "<x:Only xmlns:x=\"urn:x\">Mondays</x:Only>".into(), "condition"),
        ("signed with SHA-1", |x| x.method = "http://www.w3.org/2000/09/xmldsig#rsa-sha1", "SHA-256"),
        ("a print with SHA-1", |x| x.digest = "http://www.w3.org/2000/09/xmldsig#sha1", "SHA-256"),
        ("the session is over", |x| x.session = Some(-10 * 60_000), "over already"),
        ("nobody", |x| x.subject = String::new(), "who it's about"),
    ];
    for (what, change, why) in wrongs {
        let mut x = good.clone();
        change(&mut x);
        let a = begin();
        let b = c.s.bring(&c.o, &x.answer(&a.id, now()), &a);
        assert!(!got_in(&b) && b.0.status == 403, "{what}: {} {}", b.0.status, b.0.text);
        assert!(b.0.text.replace("&#39;", "'").contains(why), "{what}: {}", b.0.text);
    }
    // the right name with the key of somebody else
    let a = begin();
    assert!(!got_in(&c.s.bring(&c.o, &says(&c, &evil, "Ann").answer(&a.id, now()), &a)));

    // what's signed is there, but something else is where it's looked for
    let a = begin();
    let signed = good.assertion(&a.id, now());
    let mut fake = says(&c, &idp, "Ann");
    fake.signs = Signs::Nothing;
    let made_up = fake.assertion(&a.id, now());
    let id = signed.split(" ID=\"").nth(1).unwrap().split('"').next().unwrap();
    let same_id = made_up.replacen(made_up.split(" ID=\"").nth(1).unwrap().split('"').next().unwrap(), id, 1);
    let around = |inside: &str| Says { signs: Signs::Nothing, ..good.clone() }.around(inside, &a.id, now());
    let wrapped = [
        around(&format!("{made_up}{signed}")), around(&format!("{signed}{made_up}")), around(&format!("{same_id}{signed}")), around(&format!("{signed}{same_id}")),
        around(&made_up.replace("<saml:Subject>", &format!("<saml:Advice>{signed}</saml:Advice><saml:Subject>"))),
        around(&format!("<samlp:Extensions>{signed}</samlp:Extensions>{made_up}")),
        around(&signed.replace("ben@example.com", "ann@example.com")),
        around(&signed.replace("<saml:AttributeValue>ben@example.com", "<saml:AttributeValue>ann@example.com")),
        format!("<!DOCTYPE x [<!ENTITY a \"ann\">]>{}", around(&signed)),
    ];
    for (i, xml) in wrapped.iter().enumerate() {
        let a = Asked { relay: { let b = begin(); b.relay }, ..a.clone() };
        let b = c.s.bring(&c.o, xml, &a);
        assert!(!got_in(&b), "{i}: {}", b.0.text);
    }
    // a comment in the middle doesn't make another address of one
    let mut x = good.clone();
    x.attributes[0].1 = vec!["ben@example.com<!---->.evil.example".into()];
    let a = begin();
    assert!(!got_in(&c.s.bring(&c.o, &x.answer(&a.id, now()), &a)));

    // each counts once, only in the browser that asked, and only for a while
    let a = begin();
    let xml = good.answer(&a.id, now());
    assert!(!got_in(&c.s.bring(&c.o, &xml, &Asked { cookie: String::new(), ..a.clone() })), "somebody else's browser");
    let a = begin();
    let xml = good.answer(&a.id, now());
    assert!(got_in(&c.s.bring(&c.o, &xml, &a)));
    assert_eq!(c.s.bring(&c.o, &xml, &a).0.status, 409, "once more");
    let late = begin();
    c.s.pass(11 * 60_000);
    assert_eq!(c.s.bring(&c.o, &good.answer(&late.id, now()), &late).0.status, 409);
    // what nobody asked for isn't used, but it's a reason to ask
    let mut own = good.clone();
    own.to = Some(String::new());
    let nobody = Asked { id: String::new(), relay: String::new(), xml: String::new(), cookie: String::new() };
    let b = c.s.bring(&c.o, &own.answer("", now()), &nobody);
    assert!(!got_in(&b) && b.0.header("location").unwrap().starts_with(&idp.url), "{:?}", b.0);
    // a provider that says no is heard
    let a = begin();
    let no = format!("<samlp:Response xmlns:samlp=\"{PROTOCOL}\" ID=\"_1\" Version=\"2.0\" InResponseTo=\"{}\"><samlp:Status><samlp:StatusCode Value=\"urn:oasis:names:tc:SAML:2.0:status:Responder\"/><samlp:StatusMessage>&lt;b&gt;Not assigned</samlp:StatusMessage></samlp:Status></samlp:Response>", a.id);
    let b = c.s.bring(&c.o, &no, &a);
    assert!(b.0.status == 403 && b.0.text.contains("Not assigned") && !b.0.text.contains("<b>"), "{}", b.0.text);
    // and where one is sent after it is a page of this server
    for next in ["//evil.example", "https://evil.example", "/\\evil.example"] {
        let a = c.s.set_out(&format!("{start}?{}", serde_urlencoded::to_string([("next", next)]).unwrap()), "").unwrap();
        assert_eq!(c.s.bring(&c.o, &good.answer(&a.id, now()), &a).0.header("location"), Some("/"));
    }
}

/// An organization can have its provider say anything. That counts there, and nowhere else.
#[test]
fn a_provider_only_counts_in_its_organization() {
    let c = company("sso-apart");
    let idp = c.with_sso();
    sso(&c, json!({ "rules": { "days": 7, "join": true, "role": "viewer", "everywhere": "view", "groups": [] } })).ok();
    // Dan runs Other, and is in Acme too. Olga runs the server. Acme says that it's them
    c.s.join(&c.o, &c.dan, "viewer", "view");
    let dan = c.s.by_sso(&c.o, &says(&c, &idp, "Dan")).unwrap();
    assert_eq!(dan.id, c.dan.id);
    let there = c.dan.landscape(&c.other);
    assert_eq!(dan.get(&format!("/landscapes/{}", c.l)).status, 200);
    let other = |p: &str| format!("/organizations/{}{p}", c.other);
    for p in [other(""), other("/people"), other("/landscapes"), other("/audit"), other("/keys"), other("/sso"), format!("/landscapes/{there}"), format!("/landscapes/{there}/project"), format!("/landscapes/{there}/links")] {
        assert_eq!((c.dan.get(&p).status < 300, dan.get(&p).status), (true, 404), "{p}");
    }
    assert_eq!(dan.listen(&there, 0).status, 404);
    assert_eq!(dan.get("/organizations").ok().as_array().unwrap().len(), 1);
    assert_eq!(dan.send("PATCH", &other(""), Some(json!({ "name": "Mine" }))).status, 404);
    assert_eq!(dan.send("POST", &format!("/landscapes/{}/copy", c.l), Some(json!({ "to": c.other, "request": new_id(), "name": "X" }))).status, 403, "a viewer, and not there");
    assert_eq!(dan.send("POST", "/organizations", Some(json!({ "name": "New" }))).status, 403);
    // what's Dan's everywhere isn't Acme's
    assert_eq!(dan.send("PATCH", "/me", Some(json!({ "name": "Dope" }))).status, 403);
    assert_eq!(dan.get("/sessions").ok().as_array().unwrap().len(), 1);
    let his = c.dan.get("/me").ok()["session"].as_str().unwrap().to_string();
    assert_eq!(dan.send("DELETE", &format!("/sessions/{his}"), None).status, 404);
    assert_eq!((dan.send("DELETE", "/sessions", None).status, c.dan.get("/me").status), (204, 200));
    // an assistant that's let in with it is let in here only
    assert_eq!(c.dan.get("/me").ok()["name"], "Dan");
    // invitations of others go by the address, which isn't shown by this
    c.dan.send("POST", &other("/invitations"), Some(json!({ "emails": ["hal@example.com"], "role": "admin", "everywhere": "edit", "grants": {} }))).ok();
    let hal = c.s.by_sso(&c.o, &says(&c, &idp, "Hal")).unwrap();
    assert_eq!(hal.get("/invitations").ok(), json!([]));
    let id: String = c.s.s.store.db().query_row("SELECT id FROM invitations WHERE email = 'hal@example.com'", [], |r| r.get(0)).unwrap();
    assert_eq!(hal.send("POST", &format!("/invitations/{id}"), Some(json!({}))).status, 403);
    // whoever runs the server is known by their address, but not by what an organization says
    let olga = c.s.by_sso(&c.o, &says(&c, &idp, "Olga")).unwrap();
    assert_eq!((olga.get("/about").ok()["operator"].clone(), olga.get("/proposals").status), (json!(false), 404));
    // an answer for Acme is of no use at Other, though the provider is the same
    c.s.s.store.db().execute("INSERT INTO sso (organization, now, active) SELECT ?, now, 1 FROM sso WHERE organization = ?", (&c.other, &c.o)).unwrap();
    let a = c.s.set_out(&format!("/sign-in/saml/{}", c.other), "").unwrap();
    let (b, cookies) = c.s.bring(&c.other, &says(&c, &idp, "Dan").answer(&a.id, c.s.s.now()), &a);
    assert!(b.status == 403 && !cookies.iter().any(|k| k.0 == "excalipanel-session"), "{}", b.text);
}

/// It can be needed. Then no other way leads in, nor does an old session, but whoever was chosen for that can still mend it.
#[test]
fn it_can_be_needed_and_nobody_is_locked_out() {
    let c = company("sso-needed");
    let idp = c.with_sso();
    let watching = c.ben.listen(&c.l, 0);
    watching.wait("ready");
    // only by somebody who came in this way, and with somebody who gets in if it fails
    assert_eq!(sso(&c, json!({ "required": true, "recovery": [c.ann.id] })).status, 409, "Ann didn't come in by it yet");
    c.s.prove(&c.o, &c.ann, &says(&c, &idp, "Ann"));
    assert_eq!(sso(&c, json!({ "required": true, "recovery": [] })).status, 409);
    assert_eq!(sso(&c, json!({ "required": true, "recovery": [c.ben.id] })).status, 409, "Ben isn't an admin");
    assert_eq!(sso(&c, json!({ "required": true, "recovery": [c.ann.id] })).ok()["required"], true);

    // Ben's session is good for all else, but not for Acme
    let b = c.ben.get(&format!("/landscapes/{}/project", c.l));
    assert_eq!((b.status, b.json["error"].as_str(), b.json["signIn"].as_str()), (403, Some("sso"), Some(format!("/sign-in/saml/{}", c.o).as_str())));
    assert!(watching.closes(), "whoever listened doesn't any more");
    for p in ["", "/landscapes", "/people", "/teams", "/news"] {
        assert_eq!(c.ben.get(&c.at(p)).status, 403, "{p}");
    }
    let list = c.ben.get("/organizations").ok();
    assert_eq!((list[0]["name"].as_str(), list[0]["signIn"].as_str()), (Some("Acme"), Some(format!("/sign-in/saml/{}", c.o).as_str())));
    assert_eq!(c.ben.get("/recents").ok(), json!([]));
    // the same session is good for it once he signed in
    let (b, cookies) = c.s.prove(&c.o, &c.ben, &says(&c, &idp, "Ben"));
    assert_eq!(b.header("location"), Some(format!("/o/{}", c.o).as_str()));
    assert!(!cookies.iter().any(|k| k.0 == "excalipanel-session"), "it's the one he has");
    assert_eq!((c.ben.get(&c.at("/landscapes")).status, c.ben.get("/organizations").ok()[0]["signIn"].clone()), (200, Value::Null));
    // for as many days as was said, or as the provider says
    c.s.pass(7 * DAY + 1);
    assert_eq!(c.ben.get(&c.at("/landscapes")).status, 403);
    let short = Says { session: Some(60 * 60_000), ..says(&c, &idp, "Ben") };
    c.s.prove(&c.o, &c.ben, &short);
    assert_eq!(c.ben.get(&c.at("/landscapes")).status, 200);
    c.s.pass(61 * 60_000);
    assert_eq!(c.ben.get(&c.at("/landscapes")).status, 403);

    // Ann is let in without it, and stays the one who is
    assert_eq!(c.ann.get(&c.at("/landscapes")).status, 200);
    c.s.join(&c.o, &c.eve, "admin", "edit");
    c.s.prove(&c.o, &c.eve, &says(&c, &idp, "Eve"));
    let member = c.at(&format!("/members/{}", c.ann.id));
    assert_eq!(c.eve.send("PATCH", &member, Some(json!({ "role": "viewer" }))).status, 409);
    assert_eq!(c.eve.send("DELETE", &member, None).status, 409);
    assert_eq!(c.ann.send("PATCH", &c.at("/sso"), Some(json!({ "recovery": [] }))).status, 409);
    assert_eq!(c.ann.send("PATCH", &c.at("/sso"), Some(json!({ "active": false }))).status, 409);
    // the provider fails for all. Ann has it not be needed, and Ben is back with what he had
    assert_eq!(sso(&c, json!({ "required": false })).ok()["required"], false);
    assert_eq!(c.ben.get(&c.at("/landscapes")).status, 200);
    // and if Ann is away, whoever runs the server helps
    need(&c, &idp);
    assert_eq!(c.ben.get(&c.at("/landscapes")).status, 403);
    c.s.s.lift_sso(&c.o).unwrap();
    assert_eq!(c.ben.get(&c.at("/landscapes")).status, 200);
    assert!(c.s.s.lift_sso(&c.o).is_err());
}

/// Assistants act for somebody, so they're gone when their person is. Programs have keys of the organization, and go on.
#[test]
fn assistants_go_with_their_person() {
    let c = company("sso-assistants");
    let idp = c.with_sso();
    let nightly = c.ann.program(&c.o, "Nightly", "read", &[]);
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "assistants": "read" } }))).ok();
    let new = excalipanel_service::keys::NewKey { name: "Claude".into(), level: excalipanel_service::keys::Level::Read, landscapes: None, days: None };
    let (id, key) = c.s.s.add_assistant(&c.o, &c.ben.id, &new).unwrap();
    let claude = Program { id, key, address: c.s.address.clone() };
    let there = |p: &Program| p.get(&format!("/landscapes/{}", c.l)).status;
    assert_eq!((there(&claude), there(&nightly)), (200, 200));
    need(&c, &idp);
    assert_eq!((there(&claude), there(&nightly)), (403, 200), "Ben never came in by it");
    c.s.prove(&c.o, &c.ben, &says(&c, &idp, "Ben"));
    assert_eq!(there(&claude), 200);
    c.s.pass(8 * DAY);
    assert_eq!((there(&claude), there(&nightly)), (403, 200));
    // a key doesn't decide any of this
    let boss = c.ann.program(&c.o, "Boss", "admin", &[]);
    for s in [json!({ "linksSso": true }), json!({ "guestDomains": ["evil.example"] }), json!({ "auditDays": 30 })] {
        assert_eq!(boss.send("PATCH", &format!("/organizations/{}", c.o), Some(json!({ "settings": s }))).status / 100, 4);
    }
}

/// Certificates are renewed without anybody noticing: by hand, or by looking at what the provider says of itself.
#[test]
fn certificates_are_renewed() {
    let c = company_with("sso-renewed", |c| c.outside.inside = vec![]);
    let mut idp = c.with_sso();
    let at = c.at("/sso/certificates");
    let comes = |idp: &SamlIdp| c.s.by_sso(&c.o, &says(&c, idp, "Ben")).is_ok();
    assert!(comes(&idp));
    let old = idp.clone();
    let all = || c.ann.get(&c.at("/sso")).ok()["now"]["certificates"].clone();
    let print = |i: usize| all()[i]["print"].as_str().unwrap().to_string();
    // the provider changed it already: nobody but Ann gets in, and she adds the new one
    idp.pair = Pair::of(KeySpec::Rsa2048, 800);
    assert!(!comes(&idp));
    assert_eq!(c.ann.send("POST", &at, Some(json!({ "certificate": "not a certificate" }))).status, 400);
    assert_eq!(c.each("POST", &at, Some(json!({ "certificate": idp.pair.certificate }))), [201, 403, 403, 404]);
    assert!(comes(&old), "both count while one takes the place of the other");
    // the one that's still used can't be taken away
    assert_eq!(c.ann.send("DELETE", &format!("{at}/{}", print(0)), None).status, 409);
    assert!(comes(&idp));
    assert_eq!(c.ann.send("DELETE", &format!("{at}/{}", print(1)), None).status, 409, "now it's this one");
    assert_eq!(c.ann.send("DELETE", &format!("{at}/{}", print(0)), None).status, 204);
    assert!(comes(&idp) && !comes(&old));
    // one that ran out still counts, but admins were told in time
    c.mail();
    c.s.pass(775 * DAY);
    c.s.s.tell_of_certificates().unwrap();
    c.s.s.tell_of_certificates().unwrap();
    let m = c.mail();
    assert_eq!((m.len(), m[0].to.as_str(), m[0].subject.as_str()), (1, "ann@example.com", "The certificate for signing in to Acme ends soon"));
    c.s.pass(40 * DAY);
    assert!(comes(&idp));
}

/// The same with the address of the metadata: a new certificate is there before it's used, and a provider that's away changes nothing.
#[test]
fn metadata_is_looked_up_each_day() {
    use std::sync::Arc;
    let said: Arc<Mutex<Option<String>>> = Arc::default();
    let t = said.clone();
    let l = runtime().block_on(tokio::net::TcpListener::bind("127.0.0.1:0")).unwrap();
    let from = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    let r = axum::Router::new().fallback(move || {
        let t = t.lock().unwrap().clone();
        async move { t.ok_or(axum::http::StatusCode::BAD_GATEWAY) }
    });
    runtime().spawn(async move { axum::serve(l, r).await });
    let inside = from.clone();
    let c = company_with("sso-metadata", move |c| c.outside.inside = vec![inside]);
    c.own_domain("example.com");
    let mut idp = SamlIdp::new("acme");
    let next = c.at("/sso/next");
    let url = format!("{from}/metadata");
    assert_eq!(c.ann.send("PUT", &next, Some(json!({ "metadataUrl": url }))).status, 400, "nothing is there");
    *said.lock().unwrap() = Some(idp.metadata());
    c.ann.send("PUT", &next, Some(json!({ "metadataUrl": url }))).ok();
    // nothing inside the network is asked for, whoever wants to
    assert_eq!(c.ann.send("PUT", &next, Some(json!({ "metadataUrl": "https://127.0.0.1/metadata" }))).status, 400);
    c.ann.send("PUT", &next, Some(json!({ "metadataUrl": url }))).ok();
    let a = c.s.set_out(&format!("/sign-in/saml/{}?try=1", c.o), &format!("excalipanel-session={}", c.ann.token)).unwrap();
    c.s.bring(&c.o, &says(&c, &idp, "Ann").answer(&a.id, c.s.s.now()), &a);
    c.ann.send("POST", &c.at("/sso/use"), Some(json!({}))).ok();
    let look = || {
        let s = c.s.s.clone();
        runtime().block_on(async move { tokio::task::spawn_blocking(move || s.look_at_providers().unwrap()).await.unwrap() })
    };
    assert_eq!(look(), 0, "not again on the same day");
    let comes = |idp: &SamlIdp| c.s.by_sso(&c.o, &says(&c, idp, "Ben")).is_ok();
    assert!(comes(&idp));
    let old = idp.clone();
    idp.pair = Pair::new(800);
    *said.lock().unwrap() = Some(idp.metadata());
    c.s.pass(DAY);
    assert_eq!(look(), 1);
    assert!(comes(&old) && comes(&idp), "the old one stays until it isn't used any more");
    c.s.pass(DAY);
    look();
    assert!(comes(&idp) && !comes(&old));
    // away, or about somebody else
    for bad in [None, Some(SamlIdp { entity: "https://evil.example".into(), pair: Pair::new(9), ..idp.clone() }.metadata()), Some("<html>".into())] {
        *said.lock().unwrap() = bad;
        c.s.pass(DAY);
        look();
        assert!(comes(&idp));
        assert!(c.ann.get(&c.at("/sso")).ok()["lookFailed"].is_string());
    }
    let log = c.ann.get(&c.at("/audit?action=sso.certificates-changed")).ok();
    assert_eq!(log["entries"].as_array().unwrap().len(), 2);
}

/// Groups at the provider decide what somebody may do, each time that they sign in, but not that there's no admin any more.
#[test]
fn groups_decide_who_may_do_what() {
    let c = company("sso-groups");
    let idp = c.with_sso();
    let rules = json!({ "days": 7, "join": true, "role": "viewer", "everywhere": "none", "groups": [
        { "group": "architects", "role": "editor", "everywhere": "edit" }, { "group": "Diagram admins", "role": "admin", "everywhere": "edit" }, { "group": "everybody", "role": "viewer", "everywhere": "view" } ] });
    sso(&c, json!({ "rules": rules })).ok();
    let of = |id: &str| {
        let p = c.ann.get(&c.at("/people")).ok().as_array().unwrap().iter().find(|p| p["user"] == id).cloned().unwrap();
        (p["role"].as_str().unwrap().to_string(), p["everywhere"].as_str().unwrap().to_string())
    };
    let with = |n: &str, g: &[&str]| c.s.by_sso(&c.o, &says(&c, &idp, n).with("groups", g)).unwrap().id;
    let is = |r: &str, e: &str| (r.to_string(), e.to_string());
    let finn = with("Finn", &["everybody", "architects"]);
    assert_eq!(of(&finn), is("editor", "edit"));
    assert_eq!(of(&with("Finn", &["everybody"])), is("viewer", "view"));
    assert_eq!(of(&with("Finn", &[])), is("viewer", "none"));
    assert_eq!(of(&with("Finn", &["Diagram admins"])), is("admin", "edit"));
    // Ben changes, and the last one who can do anything about it doesn't
    assert_eq!(of(&with("Ben", &["everybody"])), is("viewer", "view"));
    assert_eq!(of(&with("Finn", &["everybody"])), is("viewer", "view"));
    assert_eq!(of(&with("Ann", &["everybody"])), is("admin", "edit"));
    // nobody becomes an admin just so
    assert_eq!(sso(&c, json!({ "rules": { "days": 7, "join": true, "role": "admin", "everywhere": "edit", "groups": [] } })).status, 400);
    let e = c.ann.get(&c.at("/audit?action=member.changed")).ok()["entries"][0].clone();
    assert_eq!((e["actor"]["name"].as_str(), &e["details"]["role"], &e["details"]["was"]["role"]), (Some("Single sign-on"), &json!("viewer"), &json!("admin")));
}

/// The app has a session of its own, which stays the same one, and somebody who has none yet gets one.
#[test]
fn the_app_signs_in_the_same_way() {
    use base64::Engine;
    use sha2::Digest;
    let c = company("sso-app");
    let idp = c.with_sso();
    need(&c, &idp);
    let verifier = "a-verifier-that-only-the-app-knows-0123456789";
    let challenge = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sha2::Sha256::digest(verifier.as_bytes()));
    let q = format!("app=45678&state=a-state-of-the-app-01&challenge={challenge}&device=Laptop");
    // there's a choice now, so it's asked how
    let a = http("GET", &format!("{}/sign-in?{q}", c.s.address), &[], None);
    assert_eq!(a.header("location"), Some(format!("/sign-in/choose?{q}").as_str()));
    let a = http("GET", &format!("{}/sign-in?with=1&{q}", c.s.address), &[], None);
    assert!(a.header("location").unwrap().starts_with(&c.s.idp.address));
    // by the address at work
    let a = http("GET", &format!("{}/sign-in/sso?email=Ben%40Example.com&{q}", c.s.address), &[], None);
    let to = a.header("location").unwrap().to_string();
    assert!(to.starts_with(&format!("/sign-in/saml/{}?", c.o)), "{to}");
    assert_eq!(http("GET", &format!("{}/sign-in/sso?email=ben%40nowhere.example&{q}", c.s.address), &[], None).status, 409);
    let fetch = |had: Option<&str>| {
        let a = c.s.set_out(&to, "").unwrap();
        let (b, cookies) = c.s.bring(&c.o, &says(&c, &idp, "Ben").answer(&a.id, c.s.s.now()), &a);
        let back = b.header("location").unwrap();
        assert!(back.starts_with("http://127.0.0.1:45678/signed-in?") && back.ends_with("&state=a-state-of-the-app-01"), "{back}");
        assert!(!cookies.iter().any(|k| k.0 == "excalipanel-session"), "the browser isn't signed in by it");
        let auth = had.map(|t| format!("Bearer {t}")).unwrap_or_default();
        let body = json!({ "code": part(back, "code"), "verifier": verifier }).to_string();
        http("POST", &format!("{}/api/sessions/app", c.s.address), &[("authorization", &auth)], Some(("application/json", body.as_bytes()))).ok()["token"].as_str().unwrap().to_string()
    };
    let token = fetch(Some(&c.ben.token));
    assert_eq!(token, c.ben.token);
    assert_eq!(c.ben.get(&c.at("/landscapes")).status, 200);
    let new = User { token: fetch(None), ..c.ben.clone() };
    assert_eq!((new.get("/me").ok()["alone"].clone(), new.get(&c.at("/landscapes")).status), (json!(true), 200));
    // the session of somebody else isn't touched
    assert_ne!(fetch(Some(&c.cleo.token)), c.cleo.token);
    assert_eq!(c.cleo.get(&c.at("/landscapes")).status, 403);
}

/// Without it, whoever was only known by it is still who they were, once they sign in the other way with the same address.
#[test]
fn turning_it_off_leaves_nobody_behind() {
    let c = company("sso-off");
    let idp = c.with_sso();
    sso(&c, json!({ "rules": { "days": 7, "join": true, "role": "editor", "everywhere": "edit", "groups": [] } })).ok();
    let finn = c.s.by_sso(&c.o, &says(&c, &idp, "Finn")).unwrap();
    let domain = c.ann.get(&c.at("/domains")).ok()[0]["id"].as_str().unwrap().to_string();
    assert_eq!(c.ann.send("DELETE", &c.at(&format!("/domains/{domain}")), None).status, 409, "nobody could come in any more");
    // as long as it's used, the same address at another provider is somebody else
    let stranger = c.s.browser(Person { subject: "x".into(), ..person("Finn") }, "/sign-in");
    let me = |cookies: &[(String, String)]| http("GET", &format!("{}/api/me", c.s.address), &[("cookie", &cookies.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("; "))], None).ok();
    assert_ne!(me(&stranger.1)["user"], finn.id.as_str());
    c.s.s.store.db().execute("DELETE FROM users WHERE subject = 'x'", []).unwrap();
    assert_eq!(sso(&c, json!({ "active": false })).ok()["active"], false);
    assert_eq!(finn.get(&c.at("/landscapes")).status, 404, "a session that was only good for this");
    assert_eq!(c.s.set_out(&format!("/sign-in/saml/{}", c.o), "").unwrap_err().status, 409);
    let back = me(&c.s.browser(person("Finn"), "/sign-in").1);
    assert_eq!((back["user"].as_str(), back["organizations"][0]["name"].as_str()), (Some(finn.id.as_str()), Some("Acme")));
}

/// What a provider reads to know this server, and what's refused of what one says about itself.
#[test]
fn metadata_goes_both_ways() {
    use excalipanel_service::saml;
    let c = company("sso-described");
    let a = http("GET", &format!("{}/saml/{}/metadata", c.s.address, c.o), &[], None);
    let v = c.ann.get(&c.at("/sso")).ok()["here"].clone();
    assert!(a.status == 200 && a.header("content-type").unwrap().starts_with("application/samlmetadata+xml"));
    assert!(a.text.contains(&format!("entityID=\"{}\"", v["entity"].as_str().unwrap())) && a.text.contains(&format!("Location=\"{}\"", v["answers"].as_str().unwrap())));
    let idp = SamlIdp::new("acme");
    let m = idp.metadata();
    let p = saml::metadata(&m).unwrap();
    assert_eq!((p.entity.as_str(), p.url.as_str(), p.certificates.len()), (idp.entity.as_str(), idp.url.as_str(), 1));
    for (bad, why) in [
        (a.text.clone(), "isn't the metadata of an identity provider"), (m.replace("HTTP-Redirect", "SOAP"), "HTTP-Redirect"), (m.replace(&idp.url, "javascript:alert(1)"), "has to begin with https"),
        (m.replace(&idp.url, "http://acme.example/sso"), "has to begin with https"), (m.replace("use=\"signing\"", "use=\"encryption\""), "no certificate"),
        (m.replacen("<md:EntityDescriptor", "<!DOCTYPE a [<!ENTITY b \"c\">]><md:EntityDescriptor", 1), "XML"), ("hello".into(), "XML"),
    ] {
        let e = saml::metadata(&bad).unwrap_err();
        assert!(e.contains(why), "{e}");
    }
    // one by one, with the certificate as it's downloaded
    let one = json!({ "entity": idp.entity, "url": idp.url, "certificates": [idp.pair.certificate] });
    assert_eq!(c.ann.send("PUT", &c.at("/sso/next"), Some(one)).ok()["next"]["certificates"].as_array().unwrap().len(), 1);
}

// ------------------------------------------------------------------------ links (E02)

fn visit(c: &Company, token: &str, path: &str, session: Option<&str>) -> Answer {
    let h: Vec<(&str, &str)> = session.map(|s| ("x-excalipanel-link", s)).into_iter().collect();
    http("GET", &format!("{}/view/{token}{path}", c.s.address), &h, None)
}

/// Goes away from a link to say who one is, and comes back with a session for it, or with why there's none.
fn guest(c: &Company, token: &str, x: &Says) -> Result<String, Answer> {
    let a = c.s.set_out(&format!("/view/{token}/sso"), "")?;
    let (b, cookies) = c.s.bring(&c.o, &x.answer(&a.id, c.s.s.now()), &a);
    assert!(!cookies.iter().any(|k| k.0 == "excalipanel-session"), "nobody is signed in by it");
    let Some(to) = b.header("location").map(String::from) else { return Err(b) };
    let code = to.strip_prefix(&format!("/view/{token}#sso=")).unwrap().to_string();
    let fetch = || http("POST", &format!("{}/view/{token}/sso", c.s.address), &[], Some(("application/json", json!({ "code": code }).to_string().as_bytes())));
    let session = fetch().ok()["session"].as_str().unwrap().to_string();
    assert_eq!(fetch().status, 409, "once");
    Ok(session)
}

/// E02: with one setting all links need somebody to say who they are, also those that people have open. A guest sees what the link shows, and that's all.
#[test]
fn links_can_need_a_sign_in() {
    let c = company("sso-links");
    let set = |v: Value| c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": v })));
    set(json!({ "links": true })).ok();
    assert_eq!(set(json!({ "linksSso": true })).status, 409, "nobody could say who they are");
    let idp = c.with_sso();
    let make = |v: Value| {
        let mut n = json!({ "name": "A link", "what": { "kind": "landscape" } });
        n.as_object_mut().unwrap().extend(v.as_object().unwrap().clone());
        let l = c.ann.send("POST", &format!("/landscapes/{}/links", c.l), Some(n)).ok();
        l["address"].as_str().unwrap().rsplit('/').next().unwrap().to_string()
    };
    let (open, closed) = (make(json!({})), make(json!({ "password": "correct horse" })));
    let known = |t: &str, had: Option<&str>| {
        let h: Vec<(&str, &str)> = had.map(|s| ("x-excalipanel-link", s)).into_iter().collect();
        http("POST", &format!("{}/view/{t}/password", c.s.address), &h, Some(("application/json", br#"{"password":"correct horse"}"#))).ok()["session"].as_str().unwrap().to_string()
    };
    let old = known(&closed, None);
    let diagram = visit(&c, &open, "/about", None).ok()["start"]["diagram"].as_str().unwrap().to_string();
    let watching = c.s.watch(&open, None);
    watching.wait("ready");
    assert_eq!(set(json!({ "linksSso": true, "guestDomains": ["Partner.example", "partner.example", "agency.example"] })).ok()["settings"]["guestDomains"], json!(["agency.example", "partner.example"]));
    watching.wait("closed");
    // nothing without it, whatever somebody had before
    for (t, s) in [(&open, None), (&closed, None), (&closed, Some(old.as_str()))] {
        for p in ["/about".to_string(), "/model".into(), format!("/diagrams/{diagram}"), "/events".into()] {
            let a = visit(&c, t, &p, s);
            assert_eq!((a.status, a.json["error"].as_str()), (401, Some("sso")), "{p}");
        }
    }
    // at a domain of theirs, or at one that was chosen, and nobody else
    let of = |e: &str| idp.says(&c.s, &c.o, e, "Pat");
    let refused = guest(&c, &open, &of("mallory@evil.example")).unwrap_err();
    assert_eq!((refused.status, refused.text.contains("mallory@evil.example")), (403, true));
    let people = |c: &Company| c.s.s.store.db().query_row("SELECT (SELECT count(*) FROM users) || ' ' || (SELECT count(*) FROM members) || ' ' || (SELECT count(*) FROM sessions)", [], |r| r.get::<_, String>(0)).unwrap();
    let before = people(&c);
    let pat = guest(&c, &open, &of("pat@partner.example")).unwrap();
    assert_eq!(people(&c), before, "no account, no member, no session of the server");
    assert_eq!((visit(&c, &open, "/model", Some(&pat)).status, visit(&c, &open, &format!("/diagrams/{diagram}"), Some(&pat)).status), (200, 200));
    // it's for this link, and for nothing else
    assert_eq!(visit(&c, &closed, "/model", Some(&pat)).status, 401);
    let as_user = User { id: String::new(), token: pat.clone(), address: c.s.address.clone() };
    assert_eq!((as_user.get("/me").status, as_user.get(&format!("/landscapes/{}/project", c.l)).status), (401, 401));
    // a password is still needed after it, and counts together with it
    let p = guest(&c, &closed, &of("ben@example.com")).unwrap();
    assert_eq!(visit(&c, &closed, "/model", Some(&p)).json["error"], "password");
    let both = known(&closed, Some(&p));
    assert_eq!(visit(&c, &closed, "/model", Some(&both)).status, 200);
    assert_eq!(visit(&c, &closed, "/model", Some(&known(&closed, None))).json["error"], "sso", "the password alone isn't enough");
    // who looked is in the log
    let l = c.ann.get(&c.at("/audit?action=link.opened&actor=guest")).ok()["entries"].clone();
    assert!(l.as_array().unwrap().iter().any(|e| e["actor"]["email"] == "pat@partner.example" && e["target"]["name"] == "A link"));
    assert_eq!(c.ann.get(&c.at("/audit?action=session.refused")).ok()["entries"][0]["actor"]["email"], "mallory@evil.example");
    // a domain that's taken out counts no more, also for who's there already
    let watching = c.s.watch(&open, Some(&pat));
    watching.wait("ready");
    set(json!({ "guestDomains": ["agency.example"] })).ok();
    watching.wait("closed");
    assert_eq!(visit(&c, &open, "/model", Some(&pat)).status, 401);
    // it isn't for long
    let late = guest(&c, &open, &of("a@agency.example")).unwrap();
    c.s.pass(8 * 60 * 60_000 + 1);
    assert_eq!(visit(&c, &open, "/model", Some(&late)).status, 401);
    // single sign-on can't be turned off under it, and without the setting all is as before
    assert_eq!(sso(&c, json!({ "active": false })).status, 409);
    set(json!({ "linksSso": false })).ok();
    assert_eq!((visit(&c, &open, "/model", None).status, visit(&c, &closed, "/model", None).json["error"].as_str()), (200, Some("password")));
}
