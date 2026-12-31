//! Flows, their steps with all that's on their paths, small pictures of them, and flows as text.

use super::call::by_name;
use super::diagrams::{change, delete, diagram, wrong};
use super::pictures::{self, Small, Thumbnail};
use super::records::{self, Exists};
use super::{Answer, Call, Operation, op};
use crate::error::{Error, Result, checked};
use crate::keys::Meter;
use crate::policy::Right;
use axum::http::Method;
use excalidraw_rs::architecture::flows::{self, Place};
use excalidraw_rs::architecture::{Code, Command, Flow, Id, Kind, MAX_PATH_DEPTH, Model, Path, Record, Step, StepKind, all_steps, flow_text, mermaid_dynamic};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::sync::Arc;

/// Which flows. Without any of these it's all of them.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct Which {
    /// Words in the name or the description.
    text: Option<String>,
    /// The diagram it's told on.
    diagram: Option<Id>,
    /// An object that one of its steps is about.
    object: Option<Id>,
    /// A connection that one of its steps goes along.
    connection: Option<Id>,
}

impl Which {
    fn find(&self, m: &Model) -> Vec<Arc<Flow>> {
        let words: Vec<String> = self.text.iter().flat_map(|t| t.split_whitespace()).map(str::to_lowercase).collect();
        let about = |f: &Flow, o: &Id| all_steps(&f.steps).iter().any(|s| match &s.kind {
            StepKind::Process { object } => object.as_ref() == Some(o),
            StepKind::Message { from, to, .. } => from.as_ref() == Some(o) || to.as_ref() == Some(o),
            _ => false,
        });
        let along = |f: &Flow, c: &Id| all_steps(&f.steps).iter().any(|s| matches!(&s.kind, StepKind::Message { connection: Some(x), .. } if x == c));
        m.flows.values().filter(|f| {
            let text = format!("{} {}", f.name, f.description).to_lowercase();
            words.iter().all(|w| text.contains(w))
                && self.diagram.as_ref().is_none_or(|d| f.diagram == *d)
                && self.object.as_ref().is_none_or(|o| about(f, o))
                && self.connection.as_ref().is_none_or(|c| along(f, c))
        }).cloned().collect()
    }
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
#[allow(dead_code)]
enum StepWord {
    Introduction,
    Information,
    Conclusion,
    Process,
    Message,
    Alternate,
    Parallel,
    Subflow,
}

/// A step. Which fields it has depends on its kind. Ids that are missing are made here.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct StepFields {
    id: Option<Id>,
    kind: Option<StepWord>,
    title: Option<String>,
    /// Markdown.
    detail: Option<String>,
    /// For a process: the object that it happens in.
    object: Option<Id>,
    /// For a message: what it goes along. If it doesn't say `from` and `to`, it goes as the connection does.
    connection: Option<Id>,
    from: Option<Id>,
    to: Option<Id>,
    /// For a message: whether it's an answer.
    response: Option<bool>,
    /// For a choice (`alternate`) and for what happens at once (`parallel`).
    paths: Option<Vec<PathFields>>,
    /// For `subflow`: the flow that's told here.
    flow: Option<Id>,
}

/// One of the ways that a flow can go on.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct PathFields {
    id: Option<Id>,
    name: Option<String>,
    steps: Option<Vec<StepFields>>,
}

#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewFlow {
    id: Option<Id>,
    name: String,
    /// The diagram it's told on.
    diagram: Id,
    #[serde(default)]
    description: String,
    order: Option<f64>,
    #[serde(default)]
    #[schemars(with = "Vec<StepFields>")]
    steps: Vec<Value>,
}

/// `steps` replaces all of them. To change one, use the addresses of steps.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct FlowFields {
    name: Option<String>,
    diagram: Option<Id>,
    description: Option<String>,
    order: Option<f64>,
    steps: Option<Vec<StepFields>>,
}

/// Where a step goes: only one of these. Without any it's the end of the flow.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Spot {
    /// Before this step, on the same path as it.
    before: Option<Id>,
    /// After this step, on the same path as it.
    after: Option<Id>,
    /// At the end of this path.
    path: Option<Id>,
}

#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewStep {
    #[schemars(with = "StepFields")]
    step: Value,
    #[serde(default)]
    at: Spot,
}

#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewPath {
    id: Option<Id>,
    #[serde(default)]
    name: String,
    #[serde(default)]
    #[schemars(with = "Vec<StepFields>")]
    steps: Vec<Value>,
}

