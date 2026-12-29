//! What the API is: its description, keys and what they may, limits, and asking twice.

mod support;
use excalidraw_rs::architecture::*;
use excalipanel_service::v1::{ALL, Gives, ledger, openapi};
use serde_json::{Value, json};
use std::collections::BTreeSet;
use support::*;

/// An organization with the example, and somebody who's its admin.
fn place(name: &str) -> (Server, User, Id, Id) {
    let s = Server::start(name);
    let ann = s.user("Ann");
    let o = ann.organization("Acme");
    let l = ann.landscape(&o);
    (s, ann, o, l)
}

/// Checks something against a schema of the description, by its name.
#[track_caller]
fn fits(v: &Value, schema: &str) {
    let mut s = json!({ "$ref": format!("#/components/schemas/{schema}") });
    s["components"] = openapi()["components"].clone();
    let j = jsonschema::draft202012::new(&s).unwrap();
    let wrong: Vec<String> = j.iter_errors(v).map(|e| format!("{} at {}", e, e.instance_path())).collect();
    assert!(wrong.is_empty(), "{schema}: {wrong:#?}\n{v:#}");
}

// ------------------------------------------------------------------ I01, the description

#[test]
fn the_description_is_whole() {
    let d = openapi();
    assert_eq!((d["openapi"].as_str(), d["info"]["version"].as_str()), (Some("3.1.0"), Some("1.0")));
    let mut ids = BTreeSet::new();
    for o in ALL.iter() {
        assert!(ids.insert(o.id), "{} is there twice", o.id);
        let x = &d["paths"][o.path][o.method.as_str().to_lowercase()];
        assert_eq!(x["operationId"], o.id);
        // each part of the address is described
        for p in o.path.split('/').filter_map(|p| p.strip_prefix('{')?.strip_suffix('}')) {
            assert!(x["parameters"].as_array().unwrap().iter().any(|q| q["name"] == p && q["in"] == "path"), "{}: {p}", o.id);
        }
        let given = x["responses"].as_object().unwrap().keys().any(|k| k.starts_with('2'));
        assert!(given && (matches!(o.gives, Gives::Nothing) == x["responses"].get("204").is_some()), "{}", o.id);
    }
    // whatever is referred to is there, and each schema is one
    let mut refs = BTreeSet::new();
    fn walk(v: &Value, refs: &mut BTreeSet<String>) {
        match v {
            Value::Object(m) => {
                refs.extend(m.get("$ref").and_then(Value::as_str).map(String::from));
                m.values().for_each(|v| walk(v, refs));
            }
            Value::Array(l) => l.iter().for_each(|v| walk(v, refs)),
            _ => {}
        }
    }
    walk(&d, &mut refs);
    for r in &refs {
        assert!(d.pointer(r.strip_prefix('#').unwrap()).is_some(), "{r} isn't there");
    }
    for (name, _) in d["components"]["schemas"].as_object().unwrap() {
        let mut s = json!({ "$ref": format!("#/components/schemas/{name}") });
        s["components"] = d["components"].clone();
        jsonschema::draft202012::new(&s).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
}

#[test]
fn nothing_that_was_looked_at_is_left_out() {
    let left: Vec<_> = ledger().into_iter().filter(|(_, ours, gap)| ours.is_empty() != gap.is_some()).collect();
    assert!(left.is_empty(), "either an operation or a reason: {left:#?}");
    let names: BTreeSet<_> = ledger().iter().map(|l| l.0).collect();
    for o in ALL.iter() {
        assert!(o.like.iter().all(|l| names.contains(l)), "{}: {:?}", o.id, o.like);
    }
}

/// The files in `docs/architecture/api` are made from the operations. `EXCALIPANEL_WRITE=1` writes them anew.
#[test]
fn the_files_are_as_they_should_be() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/architecture/api");
    let mut list = String::from("Operation that was looked at,Equivalent here,Why there's none\n");
    for (name, ours, gap) in ledger() {
        list += &format!("{name},{},{}\n", ours.join(" and "), gap.map(|g| format!("\"{}\"", g.replace('"', "'"))).unwrap_or_default());
    }
    for (file, now) in [("openapi.json", serde_json::to_string_pretty(&openapi()).unwrap() + "\n"), ("operations.csv", list)] {
        if std::env::var_os("EXCALIPANEL_WRITE").is_some() {
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join(file), &now).unwrap();
        }
        let there = std::fs::read_to_string(dir.join(file)).unwrap_or_default();
        assert!(there.replace("\r\n", "\n") == now, "{file} is an old one. Run this test with EXCALIPANEL_WRITE=1");
    }
}

