//! Diagrams, what's on them, the groups they're listed in, and small pictures of them. What's on one is changed piece by piece: each
//! object, line and drawn element by its id, so that two can work on the same diagram.

use super::call::by_name;
use super::pictures::{self, Small, Thumbnail};
use super::records::{self, Exists, found, plain};
use super::{Answer, Call, Operation, op};
use crate::error::{Error, Result, checked};
use crate::keys::Meter;
use crate::policy::Right;
use axum::http::Method;
use excalidraw_rs::architecture::shared::Deed;
use excalidraw_rs::architecture::{
    Code, Command, Diagram, DiagramGroup, EdgeView, Error as Wrong, Id, Inside, KeyPlace, Kind, Level, Model, ObjectKind, Placement, Record, Route, Style, draw_lines, filled, lay_out, mermaid_of, move_diagram, refit_after, tried,
    view,
};
use excalidraw_rs::geom::Pt;
use excalidraw_rs::text;
use excalidraw_rs::model::{Element, Kind as Drawn};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// A diagram without what's on it.
#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DiagramInfo {
    pub id: Id,
    pub name: String,
    pub description: String,
    pub level: Level,
    /// The object it looks into. For a whole domain that's its root, and for a landscape diagram it's an id that no object has.
    pub scope: Id,
    /// Empty for a landscape diagram.
    pub domain: Id,
    /// What a deployment diagram shows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub environment: Option<Id>,
    /// Where the key is, if it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<KeyPlace>,
    /// The group it's listed in.
    pub group: Option<Id>,
    /// Its place among those of the same scope. The first one is where going into the object leads.
    pub order: f64,
    /// For objects that don't lead to the first diagram inside of them, the one they do lead to.
    pub landings: BTreeMap<Id, Id>,
    /// How many objects are on it.
    pub objects: usize,
    /// How many connections are drawn on it.
    pub connections: usize,
    /// How many elements are drawn by hand.
    pub drawn: usize,
    pub flows: usize,
    pub created: i64,
    pub updated: i64,
}

pub(super) fn info(m: &Model, d: &Diagram) -> DiagramInfo {
    DiagramInfo {
        id: d.id.clone(), name: d.name.clone(), description: d.description.clone(), level: d.level, scope: d.scope.clone(),
        domain: m.objects.get(&d.scope).map(|o| o.domain.clone()).unwrap_or_default(), environment: d.environment.clone(), key: d.key.clone(), group: d.group.clone(), order: d.order, landings: d.landings.clone(),
        objects: d.placements.len(), connections: d.edges.len(), drawn: d.drawing.len() + d.under.len(), flows: m.flows.values().filter(|f| f.diagram == d.id).count(),
        created: d.created, updated: d.updated,
    }
}

/// Which diagrams. Without any of these it's all of them.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Which {
    /// Words in the name or the description.
    text: Option<String>,
    /// What it looks into: an object, or a domain.
    scope: Option<Id>,
    domain: Option<Id>,
    level: Option<Level>,
    /// What a deployment diagram shows.
    environment: Option<Id>,
    /// The group it's listed in.
    group: Option<Id>,
    /// An object that's on it.
    object: Option<Id>,
    /// With `true` those of the same scope and the same group come together, in the order that the app has them in. Else it goes by name.
    grouped: Option<bool>,
}

/// A number as a text that's sorted like it.
fn sorted(n: f64) -> String {
    let b = n.to_bits();
    format!("{:016x}", if n.is_sign_negative() { !b } else { b ^ (1 << 63) })
}

impl Which {
    pub(super) fn find(&self, m: &Model) -> Vec<(String, std::sync::Arc<Diagram>)> {
        let words: Vec<String> = self.text.iter().flat_map(|t| t.split_whitespace()).map(str::to_lowercase).collect();
        let fits = |d: &Diagram| {
            let text = format!("{} {}", d.name, d.description).to_lowercase();
            let of = m.objects.get(&d.scope);
            words.iter().all(|w| text.contains(w))
                && self.scope.as_ref().is_none_or(|s| d.scope == *s || of.is_some_and(|o| o.kind == ObjectKind::Root && o.domain == *s))
                && self.domain.as_ref().is_none_or(|x| of.is_some_and(|o| o.domain == *x))
                && self.level.is_none_or(|l| d.level == l)
                && self.environment.as_ref().is_none_or(|e| d.environment.as_ref() == Some(e))
                && self.group.as_ref().is_none_or(|g| d.group.as_ref() == Some(g))
                && self.object.as_ref().is_none_or(|o| d.placements.values().any(|p| p.object == *o))
        };
        let key = |d: &Diagram| match self.grouped {
            Some(true) => {
                let domain = m.objects.get(&d.scope).and_then(|o| m.domains.get(&o.domain));
                // those without a group come first
                let group = d.group.as_ref().and_then(|g| m.diagram_groups.get(g)).map(|g| format!("{}\n{}\n{}", sorted(g.order), g.name.to_lowercase(), g.id)).unwrap_or_default();
                let at = domain.map(|x| format!("{}\n{}", sorted(x.order), x.id)).unwrap_or_default();
                format!("{at}\n{}\n{}\n{group}\n{}\n{}", m.path_of(&d.scope).to_lowercase(), d.scope, sorted(d.order), by_name(&d.name, &d.id))
            }
            _ => by_name(&d.name, &d.id),
        };
        m.diagrams.values().filter(|d| fits(d)).map(|d| (key(d), d.clone())).collect()
    }
}

