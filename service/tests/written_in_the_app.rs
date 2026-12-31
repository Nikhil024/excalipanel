//! Contracts, channels and documents of a shared landscape in the real app, with people on both sides of the server.

#[path = "../../tests/support/mod.rs"]
mod app;
mod desk;
mod support;
use app::{Queryable, vec2};
use desk::{at_a_computer, is_quiet, model, open, step, team, until};
use excalidraw_rs::app::Ask;
use excalidraw_rs::architecture::*;
use excalidraw_rs::architecture_ui::{Page, TEMPLATES};
use serde_json::json;
use support::{folder, http};

const CSV: &[u8] = b"a,b\n1,2\n";

/// Two people write one document: what one attaches is with the other, and can be saved there. Fields of it are put together.
#[test]
fn two_people_write_a_document() {
    let t = team("written-app");
    let mut ann = at_a_computer(&t.s, "Ann", None);
    open(&mut ann, &t.s, &t.l);
    let mut ben = at_a_computer(&t.s, "Ben", None);
    open(&mut ben, &t.s, &t.l);
    ann.state_mut().turn_to(Page::Documents);
    ann.run_steps(3);
    app::push(&mut ann, "New document");
    let id = ann.state().architecture.documents.chosen.clone().unwrap();
    until(&mut ben, "the document", |h| model(h).documents.contains_key(&id));
    let dir = folder("written-files");
    let (csv, picture) = (dir.join("numbers.csv"), dir.join("shelves.png"));
    std::fs::write(&csv, CSV).unwrap();
    std::fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/data/architecture/explore/shelves.png"), &picture).unwrap();
    let ctx = ann.ctx.clone();
    for f in [&csv, &picture] {
        ann.state_mut().answered_for_tests(&ctx, Ask::Attach, f.clone());
        ann.run_steps(3);
    }
    assert_eq!(model(&ann).documents[&id].attachments.len(), 2);
    until(&mut ann, "being sent", is_quiet);
    until(&mut ben, "both files", |h| {
        let d = &model(h).documents[&id];
        d.attachments.len() == 2 && d.attachments.keys().all(|f| h.state().session().unwrap().project().files.contains_key(f))
    });
    // Ann changes the title and Ben the text at the same time
    assert!(step(&mut ann, "Title", vec![support::patch(Kind::Document, &id, json!({ "title": "Numbers" }))]));
    let shop = support::id(&model(&ben), "Shop");
    let own = model(&ben).documents[&id].attachments.iter().find(|a| a.1.name == "shelves.png").unwrap().0.clone();
    assert!(step(&mut ben, "Text", vec![support::patch(Kind::Document, &id, json!({ "text": format!("Of the [Shop](record:object/{shop}).\n\n![Shelves](attachment:{own})") }))]));
    for h in [&mut ann, &mut ben] {
        until(h, "both changes", |h| is_quiet(h) && model(h).documents[&id].title == "Numbers" && model(h).documents[&id].text.starts_with("Of the"));
    }
    // it's saved as it was
    ben.state_mut().show_written(Kind::Document, &id);
    ben.run_steps(6);
    app::shot(&mut ben, "753-a-document-that-is-shared");
    let of = model(&ben).documents[&id].attachments.iter().find(|a| a.1.name == "numbers.csv").unwrap().0.clone();
    ben.state_mut().save_attachment(&of);
    let (ctx, to) = (ben.ctx.clone(), dir.join("saved.csv"));
    ben.state_mut().answered_for_tests(&ctx, Ask::SaveAttachment, to.clone());
    assert_eq!(std::fs::read(&to).unwrap(), CSV);
    // undo is one's own
    app::undo(&mut ann);
    until(&mut ben, "the old title", |h| model(h).documents[&id].title != "Numbers");
    assert!(model(&ben).documents[&id].text.starts_with("Of the"));
}

/// What's done without a connection waits, a file with it, and is sent once there's one.
#[test]
fn a_file_waits_for_the_connection() {
    let t = team("written-offline");
    let mut ann = at_a_computer(&t.s, "Ann", None);
    open(&mut ann, &t.s, &t.l);
    ann.state_mut().turn_to(Page::Documents);
    ann.run_steps(3);
    t.s.wire.cut();
    until(&mut ann, "being offline", |h| matches!(h.state().shared().unwrap().link, excalidraw_rs::architecture_ui::sharing::Link::Offline(_)));
    app::push(&mut ann, "New document");
    let id = ann.state().architecture.documents.chosen.clone().unwrap();
    let file = folder("written-waits").join("page.html");
    std::fs::write(&file, "<script>alert(1)</script>").unwrap();
    let ctx = ann.ctx.clone();
    ann.state_mut().answered_for_tests(&ctx, Ask::Attach, file);
    ann.run_steps(3);
    let f = model(&ann).documents[&id].attachments.keys().next().unwrap().clone();
    t.s.wire.mend();
    ann.state_mut().connect_now();
    until(&mut ann, "being sent", is_quiet);
    let a = t.ben.get(&format!("/landscapes/{}/files/{f}", t.l));
    assert_eq!((a.status, a.text.as_str(), a.header("content-type")), (200, "<script>alert(1)</script>", Some("application/octet-stream")));
}

/// A project with all of it is published with its files, and a link to it has what somebody ticks.
#[test]
fn a_project_with_files_is_published_and_linked() {
    let t = team("written-publish");
    t.ann.send("PATCH", &format!("/organizations/{}", t.o), Some(json!({ "settings": { "links": true } }))).ok();
    let mut ann = at_a_computer(&t.s, "Ann", None);
    let file = folder("written-publish").join("store.excalipanel");
    let p = TEMPLATES.iter().find(|x| x.key == "explore").unwrap().project();
    std::fs::write(&file, p.to_file()).unwrap();
    let ctx = ann.ctx.clone();
    ann.state_mut().dialog = None;
    ann.state_mut().open_path(&ctx, &file);
    ann.run_steps(3);
    ann.set_size(vec2(1500.0, 900.0));
    ann.state_mut().ask_publish(&ctx);
    until(&mut ann, "where to", |h| h.query_by_label("Publish").is_some());
    ann.run_steps(3);
    app::push(&mut ann, "Publish");
    until(&mut ann, "being published", is_quiet);
    let l = ann.state().shared().unwrap().landscape.clone();
    for (id, f) in &p.files {
        assert_eq!(t.ann.get(&format!("/landscapes/{l}/files/{id}")).status, 200, "{}", f.mime_type);
    }
    // the path of a contract on Ann's computer isn't a part of it
    assert!(t.ann.open(&l).p.model.contracts.values().all(|c| !c.file.contains('/')));
    ann.state_mut().ask_links(&ctx);
    until(&mut ann, "the list", |h| h.query_by_label("There are none yet").is_some());
    app::push(&mut ann, "New link…");
    ann.run_steps(2);
    app::shot(&mut ann, "754-what-a-link-has");
    app::push(&mut ann, "Also the files attached to these documents");
    app::push(&mut ann, "Make the link");
    until(&mut ann, "its address", |h| h.state().architecture.links.address().is_some());
    let address = ann.state().architecture.links.address().unwrap().split('#').next().unwrap().to_string();
    let m = http("GET", &format!("{address}/model"), &[], None);
    assert!(m.json["documents"].as_array().is_some_and(|d| !d.is_empty()) && m.text.contains("shelves.csv"), "{}", m.text.chars().take(500).collect::<String>());
}
