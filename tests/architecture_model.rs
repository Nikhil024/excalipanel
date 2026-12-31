//! F03, F04, F05, M01: how records fit together, and that transactions keep it that way.

use excalidraw_rs::architecture::*;
use serde_json::{Map, Value, json};
use std::sync::Arc;

fn read(name: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/architecture").join(name);
    std::fs::read_to_string(p).unwrap()
}

fn two_views() -> Project {
    Project::parse(&read("two-views.excalipanel")).unwrap()
}

fn map(v: Value) -> Map<String, Value> {
    v.as_object().unwrap().clone()
}

fn object(id: &str, name: &str, kind: ObjectKind, parent: &str, domain: &str) -> Command {
    Command::Put {
        record: Record::Object(Arc::new(Object {
            id: id.into(),
            name: name.into(),
            kind,
            parent: Some(parent.into()),
            domain: domain.into(),
            ..Default::default()
        })),
    }
}

fn transaction(revision: u64, commands: Vec<Command>) -> Transaction {
    Transaction { revision, author: "Ann".into(), time: 1000, label: String::new(), commands }
}

/// A project to try things on, and the ids of its domain and that one's root.
struct Try {
    model: Model,
    revision: u64,
    domain: Id,
    root: Id,
}

impl Try {
    fn new() -> Try {
        let p = Project::empty("Acme", "Commerce");
        let d = p.model.domains.values().next().unwrap().clone();
        Try { model: p.model, revision: 0, domain: d.id.clone(), root: d.root.clone() }
    }
    fn run(&mut self, commands: Vec<Command>) -> Result<ChangeSet, Error> {
        let t = transaction(self.revision, commands);
        run(&mut self.model, &mut self.revision, &t)
    }
    fn code(&mut self, commands: Vec<Command>) -> Code {
        let before = self.model.clone();
        let revision = self.revision;
        let e = self.run(commands).unwrap_err();
        assert_eq!((&self.model, self.revision), (&before, revision), "nothing may change");
        e.code
    }
    fn system(&self, id: &str, name: &str) -> Command {
        object(id, name, ObjectKind::System, &self.root, &self.domain)
    }
    fn inside(&self, id: &str, name: &str, kind: ObjectKind, parent: &str) -> Command {
        object(id, name, kind, parent, &self.domain)
    }
}

fn rename(id: &str, name: &str) -> Command {
    Command::Patch { kind: Kind::Object, id: id.into(), fields: map(json!({ "name": name })) }
}

