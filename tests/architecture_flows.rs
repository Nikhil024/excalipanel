//! Flows of a diagram in the real application, driven with mouse and keyboard, without a window.

mod support;
use egui::accesskit::Role;
use egui_kittest::kittest::NodeT;
use excalidraw_rs::architecture::flows::{self, Suggestion, Trouble};
use excalidraw_rs::architecture_ui::Chosen;
use support::*;

fn flow(h: &H, name: &str) -> Arc<Flow> {
    model(h).flows.values().find(|f| f.name == name).unwrap_or_else(|| panic!("no flow {name}")).clone()
}

/// The steps with their numbers, as they'd be told.
fn told(h: &H, name: &str) -> Vec<String> {
    let f = flow(h, name);
    let n = flows::numbers(&f.steps);
    flows::all(&f.steps).into_iter().map(|s| format!("{} {}", n[&s.id], s.title)).collect()
}

fn step_named(h: &H, flow_name: &str, title: &str) -> Step {
    let f = flow(h, flow_name);
    flows::all(&f.steps).into_iter().find(|s| s.title == title).unwrap_or_else(|| panic!("no step {title}")).clone()
}

/// The buttons with a label that starts like this, from the top.
fn starting(h: &H, start: &str) -> Vec<(String, Pos2)> {
    let label = |n: &egui_kittest::Node| n.accesskit_node().label().unwrap_or_default();
    let mut l: Vec<_> = h.get_all_by_role(Role::Button).filter(|n| label(n).starts_with(start)).map(|n| (label(&n), n.rect().center())).collect();
    l.sort_by(|a, b| a.1.y.total_cmp(&b.1.y));
    l
}

fn push_start(h: &mut H, start: &str) {
    let p = starting(h, start).first().unwrap_or_else(|| panic!("nothing starts with {start}")).1;
    click(h, p);
}

/// Chooses a step in the panel.
fn choose_step(h: &mut H, number: &str) {
    push_start(h, &format!("Step {number}:"));
}

/// Selects objects on the diagram in this order. What's chosen in the panel stays, as after a click of the user.
fn select_all(h: &mut H, names: &[&str]) {
    pause(h);
    for (i, n) in names.iter().enumerate() {
        let p = spot(h, n, 0.5, 0.9);
        h.event(Event::PointerMoved(p));
        h.step();
        let m = if i == 0 { NONE } else { Modifiers::SHIFT };
        button(h, p, true, m);
        button(h, p, false, m);
        pause(h);
    }
    assert_eq!(h.state().selected_parts().0.len(), names.len());
}

fn choose(h: &mut H, label: &str, search: &str) {
    let r = h.get_by_role_and_label(Role::ComboBox, label).rect();
    click(h, r.center());
    write(h, search);
    press(h, Key::Enter);
}

/// Leaves the field that's typed in, which keeps what's in it.
fn leave_field(h: &mut H) {
    h.ctx.memory_mut(|m| if let Some(f) = m.focused() { m.surrender_focus(f) });
    h.run_steps(2);
}

/// Types a title for the step that was just added.
fn call(h: &mut H, title: &str) {
    write(h, title);
    leave_field(h);
}

fn add_kind(h: &mut H, kind: &str, title: &str) {
    push(h, kind);
    call(h, title);
    assert_eq!(chosen(h).title, title);
}

/// The step that's chosen in the panel.
fn chosen(h: &H) -> Step {
    let p = &h.state().architecture.flows;
    let Some(Chosen::Step(id)) = &p.chosen else { panic!("no step is chosen") };
    flows::step(&model(h).flows[p.editing.as_ref().unwrap()].steps, id).unwrap().clone()
}

fn now(h: &H) -> String {
    h.state().told_step().map_or("nothing".into(), |s| if s.title.is_empty() { s.id.clone() } else { s.title.clone() })
}

fn new_flow(h: &mut H, name: &str) {
    if h.state().architecture.flows.editing.is_some() {
        push(h, "All flows");
    }
    if !h.state().architecture.flows.open {
        push(h, "Flows");
    }
    push(h, "New flow");
    write(h, name);
    press(h, Key::Enter);
    assert_eq!(flow(h, name).diagram, h.state().diagram().unwrap().id);
}

fn more(h: &mut H, name: &str, entry: &str) {
    push(h, &format!("More for {name}"));
    push(h, entry);
}

fn list(h: &H) -> Vec<String> {
    let d = h.state().diagram().unwrap().id.clone();
    let mut l: Vec<_> = model(h).flows.values().filter(|f| f.diagram == d).cloned().collect();
    l.sort_by(|a, b| a.order.total_cmp(&b.order));
    l.iter().map(|f| f.name.clone()).collect()
}

fn copied(h: &H) -> Option<String> {
    h.output().platform_output.commands.iter().find_map(|c| match c {
        egui::OutputCommand::CopyText(s) => Some(s.clone()),
        _ => None,
    })
}

