//! What AI apps read of a model, and the changes they ask for as commands. `src/model_tools.rs` offers these.
//!
//! Every reference is by id, and an answer has the name next to it. What a change comes with is told before it's made.

use super::context::{cleaned, cleaned_line};
use super::flows::{self, Harm, Trouble};
use super::{
    ChangeSet, Command, Connection, Decision, Diagram, Effect, Flow, Graph, Id, Kind, Level, Link, Model, Object, ObjectKind, Placement, Project, Record, Step, Subtype,
    all_steps, arranged, convert, dependencies, draw_lines, lay_out, links, plain_name, plan, proposal::kind_of, reach, relocate, retarget, search,
    tried, written_told,
};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

/// How many rows a list has at most.
pub const MOST_ROWS: usize = 200;
/// How many changes can be asked for at a time.
pub const MOST_CHANGES: usize = 300;

/// The kinds that can be listed, by the words the tools have for them.
pub const KINDS: [(&str, Kind); 15] = [
    ("landscape", Kind::Landscape),
    ("domain", Kind::Domain),
    ("object", Kind::Object),
    ("connection", Kind::Connection),
    ("diagram", Kind::Diagram),
    ("flow", Kind::Flow),
    ("team", Kind::Team),
    ("tag", Kind::Tag),
    ("tag_group", Kind::TagGroup),
    ("technology", Kind::Technology),
    ("decision", Kind::Decision),
    ("environment", Kind::Environment),
    ("contract", Kind::Contract),
    ("channel", Kind::Channel),
    ("document", Kind::Document),
];

/// The words for the kinds of objects.
pub const TYPES: [&str; 10] = ["actor", "system", "app", "store", "component", "code", "group", "node", "infrastructure", "instance"];

pub fn word_of(k: Kind) -> &'static str {
    KINDS.iter().find(|w| w.1 == k).map_or("diagram_group", |w| w.0)
}

fn kebab(v: impl serde::Serialize) -> Value {
    serde_json::to_value(v).unwrap_or_default()
}

/// An id with its name.
pub(super) fn named(m: &Model, kind: Kind, id: &str) -> Value {
    json!({ "id": id, "name": m.name_of(kind, id) })
}

pub(super) fn all_named(m: &Model, kind: Kind, ids: &[Id]) -> Value {
    ids.iter().map(|i| named(m, kind, i)).collect()
}

/// Leaves out what says nothing.
pub(super) fn brief(mut v: Value) -> Value {
    if let Some(o) = v.as_object_mut() {
        o.retain(|_, v| !(v.is_null() || v == "" || *v == json!([]) || *v == json!({})));
    }
    v
}

fn domain_of_root(m: &Model, id: &str) -> Option<Id> {
    m.objects.get(id).filter(|o| o.kind == ObjectKind::Root).map(|o| o.domain.clone())
}

// -------------------------------------------------------------------- reading

/// What a list is narrowed down to. All of these are ids.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Narrow {
    pub domain: Option<Id>,
    /// What's right in this object or domain.
    pub parent: Option<Id>,
    pub diagram: Option<Id>,
    pub team: Option<Id>,
    pub tag: Option<Id>,
    pub technology: Option<Id>,
    pub kind: Option<ObjectKind>,
    pub subtype: Option<Subtype>,
    pub environment: Option<Id>,
    pub status: Option<Value>,
    /// For connections, what kind they are.
    pub relation: Option<super::Relation>,
}

fn object_row(m: &Model, o: &Object) -> Value {
    let deployed = o.kind.is_deployed();
    let place = |kind: Kind, on: bool| if on { named(m, kind, &o.domain) } else { Value::Null };
    brief(json!({
        "id": o.id, "name": o.name, "type": o.kind, "subtype": o.subtype, "path": m.path_of(&o.id), "domain": place(Kind::Domain, !deployed),
        "environment": place(Kind::Environment, deployed), "instance_of": o.of.as_ref().map(|i| named(m, Kind::Object, i)), "count": o.count,
        "status": kebab(o.status), "external": if o.external { json!(true) } else { Value::Null }, "caption": o.caption,
        "owners": all_named(m, Kind::Team, &o.teams),
    }))
}

fn connection_row(m: &Model, c: &Connection) -> Value {
    brief(json!({
        "id": c.id, "name": c.name, "from": named(m, Kind::Object, &c.from), "to": named(m, Kind::Object, &c.to),
        "via": c.via.as_ref().map(|v| named(m, Kind::Object, v)), "direction": kebab(c.direction), "relation": c.relation, "status": kebab(c.status),
    }))
}

/// What a diagram looks into: a domain or an object.
fn scope_of(m: &Model, id: &str) -> Value {
    match domain_of_root(m, id) {
        Some(d) => json!({ "kind": "domain", "id": d, "name": m.name_of(Kind::Domain, &d) }),
        None if m.landscape.id == id => json!({ "kind": "landscape", "id": id, "name": m.landscape.name }),
        None => json!({ "kind": "object", "id": id, "name": m.name_of(Kind::Object, id) }),
    }
}

/// One line about a record.
pub fn row(m: &Model, kind: Kind, id: &str) -> Value {
    match m.get(kind, id) {
        Some(Record::Object(o)) => object_row(m, &o),
        Some(Record::Connection(c)) => connection_row(m, &c),
        Some(Record::Diagram(d)) => brief(json!({
            "id": d.id, "name": d.name, "level": d.level, "scope": scope_of(m, &d.scope), "environment": d.environment.as_ref().map(|e| named(m, Kind::Environment, e)), "objects": d.placements.len(),
        })),
        Some(Record::Flow(f)) => json!({ "id": f.id, "name": f.name, "diagram": named(m, Kind::Diagram, &f.diagram), "steps": all_steps(&f.steps).len() }),
        Some(Record::Tag(t)) => json!({ "id": t.id, "name": t.name, "group": named(m, Kind::TagGroup, &t.group) }),
        Some(Record::Decision(d)) => brief(json!({ "id": d.id, "number": d.number, "name": d.title, "status": d.status, "date": d.date, "summary": d.summary })),
        Some(Record::Contract(c)) => written_told::contract_row(m, &c),
        Some(Record::Channel(c)) => written_told::channel_row(m, &c),
        Some(Record::Document(d)) => written_told::document_row(m, &d),
        Some(r) => json!({ "id": r.id(), "name": m.title(&r) }),
        None => Value::Null,
    }
}

