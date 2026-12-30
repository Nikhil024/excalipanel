//! Versions, going back, proposals, merging and decisions, in the real app.

mod support;
use excalidraw_rs::architecture::merge::Choices;
use excalidraw_rs::architecture::search::{Target, search};
use excalidraw_rs::architecture::{DecisionStatus, DraftStatus, Scope, Showing};
use egui_kittest::kittest::NodeT;
use excalidraw_rs::architecture_ui::{Format, Giving};
use excalidraw_rs::embed;
use support::*;

fn example() -> H {
    let mut h = start_in(None, None);
    h.state_mut().prefs.author = "Ann".into();
    h.state_mut().open_example();
    h.set_size(vec2(1500.0, 900.0));
    h.run_steps(4);
    h
}

fn s(h: &H) -> &Session {
    h.state().session().unwrap()
}

fn patch(kind: Kind, id: &str, v: serde_json::Value) -> Command {
    Command::Patch { kind, id: id.into(), fields: v.as_object().unwrap().clone() }
}

fn rename(h: &mut H, from: &str, to: &str) {
    let id = object(h, from).id.clone();
    h.state_mut().rename_record(Kind::Object, &id, to);
    h.run_steps(2);
}

/// Types into a field of a window.
fn fill_in(h: &mut H, label: &str, text: &str) {
    let field = h.query_all_by_label(label).find(|n| matches!(n.accesskit_node().role(), egui::accesskit::Role::TextInput | egui::accesskit::Role::MultilineTextInput)).unwrap();
    field.click();
    h.run_steps(2);
    write(h, text);
    h.run_steps(2);
}

fn page(h: &mut H, p: Page) {
    h.state_mut().turn_to(p);
    h.run_steps(3);
}

/// V01, V02: every change is in the history, a version shows how things were, and nothing can be done to it.
#[test]
fn versions_can_only_be_looked_at() {
    let mut h = example();
    page(&mut h, Page::History);
    assert!(h.query_by_label("Nothing happened yet").is_some());
    push(&mut h, "Keep a version…");
    fill_in(&mut h, "Name", "Before the summer");
    fill_in(&mut h, "Notes", "What we showed to the board");
    shot(&mut h, "150-keep-a-version");
    push(&mut h, "Keep it");
    let v = s(&h).project().versions[0].id.clone();
    let was = s(&h).version(&v).unwrap().model.clone();
    rename(&mut h, "Shop", "Web store");
    show(&mut h, "Business");
    let from = spot(&h, "Bank", 0.5, 0.9);
    drag(&mut h, from, from + vec2(0.0, 180.0));
    let tag = model(&h).tags.values().find(|t| t.name == "Critical").unwrap().id.clone();
    assert!(h.state_mut().carry_out("Delete tag", vec![Command::Delete { kind: Kind::Tag, id: tag }]));
    page(&mut h, Page::History);
    shot(&mut h, "151-history");
    push(&mut h, "Version “Before the summer”");
    h.run_steps(3);
    assert!(h.query_by_label("Changed: Web store, Object").is_some());
    shot(&mut h, "152-a-version");
    push(&mut h, "Look at it");
    h.run_steps(4);
    assert!(painted_name(&h, "Shop") && !painted_name(&h, "Web store"));
    assert!(h.state().view, "it's only for looking");
    push(&mut h, "Mark what differs");
    h.run_steps(2);
    shot(&mut h, "153-looking-at-a-version");
    // neither with the keyboard nor by a command
    let bank = placed(&h, "Business", "Bank").unwrap().id;
    h.state_mut().ed.selected = [bank].into();
    press(&mut h, Key::Delete);
    h.state_mut().toggle_view();
    h.run_steps(2);
    let shop = object(&h, "Shop").id.clone();
    assert!(h.state().view && !h.state_mut().carry_out("Rename", vec![patch(Kind::Object, &shop, serde_json::json!({ "name": "X" }))]));
    assert!(*s(&h).version(&v).unwrap().model == *was);
    // a second tab goes along, and both come back
    push(&mut h, "Back to now");
    h.run_steps(3);
    assert!(painted_name(&h, "Web store") && !h.state().view);
    let support = diagram(&h, "Support").id.clone();
    h.state_mut().show_diagram_in_tab(&support);
    h.run_steps(3);
    assert!(painted_name(&h, "Web store"));
    h.state_mut().show_state(Showing::Version(v.clone()));
    let other = h.state().front_tab() - 1;
    h.state_mut().show_tab(other);
    h.run_steps(3);
    assert!(painted_name(&h, "Shop") && h.state().view);
    h.state_mut().show_state(Showing::Current);
    h.run_steps(3);
    assert!(painted_name(&h, "Web store") && !h.state().view);
    // what was done to one thing, from its side
    select(&mut h, "Web store");
    h.set_size(vec2(1500.0, 1500.0));
    h.run_steps(2);
    push(&mut h, "History (2)");
    h.run_steps(3);
    assert!(h.query_by_label_contains("Only Web store").is_some() && h.query_by_label("Rename Shop").is_some());
    push(&mut h, "Rename Shop");
    h.run_steps(2);
    assert!(h.query_by_label("Shop is now Web store").is_some());
    shot(&mut h, "154-history-of-an-object");
}

