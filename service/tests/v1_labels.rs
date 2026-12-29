//! Tags, technologies and teams for other programs (I06).

mod support;
use excalidraw_rs::architecture::*;
use serde_json::{Value, json};
use support::company::*;
use support::*;

const LOGO: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><circle cx="5" cy="5" r="4" fill="#1971c2"/></svg>"##;

fn b64(b: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(b)
}

fn items(v: &Value) -> &Vec<Value> {
    v["items"].as_array().unwrap()
}

fn names(v: &Value) -> Vec<&str> {
    items(v).iter().map(|i| i["name"].as_str().unwrap()).collect()
}

/// Sends bytes as they are.
fn put(k: &Program, path: &str, mime: &str, b: &[u8]) -> Answer {
    http("PUT", &format!("{}/api/v1{path}", k.address), &[("authorization", &format!("Bearer {}", k.key))], Some((mime, b)))
}

/// I06: a tag and a private technology on an object, found by who owns it, and nothing of that for anybody else.
#[test]
fn what_is_private_stays_so() {
    let c = company("v1-private");
    let l = &c.l;
    let (admin, k, reads) = (c.ann.program(&c.o, "Admin", "admin", &[]), c.ann.program(&c.o, "Sync", "write", &[l]), c.ann.program(&c.o, "Report", "read", &[]));
    let theirs = c.dan.program(&c.other, "Theirs", "admin", &[]);
    // a technology with a picture, which was sent as it is
    let list = c.at("/technologies");
    let t = admin.send("POST", &list, Some(json!({ "name": "Ledger core", "description": "Built by us", "url": "https://example.com/ledger" })));
    assert_eq!((t.status, t.json["picture"].as_bool(), t.json["state"].as_str()), (201, Some(false), Some("private")), "{}", t.text);
    let id = t.json["id"].as_str().unwrap().to_string();
    let (one, pic) = (format!("{list}/{id}"), format!("{list}/{id}/picture"));
    assert_eq!(admin.get(&pic).status, 404);
    let up = put(&admin, &pic, "image/svg+xml", LOGO.as_bytes());
    assert_eq!((up.status, up.json["picture"].as_bool()), (200, Some(true)), "{}", up.text);
    let a = reads.get(&pic);
    assert!(a.status == 200 && a.header("content-type") == Some("image/png") && a.text.contains("PNG"));
    // somebody else can't list it, get it, or send something to the same address, also not with what the answer said
    let nothing = |a: &Answer, b: &Answer| assert_eq!((a.status, &a.text), (404, &b.text));
    let gone = |p: &str| p.replace(c.o.as_str(), "nothing");
    for p in [&list, &one, &pic] {
        nothing(&theirs.get(p), &theirs.get(&gone(p)));
    }
    nothing(&put(&theirs, &pic, "image/svg+xml", LOGO.as_bytes()), &put(&theirs, &gone(&pic), "image/svg+xml", LOGO.as_bytes()));
    assert_eq!(theirs.get(&format!("/organizations/{}/technologies/{id}/picture", c.other)).status, 404);
    assert_eq!((theirs.get(&format!("/technologies/{id}")).status, theirs.get(&format!("/technologies/{id}/picture")).status), (404, 404));
    assert_eq!(http("PUT", &format!("{}/api/v1{pic}", c.s.address), &[], Some(("image/png", b"x"))).status, 401);
    assert!(!theirs.get("/technologies?limit=200").text.contains("Ledger core"));
    // only a key for admins changes it
    for x in [&k, &reads] {
        assert_eq!((put(x, &pic, "image/svg+xml", LOGO.as_bytes()).status, x.send("PATCH", &one, Some(json!({ "name": "X" }))).status, x.send("DELETE", &one, None).status), (403, 403, 403));
    }
    // onto an object, with a tag, from another key that's only for this landscape
    let at = |p: &str| format!("/landscapes/{l}/{p}");
    let g = k.send("POST", &at("tag-groups"), Some(json!({ "name": "Danger", "icon": "shield" }))).ok()["id"].as_str().unwrap().to_string();
    let tag = k.send("POST", &at("tags"), Some(json!({ "name": "Personal data", "group": g, "color": "#ffc9c9" }))).ok()["id"].as_str().unwrap().to_string();
    let team = admin.send("POST", &c.at("/teams"), Some(json!({ "name": "Payments", "color": "#1971c2" }))).ok()["id"].as_str().unwrap().to_string();
    let body = json!({ "id": "ledger", "name": "Ledger", "kind": "system", "tags": [tag], "technologies": [id, "nomad"], "icon": id, "teams": [team] });
    let o = k.send("POST", &at("objects"), Some(body)).ok();
    assert_eq!((o["technologies"][0].as_str(), o["teams"][0].as_str(), o["technologies"].as_array().unwrap().len()), (Some(id.as_str()), Some(team.as_str()), 2));
    for (q, n) in [(format!("team={team}"), 1), (format!("team={team}&tag={tag}&technology={id}"), 1), (format!("team={team}&tag=nothing"), 0), ("team=nothing".into(), 0)] {
        assert_eq!(items(&k.get(&at(&format!("objects?{q}"))).ok()).len(), n, "{q}");
    }
    // the landscape has its own copy, with the picture, just as when the app does it
    let p = c.ben.open(l).p;
    let t = &p.model.technologies[&id];
    assert!(t.custom && t.name == "Ledger core" && p.model.technologies.len() == 2 + example_technologies(&c));
    assert_eq!(c.ben.get(&format!("/landscapes/{l}/images/{}", t.icon)).status, 200);
    assert_eq!((&p.model.teams[&team].name, p.model.teams[&team].extra.is_empty()), (&"Payments".to_string(), true));
    // what becomes of the first one later doesn't matter to it
    admin.send("PATCH", &one, Some(json!({ "name": "Ledger 2", "picture": null }))).ok();
    assert_eq!(admin.get(&pic).status, 404);
    assert_eq!(admin.send("DELETE", &one, None).status, 204);
    assert_eq!((admin.get(&one).status, k.get(&at(&format!("technologies/{id}"))).ok()["name"].as_str()), (404, Some("Ledger core")));
    assert_eq!(c.ben.get(&format!("/landscapes/{l}/images/{}", t.icon)).status, 200);
    // one of somebody else is as if it weren't there
    let other = theirs.send("POST", &format!("/organizations/{}/technologies", c.other), Some(json!({ "name": "Secret engine", "picture": b64(LOGO.as_bytes()) }))).ok()["id"].as_str().unwrap().to_string();
    let (a, b) = (k.send("PATCH", &at("objects/ledger"), Some(json!({ "technologies": [other] }))), k.send("PATCH", &at("objects/ledger"), Some(json!({ "technologies": ["nothing"] }))));
    assert_eq!((a.status, a.json["wrong"]["code"].as_str(), &a.text), (422, Some("missing-reference"), &b.text.replace("nothing", &other)));
    let foreign = c.dan.send("POST", &format!("/organizations/{}/teams", c.other), Some(json!({ "name": "Spies" }))).ok()["id"].as_str().unwrap().to_string();
    assert_eq!(k.send("PATCH", &at("objects/ledger"), Some(json!({ "teams": [foreign] }))).status, 422);
}