/// The ids of a kind that fit, in the order of their names.
pub fn listed(m: &Model, kind: Kind, n: &Narrow) -> Vec<Id> {
    let in_domain = |id: &Id| n.domain.as_ref().is_none_or(|d| m.objects.get(id).is_some_and(|o| o.domain == *d));
    let has = |of: &Option<Id>, l: &[Id]| of.as_ref().is_none_or(|t| l.contains(t));
    let status = |s: Value| n.status.as_ref().is_none_or(|w| *w == s);
    let shown = n.diagram.as_ref().and_then(|d| m.diagrams.get(d));
    let mut out: Vec<(String, Id)> = match kind {
        Kind::Landscape => vec![(String::new(), m.landscape.id.clone())],
        Kind::Domain => m.domains.values().map(|d| (format!("{:020.3}", d.order), d.id.clone())).collect(),
        Kind::Object => {
            let parent = n.parent.as_ref().map(|p| m.domains.get(p).map_or(p, |d| &d.root).clone());
            let fits = |o: &&Arc<Object>| {
                o.kind != ObjectKind::Root
                    && in_domain(&o.id)
                    && n.kind.is_none_or(|k| o.kind == k)
                    && n.subtype.is_none_or(|s| m.meant(o).subtype == Some(s))
                    && n.environment.as_ref().is_none_or(|e| o.domain == *e)
                    && parent.as_ref().is_none_or(|p| o.parent.as_ref() == Some(p))
                    && shown.is_none_or(|d| d.placements.values().any(|p| p.object == o.id))
                    && has(&n.team, &o.teams)
                    && has(&n.tag, &o.tags)
                    && has(&n.technology, &o.technologies)
                    && status(kebab(o.status))
            };
            m.objects.values().filter(fits).map(|o| (plain_name(&m.path_of(&o.id)), o.id.clone())).collect()
        }
        Kind::Connection => {
            let fits = |c: &&Arc<Connection>| {
                (n.domain.is_none() || in_domain(&c.from) || in_domain(&c.to))
                    && n.parent.as_ref().is_none_or(|p| m.is_within(&c.from, p) || m.is_within(&c.to, p))
                    && shown.is_none_or(|d| d.edges.values().any(|e| e.connection == c.id))
                    && has(&n.tag, &c.tags)
                    && has(&n.technology, &c.technologies)
                    && n.relation.is_none_or(|r| c.relation == Some(r))
                    && status(kebab(c.status))
            };
            m.connections.values().filter(fits).map(|c| (plain_name(&m.path_of(&c.from)) + &plain_name(&c.name), c.id.clone())).collect()
        }
        Kind::Diagram => {
            let parent = n.parent.as_ref().map(|p| m.domains.get(p).map_or(p, |d| &d.root).clone());
            let shows = |d: &Diagram| n.environment.as_ref().is_none_or(|e| d.environment.as_ref() == Some(e));
            let fits = |d: &&Arc<Diagram>| in_domain(&d.scope) && shows(d) && parent.as_ref().is_none_or(|p| d.scope == *p);
            m.diagrams.values().filter(fits).map(|d| (format!("{} {}", d.level.depth(), plain_name(&d.name)), d.id.clone())).collect()
        }
        Kind::Flow => {
            let fits = |f: &&Arc<Flow>| n.diagram.as_ref().is_none_or(|d| f.diagram == *d) && m.diagrams.get(&f.diagram).is_some_and(|d| in_domain(&d.scope));
            m.flows.values().filter(fits).map(|f| (plain_name(&f.name), f.id.clone())).collect()
        }
        Kind::Decision => m.decisions.values().filter(|d| status(kebab(d.status))).map(|d| (format!("{:010}", d.number), d.id.clone())).collect(),
        Kind::Team => m.teams.values().map(|r| (plain_name(&r.name), r.id.clone())).collect(),
        Kind::TagGroup => m.tag_groups.values().map(|r| (plain_name(&r.name), r.id.clone())).collect(),
        Kind::Tag => m.tags.values().map(|r| (plain_name(&r.name), r.id.clone())).collect(),
        Kind::Technology => m.technologies.values().map(|r| (plain_name(&r.name), r.id.clone())).collect(),
        Kind::Environment => m.environments.values().map(|r| (format!("{:020.3}", r.order), r.id.clone())).collect(),
        Kind::DiagramGroup => vec![],
        Kind::Contract | Kind::Channel | Kind::Document => {
            // those of something are those that it, or something inside of it, has a part in
            let about = |l: &[&[Id]]| l.concat().iter().any(|o| in_domain(o) && n.parent.as_ref().is_none_or(|p| m.domains.get(p).map_or_else(|| m.is_within(o, p), |d| m.objects.get(o).is_some_and(|o| o.domain == d.id))));
            let all = n.domain.is_none() && n.parent.is_none();
            match kind {
                Kind::Contract => m.contracts.values().filter(|c| all || about(&[&c.providers, &c.consumers])).map(|c| (plain_name(&c.name), c.id.clone())).collect(),
                Kind::Channel => m.channels.values().filter(|c| all || about(&[&c.producers, &c.consumers, c.object.as_slice()])).map(|c| (plain_name(&c.name), c.id.clone())).collect(),
                _ => m.documents.values().filter(|d| (all || about(&[&d.objects])) && has(&n.tag, &d.tags) && n.diagram.as_ref().is_none_or(|x| d.diagrams.contains(x))).map(|d| (plain_name(&d.title), d.id.clone())).collect(),
            }
        }
    };
    out.sort();
    out.into_iter().map(|r| r.1).collect()
}

/// Everything there is to find by its name, as pairs of a kind and an id, the best first.
pub fn found(p: &Project, g: &Graph, text: &str) -> Vec<(Kind, Id)> {
    let m = &p.model;
    let mut out: Vec<(Kind, Id)> = vec![];
    let mut put = |r: (Kind, Id)| if !out.contains(&r) { out.push(r) };
    // drafts are of no use here, as the tools only read the model itself
    for h in search::search(p, m, g, text, None).iter().filter(|h| !matches!(h.target, search::Target::Draft { .. })) {
        let (kind, id) = h.record();
        put((kind, id.clone()));
    }
    let words: Vec<String> = plain_name(text).split_whitespace().map(String::from).collect();
    let fits = |s: &str| !words.is_empty() && { let s = plain_name(s); words.iter().all(|w| s.contains(w.as_str())) };
    m.teams.values().filter(|r| fits(&r.name)).for_each(|r| put((Kind::Team, r.id.clone())));
    m.tags.values().filter(|r| fits(&r.name)).for_each(|r| put((Kind::Tag, r.id.clone())));
    m.technologies.values().filter(|r| fits(&r.name)).for_each(|r| put((Kind::Technology, r.id.clone())));
    let decision = |d: &&Arc<Decision>| fits(&format!("{} {} {}", d.number, d.title, d.summary));
    m.decisions.values().filter(decision).for_each(|d| put((Kind::Decision, d.id.clone())));
    // and last what only says it in its texts
    m.objects.values().filter(|o| o.kind != ObjectKind::Root && fits(&format!("{} {}", o.caption, o.description))).for_each(|o| put((Kind::Object, o.id.clone())));
    out
}

fn links_of(l: &[Link]) -> Value {
    l.iter().map(|l| brief(json!({ "name": l.name, "url": l.url }))).collect()
}

fn decisions_about(m: &Model, id: &str) -> Value {
    let about = m.decisions.values().filter(|d| d.objects.iter().chain(&d.diagrams).chain(&d.decisions).any(|i| i == id));
    about.map(|d| json!({ "id": d.id, "number": d.number, "title": d.title, "status": d.status })).collect()
}

/// The objects and connections that have a tag, a technology or a team.
fn users(m: &Model, kind: Kind, id: &Id) -> (Value, Value) {
    let n = match kind {
        Kind::Team => Narrow { team: Some(id.clone()), ..Default::default() },
        Kind::Tag => Narrow { tag: Some(id.clone()), ..Default::default() },
        _ => Narrow { technology: Some(id.clone()), ..Default::default() },
    };
    let some = |k: Kind| -> Value { listed(m, k, &n).iter().take(MOST_ROWS).map(|i| named(m, k, i)).collect() };
    (some(Kind::Object), if kind == Kind::Team { json!([]) } else { some(Kind::Connection) })
}

fn why(t: Trouble) -> &'static str {
    match t {
        Trouble::Unset => "nothing is chosen for it yet",
        Trouble::Gone => "what it's about is gone from the model",
        Trouble::NotHere => "what it's about isn't on the diagram of the flow",
        Trouble::Moved => "its connection goes between others",
        Trouble::Itself => "the flow would lead to itself",
    }
}

