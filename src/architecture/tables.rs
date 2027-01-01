//! Tables for spreadsheets, and the dependencies of objects as data.

use super::{Direction, Graph, Id, Kind, Model, Object, Scope, Selection, dependencies, exchange, select};
use crate::architecture::view::kind_name;
use serde_json::{Value, json};
use std::collections::BTreeSet;

/// One field. Spreadsheets take what begins with some characters as something to calculate, so these get a `'` before.
fn cell(s: &str) -> String {
    let risky = s.starts_with(['=', '+', '-', '@', '\t', '\r']);
    let s = if risky { format!("'{s}") } else { s.to_string() };
    if s.contains(['"', ',', '\n', '\r', ';']) || s.starts_with(' ') || s.ends_with(' ') { format!("\"{}\"", s.replace('"', "\"\"")) } else { s }
}

/// As RFC 4180 has it, with a mark at the start by which spreadsheets know that it's UTF-8.
fn table(head: &[&str], rows: Vec<Vec<String>>) -> String {
    let line = |l: Vec<String>| l.iter().map(|c| cell(c)).collect::<Vec<_>>().join(",") + "\r\n";
    let mut out = String::from("\u{feff}") + &line(head.iter().map(|h| h.to_string()).collect());
    rows.into_iter().for_each(|r| out += &line(r));
    out
}

fn date(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms).filter(|_| ms > 0).map(|d| d.format("%Y-%m-%dT%H:%M:%SZ").to_string()).unwrap_or_default()
}

fn word<T: serde::Serialize>(v: &T) -> String {
    serde_json::to_value(v).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default()
}

/// A text as it can be given to others, if that's wanted.
fn said(s: &str, redact: bool) -> String {
    if redact { exchange::redacted(s) } else { s.into() }
}

fn names(m: &Model, kind: Kind, l: &[Id], redact: bool) -> String {
    l.iter().map(|i| said(&m.name_of(kind, i), redact)).collect::<Vec<_>>().join("; ")
}

fn yes(b: bool) -> String {
    if b { "yes" } else { "no" }.into()
}

/// Links that can be shown to others, or all of them.
fn links(l: &[super::Link], redact: bool) -> String {
    let fine = l.iter().filter(|l| !redact || !exchange::is_local(&l.url) && exchange::redacted(&l.url) == l.url);
    fine.map(|l| if l.name.is_empty() { l.url.clone() } else { format!("{} <{}>", said(&l.name, redact), l.url) }).collect::<Vec<_>>().join("; ")
}

/// A row for each object of a scope.
pub fn objects_csv(m: &Model, g: &Graph, scope: &Scope, redact: bool) -> Option<String> {
    objects_csv_at(m, g, scope, redact, None)
}

/// The same for a landscape that's at an address, where each object has a link to it. Only people who may see the landscape get further.
pub fn objects_csv_at(m: &Model, g: &Graph, scope: &Scope, redact: bool, at: Option<&str>) -> Option<String> {
    let s = select(m, scope)?;
    let head = [
        "id", "name", "type", "domain", "parent_id", "path", "external", "status", "caption", "description", "teams", "tags", "technologies", "groups",
        "links", "diagrams", "connections_direct", "connections_inside", "external_id", "created", "updated",
        "subtype", "environment", "instance_of", "count", "link",
    ];
    let text = |t: &str| said(t, redact);
    let rows = m.objects.values().filter(|o| s.objects.contains(&o.id)).map(|o: &std::sync::Arc<Object>| {
        let c = m.counts(g, &o.id);
        vec![
            o.id.clone(),
            text(&o.name),
            word(&o.kind),
            if o.kind.is_deployed() { String::new() } else { text(&m.name_of(Kind::Domain, &o.domain)) },
            o.parent.clone().filter(|p| m.objects.get(p).is_some_and(|p| p.parent.is_some())).unwrap_or_default(),
            text(&m.path_of(&o.id)),
            yes(o.external),
            word(&o.status),
            text(&o.caption),
            text(&o.description),
            names(m, Kind::Team, &o.teams, redact),
            names(m, Kind::Tag, &o.tags, redact),
            names(m, Kind::Technology, &o.technologies, redact),
            names(m, Kind::Object, &o.groups, redact),
            links(&o.links, redact),
            g.shown_in(&o.id).len().to_string(),
            c.direct.to_string(),
            c.lower.to_string(),
            text(o.external_id.as_deref().unwrap_or_default()),
            date(o.created),
            date(o.updated),
            o.subtype.map(|s| s.id()).unwrap_or_default(),
            if o.kind.is_deployed() { text(&m.place_name(&o.domain)) } else { String::new() },
            o.of.clone().unwrap_or_default(),
            o.count.map(|c| c.to_string()).unwrap_or_default(),
            at.map(|at| format!("{at}?object={}", o.id)).unwrap_or_default(),
        ]
    });
    Some(table(&head, rows.collect()))
}

