//! Landscapes and domains: switching, moving between them, copying and deleting.

mod support;
use support::*;

fn put(r: Record) -> Command {
    Command::Put { record: r }
}

fn thing(id: &str, name: &str, kind: ObjectKind, parent: &str, domain: &str) -> Command {
    put(Record::Object(Arc::new(Object { id: id.into(), name: name.into(), kind, parent: Some(parent.into()), domain: domain.into(), ..Default::default() })))
}

/// Sales with Shop and Payments, which has API in it, and Finance with Ledger. Shop uses API, and API posts to Ledger.
fn two_domains(h: &mut H) {
    h.state_mut().new_project("Acme", "Sales", "Selling");
    h.run_steps(3);
    let (root, sales) = (diagram(h, "Selling").scope.clone(), model(h).domains.keys().next().unwrap().clone());
    let mut c: Vec<Command> = domain_records("finance", "finance-root", "Finance", 1.0).map(put).into();
    let line = |id: &str, name: &str, from: &str, to: &str| {
        put(Record::Connection(Arc::new(Connection { id: id.into(), name: name.into(), from: from.into(), to: to.into(), ..Default::default() })))
    };
    c.extend([
        thing("shop", "Shop", ObjectKind::System, &root, &sales),
        thing("payments", "Payments", ObjectKind::System, &root, &sales),
        thing("api", "API", ObjectKind::App, "payments", &sales),
        thing("ledger", "Ledger", ObjectKind::System, "finance-root", "finance"),
        line("uses", "Uses", "shop", "api"),
        line("posts", "Posts", "api", "ledger"),
        put(Record::Diagram(Arc::new(Diagram { id: "inside".into(), name: "Inside".into(), level: Level::App, scope: "payments".into(), ..Default::default() }))),
        put(Record::Diagram(Arc::new(Diagram { id: "money".into(), name: "Money".into(), scope: "finance-root".into(), ..Default::default() }))),
    ]);
    let d = diagram(h, "Selling").id.clone();
    let place = |id: &str, o: &str, x: f64| Command::Place {
        diagram: d.clone(),
        placement: Placement { id: id.into(), object: o.into(), x, y: 150.0, width: 240.0, height: 150.0, ..Default::default() },
    };
    c.extend([place("p-shop", "shop", 60.0), place("p-payments", "payments", 460.0)]);
    let lower = EdgeView { id: "e-uses".into(), connection: "uses".into(), from: "p-shop".into(), to: "p-payments".into(), lower: true, ..Default::default() };
    c.push(Command::Show { diagram: d.clone(), edge: lower });
    assert!(h.state_mut().carry_out("Fill", c), "{:?}", h.state().toast);
    h.run_steps(3);
}

/// L01: domains are made, described, chosen and deleted, and the last one can't be.
#[test]
fn domains_are_managed() {
    let mut h = start_in(None, None);
    two_domains(&mut h);
    let p = in_tree(&h, "Finance");
    let menu = |h: &mut H, p: Pos2, entry: &str| {
        h.event(Event::PointerMoved(p));
        for pressed in [true, false] {
            h.event(Event::PointerButton { pos: p, button: PointerButton::Secondary, pressed, modifiers: NONE });
            h.step();
        }
        h.run_steps(2);
        push(h, entry);
    };
    menu(&mut h, p, "Name and description…");
    retype(&mut h, "Name", "Money matters");
    push(&mut h, "Save");
    assert_eq!(model(&h).domains["finance"].name, "Money matters");
    menu(&mut h, p, "Show this one first");
    assert_eq!(model(&h).landscape.default_domain.as_deref(), Some("finance"));
    // lists are about one of them, or all
    menu(&mut h, p, "Its diagrams");
    assert_eq!((h.state().page(), h.state().chosen_domain().as_deref()), (Some(Page::Diagrams), Some("finance")));
    assert_eq!(h.query_all_by_label("More for Money").count(), 1);
    assert_eq!(h.query_all_by_label("More for Selling").count(), 0);
    shot(&mut h, "111-one-domain");
    h.state_mut().domain_of_lists(None);
    h.run_steps(2);
    assert_eq!(h.query_all_by_label("More for Selling").count(), 1);
    // what goes with it is told before
    let sales = model(&h).domains.values().find(|d| d.name == "Sales").unwrap().id.clone();
    h.state_mut().ask_delete(Kind::Domain, &sales);
    h.run_steps(2);
    let Some(Dialog::Architecture(ArchitectureDialog::Delete { gone, problem: None, .. })) = &h.state().dialog else { panic!("it asks") };
    let of = |what: &str| gone.iter().find(|g| g.0 == what).map(|g| g.1.len()).unwrap_or_default();
    assert_eq!((of("Objects inside it"), of("Connections"), of("Diagrams inside it")), (3, 2, 2));
    shot(&mut h, "112-delete-domain");
    push(&mut h, "Delete everywhere");
    assert_eq!(model(&h).domains.len(), 1);
    assert!(h.state().diagram().is_none(), "the diagram in front went as well");
    h.state_mut().ask_delete(Kind::Domain, "finance");
    assert!(matches!(&h.state().dialog, Some(Dialog::Architecture(ArchitectureDialog::Delete { problem: Some(_), .. }))));
    h.run_steps(2);
    push(&mut h, "Cancel");
    undo(&mut h);
    assert_eq!(model(&h).domains.len(), 2);
}

