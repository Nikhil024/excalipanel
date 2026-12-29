//! Drawings that have nothing to do with architecture stay as they are, whatever is added
//! for those that have. The files in `data/plain` stand for what others make and send.

use base64::Engine;
use egui::{Event, Key, Modifiers, OutputCommand, pos2, vec2};
use egui_kittest::Harness;
use excalidraw_rs::app::App;
use excalidraw_rs::editor::Editor;
use excalidraw_rs::embed;
use excalidraw_rs::export::{self, Settings};
use excalidraw_rs::mcp::Server;
use excalidraw_rs::model::*;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

type H = Harness<'static, App>;

const ALL: [&str; 5] = ["image", "arrow", "direction", "frame", "unknown"];
const CTRL: Modifiers = Modifiers::COMMAND;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/plain").join(format!("{name}.excalidraw"))
}

fn json_at(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// A folder of its own, that goes away again.
struct Folder(PathBuf);

impl Folder {
    fn new() -> Folder {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("plain-{}", new_id()));
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }
    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The app without a window, for what needs no mouse or picture.
struct Plain {
    ctx: egui::Context,
    app: App,
}

impl Plain {
    fn open(path: &Path) -> Plain {
        let ctx = egui::Context::default();
        let mut app = App::new(&ctx, None, None);
        app.file_dialogs = false;
        app.open_path(&ctx, path);
        assert_eq!(app.path.as_deref(), Some(path), "{:?}", app.toast);
        Plain { ctx, app }
    }
    fn save(&mut self, path: &Path) -> Value {
        assert!(self.app.save_path(&self.ctx, path), "{:?}", self.app.toast);
        json_at(path)
    }
}

/// The app in a window that isn't shown.
fn window(path: &Path) -> H {
    let path = path.to_path_buf();
    let mut h = Harness::builder()
        .with_size(vec2(1440.0, 800.0))
        .with_max_steps(30)
        .with_step_dt(1.0 / 60.0)
        .wgpu()
        .build_eframe(|cc| {
            let mut app = App::new(&cc.egui_ctx, None, Some(path));
            app.file_dialogs = false;
            app.own_title_bar = true;
            app
        });
    h.run_steps(5);
    h
}

fn key(h: &mut H, key: Key, m: Modifiers) {
    h.key_press_modifiers(m, key);
    h.run_steps(2);
}

/// What's on the canvas, without the panels around it.
fn picture(h: &mut H, name: &str) -> image::RgbaImage {
    h.state_mut().toast = None;
    h.run_steps(3);
    // as in ui.rs: the software renderer of Windows can't do several at a time
    static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let img = {
        let _lock = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        h.render().expect("renders")
    };
    let _ = img.save(Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("plain-{name}.png")));
    image::imageops::crop_imm(&img, 240, 120, 960, 600).to_image()
}

/// 1 and 1.0 are the same.
fn same_numbers(v: &mut Value) {
    match v {
        Value::Number(n) => *v = json!(n.as_f64().unwrap()),
        Value::Array(a) => a.iter_mut().for_each(same_numbers),
        Value::Object(o) => o.values_mut().for_each(same_numbers),
        _ => {}
    }
}

/// The elements of a file by id, in a form that only differs if they do: without the index,
/// which the web app makes again, and without properties that are null and pressures that aren't
/// there, which are as good as missing. What's inside of a property is left alone.
fn normalized(file: &Value) -> BTreeMap<String, Value> {
    let elements = file["elements"].as_array().unwrap().iter().filter(|e| e["isDeleted"] != true);
    elements
        .map(|e| {
            let mut e = e.clone();
            let o = e.as_object_mut().unwrap();
            o.remove("index");
            o.retain(|k, v| !v.is_null() && !(k == "pressures" && *v == json!([])));
            same_numbers(&mut e);
            (e["id"].as_str().unwrap().to_string(), e)
        })
        .collect()
}

fn order(file: &Value) -> Vec<&str> {
    let all = file["elements"].as_array().unwrap().iter();
    all.filter(|e| e["isDeleted"] != true).map(|e| e["id"].as_str().unwrap()).collect()
}

/// Tells which element differs, rather than showing them all.
fn same_drawing(got: &BTreeMap<String, Value>, wanted: &BTreeMap<String, Value>, name: &str) {
    assert_eq!(got.keys().collect::<Vec<_>>(), wanted.keys().collect::<Vec<_>>(), "{name}");
    for (id, e) in got {
        assert_eq!(e, &wanted[id], "{name}: {id}");
    }
}

