//! More about diagrams of architecture projects: what lines go through, groups, copies and the like.

mod support;
use support::*;

/// Chooses something from a list with a search.
fn choose(h: &mut H, label: &str, search: &str) {
    let r = h.get_by_role_and_label(egui::accesskit::Role::ComboBox, label).rect();
    click(h, r.center());
    write(h, search);
    press(h, Key::Enter);
}

fn painted(h: &H, text: &str) -> usize {
    h.state().ed.elements().iter().filter(|e| e.source_text() == text).count()
}

/// D07: what a connection goes through is one object, named on every line that goes through it.
#[test]
fn connections_go_through_something() {
    let mut h = two_views(None);
    double_click(&mut h, (400.0, 620.0).into());
    write(&mut h, "Payments topic");
    press(&mut h, Key::Enter);
    let topic = object(&h, "Payments topic").id.clone();
    let edges = diagram(&h, "Business").edges.len();
    select_line(&mut h, "Pays");
    choose(&mut h, "Goes through", "topic");
    let c = model(&h).connections.values().next().unwrap().clone();
    assert_eq!(c.via.as_ref(), Some(&topic));
    assert_eq!((model(&h).connections.len(), diagram(&h, "Business").edges.len()), (1, edges), "no lines are made up");
    assert_eq!(painted(&h, "via Payments topic"), 1);
    shot(&mut h, "41-via");
    // the badge leads to it
    push(&mut h, "Goes through Payments topic");
    push(&mut h, "Select it");
    assert_eq!(h.state().selected_object().unwrap().id, topic);
    retype(&mut h, "Name", "Payment events");
    press(&mut h, Key::Enter);
    assert_eq!(painted(&h, "via Payment events"), 1);
    show(&mut h, "Support");
    assert_eq!(painted(&h, "via Payment events"), 1, "it's the same on every diagram");
    show(&mut h, "Business");
    // it can be taken off, but the badge stays
    select(&mut h, "Payment events");
    press(&mut h, Key::Delete);
    assert_eq!(painted(&h, "via Payment events"), 1);
    // deleting it tells what went through it
    h.state_mut().ask_delete(Kind::Object, &topic);
    let Some(Dialog::Architecture(ArchitectureDialog::Delete { gone, .. })) = &h.state().dialog else { panic!("it asks") };
    assert_eq!(*gone, [("No longer goes through it".to_string(), vec!["Pays".to_string()])]);
    h.run_steps(2);
    shot(&mut h, "42-via-deleted");
    push(&mut h, "Delete everywhere");
    assert_eq!(model(&h).connections.values().next().unwrap().via, None);
    undo(&mut h);
    assert_eq!(model(&h).connections.values().next().unwrap().via.as_ref(), Some(&topic));
    // something that isn't there is refused
    let f = serde_json::json!({ "via": "nowhere" }).as_object().unwrap().clone();
    assert!(!h.state_mut().carry_out("x", vec![Command::Patch { kind: Kind::Connection, id: c.id.clone(), fields: f }]));
}

/// Several objects or connections at once.
#[test]
fn several_are_changed_at_once() {
    let mut h = two_views(None);
    key(&mut h, Key::A, CTRL);
    assert_eq!(h.state().selected_parts().0.len(), 2);
    let r = h.get_by_role_and_label(egui::accesskit::Role::ComboBox, "Status").rect();
    click(&mut h, r.center());
    push(&mut h, "Future");
    let m = model(&h);
    assert!(m.objects.values().filter(|o| o.kind != ObjectKind::Root).all(|o| o.status == Status::Future));
    assert!(m.connections.values().all(|c| c.status == Status::Future));
    undo(&mut h);
    assert!(model(&h).objects.values().all(|o| o.status == Status::Live), "it's one step");
}

