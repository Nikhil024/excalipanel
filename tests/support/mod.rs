//! Works the real application with mouse and keyboard, without a window. For the tests of architecture projects.
//!
//! With `EXCALIPANEL_SHOTS` set to a folder, the pictures of `docs/architecture/screenshots` are made again.

#![allow(dead_code, unused_imports)]

pub use egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
pub use egui_kittest::{Harness, kittest::Queryable};
pub use excalidraw_rs::app::{App, Dialog, Next, Tool};
pub use excalidraw_rs::architecture::*;
pub use excalidraw_rs::architecture_ui::{ArchitectureDialog, KnowledgeDialog, Page, layout, lines};
pub use excalidraw_rs::side::Side;
pub use std::path::{Path, PathBuf};
pub use std::sync::Arc;

pub type H = Harness<'static, App>;
pub const NONE: Modifiers = Modifiers::NONE;
pub const CTRL: Modifiers = Modifiers::COMMAND;

pub fn start_in(dir: Option<PathBuf>, open: Option<PathBuf>) -> H {
    let mut h = Harness::builder().with_size(vec2(1440.0, 860.0)).with_max_steps(30).with_step_dt(1.0 / 60.0).wgpu().build_eframe(|cc| {
        let mut app = App::new(&cc.egui_ctx, dir, open);
        app.file_dialogs = false;
        app.own_title_bar = true;
        app
    });
    h.run_steps(3);
    h
}

pub fn leave(h: &mut H) {
    #[cfg(windows)]
    eframe::App::on_exit(h.state_mut());
    #[cfg(not(windows))]
    eframe::App::on_exit(h.state_mut(), None);
}

/// A folder of the test's own.
pub fn folder(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("architecture-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

pub fn button(h: &mut H, pos: Pos2, pressed: bool, modifiers: Modifiers) {
    h.event(Event::ModifiersChanged(modifiers));
    h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers });
    h.step();
    h.event(Event::ModifiersChanged(NONE));
}

pub fn click(h: &mut H, p: Pos2) {
    h.event(Event::PointerMoved(p));
    h.step();
    button(h, p, true, NONE);
    button(h, p, false, NONE);
    h.run_steps(2);
}

/// Lets double-click detection forget about earlier clicks.
pub fn pause(h: &mut H) {
    h.run_steps(35);
}

pub fn double_click(h: &mut H, p: Pos2) {
    pause(h);
    click(h, p);
    click(h, p);
    h.run_steps(3);
}