// --------------------------------------------------------------------------- content

/// All that's on a diagram, each by its id.
#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct Content {
    /// The objects on it, and where they are.
    placements: BTreeMap<Id, Placement>,
    /// The connections that are drawn.
    edges: BTreeMap<Id, EdgeView>,
    /// What's drawn by hand over the objects, from the back to the front. The elements are those of Excalidraw.
    drawing: Vec<Map<String, Value>>,
    /// The same behind the objects.
    under: Vec<Map<String, Value>>,
    /// The color behind all of it, white if there's none.
    background: Option<String>,
}

fn content_of(d: &Diagram) -> Content {
    let all = |l: &[Element]| l.iter().filter_map(|e| e.to_json().as_object().cloned()).collect();
    Content { placements: d.placements.clone(), edges: d.edges.clone(), drawing: all(&d.drawing), under: all(&d.under), background: d.background.clone() }
}

#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct StyleFields {
    stroke: Option<String>,
    background: Option<String>,
    fill_style: Option<String>,
    stroke_width: Option<f64>,
    stroke_style: Option<String>,
    roughness: Option<f64>,
    opacity: Option<f64>,
}

/// An object on a diagram. A new one needs `object`, and is put where there's room if it has neither `x` nor `y`.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct PlacementFields {
    object: Option<Id>,
    x: Option<f64>,
    y: Option<f64>,
    width: Option<f64>,
    height: Option<f64>,
    /// Higher ones are in front.
    z: Option<f64>,
    style: Option<StyleFields>,
    /// How an opened object shows what's in it.
    inside: Option<Inside>,
    group_ids: Option<Vec<Id>>,
    frame_id: Option<Id>,
    /// Whether it can't be moved in the app until somebody unlocks it.
    locked: Option<bool>,
}

/// A connection on a diagram. A new one needs `connection`. If it doesn't say which placements it's between, these are found.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct EdgeFields {
    connection: Option<Id>,
    /// A placement, and not an object.
    from: Option<Id>,
    to: Option<Id>,
    x: Option<f64>,
    y: Option<f64>,
    points: Option<Vec<Pt>>,
    start: Option<Pt>,
    end: Option<Pt>,
    route: Option<Route>,
    /// Where the label is along the line, from 0 to 1.
    label_at: Option<f64>,
    /// Whether the connection is between things inside of these objects.
    lower: Option<bool>,
    style: Option<StyleFields>,
    group_ids: Option<Vec<Id>>,
    frame_id: Option<Id>,
    locked: Option<bool>,
}

/// What to change on a diagram. All that isn't said stays as it is. Null takes something off.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct ContentFields {
    /// By their ids. For something new that's one of your own.
    placements: Option<BTreeMap<Id, Option<PlacementFields>>>,
    edges: Option<BTreeMap<Id, Option<EdgeFields>>>,
    /// Elements of Excalidraw over the objects. Of one that's there it's enough to say the fields that change.
    drawing: Option<BTreeMap<Id, Option<Map<String, Value>>>>,
    /// The same behind the objects. One that was over them goes behind them.
    under: Option<BTreeMap<Id, Option<Map<String, Value>>>>,
    background: Option<String>,
    /// Objects to put where there's room, as the app does. Those that are on it already stay where they are.
    place: Option<Vec<Id>>,
    /// Whether the connections of what's new on it are drawn. They are if nothing is said.
    lines: Option<bool>,
}

pub(super) fn wrong(code: Code, id: &str, field: &str, message: impl Into<String>) -> Error {
    Error::Wrong(Wrong { code, id: id.into(), field: field.into(), message: message.into() })
}

/// Merges as RFC 7396 says.
pub(super) fn merged(into: &mut Map<String, Value>, patch: &Map<String, Value>) {
    for (k, v) in patch {
        match v {
            Value::Null => drop(into.remove(k)),
            Value::Object(p) => {
                let at = into.entry(k.clone()).or_insert_with(|| json!({}));
                if !at.is_object() {
                    *at = json!({});
                }
                if let Value::Object(at) = at {
                    merged(at, p);
                }
            }
            v => drop(into.insert(k.clone(), v.clone())),
        }
    }
}

