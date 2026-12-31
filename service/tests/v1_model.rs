//! Connections, dependencies and tables for other programs, and what an AI suggests for a connection (I04).

mod support;
use excalidraw_rs::architecture::*;
use excalipanel_service::suggest::Assistant;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use support::company::*;
use support::*;

fn items(v: &Value) -> &Vec<Value> {
    v["items"].as_array().unwrap()
}

fn ids(v: &Value) -> Vec<&str> {
    items(v).iter().map(|i| i["id"].as_str().unwrap()).collect()
}

/// Orders send what they are to a store by way of a queue.
fn orders(k: &Program, l: &str) {
    for (id, name, kind, parent) in [("orders", "Orders", "system", None), ("intake", "Intake", "app", Some("orders")), ("ledger", "Ledger", "system", None), ("book", "Order book", "store", Some("ledger")), ("queue", "Order queue", "store", Some("orders"))] {
        k.send("POST", &format!("/landscapes/{l}/objects"), Some(json!({ "id": id, "name": name, "kind": kind, "parent": parent }))).ok();
    }
}

/// I04: a system and a store with a connection by way of something, asked for from both ends.
#[test]
fn a_connection_is_seen_from_both_ends() {
    let c = company("v1-ends");
    let l = &c.l;
    let (k, reads) = (c.ann.program(&c.o, "Sync", "write", &[]), c.ann.program(&c.o, "Report", "read", &[l]));
    orders(&k, l);
    let at = format!("/landscapes/{l}/connections");
    let new = json!({ "id": "c1", "name": "Keeps orders", "from": "intake", "to": "book", "via": "queue", "labels": { "cmdb": "17" }, "handles": ["put-order"], "externalId": "x1" });
    let a = k.send("POST", &at, Some(new.clone()));
    assert_eq!((a.status, a.json["via"].as_str(), a.json["direction"].as_str()), (201, Some("queue"), None), "{}", a.text);
    assert_eq!(reads.get(&format!("{at}/c1")).ok(), a.json);
    // from both ends, and from what they're in
    let deps = |o: &str, q: &str| reads.get(&format!("/landscapes/{l}/objects/{o}/dependencies{q}")).ok();
    for (o, way, far, inside) in [("intake", "outgoing", "book", None), ("book", "incoming", "intake", None), ("orders", "outgoing", "book", Some("intake")), ("ledger", "incoming", "intake", Some("book"))] {
        let v = deps(o, "");
        let d = &items(&v)[0];
        assert_eq!((items(&v).len(), d["connection"]["id"].as_str(), d["object"].as_str(), d[way].as_bool(), d["inside"].as_str()), (1, Some("c1"), Some(far), Some(true), inside), "{o}: {v}");
        let other = if way == "outgoing" { "incoming" } else { "outgoing" };
        assert_eq!((items(&deps(o, &format!("?direction={way}"))).len(), items(&deps(o, &format!("?direction={other}"))).len()), (1, 0));
        assert_eq!(items(&deps(o, "?inside=false")).len(), usize::from(inside.is_none()));
    }
    // and found by each thing that it has
    for (q, n) in [
        ("from=intake", 1), ("from=orders", 1), ("from=book", 0), ("to=ledger", 1), ("to=intake", 0), ("via=queue", 1), ("via=book", 0), ("within=orders&text=order", 1), ("within=ledger", 1), ("label=cmdb:17", 1),
        ("label=cmdb:1", 0), ("handle=put-order", 1), ("externalId=x1", 1), ("externalId=x2", 0), ("from=orders&status=live", 1), ("from=orders&status=future", 0), ("from=nothing", 0),
    ] {
        assert_eq!(items(&reads.get(&format!("{at}?{q}")).ok()).len(), n, "{q}");
    }
    assert_eq!(reads.get(&format!("{at}?form=intake")).status, 400);
    // somebody else, a key for elsewhere, and one that only reads
    let theirs = c.dan.program(&c.other, "Theirs", "admin", &[]);
    let elsewhere = c.ann.program(&c.o, "Elsewhere", "admin", &[&c.ann.landscape(&c.o)]);
    for p in [&theirs, &elsewhere] {
        for path in [at.clone(), format!("{at}/c1"), format!("/landscapes/{l}/objects/intake/dependencies"), format!("/landscapes/{l}/objects.csv"), format!("/landscapes/{l}/dependencies.json")] {
            let (a, b) = (p.get(&path), p.get(&path.replace(l.as_str(), "nothing")));
            assert_eq!((a.status, &a.text), (404, &b.text), "{path}");
        }
        assert_eq!((p.send("POST", &at, Some(new.clone())).status, p.send("DELETE", &format!("{at}/c1"), None).status), (404, 404));
    }
    let seq = c.ann.open(l).seq;
    assert_eq!([("POST", at.clone()), ("PATCH", format!("{at}/c1")), ("DELETE", format!("{at}/c1"))].map(|(m, p)| reads.send(m, &p, Some(new.clone())).status), [403, 403, 403]);
    assert_eq!(c.ann.open(l).seq, seq);
    // without a direction it's in both
    k.send("PATCH", &format!("{at}/c1"), Some(json!({ "direction": "both" }))).ok();
    assert_eq!((items(&deps("intake", "?direction=incoming")).len(), items(&deps("intake", "?direction=outgoing")).len()), (1, 1));
    assert_eq!((k.send("DELETE", &format!("{at}/c1"), None).status, k.get(&format!("{at}/c1")).status, k.send("DELETE", &format!("{at}/c1"), None).status), (204, 404, 404));
}

