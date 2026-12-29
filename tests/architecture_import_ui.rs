//! Importing models and drawings, and exporting them, in the real application.

mod support;
use excalidraw_rs::architecture_ui::{Format, Giving, SAMPLE, SCHEMA};
use excalidraw_rs::model::{Element, Scene};
use support::*;

/// X03: a model is looked at before it's imported, mistakes lead to their line, and what's new is shown.
#[test]
fn models_are_imported() {
    let dir = folder("import");
    let mut h = start_in(None, None);
    push(&mut h, "New architecture project");
    push(&mut h, "Import a model…");
    assert_eq!(h.state().page(), Some(Page::Import));
    let was = model(&h);
    push(&mut h, "Show a sample");
    h.run_steps(3);
    let found = h.state().architecture.importing.found().unwrap().clone();
    assert!(found.issues.is_empty(), "{:?}", found.issues);
    shot(&mut h, "125-import");
    // with two mistakes
    let wrong = SAMPLE.replace("parent: shop\n    technologies", "parent: shp\n    technologies").replace("to: bank", "to: nobody");
    h.state_mut().architecture.importing.text = wrong.clone();
    h.run_steps(3);
    shot(&mut h, "126-import-mistakes");
    push(&mut h, "Import");
    assert_eq!(model(&h), was, "nothing is imported as long as something is wrong");
    push(&mut h, "objects[0].parent: There's nothing with the id `shp`.");
    h.run_steps(2);
    // the line is selected, so typing replaces it
    write(&mut h, "    parent: shop");
    let text = &h.state().architecture.importing.text;
    assert!(text.contains("    parent: shop\n    technologies"), "{text}");
    assert_eq!(h.state().architecture.importing.found().unwrap().issues.len(), 1);
    // from a file, in one step
    let file = dir.join("shop.yaml");
    std::fs::write(&file, SAMPLE).unwrap();
    let ctx = h.ctx.clone();
    h.state_mut().open_path(&ctx, &file);
    h.run_steps(3);
    assert_eq!(h.state().projects.len(), 1, "it's for the project that's open");
    push(&mut h, "Import");
    h.run_steps(3);
    assert_eq!(h.state().page(), Some(Page::Viewer));
    let m = model(&h);
    assert_eq!((m.objects.len() - was.objects.len(), m.connections.len()), (5 + 2, 1), "with two domains");
    h.state_mut().toast = None;
    shot(&mut h, "127-imported");
    undo(&mut h);
    assert_eq!(model(&h), was);
    // the schema and the sample agree on what there is
    let schema: serde_json::Value = serde_json::from_str(SCHEMA).unwrap();
    for word in ["domains", "tagGroups", "technologies", "teams", "objects", "connections"] {
        assert!(schema["properties"][word].is_object() && SAMPLE.contains(&format!("\n{word}:")), "{word}");
    }
    // without a project it's for a new one
    let mut h = start_in(None, None);
    let ctx = h.ctx.clone();
    h.state_mut().open_path(&ctx, &file);
    h.run_steps(3);
    assert_eq!((h.state().page(), h.state().projects.len()), (Some(Page::Import), 1));
}

fn drawing() -> Scene {
    let el = |v: serde_json::Value| Element::from_json(&v).unwrap();
    let text = |id: &str, of: &str, s: &str, x: f64, y: f64| {
        el(serde_json::json!({ "id": id, "type": "text", "x": x, "y": y, "width": 60, "height": 25, "text": s, "originalText": s, "containerId": of, "fontSize": 20, "fontFamily": 5 }))
    };
    let shape = |id: &str, kind: &str, x: f64, bound: &[(&str, &str)]| {
        let b: Vec<_> = bound.iter().map(|(i, k)| serde_json::json!({ "id": i, "type": k })).collect();
        el(serde_json::json!({ "id": id, "type": kind, "x": x, "y": 100, "width": 200, "height": 120, "boundElements": b }))
    };
    let arrow = |id: &str, a: &str, b: &str, x: f64| {
        let end = |i: &str| serde_json::json!({ "elementId": i, "fixedPoint": [0.5001, 0.5001], "mode": "orbit" });
        el(serde_json::json!({ "id": id, "type": "arrow", "x": x, "y": 160, "width": 100, "height": 0, "points": [[0, 0], [100, 0]], "endArrowhead": "arrow",
            "startBinding": end(a), "endBinding": end(b), "boundElements": [{ "id": format!("{id}-t"), "type": "text" }] }))
    };
    let elements = vec![
        shape("s1", "rectangle", 0.0, &[("t1", "text"), ("a1", "arrow")]),
        text("t1", "s1", "Bank", 70.0, 150.0),
        shape("s2", "ellipse", 320.0, &[("t2", "text"), ("a1", "arrow"), ("a2", "arrow")]),
        text("t2", "s2", "Orders database", 360.0, 150.0),
        shape("s3", "diamond", 640.0, &[("t3", "text"), ("a2", "arrow")]),
        text("t3", "s3", "Maybe?", 700.0, 150.0),
        arrow("a1", "s1", "s2", 205.0),
        text("a1-t", "a1", "asks", 240.0, 150.0),
        arrow("a2", "s2", "s3", 525.0),
        text("a2-t", "a2", "decides", 560.0, 150.0),
        el(serde_json::json!({ "id": "free", "type": "freedraw", "x": 0, "y": 300, "width": 50, "height": 20, "points": [[0, 0], [25, 20], [50, 0]] })),
        el(serde_json::json!({ "id": "note", "type": "text", "x": 200, "y": 300, "width": 90, "height": 25, "text": "By hand", "originalText": "By hand", "fontSize": 20, "fontFamily": 5 })),
    ];
    Scene { elements: elements.into_iter().map(Arc::new).collect(), ..Default::default() }
}

