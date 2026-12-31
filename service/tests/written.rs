//! Contracts, channels and documents of shared landscapes: for other programs, with files, in links, and with older apps.

mod support;
use excalidraw_rs::architecture::shared::Deed;
use excalidraw_rs::architecture::*;
use excalidraw_rs::model::FileData;
use serde_json::{Value, json};
use support::company::*;
use support::*;

const SVG: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\"><script>alert(1)</script></svg>";
const BEFORE: &str = "openapi: 3.0.0\ninfo: {title: Orders, version: '1'}\npaths:\n  /orders:\n    get:\n      responses: {'200': {description: All}}\n    delete:\n      responses: {'204': {description: Gone}}\n";
const AFTER: &str = "openapi: 3.0.0\ninfo: {title: Orders, version: '2'}\npaths:\n  /orders:\n    get:\n      responses: {'200': {description: All}}\n";

fn items(v: &Value) -> &Vec<Value> {
    v["items"].as_array().unwrap()
}

/// Sends a file as it is.
fn upload(k: &Program, path: &str, bytes: &[u8]) -> Answer {
    http("POST", &format!("{}/api/v1{path}", k.address), &[("authorization", &format!("Bearer {}", k.key))], Some(("application/octet-stream", bytes)))
}

fn ids_of(c: &Company) -> (Id, Id) {
    let p = c.ann.open(&c.l).p;
    (id(&p.model, "Shop"), id(&p.model, "Bank"))
}

