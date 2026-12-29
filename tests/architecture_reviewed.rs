//! Mistakes that a review of phase 1 found, so that they don't come back.

mod support;
use excalidraw_rs::architecture::flows::{self, Mend};
use excalidraw_rs::architecture::picture::{Shown, picture};
use excalidraw_rs::architecture::report::report;
use excalidraw_rs::architecture::{Effect, Known, convert, copied_into, copy_of, dependencies_json, objects_csv, read_import, redacted, retarget, tried};
use excalidraw_rs::architecture_ui::example;
use excalidraw_rs::export::Paper;
use excalidraw_rs::model::new_id;
use serde_json::json;
use std::time::Instant;
use support::*;

fn put(m: &mut Model, r: Record) {
    match r {
        Record::Object(o) => drop(m.objects.insert(o.id.clone(), o)),
        Record::Connection(c) => drop(m.connections.insert(c.id.clone(), c)),
        Record::Diagram(d) => drop(m.diagrams.insert(d.id.clone(), d)),
        Record::Flow(f) => drop(m.flows.insert(f.id.clone(), f)),
        _ => unreachable!(),
    }
}

fn named(m: &Model, name: &str) -> Arc<Object> {
    m.objects.values().find(|o| o.name == name).unwrap().clone()
}

fn view(m: &Model, name: &str) -> Arc<Diagram> {
    m.diagrams.values().find(|d| d.name == name).unwrap().clone()
}

/// However deep a text is nested, it's refused and nothing else happens.
#[test]
fn deep_texts_are_refused() {
    let m = example().model;
    for text in [format!("a:\n  {}x", "- ".repeat(60_000)), format!("a: {}", "[".repeat(200_000)), format!("a: {}", "{b: ".repeat(100_000)), "[".repeat(200_000)] {
        let i = read_import(&m, "p", &text, Known::Update, &mut new_id, 0);
        assert!(i.commands.is_empty() && i.issues.len() == 1);
    }
}

/// Links of what's drawn are no way around leaving out what's private, and nor are addresses that are written oddly.
#[test]
fn private_things_stay_private_everywhere() {
    let hidden = [
        "https://x.example/?apikey=S3CRET", "https://x.example/?accesskey=S3CRET", "https://x.example/?a=1#access_token=S3CRET", "https://x.example/?ids[]=1&token=S3CRET",
        "https://x.example/a,b?token=S3CRET", "x.example/?token=S3CRET", "~/S3CRET.txt", "C:\\S3CRET.txt", "S3CRET@x.com/b@x.com", "https://u:S3CRET@x.example/", "mailto:S3CRET@x.com",
        "file:///home/S3CRET", "/home/ann/S3CRET", "https://x.example/(a)?key=S3CRET", "[a](https://x.example/?sig=S3CRET)", "https://x.example/?x=(1&token=S3CRET)",
    ];
    for h in hidden {
        for around in ["{}", "See {}.", "({}), and more", "a\n{}\nb"] {
            let s = redacted(&around.replace("{}", h));
            assert!(!s.contains("S3CRET"), "{h}: {s}");
        }
    }
    for fine in ["https://x.example/a?page=2#top", "See https://x.example/wiki/A_(b), or not.", "Either/or, 3/4 and a=b?", "What? Yes.", "[Runbook](https://example.com/run?a=1&b=2)", "Größe: 5 > 3"] {
        assert_eq!(redacted(fine), fine);
    }
    // on a diagram, in all that's made of it
    let mut p = example();
    let mut d = (*view(&p.model, "Business")).clone();
    for (i, l) in ["https://x.example/?token=S3CRET", "mailto:S3CRET@x.com", "file:///home/S3CRET.txt", "https://x.example/fine"].into_iter().enumerate() {
        let e = json!({ "id": format!("drawn{i}"), "type": "rectangle", "x": 0, "y": 600 + i * 60, "width": 50, "height": 40, "link": l });
        d.drawing.push(serde_json::from_value(e).unwrap());
    }
    let id = d.id.clone();
    put(&mut p.model, Record::Diagram(Arc::new(d)));
    let m = &p.model;
    let links = |s: excalidraw_rs::model::Scene| s.elements.iter().filter_map(|e| e.link.clone()).collect::<Vec<_>>();
    assert_eq!(links(picture(m, &m.diagrams[&id], &p.files, &Shown::default())), ["https://x.example/fine"]);
    assert!(!links(as_drawing(m, &m.diagrams[&id], &p.files, "p", true)).iter().any(|l| l.starts_with("file")));
    assert_eq!(links(as_drawing(m, &m.diagrams[&id], &p.files, "p", false)), ["https://x.example/fine"]);
    // names of all sorts, in every table
    let team = m.teams.values().next().unwrap().id.clone();
    let mut t = (*m.teams[&team]).clone();
    t.name = "S3CRET@x.com".into();
    p.model.teams.insert(team, Arc::new(t));
    let mut api = (*named(&p.model, "Orders API")).clone();
    api.links[0].name = "S3CRET@x.com".into();
    api.external_id = Some("S3CRET@x.com".into());
    put(&mut p.model, Record::Object(Arc::new(api)));
    let mut shop = (*named(&p.model, "Shop")).clone();
    shop.name = "Shop S3CRET@x.com".into();
    put(&mut p.model, Record::Object(Arc::new(shop)));
    let (m, g) = (&p.model, Graph::new(&p.model));
    let all = [
        objects_csv(m, &g, &Scope::Landscape, true).unwrap(),
        excalidraw_rs::architecture::connections_csv(m, &g, &Scope::Landscape, true).unwrap(),
        dependencies_json(m, &g, &Scope::Landscape, true).unwrap().to_string(),
        serde_json::to_string(&Export { model: m, project: "p", revision: 1, label: String::new(), scope: Scope::Landscape, redact: true, time: 0 }.run().unwrap()).unwrap(),
        report(m, &g, &Scope::Landscape, true).unwrap().markdown(),
    ];
    for (i, t) in all.iter().enumerate() {
        assert!(!t.contains("S3CRET"), "{i}");
    }
    assert!(objects_csv(m, &g, &Scope::Landscape, false).unwrap().contains("S3CRET"));
}