/// All that's known of a record.
pub fn detail(m: &Model, g: &Graph, kind: Kind, id: &str) -> Option<Value> {
    let r = m.get(kind, id)?;
    let v = match &r {
        Record::Landscape(l) => json!({
            "id": l.id, "name": l.name, "description": l.description, "default_domain": l.default_domain,
            "domains": listed(m, Kind::Domain, &Narrow::default()).iter().map(|d| named(m, Kind::Domain, d)).collect::<Vec<_>>(),
            "environments": listed(m, Kind::Environment, &Narrow::default()).iter().map(|d| named(m, Kind::Environment, d)).collect::<Vec<_>>(),
            "diagrams": all_named(m, Kind::Diagram, g.diagrams(&l.id)), "words": if m.words() == super::Words::C4 { json!("c4") } else { Value::Null },
            "counts": { "objects": m.objects.values().filter(|o| o.kind != ObjectKind::Root && !o.kind.is_deployed()).count(), "connections": m.connections.len(), "diagrams": m.diagrams.len(), "flows": m.flows.len(), "decisions": m.decisions.len() },
        }),
        Record::Domain(d) => json!({
            "id": d.id, "name": d.name, "description": d.description, "known_as": d.handles,
            "objects": g.children(&d.root).iter().map(|o| object_row(m, &m.objects[o])).collect::<Vec<_>>(),
            "diagrams": all_named(m, Kind::Diagram, g.diagrams(&d.root)),
        }),
        // the hidden top of a domain is nothing to anyone else
        Record::Object(o) if o.kind == ObjectKind::Root => return None,
        Record::Object(o) => {
            let mut v = object_row(m, o);
            let parent = o.parent.as_ref().filter(|p| domain_of_root(m, p).is_none() && !m.is_environment(p));
            let runs = |i: &Id| {
                let x = &m.objects[i];
                brief(json!({ "instance": i, "environment": named(m, Kind::Environment, &x.domain), "nodes": m.nodes_of(i), "count": x.count, "of": if x.of.as_deref() == Some(id) { Value::Null } else { json!(x.name) } }))
            };
            let lines = |out: bool| -> Vec<Value> {
                let l = if out { g.outgoing(id) } else { g.incoming(id) };
                l.iter().map(|c| connection_row(m, &m.connections[c])).collect()
            };
            let more = json!({
                "parent": parent.map(|p| named(m, Kind::Object, p)), "description": o.description, "links": links_of(&o.links),
                "technologies": all_named(m, Kind::Technology, &o.technologies), "tags": all_named(m, Kind::Tag, &o.tags),
                "groups": all_named(m, Kind::Object, &o.groups), "group_parent": o.group_parent.as_ref().map(|p| named(m, Kind::Object, p)), "external_id": o.external_id, "known_as": o.handles, "labels": o.labels,
                "inside": g.children(id).iter().map(|c| object_row(m, &m.objects[c])).collect::<Vec<_>>(),
                "runs_on": super::runs_on(m, g, id).iter().map(runs).collect::<Vec<_>>(), "looks_like": super::suggested(m, o),
                "outgoing": lines(true), "incoming": lines(false),
                "shown_on": all_named(m, Kind::Diagram, g.shown_in(id)), "diagrams_inside": all_named(m, Kind::Diagram, g.diagrams(id)),
                "flows": super::inventory::told_in(m, id).iter().map(|f| named(m, Kind::Flow, f)).collect::<Vec<_>>(), "decisions": decisions_about(m, id),
            });
            v.as_object_mut().zip(more.as_object()).into_iter().for_each(|(v, more)| v.extend(more.clone()));
            written_told::at(m, id).into_iter().for_each(|(k, l)| v[k] = l);
            v
        }
        Record::Connection(c) => {
            let mut v = connection_row(m, c);
            let more = json!({
                "description": c.description, "links": links_of(&c.links), "technologies": all_named(m, Kind::Technology, &c.technologies),
                "tags": all_named(m, Kind::Tag, &c.tags), "external_id": c.external_id, "known_as": c.handles, "labels": c.labels, "looks_like": super::likely(m, c), "shown_on": all_named(m, Kind::Diagram, g.drawn_in(id)),
                "flows": super::inventory::told_in(m, id).iter().map(|f| named(m, Kind::Flow, f)).collect::<Vec<_>>(),
            });
            v.as_object_mut().zip(more.as_object()).into_iter().for_each(|(v, more)| v.extend(more.clone()));
            v
        }
        Record::Diagram(d) => json!({
            "id": d.id, "name": d.name, "description": d.description, "level": d.level, "scope": scope_of(m, &d.scope),
            "environment": d.environment.as_ref().map(|e| named(m, Kind::Environment, e)), "key": if d.key.is_some() { json!(true) } else { Value::Null },
            "not_on_it": all_named(m, Kind::Object, &super::belongs_on(m, d)),
            "objects": d.placements.values().map(|p| json!({ "object": p.object, "name": m.name_of(Kind::Object, &p.object), "x": p.x.round(), "y": p.y.round(), "width": p.width.round(), "height": p.height.round() })).collect::<Vec<_>>(),
            "connections": d.edges.values().map(|e| {
                let at = |p: &Id| d.placements.get(p).map(|p| p.object.clone());
                json!({ "connection": e.connection, "name": m.connections.get(&e.connection).map(|c| c.name.clone()), "drawn_from": at(&e.from), "drawn_to": at(&e.to) })
            }).collect::<Vec<_>>(),
            "only_drawn": d.drawing.len() + d.under.len(),
            "flows": m.flows.values().filter(|f| f.diagram == d.id).map(|f| named(m, Kind::Flow, &f.id)).collect::<Vec<_>>(), "decisions": decisions_about(m, id),
        }),
        Record::Flow(f) => json!({
            "id": f.id, "name": f.name, "description": f.description, "diagram": named(m, Kind::Diagram, &f.diagram), "outline": super::flow_text::outline(m, f),
            "steps": f.steps,
            "to_mend": flows::troubles(m, f).iter().map(|(s, t)| json!({ "step": s, "why": why(*t) })).collect::<Vec<_>>(),
        }),
        Record::Team(t) => {
            let (objects, _) = users(m, kind, &t.id);
            json!({ "id": t.id, "name": t.name, "description": t.description, "color": t.color, "owns": objects })
        }
        Record::Tag(t) => {
            let (objects, connections) = users(m, kind, &t.id);
            json!({ "id": t.id, "name": t.name, "color": t.color, "group": named(m, Kind::TagGroup, &t.group), "objects": objects, "connections": connections })
        }
        Record::TagGroup(t) => json!({ "id": t.id, "name": t.name, "tags": m.tags.values().filter(|x| x.group == t.id).map(|x| named(m, Kind::Tag, &x.id)).collect::<Vec<_>>() }),
        Record::Technology(t) => {
            let (objects, connections) = users(m, kind, &t.id);
            let mut v = json!({ "id": t.id, "name": t.name, "description": t.description, "url": t.url, "objects": objects, "connections": connections });
            for (k, url) in [("docs", &t.docs), ("news", &t.news)].into_iter().filter(|x| !x.1.is_empty()) {
                v[k] = json!(url);
            }
            v
        }
        Record::Decision(d) => json!({
            "id": d.id, "number": d.number, "title": d.title, "status": d.status, "date": d.date, "author": d.author, "summary": d.summary, "context": d.context,
            "decision": d.decision, "notes": d.notes, "links": links_of(&d.links), "objects": all_named(m, Kind::Object, &d.objects),
            "diagrams": all_named(m, Kind::Diagram, &d.diagrams), "decisions": all_named(m, Kind::Decision, &d.decisions),
        }),
        Record::Environment(e) => json!({
            "id": e.id, "name": e.name, "description": e.description, "color": e.color,
            "nodes": g.children(&e.id).iter().map(|o| object_row(m, &m.objects[o])).collect::<Vec<_>>(),
            "instances": m.objects.values().filter(|o| o.kind == ObjectKind::Instance && o.domain == e.id).take(MOST_ROWS).map(|o| object_row(m, o)).collect::<Vec<_>>(),
            "missing": super::compared(m, g, None).into_iter().filter(|c| c.cells[m.environments_in_order().iter().position(|x| x.id == e.id).unwrap_or(0)] == super::Cell::Missing).map(|c| named(m, Kind::Object, &c.object)).collect::<Vec<_>>(),
            "diagrams": m.diagrams.values().filter(|d| d.environment.as_ref() == Some(&e.id)).map(|d| named(m, Kind::Diagram, &d.id)).collect::<Vec<_>>(),
        }),
        Record::DiagramGroup(g) => json!({ "id": g.id, "name": g.name }),
        Record::Contract(c) => written_told::contract(m, c),
        Record::Channel(c) => written_told::channel(m, c),
        Record::Document(d) => written_told::document(m, d),
    };
    Some(brief(v))
}