/// D04: a duplicate is another object, and pasting shows the same one.
#[test]
fn duplicates_are_objects_of_their_own() {
    let mut h = two_views(None);
    let was = model(&h);
    key(&mut h, Key::A, CTRL);
    key(&mut h, Key::D, CTRL);
    let m = model(&h);
    assert_eq!((m.objects.len(), m.connections.len()), (was.objects.len() + 2, 2), "with the line between them");
    let (shop2, bank2) = (object(&h, "Shop 2"), object(&h, "Bank 2"));
    let new = m.connections.values().find(|c| !was.connections.contains_key(&c.id)).unwrap();
    assert_eq!((&new.from, &new.to, new.name.as_str()), (&shop2.id, &bank2.id, "Pays"));
    assert!(bank2.external, "all that's known is copied");
    let (a, b) = (placed(&h, "Business", "Shop").unwrap(), placed(&h, "Business", "Shop 2").unwrap());
    assert_eq!((b.x - a.x, b.y - a.y), (40.0, 40.0));
    press(&mut h, Key::Escape);
    shot(&mut h, "43-duplicated");
    // they have nothing to do with each other
    let shop2 = shop2.id.clone();
    h.state_mut().rename_record(Kind::Object, &shop2, "Kiosk");
    assert_eq!(object(&h, "Kiosk").id, shop2);
    assert_eq!(object(&h, "Shop").id, a.object);
    undo(&mut h);
    undo(&mut h);
    assert_eq!(model(&h), was, "all of it is one step");
    // dragged with Alt
    select(&mut h, "Bank");
    let p = spot(&h, "Bank", 0.5, 0.9);
    let alt = Modifiers::ALT;
    pause(&mut h);
    h.event(Event::PointerMoved(p));
    h.step();
    button(&mut h, p, true, alt);
    for i in 1..=5 {
        h.event(Event::ModifiersChanged(alt));
        h.event(Event::PointerMoved(p + vec2(0.0, 50.0 * i as f32)));
        h.step();
    }
    button(&mut h, p + vec2(0.0, 250.0), false, alt);
    h.run_steps(3);
    let (a, b) = (placed(&h, "Business", "Bank").unwrap(), placed(&h, "Business", "Bank 2").unwrap());
    assert_eq!((a.x, a.y, b.y), (was_at(&was, "Bank").0, was_at(&was, "Bank").1, a.y + 250.0));
    // in another project it's only drawn, with nothing that leads back
    let text = h.state().ed.selection_scene().to_clipboard();
    h.state_mut().new_project("Other", "Main", "Context");
    h.run_steps(3);
    h.event(Event::Paste(text));
    h.run_steps(3);
    assert_eq!(model(&h).objects.len(), 1);
    assert!(diagram(&h, "Context").drawing.iter().all(|e| e.custom("excalipanel").is_none()));
}

fn was_at(m: &Model, name: &str) -> (f64, f64) {
    let o = m.objects.values().find(|o| o.name == name).unwrap();
    let d = m.diagrams.values().find(|d| d.name == "Business").unwrap();
    let p = d.placements.values().find(|p| p.object == o.id).unwrap();
    (p.x, p.y)
}

/// Shop with Web and API in it, and Bank with Ledger. Web calls API, API posts to Ledger, and Shop pays Bank.
fn deeper() -> H {
    let mut h = two_views(None);
    let (shop, bank) = (object(&h, "Shop"), object(&h, "Bank"));
    let app = |id: &str, name: &str, parent: &Object| {
        let o = Object { id: id.into(), name: name.into(), kind: ObjectKind::App, parent: Some(parent.id.clone()), domain: parent.domain.clone(), ..Default::default() };
        Command::Put { record: Record::Object(Arc::new(o)) }
    };
    let line = |id: &str, name: &str, from: &str, to: &str| {
        let c = Connection { id: id.into(), name: name.into(), from: from.into(), to: to.into(), ..Default::default() };
        Command::Put { record: Record::Connection(Arc::new(c)) }
    };
    let inside = Diagram { id: "inside".into(), name: "Inside".into(), level: Level::App, scope: shop.id.clone(), ..Default::default() };
    let c = vec![
        app("web", "Web", &shop),
        app("api", "API", &shop),
        app("ledger", "Ledger", &bank),
        app("mail", "Mail", &bank),
        line("calls", "Calls", "web", "api"),
        line("posts", "Posts", "api", "ledger"),
        line("notifies", "Notifies", "ledger", "mail"),
        Command::Put { record: Record::Diagram(Arc::new(inside)) },
    ];
    assert!(h.state_mut().carry_out("Fill", c));
    h.run_steps(3);
    h
}