/// How many the example has by itself.
fn example_technologies(c: &Company) -> usize {
    let l = c.ann.landscape(&c.o);
    c.ann.open(&l).p.model.technologies.len()
}

/// Something of the catalog is there once, however often and by whom it's given to something.
#[test]
fn the_catalog_is_for_everybody() {
    let c = company("v1-catalog");
    let l = &c.l;
    let (k, reads) = (c.ann.program(&c.o, "Sync", "write", &[]), c.dan.program(&c.other, "Theirs", "read", &[]));
    let all = reads.get("/technologies?limit=200").ok();
    assert_eq!((items(&all).len(), all["next"].is_null()), (technologies::CATALOG.len(), true));
    let kafka = reads.get("/technologies/kafka").ok();
    assert_eq!((kafka["name"].as_str(), kafka["source"].as_str(), kafka["category"].as_str(), kafka["picture"].as_bool()), (Some("Apache Kafka"), Some("built-in"), Some("Messaging"), Some(false)));
    assert!(names(&reads.get("/technologies?category=messaging&text=broker").ok()).contains(&"RabbitMQ"));
    assert_eq!((items(&reads.get("/technologies?source=common").ok()).len(), reads.get("/technologies/nothing").status, reads.get("/technologies?kind=x").status), (0, 404, 400));
    let at = |p: &str| format!("/landscapes/{l}/{p}");
    let before = c.ann.open(l).p.model.technologies.len();
    for i in ["a", "b"] {
        k.send("POST", &at("objects"), Some(json!({ "id": i, "name": format!("Broker {i}"), "kind": "system", "technologies": ["pulsar"] }))).ok();
    }
    k.send("POST", &at("connections"), Some(json!({ "id": "c1", "from": "a", "to": "b", "technologies": ["pulsar", "grpc"] }))).ok();
    let m = c.ann.open(l).p.model;
    assert_eq!((m.technologies.len(), &m.objects["a"].technologies, &m.objects["b"].technologies), (before + 2, &m.objects["a"].technologies, &m.objects["a"].technologies));
    assert_eq!(m.connections["c1"].technologies[0], m.objects["a"].technologies[0]);
    // by its id and by its name in the catalog it's the same one
    let id = m.objects["a"].technologies[0].clone();
    let o = k.send("PATCH", &at("objects/a"), Some(json!({ "technologies": [id, "pulsar", "nats"], "icon": "nats" }))).ok();
    assert_eq!((o["technologies"].as_array().unwrap().len(), &o["icon"]), (2, &o["technologies"][1]), "{o}");
    // an answer that got lost
    let once = [("idempotency-key", "one")];
    let new = Some(json!({ "name": "Twice", "kind": "system", "technologies": ["rabbitmq"] }));
    let a = k.with("POST", &at("objects"), new.clone(), &once);
    c.s.s.store.db().execute("DELETE FROM answers", []).unwrap();
    let b = k.with("POST", &at("objects"), new, &once);
    assert_eq!((a.status, b.status, &a.json["id"]), (201, 201, &b.json["id"]), "{}", b.text);
    // several at once add the same
    let many: Vec<_> = (0..6).map(|i| { let (k, p) = (k.clone(), at("objects")); std::thread::spawn(move || k.send("POST", &p, Some(json!({ "name": format!("At once {i}"), "kind": "system", "technologies": ["terraform"] }))).status) }).collect();
    assert!(many.into_iter().all(|t| t.join().unwrap() == 201));
    assert_eq!(c.ann.open(l).p.model.technologies.values().filter(|t| t.icon == "terraform").count(), 1);
    // what all organizations of this server have
    let olga = c.s.user("Olga");
    let own = c.ann.send("POST", &c.at("/technologies"), Some(json!({ "name": "Ledger core", "picture": b64(LOGO.as_bytes()) }))).ok()["id"].as_str().unwrap().to_string();
    c.ann.send("POST", &c.at(&format!("/technologies/{own}/proposal")), Some(json!({ "consent": true }))).ok();
    let p = olga.get("/proposals").ok()[0]["id"].as_str().unwrap().to_string();
    olga.send("POST", &format!("/proposals/{p}"), Some(json!({ "accept": true }))).ok();
    let common = reads.get("/technologies?source=common").ok();
    let id = items(&common)[0]["id"].as_str().unwrap();
    assert_eq!((names(&common), reads.get(&format!("/technologies/{id}/picture")).status), (vec!["Ledger core"], 200));
    k.send("PATCH", &at("objects/b"), Some(json!({ "technologies": [id] }))).ok();
    assert!(c.ann.open(l).p.model.technologies[id].custom);
}

