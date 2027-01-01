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
    let offered = |h: &H| ["Shop", "Bank", "Stock"].map(|n| h.query_all_by_role_and_label(Role::Button, n).any(|b| b.rect().height() > 30.0));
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

// -------------------------------------------------------------------------- at the side and in the pages

/// Chooses in a list with a search.
fn find(h: &mut H, label: &str, search: &str) {
    let r = h.get_all_by_role_and_label(Role::ComboBox, label).last().unwrap_or_else(|| panic!("no {label}")).rect();
    click(h, r.center());
    write(h, search);
    press(h, Key::Enter);
    h.run_steps(3);
}

/// G05: the connections of an object are at its side, narrowed as one likes, and are drawn from there.
#[test]
fn the_connections_of_an_object_are_at_its_side() {
    let mut h = shop();
    select(&mut h, "Shop");
    push(&mut h, "Connections (2)");
    let rows = |h: &H| ["Pays (Shop to Bank)", "Authorizes payment (API to Bank)"].map(|n| h.query_by_label(n).is_some());
    assert_eq!(rows(&h), [true, true]);
    shot(&mut h, "677-connections-at-the-side");
    dark(&mut h, "678-connections-in-the-dark");
    push(&mut h, "Of what's inside");
    assert_eq!(rows(&h), [true, false]);
    push(&mut h, "Of what's inside");
    push(&mut h, "Direct");
    assert_eq!(rows(&h), [false, true]);
    push(&mut h, "Direct");
    push(&mut h, "Outgoing");
    assert_eq!(rows(&h), [false, false], "nothing comes in");
    push(&mut h, "Outgoing");
    // one of those inside is drawn, and taken off again. What's selected stays
    push(&mut h, "Show Authorizes payment (API to Bank) on this diagram");
    let drawn = |h: &H| diagram(h, "Business").edges.values().any(|e| e.connection == "charges" && e.lower);
    assert!(drawn(&h) && h.state().selected_object().is_some_and(|o| o.name == "Shop"));
    push(&mut h, "Take Authorizes payment (API to Bank) off this diagram");
    assert!(!drawn(&h));
    undo(&mut h);
    assert!(drawn(&h));
    undo(&mut h);
    push(&mut h, "Pays (Shop to Bank)");
    assert!(matches!(h.state().selected_part(), Some(view::Part::Edge { .. })), "a click goes to it");
    // the next object shows the same
    select(&mut h, "Bank");
    assert!(says(&h, "Pays (Shop to Bank)"));
    push(&mut h, "Details");
    assert!(h.query_all_by_label("Caption").count() > 0);
}

/// G06: a connection gets another sender or receiver at its side, also if it's on no diagram.
#[test]
fn the_ends_of_a_connection_are_chosen_at_its_side() {
    let mut h = shop();
    let pays = model(&h).connections.values().find(|c| c.name == "Pays").unwrap().clone();
    select_line(&mut h, "Pays");
    shot(&mut h, "679-from-and-to");
    find(&mut h, "To", "stock");
    // it can't be drawn where Stock isn't, which is told before
    assert!(matches!(h.state().dialog, Some(Dialog::Architecture(ArchitectureDialog::Plan(_)))));
    shot(&mut h, "look-what-comes");
    push(&mut h, "Do it");
    assert_eq!((&model(&h).connections[&pays.id].from, model(&h).connections[&pays.id].to.as_str()), (&pays.from, "stock"));
    undo(&mut h);
    assert_eq!(model(&h).connections[&pays.id], pays);
    // one that's nowhere, in the table
    h.state_mut().show_row(Kind::Connection, "keeps");
    h.run_steps(3);
    find(&mut h, "From", "website");
    let c = model(&h).connections["keeps"].clone();
    assert_eq!((c.from.as_str(), c.to.as_str()), ("site", "db"));
}