#[test]
fn answers_are_as_described() {
    let (s, ann, o, l) = place("v1-described");
    let k = ann.program(&o, "Sync", "write", &[]);
    // done
    let a = k.send("POST", &format!("/landscapes/{l}/objects"), Some(json!({ "name": "Stock", "kind": "system", "labels": { "cmdb": "4711" }, "handles": ["stock"] })));
    assert_eq!(a.status, 201, "{}", a.text);
    let (stock, r) = (a.json.clone(), a.header("revision").unwrap().parse::<u64>().unwrap());
    fits(&stock, "Object");
    let id = stock["id"].as_str().unwrap();
    assert_eq!(k.get(&format!("/landscapes/{l}/objects/{id}")).ok(), stock);
    for (q, n) in [("handle=stock", 1), ("label=cmdb:4711", 1), ("label=cmdb", 1), ("label=cmdb:1", 0), ("text=stock&type=system", 1), ("type=actor&text=stock", 0)] {
        assert_eq!(k.get(&format!("/landscapes/{l}/objects?{q}")).ok()["items"].as_array().unwrap().len(), n, "{q}");
    }
    // not allowed: one that only reads
    let reads = ann.program(&o, "Report", "read", &[]);
    let a = reads.send("PATCH", &format!("/landscapes/{l}/objects/{id}"), Some(json!({ "name": "Nothing" })));
    assert_eq!((a.status, a.json["error"].as_str()), (403, Some("not-allowed")));
    fits(&a.json, "Fault");
    // makes no sense
    for body in [json!({ "nome": "x" }), json!({ "name": 1 }), json!({ "kind": "house", "name": "x" }), json!([])] {
        let a = k.send("POST", &format!("/landscapes/{l}/objects"), Some(body));
        assert_eq!((a.status, a.json["error"].as_str()), (400, Some("bad-request")), "{}", a.text);
        fits(&a.json, "Fault");
    }
    let a = k.get(&format!("/landscapes/{l}/objects?status=live&colour=red"));
    assert!(a.status == 400 && a.text.contains("colour"), "{}", a.text);
    // the model can't be like that
    let a = k.send("PATCH", &format!("/landscapes/{l}/objects/{id}"), Some(json!({ "technologies": ["nothing"] })));
    assert_eq!((a.status, a.json["error"].as_str(), a.json["wrong"]["code"].as_str(), a.json["wrong"]["field"].as_str()), (422, Some("wrong"), Some("missing-reference"), Some("technologies")), "{}", a.text);
    fits(&a.json, "Fault");
    // somebody changed the same since, and somebody something else
    k.send("PATCH", &format!("/landscapes/{l}/objects/{id}"), Some(json!({ "caption": "Knows what's there" }))).ok();
    let since = r.to_string();
    let a = k.with("PATCH", &format!("/landscapes/{l}/objects/{id}"), Some(json!({ "caption": "Old" })), &[("expected-revision", &since)]);
    assert_eq!((a.status, a.json["error"].as_str()), (409, Some("both")), "{}", a.text);
    fits(&a.json, "Fault");
    let v = k.with("PATCH", &format!("/landscapes/{l}/objects/{id}"), Some(json!({ "status": "future" })), &[("expected-revision", &since)]).ok();
    assert_eq!((v["caption"].as_str(), v["status"].as_str()), (Some("Knows what's there"), Some("future")));
    let a = k.with("PATCH", &format!("/landscapes/{l}/objects/{id}"), Some(json!({ "status": "live" })), &[("expected-revision", "999")]);
    assert_eq!(a.status, 400, "{}", a.text);
    assert_eq!(http("GET", &format!("{}/api/v1/openapi.json", s.address), &[], None).ok(), openapi());
}

