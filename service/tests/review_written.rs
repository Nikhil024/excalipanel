//! What a review of contracts, channels and documents on the server found: each of these went wrong before.

#[path = "../../tests/support/mod.rs"]
mod app;
mod desk;
mod support;
use app::{Key, press, write};
use desk::{at_a_computer, is_quiet, model, open, step, team, until};
use excalidraw_rs::architecture::*;
use excalidraw_rs::architecture_ui::Page;
use serde_json::{Value, json};
use support::company::*;
use support::{http, id};

/// Where a contract answers can be this server or have a key in it. The rest of the landscape can still be copied to others.
#[test]
fn a_contract_that_answers_here_can_be_copied() {
    let c = company("review-copy");
    c.s.join(&c.other, &c.ann, "admin", "edit");
    let l = &c.l;
    let k = c.ann.program(&c.o, "Sync", "write", &[]);
    let here = &c.s.address;
    let text = format!("openapi: 3.0.0\nservers: [{{url: {here}/a, description: Ours}}, {{url: '{here}/b'}}]\npaths:\n  /orders:\n    get: {{ summary: All }}\n");
    let servers = json!([{ "url": format!("{here}/api") }, { "url": "https://ann:secret@db.example.com" }, { "url": "/v1" }, { "url": "https://api.example.com", "description": "Live" }]);
    k.send("POST", &format!("/landscapes/{l}/contracts"), Some(json!({ "id": "con", "name": "Orders", "kind": "openapi", "text": text, "servers": servers }))).ok();
    k.send("POST", &format!("/landscapes/{l}/channels"), Some(json!({ "id": "ch", "name": "Placed", "topic": "orders.ann@example.com" }))).ok();
    let a = c.ann.send("POST", &format!("/landscapes/{l}/copy"), Some(json!({ "to": c.other, "request": "one", "name": "Ours" })));
    assert!(a.status < 300, "{} {}", a.status, a.text);
    let m = c.dan.open(a.json["id"].as_str().unwrap()).p.model;
    let x = m.contracts.values().next().unwrap();
    assert_eq!(x.servers.iter().map(|s| s.url.as_str()).collect::<Vec<_>>(), ["/v1", "https://api.example.com"]);
    assert!(!x.text.contains(here.as_str()) && x.outline().is_ok_and(|o| o.items() == 1), "{:?}: {}", x.outline(), x.text);
    assert!(!m.channels.values().next().unwrap().topic.contains("ann@"));
}

/// However a name is written into a text, a link says nothing of what it doesn't show.
#[test]
fn a_name_in_a_name_is_not_told_either() {
    let c = company("review-links");
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "links": true } }))).ok();
    let l = &c.l;
    let k = c.ann.program(&c.o, "Sync", "write", &[]);
    let shop = id(&c.ann.open(l).p.model, "Shop");
    let at = |p: &str| format!("/landscapes/{l}/{p}");
    k.send("POST", &at("objects"), Some(json!({ "id": "vault-id", "name": "Vault", "kind": "system" }))).ok();
    let text = "[a [Vault](record:object/vault-id)](attachment:none), [Vault](\nrecord:object/vault-id), > [Va\n> ult](record:object/vault-id), ![Vault](record:object/vault-id), [Vault](<record:object/vault-id>), [Vault](record:flow/vault-id)";
    k.send("POST", &at("documents"), Some(json!({ "id": "d", "title": "About the shop", "text": text, "objects": [shop] }))).ok();
    for files in [false, true] {
        let v = json!({ "what": { "kind": "object", "id": shop }, "written": true, "files": files });
        let a = c.ann.send("POST", &format!("/landscapes/{l}/links"), Some(v)).ok()["address"].as_str().unwrap().split('#').next().unwrap().to_string();
        let v = http("GET", &format!("{a}/model"), &[], None);
        let of: &Value = &v.json["documents"][0];
        assert!(v.text.contains("something that isn’t shown") && !v.text.contains("Vault") && !v.text.contains("vault-id"), "{of}");
    }
}

/// Two people have the same text open. Whoever only looks takes nothing back, and whoever types is told of the other.
#[test]
fn two_windows_with_one_text() {
    let t = team("review-window");
    let (mut ann, mut ben) = (at_a_computer(&t.s, "Ann", None), at_a_computer(&t.s, "Ben", None));
    open(&mut ann, &t.s, &t.l);
    open(&mut ben, &t.s, &t.l);
    ann.state_mut().turn_to(Page::Documents);
    ann.state_mut().new_document(None);
    ann.run_steps(3);
    let id = ann.state().architecture.documents.chosen.clone().unwrap();
    until(&mut ben, "the document", |h| model(h).documents.contains_key(&id));
    ben.state_mut().show_written(Kind::Document, &id);
    ben.state_mut().write_about(Kind::Document, &id);
    ben.run_steps(4);
    let says = |t: &str| vec![support::patch(Kind::Document, &id, json!({ "text": t }))];
    assert!(step(&mut ann, "Text", says("Of Ann")));
    until(&mut ben, "her text", |h| h.state().architecture.writing.as_ref().unwrap().text == "Of Ann");
    write(&mut ben, "Ben, ");
    assert!(step(&mut ann, "Text", says("Of Ann again")));
    until(&mut ben, "being told", |h| h.state().toast.as_ref().is_some_and(|t| t.0.contains("Somebody else")));
    press(&mut ben, Key::Escape);
    ben.run_steps(3);
    for h in [&mut ann, &mut ben] {
        until(h, "what Ben typed", |h| is_quiet(h) && model(h).documents[&id].text.contains("Ben, "));
    }
}