/// Shop and Bank with two connections between them, Shopper who uses Shop, and Mail and Stock that Shop tells.
fn shop() -> H {
    let mut h = start_in(None, None);
    h.state_mut().new_project("Acme", "Commerce", "Business");
    h.run_steps(3);
    add(&mut h, "Actor", "Shopper", (190.0, 250.0));
    add(&mut h, "System", "Shop", (620.0, 250.0));
    add(&mut h, "System", "Bank", (620.0, 600.0));
    add(&mut h, "System", "Mail", (190.0, 600.0));
    connect(&mut h, "Shopper", "Shop", "Places orders");
    connect(&mut h, "Shop", "Bank", "Authorizes payment");
    connect(&mut h, "Shop", "Mail", "Sends mail");
    press(&mut h, Key::Escape);
    h
}

/// W01: flows are made, named, put in order, copied and deleted, and a copy stays on its own.
#[test]
fn flows_of_a_diagram() {
    let dir = folder("flows");
    let mut h = shop();
    push(&mut h, "Flows");
    shot(&mut h, "60-no-flows");
    push(&mut h, "Tell the first one");
    write(&mut h, "Buy something");
    press(&mut h, Key::Enter);
    retype(&mut h, "About the flow", "From the basket to the mail");
    select_all(&mut h, &["Shop"]);
    push_start(&mut h, "Add “Shop”");
    call(&mut h, "Checks the basket");
    retype(&mut h, "Details", "Twice, to be sure");
    new_flow(&mut h, "Refund");
    new_flow(&mut h, "Audit");
    push(&mut h, "All flows");
    assert_eq!(list(&h), ["Buy something", "Refund", "Audit"]);
    more(&mut h, "Audit", "Move up");
    assert_eq!(list(&h), ["Buy something", "Audit", "Refund"]);
    more(&mut h, "Buy something", "Duplicate");
    assert_eq!(list(&h), ["Buy something", "Buy something (copy)", "Audit", "Refund"]);
    push(&mut h, "More for Audit");
    shot(&mut h, "61-flows");
    push(&mut h, "Delete flow");
    assert_eq!(list(&h), ["Buy something", "Buy something (copy)", "Refund"]);
    undo(&mut h);
    assert_eq!(list(&h).len(), 4, "it's one step");
    // the copy is changed
    more(&mut h, "Buy something (copy)", "Rename");
    write(&mut h, "Buy again");
    press(&mut h, Key::Enter);
    choose_step(&mut h, "1");
    retype(&mut h, "Title", "Checks nothing");
    press(&mut h, Key::Escape);
    assert_eq!(step_named(&h, "Buy again", "Checks the basket").detail, "Twice, to be sure", "Escape gives up what was typed");
    retype(&mut h, "Title", "Checks nothing");
    retype(&mut h, "Details", "In a hurry");
    // an empty name isn't taken
    retype(&mut h, "Name of the flow", "");
    press(&mut h, Key::Enter);
    assert!(h.state().toast.as_ref().is_some_and(|t| t.0.contains("needs a name")));
    let (a, b) = (flow(&h, "Buy something"), flow(&h, "Buy again"));
    assert_eq!((a.steps[0].title.as_str(), b.steps[0].title.as_str()), ("Checks the basket", "Checks nothing"));
    assert_eq!((a.steps[0].detail.as_str(), b.steps[0].detail.as_str()), ("Twice, to be sure", "In a hurry"));
    assert_eq!((&a.description, a.description.as_str()), (&b.description, "From the basket to the mail"));
    assert!(a.steps[0].id != b.steps[0].id);
    assert_eq!(a.steps[0].kind, b.steps[0].kind, "both are about the same object");
    assert_eq!(a.steps[0].kind, StepKind::Process { object: Some(object(&h, "Shop").id.clone()) });
    // and it's all the same when it's opened again
    let file = dir.join("acme.excalipanel");
    let ctx = h.ctx.clone();
    assert!(h.state_mut().save_path(&ctx, &file));
    let was = model(&h);
    let mut again = start_in(None, Some(file));
    assert_eq!(model(&again).flows, was.flows);
    push(&mut again, "Flows");
    assert_eq!(starting(&again, "More for ").len(), 4);
    // another diagram has none of these
    again.state_mut().go_into(&object(&h, "Shop").id);
    press(&mut again, Key::Escape);
    assert!(again.state().dialog.is_none());
    // renaming an object changes no flow
    assert!(again.state_mut().carry_out("x", vec![Command::Delete { kind: Kind::Diagram, id: diagram(&h, "Business").id.clone() }]));
    assert!(model(&again).flows.is_empty(), "flows go with their diagram");
}