/// Copying nothing has no effect on what's pasted later.
#[test]
fn copying_nothing_is_forgotten() {
    let mut h = two_views(None);
    let was = model(&h).objects.len();
    press(&mut h, Key::Escape);
    key(&mut h, Key::D, CTRL);
    select(&mut h, "Shop");
    let paste = |h: &mut H| {
        h.event(Event::Copy);
        h.run_steps(2);
        let text = h.output().platform_output.commands.iter().find_map(|c| if let egui::OutputCommand::CopyText(t) = c { Some(t.clone()) } else { None });
        text.into_iter().for_each(|t| h.event(Event::Paste(t)));
        h.run_steps(3);
    };
    paste(&mut h);
    assert_eq!(model(&h).objects.len(), was);
    assert!(model(&h).objects.values().all(|o| o.name != "Shop 2"));
}

/// What was deleted is no reason not to copy the rest.
#[test]
fn copies_let_go_of_what_is_gone() {
    let p = example();
    let web = named(&p.model, "Web shop");
    let m = tried(&p.model, &[Command::Delete { kind: Kind::Object, id: web.id.clone() }], 1).unwrap();
    assert!(!flows::troubles(&m, m.flows.values().find(|f| f.name == "Place an order").unwrap()).is_empty());
    let target = example().model;
    let (commands, _) = copied_into(&target, &m, &mut new_id);
    let after = tried(&target, &commands, 1).unwrap();
    assert_eq!((after.flows.len(), after.problems()), (target.flows.len() + 2, target.problems()));
    // a diagram that something led to, and an icon
    let mut m = p.model.clone();
    let mut d = (*view(&m, "Business")).clone();
    d.landings.insert(named(&m, "Shop").id.clone(), "gone".into());
    put(&mut m, Record::Diagram(Arc::new(d.clone())));
    let copy = copy_of(&m, &d, &mut new_id);
    assert!(copy.landings.is_empty() && tried(&m, &[Command::Put { record: Record::Diagram(Arc::new(copy)) }], 1).is_ok());
    let mut o = (*named(&m, "Shop")).clone();
    o.icon = Some("gone".into());
    put(&mut m, Record::Object(Arc::new(o.clone())));
    let (commands, _) = excalidraw_rs::architecture::clones(&m, &[o.id.clone()], &[], &mut new_id);
    assert!(tried(&m, &commands, 1).is_ok());
}

