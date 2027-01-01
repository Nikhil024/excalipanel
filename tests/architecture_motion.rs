//! What moves on diagrams, in the real app at moments that are exactly known. `docs/architecture/motion.md` tells what it is.
//!
//! With `EXCALIPANEL_SHOTS` set to a folder, strips of frames and a few animated pictures are made, each with its time.

mod support;

use excalidraw_rs::architecture_ui::gif::Gif;
use excalidraw_rs::architecture_ui::motion::{Amount, MOST_LINES, ReachSide};
use excalidraw_rs::architecture_ui::{SPEEDS, TEMPLATES};
use excalidraw_rs::geom::Bounds;
use excalidraw_rs::model::{Element, Files};
use excalidraw_rs::raster;
use image::{RgbaImage, imageops};
use serde_json::json;
use std::time::{Duration, Instant};
use support::*;

const DT: f64 = 1.0 / 60.0;

fn frames(seconds: f64) -> usize {
    (seconds / DT).round() as usize
}

/// Has that much time go by.
fn wait(h: &mut H, seconds: f64) {
    h.run_steps(frames(seconds));
}

fn begin(amount: Amount) -> H {
    let mut h = start_in(None, None);
    h.state_mut().prefs.motion = Some(amount);
    h.state_mut().prefs.skip_first_steps = true;
    h
}

fn example(amount: Amount) -> H {
    let mut h = begin(amount);
    h.state_mut().open_example();
    wait(&mut h, 1.0);
    h
}

fn open(h: &mut H, name: &str, p: &Project) {
    let file = folder(name).join("it.excalipanel");
    std::fs::write(&file, p.to_file()).unwrap();
    let ctx = h.ctx.clone();
    h.state_mut().open_path(&ctx, &file);
    h.run_steps(3);
    assert!(h.state().session().is_some());
}

/// How soon egui is asked for another frame. As good as never if nothing moves.
fn next_frame(h: &H) -> Duration {
    h.output().viewport_output.values().map(|v| v.repaint_delay).min().unwrap_or(Duration::MAX)
}

fn rests(h: &H) -> bool {
    next_frame(h) > Duration::from_secs(1)
}

fn file(h: &H) -> String {
    h.state().session().unwrap().text()
}

fn away(h: &mut H) {
    h.event(Event::PointerMoved(Pos2::new(1430.0, 850.0)));
    h.step();
}

fn state(h: &H) -> u64 {
    h.state().session().unwrap().state()
}

fn alpha(h: &H, id: &str) -> f64 {
    h.state().architecture.motion.strength_of(id)
}

fn placement(h: &H, name: &str) -> Id {
    let o = object(h, name).id.clone();
    h.state().diagram().unwrap().placements.values().find(|p| p.object == o).unwrap_or_else(|| panic!("{name} isn't here")).id.clone()
}

fn line(h: &H, name: &str) -> Id {
    let m = model(h);
    h.state().diagram().unwrap().edges.values().find(|e| m.connections[&e.connection].name == name).unwrap_or_else(|| panic!("no line {name}")).id.clone()
}

fn put_connection(id: &str, name: &str, from: &str, to: &str) -> Command {
    let c = Connection { id: id.into(), name: name.into(), from: from.into(), to: to.into(), ..Default::default() };
    Command::Put { record: Record::Connection(Arc::new(c)) }
}

fn show_edge(diagram: &str, id: &str, connection: &str, from: &str, to: &str) -> Command {
    let edge = EdgeView { id: id.into(), connection: connection.into(), from: from.into(), to: to.into(), ..Default::default() };
    Command::Show { diagram: diagram.into(), edge }
}

// ---------------------------------------------------------------- pictures

fn wants_shots() -> bool {
    std::env::var_os("EXCALIPANEL_SHOTS").is_some()
}

fn render(h: &mut H) -> RgbaImage {
    static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _lock = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    h.render().expect("renders")
}

/// A strip of what was seen, side by side with the time of each.
struct Strip {
    name: &'static str,
    area: egui::Rect,
    width: u32,
    all: Vec<(String, RgbaImage)>,
}

impl Strip {
    fn new(name: &'static str, area: egui::Rect, width: u32) -> Strip {
        Strip { name, area, width, all: vec![] }
    }

    fn take(&mut self, h: &mut H, label: &str) {
        if !wants_shots() {
            return;
        }
        let i = render(h);
        let r = self.area;
        let i = imageops::crop_imm(&i, r.left() as u32, r.top() as u32, r.width() as u32, r.height() as u32).to_image();
        let high = (self.width as f32 * r.height() / r.width()).round() as u32;
        self.all.push((label.into(), imageops::resize(&i, self.width, high, imageops::FilterType::Lanczos3)));
    }

    /// Up to three beside each other.
    fn save(self) {
        let Some(dir) = std::env::var_os("EXCALIPANEL_SHOTS") else { return };
        let (n, gap, head) = (self.all.len() as u32, 12, 30);
        let across = if n == 4 { 2 } else { n.min(3) };
        let (w, h) = (self.width, self.all[0].1.height() + head);
        let mut out = RgbaImage::from_pixel(across * (w + gap) + gap, n.div_ceil(across) * (h + gap) + gap, image::Rgba([0x6b, 0x70, 0x7a, 255]));
        for (i, (label, p)) in self.all.iter().enumerate() {
            let (x, y) = (gap + (i as u32 % across) * (w + gap), gap + (i as u32 / across) * (h + gap));
            imageops::replace(&mut out, &words(label), x as i64 + 2, y as i64 + 2);
            imageops::replace(&mut out, p, x as i64, (y + head) as i64);
        }
        out.save(Path::new(&dir).join(format!("{}.png", self.name))).unwrap();
    }
}

fn words(s: &str) -> RgbaImage {
    let mut e = Element { kind: excalidraw_rs::model::Kind::Text, stroke_color: "#ffffff".into(), width: 400.0, height: 24.0, ..Default::default() };
    (e.text, e.original_text) = (Some(s.into()), Some(s.into()));
    (e.font_size, e.font_family, e.line_height) = (Some(18.0), Some(json!(6)), Some(1.25));
    let (files, images) = (Files::default(), raster::Images::default());
    let cx = raster::Context { dark: false, canvas: "#ffffff", files: &files, images: &images };
    let p = raster::render_scene(&[Arc::new(e)], Bounds::from_corners([0.0, 0.0], [400.0, 24.0]), 1.0, Some(excalidraw_rs::color::parse("#6b707a").unwrap()), &cx).unwrap();
    RgbaImage::from_raw(p.width(), p.height(), p.take_demultiplied()).unwrap()
}

/// An animated picture of what goes on for a while.
fn film(h: &mut H, name: &str, area: egui::Rect, width: u32, seconds: f64, mut each: impl FnMut(&mut H, f64)) {
    let Some(dir) = std::env::var_os("EXCALIPANEL_SHOTS") else { return };
    let high = (width as f32 * area.height() / area.width()).round() as u32;
    let mut all: Vec<Vec<u8>> = vec![];
    // six steps are a tenth of a second
    for i in 0..(seconds * 10.0) as usize {
        each(h, i as f64 / 10.0);
        h.run_steps(6);
        let p = render(h);
        let p = imageops::crop_imm(&p, area.left() as u32, area.top() as u32, area.width() as u32, area.height() as u32).to_image();
        all.push(imageops::resize(&p, width, high, imageops::FilterType::CatmullRom).into_raw());
    }
    let samples: Vec<Vec<u8>> = all.iter().step_by((all.len() / 12).max(1)).cloned().collect();
    let mut g = Gif::new(width as usize, high as usize, &samples).unwrap();
    all.iter().for_each(|p| g.add(p, 10).unwrap());
    let b = g.finish().unwrap();
    assert!(b.len() < 3_000_000, "{name} has {} bytes", b.len());
    std::fs::write(Path::new(&dir).join(format!("{name}.gif")), b).unwrap();
}

fn area(l: f32, t: f32, r: f32, b: f32) -> egui::Rect {
    egui::Rect::from_min_max(Pos2::new(l, t), Pos2::new(r, b))
}

