//! Finding things all over a landscape, and the list of flows.

mod support;
use excalidraw_rs::architecture::flows;
use excalidraw_rs::architecture::inventory::{leading_to, led_to, told_in};
use excalidraw_rs::architecture::search::{Target, search};
use excalidraw_rs::architecture_ui::{Search, Used};
use support::*;

fn example() -> H {
    let mut h = start_in(None, None);
    h.state_mut().open_example();
    h.set_size(vec2(1500.0, 900.0));
    h.run_steps(4);
    h
}

fn ask(h: &mut H) {
    key(h, Key::F, Modifiers::COMMAND | Modifiers::SHIFT);
    h.run_steps(2);
}

fn hits(h: &H, text: &str) -> Vec<String> {
    let s = h.state().session().unwrap();
    search(s.project(), s.model(), s.graph(), text, None).into_iter().map(|x| format!("{} | {}", x.name, x.place)).collect()
}

/// A second store by the name of Orders DB, in the bank.
fn twins(h: &mut H) -> Id {
    let bank = object(h, "Bank");
    let o = Object { id: "twin".into(), name: "Orders DB".into(), kind: ObjectKind::Store, parent: Some(bank.id.clone()), domain: bank.domain.clone(), ..Default::default() };
    let d = Diagram { id: "vault".into(), name: "Inside the bank".into(), level: Level::App, scope: bank.id.clone(), ..Default::default() };
    let p = Placement { id: "twin-here".into(), object: "twin".into(), x: 100.0, y: 200.0, width: 240.0, height: 150.0, ..Default::default() };
    let commands = vec![Command::Put { record: Record::Object(Arc::new(o)) }, Command::Put { record: Record::Diagram(Arc::new(d)) }, Command::Place { diagram: "vault".into(), placement: p }];
    assert!(h.state_mut().carry_out("Add", commands));
    h.run_steps(2);
    "twin".into()
}

/// L07: two stores by the same name are told apart, the one that's meant is opened, and the search can stay on a diagram.
#[test]
fn everything_is_found_with_where_it_is() {
    let mut h = example();
    let twin = twins(&mut h);
    show(&mut h, "Inside the shop");
    ask(&mut h);
    write(&mut h, "orders db");
    h.run_steps(2);
    let label = |place: &str| format!("Orders DB, Store, {place}");
    assert!(h.query_by_label(&label("Commerce / Shop")).is_some() && h.query_by_label(&label("Payments / Bank")).is_some());
    shot(&mut h, "138-two-stores");
    push(&mut h, &label("Payments / Bank"));
    h.run_steps(2);
    assert_eq!((h.state().diagram().unwrap().name.as_str(), h.state().selected_object().unwrap().id.as_str()), ("Inside the bank", twin.as_str()));
    // only on the diagram in front
    show(&mut h, "Inside the shop");
    ask(&mut h);
    push(&mut h, "Only on Inside the shop");
    write(&mut h, "orders db");
    h.run_steps(2);
    assert!(h.query_by_label(&label("Commerce / Shop")).is_some() && h.query_by_label(&label("Payments / Bank")).is_none());
    // with the keyboard, to its row in the table
    key(&mut h, Key::Enter, Modifiers::SHIFT);
    h.run_steps(3);
    assert!(h.state().dialog.is_none());
    assert_eq!(h.state().page(), Some(Page::Objects));
    // the words of what it's in help
    assert_eq!(hits(&h, "bank orders"), ["Orders DB | Payments / Bank"]);
    assert_eq!(hits(&h, "db orders").len(), 2);
    // a new name is found, and the old one isn't
    h.state_mut().rename_record(Kind::Object, &twin, "Ledger");
    assert_eq!((hits(&h, "orders db").len(), hits(&h, "ledger")), (1, vec!["Ledger | Payments / Bank".to_string()]));
    assert!(h.state_mut().carry_out("Delete", vec![Command::Delete { kind: Kind::Object, id: twin }]));
    assert!(hits(&h, "ledger").is_empty());
    undo(&mut h);
    assert_eq!(hits(&h, "ledger").len(), 1);
}