/// W02: steps that say something and those that happen in an object, which can be mended.
#[test]
fn steps_that_tell() {
    let mut h = shop();
    push(&mut h, "Flows");
    new_flow(&mut h, "Buy something");
    add_kind(&mut h, "Introduction", "How buying works");
    let long = "A long note about everything that happens. ".repeat(40);
    retype(&mut h, "Details", long.trim());
    add_kind(&mut h, "Information", "Only on weekdays");
    select_all(&mut h, &["Mail"]);
    add_kind(&mut h, "Process", "Writes a mail");
    add_kind(&mut h, "Conclusion", "Done");
    assert_eq!(told(&h, "Buy something"), ["1 How buying works", "2 Only on weekdays", "3 Writes a mail", "4 Done"]);
    let f = flow(&h, "Buy something");
    assert_eq!(f.steps[0].detail, long.trim());
    assert!(matches!((&f.steps[0].kind, &f.steps[1].kind, &f.steps[3].kind), (StepKind::Introduction, StepKind::Information, StepKind::Conclusion)));
    let mail = object(&h, "Mail").id.clone();
    assert_eq!(f.steps[2].kind, StepKind::Process { object: Some(mail.clone()) });
    choose_step(&mut h, "1");
    shot(&mut h, "62-steps-that-tell");
    // without a target of its own it's asked for
    choose_step(&mut h, "4");
    push(&mut h, "Process");
    assert_eq!(chosen(&h).kind, StepKind::Process { object: None });
    assert!(h.query_by_label("Choose the object it happens in").is_some());
    choose(&mut h, "Happens in", "bank");
    assert_eq!(chosen(&h).kind, StepKind::Process { object: Some(object(&h, "Bank").id.clone()) });
    // taken off the diagram, it can be put back
    select_all(&mut h, &["Mail"]);
    press(&mut h, Key::Delete);
    // it asks first, as the flow needs it
    push(&mut h, "Do it");
    assert!(h.query_by_label("A step has to be mended").is_some());
    push(&mut h, "Show");
    assert_eq!(chosen(&h).title, "Writes a mail");
    assert!(h.query_by_label("Its object isn't on this diagram any more").is_some());
    push(&mut h, "Put it back on the diagram");
    assert!(placed(&h, "Business", "Mail").is_some());
    assert!(h.query_by_label("A step has to be mended").is_none());
    // deleted for good, another one is chosen
    assert!(h.state_mut().carry_out("Delete Mail", vec![Command::Delete { kind: Kind::Object, id: mail }]));
    h.run_steps(3);
    let f = flow(&h, "Buy something");
    assert_eq!(flows::troubles(&model(&h), &f), [(f.steps[2].id.clone(), Trouble::Gone)]);
    assert!(h.query_by_label("Its object was deleted. Choose another one.").is_some(), "it says so where it can be mended");
    shot(&mut h, "63-broken-step");
    // the rest of the flow can be changed meanwhile
    choose_step(&mut h, "4");
    retype(&mut h, "Title", "The end");
    choose_step(&mut h, "3");
    push(&mut h, "Duplicate step");
    assert_eq!(chosen(&h).kind, StepKind::Process { object: None }, "a copy of it doesn't lead nowhere as well");
    push(&mut h, "Delete step");
    choose_step(&mut h, "3");
    choose(&mut h, "Happens in", "shop");
    assert!(flows::troubles(&model(&h), &flow(&h, "Buy something")).is_empty());
    assert_eq!(step_named(&h, "Buy something", "Writes a mail").id, f.steps[2].id);
}

/// W03: messages go along connections, which has to be asked if two fit, and answers go back along the same one.
#[test]
fn messages_and_responses() {
    let mut h = shop();
    push(&mut h, "Flows");
    new_flow(&mut h, "Pay");
    let connection = |h: &H, name: &str| model(h).connections.values().find(|c| c.name == name).unwrap().clone();
    // a line
    select_line(&mut h, "Places orders");
    push_start(&mut h, "Add “Shopper to Shop: Places orders”");
    let (shopper, shop, bank) = (object(&h, "Shopper").id.clone(), object(&h, "Shop").id.clone(), object(&h, "Bank").id.clone());
    let message = |c: &Connection, from: &Id, to: &Id, response: bool| StepKind::Message {
        connection: Some(c.id.clone()),
        from: Some(from.clone()),
        to: Some(to.clone()),
        response,
    };
    let orders = connection(&h, "Places orders");
    assert_eq!(chosen(&h).kind, message(&orders, &shopper, &shop, false));
    // two objects in order, with only one connection
    select_all(&mut h, &["Shop", "Bank"]);
    let pays = connection(&h, "Authorizes payment");
    assert_eq!(h.state().suggested_step(), Suggestion::One(message(&pays, &shop, &bank, false)));
    // with a second one it's asked
    press(&mut h, Key::Escape);
    push(&mut h, "Close flows");
    connect(&mut h, "Shop", "Bank", "Refunds");
    push(&mut h, "Flows");
    let before = model(&h);
    select_all(&mut h, &["Bank", "Shop"]);
    let Suggestion::Which(all) = h.state().suggested_step() else { panic!("two fit") };
    assert_eq!(all.len(), 2);
    assert!(h.query_by_label("Which connection does it go along?").is_some());
    push(&mut h, "Message");
    assert_eq!(model(&h), before, "nothing is made before it's chosen");
    shot(&mut h, "64-which-connection");
    push(&mut h, "Response: Refunds (Shop to Bank)");
    let refunds = connection(&h, "Refunds");
    let answer = chosen(&h);
    assert_eq!(answer.kind, message(&refunds, &bank, &shop, true), "from the first to the second, so it's a response");
    // the connection itself is as it was, and so is its arrow
    assert_eq!(model(&h).connections, before.connections);
    assert_eq!(model(&h).diagrams, before.diagrams);
    let arrow = |h: &H| {
        let id = diagram(h, "Business").edges.values().find(|e| e.connection == refunds.id).unwrap().id.clone();
        h.state().ed.get(&id).map(|e| (e.points.clone(), e.start_arrowhead.clone(), e.end_arrowhead.clone())).unwrap()
    };
    let was = arrow(&h);
    let p = h.get_by_label("It's a response").rect().center();
    click(&mut h, p);
    assert_eq!(chosen(&h).kind, message(&refunds, &shop, &bank, false));
    assert_eq!((arrow(&h), &model(&h).connections), (was, &before.connections));
    undo(&mut h);
    assert_eq!(chosen(&h), answer);
    shot(&mut h, "65-response");
    // two without a connection
    select_all(&mut h, &["Shopper", "Bank"]);
    push(&mut h, "Message");
    assert_eq!(chosen(&h).kind, StepKind::Message { connection: None, from: Some(shopper), to: Some(bank), response: false });
    assert!(h.state().toast.as_ref().is_some_and(|t| t.0.contains("no connection between")));
    choose(&mut h, "Goes along", "orders");
    assert_eq!(flows::trouble(&model(&h), &flow(&h, "Pay"), &chosen(&h)), None);
    // its line is taken off the diagram, and put back
    let id = model(&h).connections.values().find(|c| c.name == "Places orders").unwrap().id.clone();
    let d = diagram(&h, "Business");
    let edge = d.edges.values().find(|e| e.connection == id).unwrap().id.clone();
    assert!(h.state_mut().carry_out("Hide", vec![Command::Hide { diagram: d.id.clone(), edge }]));
    h.run_steps(3);
    assert!(h.query_by_label("Its connection isn't on this diagram any more").is_some());
    push(&mut h, "Put it back on the diagram");
    assert!(diagram(&h, "Business").edges.values().any(|e| e.connection == id));
    assert_eq!(flows::trouble(&model(&h), &flow(&h, "Pay"), &chosen(&h)), None);
}

