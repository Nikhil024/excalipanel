//! Decisions, proposals, versions and going back, for other programs (I07).

mod support;
use serde_json::{Value, json};
use support::company::*;
use support::*;

fn items(v: &Value) -> &Vec<Value> {
    v["items"].as_array().unwrap()
}

fn said(a: &Answer) -> (u16, &str) {
    (a.status, a.json["error"].as_str().unwrap_or_default())
}

fn wrong(a: &Answer) -> (u16, &str) {
    (a.status, a.json["wrong"]["code"].as_str().unwrap_or_default())
}

struct Place {
    c: Company,
    admin: Program,
    k: Program,
    reads: Program,
    theirs: Program,
}

fn place(name: &str) -> Place {
    let c = company(name);
    let (admin, k, reads, theirs) = (c.ann.program(&c.o, "Admin", "admin", &[]), c.ann.program(&c.o, "Sync", "write", &[]), c.ann.program(&c.o, "Report", "read", &[]), c.dan.program(&c.other, "Theirs", "admin", &[]));
    k.send("POST", &format!("/landscapes/{}/objects", c.l), Some(json!({ "id": "stock", "name": "Stock", "kind": "system" }))).ok();
    Place { c, admin, k, reads, theirs }
}

impl Place {
    fn at(&self, p: &str) -> String {
        format!("/landscapes/{}/{p}", self.c.l)
    }
    fn send(&self, m: &str, p: &str, v: Value) -> Answer {
        self.k.send(m, &self.at(p), Some(v))
    }
    fn get(&self, p: &str) -> Value {
        self.reads.get(&self.at(p)).ok()
    }
    fn caption(&self, q: &str) -> String {
        self.get(&format!("objects/stock{q}"))["caption"].as_str().unwrap_or_default().into()
    }
}