#[test]
fn pictures_are_only_pictures() {
    let c = company("v1-pictures");
    let k = c.ann.program(&c.o, "Admin", "admin", &[]);
    let list = c.at("/technologies");
    let id = k.send("POST", &list, Some(json!({ "name": "Ledger core" }))).ok()["id"].as_str().unwrap().to_string();
    let pic = format!("{list}/{id}/picture");
    let odd = r#"<svg xmlns="http://www.w3.org/2000/svg"><script>alert(1)</script></svg>"#;
    for b in [&b""[..], b"nothing", odd.as_bytes(), &vec![0; 5 << 20]] {
        assert_eq!(put(&k, &pic, "image/png", b).status, 400);
    }
    for body in [json!({ "name": "X", "picture": "%%%" }), json!({ "name": "X", "url": "javascript:alert(1)" }), json!({ "name": " " }), json!({ "nome": "X" }), json!({ "name": "X", "organization": c.other })] {
        assert_eq!(k.send("POST", &list, Some(body.clone())).status, 400, "{body}");
    }
    assert_eq!(k.send("POST", &list, Some(json!({ "name": "ledger CORE" }))).status, 409);
    assert_eq!(items(&k.get(&list).ok()).len(), 1);
    assert_eq!(names(&k.get(&format!("{list}?text=core%20ledger")).ok()), ["Ledger core"]);
    // a key for some landscapes only is never an admin of all of it
    let some = c.ann.program(&c.o, "Some", "admin", &[&c.l]);
    assert_eq!((some.get(&list).status, some.send("POST", &list, Some(json!({ "name": "X" }))).status, put(&some, &pic, "image/svg+xml", LOGO.as_bytes()).status), (200, 403, 403));
}