/// I04: what can't be is refused the same way each time, and nothing of it is done.
#[test]
fn what_cannot_be_is_refused() {
    let c = company("v1-refused");
    let l = &c.l;
    let k = c.ann.program(&c.o, "Sync", "write", &[]);
    orders(&k, l);
    let (at, objects) = (format!("/landscapes/{l}/connections"), format!("/landscapes/{l}/objects"));
    let conn = json!({ "id": "c1", "from": "intake", "to": "book" });
    k.send("POST", &at, Some(conn.clone())).ok();
    let before = c.ann.open(l).seq;
    let wrong = |a: Answer| (a.status, a.json["wrong"]["code"].as_str().unwrap_or_default().to_string(), a.json["wrong"]["field"].as_str().unwrap_or_default().to_string());
    let w = |code: &str, field: &str| (422, code.to_string(), field.to_string());
    // parents that aren't there, can't have it, or are in it
    assert_eq!(wrong(k.send("POST", &objects, Some(json!({ "name": "X", "kind": "app", "parent": "nothing" })))), w("missing-reference", "parent"));
    assert_eq!(wrong(k.send("POST", &objects, Some(json!({ "name": "X", "kind": "component", "parent": "orders" })))), w("wrong-target", "parent"));
    assert_eq!(wrong(k.send("PATCH", &format!("{objects}/orders"), Some(json!({ "parent": "intake" })))), w("cycle", "parent"));
    // ends that aren't there, and an id that's taken
    assert_eq!(wrong(k.send("POST", &at, Some(json!({ "from": "intake", "to": "nothing" })))), w("missing-reference", "to"));
    assert_eq!(wrong(k.send("PATCH", &format!("{at}/c1"), Some(json!({ "to": "nothing" })))), w("missing-reference", "to"));
    assert_eq!(wrong(k.send("POST", &at, Some(json!({ "from": "intake", "to": "book", "technologies": ["nothing"] })))), w("missing-reference", "technologies"));
    assert_eq!(wrong(k.send("POST", &at, Some(conn))).1, "duplicate-id");
    for (p, body) in [
        (format!("{at}/c1"), json!({ "to": null })), (format!("{at}/c1"), json!({ "id": "c2" })), (format!("{at}/c1"), json!({ "created": 1 })), (format!("{at}/c1"), json!({ "labels": { "": "x" } })),
        (format!("{at}/c1"), json!({ "labels": { "a": "x".repeat(1001) } })), (format!("{objects}/intake"), json!({ "labels": { "a".repeat(65): "x" } })),
    ] {
        let a = k.send("PATCH", &p, Some(body.clone()));
        assert_eq!((a.status, a.json["error"].as_str()), (400, Some("bad-request")), "{body}: {}", a.text);
    }
    assert_eq!(c.ann.open(l).seq, before);
    // a lock is about what goes out of it
    let team = c.ann.send("POST", &c.at("/teams"), Some(json!({ "name": "Payments" }))).ok()["id"].as_str().unwrap().to_string();
    let admin = c.ann.program(&c.o, "Admin", "admin", &[]);
    admin.send("PATCH", &format!("{objects}/intake"), Some(json!({ "teams": [team], "locked": true }))).ok();
    for (m, p, body) in [("PATCH", format!("{at}/c1"), Some(json!({ "name": "X" }))), ("DELETE", format!("{at}/c1"), None), ("POST", at.clone(), Some(json!({ "from": "intake", "to": "ledger" }))), ("PATCH", format!("{at}/c1"), Some(json!({ "from": "queue" })))] {
        assert_eq!(wrong(k.send(m, &p, body)), w("read-only", "locked"), "{m} {p}");
    }
    k.send("POST", &at, Some(json!({ "from": "ledger", "to": "intake", "name": "Into it" }))).ok();
    assert_eq!(admin.send("PATCH", &format!("{at}/c1"), Some(json!({ "name": "By an admin" }))).status, 200);
}

