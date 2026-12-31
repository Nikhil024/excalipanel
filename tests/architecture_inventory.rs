//! The pages with all objects and connections, worked with mouse and keyboard.

mod support;
use excalidraw_rs::architecture::inventory::{Gap, Want};
use egui_kittest::kittest::NodeT;
use support::*;

fn patch(kind: Kind, id: &str, f: serde_json::Value) -> Command {
    Command::Patch { kind, id: id.into(), fields: f.as_object().unwrap().clone() }
}

fn put(r: Record) -> Command {
    Command::Put { record: r }
}

fn thing(h: &H, id: &str, name: &str, kind: ObjectKind, parent: &str) -> Command {
    let p = model(h).objects.get(parent).map(|p| (p.id.clone(), p.domain.clone()));
    let d = model(h).domains.values().next().unwrap().clone();
    let (parent, domain) = p.unwrap_or(if parent.is_empty() { (d.root.clone(), d.id.clone()) } else { (parent.into(), d.id.clone()) });
    put(Record::Object(Arc::new(Object { id: id.into(), name: name.into(), kind, parent: Some(parent), domain, ..Default::default() })))
}

fn line(id: &str, name: &str, from: &str, to: &str, via: Option<&str>) -> Command {
    let c = Connection { id: id.into(), name: name.into(), from: from.into(), to: to.into(), via: via.map(Into::into), ..Default::default() };
    put(Record::Connection(Arc::new(c)))
}

fn run(h: &mut H, commands: Vec<Command>) {
    assert!(h.state_mut().carry_out("Prepare", commands), "{:?}", h.state().toast);
    h.run_steps(3);
}

/// Shop and Bank on Business and Support, and more that's on no diagram.
fn shop() -> H {
    let mut h = two_views(None);
    let shop = object(&h, "Shop").id.clone();
    let bank = object(&h, "Bank").id.clone();
    let c = vec![
        thing(&h, "api", "API", ObjectKind::App, &shop),
        thing(&h, "site", "Website", ObjectKind::App, &shop),
        thing(&h, "queue", "Order queue", ObjectKind::Store, &shop),
        thing(&h, "cart", "Cart", ObjectKind::Component, "api"),
        thing(&h, "mail", "Mail", ObjectKind::System, ""),
        line("one", "Authorizes payment", "api", &bank, Some("queue")),
        line("two", "Refunds payment", "api", &bank, Some("queue")),
        line("three", "Sends receipts", "api", "mail", Some("queue")),
        line("four", "Calls", "site", "api", None),
        patch(Kind::Object, "api", serde_json::json!({ "description": "All that the **website** and the apps ask for.", "caption": "Orders and carts" })),
    ];
    run(&mut h, c);
    h
}

fn turn(h: &mut H, page: &str) {
    push(h, page);
    h.run_steps(3);
}

fn rows(h: &H) -> Vec<String> {
    let m = model(h);
    let name = |r: &inventory::Row| format!("{}{}{}", " ".repeat(r.depth), m.name_of(Kind::Object, &r.id), if r.fits { "" } else { "~" });
    h.state().architecture.objects.rows().iter().map(name).collect()
}

fn lines(h: &H) -> Vec<String> {
    let m = model(h);
    h.state().architecture.connections.rows().iter().map(|c| m.connections[c].name.clone()).collect()
}

fn chosen(h: &H) -> Vec<String> {
    let m = model(h);
    let mut l: Vec<String> = h.state().architecture.objects.table.chosen.ids.iter().map(|o| m.objects[o].name.clone()).collect();
    l.sort();
    l
}

fn click_with(h: &mut H, label: &str, m: Modifiers) {
    let p = h.get_all_by_label(label).last().unwrap_or_else(|| panic!("no {label}")).rect().center();
    h.event(Event::PointerMoved(p));
    h.step();
    button(h, p, true, m);
    button(h, p, false, m);
    h.run_steps(3);
}

