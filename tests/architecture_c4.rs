//! What C4 has besides systems, apps and components, worked with mouse and keyboard: landscape, code and deployment diagrams, flows as
//! dynamic and sequence diagrams, kinds of apps and stores, the key, and the words of C4.

mod support;
use egui::accesskit::Role;
use egui_kittest::kittest::NodeT;
use excalidraw_rs::architecture::dynamic::Told;
use excalidraw_rs::architecture_ui::{Format, Giving, TEMPLATES};
use excalidraw_rs::export;
use serde_json::json;
use support::*;

fn thing(m: &Model, id: &str, name: &str, kind: ObjectKind, parent: &str) -> Command {
    let p = m.objects.get(parent).map(|p| (p.id.clone(), p.domain.clone()));
    let d = m.domains.values().next().unwrap();
    let (parent, domain) = p.unwrap_or((d.root.clone(), d.id.clone()));
    Command::Put { record: Record::Object(Arc::new(Object { id: id.into(), name: name.into(), kind, parent: Some(parent), domain, ..Default::default() })) }
}

fn line(id: &str, name: &str, from: &str, to: &str) -> Command {
    let c = Connection { id: id.into(), name: name.into(), from: from.into(), to: to.into(), ..Default::default() };
    Command::Put { record: Record::Connection(Arc::new(c)) }
}

fn run(h: &mut H, commands: Vec<Command>) {
    assert!(h.state_mut().carry_out("Prepare", commands), "{:?}", h.state().toast);
    h.run_steps(3);
}

/// Shop with a website, an API with a cart in it, and a database, and Bank.
fn shop() -> H {
    let mut h = two_views(None);
    let (shop, bank) = (object(&h, "Shop").id.clone(), object(&h, "Bank").id.clone());
    let m = model(&h);
    let c = vec![
        thing(&m, "api", "API", ObjectKind::App, &shop),
        thing(&m, "site", "Website", ObjectKind::App, &shop),
        thing(&m, "db", "Orders", ObjectKind::Store, &shop),
        line("calls", "Calls", "site", "api"),
        line("keeps", "Reads and writes", "api", "db"),
        line("pays", "Authorizes payment", "api", &bank),
    ];
    run(&mut h, c);
    let c = vec![thing(&model(&h), "cart", "Cart", ObjectKind::Component, "api"), thing(&model(&h), "till", "Till", ObjectKind::Component, "api")];
    run(&mut h, c);
    h
}

fn choose(h: &mut H, label: &str, option: &str) {
    let r = h.get_by_role_and_label(Role::ComboBox, label).rect();
    click(h, r.center());
    h.run_steps(3);
    // the list is right below or above the field, and other things can be called the same
    let all: Vec<_> = h.get_all_by_label(option).map(|n| n.rect().center()).collect();
    let near = all.into_iter().filter(|p| p.x > r.left() - 10.0 && p.x < r.right() + 10.0 && !r.contains(*p)).min_by(|a, b| (a.y - r.center().y).abs().total_cmp(&(b.y - r.center().y).abs()));
    click(h, near.unwrap_or_else(|| panic!("no {option} in {label}")));
    h.run_steps(3);
}

/// The same for a list with a search.
fn find(h: &mut H, label: &str, search: &str) {
    let r = h.get_all_by_role_and_label(Role::ComboBox, label).last().unwrap_or_else(|| panic!("no {label}")).rect();
    click(h, r.center());
    write(h, search);
    press(h, Key::Enter);
    h.run_steps(2);
}

/// Opens the menu of a line in the tree, or of an object on the diagram.
fn menu(h: &mut H, p: Pos2) {
    pause(h);
    h.event(Event::PointerMoved(p));
    h.step();
    for pressed in [true, false] {
        h.event(Event::PointerButton { pos: p, button: PointerButton::Secondary, pressed, modifiers: NONE });
        h.step();
    }
    h.run_steps(4);
}

/// Light, and then dark.
fn both(h: &mut H, name: &str) {
    shot(h, name);
    h.state_mut().prefs.dark = true;
    h.run_steps(3);
    shot(h, &format!("{name}-dark"));
    h.state_mut().prefs.dark = false;
    h.run_steps(3);
}

/// What's in the project once it was saved and opened again.
fn reopened(h: &H) -> Model {
    let p = h.state().session().unwrap().project();
    let again = Session::read(&p.to_file()).unwrap();
    assert_eq!(again.model(), &p.model);
    assert!(again.model().problems().is_empty(), "{:?}", again.model().problems());
    again.model().clone()
}

