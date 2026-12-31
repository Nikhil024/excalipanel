//! Copying a landscape to another organization (C11).

mod support;
use excalidraw_rs::architecture::shared::Deed;
use excalidraw_rs::architecture::*;
use excalidraw_rs::model::new_id;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::sync::Arc;
use support::company::*;
use support::*;

const SECRET: &str = "https://hooks.example.com/x?token=abcdef";

/// The landscape of Acme with all that mustn't go along.
fn filled(c: &Company) -> String {
    let team = c.ann.send("POST", &c.at("/teams"), Some(json!({ "name": "Moneymakers" }))).ok()["id"].as_str().unwrap().to_string();
    let put = http("PUT", &format!("{}/api/landscapes/{}/images/pic", c.s.address, c.l), &[("authorization", &format!("Bearer {}", c.ann.token))], Some(("image/png", b"pixels")));
    assert_eq!(put.status, 204);
    let x = c.ann.open(&c.l);
    let (shop, bank, on) = (x.id("Shop"), x.id("Bank"), x.id("Business"));
    let here = format!("{}/v/a-link-that-lets-in", c.s.address);
    let decision = Decision {
        id: "d1".into(), number: 1, title: "Use one bank".into(), author: "Ann".into(), context: "Ask ann@example.com".into(), objects: vec![shop.clone()],
        transitions: vec![Transition { author: "Ben".into(), time: 1, ..Default::default() }], ..Default::default()
    };
    let link = |id: &str, url: &str| json!({ "id": id, "name": id, "url": url });
    x.does(vec![
        Command::Put { record: Record::Team(Arc::new(Team { id: team.clone(), name: "Moneymakers".into(), ..Default::default() })) },
        Command::Put { record: Record::Decision(Arc::new(decision)) },
        patch(Kind::Object, &shop, json!({
            "teams": [team], "locked": true, "handles": ["repo:shop"], "externalId": "crm-77", "description": format!("See {here}. Token at {SECRET} and docs at https://docs.example.com/shop"),
            "links": [link("a", "https://docs.example.com/shop"), link("b", SECRET), link("c", "/home/ann/shop.md"), link("d", &here)],
        })),
        patch(Kind::Object, &bank, json!({ "name": "bob@example.com" })),
        patch(Kind::Diagram, &on, json!({ "drawing": [
            { "id": "i", "type": "image", "fileId": "pic", "x": 0, "y": 0, "width": 9, "height": 9, "link": here },
            { "id": "t", "type": "text", "text": "call ann@example.com", "originalText": "call ann@example.com", "x": 0, "y": 0, "width": 90, "height": 20 },
        ] })),
    ]).ok();
    c.ann.open(&c.l).ask(Deed::KeepVersion { id: None, name: "Kept".into(), notes: String::new() }).ok();
    c.ann.open(&c.l).ask(Deed::NewDraft { id: None, name: "Draft".into(), description: String::new() }).ok();
    team
}

/// All ids that something in a model has.
fn ids(m: &Model) -> BTreeSet<Id> {
    let mut out = BTreeSet::new();
    for k in Kind::ALL.iter().filter(|k| **k != Kind::Landscape) {
        let all = Model::default().changed_in(m);
        out.extend(all.into_iter().filter(|c| c.kind == *k).map(|c| c.id));
    }
    out.extend(m.diagrams.values().flat_map(|d| d.placements.keys().chain(d.edges.keys()).cloned()));
    out.insert(m.landscape.id.clone());
    out
}

fn copying(to: &str, request: &str) -> Value {
    json!({ "to": to, "request": request, "name": "Shop for Other" })
}

/// C11: being an admin of one of the two isn't enough, whichever it is.
#[test]
fn only_admins_of_both_can() {
    let c = company("both");
    let copy = |u: &User, l: &str, to: &str| [u.send("POST", &format!("/landscapes/{l}/copy/preview"), Some(copying(to, &new_id()))).status, u.send("POST", &format!("/landscapes/{l}/copy"), Some(copying(to, &new_id()))).status];
    assert_eq!(copy(&c.ann, &c.l, &c.other), [404; 2], "she isn't in the other one");
    assert_eq!(copy(&c.dan, &c.l, &c.other), [404; 2], "he doesn't see the landscape");
    c.s.join(&c.other, &c.ann, "editor", "edit");
    c.s.join(&c.o, &c.dan, "editor", "edit");
    assert_eq!((copy(&c.ann, &c.l, &c.other), copy(&c.dan, &c.l, &c.other), copy(&c.ben, &c.l, &c.o)), ([403; 2], [403; 2], [403; 2]));
    assert_eq!((copy(&c.ann, &c.l, &c.o), copy(&c.ann, &c.l, "nowhere")), ([400; 2], [404; 2]));
    assert_eq!(c.dan.get(&format!("/organizations/{}/landscapes", c.other)).ok(), json!([]));
}

