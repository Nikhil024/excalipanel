//! Kinds of connections, the technology radar, the check of what a project depends on, who owns what, and findings, in the app with mouse
//! and keyboard. The rules themselves are in `architecture_insights_model.rs`.

mod support;

use egui::accesskit::Role;
use excalidraw_rs::app::Ask;
use excalidraw_rs::architecture::findings::{Rule, Severity};
use excalidraw_rs::architecture::radar::{By, Ring};
use excalidraw_rs::architecture_ui::ownership::About as Owner;
use excalidraw_rs::architecture_ui::{TEMPLATES, findings, radar};
use serde_json::json;
use egui_kittest::kittest::NodeT;
use support::*;

/// The example to explore, as anybody has it.
fn explore() -> H {
    let mut h = start_in(None, None);
    let p = TEMPLATES.iter().find(|t| t.key == "explore").unwrap().instantiate();
    let dir = folder(&format!("insights-{}", p.id));
    let f = dir.join("store.excalipanel");
    std::fs::write(&f, p.to_file()).unwrap();
    leave(&mut h);
    let mut h = start_in(None, Some(f));
    h.run_steps(5);
    h
}

fn turn(h: &mut H, p: Page) {
    h.state_mut().turn_to(p);
    h.run_steps(4);
}

fn dark(h: &mut H, on: bool) {
    h.state_mut().prefs.dark = on;
    h.run_steps(3);
}

fn technology(h: &H, name: &str) -> Id {
    model(h).technologies.values().find(|t| t.name == name).unwrap_or_else(|| panic!("no {name}")).id.clone()
}

/// The middle of the first with a label that begins so.
fn spot_of(h: &H, start: &str) -> Pos2 {
    let start = start.to_string();
    let l: Vec<_> = h.get_all(egui_kittest::kittest::By::new().label_contains(&start)).filter(|n| n.accesskit_node().label().is_some_and(|l| l.starts_with(&start))).map(|n| n.rect()).collect();
    l.first().unwrap_or_else(|| panic!("nothing begins with {start}")).center()
}

/// Where something is on the diagram of the store. What runs somewhere has the same name, but isn't on it.
fn inside(h: &H, name: &str) -> Id {
    let m = model(h);
    diagram(h, "Inside the store").placements.values().find(|p| m.objects[&p.object].name == name).unwrap_or_else(|| panic!("no {name}")).id.clone()
}

fn on_screen(h: &H, name: &str, x: f64, y: f64) -> Pos2 {
    let p = diagram(h, "Inside the store").placements[&inside(h, name)].clone();
    h.state().canvas.to_screen([p.x + p.width * x, p.y + p.height * y])
}

/// Whether there's something with a label that has this in it.
fn has(h: &H, start: &str) -> bool {
    h.query_all(egui_kittest::kittest::By::new().label_contains(start)).next().is_some()
}

#[test]
fn a_connection_gets_a_kind() {
    let mut h = explore();
    show(&mut h, "Inside the store");
    // everything is said in the example, so this one is taken back first
    let c = model(&h).connections.values().find(|c| c.name == "Places orders").unwrap().clone();
    assert_eq!(c.relation, Some(Relation::Calls));
    h.state_mut().carry_out("Say nothing", vec![Command::Patch { kind: Kind::Connection, id: c.id.clone(), fields: json!({ "relation": null }).as_object().unwrap().clone() }]);
    select_line(&mut h, "Places orders");
    assert!(has(&h, "Looks like: Calls"), "it's offered");
    shot(&mut h, "700-what-a-connection-means");
    let p = spot_of(&h, "Looks like: Calls");
    click(&mut h, p);
    assert_eq!(model(&h).connections[&c.id].relation, Some(Relation::Calls));
    assert!(!has(&h, "Looks like"));
    undo(&mut h);
    assert_eq!(model(&h).connections[&c.id].relation, None);
    key(&mut h, Key::Y, CTRL);
    // on the diagram, and in its key
    h.state_mut().ed.selected.clear();
    h.state_mut().toggle_key();
    h.run_steps(3);
    let all = h.state().ed.elements().iter().filter(|e| e.id.contains("-relation")).count();
    assert!(all > 20);
    for w in ["Reads and writes", "Calls", "Publishes to"] {
        assert!(painted_name(&h, w), "{w} is in the key");
    }
    key(&mut h, Key::Num1, Modifiers::SHIFT);
    h.state_mut().ed.selected.clear();
    h.event(Event::PointerMoved(Pos2::new(700.0, 760.0)));
    h.run_steps(4);
    shot(&mut h, "701-kinds-on-the-diagram");
    dark(&mut h, true);
    shot(&mut h, "702-kinds-in-the-dark");
    dark(&mut h, false);
    // focused by kind
    push(&mut h, "Filters");
    h.get_by_label("Focus Publishes to").scroll_to_me();
    h.run_steps(20);
    let p = spot_of(&h, "Focus Publishes to");
    click(&mut h, p);
    let dim = h.state().seen_parts();
    assert!(dim.len() > 10 && !dim.contains_key(&inside(&h, "Order events")));
    shot(&mut h, "703-only-what-is-published");
}