/// What a newer version added isn't lost, and what others added isn't copied.
#[test]
fn unknown_things_are_kept_but_not_copied() {
    let mut p = example();
    let file = |id: &str| (id.to_string(), Arc::new(excalidraw_rs::model::FileData::from_bytes("image/png", id.as_bytes())));
    p.files = [file("cover"), file("unused")].into();
    Arc::make_mut(&mut p.model.landscape).extra.insert("cover".into(), json!({ "image": "cover" }));
    let text = Session::new(p.clone()).text();
    let again = Project::parse(&text).unwrap();
    assert_eq!(again.files.keys().collect::<Vec<_>>(), ["cover"]);
    let mut f = (**p.model.flows.values().find(|f| f.name == "Place an order").unwrap()).clone();
    f.steps[0].extra.insert("comments".into(), json!("by Ann"));
    f.steps[3].paths_mut().unwrap()[0].steps[0].extra.insert("comments".into(), json!("by Ann"));
    put(&mut p.model, Record::Flow(Arc::new(f)));
    let mut d = (*view(&p.model, "Business")).clone();
    for x in d.placements.values_mut() {
        x.extra.insert("comments".into(), json!("by Ann"));
        x.extra.insert("groupIds".into(), json!(["g"]));
    }
    put(&mut p.model, Record::Diagram(Arc::new(d)));
    let copy = p.duplicate("Copy", &mut new_id, 1).to_file();
    assert!(!copy.contains("by Ann") && copy.contains("groupIds"));
}

/// A and B have a1 and b1 in them, C has c1. a1 calls b1, which is shown between A and B.
fn lower() -> Model {
    let mut m = example().model;
    let shop = named(&m, "Shop");
    for (id, name, kind, parent) in [("A", "A", ObjectKind::System, None), ("B", "B", ObjectKind::System, None), ("C", "C", ObjectKind::System, None), ("a1", "a1", ObjectKind::App, Some("A")), ("b1", "b1", ObjectKind::App, Some("B")), ("c1", "c1", ObjectKind::App, Some("C"))] {
        let parent = parent.map(Id::from).or(shop.parent.clone());
        put(&mut m, Record::Object(Arc::new(Object { id: id.into(), name: name.into(), kind, parent, domain: shop.domain.clone(), external_id: Some(id.into()), ..Default::default() })));
    }
    put(&mut m, Record::Connection(Arc::new(Connection { id: "calls".into(), name: "Calls".into(), from: "a1".into(), to: "b1".into(), external_id: Some("calls".into()), ..Default::default() })));
    let place = |id: &str, x: f64| (format!("p{id}"), Placement { id: format!("p{id}"), object: id.into(), x, y: 0.0, width: 200.0, height: 100.0, ..Default::default() });
    let edge = EdgeView { id: "line".into(), connection: "calls".into(), from: "pA".into(), to: "pB".into(), lower: true, ..Default::default() };
    let d = Diagram { id: "low".into(), name: "Low".into(), scope: shop.parent.clone().unwrap(), placements: [place("A", 0.0), place("B", 400.0), place("C", 800.0)].into(), edges: [("line".to_string(), edge)].into(), ..Default::default() };
    put(&mut m, Record::Diagram(Arc::new(d)));
    let step = |id: &str, from: &str, to: &str, response| Step { id: id.into(), title: id.into(), detail: String::new(), kind: StepKind::Message { connection: Some("calls".into()), from: Some(from.into()), to: Some(to.into()), response }, extra: Default::default() };
    put(&mut m, Record::Flow(Arc::new(Flow { id: "f".into(), name: "F".into(), diagram: "low".into(), steps: vec![step("ask", "A", "B", false), step("answer", "B", "A", true)], ..Default::default() })));
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    m
}

/// An answer still comes back when its connection goes elsewhere, also if it's shown between what the ends are in.
#[test]
fn answers_stay_answers() {
    let m = lower();
    let plan = retarget(&m, "calls", "a1", "c1", 1);
    assert!(plan.blocked.is_empty());
    let after = tried(&m, &plan.commands, 1).unwrap();
    let harms = flows::harmed(&m, &after);
    assert_eq!(harms.len(), 2);
    let mut all = plan.commands;
    all.extend(flows::mended(&m, &after, &harms, Mend::Follow));
    let after = tried(&m, &all, 1).unwrap();
    let ends: Vec<(String, String, bool)> = after.flows["f"].steps.iter().map(|s| match &s.kind {
        StepKind::Message { from, to, response, .. } => (from.clone().unwrap(), to.clone().unwrap(), *response),
        _ => panic!(),
    }).collect();
    assert_eq!(ends, [("A".into(), "C".into(), false), ("C".into(), "A".into(), true)]);
}

