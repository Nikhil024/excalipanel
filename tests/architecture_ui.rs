//! Architecture projects in the real application, driven with mouse and keyboard, without a window.
//!
//! With `EXCALIPANEL_SHOTS` set to a folder, the pictures of `docs/architecture/screenshots` are made again.

use egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
use egui_kittest::{Harness, kittest::Queryable};
use excalidraw_rs::app::{App, Dialog, Next, Tool};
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
    { all }.find(|p| p.y > 800.0).unwrap_or_else(|| panic!("no {kind} to add"))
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
    add(&mut h, "Actor", "Shopper", (200.0, 280.0));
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
    add(&mut h, "App", "Web", (200.0, 300.0));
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

/// A project with Shop and Bank on Business and on Support, and "Pays" between them on both.
fn two_views(settings: Option<PathBuf>) -> H {
    let mut h = start_in(settings, None);
    h.state_mut().new_project("Acme", "Commerce", "Business");
    h.run_steps(3);
    add(&mut h, "System", "Shop", (260.0, 280.0));
    add(&mut h, "System", "Bank", (700.0, 280.0));
    connect(&mut h, "Shop", "Bank", "Pays");
    let business = diagram(&h, "Business");
    let mut support = (*business).clone();
    support.id = "support".into();
    support.name = "Support".into();
    support.order = 1.0;
    support.placements = business.placements.values().map(|p| (format!("s-{}", p.id), Placement { id: format!("s-{}", p.id), ..p.clone() })).collect();
    support.edges = business
        .edges
        .values()
        .map(|e| {
            let e = EdgeView { id: format!("s-{}", e.id), from: format!("s-{}", e.from), to: format!("s-{}", e.to), ..e.clone() };
            (e.id.clone(), e)
        })
        .collect();
    let put = Command::Put { record: Record::Diagram(Arc::new(support)) };
    assert!(h.state_mut().carry_out("Add Support", vec![put]), "{:?}", h.state().toast);
    h.run_steps(3);
    h
}

fn show(h: &mut H, name: &str) {
    let id = diagram(h, name).id.clone();
    h.state_mut().show_diagram(&id);
    h.run_steps(3);
}

/// The name of the front's object as it's painted.
fn painted_name(h: &H, name: &str) -> bool {
    h.state().ed.elements().iter().any(|e| e.source_text() == name)
}

/// F06: unsaved work is there again after the app was killed, and a file that's newer than the app is left as it is.
#[test]
fn a_crash_loses_no_project() {
    let dir = folder("crash");
    let settings = dir.join("settings");
    let file = dir.join("acme.excalipanel");
    let mut h = two_views(Some(settings.clone()));
    let ctx = h.ctx.clone();
    assert!(h.state_mut().save_path(&ctx, &file));
    let before = std::fs::read_to_string(&file).unwrap();
    select(&mut h, "Shop");
    retype(&mut h, "Name", "Checkout");
    press(&mut h, Key::Enter);
    h.run_steps(300);
    let unsaved = model(&h);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), before, "only saving changes the file");
    // it's gone without a goodbye
    drop(h);
    let mut h = start_in(Some(settings.clone()), None);
    assert_eq!(model(&h).objects, unsaved.objects);
    assert_eq!(model(&h).connections, unsaved.connections);
    assert!(h.state().tab_is_dirty(0) && h.state().file().is_none(), "it's a copy that has to be saved");
    shot(&mut h, "21-recovered");
    leave(&mut h);
    let left = std::fs::read_dir(settings.join("recovery")).unwrap().flatten();
    assert_eq!(left.filter(|f| f.path().extension().is_some_and(|e| e != "lock")).count(), 0);
    drop(h);

    // from a newer version
    let newer = before.replacen("\"schema\": 1", "\"schema\": 99", 1);
    assert!(newer != before);
    std::fs::write(&file, &newer).unwrap();
    let mut h = start_in(None, Some(file.clone()));
    assert!(h.state().session().is_none());
    assert!(h.state().toast.as_ref().is_some_and(|t| t.0.contains("newer")), "{:?}", h.state().toast);
    shot(&mut h, "22-newer-file");
    assert_eq!(std::fs::read_to_string(&file).unwrap(), newer);
}

