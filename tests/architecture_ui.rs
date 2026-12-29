//! Architecture projects in the real application, driven with mouse and keyboard, without a window.
//!
//! With `EXCALIPANEL_SHOTS` set to a folder, the pictures of `docs/architecture/screenshots` are made again.

use egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use excalidraw_rs::app::{App, Dialog};
use excalidraw_rs::architecture::*;
use excalidraw_rs::architecture_ui::ArchitectureDialog;
use excalidraw_rs::side::Side;
use std::path::{Path, PathBuf};
use std::sync::Arc;

type H = Harness<'static, App>;
const NONE: Modifiers = Modifiers::NONE;
const CTRL: Modifiers = Modifiers::COMMAND;

fn start_in(dir: Option<PathBuf>, open: Option<PathBuf>) -> H {
    let mut h = Harness::builder().with_size(vec2(1440.0, 860.0)).with_max_steps(30).with_step_dt(1.0 / 60.0).wgpu().build_eframe(|cc| {
        let mut app = App::new(&cc.egui_ctx, dir, open);
        app.file_dialogs = false;
        app.own_title_bar = true;
        app
    });
    h.run_steps(3);
    h
}

fn leave(h: &mut H) {
    #[cfg(windows)]
    eframe::App::on_exit(h.state_mut());
    #[cfg(not(windows))]
    eframe::App::on_exit(h.state_mut(), None);
}

/// A folder of the test's own.
fn folder(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("architecture-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn button(h: &mut H, pos: Pos2, pressed: bool, modifiers: Modifiers) {
    h.event(Event::ModifiersChanged(modifiers));
    h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers });
    h.step();
    h.event(Event::ModifiersChanged(NONE));
}

fn click(h: &mut H, p: Pos2) {
    h.event(Event::PointerMoved(p));
    h.step();
    button(h, p, true, NONE);
    button(h, p, false, NONE);
    h.run_steps(2);
}

/// Lets double-click detection forget about earlier clicks.
fn pause(h: &mut H) {
    h.run_steps(35);
}

fn double_click(h: &mut H, p: Pos2) {
    pause(h);
    click(h, p);
    click(h, p);
    h.run_steps(3);
}

fn drag(h: &mut H, a: Pos2, b: Pos2) {
    pause(h);
    h.event(Event::PointerMoved(a));
    h.step();
    button(h, a, true, NONE);
    for i in 1..=6 {
        h.event(Event::PointerMoved(a + (b - a) * (i as f32 / 6.0)));
        h.step();
    }
    button(h, b, false, NONE);
    h.run_steps(3);
}

fn key(h: &mut H, k: Key, m: Modifiers) {
    h.key_press_modifiers(m, k);
    h.run_steps(3);
}

fn press(h: &mut H, k: Key) {
    key(h, k, NONE);
}

fn write(h: &mut H, s: &str) {
    h.event(Event::Text(s.into()));
    h.run_steps(3);
}

/// Clicks a button, or something like it, by its label.
fn push(h: &mut H, label: &str) {
    let r = h.get_all_by_label(label).last().unwrap_or_else(|| panic!("no {label}")).rect();
    click(h, r.center());
}

/// Types something else in a field.
fn retype(h: &mut H, label: &str, s: &str) {
    let r = h.get_by_role_and_label(egui::accesskit::Role::TextInput, label).rect();
    click(h, r.center());
    key(h, Key::A, CTRL);
    if s.is_empty() { press(h, Key::Delete) } else { write(h, s) }
}

fn shot(h: &mut H, name: &str) {
    let Some(dir) = std::env::var_os("EXCALIPANEL_SHOTS") else { return };
    h.run_steps(3);
    static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let img = {
        let _lock = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        h.render().expect("renders")
    };
    img.save(Path::new(&dir).join(format!("{name}.png"))).unwrap();
}

fn model(h: &H) -> Model {
    h.state().session().expect("a project is in front").model().clone()
}

fn object(h: &H, name: &str) -> Arc<Object> {
    model(h).objects.values().find(|o| o.name == name).unwrap_or_else(|| panic!("no object {name}")).clone()
}

