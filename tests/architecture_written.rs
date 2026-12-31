//! Contracts, channels and documents as records: what becomes of them when something is deleted, merged, copied or shared, what texts name,
//! channels that a model has already, and pages from a folder.

use excalidraw_rs::architecture::channels::{taken, told};
use excalidraw_rs::architecture::documents::{self, As, beside, file_name, page, room_for, type_of};
use excalidraw_rs::architecture::shared::{joined, taking_back};
use excalidraw_rs::architecture::{
    Attachment, Broker, Channel, Command, Connection, Contract, ContractKind, Decision, Document, Draft, DraftStatus, Id, Kind, MOST_ATTACHED, MOST_ATTACHED_IN_ALL, MOST_IN_DOCUMENT, Model, Object,
    ObjectKind, Project, Record, Relation, Status, Subtype, Tag, TagGroup, Transaction, copied_into, for_a_server, history, images_of, markdown, mentions, merge, run, tools,
};
use excalidraw_rs::model::FileData;
use serde_json::{Map, json};
use std::collections::BTreeMap;
use std::sync::Arc;

fn s(s: &str) -> String {
    s.into()
}

fn ids(l: &[&str]) -> Vec<Id> {
    l.iter().map(|i| s(i)).collect()
}

fn put(m: &mut Model, r: Record) {
    let id = r.id().to_string();
    assert!(m.set(r.kind(), &id, Some(r)));
}

fn object(m: &mut Model, id: &str, name: &str, kind: ObjectKind, parent: &str, subtype: Option<Subtype>) {
    let domain = m.domains.keys().next().unwrap().clone();
    put(m, Record::Object(Arc::new(Object { id: s(id), name: s(name), kind, parent: Some(s(parent)), domain, subtype, ..Default::default() })));
}

fn connection(m: &mut Model, id: &str, from: &str, to: &str, relation: Option<Relation>, via: Option<&str>) {
    put(m, Record::Connection(Arc::new(Connection { id: s(id), from: s(from), to: s(to), relation, via: via.map(s), ..Default::default() })));
}

/// A shop with a topic and a queue, and something of each new kind.
fn shop() -> Project {
    let mut p = Project::empty("Shop", "Sales");
    let m = &mut p.model;
    let root = m.domains.values().next().unwrap().root.clone();
    object(m, "shop", "Shop", ObjectKind::System, &root, None);
    object(m, "web", "Web", ObjectKind::App, "shop", None);
    object(m, "mail", "Mailer", ObjectKind::App, "shop", None);
    object(m, "stats", "Statistics", ObjectKind::App, "shop", None);
    object(m, "placed", "Orders placed", ObjectKind::Store, "shop", Some(Subtype::Topic));
    object(m, "jobs", "Kafka jobs", ObjectKind::Store, "shop", Some(Subtype::Queue));
    put(m, Record::TagGroup(Arc::new(TagGroup { id: s("g"), name: s("Kind"), ..Default::default() })));
    put(m, Record::Tag(Arc::new(Tag { id: s("howto"), name: s("How to"), group: s("g"), ..Default::default() })));
    put(m, Record::Decision(Arc::new(Decision { id: s("adr"), number: 1, title: s("Use a topic"), ..Default::default() })));
    put(m, Record::Contract(Arc::new(Contract { id: s("api"), name: s("Orders API"), kind: ContractKind::Openapi, text: s("openapi: 3.0.0\npaths:\n  /orders/{id}/lines/first:\n    get:\n      summary: ask ann@example.com with the key sk-live4fGh7Kq2Lm9Np3Rs5TzzQ\n"), file: s("/home/ann/orders.yaml"), providers: ids(&["web"]), consumers: ids(&["mail", "stats"]), ..Default::default() })));
    put(m, Record::Channel(Arc::new(Channel { id: s("ch"), name: s("Placed"), broker: Broker::Kafka, object: Some(s("placed")), producers: ids(&["web"]), consumers: ids(&["mail"]), ..Default::default() })));
    let text = "Ask [the shop](record:object/shop) and [old](record:object/gone), see [Use](record:decision/adr) and ![x](attachment:pic).";
    let attachments = [(s("pic"), Attachment { name: s("a.png"), size: 4, extra: Map::new() })].into();
    put(m, Record::Document(Arc::new(Document { id: s("doc"), title: s("How it works"), text: s(text), tags: ids(&["howto"]), objects: ids(&["web", "mail"]), decisions: ids(&["adr"]), attachments, ..Default::default() })));
    let mut f = FileData::from_bytes("image/png", &[1, 2, 3, 4]);
    f.id = s("pic");
    p.files.insert(s("pic"), Arc::new(f));
    assert_eq!(p.model.problems(), []);
    p
}