/// F06: what this version doesn't know is still in the file after it was changed and saved.
#[test]
fn unknown_parts_of_a_file_are_kept() {
    let dir = folder("unknown");
    let file = dir.join("acme.excalipanel");
    let mut h = two_views(None);
    let ctx = h.ctx.clone();
    assert!(h.state_mut().save_path(&ctx, &file));
    let mut v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    v["fromTheFuture"] = serde_json::json!({ "a": [1, 2] });
    std::fs::write(&file, v.to_string()).unwrap();
    let mut h = start_in(None, Some(file.clone()));
    select(&mut h, "Shop");
    retype(&mut h, "Caption", "Sells things");
    press(&mut h, Key::Escape);
    let p = spot(&h, "Bank", 0.5, 0.9);
    click(&mut h, p);
    key(&mut h, Key::S, CTRL);
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(v["fromTheFuture"], serde_json::json!({ "a": [1, 2] }));
}

/// F07 and F09: tabs share one project, its undo, and whether it's saved.
#[test]
fn tabs_share_a_project() {
    let dir = folder("tabs");
    let mut h = two_views(None);
    let support = diagram(&h, "Support").id.clone();
    h.state_mut().show_diagram_in_tab(&support);
    h.run_steps(3);
    assert_eq!((h.state().tab_count(), h.state().projects.len()), (2, 1));
    // renamed in one, moved in the other
    select(&mut h, "Shop");
    retype(&mut h, "Name", "Checkout");
    press(&mut h, Key::Enter);
    h.state_mut().show_tab(0);
    h.run_steps(3);
    assert!(painted_name(&h, "Checkout"), "the other tab shows it as well");
    let was = placed(&h, "Business", "Bank").unwrap();
    let from = spot(&h, "Bank", 0.5, 0.9);
    drag(&mut h, from, from + vec2(0.0, 150.0));
    let moved = placed(&h, "Business", "Bank").unwrap();
    assert_eq!((moved.x, moved.y), (was.x, was.y + 150.0));
    // from the tab where it was only moved, all of it can be taken back
    undo(&mut h);
    assert_eq!(placed(&h, "Business", "Bank").unwrap(), was, "a drag is one step");
    assert!(painted_name(&h, "Checkout"));
    undo(&mut h);
    assert!(painted_name(&h, "Shop") && object(&h, "Shop").name == "Shop");
    assert!(h.state().toast.as_ref().unwrap().0.contains("Support"), "it says where that was");
    shot(&mut h, "23-undone-elsewhere");
    key(&mut h, Key::Y, CTRL);
    key(&mut h, Key::Y, CTRL);
    assert!(painted_name(&h, "Checkout"));
    assert_eq!(placed(&h, "Business", "Bank").unwrap(), moved);
    // something else in between, and there's nothing to do again
    undo(&mut h);
    select(&mut h, "Checkout");
    retype(&mut h, "Caption", "Sells things");
    press(&mut h, Key::Escape);
    let p = spot(&h, "Bank", 0.5, 0.9);
    click(&mut h, p);
    h.state_mut().show_tab(1);
    h.run_steps(3);
    assert!(!h.state().can_redo());

    // a drawing beside them has its own
    let plain = |h: &H| h.state().ed.elements().len();
    h.state_mut().new_tab();
    h.run_steps(3);
    assert_eq!((plain(&h), h.state().can_undo()), (0, false));
    assert!(h.state().session().is_none());
    press(&mut h, Key::R);
    drag(&mut h, (400.0, 300.0).into(), (600.0, 400.0).into());
    assert_eq!(plain(&h), 1);
    let m = h.state().projects[0].session.model().clone();
    undo(&mut h);
    assert_eq!(plain(&h), 0);
    assert_eq!(*h.state().projects[0].session.model(), m);

    // closing one of two loses nothing, so it doesn't ask
    let ctx = h.ctx.clone();
    h.state_mut().close_tab(&ctx, 2);
    h.run_steps(2);
    h.state_mut().close_tab(&ctx, 1);
    h.run_steps(2);
    assert!(h.state().dialog.is_none());
    assert_eq!((h.state().tab_count(), h.state().projects.len()), (1, 1));
    assert!(h.state().tab_is_dirty(0));
    assert_eq!(object(&h, "Checkout").caption, "Sells things");
    // but the last one does
    h.state_mut().close_tab(&ctx, 0);
    h.run_steps(2);
    assert!(matches!(h.state().dialog, Some(Dialog::Unsaved(Next::Close))));
    shot(&mut h, "24-unsaved-project");
    push(&mut h, "Cancel");
    // and quitting asks once, not for every tab
    h.state_mut().show_diagram_in_tab(&support);
    h.state_mut().leave(&ctx, Next::Quit);
    h.run_steps(2);
    assert!(matches!(h.state().dialog, Some(Dialog::Unsaved(Next::Quit))));
    push(&mut h, "Don't save");
    assert!(h.state().dialog.is_none());

    let file = dir.join("acme.excalipanel");
    assert!(h.state_mut().save_path(&ctx, &file));
    assert!(!h.state().tab_is_dirty(0) && !h.state().tab_is_dirty(1), "saving is for all of them");
    // the same file isn't opened twice
    h.state_mut().open_path(&ctx, &file);
    h.run_steps(2);
    assert_eq!((h.state().tab_count(), h.state().projects.len()), (2, 1));
}

