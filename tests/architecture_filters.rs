//! What's focused and hidden by tags, technologies, status and teams: on diagrams, in the viewer and while a flow is told.

mod support;
use excalidraw_rs::architecture::inventory::{self, Filter, Want};
use excalidraw_rs::architecture::overlay::{About, Facet, Overlay, Seen, facets, shown_on};
use egui::pos2;
use support::*;

fn example() -> H {
    let mut h = start_in(None, None);
    h.state_mut().open_example();
    h.run_steps(4);
    h
}

fn named(m: &Model, about: About, name: &str) -> Facet {
    let id = match about {
        About::Tag => m.tags.values().find(|t| t.name == name).map(|t| t.id.clone()),
        About::Technology => m.technologies.values().find(|t| t.name == name).map(|t| t.id.clone()),
        About::Team => m.teams.values().find(|t| t.name == name).map(|t| t.id.clone()),
        About::Status | About::Type | About::Relation => Some(name.into()),
    };
    Facet::new(about, &id.unwrap_or_else(|| panic!("there's no {name}")))
}

/// The names of what's hidden and dimmed on the diagram in front.
fn seen(h: &H, how: Seen) -> Vec<String> {
    let m = model(h);
    let d = h.state().diagram().unwrap();
    let all = h.state().seen_parts();
    let name = |p: &Id| match d.placements.get(p) {
        Some(p) => m.objects[&p.object].name.clone(),
        None => m.connections[&d.edges[p].connection].name.clone(),
    };
    let mut out: Vec<String> = all.iter().filter(|(_, s)| **s == how).map(|(p, _)| name(p)).collect();
    out.sort();
    out
}

/// How often a text is on the screen.
fn painted(h: &H, text: &str) -> usize {
    fn count(s: &egui::Shape, text: &str) -> usize {
        match s {
            egui::Shape::Text(t) => usize::from(t.galley.text() == text),
            egui::Shape::Vec(l) => l.iter().map(|s| count(s, text)).sum(),
            _ => 0,
        }
    }
    h.output().shapes.iter().map(|s| count(&s.shape, text)).sum()
}

/// T08: any of a category is enough, and every category has to fit.
#[test]
fn categories_are_combined() {
    let m = excalidraw_rs::architecture_ui::example().model;
    let f = |a, n| named(&m, a, n);
    let of = |o: &Overlay| {
        let mut l: Vec<&str> = m.objects.values().filter(|x| o.fits_object(&m, x)).map(|x| x.name.as_str()).collect();
        l.sort_unstable();
        l.join(", ")
    };
    let mut o = Overlay { focus: [f(About::Team, "Payments")].into(), ..Default::default() };
    assert_eq!(of(&o), "Bank, Order events, Orders API, Payment client, Receipts worker");
    o.toggle_focus(&f(About::Tag, "Card data"));
    assert_eq!(of(&o), "Bank, Payment client");
    o.toggle_focus(&f(About::Tag, "Critical"));
    assert_eq!(of(&o), "Bank, Orders API, Payment client", "one of the tags is enough");
    // what's hidden isn't focused
    o.toggle_hide(&f(About::Tag, "Critical"));
    assert_eq!((of(&o), o.hidden(&m).len()), ("Bank, Payment client".into(), 8), "with all that's in the shop");
    o.toggle_pin(&f(About::Team, "Payments"));
    o.keep_pinned();
    assert_eq!((o.focus.len(), o.hide.len()), (1, 0));
    o.toggle_focus(&f(About::Team, "Payments"));
    assert!(o == Overlay::default(), "without the pin");
    // whatever is deleted is let go of
    o.toggle_focus(&f(About::Team, "Payments"));
    o.mend(&Model { teams: Default::default(), ..m.clone() });
    assert!(o.is_empty());
}