/// The diagram without what's around it.
fn diagram_area(h: &H) -> egui::Rect {
    let b = h.state().ed.elements().iter().fold(Bounds::EMPTY, |b, e| b.union(excalidraw_rs::shape::scene_bounds(e))).expand(40.0);
    let c = &h.state().canvas;
    egui::Rect::from_min_max(c.to_screen([b.x1, b.y1]), c.to_screen([b.x2, b.y2])).intersect(area(60.0, 90.0, 1180.0, 850.0))
}

// ------------------------------------------------------------------- tests

/// Nothing is painted again without a reason, and with motion there's one only as long as something moves.
#[test]
fn nothing_is_painted_while_nothing_moves() {
    let mut h = example(Amount::None);
    away(&mut h);
    wait(&mut h, 1.0);
    assert!(rests(&h), "{:?}", next_frame(&h));
    assert_eq!(h.state().architecture.motion.drifted, 0);

    // the short changes are over after a moment
    h.state_mut().prefs.motion = Some(Amount::Little);
    wait(&mut h, 1.0);
    assert!(rests(&h), "{:?}", next_frame(&h));
    h.state_mut().arrange_diagram();
    h.run_steps(2);
    assert_eq!(next_frame(&h), Duration::ZERO, "something is on its way");
    wait(&mut h, 1.0);
    assert!(rests(&h), "{:?}", next_frame(&h));

    // marks that drift need 30 frames in a second, and not all there could be
    h.state_mut().prefs.motion = Some(Amount::Full);
    wait(&mut h, 1.0);
    let each = next_frame(&h).as_secs_f64();
    assert!((0.03..0.035).contains(&each), "{each}");
    assert!(h.state().architecture.motion.drifted > 0);

    // nobody sees it
    let id = h.ctx.viewport_id();
    h.input_mut().viewports.get_mut(&id).unwrap().minimized = Some(true);
    h.run_steps(2);
    assert!(rests(&h), "{:?}", next_frame(&h));
    h.input_mut().viewports.get_mut(&id).unwrap().minimized = Some(false);
    h.run_steps(2);
    assert!(!rests(&h));

    // and with all lines still there's nothing to do
    let d = h.state().diagram().unwrap();
    let still: serde_json::Map<String, serde_json::Value> = d.edges.keys().map(|e| (e.clone(), json!({ "still": true }))).collect();
    let c = Command::Patch { kind: Kind::Diagram, id: d.id.clone(), fields: json!({ "edges": still }).as_object().unwrap().clone() };
    assert!(h.state_mut().carry_out("Still", vec![c]));
    wait(&mut h, 1.0);
    assert!(rests(&h), "{:?}", next_frame(&h));
    assert_eq!(h.state().architecture.motion.drifted, 0);
}

/// Marks go from the source to the target, and nothing else that happens has them start over.
#[test]
fn marks_drift_along_connections() {
    let mut h = begin(Amount::Full);
    h.state_mut().new_project("Acme", "Commerce", "Business");
    wait(&mut h, 0.5);
    for (kind, name, at) in [("Actor", "Shopper", (190.0, 260.0)), ("System", "Shop", (640.0, 260.0)), ("System", "Bank", (1055.0, 260.0)), ("System", "Mail", (420.0, 640.0))] {
        press(&mut h, Key::Escape);
        add(&mut h, kind, name, at);
    }
    press(&mut h, Key::Escape);
    connect(&mut h, "Shopper", "Shop", "Buys things");
    connect(&mut h, "Shop", "Bank", "Pays");
    connect(&mut h, "Shop", "Mail", "Sends");
    let m = model(&h);
    let c = |n: &str| m.connections.values().find(|c| c.name == n).unwrap().id.clone();
    let patch = |kind, id: &str, v: serde_json::Value| Command::Patch { kind, id: id.into(), fields: v.as_object().unwrap().clone() };
    let d = h.state().diagram().unwrap();
    let both = patch(Kind::Connection, &c("Pays"), json!({ "direction": "both" }));
    let bent = patch(Kind::Diagram, &d.id, json!({ "edges": { line(&h, "Sends"): { "style": { "strokeStyle": "dashed" } } } }));
    h.state_mut().carry_out("Look", vec![both, bent]);
    press(&mut h, Key::Escape);
    away(&mut h);
    wait(&mut h, 1.0);
    assert_eq!(h.state().architecture.motion.drifted, 3);
    let before = (file(&h), state(&h));
    let r = diagram_area(&h);
    let mut strip = Strip::new("640-marks-drift", r, 620);
    for i in 0..4 {
        strip.take(&mut h, &format!("{:.1} s", i as f64 * 0.4));
        wait(&mut h, 0.4);
    }
    strip.save();
    film(&mut h, "641-marks-drift", r, 760, 3.8, |_, _| {});

    // the pointer on a line has it glow
    let id = line(&h, "Buys things");
    let on = {
        let e = h.state().ed.get(&id).unwrap().clone();
        let p = excalidraw_rs::shape::centerline(&e);
        let p = p[p.len() / 8];
        h.state().canvas.to_screen([p[0] + e.x, p[1] + e.y])
    };
    let mut strip = Strip::new("642-a-line-at-the-pointer", r, 620);
    strip.take(&mut h, "before");
    h.event(Event::PointerMoved(on));
    wait(&mut h, 0.1);
    strip.take(&mut h, "0.1 s at the pointer");
    wait(&mut h, 0.3);
    assert_eq!(h.state().architecture.motion.glow_of(&id), 1.0);
    strip.take(&mut h, "0.4 s");
    away(&mut h);
    wait(&mut h, 0.3);
    assert_eq!(h.state().architecture.motion.glow_of(&id), 0.0);
    h.state_mut().point_out(&id);
    wait(&mut h, 0.4);
    assert_eq!(h.state().architecture.motion.glow_of(&id), 1.0);
    strip.take(&mut h, "selected");
    strip.save();
    press(&mut h, Key::Escape);
    assert_eq!((file(&h), state(&h)), before, "that was only to look at");

    h.state_mut().prefs.dark = true;
    wait(&mut h, 0.5);
    let mut strip = Strip::new("643-marks-in-the-dark", r, 620);
    strip.take(&mut h, "in the dark");
    h.event(Event::PointerMoved(on));
    wait(&mut h, 0.3);
    strip.take(&mut h, "at the pointer");
    strip.save();
    h.state_mut().prefs.dark = false;

    // one can be made still, and that's kept in the file
    h.state_mut().point_out(&id);
    wait(&mut h, 0.3);
    push(&mut h, "Marks drift along it");
    wait(&mut h, 0.3);
    assert_eq!(h.state().diagram().unwrap().edges[&id].extra["still"], true);
    press(&mut h, Key::Escape);
    wait(&mut h, 0.3);
    assert_eq!(h.state().architecture.motion.drifted, 2);
    h.state_mut().point_out(&id);
    wait(&mut h, 0.3);
    push(&mut h, "Marks drift along it");
    assert!(!h.state().diagram().unwrap().edges[&id].extra.contains_key("still"));
}