/// A row for each connection of a scope, also where several go between the same two.
pub fn connections_csv(m: &Model, g: &Graph, scope: &Scope, redact: bool) -> Option<String> {
    let s = select(m, scope)?;
    let head = [
        "id", "name", "sender_id", "sender", "sender_type", "receiver_id", "receiver", "receiver_type", "direction", "via_id", "via", "status",
        "description", "tags", "technologies", "sender_teams", "receiver_teams", "links", "diagrams", "external_id", "created", "updated",
        "sender_external", "sender_tags", "sender_technologies", "receiver_external", "receiver_tags", "receiver_technologies", "relation",
    ];
    let text = |t: &str| said(t, redact);
    let rows = m.connections.values().filter(|c| s.connections.contains(&c.id)).map(|c| {
        let end = |id: &Id| m.objects.get(id).map(|o| (text(&m.path_of(id)), kind_name(m, o), names(m, Kind::Team, &o.teams, redact))).unwrap_or_default();
        let (from, to) = (end(&c.from), end(&c.to));
        let more = [&c.from, &c.to].into_iter().flat_map(|id| {
            let o = m.objects.get(id);
            let of = |kind, l: fn(&Object) -> &Vec<Id>| o.map(|o| names(m, kind, l(o), redact)).unwrap_or_default();
            [o.map(|o| yes(o.external)).unwrap_or_default(), of(Kind::Tag, |o| &o.tags), of(Kind::Technology, |o| &o.technologies)]
        });
        let mut row = vec![
            c.id.clone(),
            text(&c.name),
            c.from.clone(),
            from.0,
            from.1,
            c.to.clone(),
            to.0,
            to.1,
            word(&c.direction),
            c.via.clone().unwrap_or_default(),
            c.via.as_ref().map(|v| text(&m.path_of(v))).unwrap_or_default(),
            word(&c.status),
            text(&c.description),
            names(m, Kind::Tag, &c.tags, redact),
            names(m, Kind::Technology, &c.technologies, redact),
            from.2,
            to.2,
            links(&c.links, redact),
            g.drawn_in(&c.id).len().to_string(),
            text(c.external_id.as_deref().unwrap_or_default()),
            date(c.created),
            date(c.updated),
        ];
        row.extend(more);
        row.push(c.relation.map(|r| r.id().to_string()).unwrap_or_default());
        row
    });
    Some(table(&head, rows.collect()))
}

/// A row for each contract that an object of a scope offers or uses.
pub fn contracts_csv(m: &Model, scope: &Scope, redact: bool) -> Option<String> {
    let s = select(m, scope)?;
    let head = ["id", "name", "type", "version", "description", "offered_by", "used_by", "servers", "url", "operations", "types", "created", "updated"];
    let text = |t: &str| said(t, redact);
    let of = super::report_written::told_of(m, scope, &s.objects, &s.diagrams);
    let rows = of.iter().filter(|x| x.0 == Kind::Contract).filter_map(|x| m.contracts.get(&x.1)).map(|c| {
        let o = c.outline().ok().filter(|_| !c.is_empty());
        let public = |u: &String| !redact || super::report::web_address(u, true).is_some();
        vec![
            c.id.clone(), text(&c.name), word(&c.kind), text(&c.version), text(&super::mentions::as_names(m, &c.description)), names(m, Kind::Object, &c.providers, redact), names(m, Kind::Object, &c.consumers, redact),
            c.servers.iter().map(|s| s.url.clone()).filter(public).collect::<Vec<_>>().join("; "), Some(c.url.clone()).filter(public).unwrap_or_default(),
            o.as_ref().map(|o| o.items().to_string()).unwrap_or_default(), o.as_ref().map(|o| o.types.len().to_string()).unwrap_or_default(), date(c.created), date(c.updated),
        ]
    });
    Some(table(&head, rows.collect()))
}