/// An element as it is after saving, which leaves out the index of the web app.
fn without_index(e: &Element) -> Element {
    let mut e = e.clone();
    e.extra.remove("index");
    e
}

/// The files that images refer to.
fn used_files(file: &Value) -> Map<String, Value> {
    let used: BTreeSet<&str> = file["elements"].as_array().unwrap().iter().filter_map(|e| e["fileId"].as_str()).collect();
    let files = file["files"].as_object().unwrap();
    files.iter().filter(|(k, _)| used.contains(k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect()
}

/// Who refers to whom.
fn bindings(ed: &Editor) -> BTreeSet<(String, &'static str, String)> {
    let mut out = BTreeSet::new();
    for e in ed.elements() {
        let mut to = |how, id: Option<&String>| out.extend(id.map(|id| (e.id.clone(), how, id.clone())));
        to("starts at", e.start_binding.as_ref().map(|b| &b.element_id));
        to("ends at", e.end_binding.as_ref().map(|b| &b.element_id));
        to("labels", e.container_id.as_ref());
        to("is in", e.frame_id.as_ref());
        e.bound_elements.iter().flatten().for_each(|b| to("has", Some(&b.id)));
    }
    out
}

/// Whether anything in it has a key of ours, however deep.
fn is_ours(v: &Value) -> bool {
    match v {
        Value::Array(a) => a.iter().any(is_ours),
        Value::Object(o) => o.iter().any(|(k, v)| k.to_lowercase().contains("excalipanel") || is_ours(v)),
        _ => false,
    }
}

/// What the file has, except for what was never kept: the rest of an old binding.
fn expected(name: &str, original: &Value) -> BTreeMap<String, Value> {
    let mut all = normalized(original);
    if name == "unknown" {
        let b = all.get_mut("old").unwrap()["startBinding"].as_object_mut().unwrap();
        assert!(b.remove("gap").is_some() && b.remove("focus").is_some());
    }
    all
}

// ------------------------------------------------------------------ open and save

#[test]
fn opening_and_saving_changes_nothing() {
    let dir = Folder::new();
    for name in ALL {
        let original = json_at(&fixture(name));
        let mut a = Plain::open(&fixture(name));
        assert!(!a.app.ed.is_dirty() && !a.app.ed.can_undo(), "{name}: opening isn't a change");
        let first = dir.file(&format!("{name}.excalidraw"));
        let saved = a.save(&first);
        same_drawing(&normalized(&saved), &expected(name, &original), name);
        assert_eq!(order(&saved), order(&original), "{name}");
        assert_eq!(saved["appState"], original["appState"], "{name}");
        assert_eq!(saved["files"], Value::Object(used_files(&original)), "{name}");
        assert_eq!((&saved["type"], &saved["version"]), (&json!("excalidraw"), &json!(2)));

        // once more, by someone who only has the new file
        let mut b = Plain::open(&first);
        let (x, y) = (&a.app.ed.scene, &b.app.ed.scene);
        let elements: Vec<_> = x.elements.iter().map(|e| without_index(e)).collect();
        assert!(y.elements.iter().map(|e| (**e).clone()).eq(elements), "{name}");
        assert_eq!(x.app_state, y.app_state, "{name}");
        assert_eq!(bindings(&a.app.ed), bindings(&b.app.ed), "{name}");
        for (id, f) in &y.files {
            assert_eq!((f.bytes(), &f.extra), (x.files[id].bytes(), &x.files[id].extra), "{name}");
        }
        let second = dir.file("again.excalidraw");
        b.save(&second);
        assert_eq!(std::fs::read(&first).unwrap(), std::fs::read(&second).unwrap(), "{name}: the same to the byte");
    }
}

#[test]
fn what_belongs_together_stays_together() {
    let dir = Folder::new();
    let mut a = Plain::open(&fixture("arrow"));
    let of = |a: &str, how: &'static str, b: &str| (a.to_string(), how, b.to_string());
    let all = BTreeSet::from([
        of("pays", "starts at", "shop"), of("pays", "ends at", "bank"), of("pays", "has", "pays-label"),
        of("shop", "has", "pays"), of("bank", "has", "pays"), of("shop", "has", "shop-label"), of("bank", "has", "bank-label"),
        of("shop-label", "labels", "shop"), of("bank-label", "labels", "bank"), of("pays-label", "labels", "pays"),
    ]);
    assert_eq!(bindings(&a.app.ed), all);
    let file = dir.file("a.excalidraw");
    a.save(&file);
    let mut b = Plain::open(&file);
    assert_eq!(bindings(&b.app.ed), all);
    let end = b.app.ed.get("pays").unwrap().end_binding.clone().unwrap();
    assert_eq!((end.fixed_point, end.mode.as_str()), (Some([0.0, 0.5001]), "orbit"));

    // the arrow still follows after that
    let from = b.app.ed.scene.elements.clone();
    b.app.ed.translate(&from, &["bank".to_string()].into(), [0.0, 200.0]);
    b.app.ed.commit();
    let pays = b.app.ed.get("pays").unwrap();
    assert!(pays.height > 100.0, "{}", pays.height);
    assert_eq!(bindings(&b.app.ed), all);
}

/// What is lost, so that it's noticed if that changes. Anything of ours has to be elsewhere.
#[test]
fn what_isnt_kept() {
    let dir = Folder::new();
    let original = json_at(&fixture("image"));
    assert_eq!(original["files"].as_object().unwrap().len(), 2);
    let mut a = Plain::open(&fixture("image"));
    assert_eq!(a.app.ed.scene.files.len(), 2, "it's there until it's saved");
    let saved = a.save(&dir.file("a.excalidraw"));
    assert_eq!(saved["files"].as_object().unwrap().keys().collect::<Vec<_>>(), ["used"]);
    assert_eq!(saved["files"]["used"]["lastRetrieved"], original["files"]["used"]["lastRetrieved"]);

    let original = json_at(&fixture("unknown"));
    assert!(original["collaboration"].is_object() && original["futureKey"].is_array());
    let saved = Plain::open(&fixture("unknown")).save(&dir.file("b.excalidraw"));
    let keys: Vec<_> = saved.as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(BTreeSet::from_iter(keys), BTreeSet::from(["type", "version", "source", "elements", "appState", "files"]));
    assert_eq!(saved["source"], "excalidraw-rs");
    let find = |v: &Value, id: &str| v["elements"].as_array().unwrap().iter().find(|e| e["id"] == id).cloned();
    assert!(find(&original, "deleted").is_some() && find(&saved, "deleted").is_none());
    let (was, is) = (find(&original, "noted").unwrap(), find(&saved, "noted").unwrap());
    // a property we don't know that's null goes, others stay
    assert!(was.as_object().unwrap().contains_key("futureNull") && !is.as_object().unwrap().contains_key("futureNull"));
    assert_eq!((&is["futureField"], &is["futureFlag"]), (&was["futureField"], &was["futureFlag"]));
    assert!(was["index"].is_string() && is["index"].is_null());
    // bindings have no room for what isn't known
    assert_eq!(find(&original, "old").unwrap()["startBinding"]["gap"], 5);
    let keys = find(&saved, "old").unwrap()["startBinding"].as_object().unwrap().keys().cloned().collect::<BTreeSet<_>>();
    assert_eq!(keys, BTreeSet::from(["elementId", "fixedPoint", "mode"].map(String::from)));
    // but the app's state does, even for null
    assert!(saved["appState"].as_object().unwrap()["futureNull"].is_null());
    assert_eq!(saved["appState"]["future"], json!({ "a": [1, null] }));
}

#[test]
fn data_of_others_is_kept_to_the_letter() {
    let dir = Folder::new();
    let original = json_at(&fixture("unknown"));
    let data = |v: &Value| -> Vec<String> {
        // compared as text, where 1 and 1.0 differ
        v["elements"].as_array().unwrap().iter().filter_map(|e| Some(e.get("customData")?.to_string())).collect()
    };
    let before = data(&original);
    assert_eq!(before.len(), 3);
    let mut a = Plain::open(&fixture("unknown"));
    assert_eq!(data(&a.save(&dir.file("a.excalidraw"))), before);

    // also when what has it is changed, and in copies
    let ed = &mut a.app.ed;
    ed.select_all();
    ed.nudge([10.0, 0.0]);
    ed.commit();
    ed.duplicate([0.0, 400.0]);
    ed.commit();
    let saved = a.save(&dir.file("b.excalidraw"));
    // the third is on something locked, which isn't selected
    assert_eq!(data(&saved), [&before[..], &before[..2]].concat());
    a.app.undo();
    a.app.undo();
    assert_eq!(data(&a.save(&dir.file("c.excalidraw"))), before);
}

#[test]
fn nothing_of_ours_gets_into_a_plain_drawing() {
    let dir = Folder::new();
    for name in ALL {
        let mut a = Plain::open(&fixture(name));
        assert!(!is_ours(&a.save(&dir.file("read.excalidraw"))), "{name}");
        let args = json!({ "nodes": [{ "id": "a", "label": "A" }, { "id": "b", "label": "B" }], "edges": [{ "from": "a", "to": "b", "label": "c" }] });
        a.app.do_for(&a.ctx, "create_diagram", &args, "Claude").unwrap();
        a.app.ed.select_all();
        a.app.ed.group_selected();
        a.app.ed.duplicate([20.0, 20.0]);
        a.app.ed.commit();
        let copied = a.app.ed.selection_scene().to_clipboard();
        assert!(!is_ours(&serde_json::from_str(&copied).unwrap()), "{name}");
        a.app.paste_text(&copied);
        a.app.ed.commit();
        assert!(!is_ours(&a.save(&dir.file("changed.excalidraw"))), "{name}");
    }
}

/// Tabs keep to themselves.
#[test]
fn another_tab_changes_nothing() {
    let dir = Folder::new();
    let mut a = Plain::open(&fixture("arrow"));
    let before = a.app.ed.scene.elements.clone();
    a.app.new_tab();
    a.app.paste_text("in the other one");
    a.app.ed.commit();
    a.app.open_path(&a.ctx, &fixture("image"));
    assert_eq!(a.app.tab_count(), 3);
    a.app.show_tab(0);
    assert_eq!(a.app.ed.scene.elements, before);
    assert!(!a.app.ed.is_dirty());
    let saved = a.save(&dir.file("a.excalidraw"));
    same_drawing(&normalized(&saved), &normalized(&json_at(&fixture("arrow"))), "arrow");
    assert_eq!(saved["files"], json!({}));
}

// ------------------------------------------------------------------ copy and undo

#[test]
fn copies_are_whole_and_of_their_own() {
    for name in ALL {
        let mut h = window(&fixture(name));
        let before = h.state().ed.scene.clone();
        key(&mut h, Key::A, CTRL);
        let chosen: Vec<_> = h.state().ed.selection_scene().elements;
        assert!(!chosen.is_empty());
        h.event(Event::Copy);
        h.step();
        let copied = h.output().platform_output.commands.iter().find_map(|c| match c {
            OutputCommand::CopyText(s) => Some(s.clone()),
            _ => None,
        });
        let copied = copied.expect("something was copied");
        let v: Value = serde_json::from_str(&copied).unwrap();
        assert_eq!(v["type"], "excalidraw/clipboard");
        assert!(v.get("appState").is_none());
        assert_eq!(v["files"].as_object().unwrap().len(), usize::from(name == "image"), "{name}: only what's used");

        // into another drawing, which has to get the pictures too
        h.state_mut().new_tab();
        h.run_steps(3);
        h.event(Event::PointerMoved(pos2(720.0, 420.0)));
        h.event(Event::Paste(copied));
        h.run_steps(3);
        let ed = &h.state().ed;
        let new = ed.elements();
        assert_eq!(new.len(), chosen.len(), "{name}");
        let id: BTreeMap<_, _> = chosen.iter().zip(new).map(|(a, b)| (a.id.clone(), b.id.clone())).collect();
        assert!(id.iter().all(|(a, b)| a != b), "{name}: other ids");
        let shift = [new[0].x - chosen[0].x, new[0].y - chosen[0].y];
        let mut groups = BTreeMap::new();
        for (a, b) in chosen.iter().zip(new) {
            // what has to differ, and nothing else
            let map = |i: &String| id[i].clone();
            let mut want = without_index(a);
            want.id = map(&a.id);
            want.frame_id = a.frame_id.as_ref().map(map);
            want.container_id = a.container_id.as_ref().map(map);
            for b in want.start_binding.iter_mut().chain(&mut want.end_binding) {
                b.element_id = map(&b.element_id);
            }
            want.bound_elements.iter_mut().flatten().for_each(|b| b.id = map(&b.id));
            assert_eq!(a.group_ids.len(), b.group_ids.len());
            for (g, n) in a.group_ids.iter().zip(&b.group_ids) {
                assert!(g != n && groups.entry(g.clone()).or_insert(n.clone()) == n, "{name}");
            }
            want.group_ids = b.group_ids.clone();
            assert!((b.x - a.x - shift[0]).abs() < 1e-6 && (b.y - a.y - shift[1]).abs() < 1e-6, "{name}: moved as one");
            (want.x, want.y) = (b.x, b.y);
            assert_eq!(b.version, a.version + 1);
            (want.version, want.version_nonce, want.updated) = (b.version, b.version_nonce, b.updated);
            assert_eq!(want, **b, "{name}");
        }
        for e in new.iter().filter(|e| e.kind == Kind::Image) {
            let f = e.file_id.as_ref().unwrap();
            assert_eq!(ed.scene.files[f].bytes().unwrap(), before.files[f].bytes().unwrap());
        }
        assert_eq!(ed.scene.background(), "#ffffff", "the background isn't pasted");

        // where they're from is as it was
        h.state_mut().show_tab(0);
        assert_eq!(h.state().ed.scene.elements, before.elements, "{name}");
        assert!(!h.state().ed.is_dirty());
    }
}

#[test]
fn a_copy_lets_go_of_what_isnt_copied() {
    let mut a = Plain::open(&fixture("arrow"));
    // on its own, not with what it's attached to
    let pays: Vec<_> = ["pays", "pays-label"].iter().map(|i| a.app.ed.get(i).unwrap().clone()).collect();
    let copied = Scene { elements: pays, ..Default::default() }.to_clipboard();
    a.app.paste_text(&copied);
    a.app.ed.commit();
    let new = &a.app.ed.elements()[6..];
    assert_eq!((new.len(), &new[0].kind, &new[1].kind), (2, &Kind::Arrow, &Kind::Text));
    assert!(new[0].start_binding.is_none() && new[0].end_binding.is_none());
    assert_eq!(new[1].container_id.as_ref(), Some(&new[0].id));
    assert_eq!(a.app.ed.get("shop").unwrap().bound_elements.as_ref().unwrap().len(), 2, "the shape has no new arrow");
}

#[test]
fn undo_brings_everything_back() {
    let dir = Folder::new();
    for name in ALL {
        let mut h = window(&fixture(name));
        let ctx = h.ctx.clone();
        let mut states = vec![h.state().ed.scene.clone()];
        let step = |h: &mut H, states: &mut Vec<Scene>, what: &str| {
            h.state_mut().ed.commit();
            let now = h.state().ed.scene.clone();
            let last = states.last().unwrap();
            assert!(now.elements != last.elements || now.background() != last.background(), "{name}: {what} did something");
            states.push(now);
        };
        key(&mut h, Key::A, CTRL);
        key(&mut h, Key::ArrowRight, Modifiers::NONE);
        step(&mut h, &mut states, "moving");
        key(&mut h, Key::D, CTRL);
        step(&mut h, &mut states, "duplicating");
        h.state_mut().ed.set_background("#ffc9c9");
        step(&mut h, &mut states, "another background");
        key(&mut h, Key::A, CTRL);
        key(&mut h, Key::Delete, Modifiers::NONE);
        step(&mut h, &mut states, "deleting");

        let is = |h: &H, s: &Scene, when: &str| {
            let now = &h.state().ed.scene;
            assert_eq!(now.elements, s.elements, "{name}: {when}");
            assert_eq!(now.app_state, s.app_state, "{name}: {when}");
        };
        for s in states.iter().rev().skip(1) {
            key(&mut h, Key::Z, CTRL);
            is(&h, s, "undo");
        }
        assert!(!h.state().ed.is_dirty() && !h.state().ed.can_undo(), "{name}: as it was opened");
        let file = dir.file(&format!("{name}.excalidraw"));
        assert!(h.state_mut().save_path(&ctx, &file));
        let original = json_at(&fixture(name));
        let saved = json_at(&file);
        same_drawing(&normalized(&saved), &expected(name, &original), name);
        assert_eq!(saved["files"], Value::Object(used_files(&original)), "{name}: with its pictures");
        for s in states.iter().skip(1) {
            key(&mut h, Key::Z, CTRL | Modifiers::SHIFT);
            is(&h, s, "redo");
        }
        assert!(!h.state().ed.can_redo());
    }
}

// ------------------------------------------------------------------ pictures

#[test]
fn drawn_again_it_looks_the_same() {
    let dir = Folder::new();
    for name in ALL {
        let mut h = window(&fixture(name));
        let first = picture(&mut h, name);
        let background = first.get_pixel(0, 0);
        let drawn = first.pixels().filter(|p| *p != background).count();
        assert!(drawn > 1000, "{name}: only {drawn} pixels");
        assert!(picture(&mut h, name) == first, "{name}: the next frame differs");
        h.state_mut().canvas.forget_shapes();
        assert!(picture(&mut h, name) == first, "{name}: rasterised again it differs");

        // gone and back
        key(&mut h, Key::A, CTRL);
        key(&mut h, Key::Delete, Modifiers::NONE);
        assert!(picture(&mut h, name) != first);
        key(&mut h, Key::Z, CTRL);
        h.state_mut().ed.selected.clear();
        assert!(picture(&mut h, name) == first, "{name}: undone it differs");

        // from the file it was saved to
        let ctx = h.ctx.clone();
        let file = dir.file(&format!("{name}.excalidraw"));
        assert!(h.state_mut().save_path(&ctx, &file));
        assert!(picture(&mut window(&file), name) == first, "{name}: reloaded it differs");
    }
}

fn pixels(png: &[u8]) -> image::RgbaImage {
    image::load_from_memory(png).unwrap().into_rgba8()
}

#[test]
fn exports_are_the_same_after_a_reload() {
    let dir = Folder::new();
    for name in ALL {
        let mut a = Plain::open(&fixture(name));
        let file = dir.file(&format!("{name}.excalidraw"));
        a.save(&file);
        let b = Plain::open(&file);
        let svg = a.app.export_svg().unwrap();
        let png = a.app.export_png().unwrap();
        let pdf = a.app.export_pages(false).unwrap();
        for other in [&a, &b] {
            assert!(other.app.export_svg().unwrap() == svg, "{name}");
            assert!(other.app.export_png().unwrap() == png, "{name}");
        }
        assert!(svg.starts_with("<svg ") && svg.trim_end().ends_with("</svg>") && !svg.contains("NaN"));
        assert!(pdf.starts_with(b"%PDF-") && pdf.windows(8).any(|w| w == b"/Count 1"), "{name}");
        assert_eq!(b.app.export_pages(false).unwrap().len(), pdf.len(), "{name}");

        // another program sees the same in the SVG, though this one can't show PNGs
        if name != "image" {
            let ours = pixels(&png);
            let tree = resvg::usvg::Tree::from_str(&svg, &Default::default(), &Default::default()).expect("valid SVG");
            let mut theirs = resvg::tiny_skia::Pixmap::new(ours.width(), ours.height()).unwrap();
            resvg::render(&tree, Default::default(), &mut theirs.as_mut());
            let theirs = theirs.data().as_chunks::<4>().0;
            let differs = |(a, b): &(&image::Rgba<u8>, &[u8; 4])| a.0.iter().zip(*b).any(|(x, y)| x.abs_diff(*y) > 60);
            let count = ours.pixels().zip(theirs).filter(differs).count();
            let share = count as f64 / theirs.len() as f64;
            assert!(share < 0.005, "{name}: {:.2}% of the pixels differ", share * 100.0);
        }

        // the drawing in the picture is the one in the file
        let s = &a.app.ed.scene;
        let whole = s.to_file();
        let svg = export::svg(&s.elements, &s.files, s.background(), &Settings::default(), Some(&whole)).unwrap();
        assert_eq!(embed::drawing(svg.as_bytes()).unwrap(), whole, "{name}");
        assert_eq!(embed::drawing(&embed::into_png(png, &whole)).unwrap(), whole, "{name}");
    }
}

#[test]
fn exports_have_what_was_drawn() {
    let near = |a: [u8; 4], b: [u8; 3]| a.iter().zip(b).all(|(a, b)| a.abs_diff(b) < 12);
    // the middle of what an element covers, in a PNG of twice the size
    let at = |a: &Plain, png: &image::RgbaImage, id: &str, dx: f64, dy: f64| {
        let s = &a.app.ed.scene;
        let cx = excalidraw_rs::raster::Context { dark: false, canvas: s.background(), files: &s.files, images: &a.app.canvas.images };
        let b = excalidraw_rs::raster::drawn_bounds(&s.elements, &cx).expand(Settings::default().padding);
        let e = a.app.ed.get(id).unwrap();
        let p = [e.x + e.width * dx - b.x1, e.y + e.height * dy - b.y1].map(|v| (v * Settings::default().scale) as u32);
        png.get_pixel(p[0], p[1]).0
    };
    let a = Plain::open(&fixture("image"));
    let png = pixels(&a.app.export_png().unwrap());
    // red on the left and blue on the right, and the second one is mirrored
    let (red, blue) = ([224, 49, 49], [25, 113, 194]);
    assert!(near(at(&a, &png, "photo", 0.2, 0.5), red) && near(at(&a, &png, "photo", 0.8, 0.5), blue));
    assert!(near(at(&a, &png, "mirrored", 0.2, 0.5), blue) && near(at(&a, &png, "mirrored", 0.8, 0.5), red));
    let data = |id: &str| a.app.ed.scene.files[id].data_url.clone();
    let svg = a.app.export_svg().unwrap();
    assert_eq!((svg.matches(&data("used")).count(), svg.matches(&data("unused")).count()), (2, 0));

    let a = Plain::open(&fixture("arrow"));
    let png = pixels(&a.app.export_png().unwrap());
    assert!(near(at(&a, &png, "shop", 0.15, 0.5), [165, 216, 255]));
    let label = |x: u32| png.enumerate_pixels().filter(|(i, _, p)| i / 200 == x && p.0[0] < 100).count();
    assert!(label(3) > 200, "the arrow's label is there");

    let a = Plain::open(&fixture("unknown"));
    let png = pixels(&a.app.export_png().unwrap());
    assert!(near(at(&a, &png, "noted", 0.5, 0.9), [208, 191, 255]));
    assert!(near(png.get_pixel(1, 1).0, [255, 249, 219]), "on its own background");
    assert!(a.app.export_svg().unwrap().contains("<a href=\"https://example.com/?a=1&amp;b=2\">"));

    // what's outside of the frame isn't on its page
    let a = Plain::open(&fixture("frame"));
    let pdf = String::from_utf8_lossy(&a.app.export_pages(false).unwrap()).into_owned();
    let page = pdf.split("/MediaBox [0 0 ").nth(1).unwrap().split(']').next().unwrap();
    let size: Vec<f64> = page.split(' ').map(|n| n.parse().unwrap()).collect();
    assert!((size[0] / size[1] - 350.0 / 180.0).abs() < 0.01, "{page}");
}

// ------------------------------------------------------------------ AI apps

/// Everything an AI app does with a plain drawing, as it's sent.
#[test]
fn ai_apps_leave_the_rest_alone() {
    let dir = Folder::new();
    for name in ALL {
        let file = dir.file(&format!("{name}.excalidraw"));
        std::fs::copy(fixture(name), &file).unwrap();
        let original = json_at(&file);
        let ctx = egui::Context::default();
        let mut app = App::new(&ctx, None, None);
        app.file_dialogs = false;
        let mut server = Server::new(|tool, args, client| app.do_for(&ctx, tool, args, client));
        let mut call = |tool: &str, args: Value| {
            let ask = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": args } });
            let v = server.handle(&ask.to_string()).unwrap()["result"].take();
            assert!(v["isError"].is_null(), "{name}, {tool}: {v}");
            let c = v["content"][0].clone();
            c["text"].as_str().map_or(c.clone(), |t| serde_json::from_str(t).unwrap())
        };

        let seen = call("open_drawing", json!({ "path": file }));
        assert_eq!((&seen["document"], &seen["unsaved_changes"]), (&json!(name), &json!(false)));
        let listed: Vec<_> = seen["elements"].as_array().unwrap().iter().map(|e| e["id"].as_str().unwrap()).collect();
        let labels = |id: &str| normalized(&original)[id].get("containerId").is_some();
        assert_eq!(listed, order(&original).into_iter().filter(|i| !labels(i)).collect::<Vec<_>>(), "{name}");
        let image = |v: &Value| base64::engine::general_purpose::STANDARD.decode(v["data"].as_str().unwrap()).unwrap();
        let before = image(&call("view_drawing", json!({})));
        assert!(pixels(&before).width() > 100);

        // reading isn't a change
        call("save_drawing", json!({}));
        same_drawing(&normalized(&json_at(&file)), &expected(name, &original), name);

        // one that's added, changed and taken away again
        call("add_elements", json!({ "elements": [{ "type": "rectangle", "id": "new", "x": 300, "y": 900, "text": "New" }] }));
        call("update_elements", json!({ "elements": [{ "id": "new", "x": 320, "text": "Newer" }] }));
        call("save_drawing", json!({}));
        let mut saved = normalized(&json_at(&file));
        let new = saved.remove("new").unwrap();
        let label = new["boundElements"][0]["id"].as_str().unwrap();
        assert_eq!(saved.remove(label).unwrap()["originalText"], "Newer");
        // the others are as they were
        same_drawing(&saved, &expected(name, &original), name);
        assert_eq!(json_at(&file)["appState"], original["appState"], "{name}");
        call("undo", json!({}));
        assert_eq!(call("get_drawing", json!({ "ids": ["new"] }))["elements"][0]["text"], "New");
        call("delete_elements", json!({ "ids": ["new"] }));
        assert!(image(&call("view_drawing", json!({}))) == before, "{name}: it looks as before");

        for format in ["svg", "png", "pdf"] {
            let path = dir.file(&format!("{name}.{format}"));
            assert_eq!(call("export_drawing", json!({ "path": path }))["format"], format);
            let start: &[u8] = match format {
                "svg" => b"<svg ",
                "png" => b"\x89PNG",
                _ => b"%PDF-",
            };
            assert!(std::fs::read(&path).unwrap().starts_with(start), "{name}.{format}");
        }
        call("save_drawing", json!({}));
        let saved = json_at(&file);
        same_drawing(&normalized(&saved), &expected(name, &original), name);
        assert_eq!(saved["files"], Value::Object(used_files(&original)), "{name}");
        assert!(!is_ours(&saved));
    }
}

/// How AI apps are told about what they find in a plain drawing.
#[test]
fn ai_apps_see_the_arrow_and_the_texts() {
    let read = |name: &str| {
        let mut a = Plain::open(&fixture(name));
        a.app.do_for(&a.ctx, "get_drawing", &json!({}), "Claude").unwrap()["elements"].take()
    };
    let v = read("arrow");
    assert_eq!(v[2], json!({ "id": "pays", "type": "arrow", "x": 485, "y": 345, "width": 410, "height": 0,
        "text": "Authorizes payment", "points": [[485, 345], [895, 345]], "from": "shop", "to": "bank" }));
    let v = read("direction");
    let original = json_at(&fixture("direction"));
    for i in 0..3 {
        assert_eq!(v[i]["text"], original["elements"][i]["originalText"]);
    }
    assert_eq!(v[3]["text"], original["elements"][4]["originalText"]);
    let v = read("frame");
    assert_eq!((&v[2]["type"], &v[2]["text"], &v[0]["frame"]), (&json!("frame"), &json!("Sketch"), &json!("frame")));
}

/// Texts that go both ways are the same after they're written again.
#[test]
fn mixed_directions_are_kept() {
    let dir = Folder::new();
    let mut a = Plain::open(&fixture("direction"));
    let rtl = |a: &Plain| ["hebrew", "arabic", "latin"].map(|i| a.app.ed.get(i).unwrap().direction());
    assert_eq!(rtl(&a), [None, Some(true), Some(false)]);
    let texts: Vec<_> = a.app.ed.elements().iter().filter(|e| e.is_text()).map(|e| (e.id.clone(), e.source_text().to_string())).collect();
    for (id, t) in &texts {
        a.app.ed.set_text(id, "x");
        a.app.ed.set_text(id, t);
    }
    a.app.ed.commit();
    let file = dir.file("a.excalidraw");
    a.save(&file);
    let b = Plain::open(&file);
    assert_eq!(rtl(&b), [None, Some(true), Some(false)]);
    for (id, t) in &texts {
        let e = b.app.ed.get(id).unwrap();
        assert_eq!(e.source_text(), t);
        assert_eq!(e.shown_text().split_whitespace().collect::<Vec<_>>(), t.split_whitespace().collect::<Vec<_>>(), "in the order it's read");
    }
}