/// The rest steps back once an object is selected for a moment, and comes back with a click elsewhere.
#[test]
fn the_rest_steps_back() {
    let mut h = example(Amount::Full);
    let context = diagram(&h, "Business").id.clone();
    h.state_mut().show_diagram(&context);
    wait(&mut h, 1.0);
    let before = (file(&h), state(&h));
    // one with a neighbour and something that isn't
    let d = h.state().diagram().unwrap();
    let near = |p: &str| d.edges.values().filter(|e| e.from == p || e.to == p).flat_map(|e| [e.from.clone(), e.to.clone(), e.id.clone()]).collect::<Vec<Id>>();
    let (one, other, far) = (placement(&h, "Shopper"), placement(&h, "Shop"), placement(&h, "Mail service"));
    assert!(near(&one).contains(&other) && !near(&one).contains(&far));
    let r = area(60.0, 90.0, 900.0, 720.0);
    let mut strip = Strip::new("644-the-rest-steps-back", r, 620);
    let p = &d.placements[&one];
    let at = h.state().canvas.to_screen([p.x + p.width / 2.0, p.y + p.height * 0.92]);
    click(&mut h, at);
    away(&mut h);
    strip.take(&mut h, "just clicked");
    assert_eq!(alpha(&h, &far), 1.0, "not at once");
    assert_eq!(h.state().architecture.motion.focus(), None);
    wait(&mut h, 0.55);
    assert_eq!(h.state().architecture.motion.focus(), Some(&one));
    let half = alpha(&h, &far);
    assert!(half < 1.0 && half > 0.34, "{half}");
    strip.take(&mut h, "0.6 s");
    wait(&mut h, 0.4);
    assert!((alpha(&h, &far) - 0.34).abs() < 1e-9 && alpha(&h, &one) == 1.0 && alpha(&h, &other) == 1.0);
    strip.take(&mut h, "1.0 s");
    let empty = Pos2::new(300.0, 660.0);
    click(&mut h, empty);
    wait(&mut h, 0.1);
    assert!(alpha(&h, &far) > 0.8, "{}", alpha(&h, &far));
    wait(&mut h, 0.3);
    assert_eq!(alpha(&h, &far), 1.0);
    strip.take(&mut h, "after a click elsewhere");
    strip.save();
    assert_eq!((file(&h), state(&h)), before);

    // not with several, nor while something else is done
    h.state_mut().ed.selected = [one.clone(), far.clone()].into();
    wait(&mut h, 1.0);
    assert_eq!(h.state().architecture.motion.focus(), None);
    h.state_mut().ed.selected = [one.clone()].into();
    h.state_mut().tool = Tool::Arrow;
    wait(&mut h, 1.0);
    assert_eq!(h.state().architecture.motion.focus(), None);
    h.state_mut().tool = Tool::Select;
    wait(&mut h, 1.0);
    assert_eq!(h.state().architecture.motion.focus(), Some(&one));
    let name = h.get_by_role_and_label(egui::accesskit::Role::TextInput, "Name").rect().center();
    click(&mut h, name);
    wait(&mut h, 0.5);
    assert_eq!((h.state().architecture.motion.focus(), alpha(&h, &far)), (None, 1.0), "it's typed in");
    press(&mut h, Key::Escape);
    // the user's own filters go first
    use excalidraw_rs::architecture::overlay::{About, Facet};
    let f = Facet { about: About::Status, value: "live".into() };
    h.state_mut().ed.selected = [one.clone()].into();
    h.state_mut().architecture.filters.overlay.toggle_focus(&f);
    wait(&mut h, 1.0);
    assert_eq!(h.state().architecture.motion.focus(), None);
    h.state_mut().architecture.filters.overlay.clear();

    h.state_mut().prefs.dark = true;
    wait(&mut h, 1.2);
    let mut strip = Strip::new("645-the-rest-steps-back-in-the-dark", r, 620);
    strip.take(&mut h, "in the dark");
    strip.save();
}

/// What's added appears, lines are drawn from where they start, and what's gone fades. The model has it all at once.
#[test]
fn things_come_and_go() {
    let mut h = begin(Amount::Little);
    h.state_mut().new_project("Acme", "Commerce", "Business");
    wait(&mut h, 0.5);
    add(&mut h, "Actor", "Shopper", (200.0, 300.0));
    add(&mut h, "System", "Shop", (700.0, 300.0));
    press(&mut h, Key::Escape);
    away(&mut h);
    wait(&mut h, 0.6);
    let before = model(&h);
    let (a, b) = (placement(&h, "Shopper"), placement(&h, "Shop"));
    let d = h.state().diagram().unwrap();
    // an object and two lines at once, as somebody else or an import would
    let bank = Object { id: "bank".into(), name: "Bank".into(), parent: Some(d.scope.clone()), domain: object(&h, "Shop").domain.clone(), kind: ObjectKind::System, ..Default::default() };
    let p = Placement { id: "p-bank".into(), object: "bank".into(), x: d.placements[&b].x, y: d.placements[&b].y + 300.0, width: 240.0, height: 150.0, ..Default::default() };
    let c = put_connection;
    let show = |id: &str, c: &str, from: &str, to: &str| show_edge(&d.id, id, c, from, to);
    let (shopper, shop) = (object(&h, "Shopper").id.clone(), object(&h, "Shop").id.clone());
    let all = vec![
        Command::Put { record: Record::Object(Arc::new(bank)) },
        Command::Place { diagram: d.id.clone(), placement: p },
        c("c1", "Buys things", &shopper, &shop),
        c("c2", "Pays", &shop, "bank"),
        show("e1", "c1", &a, &b),
        show("e2", "c2", &b, "p-bank"),
    ];
    assert!(h.state_mut().carry_out("Add Bank", all));
    let after = model(&h);
    assert_eq!(after.objects.len(), before.objects.len() + 1, "it's there at once");
    h.step();
    let r = area(80.0, 120.0, 1180.0, 850.0);
    let mut strip = Strip::new("646-what-is-new-appears", r, 460);
    assert_eq!(alpha(&h, "p-bank"), 0.0);
    strip.take(&mut h, "0 s");
    wait(&mut h, 0.1);
    let some = alpha(&h, "p-bank");
    assert!(some > 0.3 && some < 1.0, "{some}");
    strip.take(&mut h, "0.1 s");
    for t in ["0.25 s", "0.4 s"] {
        wait(&mut h, 0.15);
        strip.take(&mut h, t);
    }
    assert_eq!(alpha(&h, "p-bank"), 1.0);
    wait(&mut h, 0.4);
    strip.take(&mut h, "0.8 s");
    assert_eq!(alpha(&h, "e1"), 1.0);
    assert!(!h.state().architecture.motion.is_under_way(h.state().canvas.time));
    strip.save();

    // undo has it go again
    let mut strip = Strip::new("647-what-is-gone-fades", r, 620);
    h.key_press_modifiers(CTRL, Key::Z);
    h.step();
    assert_eq!(model(&h), before);
    h.step();
    strip.take(&mut h, "undone");
    let left = h.state().architecture.motion.leaving();
    assert!(left.contains(&"p-bank".to_string()) && left.contains(&"e2".to_string()), "{left:?}");
    for t in ["0.05 s", "0.1 s"] {
        wait(&mut h, 0.05);
        strip.take(&mut h, t);
    }
    wait(&mut h, 0.3);
    assert!(h.state().architecture.motion.leaving().is_empty());
    strip.take(&mut h, "0.4 s");
    strip.save();
    // what's exported is the diagram as it is, whatever moves
    key(&mut h, Key::Y, CTRL);
    let now = h.state().export_svg().unwrap();
    wait(&mut h, 1.0);
    assert_eq!(h.state().export_svg().unwrap(), now);
    assert_eq!(model(&h), after);
}