/// I04: another end is another end everywhere, and what others did meanwhile stays.
#[test]
fn a_connection_gets_other_ends() {
    let c = company("v1-other-ends");
    let l = &c.l;
    let k = c.ann.program(&c.o, "Sync", "write", &[]);
    let at = format!("/landscapes/{l}/connections");
    let m = c.ann.open(l).p.model;
    // one that's drawn on a diagram, where something else is that isn't connected with it
    let (x, d, to) = m.diagrams.values().find_map(|d| {
        d.edges.values().find_map(|e| {
            let x = &m.connections[&e.connection];
            let free = d.placements.values().map(|p| &p.object).find(|o| **o != x.from && **o != x.to && !m.is_within(o, &x.from) && !m.is_within(&x.from, o) && m.objects[*o].kind != ObjectKind::Group);
            free.map(|o| (x.clone(), d.id.clone(), o.clone()))
        })
    }).unwrap();
    let r = k.get(&format!("{at}/{}", x.id)).header("revision").unwrap().to_string();
    let a = k.send("PATCH", &format!("{at}/{}", x.id), Some(json!({ "to": to, "description": "Goes elsewhere" })));
    assert_eq!((a.status, a.json["to"].as_str(), a.json["from"].as_str()), (200, Some(to.as_str()), Some(x.from.as_str())), "{}", a.text);
    let now = c.ann.open(l).p.model;
    assert!(now.problems().is_empty());
    for e in now.diagrams[&d].edges.values().filter(|e| e.connection == x.id) {
        assert_eq!(now.diagrams[&d].placements[&e.to].object, to);
    }
    // whoever goes by how it was is told, unless it's about something else
    let old = [("expected-revision", r.as_str())];
    let a = k.with("PATCH", &format!("{at}/{}", x.id), Some(json!({ "description": "Old" })), &old);
    assert_eq!((a.status, a.json["error"].as_str(), a.json["both"][0]["field"].as_str()), (409, Some("both"), Some("description")), "{}", a.text);
    let v = k.with("PATCH", &format!("{at}/{}", x.id), Some(json!({ "status": "deprecated" })), &old).ok();
    assert_eq!((v["description"].as_str(), v["status"].as_str()), (Some("Goes elsewhere"), Some("deprecated")));
    // asked for twice, it's there once
    let once = [("idempotency-key", "one")];
    let new = Some(json!({ "from": x.from, "to": to, "name": "Once only" }));
    let (a, b) = (k.with("POST", &at, new.clone(), &once), k.with("POST", &at, new.clone(), &once));
    c.s.s.store.db().execute("DELETE FROM answers", []).unwrap();
    let again = k.with("POST", &at, new, &once);
    assert_eq!((a.status, &a.text, &again.json), (201, &b.text, &b.json));
    assert_eq!(items(&k.get(&format!("{at}?text=once%20only")).ok()).len(), 1);
    // in a proposal it's only there, and a version is as it was
    let draft = c.ann.open(l).ask(shared::Deed::NewDraft { id: Some("d1".into()), name: "Try".into(), description: String::new() });
    draft.ok();
    c.ann.open(l).ask(shared::Deed::KeepVersion { id: Some("v1".into()), name: "Then".into(), notes: String::new() }).ok();
    k.send("PATCH", &format!("{at}/{}?draft=d1", x.id), Some(json!({ "name": "Tried" }))).ok();
    let name = |q: &str| k.get(&format!("{at}/{}{q}", x.id)).ok()["name"].as_str().unwrap_or_default().to_string();
    assert_eq!((name("?draft=d1"), name(""), name("?version=v1")), ("Tried".into(), x.name.clone(), x.name.clone()));
    k.send("DELETE", &format!("{at}/{}", x.id), None);
    assert_eq!((name("?draft=d1"), name("?version=v1")), ("Tried".into(), x.name.clone()));
    for (m, body) in [("PATCH", Some(json!({ "name": "Rewritten" }))), ("DELETE", None)] {
        assert_eq!(k.send(m, &format!("{at}/{}?version=v1", x.id), body).status, 400);
    }
    assert_eq!(name("?version=v1"), x.name);
}

