//! Q02: the examples to start from. Each is whole, can be used any number of times, and can be read.
//!
//! With `EXCALIPANEL_GOLDEN` set, the files are written again with their frames fitted. With `EXCALIPANEL_SHOTS`, there's a
//! picture of each diagram.

mod support;

use excalidraw_rs::architecture_ui::{TEMPLATES, Template};
use excalidraw_rs::geom::{Bounds, Pt};
use excalidraw_rs::model::{Element, Files, Kind as Shape};
use excalidraw_rs::shape::{centerline, scene_bounds};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use support::*;

fn file(t: &Template) -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/architecture/templates");
    dir.join(format!("{}.excalipanel", t.key))
}

/// All but the older one and the one with a past, which have tests of their own.
fn ours() -> impl Iterator<Item = &'static Template> {
    TEMPLATES.iter().filter(|t| t.key != "checkout" && t.key != "explore")
}

/// The ids of all that's in a project, with those on its diagrams and in its flows.
fn ids(p: &Project) -> Vec<Id> {
    let m = &p.model;
    let mut out = vec![p.id.clone(), m.landscape.id.clone()];
    out.extend(m.domains.keys().chain(m.objects.keys()).chain(m.connections.keys()).chain(m.diagrams.keys()).cloned());
    out.extend(m.flows.keys().chain(m.tag_groups.keys()).chain(m.tags.keys()).chain(m.teams.keys()).chain(m.technologies.keys()).cloned());
    out.extend(m.diagrams.values().flat_map(|d| d.placements.keys().chain(d.edges.keys())).cloned());
    out
}

/// Frames have to fit what's in them, which only this can work out.
#[test]
fn files_are_as_the_app_would_write_them() {
    for t in ours() {
        let mut p = t.project();
        for c in refit(&p.model) {
            p.model = tried(&p.model, &[c], 0).unwrap();
        }
        for d in p.model.diagrams.values_mut() {
            Arc::make_mut(d).updated = 0;
        }
        let text = p.to_file();
        if std::env::var_os("EXCALIPANEL_GOLDEN").is_some() {
            std::fs::write(file(t), text + "\n").unwrap();
        } else {
            assert_eq!(std::fs::read_to_string(file(t)).unwrap().trim_end(), text, "{}: write it again with EXCALIPANEL_GOLDEN", t.key);
        }
    }
}

/// The acceptance test: each one twice, with links that resolve and ids that have nothing to do with each other.
#[test]
fn each_example_is_used_twice() {
    let mut all: HashSet<Id> = HashSet::new();
    for t in TEMPLATES {
        let original = t.project();
        let (a, b) = (t.instantiate(), t.instantiate());
        for p in [&original, &a, &b] {
            assert!(p.model.problems().is_empty() && p.dangling().is_empty(), "{}: {:?} {:?}", t.key, p.model.problems(), p.dangling());
            for f in p.model.flows.values() {
                assert_eq!(flows::troubles(&p.model, f), [], "{}: {}", t.key, f.name);
            }
            assert!(Session::read(&p.to_file()).is_ok(), "{}", t.key);
            // no id is there twice, whatever it's of
            let own = ids(p);
            assert_eq!(own.iter().collect::<HashSet<_>>().len(), own.len(), "{}", t.key);
        }
        for p in [&a, &b] {
            // nor in any other project
            for i in ids(p) {
                assert!(all.insert(i.clone()), "{}: {i} is there twice", t.key);
            }
            let (m, o) = (&p.model, &original.model);
            assert_eq!(m.landscape.name, o.landscape.name);
            assert_eq!([m.objects.len(), m.connections.len(), m.diagrams.len(), m.flows.len()], [o.objects.len(), o.connections.len(), o.diagrams.len(), o.flows.len()]);
        }
        // what's done to one isn't done to the other
        let mut first = Session::new(a);
        let one = first.model().objects.values().find(|o| o.kind == ObjectKind::System).unwrap().id.clone();
        first.run("Delete", None, vec![Command::Delete { kind: Kind::Object, id: one }]).unwrap();
        assert!(b.model.objects.len() == original.model.objects.len() && first.model().objects.len() < b.model.objects.len());
    }
}