/// Thousands of chapters are no trouble.
#[test]
fn long_reports_are_quick() {
    let mut m = example().model;
    let (shop, bank) = (named(&m, "Shop"), named(&m, "Bank"));
    for i in 0..3000 {
        put(&mut m, Record::Connection(Arc::new(Connection { id: format!("n{i}"), name: format!("Number {i}"), from: shop.id.clone(), to: bank.id.clone(), ..Default::default() })));
    }
    let r = report(&m, &Graph::new(&m), &Scope::Landscape, true).unwrap();
    let start = Instant::now();
    let pdf = excalidraw_rs::architecture::report_pdf::pdf(&r, &m, &Default::default(), Paper::A4, false);
    assert!(start.elapsed().as_secs() < 40, "{:?}", start.elapsed());
    let text = String::from_utf8_lossy(&pdf);
    // all of them are chained
    assert_eq!(text.matches("/Parent").count(), text.matches("/Title <FEFF").count() - 1 + text.matches("/Type /Page ").count());
}

/// A file can have a connection go elsewhere, and move an object, although they're on diagrams. That's told first.
#[test]
fn imports_change_what_is_drawn() {
    let m = lower();
    let base = |to: &str, links: serde_json::Value| {
        json!({ "format": "excalipanel-model", "version": 1, "objects": [{ "id": "A", "name": "A", "type": "system" }, { "id": "B", "name": "B", "type": "system" }, { "id": "C", "name": "C", "type": "system" }, { "id": "a1", "name": "a1", "type": "app", "parent": "A" }, { "id": "b1", "name": "b1", "type": "app", "parent": "B" }, { "id": "c1", "name": "c1", "type": "app", "parent": "C", "links": links }],
            "connections": [{ "id": "calls", "name": "Calls", "from": "a1", "to": to }] })
        .to_string()
    };
    let i = read_import(&m, "p", &base("c1", json!([])), Known::Update, &mut new_id, 1);
    assert!(i.issues.is_empty(), "{:?}", i.issues);
    assert!(i.effects.iter().any(|e| matches!(e, Effect::LineMoved(..))), "{:?}", i.effects);
    let after = tried(&m, &i.commands, 1).unwrap();
    assert_eq!((after.connections["calls"].to.as_str(), after.diagrams["low"].edges["line"].to.as_str()), ("c1", "pC"));
    // and links are changed if they're others
    let links = json!([{ "name": "Docs", "url": "https://example.com" }]);
    let i = read_import(&m, "p", &base("b1", links.clone()), Known::Update, &mut new_id, 1);
    let after = tried(&m, &i.commands, 1).unwrap();
    assert_eq!(after.objects["c1"].links[0].url, "https://example.com");
    let i = read_import(&after, "p", &base("b1", links), Known::Update, &mut new_id, 1);
    assert!(i.commands.is_empty() && i.effects.is_empty(), "the second time there's nothing to do");
}

/// Flows that go with a diagram are told as well.
#[test]
fn flows_that_go_are_told() {
    let mut m = lower();
    let d = Diagram { id: "in".into(), name: "Inside C".into(), level: Level::App, scope: "B".into(), ..Default::default() };
    m.objects.remove("b1");
    m.connections.remove("calls");
    m.flows.remove("f");
    let mut low = (*m.diagrams["low"]).clone();
    low.edges.clear();
    put(&mut m, Record::Diagram(Arc::new(low)));
    put(&mut m, Record::Diagram(Arc::new(d)));
    put(&mut m, Record::Flow(Arc::new(Flow { id: "x".into(), name: "Precious".into(), diagram: "in".into(), ..Default::default() })));
    let p = convert(&m, "B", ObjectKind::Actor, None, 1);
    assert!(p.effects.contains(&Effect::FlowGone("Precious".into(), "Inside C".into())), "{:?}", p.effects);
}

/// Filters of one project aren't those of another, whatever page is in front.
#[test]
fn filters_stay_in_their_project() {
    use excalidraw_rs::architecture::overlay::Facet;
    let mut h = start_in(None, None);
    h.state_mut().open_example();
    h.run_steps(3);
    h.state_mut().turn_to(Page::Overview);
    h.run_steps(2);
    let first = (0..h.state().tabs_len()).rfind(|i| h.state().tab_project(*i).is_some()).unwrap();
    h.state_mut().open_example();
    h.run_steps(3);
    h.state_mut().architecture.filters.overlay.toggle_hide(&Facet::status(Status::Live));
    h.run_steps(2);
    h.state_mut().show_tab(first);
    h.run_steps(2);
    assert!(h.state().architecture.filters.overlay.is_empty());
}