fn diagram(h: &H, name: &str) -> Arc<Diagram> {
    model(h).diagrams.values().find(|d| d.name == name).unwrap_or_else(|| panic!("no diagram {name}")).clone()
}

/// Where an object is on a diagram.
fn placed(h: &H, on: &str, name: &str) -> Option<Placement> {
    let o = object(h, name);
    diagram(h, on).placements.values().find(|p| p.object == o.id).cloned()
}

/// Where an object of the diagram in front is on the screen, as a part of its size.
fn spot(h: &H, name: &str, x: f64, y: f64) -> Pos2 {
    let front = h.state().diagram().expect("a diagram is in front");
    let p = placed(h, &front.name, name).unwrap_or_else(|| panic!("{name} isn't here"));
    h.state().canvas.to_screen([p.x + p.width * x, p.y + p.height * y])
}

/// Makes a new project as the user does.
fn new_project(h: &mut H, landscape: &str, domain: &str, diagram: &str) {
    push(h, "New architecture project");
    retype(h, "Landscape", landscape);
    retype(h, "First domain", domain);
    retype(h, "First context diagram", diagram);
    push(h, "Create");
    h.run_steps(3);
    assert!(h.state().dialog.is_none());
}

/// Drags an object from the bar at the bottom to a place on the screen, and names it.
fn add(h: &mut H, kind: &str, name: &str, to: (f32, f32)) {
    let from = in_palette(h, kind);
    drag(h, from, to.into());
    assert!(h.state().architecture.chooser.is_some(), "it asks for the {kind}");
    if name == "Bank" {
        push(h, "External");
    }
    write(h, name);
    press(h, Key::Enter);
    assert!(h.state().architecture.chooser.is_none(), "{name} was added");
    assert!(object(h, name).kind != ObjectKind::Root);
}

fn in_palette(h: &H, kind: &str) -> Pos2 {
    let all = h.get_all_by_label(kind).map(|n| n.rect().center());
    all.filter(|p| p.y > 800.0).next().unwrap_or_else(|| panic!("no {kind} to add"))
}

/// Clicks the one with this label that's in the way at the top.
fn crumb(h: &mut H, label: &str) {
    let all: Vec<Pos2> = h.get_all_by_label(label).map(|n| n.rect().center()).collect();
    let p = all.into_iter().find(|p| p.y > 70.0 && p.y < 120.0 && p.x < 800.0).unwrap_or_else(|| panic!("no {label} at the top"));
    click(h, p);
}

/// The line of the tree at the side with this name.
fn in_tree(h: &H, label: &str) -> Pos2 {
    let all: Vec<Pos2> = h.get_all_by_label(label).map(|n| n.rect().center()).collect();
    all.into_iter().find(|p| p.x > 1190.0 && p.y > 100.0).unwrap_or_else(|| panic!("no {label} in the tree"))
}

fn select(h: &mut H, name: &str) {
    press(h, Key::Escape);
    pause(h);
    let p = spot(h, name, 0.5, 0.9);
    click(h, p);
    assert_eq!(h.state().selected_object().map(|o| o.name.clone()).as_deref(), Some(name));
}

fn select_line(h: &mut H, name: &str) {
    let (d, m) = (h.state().diagram().unwrap(), model(h));
    let id = d.edges.values().find(|e| m.connections[&e.connection].name == name).unwrap_or_else(|| panic!("no line {name}")).id.clone();
    h.state_mut().point_out(&id);
    h.run_steps(3);
}

/// Draws a line between two objects, and answers what it stands for.
fn connect(h: &mut H, a: &str, b: &str, name: &str) {
    let (from, to) = (spot(h, a, 0.5, 0.8), spot(h, b, 0.5, 0.8));
    press(h, Key::Escape);
    press(h, Key::A);
    drag(h, from, to);
    assert!(h.state().architecture.chooser.is_some(), "it asks for the connection");
    write(h, name);
    press(h, Key::Enter);
    assert!(h.state().architecture.chooser.is_none());
}

fn undo(h: &mut H) {
    key(h, Key::Z, CTRL);
}