/// Chooses from a list, with or without a search.
fn choose(h: &mut H, label: &str, what: &str) {
    let r = h.get_all_by_role(egui::accesskit::Role::ComboBox).rfind(|n| n.accesskit_node().label().as_deref() == Some(label));
    let r = r.unwrap_or_else(|| panic!("no list {label}")).rect();
    click(h, r.center());
    // the one below the list, as others can have the same name
    let far = |q: &Pos2| if q.y > r.bottom() { q.distance(r.center()) } else { f32::MAX };
    let all = h.get_all_by_label(what).map(|n| n.rect().center());
    let p = all.min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or_else(|| panic!("no {what} in {label}"));
    click(h, p);
    h.run_steps(3);
}

/// The same for long lists, by typing a part of it.
fn find(h: &mut H, label: &str, what: &str) {
    let r = h.get_by_role_and_label(egui::accesskit::Role::ComboBox, label).rect();
    click(h, r.center());
    write(h, what);
    press(h, Key::Enter);
}

fn says(h: &H, text: &str) -> bool {
    h.query_all_by_role(egui::accesskit::Role::Label).any(|n| n.accesskit_node().value().as_deref() == Some(text))
}

fn count(h: &H, g: Gap) -> usize {
    h.state().architecture.objects.gaps().iter().find(|x| x.0 == g).unwrap().1
}

/// L04
#[test]
fn objects_that_are_nowhere_are_in_the_table() {
    let mut h = shop();
    turn(&mut h, "Objects");
    assert_eq!(h.state().page(), Some(Page::Objects));
    assert_eq!(rows(&h), ["Bank", "Mail", "Shop"]);
    shot(&mut h, "80-objects");
    // Mail is on no diagram, but can be changed
    push(&mut h, "Mail, System");
    assert_eq!(chosen(&h), ["Mail"]);
    assert!(says(&h, "On no diagram"));
    retype(&mut h, "Name", "Mailer");
    press(&mut h, Key::Enter);
    assert_eq!(object(&h, "Mailer").id, "mail");
    retype(&mut h, "Caption", "Sends mail");
    // leaving the field by a click on another row keeps it
    push(&mut h, "Bank, System");
    assert_eq!(object(&h, "Mailer").caption, "Sends mail");
    // what's in it is there with a click
    push(&mut h, "Unfold Shop");
    assert_eq!(rows(&h), ["Bank", "Mailer", "Shop", " API", " Order queue", " Website"]);
    push(&mut h, "Expand all");
    assert_eq!(rows(&h).len(), 7);
    shot(&mut h, "81-objects-open");
    // the order is of each branch
    push(&mut h, "Sort by Name");
    assert_eq!(rows(&h), ["Shop", " Website", " Order queue", " API", "  Cart", "Mailer", "Bank"]);
    push(&mut h, "Sort by Diagrams");
    assert_eq!(rows(&h)[..2], ["Bank", "Shop"]);
    push(&mut h, "Sort by Description");
    assert_eq!(rows(&h)[..4], ["Bank", "Mailer", "Shop", " API"], "those with the longest first");
    push(&mut h, "Fold all");
    assert_eq!(rows(&h).len(), 3);
}

/// L04
#[test]
fn a_search_shows_where_things_are_and_can_be_opened() {
    let mut h = shop();
    turn(&mut h, "Objects");
    push(&mut h, "Unfold Shop");
    push(&mut h, "Website, App");
    push(&mut h, "Fold Shop");
    retype(&mut h, "Search objects...", "queue");
    assert_eq!(rows(&h), ["Shop~", " Order queue"]);
    push(&mut h, "Order queue, Store");
    push(&mut h, "Unfold Shop");
    assert_eq!(rows(&h), ["Shop~", " API~", " Order queue", " Website~"], "the others are there too, but dimmed");
    assert_eq!(chosen(&h), ["Order queue"], "it's still chosen");
    shot(&mut h, "82-search");
    push(&mut h, "Fold Shop");
    assert_eq!(rows(&h), ["Shop~", " Order queue"]);
    push(&mut h, "Clear filters");
    assert_eq!(rows(&h), ["Bank", "Mail", "Shop"], "as it was before the search");
    retype(&mut h, "Search objects...", "nothing like it");
    assert!(rows(&h).is_empty());
    shot(&mut h, "83-nothing-fits");
    push(&mut h, "Show all");
    assert_eq!(rows(&h).len(), 3);
}

