//! Releases, reviews, tasks, following and digests in the real app, with the real server and several people.

#[path = "../../tests/support/mod.rs"]
mod app;
mod desk;
mod support;
use app::Queryable;
use desk::{at_a_computer, is_quiet, model, open, team, until};
use egui::accesskit::Role;
use excalidraw_rs::architecture::review::{ProposalState, Verdict};
use excalidraw_rs::architecture::*;
use excalidraw_rs::architecture_ui::Page;
use excalidraw_rs::architecture_ui::comments::Tab;
use excalidraw_rs::architecture_ui::delivery::Tab as Shown;
use serde_json::json;
use support::{Server, User, patch};

const HOUR: i64 = 3_600_000;

fn type_in(h: &mut app::H, label: &str, text: &str) {
    h.get_all_by_label(label).last().unwrap().focus();
    h.run_steps(2);
    app::write(h, text);
}

/// A picture without what's only told for a moment.
fn shot(h: &mut app::H, name: &str) {
    h.state_mut().toast = None;
    h.run_steps(1);
    app::shot(h, name);
}

fn both(h: &mut app::H, name: &str) {
    shot(h, name);
    h.state_mut().prefs.dark = true;
    h.run_steps(3);
    shot(h, &format!("{name}-dark"));
    h.state_mut().prefs.dark = false;
    h.run_steps(2);
}

fn has(h: &app::H, text: &str) -> bool {
    h.query_all_by_label_contains(text).next().is_some()
}

fn beside(h: &app::H) -> &excalidraw_rs::architecture_ui::beside::Beside {
    h.state().there().expect("the server has it")
}

fn ready(h: &mut app::H, s: &Server, l: &str) {
    open(h, s, l);
    until(h, "what's beside it", |h| h.state().there().is_some());
}

/// A place on something of the diagram in front, by its id, as what runs it has the same name.
fn spot(h: &app::H, id: &str, x: f64, y: f64) -> egui::Pos2 {
    let d = h.state().diagram().unwrap();
    let p = d.placements.values().find(|p| p.object == id).unwrap();
    h.state().canvas.to_screen([p.x + p.width * x, p.y + p.height * y])
}

fn state(h: &app::H, d: &str) -> Option<ProposalState> {
    beside(h).standings.get(d).map(|s| s.state)
}

/// Ann with the example that has a past, on a server that has somewhere to send mail to.
fn example(name: &str) -> (Server, [User; 3], Id, Id) {
    let s = Server::with(support::folder(name), |c| c.mail = Some(std::sync::Arc::<excalipanel_service::mail::Mailbox>::default()));
    let [ann, ben, cleo] = ["Ann", "Ben", "Cleo"].map(|n| s.browser_user(n));
    let o = ann.organization("Acme");
    let p = excalidraw_rs::architecture_ui::TEMPLATES.iter().find(|t| t.key == "explore").unwrap().instantiate();
    let l = ann.publish(&o, &p);
    s.join(&o, &ben, "editor", "edit");
    s.join(&o, &cleo, "viewer", "view");
    (s, [ann, ben, cleo], o, l)
}

