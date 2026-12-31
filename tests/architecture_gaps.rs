//! What another product documents and this one didn't have (G02 to G35 in the second backlog), worked with mouse and keyboard.

mod support;
use egui::accesskit::Role;
use egui_kittest::kittest::NodeT;
use serde_json::{Value, json};
use support::*;

fn thing(m: &Model, id: &str, name: &str, kind: ObjectKind, parent: &str) -> Command {
    let p = m.objects.get(parent).map(|p| (p.id.clone(), p.domain.clone()));
    let d = m.domains.values().find(|d| d.name == "Commerce").unwrap();
    let (parent, domain) = p.unwrap_or((d.root.clone(), d.id.clone()));
    Command::Put { record: Record::Object(Arc::new(Object { id: id.into(), name: name.into(), kind, parent: Some(parent), domain, ..Default::default() })) }
}

fn line(id: &str, name: &str, from: &str, to: &str) -> Command {
    let c = Connection { id: id.into(), name: name.into(), from: from.into(), to: to.into(), ..Default::default() };
    Command::Put { record: Record::Connection(Arc::new(c)) }
}

fn view(id: &str, name: &str, level: Level, scope: &str, order: f64) -> Command {
    let d = Diagram { id: id.into(), name: name.into(), level, scope: scope.into(), order, created: excalidraw_rs::model::now_ms(), ..Default::default() };
    Command::Put { record: Record::Diagram(Arc::new(d)) }
}

fn patch(kind: Kind, id: &str, v: Value) -> Command {
    let Value::Object(fields) = v else { panic!("no fields") };
    Command::Patch { kind, id: id.into(), fields }
}

fn run(h: &mut H, commands: Vec<Command>) {
    assert!(h.state_mut().carry_out("Prepare", commands), "{:?}", h.state().toast);
    h.run_steps(3);
}

/// Shop with a website, an API and a database, Bank, and a second domain with Stock.
fn shop() -> H {
    let mut h = two_views(None);
    let (shop, bank) = (object(&h, "Shop").id.clone(), object(&h, "Bank").id.clone());
    let d = Domain { id: "ware".into(), name: "Warehouse".into(), root: "ware-root".into(), order: 1.0, description: "Where things are kept until they are sent".into(), ..Default::default() };
    let r = Object { id: "ware-root".into(), name: "Warehouse".into(), kind: ObjectKind::Root, domain: "ware".into(), ..Default::default() };
    run(&mut h, vec![Command::Put { record: Record::Domain(Arc::new(d)) }, Command::Put { record: Record::Object(Arc::new(r)) }]);
    let m = model(&h);
    let c = vec![
        thing(&m, "stock", "Stock", ObjectKind::System, "ware-root"),
        thing(&m, "api", "API", ObjectKind::App, &shop),
        thing(&m, "site", "Website", ObjectKind::App, &shop),
        thing(&m, "db", "Orders", ObjectKind::Store, &shop),
        line("calls", "Calls", "site", "api"),
        line("keeps", "Reads and writes", "api", "db"),
        line("charges", "Authorizes payment", "api", &bank),
    ];
    run(&mut h, c);
    h
}

fn labels(h: &H) -> Vec<String> {
    h.get_all_by(|_| true).flat_map(|n| [n.accesskit_node().label(), n.accesskit_node().value()]).flatten().collect()
}

fn says(h: &H, text: &str) -> bool {
    labels(h).iter().any(|l| l.contains(text))
}

/// The same in the dark.
fn dark(h: &mut H, name: &str) {
    h.state_mut().prefs.dark = true;
    h.run_steps(3);
    shot(h, name);
    h.state_mut().prefs.dark = false;
    h.run_steps(3);
}

/// Has the pointer rest somewhere.
fn point(h: &mut H, p: Pos2, frames: usize) {
    h.event(Event::PointerMoved(p));
    h.run_steps(frames);
}

fn at(h: &H, label: &str) -> Pos2 {
    h.get_all_by_label(label).last().unwrap_or_else(|| panic!("no {label}")).rect().center()
}

/// The text of the elements on the diagram.
fn painted(h: &H, text: &str) -> bool {
    h.state().ed.elements().iter().any(|e| e.source_text() == text)
}

// ------------------------------------------------------------------------------------ on a diagram