/// What leads from one to the other, to be merged into the first.
fn between(from: &Map<String, Value>, to: &Map<String, Value>) -> Map<String, Value> {
    let gone = from.keys().filter(|k| !to.contains_key(*k)).map(|k| (k.clone(), Value::Null));
    let new = to.iter().filter(|(k, v)| from.get(*k) != Some(v)).map(|(k, v)| match (from.get(k), v) {
        (Some(Value::Object(a)), Value::Object(b)) => (k.clone(), Value::Object(between(a, b))),
        _ => (k.clone(), v.clone()),
    });
    gone.chain(new).collect()
}

fn as_map(v: impl Serialize) -> Result<Map<String, Value>> {
    Ok(serde_json::to_value(v)?.as_object().cloned().unwrap_or_default())
}

fn part<T: serde::de::DeserializeOwned>(d: &Diagram, field: &str, v: Map<String, Value>) -> Result<T> {
    serde_json::from_value(Value::Object(v)).map_err(|e| wrong(Code::InvalidField, &d.id, field, format!("That can't be set: {e}.")))
}

fn style_is_known(s: &Option<Style>) -> bool {
    s.as_ref().is_none_or(|s| s.extra.is_empty())
}

/// What was in an opened object comes as a whole, so it's looked at here for words that nobody knows.
fn inside_is_known(i: &Inside) -> bool {
    let fine = |k: &String| ["groupIds", "frameId", "locked"].contains(&k.as_str());
    i.extra.is_empty()
        && i.placements.values().all(|p| p.extra.keys().all(fine) && style_is_known(&p.style) && p.inside.as_ref().is_none_or(inside_is_known))
        && i.edges.values().all(|e| e.extra.keys().all(fine) && style_is_known(&e.style))
}

fn named(id: &str) -> Result<Id> {
    checked(id).map_err(|_| Error::Bad(format!("“{}” can't be an id. It has up to 64 letters, digits, - and _.", id.chars().take(80).collect::<String>())))
}

type Parts = Map<String, Value>;

fn parts(fields: &Map<String, Value>, k: &str) -> Parts {
    fields.get(k).and_then(Value::as_object).cloned().unwrap_or_default()
}