/// L01: going from one project to another shows nothing of the first.
#[test]
fn landscapes_are_switched_and_deleted() {
    let dir = folder("switch");
    let mut h = start_in(Some(dir.join("settings")), None);
    two_domains(&mut h);
    let ctx = h.ctx.clone();
    assert!(h.state_mut().save_path(&ctx, &dir.join("acme.excalipanel")));
    h.state_mut().domain_of_lists(Some("finance"));
    h.state_mut().new_project("Other", "Main", "First");
    h.run_steps(3);
    assert!(h.state_mut().save_path(&ctx, &dir.join("other.excalipanel")));
    assert!(h.state().chosen_domain().is_none(), "Finance is a domain of the other one");
    push(&mut h, "Diagrams");
    assert_eq!(h.query_all_by_label("More for Selling").count(), 0);
    push(&mut h, "Landscape");
    shot(&mut h, "113-landscape-menu");
    push(&mut h, "Acme");
    assert_eq!(model(&h).landscape.name, "Acme");
    push(&mut h, "Diagrams");
    assert_eq!(h.query_all_by_label("More for Selling").count(), 1);
    assert_eq!(h.query_all_by_label("More for First").count(), 0);
    // only after it was asked
    push(&mut h, "Landscape");
    push(&mut h, "Delete this landscape…");
    shot(&mut h, "114-delete-landscape");
    push(&mut h, "Cancel");
    assert!(dir.join("acme.excalipanel").exists());
    push(&mut h, "Landscape");
    push(&mut h, "Delete this landscape…");
    push(&mut h, "Delete the file");
    assert!(!dir.join("acme.excalipanel").exists() && dir.join("other.excalipanel").exists());
    assert_eq!(h.state().projects.len(), 1);
    assert_eq!(model(&h).landscape.name, "Other");
}

/// L02: an object goes to another domain with all that's in it, and is still what it was where it's shown.
#[test]
fn objects_move_between_domains() {
    let mut h = start_in(None, None);
    two_domains(&mut h);
    // one of another domain is found and put here
    double_click(&mut h, (400.0, 620.0).into());
    write(&mut h, "ledg");
    press(&mut h, Key::Enter);
    assert_eq!(placed(&h, "Selling", "Ledger").unwrap().object, "ledger");
    assert_eq!(object(&h, "Ledger").domain, "finance");
    let was = model(&h);
    h.state_mut().move_object("payments", "finance-root");
    h.run_steps(2);
    let Some(Dialog::Architecture(ArchitectureDialog::Plan(p))) = &h.state().dialog else { panic!("it asks") };
    assert!(p.facts[0].contains("objects (2)") && p.facts[0].contains("inside them (1)") && p.facts[0].contains("connections (2)"), "{:?}", p.facts);
    shot(&mut h, "115-move-domain");
    push(&mut h, "Do it");
    let m = model(&h);
    assert_eq!((m.objects["payments"].domain.as_str(), m.objects["api"].domain.as_str()), ("finance", "finance"));
    let d = diagram(&h, "Selling");
    assert_eq!((d.placements["p-payments"].object.as_str(), d.edges.len()), ("payments", 1));
    undo(&mut h);
    assert_eq!(model(&h), was);
    // the name is taken there
    h.state_mut().rename_record(Kind::Object, "ledger", " payments");
    let was = model(&h);
    h.state_mut().move_object("payments", "finance-root");
    h.run_steps(2);
    let Some(Dialog::Architecture(ArchitectureDialog::Plan(p))) = &h.state().dialog else { panic!("it says why not") };
    assert_eq!(p.plan.blocked[0].code, Code::DuplicateName);
    push(&mut h, "Do it");
    assert_eq!(model(&h), was);
}