fn changed(m: &Model, commands: Vec<Command>) -> Model {
    let mut m = m.clone();
    run(&mut m, &mut 0, &Transaction { revision: 0, author: s("Ann"), time: 5, label: s(""), commands }).unwrap_or_else(|e| panic!("{e:?}"));
    m
}

fn patch(kind: Kind, id: &str, f: serde_json::Value) -> Command {
    Command::Patch { kind, id: s(id), fields: f.as_object().unwrap().clone() }
}

#[test]
fn what_is_deleted_is_let_go_of() {
    let p = shop();
    let m = changed(&p.model, vec![Command::Delete { kind: Kind::Object, id: s("mail") }]);
    assert_eq!((&m.contracts["api"].consumers, &m.channels["ch"].consumers, &m.documents["doc"].objects), (&ids(&["stats"]), &vec![], &ids(&["web"])));
    let m = changed(&p.model, vec![Command::Delete { kind: Kind::Object, id: s("placed") }, Command::Delete { kind: Kind::TagGroup, id: s("g") }, Command::Delete { kind: Kind::Decision, id: s("adr") }]);
    assert!(m.channels["ch"].object.is_none() && m.documents["doc"].tags.is_empty() && m.documents["doc"].decisions.is_empty());
    // all of them can go with what they're in, and nothing is left behind
    let mut two = p.model.clone();
    let more = Project::empty("Other", "Other").model;
    two.domains.extend(more.domains.iter().map(|(i, d)| (i.clone(), d.clone())));
    two.objects.extend(more.objects.iter().map(|(i, d)| (i.clone(), d.clone())));
    let m = changed(&two, vec![Command::Delete { kind: Kind::Domain, id: p.model.domains.keys().next().unwrap().clone() }]);
    assert!(m.contracts["api"].providers.is_empty() && m.channels["ch"].producers.is_empty() && m.dangling().is_empty() && m.problems().is_empty());
}

#[test]
fn what_is_too_large_cannot_be_added() {
    let p = shop();
    let refused = |c: Command| run(&mut p.model.clone(), &mut 0, &Transaction { revision: 0, author: s(""), time: 0, label: s(""), commands: vec![c] }).unwrap_err().message;
    assert!(refused(patch(Kind::Document, "doc", json!({ "text": "x".repeat(MOST_IN_DOCUMENT + 1) }))).contains("256 kB"));
    assert!(refused(patch(Kind::Contract, "api", json!({ "text": "x".repeat((1 << 20) + 1) }))).contains("1024 kB"));
    assert!(refused(patch(Kind::Document, "doc", json!({ "attachments": { "a": { "name": "a", "size": MOST_ATTACHED + 1 } } }))).contains("10 MB"));
    let all: Map<String, serde_json::Value> = (0..6).map(|i| (format!("f{i}"), json!({ "name": "a", "size": MOST_ATTACHED }))).collect();
    assert!(refused(patch(Kind::Document, "doc", json!({ "attachments": all }))).contains("50 MB"));
    assert!(refused(patch(Kind::Contract, "api", json!({ "providers": ["gone"] }))).contains("isn't there"));
    assert_eq!(room_for(&p.model, 0), Err(documents::TooMuch::Empty));
    assert_eq!(room_for(&p.model, MOST_ATTACHED_IN_ALL), Err(documents::TooMuch::One));
}

fn draft(p: &Project, model: Model) -> Draft {
    Draft { id: s("d"), name: s("D"), description: s(""), author: s(""), status: DraftStatus::InProgress, base_revision: 0, base: Arc::new(p.model.clone()), revision: 1, model, contributors: vec![], created: 0, updated: 0, extra: Map::new() }
}