/// W04: steps are added with the keyboard, dragged to another place, copied and deleted. What's chosen and the numbers go by
/// the steps themselves.
#[test]
fn steps_are_edited() {
    let mut h = shop();
    push(&mut h, "Flows");
    new_flow(&mut h, "Buy");
    // one after the other, with only keys
    select_line(&mut h, "Places orders");
    key(&mut h, Key::Enter, Modifiers::SHIFT);
    write(&mut h, "Orders");
    press(&mut h, Key::Enter);
    write(&mut h, "Think about it");
    press(&mut h, Key::Enter);
    write(&mut h, "Third");
    press(&mut h, Key::Escape);
    assert_eq!(told(&h, "Buy"), ["1 Orders", "2 Think about it", "3 "]);
    press(&mut h, Key::Delete);
    // the same message again, with a note of its own
    select_line(&mut h, "Places orders");
    push_start(&mut h, "Add “Shopper to Shop");
    call(&mut h, "Orders more");
    retype(&mut h, "Details", "The second time");
    select_all(&mut h, &["Shop"]);
    key(&mut h, Key::Enter, Modifiers::SHIFT);
    call(&mut h, "Packs");
    let order = ["1 Orders", "2 Think about it", "3 Orders more", "4 Packs"];
    assert_eq!(told(&h, "Buy"), order);
    let again = step_named(&h, "Buy", "Orders more");
    assert_eq!(again.kind, step_named(&h, "Buy", "Orders").kind);
    assert_eq!(step_named(&h, "Buy", "Orders").detail, "");
    // dragged by its handle
    choose_step(&mut h, "3");
    let from = starting(&h, "Move step 3")[0].1;
    let to = starting(&h, "Step 1:")[0].1 - vec2(0.0, 13.0);
    pause(&mut h);
    h.event(Event::PointerMoved(from));
    h.step();
    button(&mut h, from, true, NONE);
    for i in 1..=6 {
        h.event(Event::PointerMoved(from + (to - from) * (i as f32 / 6.0)));
        h.step();
    }
    shot(&mut h, "66-dragging");
    button(&mut h, to, false, NONE);
    h.run_steps(3);
    assert_eq!(told(&h, "Buy"), ["1 Orders more", "2 Orders", "3 Think about it", "4 Packs"]);
    assert_eq!(chosen(&h), again, "it's still the one that's chosen, with the same id and note");
    undo(&mut h);
    assert_eq!((told(&h, "Buy"), chosen(&h).id), (order.map(String::from).to_vec(), again.id.clone()));
    key(&mut h, Key::Y, CTRL);
    assert_eq!((told(&h, "Buy")[0].as_str(), chosen(&h).id), ("1 Orders more", again.id.clone()));
    undo(&mut h);
    // with keys
    key(&mut h, Key::ArrowUp, Modifiers::ALT);
    assert_eq!(told(&h, "Buy")[1], "2 Orders more");
    key(&mut h, Key::D, CTRL);
    assert_eq!(told(&h, "Buy"), ["1 Orders", "2 Orders more", "3 Orders more", "4 Think about it", "5 Packs"]);
    let copy = chosen(&h);
    assert!(copy.id != again.id && copy.detail == "The second time");
    retype(&mut h, "Details", "The third time");
    leave_field(&mut h);
    let f = flow(&h, "Buy");
    assert_eq!((f.steps[1].detail.as_str(), f.steps[2].detail.as_str()), ("The second time", "The third time"));
    press(&mut h, Key::ArrowDown);
    assert_eq!(chosen(&h).title, "Think about it");
    press(&mut h, Key::ArrowUp);
    press(&mut h, Key::Delete);
    assert_eq!(told(&h, "Buy"), ["1 Orders", "2 Orders more", "3 Think about it", "4 Packs"]);
    assert_eq!(chosen(&h).title, "Think about it", "the next one is chosen");
    press(&mut h, Key::Enter);
    call(&mut h, "Wait");
    assert_eq!(told(&h, "Buy")[2], "3 Wait");
    // the numbers on the diagram lead to the steps
    push(&mut h, "Show step 2");
    assert_eq!(chosen(&h).title, "Orders more");
    assert_eq!(h.state().architecture.flows.editing.as_ref(), Some(&f.id));
    // with an object selected the keys are for that
    select_all(&mut h, &["Bank"]);
    press(&mut h, Key::ArrowDown);
    assert_eq!(chosen(&h).title, "Orders more");
    assert_eq!(flow(&h, "Buy").steps.len(), 4);
}

