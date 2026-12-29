//! F07 and F08: the history of a project, and its diagrams in the editor.

use excalidraw_rs::architecture::view::{Part, Wish, absorb, name_id, part, project, strangers};
use excalidraw_rs::architecture::*;
use excalidraw_rs::editor::{Editor, Handle, Ids, global_points};
use excalidraw_rs::model::{Element, Files, Kind as Shape, Scene};
use serde_json::json;
use std::collections::HashSet;

fn session() -> Session {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/architecture/two-views.excalipanel");
    Session::read(&std::fs::read_to_string(p).unwrap()).unwrap()
}

fn scene(s: &Session, d: &str) -> Scene {
    project(s.model(), &s.model().diagrams[d], &Files::new())
}

/// The placement of an object on a diagram.
fn at<'a>(s: &'a Session, d: &str, object: &str) -> &'a Placement {
    s.model().diagrams[d].placements.values().find(|p| p.object == object).unwrap()
}

/// Changes a diagram in an editor, as in a tab, and hands that to the project.
fn change(s: &mut Session, d: &str, f: impl FnOnce(&mut Editor)) -> (view::Absorbed, Result<ChangeSet, Error>) {
    let was = scene(s, d);
    let mut ed = Editor::new(was.clone());
    f(&mut ed);
    let a = absorb(s.model(), &s.model().diagrams[d], &was, &ed.scene);
    let done = s.run(&a.label, Some(d), a.commands.clone());
    (a, done)
}

fn drag(ed: &mut Editor, id: &str, by: [f64; 2]) {
    let from = ed.scene.elements.clone();
    ed.translate(&from, &Ids::from([id.to_string()]), by);
}

fn two_diagrams(s: &Session) -> [Id; 2] {
    let l: Vec<Id> = s.graph().shown_in("shop").to_vec();
    [l[0].clone(), l[1].clone()]
}

#[test]
fn the_same_diagram_gives_the_same_elements() {
    let s = session();
    for d in s.model().diagrams.keys() {
        let (a, b) = (scene(&s, d), scene(&s, d));
        assert_eq!(a.elements, b.elements);
        let ids: HashSet<_> = a.elements.iter().map(|e| &e.id).collect();
        assert_eq!(ids.len(), a.elements.len());
        // and it's a drawing like any other
        let again = Scene::parse(&a.to_file()).unwrap();
        assert_eq!(again.elements.len(), a.elements.len());
        let done = absorb(s.model(), &s.model().diagrams[d], &a, &b);
        assert!(done.commands.is_empty() && done.wishes.is_empty(), "{:?}", done.commands);
        let ed = Editor::new(a.clone());
        assert!(absorb(s.model(), &s.model().diagrams[d], &a, &ed.scene).commands.is_empty());
    }
}

#[test]
fn elements_are_named_after_what_they_show() {
    let s = session();
    let [d, _] = two_diagrams(&s);
    let sc = scene(&s, &d);
    let p = at(&s, &d, "shop");
    let e = sc.elements.iter().find(|e| e.id == p.id).unwrap();
    assert_eq!(part(e), Some(Part::Node { placement: p.id.clone(), object: "shop".into() }));
    assert_eq!((e.x, e.y), (p.x, p.y));
    let name = sc.elements.iter().find(|e| e.id == name_id(&p.id)).unwrap();
    assert_eq!(name.source_text(), s.model().objects["shop"].name);
    for v in s.model().diagrams[&d].edges.values() {
        let a = sc.elements.iter().find(|e| e.id == v.id).unwrap();
        assert_eq!(a.start_binding.as_ref().unwrap().element_id, v.from);
        assert_eq!(a.end_binding.as_ref().unwrap().element_id, v.to);
    }
}

#[test]
fn moving_and_sizing_stay_on_one_diagram() {
    let mut s = session();
    let [a, b] = two_diagrams(&s);
    let (id, x) = { let p = at(&s, &a, "shop"); (p.id.clone(), p.x) };
    let other = s.model().diagrams[&b].clone();
    let objects = s.model().objects.clone();
    let (did, done) = change(&mut s, &a, |ed| drag(ed, &id, [40.0, 0.0]));
    assert_eq!(did.label, "Move");
    assert_eq!(done.unwrap().changes.len(), 1);
    assert_eq!(at(&s, &a, "shop").x, x + 40.0);
    let w = at(&s, &a, "shop").width;
    let (did, _) = change(&mut s, &a, |ed| {
        let from = ed.scene.elements.clone();
        let e = ed.get(&id).unwrap();
        let to = [e.x + e.width + 60.0, e.y + e.height + 30.0];
        ed.resize(&from, &Ids::from([id.clone()]), Handle::SE, to, false, false);
    });
    assert_eq!(did.label, "Resize");
    assert_eq!(at(&s, &a, "shop").width, w + 60.0);
    assert_eq!(s.model().diagrams[&b], other);
    assert_eq!(s.model().objects, objects);
    // arrows that were worked out are again, and nothing of them is kept
    assert!(s.model().diagrams[&a].edges.values().filter(|v| v.points.is_empty()).count() > 0 || s.model().diagrams[&a].edges.is_empty());
}

