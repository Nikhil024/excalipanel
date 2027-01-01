//! Contracts, channels and documents as they're told to other programs: what's in them, what differs, and where records are named.

use super::contracts::{self, Field, Outline, Part, Trouble, compare::{Comparison, Difference, Weight, compare}};
use super::history::How;
use super::tools::{MOST_ROWS, all_named, brief, named};
use super::{Channel, Contract, Document, Id, Kind, Model, mentions};
use serde_json::{Value, json};

/// A longer text isn't sent along where it's only one of many things.
const LONG: usize = 40_000;

fn field(f: &Field, deep: usize) -> Value {
    brief(json!({
        "name": f.name, "type": f.kind, "needed": if f.needed { json!(true) } else { Value::Null }, "deprecated": if f.old { json!(true) } else { Value::Null },
        "description": f.about, "values": f.values, "limits": f.limits, "default": f.usual, "number": f.number,
        "fields": if deep == 0 { vec![] } else { f.inside.iter().map(|f| field(f, deep - 1)).collect::<Vec<_>>() },
    }))
}

fn part(p: &Part) -> Value {
    brief(json!({ "name": p.name, "direction": if p.way == contracts::Way::In { "in" } else { "out" }, "description": p.about, "fields": p.fields.iter().map(|f| field(f, 3)).collect::<Vec<_>>() }))
}

/// All that's in a contract. With `whole` it's every field, and else only what there is.
pub fn outline(o: &Outline, whole: bool) -> Value {
    let groups: Vec<Value> = o.groups.iter().map(|g| {
        let items = g.items.iter().take(if whole { usize::MAX } else { MOST_ROWS }).map(|i| brief(json!({
            "verb": i.verb, "name": i.name, "summary": i.summary, "deprecated": if i.old { json!(true) } else { Value::Null },
            "description": if whole { i.about.as_str() } else { "" }, "parts": if whole { i.parts.iter().map(part).collect() } else { vec![] },
        })));
        brief(json!({ "name": g.name, "description": g.about, "operations": items.collect::<Vec<_>>() }))
    }).collect();
    let types: Vec<Value> = o.types.iter().take(if whole { usize::MAX } else { MOST_ROWS }).map(|(name, t)| if whole {
        brief(json!({
            "name": name, "sort": t.sort, "description": t.about, "deprecated": if t.old { json!(true) } else { Value::Null }, "is": t.kind, "of": t.of,
            "fields": t.fields.iter().map(|f| field(f, 3)).collect::<Vec<_>>(),
            "values": t.values.iter().map(|v| brief(json!({ "name": v.name, "description": v.about, "number": v.number }))).collect::<Vec<_>>(),
        }))
    } else {
        json!(name)
    }).collect();
    brief(json!({
        "title": o.title, "version": o.version, "language": o.language, "description": o.about, "servers": o.servers.iter().map(|(u, d)| brief(json!({ "url": u, "description": d }))).collect::<Vec<_>>(),
        "groups": groups, "types": types, "notes": o.notes,
    }))
}

pub(super) fn contract_row(m: &Model, c: &Contract) -> Value {
    brief(json!({ "id": c.id, "name": c.name, "type": c.kind, "version": c.version, "offered_by": all_named(m, Kind::Object, &c.providers), "used_by": all_named(m, Kind::Object, &c.consumers) }))
}

pub(super) fn channel_row(m: &Model, c: &Channel) -> Value {
    brief(json!({ "id": c.id, "name": c.name, "broker": c.broker, "topic": c.topic, "producers": all_named(m, Kind::Object, &c.producers), "consumers": all_named(m, Kind::Object, &c.consumers) }))
}

pub(super) fn document_row(m: &Model, d: &Document) -> Value {
    brief(json!({ "id": d.id, "name": d.title, "tags": all_named(m, Kind::Tag, &d.tags), "objects": all_named(m, Kind::Object, &d.objects), "attachments": d.attachments.len() }))
}