#[test]
fn a_project_is_made_saved_and_opened() {
    let dir = folder("made");
    let mut h = start_in(None, None);
    shot(&mut h, "01-home");
    push(&mut h, "New architecture project");
    assert!(matches!(h.state().dialog, Some(Dialog::Architecture(ArchitectureDialog::NewProject { .. }))));
    shot(&mut h, "02-new-project");
    press(&mut h, Key::Escape);
    assert!(h.state().at_home() && h.state().projects.is_empty(), "nothing is made unless it's confirmed");
    new_project(&mut h, "Acme", "Commerce", "Business");
    let m = model(&h);
    assert_eq!((m.landscape.name.as_str(), m.domains.len(), m.diagrams.len()), ("Acme", 1, 1));
    assert_eq!(h.state().shown_side(), Some(Side::Model));
    assert_eq!(h.state().tab_name(0), "Business");
    assert!(h.state().tab_is_dirty(0));
    add(&mut h, "System", "Shop", (500.0, 300.0));
    let file = dir.join("acme.excalipanel");
    let ctx = h.ctx.clone();
    assert!(h.state_mut().save_path(&ctx, &file));
    assert!(!h.state().tab_is_dirty(0));

    let mut again = start_in(None, Some(file));
    let m = model(&again);
    assert_eq!(m, model(&h), "it's all there again");
    assert!(!again.state().tab_is_dirty(0));
    assert_eq!(again.state().canvas.view(), h.state().canvas.view(), "and what was in view as well");
    press(&mut again, Key::V);
    assert!(!again.state().can_undo());
}