/// All three can be made, looked for, changed and deleted by other programs, and only by those that may.
#[test]
fn programs_work_with_all_three() {
    let c = company("written-v1");
    let l = &c.l;
    let (shop, bank) = ids_of(&c);
    let (k, reads) = (c.ann.program(&c.o, "Sync", "write", &[]), c.ann.program(&c.o, "Report", "read", &[l]));
    let at = |p: &str| format!("/landscapes/{l}/{p}");
    let a = k.send("POST", &at("contracts"), Some(json!({ "id": "orders", "name": "Orders API", "kind": "openapi", "version": "1", "text": BEFORE, "providers": [shop], "consumers": [bank], "servers": [{ "url": "https://api.example.com" }] })));
    assert_eq!((a.status, a.json["kind"].as_str()), (201, Some("openapi")), "{}", a.text);
    let a = k.send("POST", &at("channels"), Some(json!({ "id": "placed", "name": "Orders placed", "broker": "kafka", "topic": "orders.placed.v1", "format": "json-schema", "schema": "{\"type\":\"object\",\"properties\":{\"id\":{\"type\":\"string\"}}}", "producers": [shop], "consumers": [bank] })));
    assert_eq!(a.status, 201, "{}", a.text);
    let a = k.send("POST", &at("documents"), Some(json!({ "id": "howto", "title": "How orders work", "text": "Ask [Shop](record:object/x).", "objects": [shop] })));
    assert_eq!(a.status, 201, "{}", a.text);
    // lists are without the texts, and are narrowed down
    let v = reads.get(&at("contracts")).ok();
    assert_eq!((items(&v).len(), items(&v)[0]["size"].as_u64(), items(&v)[0]["text"].is_null()), (1, Some(BEFORE.len() as u64), true));
    for (q, n) in [("contracts?type=grpc", 0), ("contracts?type=openapi&text=bank", 1), ("channels?broker=nats", 0), ("documents?text=orders", 1), ("documents?text=nothing", 0)] {
        assert_eq!(items(&reads.get(&at(q)).ok()).len(), n, "{q}");
    }
    for q in ["contracts", "channels", "documents"] {
        assert_eq!(items(&reads.get(&at(&format!("{q}?object={shop}"))).ok()).len(), 1, "{q}");
    }
    let v = reads.get(&at("contracts/orders/contents")).ok();
    assert_eq!(v["contents"]["groups"][0]["operations"].as_array().unwrap().len(), 2, "{v}");
    // a key that only reads may compare, as nothing is changed by that
    let version = c.ann.open(l).ask(Deed::KeepVersion { id: None, name: "First".into(), notes: String::new() }).ok()["versions"][0]["id"].as_str().map(String::from);
    let version = version.unwrap_or_else(|| c.ann.open(l).p.versions[0].id.clone());
    let seq = c.ann.open(l).seq;
    let v = reads.send("POST", &at("contracts/orders/compare"), Some(json!({ "text": AFTER }))).ok();
    assert_eq!((v["breaks"].as_bool(), v["differences"][0]["how"].as_str()), (Some(true), Some("removed")), "{v}");
    assert_eq!(c.ann.open(l).seq, seq);
    k.send("PATCH", &at("contracts/orders"), Some(json!({ "text": AFTER }))).ok();
    assert_eq!(reads.send("POST", &at("contracts/orders/compare"), Some(json!({ "version": version }))).ok()["count"]["breaks"], 1);
    for (body, status) in [(json!({}), 400), (json!({ "version": version, "text": "x" }), 400), (json!({ "version": "nothing" }), 404), (json!({ "text": "{ not" }), 400)] {
        assert_eq!(reads.send("POST", &at("contracts/orders/compare"), Some(body.clone())).status, status, "{body}");
    }
    // what can't be read is said, and is still kept
    k.send("PATCH", &at("contracts/orders"), Some(json!({ "text": "openapi: [" }))).ok();
    assert!(reads.get(&at("contracts/orders/contents")).ok()["trouble"].is_string());
    // what can't be is refused, and names what's wrong
    for (path, body) in [
        ("contracts", json!({ "name": "X", "kind": "openapi", "providers": ["nothing"] })), ("contracts", json!({ "name": "", "kind": "openapi" })), ("contracts", json!({ "name": "X", "kind": "openapi", "text": "x".repeat(MOST_WRITTEN + 1) })),
        ("channels", json!({ "name": "X", "producers": [bank, "nothing"] })), ("documents", json!({ "title": "X", "text": "x".repeat(MOST_IN_DOCUMENT + 1) })),
    ] {
        let a = k.send("POST", &at(path), Some(body));
        assert!([400, 422].contains(&a.status), "{path}: {} {}", a.status, a.text);
    }
    assert_eq!(k.send("POST", &at("contracts"), Some(json!({ "name": "X", "kind": "openapi", "url": "javascript:alert(1)" }))).status, 400);
    // rights of a key and of others
    let theirs = c.dan.program(&c.other, "Theirs", "admin", &[]);
    for (kind, id) in [("contracts", "orders"), ("channels", "placed"), ("documents", "howto")] {
        let one = at(&format!("{kind}/{id}"));
        assert_eq!((reads.send("PATCH", &one, Some(json!({ "description": "x" }))).status, reads.send("DELETE", &one, None).status), (403, 403), "{kind}");
        assert_eq!((theirs.get(&one).status, theirs.get(&at(kind)).status, theirs.send("DELETE", &one, None).status), (404, 404, 404), "{kind}");
    }
    // an object that goes is taken out of all of them, and they stay
    k.send("DELETE", &at(&format!("objects/{bank}")), None);
    if k.get(&at(&format!("objects/{bank}"))).status == 404 {
        assert_eq!(k.get(&at("channels/placed")).ok()["consumers"].as_array().map_or(0, Vec::len), 0);
    }
    for (kind, id) in [("contracts", "orders"), ("channels", "placed"), ("documents", "howto")] {
        let one = at(&format!("{kind}/{id}"));
        assert_eq!((k.send("DELETE", &one, None).status, k.get(&one).status), (204, 404));
    }
}