/// A04: somebody writes one down, another sees it at once, a pipeline tells of one, and whoever only looks can't.
#[test]
fn a_release_is_seen_by_all() {
    let (s, [ann, ..], o, l) = example("app-releases");
    let (mut a, mut c) = (at_a_computer(&s, "Ann", None), at_a_computer(&s, "Cleo", None));
    for h in [&mut a, &mut c] {
        ready(h, &s, &l);
        h.state_mut().turn_to(Page::Releases);
        h.run_steps(2);
        until(h, "the releases", |h| has(h, "in all") || has(h, "There are no releases yet"));
    }
    assert!(c.query_by_label("New release…").is_none() && a.query_by_label("New release…").is_some());
    app::push(&mut a, "New release…");
    a.run_steps(15);
    app::retype(&mut a, "Version", "9.0.0");
    let r = a.get_by_role_and_label(Role::ComboBox, "Add a system, an app or a store").rect();
    app::click(&mut a, r.center());
    app::write(&mut a, "Order service");
    app::press(&mut a, egui::Key::Enter);
    app::push(&mut a, "Save");
    until(&mut a, "the dialog to close", |h| h.state().dialog.is_none());
    for h in [&mut a, &mut c] {
        until(h, "the new one", |h| has(h, "9.0.0 Order service"));
    }
    // a pipeline has a key that can do nothing else
    let k = ann.program(&o, "Pipeline", "report", &[&l]);
    k.send("POST", &format!("/landscapes/{l}/releases"), Some(json!({ "version": "9.1.0", "objects": ["Order service"], "environment": "Live" }))).ok();
    for h in [&mut a, &mut c] {
        until(h, "what the pipeline told", |h| has(h, "9.1.0 Order service"));
    }
    // one click takes it back
    assert!(!beside(&a).rules.only_proposals);
    let row = a.get_by_label_contains("9.1.0 Order service").rect().center();
    app::click(&mut a, row);
    app::push(&mut a, "Taken back");
    until(&mut c, "that it was taken back", |h| has(h, "9.1.0 Order service, Live: Taken back"));
    assert_eq!(a.state().toast, None);
    // whose fault it is stays with whoever told of it
    app::push(&mut c, "What's live where");
    c.run_steps(3);
    assert!(has(&c, "Order service, Live: 9.0.0"));
    c.state_mut().architecture.delivery.tab = Shown::Numbers;
    c.run_steps(3);
    assert!(has(&c, "How often"));
    // where GitHub tells of them, with a secret that's shown once
    app::push(&mut a, "From GitHub or GitLab…");
    until(&mut a, "that there's none", |h| has(h, "There's none yet"));
    app::push(&mut a, "New address…");
    a.run_steps(15);
    app::retype(&mut a, "Name", "The shop's repository");
    let r = a.get_by_role_and_label(Role::ComboBox, "Add a system, an app or a store").rect();
    app::click(&mut a, r.center());
    app::write(&mut a, "Storefront");
    app::press(&mut a, egui::Key::Enter);
    shot(&mut a, "768-an-address-for-github");
    app::push(&mut a, "Save");
    until(&mut a, "the secret", |h| has(h, "The secret isn't shown again"));
    app::push(&mut a, "I've put it in");
    until(&mut a, "it in the list", |h| has(h, "Storefront to Live"));
    app::push(&mut a, "Delete The shop's repository");
    app::push(&mut a, "Delete");
    until(&mut a, "that it's gone", |h| has(h, "There's none yet"));
}

