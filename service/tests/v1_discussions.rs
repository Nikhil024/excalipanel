//! Comments, answers and links over the API (I08).

mod support;
use excalidraw_rs::architecture::shared::Deed;
use excalipanel_service::comments::WAIT;
use excalipanel_service::keys::{Level, NewKey};
use serde_json::{Value, json};
use support::company::*;
use support::*;

fn items(a: Answer) -> Vec<Value> {
    a.ok()["items"].as_array().unwrap().clone()
}

fn s(v: &Value) -> String {
    v.as_str().unwrap().into()
}

struct Talk {
    c: Company,
    k: Program,
    on: Value,
    at: String,
}

fn talk(name: &str) -> Talk {
    let c = company(name);
    let x = c.ann.open(&c.l);
    let on = json!({ "diagram": x.id("Business"), "object": x.id("Shop") });
    let k = c.ann.program(&c.o, "Checks", "write", &[&c.l]);
    let at = format!("/landscapes/{}/comments", c.l);
    Talk { c, k, on, at }
}

/// I08: what a key says has its name on it and that it's a program, and people hear of it and answer.
#[test]
fn a_program_comments_and_is_answered() {
    let t = talk("v1d-talk");
    let (c, k, at) = (&t.c, &t.k, &t.at);
    let events = c.ben.listen(&c.l, 0);
    let text = format!("<@{}> This has no owner. Neither <@{}> nor <@{}> hears of it", c.cleo.id, c.dan.id, k.id);
    let once = [("idempotency-key", "c")];
    let body = json!({ "anchor": t.on, "category": "inaccuracy", "text": text });
    let a = k.with("POST", at, Some(body.clone()), &once);
    let v = a.json.clone();
    assert_eq!((a.status, v["name"].as_str(), v["program"].as_bool(), v["user"].as_str(), v["about"].as_str(), v["replies"].as_u64()), (201, Some("Checks (program)"), Some(true), Some(k.id.as_str()), Some("Shop"), Some(0)), "{}", a.text);
    assert_eq!((v["text"].as_str().unwrap().matches("@somebody").count(), v["people"][&c.cleo.id].as_str(), v["anchor"]["x"].as_f64()), (2, Some("Cleo"), Some(1.0)));
    // whoever has it open sees it at once
    assert_eq!(events.wait("thread")["messages"][0]["name"], "Checks (program)");
    c.s.s.store.db().execute("DELETE FROM answers", []).unwrap();
    assert_eq!(k.with("POST", at, Some(body), &once).ok()["id"], v["id"]);
    c.s.pass(WAIT + 1);
    c.s.s.mail_notices().unwrap();
    let mail = c.mail();
    assert_eq!((mail.len(), mail[0].to.as_str()), (1, "cleo@example.com"));
    assert!(mail[0].subject.starts_with("Checks (program) mentioned you in a comment on Shop"), "{}", mail[0].subject);
    // a viewer answers, by the app. The key has no mailbox, so nothing is sent to nobody
    let id = s(&v["id"]);
    let threads = format!("/landscapes/{}/threads", c.l);
    c.cleo.send("POST", &format!("{threads}/{id}/messages"), Some(json!({ "id": "cleos", "text": "It's Ben's" }))).ok();
    c.s.pass(WAIT + 1);
    c.s.s.mail_notices().unwrap();
    assert_eq!(c.mail(), []);
    let n: i64 = c.s.s.store.db().query_row("SELECT count(*) FROM notices WHERE user = ?", [&k.id], |r| r.get(0)).unwrap();
    assert_eq!(n, 0);
    let r = items(k.get(&format!("{at}/{id}/replies")));
    assert_eq!((r.len(), r[0]["id"].as_str(), r[0]["name"].as_str(), r[0]["program"].as_bool(), r[0]["comment"].as_str()), (1, Some("cleos"), Some("Cleo"), Some(false), Some(id.as_str())));
    // it answers, changes what it said, and takes it back
    let mine = k.send("POST", &format!("{at}/{id}/replies"), Some(json!({ "text": "Thanks" }))).ok();
    let one = format!("{at}/{id}/replies/{}", s(&mine["id"]));
    let v = k.send("PATCH", &one, Some(json!({ "text": "Thank you" }))).ok();
    assert_eq!((v["text"].as_str(), v["edited"].is_i64(), k.get(&one).ok()), (Some("Thank you"), true, v.clone()));
    assert_eq!((k.send("PATCH", &format!("{at}/{id}/replies/cleos"), Some(json!({ "text": "x" }))).status, k.send("DELETE", &format!("{at}/{id}/replies/cleos"), None).status), (403, 403));
    assert_eq!((k.send("DELETE", &one, None).status, k.get(&one).status), (204, 404));
    // the comment itself is no answer, so it can't be deleted as one
    let itself = format!("{at}/{id}/replies/{id}");
    assert_eq!((k.get(&itself).status, k.send("DELETE", &itself, None).status, k.get(&format!("{at}/{id}")).status), (404, 404, 200));
    // others answered, so all of it is only for admins to delete
    assert_eq!(k.send("DELETE", &format!("{at}/{id}"), None).status, 403);
    let v = k.send("PATCH", &format!("{at}/{id}"), Some(json!({ "resolved": true, "text": "It had no owner", "category": "todo" }))).ok();
    assert_eq!((v["resolved"].is_i64(), v["resolvedBy"].as_str(), v["text"].as_str(), v["category"].as_str()), (true, Some("Checks (program)"), Some("It had no owner"), Some("todo")));
    // what somebody else began: a key that writes sorts it as an editor does, and never changes their words
    let theirs = c.cleo.send("POST", &threads, Some(json!({ "id": "q1", "anchor": { "diagram": t.on["diagram"], "x": 5.0, "y": 5.0 }, "text": "Why?" }))).ok();
    assert_eq!(theirs["messages"][0]["name"], "Cleo");
    let a = k.send("PATCH", &format!("{at}/q1"), Some(json!({ "pinned": true, "text": "Because" })));
    assert_eq!((a.status, k.get(&format!("{at}/q1")).ok()["pinned"].as_bool()), (403, Some(false)), "all of it or nothing");
    k.send("PATCH", &format!("{at}/q1"), Some(json!({ "pinned": true }))).ok();
    // found by what they are
    let find = |q: &str| items(k.get(&format!("{at}?{q}"))).iter().map(|v| s(&v["id"])).collect::<Vec<_>>();
    assert_eq!(find(""), ["q1".to_string(), id.clone()], "the newest first");
    for (q, which) in [("resolved=true", &id), ("resolved=false", &"q1".to_string()), ("pinned=true", &"q1".into()), ("category=todo", &id), ("text=bens", &id), (&format!("by={}", c.cleo.id), &"q1".into()), (&format!("object={}", s(&t.on["object"])), &id)] {
        assert_eq!(find(q).len(), usize::from(q != "text=bens"), "{q}");
        assert!(q == "text=bens" || find(q)[0] == *which, "{q}");
    }
    assert_eq!((find("text=ben's"), find("diagram=none").len(), k.get(&format!("{at}?colour=red")).status), (vec![id.clone()], 0, 400));
    let admin = c.ann.program(&c.o, "Admin", "admin", &[]);
    assert_eq!((admin.send("DELETE", &format!("{at}/{id}"), None).status, find("")), (204, vec!["q1".to_string()]));
    let who = items(k.get(&format!("/landscapes/{}/readers", c.l)));
    assert_eq!(who.iter().map(|p| s(&p["name"])).collect::<Vec<_>>(), ["Ann", "Ben", "Cleo"]);
    // none of it has a revision of the landscape
    assert_eq!(k.with("PATCH", &format!("{at}/q1"), Some(json!({ "pinned": false })), &[("expected-revision", "0")]).status, 400);
}