/// Something of everything is in each.
#[test]
fn examples_show_what_there_is() {
    assert_eq!(ours().count(), 10);
    let mut names = BTreeSet::new();
    for t in ours() {
        let p = t.project();
        let m = &p.model;
        let l = &m.landscape;
        // what fits on a card
        assert!(names.insert(l.name.clone()) && (60..118).contains(&l.description.len()), "{}", t.key);
        let levels: BTreeSet<Level> = m.diagrams.values().map(|d| d.level).collect();
        assert_eq!(levels.len(), 3, "{} has diagrams of all levels", t.key);
        assert!(m.diagrams.contains_key(t.face));
        assert!(!m.flows.is_empty() && !m.tags.is_empty() && !m.teams.is_empty() && m.technologies.len() >= 3, "{}", t.key);
        assert!(m.diagrams.values().all(|d| !d.description.is_empty()), "{}", t.key);
        let things = || m.objects.values().filter(|o| o.kind != ObjectKind::Root);
        assert!(things().all(|o| !o.caption.is_empty()), "{}: something says nothing about itself", t.key);
        assert!(things().any(|o| !o.description.is_empty()) && things().any(|o| !o.tags.is_empty()) && things().any(|o| !o.teams.is_empty()));
        assert!(m.connections.values().all(|c| !c.name.is_empty()));
        // everything can be found on a diagram
        let g = Graph::new(m);
        assert!(things().all(|o| !g.shown_in(&o.id).is_empty()) && m.connections.keys().all(|c| !g.drawn_in(c).is_empty()), "{}", t.key);
        // the app's own badges, and no pictures of anybody's
        assert!(p.files.is_empty() && m.technologies.values().all(|t| !t.custom && technologies::find(&t.icon).is_some()));
    }
    let groups = |key: &str| {
        let p = TEMPLATES.iter().find(|t| t.key == key).unwrap().project();
        p.model.objects.values().filter(|o| o.kind == ObjectKind::Group).count()
    };
    assert!(groups("deployment") >= 5 && groups("networking") >= 3, "boundaries of regions and networks are groups");
}

fn overlap(a: &Bounds, b: &Bounds, by: f64) -> bool {
    a.x1 + by < b.x2 && b.x1 + by < a.x2 && a.y1 + by < b.y2 && b.y1 + by < a.y2
}

/// Places along an arrow, evenly spread.
fn along(e: &Element) -> Vec<Pt> {
    let line = centerline(e);
    let mut out = vec![];
    for w in line.windows(2) {
        let n = ((w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]) / 4.0).ceil().max(1.0) as usize;
        out.extend((0..=n).map(|i| [0, 1].map(|k| w[0][k] + (w[1][k] - w[0][k]) * i as f64 / n as f64 + [e.x, e.y][k])));
    }
    out
}

/// What's hard to read on a diagram, in words.
fn unreadable(m: &Model, d: &Diagram) -> Vec<String> {
    let scene = view::project(m, d, &Files::default());
    let mut out = vec![];
    let name = |e: &str| match (d.placements.get(e), d.edges.get(e)) {
        (Some(p), _) => m.name_of(Kind::Object, &p.object),
        (_, Some(v)) => m.name_of(Kind::Connection, &v.connection),
        _ => e.into(),
    };
    let members = members(m, d);
    let boxes: BTreeMap<&str, Bounds> = d.placements.values().map(|p| (&*p.id, Bounds { x1: p.x, y1: p.y, x2: p.x + p.width, y2: p.y + p.height })).collect();
    let all: Vec<(&&str, &Bounds)> = boxes.iter().collect();
    for (i, (a, x)) in all.iter().enumerate() {
        for (b, y) in &all[i + 1..] {
            let inside = |f: &str, i: &str| members.get(f).is_some_and(|l| l.contains(i));
            if !inside(a, b) && !inside(b, a) && overlap(x, y, -16.0) {
                out.push(format!("“{}” and “{}” are on each other", name(a), name(b)));
            }
        }
    }
    let is_box = |id: &str| boxes.contains_key(id) && !members.contains_key(id);
    for b in boxes.keys().filter(|b| is_box(b)) {
        if !scene.elements.iter().any(|e| e.id == format!("{b}-caption")) {
            out.push(format!("there's no room for what “{}” says about itself", name(b)));
        }
    }
    // the texts of lines, and the names of frames
    let mut labels: Vec<(Id, Bounds)> = vec![];
    for e in scene.elements.iter() {
        let Some(of) = view::stands_with(e) else { continue };
        if e.kind == Shape::Text && is_box(&of) && e.source_text().ends_with('…') {
            out.push(format!("“{}” is cut off in “{}”", e.source_text(), name(&of)));
        }
        if e.kind != Shape::Arrow && (d.edges.contains_key(&of) || e.kind == Shape::Text && members.contains_key(&of)) {
            labels.push((of, scene_bounds(e)));
        }
    }
    for (i, (a, x)) in labels.iter().enumerate() {
        for (b, y) in boxes.iter().filter(|(b, _)| is_box(b)) {
            if overlap(x, y, -1.0) {
                out.push(format!("the text of “{}” is on “{}”", name(a), name(b)));
            }
        }
        // the line of a frame runs through it
        for (b, y) in boxes.iter().filter(|(b, _)| members.contains_key(**b) && **b != a) {
            let within = x.x1 > y.x1 + 1.0 && x.x2 < y.x2 - 1.0 && x.y1 > y.y1 + 1.0 && x.y2 < y.y2 - 1.0;
            if overlap(x, y, -1.0) && !within {
                out.push(format!("the text of “{}” is on the edge of “{}”", name(a), name(b)));
            }
        }
        for (b, y) in labels[i + 1..].iter().filter(|(b, _)| b != a) {
            if overlap(x, y, -1.0) {
                out.push(format!("the texts of “{}” and “{}” are on each other", name(a), name(b)));
            }
        }
    }
    for e in scene.elements.iter().filter(|e| e.kind == Shape::Arrow) {
        let e: &Element = e;
        let v = &d.edges[&e.id];
        let on = along(e);
        let through = |b: &Bounds, by: f64| on.iter().any(|p| p[0] > b.x1 + by && p[0] < b.x2 - by && p[1] > b.y1 + by && p[1] < b.y2 - by);
        for (b, y) in boxes.iter().filter(|(b, _)| is_box(b) && **b != v.from && **b != v.to) {
            if through(y, -6.0) {
                out.push(format!("“{}” goes through “{}”", name(&e.id), name(b)));
            }
        }
        for (b, y) in labels.iter().filter(|(b, _)| *b != e.id) {
            // the head of the arrow is wider than its line
            if through(y, if members.contains_key(b) { -10.0 } else { 1.0 }) {
                out.push(format!("“{}” goes through the text of “{}”", name(&e.id), name(b)));
            }
        }
        // room for the line itself beside its text
        let (from, to) = (on[0], on[on.len() - 1]);
        let length = (to[0] - from[0]).hypot(to[1] - from[1]);
        if let Some((_, l)) = labels.iter().find(|(b, _)| *b == e.id).filter(|_| (to[1] - from[1]).abs() < 20.0)
            && l.width() + 24.0 > length
        {
            out.push(format!("“{}” is covered by its text", name(&e.id)));
        }
    }
    out.dedup();
    out
}