/// What an object needs and what needs it, and all that can be reached from it either way.
pub fn dependency_list(m: &Model, g: &Graph, object: &str, reaching: bool) -> Value {
    let rows = dependencies(m, g, object).into_iter().map(|d| {
        let way = match (d.outgoing, d.incoming) {
            (true, true) => "both",
            (true, _) => "needs",
            _ => "is_needed_by",
        };
        let mut v = connection_row(m, &d.connection);
        v["way"] = json!(way);
        v["with"] = object_row(m, &m.objects[&d.far]);
        if d.lower {
            v["from_inside"] = named(m, Kind::Object, &d.near);
        }
        v
    });
    let mut out = json!({ "object": object_row(m, &m.objects[object]), "dependencies": rows.collect::<Vec<_>>() });
    if reaching {
        for (k, forward) in [("reaches", true), ("reached_from", false)] {
            let mut all: Vec<(usize, Id)> = reach(m, g, object, forward).into_iter().map(|(id, n)| (n, id)).collect();
            all.sort();
            out[k] = all.iter().take(MOST_ROWS).map(|(n, id)| json!({ "id": id, "name": m.path_of(id), "steps": n })).collect();
        }
    }
    out
}

// ------------------------------------------------------------------- changing

/// The changes that were asked for, as commands, with the ids that new things got.
#[derive(Clone, Debug, Default)]
pub struct Asked {
    pub commands: Vec<Command>,
    pub ids: BTreeMap<String, Id>,
    /// The new ones that got no name to refer to them by.
    unnamed: Vec<Id>,
    /// The records that it's about, and not only touches.
    pub about: HashSet<Id>,
    /// What some of them come with.
    pub effects: Vec<Effect>,
}

struct Asking<'a> {
    now: Model,
    out: Asked,
    time: i64,
    new_id: &'a mut dyn FnMut() -> Id,
}

type Fields = Map<String, Value>;

/// The fields that can be given for each kind, as they're called in the tools.
pub fn fields_of(kind: Kind) -> &'static [&'static str] {
    match kind {
        Kind::Object => &[
            "name", "type", "subtype", "of", "count", "parent", "external", "status", "caption", "description", "links", "tags", "technologies", "teams", "groups", "group_parent", "external_id",
        ],
        Kind::Connection => &["name", "from", "to", "via", "direction", "relation", "status", "description", "links", "tags", "technologies", "external_id"],
        Kind::Diagram => &["name", "scope", "level", "environment", "key", "description", "objects"],
        Kind::Flow => &["name", "diagram", "description", "steps"],
        Kind::Decision => &["title", "status", "summary", "context", "decision", "notes", "date", "author", "links", "objects", "diagrams", "decisions"],
        Kind::Environment => &["name", "description", "color"],
        Kind::Contract => &["name", "type", "version", "description", "text", "url", "servers", "providers", "consumers"],
        Kind::Channel => &["name", "broker", "topic", "format", "schema", "description", "object", "producers", "consumers"],
        Kind::Document => &["title", "text", "tags", "objects", "diagrams", "decisions"],
        _ => &[],
    }
}

/// What can be made and changed, in words.
const CHANGEABLE: &str = "object, connection, diagram, flow, decision, environment, contract, channel or document";
const NO_TYPE: &str = "type has to be actor, system, app, store, component, code, group, node, infrastructure or instance";

fn text(f: &Fields, k: &str) -> Result<Option<String>, String> {
    match f.get(k) {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(String::new())),
        // these have limits of their own, and mean what they say to the letter
        Some(Value::String(s)) if matches!(k, "text" | "schema") => Ok(Some(s.clone())),
        // these are on one line
        Some(Value::String(s)) if matches!(k, "name" | "title" | "caption" | "date" | "author" | "external_id" | "version" | "topic" | "url") => Ok(Some(cleaned_line(s))),
        Some(Value::String(s)) if s.len() <= 100_000 => Ok(Some(cleaned(s))),
        Some(Value::String(_)) => Err(format!("{k} is too long")),
        Some(v) => Err(format!("{k} has to be a text, not {v}")),
    }
}