/// L04
#[test]
fn objects_are_made_copied_and_deleted_in_the_table() {
    let mut h = start_in(None, None);
    h.state_mut().new_project("Acme", "Commerce", "Business");
    h.run_steps(3);
    turn(&mut h, "Objects");
    assert!(says(&h, "There are no objects yet"));
    shot(&mut h, "84-no-objects");
    push(&mut h, "New object");
    write(&mut h, "Shop");
    shot(&mut h, "85-new-object");
    press(&mut h, Key::Enter);
    assert_eq!((object(&h, "Shop").kind, chosen(&h)), (ObjectKind::System, vec!["Shop".to_string()]));
    // the next one goes into what's chosen if it can
    push(&mut h, "New object");
    write(&mut h, "API");
    choose(&mut h, "Type", "App");
    push(&mut h, "Create");
    let shop = object(&h, "Shop").id.clone();
    assert_eq!(object(&h, "API").parent.as_ref(), Some(&shop));
    assert_eq!(rows(&h), ["Shop", " API"]);
    // a name that's there already is refused where it's typed
    push(&mut h, "New object");
    write(&mut h, "api");
    press(&mut h, Key::Enter);
    assert!(h.state().dialog.is_some() && model(&h).objects.len() == 3);
    press(&mut h, Key::Escape);
    push(&mut h, "Shop, System");
    push(&mut h, "Duplicate");
    assert_eq!(rows(&h), ["Shop", " API", "Shop copy"]);
    let copy = object(&h, "Shop copy").id.clone();
    assert_eq!(model(&h).objects.values().filter(|o| o.name == "API").count(), 2);
    assert_eq!(chosen(&h), ["Shop copy"]);
    press(&mut h, Key::Delete);
    assert!(matches!(h.state().dialog, Some(Dialog::Architecture(ArchitectureDialog::Delete { .. }))));
    push(&mut h, "Delete everywhere");
    assert!(!model(&h).objects.contains_key(&copy) && rows(&h) == ["Shop", " API"]);
    undo(&mut h);
    assert!(model(&h).objects.contains_key(&copy));
}

/// L04
#[test]
fn several_rows_are_chosen_with_ctrl_and_shift() {
    let mut h = shop();
    turn(&mut h, "Objects");
    push(&mut h, "Expand all");
    push(&mut h, "Bank, System");
    click_with(&mut h, "Shop, System", Modifiers::SHIFT);
    assert_eq!(chosen(&h), ["Bank", "Mail", "Shop"]);
    click_with(&mut h, "Mail, System", CTRL);
    click_with(&mut h, "Cart, Component", CTRL);
    assert_eq!(chosen(&h), ["Bank", "Cart", "Shop"]);
    press(&mut h, Key::ArrowDown);
    assert_eq!(chosen(&h), ["Order queue"], "the arrow keys go on from the last one");
    key(&mut h, Key::ArrowDown, Modifiers::SHIFT);
    assert_eq!(chosen(&h), ["Order queue", "Website"]);
    key(&mut h, Key::A, CTRL);
    assert_eq!(chosen(&h).len(), 7);
    press(&mut h, Key::Home);
    assert_eq!(chosen(&h), ["Bank"]);
    // the diagram behind doesn't hear any of it
    assert!(h.state().ed.selected.is_empty());
    // what's chosen goes first, and then the page
    press(&mut h, Key::Escape);
    assert!(chosen(&h).is_empty() && h.state().page() == Some(Page::Objects));
    press(&mut h, Key::Escape);
    assert_eq!(h.state().page(), None);
}