/// V03: what would change is shown first, a reason is asked for, and the way back is kept. Also after a restart.
#[test]
fn it_goes_back_with_a_reason() {
    let dir = folder("revert");
    let file = dir.join("p.excalipanel");
    let mut h = example();
    let v = h.state_mut().session_mut().unwrap().keep_version("Good", "");
    rename(&mut h, "Shop", "Broken");
    let mail = object(&h, "Mail service").id.clone();
    assert!(h.state_mut().carry_out("Delete", vec![Command::Delete { kind: Kind::Object, id: mail }]));
    let broken = model(&h);
    let ctx = h.ctx.clone();
    assert!(h.state_mut().save_path(&ctx, &file));
    let saved = std::fs::read_to_string(&file).unwrap();
    h.state_mut().ask_revert(&v);
    h.run_steps(3);
    shot(&mut h, "155-going-back");
    assert!(h.query_by_label("New: Mail service, Object").is_some());
    h.get_by_label("Go back").click();
    h.run_steps(2);
    assert!(painted_name(&h, "Broken"), "not without a reason");
    fill_in(&mut h, "Why", "Customers were lost");
    push(&mut h, "Go back");
    h.run_steps(3);
    assert!(painted_name(&h, "Shop") && painted_name(&h, "Mail service") && !painted_name(&h, "Broken"));
    // if the app ends now, the file is as it was, and nothing is half done
    assert_eq!(std::fs::read_to_string(&file).unwrap(), saved);
    assert!(h.state_mut().save_path(&ctx, &file));
    let mut again = start_in(None, Some(file));
    again.run_steps(3);
    let head = s(&again).project().versions[1].clone();
    assert!(head.name == "Before going back to Good" && excalidraw_rs::architecture::history::differences(&head.model, &broken).is_empty());
    assert!(again.state_mut().session_mut().unwrap().revert(&head.id, "It was right after all").is_ok());
    again.run_steps(3);
    assert!(object(&again, "Broken").name == "Broken");
}

/// V04 and V05: the schedule is on the page with when it's next, and a part can be compared, but not brought back.
#[test]
fn versions_by_themselves_and_of_a_part() {
    let mut h = example();
    page(&mut h, Page::History);
    push(&mut h, "Keep one once a week");
    h.run_steps(2);
    assert!(h.query_by_label_contains("Next: 20").is_some() && h.query_by_label("Last: never").is_some());
    shot(&mut h, "156-once-a-week");
    // the time has come: it was last done long ago
    let mut plan = s(&h).schedule();
    plan.last = Some("2020-01-03".into());
    h.state_mut().session_mut().unwrap().set_schedule(plan);
    h.state_mut().architecture_look_again();
    h.run_steps(3);
    assert_eq!(s(&h).project().versions.len(), 1);
    h.state_mut().architecture_look_again();
    h.run_steps(3);
    assert_eq!(s(&h).project().versions.len(), 1, "only once");
    let v = s(&h).project().versions[0].clone();
    assert!(v.name.starts_with("Weekly, 20") && v.author.is_empty());
    rename(&mut h, "Orders API", "Order service");
    rename(&mut h, "Bank", "Big bank");
    page(&mut h, Page::History);
    push(&mut h, &format!("Version “{}”", v.name));
    push(&mut h, "For what");
    write(&mut h, "Commerce / Shop");
    h.run_steps(2);
    push(&mut h, "Commerce / Shop");
    h.run_steps(3);
    assert!(h.query_by_label("In it (1)").is_some() && h.query_by_label("Changed: Big bank, Object").is_none());
    assert!(h.query_by_label_contains("You can go back with the whole landscape, but not with a part of it").is_some());
    shot(&mut h, "157-only-a-part");
}

