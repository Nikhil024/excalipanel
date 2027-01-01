//! AsyncAPI 2 and 3. What an app does is told as it is for the app that the text is about: it sends or receives. In the second version
//! that's the other way round in the text, as `publish` there is what others may do.

use super::node::Node;
use super::schema::{Schemas, avro, short};
use super::{Field, Group, Item, Outline, Part, Trouble, Way, brief};

pub(super) fn read(n: &Node) -> Result<Outline, Trouble> {
    let v = n.get("asyncapi").text();
    let third = match v.split('.').next() {
        Some("2") => false,
        Some("3") => true,
        Some("") | None => return Err(Trouble::new(None, "It doesn't say `asyncapi: 2` or `asyncapi: 3`, so it isn't AsyncAPI")),
        _ => return Err(Trouble::new(None, &format!("Version {} of AsyncAPI isn't known here", v.chars().take(20).collect::<String>()))),
    };
    let info = n.get("info");
    let mut s = Schemas::new(n, true);
    let mut o = Outline {
        title: info.get("title").text().into(),
        version: info.get("version").text().into(),
        language: format!("AsyncAPI {v}"),
        about: brief(info.get("description").text()),
        ..Default::default()
    };
    for (name, x) in n.get("servers").map().take(100) {
        let x = s.follow(x);
        let url = if third { format!("{}{}", x.get("host").text(), x.get("pathname").text()) } else { x.get("url").text().into() };
        let protocol = x.get("protocol").text();
        let about = [name, protocol, x.get("description").text()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
        o.servers.push((url, brief(&about)));
    }
    let mut foreign = false;
    if third {
        third_version(&mut s, n, &mut o, &mut foreign);
    } else {
        for (name, x) in n.get("channels").map() {
            let x = s.follow(x);
            let mut g = Group { name: name.into(), about: s.budget.say(x.get("description").text()), items: vec![] };
            for (key, verb, way) in [("subscribe", "sends", Way::Out), ("publish", "receives", Way::In)] {
                let op = x.get(key);
                if !op.is_map() || !s.budget.item() {
                    continue;
                }
                let m = op.get("message");
                let all: Vec<&Node> = if m.get("oneOf").list().is_empty() { vec![m] } else { m.get("oneOf").list().iter().take(200).collect() };
                let mut parts = parameters(&mut s, x);
                parts.extend(all.into_iter().filter(|m| m.is_map()).map(|m| message(&mut s, m, "", way, &mut foreign)));
                g.items.push(item(&mut s, op, verb, name, parts));
            }
            o.groups.push(g);
        }
    }
    let list = n.get("components").get("schemas");
    o.types = s.types(list);
    if foreign {
        o.notes.push("Messages in another language than JSON Schema and Avro are only named.".into());
    }
    if o.groups.is_empty() {
        o.notes.push("There are no channels in it.".into());
    }
    s.finish(&mut o);
    Ok(o)
}

fn item(s: &mut Schemas, op: &Node, verb: &str, name: &str, parts: Vec<Part>) -> Item {
    let title = [op.get("summary"), op.get("title"), op.get("operationId")].into_iter().map(Node::text).find(|t| !t.is_empty()).unwrap_or_default();
    Item { verb: verb.into(), name: name.into(), summary: s.budget.say(title), about: s.budget.say(op.get("description").text()), old: op.get("deprecated").is_true(), parts }
}

fn parameters<'a>(s: &mut Schemas<'a>, x: &'a Node) -> Vec<Part> {
    let mut fields = vec![];
    for (name, p) in x.get("parameters").map().take(200) {
        let p = s.follow(p);
        let schema = if p.has("schema") { p.get("schema") } else { p };
        let mut f = s.field(name, schema, true, 0);
        if f.kind == "anything" {
            f.kind = "string".into();
        }
        fields.push(f);
    }
    if fields.is_empty() { vec![] } else { vec![Part { name: "In the address".into(), way: Way::In, about: String::new(), fields, forms: vec![], optional: false }] }
}

/// What the last part of a pointer says something is called.
fn last(n: &Node) -> String {
    n.get("$ref").text().rsplit('/').next().map(super::node::unescaped).unwrap_or_default()
}