#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PathChange {
    name: Option<String>,
    /// Its place among the paths of the step, from 0.
    position: Option<usize>,
}

impl Spot {
    fn place(self) -> Result<Place> {
        match (self.before, self.after, self.path) {
            (Some(s), None, None) => Ok(Place::Before(s)),
            (None, Some(s), None) => Ok(Place::After(s)),
            (None, None, p) => Ok(Place::End(p)),
            _ => Err(Error::Bad("It's either before a step, after a step or on a path.".into())),
        }
    }
}

fn no(flow: &str, at: &str, message: impl Into<String>) -> Error {
    wrong(Code::InvalidField, flow, at, message)
}

/// Makes a step of what was sent, with ids where there are none, and refuses what its kind doesn't have.
fn step(m: &Model, flow: &str, v: Value, at: &str, depth: usize, new_id: &dyn Fn() -> Id) -> Result<Step> {
    let mut v = filled(m, flow, v, at, depth, new_id)?;
    // null is the same as not there
    if let Some(o) = v.as_object_mut() {
        o.retain(|_, v| !v.is_null());
    }
    let s: Step = serde_json::from_value(v).map_err(|e| no(flow, at, format!("This step can't be read: {e}.")))?;
    for x in all_steps(std::slice::from_ref(&s)) {
        if let Some(k) = x.extra.keys().next().or_else(|| x.paths().iter().find_map(|p| p.extra.keys().next())) {
            return Err(no(flow, at, format!("A step of this kind has no `{k}`.")));
        }
    }
    Ok(s)
}

fn an_id(o: &mut Map<String, Value>, new_id: &dyn Fn() -> Id) -> Result<()> {
    match o.get("id").and_then(Value::as_str) {
        Some(i) => drop(checked(i).map_err(|_| Error::Bad("An id has up to 64 letters, digits, - and _.".into()))?),
        None => drop(o.insert("id".into(), json!(new_id()))),
    }
    Ok(())
}

fn filled(m: &Model, flow: &str, mut v: Value, at: &str, depth: usize, new_id: &dyn Fn() -> Id) -> Result<Value> {
    if depth > MAX_PATH_DEPTH {
        return Err(no(flow, at, "The paths are too deep."));
    }
    let o = v.as_object_mut().ok_or_else(|| no(flow, at, "This isn't a step."))?;
    an_id(o, new_id)?;
    let unset = |o: &Map<String, Value>, k: &str| o.get(k).is_none_or(Value::is_null);
    let along = o.get("connection").and_then(Value::as_str).and_then(|c| m.connections.get(c));
    if let Some(c) = along.filter(|_| o.get("kind") == Some(&json!("message")) && unset(o, "from") && unset(o, "to")) {
        let (a, b) = if o.get("response") == Some(&json!(true)) { (&c.to, &c.from) } else { (&c.from, &c.to) };
        o.insert("from".into(), json!(a));
        o.insert("to".into(), json!(b));
    }
    for (i, p) in o.get_mut("paths").and_then(Value::as_array_mut).into_iter().flatten().enumerate() {
        let at = format!("{at}.paths[{i}]");
        let p = p.as_object_mut().ok_or_else(|| no(flow, &at, "This isn't a path."))?;
        an_id(p, new_id)?;
        p.retain(|_, v| !v.is_null());
        for (i, s) in p.get_mut("steps").and_then(Value::as_array_mut).into_iter().flatten().enumerate() {
            let mut n = filled(m, flow, s.take(), &format!("{at}.steps[{i}]"), depth + 1, new_id)?;
            n.as_object_mut().into_iter().for_each(|o| o.retain(|_, v| !v.is_null()));
            *s = n;
        }
    }
    Ok(v)
}

fn known(v: &Value) -> Result<()> {
    serde_json::from_value::<StepFields>(v.clone()).map(drop).map_err(|e| Error::Bad(format!("What was sent can't be read: {e}.")))
}

fn steps(c: &Call, m: &Model, flow: &str, all: Vec<Value>) -> Result<Vec<Step>> {
    all.into_iter().enumerate().map(|(i, v)| step(m, flow, v, &format!("steps[{i}]"), 0, &|| c.new_id())).collect()
}