/// Arranging, undoing it and opening an object in place glide, and dragging doesn't.
#[test]
fn objects_glide() {
    let mut h = example(Amount::Little);
    let inside = model(&h).diagrams.values().find(|d| d.level == Level::App).unwrap().id.clone();
    h.state_mut().show_diagram(&inside);
    wait(&mut h, 1.0);
    let d = h.state().diagram().unwrap();
    let c = arranged(h.state().session().unwrap().model(), &d).unwrap();
    let Command::Patch { fields, .. } = &c else { panic!() };
    let moved = d.placements.values().find(|p| fields["placements"].get(&p.id).is_some_and(|n| (n["x"].as_f64().unwrap() - p.x).abs() > 60.0)).unwrap().clone();
    let r = area(80.0, 120.0, 1180.0, 850.0);
    let mut strip = Strip::new("648-arranging", r, 460);
    strip.take(&mut h, "before");
    h.state_mut().arrange_diagram();
    h.step();
    let to = h.state().diagram().unwrap().placements[&moved.id].clone();
    let seen = |h: &H| h.state().architecture.motion.seen_at(&moved.id, h.state().canvas.time).unwrap();
    assert_eq!(seen(&h)[0], moved.x, "it starts where it was");
    wait(&mut h, 0.1);
    strip.take(&mut h, "0.1 s");
    wait(&mut h, 0.1);
    assert!((seen(&h)[0] - (moved.x + to.x) / 2.0).abs() < 1.0, "{:?} is halfway from {} to {}", seen(&h), moved.x, to.x);
    strip.take(&mut h, "0.2 s");
    // undone on its way, it turns around where it is
    wait(&mut h, 0.1);
    strip.take(&mut h, "0.3 s");
    wait(&mut h, 0.2);
    assert_eq!(h.state().architecture.motion.seen_at(&moved.id, h.state().canvas.time), None, "it's there");
    strip.take(&mut h, "0.5 s");
    let there = h.state().canvas.view();
    h.key_press_modifiers(CTRL, Key::Z);
    h.run_steps(2);
    assert_eq!(h.state().diagram().unwrap().placements[&moved.id].x, moved.x);
    let x = seen(&h)[0];
    assert!((x - to.x).abs() < (x - moved.x).abs(), "it starts where it was: {x} on the way from {} to {}", to.x, moved.x);
    wait(&mut h, 0.6);
    assert_eq!(h.state().canvas.view(), there);
    strip.take(&mut h, "undone");
    strip.save();

    // by hand it's where the hand is
    let p = &h.state().diagram().unwrap().placements[&moved.id];
    let from = h.state().canvas.to_screen([p.x + p.width / 2.0, p.y + p.height * 0.92]);
    drag(&mut h, from, from + vec2(120.0, 40.0));
    h.step();
    assert_eq!(h.state().architecture.motion.seen_at(&moved.id, h.state().canvas.time), None);
    undo(&mut h);
    wait(&mut h, 0.6);

    // opening an object to see what's in it
    let (t, on, p) = TEMPLATES.iter().find_map(|t| {
        let p = t.project();
        let m = &p.model;
        let found = m.diagrams.values().find_map(|d| d.placements.values().find(|p| can_open(m, d, p) && p.inside.is_none()).map(|p| (d.id.clone(), p.id.clone())));
        found.map(|f| (p, f.0, f.1))
    }).unwrap();
    open(&mut h, "motion-open", &t);
    h.state_mut().show_diagram(&on);
    wait(&mut h, 1.0);
    let mut strip = Strip::new("649-opened-in-place", r, 460);
    let small = h.state().diagram().unwrap().placements[&p].width;
    h.state_mut().toggle_open(&p);
    h.step();
    let large = h.state().diagram().unwrap().placements[&p].width;
    assert!(large > small);
    let seen = h.state().architecture.motion.seen_at(&p, h.state().canvas.time).unwrap();
    assert_eq!(seen[2], small, "it grows from its size");
    for t in ["0 s", "0.1 s", "0.2 s", "0.3 s", "0.5 s"] {
        strip.take(&mut h, t);
        wait(&mut h, if t == "0.3 s" { 0.2 } else { 0.1 });
    }
    wait(&mut h, 0.5);
    strip.take(&mut h, "after it");
    strip.save();
}

/// Going into a system, to what was found and to all of it is a short way, that any input ends.
#[test]
fn the_camera_glides() {
    let mut h = example(Amount::Little);
    let start = h.state().diagram().unwrap();
    let m = model(&h);
    let system = start.placements.values().find(|p| m.diagrams.values().any(|d| d.scope == p.object)).unwrap().clone();
    let r = area(0.0, 60.0, 1190.0, 860.0);
    let mut strip = Strip::new("650-into-a-system", r, 460);
    strip.take(&mut h, "before");
    h.state_mut().go_into(&system.object);
    h.step();
    let to = h.state().canvas.view();
    let first = h.state().canvas.placed();
    assert_ne!(first, to);
    assert!(first.1 < to.1, "it starts small, in its object");
    wait(&mut h, 0.05);
    strip.take(&mut h, "0.07 s");
    wait(&mut h, 0.1);
    strip.take(&mut h, "0.17 s");
    assert_ne!(h.state().canvas.placed(), to);
    wait(&mut h, 0.07);
    strip.take(&mut h, "0.23 s");
    wait(&mut h, 0.25);
    strip.take(&mut h, "0.5 s");
    assert_eq!(h.state().canvas.placed(), to);
    // and out of it
    h.state_mut().go_back();
    h.step();
    assert!(h.state().canvas.placed().1 > h.state().canvas.view().1, "it starts large");
    wait(&mut h, 0.17);
    strip.take(&mut h, "out again, 0.17 s");
    strip.save();
    wait(&mut h, 0.5);

    // a click ends it where it is, and a key where it goes
    let place = |h: &mut H, x: f64| {
        let v = h.state().canvas.view();
        h.state_mut().canvas.set_view(([v.0[0] + x, v.0[1]], v.1));
        v
    };
    let v = place(&mut h, 400.0);
    wait(&mut h, 0.15);
    let on_way = h.state().canvas.placed();
    assert!(on_way.0[0] > v.0[0] && on_way.0[0] < v.0[0] + 400.0, "{on_way:?}");
    let empty = Pos2::new(90.0, 800.0);
    h.event(Event::PointerMoved(empty));
    h.step();
    button(&mut h, empty, true, NONE);
    let on_way = h.state().canvas.placed();
    assert!(on_way.0[0] < v.0[0] + 400.0);
    button(&mut h, empty, false, NONE);
    wait(&mut h, 0.5);
    assert_eq!(h.state().canvas.placed(), on_way, "it stays where it was clicked");
    let v = place(&mut h, 400.0);
    wait(&mut h, 0.1);
    h.key_press(Key::Escape);
    h.step();
    assert_eq!(h.state().canvas.placed(), ([v.0[0] + 400.0, v.0[1]], v.1));

    // the file gets where it goes, and not where it is just now
    place(&mut h, -300.0);
    h.run_steps(3);
    let to = h.state().canvas.view();
    assert_ne!(h.state().canvas.placed(), to);
    let saved = folder("motion-camera").join("it.excalipanel");
    let ctx = h.ctx.clone();
    assert!(h.state_mut().save_path(&ctx, &saved));
    let p = Project::parse(&std::fs::read_to_string(&saved).unwrap()).unwrap();
    let c = p.model.diagrams[&start.id].camera.clone().unwrap();
    assert_eq!((c.scroll, c.zoom), to);
    wait(&mut h, 0.5);

    // to what was looked for
    place(&mut h, 2600.0);
    wait(&mut h, 0.6);
    let name = m.objects[&system.object].name.clone();
    assert!(h.state_mut().show_where(Kind::Object, &system.object, None));
    h.step();
    assert_ne!(h.state().canvas.placed(), h.state().canvas.view());
    let mut strip = Strip::new("651-to-what-was-found", r, 460);
    for t in ["0 s", "0.15 s", "0.3 s", "0.5 s"] {
        strip.take(&mut h, t);
        wait(&mut h, if t == "0.3 s" { 0.2 } else { 0.15 });
    }
    strip.save();
    assert_eq!(h.state().canvas.placed(), h.state().canvas.view());
    let at = spot(&h, &name, 0.5, 0.5);
    assert!(h.state().canvas.rect.contains(at));

    // without motion all of that is there at once
    h.state_mut().prefs.motion = Some(Amount::None);
    h.step();
    h.state_mut().go_into(&system.object);
    h.step();
    assert_eq!(h.state().canvas.placed(), h.state().canvas.view());
}

fn play_first(h: &mut H, name: &str) {
    let f = model(h).flows.values().find(|f| f.name == name).unwrap_or_else(|| panic!("no flow {name}")).clone();
    h.state_mut().show_diagram(&f.diagram);
    wait(h, 0.6);
    h.state_mut().play_flow(&f.id, None);
    wait(h, 0.6);
}