/// A diagram as it is once its content was changed. `f` was checked to have what [`ContentFields`] have.
fn with_content(m: &Model, d: &Diagram, f: &Map<String, Value>, new_id: &mut dyn FnMut() -> Id) -> Result<Diagram> {
    let mut n = d.clone();
    let mut to_place: Vec<(Option<Id>, Id, Map<String, Value>)> = vec![];
    let mut new: BTreeSet<Id> = BTreeSet::new();
    let there = |o: &str, at: String| if m.objects.contains_key(o) { Ok(()) } else { Err(wrong(Code::MissingReference, &d.id, &at, format!("There's no object with the id {o}."))) };
    // what goes comes first, as something else can take its place
    for id in parts(f, "placements").iter().filter(|(_, v)| v.is_null()).map(|x| x.0) {
        n.placements.remove(id).ok_or_else(|| wrong(Code::NotFound, &d.id, &format!("placements.{id}"), "That object isn't on the diagram."))?;
        n.edges.retain(|_, e| e.from != *id && e.to != *id);
    }
    for id in parts(f, "edges").iter().filter(|(_, v)| v.is_null()).map(|x| x.0) {
        // it may have gone with its end just now
        if n.edges.remove(id).is_none() && !d.edges.contains_key(id) {
            return Err(wrong(Code::NotFound, &d.id, &format!("edges.{id}"), "That connection isn't on the diagram."));
        }
    }
    let first = |o: &str| m.objects.get(o).map_or(view::SIZE, |o| view::first_size(o.kind));
    for (id, v) in parts(f, "placements") {
        let (Value::Object(v), at) = (v, format!("placements.{id}")) else { continue };
        if let Some(p) = n.placements.get(&id) {
            let mut now = as_map(p)?;
            merged(&mut now, &v);
            n.placements.insert(id, part(d, &at, now)?);
            continue;
        }
        let object = v.get("object").and_then(Value::as_str).ok_or_else(|| wrong(Code::MissingReference, &d.id, &format!("{at}.object"), "It isn't on the diagram yet, so it has to say which object it is."))?;
        there(object, format!("{at}.object"))?;
        let set = |k: &str| v.get(k).is_some_and(|v| !v.is_null());
        let id = named(&id)?;
        new.insert(object.into());
        match (set("x"), set("y")) {
            (true, true) => {
                let [width, height] = first(object);
                let z = n.placements.values().map(|p| p.z + 1.0).fold(0.0, f64::max);
                let mut p = as_map(json!({ "id": id, "width": width, "height": height, "z": z }))?;
                merged(&mut p, &v);
                n.placements.insert(id, part(d, &at, p)?);
            }
            (false, false) => {
                if to_place.iter().any(|p| p.1 == object) {
                    return Err(wrong(Code::AlreadyPlaced, &d.id, &format!("{at}.object"), "An object is on a diagram once."));
                }
                to_place.push((Some(id), object.into(), v));
            }
            _ => return Err(wrong(Code::InvalidField, &d.id, &at, "`x` and `y` go together.")),
        }
    }
    for (i, o) in f.get("place").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).enumerate() {
        there(o, format!("place[{i}]"))?;
        if !n.placements.values().any(|p| p.object == o) && !to_place.iter().any(|p| p.1 == o) {
            new.insert(o.into());
            to_place.push((None, o.into(), Map::new()));
        }
    }
    let used = |c: &excalidraw_rs::architecture::Connection| new.contains(&c.from) || new.contains(&c.to);
    if !to_place.is_empty() {
        let objects: Vec<Id> = to_place.iter().map(|p| p.1.clone()).collect();
        for c in lay_out(m, &n, &objects, &used, new_id) {
            let Command::Place { placement: mut p, .. } = c else { continue };
            let Some((id, _, v)) = to_place.iter().find(|x| x.1 == p.object) else { continue };
            p.id = id.clone().unwrap_or(p.id);
            let (at, mut p) = (format!("placements.{}", p.id), as_map(&p)?);
            merged(&mut p, v);
            let p: Placement = part(d, &at, p)?;
            n.placements.insert(p.id.clone(), p);
        }
        // one that's there already isn't laid out again
        if let Some((Some(id), ..)) = to_place.iter().find(|p| p.0.as_ref().is_some_and(|id| !n.placements.contains_key(id))) {
            return Err(wrong(Code::AlreadyPlaced, &d.id, &format!("placements.{id}.object"), "It's on the diagram already."));
        }
    }
    for (id, v) in parts(f, "edges") {
        let (Value::Object(v), at) = (v, format!("edges.{id}")) else { continue };
        let mut e = match n.edges.get(&id) {
            Some(e) => as_map(e)?,
            None => {
                let id = named(&id)?;
                let c = v.get("connection").and_then(Value::as_str).ok_or_else(|| wrong(Code::MissingReference, &d.id, &format!("{at}.connection"), "It isn't on the diagram yet, so it has to say which connection it is."))?;
                let c = m.connections.get(c).ok_or_else(|| wrong(Code::MissingReference, &d.id, &format!("{at}.connection"), format!("There's no connection with the id {c}.")))?;
                let way = m.route_on(&n, c);
                match way {
                    Some(w) => as_map(EdgeView { id, connection: c.id.clone(), from: w.from, to: w.to, lower: w.lower, ..Default::default() })?,
                    None if v.contains_key("from") && v.contains_key("to") => as_map(EdgeView { id, ..Default::default() })?,
                    None => return Err(wrong(Code::DetachedEdge, &d.id, &at, "What it connects isn't on the diagram.")),
                }
            }
        };
        merged(&mut e, &v);
        let e: EdgeView = part(d, &at, e)?;
        n.edges.insert(id, e);
    }
    if f.get("lines") != Some(&json!(false)) {
        let gone = |c: &Id| parts(f, "edges").iter().any(|(id, v)| v.is_null() && d.edges.get(id).is_some_and(|e| e.connection == *c));
        for c in draw_lines(m, &n, &|c| used(c) && !gone(&c.id), new_id) {
            if let Command::Show { edge, .. } = c {
                n.edges.insert(edge.id.clone(), edge);
            }
        }
    }
    for list in ["drawing", "under"] {
        for (id, v) in parts(f, list) {
            element(&mut n, list == "under", &id, v.as_object())?;
        }
    }
    if let Some(b) = f.get("background") {
        n.background = b.as_str().map(Into::into);
    }
    let known = |p: &Placement| style_is_known(&p.style) && p.inside.as_ref().is_none_or(inside_is_known);
    if let Some(p) = n.placements.values().find(|p| d.placements.get(&p.id) != Some(p) && !known(p)) {
        return Err(wrong(Code::InvalidField, &d.id, &format!("placements.{}", p.id), "There's something in it that isn't known."));
    }
    Ok(n)
}

/// Gives a text the size it's drawn with.
fn measured(e: &mut Element, has_original: bool) {
    let (font, size, line, s) = (e.font(), e.size(), e.line_height(), e.text.clone().unwrap_or_default());
    (e.width, e.height) = text::measure(font, size, line, &s);
    (e.font_size, e.line_height) = (Some(size), Some(line));
    e.font_family.get_or_insert(json!(font));
    if !has_original {
        e.original_text = Some(s);
    }
}