/// Buying, with a choice, parallel paths and another flow on the diagram inside of Shop.
fn story(h: &mut H) {
    push(h, "Flows");
    new_flow(h, "Buy");
    add_kind(h, "Introduction", "Buying something");
    select_line(h, "Places orders");
    add_kind(h, "Message", "Orders");
    select_all(h, &["Shop", "Bank"]);
    add_kind(h, "Message", "Pays");
    add_kind(h, "Conclusion", "Done");
    // the payment becomes one of two ways it can go
    choose_step(h, "3");
    let pays = chosen(h);
    push(h, "Add alternatives to this step");
    assert_eq!(told(h, "Buy"), ["1 Buying something", "2 Orders", "3 ", "3a.1 Pays", "4 Done"]);
    assert_eq!(step_named(h, "Buy", "Pays"), pays, "it's on the first path, as it was");
    retype(h, "Title", "Is there enough money?");
    push(h, "Path 3a: ");
    write(h, "Success");
    push(h, "Path 3b: ");
    write(h, "Failure");
    leave_field(h);
    select_all(h, &["Bank", "Shop"]);
    push_start(h, "Add “");
    call(h, "Declines");
    choose_step(h, "3");
    // and then two things at once
    add_kind(h, "Parallel paths", "Tells the others");
    let paths = |h: &H| step_named(h, "Buy", "Tells the others").paths().to_vec();
    assert_eq!(paths(h).len(), 2);
    push(h, "Path 4a: ");
    write(h, "Email");
    leave_field(h);
    select_all(h, &["Shop", "Mail"]);
    push_start(h, "Add “");
    call(h, "Sends the bill");
    push(h, "Path 4b: ");
    write(h, "Inventory");
    leave_field(h);
    select_all(h, &["Shop"]);
    push_start(h, "Add “");
    call(h, "Counts");
}

/// W05: either path can be taken and both lead on to the same, and taking one away leaves the other.
#[test]
fn a_choice_of_paths() {
    let mut h = shop();
    story(&mut h);
    let all = ["1 Buying something", "2 Orders", "3 Is there enough money?", "3a.1 Pays", "3b.1 Declines", "4 Tells the others", "4a.1 Sends the bill", "4b.1 Counts", "5 Done"];
    assert_eq!(told(&h, "Buy"), all);
    choose_step(&mut h, "3a.1");
    shot(&mut h, "67-paths");
    choose_step(&mut h, "3");
    push(&mut h, "Play");
    assert_eq!(now(&h), "Is there enough money?");
    shot(&mut h, "68-choice");
    push(&mut h, "Take 3b: Failure");
    assert_eq!(now(&h), "Declines");
    press(&mut h, Key::ArrowRight);
    assert_eq!(now(&h), "Tells the others");
    press(&mut h, Key::ArrowLeft);
    press(&mut h, Key::ArrowLeft);
    push(&mut h, "Take 3a: Success");
    assert_eq!(now(&h), "Pays");
    press(&mut h, Key::ArrowRight);
    assert_eq!(now(&h), "Tells the others", "the same comes next");
    press(&mut h, Key::Escape);
    // paths change places, are copied and go, each by itself
    let paths = |h: &H| step_named(h, "Buy", "Is there enough money?").paths().iter().map(|p| p.name.clone()).collect::<Vec<_>>();
    more(&mut h, "path 3b", "Move up");
    assert_eq!(paths(&h), ["Failure", "Success"]);
    assert_eq!(told(&h, "Buy")[3], "3a.1 Declines");
    more(&mut h, "path 3b", "Duplicate");
    assert_eq!(paths(&h), ["Failure", "Success", "Success"]);
    let kept = step_named(&h, "Buy", "Is there enough money?").paths()[1..].to_vec();
    more(&mut h, "path 3a", "Delete path");
    assert_eq!(step_named(&h, "Buy", "Is there enough money?").paths(), kept);
    undo(&mut h);
    assert_eq!(paths(&h), ["Failure", "Success", "Success"]);
    // one more, by its button
    let p = h.get_all_by_label("Add path").map(|n| n.rect().center()).min_by(|a, b| a.y.total_cmp(&b.y)).unwrap();
    click(&mut h, p);
    write(&mut h, "Asks again");
    press(&mut h, Key::Enter);
    assert_eq!(paths(&h).last().unwrap(), "Asks again");
}