#[test]
fn lists_come_in_pages() {
    let (_s, ann, o, l) = place("v1-pages");
    let k = ann.program(&o, "Sync", "write", &[]);
    for i in 0..7 {
        k.send("POST", &format!("/landscapes/{l}/domains"), Some(json!({ "name": format!("Domain {i}") }))).ok();
    }
    let all = k.get(&format!("/landscapes/{l}/domains")).ok()["items"].as_array().unwrap().clone();
    let (mut seen, mut next, mut pages) = (vec![], String::new(), 0);
    loop {
        let v = k.get(&format!("/landscapes/{l}/domains?limit=3{next}")).ok();
        seen.extend(v["items"].as_array().unwrap().clone());
        pages += 1;
        if pages == 1 {
            // one that's gone doesn't have the rest move up
            let first = v["items"][0]["id"].as_str().unwrap();
            assert_eq!(k.send("DELETE", &format!("/landscapes/{l}/domains/{first}"), None).status, 204);
        }
        let Some(n) = v["next"].as_str() else { break };
        next = format!("&cursor={n}");
    }
    assert_eq!((seen, pages), (all.clone(), all.len().div_ceil(3)));
    for q in ["limit=0", "limit=201", "cursor=nonsense!"] {
        assert_eq!(k.get(&format!("/landscapes/{l}/domains?{q}")).status, 400, "{q}");
    }
}

/// An answer that got lost can be asked for again.
#[test]
fn asking_twice_does_it_once() {
    let (s, ann, o, l) = place("v1-twice");
    let k = ann.program(&o, "Sync", "write", &[]);
    let at = format!("/landscapes/{l}/objects");
    let body = json!({ "name": "Stock", "kind": "system" });
    let once = [("idempotency-key", "first")];
    let a = k.with("POST", &at, Some(body.clone()), &once);
    let b = k.with("POST", &at, Some(body.clone()), &once);
    assert_eq!((a.status, b.status, &a.text, b.header("idempotent-replay")), (201, 201, &b.text, Some("true")));
    assert_eq!(a.header("revision"), b.header("revision"));
    // the server went down after it was done, and before the answer was kept
    s.s.store.db().execute("DELETE FROM answers", []).unwrap();
    let c = k.with("POST", &at, Some(body.clone()), &once);
    assert_eq!((c.status, &c.json["id"]), (201, &a.json["id"]), "{}", c.text);
    assert_eq!(k.get(&format!("{at}?text=stock")).ok()["items"].as_array().unwrap().len(), 1);
    // it's not for something else
    let d = k.with("POST", &at, Some(json!({ "name": "Other", "kind": "system" })), &once);
    assert_eq!((d.status, d.json["error"].as_str()), (409, Some("conflict")));
    // what somebody else calls theirs has nothing to do with it
    let other = ann.program(&o, "Another", "write", &[]);
    assert_ne!(other.with("POST", &at, Some(json!({ "name": "Stock 2", "kind": "system" })), &once).ok()["id"], a.json["id"]);
    // what went wrong can be done once it's right
    let wrong = [("idempotency-key", "second")];
    assert_eq!(k.with("PATCH", &format!("{at}/later"), Some(json!({ "caption": "x" })), &wrong).status, 404);
    k.send("POST", &at, Some(json!({ "id": "later", "name": "Later", "kind": "system" }))).ok();
    assert_eq!(k.with("PATCH", &format!("{at}/later"), Some(json!({ "caption": "x" })), &wrong).status, 200);
    let many: Vec<_> = (0..8).map(|_| { let (k, at, body) = (k.clone(), at.clone(), json!({ "name": "Many", "kind": "system" })); std::thread::spawn(move || k.with("POST", &at, Some(body), &[("idempotency-key", "third")]).status) }).collect();
    let many: Vec<u16> = many.into_iter().map(|t| t.join().unwrap()).collect();
    assert!(many.contains(&201) && many.iter().all(|s| [201, 409].contains(s)), "{many:?}");
    assert_eq!(k.get(&format!("{at}?text=many")).ok()["items"].as_array().unwrap().len(), 1);
}

// ------------------------------------------------------------------------- I02, the keys