/// Changes, adds or deletes one element that's drawn by hand.
fn element(d: &mut Diagram, under: bool, id: &str, fields: Option<&Map<String, Value>>) -> Result<()> {
    let at = format!("{}.{id}", if under { "under" } else { "drawing" });
    let no = |code, what: &str| Err(wrong(code, &d.id, &at, what));
    let place = |l: &[Element]| l.iter().position(|e| e.id == id);
    let (over, behind) = (place(&d.drawing), place(&d.under));
    let old = over.map(|i| &d.drawing[i]).or(behind.map(|i| &d.under[i]));
    let new = match (fields, old) {
        (None, None) => return no(Code::NotFound, "Nothing with this id is drawn."),
        (None, Some(_)) => None,
        (Some(f), old) => {
            let mut v = match old {
                Some(e) => e.to_json().as_object().cloned().unwrap_or_default(),
                None => {
                    named(id)?;
                    if d.placements.contains_key(id) || d.edges.contains_key(id) {
                        return no(Code::DuplicateId, "An object or a connection on this diagram has this id.");
                    }
                    if !f.get("type").is_some_and(Value::is_string) {
                        return no(Code::MissingReference, "Nothing with this id is drawn, so it has to say its `type`.");
                    }
                    Map::new()
                }
            };
            if f.get("id").is_some_and(|i| i != id) {
                return no(Code::InvalidField, "It has another id in it.");
            }
            // what's put into them says what an element stands for, and that's only for what's shown of the model
            if f.get("customData").is_some_and(|c| c.get(view::KEY).is_some()) {
                return no(Code::InvalidField, "`customData.excalipanel` is only for the app itself.");
            }
            merged(&mut v, f);
            v.insert("id".into(), json!(id));
            match Element::from_json(&Value::Object(v)) {
                // those of others stay, but a misspelled one would only be an empty box
                Some(e) if matches!(e.kind, Drawn::Other(_)) && old.is_none_or(|o| o.kind != e.kind) => return no(Code::InvalidField, "There are no elements of this `type`."),
                Some(mut e) => {
                    // a program can't know how large a text will be
                    if e.is_text() && f.contains_key("text") && !f.contains_key("width") {
                        measured(&mut e, f.contains_key("originalText"));
                    }
                    Some(e)
                }
                None => return no(Code::InvalidField, "This element can't be read."),
            }
        }
    };
    match (new, over, behind) {
        (Some(e), Some(i), _) if !under => d.drawing[i] = e,
        (Some(e), _, Some(i)) if under => d.under[i] = e,
        (e, ..) => {
            d.drawing.retain(|x| x.id != id);
            d.under.retain(|x| x.id != id);
            if under { &mut d.under } else { &mut d.drawing }.extend(e);
        }
    }
    Ok(())
}

// --------------------------------------------------------------------------- changing

/// Changes a landscape or a proposal, by what whoever asks had seen of it: `f` gets the model as it was at `Expected-Revision`, and what it
/// asks for is put together with what others changed since. If they changed the same, nothing is done. Frames fit what's in them, as in
/// the app. An answer that got lost can be asked for again.
pub(super) fn change(c: &Call, landscape: &str, label: &str, f: impl FnOnce(&Model) -> Result<Vec<Command>>) -> Result<()> {
    let at = c.at()?;
    c.may(landscape, Right::Change)?;
    let (request, now) = (c.new_id(), c.look(landscape, |_| Ok(()))?.1);
    if c.s.store.done(landscape, &request)?.is_some() {
        return Ok(());
    }
    let base = c.expected()?.unwrap_or(now);
    if base > now {
        return Err(Error::Bad(format!("There's no revision {base} yet.")));
    }
    let commands = c.s.hub.seen(landscape, base, at.draft.as_deref(), |m| {
        let commands = f(m)?;
        // if it's put together with what others did, the frames are fitted after that
        Ok::<_, Error>(if base == now { with_frames(m, commands, c.s.now()) } else { commands })
    })??;
    c.send(landscape, request, now, Deed::Change { draft: at.draft, label: label.into(), commands })?;
    Ok(())
}

/// The same commands, and those that have frames fit what's in them then.
pub(super) fn with_frames(m: &Model, mut commands: Vec<Command>, time: i64) -> Vec<Command> {
    if let Ok(after) = tried(m, &commands, time) {
        commands.extend(refit_after(m, &after));
    }
    commands
}

fn patch(kind: Kind, id: &str, fields: Map<String, Value>) -> Option<Command> {
    (!fields.is_empty()).then(|| Command::Patch { kind, id: id.into(), fields })
}

pub(super) fn diagram(m: &Model, id: &str) -> Result<std::sync::Arc<Diagram>> {
    m.diagrams.get(id).cloned().ok_or(Error::NotFound)
}