fn labels(h: &H) -> Vec<String> {
    h.get_all_by(|_| true).flat_map(|n| [n.accesskit_node().label(), n.accesskit_node().value()]).flatten().collect()
}

fn says(h: &H, text: &str) -> bool {
    labels(h).iter().any(|l| l.contains(text))
}

// ------------------------------------------------------------------------------------- the landscape

#[test]
fn a_landscape_diagram_has_all_systems_and_people() {
    let mut h = shop();
    let d = Domain { id: "ware".into(), name: "Warehouse".into(), root: "ware-root".into(), order: 1.0, ..Default::default() };
    let r = Object { id: "ware-root".into(), name: "Warehouse".into(), kind: ObjectKind::Root, domain: "ware".into(), ..Default::default() };
    run(&mut h, vec![Command::Put { record: Record::Domain(Arc::new(d)) }, Command::Put { record: Record::Object(Arc::new(r)) }]);
    let m = model(&h);
    let shop_id = object(&h, "Shop").id.clone();
    let c = vec![thing(&m, "stock", "Stock", ObjectKind::System, "ware-root"), thing(&m, "packer", "Packer", ObjectKind::Actor, "ware-root"), line("packs", "Packs", "packer", "stock"), line("orders", "Hands over orders", &shop_id, "stock")];
    run(&mut h, c);
    push(&mut h, "Overview");
    h.run_steps(5);
    both(&mut h, "605-the-overview-offers-one");
    push(&mut h, "Make a landscape diagram");
    h.run_steps(3);
    shot(&mut h, "606-a-new-landscape-diagram");
    retype(&mut h, "Name", "Everything");
    press(&mut h, Key::Enter);
    h.run_steps(5);
    let d = diagram(&h, "Everything");
    assert_eq!((d.level, &d.scope), (Level::Landscape, &model(&h).landscape.id));
    assert_eq!(h.state().diagram().unwrap().id, d.id, "it's in front");
    both(&mut h, "607-it-is-empty");
    push(&mut h, "Put all systems and people here");
    h.run_steps(6);
    let names = |h: &H| {
        let (m, d) = (model(h), diagram(h, "Everything"));
        let mut l: Vec<String> = d.placements.values().map(|p| m.objects[&p.object].name.clone()).collect();
        l.sort();
        l
    };
    assert_eq!(names(&h), ["Bank", "Packer", "Shop", "Stock"], "of both domains, and no apps");
    let lines: Vec<String> = { let m = model(&h); let mut l: Vec<_> = diagram(&h, "Everything").edges.values().map(|e| m.connections[&e.connection].name.clone()).collect(); l.sort(); l };
    assert_eq!(lines, ["Hands over orders", "Packs", "Pays"]);
    // it's one step
    undo(&mut h);
    assert!(diagram(&h, "Everything").placements.is_empty());
    key(&mut h, Key::Z, Modifiers::COMMAND | Modifiers::SHIFT);
    assert_eq!(names(&h).len(), 4);
    // something new on it goes into the first domain
    add(&mut h, "System", "Mail", (1000.0, 640.0));
    assert_eq!(object(&h, "Mail").domain, object(&h, "Shop").domain);
    // it's listed before the domains, and leads into systems like any other
    let y = |h: &H, n: &str| in_tree(h, n).y;
    assert!(y(&h, "Everything") < y(&h, "Commerce"));
    let p = spot(&h, "Shop", 0.5, 0.8);
    double_click(&mut h, p);
    assert!(matches!(h.state().dialog, Some(Dialog::Architecture(ArchitectureDialog::NewDiagram { level: Level::App, .. }))), "there's none inside yet, so it asks for one");
    press(&mut h, Key::Escape);
    let m = reopened(&h);
    assert_eq!(m.diagrams[&d.id].placements.len(), 5);
    push(&mut h, "Diagrams");
    h.run_steps(10);
    assert!(says(&h, "The whole landscape"));
    shot(&mut h, "608-among-the-diagrams");
}

// -------------------------------------------------------------------------------------------- code