/// V06, V07: a proposal goes over several diagrams, is told in one list, and how things are stays.
#[test]
fn a_proposal_is_drawn_up() {
    let mut h = example();
    show(&mut h, "Business");
    let was = model(&h);
    h.state_mut().ask_new_draft();
    h.run_steps(2);
    fill_in(&mut h, "Name", "Own payments");
    fill_in(&mut h, "Description", "Pay without the bank");
    shot(&mut h, "158-new-proposal");
    push(&mut h, "Start");
    h.run_steps(3);
    add(&mut h, "System", "Own ledger", (700.0, 640.0));
    connect(&mut h, "Shop", "Own ledger", "Pays with");
    press(&mut h, Key::Escape);
    rename(&mut h, "Bank", "Card network");
    show(&mut h, "Support");
    let from = spot(&h, "Card network", 0.5, 0.9);
    drag(&mut h, from, from + vec2(-60.0, 40.0));
    let flow = model(&h).flows.values().find(|f| f.name == "Pay").unwrap().clone();
    let mut steps = serde_json::to_value(&flow.steps).unwrap();
    steps[0]["title"] = serde_json::json!("Buys with a card");
    assert!(h.state_mut().carry_out("Edit step", vec![patch(Kind::Flow, &flow.id, serde_json::json!({ "steps": steps }))]));
    show(&mut h, "Business");
    push(&mut h, "Mark what differs");
    h.run_steps(3);
    assert_eq!(object(&h, "Own ledger").status, Status::Future);
    shot(&mut h, "159-a-proposal");
    push(&mut h, "Before");
    h.run_steps(3);
    assert!(painted_name(&h, "Bank") && !painted_name(&h, "Own ledger") && h.state().view);
    shot(&mut h, "160-before-it");
    push(&mut h, "Proposed");
    h.run_steps(2);
    // the type and the place of what's there are fixed
    let shop = object(&h, "Shop").id.clone();
    assert!(!h.state_mut().carry_out("Convert", vec![patch(Kind::Object, &shop, serde_json::json!({ "kind": "actor" }))]));
    assert!(s(&h).current().clone() == was, "how it is stays");
    let hits = search(s(&h).project(), s(&h).current(), &Graph::new(s(&h).current()), "business", None);
    assert!(hits.iter().any(|x| matches!(x.target, Target::Draft { .. })));
    push(&mut h, "Changes");
    h.run_steps(3);
    shot(&mut h, "161-what-it-changes");
    for l in ["New: Own ledger, Object", "New: Pays with, Connection", "Changed: Card network, Object", "Changed: Support, Diagram", "Changed: Pay, Flow"] {
        assert!(h.query_by_label(l).is_some(), "{l}");
    }
    // each leads to where it is in the proposal
    push(&mut h, "Changed: Support, Diagram");
    h.run_steps(3);
    assert_eq!((h.state().diagram().unwrap().name.as_str(), h.state().selected_object().unwrap().name.as_str()), ("Support", "Card network"));
    page(&mut h, Page::Drafts);
    push(&mut h, "Changed: Pay, Flow");
    h.run_steps(3);
    assert!(h.state().architecture.flows.editing.as_ref() == Some(&flow.id) && h.state().architecture.flows.chosen.is_some());
    assert!(matches!(s(&h).showing(), Showing::Draft(_)));
}