/// G07 and G08: a queue has what goes through it, and what's known of a dependency is changed where it's shown.
#[test]
fn a_queue_has_what_goes_through_it() {
    let mut h = shop();
    let shop_id = object(&h, "Shop").id.clone();
    let m = model(&h);
    run(&mut h, vec![thing(&m, "queue", "Order events", ObjectKind::Store, &shop_id)]);
    run(&mut h, vec![patch(Kind::Connection, "calls", json!({ "via": "queue" }))]);
    h.state_mut().show_dependencies("queue");
    h.run_steps(3);
    assert!(says(&h, "Comes in (1)") && says(&h, "Goes out (1)") && says(&h, "Go through it: 1"));
    let name = "Calls (Website to API)";
    let left = h.get_all_by_label(name).map(|n| n.rect()).min_by(|a, b| a.left().total_cmp(&b.left())).unwrap();
    click(&mut h, left.right_center() - vec2(30.0, 0.0));
    h.run_steps(3);
    shot(&mut h, "681-through-a-queue");
    retype(&mut h, "Name", "Orders something");
    press(&mut h, Key::Enter);
    assert_eq!(model(&h).connections["calls"].name, "Orders something");
    push(&mut h, "Through it");
    assert!(says(&h, "Comes in (0)") && says(&h, "Goes out (0)"));
    push(&mut h, "Through it");
    undo(&mut h);
    assert_eq!(model(&h).connections["calls"].name, "Calls");
    // at the side of the queue it's told as well
    let s = h.state().session().unwrap();
    assert_eq!(through(s.model(), s.graph(), "queue").len(), 2);
    assert_eq!(through(s.model(), s.graph(), &shop_id).len(), 0, "what stays inside of it isn't about anything else");
}

/// G24: what's selected in the model viewer is changed there.
#[test]
fn the_model_viewer_changes_what_is_selected() {
    let mut h = shop();
    h.state_mut().show_in_viewer("api");
    h.run_steps(3);
    push(&mut h, "Details");
    retype(&mut h, "Name", "Web API");
    press(&mut h, Key::Enter);
    assert_eq!(model(&h).objects["api"].name, "Web API");
    h.run_steps(3);
    shot(&mut h, "682-changed-in-the-viewer");
    undo(&mut h);
    push(&mut h, "At a glance");
    push(&mut h, "Calls (Website to API)");
    push(&mut h, "Details");
    find(&mut h, "Goes through", "orders");
    assert_eq!(model(&h).connections["calls"].via.as_deref(), Some("db"));
}

/// G25: what a domain is about is in the list of domains.
#[test]
fn domains_say_what_they_are_about() {
    let mut h = shop();
    push(&mut h, "Objects");
    h.run_steps(3);
    let r = h.get_all_by_role_and_label(Role::ComboBox, "Domain").map(|n| n.rect()).min_by(|a, b| a.left().total_cmp(&b.left())).unwrap();
    click(&mut h, r.center());
    h.run_steps(3);
    assert!(says(&h, "Where things are kept until they are sent"));
    shot(&mut h, "683-what-domains-are-about");
    // a click there is one on the domain
    let p = at(&h, "Where things are kept until they are sent");
    click(&mut h, p);
    assert_eq!(h.state().chosen_domain().as_deref(), Some("ware"));
}