/// An object that diagrams can look into: one that was named, or the root of a domain.
/// `landscape` itself is for diagrams of the whole of it.
fn scope(m: &Model, landscape: &str, id: &str) -> Result<(Id, Level)> {
    if id == landscape || id == m.landscape.id {
        return Ok((m.landscape.id.clone(), Level::Landscape));
    }
    let id = m.domains.get(id).map_or(id, |d| &d.root);
    let o = m.objects.get(id).ok_or_else(|| wrong(Code::MissingReference, "", "scope", format!("There's no object or domain with the id {id}.")))?;
    let level = o.kind.level_inside().ok_or_else(|| wrong(Code::WrongTarget, "", "scope", format!("“{}” can't have diagrams of its own.", o.name)))?;
    Ok((id.into(), level))
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewDiagram {
    id: Option<Id>,
    name: String,
    /// What it looks into: a domain, a system, an app or store, or a component. The level follows from that, unless it's said. For a
    /// landscape diagram it's the id of the landscape.
    scope: Id,
    /// Needed for `deployment`, and for `code` right in an app or a store.
    level: Option<Level>,
    /// What a deployment diagram shows. No other diagram has it.
    environment: Option<Id>,
    /// Where the key is to be, for one with a key.
    key: Option<KeyPlace>,
    /// Whether all is put on it that belongs there, arranged. For a deployment diagram that's what runs in its environment.
    #[serde(default)]
    fill: bool,
    #[serde(default)]
    description: String,
    group: Option<Id>,
    /// Without it it's the last one of its scope.
    order: Option<f64>,
    /// What's on it from the beginning.
    #[schemars(with = "Option<ContentFields>")]
    content: Option<Map<String, Value>>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct DiagramFields {
    name: Option<String>,
    description: Option<String>,
    /// Another object or domain to look into. Everything on it has to fit there.
    scope: Option<Id>,
    environment: Option<Id>,
    /// Where the key is. `null` takes it off.
    key: Option<KeyPlace>,
    group: Option<Id>,
    order: Option<f64>,
    /// Which diagram an object on it leads to, by the id of the object.
    landings: Option<BTreeMap<Id, Option<Id>>>,
}

fn create(c: &Call) -> Result<Answer> {
    let n: NewDiagram = c.body()?;
    if let Some(f) = &n.content {
        serde_json::from_value::<ContentFields>(Value::Object(f.clone())).map_err(|e| Error::Bad(format!("What was sent can't be read: content: {e}.")))?;
    }
    let l = c.id("landscape")?;
    let id = n.id.as_deref().map(named).transpose()?.unwrap_or_else(|| c.new_id());
    change(c, &l, &format!("Add diagram {}", n.name), |m| {
        let (scope, usual) = scope(m, &l, &n.scope)?;
        let level = n.level.unwrap_or(usual);
        let order = n.order.unwrap_or_else(|| m.diagrams.values().filter(|d| d.scope == scope).map(|d| d.order + 1.0).fold(0.0, f64::max));
        let name = n.name.split_whitespace().collect::<Vec<_>>().join(" ");
        let d = Diagram { id: id.clone(), name, description: n.description.clone(), level, scope, environment: n.environment.clone(), key: n.key.clone(), group: n.group.clone(), order, ..Default::default() };
        let d = with_content(m, &d, &n.content.clone().unwrap_or_default(), &mut || c.new_id())?;
        let mut all = vec![Command::Put { record: Record::Diagram(d.into()) }];
        if n.fill {
            let after = tried(m, &all, c.s.now())?;
            all.extend(filled(&after, &*diagram(&after, &id)?, &mut || c.new_id()));
        }
        Ok(all)
    })?;
    let (i, r) = c.model(&l, |m| Ok(info(m, &*diagram(m, &id)?)))?;
    Ok(Answer::made(i)?.of_revision(r))
}

fn update(c: &Call) -> Result<Answer> {
    let (l, id, mut fields) = (c.id("landscape")?, c.id("diagram")?, c.fields::<DiagramFields>()?);
    let to = match fields.remove("scope") {
        None => None,
        Some(v) => Some(v.as_str().map(Id::from).ok_or_else(|| Error::Bad("A diagram always looks into something.".into()))?),
    };
    change(c, &l, "Change a diagram", |m| {
        let d = diagram(m, &id)?;
        let mut all = vec![];
        if let Some(to) = to {
            let (to, _) = scope(m, &l, &to)?;
            if to != d.scope {
                let p = move_diagram(m, &id, &to, c.s.now());
                if let Some(e) = p.blocked.into_iter().next() {
                    return Err(e.into());
                }
                all.extend(p.commands);
            }
        }
        all.extend(patch(Kind::Diagram, &id, fields));
        Ok(all)
    })?;
    let (i, r) = c.model(&l, |m| Ok(info(m, &*diagram(m, &id)?)))?;
    Ok(Answer::json(i)?.of_revision(r))
}

fn fill(c: &Call) -> Result<Answer> {
    let (l, id) = (c.id("landscape")?, c.id("diagram")?);
    change(c, &l, "Fill a diagram", |m| Ok(filled(m, &*diagram(m, &id)?, &mut || c.new_id())))?;
    content(c)
}

fn content(c: &Call) -> Result<Answer> {
    let (l, id) = (c.id("landscape")?, c.id("diagram")?);
    let (v, r) = c.model(&l, |m| Ok(content_of(&*diagram(m, &id)?)))?;
    Ok(Answer::json(v)?.of_revision(r))
}

fn change_content(c: &Call) -> Result<Answer> {
    let (l, id, fields) = (c.id("landscape")?, c.id("diagram")?, c.fields::<ContentFields>()?);
    change(c, &l, "Edit a diagram", |m| {
        let d = diagram(m, &id)?;
        let n = with_content(m, &d, &fields, &mut || c.new_id())?;
        let record = |d: &Diagram| Ok::<_, Error>(plain(&Record::Diagram(std::sync::Arc::new(d.clone())))?.as_object().cloned().unwrap_or_default());
        Ok(patch(Kind::Diagram, &id, between(&record(&d)?, &record(&n)?)).into_iter().collect())
    })?;
    content(c)
}

// ---------------------------------------------------------------------------- groups

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewGroup {
    id: Option<Id>,
    name: String,
    /// What the diagrams in it look into: an object, a domain, or the landscape.
    scope: Id,
    order: Option<f64>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct GroupFields {
    name: Option<String>,
    order: Option<f64>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct WhichGroups {
    /// What their diagrams look into: an object, or a domain.
    scope: Option<Id>,
}

fn changed_group(c: &Call, fields: Map<String, Value>) -> Result<Answer> {
    let (l, id) = (c.id("landscape")?, c.id("group")?);
    change(c, &l, "Change a group of diagrams", |m| {
        found(m, Kind::DiagramGroup, &id)?;
        Ok(patch(Kind::DiagramGroup, &id, fields).into_iter().collect())
    })?;
    let (v, r) = records::after(c, &l, Kind::DiagramGroup, &id)?;
    Ok(Answer::json(v)?.of_revision(r))
}

/// Deletes a record for good. It's in here to go by what whoever asks had seen.
pub(super) fn delete(c: &Call, kind: Kind, name: &str, label: &str) -> Result<Answer> {
    let (l, id) = (c.id("landscape")?, c.id(name)?);
    change(c, &l, label, |m| {
        found(m, kind, &id)?;
        Ok(vec![Command::Delete { kind, id: id.clone() }])
    })?;
    Ok(Answer::Nothing)
}

pub fn operations() -> Vec<Operation> {
    vec![
        op(Method::GET, "/landscapes/{landscape}/diagrams", "diagrams.list", "Lists diagrams by name, or by group").like(&["diagrams/list"]).query::<Which>().lists::<DiagramInfo>().at()
            .does(|c| {
                let (l, w): (_, Which) = (c.id("landscape")?, c.query()?);
                let (all, r) = c.model(&l, |m| Ok(w.find(m).into_iter().map(|(k, d)| (k, info(m, &d))).collect::<Vec<_>>()))?;
                Ok(c.page(all)?.of_revision(r))
            }),
        op(Method::GET, "/landscapes/{landscape}/diagrams/{diagram}", "diagrams.get", "Gives a diagram, without what's on it").like(&["diagrams/get"]).gives::<DiagramInfo>().at()
            .does(|c| {
                let (l, id) = (c.id("landscape")?, c.id("diagram")?);
                let (i, r) = c.model(&l, |m| Ok(info(m, &*diagram(m, &id)?)))?;
                Ok(Answer::json(i)?.of_revision(r))
            }),
        op(Method::GET, "/landscapes/{landscape}/diagrams/{diagram}/exists", "diagrams.exists", "Whether there's a diagram").like(&["diagrams/exists"]).gives::<Exists>().at()
            .does(|c| records::exists(c, Kind::Diagram, "diagram")),
        op(Method::POST, "/landscapes/{landscape}/diagrams", "diagrams.create", "Adds a diagram, with objects on it if you like").like(&["diagrams/create"]).body::<NewDiagram>().gives::<DiagramInfo>().at()
            .does(create),
        op(Method::PATCH, "/landscapes/{landscape}/diagrams/{diagram}", "diagrams.update", "Changes some fields of a diagram, or what it looks into").like(&["diagrams/update"]).body::<DiagramFields>().gives::<DiagramInfo>().at()
            .does(update),
        op(Method::DELETE, "/landscapes/{landscape}/diagrams/{diagram}", "diagrams.delete", "Deletes a diagram with its flows. What was on it stays in the model").like(&["diagrams/delete"]).at()
            .does(|c| delete(c, Kind::Diagram, "diagram", "Delete a diagram")),
        op(Method::GET, "/landscapes/{landscape}/diagrams/{diagram}/content", "diagrams.content", "Gives all that's on a diagram").like(&["diagrams/content/get"]).gives::<Content>().at()
            .does(content),
        op(Method::PATCH, "/landscapes/{landscape}/diagrams/{diagram}/content", "diagrams.edit", "Changes what's on a diagram, piece by piece").like(&["diagrams/content/update"]).body::<ContentFields>().gives::<Content>().at()
            .does(change_content),
        op(Method::POST, "/landscapes/{landscape}/diagrams/{diagram}/fill", "diagrams.fill", "Puts all on a diagram that belongs there and isn't on it yet, with the connections").gives::<Content>().at()
            .does(fill),
        op(Method::GET, "/landscapes/{landscape}/diagrams/{diagram}/mermaid", "diagrams.mermaid", "Gives a diagram as a C4 diagram for Mermaid").gives_file(&["text/plain; charset=utf-8"]).at()
            .does(|c| {
                let (l, id) = (c.id("landscape")?, c.id("diagram")?);
                c.may(&l, crate::policy::Right::Export)?;
                let ((name, s), r) = c.model(&l, |m| {
                    let d = diagram(m, &id)?;
                    Ok((d.name.clone(), mermaid_of(m, &d)))
                })?;
                Ok(Answer::file("text/plain; charset=utf-8", &format!("{name}.mmd"), s.into_bytes()).of_revision(r))
            }),
        op(Method::GET, "/landscapes/{landscape}/diagrams/{diagram}/thumbnail", "diagrams.thumbnail", "Gives a small picture of a diagram").like(&["diagrams/get-thumbnail"]).counts_as(Meter::Export)
            .query::<Small>().gives_file(&["image/png", "image/svg+xml"]).at()
            .does(|c| {
                let id = c.id("diagram")?;
                pictures::small(c, |m| Ok((diagram(m, &id)?, None)))
            }),
        op(Method::GET, "/landscapes/{landscape}/diagram-thumbnails", "diagrams.thumbnails", "Says where the small pictures of diagrams are, and which of them changed").like(&["diagrams/list-thumbnails"]).counts_as(Meter::Export)
            .query::<Which>().lists::<Thumbnail>().at()
            .does(|c| {
                let w: Which = c.query()?;
                pictures::list(c, |m| w.find(m).into_iter().map(|(k, d)| (k, d, None)).collect())
            }),
        // ---------------------------------------------------------------- groups
        op(Method::GET, "/landscapes/{landscape}/diagram-groups", "diagramGroups.list", "Lists groups of diagrams by name").like(&["diagrams/groups/list"]).query::<WhichGroups>().lists::<DiagramGroup>().at()
            .does(|c| {
                let w: WhichGroups = c.query()?;
                records::list(c, |m| {
                    let root = w.scope.as_ref().map(|s| m.domains.get(s).map_or(s, |d| &d.root));
                    Ok(m.diagram_groups.values().filter(|g| root.is_none_or(|r| g.scope == *r)).cloned().collect())
                }, |g: &DiagramGroup| (&g.name, &g.id))
            }),
        op(Method::GET, "/landscapes/{landscape}/diagram-groups/{group}", "diagramGroups.get", "Gives a group of diagrams").like(&["diagrams/groups/get"]).gives::<DiagramGroup>().at()
            .does(|c| records::get(c, Kind::DiagramGroup, "group")),
        op(Method::GET, "/landscapes/{landscape}/diagram-groups/{group}/exists", "diagramGroups.exists", "Whether there's a group of diagrams").like(&["diagrams/groups/exists"]).gives::<Exists>().at()
            .does(|c| records::exists(c, Kind::DiagramGroup, "group")),
        op(Method::POST, "/landscapes/{landscape}/diagram-groups", "diagramGroups.create", "Adds a group of diagrams").like(&["diagrams/groups/create"]).body::<NewGroup>().gives::<DiagramGroup>().at()
            .does(|c| {
                let (l, n): (_, NewGroup) = (c.id("landscape")?, c.body()?);
                let id = n.id.as_deref().map(named).transpose()?.unwrap_or_else(|| c.new_id());
                change(c, &l, &format!("Add {}", n.name), |m| {
                    let (scope, _) = scope(m, &l, &n.scope)?;
                    let order = n.order.unwrap_or_else(|| m.diagram_groups.values().filter(|g| g.scope == scope).map(|g| g.order + 1.0).fold(0.0, f64::max));
                    Ok(vec![Command::Put { record: Record::DiagramGroup(DiagramGroup { id: id.clone(), name: n.name.clone(), scope, order, ..Default::default() }.into()) }])
                })?;
                let (v, r) = records::after(c, &l, Kind::DiagramGroup, &id)?;
                Ok(Answer::made(v)?.of_revision(r))
            }),
        op(Method::PATCH, "/landscapes/{landscape}/diagram-groups/{group}", "diagramGroups.update", "Changes some fields of a group of diagrams").like(&["diagrams/groups/update"]).body::<GroupFields>().gives::<DiagramGroup>().at()
            .does(|c| changed_group(c, c.fields::<GroupFields>()?)),
        op(Method::DELETE, "/landscapes/{landscape}/diagram-groups/{group}", "diagramGroups.delete", "Deletes a group. The diagrams in it stay").like(&["diagrams/groups/delete"]).at()
            .does(|c| delete(c, Kind::DiagramGroup, "group", "Delete a group of diagrams")),
    ]
}
