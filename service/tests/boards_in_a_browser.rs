//! The pages about boards (D10) and about what teams may do (D13), in a real browser, with a real server. It needs node with Playwright and
//! Chromium, so it only runs when asked:
//!
//!     cargo test -p excalipanel-service --test boards_in_a_browser -- --ignored
//!
//! `EXCALIPANEL_SHOTS=<folder>` has pictures made. Drawing on a board in a browser is tried in `editing_in_a_browser.rs`.

mod support;
use excalidraw_rs::architecture::Project;
use excalidraw_rs::editor::Editor;
use excalidraw_rs::model::{Kind, new_id};
use serde_json::{Value, json};
use std::path::Path;
use std::process::Command;
use support::{Server, folder};

/// Boxes with these words in a row, with arrows from each to the next.
fn drawing(words: &[&str]) -> Value {
    let mut ed = Editor::default();
    for (i, w) in words.iter().enumerate() {
        let mut e = ed.new_element([Kind::Rectangle, Kind::Ellipse, Kind::Diamond, Kind::StickyNote][i % 4].clone(), [i as f64 * 260.0, (i % 2) as f64 * 130.0]);
        (e.width, e.height, e.background_color) = (200.0, 110.0, ["#a5d8ff", "#b2f2bb", "#ffec99", "#fff3bf"][i % 4].into());
        let id = ed.add(e);
        let label = ed.ensure_label(&id).unwrap();
        ed.set_text(&label, w);
        if i > 0 {
            let from = [i as f64 * 260.0 - 58.0, ((i + 1) % 2) as f64 * 130.0 + 55.0];
            let mut a = ed.new_element(Kind::Arrow, from);
            a.points = vec![[0.0, 0.0], [56.0, if i % 2 == 1 { 120.0 } else { -120.0 }]];
            (a.width, a.height) = (56.0, 120.0);
            ed.add(a);
        }
    }
    serde_json::from_str(&ed.scene.to_file()).unwrap()
}

#[test]
#[ignore = "needs a browser"]
fn boards_and_teams_on_the_pages() {
    let s = Server::start("boards-pages");
    let [ann, ben, cleo, eve] = ["Ann", "Ben", "Cleo", "Eve"].map(|n| s.browser_user(n));
    let o = ann.organization("Acme");
    let at = format!("/organizations/{o}");
    ann.send("PATCH", &at, Some(json!({ "settings": { "links": true, "editorsShare": true } }))).ok();
    s.join(&o, &ben, "editor", "edit");
    s.join(&o, &cleo, "viewer", "view");
    s.join(&o, &eve, "editor", "view");
    let team = ann.send("POST", &format!("{at}/teams"), Some(json!({ "name": "Orders", "color": "#1971c2" }))).ok()["id"].as_str().unwrap().to_string();
    ann.send("PUT", &format!("{at}/teams/{team}/members/{}", eve.id), None);
    let l = ann.publish(&o, &Project::parse(include_str!("../../assets/architecture/checkout.excalipanel")).unwrap());
    let board = |v: Value| {
        let mut b = json!({ "request": new_id() });
        v.as_object().unwrap().iter().for_each(|(k, x)| b[k] = x.clone());
        ben.send("POST", &format!("{at}/boards"), Some(b)).ok()["id"].as_str().unwrap().to_string()
    };
    let b = board(json!({ "name": "Checkout workshop", "folder": "Workshops", "drawing": drawing(&["Order", "Pay by card", "Was it paid?", "Ask the bank again"]) }));
    board(json!({ "name": "What could go wrong", "folder": "Workshops", "landscape": l, "drawing": drawing(&["Bank is down", "Paid twice"]) }));
    board(json!({ "name": "Sketches" }));
    let link = ben.send("POST", &format!("/boards/{b}/links"), Some(json!({ "name": "For everybody in the workshop" }))).ok()["address"].clone();
    let input = json!({ "address": s.address, "organization": o, "landscape": l, "board": b, "link": link, "ann": ann.token, "ben": ben.token, "cleo": cleo.token });
    let file = folder("boards-input").join("input.json");
    std::fs::write(&file, input.to_string()).unwrap();
    let mut r = Command::new("node");
    r.arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/browser/boards.cjs")).arg(&file);
    if let Some(d) = std::env::var_os("EXCALIPANEL_SHOTS") {
        r.arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(d));
    }
    assert!(r.status().unwrap().success(), "see above");
}