#[test]
fn a_name_typed_on_a_diagram_is_that_of_the_object() {
    let mut s = session();
    let [a, b] = two_diagrams(&s);
    let id = name_id(&at(&s, &a, "shop").id);
    let (did, _) = change(&mut s, &a, |ed| ed.set_text(&id, "Checkout"));
    assert_eq!(did.label, "Rename");
    assert_eq!(s.model().objects["shop"].name, "Checkout");
    let other = scene(&s, &b);
    let there = name_id(&at(&s, &b, "shop").id);
    assert_eq!(other.elements.iter().find(|e| e.id == there).unwrap().source_text(), "Checkout");
    // nothing isn't a name
    let (did, _) = change(&mut s, &a, |ed| ed.set_text(&id, "  "));
    assert!(did.refused.is_some() && did.commands.is_empty());
}

#[test]
fn deleting_on_a_diagram_only_takes_it_off() {
    let mut s = session();
    let [a, _] = two_diagrams(&s);
    let id = at(&s, &a, "shop").id.clone();
    let before = s.model().clone();
    let (_, done) = change(&mut s, &a, |ed| ed.delete(&Ids::from([id.clone()])));
    done.unwrap();
    assert!(!s.model().diagrams[&a].placements.contains_key(&id));
    assert!(s.model().diagrams[&a].edges.values().all(|e| e.from != id && e.to != id));
    assert_eq!((&s.model().objects, &s.model().connections), (&before.objects, &before.connections));
    s.undo();
    assert_eq!(*s.model(), before);
}

#[test]
fn what_is_drawn_is_kept_as_it_is() {
    let mut s = session();
    let [a, b] = two_diagrams(&s);
    let had = s.model().diagrams[&a].drawing.len();
    let mut note = Element::new(Shape::Rectangle);
    (note.width, note.height) = (50.0, 50.0);
    note.set_custom("excalipanel", json!("from somewhere else"));
    note.set_custom("mine", json!({ "a": [1, null] }));
    note.link = Some("https://example.com".into());
    let id = note.id.clone();
    change(&mut s, &a, |ed| drop(ed.add(note.clone()))).1.unwrap();
    let d = &s.model().diagrams[&a];
    assert_eq!(d.drawing.len(), had + 1);
    assert_eq!(d.drawing.last(), Some(&note));
    assert_eq!(strangers(d), [id.as_str()]);
    // through the file and back
    let again = Session::read(&s.text()).unwrap();
    assert_eq!(again.model(), s.model());
    assert!(!s.model().diagrams[&b].drawing.iter().any(|e| e.id == id));
    // sent to the back, it's behind the objects
    change(&mut s, &a, |ed| {
        ed.selected = Ids::from([id.clone()]);
        ed.reorder(excalidraw_rs::editor::Order::Back);
    })
    .1
    .unwrap();
    assert_eq!(s.model().diagrams[&a].under.first().map(|e| &e.id), Some(&id));
}

#[test]
fn a_drawn_element_with_the_id_of_an_object_is_not_lost() {
    let mut s = session();
    let [a, _] = two_diagrams(&s);
    let taken = at(&s, &a, "shop").id.clone();
    let mut note = Element::new(Shape::Ellipse);
    (note.id, note.width, note.height) = (taken, 9.0, 9.0);
    let fields = json!({ "drawing": [note.to_json()] }).as_object().unwrap().clone();
    s.run("Draw", None, vec![Command::Patch { kind: Kind::Diagram, id: a.clone(), fields }]).unwrap();
    assert!(scene(&s, &a).elements.iter().any(|e| e.kind == Shape::Ellipse && e.width == 9.0));
}