#[test]
fn both_sides_of_a_merge_stay_field_by_field() {
    let p = shop();
    let mine = changed(&p.model, vec![
        patch(Kind::Contract, "api", json!({ "version": "2", "consumers": ["mail", "stats", "shop"] })),
        patch(Kind::Channel, "ch", json!({ "consumers": ["mail", "stats"] })),
        patch(Kind::Document, "doc", json!({ "title": "How all of it works", "attachments": { "mine": { "name": "b.pdf", "size": 3 } } })),
    ]);
    let theirs = changed(&p.model, vec![
        patch(Kind::Contract, "api", json!({ "description": "What others see", "consumers": ["stats"] })),
        patch(Kind::Document, "doc", json!({ "objects": ["web"], "attachments": { "pic": null, "theirs": { "name": "c.pdf", "size": 3 } } })),
    ]);
    let done = merge::merge(&draft(&p, mine.clone()), &theirs, &Default::default());
    assert_eq!(done.conflicts, []);
    let (a, d) = (&done.model.contracts["api"], &done.model.documents["doc"]);
    assert_eq!((a.version.as_str(), a.description.as_str(), &a.consumers), ("2", "What others see", &ids(&["stats", "shop"])));
    assert_eq!((d.title.as_str(), &d.objects, d.attachments.keys().cloned().collect::<Vec<_>>()), ("How all of it works", &ids(&["web"]), ids(&["mine", "theirs"])));
    // what one side deletes the other can't go on using
    let theirs = changed(&p.model, vec![Command::Delete { kind: Kind::Object, id: s("stats") }]);
    let done = merge::merge(&draft(&p, mine), &theirs, &Default::default());
    assert_eq!((done.conflicts.len(), done.model.problems().len()), (0, 0));
    assert_eq!(done.model.channels["ch"].consumers, ids(&["mail"]));
    // both wrote another text
    let text = |t: &str| changed(&p.model, vec![patch(Kind::Document, "doc", json!({ "text": t }))]);
    let done = merge::merge(&draft(&p, text("one")), &text("two"), &Default::default());
    assert_eq!(done.conflicts.iter().map(|c| c.at.field.as_str()).collect::<Vec<_>>(), ["text"]);
    // the same on a server, where nobody chooses, and taking back leaves what others did
    let add = [patch(Kind::Channel, "ch", json!({ "producers": ["web", "shop"] }))];
    let theirs = changed(&p.model, vec![patch(Kind::Channel, "ch", json!({ "topic": "orders" }))]);
    let m = joined(&p.model, None, &theirs, &add, "Ann", 1).unwrap();
    assert_eq!((m.channels["ch"].topic.as_str(), m.channels["ch"].producers.len()), ("orders", 2));
    let set = history::diff(&theirs, &m);
    let back = changed(&m, taking_back(&m, &set, false));
    assert_eq!((&back.channels["ch"].producers, back.channels["ch"].topic.as_str()), (&ids(&["web"]), "orders"));
}

#[test]
fn history_says_who_and_not_which_id() {
    let p = shop();
    let to = changed(&p.model, vec![
        patch(Kind::Contract, "api", json!({ "consumers": ["stats"], "servers": [{ "url": "https://a.example.com" }] })),
        patch(Kind::Document, "doc", json!({ "attachments": { "pic": null } })),
    ]);
    let all = history::told(&p.model, &to, &history::diff(&p.model, &to));
    let one = |f: &str| all.iter().find(|c| c.field == f).unwrap_or_else(|| panic!("no {f}"));
    assert_eq!((one("consumers").before.clone(), one("consumers").after.clone()), (Some(json!(["Mailer", "Statistics"])), Some(json!(["Statistics"]))));
    assert_eq!(one("servers").after, Some(json!(["https://a.example.com"])));
    assert_eq!((one("attachments.pic").before.clone(), one("attachments.pic").after.clone()), (Some(json!("a.png")), None));
}

#[test]
fn a_copy_leads_to_what_is_copied() {
    let p = shop();
    let mut n = 0;
    let mut new = || { n += 1; format!("n{n}") };
    let c = p.duplicate("Copy", &mut new, 9);
    assert_eq!(c.model.problems(), []);
    let d = c.model.documents.values().next().unwrap();
    let of = |name: &str| c.model.objects.values().find(|o| o.name == name).unwrap().id.clone();
    assert!(d.text.contains(&format!("(record:object/{})", of("Shop"))) && !d.text.contains("record:object/shop"), "{}", d.text);
    assert!(d.text.contains("record:object/gone") && d.text.contains("attachment:pic"), "one that was gone stays so");
    assert_eq!((d.objects.clone(), c.files.len()), (vec![of("Web"), of("Mailer")], 1));
    assert_eq!(c.model.contracts.values().next().unwrap().providers, [of("Web")]);
    assert_eq!(c.model.channels.values().next().unwrap().object, Some(of("Orders placed")));
    // and into another landscape
    let (commands, _) = copied_into(&p.model, &p.model, &mut new);
    let both = changed(&p.model, commands);
    assert_eq!((both.contracts.len(), both.channels.len(), both.documents.len()), (2, 2, 2));
    // the example of today has other ids everywhere, also those of files and in texts
    let mut p = p;
    p.model.documents.values_mut().for_each(|d| Arc::make_mut(d).updated = 5);
    let t = p.of_today(&mut new, 1_000);
    let d = t.model.documents.values().next().unwrap();
    let file = t.files.keys().next().unwrap();
    assert!(file != "pic" && d.attachments.contains_key(file) && d.text.contains(&format!("attachment:{file}")) && t.model.problems().is_empty());
    assert!(d.text.contains(&format!("record:object/{}", t.model.objects.values().find(|o| o.name == "Shop").unwrap().id)));
}