#[test]
fn a_key_does_what_it_is_for() {
    let (s, ann, o, l) = place("v1-keys");
    let other = ann.landscape(&o);
    let (reads, writes) = (ann.program(&o, "Report", "read", &[&l]), ann.program(&o, "Sync", "write", &[&l]));
    let at = |l: &str| format!("/landscapes/{l}/objects");
    assert_eq!(reads.get(&at(&l)).status, 200);
    let new = || Some(json!({ "name": format!("New {}", excalidraw_rs::model::new_id()), "kind": "system" }));
    assert_eq!((reads.send("POST", &at(&l), new()).status, writes.send("POST", &at(&l), new()).status), (403, 201));
    // the other landscape is as if it weren't there
    let (a, b) = (writes.get(&at(&other)), writes.get(&at("nothing-like-this")));
    assert_eq!((a.status, &a.text), (404, &b.text));
    assert_eq!(writes.send("POST", &at(&other), new()).status, 404);
    // and so is one of another organization, for a key that's for all
    let ben = s.user("Ben");
    let theirs = ben.landscape(&ben.organization("Other"));
    let all = ann.program(&o, "All", "admin", &[]);
    assert_eq!((all.get(&at(&theirs)).status, all.get(&at(&other)).status), (404, 200));
    // a key is only for the API, and a session isn't one
    for p in ["/me", "/organizations", &format!("/landscapes/{l}/project")] {
        assert_eq!(User { id: all.id.clone(), token: all.key.clone(), address: s.address.clone() }.get(p).status, 401, "{p}");
    }
    assert_eq!(Program { key: ann.token.clone(), ..all.clone() }.get(&at(&l)).status, 401);
    // what it did has its name on it
    writes.send("PATCH", &format!("{}/{}", at(&l), "shop"), Some(json!({ "caption": "Sold here" })));
    let p = ann.open(&l).p;
    assert!(p.journal.last().is_some_and(|j| j.author == "Sync"), "{:?}", p.journal.last());
    // it isn't one of the people
    let people = ann.get(&format!("/organizations/{o}/members")).ok();
    assert_eq!(people.as_array().unwrap().len(), 1);
    // for a landscape of somebody else there's none
    let a = ann.send("POST", &format!("/organizations/{o}/keys"), Some(json!({ "name": "x", "level": "read", "landscapes": [theirs] })));
    assert_eq!(a.status, 400);
}

#[test]
fn what_is_locked_stays_so() {
    let (_s, ann, o, l) = place("v1-locked");
    let k = ann.program(&o, "Sync", "write", &[]);
    let team = ann.send("POST", &format!("/organizations/{o}/teams"), Some(json!({ "name": "Payments" }))).ok()["id"].as_str().unwrap().to_string();
    let mut p = ann.open(&l);
    let shop = support::id(&p.p.model, "Shop");
    let record = Team { id: team.clone(), name: "Payments".into(), ..Default::default() };
    let _ = p.p.model.teams.len();
    let put = p.does(vec![Command::Put { record: Record::Team(record.into()) }, Command::Patch { kind: Kind::Object, id: shop.clone(), fields: json!({ "teams": [team], "locked": true }).as_object().unwrap().clone() }]);
    put.ok();
    p = ann.open(&l);
    let before = p.p.model.objects[&shop].clone();
    let a = k.send("PATCH", &format!("/landscapes/{l}/objects/{shop}"), Some(json!({ "caption": "Changed" })));
    assert_eq!((a.status, a.json["wrong"]["code"].as_str()), (422, Some("read-only")), "{}", a.text);
    assert_eq!(k.send("DELETE", &format!("/landscapes/{l}/objects/{shop}"), None).status, 422);
    assert_eq!(ann.open(&l).p.model.objects[&shop], before);
}