/// V08: archived ones are apart and can still be read. Deleting one leaves the diagrams.
#[test]
fn proposals_are_put_aside() {
    let mut h = example();
    let id = h.state_mut().session_mut().unwrap().new_draft("Old idea", "");
    h.state_mut().open_draft(&id);
    rename(&mut h, "Shop", "Idea");
    h.state_mut().show_draft_page(&id);
    h.run_steps(3);
    push(&mut h, "Archive");
    h.run_steps(3);
    assert!(h.query_by_label("Take up again").is_some() && h.query_by_label("Merge…").is_none());
    let hits = search(s(&h).project(), s(&h).current(), &Graph::new(s(&h).current()), "business", None);
    assert!(!hits.iter().any(|x| matches!(x.target, Target::Draft { .. })));
    push(&mut h, "Open");
    h.run_steps(3);
    assert!(painted_name(&h, "Idea") && h.state().view);
    h.state_mut().show_draft_page(&id);
    h.run_steps(2);
    push(&mut h, "More");
    push(&mut h, "Delete proposal…");
    h.run_steps(2);
    push(&mut h, "Delete");
    h.run_steps(3);
    assert!(s(&h).project().drafts.is_empty() && *s(&h).showing() == Showing::Current && model(&h).diagrams.len() == 4);
    assert!(object(&h, "Shop").name == "Shop");
}

/// What's typed in a decision is one step once it's left, and the spaces in it stay, however slowly it's typed.
#[test]
fn decisions_are_typed_letter_by_letter() {
    let mut h = example();
    page(&mut h, Page::Decisions);
    push(&mut h, "New decision");
    h.run_steps(3);
    let before = s(&h).project().revision;
    fill_in(&mut h, "Title", "");
    for c in "Use a queue".chars() {
        write(&mut h, &c.to_string());
        h.run_steps(2);
    }
    assert_eq!(s(&h).project().revision, before, "nobody else sees half of a word");
    press(&mut h, Key::Tab);
    h.run_steps(2);
    let d = model(&h).decisions.values().next().unwrap().clone();
    assert!(d.title.ends_with("Use a queue"), "{}", d.title);
    assert_eq!(s(&h).project().revision, before + 1);
}