/// G26: tags and their groups are made where they're used.
#[test]
fn tags_and_groups_are_made_where_they_are_used() {
    let mut h = shop();
    select(&mut h, "Shop");
    find(&mut h, "Add a tag", "Risky");
    let general = model(&h).tag_groups.values().next().unwrap().name.clone();
    // the next one goes in a group of its own
    let r = h.get_all_by_role_and_label(Role::ComboBox, "Add a tag").last().unwrap().rect();
    click(&mut h, r.center());
    write(&mut h, "Team A");
    push(&mut h, "Create “Team A” in another group…");
    h.run_steps(3);
    let g = h.get_by_role_and_label(Role::ComboBox, "Tag group").rect();
    click(&mut h, g.center());
    h.run_steps(3);
    push(&mut h, "A new group");
    h.run_steps(3);
    shot(&mut h, "684-a-tag-in-a-new-group");
    push(&mut h, "Create");
    assert!(says(&h, "It needs a name"));
    retype(&mut h, "Name of the group", "Who looks after it");
    press(&mut h, Key::Enter);
    let m = model(&h);
    let tag = m.tags.values().find(|t| t.name == "Team A").unwrap();
    assert_eq!(m.tag_groups[&tag.group].name, "Who looks after it");
    assert_eq!((m.tag_groups.len(), object(&h, "Shop").tags.len(), general.as_str()), (2, 2, "General"));
    undo(&mut h);
    assert_eq!((model(&h).tag_groups.len(), object(&h, "Shop").tags.len()), (1, 1), "one step");
    // and from the filters
    push(&mut h, "Filters");
    push(&mut h, "New tag…");
    h.run_steps(2);
    write(&mut h, "Busy");
    press(&mut h, Key::Enter);
    let busy = model(&h).tags.values().find(|t| t.name == "Busy").unwrap().id.clone();
    assert!(object(&h, "Shop").tags.contains(&busy), "what's selected gets it");
}

/// G28 and G29: a technology has more addresses, and it's asked when one is odd where it's put.
#[test]
fn technologies_have_addresses_and_a_place() {
    let mut h = shop();
    select(&mut h, "Shop");
    find(&mut h, "Add a technology", "rust");
    assert!(matches!(h.state().dialog, Some(Dialog::Architecture(ArchitectureDialog::Knowledge(KnowledgeDialog::Odd { .. })))));
    shot(&mut h, "685-odd-at-that-level");
    push(&mut h, "Cancel");
    assert!(object(&h, "Shop").technologies.is_empty());
    find(&mut h, "Add a technology", "rust");
    push(&mut h, "Add it anyway");
    let rust = object(&h, "Shop").technologies[0].clone();
    // on an app it's nothing to ask about
    h.set_size(vec2(1440.0, 1000.0));
    h.state_mut().show_row(Kind::Object, "api");
    h.run_steps(3);
    find(&mut h, "Add a technology", "rust");
    assert!(h.state().dialog.is_none() && model(&h).objects["api"].technologies == [rust.clone()]);
    let p = in_tree(&h, "Technologies");
    click(&mut h, p);
    h.run_steps(3);
    push(&mut h, "Rust, technology");
    retype(&mut h, "Address of its documentation", "https://doc.rust-lang.org");
    press(&mut h, Key::Enter);
    retype(&mut h, "Address of what's new", "https://blog.rust-lang.org");
    press(&mut h, Key::Enter);
    let m = model(&h);
    assert_eq!((m.technologies[&rust].docs.as_str(), m.technologies[&rust].news.as_str()), ("https://doc.rust-lang.org", "https://blog.rust-lang.org"));
    shot(&mut h, "686-addresses-of-a-technology");
    push(&mut h, "See what's new");
    assert!(says(&h, "blog.rust-lang.org"));
    press(&mut h, Key::Escape);
    // they're in what's exported, and come back. Whoever has none writes none
    let text = h.state().session().unwrap().text();
    assert!(text.contains("\"docs\"") && !Session::new(Project::empty("A", "B")).text().contains("\"docs\""));
}

// ------------------------------------------------------------------------------- lists and tables

fn page_of(h: &mut H, p: Page) {
    h.state_mut().turn_to(p);
    h.run_steps(4);
}

/// Chooses in a list without a search. The one at the left if there are several, as the panel at the side has some of them too.
fn choose(h: &mut H, label: &str, option: &str) {
    let r = h.get_all_by_role_and_label(Role::ComboBox, label).map(|n| n.rect()).min_by(|a, b| a.left().total_cmp(&b.left())).unwrap_or_else(|| panic!("no {label}"));
    click(h, r.center());
    h.run_steps(3);
    let all: Vec<_> = h.get_all_by_label(option).map(|n| n.rect().center()).collect();
    let near = all.into_iter().filter(|p| p.x > r.left() - 10.0 && p.x < r.right() + 60.0 && !r.contains(*p)).min_by(|a, b| (a.y - r.center().y).abs().total_cmp(&(b.y - r.center().y).abs()));
    click(h, near.unwrap_or_else(|| panic!("no {option} in {label}")));
    h.run_steps(3);
}