#[test]
fn several_connections_get_what_they_look_like() {
    let mut h = explore();
    let ids: Vec<Id> = model(&h).connections.keys().cloned().collect();
    let none = |id: &Id| Command::Patch { kind: Kind::Connection, id: id.clone(), fields: json!({ "relation": null }).as_object().unwrap().clone() };
    h.state_mut().carry_out("Say nothing", ids.iter().map(none).collect());
    turn(&mut h, Page::Connections);
    let rows = h.state().architecture.connections.rows().to_vec();
    h.state_mut().architecture.connections.table.chosen.ids = rows.clone();
    h.run_steps(3);
    let p = spot_of(&h, "Set what it looks like for");
    click(&mut h, p);
    let said = model(&h).connections.values().filter(|c| c.relation.is_some()).count();
    assert!(said > rows.len() * 3 / 4, "{said} of {}", rows.len());
    h.state_mut().architecture.connections.table.chosen.clear();
    h.run_steps(2);
    shot(&mut h, "704-kinds-in-the-table");
    undo(&mut h);
    assert!(model(&h).connections.values().all(|c| c.relation.is_none()), "one step for all");
}

#[test]
fn the_radar_shows_use_and_decisions() {
    let mut h = explore();
    turn(&mut h, Page::Radar);
    assert!(has(&h, "By use") && h.state_mut().radar_blips().len() == 13);
    shot(&mut h, "705-radar-by-use");
    push(&mut h, "By decision");
    h.run_steps(3);
    assert_eq!(h.state().architecture.radar.by, By::Verdict);
    let vue = h.state_mut().radar_blips().iter().find(|b| b.name == "Vue.js").unwrap().clone();
    let p = spot_of(&h, &format!("{}. Vue.js", vue.number));
    h.event(Event::PointerMoved(p));
    h.run_steps(20);
    shot(&mut h, "706-radar-by-decision");
    click(&mut h, p);
    assert_eq!(h.state().architecture.radar.chosen.as_ref(), Some(&vue.technology));
    assert!(has(&h, "Two ways to make pages"), "why it's on hold");
    shot(&mut h, "707-one-on-hold");
    dark(&mut h, true);
    shot(&mut h, "708-radar-in-the-dark");
    dark(&mut h, false);
    // decided anew, with a reason
    retype(&mut h, "Why (for a new decision)", "We keep it for the desk");
    push(&mut h, "Assess");
    let v = model(&h).technologies[&vue.technology].verdict.clone().unwrap();
    assert_eq!((v.ring, v.reason.as_str()), (Ring::Assess, "We keep it for the desk"));
    push(&mut h, "Take the decision back");
    assert!(model(&h).technologies[&vue.technology].verdict.is_none());
    undo(&mut h);
    undo(&mut h);
    assert_eq!(model(&h).technologies[&vue.technology].verdict.as_ref().unwrap().ring, Ring::Hold);
    // the same as a table, by the keyboard
    push(&mut h, "Back to all of them");
    push(&mut h, "Table");
    h.run_steps(2);
    press(&mut h, Key::ArrowDown);
    press(&mut h, Key::ArrowDown);
    assert!(h.state().architecture.radar.chosen.is_some());
    shot(&mut h, "709-radar-as-a-table");
    // to what uses it
    let id = technology(&h, "Kotlin");
    h.state_mut().show_on_radar(&id);
    h.run_steps(3);
    assert!(has(&h, "Often used together") || model(&h).technologies.len() == 13);
    let p = spot_of(&h, "Store / Order service");
    click(&mut h, p);
    assert_eq!(h.state().page(), Some(Page::Objects));
}