/// M02: what diagrams there can be, and where.
#[test]
fn diagrams_belong_to_what_has_something_inside() {
    let mut h = start_in(None, None);
    h.state_mut().new_project("Acme", "Commerce", "Business");
    h.run_steps(3);
    add(&mut h, "Actor", "Shopper", (260.0, 280.0));
    // an actor has nothing inside, so a double click edits its name instead
    let p = spot(&h, "Shopper", 0.5, 0.9);
    double_click(&mut h, p);
    assert!(h.state().dialog.is_none());
    assert_eq!(h.state().diagram().unwrap().name, "Business");
    press(&mut h, Key::Escape);
    let actor = object(&h, "Shopper");
    h.state_mut().go_into(&actor.id);
    assert!(h.state().dialog.is_none());
    let inside = Diagram { id: "x".into(), name: "X".into(), level: Level::App, scope: actor.id.clone(), ..Default::default() };
    assert!(!h.state_mut().carry_out("Add X", vec![Command::Put { record: Record::Diagram(Arc::new(inside)) }]));
    assert_eq!(model(&h).diagrams.len(), 1);
    // a second one of the domain, which needs a name
    crumb(&mut h, "Business");
    push(&mut h, "New diagram…");
    retype(&mut h, "Name", "  ");
    push(&mut h, "Create");
    assert!(matches!(&h.state().dialog, Some(Dialog::Architecture(ArchitectureDialog::NewDiagram { problem: Some(_), .. }))));
    shot(&mut h, "25-no-diagram-name");
    retype(&mut h, "Name", "Support");
    press(&mut h, Key::Enter);
    assert_eq!(h.state().diagram().unwrap().name, "Support");
    // the landscape and its diagrams are renamed in the panel
    push(&mut h, "Rename landscape");
    key(&mut h, Key::A, CTRL);
    write(&mut h, "Acme Inc");
    press(&mut h, Key::Enter);
    assert_eq!(model(&h).landscape.name, "Acme Inc");
    push(&mut h, "New domain");
    write(&mut h, "Billing");
    press(&mut h, Key::Enter);
    assert_eq!(model(&h).domains.len(), 2);
    let billing = in_tree(&h, "Billing");
    assert!(billing.y > in_tree(&h, "Commerce").y);
    shot(&mut h, "26-two-domains");
}

/// M03: nothing is made before it's wanted, and what's there already comes first.
#[test]
fn objects_are_found_before_they_are_made() {
    let mut h = two_views(None);
    let was = model(&h);
    double_click(&mut h, (400.0, 620.0).into());
    assert!(h.state().architecture.chooser.is_some());
    write(&mut h, "Shippi");
    press(&mut h, Key::Escape);
    assert!(h.state().architecture.chooser.is_none());
    assert_eq!(model(&h), was, "nothing is left of what was given up");
    assert_eq!(h.state().ed.elements().len(), h.state().ed.elements().iter().filter(|e| e.custom("excalipanel").is_some()).count());
    // what's on the diagram is shown rather than added once more
    double_click(&mut h, (400.0, 620.0).into());
    write(&mut h, "bank");
    press(&mut h, Key::Enter);
    assert_eq!(model(&h), was);
    assert_eq!(h.state().selected_object().unwrap().name, "Bank");
    // a name that's taken is said so, right there
    double_click(&mut h, (400.0, 620.0).into());
    write(&mut h, "Bank");
    push(&mut h, "Create system “Bank”");
    assert!(h.state().architecture.chooser.is_some());
    assert_eq!(model(&h), was);
    shot(&mut h, "27-taken-name");
    press(&mut h, Key::Escape);
    // a key asks for one, which goes where there's room
    key(&mut h, Key::A, Modifiers::SHIFT);
    push(&mut h, "Actor");
    write(&mut h, "Clerk");
    press(&mut h, Key::Enter);
    let (d, clerk) = (diagram(&h, "Business"), placed(&h, "Business", "Clerk").unwrap());
    let apart = |a: &Placement, b: &Placement| a.x + a.width <= b.x || b.x + b.width <= a.x || a.y + a.height <= b.y || b.y + b.height <= a.y;
    assert!(d.placements.values().filter(|p| p.id != clerk.id).all(|p| apart(p, &clerk)));
}

