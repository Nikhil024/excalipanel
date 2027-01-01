//! Boards in the real app, worked with mouse and keyboard, with the real server and people on both sides of it (D10).

#[path = "../../tests/support/mod.rs"]
mod app;
mod desk;
mod support;
use app::{H, Queryable, start_in, vec2};
use desk::{at_a_computer, sign_in, team, until};
use egui_kittest::kittest::NodeT;
use excalidraw_rs::app::{Dialog, Tool};
use excalidraw_rs::architecture_ui::ArchitectureDialog;
use excalidraw_rs::architecture_ui::sharing::Link;
use excalidraw_rs::board::mirror::{Whole, in_order};
use excalidraw_rs::board::reference::{Now, Reference, reference};
use excalidraw_rs::model::{Element, Kind, new_id};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::{Duration, Instant};
use support::{User, folder};

fn board(u: &User, o: &str, more: Value) -> String {
    let mut v = json!({ "request": new_id(), "name": "Ideas" });
    more.as_object().unwrap().iter().for_each(|(k, x)| v[k] = x.clone());
    u.send("POST", &format!("/organizations/{o}/boards"), Some(v)).ok()["id"].as_str().unwrap().into()
}

fn quiet(h: &H) -> bool {
    let s = h.state();
    let Some(b) = &s.board else { return false };
    b.link == Link::Online && !b.mirror.flying && b.mirror.is_sent(&s.ed)
}

fn open(h: &mut H, address: &str, b: &str) {
    let ctx = h.ctx.clone();
    h.state_mut().open_board(&ctx, address, b);
    until(h, "the board", quiet);
    h.state_mut().dialog = None;
    h.run_steps(3);
}

fn drawn(u: &User, b: &str) -> Vec<Arc<Element>> {
    let w: Whole = serde_json::from_value(u.get(&format!("/boards/{b}/drawing")).ok()).unwrap();
    in_order(&w.elements)
}

fn words(h: &H) -> Vec<String> {
    let mut all: Vec<String> = h.state().ed.elements().iter().filter(|e| e.is_text()).map(|e| e.source_text().to_string()).collect();
    all.sort();
    all
}

/// Draws a box with the mouse, and writes into it if there are words.
fn draw(h: &mut H, from: (f32, f32), text: &str) -> String {
    h.state_mut().set_tool(Tool::Rectangle);
    h.step();
    app::drag(h, egui::pos2(from.0, from.1), egui::pos2(from.0 + 170.0, from.1 + 90.0));
    h.run_steps(2);
    let id = h.state().ed.selected.iter().next().unwrap().clone();
    if !text.is_empty() {
        app::pause(h);
        app::press(h, egui::Key::Enter);
        app::write(h, text);
        h.run_steps(2);
        app::press(h, egui::Key::Escape);
        app::press(h, egui::Key::Escape);
    }
    h.run_steps(2);
    id
}

fn all(h: &H) -> Vec<(String, f64, f64, String)> {
    h.state().ed.elements().iter().map(|e| (e.id.clone(), e.x, e.y, e.source_text().to_string())).collect()
}