/// How far down each row of a table is, by the names that are asked for.
fn order(h: &H, names: &[&str]) -> Vec<String> {
    let mut all: Vec<(f32, String)> = names.iter().filter_map(|n| Some((h.query_all_by_label(n).map(|n| n.rect()).find(|r| r.width() > 300.0)?.top(), n.to_string()))).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    all.into_iter().map(|a| a.1).collect()
}

/// G14 and G23: objects go by their tags, `Esc` lets go of what's chosen before it leaves, and `Shift` opens all of what's in something.
#[test]
fn the_table_of_objects_goes_by_tags_and_keys() {
    let mut h = shop();
    let (bank, shop_id) = (object(&h, "Bank").id.clone(), object(&h, "Shop").id.clone());
    let tag = |id: &str, name: &str, order: f64| Command::Put { record: Record::Tag(Arc::new(Tag { id: id.into(), name: name.into(), group: "g".into(), order, ..Default::default() })) };
    let g = TagGroup { id: "g".into(), name: "Risk".into(), ..Default::default() };
    let m = model(&h);
    run(&mut h, vec![
        Command::Put { record: Record::TagGroup(Arc::new(g)) }, tag("high", "High", 0.0), tag("low", "Low", 1.0),
        thing(&m, "mail", "Mail", ObjectKind::System, ""),
    ]);
    run(&mut h, vec![patch(Kind::Object, &shop_id, json!({ "tags": ["high"] })), patch(Kind::Object, &bank, json!({ "tags": ["low"] }))]);
    let m = model(&h);
    run(&mut h, vec![thing(&m, "cart", "Cart", ObjectKind::Component, "api")]);
    page_of(&mut h, Page::Objects);
    let names = ["Bank, System", "Shop, System", "Mail, System"];
    assert_eq!(order(&h, &names), ["Bank, System", "Mail, System", "Shop, System"]);
    push(&mut h, "Sort by Tags");
    assert_eq!(order(&h, &names), ["Shop, System", "Bank, System", "Mail, System"]);
    shot(&mut h, "689-objects-by-tags");
    push(&mut h, "Sort by Tags");
    assert_eq!(order(&h, &names), ["Bank, System", "Shop, System", "Mail, System"], "those without any stay last");
    // Shift opens all of it at once
    let there = |h: &H, n: &str| h.query_by_label(n).is_some();
    assert!(!there(&h, "Cart, Component"));
    let p = at(&h, "Unfold Shop");
    h.event(Event::PointerMoved(p));
    h.step();
    for pressed in [true, false] {
        button(&mut h, p, pressed, Modifiers::SHIFT);
    }
    h.run_steps(3);
    assert!(there(&h, "Cart, Component") && there(&h, "API, App"));
    click(&mut h, p);
    assert!(!there(&h, "API, App"));
    // and so does the keyboard
    push(&mut h, "Shop, System");
    key(&mut h, Key::ArrowRight, Modifiers::SHIFT);
    assert!(there(&h, "Cart, Component"));
    key(&mut h, Key::ArrowLeft, Modifiers::SHIFT);
    press(&mut h, Key::ArrowRight);
    assert!(there(&h, "API, App") && !there(&h, "Cart, Component"), "that was folded too");
    assert!(!h.state().architecture.objects.table.chosen.ids.is_empty());
    press(&mut h, Key::Escape);
    assert!(h.state().architecture.objects.table.chosen.ids.is_empty() && h.state().page() == Some(Page::Objects));
    press(&mut h, Key::Escape);
    assert!(h.state().page().is_none());
}