#[test]
fn tables_are_for_others() {
    let c = company("v1-tables");
    let l = &c.l;
    let (k, reads) = (c.ann.program(&c.o, "Sync", "write", &[]), c.ann.program(&c.o, "Report", "read", &[]));
    orders(&k, l);
    k.send("POST", &format!("/landscapes/{l}/connections"), Some(json!({ "id": "c1", "name": "=1+1", "from": "intake", "to": "book", "via": "queue", "description": "Ask jo@example.com" }))).ok();
    let a = reads.get(&format!("/landscapes/{l}/objects.csv?object=orders"));
    assert_eq!((a.status, a.header("content-type"), a.header("content-disposition"), a.header("ratelimit-limit")), (200, Some("text/csv"), Some("attachment; filename=\"objects.csv\""), Some("30")));
    let rows: Vec<&str> = a.text.trim_start_matches('\u{feff}').lines().collect();
    assert_eq!(rows.len(), 4, "{rows:?}");
    assert!(rows[0].starts_with("id,name,type,") && rows.iter().any(|r| r.starts_with("intake,Intake,app,")));
    // each has where people find it
    assert!(rows.iter().any(|r| r.ends_with(&format!(",{}/landscapes/{l}?object=intake", c.s.address))), "{rows:?}");
    // nothing in it is calculated, and it has nobody's address
    let a = reads.get(&format!("/landscapes/{l}/connections.csv"));
    assert!(a.text.contains("c1,'=1+1,intake") && !a.text.contains("jo@example.com"), "{}", a.text);
    let v = reads.get(&format!("/landscapes/{l}/dependencies.json?object=orders"));
    assert_eq!((v.json["format"].as_str(), v.json["objects"].as_array().unwrap().len()), (Some("excalipanel-dependencies"), 3));
    let queue = v.json["objects"].as_array().unwrap().iter().find(|o| o["id"] == "queue").unwrap();
    assert_eq!(queue["through"], json!(["c1"]));
    assert_eq!(["?object=nothing", "?object=orders&domain=x", "?objekt=orders"].map(|q| reads.get(&format!("/landscapes/{l}/objects.csv{q}")).status), [404, 400, 400]);
}