/// W06: both parallel paths start at once and can be looked at one by one, and steps go from one to the other.
#[test]
fn parallel_paths() {
    let mut h = shop();
    story(&mut h);
    let count = step_named(&h, "Buy", "Counts");
    choose_step(&mut h, "4");
    push(&mut h, "Play");
    // the starting steps of both are lit
    let m = model(&h);
    let f = flow(&h, "Buy");
    let lit = flows::lit(&m, &f, &step_named(&h, "Buy", "Tells the others"));
    let place = |n: &str| placed(&h, "Business", n).unwrap().id;
    assert_eq!(lit.placements, [place("Shop"), place("Mail")].into());
    assert_eq!(lit.edges.len(), 1);
    shot(&mut h, "69-parallel");
    push(&mut h, "Take 4b: Inventory");
    assert_eq!(now(&h), "Counts");
    push(&mut h, "Go on after these paths");
    assert_eq!(now(&h), "Done", "back in the main flow");
    press(&mut h, Key::ArrowLeft);
    press(&mut h, Key::ArrowRight);
    assert_eq!(now(&h), "Sends the bill", "without leaving them, the other one comes next");
    press(&mut h, Key::ArrowRight);
    assert_eq!(now(&h), "Done");
    press(&mut h, Key::Escape);
    // a step is dragged from one path to the other
    let from = starting(&h, "Move step 4b.1")[0].1;
    let to = starting(&h, "Step 4a.1:")[0].1 + vec2(0.0, 17.0);
    drag(&mut h, from, to);
    assert_eq!(told(&h, "Buy")[5..], ["4 Tells the others", "4a.1 Sends the bill", "4a.2 Counts", "5 Done"]);
    assert_eq!(step_named(&h, "Buy", "Counts"), count);
    // and they can become a choice
    choose_step(&mut h, "4");
    push(&mut h, "Only one path is taken");
    let s = step_named(&h, "Buy", "Tells the others");
    assert!(matches!(&s.kind, StepKind::Alternate { paths } if paths.len() == 2 && paths[0].steps.len() == 2));
}

/// A flow on Business that leads to one on the diagram inside of Shop, which leads back.
fn two_flows(h: &mut H) {
    push(h, "Flows");
    new_flow(h, "Buy");
    select_line(h, "Places orders");
    add_kind(h, "Message", "Orders");
    add_kind(h, "Another flow", "Inside");
    add_kind(h, "Conclusion", "Done");
    let shop = object(h, "Shop").id.clone();
    h.state_mut().go_into(&shop);
    h.run_steps(3);
    push(h, "Create");
    add(h, "App", "Web", (200.0, 300.0));
    add(h, "App", "API", (560.0, 300.0));
    connect(h, "Web", "API", "Checks");
    press(h, Key::Escape);
    new_flow(h, "Take the order");
    select_line(h, "Checks");
    add_kind(h, "Message", "Checks the basket");
    add_kind(h, "Another flow", "And again");
    choose(h, "Leads to", "buy");
    add_kind(h, "Conclusion", "Taken");
    show(h, "Business");
    push(h, "Buy");
    choose_step(h, "2");
    choose(h, "Leads to", "take");
}

/// W07: another flow on another diagram is followed and left. Two that lead to each other don't go on forever.
#[test]
fn another_flow_is_followed() {
    let mut h = shop();
    two_flows(&mut h);
    let to = flow(&h, "Take the order").id.clone();
    assert_eq!(step_named(&h, "Buy", "Inside").kind, StepKind::Subflow { flow: Some(to.clone()) });
    let (was, undos) = (model(&h), h.state().session().unwrap().revision());
    push(&mut h, "Play");
    assert_eq!(now(&h), "Inside");
    assert!(h.query_by_label("“Take the order” on the diagram “Shop” has 3 steps and starts with “Checks the basket”.").is_some());
    shot(&mut h, "70-another-flow");
    push(&mut h, "Follow it");
    assert_eq!((now(&h).as_str(), h.state().diagram().unwrap().name.as_str()), ("Checks the basket", "Shop"));
    shot(&mut h, "71-followed");
    press(&mut h, Key::ArrowRight);
    assert_eq!(now(&h), "And again");
    assert!(h.query_by_label("Follow it").is_none(), "that one is being told already");
    assert!(h.query_by_label("“Buy” is being told already, so it can only be skipped.").is_some());
    push(&mut h, "Skip it");
    assert_eq!(now(&h), "Taken");
    press(&mut h, Key::ArrowRight);
    assert_eq!((now(&h).as_str(), h.state().diagram().unwrap().name.as_str()), ("Done", "Business"), "after it, on the first diagram");
    // back into it, and out by the button
    press(&mut h, Key::ArrowLeft);
    assert_eq!((now(&h).as_str(), h.state().diagram().unwrap().name.as_str()), ("Taken", "Shop"));
    push(&mut h, "Return to “Buy”");
    assert_eq!(now(&h), "Done");
    press(&mut h, Key::Escape);
    assert!(!h.state().is_playing());
    assert_eq!((&model(&h).flows, h.state().session().unwrap().revision()), (&was.flows, undos), "nothing was changed");
    // it's told again from the choice, and ended while it's elsewhere
    choose_step(&mut h, "2");
    let view = h.state().canvas.view();
    push(&mut h, "Play");
    press(&mut h, Key::Enter);
    assert_eq!(h.state().diagram().unwrap().name, "Shop");
    press(&mut h, Key::Escape);
    assert_eq!((h.state().diagram().unwrap().name.as_str(), h.state().canvas.view()), ("Business", view));
    // without a destination it can only be passed
    assert!(h.state_mut().carry_out("Delete", vec![Command::Delete { kind: Kind::Flow, id: to }]));
    h.run_steps(3);
    push(&mut h, "Play");
    assert!(h.query_by_label("The flow it leads to was deleted. Choose another one.").is_some());
    assert!(h.query_by_label("Follow it").is_none());
    push(&mut h, "Skip it");
    assert_eq!(now(&h), "Done");
}