/// L05
#[test]
fn parallel_connections_are_apart_and_changed_at_once() {
    let mut h = shop();
    turn(&mut h, "Connections");
    assert_eq!(lines(&h), ["Authorizes payment", "Calls", "Pays", "Refunds payment", "Sends receipts"]);
    shot(&mut h, "86-connections");
    find(&mut h, "Filter by what it goes through", "Shop / Order queue");
    assert_eq!(lines(&h), ["Authorizes payment", "Refunds payment", "Sends receipts"]);
    find(&mut h, "Filter by receiver", "Bank");
    assert_eq!(lines(&h), ["Authorizes payment", "Refunds payment"], "two between the same two");
    key(&mut h, Key::A, CTRL);
    shot(&mut h, "87-connections-chosen");
    choose(&mut h, "Status", "Deprecated");
    let old = |h: &H| model(h).connections.values().filter(|c| c.status == Status::Deprecated).map(|c| c.id.clone()).collect::<Vec<_>>();
    assert_eq!(old(&h), ["one", "two"], "and no other");
    undo(&mut h);
    assert!(old(&h).is_empty(), "it's one step");
    push(&mut h, "Refunds payment, API to Bank");
    choose(&mut h, "Status", "Future");
    assert_eq!(model(&h).connections["two"].status, Status::Future);
    assert_eq!(model(&h).connections["one"].status, Status::Live);
    // everything about it can be changed here, although it's on no diagram
    retype(&mut h, "Name", "Pays back");
    press(&mut h, Key::Enter);
    assert_eq!(model(&h).connections["two"].name, "Pays back");
    push(&mut h, "Clear filters");
    find(&mut h, "Filter by sender", "Shop / Website");
    assert_eq!(lines(&h), ["Calls"]);
    choose(&mut h, "Filter by sender", "From anything");
    find(&mut h, "Filter by what it's at", "Shop");
    assert_eq!(lines(&h).len(), 5, "with what's in it");
    choose(&mut h, "Filter by status", "Future");
    assert_eq!(lines(&h), ["Pays back"]);
    choose(&mut h, "Filter by status", "Any status");
    choose(&mut h, "Filter by diagrams", "On a diagram");
    assert_eq!(lines(&h), ["Pays"]);
    choose(&mut h, "Filter by diagrams", "Shown or not");
    choose(&mut h, "Filter by description", "With a description");
    assert!(lines(&h).is_empty());
}

/// L06
#[test]
fn hidden_lines_stay_and_counts_follow() {
    let mut h = shop();
    // all of the side is to be seen
    h.set_size(vec2(1440.0, 1000.0));
    let pays = model(&h).connections.values().find(|c| c.name == "Pays").unwrap().id.clone();
    let on = |h: &H| h.state().session().unwrap().graph().drawn_in(&pays).len();
    let of = |h: &H, name: &str| h.state().session().unwrap().graph().shown_in(&object(h, name).id).len();
    assert_eq!((on(&h), of(&h, "Shop")), (2, 2));
    select_line(&mut h, "Pays");
    press(&mut h, Key::Delete);
    assert_eq!(on(&h), 1);
    show(&mut h, "Support");
    select_line(&mut h, "Pays");
    press(&mut h, Key::Delete);
    assert_eq!(on(&h), 0);
    turn(&mut h, "Connections");
    assert!(lines(&h).contains(&"Pays".to_string()), "it's on no diagram, but still there");
    push(&mut h, "Pays, Shop to Bank");
    assert!(says(&h, "On no diagram"));
    undo(&mut h);
    undo(&mut h);
    assert_eq!(on(&h), 2);
    assert!(says(&h, "On 2 diagrams"));
    // a diagram that goes takes its places with it, and brings them back
    let support = diagram(&h, "Support").id.clone();
    let was = model(&h);
    assert!(h.state_mut().carry_out("Delete Support", vec![Command::Delete { kind: Kind::Diagram, id: support }]));
    h.run_steps(3);
    assert_eq!((on(&h), of(&h, "Shop")), (1, 1));
    assert!(says(&h, "On 1 diagram"));
    undo(&mut h);
    assert_eq!((on(&h), of(&h, "Shop")), (2, 2));
    assert_eq!(model(&h), was);
    // a reference leads to its diagram, with the line selected and in view
    shot(&mut h, "88-references");
    h.get_by_label("Show on Support").scroll_to_me();
    h.run_steps(20);
    push(&mut h, "Show on Support");
    assert_eq!((h.state().page(), h.state().diagram().unwrap().name.as_str()), (None, "Support"));
    assert_eq!(h.state().selected_parts().1, std::slice::from_ref(&pays));
    let b = h.state().ed.bounds_of(&h.state().ed.selected).unwrap();
    assert!(h.state().canvas.shows(&b));
    // from the side of a diagram as well
    push(&mut h, "Show on Business");
    assert_eq!(h.state().diagram().unwrap().name, "Business");
    assert_eq!(h.state().selected_parts().1, [pays]);
}