fn message<'a>(s: &mut Schemas<'a>, m: &'a Node, key: &str, way: Way, foreign: &mut bool) -> Part {
    let known = last(m);
    let m = s.follow(m);
    let name = [m.get("name").text(), key, known.as_str(), m.get("title").text(), "Message"].into_iter().find(|t| !t.is_empty()).unwrap_or_default().to_string();
    let name = short(name);
    let about = if m.get("summary").text().is_empty() { m.get("description").text() } else { m.get("summary").text() };
    let mut fields = vec![];
    // a schema can stand next to the language it's in
    let (payload, format) = match m.get("payload") {
        p if p.has("schemaFormat") => (p.get("schema"), p.get("schemaFormat").text()),
        p => (p, m.get("schemaFormat").text()),
    };
    if format.contains("avro") {
        match avro(payload, &mut s.budget) {
            Ok(a) => {
                let of = a.groups.first().and_then(|g| g.items.first()).and_then(|i| i.parts.first()).and_then(|p| p.fields.first()).and_then(|f| f.of.first()).cloned();
                fields = of.and_then(|t| a.types.get(&t).cloned()).map(|t| t.fields).unwrap_or_default();
                // its types are only in there
                fields.iter_mut().for_each(|f| f.of.clear());
            }
            Err(_) => *foreign = true,
        }
    } else if format.is_empty() || format.contains("schema+json") || format.contains("schema+yaml") || format.contains("aai.asyncapi") || format.contains("oai.openapi") {
        fields = s.whole("payload", payload, true);
    } else {
        *foreign = true;
        fields.push(Field { name: "payload".into(), kind: short(format.into()), needed: true, ..Default::default() });
    }
    for f in s.whole("headers", m.get("headers"), true) {
        fields.push(Field { name: format!("{} (header)", f.name), ..f });
    }
    Part { name, way, about: s.budget.say(about), fields, forms: vec![], optional: false }
}

fn third_version<'a>(s: &mut Schemas<'a>, n: &'a Node, o: &mut Outline, foreign: &mut bool) {
    let channels = n.get("channels");
    let mut groups: Vec<(&str, Group)> = channels.map().map(|(key, x)| {
        let x = s.follow(x);
        let address = x.get("address").text();
        let about = if x.get("description").text().is_empty() { x.get("summary").text() } else { x.get("description").text() };
        (key, Group { name: if address.is_empty() { key.into() } else { short(address.into()) }, about: s.budget.say(about), items: vec![] })
    }).collect();
    let mut used: Vec<&str> = vec![];
    for (name, op) in n.get("operations").map() {
        if !s.budget.item() {
            break;
        }
        let op = s.follow(op);
        let to = last(op.get("channel"));
        let Some((key, g)) = groups.iter_mut().find(|g| g.0 == to) else { continue };
        used.push(key);
        let (verb, way) = if op.get("action").text() == "receive" { ("receives", Way::In) } else { ("sends", Way::Out) };
        let x = s.follow(channels.get(key));
        let own = op.get("messages").list();
        let mut parts = parameters(s, x);
        for (key, m) in x.get("messages").map().take(200) {
            // all of the channel's if it doesn't say which
            if own.is_empty() || own.iter().any(|r| last(r) == key) {
                parts.push(message(s, m, key, way, foreign));
            }
        }
        let mut i = item(s, op, verb, &g.name, parts);
        if i.summary.is_empty() {
            i.summary = name.into();
        }
        g.items.push(i);
    }
    // a channel that nothing is said to be done with still has messages
    for (key, g) in groups.iter_mut().filter(|g| !used.contains(&g.0)) {
        let x = s.follow(channels.get(key));
        if x.get("messages").is_map() && s.budget.item() {
            let mut parts = parameters(s, x);
            parts.extend(x.get("messages").map().take(200).map(|(k, m)| message(s, m, k, Way::Out, foreign)));
            g.items.push(Item { verb: "has".into(), name: g.name.clone(), summary: s.budget.say(x.get("title").text()), parts, ..Default::default() });
        }
    }
    o.groups = groups.into_iter().map(|g| g.1).collect();
}