/// M04: what's changed at the side is changed on every diagram, and what can't be isn't kept.
#[test]
fn the_side_changes_the_object_everywhere() {
    let mut h = two_views(None);
    select(&mut h, "Shop");
    retype(&mut h, "Name", "Bank");
    let p = spot(&h, "Bank", 0.5, 0.9);
    click(&mut h, p);
    assert!(object(&h, "Shop").name == "Shop", "it's taken");
    assert!(h.state().toast.is_some());
    select(&mut h, "Shop");
    assert!(h.query_all_by_label("Shop").count() > 0);
    shot(&mut h, "28-invalid-name");
    retype(&mut h, "Name", "");
    press(&mut h, Key::Enter);
    assert_eq!(object(&h, "Shop").name, "Shop");
    retype(&mut h, "Caption", "Sells things");
    push(&mut h, "External");
    assert!(object(&h, "Shop").external);
    assert_eq!(object(&h, "Shop").caption, "Sells things", "leaving the field keeps it");
    let combo = |h: &mut H, label: &str, value: &str| {
        let r = h.get_by_role_and_label(egui::accesskit::Role::ComboBox, label).rect();
        click(h, r.center());
        push(h, value);
    };
    combo(&mut h, "Status", "Deprecated");
    assert_eq!(object(&h, "Shop").status, Status::Deprecated);
    shot(&mut h, "29-deprecated");
    show(&mut h, "Support");
    assert!(painted_name(&h, "Shop"));
    assert!(h.state().ed.elements().iter().any(|e| e.source_text().contains("Sells things")));
    shot(&mut h, "30-same-on-support");
    for _ in 0..3 {
        undo(&mut h);
    }
    let shop = object(&h, "Shop");
    assert_eq!((shop.status, shop.external, shop.caption.as_str()), (Status::Live, false, ""));
    // on the canvas itself
    h.state_mut().canvas.set_view(([0.0, 0.0], 1.0));
    select(&mut h, "Shop");
    press(&mut h, Key::Enter);
    key(&mut h, Key::A, CTRL);
    write(&mut h, "Store");
    press(&mut h, Key::Escape);
    assert_eq!(object(&h, "Store").kind, ObjectKind::System);
    show(&mut h, "Business");
    assert!(painted_name(&h, "Store"));
}

/// M05: place, size and what's drawn is of one diagram, with the same tools as in drawings.
#[test]
fn places_and_sizes_are_of_one_diagram() {
    let mut h = two_views(None);
    let other = diagram(&h, "Support");
    let shop = placed(&h, "Business", "Shop").unwrap();
    select(&mut h, "Shop");
    let corner = h.state().canvas.to_screen([shop.x + shop.width, shop.y + shop.height]) + vec2(6.0, 6.0);
    drag(&mut h, corner, corner + vec2(60.0, 80.0));
    let big = placed(&h, "Business", "Shop").unwrap();
    assert!(big.width > shop.width + 40.0 && big.height > shop.height + 60.0, "{big:?}");
    shot(&mut h, "31-resized");
    push(&mut h, "More");
    push(&mut h, "Reset size");
    let back = placed(&h, "Business", "Shop").unwrap();
    assert_eq!((back.width, back.height), (shop.width, shop.height));
    // several at once
    key(&mut h, Key::A, CTRL);
    let from = spot(&h, "Bank", 0.5, 0.9);
    let was = (placed(&h, "Business", "Shop").unwrap(), placed(&h, "Business", "Bank").unwrap());
    drag(&mut h, from, from + vec2(40.0, 60.0));
    let now = (placed(&h, "Business", "Shop").unwrap(), placed(&h, "Business", "Bank").unwrap());
    let by = |a: &Placement, b: &Placement| (b.x - a.x, b.y - a.y);
    assert_eq!(by(&was.0, &now.0), by(&was.1, &now.1));
    assert!(by(&was.0, &now.0).1 > 30.0);
    // their tops in one line
    let p = spot(&h, "Bank", 0.5, 0.9);
    click(&mut h, (400.0, 700.0).into());
    drag(&mut h, p, p + vec2(0.0, 90.0));
    key(&mut h, Key::A, CTRL);
    key(&mut h, Key::ArrowUp, Modifiers::COMMAND | Modifiers::SHIFT);
    let now = (placed(&h, "Business", "Shop").unwrap(), placed(&h, "Business", "Bank").unwrap());
    assert_eq!(now.0.y, now.1.y);
    // and all of it in view
    key(&mut h, Key::Num2, Modifiers::SHIFT);
    let corner = h.state().canvas.to_screen([now.1.x + now.1.width, now.1.y + now.1.height]);
    assert!(h.state().canvas.rect.contains(corner));
    assert_eq!(diagram(&h, "Support"), other, "Support has nothing of all this");
}