// --------------------------------------------------------------------------- the AI

type Heard = Arc<Mutex<Vec<(String, Value)>>>;

/// Something on this computer that answers as an AI does.
fn fake_ai(answer: &'static str) -> (String, Heard) {
    use axum::routing::post;
    let heard: Heard = Arc::default();
    let h = heard.clone();
    let l = runtime().block_on(tokio::net::TcpListener::bind("127.0.0.1:0")).unwrap();
    let at = format!("http://{}/v1", l.local_addr().unwrap());
    let r = axum::Router::new().route("/v1/chat/completions", post(async move |headers: axum::http::HeaderMap, axum::Json(v): axum::Json<Value>| {
        h.lock().unwrap().push((headers.get("authorization").and_then(|a| a.to_str().ok()).unwrap_or_default().into(), v));
        if answer.is_empty() {
            return (axum::http::StatusCode::UNAUTHORIZED, axum::Json(json!({ "error": { "message": "wrong key top-secret at http://10.0.0.7" } })));
        }
        (axum::http::StatusCode::OK, axum::Json(json!({ "choices": [{ "message": { "content": answer }, "finish_reason": "stop" }] })))
    }));
    runtime().spawn(async move { axum::serve(l, r).await });
    (at, heard)
}

const ANSWER: &str = r#"Here: {"suggestions": [{"record": "C1", "description": "Sends each order [O1] to the book.", "name": "Renamed"}, {"record": "O1", "description": "Not asked for"}]}"#;

fn with_ai(name: &str, at: &str) -> Company {
    let c = company_with(name, |c| c.ai = Some(Arc::new(Assistant::new(at, "small-1", "top-secret").unwrap())));
    orders(&c.ann.program(&c.o, "Setup", "write", &[]), &c.l);
    let m = c.ann.open(&c.l);
    let link = Connection { id: "c1".into(), from: "intake".into(), to: "book".into(), name: "Keeps orders".into(), description: "Ask jo@example.com or see https://x.example.com/?token=abcdefghijklmnop1234".into(), ..Default::default() };
    m.does(vec![Command::Put { record: Record::Connection(link.into()) }]).ok();
    c
}

fn ai_settings(c: &Company, v: Value) {
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": v }))).ok();
}