#[test]
fn two_people_draw_on_one_board() {
    let t = team("boards");
    let b = board(&t.ben, &t.o, json!({ "name": "Checkout workshop", "folder": "Workshops" }));
    let (mut ann, mut ben) = (at_a_computer(&t.s, "Ann", None), at_a_computer(&t.s, "Ben", None));
    open(&mut ann, &t.s.address, &b);
    open(&mut ben, &t.s.address, &b);
    assert_eq!(ann.state().tab_name(ann.state().front_tab()), "Checkout workshop");
    assert!(!ann.state().tab_is_dirty(ann.state().front_tab()));
    let pay = draw(&mut ann, (420.0, 260.0), "Pay");
    until(&mut ann, "being sent", quiet);
    let begun = Instant::now();
    until(&mut ben, "Ann's box", |h| words(h) == ["Pay"]);
    assert!(begun.elapsed() < Duration::from_secs(1), "{:?}", begun.elapsed());
    // Ben writes while Ann moves hers. What she does is there although he isn't done
    ben.state_mut().set_tool(Tool::Text);
    ben.step();
    app::click(&mut ben, egui::pos2(900.0, 300.0));
    app::write(&mut ben, "What if it fails?");
    ben.run_steps(2);
    let before = ann.state().ed.get(&pay).unwrap().x;
    app::pause(&mut ann);
    app::drag(&mut ann, egui::pos2(421.0, 300.0), egui::pos2(481.0, 360.0));
    until(&mut ann, "being sent", quiet);
    until(&mut ben, "the move while he writes", |h| h.state().ed.get(&pay).unwrap().x > before + 20.0);
    assert!(ben.state().canvas.editing.is_some());
    assert_eq!(drawn(&t.ann, &b).len(), 2, "what isn't written yet isn't on the board");
    app::press(&mut ben, egui::Key::Escape);
    until(&mut ben, "being sent", quiet);
    until(&mut ann, "Ben's words", |h| words(h) == ["Pay", "What if it fails?"]);
    // Ann takes back her move. His stays
    app::undo(&mut ann);
    until(&mut ann, "being sent", quiet);
    until(&mut ben, "the move taken back", |h| h.state().ed.get(&pay).unwrap().x == before);
    assert_eq!((all(&ann), words(&ann).len()), (all(&ben), 2));
    // where others are
    ben.event(egui::Event::PointerMoved(egui::pos2(760.0, 470.0)));
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(15));
        ben.step();
    }
    draw(&mut ben, (700.0, 420.0), "Ask the bank again");
    until(&mut ben, "being sent", quiet);
    draw(&mut ann, (420.0, 520.0), "Order");
    until(&mut ann, "Ben", |h| h.state().board.as_ref().unwrap().here.values().any(|p| p.name == "Ben" && p.point.is_some()) && words(h).len() == 4);
    until(&mut ann, "being sent", quiet);
    ann.state_mut().ed.selected.clear();
    ann.state_mut().set_tool(Tool::Select);
    ann.run_steps(4);
    app::shot(&mut ann, "870-two-on-a-board");
    ann.state_mut().toggle_dark();
    ann.run_steps(4);
    app::shot(&mut ann, "871-two-on-a-board-dark");
    ann.state_mut().toggle_dark();
    app::push(&mut ann, "Ben is here");
    // saving says that there's nothing to save, and a copy is a file that leads nowhere
    let ctx = ann.ctx.clone();
    ann.state_mut().save(&ctx);
    assert!(ann.state().toast.as_ref().unwrap().0.contains("keeps each change by itself"));
    let file = folder("board-copy").join("copy.excalidraw");
    assert!(ann.state_mut().save_path(&ctx, &file));
    assert!(ann.state().board.is_some() && std::fs::read_to_string(&file).unwrap().contains("Ask the bank again"));
    drop(ben);
    until(&mut ann, "Ben gone", |h| h.state().board.as_ref().unwrap().here.is_empty());
}

#[test]
fn a_board_without_a_connection() {
    let t = team("boards-offline");
    let b = board(&t.ben, &t.o, json!({}));
    let data = folder("boards-offline-app");
    let mut ann = at_a_computer(&t.s, "Ann", Some(data.clone()));
    open(&mut ann, &t.s.address, &b);
    let one = draw(&mut ann, (420.0, 260.0), "One");
    until(&mut ann, "being sent", quiet);
    std::thread::sleep(Duration::from_millis(800));
    ann.run_steps(3);
    t.s.wire.cut();
    until(&mut ann, "being offline", |h| matches!(h.state().board.as_ref().unwrap().link, Link::Offline(_)));
    draw(&mut ann, (700.0, 260.0), "Without a connection");
    ann.run_steps(3);
    assert!(ann.query_by_label_contains("Not connected, unsent: 2").is_some());
    app::shot(&mut ann, "874-not-connected");
    std::thread::sleep(Duration::from_millis(800));
    ann.run_steps(3);
    app::leave(&mut ann);
    drop(ann);
    // Ben writes on the same box, and deletes nothing of hers
    t.s.wire.mend();
    let mut ben = at_a_computer(&t.s, "Ben", None);
    open(&mut ben, &t.s.address, &b);
    ben.state_mut().ed.selected = [one.clone()].into();
    app::press(&mut ben, egui::Key::Enter);
    app::write(&mut ben, "Ben's");
    app::press(&mut ben, egui::Key::Escape);
    until(&mut ben, "being sent", quiet);
    // the app starts again without a connection, and all of it is there
    let mut ann = start_in(Some(data), None);
    ann.set_size(vec2(1500.0, 900.0));
    sign_in(&mut ann, &t.s, "Ann");
    t.s.wire.cut();
    let ctx = ann.ctx.clone();
    ann.state_mut().open_board(&ctx, &t.s.address, &b);
    ann.run_steps(3);
    assert_eq!(words(&ann), ["One", "Without a connection"]);
    t.s.wire.mend();
    ann.state_mut().connect_now();
    until(&mut ann, "being back", quiet);
    until(&mut ben, "what Ann did", |h| words(h).contains(&"Without a connection".to_string()));
    assert_eq!(all(&ann), all(&ben));
    assert!(ann.state().home.open || ann.state().tab_count() == 1, "nothing of it came back as a drawing of her own");
}