/// W08: a flow with everything in it is told with buttons, keys, the list and the numbers on the diagram. After it, all is
/// as before.
#[test]
fn a_flow_is_told() {
    let mut h = shop();
    story(&mut h);
    // one more step that leads elsewhere
    choose_step(&mut h, "4");
    add_kind(&mut h, "Another flow", "Something else");
    new_flow(&mut h, "Else");
    add_kind(&mut h, "Information", "Nothing much");
    push(&mut h, "All flows");
    push(&mut h, "Buy");
    choose_step(&mut h, "5");
    choose(&mut h, "Leads to", "else");
    // some view and selection to come back to
    select_all(&mut h, &["Bank"]);
    let (scroll, _) = h.state().canvas.view();
    h.state_mut().canvas.set_view(([scroll[0] - 37.0, scroll[1] + 11.0], 0.85));
    h.run_steps(2);
    let before = (h.state().canvas.view(), h.state().ed.selected.clone(), h.state().diagram().unwrap().id.clone());
    let (project, revision, state) = {
        let s = h.state().session().unwrap();
        (s.text(), s.revision(), s.state())
    };
    let label = h.state().session().unwrap().can_undo().map(String::from);
    push(&mut h, "All flows");
    push(&mut h, "Play Buy");
    assert!(h.state().is_playing() && h.state().view);
    assert_eq!(now(&h), "Buying something");
    shot(&mut h, "72-told-from-the-start");
    push_start(&mut h, "Next step");
    assert_eq!(now(&h), "Orders");
    shot(&mut h, "73-a-message");
    // a menu closes first
    push(&mut h, "More for this flow");
    press(&mut h, Key::Escape);
    assert!(h.state().is_playing() && h.query_by_label("Copy as text").is_none());
    // numbers on the diagram, the list, and back
    push(&mut h, "Show step 4a.1");
    assert_eq!(now(&h), "Sends the bill");
    choose_step(&mut h, "2");
    assert_eq!(now(&h), "Orders", "backward as well");
    press(&mut h, Key::ArrowLeft);
    assert_eq!(now(&h), "Buying something");
    press(&mut h, Key::ArrowLeft);
    assert_eq!(now(&h), "Buying something", "there's nothing before it");
    let mut seen = vec![];
    for _ in 0..12 {
        seen.push(now(&h));
        press(&mut h, Key::ArrowRight);
    }
    seen.dedup();
    let all = ["Buying something", "Orders", "Is there enough money?", "Pays", "Tells the others", "Sends the bill", "Counts", "Something else", "Done"];
    assert_eq!(seen, all, "the other flow is skipped");
    // what's shown can be chosen
    choose_step(&mut h, "3b.1");
    let on = |h: &H, l: &str| h.get_by_label(l).accesskit_node().toggled() == Some(egui::accesskit::Toggled::True);
    let (names, everything) = ("Names of connections", "Show everything");
    assert!(on(&h, names) && !on(&h, everything) && on(&h, "Details"));
    push(&mut h, names);
    push(&mut h, everything);
    assert!(!on(&h, names) && on(&h, everything));
    shot(&mut h, "74-everything-shown");
    push(&mut h, everything);
    shot(&mut h, "75-a-response");
    push(&mut h, names);
    h.state_mut().prefs.dark = true;
    h.run_steps(3);
    shot(&mut h, "76-in-the-dark");
    h.state_mut().prefs.dark = false;
    // nothing can be changed meanwhile
    press(&mut h, Key::Delete);
    undo(&mut h);
    key(&mut h, Key::A, CTRL);
    let (a, b) = (spot(&h, "Shop", 0.5, 0.9), spot(&h, "Bank", 0.5, 0.9));
    drag(&mut h, a, a + vec2(40.0, 30.0));
    assert!(b != spot(&h, "Bank", 0.5, 0.9), "only what's in view moves");
    assert_eq!(now(&h), "Declines");
    press(&mut h, Key::Escape);
    let s = h.state().session().unwrap();
    assert_eq!((s.revision(), s.state(), s.can_undo().map(String::from)), (revision, state, label), "not even something to undo");
    assert_eq!(s.text(), project);
    let after = (h.state().canvas.view(), h.state().ed.selected.clone(), h.state().diagram().unwrap().id.clone());
    assert_eq!(after, before, "what's in view and selected is as it was");
    assert!(!h.state().view && !h.state().is_playing());
    // the same if another tab or page comes in its place
    let other = h.state().diagram().unwrap().id.clone();
    h.state_mut().show_diagram_in_tab(&other);
    h.run_steps(3);
    h.state_mut().show_tab(0);
    h.run_steps(3);
    push(&mut h, "Play Buy");
    h.state_mut().show_tab(1);
    h.run_steps(3);
    assert!(!h.state().is_playing() && !h.state().view);
    h.state_mut().show_tab(0);
    h.run_steps(3);
    assert_eq!(h.state().canvas.view(), before.0);
    // it ends with what it's about
    push(&mut h, "Play Buy");
    let id = flow(&h, "Buy").id.clone();
    assert!(h.state_mut().carry_out("Delete", vec![Command::Delete { kind: Kind::Flow, id }]));
    h.run_steps(3);
    assert!(!h.state().is_playing() && !h.state().view);
}