#[test]
fn each_broken_project_is_told_what_is_wrong_first() {
    let expected: Value = serde_json::from_str(&read("invalid/expected.json")).unwrap();
    let mut wrong = vec![];
    for (name, e) in expected.as_object().unwrap() {
        let p = Project::parse(&read(&format!("invalid/{name}.excalipanel"))).unwrap();
        let soft = e["soft"] == true;
        let hard = p.model.problems();
        let found = if soft { p.dangling() } else { hard.clone() };
        let got = found.first().map(|f| json!({ "code": f.code, "id": f.id, "field": f.field }));
        let want = json!({ "code": e["code"], "id": e["id"], "field": e["field"] });
        if got.as_ref() != Some(&want) || soft && !hard.is_empty() {
            wrong.push(format!("{name}: {want} but {got:?}"));
        }
        assert_eq!(Session::read(&read(&format!("invalid/{name}.excalipanel"))).is_ok(), soft, "{name}");
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let p = two_views();
    assert_eq!((p.model.problems(), p.dangling()), (vec![], vec![]));
}

#[test]
fn neighbours_are_found_without_searching() {
    let p = two_views();
    let g = Graph::new(&p.model);
    for o in p.model.objects.values() {
        let mut children: Vec<_> = p.model.objects.values().filter(|c| c.parent.as_ref() == Some(&o.id)).map(|c| &c.id).collect();
        let mut found: Vec<_> = g.children(&o.id).iter().collect();
        children.sort();
        found.sort();
        assert_eq!(children, found);
        let out: Vec<_> = p.model.connections.values().filter(|c| c.from == o.id).map(|c| &c.id).collect();
        assert_eq!(out, g.outgoing(&o.id).iter().collect::<Vec<_>>());
        let shown: Vec<_> = p.model.diagrams.values().filter(|d| d.placements.values().any(|p| p.object == o.id)).map(|d| &d.id).collect();
        assert_eq!(shown, g.shown_in(&o.id).iter().collect::<Vec<_>>());
    }
}

#[test]
fn a_service_can_be_on_no_diagram() {
    let mut t = Try::new();
    t.run(vec![t.system("shop", "Shop"), t.inside("api", "API", ObjectKind::App, "shop")]).unwrap();
    let g = Graph::new(&t.model);
    assert!(g.shown_in("api").is_empty());
    assert_eq!(g.children("shop"), ["api"]);
    assert_eq!(t.model.path_of("api"), "Shop / API");
    assert_eq!(t.model.problems(), vec![]);
}

#[test]
fn an_object_has_a_place_of_its_own_on_each_diagram() {
    let mut p = two_views();
    let before = p.model.clone();
    let on: Vec<(Id, Placement)> = before
        .diagrams
        .values()
        .flat_map(|d| d.placements.values().filter(|p| p.object == "shop").map(|p| (d.id.clone(), p.clone())))
        .collect();
    assert_eq!(on.len(), 2);
    assert_ne!((on[0].1.x, on[0].1.y), (on[1].1.x, on[1].1.y));
    let (diagram, place) = &on[0];
    let mut places = Map::new();
    places.insert(place.id.clone(), json!({ "x": 999.0, "y": -5.0 }));
    let c = Command::Patch { kind: Kind::Diagram, id: diagram.clone(), fields: map(json!({ "placements": places })) };
    let mut revision = p.revision;
    let set = run(&mut p.model, &mut revision, &transaction(p.revision, vec![c])).unwrap();
    assert_eq!(set.changes.iter().map(|c| (c.kind, &c.id)).collect::<Vec<_>>(), [(Kind::Diagram, diagram)]);
    assert_eq!(p.model.objects, before.objects);
    assert_eq!(p.model.diagrams[diagram].placements[&place.id].x, 999.0);
    assert_eq!(p.model.diagrams[&on[1].0], before.diagrams[&on[1].0]);
}

#[test]
fn a_batch_with_one_broken_part_changes_nothing() {
    let mut t = Try::new();
    let good = [t.system("a", "A"), t.system("b", "B")];
    assert_eq!(t.code([&good[..], &[t.inside("c", "C", ObjectKind::App, "nowhere")]].concat()), Code::MissingReference);
    assert_eq!(t.code([&good[..], &[Command::Delete { kind: Kind::Object, id: "zz".into() }]].concat()), Code::NotFound);
    assert_eq!(t.code([&good[..], &[t.system("a", "Other")]].concat()), Code::DuplicateId);
    assert_eq!(t.code([&good[..], &[rename("a", "  ")]].concat()), Code::EmptyName);
    let fields = map(json!({ "colour": "red" }));
    assert_eq!(t.code([&good[..], &[Command::Patch { kind: Kind::Object, id: "a".into(), fields }]].concat()), Code::InvalidField);
    let fields = map(json!({ "parent": "b" }));
    assert_eq!(t.code([&good[..], &[Command::Patch { kind: Kind::Object, id: "a".into(), fields }]].concat()), Code::InvalidField);
    // and parts may refer to later ones
    let set = t.run(vec![t.inside("c", "C", ObjectKind::App, "a"), good[0].clone(), good[1].clone()]).unwrap();
    assert_eq!((set.revision, set.changes.len()), (1, 3));
}

#[test]
fn whoever_missed_a_change_is_refused() {
    let mut t = Try::new();
    t.run(vec![t.system("a", "A")]).unwrap();
    let late = transaction(0, vec![rename("a", "Late")]);
    let e = run(&mut t.model, &mut t.revision, &late).unwrap_err();
    assert_eq!(e.code, Code::Stale);
    assert_eq!((t.model.objects["a"].name.as_str(), t.revision), ("A", 1));
}

#[test]
fn doing_it_all_again_gives_the_same() {
    let start = two_views();
    let list = [
        vec![rename("shop", "Checkout")],
        vec![Command::Delete { kind: Kind::Object, id: "bank".into() }],
        vec![Command::Patch { kind: Kind::Object, id: "shop".into(), fields: map(json!({ "caption": "Sells", "status": "future" })) }],
    ];
    let mut ends = vec![];
    for _ in 0..2 {
        let (mut m, mut r) = (start.model.clone(), start.revision);
        let mut sets = vec![];
        for commands in &list {
            let t = transaction(r, commands.clone());
            // also when it went through JSON
            let t: Transaction = serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
            sets.push(run(&mut m, &mut r, &t).unwrap());
        }
        ends.push((m.clone(), r));
        for s in sets.iter().rev() {
            swap(&mut m, s, true);
        }
        assert_eq!(m, start.model, "undoing all of it");
    }
    assert_eq!(ends[0], ends[1]);
    assert_eq!(ends[0].1, start.revision + 3);
}

#[test]
fn nothing_done_is_no_revision() {
    let mut t = Try::new();
    t.run(vec![t.system("a", "A")]).unwrap();
    let set = t.run(vec![rename("a", "A")]).unwrap();
    assert!(set.changes.is_empty());
    assert_eq!(t.revision, 1);
}

#[test]
fn names_count_where_they_are() {
    use ObjectKind::{Actor, App, Component, Group, Root, Store, System};
    let mut t = Try::new();
    t.run(vec![
        t.system("orders", "Orders"),
        t.system("billing", "Billing"),
        t.inside("db1", "DB", Store, "orders"),
        t.inside("db2", "DB", Store, "billing"),
    ])
    .unwrap();
    assert_eq!(t.code(vec![t.inside("db3", "DB", Store, "orders")]), Code::DuplicateName);
    assert_eq!(t.code(vec![t.inside("db3", "  db ", App, "orders")]), Code::DuplicateName);
    assert_eq!(t.code(vec![t.system("o", "ORDERS")]), Code::DuplicateName);
    assert_eq!(t.code(vec![t.inside("x", "orders", App, "orders")]), Code::EnclosingName);
    assert_eq!(t.code(vec![t.inside("x", "Orders", Component, "db1")]), Code::EnclosingName);
    assert_eq!(t.code(vec![rename("orders", "db")]), Code::EnclosingName);
    // moving counts as well
    assert_eq!(t.code(vec![Command::Move { object: "db2".into(), parent: "orders".into() }]), Code::DuplicateName);
    // spaces inside count as one, and what was typed stays
    t.run(vec![t.system("p", "Order  Portal")]).unwrap();
    assert_eq!(t.model.objects["p"].name, "Order  Portal");
    assert_eq!(t.code(vec![t.system("q", "order portal")]), Code::DuplicateName);
    // a group may be called as a system
    t.run(vec![t.inside("g", "Orders", Group, &t.root)]).unwrap();
    assert_eq!(t.code(vec![t.inside("g2", "orders", Group, &t.root)]), Code::DuplicateName);
}

#[test]
fn kinds_only_fit_where_c4_has_them() {
    use ObjectKind::{Actor, App, Component, Group, Root, Store, System};
    let mut t = Try::new();
    let root = t.root.clone();
    t.run(vec![
        t.inside("user", "User", Actor, &root),
        t.system("shop", "Shop"),
        t.inside("web", "Web", App, "shop"),
        t.inside("cart", "Cart", Component, "web"),
        t.inside("g", "Zone", Group, &root),
    ])
    .unwrap();
    for (kind, parent) in [
        (App, root.as_str()),
        (Store, "user"),
        (System, "shop"),
        (Component, "shop"),
        (Component, "cart"),
        (App, "g"),
        (Actor, "shop"),
        (App, "web"),
    ] {
        assert_eq!(t.code(vec![t.inside("x", "X", kind, parent)]), Code::WrongTarget, "{kind:?} in {parent}");
    }
    assert_eq!(t.code(vec![Command::Move { object: "web".into(), parent: "cart".into() }]), Code::Cycle);
    // groups are beside all that
    let fields = |v| map(v);
    t.run(vec![Command::Patch { kind: Kind::Object, id: "web".into(), fields: fields(json!({ "groups": ["g"] })) }]).unwrap();
    assert_eq!(t.model.objects["web"].parent.as_deref(), Some("shop"));
    t.run(vec![Command::Delete { kind: Kind::Object, id: "g".into() }]).unwrap();
    assert!(t.model.objects["web"].groups.is_empty());
}

#[test]
fn moving_takes_all_along_to_another_domain() {
    let mut t = Try::new();
    let [d, r] = domain_records("ops", "ops-root", "Operations", 1.0);
    t.run(vec![Command::Put { record: d }, Command::Put { record: r }, t.system("s", "S"), t.inside("a", "A", ObjectKind::App, "s")]).unwrap();
    t.run(vec![Command::Move { object: "s".into(), parent: "ops-root".into() }]).unwrap();
    assert!(["s", "a"].iter().all(|o| t.model.objects[*o].domain == "ops"));
}

#[test]
fn what_an_unknown_version_added_is_not_cut_loose() {
    let mut p = two_views();
    let mut d = p.model.diagrams.values().next().unwrap().clone();
    Arc::make_mut(&mut d).extra.insert("hotspots".into(), json!([{ "on": "bank" }]));
    p.model.diagrams.insert(d.id.clone(), d);
    let mut r = p.revision;
    let t = transaction(r, vec![Command::Delete { kind: Kind::Object, id: "bank".into() }]);
    assert_eq!(run(&mut p.model, &mut r, &t).unwrap_err().code, Code::InUse);
    assert!(p.model.objects.contains_key("bank"));
}