/// M10: a shared model on several diagrams, from nothing to after a restart. The ids and places are printed as evidence.
#[test]
fn checkout() {
    let dir = folder("checkout");
    let mut h = start_in(Some(dir.join("settings")), None);
    new_project(&mut h, "Acme", "Commerce", "Business");

    // Business has three objects and two lines
    add(&mut h, "Actor", "Shopper", (230.0, 280.0));
    shot(&mut h, "03-first-object");
    add(&mut h, "System", "Shop", (640.0, 280.0));
    add(&mut h, "System", "Bank", (640.0, 620.0));
    connect(&mut h, "Shopper", "Shop", "Buys things");
    let (from, to) = (spot(&h, "Shop", 0.5, 0.8), spot(&h, "Bank", 0.5, 0.3));
    press(&mut h, Key::Escape);
    press(&mut h, Key::A);
    drag(&mut h, from, to);
    write(&mut h, "Authorizes payment");
    shot(&mut h, "04-new-connection");
    press(&mut h, Key::Enter);
    let m = model(&h);
    let (shop, bank) = (object(&h, "Shop").id.clone(), object(&h, "Bank").id.clone());
    assert!(object(&h, "Bank").external);
    assert_eq!((m.connections.len(), diagram(&h, "Business").edges.len()), (2, 2));
    let pays = m.connections.values().find(|c| c.name == "Authorizes payment").unwrap().clone();
    assert_eq!((&pays.from, &pays.to), (&shop, &bank));
    press(&mut h, Key::Escape);
    shot(&mut h, "05-business");

    // Support uses the same ones, one dragged from the model and one found by its name
    crumb(&mut h, "Business");
    push(&mut h, "New diagram…");
    retype(&mut h, "Name", "Support");
    push(&mut h, "Create");
    assert_eq!(h.state().diagram().unwrap().name, "Support");
    assert!(diagram(&h, "Support").placements.is_empty(), "nothing gets on it by itself");
    let from = in_tree(&h, "Shop");
    drag(&mut h, from, (300.0, 260.0).into());
    double_click(&mut h, (300.0, 600.0).into());
    write(&mut h, "ban");
    shot(&mut h, "06-existing-first");
    press(&mut h, Key::Enter);
    assert_eq!(model(&h).objects.len(), m.objects.len(), "nothing new was made");
    let (from, to) = (spot(&h, "Shop", 0.5, 0.8), spot(&h, "Bank", 0.5, 0.3));
    press(&mut h, Key::Escape);
    press(&mut h, Key::A);
    drag(&mut h, from, to);
    shot(&mut h, "07-reuse-connection");
    press(&mut h, Key::Enter);
    assert_eq!(model(&h).connections.len(), 2, "the connection is the same one");
    let edge = diagram(&h, "Support").edges.values().next().unwrap().clone();
    assert_eq!(edge.connection, pays.id);
    let support = diagram(&h, "Support");
    assert!(!support.placements.values().any(|p| p.object == object(&h, "Shopper").id), "Shopper is only on Business");

    // another name on one is another name on both
    select(&mut h, "Shop");
    retype(&mut h, "Name", "Checkout");
    press(&mut h, Key::Enter);
    assert_eq!(object(&h, "Checkout").id, shop);
    shot(&mut h, "08-renamed-on-support");

    // but a place is only that of one
    let before = (placed(&h, "Business", "Checkout").unwrap(), placed(&h, "Support", "Checkout").unwrap());
    let from = spot(&h, "Checkout", 0.5, 0.9);
    drag(&mut h, from, from + vec2(330.0, 60.0));
    let after = (placed(&h, "Business", "Checkout").unwrap(), placed(&h, "Support", "Checkout").unwrap());
    assert_eq!(before.0, after.0);
    assert_eq!((after.1.x - before.1.x, after.1.y - before.1.y), (330.0, 60.0));
    println!("Checkout {shop}, Bank {bank}, connection {}", pays.id);
    println!("placement {} on Business stays at {:?}", before.0.id, [after.0.x, after.0.y]);
    println!("placement {} on Support goes from {:?} to {:?}", before.1.id, [before.1.x, before.1.y], [after.1.x, after.1.y]);

    // what a line says is also shared
    select_line(&mut h, "Authorizes payment");
    retype(&mut h, "Name", "Authorizes card payment");
    press(&mut h, Key::Enter);
    assert_eq!(model(&h).connections[&pays.id].name, "Authorizes card payment");
    shot(&mut h, "09-connection");

    // a note that's only drawn
    press(&mut h, Key::Escape);
    press(&mut h, Key::N);
    drag(&mut h, (560.0, 560.0).into(), (740.0, 690.0).into());
    write(&mut h, "Refunds go by phone");
    press(&mut h, Key::Escape);
    press(&mut h, Key::Escape);
    assert_eq!(diagram(&h, "Support").drawing.len(), 2, "the note and its text");
    shot(&mut h, "10-support");

    // Bank leaves Support, but not the model
    let was = model(&h);
    select(&mut h, "Bank");
    press(&mut h, Key::Delete);
    assert!(placed(&h, "Support", "Bank").is_none() && placed(&h, "Business", "Bank").is_some());
    assert!(diagram(&h, "Support").edges.is_empty());
    assert!(model(&h).connections.contains_key(&pays.id));
    shot(&mut h, "11-removed-from-support");
    undo(&mut h);
    assert_eq!(model(&h), was, "it's back with its line, as it was");
    println!("Bank taken off Support and back with placement {}", placed(&h, "Support", "Bank").unwrap().id);

    // it's gone for good only after being told what goes with it
    let ask = |h: &mut H| {
        select(h, "Bank");
        push(h, "More");
        push(h, "Delete from the model…");
    };
    ask(&mut h);
    let Some(Dialog::Architecture(ArchitectureDialog::Delete { gone, problem, .. })) = &h.state().dialog else { panic!("it asks") };
    assert_eq!(*problem, None);
    println!("deleting Bank would take: {gone:?}");
    assert_eq!(gone.iter().map(|g| g.1.len()).sum::<usize>(), 3, "a connection, and its place on two diagrams");
    shot(&mut h, "12-delete-preview");
    push(&mut h, "Cancel");
    assert_eq!(model(&h), was);
    ask(&mut h);
    push(&mut h, "Delete everywhere");
    let m = model(&h);
    assert!(!m.objects.contains_key(&bank) && !m.connections.contains_key(&pays.id));
    assert!(m.diagrams.values().all(|d| !d.placements.values().any(|p| p.object == bank)));
    undo(&mut h);
    assert_eq!(model(&h), was);
    key(&mut h, Key::Y, CTRL);
    assert_eq!(model(&h), m, "and can be done again");
    undo(&mut h);
    assert_eq!(model(&h), was);

    // into Checkout, which has nothing in it yet
    let count = was.diagrams.len();
    select(&mut h, "Checkout");
    let view = h.state().canvas.view();
    let p = spot(&h, "Checkout", 0.5, 0.9);
    double_click(&mut h, p);
    assert_eq!(model(&h).diagrams.len(), count, "looking makes no diagram");
    shot(&mut h, "13-into-checkout");
    push(&mut h, "Create");
    assert_eq!(h.state().diagram().unwrap().level, Level::App);
    add(&mut h, "App", "Web", (260.0, 300.0));
    add(&mut h, "App", "API", (640.0, 300.0));
    add(&mut h, "Store", "Orders DB", (640.0, 620.0));
    connect(&mut h, "Web", "API", "Places orders");
    press(&mut h, Key::Escape);
    shot(&mut h, "14-checkout-inside");
    assert_eq!(object(&h, "API").parent.as_ref(), Some(&shop));
    select(&mut h, "API");
    let p = spot(&h, "API", 0.5, 0.9);
    double_click(&mut h, p);
    push(&mut h, "Create");
    assert_eq!(h.state().diagram().unwrap().level, Level::Component);
    add(&mut h, "Component", "Validator", (500.0, 340.0));
    press(&mut h, Key::Escape);
    shot(&mut h, "15-api-inside");

    // and back the way it came, as it was left
    crumb(&mut h, "Checkout");
    assert_eq!(h.state().diagram().unwrap().name, "Checkout");
    assert_eq!(h.state().selected_object().unwrap().name, "API");
    shot(&mut h, "16-back-at-checkout");
    crumb(&mut h, "Commerce");
    assert_eq!(h.state().diagram().unwrap().name, "Support");
    assert_eq!(h.state().selected_object().unwrap().name, "Checkout");
    assert_eq!(h.state().canvas.view(), view);
    shot(&mut h, "17-back-at-support");
    push(&mut h, "Go into Checkout");
    assert_eq!(h.state().diagram().unwrap().name, "Checkout", "the mark leads there as well");
    crumb(&mut h, "Commerce");

    // it's all there after a restart
    let file = dir.join("acme.excalipanel");
    let ctx = h.ctx.clone();
    assert!(h.state_mut().save_path(&ctx, &file));
    let saved = model(&h);
    leave(&mut h);
    drop(h);
    let mut h = start_in(Some(dir.join("settings")), Some(file.clone()));
    assert_eq!(model(&h), saved);
    assert_eq!(h.state().diagram().unwrap().name, "Business");
    shot(&mut h, "18-after-restart-business");
    let p = in_tree(&h, "Support");
    click(&mut h, p);
    shot(&mut h, "19-after-restart-support");
    let (d, m) = (diagram(&h, "Support"), model(&h));
    assert_eq!(d.drawing.len(), 2);
    assert_eq!((placed(&h, "Support", "Checkout").unwrap(), object(&h, "Checkout").id.clone()), (after.1, shop));
    println!("after a restart: {} objects, {} connections, {} diagrams, all with the same ids", m.objects.len(), m.connections.len(), m.diagrams.len());

    // a drawing beside it has nothing to do with it
    let plain = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/plain");
    let from = std::fs::read_dir(plain).unwrap().flatten().map(|e| e.path()).min().unwrap();
    let drawing = dir.join("other.excalidraw");
    let expected = excalidraw_rs::model::Scene::parse(&std::fs::read_to_string(&from).unwrap()).unwrap();
    std::fs::copy(&from, &drawing).unwrap();
    let ctx = h.ctx.clone();
    h.state_mut().open_path(&ctx, &drawing);
    h.run_steps(3);
    assert!(h.state().arch.is_none() && h.state().session().is_none());
    assert!(h.state_mut().save_path(&ctx, &drawing));
    let text = std::fs::read_to_string(&drawing).unwrap();
    assert!(!text.contains("excalipanel"));
    assert_eq!(excalidraw_rs::model::Scene::parse(&text).unwrap().elements.len(), expected.elements.len());
    shot(&mut h, "20-plain-drawing");
    h.state_mut().show_tab(0);
    h.run_steps(3);
    assert_eq!(model(&h), saved);
    assert!(!h.state().tab_is_dirty(0));
}