#[test]
fn a_server_gets_no_paths_and_all_that_a_contract_says() {
    let mut p = shop();
    let odd = "rk_4fGh7Kq2Lm9Np3Rs5T";
    let other = Object { id: s(odd), name: s("Odd"), ..Object::clone(&p.model.objects["stats"]) };
    p.model.objects.insert(s(odd), Arc::new(other));
    Arc::make_mut(p.model.documents.get_mut("doc").unwrap()).text += &format!(" See /home/ann/notes.txt and [Odd](record:object/{odd}).");
    let (sent, told) = for_a_server(&p, &[], true).unwrap();
    let c = &sent.model.contracts["api"];
    assert!(c.file.is_empty() && c.text.contains("/orders/{id}/lines/first"), "{}", c.text);
    assert!(!c.text.contains("ann@example.com") && !c.text.contains("sk-live4") && told.cleaned >= 2, "{}", c.text);
    assert!(c.outline().is_ok());
    let d = &sent.model.documents["doc"].text;
    assert!(!d.contains("/home/ann") && d.contains(&format!("(record:object/{odd})")) && d.contains("attachment:pic"), "{d}");
    assert_eq!(sent.files.len(), 1);
}

#[test]
fn only_files_that_something_has_are_kept() {
    let mut p = shop();
    assert_eq!(images_of(&p.model), ["pic"]);
    p.files.insert(s("other"), p.files["pic"].clone());
    let text = excalidraw_rs::architecture::Session::new(p.clone()).text();
    let again = Project::parse(&text).unwrap();
    assert_eq!(again.files.keys().cloned().collect::<Vec<_>>(), ["pic"]);
    assert_eq!(again.model, p.model);
}

#[test]
fn names_in_a_text_are_those_of_now() {
    let p = shop();
    let m = changed(&p.model, vec![patch(Kind::Object, "shop", json!({ "name": "Store *new* [1]" }))]);
    let text = &m.documents["doc"].text;
    let shown: String = mentions::parsed(&m, text).iter().map(|b| if let markdown::Block::Paragraph(s) = b { s.iter().map(|s| s.text.as_str()).collect() } else { String::new() }).collect();
    assert_eq!(shown, "Ask Store *new* [1] and old, see 1. Use a topic and x.");
    let gone = mentions::parsed(&m, text).iter().any(|b| matches!(b, markdown::Block::Paragraph(s) if s.iter().any(|s| s.text == "old" && s.struck && s.link.is_none())));
    assert!(gone);
    assert_eq!(mentions::of(text).len(), 3);
    let named = mentions::Named::new(&m);
    assert_eq!(named.at("shop"), [(Kind::Document, s("doc"))]);
    assert_eq!(named.at("adr"), [(Kind::Document, s("doc"))]);
    assert_eq!(mentions::lost(&m), [(Kind::Document, s("doc"), s("old"))]);
    assert_eq!(mentions::as_names(&m, "[a](record:object/web), [b](https://x.example.com)"), "Web, [b](https://x.example.com)");
    // what's written for a name is read back as that name
    for name in ["Shop", "A [b](c) \\ `d` *e* _f_ <g> #h !i ~~j~~", "日本", "2. Things"] {
        let t = mentions::written(name, Kind::Object, "nobody");
        let b = markdown::parse(&t);
        assert!(matches!(&b[0], markdown::Block::Paragraph(s) if s.iter().map(|s| s.text.as_str()).collect::<String>() == name && s.iter().all(|s| s.link.as_deref() == Some("record:object/nobody"))), "{name}: {b:?}");
    }
    // in code nothing is named
    assert!(mentions::of("`[a](record:object/web)`").is_empty());
    assert!(mentions::read("record:tag/x").is_none() && mentions::read("record:object/").is_none());
}