fn create(c: &Call) -> Result<Answer> {
    let (l, n): (_, NewFlow) = (c.id("landscape")?, c.body()?);
    n.steps.iter().try_for_each(known)?;
    let id = match &n.id {
        Some(i) => checked(i).map_err(|_| Error::Bad("An id has up to 64 letters, digits, - and _.".into()))?,
        None => c.new_id(),
    };
    change(c, &l, &format!("Add {}", n.name), |m| {
        let order = n.order.unwrap_or_else(|| m.flows.values().filter(|f| f.diagram == n.diagram).map(|f| f.order + 1.0).fold(0.0, f64::max));
        let f = Flow { id: id.clone(), name: n.name.clone(), diagram: n.diagram.clone(), description: n.description.clone(), order, steps: steps(c, m, &id, n.steps.clone())?, ..Default::default() };
        Ok(vec![Command::Put { record: Record::Flow(f.into()) }])
    })?;
    let (v, r) = records::after(c, &l, Kind::Flow, &id)?;
    Ok(Answer::made(v)?.of_revision(r))
}

fn update(c: &Call) -> Result<Answer> {
    let (l, id, mut fields) = (c.id("landscape")?, c.id("flow")?, c.fields::<FlowFields>()?);
    change(c, &l, "Change a flow", |m| {
        records::found(m, Kind::Flow, &id)?;
        if let Some(Value::Array(all)) = fields.get("steps").cloned() {
            fields.insert("steps".into(), json!(steps(c, m, &id, all)?));
        }
        Ok(if fields.is_empty() { vec![] } else { vec![Command::Patch { kind: Kind::Flow, id: id.clone(), fields }] })
    })?;
    given(c, &l, &id)
}

fn given(c: &Call, l: &str, id: &str) -> Result<Answer> {
    let (v, r) = records::after(c, l, Kind::Flow, id)?;
    Ok(Answer::json(v)?.of_revision(r))
}

/// Changes the steps of the flow in the address, and gives the flow. `f` is one of the app's own ways to change them.
fn with_steps(c: &Call, label: &str, f: impl FnOnce(&Model, &str, &mut Vec<Step>) -> Result<()>) -> Result<Answer> {
    let (l, id) = (c.id("landscape")?, c.id("flow")?);
    change(c, &l, label, |m| {
        let flow = m.flows.get(&id).ok_or(Error::NotFound)?;
        let mut new = flow.steps.clone();
        f(m, &id, &mut new)?;
        if new == flow.steps {
            return Ok(vec![]);
        }
        Ok(vec![Command::Patch { kind: Kind::Flow, id: id.clone(), fields: Map::from_iter([("steps".into(), json!(new))]) }])
    })?;
    given(c, &l, &id)
}

/// Why something can't go to a place.
fn no_place(flow: &str, all: &[Step], p: &Place) -> Error {
    let there = match p {
        Place::Before(s) | Place::After(s) => flows::step(all, s).is_some(),
        Place::End(p) => p.as_ref().is_none_or(|p| flows::path(all, p).is_some()),
    };
    no(flow, "at", if there { "The paths would be too deep." } else { "This place isn't in the flow, or it's inside of what's moved." })
}

fn text(c: &Call, mime: &'static str, ending: &str, f: impl Fn(&Model, &Flow) -> String) -> Result<Answer> {
    let (l, id) = (c.id("landscape")?, c.id("flow")?);
    c.may(&l, Right::Export)?;
    let ((name, s), r) = c.model(&l, |m| {
        let x = m.flows.get(&id).ok_or(Error::NotFound)?;
        Ok((x.name.clone(), f(m, x)))
    })?;
    Ok(Answer::file(mime, &format!("{name}.{ending}"), s.into_bytes()).of_revision(r))
}

const TEXT: &str = "text/plain; charset=utf-8";