/// V09, V10: both sides are shown, nothing is decided for the user, and if it can't be saved, nothing happened.
#[test]
fn a_proposal_is_merged() {
    let dir = folder("merge");
    let file = dir.join("p.excalipanel");
    let mut h = example();
    let ctx = h.ctx.clone();
    assert!(h.state_mut().save_path(&ctx, &file));
    let id = h.state_mut().session_mut().unwrap().new_draft("New names", "");
    h.state_mut().open_draft(&id);
    let (shop, web) = (object(&h, "Shop").id.clone(), object(&h, "Web shop").id.clone());
    rename(&mut h, "Shop", "Store");
    assert!(h.state_mut().carry_out("Describe", vec![patch(Kind::Object, &web, serde_json::json!({ "caption": "The new page" }))]));
    h.state_mut().show_state(Showing::Current);
    rename(&mut h, "Shop", "Market");
    rename(&mut h, "Bank", "Big bank");
    assert!(h.state_mut().carry_out("Delete", vec![Command::Delete { kind: Kind::Object, id: web.clone() }]));
    h.state_mut().ask_merge(&id);
    h.run_steps(3);
    shot(&mut h, "162-merging");
    assert!(h.query_by_label("Still to decide: 2").is_some());
    push(&mut h, "Store: Proposed: Store");
    push(&mut h, "Web shop: Now: it was deleted, and stays so");
    h.run_steps(2);
    shot(&mut h, "163-decided");
    // meanwhile something else changes it
    let bank = object(&h, "Big bank").id.clone();
    h.state_mut().session_mut().unwrap().run("Rename", None, vec![patch(Kind::Object, &bank, serde_json::json!({ "caption": "Changed meanwhile" }))]).unwrap();
    h.get_by_label("Merge").click();
    h.run_steps(2);
    assert!(h.query_by_label("Something was changed since you opened this.").is_some());
    push(&mut h, "Look again");
    h.run_steps(2);
    assert!(s(&h).project().versions.is_empty() && s(&h).draft(&id).unwrap().status == DraftStatus::InProgress);
    // the file can't be written: there's a folder in its place
    let before = model(&h);
    std::fs::remove_file(&file).unwrap();
    std::fs::create_dir(&file).unwrap();
    push(&mut h, "Merge");
    h.run_steps(2);
    assert!(h.query_by_label_contains("It couldn't be saved, so nothing was merged").is_some());
    assert!(model(&h) == before && s(&h).project().versions.is_empty() && s(&h).draft(&id).unwrap().status == DraftStatus::InProgress);
    std::fs::remove_dir(&file).unwrap();
    push(&mut h, "Merge");
    h.run_steps(3);
    assert!(h.state().dialog.is_none());
    let m = model(&h);
    assert_eq!((m.objects[&shop].name.as_str(), m.objects[&bank].name.as_str(), m.objects.contains_key(&web)), ("Store", "Big bank", false));
    let saved = Session::read(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!((saved.project().versions.len(), saved.draft(&id).unwrap().status), (1, DraftStatus::Merged));
    // once more does nothing
    let r = (s(&h).project().revision, s(&h).draft(&id).unwrap().revision);
    assert!(h.state_mut().merge_and_save(&id, &Choices::new(), r).is_err() && s(&h).project().versions.len() == 1);
    page(&mut h, Page::Drafts);
    shot(&mut h, "164-merged");
    assert!(h.query_by_label("Merged").is_some());
}

/// R01, R02: decisions are written, linked and decided, and stay from then on. What they lead to is there or said to be gone.
#[test]
fn decisions_are_written_and_kept() {
    let mut h = example();
    let draft = h.state_mut().session_mut().unwrap().new_draft("Use a queue", "");
    page(&mut h, Page::Decisions);
    push(&mut h, "New decision");
    h.run_steps(3);
    retype(&mut h, "Title", "Orders go through a queue");
    retype(&mut h, "Summary", "So that a slow bank doesn't stop the shop");
    retype(&mut h, "Context", "Payments took **8 seconds** at Christmas.");
    retype(&mut h, "Decision", "We use Kafka.");
    press(&mut h, Key::Escape);
    h.set_size(vec2(1500.0, 1300.0));
    h.run_steps(2);
    for (l, what) in [("Add an object", "Commerce / Shop / Order events"), ("Add a diagram", "Inside the shop"), ("Add a proposal", "Use a queue")] {
        push(&mut h, l);
        h.run_steps(2);
        write(&mut h, what);
        h.run_steps(2);
        push(&mut h, what);
        h.run_steps(3);
    }
    let d = model(&h).decisions.values().next().unwrap().clone();
    assert_eq!((d.objects.len(), d.diagrams.len(), d.drafts.clone(), d.author.as_str()), (1, 1, vec![draft.clone()], "Ann"));
    shot(&mut h, "165-a-decision");
    push(&mut h, "Accept");
    h.run_steps(3);
    shot(&mut h, "166-decided-for-good");
    assert!(h.query_by_label("Title").is_none() && !h.state_mut().carry_out("Edit", vec![patch(Kind::Decision, &d.id, serde_json::json!({ "context": "Other" }))]));
    // to the proposal, which is archived there, and back
    push(&mut h, "Use a queue");
    h.run_steps(3);
    assert_eq!(*s(&h).showing(), Showing::Draft(draft.clone()));
    h.state_mut().session_mut().unwrap().archive_draft(&draft, true).unwrap();
    h.state_mut().show_state(Showing::Current);
    h.state_mut().show_decision(&d.id);
    h.run_steps(3);
    push(&mut h, "Use a queue (archived)");
    h.run_steps(3);
    assert_eq!(*s(&h).showing(), Showing::Draft(draft.clone()), "never how things are now instead");
    h.state_mut().session_mut().unwrap().delete_draft(&draft).unwrap();
    h.state_mut().show_decision(&d.id);
    h.run_steps(3);
    assert!(h.query_by_label("Proposal that isn't there any more").is_some() && h.query_by_label("Orders go through a queue").is_some());
    // it can't lead to itself, and an earlier one leads to the next
    let me = patch(Kind::Decision, &d.id, serde_json::json!({ "decisions": [d.id] }));
    assert!(!h.state_mut().carry_out("Self", vec![me]));
    push(&mut h, "New decision");
    h.run_steps(3);
    push(&mut h, "Add an earlier decision");
    h.run_steps(2);
    push(&mut h, "1. Orders go through a queue");
    h.run_steps(3);
    push(&mut h, "Reject");
    h.run_steps(2);
    retype(&mut h, "Context", "Written after it was rejected");
    press(&mut h, Key::Escape);
    push(&mut h, "Search decisions...");
    write(&mut h, "queue");
    h.run_steps(3);
    assert!(h.query_by_label("1. Orders go through a queue, decision").is_some() && h.query_by_label("2. Untitled decision, decision").is_none());
    push(&mut h, "1. Orders go through a queue, decision");
    h.run_steps(3);
    assert!(h.query_by_label("Later: 2. Untitled decision").is_some());
    shot(&mut h, "167-decisions");
    // from what it's about
    let events = object(&h, "Order events").id.clone();
    h.state_mut().show_row(Kind::Object, &events);
    h.run_steps(3);
    assert!(h.query_by_label("Decisions about it").is_some());
    push(&mut h, "1. Orders go through a queue");
    h.run_steps(2);
    assert_eq!(h.state().page(), Some(Page::Decisions));
    let hits = search(s(&h).project(), s(&h).model(), s(&h).graph(), "through a queue", None);
    assert!(hits.iter().any(|x| matches!(x.target, Target::Decision(_))));
}

/// V11: a version and a proposal can be had in every format, each with its own label and what was in it. If it isn't there
/// any more there's no file, and never one of how things are now.
#[test]
fn versions_and_proposals_are_given_to_others() {
    let mut h = example();
    let on = diagram(&h, "Business").id.clone();
    rename(&mut h, "Shop", "First shop");
    let v = h.state_mut().session_mut().unwrap().keep_version("Spring", "");
    let kept = s(&h).project().revision;
    rename(&mut h, "First shop", "Shop of today");
    let id = h.state_mut().session_mut().unwrap().new_draft("Autumn", "");
    h.state_mut().open_draft(&id);
    rename(&mut h, "Shop of today", "Shop of tomorrow");
    let from = |f: Showing, scope: Scope, format: Format| Giving { from: f, ..Giving::new(scope, format) };
    let all = [(Showing::Version(v.clone()), "First shop", "Spring"), (Showing::Draft(id.clone()), "Shop of tomorrow", "Autumn"), (Showing::Base(id.clone()), "Shop of today", "Before the proposal")];
    for (state, name, label) in &all {
        for f in [Format::Model, Format::Dependencies, Format::Drawing, Format::Markdown, Format::Html, Format::Llms] {
            let b = h.state().given(&from(state.clone(), Scope::Diagram(on.clone()), f)).unwrap();
            let text = String::from_utf8(b).unwrap();
            assert!(text.contains(label), "{f:?} {label}");
            for (_, other, _) in &all {
                assert_eq!(text.contains(other), other == name, "{f:?} of {label}: {other}");
            }
        }
        // what's in a picture is told by the drawing that can go along
        for f in [Format::Png, Format::Svg] {
            let mut g = from(state.clone(), Scope::Diagram(on.clone()), f);
            g.look.editable = true;
            let text = embed::drawing(&h.state().given(&g).unwrap()).unwrap();
            assert!(text.contains(label) && text.contains(name), "{f:?} {label}");
        }
        for f in [Format::Objects, Format::Connections, Format::Pdf] {
            assert!(!h.state().given(&from(state.clone(), Scope::Diagram(on.clone()), f)).unwrap().is_empty());
        }
    }
    let model: serde_json::Value = serde_json::from_slice(&h.state().given(&from(all[0].0.clone(), Scope::Landscape, Format::Model)).unwrap()).unwrap();
    assert_eq!(model["source"]["revision"], serde_json::json!(kept));
    let now = String::from_utf8(h.state().given(&Giving::new(Scope::Landscape, Format::Markdown)).unwrap()).unwrap();
    assert!(now.contains(&format!("Revision {}", s(&h).project().revision)) && now.contains("Shop of today"));
    if let Some(d) = std::env::var_os("EXCALIPANEL_SHOTS") {
        let d = std::path::Path::new(&d);
        let pdf = h.state().given(&from(all[0].0.clone(), Scope::Diagram(on.clone()), Format::Pdf)).unwrap();
        std::fs::write(d.join("version.pdf"), pdf).unwrap();
        std::fs::write(d.join("169-a-proposal-as-png.png"), h.state().given(&from(all[1].0.clone(), Scope::Diagram(on.clone()), Format::Png)).unwrap()).unwrap();
    }
    // it's asked for what's shown, and can be another
    h.state_mut().ask_give(None, None);
    h.run_steps(3);
    let giving = |h: &H| match &h.state().dialog {
        Some(Dialog::Architecture(ArchitectureDialog::Give(g))) => g.clone(),
        _ => panic!("it's closed"),
    };
    assert_eq!(giving(&h).from, Showing::Draft(id.clone()));
    push(&mut h, "From");
    h.run_steps(2);
    push(&mut h, "Version: Spring");
    h.run_steps(2);
    assert_eq!(giving(&h).from, Showing::Version(v.clone()));
    shot(&mut h, "168-export-a-version");
    h.state_mut().session_mut().unwrap().delete_version(&v).unwrap();
    for f in Format::ALL {
        let done = h.state().given(&from(Showing::Version(v.clone()), Scope::Diagram(on.clone()), *f));
        assert!(done.is_err_and(|e| e.contains("isn't there any more")), "{f:?}");
    }
    h.run_steps(2);
    assert!(h.query_by_label("Save…").is_none());
}

/// R03: decisions are in what's written about a part if they're about it, without those that weren't made and without
/// proposals. A version has them as they were.
#[test]
fn decisions_go_along() {
    let mut h = example();
    let secret = h.state_mut().session_mut().unwrap().new_draft("Secret takeover", "");
    let (shop, bank) = (object(&h, "Shop").id.clone(), object(&h, "Bank").id.clone());
    let one = |n: u32, title: &str, of: &str, status: DecisionStatus, earlier: &[&str]| {
        let d = Decision {
            id: format!("d{n}"),
            number: n,
            title: title.into(),
            context: "Because of **load**.".into(),
            objects: vec![of.into()],
            drafts: vec![secret.clone()],
            decisions: earlier.iter().map(|s| s.to_string()).collect(),
            status,
            ..Default::default()
        };
        Command::Put { record: Record::Decision(Arc::new(d)) }
    };
    let all = vec![
        one(1, "Use a queue", &shop, DecisionStatus::Accepted, &[]),
        one(2, "Change the bank", &bank, DecisionStatus::Accepted, &["d1"]),
        one(3, "Sell the shop", &shop, DecisionStatus::Draft, &["d1"]),
        one(4, "Split the shop", &shop, DecisionStatus::Rejected, &["d3"]),
    ];
    assert!(h.state_mut().carry_out("Decisions", all));
    let v = h.state_mut().session_mut().unwrap().keep_version("Then", "");
    let md = |h: &H, from: Showing, scope: Scope, redact: bool| {
        let g = Giving { from, redact, ..Giving::new(scope, Format::Markdown) };
        String::from_utf8(h.state().given(&g).unwrap()).unwrap()
    };
    let told = |s: &str| ["Use a queue", "Change the bank", "Sell the shop", "Split the shop"].map(|t| s.contains(t));
    assert_eq!(told(&md(&h, Showing::Current, Scope::Landscape, true)), [true, true, false, false]);
    assert_eq!(told(&md(&h, Showing::Current, Scope::Object(shop.clone()), true)), [true, false, false, false], "only what's about it");
    assert_eq!(told(&md(&h, Showing::Current, Scope::Object(shop.clone()), false)), [true, false, true, true]);
    for f in Format::ALL.iter().filter(|f| f.fits(&Scope::Landscape)) {
        for redact in [true, false] {
            for from in [Showing::Current, Showing::Version(v.clone())] {
                let b = h.state().given(&Giving { from, redact, ..Giving::new(Scope::Landscape, *f) }).unwrap();
                let t = String::from_utf8_lossy(&b);
                assert!(!t.contains("Secret takeover") && !t.contains(&secret), "{f:?}");
            }
        }
    }
    let html = String::from_utf8(h.state().given(&Giving::new(Scope::Landscape, Format::Html)).unwrap()).unwrap();
    assert!(html.contains("id=\"decision-1-use-a-queue\"") && html.contains("href=\"#decision-1-use-a-queue\"") && html.contains("<strong>load</strong>"));
    // the version has it as it was then
    let change = patch(Kind::Decision, "d1", serde_json::json!({ "status": "superseded" }));
    assert!(h.state_mut().carry_out("Superseded", vec![change]));
    assert!(md(&h, Showing::Version(v), Scope::Object(shop.clone()), true).contains("Accepted"));
    assert!(md(&h, Showing::Current, Scope::Object(shop), true).contains("Superseded"));
    // and it's part of what's looked at before a merge
    h.state_mut().show_state(Showing::Draft(secret.clone()));
    h.state_mut().new_decision(None);
    h.run_steps(3);
    h.state_mut().ask_merge(&secret);
    h.run_steps(3);
    assert!(h.query_by_label("New: Untitled decision, Decision").is_some());
}
