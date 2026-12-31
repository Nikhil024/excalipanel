//! OpenAPI 3, and Swagger 2 as far as it says the same.

use super::node::Node;
use super::schema::Schemas;
use super::{Field, Group, Item, Outline, Part, Trouble, Way, brief};
use std::collections::{BTreeMap, HashSet};

const VERBS: [&str; 8] = ["get", "post", "put", "patch", "delete", "head", "options", "trace"];

pub(super) fn read(n: &Node) -> Result<Outline, Trouble> {
    let (new, old) = (n.get("openapi").text(), n.get("swagger").text());
    let first = if new.is_empty() { old } else { new };
    match first.split('.').next() {
        Some("3") if !new.is_empty() => {}
        Some("2") if new.is_empty() => {}
        Some("") | None => return Err(Trouble::new(None, "It doesn't say `openapi: 3` or `swagger: 2.0`, so it isn't OpenAPI")),
        _ => return Err(Trouble::new(None, &format!("Version {} of OpenAPI isn't known here", first.chars().take(20).collect::<String>()))),
    }
    let swagger = new.is_empty();
    let info = n.get("info");
    let mut s = Schemas::new(n, true);
    let mut o = Outline {
        title: info.get("title").text().into(),
        version: info.get("version").text().into(),
        language: format!("{} {first}", if swagger { "Swagger" } else { "OpenAPI" }),
        about: brief(info.get("description").text()),
        servers: servers(n, swagger),
        ..Default::default()
    };
    // in the order that the tags are explained in, and then as they come
    let mut groups: Vec<Group> = n.get("tags").list().iter().map(|t| Group { name: t.get("name").text().into(), about: brief(t.get("description").text()), items: vec![] }).collect();
    let mut at: BTreeMap<String, usize> = groups.iter().enumerate().map(|(i, g)| (g.name.clone(), i)).collect();
    for (list, hooks) in [(n.get("paths"), false), (n.get("webhooks"), true)] {
        for (path, x) in list.map() {
            let x = s.follow(x);
            for verb in VERBS {
                let op = x.get(verb);
                if !op.is_map() {
                    continue;
                }
                if !s.budget.item() {
                    break;
                }
                let item = operation(&mut s, n, path, verb, x, op, swagger, hooks);
                let tag = op.get("tags").list().first().map(|t| t.text().to_string()).unwrap_or_else(|| if hooks { "Webhooks".into() } else { String::new() });
                let i = *at.entry(tag.clone()).or_insert_with(|| {
                    groups.push(Group { name: tag, ..Default::default() });
                    groups.len() - 1
                });
                groups[i].items.push(item);
            }
        }
    }
    groups.retain(|g| !g.items.is_empty());
    o.groups = groups;
    o.types = s.types(if swagger { n.get("definitions") } else { n.get("components").get("schemas") });
    if o.items() == 0 && o.types.is_empty() {
        o.notes.push("There are no operations and no types in it.".into());
    }
    s.finish(&mut o);
    Ok(o)
}

fn servers(n: &Node, swagger: bool) -> Vec<(String, String)> {
    if swagger {
        let host = n.get("host").text();
        if host.is_empty() {
            return vec![];
        }
        let schemes: Vec<&str> = n.get("schemes").list().iter().map(Node::text).collect();
        let schemes = if schemes.is_empty() { vec!["https"] } else { schemes };
        return schemes.into_iter().take(5).map(|s| (format!("{s}://{host}{}", n.get("basePath").text()), String::new())).collect();
    }
    n.get("servers").list().iter().take(100).map(|x| (x.get("url").text().to_string(), brief(x.get("description").text()))).collect()
}