/// C11: what's shown first is what comes: ids of its own, whole references, and nothing that leads back or lets somebody in.
#[test]
fn a_copy_is_on_its_own() {
    let c = company("copy");
    c.s.join(&c.other, &c.ann, "admin", "edit");
    let team = filled(&c);
    let old = c.ann.open(&c.l);
    let request = new_id();
    let preview = c.ann.send("POST", &format!("/landscapes/{}/copy/preview", c.l), Some(copying(&c.other, &request))).ok();
    assert_eq!((preview["organization"].as_str(), preview["seenBy"].as_i64(), preview["seq"].as_u64()), (Some("Other"), Some(2), Some(old.seq)));
    for what in ["people", "history", "versions", "proposals", "teams", "owners", "locks", "handles", "links", "texts"] {
        assert!(preview["leftOut"][what].as_u64() > Some(0), "{what} in {}", preview["leftOut"]);
    }
    assert_eq!((preview["leftOut"]["links"].as_u64(), preview["has"]["images"].as_u64()), (Some(4), Some(1)));
    // somebody changes it meanwhile
    let mut with = copying(&c.other, &request);
    with["seq"] = json!(old.seq);
    let shop = old.id("Shop");
    c.ben.open(&c.l).does(vec![patch(Kind::Object, &old.id("Mail service"), json!({ "caption": "New" }))]).ok();
    let send = |v: &Value| c.ann.send("POST", &format!("/landscapes/{}/copy", c.l), Some(v.clone()));
    assert_eq!(send(&with).status, 409);
    with["seq"] = json!(old.seq + 1);
    let made = send(&with).ok();
    let l = made["id"].as_str().unwrap().to_string();
    assert_eq!((made["organization"].as_str(), made["name"].as_str(), send(&with).ok()["id"].as_str()), (Some(c.other.as_str()), Some("Shop for Other"), Some(l.as_str())), "asked twice there's one");
    let new = c.dan.open(&l);
    let (a, b) = (&c.ann.open(&c.l).p, &new.p);
    assert!(ids(&a.model).is_disjoint(&ids(&b.model)) && a.id != b.id, "{:?}", ids(&a.model).intersection(&ids(&b.model)).collect::<Vec<_>>());
    assert!(b.model.problems().is_empty());
    assert_eq!((a.model.objects.len(), a.model.connections.len(), a.model.diagrams.len(), a.model.flows.len()), (b.model.objects.len(), b.model.connections.len(), b.model.diagrams.len(), b.model.flows.len()));
    // the ids are those that were shown
    let shown = |id: &str| preview["ids"].as_array().unwrap().iter().find(|i| i["from"] == id).unwrap()["to"].as_str().unwrap().to_string();
    let theirs = &b.model.objects[&shown(&shop)];
    assert_eq!((theirs.name.as_str(), theirs.locked, theirs.teams.len(), theirs.handles.len(), &theirs.external_id), ("Shop", false, 0, 0, &None));
    assert_eq!(theirs.links.iter().map(|l| l.url.as_str()).collect::<Vec<_>>(), ["https://docs.example.com/shop"]);
    assert!(theirs.description.contains("https://docs.example.com/shop"));
    assert_eq!((b.versions.len(), b.drafts.len(), b.journal.len(), b.model.teams.len()), (0, 0, 0, 0));
    let text = serde_json::to_string(b).unwrap();
    for gone in ["a-link-that-lets-in", "abcdef", "ann@example.com", "bob@example.com", "/home/ann", "repo:shop", "crm-77", "\"Ann\"", "\"Ben\"", team.as_str(), c.l.as_str(), "Moneymakers"] {
        assert!(!text.contains(gone), "{gone}");
    }
    // its picture came along, and belongs to it
    assert_eq!(c.dan.get(&format!("/landscapes/{l}/images/pic")).text, "pixels");
    // Dan's editors can change all of it, and nobody of Acme gets at it
    let gus = c.s.user("Gus");
    c.s.join(&c.other, &gus, "editor", "edit");
    gus.open(&l).does(rename(&theirs.id, "Ours")).ok();
    assert_eq!((c.ben.get(&format!("/landscapes/{l}")).status, c.cleo.get(&format!("/landscapes/{l}/project")).status), (404, 404));
    assert_eq!(c.ann.open(&c.l).p.model.objects[&shop].name, "Shop");
    // and it can be read again from the disk
    assert_eq!(c.s.s.store.landscape(&l).unwrap().0.model.objects[&theirs.id].name, "Ours");
}

/// The same with one button on the page of a landscape. Only admins do that.
#[test]
fn a_landscape_is_duplicated_from_its_page() {
    let c = company("duplicated-page");
    let body = json!({ "request": "one-and-the-same", "name": "Next year" });
    let to = format!("/landscapes/{}/duplicate", c.l);
    assert_eq!(c.each("POST", &to, Some(body.clone()))[1..], [403, 403, 404]);
    let id = c.ann.send("POST", &to, Some(body.clone())).ok()["id"].as_str().unwrap().to_string();
    assert_eq!(c.ann.send("POST", &to, Some(body)).ok()["id"], id.as_str(), "asked twice, it's made once");
    assert_eq!(c.ann.get(&format!("/landscapes/{id}")).ok()["name"], "Next year");
    let all = c.ann.get(&c.at("/landscapes")).ok();
    assert_eq!(all.as_array().unwrap().iter().filter(|l| l["name"] == "Next year").count(), 1);
}