impl Asking<'_> {
    /// What an id or the name of something new in the same call stands for.
    fn id(&self, kind: Kind, s: &str) -> Result<Id, String> {
        let id = self.out.ids.get(s).cloned().unwrap_or_else(|| s.to_string());
        let there = self.now.get(kind, &id).is_some() && !(kind == Kind::Object && domain_of_root(&self.now, &id).is_some());
        if there { Ok(id) } else { Err(format!("there's no {} with the id \"{s}\"", word_of(kind))) }
    }

    /// The object behind something that can also be a domain.
    fn place(&self, s: &str) -> Result<Id, String> {
        if let Some(d) = self.now.domains.get(s) {
            return Ok(d.root.clone());
        }
        // what's made in the same call has another id by now
        let environment = self.out.ids.get(s).map_or(s, |i| i);
        if self.now.is_environment(environment) {
            return Ok(environment.into());
        }
        self.id(Kind::Object, s).map_err(|_| format!("there's no domain or object with the id \"{s}\""))
    }

    fn one(&self, f: &Fields, k: &str, kind: Kind) -> Result<Option<Value>, String> {
        match f.get(k) {
            None => Ok(None),
            Some(Value::Null) => Ok(Some(Value::Null)),
            Some(Value::String(s)) => self.id(kind, s).map(|i| Some(json!(i))).map_err(|e| format!("{k}: {e}")),
            Some(v) => Err(format!("{k} has to be an id, not {v}")),
        }
    }

    fn many(&self, f: &Fields, k: &str, kind: Kind) -> Result<Option<Vec<Id>>, String> {
        let all = match f.get(k) {
            None => return Ok(None),
            Some(Value::Null) => return Ok(Some(vec![])),
            Some(Value::Array(l)) => l,
            Some(_) => return Err(format!("{k} has to be a list of ids")),
        };
        let mut out: Vec<Id> = vec![];
        for v in all {
            let id = self.id(kind, v.as_str().ok_or_else(|| format!("{k} has to be a list of ids"))?).map_err(|e| format!("{k}: {e}"))?;
            if !out.contains(&id) {
                out.push(id);
            }
        }
        Ok(Some(out))
    }

    fn links(&mut self, f: &Fields) -> Result<Option<Value>, String> {
        let all = match f.get("links") {
            None => return Ok(None),
            Some(Value::Null) => return Ok(Some(Value::Null)),
            Some(Value::Array(l)) => l,
            Some(_) => return Err("links has to be a list of {name, url}".into()),
        };
        let mut out = vec![];
        for l in all {
            let url = l["url"].as_str().unwrap_or_default().trim();
            if links::target(url) == links::Target::Refused {
                return Err(format!("links: \"{}\" can't be a link", url.chars().take(60).collect::<String>()));
            }
            out.push(brief(json!({ "id": (self.new_id)(), "name": cleaned_line(l["name"].as_str().unwrap_or_default()), "url": url })));
        }
        Ok(Some(json!(out)))
    }

    /// Does something, so that what comes after it finds it done.
    fn put(&mut self, c: Vec<Command>) -> Result<(), String> {
        self.now = tried(&self.now, &c, self.time).map_err(|e| e.message)?;
        self.out.commands.extend(c);
        Ok(())
    }

    fn new_name(&mut self, v: &Value) -> Result<(Option<String>, Id), String> {
        let handle = v["id"].as_str().map(str::to_string);
        if let Some(h) = &handle
            && (h.is_empty() || self.out.ids.contains_key(h) || Kind::ALL.iter().any(|k| self.now.get(*k, h).is_some()))
        {
            return Err(format!("the id \"{h}\" is taken. For something new it's only a name to refer to it by in this call"));
        }
        Ok((handle, (self.new_id)()))
    }

    fn done_new(&mut self, handle: Option<String>, id: &str) {
        self.out.about.insert(id.into());
        match handle {
            Some(h) => drop(self.out.ids.insert(h, id.into())),
            None => self.out.unnamed.push(id.into()),
        }
    }

    fn change(&mut self, v: &Value) -> Result<(), String> {
        let kind = || {
            let k = v["kind"].as_str().ok_or("kind is missing")?;
            let k = KINDS.iter().find(|w| w.0 == k).map(|w| w.1).filter(|k| !fields_of(*k).is_empty());
            k.ok_or_else(|| format!("kind has to be {CHANGEABLE}. Only the user can change the others"))
        };
        let empty = Fields::new();
        let f = match &v["fields"] {
            Value::Null => &empty,
            Value::Object(o) => o,
            _ => return Err("fields has to be an object".into()),
        };
        let known = |kind: Kind| match f.keys().find(|k| !fields_of(kind).contains(&k.as_str())) {
            Some(k) => Err(format!("there's no field \"{k}\" for this, only {}", fields_of(kind).join(", "))),
            None => Ok(()),
        };
        let action = v["action"].as_str().unwrap_or_default();
        let used: &[&str] = match action {
            "create" => &["kind", "id", "fields"],
            "update" => &["kind", "id", "fields"],
            "place" => &["diagram", "objects", "x", "y", "width", "height"],
            "take_off" => &["diagram", "objects", "connections"],
            "show" => &["diagram", "connections"],
            "arrange" | "fill" => &["diagram"],
            _ => return Err("action has to be create, update, place, take_off, show, arrange or fill. delete_from_model deletes".into()),
        };
        if let Some(k) = v.as_object().into_iter().flatten().find(|(k, v)| *k != "action" && !v.is_null() && !used.contains(&k.as_str())).map(|f| f.0) {
            return Err(format!("\"{action}\" has no use for {k}, only for {}", used.join(", ")));
        }
        match action {
            "create" => {
                let kind = kind()?;
                known(kind)?;
                self.create(kind, v, f)
            }
            "update" => {
                let kind = kind()?;
                known(kind)?;
                let id = self.id(kind, v["id"].as_str().ok_or("id is missing")?)?;
                if f.is_empty() {
                    return Err("fields is empty".into());
                }
                self.out.about.insert(id.clone());
                self.update(kind, &id, f)
            }
            _ => self.arrange(action, v),
        }
    }

    /// The fields that are the same whether it's new or not, with the names they have in a record.
    fn shared(&mut self, kind: Kind, own: Option<&str>, f: &Fields) -> Result<Fields, String> {
        let mut out = Fields::new();
        for (k, to) in [("name", "name"), ("title", "title"), ("caption", "caption"), ("description", "description"), ("summary", "summary"), ("context", "context"), ("decision", "decision"), ("notes", "notes"), ("date", "date"), ("author", "author"), ("color", "color"), ("external_id", "externalId"), ("version", "version"), ("text", "text"), ("topic", "topic"), ("schema", "schema"), ("url", "url")] {
            if let Some(s) = text(f, k)? {
                if s.is_empty() && matches!(k, "name" | "title") && kind != Kind::Connection {
                    return Err(format!("{k} can't be empty"));
                }
                out.insert(to.into(), if s.is_empty() { Value::Null } else { json!(s) });
            }
        }
        for (k, v) in [("status", f.get("status")), ("direction", f.get("direction")), ("external", f.get("external")), ("count", f.get("count")), ("subtype", f.get("subtype")), ("relation", f.get("relation")), ("broker", f.get("broker")), ("format", f.get("format"))] {
            if let Some(v) = v {
                out.insert(k.into(), v.clone());
            }
        }
        if let Some(l) = self.links(f)? {
            out.insert("links".into(), l);
        }
        if kind == Kind::Contract {
            if let Some(k) = f.get("type") {
                let known = serde_json::from_value::<super::ContractKind>(k.clone()).map_err(|_| "type has to be openapi, grpc, graphql, asyncapi or mcp")?;
                out.insert("kind".into(), json!(known));
            }
            if let Some(url) = out.get("url").and_then(Value::as_str).filter(|u| !matches!(links::target(u), links::Target::Web(_))) {
                return Err(format!("url: \"{}\" isn't the address of a page", url.chars().take(60).collect::<String>()));
            }
            if let Some(l) = f.get("servers") {
                let all: Vec<super::Address> = if l.is_null() { vec![] } else { serde_json::from_value(l.clone()).map_err(|_| "servers has to be a list of {url, description}")? };
                out.insert("servers".into(), json!(all));
            }
        }
        if kind == Kind::Channel && let Some(o) = self.one(f, "object", Kind::Object)? {
            out.insert("object".into(), o);
        }
        let lists: &[(&str, Kind)] = match kind {
            Kind::Object => &[("tags", Kind::Tag), ("technologies", Kind::Technology), ("teams", Kind::Team), ("groups", Kind::Object)],
            Kind::Connection => &[("tags", Kind::Tag), ("technologies", Kind::Technology)],
            Kind::Decision => &[("objects", Kind::Object), ("diagrams", Kind::Diagram), ("decisions", Kind::Decision)],
            Kind::Contract => &[("providers", Kind::Object), ("consumers", Kind::Object)],
            Kind::Channel => &[("producers", Kind::Object), ("consumers", Kind::Object)],
            Kind::Document => &[("tags", Kind::Tag), ("objects", Kind::Object), ("diagrams", Kind::Diagram), ("decisions", Kind::Decision)],
            _ => &[],
        };
        for (k, of) in lists {
            if let Some(l) = self.many(f, k, *of)? {
                out.insert(k.to_string(), json!(l));
            }
        }
        if let Some(v) = self.one(f, "of", Kind::Object)? {
            out.insert("of".into(), v);
        }
        if let Some(v) = self.one(f, "via", Kind::Object)? {
            out.insert("via".into(), v);
        }
        if let Some(v) = self.one(f, "group_parent", Kind::Object)? {
            out.insert("groupParent".into(), v);
        }
        if let Some(v) = f.get("steps") {
            out.insert("steps".into(), json!(self.steps(v)?));
        }
        // the same thing twice is what external ids are there to prevent
        if let Some(Value::String(e)) = out.get("externalId") {
            let object = self.now.objects.values().find(|o| o.external_id.as_ref() == Some(e)).map(|o| &o.id).filter(|_| kind == Kind::Object);
            let there = object.or(self.now.connections.values().find(|c| c.external_id.as_ref() == Some(e)).map(|c| &c.id).filter(|_| kind == Kind::Connection));
            if let Some(id) = there.filter(|id| own != Some(id.as_str())) {
                return Err(format!("external_id: \"{e}\" is that of {id} already. Update that one instead"));
            }
        }
        Ok(out)
    }

    fn steps(&mut self, v: &Value) -> Result<Vec<Step>, String> {
        /// Gives every step and path an id, and has references lead to what's there.
        fn mend(a: &mut Asking, v: &mut Value, at: &str, depth: usize) -> Result<(), String> {
            if depth > super::MAX_PATH_DEPTH {
                return Err(format!("{at}: paths are nested too deep"));
            }
            let l = v.as_array_mut().ok_or_else(|| format!("{at} has to be a list"))?;
            for (i, s) in l.iter_mut().enumerate() {
                let at = format!("{at}[{i}]");
                let s = s.as_object_mut().ok_or_else(|| format!("{at} has to be an object"))?;
                if !s.get("id").is_some_and(Value::is_string) {
                    s.insert("id".into(), json!((a.new_id)()));
                }
                for (k, one) in [("title", true), ("detail", false)] {
                    if let Some(Value::String(t)) = s.get(k) {
                        let t = if one { cleaned_line(t) } else { cleaned(t) };
                        s.insert(k.into(), json!(t));
                    }
                }
                for (k, kind) in [("object", Kind::Object), ("from", Kind::Object), ("to", Kind::Object), ("connection", Kind::Connection), ("flow", Kind::Flow)] {
                    if let Some(Value::String(id)) = s.get(k) {
                        let id = a.id(kind, id).map_err(|e| format!("{at}.{k}: {e}"))?;
                        s.insert(k.into(), json!(id));
                    }
                }
                // the ends are those of the connection unless it says otherwise
                let c = s.get("connection").and_then(Value::as_str).and_then(|c| a.now.connections.get(c)).cloned();
                if let Some(c) = c.filter(|_| !s.contains_key("from") && !s.contains_key("to")) {
                    let back = s.get("response") == Some(&json!(true));
                    let (from, to) = if back { (&c.to, &c.from) } else { (&c.from, &c.to) };
                    s.insert("from".into(), json!(from));
                    s.insert("to".into(), json!(to));
                }
                for (i, p) in s.get_mut("paths").and_then(Value::as_array_mut).into_iter().flatten().enumerate() {
                    let at = format!("{at}.paths[{i}]");
                    let p = p.as_object_mut().ok_or_else(|| format!("{at} has to be an object"))?;
                    if !p.get("id").is_some_and(Value::is_string) {
                        p.insert("id".into(), json!((a.new_id)()));
                    }
                    if let Some(steps) = p.get_mut("steps") {
                        mend(a, steps, &format!("{at}.steps"), depth + 1)?;
                    }
                }
            }
            Ok(())
        }
        let mut v = v.clone();
        mend(self, &mut v, "steps", 0)?;
        let steps: Vec<Step> = serde_json::from_value(v).map_err(|e| format!("steps: {e}"))?;
        for s in all_steps(&steps) {
            let stray = s.extra.keys().next().or_else(|| s.paths().iter().find_map(|p| p.extra.keys().next()));
            if let Some(k) = stray {
                return Err(format!("steps: there's no field \"{k}\" for this kind of step"));
            }
        }
        Ok(steps)
    }

    fn create(&mut self, kind: Kind, v: &Value, f: &Fields) -> Result<(), String> {
        let (handle, id) = self.new_name(v)?;
        let shared = self.shared(kind, None, f)?;
        let need = |k: &str| f.get(k).and_then(Value::as_str).ok_or_else(|| format!("fields.{k} is missing"));
        // what a merge patch takes away isn't there in something new
        let mut own: Fields = shared.into_iter().filter(|(_, v)| !v.is_null()).collect();
        own.insert("id".into(), json!(id));
        let word = match kind {
            Kind::Object => {
                let k = kind_of(need("type")?).ok_or(NO_TYPE)?;
                if k == ObjectKind::Instance {
                    // it has the name of what it's of
                    let of = self.id(Kind::Object, need("of")?).map_err(|e| format!("of: {e}"))?;
                    own.insert("name".into(), json!(self.now.objects[&of].name));
                } else {
                    need("name")?;
                }
                let parent = self.place(need("parent")?).map_err(|e| format!("parent: {e}"))?;
                own.insert("kind".into(), json!(k));
                own.insert("domain".into(), json!(self.now.objects.get(&parent).map_or(&parent, |p| &p.domain)));
                own.insert("parent".into(), json!(parent));
                "object"
            }
            Kind::Connection => {
                for k in ["from", "to"] {
                    own.insert(k.into(), json!(self.id(Kind::Object, need(k)?).map_err(|e| format!("{k}: {e}"))?));
                }
                "connection"
            }
            Kind::Diagram => {
                need("name")?;
                let said = f.get("level").map(|l| serde_json::from_value::<Level>(l.clone()).map_err(|_| "level has to be landscape, context, app, component, code or deployment".to_string())).transpose()?;
                let whole = said == Some(Level::Landscape) || f.get("scope").and_then(Value::as_str) == Some(self.now.landscape.id.as_str());
                let environment = self.one(f, "environment", Kind::Environment)?.filter(|e| !e.is_null());
                let (scope, level) = if whole {
                    (self.now.landscape.id.clone(), Level::Landscape)
                } else {
                    let scope = self.place(need("scope")?).map_err(|e| format!("scope: {e}"))?;
                    let usual = self.now.usual_level(&scope).ok_or("scope: nothing can be inside of that, so it has no diagrams")?;
                    (scope, said.unwrap_or(if environment.is_some() { Level::Deployment } else { usual }))
                };
                let order = self.now.diagrams.values().filter(|d| d.scope == scope).map(|d| d.order + 1.0).fold(0.0, f64::max);
                own.extend([("scope".into(), json!(scope)), ("level".into(), json!(level)), ("order".into(), json!(order))]);
                own.extend(environment.map(|e| ("environment".to_string(), e)));
                if f.get("key") == Some(&json!(true)) {
                    own.insert("key".into(), json!({ "x": 0.0, "y": 0.0 }));
                }
                "diagram"
            }
            Kind::Flow => {
                need("name")?;
                own.insert("diagram".into(), json!(self.id(Kind::Diagram, need("diagram")?).map_err(|e| format!("diagram: {e}"))?));
                let order = self.now.flows.values().map(|d| d.order + 1.0).fold(0.0, f64::max);
                own.insert("order".into(), json!(order));
                "flow"
            }
            Kind::Environment => {
                need("name")?;
                own.insert("order".into(), json!(self.now.environments.values().map(|e| e.order + 1.0).fold(0.0, f64::max)));
                "environment"
            }
            Kind::Contract => {
                need("name")?;
                need("type")?;
                "contract"
            }
            Kind::Channel => {
                need("name")?;
                "channel"
            }
            Kind::Document => {
                need("title")?;
                "document"
            }
            _ => {
                need("title")?;
                own.insert("number".into(), json!(self.now.decisions.values().map(|d| d.number).max().unwrap_or(0) + 1));
                "decision"
            }
        };
        let record: Record = serde_json::from_value(json!({ word: own })).map_err(|e| format!("fields: {e}"))?;
        self.put(vec![Command::Put { record }])?;
        self.done_new(handle, &id);
        if let Some(objects) = self.many(f, "objects", Kind::Object)?.filter(|_| kind == Kind::Diagram) {
            objects.iter().try_for_each(|o| has_room(&self.now, &self.now.diagrams[&id], o))?;
            let c = lay_out(&self.now, &self.now.diagrams[&id], &objects, &|_| true, self.new_id);
            self.put(c)?;
            // the key goes below what's there now
            if let Some(d) = self.now.diagrams.get(&id).filter(|d| d.key.is_some()) {
                let key = super::view::key_place(d);
                self.put(vec![Command::Patch { kind, id: id.clone(), fields: Map::from_iter([("key".to_string(), json!(key))]) }])?;
            }
        }
        Ok(())
    }

    fn update(&mut self, kind: Kind, id: &str, f: &Fields) -> Result<(), String> {
        let mut shared = self.shared(kind, Some(id), f)?;
        if let (Kind::Diagram, Some(k)) = (kind, f.get("key")) {
            let on = k.as_bool().ok_or("key has to be true or false")?;
            let d = &self.now.diagrams[id];
            if on != d.key.is_some() {
                shared.insert("key".into(), if on { json!(super::view::key_place(d)) } else { Value::Null });
            }
        }
        if let (Kind::Diagram, Some(e)) = (kind, self.one(f, "environment", Kind::Environment)?) {
            shared.insert("environment".into(), e);
        }
        if kind == Kind::Diagram && f.contains_key("level") {
            return Err("level: a diagram stays what it is. Create another one".into());
        }
        if !shared.is_empty() {
            self.put(vec![Command::Patch { kind, id: id.into(), fields: shared }])?;
        }
        let s = |k: &str| f.get(k).map(|v| v.as_str().ok_or_else(|| format!("{k} has to be a text, not {v}"))).transpose();
        // these can come with others, which are told later
        let plans = match kind {
            Kind::Object => {
                let parent = s("parent")?.map(|p| self.place(p)).transpose().map_err(|e| format!("parent: {e}"))?;
                let to = s("type")?.map(|k| kind_of(k).ok_or(NO_TYPE)).transpose()?;
                match (to, parent) {
                    (Some(k), p) => Some(convert(&self.now, id, k, p.as_deref(), self.time)),
                    (None, Some(p)) => Some(relocate(&self.now, id, &p, self.time)),
                    _ => None,
                }
            }
            Kind::Connection if f.contains_key("from") || f.contains_key("to") => {
                let c = self.now.connections[id].clone();
                let end = |k: &str, now: &Id| s(k)?.map_or(Ok(now.clone()), |i| self.id(Kind::Object, i).map_err(|e| format!("{k}: {e}")));
                let (a, b) = (end("from", &c.from)?, end("to", &c.to)?);
                Some(retarget(&self.now, id, &a, &b, self.time))
            }
            Kind::Diagram if f.contains_key("scope") => {
                let to = self.place(s("scope")?.unwrap_or_default()).map_err(|e| format!("scope: {e}"))?;
                Some(super::move_diagram(&self.now, id, &to, self.time))
            }
            Kind::Diagram if f.contains_key("objects") => return Err("objects is only for a new diagram. Use place and take_off".into()),
            Kind::Flow if f.contains_key("diagram") => return Err("a flow stays on its diagram".into()),
            _ => None,
        };
        if let Some(p) = plans {
            if let Some(e) = p.blocked.first() {
                return Err(e.message.clone());
            }
            self.out.effects.extend(p.effects);
            self.put(p.commands)?;
        }
        Ok(())
    }

    /// What's on a diagram, and where.
    fn arrange(&mut self, action: &str, v: &Value) -> Result<(), String> {
        let id = self.id(Kind::Diagram, v["diagram"].as_str().ok_or("diagram is missing")?)?;
        self.out.about.insert(id.clone());
        let d = self.now.diagrams[&id].clone();
        let f = v.as_object().cloned().unwrap_or_default();
        let objects = self.many(&f, "objects", Kind::Object)?.unwrap_or_default();
        let connections = self.many(&f, "connections", Kind::Connection)?.unwrap_or_default();
        let number = |k: &str| match &v[k] {
            Value::Null => Ok(None),
            n => n.as_f64().filter(|n| n.is_finite() && n.abs() <= 1e6).map(Some).ok_or_else(|| format!("{k} has to be a number up to 1000000")),
        };
        let at = |o: &Id| d.placements.values().find(|p| p.object == *o);
        match action {
            "fill" => {
                let c = super::filled(&self.now, &d, self.new_id);
                if c.is_empty() { Err("everything that belongs on it is there already".into()) } else { self.put(c) }
            }
            "arrange" => {
                let c = arranged(&self.now, &d).ok_or("there's nothing on it yet")?;
                self.put(vec![c])
            }
            "take_off" => {
                if objects.is_empty() && connections.is_empty() {
                    return Err("objects or connections are needed".into());
                }
                let mut c = vec![];
                for o in &objects {
                    let p = at(o).ok_or_else(|| format!("\"{}\" isn't on that diagram", self.now.name_of(Kind::Object, o)))?;
                    c.push(Command::Unplace { diagram: id.clone(), placement: p.id.clone() });
                }
                let gone: HashSet<&Id> = objects.iter().filter_map(at).map(|p| &p.id).collect();
                for x in &connections {
                    // where things run, it has a line for each two instances
                    let lines: Vec<_> = d.edges.values().filter(|e| e.connection == *x).collect();
                    if lines.is_empty() {
                        return Err(format!("\"{}\" isn't on that diagram", self.now.name_of(Kind::Connection, x)));
                    }
                    let stay = lines.into_iter().filter(|e| !gone.contains(&e.from) && !gone.contains(&e.to));
                    c.extend(stay.map(|e| Command::Hide { diagram: id.clone(), edge: e.id.clone() }));
                }
                // those that nobody asked to take off, but that can't stay without what they're at
                let along = d.edges.values().filter(|e| (gone.contains(&e.from) || gone.contains(&e.to)) && !connections.contains(&e.connection));
                self.out.effects.extend(along.map(|e| Effect::LineGone(self.now.name_of(Kind::Connection, &e.connection), d.name.clone())));
                self.put(c)
            }
            "show" => {
                if connections.is_empty() {
                    return Err("connections are needed".into());
                }
                let mut c = vec![];
                for x in connections {
                    let k = self.now.connections[&x].clone();
                    let ways = self.now.ways_on(&d, &k);
                    if ways.is_empty() {
                        return Err(format!("both ends of \"{}\" have to be on the diagram first", self.now.name_of(Kind::Connection, &x)));
                    }
                    for w in ways.into_iter().filter(|w| w.shown.is_none()) {
                        let edge = super::EdgeView { id: (self.new_id)(), connection: w.connection, from: w.from, to: w.to, lower: w.lower, ..Default::default() };
                        c.push(Command::Show { diagram: id.clone(), edge });
                    }
                }
                self.put(c)
            }
            _ => {
                if objects.is_empty() {
                    return Err("objects are needed".into());
                }
                let (x, y, w, h) = (number("x")?, number("y")?, number("width")?, number("height")?);
                if [x, y, w, h].iter().any(Option::is_some) && objects.len() > 1 {
                    return Err("a place can only be given for one object".into());
                }
                if x.is_some() != y.is_some() {
                    return Err("x and y go together".into());
                }
                let new: Vec<Id> = objects.iter().filter(|o| at(o).is_none()).cloned().collect();
                new.iter().try_for_each(|o| has_room(&self.now, &d, o))?;
                // lines that somebody took off stay off
                let among = |k: &Connection| {
                    let has = |end: &Id| new.iter().any(|n| n == end || self.now.objects.get(n).is_some_and(|o| o.of.as_ref() == Some(end)));
                    has(&k.from) || has(&k.to)
                };
                let mut c = lay_out(&self.now, &d, &new, &among, self.new_id);
                let mut to = Fields::new();
                for (k, n) in [("x", x), ("y", y), ("width", w.map(|w| w.max(40.0))), ("height", h.map(|h| h.max(40.0)))] {
                    to.extend(n.map(|n| (k.to_string(), json!(n))));
                }
                if let ([o], false) = (&objects[..], to.is_empty()) {
                    let new = c.iter().find_map(|c| if let Command::Place { placement: Placement { id, .. }, .. } = c { Some(id.clone()) } else { None });
                    let p = at(o).map(|p| p.id.clone()).or(new).ok_or("it can't be placed")?;
                    c.push(Command::Patch { kind: Kind::Diagram, id: id.clone(), fields: Map::from_iter([("placements".into(), json!({ p: to }))]) });
                }
                if c.is_empty() {
                    // it's there, and nothing says where else it should be. Lines that are missing are all there's to do
                    c = draw_lines(&self.now, &d, &|k| objects.contains(&k.from) || objects.contains(&k.to), self.new_id);
                }
                self.put(c)
            }
        }
    }
}