/// L06
#[test]
fn what_cant_be_done_for_all_is_done_for_none() {
    let mut h = shop();
    turn(&mut h, "Connections");
    key(&mut h, Key::A, CTRL);
    let was = model(&h);
    // one of them starts at the API, so it can't go through it
    find(&mut h, "Goes through", "Shop / API");
    assert!(h.state().toast.is_some(), "it says why");
    assert_eq!(model(&h), was, "not even the first ones were changed");
    assert_eq!(h.state().session().unwrap().revision(), h.state().session().unwrap().project().revision);
    let ids = ["one".to_string(), "gone".into()];
    let c = inventory::set_status(&was, &[], &ids, Status::Future);
    assert!(!h.state_mut().carry_out("Change status", c));
    assert_eq!(model(&h), was);
}

/// L06
#[test]
fn several_are_taken_off_or_deleted_after_a_preview() {
    let mut h = shop();
    turn(&mut h, "Objects");
    push(&mut h, "Bank, System");
    click_with(&mut h, "Shop, System", CTRL);
    let was = model(&h);
    push(&mut h, "Remove from all diagrams…");
    let comes = |h: &H| match &h.state().dialog {
        Some(Dialog::Architecture(ArchitectureDialog::Knowledge(KnowledgeDialog::Change { comes, .. }))) => comes.clone(),
        _ => panic!("it asks"),
    };
    assert_eq!(comes(&h), [("It disappears from".to_string(), vec!["Business".to_string(), "Support".into()])].map(|mut c| { c.1.sort(); c }));
    h.run_steps(2);
    shot(&mut h, "89-take-off");
    push(&mut h, "Cancel");
    assert_eq!(model(&h), was);
    push(&mut h, "Remove from all diagrams…");
    push(&mut h, "Remove from diagrams");
    assert!(diagram(&h, "Business").placements.is_empty() && diagram(&h, "Support").placements.is_empty());
    assert_eq!((model(&h).objects.len(), model(&h).connections.len()), (was.objects.len(), was.connections.len()));
    undo(&mut h);
    assert_eq!(model(&h), was, "one step brings all of it back");
    push(&mut h, "Delete from the model…");
    let all = comes(&h);
    let of = |what: &str| all.iter().find(|c| c.0 == what).map_or(0, |c| c.1.len());
    assert_eq!((of("Objects inside it"), of("Connections"), of("It disappears from")), (4, 5, 2), "{all:?}");
    h.run_steps(2);
    shot(&mut h, "90-delete-several");
    push(&mut h, "Delete everywhere");
    assert_eq!(rows(&h), ["Mail"]);
    undo(&mut h);
    assert_eq!(model(&h), was);
}