#[test]
fn tags_are_in_groups() {
    let c = company("v1-tags");
    let (k, reads) = (c.ann.program(&c.o, "Sync", "write", &[]), c.ann.program(&c.o, "Report", "read", &[]));
    let at = |p: &str| format!("/landscapes/{}/{p}", c.l);
    let group = |n: &str| k.send("POST", &at("tag-groups"), Some(json!({ "name": n })));
    let g = group("Danger").ok();
    let h = group("Zone").ok();
    assert!(h["order"].as_f64() > g["order"].as_f64());
    assert_eq!((group("danger").status, group(" ").status), (409, 422));
    let (g, h) = (g["id"].as_str().unwrap(), h["id"].as_str().unwrap());
    let tag = |n: &str, g: &str| k.send("POST", &at("tags"), Some(json!({ "name": n, "group": g, "color": "#a5d8ff" })));
    let t = tag("High", g).ok();
    let id = t["id"].as_str().unwrap();
    // the same name is only for another group
    assert_eq!((tag("high", g).status, tag("High", h).status, tag("Low", "nothing").status), (409, 201, 422));
    assert_eq!(k.send("PATCH", &at(&format!("tags/{id}")), Some(json!({ "group": h }))).status, 409);
    assert_eq!(k.send("PATCH", &at(&format!("tags/{id}")), Some(json!({ "color": "red; }" }))).status, 400);
    let v = k.send("PATCH", &at(&format!("tags/{id}")), Some(json!({ "name": "Very high", "color": null }))).ok();
    assert_eq!((v["name"].as_str(), v["color"].as_str()), (Some("Very high"), None));
    assert_eq!((names(&reads.get(&at(&format!("tags?group={g}"))).ok()), names(&reads.get(&at("tags?text=very")).ok())), (vec!["Very high"], vec!["Very high"]));
    // what had it stays
    k.send("POST", &at("objects"), Some(json!({ "id": "x", "name": "X", "kind": "system", "tags": [id] }))).ok();
    assert_eq!(k.send("DELETE", &at(&format!("tag-groups/{g}")), None).status, 204);
    assert_eq!((reads.get(&at(&format!("tags/{id}"))).status, reads.get(&at("objects/x")).ok()["tags"].is_null()), (404, true));
    // who may not
    let theirs = c.dan.program(&c.other, "Theirs", "admin", &[]);
    for (p, body) in [("tags", json!({ "name": "X", "group": h })), ("tag-groups", json!({ "name": "X" })), ("technologies", json!({ "name": "X" }))] {
        assert_eq!((reads.send("POST", &at(p), Some(body.clone())).status, theirs.send("POST", &at(p), Some(body)).status, theirs.get(&at(p)).status), (403, 404, 404));
    }
    // a technology that only the landscape has
    let t = k.send("POST", &at("technologies"), Some(json!({ "name": "Punch cards" }))).ok();
    let id = t["id"].as_str().unwrap();
    assert_eq!(k.send("POST", &at("technologies"), Some(json!({ "name": "punch cards" }))).status, 409);
    assert_eq!(k.send("PATCH", &at(&format!("technologies/{id}")), Some(json!({ "custom": true }))).status, 400);
    k.send("PATCH", &at(&format!("technologies/{id}")), Some(json!({ "description": "From before" }))).ok();
    assert_eq!(names(&reads.get(&at("technologies?text=before%20punch")).ok()), ["Punch cards"]);
    assert_eq!(k.send("DELETE", &at(&format!("technologies/{id}")), None).status, 204);
}