#[test]
fn a_key_can_end() {
    let (s, ann, o, l) = place("v1-end");
    let at = format!("/landscapes/{l}/domains");
    let k = ann.program(&o, "Sync", "write", &[]);
    let keys = format!("/organizations/{o}/keys");
    let list = ann.get(&keys);
    // it's shown once, and neither listed nor kept
    assert!(!list.text.contains(&k.key) && list.json[0]["start"] == k.key[..8], "{}", list.text);
    ann.get(&at);
    s.s.store.db().execute_batch("PRAGMA wal_checkpoint(TRUNCATE)").unwrap();
    let whole = std::fs::read(s.data.join("server.db")).unwrap();
    assert!(!whole.windows(k.key.len()).any(|w| w == k.key.as_bytes()));
    // another secret, with a day to change it
    let new = ann.send("POST", &format!("{keys}/{}/rotate", k.id), Some(json!({ "hours": 24 }))).ok()["key"].as_str().unwrap().to_string();
    let new = Program { key: new, ..k.clone() };
    assert_eq!((k.get(&at).status, new.get(&at).status), (200, 200));
    s.pass(DAY + 1);
    assert_eq!((k.get(&at).status, new.get(&at).status), (401, 200));
    let newer = Program { key: ann.send("POST", &format!("{keys}/{}/rotate", k.id), Some(json!({}))).ok()["key"].as_str().unwrap().into(), ..k.clone() };
    assert_eq!((new.get(&at).status, newer.get(&at).status), (401, 200));
    // no longer let in, and let in again
    let settings = |on: bool| ann.send("PATCH", &format!("/organizations/{o}"), Some(json!({ "settings": { "integrations": on } }))).ok();
    settings(false);
    assert_eq!(newer.get(&at).status, 403);
    settings(true);
    assert_eq!(newer.get(&at).status, 200);
    // revoked: at once and for good
    assert_eq!(ann.send("DELETE", &format!("{keys}/{}", k.id), None).status, 204);
    assert_eq!((newer.get(&at).status, newer.get(&at).header("www-authenticate").map(String::from)), (401, Some("Bearer".into())));
    assert_eq!(ann.send("POST", &format!("{keys}/{}/rotate", k.id), Some(json!({}))).status, 404);
    // one with an end
    let v = ann.send("POST", &keys, Some(json!({ "name": "Short", "level": "read", "days": 2 }))).ok();
    let short = Program { id: v["id"].as_str().unwrap().into(), key: v["key"].as_str().unwrap().into(), address: s.address.clone() };
    assert_eq!(short.get(&at).status, 200);
    s.pass(2 * DAY + 1);
    assert_eq!(short.get(&at).status, 401);
    // only admins, and no key, make keys
    let ben = s.user("Ben");
    s.join(&o, &ben, "editor", "edit");
    assert_eq!((ben.get(&keys).status, ben.send("POST", &keys, Some(json!({ "name": "x", "level": "read" }))).status), (403, 403));
    let cat = s.user("Cat");
    assert_eq!((cat.get(&keys).status, cat.send("DELETE", &format!("{keys}/{}", short.id), None).status), (404, 404));
    let admin = ann.program(&o, "Admin", "admin", &[]);
    let n = excalipanel_service::keys::NewKey { name: "x".into(), level: excalipanel_service::keys::Level::Read, landscapes: None, days: None };
    assert!(s.s.add_key(&o, &admin.id, &n).is_err());
}

#[test]
fn what_is_asked_for_is_counted() {
    let s = Server::with(folder("v1-counted"), |c| c.limits = excalipanel_service::keys::Limits::parse("read=5,write=2").unwrap());
    let (ann, ben) = (s.user("Ann"), s.user("Ben"));
    let (o, theirs) = (ann.organization("Acme"), ben.organization("Other"));
    let (l, m) = (ann.landscape(&o), ben.landscape(&theirs));
    let (k, k2, b) = (ann.program(&o, "Sync", "write", &[]), ann.program(&o, "Report", "read", &[]), ben.program(&theirs, "Theirs", "read", &[]));
    let at = format!("/landscapes/{l}/domains");
    let left = |a: &Answer| a.header("ratelimit-remaining").unwrap().parse::<u32>().unwrap();
    let first = k.get(&at);
    assert_eq!((first.header("ratelimit-limit"), left(&first)), (Some("5"), 4));
    for _ in 0..4 {
        assert_eq!(k2.get(&at).status, 200);
    }
    // all keys of an organization have the same limit, and other organizations have their own
    let a = k.get(&at);
    assert_eq!((a.status, a.json["error"].as_str(), left(&a)), (429, Some("too-many"), 0));
    let wait: i64 = a.header("retry-after").unwrap().parse().unwrap();
    assert!((1..=60).contains(&wait));
    assert_eq!(b.get(&format!("/landscapes/{m}/domains")).status, 200);
    // what changes something is counted by itself
    let new = |n: &str| Some(json!({ "name": n }));
    assert_eq!([k.send("POST", &at, new("A")).status, k.send("POST", &at, new("B")).status, k.send("POST", &at, new("C")).status], [201, 201, 429]);
    s.pass(wait * 1000);
    assert_eq!((k.get(&at).status, k.send("POST", &at, new("C")).status), (200, 201));
    // kept by day and key
    let u = ann.get(&format!("/organizations/{o}/usage?days=7")).ok();
    let of = |id: &str, meter: &str| u["days"].as_array().unwrap().iter().find(|d| d["key"] == id && d["meter"] == meter).map(|d| (d["count"].as_i64().unwrap(), d["refused"].as_i64().unwrap()));
    assert_eq!((of(&k.id, "read"), of(&k.id, "write"), of(&k2.id, "read"), of(&b.id, "read")), (Some((2, 1)), Some((3, 1)), Some((4, 0)), None));
    assert_eq!(u["limits"]["read"], 5);
    let n: i64 = s.s.store.db().query_row("SELECT count FROM meters WHERE key = ? AND meter = 'read'", [&b.id], |r| r.get(0)).unwrap();
    assert_eq!(n, 1);
    assert_eq!(ben.get(&format!("/organizations/{o}/usage")).status, 404);
}