/// I07: a proposal is merged once, what's kept of it can be read, and there's a way back with a reason.
#[test]
fn a_proposal_is_merged_once() {
    let p = place("v1-merge");
    let d = p.send("POST", "drafts", json!({ "id": "d1", "name": "Split it", "description": "Because" }));
    assert_eq!((d.status, d.json["status"].as_str(), d.json["conflicts"].as_u64(), d.json["author"].as_str()), (201, Some("in-progress"), Some(0), Some("Sync")), "{}", d.text);
    p.send("PATCH", "objects/stock?draft=d1", json!({ "caption": "As proposed" })).ok();
    p.send("POST", "objects?draft=d1", json!({ "id": "new", "name": "New one", "kind": "system" })).ok();
    assert_eq!((p.caption(""), p.caption("?draft=d1")), (String::new(), "As proposed".into()));
    let d = p.get("drafts/d1");
    let what: Vec<(&str, &str)> = d["changes"].as_array().unwrap().iter().map(|c| (c["id"].as_str().unwrap(), c["what"].as_str().unwrap())).collect();
    assert_eq!((what, &d["toDecide"], d["contributors"][0].as_str()), (vec![("new", "added"), ("stock", "changed")], &json!([]), Some("Sync")));
    // only looked at
    let v = p.send("POST", "drafts/d1/merge", json!({ "reviewed": d["reviewed"], "preview": true })).ok();
    assert_eq!((v["merged"].as_bool(), p.caption("")), (Some(false), String::new()));
    // merged, and the answer got lost
    let once = [("idempotency-key", "m1")];
    let body = Some(json!({ "reviewed": d["reviewed"] }));
    let a = p.k.with("POST", &p.at("drafts/d1/merge"), body.clone(), &once);
    assert_eq!((a.status, a.json["merged"].as_bool()), (200, Some(true)), "{}", a.text);
    p.c.s.s.store.db().execute("DELETE FROM answers", []).unwrap();
    let b = p.k.with("POST", &p.at("drafts/d1/merge"), body.clone(), &once);
    assert_eq!((b.status, &b.json["version"], b.header("revision")), (200, &a.json["version"], a.header("revision")), "{}", b.text);
    // twice is refused, and does nothing
    let seq = p.c.ann.open(&p.c.l).seq;
    let now = p.get("drafts/d1");
    assert_eq!((now["status"].as_str(), now["reviewed"].is_null()), (Some("merged"), true));
    for body in [body.unwrap(), json!({ "reviewed": { "model": 999, "draft": 999 } }), json!({ "reviewed": d["reviewed"], "preview": true })] {
        assert_eq!(said(&p.send("POST", "drafts/d1/merge", body)), (409, "conflict"));
    }
    assert_eq!(wrong(&p.send("PATCH", "objects/stock?draft=d1", json!({ "caption": "Late" }))), (422, "read-only"));
    assert_eq!(said(&p.send("PATCH", "drafts/d1", json!({ "name": "X", "archived": true }))), (409, "conflict"));
    assert_eq!((p.c.ann.open(&p.c.l).seq, p.get("drafts/d1")["name"].as_str()), (seq, Some("Split it")));
    // what's kept of it is as it was, whatever comes later
    let v = a.json["version"]["id"].as_str().unwrap();
    p.send("PATCH", "objects/stock", json!({ "caption": "Later" })).ok();
    assert_eq!((p.get(&format!("versions/{v}"))["draft"].as_str(), p.caption(&format!("?version={v}")), p.caption("")), (Some("d1"), "As proposed".into(), "Later".into()));
    // back to it, with a reason, and only by an admin of all of it
    let back = json!({ "version": v, "reason": "It didn't work out" });
    let some = p.c.ann.program(&p.c.o, "Some", "admin", &[&p.c.l]);
    assert_eq!([&p.reads, &p.k, &some, &p.theirs].map(|k| k.send("POST", &p.at("reverts"), Some(back.clone())).status), [403, 403, 403, 404]);
    for bad in [json!({ "version": v }), json!({ "version": v, "reason": "  " }), json!({ "version": "nothing", "reason": "x" })] {
        assert_eq!(p.admin.send("POST", &p.at("reverts"), Some(bad)).status, 400);
    }
    let r = p.admin.with("POST", &p.at("reverts"), Some(back.clone()), &once);
    assert_eq!((r.status, r.json["version"].as_str(), r.json["reason"].as_str(), r.json["author"].as_str(), r.json["name"].as_str()), (201, Some(v), Some("It didn't work out"), Some("Admin"), Some("Go back to Split it")), "{}", r.text);
    assert_eq!((p.caption(""), p.caption(&format!("?version={}", r.json["kept"].as_str().unwrap()))), ("As proposed".into(), "Later".into()));
    let l = p.get("reverts");
    assert_eq!((items(&l).len(), &items(&l)[0]), (1, &r.json));
    assert_eq!(p.get(&format!("reverts/{}", r.json["id"].as_str().unwrap())), r.json);
    // once is enough
    let again = p.admin.with("POST", &p.at("reverts"), Some(back.clone()), &once);
    assert_eq!((again.status, &again.json), (201, &r.json));
    assert_eq!(said(&p.admin.send("POST", &p.at("reverts"), Some(back))), (409, "conflict"));
    assert_eq!(items(&p.get("reverts")).len(), 1);
}