/// G02 and G09: what's of another domain says so, on the diagram and where it's chosen.
#[test]
fn others_say_which_domain_they_are_of() {
    let mut h = shop();
    double_click(&mut h, (480.0, 600.0).into());
    // only what's in the domain, only what's here, and only what's elsewhere
    let offered = |h: &H| ["Shop", "Bank", "Stock"].map(|n| h.get_all_by_role_and_label(Role::Button, n).any(|b| b.rect().height() > 30.0));
    assert_eq!(offered(&h), [true, true, true]);
    push(&mut h, "In Commerce");
    assert_eq!(offered(&h), [true, true, false]);
    push(&mut h, "Other domains");
    assert_eq!(offered(&h), [false, false, true]);
    shot(&mut h, "670-only-from-other-domains");
    press(&mut h, Key::Enter);
    assert!(placed(&h, "Business", "Stock").is_some());
    assert!(painted(&h, "in Warehouse") && !painted(&h, "in Commerce"));
    press(&mut h, Key::Escape);
    shot(&mut h, "671-of-another-domain");
    // it goes along, and isn't in the file
    let p = spot(&h, "Stock", 0.5, 0.9);
    drag(&mut h, p, p + vec2(-160.0, 20.0));
    let (x, e) = (placed(&h, "Business", "Stock").unwrap().x, h.state().ed.elements().iter().find(|e| e.source_text() == "in Warehouse").unwrap().clone());
    assert!((e.x - x).abs() < 40.0);
    assert!(!h.state().session().unwrap().text().contains("elsewhere"));
    // with the keyboard: Tab goes on to the choices
    press(&mut h, Key::Escape);
    key(&mut h, Key::A, Modifiers::SHIFT);
    assert_eq!(offered(&h), [true, true, true]);
    for _ in 0..30 {
        press(&mut h, Key::Tab);
        if h.get_all_by_label("On this diagram").any(|n| n.is_focused()) {
            break;
        }
    }
    press(&mut h, Key::Space);
    write(&mut h, "");
    run(&mut h, vec![]);
}

/// G03: a line is drawn from a button beside the object, without choosing a tool.
#[test]
fn a_line_begins_beside_an_object() {
    let mut h = shop();
    double_click(&mut h, (480.0, 600.0).into());
    write(&mut h, "Stock");
    press(&mut h, Key::Enter);
    press(&mut h, Key::Escape);
    assert!(!says(&h, "Connect Shop, from below"), "only beside what's selected");
    select(&mut h, "Shop");
    shot(&mut h, "672-buttons-beside-an-object");
    let (from, to) = (at(&h, "Connect Shop, from below"), spot(&h, "Stock", 0.5, 0.6));
    let was = model(&h);
    drag(&mut h, from, to);
    assert!(h.state().architecture.chooser.is_some(), "it asks what it does");
    write(&mut h, "Hands over orders");
    press(&mut h, Key::Enter);
    let m = model(&h);
    let new = m.connections.values().find(|c| c.name == "Hands over orders").unwrap();
    assert_eq!((&new.from, new.to.as_str()), (&object(&h, "Shop").id, "stock"));
    assert_eq!(h.state().tool, Tool::Select);
    undo(&mut h);
    assert_eq!(model(&h).connections, was.connections);
    // a click asks what it's connected to, and so does the keyboard
    select(&mut h, "Shop");
    let p = at(&h, "Connect Shop, from its left side");
    click(&mut h, p);
    assert!(h.state().architecture.chooser.is_some() && says(&h, "Connect to…"));
    press(&mut h, Key::Escape);
    select(&mut h, "Shop");
    h.get_by_label("Connect Shop, from its right side").focus();
    h.run_steps(2);
    press(&mut h, Key::Enter);
    assert!(h.state().architecture.chooser.is_some());
    press(&mut h, Key::Escape);
    // whoever may only look has none
    select(&mut h, "Shop");
    h.state_mut().view = true;
    h.run_steps(3);
    assert!(!says(&h, "Connect Shop, from below"));
}

/// G04: pointing at the mark lists what's in there, and it's chosen there where it leads.
#[test]
fn the_diagrams_inside_are_listed_at_the_mark() {
    let mut h = shop();
    let id = object(&h, "Shop").id.clone();
    run(&mut h, vec![view("apps", "Apps of the shop", Level::App, &id, 0.0), view("pay", "Paying", Level::App, &id, 1.0)]);
    let mark = at(&h, "Go into Shop");
    point(&mut h, mark, 40);
    assert!(says(&h, "Diagrams inside Shop") && says(&h, "Paying, App diagram"));
    assert!(says(&h, "Apps of the shop, App diagram · Opens first"));
    shot(&mut h, "673-what-is-inside");
    dark(&mut h, "look-inside-dark");
    push(&mut h, "Have it open Paying from this diagram");
    assert_eq!(diagram(&h, "Business").landings.get(&id).map(String::as_str), Some("pay"));
    assert!(diagram(&h, "Support").landings.is_empty());
    point(&mut h, (600.0, 600.0).into(), 10);
    assert!(!says(&h, "Diagrams inside Shop"), "it's gone with the pointer");
    click(&mut h, mark);
    assert_eq!(h.state().diagram().unwrap().id, "pay");
    show(&mut h, "Business");
    undo(&mut h);
    assert!(diagram(&h, "Business").landings.is_empty());
    // with the keyboard
    h.get_by_label("Go into Shop").focus();
    h.run_steps(2);
    press(&mut h, Key::ArrowDown);
    assert!(says(&h, "Diagrams inside Shop"));
    press(&mut h, Key::Enter);
    assert_eq!(h.state().diagram().unwrap().id, "apps");
}