#[test]
fn a_component_has_its_code() {
    let mut h = shop();
    // from the tree into the component that has nothing in it yet
    let api = object(&h, "API");
    h.state_mut().ask_new_diagram(&api, Level::Component);
    h.run_steps(3);
    retype(&mut h, "Name", "Inside the API");
    press(&mut h, Key::Enter);
    h.run_steps(5);
    add_known(&mut h, "Cart", (400.0, 300.0));
    let cart = object(&h, "Cart");
    select(&mut h, "Cart");
    let p = spot(&h, "Cart", 0.5, 0.5);
    menu(&mut h, p);
    shot(&mut h, "x1");
    push(&mut h, "Go into it");
    h.run_steps(5);
    if h.state().dialog.is_some() {
        shot(&mut h, "610-a-new-code-diagram");
        press(&mut h, Key::Enter);
        h.run_steps(5);
    }
    let d = h.state().diagram().unwrap();
    assert_eq!((d.level, &d.scope), (Level::Code, &cart.id));
    // by mouse, and by keyboard
    add(&mut h, "Code", "Basket", (380.0, 260.0));
    let o = object(&h, "Basket");
    assert_eq!((o.kind, o.parent.as_ref()), (ObjectKind::Code, Some(&cart.id)));
    press(&mut h, Key::Escape);
    key(&mut h, Key::Num7, Modifiers::ALT);
    write(&mut h, "total");
    press(&mut h, Key::Enter);
    assert_eq!(object(&h, "total").kind, ObjectKind::Code);
    // two boxes of the same size can be where the other is, so this one is moved
    let (id, to) = (placed(&h, &d.name, "total").unwrap().id, h.state().canvas.to_scene(Pos2::new(340.0, 480.0)));
    run(&mut h, vec![Command::Patch { kind: Kind::Diagram, id: d.id.clone(), fields: json!({ "placements": { id: { "x": to[0], "y": to[1] } } }).as_object().unwrap().clone() }]);
    connect(&mut h, "Basket", "total", "Calls");
    select(&mut h, "Basket");
    choose(&mut h, "Kind of code", "Class");
    assert_eq!(object(&h, "Basket").subtype, Some(Subtype::Class));
    // where it is
    push(&mut h, "Link to its source…");
    h.run_steps(3);
    write(&mut h, "src/cart/basket.rs");
    retype(&mut h, "Line", "42");
    shot(&mut h, "611-where-its-source-is");
    press(&mut h, Key::Enter);
    h.run_steps(3);
    let l = object(&h, "Basket").links[0].clone();
    assert_eq!((l.name.as_str(), l.url.as_str()), ("src/cart/basket.rs:42", "./src/cart/basket.rs"));
    both(&mut h, "612-code");
    // and out again
    crumb(&mut h, "API");
    h.run_steps(4);
    assert_eq!(h.state().diagram().unwrap().name, "Inside the API");
    // a component with code leads there with a double click
    let p = spot(&h, "Cart", 0.5, 0.8);
    double_click(&mut h, p);
    h.run_steps(4);
    assert_eq!(h.state().diagram().unwrap().id, d.id);
    // one without has its name changed
    crumb(&mut h, "API");
    h.run_steps(4);
    add_known(&mut h, "Till", (850.0, 300.0));
    let p = spot(&h, "Till", 0.5, 0.8);
    double_click(&mut h, p);
    assert_eq!(h.state().diagram().unwrap().name, "Inside the API");
    press(&mut h, Key::Escape);
    // it's in the table, and is found
    push(&mut h, "Objects");
    push(&mut h, "Expand all");
    h.run_steps(3);
    assert!(says(&h, "Basket, Class") && says(&h, "total, Code"), "{:?}", labels(&h).iter().filter(|l| l.contains("Basket")).collect::<Vec<_>>());
    shot(&mut h, "613-code-in-the-table");
    let m = reopened(&h);
    assert_eq!(m.objects.values().filter(|o| o.kind == ObjectKind::Code).count(), 2);
    for _ in 0..2 {
        undo(&mut h);
    }
    assert!(model(&h).problems().is_empty());
}

/// Puts something that's in the model on the diagram in front.
fn add_known(h: &mut H, name: &str, to: (f32, f32)) {
    press(h, Key::Escape);
    double_click(h, to.into());
    assert!(h.state().architecture.chooser.is_some());
    write(h, name);
    press(h, Key::Enter);
    h.run_steps(3);
    let m = model(h);
    assert!(h.state().diagram().unwrap().placements.values().any(|p| m.objects[&p.object].name == name), "{name}");
}

// -------------------------------------------------------------------------------------- deployment