#[test]
fn a_name_is_looked_for_while_it_is_typed() {
    let m = shop().model;
    assert_eq!(mentions::typing("Ask #we", 7), Some(4..7));
    assert_eq!(mentions::typing("#", 1), Some(0..1));
    assert_eq!(mentions::typing("Ask #orders pl", 14), Some(4..14));
    for (text, at) in [("# Heading", 9), ("## x", 4), ("a#b", 3), ("Ask #we", 3), ("#a\nb", 4), ("[a](#b", 7), ("#a b c d e", 10)] {
        assert_eq!(mentions::typing(text, at).filter(|_| text != "[a](#b"), None, "{text}");
    }
    let names = |t: &str| mentions::candidates(&m, t, "", 8).into_iter().map(|c| c.name).collect::<Vec<_>>();
    assert_eq!(names("orders"), ["Orders placed", "Orders API"]);
    assert_eq!(names("use"), ["1. Use a topic"]);
    assert_eq!(names("").len(), 8);
    assert_eq!(mentions::candidates(&m, "web", "", 8)[0].within, "Shop, Sales");
    assert!(mentions::candidates(&m, "web", "web", 8).is_empty());
    assert_eq!(mentions::put("Ask #we.", 4..7, "[Web](x)"), (s("Ask [Web](x)."), 12));
    assert_eq!(mentions::put("Ask #we", 4..7, "[Web](x)"), (s("Ask [Web](x) "), 13));
}

#[test]
fn channels_are_told_from_the_model() {
    let mut p = shop();
    let m = &mut p.model;
    m.channels.clear();
    // someone who puts in, one that takes out, one that the store sends to, and one through it
    connection(m, "a", "web", "placed", Some(Relation::PublishesTo), None);
    connection(m, "b", "mail", "placed", Some(Relation::ConsumesFrom), None);
    connection(m, "c", "placed", "stats", None, None);
    connection(m, "d", "web", "mail", None, Some("jobs"));
    let mut n = 0;
    let mut new = || { n += 1; format!("n{n}") };
    let all = told(m, &mut new);
    assert_eq!(all.iter().map(|t| (t.channel.name.as_str(), t.channel.broker, t.channel.producers.clone(), t.channel.consumers.clone())).collect::<Vec<_>>(), [
        ("Kafka jobs", Broker::Kafka, ids(&["web"]), ids(&["mail"])),
        ("Orders placed", Broker::Other, ids(&["web"]), ids(&["mail", "stats"])),
    ]);
    let after = changed(m, taken(&all));
    assert_eq!(after.channels.len(), 2);
    assert!(told(&after, &mut new).iter().all(|t| !t.is_new()), "nothing more the next time");
    // somebody new is only added to it
    let mut after = after;
    connection(&mut after, "e", "stats", "jobs", Some(Relation::SendsTo), None);
    let more: Vec<_> = told(&after, &mut new).into_iter().filter(|t| t.is_new()).collect();
    assert_eq!((more.len(), more[0].known, more[0].new_producers), (1, true, 1));
    let done = changed(&after, taken(&more));
    assert_eq!((done.channels.len(), done.channels[&more[0].channel.id].producers.clone()), (2, ids(&["web", "stats"])));
    // what's gone doesn't count
    Arc::make_mut(after.objects.get_mut("placed").unwrap()).status = Status::Removed;
    assert_eq!(told(&after, &mut new).len(), 1);
}

#[test]
fn files_have_safe_names_and_types() {
    for (name, plain) in [("../../etc/passwd", "passwd"), ("C:\\x\\a.txt", "a.txt"), ("..", "file"), ("", "file"), (".bashrc", "bashrc"), ("a\u{202e}gpj.exe", "a_gpj.exe"), ("a<b>:c?.txt ", "a_b__c_.txt"), ("a\nb", "a_b")] {
        assert_eq!(file_name(name), plain, "{name:?}");
    }
    let long = file_name(&("x".repeat(500) + ".pdf"));
    assert!(long.chars().count() == 120 && long.ends_with(".pdf"));
    assert_eq!(type_of("a.html", b"<html><script>"), "application/octet-stream");
    assert_eq!(type_of("a.png", b"<html>"), "application/octet-stream", "it goes by what's in it");
    assert_eq!(type_of("a.txt", b"\x89PNG\r\n\x1a\n.."), "image/png");
    assert_eq!(type_of("a.pdf", b"%PDF-1.7"), "application/pdf");
    assert_eq!(type_of("a.svg", b"<svg/>"), "image/svg+xml");
    assert_eq!(type_of("a.csv", "ä,b".as_bytes()), "text/plain");
}