/// D05: moving and converting keep what can be kept, say what can't, and stop where something is in the way.
#[test]
fn kinds_and_parents_change_safely() {
    let mut h = deeper();
    let c = |d: &str, id: &str, o: &str, x: f64| Command::Place {
        diagram: d.into(),
        placement: Placement { id: id.into(), object: o.into(), x, y: 100.0, width: 200.0, height: 120.0, ..Default::default() },
    };
    assert!(h.state_mut().carry_out("Place", vec![c("inside", "p-api", "api", 0.0), c("inside", "p-ledger", "ledger", 400.0)]));
    let show = EdgeView { id: "e-posts".into(), connection: "posts".into(), from: "p-api".into(), to: "p-ledger".into(), ..Default::default() };
    assert!(h.state_mut().carry_out("Show", vec![Command::Show { diagram: "inside".into(), edge: show }]));
    // an app keeps its id, its connections and its places
    let bank = object(&h, "Bank").id.clone();
    h.state_mut().move_object("api", &bank);
    let m = model(&h);
    assert_eq!(m.objects["api"].parent.as_ref(), Some(&bank));
    assert_eq!((m.connections["calls"].to.as_str(), m.connections["posts"].from.as_str()), ("api", "api"));
    assert!(m.diagrams["inside"].edges.contains_key("e-posts") && m.diagrams["inside"].placements.contains_key("p-api"));
    undo(&mut h);

    // what's inside is in the way
    let was = model(&h);
    select(&mut h, "Shop");
    let r = h.get_by_role_and_label(egui::accesskit::Role::ComboBox, "Type").rect();
    click(&mut h, r.center());
    let all: Vec<Pos2> = h.get_all_by_label("Actor").map(|n| n.rect().center()).collect();
    let p = all.into_iter().find(|p| p.x > r.left() && p.y > r.top()).unwrap();
    click(&mut h, p);
    let Some(Dialog::Architecture(ArchitectureDialog::Plan(a))) = &h.state().dialog else { panic!("it says why not") };
    assert!(a.plan.blocked.len() >= 2, "{:?}", a.plan.blocked);
    shot(&mut h, "44-cant-convert");
    push(&mut h, "Do it");
    assert_eq!(model(&h), was);
    push(&mut h, "Cancel");

    // a store that's an app from now on stays where it is, and one that's a component goes into something
    h.state_mut().change_kind("mail", ObjectKind::Store);
    assert_eq!(model(&h).objects["mail"].kind, ObjectKind::Store);
    h.state_mut().change_kind("api", ObjectKind::Component);
    h.run_steps(3);
    choose(&mut h, "Part of", "web");
    let Some(Dialog::Architecture(ArchitectureDialog::Plan(a))) = &h.state().dialog else { panic!("it asks") };
    // it's connected to Web, which it can't be in then
    assert!(!a.plan.blocked.is_empty());
    choose(&mut h, "Part of", "ledger");
    push(&mut h, "Cancel");
    // on a diagram of apps there's no place for a component
    let plan = convert(&model(&h), "ledger", ObjectKind::Component, Some("web"), 1);
    assert!(plan.blocked.is_empty(), "{:?}", plan.blocked);
    assert_eq!(plan.effects, [Effect::TakenOff("Ledger".into(), "Inside".into())]);
    h.state_mut().change_kind("ledger", ObjectKind::Component);
    h.run_steps(3);
    choose(&mut h, "Part of", "web");
    shot(&mut h, "45-convert");
    push(&mut h, "Do it");
    let m = model(&h);
    assert_eq!((m.objects["ledger"].kind, m.objects["ledger"].parent.as_deref()), (ObjectKind::Component, Some("web")));
    assert!(!m.diagrams["inside"].placements.contains_key("p-ledger"));
    assert!(m.connections.contains_key("posts"));
    undo(&mut h);
    assert!(model(&h).diagrams["inside"].placements.contains_key("p-ledger"), "one step");
}

/// D06: an end that's dragged elsewhere moves the connection everywhere, or makes another one.
#[test]
fn ends_of_lines_are_moved() {
    let mut h = two_views(None);
    double_click(&mut h, (480.0, 620.0).into());
    write(&mut h, "Broker");
    press(&mut h, Key::Enter);
    let was = model(&h);
    let pays = was.connections.values().next().unwrap().clone();
    let broker = object(&h, "Broker").id.clone();
    let move_end = |h: &mut H| {
        select_line(h, "Pays");
        let e = h.state().ed.selection()[0].clone();
        let end = excalidraw_rs::editor::global_points(&e).last().copied().unwrap();
        let from = h.state().canvas.to_screen(end);
        let to = spot(h, "Broker", 0.5, 0.3);
        drag(h, from, to);
        assert!(h.state().architecture.chooser.is_some(), "it asks");
    };
    // given up
    move_end(&mut h);
    shot(&mut h, "46-move-end");
    press(&mut h, Key::Escape);
    assert_eq!(model(&h), was);
    // another one, and the first stays as it was
    move_end(&mut h);
    push(&mut h, "New connection “Pays”");
    let m = model(&h);
    assert_eq!(m.connections.len(), 2);
    assert_eq!(m.connections[&pays.id], pays);
    let new = m.connections.values().find(|c| c.id != pays.id).unwrap();
    assert_eq!((new.name.as_str(), &new.to), ("Pays", &broker));
    let on = |m: &Model, d: &str, c: &str| m.diagrams.values().find(|x| x.name == d).unwrap().edges.values().any(|e| e.connection == c);
    assert!(on(&m, "Support", &pays.id) && !on(&m, "Business", &pays.id));
    undo(&mut h);
    // the same one everywhere. Broker isn't on Support, and isn't put there for it
    move_end(&mut h);
    press(&mut h, Key::Enter);
    let m = model(&h);
    assert_eq!((m.connections.len(), &m.connections[&pays.id].to), (1, &broker));
    assert!(on(&m, "Business", &pays.id) && !on(&m, "Support", &pays.id));
    assert_eq!(m.diagrams.values().find(|d| d.name == "Support").unwrap().placements.len(), 2);
    undo(&mut h);
    assert_eq!(model(&h), was);
}

