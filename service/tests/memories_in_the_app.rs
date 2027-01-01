//! Memories and sessions of agents in the real app, with the real server, several people and an agent.

#[path = "../../tests/support/mod.rs"]
mod app;
mod desk;
mod support;
use app::Queryable;
use desk::{at_a_computer, open, until};
use egui::accesskit::Role;
use excalidraw_rs::architecture::work::WorkState;
use excalidraw_rs::architecture::*;
use excalidraw_rs::architecture_ui::Page;
use serde_json::json;
use support::{Server, User};

fn shot(h: &mut app::H, name: &str) {
    h.state_mut().toast = None;
    h.run_steps(1);
    app::shot(h, name);
    h.state_mut().prefs.dark = true;
    h.run_steps(3);
    app::shot(h, &format!("{name}-dark"));
    h.state_mut().prefs.dark = false;
    h.run_steps(2);
}

fn has(h: &app::H, text: &str) -> bool {
    h.query_all_by_label_contains(text).next().is_some()
}

fn example(name: &str) -> (Server, [User; 3], Id, Id) {
    let s = Server::start(name);
    let [ann, ben, cleo] = ["Ann", "Ben", "Cleo"].map(|n| s.browser_user(n));
    let o = ann.organization("Acme");
    let p = excalidraw_rs::architecture_ui::TEMPLATES.iter().find(|t| t.key == "explore").unwrap().instantiate();
    let l = ann.publish(&o, &p);
    s.join(&o, &ben, "editor", "edit");
    s.join(&o, &cleo, "viewer", "view");
    (s, [ann, ben, cleo], o, l)
}

fn ready(h: &mut app::H, s: &Server, l: &str) {
    open(h, s, l);
    until(h, "what's beside it", |h| h.state().there().is_some());
}

#[test]
fn what_somebody_notes_is_there_for_all() {
    let (s, [ann, ..], o, l) = example("app-memories");
    let (mut a, mut c) = (at_a_computer(&s, "Ann", None), at_a_computer(&s, "Cleo", None));
    for h in [&mut a, &mut c] {
        ready(h, &s, &l);
        h.state_mut().turn_to(Page::Memory);
        until(h, "the memories", |h| has(h, "A payment that timed out may still have gone through"));
    }
    // who only looks reads them, and can't write
    assert!(c.query_by_label("Remember something…").is_none());
    app::push(&mut a, "Remember something…");
    a.run_steps(15);
    app::retype(&mut a, "What it says, in a sentence", "The night shift can't pay");
    let r = a.get_by_role_and_label(Role::ComboBox, "Add an object").rect();
    app::click(&mut a, r.center());
    app::write(&mut a, "Payment client");
    app::press(&mut a, egui::Key::Enter);
    app::push(&mut a, "Save");
    until(&mut a, "the dialog to close", |h| h.state().dialog.is_none());
    for h in [&mut a, &mut c] {
        until(h, "the new one", |h| has(h, "The night shift can't pay"));
    }
    let noted = |title: &str| s.s.memories(&l).unwrap().into_iter().find(|r| r.title == title).unwrap();
    assert_eq!(noted("The night shift can't pay").about[0].name, "Payment client");
    // what somebody else changed while it's being changed here stays
    let k = ann.program(&o, "Night agent", "write", &[&l]);
    app::push(&mut a, "Change…");
    a.run_steps(15);
    k.send("PATCH", &format!("/landscapes/{l}/memories/{}", noted("The night shift can't pay").id), Some(json!({ "text": "It's from ten to six." }))).ok();
    app::retype(&mut a, "What it says, in a sentence", "The night shift can't pay at all");
    app::push(&mut a, "Save");
    until(&mut a, "the dialog to close", |h| h.state().dialog.is_none());
    assert_eq!(noted("The night shift can't pay at all").text, "It's from ten to six.");
    // what's like one is named by the server, before anything is kept
    app::push(&mut a, "Remember something…");
    a.run_steps(15);
    app::retype(&mut a, "What it says, in a sentence", "The night shift can't pay by card");
    app::push(&mut a, "Save");
    until(&mut a, "what's like it", |h| has(h, "There's something like it already"));
    app::push(&mut a, "In its place: The night shift can't pay at all");
    until(&mut a, "the dialog to close", |h| h.state().dialog.is_none());
    until(&mut c, "the newer one", |h| has(h, "The night shift can't pay by card"));
    assert_eq!(noted("The night shift can't pay by card").about[0].name, "Payment client", "without saying what it's about, it's the same as before");
    a.run_steps(5);
    shot(&mut a, "857-memories-of-a-shared-landscape");
    // confirmed by an agent, and both see it
    let all = k.get(&format!("/landscapes/{l}/memories?text=by%20card")).ok();
    let id = all["items"][0]["id"].as_str().unwrap().to_string();
    k.send("POST", &format!("/landscapes/{l}/memories/{id}/confirm"), None).ok();
    until(&mut a, "that it was confirmed", |h| has(h, "Said again 1 times, last by Night agent (program)"));
    // it's found where everything is, and deleted for all
    a.state_mut().ask_search();
    a.run_steps(3);
    app::write(&mut a, "night shift card");
    until(&mut a, "that it's found", |h| has(h, "The night shift can't pay by card, Memory"));
    app::press(&mut a, egui::Key::Escape);
    app::push(&mut a, "Delete memory");
    until(&mut c, "that it's gone", |h| !has(h, "The night shift can't pay by card"));
    until(&mut c, "the one before again", |h| has(h, "The night shift can't pay"));
}

