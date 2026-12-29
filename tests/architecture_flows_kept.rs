//! What becomes of flows when the diagrams and the model under them are changed.

mod support;
use excalidraw_rs::architecture::flows;
use support::*;

fn step(id: &str, title: &str, kind: StepKind) -> Step {
    Step { id: id.into(), title: title.into(), detail: String::new(), kind, extra: Default::default() }
}

/// Shop pays Bank, told on both diagrams: on Business in a path inside of a path, with an answer.
fn told() -> H {
    let mut h = two_views(None);
    let (shop, bank) = (object(&h, "Shop").id.clone(), object(&h, "Bank").id.clone());
    let c = model(&h).connections.keys().next().unwrap().clone();
    let pay = |id: &str, back: bool| {
        let (a, b) = if back { (&bank, &shop) } else { (&shop, &bank) };
        step(id, if back { "Thanks" } else { "Pays" }, StepKind::Message { connection: Some(c.clone()), from: Some(a.clone()), to: Some(b.clone()), response: back })
    };
    let path = |id: &str, steps| excalidraw_rs::architecture::Path { id: id.into(), name: id.into(), steps, extra: Default::default() };
    let inner = step("inner", "Sure?", StepKind::Parallel { paths: vec![path("x", vec![pay("deep", false), pay("answer", true)]), path("y", vec![])] });
    let outer = step("outer", "Enough?", StepKind::Alternate { paths: vec![path("yes", vec![inner]), path("no", vec![])] });
    let steps = vec![step("first", "Looks", StepKind::Process { object: Some(shop.clone()) }), outer];
    let flow = |id: &str, name: &str, d: &str, steps| Command::Put { record: Record::Flow(Arc::new(Flow { id: id.into(), name: name.into(), diagram: d.into(), steps, ..Default::default() })) };
    let (business, support) = (diagram(&h, "Business").id.clone(), diagram(&h, "Support").id.clone());
    let commands = vec![flow("buy", "Buy", &business, steps), flow("help", "Help", &support, vec![pay("alone", false)])];
    assert!(h.state_mut().carry_out("Tell", commands));
    double_click(&mut h, (480.0, 620.0).into());
    write(&mut h, "Broker");
    press(&mut h, Key::Enter);
    press(&mut h, Key::Escape);
    h
}

fn asked(h: &H) -> Vec<String> {
    match &h.state().dialog {
        Some(Dialog::Architecture(ArchitectureDialog::Mend(q))) => q.harms.iter().map(|x| format!("{} {}", x.flow, x.number)).collect(),
        _ => vec![],
    }
}

/// W11: moving the end of a connection shows all steps along it, in all flows, and they can go with it.
#[test]
fn steps_go_along_with_their_connection() {
    let mut h = told();
    let was = model(&h);
    let broker = object(&h, "Broker").id.clone();
    let move_end = |h: &mut H| {
        select_line(h, "Pays");
        let end = excalidraw_rs::editor::global_points(&h.state().ed.selection()[0]).last().copied().unwrap();
        let (from, to) = (h.state().canvas.to_screen(end), spot(h, "Broker", 0.5, 0.3));
        drag(h, from, to);
        press(h, Key::Enter);
        h.run_steps(2);
    };
    move_end(&mut h);
    assert_eq!(asked(&h), ["buy 2a.1a.1", "buy 2a.1a.2", "help 1"], "on Support it has nowhere to go");
    shot(&mut h, "131-flows-need-this");
    push(&mut h, "Cancel");
    assert_eq!(model(&h), was);
    move_end(&mut h);
    push(&mut h, "Do it");
    let m = model(&h);
    let f = &m.flows["buy"];
    let ends = |id: &str| match &flows::step(&f.steps, id).unwrap().kind {
        StepKind::Message { from, to, response, .. } => (m.name_of(Kind::Object, from.as_ref().unwrap()), m.name_of(Kind::Object, to.as_ref().unwrap()), *response),
        _ => panic!(),
    };
    assert_eq!(ends("deep"), ("Shop".into(), "Broker".into(), false));
    assert_eq!(ends("answer"), ("Broker".into(), "Shop".into(), true), "the answer still goes back");
    assert!(flows::troubles(&m, f).is_empty());
    assert_eq!(flows::troubles(&m, &m.flows["help"]).len(), 1, "that one asks to be mended");
    assert_eq!(m.connections.values().next().unwrap().to, broker);
    // it's told as before
    h.state_mut().play_flow("buy", Some("deep"));
    h.run_steps(3);
    assert!(h.state().is_playing());
    press(&mut h, Key::ArrowRight);
    assert_eq!(h.state().told_step().unwrap().title, "Thanks");
    h.state_mut().stop_flow(true);
    h.run_steps(2);
    undo(&mut h);
    assert_eq!(model(&h), was, "with the flows, in one step");
    key(&mut h, Key::Y, CTRL);
    assert_eq!(model(&h), m);
}