/// I04: an AI is only asked if the organization wants that, gets no more than it has to, and changes nothing.
#[test]
fn an_ai_only_suggests() {
    let (at, heard) = fake_ai(ANSWER);
    let c = with_ai("v1-ai", &at);
    let k = c.ann.program(&c.o, "Sync", "write", &[]);
    let to = |id: &str| format!("/landscapes/{}/connections/{id}/suggest-description", c.l);
    let ask = |id: &str, v: Value| k.send("POST", &to(id), Some(v));
    let count = || heard.lock().unwrap().len();
    // it's off at first, and the answer is the same whatever is asked about
    let (a, b) = (ask("c1", json!({})), ask("nothing", json!({})));
    assert_eq!((a.status, a.json["error"].as_str(), &a.text), (403, Some("not-allowed"), &b.text));
    // on, but not for this model
    ai_settings(&c, json!({ "ai": true, "aiModels": ["large-2"] }));
    let a = ask("c1", json!({}));
    assert!(a.status == 403 && a.text.contains("other models"), "{}", a.text);
    ai_settings(&c, json!({ "aiModels": ["Small-1"] }));
    assert_eq!((count(), ask("nothing", json!({})).status), (0, 404));
    // first what would be sent
    let seq = c.ann.open(&c.l).seq;
    let p = ask("c1", json!({ "preview": true })).ok();
    assert_eq!((count(), p["description"].is_null(), p["model"].as_str()), (0, true, Some("small-1")));
    let v = ask("c1", json!({})).ok();
    assert_eq!((v["description"].as_str(), &v["sent"]), (Some("Sends each order to the book."), &p["sent"]));
    let (auth, body) = heard.lock().unwrap()[0].clone();
    assert_eq!((auth.as_str(), body["model"].as_str()), ("Bearer top-secret", Some("small-1")));
    let said: Vec<&Value> = body["messages"].as_array().unwrap().iter().map(|m| &m["content"]).collect();
    assert_eq!(json!(said), p["sent"], "it's what was shown, to the letter");
    let sent = p["sent"].to_string();
    assert!(sent.contains("Keeps orders") && !sent.contains("jo@example.com") && !sent.contains("abcdefghijklmnop1234"), "{sent}");
    // nothing was changed by it, neither what it was asked about nor what it said besides
    assert_eq!(c.ann.open(&c.l).seq, seq);
    // what's left out isn't sent
    let domain = c.ann.open(&c.l).p.model.objects["intake"].domain.clone();
    assert_eq!((ask("c1", json!({ "withoutDomains": [domain] })).status, ask("c1", json!({ "withoutDomains": ["nothing"] })).status, count()), (400, 400, 1));
    // asked twice for the same, it's asked once
    let once = [("idempotency-key", "s1")];
    let (a, b) = (k.with("POST", &to("c1"), Some(json!({})), &once), k.with("POST", &to("c1"), Some(json!({})), &once));
    assert_eq!((a.status, &a.text, count()), (200, &b.text, 2));
    // who may not
    let reads = c.ann.program(&c.o, "Report", "read", &[]);
    let theirs = c.dan.program(&c.other, "Theirs", "write", &[]);
    assert_eq!((reads.send("POST", &to("c1"), Some(json!({}))).status, theirs.send("POST", &to("c1"), Some(json!({}))).status, count()), (403, 404, 2));
    ai_settings(&c, json!({ "ai": false }));
    assert_eq!((ask("c1", json!({})).status, ask("c1", json!({ "preview": true })).status, count()), (403, 403, 2));
}

#[test]
fn without_an_ai_it_says_so() {
    // none at all
    let c = company("v1-no-ai");
    let k = c.ann.program(&c.o, "Sync", "write", &[]);
    let any = c.ann.open(&c.l).p.model.connections.keys().next().unwrap().clone();
    let to = format!("/landscapes/{}/connections/{any}/suggest-description", c.l);
    assert_eq!(k.send("POST", &to, Some(json!({}))).status, 403);
    ai_settings(&c, json!({ "ai": true }));
    let a = k.send("POST", &to, Some(json!({})));
    assert!(a.status == 409 && a.text.contains("no AI"), "{}", a.text);
    // one that says no: what it says is for the log
    let (at, _) = fake_ai("");
    let c = with_ai("v1-bad-ai", &at);
    ai_settings(&c, json!({ "ai": true }));
    let k = c.ann.program(&c.o, "Sync", "write", &[]);
    let ask = || k.send("POST", &format!("/landscapes/{}/connections/c1/suggest-description", c.l), Some(json!({})));
    let a = ask();
    assert!(a.status == 409 && !a.text.contains("top-secret") && !a.text.contains("10.0.0.7"), "{}", a.text);
    // and one that talks nonsense
    let (at, _) = fake_ai("I'd rather not.");
    let c = with_ai("v1-odd-ai", &at);
    ai_settings(&c, json!({ "ai": true }));
    let k = c.ann.program(&c.o, "Sync", "write", &[]);
    assert_eq!(k.send("POST", &format!("/landscapes/{}/connections/c1/suggest-description", c.l), Some(json!({}))).status, 409);
}