/// L07: every kind of thing leads to where it is.
#[test]
fn what_is_found_is_opened() {
    let mut h = example();
    let find = |h: &H, text: &str| {
        let s = h.state().session().unwrap();
        search(s.project(), s.model(), s.graph(), text, None).into_iter().next().unwrap().target
    };
    let t = find(&h, "Places orders");
    assert!(matches!(t, Target::Connection(_)));
    h.state_mut().go_to(&t, false);
    h.run_steps(2);
    assert_eq!((h.state().diagram().unwrap().name.as_str(), h.state().ed.selected.len()), ("Inside the shop", 1));
    let t = find(&h, "Support");
    assert!(matches!(t, Target::Diagram(_)), "{t:?}");
    h.state_mut().go_to(&t, false);
    assert_eq!(h.state().diagram().unwrap().name, "Support");
    // a step is chosen in its flow
    ask(&mut h);
    write(&mut h, "sold out");
    h.run_steps(2);
    shot(&mut h, "139-a-step-is-found");
    press(&mut h, Key::Enter);
    h.run_steps(3);
    let flow = model(&h).flows.values().find(|f| f.name == "Place an order").unwrap().clone();
    let step = flows::all(&flow.steps).into_iter().find(|s| s.title == "Says that it is sold out").unwrap().id.clone();
    assert_eq!(h.state().diagram().unwrap().name, "Inside the shop");
    assert_eq!(h.state().architecture.flows.chosen, Some(excalidraw_rs::architecture_ui::Chosen::Step(step)));
    // something that's on no diagram leads to its row
    let events = object(&h, "Order events").id.clone();
    h.state_mut().go_to(&Target::Object(events.clone()), false);
    h.run_steps(2);
    assert_eq!((h.state().page(), h.state().architecture.objects.table.chosen.one()), (Some(Page::Objects), Some(&events)));
    let t = find(&h, "payments");
    assert!(matches!(t, Target::Domain(_)));
    h.state_mut().go_to(&t, false);
    assert_eq!(h.state().page(), Some(Page::Diagrams));
    let _ = Search::default();
}

/// L07: what's only in a draft is found with the name of that.
#[test]
fn drafts_are_searched_too() {
    let mut p = excalidraw_rs::architecture_ui::example();
    let mut m = p.model.clone();
    let mut d = (**m.diagrams.values().find(|d| d.name == "Support").unwrap()).clone();
    d.name = "Support by chat".into();
    m.diagrams.insert(d.id.clone(), Arc::new(d));
    let base = Arc::new(p.model.clone());
    let draft = serde_json::json!({ "id": "draft", "name": "Chat", "baseRevision": 0, "revision": 1, "base": &*base, "model": m });
    p.drafts.push(serde_json::from_value(draft).unwrap());
    let g = Graph::new(&p.model);
    let found = search(&p, &p.model, &g, "support", None);
    let texts: Vec<String> = found.iter().filter(|h| h.record().0 == Kind::Diagram).map(|h| format!("{} | {}", h.name, h.place)).collect();
    assert_eq!(texts, ["Support | Commerce", "Support by chat | Chat / Commerce"], "those that are the same aren't there twice");
}