/// I06: teams with who's in them, and what they own, as far as the key goes.
#[test]
fn a_team_owns_what_the_key_may_see() {
    let c = company("v1-teams");
    let second = c.ann.landscape(&c.o);
    let (admin, k) = (c.ann.program(&c.o, "Admin", "admin", &[]), c.ann.program(&c.o, "Sync", "write", &[]));
    let some = c.ann.program(&c.o, "Some", "read", &[&c.l]);
    let teams = c.at("/teams");
    let t = admin.send("POST", &teams, Some(json!({ "name": "Payments", "color": "#1971C2" }))).ok();
    let id = t["id"].as_str().unwrap();
    let one = format!("{teams}/{id}");
    assert_eq!((admin.send("POST", &teams, Some(json!({ "name": "payments" }))).status, admin.send("POST", &teams, Some(json!({ "name": "X", "color": "red" }))).status), (409, 400));
    // people, and no keys
    let v = admin.send("PUT", &format!("{one}/members/{}", c.ben.id), None).ok();
    assert_eq!((v["members"][0]["name"].as_str(), v["members"][0]["email"].as_str()), (Some("Ben"), Some("ben@example.com")));
    for who in [&c.dan.id, &k.id, &"nothing".into()] {
        assert_eq!(admin.send("PUT", &format!("{one}/members/{who}"), None).status, 404);
    }
    // addresses are for admins
    let v = some.get(&one);
    assert!(v.status == 200 && v.text.contains("Ben") && !v.text.contains("ben@example.com"), "{}", v.text);
    // it owns something in both, and more than the page of the organization shows
    for (l, n) in [(&c.l, 3), (&second, 205)] {
        let put = (0..n).map(|i| Command::Put { record: Record::Object(Object { id: format!("o{i}"), name: format!("Owned {i:03}"), teams: vec![id.into()], locked: i == 0, parent: None, ..Default::default() }.into()) });
        let p = c.ann.open(l);
        let root = p.p.model.objects.values().find(|o| o.kind == ObjectKind::Root).unwrap().clone();
        let team = Command::Put { record: Record::Team(Team { id: id.into(), name: "Payments".into(), color: "#1971c2".into(), ..Default::default() }.into()) };
        let put = put.map(|c| match c {
            Command::Put { record: Record::Object(o) } => Command::Put { record: Record::Object(Object { parent: Some(root.id.clone()), domain: root.domain.clone(), ..(*o).clone() }.into()) },
            c => c,
        });
        p.does([team].into_iter().chain(put).collect()).ok();
    }
    let mut seen = 0;
    let mut next = String::new();
    loop {
        let v = k.get(&format!("{one}/objects?limit=100{next}")).ok();
        seen += items(&v).len();
        let Some(n) = v["next"].as_str() else { break };
        next = format!("&cursor={n}");
    }
    assert_eq!(seen, 208);
    assert_eq!((items(&k.get(&format!("{one}/objects?locked=true")).ok()).len(), items(&k.get(&format!("{one}/objects?landscape={}", c.l)).ok()).len()), (2, 3));
    assert_eq!(items(&k.get(&format!("{one}/landscapes")).ok()).len(), 2);
    // a key for one of them doesn't learn of the other
    let v = some.get(&format!("{one}/landscapes"));
    assert_eq!((items(&v.json).len(), v.json["items"][0]["objects"].as_u64(), v.text.contains(second.as_str())), (1, Some(3), false));
    assert_eq!(items(&some.get(&format!("{one}/objects")).ok()).len(), 3);
    assert_eq!(items(&some.get(&format!("{one}/objects?landscape={second}")).ok()).len(), 0);
    // another name is brought to where it's known
    admin.send("PATCH", &one, Some(json!({ "name": "Billing" }))).ok();
    assert_eq!(c.ann.open(&second).p.model.teams[id].name, "Billing");
    // who may not
    let theirs = c.dan.program(&c.other, "Theirs", "admin", &[]);
    for p in [teams.clone(), one.clone(), format!("{one}/objects"), format!("{one}/landscapes")] {
        assert_eq!((theirs.get(&p).status, k.get(&p).status), (404, 200), "{p}");
    }
    for (m, p, body) in [("POST", teams.clone(), Some(json!({ "name": "X" }))), ("PATCH", one.clone(), Some(json!({ "name": "X" }))), ("DELETE", one.clone(), None), ("PUT", format!("{one}/members/{}", c.cleo.id), None)] {
        assert_eq!((k.send(m, &p, body.clone()).status, theirs.send(m, &p, body).status), (403, 404), "{m} {p}");
    }
    // deleted, it leaves what it owns to another
    let heir = admin.send("POST", &teams, Some(json!({ "name": "Heirs" }))).ok()["id"].as_str().unwrap().to_string();
    assert_eq!((admin.send("DELETE", &format!("{one}?heir=nothing"), None).status, admin.send("DELETE", &format!("{one}?heir={heir}"), None).status), (400, 204));
    assert_eq!((admin.get(&one).status, items(&admin.get(&format!("{teams}/{heir}/objects?landscape={}", c.l)).ok()).len()), (404, 3));
    // a key that was revoked has none of it any more
    c.ann.send("DELETE", &c.at(&format!("/keys/{}", admin.id)), None);
    assert_eq!(admin.get(&teams).status, 401);
}