/// An image that was put on a board without a connection is sent once there's one, also if the app was closed in between.
#[test]
fn an_image_without_a_connection() {
    let t = team("boards-offline-image");
    let b = board(&t.ben, &t.o, json!({}));
    let data = folder("boards-offline-image-app");
    let mut ann = at_a_computer(&t.s, "Ann", Some(data.clone()));
    open(&mut ann, &t.s.address, &b);
    t.s.wire.cut();
    until(&mut ann, "being offline", |h| matches!(h.state().board.as_ref().unwrap().link, Link::Offline(_)));
    let file = data.join("dots.png");
    image::RgbaImage::from_pixel(20, 20, image::Rgba([200, 30, 30, 255])).save(&file).unwrap();
    let ctx = ann.ctx.clone();
    ann.state_mut().insert_image_file(&ctx, &file, [300.0, 300.0]);
    ann.run_steps(3);
    std::thread::sleep(Duration::from_millis(800));
    ann.run_steps(3);
    app::leave(&mut ann);
    drop(ann);
    t.s.wire.mend();
    let mut ann = start_in(Some(data), None);
    sign_in(&mut ann, &t.s, "Ann");
    open(&mut ann, &t.s.address, &b);
    assert_eq!((ann.state().tab_count(), ann.state().ed.elements().len()), (1, 1), "{:?}", ann.state().toast);
    // it's taken away, which the server forgets it by, and had back
    let id = drawn(&t.ben, &b)[0].file_id.clone().unwrap();
    assert_eq!(t.ben.get(&format!("/boards/{b}/images/{id}")).status, 200);
    ann.state_mut().ed.select_all();
    ann.state_mut().ed.delete_selected();
    until(&mut ann, "its end", |h| quiet(h) && h.state().ed.elements().is_empty());
    t.s.s.store.db().execute("DELETE FROM board_images", []).unwrap();
    ann.state_mut().ed.undo();
    until(&mut ann, "it being back", |h| quiet(h) && h.state().ed.elements().len() == 1);
    assert_eq!(ann.state().tab_count(), 1, "{:?}", ann.state().toast);
    assert_eq!(t.ben.get(&format!("/boards/{b}/images/{id}")).status, 200);
}

/// What somebody is writing when they may not change the board any more isn't lost either.
#[test]
fn a_text_that_cant_be_sent_any_more() {
    let t = team("boards-writing");
    let b = board(&t.ann, &t.o, json!({}));
    let mut ben = at_a_computer(&t.s, "Ben", None);
    open(&mut ben, &t.s.address, &b);
    let one = draw(&mut ben, (420.0, 260.0), "One");
    until(&mut ben, "being sent", quiet);
    ben.state_mut().ed.selected = [one].into();
    app::press(&mut ben, egui::Key::Enter);
    app::write(&mut ben, " and more");
    ben.run_steps(2);
    assert!(ben.state().canvas.editing.is_some());
    t.ann.send("PUT", &format!("/boards/{b}/access"), Some(json!({ "people": { &t.ben.id: "view" } }))).ok();
    until(&mut ben, "being told", |h| !h.state().board.as_ref().is_none_or(|b| b.info.may("change")) || h.state().tab_count() == 2);
    app::press(&mut ben, egui::Key::Escape);
    until(&mut ben, "a drawing of his own", |h| h.state().tab_count() == 2 && h.state().board.is_none());
    assert!(words(&ben).iter().any(|w| w.contains("and more")), "{:?}", words(&ben));
    // the same if it's gone altogether
    let b = board(&t.ann, &t.o, json!({}));
    open(&mut ben, &t.s.address, &b);
    let one = draw(&mut ben, (420.0, 260.0), "Two");
    until(&mut ben, "being sent", quiet);
    ben.state_mut().ed.selected = [one].into();
    app::press(&mut ben, egui::Key::Enter);
    app::write(&mut ben, " and still more");
    ben.run_steps(2);
    t.ann.send("DELETE", &format!("/boards/{b}"), None);
    until(&mut ben, "its end", |h| h.state().tab_count() == 3 || h.state().board.is_none() && words(h).iter().any(|w| w.contains("still more")));
    until(&mut ben, "a drawing of his own", |h| h.state().board.is_none() && words(h).iter().any(|w| w.contains("still more")));
}

