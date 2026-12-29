//! Makes objects of shapes that are only drawn. It's always the user who says what a shape stands for: nothing is taken
//! for an object just because it has the same name.

use super::{
    Command, Connection, Diagram, EdgeView, Id, Kind, Model, Object, ObjectKind, Placement, Record, known_word, plain_name, remap_elements, view,
};
use crate::model::{Element, Kind as Shape};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// A shape that could be an object.
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub element: Id,
    /// What's written in it.
    pub text: String,
    /// The kind that its text speaks of, if there is one.
    pub kind: Option<ObjectKind>,
    /// Objects with the same name. That's only to be looked at.
    pub alike: Vec<Id>,
    /// The object it was when it was exported from this project.
    pub was: Option<Id>,
}

/// An arrow that could be a connection, as both of its ends are at shapes.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub element: Id,
    pub text: String,
    /// The shapes, or the placements of objects that are there already.
    pub from: Id,
    pub to: Id,
    pub was: Option<Id>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Choice {
    /// It stays what it is.
    #[default]
    Sketch,
    New {
        name: String,
        kind: ObjectKind,
    },
    Known(Id),
}

fn label_of<'a>(all: &'a [Element], e: &Element) -> Option<&'a Element> {
    all.iter().find(|t| t.container_id.as_ref() == Some(&e.id))
}

/// The mark that an exported object has, if it's of this project.
fn origin(e: &Element, project: &str, field: &str) -> Option<Id> {
    let m = e.custom(view::KEY)?;
    (m.get("project")?.as_str()? == project).then(|| m.get(field)?.as_str().map(Id::from))?
}

/// What of a drawing could be of the model. Everything else is left alone.
pub fn candidates(m: &Model, d: &Diagram, project: &str, drawn: &[Element]) -> (Vec<Candidate>, Vec<Line>) {
    let is_shape = |e: &&Element| matches!(e.kind, Shape::Rectangle | Shape::Ellipse | Shape::Diamond) && e.part_of().is_none();
    let mut shapes = vec![];
    for e in drawn.iter().filter(is_shape) {
        let text = label_of(drawn, e).map(|t| t.source_text().split_whitespace().collect::<Vec<_>>().join(" ")).unwrap_or_default();
        let was = origin(e, project, "object").filter(|o| m.objects.contains_key(o));
        // a shape without a word could be anything
        if text.is_empty() && was.is_none() {
            continue;
        }
        let name = plain_name(&text);
        let alike = m.objects.values().filter(|o| o.kind != ObjectKind::Root && plain_name(&o.name) == name).map(|o| o.id.clone()).collect();
        shapes.push(Candidate { element: e.id.clone(), kind: known_word(&text), text, alike, was });
    }
    let known = |id: &Id| shapes.iter().any(|s| s.element == *id) || d.placements.contains_key(id);
    let mut lines = vec![];
    for e in drawn.iter().filter(|e| e.kind == Shape::Arrow) {
        let end = |b: &Option<crate::model::Binding>| b.as_ref().map(|b| b.element_id.clone()).filter(known);
        let (Some(from), Some(to)) = (end(&e.start_binding), end(&e.end_binding)) else { continue };
        if from != to {
            let text = label_of(drawn, e).map(|t| t.source_text().split_whitespace().collect::<Vec<_>>().join(" ")).unwrap_or_default();
            let was = origin(e, project, "connection").filter(|c| m.connections.contains_key(c));
            lines.push(Line { element: e.id.clone(), text, from, to, was });
        }
    }
    (shapes, lines)
}