#[test]
fn everybody_sees_where_an_agent_is_at_work() {
    let (s, [ann, ben, _], o, l) = example("app-agents");
    let k = ann.program(&o, "Night agent", "write", &[&l]);
    let (mut a, mut b) = (at_a_computer(&s, "Ann", None), at_a_computer(&s, "Ben", None));
    for h in [&mut a, &mut b] {
        ready(h, &s, &l);
        let d = desk::model(h).diagrams.values().find(|d| d.name == "Inside the store").unwrap().id.clone();
        h.state_mut().show_diagram(&d);
        h.run_steps(3);
    }
    // a proposal that only Ben sees
    ben.open(&l).ask(shared::Deed::NewPrivateDraft { id: Some("secret".into()), name: "Hush hush".into(), description: String::new() }).ok();
    let w = k.send("POST", &format!("/landscapes/{l}/work-sessions"), Some(json!({ "task": "Retry payments", "objects": ["Payment client"], "agent": "Coding agent", "alone": true }))).ok()["session"]["id"].as_str().unwrap().to_string();
    for h in [&mut a, &mut b] {
        until(h, "the mark", |h| h.state().architecture.at_work.marked.iter().any(|m| m.1 == "Coding agent"));
    }
    k.send("POST", &format!("/landscapes/{l}/work-sessions/{w}/finish"), Some(json!({ "summary": "They're tried **three times**, with the number of the order.", "left": ["Watch it for a week"] }))).ok();
    for h in [&mut a, &mut b] {
        until(h, "no mark", |h| h.state().architecture.at_work.marked.is_empty());
        h.state_mut().show_work(&w);
        until(h, "what came of it", |h| has(h, "Watch it for a week") && has(h, "with the number of the order"));
    }
    // one that's gone is ended by a person, for all
    k.send("POST", &format!("/landscapes/{l}/work-sessions"), Some(json!({ "task": "Look around", "objects": ["Storefront"] }))).ok();
    // both, or nobody at work would be what was there before
    for h in [&mut a, &mut b] {
        until(h, "another one", |h| has(h, "1 is at work now"));
    }
    let row = a.get_by_label_contains("Look around, at work").rect().center();
    app::click(&mut a, row);
    app::push(&mut a, "End it");
    until(&mut b, "that it ended", |h| has(h, "Nobody is at work now"));
    assert!(a.state().there().is_some() && s.s.work(&l, &ann.id).unwrap().iter().all(|w| w.state != WorkState::Working));
    a.run_steps(5);
    shot(&mut a, "858-agents-of-a-shared-landscape");
}