/// G15, G16 and G17: diagrams and flows go by who worked on them and how much they were used in a time, and a flow is copied from its list.
#[test]
fn diagrams_and_flows_go_by_use_and_people() {
    let mut h = shop();
    let (business, support) = (diagram(&h, "Business").id.clone(), diagram(&h, "Support").id.clone());
    let step = Step { id: "s1".into(), title: "Pays".into(), detail: String::new(), kind: StepKind::Information, extra: Default::default() };
    let flow = |id: &str, name: &str, on: &str| Command::Put { record: Record::Flow(Arc::new(Flow { id: id.into(), name: name.into(), diagram: on.into(), steps: vec![step.clone()], ..Default::default() })) };
    h.state_mut().session_mut().unwrap().author = "Ann".into();
    run(&mut h, vec![flow("buy", "Buying", &business), flow("help", "Asking for help", &support)]);
    for who in ["Ben", "Cleo"] {
        h.state_mut().session_mut().unwrap().author = who.into();
        run(&mut h, vec![patch(Kind::Diagram, &support, json!({ "description": who })), patch(Kind::Flow, "help", json!({ "description": who }))]);
    }
    let shop_id = object(&h, "Shop").id.clone();
    run(&mut h, vec![view("apps", "Apps", Level::App, &shop_id, 0.0)]);
    for d in ["Support", "Apps", "Support", "Apps", "Support"] {
        show(&mut h, d);
    }
    page_of(&mut h, Page::Diagrams);
    let first = |h: &H| {
        let mut all: Vec<_> = h.query_all_by(|n| n.label().is_some_and(|l| (l.starts_with("Business") || l.starts_with("Support")) && n.role() == Role::Button)).filter(|n| n.rect().height() > 180.0).map(|n| (n.rect().left(), n.accesskit_node().label().unwrap())).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all[0].1.clone()
    };
    choose(&mut h, "Sort", "Most people first");
    assert_eq!(first(&h), "Support, By Ben, Cleo");
    choose(&mut h, "Sort", "Most opened first");
    assert!(first(&h).starts_with("Support, Opened: "), "{}", first(&h));
    shot(&mut h, "690-diagrams-by-use");
    choose(&mut h, "Time that's counted", "Yesterday");
    assert!(first(&h).ends_with("Opened: 0"));
    choose(&mut h, "Time that's counted", "All the time");
    page_of(&mut h, Page::Flows);
    push(&mut h, "Sort by People");
    let names = ["Buying, flow", "Asking for help, flow"];
    assert_eq!(order(&h, &names), ["Asking for help, flow", "Buying, flow"]);
    push(&mut h, "Sort by People");
    assert_eq!(order(&h, &names), ["Buying, flow", "Asking for help, flow"]);
    push(&mut h, "Sort by Edits");
    assert_eq!(order(&h, &names), ["Asking for help, flow", "Buying, flow"]);
    push(&mut h, "Asking for help, flow");
    assert!(says(&h, "Ben, Cleo"));
    push(&mut h, "Copy as…");
    h.run_steps(3);
    shot(&mut h, "691-copy-a-flow-from-the-list");
    push(&mut h, "Copy as PlantUML");
    let copied = h.output().platform_output.commands.iter().find_map(|c| if let egui::OutputCommand::CopyText(t) = c { Some(t.clone()) } else { None });
    assert!(copied.is_some_and(|t| t.starts_with("@startuml")) || h.state().toast.as_ref().is_some_and(|t| t.0 == "Copied"));
}