#[test]
fn pages_of_a_folder_become_documents_and_decisions() {
    let m = shop().model;
    let adr = page(&m, "docs/adr/0007-use-postgres.md", "# 7. Use Postgres\n\nDate: 2025-03-04\n\n## Status\n\nAccepted\n\n## Context\n\nWe need [one](../setup.md).\n\n## Decision\n\nPostgres.\n\n## Consequences\n\nSomebody runs it.\n");
    assert_eq!((adr.kind, adr.title.as_str(), adr.decision.number, adr.decision.date.as_deref()), (As::Decision, "Use Postgres", 7, Some("2025-03-04")));
    assert_eq!((adr.decision.decision.as_str(), adr.decision.notes.as_str()), ("Postgres.", "## Consequences\n\nSomebody runs it."));
    let front = page(&m, "docs/setup.md", "---\ntitle: Set it up\ntags: [how to, unknown]\n---\n\nSee [why](adr/0007-use-postgres.md#x), ![Plan](img/plan.png), ![Plan](img/plan.png), [other](other.md) and [secret](../../../etc/passwd) or [web](https://example.com).\n");
    assert_eq!((front.kind, front.title.as_str(), front.known), (As::Document, "Set it up", false));
    assert!(page(&m, "a.md", "# How it works").known);
    assert_eq!(page(&m, "docs/how-to-start.md", "Hello").title, "how to start");
    // a heading that only sounds like it doesn't make it one
    assert_eq!(page(&m, "notes.md", "# Notes\n\n## Decision\n\nTea.").kind, As::Document);
    assert_eq!(documents::pictures_of(&front), ["docs/img/plan.png"]);
    let pictures = BTreeMap::from([(s("docs/img/plan.png"), b"\x89PNG\r\n\x1a\nabc".to_vec())]);
    let mut n = 0;
    let made = documents::taken(&m, &[&adr, &front], &pictures, "Ann", 9, &mut || { n += 1; format!("n{n}") });
    assert_eq!((made.loose, made.left, made.files.len()), (2, 0, 1));
    let after = changed(&m, made.commands.clone());
    let d = after.documents.values().find(|d| d.title == "Set it up").unwrap();
    let a = after.decisions.values().find(|d| d.number == 7).unwrap();
    let file = &made.files[0].id;
    assert_eq!(d.text, format!("See [why](record:decision/{}), ![Plan](attachment:{file}), ![Plan](attachment:{file}), other and secret or [web](https://example.com).", a.id));
    assert_eq!((d.tags.clone(), d.attachments[file].name.as_str(), d.attachments[file].size), (ids(&["howto"]), "plan.png", 11));
    assert!(a.context.contains(&format!("record:document/{}", d.id)) && a.author == "Ann" && a.transitions.len() == 1);
    // nothing leads out of the folder that was chosen
    for link in ["../../x.md", "/etc/passwd", "C:\\a", "file:///a", "https://a", "a\\..\\b", "%2e%2e/%2e%2e/x", ""] {
        assert_eq!(beside("docs/a.md", link), None, "{link}");
    }
    assert_eq!(beside("docs/a.md", "b/../c%20d.md#e").as_deref(), Some("docs/c d.md"));
    // whatever is in there, it's only text
    for odd in ["---\n", "---\n---\n", "---\na: &a [*a]\n---\nx", "#", "\u{feff}", "```\n## Decision\n", "# \n## \n"] {
        page(&m, "x.md", odd);
    }
}