pub fn drag(h: &mut H, a: Pos2, b: Pos2) {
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

pub fn key(h: &mut H, k: Key, m: Modifiers) {
    h.key_press_modifiers(m, k);
    h.run_steps(3);
}

pub fn press(h: &mut H, k: Key) {
    key(h, k, NONE);
}

pub fn write(h: &mut H, s: &str) {
    h.event(Event::Text(s.into()));
    h.run_steps(3);
}

/// Clicks a button, or something like it, by its label.
pub fn push(h: &mut H, label: &str) {
    let r = h.get_all_by_label(label).last().unwrap_or_else(|| panic!("no {label}")).rect();
    click(h, r.center());
}

/// Types something else in a field.
pub fn retype(h: &mut H, label: &str, s: &str) {
    let r = h.get_by_role_and_label(egui::accesskit::Role::TextInput, label).rect();
    click(h, r.center());
    key(h, Key::A, CTRL);
    if s.is_empty() { press(h, Key::Delete) } else { write(h, s) }
}

pub fn shot(h: &mut H, name: &str) {
    let Some(dir) = std::env::var_os("EXCALIPANEL_SHOTS") else { return };
    h.run_steps(3);
    static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let img = {
        let _lock = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        h.render().expect("renders")
    };
    img.save(Path::new(&dir).join(format!("{name}.png"))).unwrap();
}

pub fn model(h: &H) -> Model {
    h.state().session().expect("a project is in front").model().clone()
}

pub fn object(h: &H, name: &str) -> Arc<Object> {
    model(h).objects.values().find(|o| o.name == name).unwrap_or_else(|| panic!("no object {name}")).clone()
}

pub fn diagram(h: &H, name: &str) -> Arc<Diagram> {
    model(h).diagrams.values().find(|d| d.name == name).unwrap_or_else(|| panic!("no diagram {name}")).clone()
}

/// Where an object is on a diagram.
pub fn placed(h: &H, on: &str, name: &str) -> Option<Placement> {
    let o = object(h, name);
    diagram(h, on).placements.values().find(|p| p.object == o.id).cloned()
}

/// Where an object of the diagram in front is on the screen, as a part of its size.
pub fn spot(h: &H, name: &str, x: f64, y: f64) -> Pos2 {
    let front = h.state().diagram().expect("a diagram is in front");
    let p = placed(h, &front.name, name).unwrap_or_else(|| panic!("{name} isn't here"));
    h.state().canvas.to_screen([p.x + p.width * x, p.y + p.height * y])
}

/// Makes a new project as the user does.
pub fn new_project(h: &mut H, landscape: &str, domain: &str, diagram: &str) {
    push(h, "New architecture project");
    retype(h, "Landscape", landscape);
    retype(h, "First domain", domain);
    retype(h, "First context diagram", diagram);
    push(h, "Create");
    h.run_steps(3);
    assert!(h.state().dialog.is_none());
}

/// Drags an object from the bar at the bottom to a place on the screen, and names it.
pub fn add(h: &mut H, kind: &str, name: &str, to: (f32, f32)) {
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

pub fn in_palette(h: &H, kind: &str) -> Pos2 {
    let all = h.get_all_by_label(kind).map(|n| n.rect().center());
    { all }.find(|p| p.y > 800.0).unwrap_or_else(|| panic!("no {kind} to add"))
}

/// Clicks the one with this label that's in the way at the top.
pub fn crumb(h: &mut H, label: &str) {
    let all: Vec<Pos2> = h.get_all_by_label(label).map(|n| n.rect().center()).collect();
    let p = all.into_iter().find(|p| p.y > 70.0 && p.y < 120.0 && p.x < 800.0).unwrap_or_else(|| panic!("no {label} at the top"));
    click(h, p);
}

/// The line of the tree at the side with this name.
pub fn in_tree(h: &H, label: &str) -> Pos2 {
    let all: Vec<Pos2> = h.get_all_by_label(label).map(|n| n.rect().center()).collect();
    all.into_iter().find(|p| p.x > 1190.0 && p.y > 100.0).unwrap_or_else(|| panic!("no {label} in the tree"))
}

pub fn select(h: &mut H, name: &str) {
    press(h, Key::Escape);
    pause(h);
    let p = spot(h, name, 0.5, 0.9);
    click(h, p);
    assert_eq!(h.state().selected_object().map(|o| o.name.clone()).as_deref(), Some(name));
}

pub fn select_line(h: &mut H, name: &str) {
    let (d, m) = (h.state().diagram().unwrap(), model(h));
    let id = d.edges.values().find(|e| m.connections[&e.connection].name == name).unwrap_or_else(|| panic!("no line {name}")).id.clone();
    h.state_mut().point_out(&id);
    h.run_steps(3);
}

/// Draws a line between two objects, and answers what it stands for.
pub fn connect(h: &mut H, a: &str, b: &str, name: &str) {
    let (from, to) = (spot(h, a, 0.5, 0.8), spot(h, b, 0.5, 0.8));
    press(h, Key::Escape);
    press(h, Key::A);
    drag(h, from, to);
    assert!(h.state().architecture.chooser.is_some(), "it asks for the connection");
    write(h, name);
    press(h, Key::Enter);
    assert!(h.state().architecture.chooser.is_none());
}

pub fn undo(h: &mut H) {
    key(h, Key::Z, CTRL);
}

/// A project with Shop and Bank on Business and on Support, and "Pays" between them on both.
pub fn two_views(settings: Option<PathBuf>) -> H {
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

pub fn show(h: &mut H, name: &str) {
    let id = diagram(h, name).id.clone();
    h.state_mut().show_diagram(&id);
    h.run_steps(3);
}

/// The name of the front's object as it's painted.
pub fn painted_name(h: &H, name: &str) -> bool {
    h.state().ed.elements().iter().any(|e| e.source_text() == name)
}