/// X04: shapes only become objects where the user says so, and all else stays.
#[test]
fn drawings_are_mapped_by_hand() {
    let dir = folder("drawings");
    let mut h = two_views(None);
    let was = model(&h);
    let file = dir.join("sketch.excalidraw");
    std::fs::write(&file, drawing().to_file()).unwrap();
    let ctx = h.ctx.clone();
    let shop = object(&h, "Shop").id.clone();
    h.state_mut().carry_out("Add", vec![Command::Put { record: Record::Diagram(Arc::new(Diagram { id: "empty".into(), name: "Empty".into(), scope: was.objects[&shop].parent.clone().unwrap(), ..Default::default() })) }]);
    show(&mut h, "Empty");
    h.state_mut().bring_in(&ctx, &file);
    h.run_steps(3);
    let Some(Dialog::Architecture(ArchitectureDialog::Shapes(s))) = &h.state().dialog else { panic!("it asks") };
    assert!(s.choices.values().all(|c| *c == Choice::Sketch), "nothing is taken for an object by its name");
    assert_eq!(s.found.iter().find(|c| c.text == "Bank").unwrap().alike.len(), 1, "but it's said");
    assert_eq!(s.found.iter().find(|c| c.text == "Orders database").unwrap().kind, Some(ObjectKind::Store));
    // Bank is the one in the model, the database is something new, and the third stays
    let choose = |h: &mut H, name: &str, what: &str| {
        let r = h.get_by_role_and_label(egui::accesskit::Role::ComboBox, &format!("{name} is")).rect();
        click(h, r.center());
        push(h, what);
    };
    choose(&mut h, "Bank", "Object in the model");
    choose(&mut h, "Orders database", "New object");
    retype(&mut h, "Name for Orders database", "Orders");
    h.run_steps(2);
    shot(&mut h, "128-shapes");
    push(&mut h, "Make objects");
    assert!(h.state().dialog.is_none());
    let (m, d) = (model(&h), diagram(&h, "Empty"));
    assert_eq!(m.objects.len(), was.objects.len() + 1);
    assert_eq!(d.placements.len(), 2);
    assert_eq!(placed(&h, "Empty", "Bank").unwrap().object, object(&h, "Bank").id);
    let c = m.connections.values().find(|c| c.name == "asks").unwrap();
    assert_eq!((m.name_of(Kind::Object, &c.from), m.name_of(Kind::Object, &c.to)), ("Bank".into(), "Orders".into()));
    // the sketch, its arrow, what's drawn by hand and the note are there
    let texts: Vec<String> = d.drawing.iter().map(|e| e.source_text().to_string()).filter(|t| !t.is_empty()).collect();
    assert_eq!(texts, ["Maybe?", "decides", "By hand"]);
    assert!(d.drawing.iter().any(|e| e.kind == excalidraw_rs::model::Kind::Freedraw));
    let a = d.drawing.iter().find(|e| e.kind == excalidraw_rs::model::Kind::Arrow).unwrap();
    assert_eq!(a.start_binding.as_ref().unwrap().element_id, placed(&h, "Empty", "Orders").unwrap().id, "it's at the object now");
    press(&mut h, Key::Escape);
    h.state_mut().fit(false);
    shot(&mut h, "129-mapped");
    undo(&mut h);
    assert_eq!(model(&h).objects.len(), was.objects.len(), "one step");
    assert_eq!(diagram(&h, "Empty").drawing.len(), 12, "the drawing itself was another one");
}