/// T10
#[test]
fn gaps_are_counted_and_lead_to_their_rows() {
    let mut h = shop();
    let d = domain_records("money", "money-root", "Money", 1.0).map(put);
    run(&mut h, d.into());
    let more = vec![thing(&h, "ledger", "Ledger", ObjectKind::System, "money-root"), thing(&h, "audit", "Audit", ObjectKind::System, "money-root")];
    run(&mut h, more);
    turn(&mut h, "Objects");
    choose(&mut h, "Domain", "Commerce");
    assert_eq!((count(&h, Gap::Description), count(&h, Gap::Diagram)), (6, 5));
    push(&mut h, "No description");
    push(&mut h, "On no diagram");
    let fits = |h: &H| rows(h).iter().filter(|r| !r.ends_with('~')).map(|r| r.trim().to_string()).collect::<Vec<_>>();
    assert_eq!(fits(&h), ["Mail", "Cart", "Order queue", "Website"]);
    assert_eq!(chosen(&h), ["Mail"], "it goes to the first");
    shot(&mut h, "91-gaps");
    push(&mut h, "Order queue, Store");
    retype(&mut h, "Description", "Orders wait here until they're packed.");
    push(&mut h, "Mail, System");
    assert_eq!(fits(&h), ["Mail", "Cart", "Website"], "one less, and only that");
    assert_eq!((count(&h, Gap::Description), count(&h, Gap::Diagram)), (5, 5));
    undo(&mut h);
    assert_eq!(fits(&h).len(), 4);
    push(&mut h, "Clear filters");
    choose(&mut h, "Domain", "Money");
    assert_eq!((count(&h, Gap::Description), count(&h, Gap::Diagram)), (2, 2));
    assert_eq!(rows(&h), ["Audit", "Ledger"]);
    choose(&mut h, "Domain", "All domains");
    assert_eq!(count(&h, Gap::Description), 8);
    assert_eq!(rows(&h), ["Commerce", " Bank", " Mail", " Shop", "Money", " Audit", " Ledger"]);
    choose(&mut h, "Filter by external", "External");
    assert_eq!(rows(&h), ["Commerce", " Bank"]);
    choose(&mut h, "Filter by external", "Internal or not");
    choose(&mut h, "Filter by type", "App");
    assert_eq!(rows(&h), ["Commerce", " Shop~", "  API", "  Website"]);
    choose(&mut h, "Filter by caption", "With a caption");
    assert_eq!(rows(&h), ["Commerce", " Shop~", "  API"]);
    turn(&mut h, "Connections");
    let names = h.state().architecture.connections.gaps().to_vec();
    assert!(names.contains(&(Gap::Description, 5)) && names.contains(&(Gap::Name, 0)), "{names:?}");
}

/// Reading stays possible in view mode, but nothing can be changed.
#[test]
fn in_view_mode_the_tables_only_show() {
    let mut h = shop();
    turn(&mut h, "Objects");
    push(&mut h, "Bank, System");
    h.state_mut().view = true;
    h.run_steps(3);
    let was = model(&h);
    for gone in ["New object", "Duplicate", "Delete from the model…", "Add a tag"] {
        assert!(h.query_by_label(gone).is_none(), "{gone}");
    }
    press(&mut h, Key::Delete);
    assert!(h.state().dialog.is_none());
    shot(&mut h, "92-view-mode");
    push(&mut h, "Show on Support");
    assert_eq!(h.state().diagram().unwrap().name, "Support");
    assert_eq!(model(&h), was);
}

#[test]
fn a_large_model_stays_quick() {
    let mut h = shop();
    let c = (0..3000).map(|i| thing(&h, &format!("s{i}"), &format!("System {i}"), ObjectKind::System, "")).collect();
    run(&mut h, c);
    turn(&mut h, "Objects");
    assert_eq!(rows(&h).len(), 3003);
    let painted = h.get_all_by_role(egui::accesskit::Role::Button).filter(|n| n.accesskit_node().label().is_some_and(|l| l.ends_with(", System"))).count();
    assert!(painted < 40, "only what's in view is laid out, not {painted}");
    press(&mut h, Key::End);
    h.run_steps(3);
    assert_eq!(chosen(&h), ["System 999"]);
    assert!(h.query_by_label("System 999, System").is_some(), "it's in view");
    let t = std::time::Instant::now();
    h.run_steps(20);
    println!("{:?} for 20 frames", t.elapsed());
    assert!(t.elapsed().as_secs_f64() < 6.0, "{:?} for 20 frames", t.elapsed());
}

/// What's looked for in one project isn't in another.
#[test]
fn each_project_starts_with_all_of_its_rows() {
    let mut h = shop();
    turn(&mut h, "Objects");
    push(&mut h, "Mail, System");
    h.state_mut().architecture.objects.filter.technology = Want::None;
    h.state_mut().new_project("Other", "Main", "Context");
    h.run_steps(3);
    turn(&mut h, "Objects");
    assert!(rows(&h).is_empty() && chosen(&h).is_empty());
    assert_eq!(h.state().architecture.objects.filter.technology, Want::Any);
}