fn instances(h: &H, of: &str) -> Vec<Arc<Object>> {
    let m = model(h);
    let of = m.objects.values().find(|o| o.name == of && !o.kind.is_deployed()).unwrap_or_else(|| panic!("no {of}")).id.clone();
    m.objects.values().filter(|o| o.of.as_ref() == Some(&of)).cloned().collect()
}

/// The node or infrastructure with this name in an environment.
fn node(h: &H, name: &str, place: &str) -> Arc<Object> {
    let m = model(h);
    m.objects.values().find(|o| o.name == name && o.kind.is_deployed() && m.place_name(&o.domain) == place).unwrap_or_else(|| panic!("no {name} in {place}")).clone()
}

fn at_node(h: &H, name: &str, x: f64, y: f64) -> Pos2 {
    let (d, m) = (h.state().diagram().unwrap(), model(h));
    let p = d.placements.values().find(|p| { let o = &m.objects[&p.object]; o.name == name && o.kind.is_deployed() }).unwrap_or_else(|| panic!("{name} isn't here")).clone();
    h.state().canvas.to_screen([p.x + p.width * x, p.y + p.height * y])
}

#[test]
fn it_is_said_what_runs_where() {
    let mut h = shop();
    let shop_id = object(&h, "Shop");
    h.state_mut().ask_new_diagram(&shop_id, Level::App);
    h.run_steps(3);
    choose(&mut h, "Kind of diagram", "Deployment diagram");
    retype(&mut h, "Name", "Shop, live");
    shot(&mut h, "615-a-new-deployment-diagram");
    push(&mut h, "Create");
    h.run_steps(5);
    let d = diagram(&h, "Shop, live");
    let live = model(&h).environments.values().next().unwrap().clone();
    assert_eq!((live.name.as_str(), d.environment.as_ref(), d.level), ("Live", Some(&live.id), Level::Deployment));
    both(&mut h, "616-it-is-empty");
    // nodes, one in the other
    push(&mut h, "Add the first node");
    write(&mut h, "Cloud");
    press(&mut h, Key::Enter);
    h.run_steps(3);
    let cloud = node(&h, "Cloud", "Live");
    assert_eq!((cloud.kind, cloud.parent.as_ref(), &cloud.domain), (ObjectKind::Node, Some(&live.id), &live.id));
    let to = at_node(&h, "Cloud", 0.5, 0.6);
    drop_in(&mut h, "Node", "Cluster", to);
    assert_eq!(node(&h, "Cluster", "Live").parent.as_ref(), Some(&cloud.id), "it's let go over that one");
    // an app from the list, and one that's dragged from the tree
    let to = at_node(&h, "Cluster", 0.5, 0.7);
    drop_in(&mut h, "Instance", "API", to);
    let api = instances(&h, "API");
    assert_eq!((api.len(), api[0].name.as_str(), api[0].parent.as_ref()), (1, "API", Some(&node(&h, "Cluster", "Live").id)));
    // the whole tree is in sight without these
    h.state_mut().prefs.skip_first_steps = true;
    h.run_steps(3);
    let (from, to) = (in_tree(&h, "Website"), at_node(&h, "Cluster", 0.5, 0.9));
    drag(&mut h, from, to);
    h.run_steps(3);
    assert_eq!(instances(&h, "Website").len(), 1);
    // so far down in the tree that it needs some more room
    h.set_size(vec2(1440.0, 940.0));
    h.run_steps(3);
    let (from, to) = (in_tree(&h, "Orders"), at_node(&h, "Cloud", 0.5, 0.97));
    drag(&mut h, from, to);
    h.set_size(vec2(1440.0, 860.0));
    h.run_steps(3);
    assert_eq!(instances(&h, "Orders").len(), 1);
    // the lines between them come from the model, and are no connections of their own
    let (m, d) = (model(&h), diagram(&h, "Shop, live"));
    let mut lines: Vec<&str> = d.edges.values().map(|e| m.connections[&e.connection].name.as_str()).collect();
    lines.sort();
    assert_eq!((lines, m.connections.len()), (vec!["Calls", "Reads and writes"], 4));
    // arranged
    key(&mut h, Key::Escape, NONE);
    crumb(&mut h, "Shop, live");
    h.run_steps(3);
    push(&mut h, "Arrange all of it");
    h.run_steps(4);
    // how many there are, what kind of node it is
    let p = at_node(&h, "Cluster", 0.2, 0.0) + vec2(0.0, 12.0);
    click(&mut h, p);
    choose(&mut h, "Kind of node", "Cluster");
    assert_eq!(node(&h, "Cluster", "Live").subtype, Some(Subtype::Cluster));
    let p = at_node(&h, "API", 0.5, 0.9);
    click(&mut h, p);
    let r = h.get_by_role_and_label(Role::SpinButton, "How many").rect();
    double_click(&mut h, r.center());
    key(&mut h, Key::A, CTRL);
    write(&mut h, "3");
    press(&mut h, Key::Enter);
    h.run_steps(3);
    assert_eq!(instances(&h, "API")[0].count, Some(3));
    assert!(says(&h, "Instance of"));
    both(&mut h, "617-an-instance");
    // another name of the app is on all instances
    let id = instances(&h, "API")[0].of.clone().unwrap();
    run(&mut h, vec![Command::Patch { kind: Kind::Object, id: id.clone(), fields: json!({ "name": "Gateway" }).as_object().unwrap().clone() }]);
    assert!(model(&h).objects.values().filter(|o| o.of.as_ref() == Some(&id)).all(|o| o.name == "Gateway"));
    assert!(painted_name(&h, "Gateway"));
    undo(&mut h);
    // it can't be renamed by itself
    let i = instances(&h, "API")[0].id.clone();
    let c = Command::Patch { kind: Kind::Object, id: i, fields: json!({ "name": "Other" }).as_object().unwrap().clone() };
    assert!(!h.state_mut().carry_out("Rename", vec![c]));
    assert!(h.state().toast.is_some());
    h.state_mut().toast = None;
    // the side of an app says where it runs
    let c = Diagram { id: "inside".into(), name: "Inside Shop".into(), level: Level::App, scope: shop_id.id.clone(), order: 5.0, ..Default::default() };
    run(&mut h, vec![Command::Put { record: Record::Diagram(Arc::new(c)) }]);
    h.state_mut().show_diagram("inside");
    h.run_steps(3);
    add_known(&mut h, "API", (500.0, 350.0));
    // its instances have the same name, so it's looked for on this diagram
    let p = { let d = h.state().diagram().unwrap(); let p = d.placements.values().next().unwrap().clone(); h.state().canvas.to_screen([p.x + p.width * 0.5, p.y + p.height * 0.9]) };
    pause(&mut h);
    click(&mut h, p);
    assert!(says(&h, "Runs on") && says(&h, "Live ×3, Cloud / Cluster"), "{:?}", labels(&h));
    both(&mut h, "618-where-an-app-runs");
    // deleting it says what goes with it
    let id = instances(&h, "Website")[0].of.clone().unwrap();
    h.state_mut().ask_delete(Kind::Object, &id);
    h.run_steps(3);
    assert!(says(&h, "Where it runs"), "{:?}", labels(&h));
    shot(&mut h, "619-what-goes-with-an-app");
    push(&mut h, "Delete everywhere");
    h.run_steps(3);
    assert!(!model(&h).objects.values().any(|o| o.name == "Website"));
    undo(&mut h);
    assert_eq!(model(&h).objects.values().filter(|o| o.name == "Website").count(), 2);
    reopened(&h);
}