/// Files are only had by those who may see the landscape, always to be saved, and never as a page.
#[test]
fn files_are_only_given_to_be_saved() {
    let c = company("written-files");
    let l = &c.l;
    let k = c.ann.program(&c.o, "Sync", "write", &[]);
    let reads = c.ann.program(&c.o, "Report", "read", &[l]);
    let doc = format!("/landscapes/{l}/documents/d");
    k.send("POST", &format!("/landscapes/{l}/documents"), Some(json!({ "id": "d", "title": "Files" }))).ok();
    let add = |name: &str, bytes: &[u8]| upload(&k, &format!("{doc}/attachments?name={name}"), bytes);
    let page = "<!doctype html><script>alert(1)</script>";
    let files: [(&str, &[u8]); 4] = [("a.svg", SVG.as_bytes()), ("b.html", page.as_bytes()), ("..%2F..%2Fc%22.txt", b"plain words"), ("d.png", b"\x89PNG\r\n\x1a\n0000")];
    for (name, b) in files {
        assert_eq!(add(name, b).status, 201, "{name}");
    }
    let d = k.get(&doc).ok();
    let all = d["attachments"].as_object().unwrap();
    assert_eq!(all.len(), 4);
    assert!(all.values().all(|a| !a["name"].as_str().unwrap().contains(['/', '"'])), "{all:?}");
    for (id, a) in all {
        let name = a["name"].as_str().unwrap();
        let of_app = |u: &User| u.get(&format!("/landscapes/{l}/files/{id}"));
        for r in [of_app(&c.cleo), reads.get(&format!("{doc}/attachments/{id}"))] {
            assert_eq!((r.status, r.header("x-content-type-options")), (200, Some("nosniff")), "{name}");
            assert!(r.header("content-disposition").unwrap().starts_with("attachment"), "{name}");
            let mime = r.header("content-type").unwrap();
            assert!(["application/octet-stream", "image/png", "text/plain"].contains(&mime), "{name}: {mime}");
            assert!(!(name.ends_with("svg") || name.ends_with("html")) || mime == "application/octet-stream", "{name}: {mime}");
        }
        assert_eq!((of_app(&c.dan).status, of_app(&c.eve).status, http("GET", &format!("{}/api/landscapes/{l}/files/{id}", c.s.address), &[], None).status), (404, 404, 401));
    }
    // who only looks can't send any, and an image that's no attachment isn't had by this way
    let put = |u: &User, id: &str, b: &[u8]| http("PUT", &format!("{}/api/landscapes/{l}/files/{id}", c.s.address), &[("authorization", &format!("Bearer {}", u.token))], Some(("application/octet-stream", b))).status;
    assert_eq!((put(&c.cleo, "x", b"x"), put(&c.ben, "x", b"x"), put(&c.dan, "x", b"x"), put(&c.ben, "y", b"")), (403, 204, 404, 400));
    assert_eq!(c.ben.get(&format!("/landscapes/{l}/files/x")).status, 404);
    assert_eq!(upload(&reads, &format!("{doc}/attachments?name=x"), b"x").status, 403);
    assert_eq!((add("empty", b"").status, add("large", &vec![1; MOST_ATTACHED as usize + 1]).status), (400, 400));
    // all of a landscape together
    let mut n = 0;
    let end = loop {
        let a = add("big", &vec![7; MOST_ATTACHED as usize]);
        if a.status != 201 {
            break a;
        }
        n += 1;
    };
    assert_eq!((n, end.status), (4, 400), "{}", end.text);
    assert!(end.text.contains("50 MB"), "{}", end.text);
    // taken off, it isn't to be had any more
    let id = all.keys().next().unwrap();
    assert_eq!(k.send("DELETE", &format!("{doc}/attachments/{id}"), None).status, 204);
    assert_eq!((c.ann.get(&format!("/landscapes/{l}/files/{id}")).status, k.get(&format!("{doc}/attachments/{id}")).status), (404, 404));
    // but a version still has it
    let (id, name) = k.get(&doc).ok()["attachments"].as_object().unwrap().iter().next().map(|(i, a)| (i.clone(), a["name"].clone())).unwrap();
    c.ann.open(l).ask(Deed::KeepVersion { id: None, name: "First".into(), notes: String::new() }).ok();
    k.send("DELETE", &doc, None);
    assert_eq!(c.ann.get(&format!("/landscapes/{l}/files/{id}")).status, 200, "{name}");
}