/// M06: lines stand for connections of the model, which can be shown again, made anew, or end in something new.
#[test]
fn lines_are_connections_of_the_model() {
    let mut h = two_views(None);
    let was = model(&h);
    // given up
    let line = |h: &mut H, a: Pos2, b: Pos2| {
        press(h, Key::Escape);
        press(h, Key::A);
        drag(h, a, b);
        assert!(h.state().architecture.chooser.is_some(), "it asks");
    };
    let (a, b) = (spot(&h, "Shop", 0.5, 0.8), spot(&h, "Bank", 0.5, 0.8));
    line(&mut h, a, b);
    press(&mut h, Key::Escape);
    assert_eq!(model(&h), was);
    assert!(h.state().ed.elements().iter().all(|e| e.custom("excalipanel").is_some()), "the line is gone too");
    // the one that's there is pointed out
    line(&mut h, a, b);
    press(&mut h, Key::Enter);
    assert_eq!(model(&h), was);
    assert_eq!(h.state().ed.selected.len(), 1);
    // several between the same two
    line(&mut h, a, b);
    write(&mut h, "Refunds");
    press(&mut h, Key::Enter);
    line(&mut h, b, a);
    write(&mut h, "Reports");
    press(&mut h, Key::Enter);
    let m = model(&h);
    assert_eq!((m.connections.len(), diagram(&h, "Business").edges.len(), diagram(&h, "Support").edges.len()), (3, 3, 1));
    let k = m.connections.values().find(|c| c.name == "Reports").unwrap();
    assert_eq!((&k.from, &k.to), (&object(&h, "Bank").id, &object(&h, "Shop").id));
    press(&mut h, Key::Escape);
    shot(&mut h, "32-parallel-connections");
    // to nothing, where something new is made
    line(&mut h, a, (300.0, 640.0).into());
    write(&mut h, "Warehouse");
    shot(&mut h, "33-connect-to-new");
    press(&mut h, Key::Enter);
    assert_eq!(model(&h).objects.len(), m.objects.len(), "it's only there once the connection is");
    write(&mut h, "Ships");
    press(&mut h, Key::Enter);
    let m = model(&h);
    let k = m.connections.values().find(|c| c.name == "Ships").unwrap();
    assert_eq!(k.to, object(&h, "Warehouse").id);
    shot(&mut h, "34-connected-to-new");
    undo(&mut h);
    assert!(!model(&h).connections.values().any(|c| c.name == "Ships"));
    assert!(!model(&h).objects.values().any(|o| o.name == "Warehouse"), "both at once");
}