/// Which contracts, channels and documents an object, a diagram or a decision is in, and which texts name it.
pub(super) fn at(m: &Model, id: &str) -> Vec<(&'static str, Value)> {
    let has = |l: &[Id]| l.iter().any(|i| i == id);
    let contracts = |of: fn(&Contract) -> &[Id]| m.contracts.values().filter(|c| has(of(c))).map(|c| named(m, Kind::Contract, &c.id)).collect::<Value>();
    let channels = |of: fn(&Channel) -> &[Id]| m.channels.values().filter(|c| has(of(c))).map(|c| named(m, Kind::Channel, &c.id)).collect::<Value>();
    let documents = m.documents.values().filter(|d| has(&d.objects) || has(&d.diagrams) || has(&d.decisions)).map(|d| named(m, Kind::Document, &d.id)).collect::<Value>();
    let texts = mentions::texts(m).filter(|(_, of, t)| *of != id && t.contains(id) && mentions::of(t).iter().any(|x| x.1 == id));
    let mut seen: Vec<&Id> = vec![];
    let mut named_in = vec![];
    for (k, of, _) in texts {
        if !seen.contains(&of) {
            seen.push(of);
            named_in.push(json!({ "kind": super::tools::word_of(k), "id": of, "name": m.name_of(k, of) }));
        }
    }
    vec![
        ("offers", contracts(|c| &c.providers)), ("uses_contracts", contracts(|c| &c.consumers)), ("puts_into", channels(|c| &c.producers)), ("takes_from", channels(|c| &c.consumers)),
        ("documents", documents), ("mentioned_in", json!(named_in)),
    ]
}

fn text_of(s: &str) -> (Value, Value) {
    if s.len() <= LONG { (json!(s), Value::Null) } else { (Value::Null, json!(format!("It has {} kB, so it isn't in here", s.len().div_ceil(1024)))) }
}

pub(super) fn contract(m: &Model, c: &Contract) -> Value {
    let (text, left) = text_of(&c.text);
    let mut v = contract_row(m, c);
    let (contents, trouble) = match c.outline() {
        Ok(o) => (outline(&o, false), Value::Null),
        Err(_) if c.is_empty() => (Value::Null, Value::Null),
        Err(e) => (Value::Null, json!(e.to_string())),
    };
    let more = json!({
        "description": mentions::as_names(m, &c.description), "url": c.url, "servers": c.servers.iter().map(|s| brief(json!({ "url": s.url, "description": s.description }))).collect::<Vec<_>>(),
        "contents": contents, "cant_be_read": trouble, "text": text, "text_left_out": left, "mentioned_in": at(m, &c.id).pop().map(|x| x.1),
    });
    v.as_object_mut().zip(more.as_object()).into_iter().for_each(|(v, more)| v.extend(more.clone()));
    v
}

pub(super) fn channel(m: &Model, c: &Channel) -> Value {
    let (schema, left) = text_of(&c.schema);
    let mut v = channel_row(m, c);
    let more = json!({
        "description": mentions::as_names(m, &c.description), "format": c.format, "schema": schema, "schema_left_out": left, "object": c.object.as_ref().map(|o| named(m, Kind::Object, o)),
        "mentioned_in": at(m, &c.id).pop().map(|x| x.1),
    });
    v.as_object_mut().zip(more.as_object()).into_iter().for_each(|(v, more)| v.extend(more.clone()));
    v
}

pub(super) fn document(m: &Model, d: &Document) -> Value {
    let (text, left) = text_of(&d.text);
    json!({
        "id": d.id, "title": d.title, "text": text, "text_left_out": left, "tags": all_named(m, Kind::Tag, &d.tags), "objects": all_named(m, Kind::Object, &d.objects),
        "diagrams": all_named(m, Kind::Diagram, &d.diagrams), "decisions": all_named(m, Kind::Decision, &d.decisions),
        "attachments": d.attachments.iter().map(|(id, a)| json!({ "id": id, "name": a.name, "size": a.size })).collect::<Vec<_>>(), "mentioned_in": at(m, &d.id).pop().map(|x| x.1),
    })
}

/// Two texts of a contract side by side.
pub fn compared(before: &Contract, after: &Contract) -> Result<Comparison, Trouble> {
    let one = |c: &Contract, which: &str| c.outline().map_err(|e| Trouble { why: format!("The {which} text can't be read: {}", e.why), ..e });
    Ok(compare(after.kind, &one(before, "earlier")?, &one(after, "later")?))
}

/// A comparison for programs.
pub fn comparison(c: &Comparison) -> Value {
    let one = |d: &Difference| {
        let how = match d.how {
            How::Added => "added",
            How::Changed => "changed",
            How::Removed => "removed",
        };
        json!({ "weight": d.weight.id(), "how": how, "at": d.at, "what": d.what.plain() })
    };
    json!({ "breaks": c.count(Weight::Breaks) > 0, "count": { "breaks": c.count(Weight::Breaks), "look": c.count(Weight::Look), "fine": c.count(Weight::Fine), "texts": c.texts }, "cut": c.cut, "differences": c.all.iter().map(one).collect::<Vec<_>>() })
}