/// G37 and G38: the tables for spreadsheets have links to objects, and what's known of both ends of a connection. What was there before stays where it was.
#[test]
fn tables_say_more_at_their_end() {
    let mut h = shop();
    let bank = object(&h, "Bank").id.clone();
    let tag = Tag { id: "t".into(), name: "Risky".into(), group: "g".into(), ..Default::default() };
    run(&mut h, vec![Command::Put { record: Record::TagGroup(Arc::new(TagGroup { id: "g".into(), name: "G".into(), ..Default::default() })) }, Command::Put { record: Record::Tag(Arc::new(tag)) }, patch(Kind::Object, &bank, json!({ "tags": ["t"] }))]);
    let (m, g) = { let s = h.state().session().unwrap(); (s.model().clone(), s.graph().clone()) };
    let plain = objects_csv(&m, &g, &Scope::Landscape, true).unwrap();
    let at = objects_csv_at(&m, &g, &Scope::Landscape, true, Some("https://diagrams.example.com/landscapes/l1")).unwrap();
    assert!(plain.lines().next().unwrap().ends_with(",count,link") && plain.lines().skip(1).all(|l| l.ends_with(',')));
    assert!(at.lines().any(|l| l.ends_with(&format!(",https://diagrams.example.com/landscapes/l1?object={bank}"))));
    let lines = connections_csv(&m, &g, &Scope::Landscape, true).unwrap();
    let head = lines.lines().next().unwrap();
    assert!(head.ends_with(",updated,sender_external,sender_tags,sender_technologies,receiver_external,receiver_tags,receiver_technologies,relation"));
    assert!(lines.lines().any(|l| l.contains("Authorizes payment") && l.ends_with(",no,,,yes,Risky,,")), "{lines}");
}

// ------------------------------------------------------------------------------------------ flows

/// G31 and G32: titles are next to the numbers on the diagram, and one key goes from writing a flow to playing it and back.
#[test]
fn a_flow_has_titles_on_the_diagram_and_a_key() {
    let mut h = shop();
    let (shop_id, bank) = (object(&h, "Shop").id.clone(), object(&h, "Bank").id.clone());
    let pays = model(&h).connections.values().find(|c| c.name == "Pays").unwrap().id.clone();
    let business = diagram(&h, "Business").id.clone();
    let step = |id: &str, title: &str, kind: StepKind| Step { id: id.into(), title: title.into(), detail: String::new(), kind, extra: Default::default() };
    let message = |response| StepKind::Message { connection: Some(pays.clone()), from: Some(if response { bank.clone() } else { shop_id.clone() }), to: Some(if response { shop_id.clone() } else { bank.clone() }), response };
    let steps = vec![
        step("a", "The basket is checked", StepKind::Process { object: Some(shop_id.clone()) }),
        step("b", "Asks for the money", message(false)),
        step("c", "Says whether that worked, and what the customer is told about it", message(true)),
    ];
    // there's none yet
    key(&mut h, Key::P, Modifiers::ALT);
    assert!(!h.state().is_playing() && says(&h, "There's no flow on this diagram yet"));
    h.state_mut().toast = None;
    run(&mut h, vec![Command::Put { record: Record::Flow(Arc::new(Flow { id: "buy".into(), name: "Buying".into(), diagram: business, steps, ..Default::default() })) }]);
    h.state_mut().edit_flow("buy");
    h.run_steps(3);
    push(&mut h, "Show step 2");
    let was = model(&h);
    key(&mut h, Key::P, Modifiers::ALT);
    assert_eq!(h.state().told_step().unwrap().id, "b", "from the step that was chosen");
    assert!(says(&h, "Show step 2: Asks for the money") && !says(&h, "Show step 1: "));
    shot(&mut h, "692-the-title-of-a-step");
    push(&mut h, "Show everything");
    assert!(says(&h, "Show step 1: The basket is checked") && says(&h, "Show step 3: Says whether"));
    shot(&mut h, "693-all-titles");
    dark(&mut h, "look-titles-dark");
    push(&mut h, "Titles on the diagram");
    assert!(!says(&h, "Show step 1: "));
    press(&mut h, Key::ArrowRight);
    key(&mut h, Key::P, Modifiers::ALT);
    assert!(!h.state().is_playing() && !h.state().view);
    assert_eq!((h.state().architecture.flows.editing.as_deref(), &h.state().architecture.flows.chosen), (Some("buy"), &Some(excalidraw_rs::architecture_ui::Chosen::Step("c".into()))));
    assert_eq!(model(&h), was);
}