pub fn operations() -> Vec<Operation> {
    vec![
        op(Method::GET, "/landscapes/{landscape}/flows", "flows.list", "Lists flows by name").like(&["flows/list"]).query::<Which>().lists::<Flow>().at()
            .does(|c| {
                let w: Which = c.query()?;
                records::list(c, |m| Ok(w.find(m)), |f: &Flow| (&f.name, &f.id))
            }),
        op(Method::GET, "/landscapes/{landscape}/flows/{flow}", "flows.get", "Gives a flow with all of its steps").like(&["flows/get"]).gives::<Flow>().at()
            .does(|c| records::get(c, Kind::Flow, "flow")),
        op(Method::GET, "/landscapes/{landscape}/flows/{flow}/exists", "flows.exists", "Whether there's a flow").like(&["flows/exists"]).gives::<Exists>().at()
            .does(|c| records::exists(c, Kind::Flow, "flow")),
        op(Method::POST, "/landscapes/{landscape}/flows", "flows.create", "Adds a flow to a diagram").like(&["flows/create"]).body::<NewFlow>().gives::<Flow>().at().does(create),
        op(Method::PATCH, "/landscapes/{landscape}/flows/{flow}", "flows.update", "Changes some fields of a flow, or all of its steps").like(&["flows/update"]).body::<FlowFields>().gives::<Flow>().at().does(update),
        op(Method::DELETE, "/landscapes/{landscape}/flows/{flow}", "flows.delete", "Deletes a flow").like(&["flows/delete"]).at().does(|c| delete(c, Kind::Flow, "flow", "Delete a flow")),
        // ----------------------------------------------------------------- steps
        op(Method::POST, "/landscapes/{landscape}/flows/{flow}/steps", "flows.addStep", "Adds a step, also on a path, and gives the flow").body::<NewStep>().gives::<Flow>().at()
            .does(|c| {
                let n: NewStep = c.body()?;
                known(&n.step)?;
                let place = n.at.clone().place()?;
                with_steps(c, "Add a step", |m, flow, all| {
                    let new = step(m, flow, n.step, "step", 0, &|| c.new_id())?;
                    if flows::insert(all, &place, new) { Ok(()) } else { Err(no_place(flow, all, &place)) }
                })
            }),
        op(Method::PATCH, "/landscapes/{landscape}/flows/{flow}/steps/{step}", "flows.updateStep", "Changes some fields of a step, wherever it is in the flow, and gives the flow").body::<StepFields>().gives::<Flow>().at()
            .does(|c| {
                let (id, fields) = (c.id("step")?, c.fields::<StepFields>()?);
                with_steps(c, "Change a step", |m, flow, all| {
                    let old = flows::step(all, &id).ok_or(Error::NotFound)?;
                    if fields.get("id").is_some_and(|i| *i != json!(id)) {
                        return Err(no(flow, "id", "An id never changes."));
                    }
                    let mut v = serde_json::to_value(old)?.as_object().cloned().unwrap_or_default();
                    // another kind has other fields, and keeps none of those that it had
                    if fields.get("kind").is_some_and(|k| Some(k) != v.get("kind")) {
                        v.retain(|k, _| ["id", "title", "detail"].contains(&k.as_str()));
                    }
                    // along another connection it goes between others
                    if (fields.contains_key("connection") || fields.contains_key("response")) && !fields.contains_key("from") && !fields.contains_key("to") {
                        v.retain(|k, _| k != "from" && k != "to");
                    }
                    // lists are replaced, so nothing is merged into the paths
                    for (k, x) in fields {
                        if x.is_null() { drop(v.remove(&k)) } else { drop(v.insert(k, x)) }
                    }
                    let new = step(m, flow, Value::Object(v), "step", 0, &|| c.new_id())?;
                    *flows::step_mut(all, &id).ok_or(Error::NotFound)? = new;
                    Ok(())
                })
            }),
        op(Method::DELETE, "/landscapes/{landscape}/flows/{flow}/steps/{step}", "flows.deleteStep", "Deletes a step with all that's on its paths, and gives the flow").gives::<Flow>().at()
            .does(|c| {
                let id = c.id("step")?;
                with_steps(c, "Delete a step", |_, _, all| flows::remove(all, &id).map(drop).ok_or(Error::NotFound))
            }),
        op(Method::POST, "/landscapes/{landscape}/flows/{flow}/steps/{step}/move", "flows.moveStep", "Moves a step with all that's on its paths, also onto a path or out of one, and gives the flow").body::<Spot>().gives::<Flow>().at()
            .does(|c| {
                let (id, place) = (c.id("step")?, c.body::<Spot>()?.place()?);
                with_steps(c, "Move a step", |_, flow, all| {
                    flows::step(all, &id).ok_or(Error::NotFound)?;
                    // where it is already is fine too, and changes nothing
                    let (before, stays) = (all.clone(), matches!(&place, Place::Before(s) | Place::After(s) if *s == id));
                    if stays || flows::shift(all, &id, &place) {
                        return Ok(());
                    }
                    let mut without = before.clone();
                    let s = flows::remove(&mut without, &id).ok_or(Error::NotFound)?;
                    if flows::insert(&mut without, &place, s) { Ok(()) } else { Err(no_place(flow, &without, &place)) }
                })
            }),
        op(Method::POST, "/landscapes/{landscape}/flows/{flow}/steps/{step}/paths", "flows.addPath", "Adds a path to a step that has some, and gives the flow").body::<NewPath>().gives::<Flow>().at()
            .does(|c| {
                let (id, n): (_, NewPath) = (c.id("step")?, c.body()?);
                n.steps.iter().try_for_each(known)?;
                with_steps(c, "Add a path", |m, flow, all| {
                    let new = Path { id: n.id.as_deref().map(checked).transpose()?.unwrap_or_else(|| c.new_id()), name: n.name, steps: steps(c, m, flow, n.steps)?, ..Default::default() };
                    let paths = flows::step_mut(all, &id).ok_or(Error::NotFound)?.paths_mut();
                    paths.ok_or_else(|| no(flow, "paths", "Only a choice, or what happens at once, has paths."))?.push(new);
                    Ok(())
                })
            }),
        op(Method::PATCH, "/landscapes/{landscape}/flows/{flow}/paths/{path}", "flows.updatePath", "Gives a path another name or another place, and gives the flow").body::<PathChange>().gives::<Flow>().at()
            .does(|c| {
                let (id, n): (_, PathChange) = (c.id("path")?, c.body()?);
                with_steps(c, "Change a path", |_, _, all| {
                    flows::path(all, &id).ok_or(Error::NotFound)?;
                    if let Some(name) = &n.name {
                        flows::rename_path(all, &id, name);
                    }
                    if let Some(to) = n.position {
                        let at = |all: &[Step]| all_steps(all).into_iter().find_map(|s| s.paths().iter().position(|p| p.id == id));
                        // one place at a time, until it's there or at an end
                        while let Some(now) = at(all).filter(|now| *now != to) {
                            if !flows::move_path(all, &id, now > to) {
                                break;
                            }
                        }
                    }
                    Ok(())
                })
            }),
        op(Method::DELETE, "/landscapes/{landscape}/flows/{flow}/paths/{path}", "flows.deletePath", "Deletes a path with all that's on it, and gives the flow").gives::<Flow>().at()
            .does(|c| {
                let id = c.id("path")?;
                with_steps(c, "Delete a path", |_, _, all| flows::remove_path(all, &id).map(drop).ok_or(Error::NotFound))
            }),
        // -------------------------------------------------------- pictures and text
        op(Method::GET, "/landscapes/{landscape}/flows/{flow}/thumbnail", "flows.thumbnail", "Gives a small picture of a flow: its diagram, with the numbers of the steps").like(&["flows/get-thumbnail"]).counts_as(Meter::Export)
            .query::<Small>().gives_file(&["image/png", "image/svg+xml"]).at()
            .does(|c| {
                let id = c.id("flow")?;
                pictures::small(c, |m| {
                    let f = m.flows.get(&id).ok_or(Error::NotFound)?;
                    Ok((diagram(m, &f.diagram)?, Some(id.clone())))
                })
            }),
        op(Method::GET, "/landscapes/{landscape}/flow-thumbnails", "flows.thumbnails", "Says where the small pictures of flows are, and which of them changed").like(&["flows/list-thumbnails"]).counts_as(Meter::Export)
            .query::<Which>().lists::<Thumbnail>().at()
            .does(|c| {
                let w: Which = c.query()?;
                pictures::list(c, |m| w.find(m).into_iter().filter_map(|f| Some((by_name(&f.name, &f.id), m.diagrams.get(&f.diagram)?.clone(), Some(f.id.clone())))).collect())
            }),
        op(Method::GET, "/landscapes/{landscape}/flows/{flow}/text", "flows.text", "Gives a flow as an outline to read").like(&["flows/export/text"]).gives_file(&[TEXT]).at()
            .does(|c| text(c, TEXT, "txt", flow_text::outline)),
        op(Method::GET, "/landscapes/{landscape}/flows/{flow}/mermaid", "flows.mermaid", "Gives a flow as a sequence diagram for Mermaid").like(&["flows/export/mermaid"]).gives_file(&[TEXT]).at()
            .does(|c| text(c, TEXT, "mmd", flow_text::mermaid)),
        op(Method::GET, "/landscapes/{landscape}/flows/{flow}/dynamic", "flows.dynamic", "Gives a flow as a dynamic diagram of C4 for Mermaid").gives_file(&[TEXT]).at()
            .does(|c| text(c, TEXT, "mmd", mermaid_dynamic)),
        op(Method::GET, "/landscapes/{landscape}/flows/{flow}/code", "flows.code", "Gives a flow as code for PlantUML").like(&["flows/export/code"]).gives_file(&[TEXT]).at()
            .does(|c| text(c, TEXT, "puml", flow_text::plantuml)),
    ]
}