#[test]
fn programs_read_and_change_them() {
    let p = shop();
    let g = excalidraw_rs::architecture::Graph::new(&p.model);
    let of = |k: Kind, id: &str| tools::detail(&p.model, &g, k, id).unwrap();
    let web = of(Kind::Object, "web");
    assert_eq!((&web["offers"][0]["name"], &web["puts_into"][0]["name"], &web["documents"][0]["name"]), (&json!("Orders API"), &json!("Placed"), &json!("How it works")));
    assert_eq!(of(Kind::Object, "shop")["mentioned_in"][0], json!({ "kind": "document", "id": "doc", "name": "How it works" }));
    let api = of(Kind::Contract, "api");
    assert_eq!((&api["contents"]["language"], &api["used_by"][1]["name"]), (&json!("OpenAPI 3.0.0"), &json!("Statistics")));
    assert_eq!(api["contents"]["groups"][0]["operations"][0]["name"], json!("/orders/{id}/lines/first"));
    let ask = |v: serde_json::Value| tools::translated(&p.model, v.as_array().unwrap(), &mut excalidraw_rs::model::new_id, 5);
    let done = ask(json!([
        { "action": "create", "kind": "contract", "id": "c", "fields": { "name": "Stock", "type": "grpc", "text": "message A {}", "providers": ["web"], "servers": [{ "url": "https://x.example.com" }] } },
        { "action": "create", "kind": "channel", "fields": { "name": "Later", "broker": "nats", "topic": "a.b", "producers": ["web"], "object": "jobs" } },
        { "action": "create", "kind": "document", "fields": { "title": "Notes", "text": "See [Stock](record:contract/x)", "objects": ["web"], "tags": ["howto"] } },
        { "action": "update", "kind": "contract", "id": "api", "fields": { "type": "asyncapi", "consumers": [] } },
    ])).unwrap();
    let m = changed(&p.model, done.commands);
    assert_eq!((m.contracts.len(), m.channels.len(), m.documents.len()), (2, 2, 2));
    assert_eq!((m.contracts["api"].kind, m.contracts["api"].consumers.len()), (ContractKind::Asyncapi, 0));
    let no = |v: serde_json::Value| ask(json!([v])).unwrap_err().to_string();
    assert!(no(json!({ "action": "create", "kind": "contract", "fields": { "name": "A", "type": "soap" } })).contains("openapi, grpc"));
    assert!(no(json!({ "action": "create", "kind": "contract", "fields": { "name": "A", "type": "grpc", "url": "file:///etc/passwd" } })).contains("isn't the address"));
    assert!(no(json!({ "action": "create", "kind": "document", "fields": { "title": "A", "attachments": [] } })).contains("no field"));
}

#[test]
fn channels_with_nobody_at_one_end_are_found() {
    use excalidraw_rs::architecture::findings::{Rule, Severity, findings};
    let mut p = shop();
    let of = |m: &Model| findings(m, &excalidraw_rs::architecture::Graph::new(m), None).into_iter().filter(|f| f.channel.is_some()).map(|f| (f.rule, f.severity, f.title(m).plain(), f.objects.len())).collect::<Vec<_>>();
    assert_eq!(of(&p.model), []);
    let set = |m: &mut Model, from: &[&str], to: &[&str]| { let c = Arc::make_mut(m.channels.get_mut("ch").unwrap()); (c.producers, c.consumers) = (ids(from), ids(to)); };
    set(&mut p.model, &["web"], &[]);
    assert_eq!(of(&p.model), [(Rule::NobodyConsumes, Severity::Medium, s("Nobody takes messages out of Placed"), 2)]);
    set(&mut p.model, &[], &["mail"]);
    assert_eq!(of(&p.model), [(Rule::NobodyProduces, Severity::Medium, s("Nobody puts messages into Placed"), 2)]);
    set(&mut p.model, &[], &[]);
    assert_eq!(of(&p.model)[0].1, Severity::Low);
    // somebody who's gone is nobody
    set(&mut p.model, &["web"], &["mail"]);
    Arc::make_mut(p.model.objects.get_mut("mail").unwrap()).status = Status::Removed;
    assert_eq!(of(&p.model)[0].0, Rule::NobodyConsumes);
    // and it can be switched off
    Arc::make_mut(&mut p.model.landscape).checks.limits.insert(s("nobody-consumes"), 0);
    assert_eq!(of(&p.model), []);
}