/// Does what was chosen for the shapes on a diagram, and has the arrows between them be connections if that's wanted.
/// All else that's drawn stays, and arrows at a shape stay at the object it became.
pub fn convert_sketches(
    m: &Model,
    d: &Diagram,
    project: &str,
    choices: &HashMap<Id, Choice>,
    connect: bool,
    parent_of: &dyn Fn(ObjectKind) -> Option<Id>,
    new_id: &mut dyn FnMut() -> Id,
) -> Vec<Command> {
    let drawn: Vec<Element> = d.under.iter().chain(&d.drawing).cloned().collect();
    let (shapes, lines) = candidates(m, d, project, &drawn);
    let mut out = vec![];
    let mut places = vec![];
    // the shapes that became objects, by what's on the diagram in their place
    let mut became: HashMap<Id, Id> = HashMap::new();
    let mut objects: HashMap<Id, Id> = d.placements.values().map(|p| (p.id.clone(), p.object.clone())).collect();
    let mut gone: HashSet<Id> = HashSet::new();
    let mut z = d.placements.values().map(|p| p.z + 1.0).fold(0.0, f64::max);
    for s in &shapes {
        let Some(e) = drawn.iter().find(|e| e.id == s.element) else { continue };
        let object = match choices.get(&s.element) {
            None | Some(Choice::Sketch) => continue,
            Some(Choice::Known(o)) => o.clone(),
            Some(Choice::New { name, kind }) => {
                let Some(parent) = parent_of(*kind) else { continue };
                let domain = m.objects.get(&parent).map(|p| p.domain.clone()).unwrap_or_default();
                let id = new_id();
                let o = Object { id: id.clone(), name: name.clone(), kind: *kind, parent: Some(parent), domain, ..Default::default() };
                out.push(Command::Put { record: Record::Object(Arc::new(o)) });
                id
            }
        };
        // the one that's there already stands for it as well
        let there = d.placements.values().find(|p| p.object == object).map(|p| p.id.clone());
        let there = there.or_else(|| became.values().find(|p| objects.get(*p) == Some(&object)).cloned());
        let placement = there.unwrap_or_else(|| {
            let id = new_id();
            let p = Placement { id: id.clone(), object: object.clone(), x: e.x, y: e.y, width: e.width.max(120.0), height: e.height.max(80.0), z, ..Default::default() };
            z += 1.0;
            places.push(Command::Place { diagram: d.id.clone(), placement: p });
            id
        });
        objects.insert(placement.clone(), object);
        became.insert(s.element.clone(), placement);
        gone.insert(s.element.clone());
        gone.extend(label_of(&drawn, e).map(|t| t.id.clone()));
        gone.extend(drawn.iter().filter(|x| x.part_of() == Some(&*e.id)).map(|x| x.id.clone()));
    }
    out.extend(places);
    let on = |id: &Id| became.get(id).cloned().or_else(|| d.placements.contains_key(id).then(|| id.clone()));
    let mut shown: HashSet<Id> = d.edges.values().map(|e| e.connection.clone()).collect();
    for l in lines.iter().filter(|_| connect) {
        let (Some(from), Some(to)) = (on(&l.from), on(&l.to)) else { continue };
        let (a, b) = (&objects[&from], &objects[&to]);
        // the one it was still has to go between the same two
        let known = l.was.as_ref().and_then(|c| m.connections.get(c)).filter(|c| c.from == *a && c.to == *b).map(|c| c.id.clone());
        if a == b || known.as_ref().is_some_and(|k| shown.contains(k)) {
            continue;
        }
        let connection = known.unwrap_or_else(|| {
            let id = new_id();
            let c = Connection { id: id.clone(), name: l.text.clone(), from: a.clone(), to: b.clone(), ..Default::default() };
            out.push(Command::Put { record: Record::Connection(Arc::new(c)) });
            id
        });
        shown.insert(connection.clone());
        out.push(Command::Show { diagram: d.id.clone(), edge: EdgeView { id: new_id(), connection, from, to, ..Default::default() } });
        gone.insert(l.element.clone());
        gone.extend(drawn.iter().filter(|t| t.container_id.as_ref() == Some(&l.element) || t.part_of() == Some(&*l.element)).map(|t| t.id.clone()));
    }
    if gone.is_empty() {
        return out;
    }
    let left = |l: &[Element]| -> Value {
        let mut l: Vec<Element> = l.iter().filter(|e| !gone.contains(&e.id)).cloned().collect();
        remap_elements(&mut l, &became);
        for e in &mut l {
            // an arrow that's gone is no longer at a shape that stays
            if let Some(b) = &mut e.bound_elements {
                b.retain(|b| !gone.contains(&b.id));
            }
        }
        if l.is_empty() { Value::Null } else { l.iter().map(Element::to_json).collect() }
    };
    let Value::Object(fields) = json!({ "drawing": left(&d.drawing), "under": left(&d.under) }) else { unreachable!("it's a map") };
    // before lines are drawn, as ids can't be there twice
    out.insert(0, Command::Patch { kind: Kind::Diagram, id: d.id.clone(), fields });
    out
}

/// A diagram as a drawing for any Excalidraw. Its parts still say what they were, for this project to know them again.
pub fn as_drawing(m: &Model, d: &Diagram, files: &crate::model::Files, project: &str, keep_marks: bool) -> crate::model::Scene {
    let mut s = view::project(m, d, files);
    for e in &mut s.elements {
        // places on this computer lead nowhere for others, and addresses with keys aren't for them
        if e.link.as_ref().is_some_and(|l| super::report::web_address(l, !keep_marks).is_none()) {
            Arc::make_mut(e).link = None;
        }
        let Some(mut mark) = e.custom(view::KEY).filter(|_| view::part(e).is_some()).cloned() else { continue };
        let e = Arc::make_mut(e);
        // elsewhere they're shapes like any others
        e.locked = false;
        if keep_marks {
            mark["project"] = json!(project);
            e.set_custom(view::KEY, mark);
        } else {
            e.forget_custom(view::KEY);
        }
    }
    s
}
