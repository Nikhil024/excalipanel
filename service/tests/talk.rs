//! Comments in the real app, with the real server and two people (N01 to N05).

#[path = "../../tests/support/mod.rs"]
mod app;
mod desk;
mod support;
use app::{Queryable, vec2};
use desk::{at_a_computer, is_quiet, model, open, step, team, until};
use excalidraw_rs::architecture::talk::Category;
use excalidraw_rs::architecture::*;
use excalidraw_rs::architecture_ui::Page;
use excalidraw_rs::architecture_ui::comments::Tab;
use serde_json::json;
use support::patch;

fn only_thread(h: &app::H) -> excalidraw_rs::architecture::talk::Thread {
    let x = h.state().shared().unwrap();
    assert_eq!(x.talk.threads.len(), 1);
    x.talk.threads.values().next().unwrap().clone()
}

fn type_in(h: &mut app::H, label: &str, text: &str) {
    h.get_by_label(label).focus();
    h.run_steps(2);
    // letter by letter, as the names on offer change with each
    for c in text.chars() {
        h.event(egui::Event::Text(c.into()));
        h.step();
    }
    h.run_steps(2);
}

const WRITE: &str = "Write a comment. @ mentions somebody";
const ANSWER: &str = "Answer. @ mentions somebody";

/// N01, N02 and N03: somebody who may only look says what's wrong, an editor answers and settles it, and both see all of it at once.
#[test]
fn a_question_is_asked_and_settled() {
    let t = team("talk");
    let vic = t.s.browser_user("Vic");
    t.s.join(&t.o, &vic, "viewer", "view");
    let (mut vic, mut ben) = (at_a_computer(&t.s, "Vic", None), at_a_computer(&t.s, "Ben", None));
    for h in [&mut vic, &mut ben] {
        open(h, &t.s, &t.l);
        app::show(h, "Business");
        until(h, "what people say", |h| h.state().shared().unwrap().talk.known);
    }
    assert!(vic.state().view, "Vic can only look");
    app::push(&mut vic, "Comment on something");
    vic.run_steps(2);
    app::shot(&mut vic, "380-where-a-comment-goes");
    let at = app::spot(&vic, "Bank", 0.3, 0.4);
    app::click(&mut vic, at);
    vic.run_steps(3);
    type_in(&mut vic, WRITE, "Which bank is this, @be");
    assert!(vic.query_by_label("Mention Ben").is_some(), "names are offered");
    app::shot(&mut vic, "381-mention-somebody");
    app::press(&mut vic, egui::Key::Tab);
    type_in(&mut vic, WRITE, "?");
    app::push(&mut vic, "Category");
    vic.run_steps(2);
    app::push(&mut vic, "Question");
    app::push(&mut vic, "Send");
    until(&mut vic, "the comment", |h| !h.state().shared().unwrap().talk.threads.is_empty());
    until(&mut ben, "Vic's question", |h| !h.state().shared().unwrap().talk.threads.is_empty() && h.state().shared().unwrap().talk.unseen() == 1);
    let th = only_thread(&ben);
    let bank = support::id(&model(&ben), "Bank");
    assert_eq!((th.category, th.anchor.object.as_deref(), th.messages[0].text.clone()), (Category::Question, Some(&*bank), format!("Which bank is this, <@{}> ?", t.ben.id)));
    assert!(ben.state().toast.as_ref().is_some_and(|x| format!("{x:?}").contains("Vic mentioned you")));
    // from the inbox to the marker, answer, and settle
    app::push(&mut ben, "New for you: 1");
    ben.run_steps(3);
    app::shot(&mut ben, "382-for-you");
    app::push(&mut ben, "Vic mentioned you, about Bank");
    ben.run_steps(3);
    assert!(ben.state().page().is_none() && ben.state().architecture.comments.open.as_ref() == Some(&th.id));
    assert_eq!(ben.state().shared().unwrap().talk.unseen(), 0);
    type_in(&mut ben, ANSWER, "The one for cards");
    app::push(&mut ben, "Answer");
    until(&mut vic, "the answer", |h| only_thread(h).messages.len() == 2 && h.state().shared().unwrap().talk.unseen() == 1);
    until(&mut ben, "its own answer", |h| only_thread(h).messages.len() == 2);
    app::shot(&mut ben, "383-a-thread");
    // the marker goes along with what it's on
    let at = |h: &app::H| h.state().canvas.to_screen(only_thread(h).anchor.place(&model(h)).unwrap());
    let before = at(&vic);
    let from = app::spot(&ben, "Bank", 0.05, 0.9);
    app::push(&mut ben, "Close");
    app::drag(&mut ben, from, from + vec2(0.0, 90.0));
    until(&mut vic, "the bank moved", |h| at(h).y > before.y + 40.0);
    // Vic moves the marker, which is Vic's own, but can't move the bank
    let tip = at(&vic) + vec2(8.0, -14.0);
    app::drag(&mut vic, tip, tip + vec2(-430.0, 0.0));
    until(&mut ben, "the marker elsewhere", |h| only_thread(h).anchor.object.as_ref() != Some(&bank));
    app::push(&mut ben, "Question by Vic on Shop");
    ben.run_steps(3);
    app::push(&mut ben, "Resolve");
    until(&mut ben, "being settled", |h| only_thread(h).resolved.is_some());
    until(&mut vic, "being settled", |h| only_thread(h).resolved.is_some());
    assert!(vic.query_by_label("Question by Vic on Shop").is_none(), "its marker is gone");
    // it's in the list of what's settled, and can be opened again
    app::push(&mut vic, "Comments");
    vic.run_steps(2);
    app::push(&mut vic, "Resolved (1)");
    vic.run_steps(2);
    let title = vic.get_all_by_label_contains("Which bank is this").next().unwrap().rect().center();
    app::click(&mut vic, title);
    vic.run_steps(2);
    app::shot(&mut vic, "384-comments");
    app::push(&mut vic, "Open it again");
    until(&mut vic, "being open", |h| only_thread(h).resolved.is_none());
    app::push(&mut vic, "Open (1)");
    vic.run_steps(2);
    app::double_click(&mut vic, title);
    vic.run_steps(3);
    assert!(vic.state().page().is_none() && vic.query_by_label("Question by Vic on Shop").is_some());
    // nothing of it is in the landscape, nor in a copy of it
    assert!(!vic.state().session().unwrap().text().contains("Which bank"));
    let ctx = ben.ctx.clone();
    ben.state_mut().copy_shared(&ctx);
    until(&mut ben, "the copy", |h| h.state().shared().is_none() && h.state().session().is_some());
    assert!(!ben.state().session().unwrap().text().contains("Which bank"));
}