/// A flow goes on by itself, with a message that travels, and waits where somebody has to choose.
#[test]
fn a_flow_plays_by_itself() {
    let mut h = example(Amount::Full);
    let m = model(&h);
    let f = m.flows.values().max_by_key(|f| flows::all(&f.steps).iter().filter(|s| matches!(s.kind, StepKind::Message { .. })).count()).unwrap().clone();
    play_first(&mut h, &f.name);
    let before = (file(&h), state(&h));
    let at = |h: &H| h.state().told_step().unwrap().id.clone();
    let first = at(&h);
    wait(&mut h, 3.0);
    assert_eq!(at(&h), first, "it doesn't unless it's asked to");
    push(&mut h, "Play by itself (P)");
    assert!(h.state().plays_by_itself());
    let until_message = |h: &mut H| {
        for _ in 0..200 {
            if matches!(h.state().told_step().unwrap().kind, StepKind::Message { .. }) {
                return;
            }
            wait(h, 0.1);
        }
        panic!("no message was told");
    };
    until_message(&mut h);
    let mut strip = Strip::new("652-a-message-travels", area(40.0, 200.0, 760.0, 420.0), 460);
    for i in 0..6 {
        strip.take(&mut h, &format!("{:.1} s", i as f64 * 0.3));
        wait(&mut h, 0.3);
    }
    strip.save();
    // Space has it wait, and once more is the next step as always
    press(&mut h, Key::Space);
    assert!(!h.state().plays_by_itself());
    let here = at(&h);
    wait(&mut h, 12.0);
    assert_eq!(at(&h), here);
    // twice as fast is over in half the time
    let step = h.state().told_step().unwrap();
    let takes = excalidraw_rs::architecture_ui::time_for(&m, &step);
    let run = |h: &mut H, speed: f64| {
        h.state_mut().set_flow_speed(speed);
        h.state_mut().jump_to_step(&here);
        h.state_mut().set_playing_by_itself(true);
        let mut n = 0;
        while at(h) == here && n < 3000 {
            h.step();
            n += 1;
        }
        h.state_mut().set_playing_by_itself(false);
        n as f64 * DT
    };
    for s in SPEEDS {
        let t = run(&mut h, s);
        assert!((t - takes / s).abs() < 0.1, "{t} for {takes} at {s}");
    }
    press(&mut h, Key::Escape);
    assert_eq!((file(&h), state(&h)), before);

    // where there are paths, somebody chooses
    let with_choice = m.flows.values().find(|f| flows::all(&f.steps).iter().any(|s| matches!(s.kind, StepKind::Alternate { .. })));
    let f = with_choice.expect("the example has a choice").clone();
    play_first(&mut h, &f.name);
    h.state_mut().set_flow_speed(2.0);
    press(&mut h, Key::P);
    for _ in 0..600 {
        if h.state().waits_for_a_choice() {
            break;
        }
        wait(&mut h, 0.1);
    }
    assert!(h.state().waits_for_a_choice() && !h.state().plays_by_itself());
    let choice = h.state().told_step().unwrap();
    wait(&mut h, 5.0);
    assert_eq!(at(&h), choice.id, "it waits as long as it takes");
    shot(&mut h, "653-which-way");
    let path = choice.paths().last().unwrap().clone();
    let n = flows::numbers(&f.steps)[&path.id].clone();
    let label = format!("Take {n}: {}", path.name);
    push(&mut h, &label);
    assert!(h.state().plays_by_itself(), "and goes on by itself after that");
    assert_eq!(at(&h), path.steps[0].id);
    press(&mut h, Key::Escape);
    let first = f.clone();
    if wants_shots() {
        play_first(&mut h, &first.name);
        h.state_mut().set_playing_by_itself(true);
        let r = area(0.0, 60.0, 1190.0, 860.0);
        let first = f.steps.iter().find(|s| matches!(s.kind, StepKind::Alternate { .. })).unwrap().paths()[0].clone();
        film(&mut h, "654-a-flow", r, 720, 23.0, |h, _| {
            if h.state().waits_for_a_choice() {
                push(h, &format!("Take {}: {}", flows::numbers(&f.steps)[&first.id], first.name));
            }
        });
    }
}

/// What an object needs and what needs it, coloured by how far away it is.
#[test]
fn dependencies_are_coloured_by_distance() {
    let mut h = begin(Amount::Full);
    let p = TEMPLATES.iter().find(|t| t.key == "microservices").unwrap().instantiate();
    open(&mut h, "motion-reach", &p);
    wait(&mut h, 1.0);
    let m = model(&h);
    let g = Graph::new(&m);
    // an object that things are far away from, on both sides
    let far = |o: &str, forward| reach(&m, &g, o, forward).values().max().copied().unwrap_or(0);
    let score = |d: &Diagram, o: &str| (far(o, true).min(3) + far(o, false).min(2), d.placements.len().min(9));
    let all = m.diagrams.values().flat_map(|d| d.placements.values().map(|p| (score(d, &p.object), d.id.clone(), p.object.clone())).collect::<Vec<_>>());
    let (_, on, o) = all.max().unwrap();
    h.state_mut().show_diagram(&on);
    wait(&mut h, 1.0);
    let before = (file(&h), state(&h));
    let r = area(0.0, 60.0, 1190.0, 860.0);
    h.state_mut().show_reach(&o, ReachSide::Needs);
    let mut strip = Strip::new("655-how-far-it-reaches", r, 620);
    h.run_steps(2);
    strip.take(&mut h, "just asked");
    wait(&mut h, 0.25);
    strip.take(&mut h, "0.3 s");
    wait(&mut h, 0.7);
    strip.take(&mut h, "1 s: what it needs");
    let levels = h.state().reach_levels();
    let d = h.state().diagram().unwrap();
    let far = reach(&m, &g, &o, true);
    for p in d.placements.values().filter(|p| p.object != o && m.objects[&p.object].kind != ObjectKind::Group) {
        assert_eq!(levels.get(&p.id), far.get(&p.object), "{}", m.objects[&p.object].name);
    }
    for e in d.edges.values() {
        let from = if e.from == d.placements.values().find(|p| p.object == o).unwrap().id { Some(&0) } else { levels.get(&e.from) };
        if m.connections[&e.connection].direction == Direction::Outgoing && !e.lower {
            assert_eq!(levels.get(&e.id).copied(), from.map(|n| n + 1), "a line is one step more than where it starts");
        }
    }
    push(&mut h, "What needs it");
    assert_eq!(h.state().reach_shown(), Some((o.clone(), ReachSide::Needed)));
    push(&mut h, "Both");
    wait(&mut h, 1.0);
    strip.take(&mut h, "both ways");
    strip.save();
    h.state_mut().prefs.dark = true;
    wait(&mut h, 0.3);
    shot(&mut h, "656-how-far-in-the-dark");
    h.state_mut().prefs.dark = false;
    press(&mut h, Key::Escape);
    assert_eq!(h.state().reach_shown(), None);
    wait(&mut h, 0.5);
    assert_eq!((file(&h), state(&h)), before);

    // without motion it's the same colours, only at once and at rest
    h.state_mut().prefs.motion = Some(Amount::None);
    h.state_mut().show_reach(&o, ReachSide::Both);
    h.run_steps(4);
    away(&mut h);
    wait(&mut h, 0.5);
    assert!(!h.state().reach_levels().is_empty());
    assert_eq!(h.state().architecture.motion.drifted, 0);
    assert!(rests(&h), "{:?}", next_frame(&h));
    shot(&mut h, "657-how-far-without-motion");
    push(&mut h, "Stop showing dependencies");
    h.run_steps(2);
    assert!(d.placements.keys().all(|p| alpha(&h, p) == 1.0));
}

/// A placement on the diagram in front by the name of its object. There are instances of the same name elsewhere.
fn here(h: &H, name: &str) -> Id {
    let m = model(h);
    h.state().diagram().unwrap().placements.values().find(|p| m.objects[&p.object].name == name).unwrap_or_else(|| panic!("{name} isn't here")).id.clone()
}

/// The largest diagram of the example to explore.
fn inside_the_store(name: &str) -> H {
    let mut h = begin(Amount::Full);
    open(&mut h, name, &TEMPLATES.iter().find(|t| t.key == "explore").unwrap().instantiate());
    wait(&mut h, 1.0);
    let on = model(&h).diagrams.values().find(|d| d.name == "Inside the store").unwrap().id.clone();
    h.state_mut().show_diagram(&on);
    h
}