/// With everything that the app knows there's hardly room, and still nothing lies on anything else.
#[test]
fn a_crowded_radar_goes_by_numbers() {
    let mut h = explore();
    let all: Vec<Command> = technologies::CATALOG.iter().filter(|k| technologies::in_model(&model(&h), k).is_none()).map(|k| Command::Put { record: Record::Technology(Arc::new(k.record(format!("x-{}", k.key)))) }).collect();
    h.state_mut().carry_out("Add all", all);
    let m = model(&h);
    let some: Vec<Command> = m.technologies.keys().enumerate().filter(|(i, _)| i % 3 > 0).map(|(i, t)| {
        let ring = Ring::ALL[i % 4].id();
        Command::Patch { kind: Kind::Technology, id: t.clone(), fields: json!({ "verdict": { "ring": ring, "time": 1 } }).as_object().unwrap().clone() }
    }).collect();
    h.state_mut().carry_out("Decide", some);
    turn(&mut h, Page::Radar);
    push(&mut h, "By decision");
    h.run_steps(3);
    let n = h.state_mut().radar_blips().len();
    assert!(n > 190);
    let rects: Vec<egui::Rect> = h.get_all_by_role(Role::Button).filter(|b| b.accesskit_node().label().is_some_and(|l| l.split_once(". ").is_some_and(|(n, _)| n.parse::<usize>().is_ok()))).map(|b| b.rect().shrink(2.0)).collect();
    assert_eq!(rects.len(), n);
    for (i, a) in rects.iter().enumerate() {
        assert!(rects[..i].iter().all(|b| a.center().distance(b.center()) >= a.width().min(b.width()) - 0.5), "two of them touch");
    }
    shot(&mut h, "710-a-crowded-radar");
}