/// What couldn't be sent isn't lost, and comes only once.
#[test]
fn an_answer_waits_in_its_box() {
    let t = team("talk-offline");
    let mut ann = at_a_computer(&t.s, "Ann", None);
    open(&mut ann, &t.s, &t.l);
    app::show(&mut ann, "Business");
    until(&mut ann, "what people say", |h| h.state().shared().unwrap().talk.known);
    app::push(&mut ann, "Comment on something");
    ann.run_steps(2);
    let at = app::spot(&ann, "Shop", 0.3, 0.4);
    app::click(&mut ann, at);
    ann.run_steps(2);
    type_in(&mut ann, WRITE, "Hello");
    t.s.wire.cut();
    app::push(&mut ann, "Send");
    until(&mut ann, "that it isn't sent", |h| h.query_by_label_contains("It isn't sent").is_some());
    assert_eq!(ann.state().architecture.comments.new.as_ref().unwrap().2.text, "Hello");
    t.s.wire.mend();
    app::push(&mut ann, "Send");
    until(&mut ann, "the comment", |h| h.state().architecture.comments.new.is_none());
    assert_eq!(only_thread(&ann).messages[0].text, "Hello");
}

/// N04: what isn't right is counted, leads to where it is, and goes down as it's mended. Only for the domain that's looked at.
#[test]
fn a_landscape_gets_better() {
    let t = team("health");
    let c = t.ben.open(&t.l);
    let (business, shop) = (c.id("Business"), c.id("Shop"));
    c.does(vec![patch(Kind::Object, &shop, json!({ "description": "" }))]).ok();
    for (k, s) in [("question", "Is it one shop?"), ("inaccuracy", "It sells more than things"), ("comment", "Nice")] {
        let v = json!({ "id": excalidraw_rs::model::new_id(), "anchor": { "diagram": business, "object": shop, "x": 0.5, "y": 0.5 }, "category": k, "text": s });
        t.ann.send("POST", &format!("/landscapes/{}/threads", t.l), Some(v)).ok();
    }
    let mut ben = at_a_computer(&t.s, "Ben", None);
    open(&mut ben, &t.s, &t.l);
    until(&mut ben, "what people say", |h| h.state().shared().unwrap().talk.threads.len() == 3);
    app::push(&mut ben, "Health check");
    ben.run_steps(3);
    app::shot(&mut ben, "385-health-check");
    let missing = |h: &app::H| {
        let s = h.state().session().unwrap();
        inventory::gaps(s.model(), s.graph(), Kind::Object, None).into_iter().find(|g| g.0 == inventory::Gap::Description).unwrap().1
    };
    let n = missing(&ben);
    for l in ["Open: 3", "Question: 1", "Inaccuracy: 1", "Comment: 1"] {
        assert!(ben.query_by_label(l).is_some(), "{l}");
    }
    // the way to those without a description
    let at = ben.get_all_by_label(&format!("No description: {n}")).next().unwrap().rect().center();
    app::click(&mut ben, at);
    ben.run_steps(3);
    assert!(ben.state().page() == Some(Page::Objects) && ben.state().architecture.objects.filter.description == Some(false));
    assert!(step(&mut ben, "Describe Shop", vec![patch(Kind::Object, &shop, json!({ "description": "Sells things" }))]));
    // and the way to the question
    app::push(&mut ben, "Health check");
    ben.run_steps(3);
    assert!(ben.query_by_label(&format!("No description: {}", n - 1)).is_some());
    app::push(&mut ben, "Is it one shop?");
    ben.run_steps(3);
    app::push(&mut ben, "Resolve");
    until(&mut ben, "being settled", |h| h.state().shared().unwrap().talk.threads.values().filter(|t| t.resolved.is_some()).count() == 1);
    app::push(&mut ben, "Health check");
    ben.run_steps(3);
    assert!(ben.query_by_label("Open: 2").is_some() && ben.query_by_label("Question: 1").is_none());
    // in another domain there's nothing to say about the shop
    let money = model(&ben).domains.values().find(|d| d.name == "Payments").unwrap().id.clone();
    ben.state_mut().domain_of_lists(Some(&money));
    ben.run_steps(3);
    assert!(ben.query_by_label("Open: 0").is_some());
}