/// Says why an object can't be on a diagram, before it'd be taken off again without a word.
fn has_room(m: &Model, d: &Diagram, id: &str) -> Result<(), String> {
    let Some(o) = m.objects.get(id) else { return Ok(()) };
    let elsewhere = d.environment.as_ref().is_some_and(|e| o.kind.is_deployed() && o.domain != *e);
    if !d.level.shows(o.kind) || d.scope == id || elsewhere {
        let level = serde_json::to_value(d.level).ok().and_then(|l| l.as_str().map(String::from)).unwrap_or_default();
        let why = if d.scope == id { "it's what that diagram looks into".into() } else if elsewhere { "it's in another environment".into() } else { format!("{} has no place on a diagram of the level {level}", super::a(o.kind).to_lowercase()) };
        return Err(format!("\"{}\" can't be on \"{}\": {why} (wrong-target)", o.name, d.name));
    }
    Ok(())
}

/// Makes commands of a list of changes. The first one that can't be made is told, with its place in the list.
pub fn translated(m: &Model, changes: &[Value], new_id: &mut dyn FnMut() -> Id, time: i64) -> Result<Asked, String> {
    if changes.is_empty() {
        return Err("changes is empty".into());
    }
    if changes.len() > MOST_CHANGES {
        return Err(format!("at most {MOST_CHANGES} changes at a time"));
    }
    let mut a = Asking { now: m.clone(), out: Asked::default(), time, new_id };
    for (i, v) in changes.iter().enumerate() {
        a.change(v).map_err(|e| format!("changes[{i}]: {}", e.trim_end_matches('.')))?;
    }
    // what has no name is told by the order it came in, once all names that were given are known
    let mut n = 0;
    for id in std::mem::take(&mut a.out.unnamed) {
        let free = loop {
            n += 1;
            let h = format!("new {n}");
            if !a.out.ids.contains_key(&h) {
                break h;
            }
        };
        a.out.ids.insert(free, id);
    }
    Ok(a.out)
}