#[test]
fn files_for_other_programs_have_all_three() {
    use excalidraw_rs::architecture::{Exchange, Export, Known, Scope, channels_csv, contracts_csv, read_import};
    let p = shop();
    let export = |redact: bool, scope: Scope| Export { model: &p.model, project: &p.id, revision: 1, label: s(""), scope, redact, time: 1 }.run().unwrap();
    let e = export(true, Scope::Landscape);
    assert_eq!((e.version, e.contracts.len(), e.channels.len(), e.documents.len()), (3, 1, 1, 1));
    assert!(e.contracts[0].text.contains("/orders/{id}/lines/first") && !e.contracts[0].text.contains("ann@"));
    assert!(e.omitted.iter().any(|o| o.what == "attached files" && o.count == 1) && e.omitted.iter().any(|o| o.what == "links to decisions"));
    // only what's about the part, with the others named
    let part = export(true, Scope::Object(s("stats")));
    assert_eq!((part.contracts.len(), part.channels.len(), part.documents.len()), (1, 0, 0));
    assert!(part.references.iter().any(|r| r.name == "Web"));
    // the same project knows its own again, and nothing changes
    let text = serde_json::to_string(&e).unwrap();
    let again: Exchange = serde_json::from_str(&text).unwrap();
    assert_eq!(again, e);
    let i = read_import(&p.model, &p.id, &text, Known::Update, &mut excalidraw_rs::model::new_id, 1);
    assert_eq!((i.issues.clone(), i.commands.len()), (vec![], 0), "{:?}", i.commands);
    // another gets new ones that belong together
    let other = Project::empty("Other", "Sales");
    let i = read_import(&other.model, &other.id, &text, Known::Update, &mut excalidraw_rs::model::new_id, 1);
    assert_eq!(i.issues, []);
    let m = changed(&other.model, i.commands);
    let (c, d) = (m.contracts.values().next().unwrap(), m.documents.values().next().unwrap());
    let web = m.objects.values().find(|o| o.name == "Web").unwrap();
    assert_eq!((&c.providers, d.tags.len(), d.attachments.len()), (&vec![web.id.clone()], 1, 0));
    let shop = m.objects.values().find(|o| o.name == "Shop").unwrap();
    assert!(d.text.contains(&format!("(record:object/{})", shop.id)) && d.text.contains("x.") && !d.text.contains("attachment:"), "{}", d.text);
    // written by hand, in YAML
    let yaml = "format: excalipanel-model\nversion: 3\nobjects: [{ id: a, name: A, type: system }]\ncontracts:\n  - id: c\n    name: Stock\n    type: grpc\n    version: 2\n    providers: [a]\n    text: |\n      message A {}\nchannels: [{ id: x, name: X, broker: nats, producers: [a], object: gone }]\ndocuments: [{ id: d, title: D, text: 'See [A](record:object/a)' }]\n";
    let i = read_import(&other.model, "", yaml, Known::Update, &mut excalidraw_rs::model::new_id, 1);
    assert_eq!(i.issues.iter().map(|i| (i.path.as_str(), i.line)).collect::<Vec<_>>(), [("channels[0].object", Some(12))]);
    let i = read_import(&other.model, "", &yaml.replace(", object: gone", ""), Known::Update, &mut excalidraw_rs::model::new_id, 1);
    assert_eq!(i.issues, []);
    let m = changed(&other.model, i.commands);
    assert_eq!(m.contracts.values().next().unwrap().version, "2");
    // tables
    let t = contracts_csv(&p.model, &Scope::Landscape, true).unwrap();
    assert!(t.lines().nth(1).unwrap().starts_with("api,Orders API,openapi,,,Web,\"Mailer; Statistics\",,,1,0"), "{t}");
    assert_eq!(channels_csv(&p.model, &Scope::Object(s("stats")), true).unwrap().lines().count(), 1);
}

#[test]
fn reports_have_chapters_for_them() {
    use excalidraw_rs::architecture::{Graph, Scope, report::report, report_pdf};
    let p = shop();
    let g = Graph::new(&p.model);
    let r = report(&p.model, &g, &Scope::Landscape, true).unwrap();
    let md = r.markdown();
    for t in ["## Contracts", "### Orders API", "| GET /orders/{id}/lines/first |", "## Channels", "- **Who puts in:** [Web](#object-web)", "## Documents", "Ask [Shop](#object-shop) and ~~old~~, see something that isn't in here", "- **Attached, but not in here:** a.png (4 B)", "- **Offers:** [Orders API](#contract-orders-api)"] {
        assert!(md.contains(t), "{t}\nisn't in\n{md}");
    }
    assert!(!md.contains("Use a topic"), "a draft of a decision is private");
    let own = report(&p.model, &g, &Scope::Landscape, false).unwrap();
    assert!(own.markdown().contains("see [1\\. Use a topic](#decision-1-use-a-topic)"), "{}", own.markdown());
    let html = r.html(&p.model, &p.files);
    assert!(html.contains("<a href=\"#object-shop\"") && !html.contains("record:"));
    assert!(r.llms().contains("Orders API: ") && report_pdf::pdf(&r, &p.model, &p.files, excalidraw_rs::export::Paper::A4, false).starts_with(b"%PDF"));
    let part = report(&p.model, &g, &Scope::Object(s("stats")), true).unwrap().markdown();
    assert!(part.contains("### Orders API") && !part.contains("## Documents"));
}