/// An app of before the third version of the schema is told why it can't have a landscape with these, and doesn't ask on and on.
#[test]
fn an_older_app_is_told_why() {
    let c = company("written-older");
    let l = &c.l;
    let old = |path: &str| http("GET", &format!("{}/api/landscapes/{l}/{path}", c.s.address), &[("authorization", &format!("Bearer {}", c.ben.token))], None);
    assert_eq!(old("project").status, 200);
    let seq = c.ann.open(l).seq;
    let follow = std::thread::spawn({
        let (address, l, token) = (c.s.address.clone(), l.clone(), c.ben.token.clone());
        move || http("GET", &format!("{address}/api/landscapes/{l}/events?after={seq}"), &[("authorization", &format!("Bearer {token}"))], None)
    });
    std::thread::sleep(std::time::Duration::from_millis(700));
    let k = c.ann.program(&c.o, "Sync", "write", &[]);
    k.send("POST", &format!("/landscapes/{l}/documents"), Some(json!({ "id": "d", "title": "Words" }))).ok();
    // it's told to ask for all of it, and the line ends. The change itself isn't sent, which it couldn't read
    let told = follow.join().unwrap();
    assert!(told.text.contains("event: behind") && !told.text.contains("Words"), "{}", told.text);
    let a = old("project");
    assert_eq!((a.status, a.json["error"].as_str()), (409, Some("conflict")), "{}", a.text);
    assert!(a.json["message"].as_str().unwrap().contains("newer version"), "{}", a.text);
    assert_eq!(old(&format!("events?after={seq}")).status, 409);
    assert_eq!(old("project?reads=3").status, 200);
    // once it's gone the older one works again
    k.send("DELETE", &format!("/landscapes/{l}/documents/d"), None);
    assert_eq!(old("project").status, 200);
}

fn token_of(v: &Value) -> String {
    v["address"].as_str().unwrap().split("/view/").nth(1).unwrap().split('#').next().unwrap().into()
}