/// M07: which way it goes is of the connection, how it looks is of the diagram.
#[test]
fn routes_are_of_one_diagram() {
    let dir = folder("routes");
    let mut h = two_views(None);
    let other = diagram(&h, "Support");
    let edge = |h: &H| diagram(h, "Business").edges.values().next().unwrap().clone();
    let p = spot(&h, "Bank", 0.5, 0.9);
    drag(&mut h, p, p + vec2(0.0, 300.0));
    for (label, route) in [("Orthogonal", Route::Orthogonal), ("Straight", Route::Straight), ("Curved", Route::Curved), ("Orthogonal", Route::Orthogonal)] {
        select_line(&mut h, "Pays");
        if edge(&h).route != route {
            push(&mut h, label);
        }
        assert_eq!(edge(&h).route, route);
    }
    let slider = h.get_by_role_and_label(egui::accesskit::Role::Slider, "Place of the name").rect();
    drag(&mut h, slider.center(), slider.right_center() - vec2(slider.width() * 0.25, 0.0));
    let at = edge(&h).label_at;
    assert!(at > 0.6 && at < 0.95, "{at}");
    assert_eq!(diagram(&h, "Support"), other);
    shot(&mut h, "35-orthogonal");
    // for all
    push(&mut h, "Both ways");
    let k = |h: &H| model(h).connections.values().next().unwrap().clone();
    assert_eq!(k(&h).direction, Direction::Both);
    push(&mut h, "One way");
    let was = k(&h);
    push(&mut h, "Turn around");
    assert_eq!((&k(&h).from, &k(&h).to), (&was.to, &was.from));
    let s = diagram(&h, "Support").edges.values().next().unwrap().clone();
    assert_eq!((s.from, s.to), (other.edges.values().next().unwrap().to.clone(), other.edges.values().next().unwrap().from.clone()));
    shot(&mut h, "36-turned-around");
    let file = dir.join("acme.excalipanel");
    let ctx = h.ctx.clone();
    assert!(h.state_mut().save_path(&ctx, &file));
    let again = start_in(None, Some(file));
    assert_eq!(edge(&again), edge(&h));
    let points = |h: &H| h.state().ed.elements().iter().filter(|e| e.is_linear()).map(|e| e.points.clone()).collect::<Vec<_>>();
    assert_eq!(points(&again), points(&h), "the line goes the same way");
}

/// M08: something that's needed by what isn't known can't be deleted for good, but can be taken off.
#[test]
fn what_is_needed_cant_be_deleted() {
    let dir = folder("needed");
    let file = dir.join("acme.excalipanel");
    let mut h = two_views(None);
    let ctx = h.ctx.clone();
    assert!(h.state_mut().save_path(&ctx, &file));
    let bank = object(&h, "Bank").id.clone();
    let mut v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    v["model"]["contracts"] = serde_json::json!([{ "with": bank }]);
    std::fs::write(&file, v.to_string()).unwrap();
    let mut h = start_in(None, Some(file));
    select(&mut h, "Bank");
    push(&mut h, "More");
    push(&mut h, "Delete from the model…");
    assert!(matches!(&h.state().dialog, Some(Dialog::Architecture(ArchitectureDialog::Delete { problem: Some(_), .. }))));
    shot(&mut h, "37-cant-delete");
    assert!(h.query_by_label("Delete everywhere").is_none());
    push(&mut h, "Cancel");
    select(&mut h, "Bank");
    press(&mut h, Key::Backspace);
    assert!(placed(&h, "Business", "Bank").is_none() && placed(&h, "Support", "Bank").is_some());
}

/// What's drawn, pasted and grouped on a diagram leaves the model whole.
#[test]
fn drawing_tools_leave_the_model_whole() {
    let mut h = two_views(None);
    let was = model(&h);
    select(&mut h, "Shop");
    key(&mut h, Key::D, CTRL);
    assert_eq!(model(&h).objects, was.objects, "an object is on a diagram once");
    assert_eq!(diagram(&h, "Business").placements.len(), 2);
    key(&mut h, Key::ArrowDown, CTRL);
    h.run_steps(3);
    assert!(!h.state().canvas.busy());
    press(&mut h, Key::Escape);
    assert!(model(&h).problems().is_empty());
    assert_eq!(model(&h).objects, was.objects);
    key(&mut h, Key::A, CTRL);
    key(&mut h, Key::G, CTRL);
    assert!(placed(&h, "Business", "Shop").unwrap().extra.contains_key("groupIds"));
    // all of it, copied to a drawing, is only a drawing
    let text = h.state().ed.selection_scene().to_clipboard();
    h.state_mut().new_tab();
    h.run_steps(3);
    h.event(Event::Paste(text));
    h.run_steps(3);
    assert!(!h.state().ed.elements().is_empty());
    assert!(h.state().ed.elements().iter().all(|e| e.custom("excalipanel").is_none() && !e.locked));
    shot(&mut h, "38-pasted-in-a-drawing");
}

/// Elements that aren't from the model.
fn drawn(h: &H, on: &str) -> usize {
    let d = diagram(h, on);
    d.under.len() + d.drawing.len()
}