/// A click while a drawing is only looked at lights up what goes through it.
#[test]
fn a_click_lights_up_what_goes_through() {
    let mut h = inside_the_store("motion-through");
    wait(&mut h, 1.0);
    let middle = |h: &H, id: &str| {
        let e = h.state().ed.get(id).unwrap().clone();
        h.state().canvas.to_screen([e.x + e.width / 2.0, e.y + e.height / 2.0])
    };
    let on_line = |h: &H, id: &str, u: f64| {
        let path = excalidraw_rs::architecture_ui::motion::Path::of(h.state().ed.get(id).unwrap());
        h.state().canvas.to_screen(path.point(path.length() * u))
    };
    let click = |h: &mut H, p: Pos2| {
        support::click(h, p);
        h.step();
    };
    let shown = |h: &H| h.state().through_shown().map(|(p, t)| (p.clone(), t.clone()));

    // while it can be changed a click selects, and nothing else
    let storefront = here(&h, "Storefront");
    let at = middle(&h, &storefront);
    click(&mut h, at);
    assert_eq!(shown(&h), None);
    h.state_mut().toggle_view();
    wait(&mut h, 0.6);
    let before = (file(&h), state(&h));
    let view = h.state().canvas.view();

    let at = middle(&h, &storefront);
    click(&mut h, at);
    let (part, t) = shown(&h).unwrap();
    assert_eq!(part, storefront);
    let [customer, orders] = ["Customer", "Order service"].map(|n| here(&h, n));
    assert_eq!((t.placements[&storefront], t.placements[&customer], t.placements[&orders]), (0, -1, 1));
    let d = h.state().diagram().unwrap();
    let whole = excalidraw_rs::architecture::through::through(&model(&h), &d, &storefront, excalidraw_rs::architecture::through::Far::All);
    assert_eq!(t, whole);
    // it runs along what comes to it, and then on
    let r = diagram_area(&h);
    let mut strip = Strip::new("820-what-goes-through-it", r, 620);
    let mut turns = vec![];
    for i in 0..frames(6.0) {
        if let Some((n, _)) = h.state().through_runs().filter(|(n, _)| turns.last() != Some(n)) {
            turns.push(n);
        }
        if [frames(0.12), frames(0.72), frames(1.4), frames(2.1)].contains(&i) {
            let label = format!("{:.1} s", i as f64 * DT);
            strip.take(&mut h, &label);
        }
        h.step();
    }
    strip.save();
    let all = t.turns();
    assert!(all.len() > 2 && turns.starts_with(&all), "{turns:?} isn't {all:?}");
    assert_eq!(turns.get(all.len()), all.first(), "and starts anew");
    for p in d.placements.keys() {
        assert_eq!(alpha(&h, p) == 1.0, t.placements.contains_key(p), "the rest steps back");
    }
    assert!(!rests(&h));
    away(&mut h);
    shot(&mut h, "821-all-the-way");

    // only what's next to it
    push(&mut h, "What's next to it");
    wait(&mut h, 0.8);
    let (_, near) = shown(&h).unwrap();
    assert!(near.edges.values().all(|e| e.step.abs() == 1) && near.edges.len() < t.edges.len());
    shot(&mut h, "822-whats-next-to-it");

    // a line, and what was chosen before stays so
    let places = line(&h, "Places orders");
    let at = on_line(&h, &places, 0.15);
    click(&mut h, at);
    let (part, l) = shown(&h).unwrap();
    assert_eq!((part, l.edges[&places].step), (places.clone(), 0));
    assert!(l.edges.values().all(|e| e.step.abs() <= 1));
    push(&mut h, "All the way");
    wait(&mut h, 1.7);
    shot(&mut h, "823-through-a-line");
    h.state_mut().prefs.dark = true;
    wait(&mut h, 0.4);
    shot(&mut h, "824-through-a-line-in-the-dark");
    h.state_mut().prefs.dark = false;

    // moving the canvas isn't a click, and a click beside everything ends it
    let was = shown(&h);
    drag(&mut h, at, at + egui::vec2(60.0, 30.0));
    wait(&mut h, 0.2);
    assert_eq!(shown(&h), was);
    h.state_mut().canvas.set_view(view);
    wait(&mut h, 1.0);
    let empty = Pos2::new(r.left() + 20.0, r.bottom() - 120.0);
    click(&mut h, empty);
    assert_eq!(shown(&h), None);
    wait(&mut h, 0.6);
    assert!(d.placements.keys().all(|p| alpha(&h, p) == 1.0));

    // a flow that tells of it can be played from there
    let at = middle(&h, &orders);
    wait(&mut h, 0.6);
    click(&mut h, at);
    wait(&mut h, 0.3);
    push(&mut h, "Play Buy something");
    assert!(h.state().is_playing() && shown(&h).is_none());
    h.state_mut().stop_flow(true);
    wait(&mut h, 0.6);

    // Escape ends it, and nothing of all that changed the project
    click(&mut h, at);
    assert!(shown(&h).is_some());
    press(&mut h, Key::Escape);
    assert_eq!(shown(&h), None);
    wait(&mut h, 0.6);
    assert_eq!((file(&h), state(&h)), before);

    // with little or no motion it's lit at once and rests
    for amount in [Amount::Little, Amount::None] {
        h.state_mut().prefs.motion = Some(amount);
        wait(&mut h, 0.6);
        click(&mut h, at);
        away(&mut h);
        wait(&mut h, 1.0);
        assert_eq!(shown(&h).unwrap().0, orders);
        assert_eq!(h.state().architecture.motion.drifted, 0);
        assert!(rests(&h), "{amount:?} {:?}", next_frame(&h));
        press(&mut h, Key::Escape);
    }
    // it ends once something can be changed again
    click(&mut h, at);
    assert!(shown(&h).is_some());
    h.state_mut().toggle_view();
    h.run_steps(2);
    assert_eq!(shown(&h), None);
}

/// The same as a picture that moves, for the docs.
#[test]
fn a_light_runs_along_it() {
    if !wants_shots() {
        return;
    }
    let mut h = inside_the_store("motion-light");
    h.state_mut().toggle_view();
    wait(&mut h, 1.0);
    let part = here(&h, "Storefront");
    let e = h.state().ed.get(&part).unwrap().clone();
    let at = h.state().canvas.to_screen([e.x + e.width / 2.0, e.y + e.height / 2.0]);
    let r = diagram_area(&h);
    let turns = {
        let (m, d) = (model(&h), h.state().diagram().unwrap());
        excalidraw_rs::architecture::through::through(&m, &d, &part, Default::default()).turns().len()
    };
    let long = 0.8 + turns as f64 * excalidraw_rs::architecture_ui::motion::HOP + 0.6;
    let mut clicked = false;
    film(&mut h, "825-a-light-runs-along-it", r, 760, long, |h, t| {
        if t > 0.35 && !clicked {
            clicked = true;
            support::click(h, at);
        }
    });
    assert!(h.state().through_shown().is_some());
}