/// Copies of what runs somewhere, on the same diagram, on one of another environment, and on one that has no nodes.
#[test]
fn instances_are_copied() {
    let mut h = start_in(None, None);
    push(&mut h, "Architecture examples");
    h.run_steps(20);
    push(&mut h, "Online store, to explore");
    h.run_steps(5);
    show(&mut h, "The store on staging");
    h.state_mut().canvas.reset();
    h.run_steps(4);
    let count = |h: &H| model(h).objects.values().filter(|o| o.name == "Storefront" && o.kind == ObjectKind::Instance).count();
    let was = model(&h);
    let p = at_node(&h, "Storefront", 0.5, 0.9);
    pause(&mut h);
    click(&mut h, p);
    assert_eq!(h.state().selected_object().unwrap().kind, ObjectKind::Instance);
    key(&mut h, Key::D, CTRL);
    h.run_steps(3);
    assert_eq!(count(&h), 3, "another one on the same node: {:?}", h.state().toast);
    let m = model(&h);
    let new = m.objects.values().find(|o| !was.objects.contains_key(&o.id)).unwrap();
    assert_eq!((new.kind, new.name.as_str(), m.place_name(&new.domain).as_str()), (ObjectKind::Instance, "Storefront", "Staging"));
    assert!(m.problems().is_empty());
    undo(&mut h);
    assert_eq!(count(&h), 2);
    // pasted on a diagram of another environment, and on one of the model, it's refused or drawn, and nothing is broken
    for to in ["The store, live", "Inside the store"] {
        show(&mut h, "The store on staging");
        let p = at_node(&h, "Storefront", 0.5, 0.9);
        pause(&mut h);
        click(&mut h, p);
        let text = h.state().ed.selection_scene().to_clipboard();
        show(&mut h, to);
        h.event(Event::Paste(text));
        h.run_steps(4);
        let m = model(&h);
        assert!(m.problems().is_empty(), "{to}: {:?}", m.problems());
        assert_eq!(m.objects.len(), was.objects.len(), "{to}");
    }
}