/// L03: copies are whole, lead to each other and not to the original, and don't have what's private.
#[test]
fn landscapes_are_copied() {
    let mut h = start_in(None, None);
    two_domains(&mut h);
    // what a later version could keep here
    let mut project = h.state().session().unwrap().project().clone();
    let d = Decision { id: "adr".into(), number: 1, title: "Secret".into(), ..Default::default() };
    project.model.decisions.insert("adr".into(), Arc::new(d));
    let o = Arc::make_mut(project.model.objects.get_mut("shop").unwrap());
    o.extra.insert("comments".into(), serde_json::json!(["Between us"]));
    Arc::make_mut(&mut project.model.landscape).extra.insert("shareToken".into(), "abc".into());
    let flow = Flow {
        id: "flow".into(),
        name: "Pay".into(),
        diagram: "inside".into(),
        steps: vec![Step { id: "s1".into(), title: "api".into(), detail: String::new(), kind: StepKind::Process { object: Some("api".into()) }, extra: Default::default() }],
        ..Default::default()
    };
    project.model.flows.insert("flow".into(), Arc::new(flow));
    assert!(project.model.problems().is_empty());
    let source = project.model.clone();

    let mut n = 0;
    let mut new_id = || {
        n += 1;
        format!("n{n}")
    };
    let copy = project.duplicate("Acme copy", &mut new_id, 5);
    assert!(copy.model.problems().is_empty() && copy.model.dangling().is_empty(), "{:?}", copy.model.problems());
    assert_eq!(amounts(&copy.model, None), amounts(&source, None));
    assert!(copy.model.decisions.is_empty() && copy.versions.is_empty() && copy.journal.is_empty());
    let text = copy.to_file();
    for secret in ["Between us", "shareToken", "Secret"] {
        assert!(!text.contains(secret), "{secret}");
    }
    let ids: Vec<&Id> = source.objects.keys().chain(source.connections.keys()).chain(source.diagrams.keys()).collect();
    let m = &copy.model;
    let new: Vec<&Id> = m.objects.keys().chain(m.connections.keys()).chain(m.diagrams.keys()).collect();
    assert!(ids.iter().all(|i| !new.contains(i)), "nothing leads back");
    assert_eq!(m.flows.values().next().unwrap().steps[0].title, "api", "a text stays, whatever it looks like");
    assert!(m.problems().is_empty() && m.objects.values().any(|o| o.kind == ObjectKind::System && o.name == "Shop"));

    // twice into one that has something already
    let mut target = copy.model.clone();
    for _ in 0..2 {
        let (c, _) = copied_into(&target, &source, &mut new_id);
        target = tried(&target, &c, 1).unwrap();
        assert!(target.problems().is_empty(), "{:?}", target.problems());
    }
    assert_eq!(amounts(&target, None), amounts(&source, None).map(|n| n * 3));
    let mut names: Vec<&str> = target.domains.values().map(|d| d.name.as_str()).collect();
    names.sort();
    assert_eq!(names, ["Finance", "Finance 2", "Finance 3", "Sales", "Sales 2", "Sales 3"]);
    for c in target.connections.values().filter(|c| c.name == "Posts") {
        // each from the API to the ledger of the same copy
        let (from, to) = (&target.objects[&c.from], &target.objects[&c.to]);
        assert_eq!((from.name.as_str(), to.name.as_str()), ("API", "Ledger"));
        let end = |d: &str| target.domains[d].name.rsplit_once(' ').map(|n| n.1.to_string());
        assert_eq!(end(&from.domain), end(&to.domain));
    }
    assert_eq!(target.flows.len(), 3);

    // the same with the menu
    let was = model(&h);
    push(&mut h, "Landscape");
    push(&mut h, "Duplicate as a new landscape");
    assert_eq!(model(&h).landscape.name, "Acme copy");
    assert!(h.state().tab_is_dirty(h.state().front_tab()));
    push(&mut h, "Landscape");
    push(&mut h, "Into Acme");
    h.run_steps(3);
    let m = model(&h);
    assert_eq!((m.landscape.name.as_str(), m.domains.len(), m.objects.len()), ("Acme", 4, was.objects.len() * 2));
    shot(&mut h, "116-copied-into");
    undo(&mut h);
    assert_eq!(model(&h), was);
}