/// I07: nothing is merged that isn't what was looked at, and nothing is decided by itself.
#[test]
fn a_stale_merge_is_refused() {
    let p = place("v1-stale");
    p.send("POST", "drafts", json!({ "id": "d1", "name": "One" })).ok();
    p.send("PATCH", "objects/stock?draft=d1", json!({ "caption": "Mine" })).ok();
    let seen = p.get("drafts/d1")["reviewed"].clone();
    p.send("PATCH", "objects/stock", json!({ "caption": "Theirs" })).ok();
    let seq = p.c.ann.open(&p.c.l).seq;
    let a = p.send("POST", "drafts/d1/merge", json!({ "reviewed": seen }));
    assert!(said(&a) == (409, "conflict") && a.text.contains("since you looked"), "{}", a.text);
    assert_eq!(said(&p.send("POST", "drafts/d1/merge", json!({ "reviewed": seen, "preview": true }))), (409, "conflict"));
    // looked at again, there's something to decide
    assert_eq!(items(&p.get("drafts"))[0]["conflicts"], 1);
    let d = p.get("drafts/d1");
    let x = &d["toDecide"][0];
    assert_eq!((x["kind"].as_str(), x["id"].as_str(), x["field"].as_str(), x["why"].as_str(), x["draft"].as_str(), x["latest"].as_str(), x["take"].is_null()), (Some("object"), Some("stock"), Some("caption"), Some("both"), Some("Mine"), Some("Theirs"), true));
    let a = p.send("POST", "drafts/d1/merge", json!({ "reviewed": d["reviewed"] }));
    assert_eq!((said(&a), a.json["both"][0]["field"].as_str(), a.json["both"][0]["latest"].as_str()), ((409, "both"), Some("caption"), Some("Theirs")), "{}", a.text);
    let choice = |take: &str| json!({ "kind": "object", "id": "stock", "field": "caption", "take": take });
    for bad in [json!({}), json!({ "reviewed": d["reviewed"], "choices": [choice("mine")] }), json!({ "reviewed": d["reviewed"], "choices": [choice("draft"), choice("latest")] }), json!({ "reviewed": d["reviewed"], "force": true })] {
        assert_eq!(p.send("POST", "drafts/d1/merge", bad).status, 400);
    }
    assert_eq!((p.c.ann.open(&p.c.l).seq, p.get("drafts/d1")["status"].as_str()), (seq, Some("in-progress")));
    // whoever doesn't change it, or isn't there
    let body = json!({ "reviewed": d["reviewed"], "choices": [choice("draft")] });
    assert_eq!([&p.reads, &p.theirs].map(|k| k.send("POST", &p.at("drafts/d1/merge"), Some(body.clone())).status), [403, 404]);
    let v = p.send("POST", "drafts/d1/merge", body).ok();
    assert_eq!((v["conflicts"][0]["take"].as_str(), p.caption("")), (Some("draft"), "Mine".into()));
    // what's locked for others isn't merged either
    let team = p.admin.send("POST", &p.c.at("/teams"), Some(json!({ "name": "Payments" }))).ok()["id"].as_str().unwrap().to_string();
    p.send("POST", "drafts", json!({ "id": "d2", "name": "Two" })).ok();
    p.send("PATCH", "objects/stock?draft=d2", json!({ "caption": "Not mine" })).ok();
    p.admin.send("PATCH", &p.at("objects/stock"), Some(json!({ "teams": [team], "locked": true }))).ok();
    let seen = p.get("drafts/d2")["reviewed"].clone();
    assert_eq!(wrong(&p.send("POST", "drafts/d2/merge", json!({ "reviewed": seen }))), (422, "read-only"));
    assert_eq!((p.caption(""), p.get("drafts/d2")["status"].as_str()), ("Mine".into(), Some("in-progress")));
    assert_eq!(p.admin.send("POST", &p.at("drafts/d2/merge"), Some(json!({ "reviewed": seen }))).status, 200);
}