/// Drags something from the bar at the bottom to a node.
fn drop_in(h: &mut H, kind: &str, name: &str, to: Pos2) {
    let from = in_palette(h, kind);
    drag(h, from, to);
    assert!(h.state().architecture.chooser.is_some());
    write(h, name);
    press(h, Key::Enter);
    h.run_steps(3);
    assert!(h.state().architecture.chooser.is_none(), "{name}");
}

#[test]
fn environments_are_compared() {
    let mut h = start_in(None, None);
    push(&mut h, "Architecture examples");
    h.run_steps(20);
    push(&mut h, "Online store, to explore");
    h.run_steps(5);
    push(&mut h, "Environments");
    h.run_steps(5);
    assert!(says(&h, "Goods index, Live: Data server ×2"), "{:?}", labels(&h));
    both(&mut h, "620-environments");
    push(&mut h, "Only what's missing somewhere");
    h.run_steps(3);
    let missing = |h: &H| labels(h).into_iter().filter(|l| l.starts_with("Run ") && l.ends_with("in Staging…")).count();
    assert_eq!(missing(&h), 6, "{:?}", labels(&h));
    push(&mut h, "Run Goods index in Staging…");
    h.run_steps(3);
    find(&mut h, "On the node", "containers");
    shot(&mut h, "621-where-it-is-to-run");
    push(&mut h, "Add it");
    h.run_steps(3);
    assert_eq!(missing(&h), 5);
    undo(&mut h);
    assert_eq!(missing(&h), 6);
    // a new one that begins with the nodes of another
    push(&mut h, "New environment");
    h.run_steps(3);
    retype(&mut h, "Name", "Test");
    find(&mut h, "Begin with the nodes of", "staging");
    shot(&mut h, "622-a-new-environment");
    push(&mut h, "Create");
    h.run_steps(4);
    let m = model(&h);
    let test = m.environments.values().find(|e| e.name == "Test").unwrap().clone();
    let count = |e: &str| m.objects.values().filter(|o| o.domain == e).count();
    let staging = m.environments.values().find(|e| e.name == "Staging").unwrap();
    assert!(count(&test.id) > 5 && count(&test.id) == count(&staging.id) && test.color != staging.color);
    shot(&mut h, "623-three-environments");
    // the health check tells of what's missing
    push(&mut h, "Health check");
    h.run_steps(4);
    assert!(says(&h, "Missing in one that others have: 6"), "{:?}", labels(&h));
    shot(&mut h, "624-health");
    // and it's gone with all that's in it
    h.state_mut().ask_delete(Kind::Environment, &test.id);
    h.run_steps(3);
    shot(&mut h, "625-deleting-an-environment");
    push(&mut h, "Delete everywhere");
    h.run_steps(3);
    let m = reopened(&h);
    assert!(m.environments.len() == 2 && !m.objects.values().any(|o| o.domain == test.id));
}

// ----------------------------------------------------------------------- flows as diagrams of their own