fn paste(h: &mut H, text: String) {
    h.event(Event::Paste(text));
    h.run_steps(3);
}

/// An object that's pasted on another diagram is placed there whole, and nothing of it is left loose.
#[test]
fn objects_are_pasted_whole() {
    let mut h = two_views(None);
    double_click(&mut h, (400.0, 620.0).into());
    write(&mut h, "Warehouse");
    press(&mut h, Key::Enter);
    select(&mut h, "Warehouse");
    let text = h.state().ed.selection_scene().to_clipboard();
    show(&mut h, "Support");
    paste(&mut h, text.clone());
    assert!(placed(&h, "Support", "Warehouse").is_some());
    assert_eq!(drawn(&h, "Support"), 0);
    // it's there already
    paste(&mut h, text.clone());
    assert_eq!(diagram(&h, "Support").placements.values().filter(|p| p.object == object(&h, "Warehouse").id).count(), 1);
    assert_eq!(drawn(&h, "Support"), 0);
    key(&mut h, Key::D, CTRL);
    assert_eq!(drawn(&h, "Support"), 0);
    // in another project it's only drawn, and stays together
    h.state_mut().new_project("Other", "Main", "Context");
    h.run_steps(3);
    paste(&mut h, text);
    assert_eq!(model(&h).objects.len(), 1, "only the domain");
    let d = diagram(&h, "Context");
    assert!(d.drawing.len() > 3);
    let group = d.drawing[0].group_ids.clone();
    assert!(!group.is_empty() && d.drawing.iter().all(|e| e.group_ids == group && !e.locked));
}

/// Pictures and library items of a diagram are only drawings in a drawing.
#[test]
fn marks_of_a_diagram_stay_out_of_drawings() {
    let dir = folder("marks");
    let mut h = two_views(Some(dir.join("settings")));
    let scene = h.state().ed.scene.clone();
    let file = dir.join("copy.excalidraw");
    std::fs::write(&file, scene.to_file()).unwrap();
    let ctx = h.ctx.clone();
    select(&mut h, "Shop");
    h.state_mut().add_to_library(&ctx);
    h.run_steps(10);
    let item = h.state_mut().library.items()[0].id.clone();
    let loose = |h: &H| h.state().ed.elements().iter().all(|e| e.custom("excalipanel").is_none() && !e.locked);
    h.state_mut().open_path(&ctx, &file);
    h.run_steps(3);
    assert!(h.state().arch.is_none() && loose(&h) && !h.state().tab_is_dirty(1));
    h.state_mut().new_tab();
    h.state_mut().insert_items(&[item], [0.0, 0.0]);
    h.run_steps(3);
    assert!(h.state().ed.elements().len() > 3 && loose(&h));
}

/// Where no diagram is open there's nothing to draw on, and that's said.
#[test]
fn nothing_is_drawn_without_a_diagram() {
    let mut h = two_views(None);
    let support = diagram(&h, "Support").id.clone();
    let business = diagram(&h, "Business").id.clone();
    for id in [business, support] {
        assert!(h.state_mut().carry_out("Delete", vec![Command::Delete { kind: Kind::Diagram, id }]));
        h.run_steps(3);
    }
    shot(&mut h, "40-no-diagram");
    h.state_mut().toast = None;
    press(&mut h, Key::R);
    assert!(h.state().tool == Tool::Select && h.state().toast.is_some());
    h.state_mut().toast = None;
    paste(&mut h, "Some text".into());
    assert!(h.state().ed.elements().is_empty() && h.state().toast.is_some());
    let ctx = h.ctx.clone();
    let e = h.state_mut().do_for(&ctx, "add_elements", &serde_json::json!({ "elements": [{ "type": "rectangle", "x": 0, "y": 0 }] }), "Claude");
    assert!(e.unwrap_err().contains("No diagram"));
    undo(&mut h);
    undo(&mut h);
    assert_eq!(model(&h).diagrams.len(), 2);
}