#[test]
fn proposals_are_looked_after() {
    let p = place("v1-drafts");
    let a = p.send("POST", "drafts", json!({ "name": "One", "id": "d1" }));
    let r = a.header("revision").unwrap().to_string();
    p.c.s.pass(1000);
    p.send("POST", "drafts", json!({ "name": "Two", "id": "d2" })).ok();
    assert_eq!((p.send("POST", "drafts", json!({ "name": "Again", "id": "d1" })).status, p.send("POST", "drafts", json!({ "name": " " })).status, p.send("POST", "drafts", json!({ "name": "X", "id": "../x" })).status), (422, 422, 400));
    let v = p.send("PATCH", "drafts/d1", json!({ "description": "Why" })).ok();
    assert_eq!((v["name"].as_str(), v["description"].as_str()), (Some("One"), Some("Why")));
    // somebody who had seen it before that
    let old = [("expected-revision", r.as_str())];
    let a = p.k.with("PATCH", &p.at("drafts/d1"), Some(json!({ "name": "Old" })), &old);
    assert_eq!(said(&a), (409, "conflict"));
    assert_eq!(p.k.with("DELETE", &p.at("drafts/d1"), None, &old).status, 409);
    // the other one wasn't touched since it was made, but that was later than what was seen
    assert_eq!(p.k.with("PATCH", &p.at("drafts/d2"), Some(json!({ "name": "Old" })), &old).status, 409);
    assert_eq!(p.send("PATCH", "drafts/d1", json!({ "archived": true })).ok()["status"], "archived");
    assert_eq!((items(&p.get("drafts?status=archived")).len(), items(&p.get("drafts?status=in-progress")).len(), items(&p.get("drafts")).len()), (1, 1, 2));
    // put aside it's only looked at
    assert_eq!(wrong(&p.send("PATCH", "objects/stock?draft=d1", json!({ "caption": "X" }))), (422, "read-only"));
    assert_eq!(p.send("PATCH", "drafts/d1", json!({ "archived": false })).ok()["status"], "in-progress");
    assert_eq!([&p.reads, &p.theirs].map(|k| (k.send("POST", &p.at("drafts"), Some(json!({ "name": "X" }))).status, k.send("DELETE", &p.at("drafts/d1"), None).status)), [(403, 403), (404, 404)]);
    let (x, y) = (p.theirs.get(&p.at("drafts/d1")), p.theirs.get("/landscapes/nothing/drafts/d1"));
    assert_eq!((x.status, x.text), (404, y.text));
    assert_eq!((p.k.send("DELETE", &p.at("drafts/d1"), None).status, p.k.get(&p.at("drafts/d1")).status, p.k.get(&p.at("objects/stock?draft=d1")).status), (204, 404, 404));
}