/// T08: the numbers are the same in the tables and on a diagram that has the same objects.
#[test]
fn counts_agree_with_the_tables() {
    let m = excalidraw_rs::architecture_ui::example().model;
    let g = Graph::new(&m);
    let all = |o: &Overlay| o.count(&m, m.objects.keys(), m.connections.keys());
    let listed = facets(&m, m.objects.keys(), m.connections.keys());
    assert!(listed.len() > 10);
    for (f, n) in &listed {
        let mut table = Filter::default();
        match f.about {
            About::Tag => table.tag = Want::One(f.value.clone()),
            About::Technology => table.technology = Want::One(f.value.clone()),
            About::Team => table.team = Want::One(f.value.clone()),
            About::Type => table.subtype = serde_json::from_value(serde_json::json!(f.value)).ok(),
            About::Relation => table.relation = Want::One(f.value.clone()),
            About::Status => table.status = Some(if f.value == "live" { Status::Live } else { Status::Future }),
        }
        let o = Overlay { focus: [f.clone()].into(), ..Default::default() };
        assert_eq!(inventory::count(&m, &g, Kind::Object, &table), n.0, "{f:?}");
        assert_eq!(all(&o).0, n.0, "{f:?}");
        if f.about != About::Team {
            assert_eq!((inventory::count(&m, &g, Kind::Connection, &table), all(&o).1), (n.1, n.1), "{f:?}");
        }
    }
    let both = Overlay { focus: [Facet::status(Status::Future), named(&m, About::Team, "Payments")].into(), ..Default::default() };
    let table = Filter { status: Some(Status::Future), team: Want::One(named(&m, About::Team, "Payments").value), ..Default::default() };
    assert_eq!((all(&both).0, inventory::count(&m, &g, Kind::Object, &table)), (1, 1));
}

/// T08: future objects of a team are focused, a risk is hidden, and all of it is cleared. The project stays as it is.
#[test]
fn a_diagram_is_filtered() {
    let mut h = example();
    h.set_size(vec2(1500.0, 900.0));
    show(&mut h, "Inside the shop");
    let was = (model(&h), h.state().session().unwrap().state());
    push(&mut h, "Filters");
    assert!(h.query_by_label("All is shown. Objects: 6, connections: 5").is_some());
    shot(&mut h, "131-filters");
    push(&mut h, "Focus Future");
    push(&mut h, "Focus Payments");
    let away = pos2(1200.0, 850.0);
    h.hover_at(away);
    h.run_steps(3);
    assert!(h.query_by_label("What fits: objects 1, connections 0").is_some());
    let dimmed = seen(&h, Seen::Dimmed);
    assert!(!dimmed.contains(&"Receipts worker".to_string()) && dimmed.contains(&"Orders API".to_string()), "{dimmed:?}");
    push(&mut h, "Hide Single point of failure");
    h.hover_at(away);
    h.run_steps(3);
    assert_eq!(seen(&h, Seen::Hidden), ["Orders DB", "Reads and writes"], "no line is left to what's hidden");
    shot(&mut h, "132-focused-and-hidden");
    // it can't be clicked, or selected with the rest
    let p = placed(&h, "Inside the shop", "Orders DB").unwrap();
    let at = h.state().canvas.to_screen([p.x + p.width / 2.0, p.y + 20.0]);
    click(&mut h, at);
    assert!(h.state().ed.selected.is_empty());
    key(&mut h, Key::A, CTRL);
    assert!(!h.state().ed.selected.contains(&p.id) && h.state().ed.selected.len() > 3);
    press(&mut h, Key::Escape);
    // looking for it says why it isn't seen
    let id = object(&h, "Orders DB").id.clone();
    h.state_mut().show_where(Kind::Object, &id, None);
    h.run_steps(2);
    assert!(h.state().ed.selected.is_empty());
    push(&mut h, "Clear");
    h.hover_at(away);
    h.run_steps(3);
    assert!(h.state().seen_parts().is_empty() && h.state().ed.veil.is_empty());
    assert!((model(&h), h.state().session().unwrap().state()) == was, "nothing in the project changed");
    assert!(!h.state().can_undo());
    // pointing at one is enough to look
    let row = h.get_by_label("Focus React").rect().center();
    h.hover_at(row);
    h.run_steps(3);
    assert!(!seen(&h, Seen::Dimmed).contains(&"Web shop".to_string()) && seen(&h, Seen::Dimmed).len() > 4);
    h.hover_at(away);
    h.run_steps(3);
    assert!(h.state().seen_parts().is_empty());
}