/// A09: a proposal that nobody else sees, a review of it, and that it's asked for anew once it's changed.
#[test]
fn a_proposal_is_reviewed() {
    let t = team("app-reviews");
    let (mut a, mut b) = (at_a_computer(&t.s, "Ann", None), at_a_computer(&t.s, "Ben", None));
    for h in [&mut a, &mut b] {
        ready(h, &t.s, &t.l);
        h.state_mut().turn_to(Page::Drafts);
        h.run_steps(3);
    }
    // Ann has it be so that somebody else has to approve
    app::push(&mut a, "Change…");
    app::push(&mut a, "Only by proposals");
    let r = a.get_by_role_and_label(Role::ComboBox, "How many others have to approve one").rect();
    app::click(&mut a, r.center());
    app::push(&mut a, "1");
    shot(&mut a, "769-how-it-is-changed");
    app::push(&mut a, "Save");
    until(&mut b, "that it's only changed by proposals", |h| h.state().only_proposals());
    until(&mut a, "the same at Ann's", |h| h.state().only_proposals() && h.state().dialog.is_none());
    // Ben can't change how it is now, and is told so before he tries
    b.state_mut().turn_to(Page::Diagram);
    app::show(&mut b, "Business");
    b.run_steps(4);
    assert!(b.state().view && has(&b, "Only changed by proposals"));
    both(&mut b, "770-only-by-proposals");
    app::push(&mut b, "New proposal…");
    b.run_steps(4);
    app::retype(&mut b, "Name", "Another bank");
    app::push(&mut b, "Only I see it for now");
    shot(&mut b, "771-a-proposal-of-ones-own");
    app::push(&mut b, "Start");
    until(&mut b, "the proposal", |h| h.state().session().unwrap().project().drafts.len() == 1 && is_quiet(h));
    let d = b.state().session().unwrap().project().drafts[0].id.clone();
    let bank = support::id(&model(&b), "Bank");
    assert!(b.state_mut().carry_out("Rename the bank", vec![patch(Kind::Object, &bank, json!({ "name": "Card company" }))]));
    until(&mut b, "that it's there", is_quiet);
    b.state_mut().turn_to(Page::Drafts);
    b.state_mut().architecture.drafts.chosen = Some(d.clone());
    until(&mut b, "how it stands", |h| state(h, &d).is_some());
    assert!(has(&b, "Only you see it"));
    // Ann doesn't know of it until it's ready
    a.run_steps(20);
    assert!(a.state().session().unwrap().project().drafts.is_empty() && state(&a, &d).is_none());
    app::push(&mut b, "Ready for review");
    until(&mut a, "the proposal, once it's ready", |h| h.state().session().unwrap().project().drafts.len() == 1 && state(h, &d) == Some(ProposalState::Ready));
    // it can't be merged, and says why
    until(&mut b, "why it can't be merged yet", |h| has(h, "It can't be merged yet"));
    // nobody approves their own
    b.state_mut().architecture.drafts.chosen = Some(d.clone());
    b.run_steps(3);
    until(&mut b, "whom to ask", |h| h.query_by_role_and_label(Role::ComboBox, "Ask somebody").is_some());
    let ask = b.get_by_role_and_label(Role::ComboBox, "Ask somebody").rect();
    app::click(&mut b, ask.center());
    app::write(&mut b, "Ann");
    app::press(&mut b, egui::Key::Enter);
    until(&mut a, "that Ann is asked", |h| beside(h).standings[&d].asked.len() == 1);
    until(&mut a, "that it's told", |h| h.state().shared().unwrap().talk.inbox.iter().any(|n| n.kind == "review-asked"));
    // Ann asks for something else first
    a.state_mut().turn_to(Page::Overview);
    a.run_steps(3);
    app::push(&mut a, "A proposal waits for your review");
    a.state_mut().architecture.drafts.chosen = Some(d.clone());
    a.run_steps(4);
    app::push(&mut a, "Ask for changes");
    type_in(&mut a, "Your review", "Which one? Say so in its description.");
    // what's written stays while something else is looked at
    a.state_mut().turn_to(Page::Objects);
    a.run_steps(3);
    a.state_mut().turn_to(Page::Drafts);
    a.run_steps(3);
    assert!(a.state().architecture.reviewing.text(&d).is_some_and(|t| t.starts_with("Which one?")));
    shot(&mut a, "772-a-review");
    app::push(&mut a, "Send");
    until(&mut b, "that changes are asked for", |h| state(h, &d) == Some(ProposalState::ChangesAsked));
    // what she says about something in it is there where that's changed
    let there = model(&b).diagrams.values().find(|d| d.name == "Business").unwrap().id.clone();
    let about = json!({ "id": "at-the-bank", "text": "Its logo changes too", "anchor": { "draft": d, "diagram": there, "object": bank, "x": 0.5, "y": 0.5 } });
    t.ann.send("POST", &format!("/landscapes/{}/threads", t.l), Some(about)).ok();
    until(&mut b, "the comment at the change", |h| has(h, "Ann: Its logo changes too"));
    both(&mut b, "773-changes-asked-for");
    b.state_mut().open_draft(&d);
    b.run_steps(3);
    assert!(b.state_mut().carry_out("Say which", vec![patch(Kind::Object, &bank, json!({ "description": "Any that takes cards." }))]));
    until(&mut b, "that it's sent", is_quiet);
    // Ann sees that it was changed, and that what was asked for isn't the last word any more
    until(&mut a, "that it's ready anew", |h| h.state().session().unwrap().project().drafts[0].model.objects[&bank].description.starts_with("Any") && beside(h).standings[&d].reviews.iter().all(|r| !r.counts) && state(h, &d) == Some(ProposalState::Ready));
    a.run_steps(6);
    app::push(&mut a, "Approve");
    a.run_steps(3);
    app::push(&mut a, "Send");
    until(&mut b, "being approved", |h| state(h, &d) == Some(ProposalState::Approved));
    assert_eq!(beside(&b).standings[&d].reviews.iter().filter(|r| r.counts && r.verdict == Verdict::Approve).count(), 1);
    // and is merged, although nobody can change it directly
    b.state_mut().turn_to(Page::Drafts);
    b.state_mut().architecture.drafts.chosen = Some(d.clone());
    b.run_steps(4);
    shot(&mut b, "774-approved");
    app::push(&mut b, "Merge…");
    b.run_steps(3);
    app::push(&mut b, "Merge");
    until(&mut a, "what was merged", |h| h.state().session().unwrap().current().objects[&bank].name == "Card company");
    until(&mut b, "being merged", |h| state(h, &d) == Some(ProposalState::Merged) && is_quiet(h));
    // an admin says why, and can change it then. The log has it
    a.state_mut().turn_to(Page::Diagram);
    app::show(&mut a, "Business");
    a.run_steps(3);
    assert!(a.state().view);
    app::push(&mut a, "Change it anyway…");
    a.run_steps(4);
    app::retype(&mut a, "Why it has to be", "A name that must not be there");
    shot(&mut a, "775-around-the-rules");
    app::push(&mut a, "Go on");
    a.run_steps(3);
    assert!(!a.state().view, "it can be changed now");
    assert!(a.state_mut().carry_out("Rename", vec![patch(Kind::Object, &bank, json!({ "name": "Bank" }))]));
    until(&mut a, "that it's there", is_quiet);
    until(&mut b, "what Ann changed", |h| h.state().session().unwrap().current().objects[&bank].name == "Bank");
    app::push(&mut a, "That's all");
    a.run_steps(3);
    assert!(a.state().view);
    let log = t.ann.get(&format!("/organizations/{}/audit?action=landscape.changed-around-rules", t.o)).ok();
    assert_eq!(log["entries"][0]["details"]["reason"], "A name that must not be there", "{log}");
}

