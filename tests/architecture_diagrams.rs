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