/// What somebody did on a board and couldn't send isn't shown to whoever signs in at the same computer after them.
#[test]
fn somebody_else_at_the_same_computer() {
    let t = team("boards-another");
    let b = board(&t.ann, &t.o, json!({ "closed": true }));
    let mut h = at_a_computer(&t.s, "Ann", None);
    open(&mut h, &t.s.address, &b);
    t.s.wire.cut();
    until(&mut h, "being offline", |h| matches!(h.state().board.as_ref().unwrap().link, Link::Offline(_)));
    draw(&mut h, (420.0, 260.0), "Only for Ann");
    t.s.wire.mend();
    sign_in(&mut h, &t.s, "Ben");
    h.run_steps(5);
    assert_eq!((h.state().board.is_none(), words(&h), h.state().tab_count()), (true, vec![], 0));
}

/// Whoever may only look finds nothing to draw with, and what they did meanwhile is theirs.
#[test]
fn what_cant_be_sent_any_more() {
    let t = team("boards-rights");
    let b = board(&t.ann, &t.o, json!({}));
    let mut ben = at_a_computer(&t.s, "Ben", None);
    open(&mut ben, &t.s.address, &b);
    draw(&mut ben, (420.0, 260.0), "Before");
    until(&mut ben, "being sent", quiet);
    t.s.wire.cut();
    until(&mut ben, "being offline", |h| matches!(h.state().board.as_ref().unwrap().link, Link::Offline(_)));
    draw(&mut ben, (700.0, 260.0), "Too late");
    t.s.wire.mend();
    t.ann.send("PUT", &format!("/boards/{b}/access"), Some(json!({ "people": { &t.ben.id: "view" } }))).ok();
    ben.state_mut().connect_now();
    until(&mut ben, "a drawing of his own", |h| h.state().tab_count() == 2 && h.state().board.is_none());
    assert_eq!(words(&ben), ["Before", "Too late"]);
    assert!(ben.state().tab_is_dirty(ben.state().front_tab()));
    ben.state_mut().show_tab(0);
    ben.run_steps(3);
    assert_eq!(words(&ben), ["Before"]);
    assert!(ben.state().view && ben.query_by_label_contains("Only to look at").is_some());
    app::shot(&mut ben, "875-only-to-look");
    // it's deleted, and closed here
    t.ann.send("DELETE", &format!("/boards/{b}"), None);
    until(&mut ben, "its end", |h| h.state().tab_count() == 1);
    assert!(ben.state().board.is_none());
    assert!(drawn(&t.ann, &board(&t.ann, &t.o, json!({}))).is_empty());
}