#[test]
fn a_line_between_objects_asks_which_connection_it_is() {
    let mut s = session();
    let [a, _] = two_diagrams(&s);
    let ids: Vec<Id> = s.model().diagrams[&a].placements.keys().take(2).cloned().collect();
    let count = s.model().connections.len();
    let (did, _) = change(&mut s, &a, |ed| {
        let mut e = Element::new(Shape::Arrow);
        e.points = vec![[0.0, 0.0], [10.0, 10.0]];
        let id = ed.add(e);
        ed.connect(&id, Some(&ids[0]), Some(&ids[1]));
    });
    assert_eq!(did.wishes, [Wish::Connect { from: ids[0].clone(), to: ids[1].clone(), instead_of: None }]);
    assert!(did.commands.is_empty(), "nothing's left if it's cancelled");
    assert_eq!(s.model().connections.len(), count);
    // to nowhere, it's for something new
    let (did, _) = change(&mut s, &a, |ed| {
        let mut e = Element::new(Shape::Arrow);
        e.points = vec![[0.0, 0.0], [900.0, 900.0]];
        let id = ed.add(e);
        ed.connect(&id, Some(&ids[0]), None);
    });
    assert!(matches!(&did.wishes[..], [Wish::ConnectNew { from, to_it: false, .. }] if *from == ids[0]), "{:?}", did.wishes);
    assert!(did.commands.is_empty());
}

#[test]
fn steps_are_taken_back_across_diagrams() {
    let mut s = session();
    let [a, b] = two_diagrams(&s);
    let start = s.model().clone();
    let name = name_id(&at(&s, &a, "shop").id);
    let id = at(&s, &b, "shop").id.clone();
    change(&mut s, &a, |ed| ed.set_text(&name, "Checkout")).1.unwrap();
    change(&mut s, &b, |ed| drag(ed, &id, [10.0, 20.0])).1.unwrap();
    let end = s.model().clone();
    assert_eq!(s.can_undo(), Some("Move"));
    assert_eq!(s.undo(), Some(Some(b.clone())));
    assert_eq!(s.model().objects["shop"].name, "Checkout");
    assert_eq!(s.undo(), Some(Some(a.clone())));
    assert_eq!(*s.model(), start);
    assert!(s.undo().is_none());
    s.redo();
    s.redo();
    assert_eq!(*s.model(), end);
    // something else from there on, and there's nothing to do again
    s.undo();
    change(&mut s, &a, |ed| ed.set_text(&name, "Till")).1.unwrap();
    assert!(s.can_redo().is_none());
    // whoever hasn't seen that can't write over it
    let old = Transaction { revision: 0, author: String::new(), time: 0, label: String::new(), commands: vec![] };
    assert_eq!(s.carry_out(&old, None).unwrap_err().code, Code::Stale);
}

#[test]
fn it_is_saved_again_once_all_is_taken_back() {
    let mut s = session();
    s.saved_to(std::path::Path::new("x.excalipanel"));
    let [a, _] = two_diagrams(&s);
    let id = at(&s, &a, "shop").id.clone();
    assert!(!s.is_dirty());
    change(&mut s, &a, |ed| drag(ed, &id, [10.0, 20.0])).1.unwrap();
    assert!(s.is_dirty());
    s.undo();
    assert!(!s.is_dirty());
    s.redo();
    s.saved_to(std::path::Path::new("x.excalipanel"));
    s.undo();
    assert!(s.is_dirty());
    change(&mut s, &a, |ed| drag(ed, &id, [1.0, 1.0])).1.unwrap();
    assert!(s.is_dirty(), "another way to as many steps isn't the same");
}

#[test]
fn parallel_connections_do_not_lie_on_each_other() {
    let mut s = session();
    let [a, _] = two_diagrams(&s);
    let d = s.model().diagrams[&a].clone();
    let v = d.edges.values().next().unwrap().clone();
    let c = s.model().connections[&v.connection].clone();
    let mut list = vec![];
    for i in 0..2 {
        let n = Connection { id: format!("more{i}"), name: format!("More {i}"), from: c.to.clone(), to: c.from.clone(), ..Default::default() };
        list.push(Command::Put { record: Record::Connection(n.into()) });
        let e = EdgeView { id: format!("e{i}"), connection: format!("more{i}"), from: v.to.clone(), to: v.from.clone(), ..Default::default() };
        list.push(Command::Show { diagram: a.clone(), edge: e });
    }
    s.run("Connect", Some(&a), list).unwrap();
    let sc = scene(&s, &a);
    let mids: Vec<_> = [v.id.as_str(), "e0", "e1"]
        .iter()
        .map(|id| global_points(sc.elements.iter().find(|e| e.id == *id).unwrap())[1])
        .collect();
    for i in 0..3 {
        for j in 0..i {
            let d = (mids[i][0] - mids[j][0]).hypot(mids[i][1] - mids[j][1]);
            assert!(d > 30.0, "{mids:?}");
        }
    }
}