/// D08: connections between things inside are shown between what they're in, if that's wanted.
#[test]
fn lower_connections_are_shown_on_demand() {
    let mut h = deeper();
    let (shop, bank) = (object(&h, "Shop").id.clone(), object(&h, "Bank").id.clone());
    let counts = |h: &H, o: &str| {
        let s = h.state().session().unwrap();
        s.model().counts(s.graph(), o)
    };
    assert_eq!(counts(&h, &shop), Counts { direct: 1, lower: 1 }, "what's between its own parts doesn't count");
    push(&mut h, "Connections on this diagram");
    shot(&mut h, "47-lower-connections");
    push(&mut h, "Show all inside");
    press(&mut h, Key::Escape);
    let e = diagram(&h, "Business").edges.values().find(|e| e.connection == "posts").unwrap().clone();
    let at = |h: &H, n: &str| placed(h, "Business", n).unwrap().id;
    assert!(e.lower && e.from == at(&h, "Shop") && e.to == at(&h, "Bank"));
    assert_eq!(diagram(&h, "Support").edges.len(), 1, "it's only on this one");
    assert_eq!(counts(&h, &shop).direct, 1);
    assert_eq!(painted(&h, "API to Ledger"), 1, "it says what it's between");
    shot(&mut h, "48-lower-shown");
    // when it starts somewhere else, so does its line
    let broker = Object { id: "broker".into(), name: "Broker".into(), parent: object(&h, "Shop").parent.clone(), domain: object(&h, "Shop").domain.clone(), ..Default::default() };
    let place = Placement { id: "p-broker".into(), object: "broker".into(), x: 300.0, y: 500.0, width: 200.0, height: 120.0, ..Default::default() };
    let c = vec![Command::Put { record: Record::Object(Arc::new(broker)) }, Command::Place { diagram: diagram(&h, "Business").id.clone(), placement: place }];
    assert!(h.state_mut().carry_out("Add Broker", c));
    let plan = retarget(&model(&h), "posts", "broker", "ledger", 1);
    assert!(plan.blocked.is_empty());
    assert!(h.state_mut().carry_out("Move", plan.commands));
    let e = diagram(&h, "Business").edges.values().find(|e| e.connection == "posts").unwrap().clone();
    assert_eq!((e.from.as_str(), e.lower), ("p-broker", true));
    assert_eq!(counts(&h, &bank).direct, 1);
    // hidden again
    push(&mut h, "Connections on this diagram");
    push(&mut h, "Hide all inside");
    assert_eq!(diagram(&h, "Business").edges.len(), 1);
    assert!(model(&h).connections.contains_key("posts"));
}

/// D09: an object of another place is opened to show what's in it, and closed again.
#[test]
fn objects_are_opened_on_a_diagram() {
    let mut h = deeper();
    show(&mut h, "Inside");
    let p = |id: &str, o: &str, x: f64, y: f64| Command::Place {
        diagram: "inside".into(),
        placement: Placement { id: id.into(), object: o.into(), x, y, width: 240.0, height: 150.0, ..Default::default() },
    };
    let bank = object(&h, "Bank").id.clone();
    assert!(h.state_mut().carry_out("Place", vec![p("p-api", "api", 60.0, 180.0), p("p-bank", &bank, 420.0, 180.0)]));
    h.run_steps(3);
    // the line goes to Bank as a whole
    push(&mut h, "Connections on this diagram");
    push(&mut h, "Show all inside");
    press(&mut h, Key::Escape);
    let edges = |h: &H| model(h).diagrams["inside"].edges.values().map(|e| (e.connection.clone(), e.to.clone(), e.lower)).collect::<Vec<_>>();
    assert_eq!(edges(&h), [("posts".to_string(), "p-bank".to_string(), true)]);
    h.state_mut().toggle_open("p-bank");
    h.state_mut().canvas.set_view(([0.0, 0.0], 0.9));
    h.run_steps(3);
    let d = |h: &H| model(h).diagrams["inside"].clone();
    let ledger = d(&h).placements.values().find(|p| p.object == "ledger").unwrap().clone();
    assert_eq!(model(&h).objects["ledger"].parent.as_ref(), Some(&bank), "nothing was moved for it");
    let mut now = edges(&h);
    now.sort();
    assert_eq!(now.len(), 2, "posts, and what's between the parts of Bank");
    assert!(now.contains(&("posts".into(), ledger.id.clone(), false)));
    press(&mut h, Key::Escape);
    shot(&mut h, "49-opened");
    // it can be laid out, and the frame goes along
    let frame = d(&h).placements["p-bank"].clone();
    let from = spot(&h, "Ledger", 0.5, 0.9);
    drag(&mut h, from, from + vec2(0.0, 180.0));
    let grown = d(&h).placements["p-bank"].clone();
    assert!(grown.height > frame.height + 100.0);
    let open = d(&h);
    h.state_mut().toggle_open("p-bank");
    assert_eq!(edges(&h), [("posts".to_string(), "p-bank".to_string(), true)]);
    let p = &d(&h).placements["p-bank"];
    assert_eq!((p.width, p.height, d(&h).placements.len()), (240.0, 150.0, 2));
    h.run_steps(2);
    shot(&mut h, "50-closed-again");
    h.state_mut().toggle_open("p-bank");
    let again = d(&h);
    assert_eq!(again.placements.keys().collect::<Vec<_>>(), open.placements.keys().collect::<Vec<_>>());
    for (id, p) in &open.placements {
        let n = &again.placements[id];
        assert_eq!((n.x, n.y, n.width, n.height), (p.x, p.y, p.width, p.height), "{id} is where it was");
    }
    assert_eq!(again.edges, open.edges);
    assert!(model(&h).problems().is_empty());
}