#[test]
fn a_flow_is_a_dynamic_and_a_sequence_diagram() {
    let mut h = start_in(None, None);
    h.state_mut().open_example();
    h.run_steps(4);
    let f = model(&h).flows.values().max_by_key(|f| flows::all(&f.steps).len()).unwrap().clone();
    h.state_mut().show_flow(&f.id, None);
    h.run_steps(4);
    h.state_mut().show_told(&f.id, Told::Dynamic);
    h.run_steps(4);
    both(&mut h, "626-a-dynamic-diagram");
    push(&mut h, "Sequence diagram");
    h.run_steps(4);
    both(&mut h, "627-a-sequence-diagram");
    let before = h.state().session().unwrap().state();
    push(&mut h, "Export…");
    h.run_steps(4);
    shot(&mut h, "628-exporting-it");
    h.state_mut().dialog = None;
    assert_eq!(h.state().session().unwrap().state(), before, "nothing changes");
    for how in [Told::Dynamic, Told::Sequence] {
        for format in [Format::Svg, Format::Png, Format::Pdf, Format::Mermaid] {
            let mut g = Giving::new(Scope::Flow(f.id.clone()), format);
            g.told = how;
            let b = h.state().given(&g).unwrap_or_else(|e| panic!("{how:?} {format:?}: {e}"));
            assert!(b.len() > 200, "{how:?} {format:?}");
            if format == Format::Mermaid {
                let t = String::from_utf8(b).unwrap();
                assert!(t.contains(if how == Told::Dynamic { "C4Dynamic" } else { "sequenceDiagram" }), "{t}");
            }
        }
    }
    let _ = export::Settings::default();
}

// ------------------------------------------------------------------------------ kinds of apps and stores

#[test]
fn an_app_is_said_to_be_of_a_kind() {
    let mut h = shop();
    let shop_id = object(&h, "Shop").id.clone();
    let c = Diagram { id: "inside".into(), name: "Inside Shop".into(), level: Level::App, scope: shop_id, order: 5.0, ..Default::default() };
    let t = Technology { id: "pg".into(), name: "PostgreSQL".into(), icon: "postgresql".into(), ..Default::default() };
    let kinds = [("m", "Phone app", "mobile-app", "app"), ("j", "Nightly", "job", "app"), ("f", "Resize", "function", "app"), ("d", "Till desk", "desktop-app", "app"), ("c", "Tool", "command-line", "app"), ("q", "Mail queue", "queue", "store"), ("s", "Files", "file-storage", "store"), ("k", "Sessions", "cache", "store")];
    let shop = object(&h, "Shop");
    let more = kinds.iter().map(|(id, name, sub, kind)| {
        let v = json!({ "id": id, "name": name, "kind": kind, "subtype": sub, "parent": shop.id, "domain": shop.domain });
        Command::Put { record: Record::Object(Arc::new(serde_json::from_value(v).unwrap())) }
    });
    let mut all: Vec<Command> = vec![Command::Put { record: Record::Diagram(Arc::new(c)) }, Command::Put { record: Record::Technology(Arc::new(t)) }, Command::Patch { kind: Kind::Object, id: "db".into(), fields: json!({ "technologies": ["pg"] }).as_object().unwrap().clone() }];
    all.extend(more);
    run(&mut h, all);
    h.state_mut().show_diagram("inside");
    h.run_steps(3);
    h.state_mut().fill_diagram();
    h.run_steps(5);
    select(&mut h, "Orders");
    assert_eq!(object(&h, "Orders").subtype, None, "it's only offered");
    shot(&mut h, "630-a-kind-is-offered");
    push(&mut h, "Looks like: Database. Set it");
    h.run_steps(3);
    assert_eq!(object(&h, "Orders").subtype, Some(Subtype::Database));
    undo(&mut h);
    assert_eq!(object(&h, "Orders").subtype, None);
    choose(&mut h, "Kind of store", "Database");
    select(&mut h, "Website");
    choose(&mut h, "Kind of app", "Web app");
    select(&mut h, "API");
    choose(&mut h, "Kind of app", "API");
    press(&mut h, Key::Escape);
    both(&mut h, "631-kinds-of-apps-and-stores");
    // another kind of object has other ones, so it goes
    run(&mut h, vec![Command::Patch { kind: Kind::Object, id: "db".into(), fields: json!({ "kind": "app" }).as_object().unwrap().clone() }]);
    assert_eq!(object(&h, "Orders").subtype, None);
    undo(&mut h);
    // a filter, and a column
    push(&mut h, "Objects");
    push(&mut h, "Expand all");
    h.run_steps(3);
    choose(&mut h, "Filter by kind of app or store", "Function");
    assert!(says(&h, "Resize, Function") && !says(&h, "Files, "), "{:?}", labels(&h));
    shot(&mut h, "632-filtered-by-it");
    reopened(&h);
}

// ------------------------------------------------------------------------------------ the key, and words