/// I08: a key that reads only reads, one for elsewhere sees nothing, and neither does whoever has a link.
#[test]
fn others_get_at_nothing() {
    let t = talk("v1d-others");
    let (c, at) = (&t.c, &t.at);
    let new = || json!({ "anchor": t.on, "text": "Hello" });
    let id = s(&t.k.send("POST", at, Some(new())).ok()["id"]);
    let answer = s(&t.k.send("POST", &format!("{at}/{id}/replies"), Some(json!({ "text": "And more" }))).ok()["id"]);
    c.ann.send("PATCH", &format!("/organizations/{}", c.o), Some(json!({ "settings": { "links": true, "editorsShare": true } }))).ok();
    let links = format!("/landscapes/{}/links", c.l);
    let link = t.k.send("POST", &links, Some(json!({ "what": { "kind": "landscape" } }))).ok();
    let one = format!("{links}/{}", s(&link["link"]["id"]));
    let token = s(&link["address"]).rsplit('/').next().unwrap().to_string();
    let asked: Vec<(&str, String, Option<Value>)> = vec![
        ("GET", at.clone(), None), ("GET", format!("{at}/{id}"), None), ("GET", format!("{at}/{id}/replies"), None), ("GET", format!("{at}/{id}/replies/{answer}"), None), ("GET", format!("/landscapes/{}/readers", c.l), None),
        ("POST", at.clone(), Some(new())), ("PATCH", format!("{at}/{id}"), Some(json!({ "resolved": true }))), ("DELETE", format!("{at}/{id}"), None), ("POST", format!("{at}/{id}/replies"), Some(json!({ "text": "x" }))),
        ("PATCH", format!("{at}/{id}/replies/{answer}"), Some(json!({ "text": "x" }))), ("DELETE", format!("{at}/{id}/replies/{answer}"), None),
        ("GET", links.clone(), None), ("GET", one.clone(), None), ("POST", links.clone(), Some(json!({ "what": { "kind": "landscape" } }))), ("PATCH", one.clone(), Some(json!({ "name": "x" }))),
        ("POST", format!("{one}/rotate"), Some(json!({}))), ("DELETE", one.clone(), None),
    ];
    let reads = c.ann.program(&c.o, "Report", "read", &[]);
    let second = c.ann.landscape(&c.o);
    let elsewhere = c.ann.program(&c.o, "Elsewhere", "admin", &[&second]);
    let other = c.dan.program(&c.other, "Other", "admin", &[]);
    for (i, (m, p, b)) in asked.iter().enumerate() {
        assert_eq!(reads.send(m, p, b.clone()).status, if i < 5 { 200 } else { 403 }, "{m} {p}");
        for k in [&elsewhere, &other] {
            assert_eq!(k.send(m, p, b.clone()).status, 404, "{m} {p}");
        }
        // with a link, however it's shown
        let url = format!("{}/api/v1{p}", c.s.address);
        let body = b.as_ref().map(|b| b.to_string());
        for h in [("authorization", format!("Bearer {token}")), ("x-excalipanel-link", token.clone())] {
            let a = http(m, &url, &[(h.0, &h.1)], body.as_ref().map(|b| ("application/json", b.as_bytes())));
            assert_eq!(a.status, 401, "{m} {p}");
        }
    }
    // nor by what a link shows
    for p in ["about", "model"] {
        let a = http("GET", &format!("{}/view/{token}/{p}", c.s.address), &[], None);
        assert!(a.status == 200 && !a.text.contains("And more") && !a.text.contains(&id), "{p}");
    }
    let invite = http("POST", &format!("{}/api/v1/organizations/{}/invitations", c.s.address, c.o), &[("x-excalipanel-link", &token)], Some(("application/json", br#"{"emails":["a@example.com"],"role":"viewer"}"#)));
    assert_eq!(invite.status, 401);
    // one of this landscape isn't there by way of another
    let whole = c.ann.program(&c.o, "Admin", "admin", &[]);
    for p in [format!("comments/{id}"), format!("comments/{id}/replies/{answer}"), format!("links/{}", s(&link["link"]["id"]))] {
        assert_eq!((whole.get(&format!("/landscapes/{second}/{p}")).status, whole.send("DELETE", &format!("/landscapes/{second}/{p}"), None).status), (404, 404), "{p}");
    }
    // revoked, it says nothing more
    c.ann.send("DELETE", &c.at(&format!("/keys/{}", t.k.id)), None);
    assert_eq!(t.k.send("POST", at, Some(new())).status, 401);
    assert_eq!(items(whole.get(at)).len(), 1);
}

/// I08: an assistant of somebody who only looks can answer, and what's said to it reaches them.
#[test]
fn an_assistant_answers_for_a_viewer() {
    let t = talk("v1d-assistant");
    let (c, at) = (&t.c, &t.at);
    c.ann.send("PATCH", &format!("/organizations/{}", c.o), Some(json!({ "settings": { "assistants": "write" } }))).ok();
    let (id, key) = c.s.s.add_assistant(&c.o, &c.cleo.id, &NewKey { name: "Helper".into(), level: Level::Write, landscapes: None, days: None }).unwrap();
    let helper = Program { id, key, address: c.s.address.clone() };
    let theirs = s(&c.ben.send("POST", &format!("/landscapes/{}/threads", c.l), Some(json!({ "id": "b1", "anchor": { "diagram": t.on["diagram"], "x": 0.0, "y": 0.0 }, "text": "Who knows?" }))).ok()["id"]);
    let r = helper.send("POST", &format!("{at}/{theirs}/replies"), Some(json!({ "text": "Cleo does" }))).ok();
    assert_eq!((r["name"].as_str(), r["program"].as_bool()), (Some("Cleo with Helper"), Some(true)));
    // as a viewer, neither pins what somebody else began, nor shares
    assert_eq!(helper.send("PATCH", &format!("{at}/{theirs}"), Some(json!({ "pinned": true }))).status, 403);
    assert_eq!(helper.get(&format!("/landscapes/{}/links", c.l)).status, 403);
    let own = s(&helper.send("POST", at, Some(json!({ "anchor": t.on, "text": "Is this right?" }))).ok()["id"]);
    c.s.pass(WAIT + 1);
    c.s.s.mail_notices().unwrap();
    c.mail();
    c.ben.send("POST", &format!("/landscapes/{}/threads/{own}/messages", c.l), Some(json!({ "id": "b2", "text": "Yes" }))).ok();
    c.s.pass(WAIT + 1);
    c.s.s.mail_notices().unwrap();
    assert_eq!(c.mail().iter().map(|m| m.to.clone()).collect::<Vec<_>>(), ["cleo@example.com"]);
}

/// I08: a link is made by the rules of the organization, its address is told once, and revoking it ends it in browsers at once.
#[test]
fn a_link_ends_when_it_is_revoked() {
    let t = talk("v1d-links");
    let (c, k) = (&t.c, &t.k);
    let links = format!("/landscapes/{}/links", c.l);
    let settings = |v: Value| c.ann.send("PATCH", &format!("/organizations/{}", c.o), Some(json!({ "settings": v }))).ok();
    let admin = c.ann.program(&c.o, "Admin", "admin", &[]);
    let what = json!({ "kind": "diagram", "id": t.on["diagram"] });
    let new = |password: &str| Some(json!({ "name": "For the wiki", "what": what, "password": password }));
    // links are off, then only for admins, then also for who edits
    assert_eq!((admin.send("POST", &links, new("")).status, k.send("POST", &links, new("")).status), (403, 403));
    settings(json!({ "links": true }));
    assert_eq!((k.send("POST", &links, new("")).status, k.get(&links).status, admin.get(&links).status), (403, 403, 200));
    settings(json!({ "editorsShare": true }));
    let once = [("idempotency-key", "link")];
    let a = k.with("POST", &links, new("correct horse"), &once);
    let address = s(&a.json["address"]);
    let token = address.rsplit('/').next().unwrap().to_string();
    let link = a.json["link"].clone();
    assert_eq!((a.status, link["name"].as_str(), link["madeBy"].as_str(), link["password"].as_bool(), link["state"].as_str(), a.json["embed"].is_string()), (201, Some("For the wiki"), Some("Checks (program)"), Some(true), Some("works"), true), "{}", a.text);
    // asked again it's the same link, without what's told once. Neither after a restart that lost the answer
    let b = k.with("POST", &links, new("correct horse"), &once);
    assert_eq!((b.status, &b.json), (201, &json!({ "link": link })));
    assert_eq!(k.with("POST", &links, new("something else"), &once).status, 409);
    c.s.s.store.db().execute("DELETE FROM answers", []).unwrap();
    let b = k.with("POST", &links, new("correct horse"), &once);
    assert_eq!((b.status, &b.json), (201, &json!({ "link": link })));
    let one = format!("{links}/{}", s(&link["id"]));
    let list = k.get(&links);
    assert!(!list.text.contains(&token) && list.json["items"].as_array().unwrap().len() == 1);
    assert_eq!(k.get(&one).ok(), link);
    c.s.s.store.db().execute_batch("PRAGMA wal_checkpoint(TRUNCATE)").unwrap();
    let whole = std::fs::read(c.s.data.join("server.db")).unwrap();
    for w in [token.as_str(), "correct horse"] {
        assert!(!whole.windows(w.len()).any(|x| x == w.as_bytes()), "{w}");
    }
    // with a password first, then without
    let about = |token: &str| http("GET", &format!("{}/view/{token}/about", c.s.address), &[], None).status;
    assert_eq!(about(&token), 401);
    let a = k.send("PATCH", &one, Some(json!({ "password": 12345678 })));
    assert!(a.status == 400 && !a.text.contains("12345678"), "{}", a.text);
    let v = k.send("PATCH", &one, Some(json!({ "password": null, "name": "For all", "hosts": ["https://wiki.example.com"] }))).ok();
    assert_eq!((v["password"].as_bool(), v["name"].as_str(), about(&token)), (Some(false), Some("For all"), 200));
    for bad in [json!({ "what": { "kind": "landscape" } }), json!({ "hosts": ["*"] }), json!({ "ends": 1 })] {
        assert_eq!(k.send("PATCH", &one, Some(bad)).status, 400);
    }
    // it's lost, so it gets another address, and the one before is closed where it's open
    let watched = c.s.watch(&token, None);
    watched.wait("ready");
    let again = k.send("POST", &format!("{one}/rotate"), Some(json!({}))).ok();
    let newer = s(&again["address"]).rsplit('/').next().unwrap().to_string();
    watched.wait("closed");
    assert_eq!((about(&token), about(&newer)), (404, 200));
    let watched = c.s.watch(&newer, None);
    watched.wait("ready");
    assert_eq!(k.send("DELETE", &one, None).status, 204);
    watched.wait("closed");
    assert_eq!((about(&newer), k.send("DELETE", &one, None).status, k.get(&one).status), (404, 404, 404));
    // one for a version stays with it, and never shows how things are now
    c.ann.open(&c.l).ask(Deed::KeepVersion { id: Some("v1".into()), name: "Q4".into(), notes: String::new() }).ok();
    let v = k.send("POST", &links, Some(json!({ "what": what, "source": { "kind": "version", "id": "v1" } }))).ok();
    assert_eq!(v["link"]["sourceName"], "Q4");
    c.ann.open(&c.l).ask(Deed::DeleteVersion { version: "v1".into() }).ok();
    assert_eq!(about(s(&v["address"]).rsplit('/').next().unwrap()), 410);
    assert_eq!(items(k.get(&links))[0]["state"], "gone");
}