/// D10 and D11: groups go around what's in them, on each diagram for itself.
#[test]
fn groups_go_around_their_members() {
    let mut h = two_views(None);
    show(&mut h, "Business");
    key(&mut h, Key::A, CTRL);
    choose(&mut h, "Add to a group", "Payments");
    let group = object(&h, "Payments");
    assert_eq!(group.kind, ObjectKind::Group);
    assert!(object(&h, "Shop").groups.contains(&group.id) && object(&h, "Bank").groups.contains(&group.id));
    let fits = |h: &H, on: &str, g: &str, o: &str| {
        let (g, o) = (placed(h, on, g).unwrap(), placed(h, on, o).unwrap());
        g.x < o.x && g.y < o.y && g.x + g.width > o.x + o.width && g.y + g.height > o.y + o.height
    };
    assert!(fits(&h, "Business", "Payments", "Shop") && fits(&h, "Business", "Payments", "Bank"));
    assert!(placed(&h, "Support", "Payments").is_none(), "only on this diagram");
    // one that's also in another, which has a line of its own
    press(&mut h, Key::Escape);
    select(&mut h, "Bank");
    shot(&mut h, "x1");
    choose(&mut h, "Add to a group", "Region");
    let (a, b) = (placed(&h, "Business", "Payments").unwrap(), placed(&h, "Business", "Region").unwrap());
    assert!((a.x + a.width - b.x - b.width).abs() > 10.0 && (a.y - b.y).abs() > 10.0, "{a:?} {b:?}");
    press(&mut h, Key::Escape);
    shot(&mut h, "51-groups");
    // on Support too, with places of its own
    let support = diagram(&h, "Support").id.clone();
    let p = Placement { id: "g".into(), object: group.id.clone(), x: 0.0, y: 0.0, width: 100.0, height: 100.0, ..Default::default() };
    assert!(h.state_mut().carry_out("Add", vec![Command::Place { diagram: support, placement: p }]));
    assert!(fits(&h, "Support", "Payments", "Shop") && fits(&h, "Support", "Payments", "Bank"));
    let other = diagram(&h, "Support");
    let from = spot(&h, "Bank", 0.5, 0.9);
    drag(&mut h, from, from + vec2(0.0, 200.0));
    assert!(fits(&h, "Business", "Payments", "Bank") && fits(&h, "Business", "Region", "Bank"));
    assert_eq!(diagram(&h, "Support"), other);
    // dragging the frame takes them along
    let (shop, frame) = (placed(&h, "Business", "Shop").unwrap(), placed(&h, "Business", "Payments").unwrap());
    let corner = h.state().canvas.to_screen([frame.x + 60.0, frame.y]);
    drag(&mut h, corner, corner + vec2(50.0, 40.0));
    let now = placed(&h, "Business", "Shop").unwrap();
    assert_eq!((now.x - shop.x, now.y - shop.y), (50.0, 40.0));
    // one in the other, but not round and round
    let region = object(&h, "Region").id.clone();
    let within = |id: &str, to: &str| Command::Patch { kind: Kind::Object, id: id.into(), fields: serde_json::json!({ "groupParent": to }).as_object().unwrap().clone() };
    assert!(h.state_mut().carry_out("Nest", vec![within(&region, &group.id)]));
    let (a, b) = (placed(&h, "Business", "Payments").unwrap(), placed(&h, "Business", "Region").unwrap());
    assert!(a.x + a.width > b.x + b.width && a.y + a.height > b.y + b.height, "the outer one goes around the inner one");
    let was = model(&h);
    assert!(!h.state_mut().carry_out("Loop", vec![within(&group.id, &region)]));
    assert_eq!(model(&h), was);
    press(&mut h, Key::Escape);
    h.state_mut().toast = None;
    shot(&mut h, "52-nested-groups");
    // the last one leaves, and the frame stays as it was
    let frame = placed(&h, "Business", "Region").unwrap();
    select(&mut h, "Bank");
    // the side is long
    h.set_size(vec2(1280.0, 1600.0));
    h.run_steps(2);
    push(&mut h, "Take out of Region");
    let left = placed(&h, "Business", "Region").unwrap();
    assert!(!object(&h, "Bank").groups.contains(&region));
    assert_eq!((left.x, left.y, left.width, left.height), (frame.x, frame.y, frame.width, frame.height));
    // and can be sized by hand now
    let id = left.id.clone();
    h.state_mut().ed.edit(&id, |e| e.width = 150.0);
    h.run_steps(3);
    assert_eq!(placed(&h, "Business", "Region").unwrap().width, 150.0);
    // without the group its members are still there
    assert!(h.state_mut().carry_out("Delete", vec![Command::Delete { kind: Kind::Object, id: group.id.clone() }]));
    let m = model(&h);
    assert!(m.objects.values().any(|o| o.name == "Shop" && o.groups.is_empty()) && m.objects.contains_key(&region));
}