#[test]
fn a_key_says_what_is_what() {
    let mut h = shop();
    show(&mut h, "Business");
    key(&mut h, Key::K, Modifiers::ALT);
    h.run_steps(4);
    let d = diagram(&h, "Business");
    let k = d.key.clone().expect("it has a key");
    let texts = |h: &H| h.state().ed.elements().iter().filter(|e| e.id.starts_with(view::KEY_ID)).map(|e| e.source_text().to_string()).filter(|t| !t.is_empty()).collect::<Vec<_>>();
    assert!(texts(&h).iter().any(|t| t == "System") && !texts(&h).iter().any(|t| t == "Actor"), "{:?}", texts(&h));
    // it follows what's there
    add(&mut h, "Actor", "Shopper", (700.0, 560.0));
    assert!(texts(&h).iter().any(|t| t == "Actor"), "{:?}", texts(&h));
    // it's moved like anything else
    let at = |h: &H, x: f64, y: f64| { let k = diagram(h, "Business").key.clone().unwrap(); h.state().canvas.to_screen([k.x + x, k.y + y]) };
    press(&mut h, Key::Escape);
    let from = at(&h, 12.0, 60.0);
    drag(&mut h, from, from + vec2(120.0, 10.0));
    let now = diagram(&h, "Business").key.clone().unwrap();
    assert!((now.x - k.x).abs() > 60.0, "{k:?} {now:?}");
    undo(&mut h);
    assert_eq!(diagram(&h, "Business").key.as_ref().map(|k| k.x), Some(k.x));
    h.state_mut().canvas.reset();
    press(&mut h, Key::Escape);
    both(&mut h, "634-a-key");
    // exports have it
    let svg = |h: &H, key: bool| {
        let mut g = Giving::new(Scope::Diagram(diagram(h, "Business").id.clone()), Format::Svg);
        g.key = key;
        String::from_utf8(h.state().given(&g).unwrap()).unwrap()
    };
    let bare = Command::Patch { kind: Kind::Diagram, id: diagram(&h, "Business").id.clone(), fields: json!({ "key": null }).as_object().unwrap().clone() };
    let (with, asked) = (svg(&h, false).len(), svg(&h, true).len());
    run(&mut h, vec![bare]);
    let (without, own) = (svg(&h, false).len(), svg(&h, true).len());
    assert!(with > without + 1000 && own > without + 1000 && asked == with, "{with} {asked} {without} {own}");
    undo(&mut h);
    // the words of C4, everywhere
    push(&mut h, "Landscape");
    h.run_steps(3);
    shot(&mut h, "635-the-setting-for-words");
    push(&mut h, "Use the words of C4");
    h.run_steps(5);
    assert_eq!(model(&h).landscape.words, Words::C4);
    assert!(texts(&h).iter().any(|t| t == "Software system") && texts(&h).iter().any(|t| t == "Person"), "{:?}", texts(&h));
    in_palette(&h, "Software system");
    select(&mut h, "Shop");
    both(&mut h, "636-the-words-of-c4");
    push(&mut h, "Objects");
    push(&mut h, "Expand all");
    h.run_steps(3);
    assert!(says(&h, "API, Container") && says(&h, "Orders, Data container"), "{:?}", labels(&h));
    shot(&mut h, "637-in-the-table");
    show(&mut h, "Business");
    key(&mut h, Key::K, Modifiers::ALT);
    assert!(diagram(&h, "Business").key.is_none());

    undo(&mut h);
    let m = reopened(&h);
    assert_eq!(m.landscape.words, Words::C4);
    assert!(m.diagrams.values().any(|d| d.key.is_some()));
}

/// A project that's opened first of all has its diagram below the bar, whose height isn't known in the first frame.
#[test]
fn the_first_diagram_is_below_the_bar() {
    let p = TEMPLATES.iter().find(|t| t.key == "explore").unwrap().instantiate();
    let path = std::env::temp_dir().join(format!("excalipanel-first-{}.excalipanel", excalidraw_rs::model::new_id()));
    std::fs::write(&path, p.to_file()).unwrap();
    let mut h = start_in(None, None);
    let ctx = h.ctx.clone();
    h.state_mut().open_path(&ctx, &path);
    h.run_steps(4);
    let c = &h.state().canvas;
    let top = h.state().diagram().unwrap().placements.values().map(|p| p.y).fold(f64::MAX, f64::min);
    let at = (top - c.view().0[1]) * c.view().1;
    assert!(at > 120.0, "{at}");
    std::fs::remove_file(path).unwrap();
}