/// Shop pays Bank, twice, and Shop's API posts to Bank's Ledger. One of the two goes through Broker. Ledger, Audit and
/// Archive go round in a circle, and Island is by itself.
fn web(h: &mut H) {
    h.state_mut().new_project("Acme", "Sales", "Selling");
    h.run_steps(3);
    let (root, sales) = (diagram(h, "Selling").scope.clone(), model(h).domains.keys().next().unwrap().clone());
    let line = |id: &str, name: &str, from: &str, to: &str, via: Option<&str>| {
        let c = Connection { id: id.into(), name: name.into(), from: from.into(), to: to.into(), via: via.map(Into::into), ..Default::default() };
        put(Record::Connection(Arc::new(c)))
    };
    let mut c = vec![];
    for (id, name, kind, parent) in [
        ("shop", "Shop", ObjectKind::System, &*root),
        ("bank", "Bank", ObjectKind::System, &root),
        ("broker", "Broker", ObjectKind::System, &root),
        ("island", "Island", ObjectKind::System, &root),
        ("api", "API", ObjectKind::App, "shop"),
        ("ledger", "Ledger", ObjectKind::App, "bank"),
        ("audit", "Audit", ObjectKind::App, "bank"),
        ("archive", "Archive", ObjectKind::Store, "bank"),
        ("validator", "Validator", ObjectKind::Component, "api"),
    ] {
        c.push(thing(id, name, kind, parent, &sales));
    }
    c.extend([
        line("pays", "Pays", "shop", "bank", None),
        line("refunds", "Refunds", "bank", "shop", Some("broker")),
        line("posts", "Posts", "api", "ledger", None),
        line("a", "Checks", "ledger", "audit", None),
        line("b", "Stores", "audit", "archive", None),
        line("c", "Restores", "archive", "ledger", None),
    ]);
    let d = diagram(h, "Selling").id.clone();
    for (d, n) in [(d, 1), ("second".to_string(), 2)] {
        if n == 2 {
            c.push(put(Record::Diagram(Arc::new(Diagram { id: d.clone(), name: "Second".into(), scope: root.clone(), order: 1.0, ..Default::default() }))));
        }
        for (o, x) in [("shop", 60.0), ("bank", 460.0)] {
            let p = Placement { id: format!("{o}{n}"), object: o.into(), x, y: 150.0, width: 240.0, height: 150.0, ..Default::default() };
            c.push(Command::Place { diagram: d.clone(), placement: p });
        }
        let e = EdgeView { id: format!("e{n}"), connection: "pays".into(), from: format!("shop{n}"), to: format!("bank{n}"), ..Default::default() };
        c.push(Command::Show { diagram: d, edge: e });
    }
    assert!(h.state_mut().carry_out("Fill", c), "{:?}", h.state().toast);
    h.run_steps(3);
}