/// How long a frame takes with 1,000 objects on a diagram, with and without motion.
#[test]
fn a_thousand_objects_stay_quick() {
    let mut p = Project::empty("Large", "Domain");
    let root = p.model.domains.values().next().unwrap().clone();
    let mut d = Diagram { id: "large".into(), name: "Large".into(), scope: root.root.clone(), ..Default::default() };
    for i in 0..1000usize {
        let id = format!("o{i}");
        let o = Object { id: id.clone(), name: format!("System {i}"), kind: ObjectKind::System, parent: Some(root.root.clone()), domain: root.id.clone(), ..Default::default() };
        p.model.objects.insert(id.clone(), Arc::new(o));
        d.placements.insert(id.clone(), Placement { id: id.clone(), object: id.clone(), x: (i % 40) as f64 * 340.0, y: (i / 40) as f64 * 260.0, width: 240.0, height: 150.0, ..Default::default() });
        if i % 40 > 0 {
            let (c, from) = (format!("c{i}"), format!("o{}", i - 1));
            p.model.connections.insert(c.clone(), Arc::new(Connection { id: c.clone(), name: format!("Asks {i}"), from: from.clone(), to: id.clone(), ..Default::default() }));
            d.edges.insert(c.clone(), EdgeView { id: c.clone(), connection: c.clone(), from, to: id.clone(), ..Default::default() });
        }
    }
    p.model.diagrams.insert(d.id.clone(), Arc::new(d));
    let mut h = begin(Amount::None);
    open(&mut h, "motion-large", &p);
    h.state_mut().show_diagram("large");
    wait(&mut h, 0.5);
    let mut measure = |what: &str, amount: Amount, view: ([f64; 2], f64), select: Option<&str>| {
        h.state_mut().prefs.motion = Some(amount);
        h.state_mut().canvas.set_view(view);
        h.state_mut().ed.selected = select.into_iter().map(String::from).collect();
        wait(&mut h, 1.6);
        let n = 60;
        let mut all: Vec<f64> = (0..n).map(|_| {
            let since = Instant::now();
            h.step();
            // what's handed to the graphics card counts as well
            let shapes = h.output().shapes.clone();
            assert!(!h.ctx.tessellate(shapes, 1.0).is_empty());
            since.elapsed().as_secs_f64() * 1000.0
        }).collect();
        // the one in the middle, as other tests run beside this one
        all.sort_by(f64::total_cmp);
        let ms = all[n / 2];
        println!("{what:<32} {amount:?}: {ms:.2} ms per frame, marks on {} lines", h.state().architecture.motion.drifted);
        (ms, h.state().architecture.motion.drifted)
    };
    // some in view, as when working on it
    let near = ([0.0, 0.0], 0.8);
    let (still, _) = measure("30 of 1,000 in view", Amount::None, near, None);
    let (moving, lines) = measure("30 of 1,000 in view", Amount::Full, near, None);
    assert!(lines > 3 && lines < 40, "only what's in view: {lines}");
    let (chosen, _) = measure("the same with one selected", Amount::None, near, Some("o42"));
    let (focused, _) = measure("the same with one selected", Amount::Full, near, Some("o42"));
    // and all of them
    let all = ([-100.0, -100.0], 0.085);
    let (far_still, _) = measure("all of them in view", Amount::None, all, None);
    let (far, lines) = measure("all of them in view", Amount::Full, all, None);
    assert_eq!(lines, 0, "more than {MOST_LINES} would be too much");
    // generous, as tests run beside others and aren't optimised
    let fits = |with: f64, without: f64| with < without * 2.0 + 20.0;
    assert!(fits(moving, still) && fits(focused, chosen) && fits(far, far_still), "{still} {moving}, {chosen} {focused}, {far_still} {far}");
}

/// The pointers of others are told a few times in a second, and glide from one place to the next.
#[test]
fn cursors_of_others_glide() {
    let mut h = example(Amount::Little);
    away(&mut h);
    let [a, b] = ["Shopper", "Mail service"].map(|n| {
        let p = &h.state().diagram().unwrap().placements[&placement(&h, n)];
        [p.x + p.width * 0.7, p.y + p.height * 0.6]
    });
    h.state_mut().architecture.sharing.guest_for_tests("Ben", a);
    wait(&mut h, 0.6);
    assert!(next_frame(&h) >= Duration::from_millis(900), "{:?}", next_frame(&h));
    let mut strip = Strip::new("658-somebody-else-moves", area(60.0, 90.0, 1190.0, 720.0), 620);
    h.state_mut().architecture.sharing.guest_for_tests("Ben", b);
    h.step();
    for (i, t) in ["0 s", "0.05 s", "0.1 s", "0.3 s"].into_iter().enumerate() {
        strip.take(&mut h, t);
        if i == 0 {
            assert_eq!(next_frame(&h), Duration::ZERO, "it's on its way, whether or not somebody does something here");
        }
        wait(&mut h, if t == "0.1 s" { 0.2 } else { 0.05 });
    }
    strip.save();
    wait(&mut h, 0.3);
    assert!(next_frame(&h) >= Duration::from_millis(900), "{:?}", next_frame(&h));
}

// -------------------------------------------------------------- time-lapse

fn with_a_past(amount: Amount) -> H {
    let mut h = begin(amount);
    let p = TEMPLATES.iter().find(|t| t.key == "explore").unwrap().instantiate();
    assert!(p.versions.len() >= 2);
    open(&mut h, "motion-past", &p);
    wait(&mut h, 0.6);
    // and two more versions: something is taken away, something takes its place, and all is arranged
    let d = diagram(&h, "Inside the store");
    h.state_mut().show_diagram(&d.id);
    // where it runs has the same name, so it's looked for on the diagram
    let m = model(&h);
    let o = |name: &str| d.placements.values().find(|p| m.objects[&p.object].name == name).unwrap().clone();
    let (index, desk, orders, front) = (o("Goods index"), o("Range desk"), o("Order service"), o("Storefront"));
    let gone = d.edges.values().filter(|e| e.from == index.id || e.to == index.id).map(|e| Command::Hide { diagram: d.id.clone(), edge: e.id.clone() });
    let gone: Vec<Command> = gone.chain([Command::Unplace { diagram: d.id.clone(), placement: index.id.clone() }]).collect();
    let store = m.objects[&orders.object].clone();
    assert!(h.state_mut().carry_out("Without the index", gone));
    h.state_mut().session_mut().unwrap().keep_version("Search moves out", "The goods index was hard to keep up to date, so the search of the catalogue does its work.");
    let new = Object { id: "search".into(), name: "Search".into(), caption: "Finds goods, also with typos".into(), kind: ObjectKind::App, parent: store.parent.clone(), domain: store.domain.clone(), ..Default::default() };
    let place = Placement { id: "p-search".into(), object: "search".into(), ..index.clone() };
    let c = put_connection;
    let show = |id: &str, c: &str, from: &str, to: &str| show_edge(&d.id, id, c, from, to);
    let new = vec![
        Command::Put { record: Record::Object(Arc::new(new)) },
        Command::Place { diagram: d.id.clone(), placement: place },
        c("c-find", "Finds goods", &front.object, "search"),
        show("e-find", "c-find", &front.id, "p-search"),
        Command::Patch { kind: Kind::Object, id: orders.object.clone(), fields: json!({ "caption": "Orders, and what became of them" }).as_object().unwrap().clone() },
        Command::Patch { kind: Kind::Diagram, id: d.id.clone(), fields: json!({ "placements": { desk.id.clone(): { "y": desk.y + 40.0 } } }).as_object().unwrap().clone() },
    ];
    assert!(h.state_mut().carry_out("A search of its own", new), "{:?}", h.state().toast);
    h.state_mut().session_mut().unwrap().keep_version("A search of its own", "Customers find goods with typos in them too.");
    wait(&mut h, 0.6);
    h
}

fn take(h: &mut H, f: impl FnOnce(&mut excalidraw_rs::architecture_ui::timelapse::Timelapse)) {
    f(h.state_mut().timelapse().expect("it's on"));
}