// ----------------------------------------------------------------------------------------- import

/// G33, G34 and G35: an import is offered where there's little and at the tables, and files have their technologies and icons.
#[test]
fn an_import_is_offered_and_has_its_technologies() {
    let mut h = start_in(Some(folder("offer-import").join("settings")), None);
    h.state_mut().new_project("Acme", "Commerce", "Business");
    h.run_steps(3);
    page_of(&mut h, Page::Overview);
    shot(&mut h, "695-an-import-is-offered");
    push(&mut h, "Import a model…");
    assert_eq!(h.state().page(), Some(Page::Import));
    h.state_mut().architecture.importing.text = "\
modelObjects:
  - { id: shop, name: Shop, type: system }
  - { id: api, name: API, type: app, parentId: shop, technologyIds: [NodeJS, x7Kq2], icon: { technologyId: postgresql } }
  - { id: db, name: Orders, type: store, parentId: shop, technologyIds: [x7Kq2] }
  - { id: web, name: Website, type: app, parentId: shop, icon: { technologyId: vue } }
catalogTechnologies:
  - { id: vue, name: Vue, websiteUrl: 'https://vuejs.org', docsUrl: 'https://vuejs.org/guide' }
tagGroups:
  - { id: g, name: Risk, tags: [{ id: high, name: High, color: red }] }
modelConnections:
  - { id: reads, name: Reads, originId: api, targetId: db, technologyIds: [x7Kq2] }
".into();
    h.run_steps(4);
    assert!(says(&h, "Technologies of which the file only has the id: 1"));
    shot(&mut h, "696-technologies-by-their-ids");
    push(&mut h, "Import");
    let m = model(&h);
    let tech = |n: &str| object(&h, n).technologies.iter().map(|t| m.technologies[t].name.clone()).collect::<Vec<_>>();
    assert_eq!((tech("API"), tech("Orders"), tech("Website")), (vec!["PostgreSQL".to_string(), "Node.js".into(), "x7Kq2".into()], vec!["x7Kq2".to_string()], vec!["Vue".to_string()]));
    let shown = |n: &str| technologies::shown_on(&m, &object(&h, n)).unwrap().clone();
    assert_eq!((shown("API").icon.as_str(), shown("Website").docs.as_str()), ("postgresql", "https://vuejs.org/guide"));
    assert_eq!(m.tags.values().next().unwrap().name, "High");
    assert_eq!(m.connections.values().next().unwrap().technologies.len(), 1);
    // at the tables there's a way to it as well
    for p in [Page::Objects, Page::Connections] {
        page_of(&mut h, p);
        push(&mut h, "Import…");
        assert_eq!(h.state().page(), Some(Page::Import));
    }
    // it's offered until somebody doesn't want it, and not where it isn't allowed
    page_of(&mut h, Page::Overview);
    push(&mut h, "Don't offer it here again");
    assert!(h.query_by_label("Import a model…").is_none());
    h.state_mut().new_project("Second", "Main", "First");
    h.run_steps(3);
    page_of(&mut h, Page::Overview);
    assert!(h.query_by_label("Import a model…").is_some());
    h.state_mut().view = true;
    h.run_steps(3);
    assert!(h.query_by_label("Import a model…").is_none());
}

// ---------------------------------------------------------------------------------------- numbers