/// X04: a diagram that's exported opens as a drawing, and is known again here if it kept its marks.
#[test]
fn diagrams_go_out_as_drawings_and_come_back() {
    let dir = folder("round");
    let mut h = two_views(None);
    let id = diagram(&h, "Business").id.clone();
    let ctx = h.ctx.clone();
    for (redact, file) in [(false, "marked.excalidraw"), (true, "bare.excalidraw")] {
        let bytes = h.state().given(&Giving { scope: Scope::Diagram(id.clone()), format: Format::Drawing, redact, problem: None }).unwrap();
        std::fs::write(dir.join(file), bytes).unwrap();
    }
    let read = |f: &str| Scene::parse(&std::fs::read_to_string(dir.join(f)).unwrap()).unwrap();
    assert!(read("bare.excalidraw").elements.iter().all(|e| e.custom("excalipanel").is_none() && !e.locked));
    assert_eq!(read("marked.excalidraw").elements.len(), read("bare.excalidraw").elements.len());
    let scope = diagram(&h, "Business").scope.clone();
    for (id, name) in [("again", "Again"), ("other", "Other")] {
        let d = Diagram { id: id.into(), name: name.into(), scope: scope.clone(), ..Default::default() };
        assert!(h.state_mut().carry_out("Add", vec![Command::Put { record: Record::Diagram(Arc::new(d)) }]));
    }
    let was = model(&h);
    show(&mut h, "Again");
    h.state_mut().bring_in(&ctx, &dir.join("marked.excalidraw"));
    h.run_steps(3);
    let Some(Dialog::Architecture(ArchitectureDialog::Shapes(s))) = &h.state().dialog else { panic!("it asks") };
    assert!(s.choices.values().all(|c| matches!(c, Choice::Known(_))), "it's known what they were");
    push(&mut h, "Make objects");
    let m = model(&h);
    assert_eq!((m.objects.len(), m.connections.len()), (was.objects.len(), was.connections.len()), "nothing was made twice");
    let d = diagram(&h, "Again");
    assert_eq!((d.placements.len(), d.edges.len(), d.drawing.len()), (2, 1, 0));
    // without marks each has to be said
    show(&mut h, "Other");
    h.state_mut().bring_in(&ctx, &dir.join("bare.excalidraw"));
    h.run_steps(3);
    let Some(Dialog::Architecture(ArchitectureDialog::Shapes(s))) = &h.state().dialog else { panic!("it asks") };
    assert!(s.choices.values().all(|c| *c == Choice::Sketch));
    push(&mut h, "Leave them all");
    assert!(diagram(&h, "Other").placements.is_empty() && !diagram(&h, "Other").drawing.is_empty());
    // as a drawing like any other
    h.state_mut().open_path(&ctx, &dir.join("marked.excalidraw"));
    h.run_steps(3);
    assert!(h.state().session().is_none() && h.state().ed.elements().len() > 4);
}

/// X13: what a format can't have isn't made, and nothing larger is given instead.
#[test]
fn exports_say_what_they_cant() {
    let dir = folder("give");
    let mut h = start_in(None, None);
    h.state_mut().open_example();
    h.run_steps(3);
    h.state_mut().ask_give(None, None);
    h.run_steps(3);
    shot(&mut h, "130-export");
    let Some(Dialog::Architecture(ArchitectureDialog::Give(g))) = &h.state().dialog else { panic!("it asks") };
    assert_eq!(g.scope, Scope::Diagram(h.state().diagram().unwrap().id.clone()), "what's in front");
    let ctx = h.ctx.clone();
    h.state_mut().answered_for_tests(&ctx, excalidraw_rs::app::Ask::Give, dir.join("a.json"));
    let text = std::fs::read_to_string(dir.join("a.json")).unwrap();
    let e: Exchange = serde_json::from_str(&text).unwrap();
    assert_eq!((e.diagrams.len(), e.objects.len()), (1, 4));
    assert!(!text.contains("Support agent"));
    assert!(h.state().dialog.is_none());
    let commerce = model(&h).domains.values().find(|d| d.name == "Commerce").unwrap().id.clone();
    let shop = object(&h, "Shop").id.clone();
    let front = h.state().diagram().unwrap().id.clone();
    for f in Format::ALL {
        for s in [Scope::Landscape, Scope::Domain(commerce.clone()), Scope::Object(shop.clone()), Scope::Diagram(front.clone()), Scope::Object("gone".into())] {
            let done = h.state().given(&Giving { scope: s.clone(), format: *f, redact: true, problem: None });
            let there = s != Scope::Object("gone".into());
            assert_eq!(done.is_ok(), f.fits(&s) && there, "{f:?} {s:?}");
        }
    }
}