/// A link only has these if it's said, and then only those about what it shows. Nothing else that they name is told.
#[test]
fn a_link_has_only_what_is_about_what_it_shows() {
    let c = company("written-links");
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "links": true } }))).ok();
    let l = &c.l;
    let k = c.ann.program(&c.o, "Sync", "write", &[]);
    let at = |p: &str| format!("/landscapes/{l}/{p}");
    let (shop, _) = ids_of(&c);
    // on no diagram of the shop
    let bank = k.send("POST", &at("objects"), Some(json!({ "name": "Vault", "kind": "system" }))).ok()["id"].as_str().unwrap().to_string();
    k.send("POST", &at("contracts"), Some(json!({ "id": "c1", "name": "Orders API", "kind": "openapi", "text": BEFORE, "description": "For ann@example.com", "providers": [shop], "consumers": [bank] }))).ok();
    k.send("POST", &at("contracts"), Some(json!({ "id": "c2", "name": "Vault secrets", "kind": "openapi", "providers": [bank] }))).ok();
    k.send("POST", &at("channels"), Some(json!({ "id": "ch", "name": "Vault rumours", "producers": [bank] }))).ok();
    let text = format!("See [x](record:object/{shop}), [x](record:object/{bank}), [x](record:contract/c1), [x](record:contract/c2) and [x](record:decision/nothing).");
    k.send("POST", &at("documents"), Some(json!({ "id": "d1", "title": "About the shop", "text": text, "objects": [shop, bank] }))).ok();
    k.send("POST", &at("documents"), Some(json!({ "id": "d2", "title": "About the vault", "objects": [bank] }))).ok();
    k.send("POST", &at("documents"), Some(json!({ "id": "d3", "title": "About nothing" }))).ok();
    assert_eq!(upload(&k, &at("documents/d1/attachments?name=plan.svg"), SVG.as_bytes()).status, 201);
    let file = k.get(&at("documents/d1")).ok()["attachments"].as_object().unwrap().keys().next().unwrap().clone();
    k.send("PATCH", &at("documents/d1"), Some(json!({ "text": format!("{text} [the plan](attachment:{file})") }))).ok();
    let link = |more: Value| {
        let mut v = json!({ "what": { "kind": "object", "id": shop } });
        v.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        let a = c.ann.send("POST", &format!("/landscapes/{l}/links"), Some(v)).ok();
        (a["link"]["id"].as_str().unwrap().to_string(), token_of(&a))
    };
    let see = |t: &str, p: &str| http("GET", &format!("{}/view/{t}{p}", c.s.address), &[], None);
    // one that doesn't say so has none of it
    let (id, t) = link(json!({}));
    let plain = see(&t, "/model");
    assert!(["contracts", "channels", "documents"].iter().all(|k| plain.json[k].is_null()), "{}", plain.text);
    // with them
    c.ann.send("PATCH", &format!("/landscapes/{l}/links/{id}"), Some(json!({ "written": true }))).ok();
    let v = see(&t, "/model");
    let names = |k: &str| v.json[k].as_array().into_iter().flatten().map(|x| x["name"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert_eq!((names("contracts"), names("channels"), names("documents")), (vec!["Orders API".to_string()], vec![], vec!["About the shop".to_string()]));
    for no in ["Vault", "rumours", "secrets", "ann@", &file, "plan.svg", "\"c1\"", "\"d1\"", shop.as_str(), bank.as_str(), "record:", "attachment:"] {
        assert!(!v.text.contains(no), "{no}: {}", v.text);
    }
    assert!(v.text.contains("something that isn’t shown") && v.text.contains("the plan"));
    // what's in the contract, by the name that the link has for it
    let contract = v.json["contracts"][0]["id"].as_str().unwrap();
    let inside = see(&t, &format!("/contracts/{contract}"));
    assert!(inside.status == 200 && inside.text.contains("/orders"), "{}", inside.text);
    assert_eq!((see(&t, "/contracts/c1").status, see(&t, &format!("/files/{file}")).status), (404, 404));
    // files are one more thing to say
    let (_, t) = link(json!({ "written": true, "files": true }));
    let v = see(&t, "/model");
    let f = v.json["documents"][0]["files"][0]["id"].as_str().unwrap_or_else(|| panic!("{}", v.text)).to_string();
    let a = see(&t, &format!("/files/{f}"));
    assert_eq!((a.status, a.header("content-type"), a.header("x-content-type-options"), a.header("cache-control")), (200, Some("application/octet-stream"), Some("nosniff"), Some("no-store")));
    assert!(a.header("content-disposition").unwrap().starts_with("attachment"));
    assert_eq!(see(&t, &format!("/files/{file}")).status, 404);
    // files alone are nothing
    let (_, t) = link(json!({ "files": true }));
    assert!(see(&t, "/model").json["documents"].is_null());
}

/// Into another organization go contracts with their paths as they are, but without where the file was, and names that lead to the copies.
#[test]
fn a_copy_elsewhere_has_all_three() {
    let c = company("written-copy");
    c.s.join(&c.other, &c.ann, "admin", "edit");
    let l = &c.l;
    let (shop, _) = ids_of(&c);
    c.ann.attach(l, "words");
    let text = BEFORE.replace("/orders:", "/orders/{id}/home/lines:") + "# ask ann@example.com\n";
    let k = c.ann.program(&c.o, "Sync", "write", &[]);
    k.send("POST", &format!("/landscapes/{l}/contracts"), Some(json!({ "id": "con", "name": "Orders", "kind": "openapi", "text": text, "providers": [shop] }))).ok();
    let p = json!({ "contract": { "id": "con", "name": "Orders", "kind": "openapi", "text": text, "providers": [shop], "file": "/home/ann/orders.yaml" } });
    c.ann.open(l).does(vec![Command::Put { record: serde_json::from_value(p).unwrap() }]);
    k.send("POST", &format!("/landscapes/{l}/channels"), Some(json!({ "id": "ch", "name": "Placed", "topic": "a/b/c", "schema": "{\"$id\":\"/schemas/home/x\"}", "producers": [shop] }))).ok();
    k.send("PATCH", &format!("/landscapes/{l}/documents/attached-to"), Some(json!({ "text": format!("[Shop](record:object/{shop}) and [Orders](record:contract/con), [it](attachment:attached-file)"), "objects": [shop] }))).ok();
    let how = json!({ "to": c.other, "request": "one", "name": "Ours" });
    let has = c.ann.send("POST", &format!("/landscapes/{l}/copy/preview"), Some(how.clone())).ok()["has"].clone();
    assert_eq!((has["contracts"].as_u64(), has["channels"].as_u64(), has["documents"].as_u64()), (Some(1), Some(1), Some(1)), "{has}");
    let made = c.ann.send("POST", &format!("/landscapes/{l}/copy"), Some(how)).ok()["id"].as_str().unwrap().to_string();
    let m = c.dan.open(&made).p.model;
    let (x, ch, d) = (m.contracts.values().next().unwrap(), m.channels.values().next().unwrap(), m.documents.values().next().unwrap());
    let own = id(&m, "Shop");
    assert!(own != shop && x.providers == [own.clone()] && ch.producers == [own.clone()] && d.objects == [own.clone()]);
    assert!(x.text.contains("/orders/{id}/home/lines:") && !x.text.contains("ann@") && x.file.is_empty(), "{x:?}");
    assert_eq!((ch.topic.as_str(), ch.schema.as_str()), ("a/b/c", "{\"$id\":\"/schemas/home/x\"}"));
    let file = d.attachments.keys().next().unwrap();
    assert_eq!(d.text, format!("[Shop](record:object/{own}) and [Orders](record:contract/{}), [it](attachment:{file})", x.id));
    assert_eq!(c.dan.get(&format!("/landscapes/{made}/files/{file}")).text, "words");
    assert_eq!(c.ben.get(&format!("/landscapes/{made}/files/{file}")).status, 404);
}

/// What a file attached to a document is after the landscape went into another one, and what a published project brings along.
#[test]
fn files_go_along_with_a_landscape() {
    let c = company("written-moves");
    let mut p = excalidraw_rs::architecture_ui::example();
    let mut f = FileData::from_bytes("application/octet-stream", b"the words of a file");
    f.id = "f1".into();
    p.files.insert("f1".into(), f.into());
    let at = [("f1".to_string(), Attachment { name: "words.txt".into(), size: 19, extra: Default::default() })].into();
    let _ = p.model.set(Kind::Document, "d", Some(Record::Document(Document { id: "d".into(), title: "Words".into(), text: "[it](attachment:f1)".into(), attachments: at, ..Default::default() }.into())));
    let l = c.ann.publish(&c.o, &p);
    // files are sent by themselves, as images are
    let given = c.ann.get(&format!("/landscapes/{l}/files/f1"));
    if given.status == 404 {
        let a = http("PUT", &format!("{}/api/landscapes/{l}/files/f1", c.s.address), &[("authorization", &format!("Bearer {}", c.ann.token))], Some(("application/octet-stream", b"the words of a file")));
        assert_eq!(a.status, 204, "{}", a.text);
    }
    let a = c.ann.get(&format!("/landscapes/{l}/files/f1"));
    assert_eq!((a.status, a.text.as_str()), (200, "the words of a file"));
    // a copy as a file has it in it, which is how the version for the browser gives one
    let copy = Project::parse(&c.ann.get(&format!("/landscapes/{l}/file")).text).unwrap();
    assert_eq!(copy.files["f1"].bytes().unwrap(), b"the words of a file");
    // a copy next to it has its own
    let copied = c.ann.send("POST", &format!("/landscapes/{l}/duplicate"), Some(json!({ "name": "Copy", "request": "again" })));
    if copied.status < 300 {
        let l2 = copied.json["id"].as_str().unwrap().to_string();
        let d = c.ann.open(&l2).p.model.documents.values().next().unwrap().clone();
        let id = d.attachments.keys().next().unwrap();
        assert_eq!(c.ann.get(&format!("/landscapes/{l2}/files/{id}")).text, "the words of a file");
        assert!(d.text.contains(&format!("attachment:{id}")), "{}", d.text);
    } else {
        panic!("{} {}", copied.status, copied.text);
    }
}