/// What to delete, as commands. What goes with something else that's in the list isn't deleted twice.
pub fn deleted(m: &Model, kind: Kind, ids: &[Id]) -> Result<Asked, String> {
    if fields_of(kind).is_empty() {
        return Err(format!("kind has to be {CHANGEABLE}. Only the user can delete the others"));
    }
    if ids.is_empty() {
        return Err("ids is empty".into());
    }
    if let Some(id) = ids.iter().find(|i| m.get(kind, i).is_none() || domain_of_root(m, i).is_some()) {
        return Err(format!("there's no {} with the id \"{id}\"", word_of(kind)));
    }
    Ok(Asked { commands: super::inventory::delete_all(m, kind, ids), about: ids.iter().cloned().collect(), ..Default::default() })
}

/// What a change comes to, before it's made.
#[derive(Clone, Debug)]
pub struct Outcome {
    pub commands: Vec<Command>,
    pub set: ChangeSet,
    pub effects: Vec<Effect>,
    pub harms: Vec<Harm>,
}

/// Works out all that comes with a change. If it can't be made, it says why.
pub fn outcome(m: &Model, asked: &Asked, time: i64) -> Result<Outcome, super::Error> {
    let p = plan(m, asked.commands.clone(), time);
    if let Some(e) = p.blocked.into_iter().next() {
        return Err(e);
    }
    let set = super::would(m, &p.commands, time)?;
    let harms = tried(m, &p.commands, time).map(|after| flows::harmed(m, &after)).unwrap_or_default();
    let effects = asked.effects.iter().cloned().chain(p.effects).collect();
    Ok(Outcome { commands: p.commands, set, effects, harms })
}