/// Whoever doesn't know yet that it's only changed by proposals is told why it isn't done, once, and keeps what it was. It's the same for an app that's older than
/// that, which hears of it in no other way.
#[test]
fn what_is_refused_is_put_aside() {
    let t = team("app-refused");
    let mut b = at_a_computer(&t.s, "Ben", None);
    ready(&mut b, &t.s, &t.l);
    let bank = support::id(&model(&b), "Bank");
    // at the same moment, before the app hears of it
    t.ann.send("PUT", &format!("/landscapes/{}/rules", t.l), Some(json!({ "onlyProposals": true, "approvals": 0, "owners": false }))).ok();
    assert!(b.state_mut().carry_out("Rename Bank", vec![patch(Kind::Object, &bank, json!({ "name": "My bank" }))]));
    until(&mut b, "that it's put aside", |h| h.state().session().unwrap().mirror().unwrap().aside.len() == 1);
    let m = b.state().session().unwrap().mirror().unwrap();
    assert!(m.waiting() == 0 && m.aside[0].why.contains("only changed by proposals") && m.aside[0].mine.objects[&bank].name == "My bank");
    assert_eq!(model(&b).objects[&bank].name, "Bank", "it's as the server has it");
    until(&mut b, "that it's only looked at", |h| h.state().only_proposals() && is_quiet(h));
    b.run_steps(30);
    assert_eq!(b.state().session().unwrap().mirror().unwrap().aside.len(), 1);
}