#[test]
fn boards_are_listed_made_and_had_back() {
    let t = team("boards-list");
    let shapes = |words: &[&str]| -> Value {
        let mut ed = excalidraw_rs::editor::Editor::default();
        for (i, w) in words.iter().enumerate() {
            let mut e = ed.new_element([Kind::Rectangle, Kind::Ellipse, Kind::Diamond][i % 3].clone(), [i as f64 * 230.0, (i % 2) as f64 * 120.0]);
            (e.width, e.height, e.background_color) = (190.0, 100.0, ["#a5d8ff", "#b2f2bb", "#ffec99"][i % 3].into());
            let id = ed.add(e);
            let label = ed.ensure_label(&id).unwrap();
            ed.set_text(&label, w);
        }
        serde_json::from_str(&ed.scene.to_file()).unwrap()
    };
    board(&t.ben, &t.o, json!({ "name": "Checkout workshop", "folder": "Workshops", "drawing": shapes(&["Order", "Pay", "Ship"]) }));
    board(&t.ann, &t.o, json!({ "name": "What could go wrong", "folder": "Workshops", "landscape": t.l, "drawing": shapes(&["Bank is down", "Twice"]) }));
    board(&t.ben, &t.o, json!({ "name": "Sketches" }));
    let old = board(&t.ben, &t.o, json!({ "name": "Old one" }));
    t.ben.send("DELETE", &format!("/boards/{old}"), None);
    let mut ben = at_a_computer(&t.s, "Ben", None);
    // the drawing that he has open goes onto a new one
    ben.state_mut().dialog = None;
    ben.state_mut().new_tab();
    ben.run_steps(2);
    draw(&mut ben, (420.0, 260.0), "Mine");
    let ctx = ben.ctx.clone();
    ben.state_mut().ask_boards(&ctx);
    until(&mut ben, "the list", |h| h.query_by_label("Checkout workshop").is_some());
    for _ in 0..60 {
        std::thread::sleep(Duration::from_millis(20));
        ben.step();
    }
    app::shot(&mut ben, "872-the-list");
    assert!(ben.query_by_label("Old one").is_none());
    app::push(&mut ben, "New board…");
    ben.run_steps(3);
    app::retype(&mut ben, "Name", "From my drawing");
    app::shot(&mut ben, "877-a-new-board");
    app::push(&mut ben, "Create");
    until(&mut ben, "the new board", quiet);
    assert_eq!((words(&ben), ben.state().tab_count()), (vec!["Mine".to_string()], 2));
    // renamed by the menu, which others see too
    app::push(&mut ben, "What to do with this board");
    ben.run_steps(2);
    app::shot(&mut ben, "878-what-to-do");
    app::push(&mut ben, "Name and folder…");
    ben.run_steps(3);
    app::retype(&mut ben, "Name", "From Ben");
    app::push(&mut ben, "Save");
    until(&mut ben, "the new name", |h| h.state().board.as_ref().unwrap().info.name == "From Ben" && h.state().dialog.is_none());
    // what was deleted is had back
    ben.state_mut().ask_boards(&ctx);
    until(&mut ben, "the list", |h| h.query_by_label("Show those that were deleted").is_some() && h.query_by_label("Sketches").is_some());
    settled(&mut ben);
    app::push(&mut ben, "Show those that were deleted");
    until(&mut ben, "the deleted one", |h| h.query_by_label("Have Old one back").is_some());
    app::push(&mut ben, "Have Old one back");
    until(&mut ben, "nothing deleted", |h| h.query_by_label("Have Old one back").is_none() && h.state().dialog.is_some());
    assert_eq!(t.ben.get(&format!("/boards/{old}")).status, 200);
}

/// A window finds its place in the middle first.
fn settled(h: &mut H) {
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(10));
        h.step();
    }
}