/// W11: taking something off, deleting it and moving it are asked about, and nothing else is.
#[test]
fn what_flows_need_isnt_taken_away_unasked() {
    let mut h = told();
    let was = model(&h);
    select(&mut h, "Bank");
    press(&mut h, Key::Delete);
    assert_eq!(asked(&h).len(), 2, "{:?}", asked(&h));
    assert!(placed(&h, "Business", "Bank").is_some(), "it's still there meanwhile");
    push(&mut h, "Cancel");
    assert_eq!(model(&h), was);
    // taken off with the steps left as they are, and put back
    select(&mut h, "Bank");
    press(&mut h, Key::Delete);
    push(&mut h, "Leave them, to be mended later");
    push(&mut h, "Do it");
    assert!(placed(&h, "Business", "Bank").is_none());
    let m = model(&h);
    assert_eq!(flows::troubles(&m, &m.flows["buy"]).len(), 2);
    undo(&mut h);
    // deleted, with the steps taken out
    let bank = object(&h, "Bank").id.clone();
    h.state_mut().ask_delete(Kind::Object, &bank);
    h.run_steps(2);
    push(&mut h, "Delete everywhere");
    h.run_steps(2);
    assert_eq!(asked(&h).len(), 3);
    push(&mut h, "Take these steps out");
    push(&mut h, "Do it");
    let m = model(&h);
    assert!(!m.objects.contains_key(&bank));
    assert!(m.flows["help"].steps.is_empty() && flows::step(&m.flows["buy"].steps, "deep").is_none());
    assert!(flows::step(&m.flows["buy"].steps, "inner").is_some(), "the rest stays");
    undo(&mut h);
    assert_eq!(model(&h), was);
    // nothing depends on Broker
    select(&mut h, "Broker");
    press(&mut h, Key::Delete);
    assert!(h.state().dialog.is_none() && placed(&h, "Business", "Broker").is_none());
    undo(&mut h);
    // moving a box isn't anything
    let from = spot(&h, "Bank", 0.5, 0.9);
    drag(&mut h, from, from + vec2(0.0, 60.0));
    assert!(h.state().dialog.is_none());
}

/// W11: a copy of a diagram has its flows too, about the same things.
#[test]
fn flows_are_copied_with_their_diagram() {
    let mut h = told();
    push(&mut h, "Diagrams");
    push(&mut h, "More for Business");
    push(&mut h, "Duplicate");
    let m = model(&h);
    let d = diagram(&h, "Business 2");
    let f = m.flows.values().find(|f| f.diagram == d.id).unwrap();
    assert_eq!((f.name.as_str(), flows::all(&f.steps).len()), ("Buy", flows::all(&m.flows["buy"].steps).len()));
    assert!(flows::troubles(&m, f).is_empty());
    assert!(flows::all(&f.steps).iter().all(|s| flows::step(&m.flows["buy"].steps, &s.id).is_none()), "with ids of their own");
}