/// What a diagram can't keep is said, not just undone.
#[test]
fn what_cant_be_kept_is_said() {
    let mut h = two_views(None);
    let was = model(&h);
    let shop = placed(&h, "Business", "Shop").unwrap().id;
    let line = diagram(&h, "Business").edges.values().next().unwrap().id.clone();
    let mut try_it = |id: &str, f: &dyn Fn(&mut excalidraw_rs::model::Element)| {
        h.state_mut().toast = None;
        h.state_mut().ed.edit(id, f);
        h.run_steps(3);
        assert!(h.state().toast.is_some(), "it says so");
        assert_eq!(model(&h), was);
    };
    try_it(&shop, &|e| e.link = Some("https://example.com".into()));
    try_it(&shop, &|e| e.angle = 1.0);
    try_it(&line, &|e| e.end_arrowhead = Some("triangle".into()));
    try_it(&line, &|e| e.locked = true);
    // but grouping all of it keeps what matters
    h.state_mut().toast = None;
    key(&mut h, Key::A, CTRL);
    key(&mut h, Key::G, CTRL);
    assert!(h.state().toast.is_none());
}

/// A name that's being typed in the tree is there when it's saved or closed.
#[test]
fn names_in_the_tree_arent_lost() {
    let dir = folder("naming");
    let mut h = two_views(None);
    let ctx = h.ctx.clone();
    assert!(h.state_mut().save_path(&ctx, &dir.join("acme.excalipanel")));
    push(&mut h, "Rename landscape");
    key(&mut h, Key::A, CTRL);
    write(&mut h, "Acme Inc");
    h.state_mut().close_tab(&ctx, 0);
    h.run_steps(2);
    assert_eq!(model(&h).landscape.name, "Acme Inc");
    assert!(matches!(h.state().dialog, Some(Dialog::Unsaved(Next::Close))));
}

/// One step back is behind the object below, not only behind a part of it.
#[test]
fn objects_go_back_one_at_a_time() {
    let mut h = two_views(None);
    let from = spot(&h, "Bank", 0.8, 0.9);
    drag(&mut h, from, from - vec2(330.0, -40.0));
    let z = |h: &H| (placed(h, "Business", "Shop").unwrap().z, placed(h, "Business", "Bank").unwrap().z);
    assert!(z(&h).0 < z(&h).1);
    h.state_mut().ed.reorder(excalidraw_rs::editor::Order::Backward);
    h.run_steps(3);
    if z(&h).0 < z(&h).1 {
        // the line may be between them
        h.state_mut().ed.reorder(excalidraw_rs::editor::Order::Backward);
        h.run_steps(3);
    }
    assert!(z(&h).0 > z(&h).1, "{:?}", z(&h));
}

/// AI apps can draw on a diagram and change names, but not make up connections, nor write a project as a drawing.
#[test]
fn ai_apps_leave_the_project_whole() {
    let dir = folder("ai");
    let mut h = two_views(None);
    let ctx = h.ctx.clone();
    let ask = |h: &mut H, tool: &str, v: serde_json::Value| h.state_mut().do_for(&ctx, tool, &v, "Claude");
    let file = dir.join("a.excalidraw");
    std::fs::write(&file, "{}").unwrap();
    assert!(ask(&mut h, "save_drawing", serde_json::json!({ "path": file, "overwrite": true })).is_err());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "{}");
    assert!(h.state().file().is_none());
    let file = dir.join("a.excalipanel");
    ask(&mut h, "save_drawing", serde_json::json!({ "path": file })).unwrap();
    assert!(excalidraw_rs::architecture_ui::is_project(&std::fs::read_to_string(&file).unwrap()));

    let was = model(&h);
    let (shop, bank) = (placed(&h, "Business", "Shop").unwrap().id, placed(&h, "Business", "Bank").unwrap().id);
    let arrow = serde_json::json!({ "elements": [{ "type": "arrow", "from": shop, "to": bank }] });
    assert!(ask(&mut h, "add_elements", arrow).unwrap_err().contains("connections"));
    assert_eq!(model(&h), was);
    let note = serde_json::json!({ "elements": [{ "type": "rectangle", "x": 100, "y": 500, "width": 100, "height": 60 }] });
    ask(&mut h, "add_elements", note.clone()).unwrap();
    assert_eq!(drawn(&h, "Business"), 1);
    ask(&mut h, "undo", serde_json::json!({})).unwrap();
    assert_eq!(drawn(&h, "Business"), 0);
    // it doesn't take back what the user did since, even if that's not on this diagram
    ask(&mut h, "add_elements", note).unwrap();
    let domain = model(&h).domains.values().next().unwrap().id.clone();
    h.state_mut().rename_record(Kind::Domain, &domain, "Trade");
    assert!(ask(&mut h, "undo", serde_json::json!({})).is_err());
    assert_eq!(model(&h).domains[&domain].name, "Trade");
}