/// L08: each connection counts once, wherever it's drawn, and circles come to an end.
#[test]
fn dependencies_are_explored() {
    let mut h = start_in(None, None);
    web(&mut h);
    let (m, g) = {
        let s = h.state().session().unwrap();
        (s.model().clone(), s.graph().clone())
    };
    let all = dependencies(&m, &g, "shop");
    let direct: Vec<&str> = all.iter().filter(|d| !d.lower).map(|d| d.connection.id.as_str()).collect();
    assert_eq!(direct, ["pays", "refunds"]);
    let lower: Vec<(&str, &str)> = all.iter().filter(|d| d.lower).map(|d| (d.connection.id.as_str(), d.far.as_str())).collect();
    assert_eq!(lower, [("posts", "ledger")]);
    assert_eq!(all.iter().filter(|d| d.connection.via.as_deref() == Some("broker")).count(), 1);
    assert!(dependencies(&m, &g, "broker").is_empty(), "what goes through it isn't its own");
    assert!(dependencies(&m, &g, "island").is_empty());
    let r = reach(&m, &g, "api", true);
    assert_eq!((r["ledger"], r["audit"], r["archive"], r.len()), (1, 2, 3, 3));
    assert_eq!(most_connected(&m, &g, None).as_deref(), Some("bank"));

    push(&mut h, "Dependencies");
    h.state_mut().show_dependencies("shop");
    h.run_steps(3);
    shot(&mut h, "117-dependencies");
    let there = |h: &H, l: &str| h.query_all_by_label(l).count();
    assert_eq!((there(&h, "Comes in (1)"), there(&h, "Goes out (2)")), (1, 1));
    push(&mut h, "Of what's inside");
    assert_eq!(there(&h, "Goes out (1)"), 1);
    push(&mut h, "Only through something");
    assert_eq!((there(&h, "Comes in (1)"), there(&h, "Goes out (0)")), (1, 1));
    push(&mut h, "Only through something");
    push(&mut h, "Of what's inside");
    // one of them, and on to its other end
    push(&mut h, "Refunds (Bank to Shop)");
    shot(&mut h, "118-dependency");
    push(&mut h, "Go on with Ledger");
    h.run_steps(2);
    // Bank is what Ledger is in, so what goes round in there counts here
    assert_eq!((there(&h, "Comes in (2)"), there(&h, "Goes out (1)")), (1, 1));
    push(&mut h, "The one before");
    assert_eq!(there(&h, "Goes out (2)"), 1);
}

/// L09: all of the model is there without any diagram, and looking at it changes nothing.
#[test]
fn the_model_shows_itself() {
    let mut h = start_in(None, None);
    web(&mut h);
    let was = model(&h);
    push(&mut h, "Model viewer");
    h.run_steps(3);
    shot(&mut h, "119-viewer");
    push(&mut h, "Open Shop");
    push(&mut h, "Open API");
    h.run_steps(2);
    let place = |h: &H, id: &str| {
        let s = h.state().session().unwrap();
        let open = ["shop".to_string(), "api".to_string()].into();
        layout(s.model(), s.graph(), None, &open).rect(id)
    };
    assert!(place(&h, "island").is_some(), "though it's on no diagram");
    let (shop, api, validator) = (place(&h, "shop").unwrap(), place(&h, "api").unwrap(), place(&h, "validator").unwrap());
    assert!(shop.contains_rect(api) && api.contains_rect(validator));
    assert!(place(&h, "ledger").is_none(), "Bank is closed");
    let lines = {
        let s = h.state().session().unwrap();
        lines(s.model(), &layout(s.model(), s.graph(), None, &["shop".to_string()].into()))
    };
    let of = |a: &str, b: &str| lines.iter().find(|l| l.0 == a && l.1 == b).map(|l| (l.2.clone(), l.3));
    assert_eq!(of("shop", "bank"), Some((vec!["pays".to_string()], false)));
    assert_eq!(of("api", "bank"), Some((vec!["posts".to_string()], true)));
    h.state_mut().show_in_viewer("api");
    h.run_steps(3);
    push(&mut h, "Posts (API to Ledger)");
    h.run_steps(2);
    shot(&mut h, "120-viewer-lower");
    push(&mut h, "Open all");
    push(&mut h, "Close all");
    assert_eq!(model(&h), was);
    assert!(h.state().can_undo(), "only what was there before");
    // from there to where it's drawn
    h.state_mut().show_in_viewer("bank");
    h.run_steps(3);
    push(&mut h, "Show on Second");
    assert_eq!((h.state().diagram().unwrap().name.as_str(), h.state().selected_object().unwrap().name.as_str()), ("Second", "Bank"));
    // an empty one
    h.state_mut().new_project("Empty", "Main", "First");
    h.run_steps(2);
    push(&mut h, "Model viewer");
    push(&mut h, "Dependencies");
    h.run_steps(3);
    assert_eq!(h.query_all_by_label("There's nothing in the model yet.").count(), 1);
}