/// G20, G21 and D05: how complete and how right it is are plain shares, on the page, the overview and for each diagram, and lead to why.
#[test]
fn it_is_said_how_complete_and_how_right_it_is() {
    use excalidraw_rs::architecture::score::{About, LONG, Share, complete, right};
    let mut h = shop();
    let (shop_id, bank) = (object(&h, "Shop").id.clone(), object(&h, "Bank").id.clone());
    let business = diagram(&h, "Business").id.clone();
    // two objects and a line are on the diagram: five things to know of each object and one more of Shop, and three of the line
    let of = |h: &H, a: &About| { let s = h.state().session().unwrap(); complete(s.model(), s.graph(), a) };
    let c = of(&h, &About::Diagram(business.clone()));
    assert_eq!(c.share, Share { of: 4 + 4 + 2 + 3, missing: 4 + 4 + 2 + 2 }, "{:?}", c.gaps);
    assert_eq!(c.share.percent(), Some(7));
    run(&mut h, vec![patch(Kind::Object, &bank, json!({ "description": "Keeps the money", "caption": "Keeps money" }))]);
    assert_eq!(of(&h, &About::Diagram(business.clone())).share.missing, 10);
    // all of it goes by the same gaps as the page and the tables
    let s = h.state().session().unwrap();
    let gaps: usize = [Kind::Object, Kind::Connection].iter().flat_map(|k| inventory::gaps(s.model(), s.graph(), *k, None)).map(|x| x.1).sum();
    assert_eq!(complete(s.model(), s.graph(), &About::All).share.missing, gaps);
    // what's removed and still used, and what nobody looked at for long. With several reasons it counts once
    run(&mut h, vec![patch(Kind::Object, &bank, json!({ "status": "removed" }))]);
    let now = excalidraw_rs::model::now_ms();
    let r = |h: &H, a: &About, at: i64, seen: Option<i64>| { let s = h.state().session().unwrap(); right(s.model(), s.graph(), a, [].iter(), |_| seen, at) };
    let one = r(&h, &About::All, now, None);
    assert_eq!((one.in_use.clone(), one.share), (vec![bank.clone()], Share { of: 6 + 4 + 2, missing: 1 }));
    let later = now + (LONG + 1) * 24 * 60 * 60 * 1000;
    let old = r(&h, &About::Diagram(business.clone()), later, None);
    assert_eq!((old.share, old.unseen.len()), (Share { of: 4, missing: 4 }, 4), "Bank has two reasons");
    assert_eq!(r(&h, &About::Diagram(business.clone()), later, Some(later)).share.missing, 1, "somebody opened the diagram meanwhile");
    // with nothing there's no number
    assert_eq!((Share::default().percent(), Share { of: 1000, missing: 1 }.percent(), Share { of: 3, missing: 0 }.percent()), (None, Some(99), Some(100)));
    // on the overview, and from there to what it's made of
    page_of(&mut h, Page::Overview);
    let line = h.get_by_label_contains("Thought to be right: 91 %").rect().center();
    click(&mut h, line);
    assert_eq!(h.state().page(), Some(Page::Health));
    assert!(says(&h, "How complete it is: ") && says(&h, "Removed, but still in use: 1"));
    point(&mut h, (900.0, 700.0).into(), 3);
    shot(&mut h, "674-how-complete-and-how-right");
    dark(&mut h, "694-how-complete-in-the-dark");
    let p = h.get_all_by_label("Bank").map(|n| n.rect().center()).find(|p| p.x < 1100.0).unwrap();
    click(&mut h, p);
    assert_eq!(h.state().selected_object().unwrap().name, "Bank");
    // and for a diagram, from its menu
    crumb(&mut h, "Business");
    let p = h.get_by_label_contains("Thought to be right: 75 %").rect().center();
    click(&mut h, p);
    h.run_steps(3);
    assert!(says(&h, "Only the diagram Business"));
    push(&mut h, "How these numbers are worked out");
    h.run_steps(20);
    point(&mut h, (900.0, 700.0).into(), 3);
    shot(&mut h, "680-of-one-diagram");
    let p = h.get_all_by_label("Shop").map(|n| n.rect().center()).find(|p| p.x < 1100.0).unwrap();
    click(&mut h, p);
    assert!(h.state().page().is_none() && h.state().selected_object().is_some_and(|o| o.id == shop_id));
    page_of(&mut h, Page::Health);
    assert!(!says(&h, "Only the diagram"));
}