/// No boxes or texts on each other, and no line through what it has nothing to do with.
#[test]
fn diagrams_can_be_read() {
    let mut out = vec![];
    for t in ours() {
        let p = t.project();
        for d in p.model.diagrams.values() {
            out.extend(unreadable(&p.model, d).into_iter().map(|w| format!("{} / {}: {w}", t.key, d.name)));
            if let Some(dir) = std::env::var_os("EXCALIPANEL_SHOTS") {
                let scene = picture::picture(&p.model, d, &p.files, &Default::default());
                let png = picture::png(&scene, &picture::Look { width: 1500.0, ..Default::default() }).unwrap();
                std::fs::write(Path::new(&dir).join(format!("template-{}-{}.png", t.key, d.id)), png).unwrap();
            }
        }
    }
    assert!(out.is_empty(), "{}", out.join("\n"));
}

/// From the home page, and from where a new project is begun.
#[test]
fn examples_are_chosen_from_a_page() {
    let mut h = start_in(None, None);
    shot(&mut h, "241-home");
    push(&mut h, "Architecture examples");
    h.run_steps(20);
    shot(&mut h, "242-examples");
    push(&mut h, "News reader");
    h.run_steps(5);
    assert!(h.state().dialog.is_none());
    let first = model(&h);
    assert_eq!((&*first.landscape.name, &*h.state().diagram().unwrap().name), ("News reader", "A reader and many sites"));
    shot(&mut h, "243-news-reader");
    // it's like any other project: one name changes everywhere
    let id = object(&h, "Feed fetcher").id.clone();
    h.state_mut().rename_record(Kind::Object, &id, "Feed collector");
    show(&mut h, "Inside the news reader");
    assert!(painted_name(&h, "Feed collector"));
    undo(&mut h);
    assert!(painted_name(&h, "Feed fetcher"));
    // the same one again, from the window for a new project
    h.state_mut().ask_new_project();
    h.run_steps(3);
    push(&mut h, "Start with an example");
    h.run_steps(20);
    press(&mut h, Key::Escape);
    assert!(h.state().dialog.is_none(), "it can be left");
    h.state_mut().ask_new_project();
    h.run_steps(3);
    push(&mut h, "Start with an example");
    h.run_steps(20);
    push(&mut h, "News reader");
    let second = model(&h);
    assert_eq!(h.state().projects.len(), 2);
    assert!(second.objects.keys().all(|o| !first.objects.contains_key(o)) && second.objects.len() == first.objects.len());
}

/// All of them open, with every diagram and flow, in both looks.
#[test]
fn every_example_opens() {
    let mut h = start_in(None, None);
    h.state_mut().prefs.dark = true;
    h.state_mut().ask_template();
    h.run_steps(20);
    shot(&mut h, "244-examples-dark");
    h.state_mut().dialog = None;
    h.state_mut().prefs.dark = false;
    for t in ours() {
        h.state_mut().open_template(t.key);
        h.run_steps(3);
        let m = model(&h);
        for d in m.diagrams.values() {
            h.state_mut().show_diagram(&d.id);
            h.run_steps(2);
            assert_eq!(h.state().diagram().unwrap().id, d.id);
        }
        assert!(!h.state().session().unwrap().is_dirty() || h.state().session().unwrap().can_undo().is_none(), "looking changes nothing");
    }
    h.state_mut().open_template("deployment");
    show(&mut h, "Regions and zones");
    let f = model(&h).flows.values().find(|f| f.name == "A zone fails").unwrap().id.clone();
    h.state_mut().show_flow(&f, None);
    h.run_steps(5);
    shot(&mut h, "245-deployment-flow");
}