impl Outcome {
    /// Whether something goes for good, or more happens than what was asked for.
    pub fn is_destructive(&self) -> bool {
        self.set.changes.iter().any(|c| c.after.is_none()) || !self.effects.is_empty() || !self.harms.is_empty()
    }

    /// Everything that would be different, for whoever asked.
    pub fn told(&self, m: &Model) -> Value {
        let (mut created, mut changed, mut gone) = (vec![], vec![], vec![]);
        for c in &self.set.changes {
            let Some(r) = c.after.as_ref().or(c.before.as_ref()) else { continue };
            if matches!(r, Record::Object(o) if o.kind == ObjectKind::Root) {
                continue;
            }
            let v = json!({ "kind": word_of(c.kind), "id": c.id, "name": m.title(r) });
            match (&c.before, &c.after) {
                (None, _) => created.push(v),
                (_, None) => gone.push(v),
                _ => changed.push(v),
            }
        }
        let effects: Vec<String> = self.effects.iter().map(effect).collect();
        let harms = self.harms.iter().filter_map(|h| {
            let f = m.flows.get(&h.flow)?;
            let title = flows::step(&f.steps, &h.step).map(|s| s.title.clone()).unwrap_or_default();
            Some(brief(json!({ "flow": named(m, Kind::Flow, &h.flow), "step": h.number, "title": title, "why": why(h.trouble) })))
        });
        brief(json!({ "created": created, "changed": changed, "deleted": gone, "comes_with_it": effects, "harmed_flow_steps": harms.collect::<Vec<_>>() }))
    }
}

/// What a change comes with, in plain words.
pub fn effect(e: &Effect) -> String {
    match e {
        Effect::TakenOff(o, d) => format!("{o} is taken off the diagram {d}"),
        Effect::LineGone(c, d) => format!("{c} is no longer drawn on the diagram {d}"),
        Effect::LineMoved(c, d) => format!("{c} goes elsewhere on the diagram {d}"),
        Effect::LandingGone(o, d) => format!("going into {o} on the diagram {d} leads to the first one again"),
        Effect::FlowGone(f, d) => format!("the flow {f} is deleted with the diagram {d}"),
        Effect::DiagramGone(d) => format!("the diagram {d} is deleted"),
    }
}

/// The steps of a flow that have nothing chosen, or can't be shown, for whoever wrote them.
pub fn to_mend(m: &Model, asked: &Asked) -> Vec<Value> {
    let flows = m.flows.values().filter(|f| asked.about.contains(&f.id));
    let one = |f: &Arc<Flow>| {
        let numbers = flows::numbers(&f.steps);
        flows::troubles(m, f).into_iter().map(|(s, t)| json!({ "flow": f.id, "step": numbers[&s], "why": why(t) })).collect::<Vec<_>>()
    };
    flows.flat_map(one).collect()
}

/// Whether a list of commands only touches what's drawn by hand on a diagram.
pub fn only_draws(c: &[Command]) -> bool {
    let free = |c: &Command| matches!(c, Command::Patch { kind: Kind::Diagram, fields, .. } if fields.keys().all(|k| matches!(k.as_str(), "drawing" | "under" | "background")));
    c.iter().all(free)
}

/// The same for something that was done.
pub fn only_drew(set: &ChangeSet) -> bool {
    let rest = |d: &Diagram| Diagram { drawing: vec![], under: vec![], background: None, camera: None, updated: 0, ..d.clone() };
    set.changes.iter().all(|c| matches!((&c.before, &c.after), (Some(Record::Diagram(a)), Some(Record::Diagram(b))) if rest(a) == rest(b)))
}

/// Has a step's kind be told by its word, for the description of the tool.
pub const STEP_KINDS: &str = "introduction, information, conclusion, process {object}, message {connection, response?}, alternate {paths: [{name, steps}]}, \
parallel {paths: [{name, steps}]}, subflow {flow}";
