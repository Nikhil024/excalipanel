//! Where things are on the canvas, for tests that go by mouse and keyboard as people do. It's the same that the tests of the app itself
//! go by: what egui tells screen readers. Only there with the feature `browser-tests`.

use crate::app::App;
use crate::architecture::view::{self, Part};
use egui::accesskit::{Node, NodeId, Toggled, TreeUpdate};
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::HashMap;
use wasm_bindgen::prelude::*;

#[derive(Default)]
struct Seen {
    nodes: HashMap<NodeId, Node>,
    app: Value,
}

thread_local! {
    static SEEN: RefCell<Seen> = RefCell::default();
}

pub(crate) fn look(app: &mut App, output: &mut egui::FullOutput) {
    let (dots, unsent) = (output.pixels_per_point, app.unsent());
    let app = &*app;
    let corner = |r: egui::Rect| json!([r.left(), r.top(), r.width(), r.height()]);
    let part = |e: &crate::model::Element| match view::part(e) {
        Some(Part::Node { object, .. }) => json!({ "object": object }),
        Some(Part::Edge { connection, .. }) => json!({ "connection": connection }),
        _ => Value::Null,
    };
    let elements: Vec<Value> = app.ed.elements().iter().filter(|e| !e.is_deleted).map(|e| {
        let b = crate::shape::scene_bounds(e);
        let r = egui::Rect::from_two_pos(app.canvas.to_screen([b.x1, b.y1]), app.canvas.to_screen([b.x2, b.y2]));
        // a point that's on a line, as the middle of what's around it needn't be
        let on = Some(&e.points).filter(|p| p.len() > 1).map(|p| {
            let (a, b) = (p[(p.len() - 1) / 2], p[p.len().div_ceil(2).min(p.len() - 1)]);
            let at = app.canvas.to_screen([e.x + (a[0] + b[0]) / 2.0, e.y + (a[1] + b[1]) / 2.0]);
            json!([at.x, at.y])
        });
        json!({ "id": e.id, "kind": format!("{:?}", e.kind), "text": e.text, "part": part(e), "rect": corner(r), "on": on, "selected": app.ed.selected.contains(&e.id) })
    }).collect();
    let shared = app.shared();
    let now = json!({
        "elements": elements, "diagram": app.diagram().map(|d| d.name.clone()), "dots": dots, "zoom": app.canvas.zoom, "tool": format!("{:?}", app.tool),
        "canvas": corner(app.canvas.rect), "dark": app.prefs.dark, "view": app.view, "link": shared.map(|s| &s.link).or(app.board.as_ref().map(|b| &b.link)).map(|l| format!("{l:?}")),
        "board": app.board.as_ref().map(|b| b.info.name.clone()), "asks": App::page_may_ask(),
        "unsent": unsent, "aside": app.session().and_then(|s| s.mirror()).map(|m| m.aside.len()), "toast": app.toast.as_ref().map(|t| t.0.clone()),
        "here": shared.map(|s| &s.here).or(app.board.as_ref().map(|b| &b.here)).map(|h| h.values().map(|p| p.name.clone()).collect::<Vec<_>>()), "tabs": app.tab_count(), "home": app.at_home(),
        "writing": app.canvas.editing.is_some(), "page": app.page().map(|p| format!("{p:?}")), "over": app.architecture.sharing.over,
    });
    SEEN.with_borrow_mut(|s| {
        s.app = now;
        if let Some(TreeUpdate { nodes, tree, .. }) = output.platform_output.accesskit_update.take() {
            if tree.is_some() {
                s.nodes.clear();
            }
            s.nodes.extend(nodes);
        }
    });
}

/// All that can be read or clicked, and what the app shows.
#[wasm_bindgen]
pub fn seen() -> String {
    SEEN.with_borrow(|s| {
        let nodes: Vec<Value> = s.nodes.values().filter_map(|n| {
            let r = n.bounds()?;
            Some(json!({
                "role": format!("{:?}", n.role()), "label": n.label(), "value": n.value(), "rect": [r.x0, r.y0, r.x1 - r.x0, r.y1 - r.y0],
                "off": n.is_disabled(), "on": n.toggled() == Some(Toggled::True) || n.is_selected() == Some(true),
            }))
        }).collect();
        json!({ "nodes": nodes, "app": s.app }).to_string()
    })
}