/// A row for each channel that an object of a scope has a part in.
pub fn channels_csv(m: &Model, scope: &Scope, redact: bool) -> Option<String> {
    let s = select(m, scope)?;
    let head = ["id", "name", "broker", "topic", "format", "description", "producers", "consumers", "object_id", "object", "created", "updated"];
    let text = |t: &str| said(t, redact);
    let of = super::report_written::told_of(m, scope, &s.objects, &s.diagrams);
    let rows = of.iter().filter(|x| x.0 == Kind::Channel).filter_map(|x| m.channels.get(&x.1)).map(|c| {
        vec![
            c.id.clone(), text(&c.name), word(&c.broker), if redact { exchange::redacted_source(&c.topic) } else { c.topic.clone() }, word(&c.format), text(&super::mentions::as_names(m, &c.description)),
            names(m, Kind::Object, &c.producers, redact), names(m, Kind::Object, &c.consumers, redact), c.object.clone().unwrap_or_default(), c.object.as_ref().map(|o| text(&m.path_of(o))).unwrap_or_default(),
            date(c.created), date(c.updated),
        ]
    });
    Some(table(&head, rows.collect()))
}

pub const DEPENDENCIES_FORMAT: &str = "excalipanel-dependencies";

/// For each object of a scope, what comes in, what goes out, what goes through it, and the same for what's in it.
pub fn dependencies_json(m: &Model, g: &Graph, scope: &Scope, redact: bool) -> Option<Value> {
    let text = |t: &str| said(t, redact);
    let Selection { objects, .. } = select(m, scope)?;
    let mut others: BTreeSet<Id> = BTreeSet::new();
    let mut all = vec![];
    for id in &objects {
        let o = &m.objects[id];
        if o.kind == super::ObjectKind::Group {
            continue;
        }
        let deps = dependencies(m, g, id);
        let list = |incoming: bool, lower: bool, others: &mut BTreeSet<Id>| -> Vec<Value> {
            let fits = deps.iter().filter(|d| d.lower == lower && if incoming { d.incoming } else { d.outgoing });
            let one = fits.map(|d| {
                others.extend([d.far.clone()].into_iter().chain(d.connection.via.clone()));
                let mut v = json!({ "connection": d.connection.id, "name": text(&d.connection.name), "object": d.far });
                if lower {
                    v["inside"] = json!(d.near);
                }
                if let Some(via) = &d.connection.via {
                    v["via"] = json!(via);
                }
                if let Some(r) = d.connection.relation {
                    v["relation"] = json!(r);
                }
                if d.connection.direction != Direction::Outgoing {
                    v["direction"] = json!(d.connection.direction);
                }
                v
            });
            one.collect()
        };
        let c = m.counts(g, id);
        all.push(json!({
            "id": id,
            "name": text(&o.name),
            "type": o.kind,
            "path": text(&m.path_of(id)),
            "incoming": list(true, false, &mut others),
            "outgoing": list(false, false, &mut others),
            "lowerIncoming": list(true, true, &mut others),
            "lowerOutgoing": list(false, true, &mut others),
            "through": g.through(id),
            "counts": { "direct": c.direct, "lower": c.lower },
        }));
    }
    let references: Vec<Value> = others.iter().filter(|o| !objects.contains(*o)).map(|o| json!({ "id": o, "name": text(&m.name_of(Kind::Object, o)) })).collect();
    Some(json!({
        "format": DEPENDENCIES_FORMAT,
        "version": 1,
        "scope": scope,
        "objects": all,
        "references": references,
    }))
}