#[test]
fn a_project_is_checked() {
    let mut h = explore();
    let dir = folder("insights-project").join("shop-web");
    for (p, s) in [
        ("package.json", r#"{ "dependencies": { "next": "15.1.0", "vue": "^3.5", "pg": "^8.13", "kafkajs": "^2.2", "zod": "^3.24", "express": "5" }, "devDependencies": { "typescript": "~5.7", "vitest": "3" } }"#),
        ("services/orders/build.gradle.kts", "plugins {\n  id(\"org.jetbrains.kotlin.jvm\") version \"2.1.0\"\n}\ndependencies {\n  implementation(\"org.postgresql:postgresql:42.7\")\n  implementation(\"io.grpc:grpc-netty:1.69\")\n}\n"),
        ("services/broken/package.json", "{ oh"),
        ("node_modules/lodash/package.json", r#"{ "dependencies": { "hidden": "1" } }"#),
    ] {
        let p = dir.join(p);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, s).unwrap();
    }
    turn(&mut h, Page::Radar);
    push(&mut h, "Check a project");
    h.run_steps(2);
    shot(&mut h, "711-check-a-project");
    push(&mut h, "Choose a folder…");
    let ctx = h.ctx.clone();
    h.state_mut().ask = None;
    h.state_mut().files = None;
    h.state_mut().answered_for_tests(&ctx, Ask::ManifestFolder, dir.clone());
    h.run_steps(4);
    let c = h.state_mut().checked_project();
    assert_eq!(c.files.iter().map(|f| f.file.as_str()).collect::<Vec<_>>(), ["package.json", "services/broken/package.json", "services/orders/build.gradle.kts"]);
    assert_eq!(c.all[0].name, "Vue.js");
    assert!(has(&h, "On hold: 1") && has(&h, "services/broken/package.json couldn't be read") && !has(&h, "hidden"));
    // what's new is added to the storefront along with it
    let o = model(&h).objects.values().find(|o| o.name == "Storefront" && o.kind == ObjectKind::App).unwrap().id.clone();
    h.state_mut().architecture.radar.check.object = Some(o.clone());
    h.run_steps(2);
    for n in ["Express", "TypeScript"] {
        let p = spot_of(&h, &format!("{n}, "));
        click(&mut h, p);
    }
    shot(&mut h, "712-what-it-depends-on");
    dark(&mut h, true);
    shot(&mut h, "713-what-it-depends-on-in-the-dark");
    dark(&mut h, false);
    push(&mut h, "Add 2 to it");
    let m = model(&h);
    let names: Vec<String> = m.objects[&o].technologies.iter().map(|t| m.name_of(Kind::Technology, t)).collect();
    assert_eq!(names, ["Next.js", "Express", "TypeScript"]);
    undo(&mut h);
    assert_eq!(model(&h).technologies.len(), 13);
}

#[test]
fn the_map_of_owners_leads_to_what_lies_between() {
    let mut h = explore();
    turn(&mut h, Page::Ownership);
    shot(&mut h, "714-who-owns-what");
    let p = spot_of(&h, "Orders: ");
    h.event(Event::PointerMoved(p));
    h.run_steps(20);
    shot(&mut h, "715-one-team");
    click(&mut h, p);
    let team = model(&h).teams.values().find(|t| t.name == "Orders").unwrap().id.clone();
    assert_eq!(h.state().architecture.ownership.chosen, Some(Owner::Team(Some(team.clone()))));
    assert!(has(&h, "Connected with") && has(&h, "Store / Order database"));
    dark(&mut h, true);
    shot(&mut h, "716-one-team-in-the-dark");
    dark(&mut h, false);
    push(&mut h, "Back to all of them");
    let p = spot_of(&h, "Between ");
    click(&mut h, p);
    assert!(matches!(h.state().architecture.ownership.chosen, Some(Owner::Between(..))));
    assert!(has(&h, "Connections ("));
    shot(&mut h, "717-what-lies-between");
    push(&mut h, "Table");
    push(&mut h, "Back to all of them");
    h.run_steps(2);
    press(&mut h, Key::ArrowDown);
    assert!(h.state().architecture.ownership.chosen.is_some());
    shot(&mut h, "718-owners-as-a-table");
    // it goes on to the table of objects
    let p = spot_of(&h, "Show in the table");
    click(&mut h, p);
    assert_eq!(h.state().page(), Some(Page::Objects));
}

#[test]
fn a_diagram_has_the_colours_of_its_owners() {
    let mut h = explore();
    show(&mut h, "Inside the store");
    push(&mut h, "Filters");
    push(&mut h, "Colour by owner");
    push(&mut h, "Close filters");
    h.run_steps(3);
    let color = |h: &H, name: &str| h.state().ed.get(&inside(h, name)).unwrap().stroke_color.clone();
    let team = |h: &H, name: &str| ownership::color_of(model(h).teams.values().find(|t| t.name == name).unwrap());
    assert_eq!(color(&h, "Order service"), team(&h, "Orders"));
    assert_eq!(color(&h, "Goods index"), team(&h, "Storefront"), "by what it's in");
    assert_ne!(color(&h, "Payment provider"), team(&h, "Storefront"));
    assert!(h.state().ed.veil.is_empty() && !h.state().session().unwrap().is_dirty(), "nothing changed");
    shot(&mut h, "719-coloured-by-owner");
    dark(&mut h, true);
    shot(&mut h, "720-coloured-by-owner-in-the-dark");
    dark(&mut h, false);
    // what's moved meanwhile doesn't keep the colour
    let (from, to) = (on_screen(&h, "Range desk", 0.5, 0.95), on_screen(&h, "Range desk", 0.6, 1.1));
    drag(&mut h, from, to);
    let p = diagram(&h, "Inside the store").placements[&inside(&h, "Range desk")].clone();
    assert!(h.state().session().unwrap().is_dirty() && p.style.is_none(), "{:?}", p.style);
    push(&mut h, "Stop colouring by owner");
    h.run_steps(2);
    assert_ne!(color(&h, "Order service"), team(&h, "Orders"));
}

#[test]
fn findings_are_looked_at_and_left() {
    let mut h = explore();
    turn(&mut h, Page::Findings);
    let all = h.state_mut().found_here();
    assert_eq!(all.iter().map(|f| (f.rule, f.severity)).collect::<Vec<_>>(), [(Rule::Ring, Severity::High), (Rule::StillNeeded, Severity::Medium)]);
    let p = spot_of(&h, "High: ");
    click(&mut h, p);
    assert!(has(&h, "What one can do"));
    shot(&mut h, "721-findings");
    dark(&mut h, true);
    shot(&mut h, "722-findings-in-the-dark");
    dark(&mut h, false);
    // on the diagram, in the light
    push(&mut h, "Show it on a diagram");
    h.run_steps(4);
    assert_eq!((h.state().page(), h.state().diagram().unwrap().name.as_str()), (None, "Inside the store"));
    let d = diagram(&h, "Inside the store");
    let lit = h.state().architecture.lights.lit.clone();
    assert_eq!(lit.len(), 4, "two things and two connections");
    assert!(lit.iter().all(|l| d.placements.contains_key(l) || d.edges.contains_key(l)));
    shot(&mut h, "723-a-ring-on-the-diagram");
    push(&mut h, "Back to the findings");
    h.run_steps(3);
    // given to a team, and left with a reason
    push(&mut h, "Looked after by");
    h.run_steps(2);
    write(&mut h, "Orders");
    press(&mut h, Key::Enter);
    let team = h.state_mut().found_here()[0].team.clone();
    assert_eq!(team.map(|t| model(&h).name_of(Kind::Team, &t)).as_deref(), Some("Orders"));
    retype(&mut h, "Why it's fine this way", "Prices move to a service of their own in spring");
    push(&mut h, "Leave it");
    h.run_steps(2);
    assert!(h.state_mut().found_here()[0].left.is_some());
    assert!(!has(&h, "High: "), "it's out of the list");
    let p = spot_of(&h, "Also those left as they are (1)");
    click(&mut h, p);
    h.run_steps(2);
    let p = spot_of(&h, "High: ");
    click(&mut h, p);
    assert!(has(&h, "Prices move to a service"));
    shot(&mut h, "724-left-as-it-is");
    push(&mut h, "Look at it again");
    assert!(h.state_mut().found_here()[0].left.is_none() && h.state_mut().found_here()[0].team.is_some());
    undo(&mut h);
    undo(&mut h);
    undo(&mut h);
    assert!(model(&h).landscape.checks.notes.is_empty());
}

#[test]
fn limits_are_set_for_a_landscape() {
    let mut h = explore();
    turn(&mut h, Page::Findings);
    push(&mut h, "Limits…");
    h.run_steps(3);
    shot(&mut h, "725-limits");
    push(&mut h, "Rings of dependencies");
    assert_eq!(model(&h).landscape.checks.limits.get("ring"), Some(&0));
    assert!(h.state_mut().found_here().iter().all(|f| f.rule != Rule::Ring));
    push(&mut h, "Rings of dependencies");
    assert!(model(&h).landscape.checks.limits.is_empty(), "what's usual isn't kept");
    // a number, typed
    let r = h.get_by_role_and_label(Role::SpinButton, "From how many on: Single points that many depend on").rect();
    click(&mut h, r.center());
    h.run_steps(2);
    key(&mut h, Key::A, CTRL);
    write(&mut h, "3");
    press(&mut h, Key::Enter);
    h.run_steps(3);
    assert_eq!(model(&h).landscape.checks.limits.get("single-point"), Some(&3));
    assert!(h.state_mut().found_here().iter().any(|f| f.rule == Rule::SinglePoint));
    undo(&mut h);
    assert!(model(&h).landscape.checks.limits.is_empty());
}

#[test]
fn findings_are_on_the_health_page_and_in_a_report() {
    let mut h = explore();
    turn(&mut h, Page::Health);
    shot(&mut h, "726-findings-on-the-health-page");
    let p = spot_of(&h, "High: 1, medium: 1");
    click(&mut h, p);
    assert_eq!(h.state().page(), Some(Page::Findings));
    push(&mut h, "As a report…");
    h.run_steps(3);
    let Some(Dialog::Architecture(ArchitectureDialog::Give(g))) = &h.state().dialog else { panic!("no dialog") };
    assert!(g.findings);
    let g = g.clone();
    shot(&mut h, "727-with-findings");
    let made = h.state().given(&excalidraw_rs::architecture_ui::Giving { format: excalidraw_rs::architecture_ui::Format::Markdown, ..g.clone() }).unwrap();
    let text = String::from_utf8(made).unwrap();
    assert!(text.contains("# Findings") && text.contains("Rings of dependencies"), "{text}");
    let pdf = h.state().given(&g).unwrap();
    assert!(pdf.starts_with(b"%PDF"));
}

/// Whoever only looks finds the same, without anything to change it with.
#[test]
fn to_look_at_only() {
    let mut h = explore();
    h.state_mut().view = true;
    for (p, no) in [(Page::Findings, "Leave it"), (Page::Radar, "Adopt"), (Page::Ownership, "Delete")] {
        turn(&mut h, p);
        if p == Page::Findings {
            let p = spot_of(&h, "High: ");
            click(&mut h, p);
        }
        if p == Page::Radar {
            let id = technology(&h, "Kotlin");
            h.state_mut().show_on_radar(&id);
            h.run_steps(2);
        }
        assert!(h.query_all_by_label(no).next().is_none(), "{no} on {p:?}");
    }
    let _ = (findings::FindingsPage::default(), radar::RadarPage::default());
}