/// I07: what was, stays as it was. Only what it's called can change, and only an admin deletes it.
#[test]
fn a_version_stays_as_it_was() {
    let p = place("v1-versions");
    let a = p.send("POST", "versions", json!({ "id": "v1", "name": "First", "notes": "Before the move" }));
    assert_eq!((a.status, a.json["author"].as_str()), (201, Some("Sync")), "{}", a.text);
    let r = a.header("revision").unwrap().to_string();
    p.send("PATCH", "objects/stock", json!({ "caption": "Now" })).ok();
    // nothing of it is changed in any way
    for (m, path, v) in [
        ("PATCH", "objects/stock?version=v1", json!({ "caption": "Rewritten" })), ("DELETE", "objects/stock?version=v1", json!({})), ("POST", "decisions?version=v1", json!({ "title": "X" })), ("POST", "tags?version=v1", json!({ "name": "X", "group": "x" })),
        ("PATCH", "versions/v1", json!({ "model": {} })), ("PATCH", "versions/v1", json!({ "time": 1 })), ("PATCH", "versions/v1", json!({ "author": "Ann" })), ("PATCH", "objects/stock?draft=v1&version=v1", json!({ "caption": "X" })),
    ] {
        let a = p.admin.send(m, &p.at(path), Some(v));
        assert_eq!(said(&a), (400, "bad-request"), "{m} {path}: {}", a.text);
    }
    assert_eq!(p.admin.send("PATCH", &p.at("objects/stock?draft=v1"), Some(json!({ "caption": "X" }))).status, 404);
    assert_eq!((p.caption("?version=v1"), p.caption("")), (String::new(), "Now".into()));
    let v = p.send("PATCH", "versions/v1", json!({ "name": "The first", "notes": null })).ok();
    assert_eq!((v["name"].as_str(), v["notes"].as_str()), (Some("The first"), Some("")));
    assert_eq!(wrong(&p.send("PATCH", "versions/v1", json!({ "name": "" }))), (422, "empty-name"));
    let old = [("expected-revision", r.as_str())];
    assert_eq!(said(&p.k.with("PATCH", &p.at("versions/v1"), Some(json!({ "name": "Old" })), &old)), (409, "conflict"));
    // keeping how things are isn't what was meant if they're others by now
    assert_eq!(said(&p.k.with("POST", &p.at("versions"), Some(json!({ "name": "Then" })), &old)), (409, "conflict"));
    assert_eq!(said(&p.admin.with("POST", &p.at("reverts"), Some(json!({ "version": "v1", "reason": "x" })), &old)), (409, "conflict"));
    // twice the same is one
    let once = [("idempotency-key", "one")];
    let (a, b) = (p.k.with("POST", &p.at("versions"), Some(json!({ "name": "Second" })), &once), p.k.with("POST", &p.at("versions"), Some(json!({ "name": "Second" })), &once));
    assert_eq!((a.status, &a.text), (201, &b.text));
    let l = p.get("versions");
    assert_eq!(items(&l).iter().map(|v| v["name"].as_str().unwrap()).collect::<Vec<_>>(), ["Second", "The first"]);
    assert!(l["items"][0].get("model").is_none());
    // who deletes one
    let some = p.c.ann.program(&p.c.o, "Some", "admin", &[&p.c.l]);
    assert_eq!([&p.reads, &p.k, &some, &p.theirs].map(|k| k.send("DELETE", &p.at("versions/v1"), None).status), [403, 403, 403, 404]);
    assert_eq!([&p.reads, &p.theirs].map(|k| k.send("POST", &p.at("versions"), Some(json!({ "name": "X" }))).status), [403, 404]);
    assert_eq!((p.admin.send("DELETE", &p.at("versions/v1"), None).status, p.reads.get(&p.at("versions/v1")).status, p.reads.get(&p.at("objects/stock?version=v1")).status), (204, 404, 404));
    assert_eq!(p.admin.send("POST", &p.at("reverts"), Some(json!({ "version": "v1", "reason": "x" }))).status, 400);
    // it's noted who did that
    let j = p.c.ann.open(&p.c.l).p.journal;
    assert!(j.iter().any(|e| e.op == "delete" && e.author == "Admin" && e.subject.as_ref().is_some_and(|s| s.kind == "version")));
    assert_eq!(p.theirs.get(&p.at("versions")).status, 404);
}