/// Uses the menu of a diagram's card.
fn on_card(h: &mut H, name: &str, entry: &str) {
    push(h, &format!("More for {name}"));
    push(h, entry);
}

/// The names of the diagrams of a scope, the first one first.
fn listed(h: &H, scope: &str) -> Vec<String> {
    let s = h.state().session().unwrap();
    s.graph().diagrams(scope).iter().map(|d| s.model().diagrams[d].name.clone()).collect()
}

/// D01: diagrams are found, named, put in order and in groups.
#[test]
fn diagrams_are_managed_on_a_page() {
    let mut h = two_views(None);
    let root = diagram(&h, "Business").scope.clone();
    push(&mut h, "Diagrams");
    assert_eq!(h.state().page(), Some(Page::Diagrams));
    on_card(&mut h, "Business", "Name and description…");
    let r = h.get_by_role_and_label(egui::accesskit::Role::MultilineTextInput, "Description").rect();
    click(&mut h, r.center());
    write(&mut h, "How the shop makes money");
    push(&mut h, "Save");
    assert_eq!(diagram(&h, "Business").description, "How the shop makes money");
    on_card(&mut h, "Support", "Put in a new group…");
    write(&mut h, "Operations");
    press(&mut h, Key::Enter);
    let group = model(&h).diagram_groups.values().next().unwrap().clone();
    assert_eq!(diagram(&h, "Support").group.as_ref(), Some(&group.id));
    h.run_steps(10);
    shot(&mut h, "53-diagrams");
    // the order is what decides where going into it leads
    assert_eq!(listed(&h, &root), ["Business", "Support"]);
    let at = |h: &H, n: &str| {
        let all: Vec<Pos2> = h.get_all_by_label(n).map(|n| n.rect().center()).collect();
        all.into_iter().find(|p| p.x < 1100.0 && p.y > 150.0).unwrap()
    };
    let (a, b) = (at(&h, "Support"), at(&h, "Business"));
    drag(&mut h, a, b);
    assert_eq!(listed(&h, &root), ["Support", "Business"]);
    assert_eq!(h.state().page(), Some(Page::Diagrams), "dragging doesn't open it");
    undo(&mut h);
    assert_eq!(listed(&h, &root), ["Business", "Support"]);
    // a search finds those in a group and those in none
    for (what, there) in [("supp", "Support"), ("money", "Business"), ("operat", "Support")] {
        click(&mut h, (160.0, 141.0).into());
        key(&mut h, Key::A, CTRL);
        write(&mut h, what);
        assert_eq!(h.query_all_by_label(&format!("More for {there}")).count(), 1, "{what}");
        let other = if there == "Support" { "Business" } else { "Support" };
        assert_eq!(h.query_all_by_label(&format!("More for {other}")).count(), 0, "{what}");
    }
    push(&mut h, "Clear search");
    // deleting a group leaves what's in it
    push(&mut h, "Delete the group Operations");
    shot(&mut h, "54-delete-group");
    push(&mut h, "Delete everywhere");
    assert!(model(&h).diagram_groups.is_empty());
    assert_eq!(diagram(&h, "Support").group, None);
    assert_eq!(model(&h).diagrams.len(), 2);
    let p = at(&h, "Support");
    click(&mut h, p);
    assert_eq!((h.state().page(), h.state().diagram().unwrap().name.as_str()), (None, "Support"));
}