/// G10 and G11: the menu on a diagram leads to others, and has what its card has.
#[test]
fn the_menu_on_a_diagram_leads_on() {
    let mut h = shop();
    let id = object(&h, "Shop").id.clone();
    run(&mut h, vec![view("apps", "Apps of the shop", Level::App, &id, 0.0)]);
    show(&mut h, "Support");
    show(&mut h, "Business");
    crumb(&mut h, "Business");
    assert!(says(&h, "Changed Today") || says(&h, "Changed today"), "{:?}", labels(&h).into_iter().filter(|l| l.contains("hanged")).collect::<Vec<_>>());
    push(&mut h, "Opened last");
    h.run_steps(5);
    shot(&mut h, "675-opened-last");
    let p = h.get_all_by_label_contains("Support").find(|n| n.rect().left() > 380.0 && n.rect().right() < 1100.0 && n.rect().top() > 120.0).unwrap().rect().center();
    click(&mut h, p);
    h.run_steps(3);
    assert_eq!(h.state().diagram().unwrap().name, "Support");
    crumb(&mut h, "Support");
    push(&mut h, "Changed last");
    h.run_steps(5);
    let p = h.get_all_by_label_contains("Apps of the shop").find(|n| n.rect().left() > 380.0 && n.rect().right() < 1100.0 && n.rect().top() > 120.0).unwrap().rect().center();
    click(&mut h, p);
    h.run_steps(3);
    assert_eq!(h.state().diagram().unwrap().name, "Apps of the shop");
    // a copy, which is one step
    let n = model(&h).diagrams.len();
    crumb(&mut h, "Apps of the shop");
    push(&mut h, "Duplicate");
    assert_eq!(model(&h).diagrams.len(), n + 1);
    undo(&mut h);
    assert_eq!(model(&h).diagrams.len(), n);
    crumb(&mut h, "Apps of the shop");
    push(&mut h, "Move to…");
    assert!(matches!(h.state().dialog, Some(Dialog::Architecture(ArchitectureDialog::Plan(_)))));
    press(&mut h, Key::Escape);
}

/// G12: another click on the name of what's selected is for typing a new one.
#[test]
fn another_click_on_the_name_renames() {
    let mut h = shop();
    let p = spot(&h, "Bank", 0.5, 0.5);
    click(&mut h, p);
    assert!(h.state().canvas.editing.is_none() && h.state().selected_object().is_some());
    pause(&mut h);
    click(&mut h, p);
    // it could still become two
    h.run_steps(35);
    assert!(h.state().canvas.editing.is_some());
    key(&mut h, Key::A, CTRL);
    write(&mut h, "Payment provider");
    press(&mut h, Key::Escape);
    assert_eq!(object(&h, "Payment provider").kind, ObjectKind::System);
    undo(&mut h);
    object(&h, "Bank");
    // two at once still go in
    let id = object(&h, "Shop").id.clone();
    run(&mut h, vec![view("apps", "Apps of the shop", Level::App, &id, 0.0)]);
    let p = spot(&h, "Shop", 0.5, 0.5);
    double_click(&mut h, p);
    assert_eq!(h.state().diagram().unwrap().id, "apps");
    show(&mut h, "Business");
    select(&mut h, "Shop");
    double_click(&mut h, p);
    assert_eq!(h.state().diagram().unwrap().id, "apps", "also if it was selected before");
}

/// G13: the short text is counted while it's typed, and says when it's too long.
#[test]
fn a_caption_says_when_it_is_too_long() {
    let mut h = shop();
    select(&mut h, "Shop");
    assert!(!says(&h, "of 120"));
    let r = h.get_by_role_and_label(Role::TextInput, "Caption").rect();
    click(&mut h, r.center());
    write(&mut h, "Sells things");
    assert!(says(&h, "12 of 120"));
    write(&mut h, &" to people who like them".repeat(5));
    assert!(says(&h, "Too long: 132 of 120"));
    shot(&mut h, "676-too-long-for-a-diagram");
    // it's kept all the same
    let p = spot(&h, "Shop", 0.5, 0.9);
    click(&mut h, p);
    assert_eq!(object(&h, "Shop").caption.chars().count(), 132);
    let id = object(&h, "Shop").id.clone();
    run(&mut h, vec![patch(Kind::Object, &id, json!({ "caption": "Sells things of all kinds to people who like them and to others too" }))]);
    assert!(says(&h, "Cut in this box"));
}