/// I07: a decision goes the ways that it has in the app. Once it's accepted it's as it's written.
#[test]
fn an_accepted_decision_is_locked() {
    let p = place("v1-decisions");
    let n = items(&p.get("decisions?limit=200")).iter().map(|d| d["number"].as_u64().unwrap()).max().unwrap_or(0);
    let a = p.send("POST", "decisions", json!({ "id": "a1", "title": "Use one queue", "decision": "Orders go by one queue", "objects": ["stock"] }));
    assert_eq!((a.status, a.json["number"].as_u64(), a.json["author"].as_str(), a.json["date"].as_str(), a.json["status"].is_null()), (201, Some(n + 1), Some("Sync"), Some("2027-01-01"), true), "{}", a.text);
    // it can't begin as something else, and dates are dates
    for bad in [json!({ "title": "X", "status": "accepted" }), json!({ "title": "X", "number": 1 }), json!({ "title": "X", "date": "2026-02-30" }), json!({ "title": "X", "date": "tomorrow" })] {
        assert_eq!(p.send("POST", "decisions", bad).status, 400);
    }
    assert_eq!(wrong(&p.send("POST", "decisions", json!({ "title": "X", "objects": ["nothing"] }))), (422, "missing-reference"));
    let status = |id: &str, s: &str| p.send("PATCH", &format!("decisions/{id}"), json!({ "status": s }));
    // a draft can't be superseded, but rejected and taken up again
    assert_eq!((said(&status("a1", "superseded")), said(&status("a1", "deprecated"))), ((409, "conflict"), (409, "conflict")));
    status("a1", "rejected").ok();
    assert_eq!(said(&status("a1", "accepted")), (409, "conflict"));
    status("a1", "draft").ok();
    let v = p.send("PATCH", "decisions/a1", json!({ "status": "accepted", "summary": "One is enough" })).ok();
    let how: Vec<(&str, &str)> = v["transitions"].as_array().unwrap().iter().map(|t| (t["status"].as_str().unwrap(), t["author"].as_str().unwrap())).collect();
    assert_eq!(how, [("draft", "Sync"), ("rejected", "Sync"), ("draft", "Sync"), ("accepted", "Sync")]);
    // locked, for admins too
    for k in [&p.k, &p.admin] {
        for v in [json!({ "title": "Two queues" }), json!({ "summary": null }), json!({ "objects": [] }), json!({ "links": [{ "id": "x", "url": "https://example.com" }] })] {
            assert_eq!(wrong(&k.send("PATCH", &p.at("decisions/a1"), Some(v))), (422, "read-only"));
        }
        assert_eq!(wrong(&k.send("DELETE", &p.at("decisions/a1"), None)), (422, "read-only"));
    }
    assert_eq!((said(&status("a1", "draft")), said(&status("a1", "rejected"))), ((409, "conflict"), (409, "conflict")));
    assert_eq!(p.send("PATCH", "decisions/a1", json!({ "transitions": [] })).status, 400);
    // another one takes its place, in one step
    p.send("POST", "decisions", json!({ "id": "a2", "title": "Use two queues" })).ok();
    assert_eq!(p.send("PATCH", "decisions/a2", json!({ "supersedes": ["a1"] })).status, 400);
    assert_eq!(p.send("PATCH", "decisions/a2", json!({ "status": "accepted", "supersedes": ["nothing"] })).status, 400);
    let seq = p.c.ann.open(&p.c.l).seq;
    let v = p.send("PATCH", "decisions/a2", json!({ "status": "accepted", "supersedes": ["a1"] })).ok();
    assert_eq!((v["decisions"][0].as_str(), p.get("decisions/a1")["status"].as_str(), p.c.ann.open(&p.c.l).seq), (Some("a1"), Some("superseded"), seq + 1));
    p.send("POST", "decisions", json!({ "id": "a3", "title": "Three" })).ok();
    assert_eq!(said(&p.send("PATCH", "decisions/a3", json!({ "status": "accepted", "supersedes": ["a1"] }))), (409, "conflict"));
    assert_eq!(p.get("decisions/a3")["status"], Value::Null);
    let found = |q: &str| items(&p.get(&format!("decisions?{q}"))).iter().map(|d| d["id"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert_eq!((found("object=stock"), found("status=accepted&text=two%20queues"), found("status=superseded")), (vec!["a1".to_string()], vec!["a2".into()], vec!["a1".into()]));
    // several at once have different numbers
    let many: Vec<_> = (0..6).map(|i| { let (k, at) = (p.k.clone(), p.at("decisions")); std::thread::spawn(move || k.send("POST", &at, Some(json!({ "title": format!("At once {i}") }))).status) }).collect();
    assert!(many.into_iter().all(|t| t.join().unwrap() == 201));
    let m = p.c.ann.open(&p.c.l).p.model;
    let mut all: Vec<u32> = m.decisions.values().map(|d| d.number).collect();
    all.sort();
    all.dedup();
    assert_eq!(all.len(), m.decisions.len());
    // who may not
    assert_eq!([&p.reads, &p.theirs].map(|k| (k.send("POST", &p.at("decisions"), Some(json!({ "title": "X" }))).status, k.send("PATCH", &p.at("decisions/a3"), Some(json!({ "title": "X" }))).status)), [(403, 403), (404, 404)]);
    assert_eq!((p.k.send("DELETE", &p.at("decisions/a3"), None).status, p.theirs.get(&p.at("decisions/a1")).status), (204, 404));
}

/// Somebody else accepted it since. Whoever goes by the draft is told, and it stays as it was accepted.
#[test]
fn what_was_accepted_since_stays() {
    let p = place("v1-accepted-since");
    let r = p.send("POST", "decisions", json!({ "id": "a1", "title": "Use one queue" })).header("revision").unwrap().to_string();
    p.send("PATCH", "decisions/a1", json!({ "title": "Use a queue" })).ok();
    let old = [("expected-revision", r.as_str())];
    // it was another text that was read
    let a = p.k.with("PATCH", &p.at("decisions/a1"), Some(json!({ "status": "accepted" })), &old);
    assert_eq!(said(&a), (409, "both"), "{}", a.text);
    p.send("PATCH", "decisions/a1", json!({ "status": "accepted" })).ok();
    let a = p.k.with("PATCH", &p.at("decisions/a1"), Some(json!({ "summary": "Late" })), &old);
    assert_eq!(a.status, 409, "{}", a.text);
    let d = p.get("decisions/a1");
    assert_eq!((d["title"].as_str(), d["summary"].is_null()), (Some("Use a queue"), true));
    // a key that was revoked does none of it any more
    p.c.ann.send("DELETE", &p.c.at(&format!("/keys/{}", p.k.id)), None);
    assert_eq!(p.send("PATCH", "decisions/a1", json!({ "status": "deprecated" })).status, 401);
}

/// Everything that's given is as the description says.
#[test]
fn it_is_as_described() {
    let p = place("v1-as-described");
    let doc = excalipanel_service::v1::openapi();
    let fits = |v: &Value, schema: &str| {
        let s = json!({ "$ref": format!("#/components/schemas/{schema}"), "components": doc["components"] });
        let j = jsonschema::draft202012::new(&s).unwrap();
        let wrong: Vec<String> = j.iter_errors(v).map(|e| format!("{e} at {}", e.instance_path())).collect();
        assert!(wrong.is_empty(), "{schema}: {wrong:#?}\n{v:#}");
    };
    p.send("POST", "drafts", json!({ "id": "d1", "name": "One" })).ok();
    p.send("PATCH", "objects/stock?draft=d1", json!({ "caption": "Mine" })).ok();
    p.send("PATCH", "objects/stock", json!({ "caption": "Theirs" })).ok();
    fits(&p.get("drafts"), "PageOfDraftInfo");
    let d = p.get("drafts/d1");
    fits(&d, "DraftDetail");
    fits(&p.send("POST", "drafts/d1/merge", json!({ "reviewed": d["reviewed"], "choices": [{ "kind": "object", "id": "stock", "field": "caption", "take": "draft" }] })).ok(), "MergedDraft");
    fits(&p.get("versions"), "PageOfVersionInfo");
    p.send("PATCH", "objects/stock", json!({ "caption": "Later" })).ok();
    let v = p.get("versions")["items"][0]["id"].clone();
    fits(&p.admin.send("POST", &p.at("reverts"), Some(json!({ "version": v, "reason": "x" }))).ok(), "Revert");
    let (o, team) = (&p.c.o, p.admin.send("POST", &p.c.at("/teams"), Some(json!({ "name": "Payments" }))).ok());
    fits(&team, "TeamInfo");
    fits(&p.admin.send("POST", &format!("/organizations/{o}/technologies"), Some(json!({ "name": "Ledger core" }))).ok(), "OrganizationTechnology");
    fits(&p.reads.get("/technologies?limit=200").ok(), "PageOfCatalogTechnology");
    p.send("POST", "objects", json!({ "id": "other", "name": "Other one", "kind": "system" })).ok();
    fits(&p.send("POST", "connections", json!({ "from": "stock", "to": "other" })).ok(), "Connection");
    fits(&p.get("objects/stock/dependencies"), "PageOfDependency");
    fits(&p.send("POST", "decisions", json!({ "title": "X" })).ok(), "Decision");
}