/// N02 and N05: on a proposal it's about the proposal, and what it was on may go.
#[test]
fn proposals_are_talked_about_by_themselves() {
    let t = team("talk-proposal");
    let mut ann = at_a_computer(&t.s, "Ann", None);
    open(&mut ann, &t.s, &t.l);
    app::show(&mut ann, "Business");
    until(&mut ann, "what people say", |h| h.state().shared().unwrap().talk.known);
    let draft = ann.state_mut().session_mut().unwrap().new_draft("Own bank", "");
    ann.state_mut().open_draft(&draft);
    until(&mut ann, "being sent", is_quiet);
    app::show(&mut ann, "Business");
    app::push(&mut ann, "Comment on something");
    ann.run_steps(2);
    let at = app::spot(&ann, "Bank", 0.3, 0.4);
    app::click(&mut ann, at);
    ann.run_steps(2);
    type_in(&mut ann, WRITE, "Do we want this?");
    app::push(&mut ann, "Send");
    until(&mut ann, "the comment", |h| h.state().architecture.comments.new.is_none());
    assert_eq!(only_thread(&ann).anchor.draft.as_ref(), Some(&draft));
    // it isn't about how things are now
    ann.state_mut().show_state(Showing::Current);
    ann.run_steps(3);
    assert!(ann.query_by_label("Comment by Ann on Bank").is_none());
    // the bank goes from the proposal. What was said stays, and says that it was about the bank
    ann.state_mut().show_state(Showing::Draft(draft.clone()));
    ann.run_steps(3);
    let bank = support::id(&model(&ann), "Bank");
    assert!(step(&mut ann, "Delete Bank", vec![Command::Delete { kind: Kind::Object, id: bank }]));
    until(&mut ann, "being sent", is_quiet);
    let (id, ctx) = (only_thread(&ann).id, ann.ctx.clone());
    ann.state_mut().show_thread(&ctx, &id);
    ann.run_steps(3);
    assert!(ann.state().page() == Some(Page::Comments) && ann.state().architecture.comments.tab == Tab::Open);
    assert!(ann.query_by_label_contains("What this was on isn't there any more").is_some());
    app::shot(&mut ann, "386-what-it-was-on-is-gone");
}