/// The versions as a film: what's in it, how to go about in it, and that it changes nothing.
#[test]
fn versions_are_told_as_a_film() {
    let mut h = with_a_past(Amount::Full);
    let before = (file(&h), state(&h), h.state().canvas.view());
    h.state_mut().turn_to(Page::History);
    h.run_steps(3);
    shot(&mut h, "660-the-way-to-the-film");
    push(&mut h, "Time-lapse");
    assert!(h.state().shows_timelapse());
    let (starts, end, length) = {
        let f = h.state_mut().timelapse().unwrap().film();
        for c in &f.chapters {
            println!("{:.1} to {:.1}: {} {:?} {:?}, {} objects, {} connections", c.start, c.start + c.length, c.name, c.notes, c.count, c.objects, c.connections);
        }
        assert!(f.chapters.len() == 4 && f.chapters.windows(2).all(|w| (w[0].start + w[0].length - w[1].start).abs() < 1e-9));
        let told: Vec<_> = f.chapters[1..].iter().map(|c| (c.count.objects, c.count.connections, c.count.changed, c.count.removed)).collect();
        assert_eq!(told, [(1, 2, 1, 0), (0, 2, 9, 3), (1, 1, 1, 0)], "each has something to tell");
        (f.chapters.iter().map(|c| c.start).collect::<Vec<_>>(), f.end(), f.length)
    };
    let at = |h: &mut H| h.state_mut().timelapse().unwrap().at;
    let a = at(&mut h);
    wait(&mut h, 1.0);
    assert!((at(&mut h) - a - 1.0).abs() < 0.05, "it plays");
    press(&mut h, Key::Space);
    let a = at(&mut h);
    wait(&mut h, 1.0);
    assert_eq!(at(&mut h), a, "and pauses");
    h.event(Event::PointerMoved(Pos2::new(700.0, 300.0)));
    wait(&mut h, 0.3);
    assert!(rests(&h), "{:?}", next_frame(&h));
    press(&mut h, Key::ArrowRight);
    assert_eq!(at(&mut h), starts[1]);
    press(&mut h, Key::End);
    assert_eq!(at(&mut h), length);
    press(&mut h, Key::Home);
    assert_eq!(at(&mut h), 0.0);
    push(&mut h, "Go to Before the spring sale");
    assert_eq!(at(&mut h), starts[1]);
    // anywhere on the line
    let r = h.get_by_role_and_label(egui::accesskit::Role::Slider, "Time in the film").rect();
    click(&mut h, r.lerp_inside(egui::vec2(0.5, 0.5)));
    assert!((at(&mut h) - length / 2.0).abs() < 0.1);

    let r = area(0.0, 0.0, 1440.0, 800.0);
    let mut strip = Strip::new("661-the-first-version", r, 460);
    for t in [0.8, 1.9, 2.3, 3.0, 3.6, starts[1] - 0.1] {
        take(&mut h, |x| x.at = t);
        h.run_steps(8);
        strip.take(&mut h, &format!("{t:.1} s"));
    }
    strip.save();
    for (i, name) in [(2, "662-something-goes"), (3, "663-something-comes")] {
        let last = if i + 1 < starts.len() { starts[i + 1] } else { end };
        let mut strip = Strip::new(name, r, 460);
        for n in 0..6 {
            let t = starts[i] + (last - starts[i] - 0.1) * [0.08, 0.2, 0.32, 0.45, 0.62, 1.0][n];
            take(&mut h, |x| x.at = t);
            h.run_steps(8);
            strip.take(&mut h, &format!("{t:.1} s"));
        }
        strip.save();
    }
    take(&mut h, |x| x.at = end - 1.0);
    h.run_steps(8);
    shot(&mut h, "664-the-film");
    let mut strip = Strip::new("665-the-end", r, 620);
    for t in [end + 0.3, length] {
        take(&mut h, |x| x.at = t);
        h.run_steps(8);
        strip.take(&mut h, &format!("{t:.1} s"));
    }
    strip.save();
    h.state_mut().prefs.dark = true;
    take(&mut h, |x| x.at = end - 1.0);
    h.run_steps(8);
    shot(&mut h, "666-the-film-in-the-dark");
    h.state_mut().prefs.dark = false;

    // a version can be left out, but not so many that there's no film
    push(&mut h, "Choose the versions");
    shot(&mut h, "667-which-versions");
    let names: Vec<String> = h.state().session().unwrap().project().versions.iter().map(|v| v.name.clone()).collect();
    let n = starts.len();
    push(&mut h, &names[1]);
    let now = h.state_mut().timelapse().unwrap().film().chapters.len();
    assert_eq!(now, n - 1);
    for v in names.iter().filter(|v| **v != names[1]) {
        push(&mut h, v);
    }
    assert!(h.state_mut().timelapse().unwrap().film().chapters.len() >= 2);
    assert!(h.query_by_label_contains("have to stay").is_some(), "it says why the last ones can't go");
    push(&mut h, "Show all");
    assert_eq!(h.state_mut().timelapse().unwrap().film().chapters.len(), n);
    press(&mut h, Key::Escape);
    press(&mut h, Key::Escape);
    assert!(!h.state().shows_timelapse());
    h.state_mut().turn_to(Page::Diagram);
    h.run_steps(3);
    assert_eq!((file(&h), state(&h), h.state().canvas.view()), before);
}

/// The film as a file that other programs can show, and how to give up while it's made.
#[test]
fn a_film_becomes_a_file() {
    let mut h = with_a_past(Amount::Little);
    h.state_mut().show_timelapse();
    h.run_steps(3);
    assert!(!h.state_mut().timelapse().unwrap().runs, "with less motion it doesn't start by itself");
    let before = file(&h);
    push(&mut h, "Export as GIF…");
    push(&mut h, "960 × 540");
    // it's under way, and is given up
    assert!(h.state_mut().timelapse().unwrap().progress().is_some());
    shot(&mut h, "668-making-the-file");
    push(&mut h, "Cancel");
    assert_eq!(h.state_mut().timelapse().unwrap().progress(), None);
    push(&mut h, "Export as GIF…");
    push(&mut h, "960 × 540");
    let since = Instant::now();
    let mut seen = vec![];
    while h.state_mut().timelapse().unwrap().made().is_none() {
        assert!(since.elapsed() < Duration::from_secs(400), "it takes too long");
        std::thread::sleep(Duration::from_millis(100));
        h.step();
        seen.push(h.state_mut().timelapse().unwrap().progress().unwrap());
    }
    assert!(seen.windows(2).all(|w| w[1] >= w[0]) && seen.iter().any(|p| *p > 0.1 && *p < 0.9), "it says how far it is");
    let length = h.state_mut().timelapse().unwrap().film().length;
    let file_to = folder("motion-film").join("film.gif");
    let ctx = h.ctx.clone();
    h.state_mut().answered_for_tests(&ctx, excalidraw_rs::app::Ask::ExportFilm, file_to.clone());
    let b = std::fs::read(&file_to).unwrap();
    println!("{:.1} s of film, {} bytes, made in {:.1} s", length, b.len(), since.elapsed().as_secs_f64());
    use image::AnimationDecoder;
    let read = image::codecs::gif::GifDecoder::new(std::io::Cursor::new(&b)).unwrap().into_frames().collect_frames().unwrap();
    assert_eq!(read[0].buffer().dimensions(), (960, 540));
    let whole: f64 = read.iter().map(|f| f.delay().numer_denom_ms()).map(|(n, d)| n as f64 / d as f64 / 1000.0).sum();
    assert!((whole - length - 1.4).abs() < 0.2, "{whole} for {length}");
    assert_eq!(file(&h), before);
    h.run_steps(2);
    assert!(h.query_by_label_contains("Saved film.gif").is_some());
    // whoever closes the window meanwhile is asked about what isn't saved
    h.state_mut().leave(&ctx, Next::Quit);
    h.run_steps(3);
    assert!(h.state().dialog.is_some() && h.query_by_label("Cancel").is_some());
    if let Some(dir) = std::env::var_os("EXCALIPANEL_SHOTS") {
        assert!(b.len() < 3_000_000, "{}", b.len());
        std::fs::write(Path::new(&dir).join("669-the-film.gif"), b).unwrap();
    }
}

/// Only what's there is told: a project without a past has no film.
#[test]
fn a_film_needs_a_past() {
    let mut h = example(Amount::Full);
    assert!(!h.state().can_show_timelapse());
    h.state_mut().show_timelapse();
    h.run_steps(2);
    assert!(!h.state().shows_timelapse());
    assert!(h.state().toast.as_ref().unwrap().0.contains("two versions"));
}

/// How much moves is chosen in the preferences, and tests have none of it unless they ask.
#[test]
fn how_much_moves_is_chosen() {
    let mut h = start_in(None, None);
    assert_eq!(h.state().motion(), Amount::None);
    h.state_mut().dialog = Some(Dialog::Preferences(excalidraw_rs::app::Page::Appearance));
    h.run_steps(3);
    for (label, amount) in [("Full", Amount::Full), ("Little", Amount::Little), ("None", Amount::None)] {
        push(&mut h, label);
        assert_eq!((h.state().prefs.motion, h.state().motion()), (Some(amount), amount));
        if amount == Amount::Full {
            shot(&mut h, "659-how-much-moves");
        }
    }
    push(&mut h, "As the computer has it");
    assert_eq!(h.state().prefs.motion, None);
}