/// A10: a comment becomes a task for somebody, who finds it and does it. What's followed is told.
#[test]
fn tasks_and_what_is_followed() {
    let (s, [_, ben, _], _, l) = example("app-tasks");
    let (mut a, mut b) = (at_a_computer(&s, "Ann", None), at_a_computer(&s, "Ben", None));
    for h in [&mut a, &mut b] {
        ready(h, &s, &l);
        until(h, "what people say", |h| h.state().shared().unwrap().talk.known);
    }
    app::show(&mut a, "Inside the store");
    let store = model(&a).objects.values().find(|o| o.name == "Order service" && o.kind == ObjectKind::App).unwrap().id.clone();
    app::push(&mut a, "Comment on something");
    a.run_steps(2);
    let p = spot(&a, &store, 0.3, 0.4);
    app::click(&mut a, p);
    a.run_steps(3);
    type_in(&mut a, "Write a comment. @ mentions somebody", "Say here how long goods are held");
    app::push(&mut a, "Send");
    until(&mut a, "the comment", |h| h.state().shared().unwrap().talk.threads.len() == 1);
    a.run_steps(3);
    let id = a.state().shared().unwrap().talk.threads.keys().next().unwrap().clone();
    let ctx = a.ctx.clone();
    a.state_mut().show_thread(&ctx, &id);
    a.run_steps(4);
    let more = a.get_by_label("More about this comment").rect().center();
    app::click(&mut a, more);
    app::push(&mut a, "Make it a task");
    let task = |h: &app::H| h.state().shared().unwrap().talk.threads[&id].task.clone();
    until(&mut a, "that it's one", |h| task(h).is_some());
    let r = a.get_by_role_and_label(Role::ComboBox, "Whose task it is").rect();
    app::click(&mut a, r.center());
    app::write(&mut a, "Ben");
    app::press(&mut a, egui::Key::Enter);
    until(&mut a, "that it's Ben's", |h| task(h).unwrap().to.as_deref() == Some(&*ben.id));
    // a day that can't be stays there to be mended, and isn't sent
    app::retype(&mut a, "Until when, as in 2027-01-31", "soon");
    app::press(&mut a, egui::Key::Tab);
    a.run_steps(5);
    assert_eq!(task(&a).unwrap().day, None);
    app::retype(&mut a, "Until when, as in 2027-01-31", "2027-06-30");
    app::press(&mut a, egui::Key::Tab);
    until(&mut a, "the day", |h| task(h).unwrap().day.as_deref() == Some("2027-06-30"));
    shot(&mut a, "776-a-task");
    // Ben is told, and does it
    until(&mut b, "that Ben has a task", |h| h.state().shared().unwrap().talk.inbox.iter().any(|n| n.kind == "task-given"));
    b.state_mut().turn_to(Page::Comments);
    b.state_mut().architecture.comments.tab = Tab::Tasks;
    b.run_steps(4);
    let row = b.get_all_by_label_contains("Say here how long").next().unwrap().rect().center();
    app::click(&mut b, row);
    b.run_steps(3);
    both(&mut b, "777-tasks");
    app::push(&mut b, "Resolve");
    until(&mut a, "that it's done", |h| h.state().shared().unwrap().talk.threads[&id].resolved.is_some());
    until(&mut b, "that it's off the list", |h| !has(h, "Say here how long"));

    // Ben follows the order service, and Ann changes it: what it's about, and only where it is, which is nothing
    b.state_mut().turn_to(Page::Diagram);
    app::show(&mut b, "Inside the store");
    let p = spot(&b, &store, 0.5, 0.9);
    app::click(&mut b, p);
    b.run_steps(3);
    app::push(&mut b, "Follow");
    until(&mut b, "that it's followed", |h| ben.get(&format!("/landscapes/{l}/follows")).ok().as_array().is_some_and(|x| x.len() == 1) && h.query_by_label("Following").is_some());
    // the clock of the server stands still until it's told otherwise
    s.pass(1000);
    a.state_mut().architecture.comments.open = None;
    assert!(a.state_mut().carry_out("Say more", vec![patch(Kind::Object, &store, json!({ "caption": "Takes orders, and has them paid" }))]));
    until(&mut a, "that it's there", is_quiet);
    s.pass(2 * 60_000);
    s.s.tell_followers().unwrap();
    until(&mut b, "that it's told", |h| h.state().shared().unwrap().talk.inbox.iter().any(|n| n.kind == "item-changed" && n.about.contains("Order service")));
    b.state_mut().turn_to(Page::Comments);
    b.state_mut().architecture.comments.tab = Tab::Inbox;
    b.run_steps(4);
    both(&mut b, "778-for-you");
    let row = b.get_all_by_label_contains("changed Order service").next().unwrap().rect().center();
    app::click(&mut b, row);
    b.run_steps(4);
    assert!(b.state().page().is_none(), "it leads there");
    until(&mut b, "that it was seen", |h| h.state().shared().unwrap().talk.unseen() == 0);
}