#[allow(clippy::too_many_arguments)]
fn operation<'a>(s: &mut Schemas<'a>, root: &'a Node, path: &str, verb: &str, x: &'a Node, op: &'a Node, swagger: bool, hook: bool) -> Item {
    // whoever offers the interface is who calls a webhook
    let (to, from) = if hook { (Way::Out, Way::In) } else { (Way::In, Way::Out) };
    let mut parts: Vec<Part> = vec![];
    // those of the operation come before those of the path
    let mut seen: HashSet<(String, String)> = HashSet::new();
    let mut found: Vec<(String, Field)> = vec![];
    let mut bodies: Vec<Field> = vec![];
    for p in op.get("parameters").list().iter().chain(x.get("parameters").list()) {
        if !s.budget.step() {
            break;
        }
        let p = s.follow(p);
        let (name, place) = (p.get("name").text().to_string(), p.get("in").text().to_string());
        if name.is_empty() && place != "body" || seen.contains(&(name.clone(), place.clone())) || !s.budget.field() {
            continue;
        }
        seen.insert((name.clone(), place.clone()));
        let needed = p.get("required").is_true() || place == "path";
        if place == "body" {
            bodies.extend(s.whole("body", p.get("schema"), needed));
            continue;
        }
        let schema = match (p.has("schema"), p.get("content").map().next()) {
            (true, _) => p.get("schema"),
            (_, Some((_, c))) => c.get("schema"),
            // it's in the parameter itself in the second version
            _ => p,
        };
        let mut f = s.field(&name, schema, needed, 0);
        let about = s.budget.say(p.get("description").text());
        if !about.is_empty() {
            f.about = about;
        }
        f.old |= p.get("deprecated").is_true();
        found.push((if swagger && place == "formData" { "Form".into() } else { place }, f));
    }
    for (place, name) in [("path", "Path"), ("query", "Query"), ("header", "Headers"), ("cookie", "Cookies"), ("Form", "Form")] {
        let (own, rest): (Vec<_>, Vec<_>) = found.into_iter().partition(|f| f.0 == place);
        found = rest;
        if !own.is_empty() {
            parts.push(Part { name: name.into(), way: to, about: String::new(), fields: own.into_iter().map(|f| f.1).collect(), forms: vec![], optional: false });
        }
    }
    if swagger && !bodies.is_empty() {
        parts.push(Part { name: "Body".into(), way: to, about: kinds(op.get("consumes"), root.get("consumes")), fields: bodies, forms: vec![], optional: false });
    }
    let body = s.follow(op.get("requestBody"));
    if body.is_map() {
        let needed = body.get("required").is_true();
        parts.push(content(s, "Body".into(), to, body, needed));
    }
    for (code, r) in op.get("responses").map() {
        if !s.budget.step() {
            break;
        }
        let r = s.follow(r);
        let mut part = if swagger {
            Part { name: code.into(), way: from, about: s.budget.say(r.get("description").text()), fields: s.whole("body", r.get("schema"), true), forms: vec![], optional: false }
        } else {
            content(s, code.into(), from, r, true)
        };
        for (name, h) in r.get("headers").map() {
            if !s.budget.field() {
                break;
            }
            let h = s.follow(h);
            let schema = if h.has("schema") { h.get("schema") } else { h };
            let mut f = s.field(name, schema, h.get("required").is_true(), 0);
            f.name = format!("{name} (header)");
            f.about = s.budget.say(h.get("description").text());
            part.fields.push(f);
        }
        parts.push(part);
    }
    Item {
        verb: if hook { format!("calls back, {}", verb.to_uppercase()) } else { verb.to_uppercase() },
        name: path.into(),
        summary: s.budget.say(if op.get("summary").text().is_empty() { op.get("operationId").text() } else { op.get("summary").text() }),
        about: s.budget.say(op.get("description").text()),
        old: op.get("deprecated").is_true(),
        parts,
    }
}

/// Whether it's one thing as a whole, and not what's in it.
fn is_body(l: &[Field]) -> bool {
    matches!(l, [f] if f.name == "body")
}

fn kinds(own: &Node, all: &Node) -> String {
    let l = if own.list().is_empty() { all.list() } else { own.list() };
    l.iter().take(10).map(Node::text).collect::<Vec<_>>().join(", ")
}

/// What's sent, in each of the ways it can be written. Most often all of them have the same in them, and then it's said once.
fn content<'a>(s: &mut Schemas<'a>, name: String, way: Way, n: &'a Node, needed: bool) -> Part {
    let mut ways: Vec<(String, Vec<Field>)> = vec![];
    let mut forms = vec![];
    for (mime, x) in n.get("content").map().take(20) {
        let mime: String = mime.chars().take(100).collect();
        let fields = s.whole("body", x.get("schema"), needed);
        match ways.iter_mut().find(|w| w.1 == fields) {
            Some(w) => w.0 += &format!(", {mime}"),
            None => ways.push((mime.clone(), fields)),
        }
        forms.push(mime);
    }
    let mut about = s.budget.say(n.get("description").text());
    let several = ways.len() > 1;
    let mut fields = vec![];
    for (mime, own) in ways {
        if several {
            if is_body(&own) {
                fields.extend(own.into_iter().map(|f| Field { name: format!("body as {mime}"), ..f }));
            } else {
                fields.push(Field { name: format!("body as {mime}"), kind: "object".into(), needed, inside: own, ..Default::default() });
            }
        } else {
            if mime != "application/json" {
                about = if about.is_empty() { format!("As {mime}") } else { format!("{about} ({mime})") };
            }
            fields = own;
        }
    }
    let optional = !needed && !several && !fields.is_empty() && !is_body(&fields);
    Part { name, way, about, fields, forms, optional }
}