/// D02: a copy has the same objects in places of its own, and a diagram only moves to where it fits.
#[test]
fn diagrams_are_copied_and_moved() {
    let mut h = deeper();
    push(&mut h, "Diagrams");
    on_card(&mut h, "Business", "Duplicate");
    let (a, b) = (diagram(&h, "Business"), diagram(&h, "Business 2"));
    let places = |d: &Diagram| {
        let mut l: Vec<_> = d.placements.values().map(|p| (p.object.clone(), p.x as i64, p.y as i64, p.width as i64)).collect();
        l.sort();
        l
    };
    assert_eq!(places(&a), places(&b));
    assert!(a.placements.keys().all(|k| !b.placements.contains_key(k)) && b.edges.len() == a.edges.len());
    show(&mut h, "Business 2");
    let from = spot(&h, "Bank", 0.5, 0.9);
    drag(&mut h, from, from + vec2(0.0, 120.0));
    assert_eq!(diagram(&h, "Business"), a);
    assert_ne!(places(&diagram(&h, "Business 2")), places(&a));

    // Business can't look into Shop, as Shop itself is on it
    let shop = object(&h, "Shop").id.clone();
    let c = vec![Command::Place {
        diagram: "inside".into(),
        placement: Placement { id: "p-web".into(), object: "web".into(), x: 0.0, y: 0.0, width: 200.0, height: 100.0, ..Default::default() },
    }];
    assert!(h.state_mut().carry_out("Place", c));
    push(&mut h, "Diagrams");
    let was = model(&h);
    on_card(&mut h, "Inside", "Move to…");
    choose(&mut h, "What it's to look into", "commerce");
    let Some(Dialog::Architecture(ArchitectureDialog::Plan(p))) = &h.state().dialog else { panic!("it asks") };
    assert!(!p.plan.blocked.is_empty());
    shot(&mut h, "55-cant-move");
    push(&mut h, "Do it");
    assert_eq!(model(&h), was);
    let plan = move_diagram(&was, &a.id, &shop, 1);
    assert!(plan.blocked.iter().any(|e| e.message.contains("Shop")));
    // but Inside fits in Bank
    choose(&mut h, "What it's to look into", "bank");
    push(&mut h, "Do it");
    assert_eq!(diagram(&h, "Inside").scope, object(&h, "Bank").id);
    assert_eq!(listed(&h, &shop), Vec::<String>::new());
}

/// D03: from each diagram, going into an object can lead to another one.
#[test]
fn going_into_something_leads_where_its_wanted() {
    let mut h = deeper();
    let shop = object(&h, "Shop").id.clone();
    let other = Diagram { id: "other".into(), name: "Other".into(), level: Level::App, scope: shop.clone(), order: 1.0, ..Default::default() };
    assert!(h.state_mut().carry_out("Add", vec![Command::Put { record: Record::Diagram(Arc::new(other)) }]));
    show(&mut h, "Business");
    select(&mut h, "Shop");
    choose(&mut h, "Going into it opens", "other");
    let leads = |h: &mut H, from: &str| {
        show(h, from);
        h.state_mut().go_into(&shop);
        h.run_steps(2);
        h.state().diagram().unwrap().name.clone()
    };
    assert_eq!(leads(&mut h, "Business"), "Other");
    assert_eq!(leads(&mut h, "Support"), "Inside");
    show(&mut h, "Business");
    select(&mut h, "Shop");
    shot(&mut h, "56-landing");
    // it's gone, so it's the first again. And it's the same again once it's back
    assert!(h.state_mut().carry_out("Delete", vec![Command::Delete { kind: Kind::Diagram, id: "other".into() }]));
    assert_eq!(leads(&mut h, "Business"), "Inside");
    undo(&mut h);
    assert_eq!(leads(&mut h, "Business"), "Other");
    show(&mut h, "Business");
    select(&mut h, "Shop");
    let r = h.get_by_role_and_label(egui::accesskit::Role::ComboBox, "Going into it opens").rect();
    click(&mut h, r.center());
    push(&mut h, "Inside (the first)");
    assert!(diagram(&h, "Business").landings.is_empty());
    assert_eq!(leads(&mut h, "Business"), "Inside");
}

fn finds(h: &mut H, words: &str) -> String {
    key(h, Key::Slash, CTRL);
    write(h, words);
    press(h, Key::Enter);
    h.state().architecture.chooser.is_some().to_string()
}