/// A10: a digest is looked at before it's sent.
#[test]
fn a_digest_is_set_up() {
    let (s, _, _, l) = example("app-digests");
    let mut a = at_a_computer(&s, "Ann", None);
    ready(&mut a, &s, &l);
    let store = model(&a).objects.values().find(|o| o.name == "Order service" && o.kind == ObjectKind::App).unwrap().id.clone();
    assert!(a.state_mut().carry_out("Say more", vec![patch(Kind::Object, &store, json!({ "caption": "Has orders paid" }))]));
    until(&mut a, "that it's there", is_quiet);
    a.state_mut().ask_digest(None);
    until(&mut a, "what there is", |h| has(h, "How often"));
    app::push(&mut a, "All of the organization, and not only what you follow or your teams own");
    s.pass(HOUR);
    app::push(&mut a, "Show how it would look");
    until(&mut a, "how it would look", |h| has(h, "Order service") || has(h, "nothing to tell"));
    a.run_steps(20);
    shot(&mut a, "779-a-digest");
    app::push(&mut a, "Send it from now on");
    until(&mut a, "that it's kept", |h| has(h, "The next one is due"));
    app::push(&mut a, "End it");
    until(&mut a, "that it's over", |h| !has(h, "The next one is due") && has(h, "Send it from now on"));
}

/// What came of a review is known although somebody turned to another page before the server answered. What they wrote since stays.
#[test]
fn a_review_is_sent_from_elsewhere() {
    let t = team("app-review-elsewhere");
    let mut a = at_a_computer(&t.s, "Ann", None);
    t.ben.open(&t.l).ask(shared::Deed::NewDraft { id: Some("d".into()), name: "Another bank".into(), description: String::new() }).ok();
    ready(&mut a, &t.s, &t.l);
    a.state_mut().turn_to(Page::Drafts);
    a.state_mut().architecture.drafts.chosen = Some("d".into());
    until(&mut a, "how it stands", |h| has(h, "Your review"));
    type_in(&mut a, "Your review", "Which one?");
    app::push(&mut a, "Send");
    // the page about releases waits for answers as well
    a.state_mut().turn_to(Page::Releases);
    until(&mut a, "what she said", |h| beside(h).standings["d"].reviews.len() == 1);
    a.run_steps(3);
    a.state_mut().turn_to(Page::Drafts);
    a.run_steps(3);
    assert_eq!(a.state().architecture.reviewing.text("d"), None);
    type_in(&mut a, "Your review", "And when?");
    app::push(&mut a, "Send");
    until(&mut a, "what else she said", |h| beside(h).standings["d"].reviews.len() == 2);
}