/// What somebody lets an assistant do is never more than what they may, nor than what the organization allows.
#[test]
fn an_assistant_is_never_more_than_a_person() {
    use excalipanel_service::keys::{Level, NewKey};
    let (s, ann, o, l) = place("v1-assistant");
    let other = ann.landscape(&o);
    let ben = s.user("Ben");
    s.join(&o, &ben, "editor", "none");
    let give = |access: &str| ann.send("PATCH", &format!("/organizations/{o}/members/{}", ben.id), Some(json!({ "grants": { l.clone(): access } }))).status;
    give("edit");
    let n = |level| NewKey { name: "Claude".into(), level, landscapes: None, days: None };
    let settings = |v: &str| ann.send("PATCH", &format!("/organizations/{o}"), Some(json!({ "settings": { "assistants": v } }))).status;
    assert!(s.s.add_assistant(&o, &ben.id, &n(Level::Read)).is_err(), "it's off at first");
    assert_eq!((settings("read"), settings("everything")), (200, 400));
    assert!(s.s.add_assistant(&o, &ben.id, &n(Level::Write)).is_err());
    settings("write");
    assert!(s.s.add_assistant(&o, &ben.id, &n(Level::Admin)).is_err());
    let (id, key) = s.s.add_assistant(&o, &ben.id, &n(Level::Write)).unwrap();
    let k = Program { id, key, address: s.address.clone() };
    let new = |n: &str| Some(json!({ "name": n }));
    let at = |l: &str| format!("/landscapes/{l}/domains");
    assert_eq!((k.get(&at(&l)).status, k.get(&at(&other)).status, k.send("POST", &at(&l), new("One")).status), (200, 404, 201));
    assert_eq!(ann.open(&l).p.journal.last().unwrap().author, "Ben with Claude");
    settings("read");
    assert_eq!((k.get(&at(&l)).status, k.send("POST", &at(&l), new("Two")).status), (200, 403));
    settings("write");
    give("view");
    assert_eq!((k.get(&at(&l)).status, k.send("POST", &at(&l), new("Two")).status), (200, 403));
    give("edit");
    settings("off");
    assert_eq!(k.get(&at(&l)).status, 403);
    settings("write");
    assert_eq!(k.send("POST", &at(&l), new("Two")).status, 201);
    ann.send("DELETE", &format!("/organizations/{o}/members/{}", ben.id), None);
    assert_eq!(k.get(&at(&l)).status, 401);
    // ben can take back what's theirs, and not a key of the organization
    s.join(&o, &ben, "viewer", "view");
    assert_eq!(k.get(&at(&l)).status, 401, "it doesn't come back with Ben");
    let (id, key) = s.s.add_assistant(&o, &ben.id, &n(Level::Read)).unwrap();
    let k = Program { id, key, ..k };
    assert_eq!(k.get(&at(&l)).status, 200);
    let theirs = ann.program(&o, "Sync", "write", &[]);
    assert_eq!(ben.send("DELETE", &format!("/organizations/{o}/keys/{}", theirs.id), None).status, 403);
    assert_eq!(ben.send("DELETE", &format!("/organizations/{o}/keys/{}", k.id), None).status, 204);
    assert_eq!(k.get(&at(&l)).status, 401);
}