/// W10: the flows are listed with where they are and what leads to them, and what's told where can be followed.
#[test]
fn flows_are_listed() {
    let mut h = example();
    let id = |h: &H, name: &str| model(h).flows.values().find(|f| f.name == name).unwrap().id.clone();
    let (order, pay) = (id(&h, "Place an order"), id(&h, "Pay"));
    push(&mut h, "Flows");
    if h.state().page().is_none() {
        h.state_mut().turn_to(Page::Flows);
        h.run_steps(2);
    }
    assert!(h.query_by_label("2 in all").is_some());
    push(&mut h, "Place an order, flow");
    h.run_steps(4);
    shot(&mut h, "140-flow-index");
    assert!(h.query_by_label("Flows that lead here").is_some());
    // a copy leads there as well, and is counted once
    let m = model(&h);
    assert_eq!((leading_to(&m, &order).len(), led_to(&m.flows[&pay])), (1, vec![order.clone()]));
    let shop = object(&h, "Shop").id.clone();
    assert_eq!(told_in(&m, &shop).len(), 1);
    push(&mut h, "Pay, flow");
    push(&mut h, "Duplicate");
    let m = model(&h);
    assert_eq!((leading_to(&m, &order).len(), told_in(&m, &shop).len()), (2, 2));
    let copy = m.flows.values().find(|f| f.name == "Pay (copy)").unwrap().id.clone();
    assert!(h.state_mut().carry_out("Delete", vec![Command::Delete { kind: Kind::Flow, id: copy }]));
    let m = model(&h);
    assert_eq!((leading_to(&m, &order).len(), told_in(&m, &shop).len()), (1, 1));
    // by use, and by when they were changed
    let listed = |h: &H| ["Pay, flow", "Place an order, flow"].map(|l| h.query_by_label(l).is_some());
    choose(&mut h, "Filter by use", "Another flow leads to it");
    assert_eq!(listed(&h), [false, true]);
    choose(&mut h, "Filter by use", "No flow leads to it");
    assert_eq!(listed(&h), [true, false]);
    h.state_mut().architecture.flow_index.used = Used::Any;
    choose(&mut h, "Filter by when you changed it", "Today");
    assert_eq!(listed(&h), [false, false]);
    push(&mut h, "Show all");
    h.state_mut().rename_record(Kind::Flow, &pay, "Pay by card");
    choose(&mut h, "Filter by when you changed it", "Today");
    assert!(h.query_by_label("Pay by card, flow").is_some() && !listed(&h)[1], "as in the overview");
    h.state_mut().architecture.flow_index.changed = Range::All;
    // most steps first
    push(&mut h, "Sort by Steps");
    let y = |h: &H, l: &str| h.get_by_label(l).rect().top();
    assert!(y(&h, "Place an order, flow") < y(&h, "Pay by card, flow"));
    push(&mut h, "Pay by card, flow");
    push(&mut h, "Pin Pay by card");
    push(&mut h, "Overview");
    h.run_steps(3);
    assert!(h.query_by_label("Pinned: Pay by card, 4 steps").is_some());
    assert!(h.query_by_label("Changed last: Pay by card, today").is_some());
    shot(&mut h, "141-flows-in-the-overview");
    push(&mut h, "Pinned: Pay by card, 4 steps");
    assert_eq!((h.state().diagram().unwrap().name.as_str(), h.state().architecture.flows.editing.as_ref()), ("Business", Some(&pay)));
    // deleted, it's in none of these any more
    assert!(h.state_mut().carry_out("Delete", vec![Command::Delete { kind: Kind::Flow, id: pay }]));
    push(&mut h, "Overview");
    h.run_steps(3);
    assert!(h.query_by_label_contains("Pay by card").is_none());
}

/// W10: an object leads to the step that tells of it.
#[test]
fn objects_lead_to_their_flows() {
    let mut h = example();
    // the side is long
    h.set_size(vec2(1500.0, 1400.0));
    let db = object(&h, "Orders DB").id.clone();
    h.state_mut().show_row(Kind::Object, &db);
    h.run_steps(3);
    assert!(h.query_by_label("Flows that tell of it").is_some());
    push(&mut h, "Place an order");
    h.run_steps(2);
    let chosen = h.state().architecture.flows.chosen.clone();
    let m = model(&h);
    let f = m.flows.values().find(|f| f.name == "Place an order").unwrap();
    let step = flows::all(&f.steps).into_iter().find(|s| s.title == "Stores the order").unwrap().id.clone();
    assert_eq!(chosen, Some(excalidraw_rs::architecture_ui::Chosen::Step(step)));
}

fn choose(h: &mut H, label: &str, what: &str) {
    push(h, label);
    h.run_steps(2);
    push(h, what);
    h.run_steps(2);
}