/// An object of a landscape on a board, and a board that becomes objects of one.
#[test]
fn from_a_landscape_and_into_one() {
    let t = team("boards-objects");
    let b = board(&t.ben, &t.o, json!({ "landscape": t.l, "name": "Next year" }));
    let mut ben = at_a_computer(&t.s, "Ben", None);
    open(&mut ben, &t.s.address, &b);
    let shop = support::id(&t.ann.open(&t.l).p.model, "Shop");
    app::push(&mut ben, "What to do with this board");
    ben.run_steps(2);
    app::push(&mut ben, "Put an object of a landscape on it…");
    settled(&mut ben);
    app::retype(&mut ben, "Part of its name", "shop");
    until(&mut ben, "the shop", |h| h.query_all_by_label_contains("Shop, ").next().is_some());
    app::shot(&mut ben, "879-which-object");
    let label = ben.query_all_by_label_contains("Shop, ").next().unwrap().accesskit_node().label().unwrap();
    app::push(&mut ben, &label);
    let r = Reference { landscape: t.l.clone(), object: shop.clone() };
    let name = |h: &H| h.state().board.as_ref().unwrap().names.get(&r).cloned();
    until(&mut ben, "its name", |h| matches!(name(h), Some(Now::There { .. })) && quiet(h));
    assert!(drawn(&t.ann, &b).iter().any(|e| reference(e).as_ref() == Some(&r)));
    // it's as it's called now, and says so once it's gone
    let missing = Reference { landscape: t.l.clone(), object: "never".into() };
    let hidden = Reference { landscape: "elsewhere".into(), object: "x".into() };
    for (x, y, r) in [(-340.0, 160.0, &missing), (120.0, 160.0, &hidden)] {
        ben.state_mut().put_reference(r, Now::Hidden);
        let id = ben.state().ed.selected.iter().next().unwrap().clone();
        ben.state_mut().ed.edit(&id, |e| (e.x, e.y) = (e.x + x, e.y + y));
    }
    ben.run_steps(2);
    t.ann.open(&t.l).does(support::rename(&shop, "Store")).ok();
    t.ann.send("PATCH", &format!("/boards/{b}"), Some(json!({ "folder": "Plans" }))).ok();
    until(&mut ben, "the new name", |h| matches!(name(h), Some(Now::There { name, .. }) if name == "Store"));
    until(&mut ben, "what's gone", |h| matches!(h.state().board.as_ref().unwrap().names.get(&missing), Some(Now::Gone { .. })));
    let at = ben.state().ed.elements().iter().find(|e| reference(e).as_ref() == Some(&r)).unwrap().clone();
    ben.state_mut().ed.selected = [at.id.clone()].into();
    ben.run_steps(3);
    app::shot(&mut ben, "873-objects");
    // a file has it as it's called, and leads nowhere
    let file = ben.state().scope_of(false).to_file();
    assert!(file.contains("Store") && !file.contains(&t.l));
    app::push(&mut ben, "Go to it");
    until(&mut ben, "the landscape", |h| h.state().shared().is_some() && h.state().selected_object().is_some_and(|o| o.id == shop));
    // back on the board, another box with an arrow from the shop
    ben.state_mut().show_tab(0);
    ben.run_steps(2);
    let new = draw(&mut ben, (1000.0, 300.0), "Loyalty points");
    let (from, to) = (ben.state().ed.get(&at.id).unwrap().clone(), ben.state().ed.get(&new).unwrap().clone());
    ben.state_mut().set_tool(Tool::Arrow);
    ben.step();
    let (p, q) = (ben.state().canvas.to_screen([from.x + from.width - 4.0, from.y + 45.0]), ben.state().canvas.to_screen([to.x + 4.0, to.y + 45.0]));
    app::drag(&mut ben, p, q);
    until(&mut ben, "being sent", quiet);
    app::push(&mut ben, "What to do with this board");
    ben.run_steps(2);
    app::push(&mut ben, "Make objects of what's drawn…");
    until(&mut ben, "the landscapes", |h| h.query_by_label("Checkout example").is_some());
    app::push(&mut ben, "Checkout example");
    until(&mut ben, "what they stand for", |h| matches!(h.state().dialog, Some(Dialog::Architecture(ArchitectureDialog::Shapes(_)))));
    app::shot(&mut ben, "876-what-they-stand-for");
    let Some(Dialog::Architecture(ArchitectureDialog::Shapes(s))) = &ben.state().dialog else { unreachable!() };
    assert!(s.found.iter().any(|c| c.was.as_ref() == Some(&shop)) && s.found.iter().any(|c| c.text == "Loyalty points"), "{:?}", s.found);
    app::push(&mut ben, "All new objects");
    // the one that's known stays that one
    let Some(Dialog::Architecture(ArchitectureDialog::Shapes(s))) = &ben.state().dialog else { unreachable!() };
    assert!(s.choices.values().any(|c| *c == excalidraw_rs::architecture::Choice::Known(shop.clone())));
    ben.run_steps(2);
    app::push(&mut ben, "Make objects");
    until(&mut ben, "being sent", desk::is_quiet);
    let m = t.ann.open(&t.l).p.model;
    let points = support::id(&m, "Loyalty points");
    assert!(m.connections.values().any(|c| [&c.from, &c.to] == [&shop, &points]), "the arrow is a connection");
    assert!(drawn(&t.ann, &b).len() >= 4, "the board stays as it is");
    // and from the other side
    let (ctx, before) = (ben.ctx.clone(), ben.state().ed.elements().len());
    ben.state_mut().bring_board(&ctx, &t.s.address, &t.l, &b);
    until(&mut ben, "what they stand for", |h| matches!(h.state().dialog, Some(Dialog::Architecture(ArchitectureDialog::Shapes(_)))));
    assert!(ben.state().ed.elements().len() > before);
}