/// T08 and T09: what's pinned stays on other diagrams and in the viewer, and the rest doesn't.
#[test]
fn pinned_filters_stay() {
    let mut h = example();
    h.set_size(vec2(1500.0, 900.0));
    show(&mut h, "Inside the shop");
    push(&mut h, "Filters");
    push(&mut h, "Focus Storefront");
    push(&mut h, "Hide Personal data");
    push(&mut h, "Keep Personal data on other diagrams");
    push(&mut h, "Close filters");
    assert!(h.query_by_label("Stop filtering by Storefront").is_some());
    shot(&mut h, "133-legend");
    show(&mut h, "Business");
    assert!(h.query_by_label("Stop filtering by Storefront").is_none());
    assert_eq!(seen(&h, Seen::Hidden), ["Buys things", "Mail service", "Sends receipts", "Shopper"]);
    h.state_mut().turn_to(Page::Viewer);
    h.run_steps(3);
    assert!(h.query_by_label("Stop filtering by Personal data").is_some());
    push(&mut h, "Open all");
    h.run_steps(2);
    let (db, api) = (painted(&h, "Orders DB"), painted(&h, "Orders API"));
    push(&mut h, "Filters");
    push(&mut h, "Focus Payments");
    h.hover_at(pos2(1300.0, 880.0));
    h.run_steps(3);
    // the tree at the side has them as well
    assert_eq!((painted(&h, "Orders DB"), painted(&h, "Orders API")), (db, api));
    assert!(db < api);
    shot(&mut h, "134-filtered-viewer");
    // the lines of something don't lead to what's hidden
    let api = object(&h, "Orders API").id.clone();
    h.state_mut().show_in_viewer(&api);
    h.run_steps(3);
    assert!(h.query_by_label_contains("Places orders").is_some());
    assert!(h.query_by_label_contains("Reads and writes").is_none());
    push(&mut h, "Clear");
    h.run_steps(2);
    assert!(h.query_by_label_contains("Reads and writes").is_some() && painted(&h, "Orders DB") > db);
    show(&mut h, "Inside the shop");
    assert!(h.state().seen_parts().is_empty());
}

/// W09: filters stay while a flow is told, it's said if they hide what a step is about, and that can be shown for now.
#[test]
fn filters_and_flows_go_together() {
    let mut h = example();
    h.set_size(vec2(1500.0, 900.0));
    show(&mut h, "Inside the shop");
    push(&mut h, "Filters");
    push(&mut h, "Hide Personal data");
    push(&mut h, "Focus Storefront");
    push(&mut h, "Close filters");
    let flow = model(&h).flows.values().find(|f| f.name == "Place an order").unwrap().clone();
    let was = h.state().architecture.filters.overlay.clone();
    h.state_mut().play_flow(&flow.id, None);
    h.run_steps(3);
    while h.state().told_step().unwrap().title != "Stores the order" {
        press(&mut h, Key::ArrowRight);
    }
    assert!(seen(&h, Seen::Hidden).contains(&"Orders DB".to_string()));
    assert!(h.query_by_label("Filters hide Orders DB").is_some());
    shot(&mut h, "135-a-step-is-hidden");
    push(&mut h, "Show what steps need");
    let hidden = seen(&h, Seen::Hidden);
    assert!(!hidden.contains(&"Orders DB".to_string()) && hidden.contains(&"Mail service".to_string()), "{hidden:?}");
    assert_eq!(h.state().architecture.filters.overlay, was);
    shot(&mut h, "136-shown-for-now");
    // whatever is done to them meanwhile
    h.state_mut().architecture.filters.overlay.clear();
    press(&mut h, Key::Escape);
    h.run_steps(2);
    assert!(!h.state().is_playing());
    assert_eq!(h.state().architecture.filters.overlay, was);
    assert!(seen(&h, Seen::Hidden).contains(&"Orders DB".to_string()));
    // through another diagram and back
    show(&mut h, "Business");
    push(&mut h, "Filters");
    push(&mut h, "Focus Card data");
    let was = h.state().architecture.filters.overlay.clone();
    let pay = model(&h).flows.values().find(|f| f.name == "Pay").unwrap().clone();
    h.state_mut().play_flow(&pay.id, Some(&pay.steps[3].id));
    h.run_steps(2);
    press(&mut h, Key::Enter);
    assert_eq!(h.state().diagram().unwrap().name, "Inside the shop");
    h.run_steps(2);
    press(&mut h, Key::Escape);
    h.run_steps(2);
    assert_eq!((h.state().diagram().unwrap().name.as_str(), &h.state().architecture.filters.overlay), ("Business", &was));
}

/// An object that's opened on the diagram hides what's in it along with itself.
#[test]
fn whatever_is_inside_is_hidden_too() {
    let m = excalidraw_rs::architecture_ui::example().model;
    let shop = m.objects.values().find(|o| o.name == "Shop").unwrap().clone();
    let o = Overlay { hide: [named(&m, About::Tag, "Critical")].into(), ..Default::default() };
    let hidden = o.hidden(&m);
    assert!(m.objects.values().filter(|x| x.parent.as_ref() == Some(&shop.id)).all(|x| hidden.contains(&x.id)));
    let d = m.diagrams.values().find(|d| d.name == "Business").unwrap();
    let (objects, connections) = shown_on(d);
    let on = o.on(&m, d);
    assert_eq!(on.values().filter(|s| **s == Seen::Hidden).count(), 1 + connections.len(), "all lines have an end at the shop");
    assert_eq!(o.count(&m, objects.iter(), connections.iter()), (3, 0));
}