#[test]
fn an_ai_is_set_up_with_care() {
    use excalidraw_rs::ai::Service;
    use excalipanel_service::config::Config;
    // those that the app knows are asked in their own way
    assert_eq!(["https://api.openai.com/v1/", "https://ai.example.com/v1", "http://localhost:11434/v1"].map(Service::at), [Service::OpenAi, Service::Compatible, Service::Compatible]);
    let of = |all: &[(&str, &str)]| {
        let all: Vec<(String, String)> = all.iter().map(|(k, v)| (format!("EXCALIPANEL_{k}"), v.to_string())).chain([("EXCALIPANEL_ADDRESS".into(), "https://x.example.com".into())]).collect();
        Config::from_env(|n| all.iter().find(|a| a.0 == n).map(|a| a.1.clone()))
    };
    assert!(of(&[]).unwrap().ai.is_none());
    let c = of(&[("AI", "https://ai.example.com/v1/"), ("AI_MODEL", "small-1"), ("AI_KEY", "top-secret")]).unwrap();
    assert_eq!(c.ai.as_ref().unwrap().model(), "small-1");
    // it can end up in logs
    assert!(!format!("{c:?}").contains("top-secret"));
    assert!(of(&[("AI", "http://localhost:11434/v1"), ("AI_MODEL", "small-1")]).is_ok());
    for bad in [vec![("AI", "https://ai.example.com/v1")], vec![("AI_MODEL", "small-1")], vec![("AI", "http://ai.example.com/v1"), ("AI_MODEL", "small-1")], vec![("AI", "http://localhost@ai.example.com"), ("AI_MODEL", "small-1")]] {
        assert!(of(&bad).is_err(), "{bad:?}");
    }
}

/// Nobody has to wait for others by a list that's long.
#[test]
fn connections_come_in_pages() {
    let c = company("v1-connection-pages");
    let k = c.ann.program(&c.o, "Sync", "write", &[]);
    orders(&k, &c.l);
    let at = format!("/landscapes/{}/connections", c.l);
    for i in 0..5 {
        k.send("POST", &at, Some(json!({ "id": format!("p{i}"), "name": "Same name", "from": "intake", "to": "book" }))).ok();
    }
    let a = k.get(&format!("{at}?text=same&limit=3")).ok();
    let b = k.get(&format!("{at}?text=same&limit=3&cursor={}", a["next"].as_str().unwrap())).ok();
    assert_eq!((ids(&a), ids(&b), b["next"].is_null()), (vec!["p0", "p1", "p2"], vec!["p3", "p4"], true));
}

/// Another kind or parent changes what's on diagrams, and that isn't done behind anybody's back.
#[test]
fn an_object_becomes_another_kind() {
    let c = company("v1-kind");
    let k = c.ann.program(&c.o, "Sync", "write", &[]);
    let m = c.ann.open(&c.l).p.model;
    let bank = support::id(&m, "Bank");
    let at = format!("/landscapes/{}/objects/{bank}", c.l);
    let kind = |q: &str| k.send("PATCH", &format!("{at}{q}"), Some(json!({ "kind": "app", "parent": support::id(&m, "Mail service") })));
    let a = kind("");
    assert!(a.status == 409 && a.text.contains("taken off the diagram Business"), "{}", a.text);
    assert_eq!(c.ann.open(&c.l).p.model.objects[&bank], m.objects[&bank]);
    let v = kind("?adapt=true").ok();
    assert_eq!((v["kind"].as_str(), v["parent"].as_str()), (Some("app"), Some(support::id(&m, "Mail service").as_str())));
    let now = c.ann.open(&c.l).p.model;
    assert!(now.problems().is_empty() && now.diagrams.values().filter(|d| d.name == "Business").all(|d| d.placements.values().all(|p| p.object != bank)));
    // what can't be stays so
    assert_eq!(k.send("PATCH", &format!("{at}?adapt=true"), Some(json!({ "kind": "actor" }))).status, 422);
    assert_eq!(k.send("PATCH", &at, Some(json!({ "kind": "root" }))).status, 422);
}