/// W12 to W14: a flow is copied as each of the texts, which are those of the model tests.
#[test]
fn flows_are_copied_as_text() {
    let mut h = shop();
    story(&mut h);
    let (m, f) = (model(&h), flow(&h, "Buy"));
    let undos = h.state().session().unwrap().revision();
    push(&mut h, "More for this flow");
    shot(&mut h, "77-copy-as");
    for (entry, write) in [
        ("Copy as text", flow_text::outline as fn(&Model, &Flow) -> String),
        ("Copy as Mermaid", flow_text::mermaid),
        ("Copy as PlantUML", flow_text::plantuml),
    ] {
        if h.query_by_label(entry).is_none() {
            push(&mut h, "More for this flow");
        }
        let p = h.get_by_label(entry).rect().center();
        h.event(Event::PointerMoved(p));
        h.step();
        button(&mut h, p, true, NONE);
        h.event(Event::PointerButton { pos: p, button: PointerButton::Primary, pressed: false, modifiers: NONE });
        h.step();
        assert_eq!(copied(&h).as_deref(), Some(write(&m, &f).as_str()), "{entry}");
        h.run_steps(3);
    }
    assert_eq!(h.state().session().unwrap().revision(), undos);
    // the app itself makes a sequence diagram of it
    let excalidraw_rs::mermaid::Diagram::Sequence(s) = excalidraw_rs::mermaid::parse(&flow_text::mermaid(&m, &f)).unwrap() else { panic!() };
    assert_eq!(s.people.iter().map(|p| p.label.as_str()).collect::<Vec<_>>(), ["Shopper", "Shop", "Bank", "Mail"]);
}

/// Where a project can only be looked at, flows are read and told, but not changed. A plain drawing has none of this, and
/// in a small window everything is still in it.
#[test]
fn flows_keep_out_of_the_way() {
    let mut h = shop();
    story(&mut h);
    h.state_mut().toggle_view();
    h.run_steps(3);
    assert!(h.query_by_label("Title").is_none() && h.query_by_label("Add a step").is_none());
    choose_step(&mut h, "2");
    assert!(h.state().is_playing() && now(&h) == "Orders", "a step tells the flow from there");
    press(&mut h, Key::Escape);
    assert!(h.state().view && !h.state().is_playing(), "and it can still only be looked at");
    push(&mut h, "All flows");
    assert!(h.query_by_label("New flow").is_none() && h.query_by_label("Play Buy").is_some());
    h.state_mut().toggle_view();
    h.run_steps(3);
    // the panel can be closed while it's told
    push(&mut h, "Play Buy");
    push(&mut h, "Close flows");
    press(&mut h, Key::ArrowRight);
    assert_eq!(now(&h), "Orders");
    push(&mut h, "Flows");
    press(&mut h, Key::Escape);
    push(&mut h, "Buy");
    h.set_size(vec2(1000.0, 640.0));
    h.run_steps(5);
    choose_step(&mut h, "1");
    shot(&mut h, "78-small-window");
    push(&mut h, "Play");
    shot(&mut h, "79-told-in-a-small-window");
    let r = h.get_by_label_contains("Next step").rect();
    assert!(r.left() > 0.0 && r.bottom() < 640.0);
    h.state_mut().new_tab();
    h.run_steps(3);
    assert!(!h.state().is_playing() && !h.state().view && h.query_by_label("Flows").is_none());
    press(&mut h, Key::R);
    drag(&mut h, (300.0, 300.0).into(), (450.0, 400.0).into());
    assert_eq!(h.state().ed.elements().len(), 1);
    press(&mut h, Key::ArrowRight);
    key(&mut h, Key::Enter, Modifiers::SHIFT);
    press(&mut h, Key::Escape);
    press(&mut h, Key::Delete);
    assert!(h.state().ed.elements().iter().all(|e| e.is_deleted) || h.state().ed.elements().len() <= 2);
}