/// D12: all of it with the keyboard, with keys that can be changed and don't get in the way of drawing.
#[test]
fn diagrams_are_made_with_the_keyboard() {
    let mut h = start_in(None, None);
    h.state_mut().new_project("Acme", "Commerce", "Business");
    h.run_steps(3);
    let alt = Modifiers::ALT;
    for (k, name) in [(Key::Num1, "Shopper"), (Key::Num2, "Shop")] {
        key(&mut h, k, alt);
        write(&mut h, name);
        press(&mut h, Key::Enter);
    }
    assert_eq!((object(&h, "Shopper").kind, object(&h, "Shop").kind), (ObjectKind::Actor, ObjectKind::System));
    // there's no place for an app here
    h.state_mut().toast = None;
    key(&mut h, Key::Num3, alt);
    assert!(h.state().architecture.chooser.is_none() && h.state().toast.is_some());
    // Shop is still selected
    press(&mut h, Key::C);
    write(&mut h, "Shopper");
    press(&mut h, Key::Enter);
    write(&mut h, "Sends receipts");
    press(&mut h, Key::Enter);
    let c = model(&h).connections.values().next().unwrap().clone();
    assert_eq!((c.name.as_str(), &c.from, &c.to), ("Sends receipts", &object(&h, "Shop").id, &object(&h, "Shopper").id));
    // found in the model, and gone into
    let deep = Modifiers::COMMAND | Modifiers::ALT;
    key(&mut h, Key::F, Modifiers::COMMAND | Modifiers::SHIFT);
    write(&mut h, "shop");
    press(&mut h, Key::Enter);
    h.run_steps(2);
    assert_eq!(h.state().selected_object().unwrap().name, "Shop");
    key(&mut h, Key::ArrowDown, deep);
    press(&mut h, Key::Enter);
    assert_eq!(h.state().diagram().unwrap().level, Level::App);
    // words others use
    assert_eq!(finds(&mut h, "microservice"), "true");
    write(&mut h, "Web");
    press(&mut h, Key::Enter);
    assert_eq!(object(&h, "Web").kind, ObjectKind::App);
    key(&mut h, Key::A, Modifiers::SHIFT);
    write(&mut h, "Orders database");
    h.state_mut().toast = None;
    shot(&mut h, "57-kind-by-name");
    press(&mut h, Key::Enter);
    assert_eq!(object(&h, "Orders database").kind, ObjectKind::Store);
    key(&mut h, Key::ArrowUp, deep);
    assert_eq!(h.state().diagram().unwrap().name, "Business");
    assert_eq!(h.state().selected_object().unwrap().name, "Shop");
    // typed in a text, they're letters
    press(&mut h, Key::Enter);
    write(&mut h, "C");
    press(&mut h, Key::C);
    assert!(h.state().architecture.chooser.is_none());
    press(&mut h, Key::Escape);
    // and they can be changed
    h.state_mut().prefs.keys = serde_json::from_str(r#"{"add_actor":"Alt+9"}"#).unwrap();
    key(&mut h, Key::Num1, alt);
    assert!(h.state().architecture.chooser.is_none());
    key(&mut h, Key::Num9, alt);
    assert!(h.state().architecture.chooser.is_some());
    press(&mut h, Key::Escape);
    // a drawing doesn't know any of these
    h.state_mut().new_tab();
    h.run_steps(3);
    for (k, m) in [(Key::Num2, alt), (Key::C, NONE), (Key::A, Modifiers::SHIFT), (Key::D, alt), (Key::ArrowDown, deep)] {
        key(&mut h, k, m);
    }
    assert!(h.state().architecture.chooser.is_none() && h.state().ed.elements().is_empty() && h.state().page().is_none());
}

/// D12: dark, as the computer has it, and with texts from right to left.
#[test]
fn diagrams_are_readable_in_the_dark() {
    let mut h = two_views(None);
    h.ctx.add_font_provider(Arc::new(egui_system_font_provider::SystemFontProvider::new()));
    let shop = object(&h, "Shop").id.clone();
    let f = |v: serde_json::Value| v.as_object().unwrap().clone();
    let patch = |id: &str, v| Command::Patch { kind: Kind::Object, id: id.into(), fields: f(v) };
    let bank = object(&h, "Bank").id.clone();
    let c = vec![patch(&shop, serde_json::json!({ "caption": "مرحبا بكم في المتجر" })), patch(&bank, serde_json::json!({ "status": "removed" }))];
    assert!(h.state_mut().carry_out("Describe", c));
    h.state_mut().toggle_dark();
    h.run_steps(3);
    assert!(h.state().prefs.dark && !h.state().prefs.system_theme);
    select(&mut h, "Shop");
    shot(&mut h, "58-dark");
    h.state_mut().prefs.system_theme = true;
    h.run_steps(2);
    h.input_mut().system_theme = Some(egui::Theme::Light);
    h.run_steps(3);
    assert!(!h.state().prefs.dark, "as the computer has it");
    h.input_mut().system_theme = Some(egui::Theme::Dark);
    h.run_steps(3);
    assert!(h.state().prefs.dark);
}
