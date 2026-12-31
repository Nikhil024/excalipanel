//! Reads what's known of IcePanel's JSON and YAML: a landscape as its API has it, and files made for its import.
//!
//! This goes by its public documentation and was only tried with files made for the tests. **It isn't known to work with a
//! real export.** So whatever isn't understood is counted and told, and nothing is guessed. Its catalog of technologies isn't known either:
//! an id of that is only understood if it says what it is.

use super::technologies;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// How it's told that a file names technologies by an id alone.
pub const ONLY_IDS: &str = "technologies with only an id";

/// The rows of a list, or of a map with the ids as keys.
fn rows(v: Option<&Value>) -> Vec<Map<String, Value>> {
    let one = |v: &Value, id: Option<&String>| {
        let mut o = v.as_object()?.clone();
        if let Some(id) = id {
            o.entry("id").or_insert_with(|| json!(id));
        }
        Some(o)
    };
    match v {
        Some(Value::Array(l)) => l.iter().filter_map(|v| one(v, None)).collect(),
        Some(Value::Object(m)) => m.iter().filter_map(|(k, v)| one(v, Some(k))).collect(),
        _ => vec![],
    }
}

/// Its colours have names.
fn color(name: &str) -> String {
    let c = match name.to_lowercase().replace(['_', ' '], "-").as_str() {
        "blue" => "#a5d8ff",
        "dark-blue" => "#74c0fc",
        "green" => "#b2f2bb",
        "yellow" => "#ffec99",
        "orange" => "#ffd8a8",
        "red" => "#ffc9c9",
        "pink" => "#fcc2d7",
        "purple" => "#d0bfff",
        "beaver" | "brown" => "#eaddd7",
        "grey" | "gray" => "#e9ecef",
        c if c.starts_with('#') => return c.into(),
        _ => "",
    };
    c.into()
}

struct Reader {
    /// What's in the file but has no place here, and how often.
    left: BTreeMap<String, usize>,
}

impl Reader {
    /// Counts the fields of a row that aren't known, if there's something in them.
    fn rest(&mut self, what: &str, r: &Map<String, Value>, known: &[&str]) {
        // these are only of use in there
        let own = ["handleId", "landscapeId", "versionId", "createdAt", "createdBy", "createdById", "updatedAt", "updatedBy", "updatedById", "index", "commit", "labels", "childrenIds", "childIds", "parentIds"];
        let empty = |v: &Value| v.is_null() || v == &json!("") || v == &json!([]) || v == &json!({}) || v == &json!(false);
        for (k, _) in r.iter().filter(|(k, v)| !known.contains(&k.as_str()) && !own.contains(&k.as_str()) && !empty(v)) {
            *self.left.entry(format!("{what}.{k}")).or_default() += 1;
        }
    }

    fn links(&mut self, r: &Map<String, Value>) -> Value {
        let mut out = vec![];
        for l in rows(r.get("links")) {
            let url = ["url", "href", "externalUrl"].iter().find_map(|k| l.get(*k)?.as_str());
            match url.filter(|u| super::is_plain_link(u)) {
                Some(u) => {
                    let name = ["customName", "name", "title"].iter().find_map(|k| l.get(*k)?.as_str()).unwrap_or_default();
                    out.push(json!({ "name": name, "url": u }));
                }
                None => *self.left.entry("links without an address".into()).or_default() += 1,
            }
        }
        json!(out)
    }
}

/// Ids that a row has, as a list or as a map with them as keys.
fn ids(r: &Map<String, Value>, names: &[&str]) -> Vec<Value> {
    match names.iter().find_map(|n| r.get(*n)) {
        Some(Value::Array(l)) => l.iter().filter_map(|v| if v.is_string() { Some(v.clone()) } else { v.get("id").cloned() }).collect(),
        Some(Value::Object(m)) => m.keys().map(|k| json!(k)).collect(),
        _ => vec![],
    }
}

/// The technologies of a file: those that it describes itself, those that this app knows by what their id says, and those of which there's
/// only an id. Those have the id as their name, so that they can be told apart, renamed once, or replaced by another one everywhere.
#[derive(Default)]
struct Technologies {
    all: Vec<Value>,
    there: BTreeSet<String>,
    /// Those that only have an id.
    nameless: BTreeSet<String>,
}

/// A name without all that people write in different ways, so that `NodeJS` is `Node.js`. What tells C, C++ and C# apart stays.
fn bare(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| c.is_alphanumeric() || matches!(c, '+' | '#')).collect()
}

impl Technologies {
    fn add(&mut self, r: &mut Reader, t: &Map<String, Value>) {
        let Some(id) = t.get("id").and_then(Value::as_str) else { return };
        let of = |names: &[&str]| names.iter().find_map(|k| t.get(*k)?.as_str()).unwrap_or_default().to_string();
        let name = of(&["name", "displayName", "shortName"]);
        if name.is_empty() || !self.there.insert(id.into()) {
            return;
        }
        r.rest("technologies", t, &["id", "name", "displayName", "shortName", "description", "url", "websiteUrl", "docsUrl", "updatesUrl"]);
        let icon = technologies::CATALOG.iter().find(|k| bare(k.name) == bare(&name)).map_or("", |k| k.key);
        let mut n = json!({ "id": id, "name": name, "description": text(t, "description"), "url": of(&["url", "websiteUrl"]), "icon": icon });
        for (k, from) in [("docs", "docsUrl"), ("news", "updatesUrl")] {
            if let Some(u) = t.get(from).and_then(Value::as_str) {
                n[k] = json!(u);
            }
        }
        self.all.push(n);
    }

    /// Has one be there that's only named by its id. That's the one of a catalog that isn't public in what's known here.
    fn need(&mut self, id: &str) {
        if !self.there.insert(id.into()) {
            return;
        }
        match technologies::CATALOG.iter().find(|k| bare(k.key) == bare(id) || bare(k.name) == bare(id)) {
            Some(k) => self.all.push(json!({ "id": id, "name": k.name, "description": k.about, "url": k.url, "icon": k.key })),
            None => {
                self.nameless.insert(id.into());
                self.all.push(json!({ "id": id, "name": id }));
            }
        }
    }

    /// The technologies of an object or a connection. The one whose icon it has comes first, which is what gives it that icon here.
    fn of(&mut self, r: &mut Reader, row: &Map<String, Value>) -> Vec<Value> {
        for t in rows(row.get("technologies")) {
            self.add(r, &t);
        }
        let mut l: Vec<String> = ids(row, &["technologyIds", "technologies"]).iter().filter_map(|v| v.as_str().map(String::from)).collect();
        let icon = row.get("icon");
        if let Some(i) = icon.and_then(|i| i.get("technologyId").or(i.get("id")).unwrap_or(i).as_str()).filter(|i| !i.is_empty()) {
            l.retain(|t| t != i);
            l.insert(0, i.into());
        } else if icon.is_some_and(|i| !i.is_null() && *i != json!({})) {
            // a picture, or something that isn't known
            *r.left.entry("icons that aren't of a technology".into()).or_default() += 1;
        }
        l.iter().for_each(|t| self.need(t));
        l.into_iter().map(|t| json!(t)).collect()
    }
}

fn text(r: &Map<String, Value>, k: &str) -> Value {
    r.get(k).filter(|v| v.is_string()).cloned().unwrap_or(Value::Null)
}

/// Whether a file looks like one of IcePanel's.
pub fn is_icepanel(v: &Value) -> bool {
    let v = v.get("landscape").filter(|l| l.get("modelObjects").is_some()).unwrap_or(v);
    v.get("format").is_none() && (v.get("modelObjects").is_some() || v.get("modelConnections").is_some())
}

/// Makes a file in our own format of it, to be read like any other. Also tells what isn't taken over, and how much of it.
pub fn from_icepanel(v: &Value) -> (Value, Vec<(String, usize)>) {
    let v = v.get("landscape").filter(|l| l.get("modelObjects").is_some()).unwrap_or(v);
    let mut r = Reader { left: BTreeMap::new() };
    let mut domains: Vec<Value> = vec![];
    for d in rows(v.get("domains")) {
        r.rest("domains", &d, &["id", "name", "description"]);
        domains.push(json!({ "id": d.get("id"), "name": d.get("name"), "description": text(&d, "description") }));
    }
    let objects = rows(v.get("modelObjects"));
    // each domain has a hidden object that all others are in
    let roots: BTreeMap<String, Option<String>> = objects
        .iter()
        .filter(|o| o.get("type").and_then(Value::as_str) == Some("root"))
        .filter_map(|o| Some((o.get("id")?.as_str()?.to_string(), o.get("domainId").and_then(Value::as_str).map(String::from))))
        .collect();
    if domains.is_empty() {
        let names: BTreeSet<String> = objects.iter().filter_map(|o| o.get("domainId")?.as_str().map(String::from)).collect();
        domains.extend(names.into_iter().map(|d| json!({ "id": d, "name": d })));
    }
    let mut groups: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    for t in rows(v.get("tags")) {
        r.rest("tags", &t, &["id", "name", "color", "groupId"]);
        let c = t.get("color").and_then(Value::as_str).map(color).unwrap_or_default();
        let g = t.get("groupId").and_then(Value::as_str).unwrap_or("tags").to_string();
        groups.entry(g).or_default().push(json!({ "id": t.get("id"), "name": t.get("name"), "color": c }));
    }
    let mut tag_groups: Vec<Value> = vec![];
    for g in rows(v.get("tagGroups")) {
        r.rest("tagGroups", &g, &["id", "name", "icon", "tags"]);
        let id = g.get("id").and_then(Value::as_str).unwrap_or_default();
        // they may be in their group as well
        for t in rows(g.get("tags")).into_iter().filter(|t| t.get("name").is_some()) {
            r.rest("tags", &t, &["id", "name", "color", "groupId"]);
            let c = t.get("color").and_then(Value::as_str).map(color).unwrap_or_default();
            let all = groups.entry(id.into()).or_default();
            if !all.iter().any(|x| Some(&x["id"]) == t.get("id")) {
                all.push(json!({ "id": t.get("id"), "name": t.get("name"), "color": c }));
            }
        }
        tag_groups.push(json!({ "id": id, "name": g.get("name"), "tags": groups.remove(id).unwrap_or_default() }));
    }
    tag_groups.extend(groups.into_iter().map(|(id, tags)| json!({ "name": if id == "tags" { "Tags" } else { &id }, "id": id, "tags": tags })));
    let mut tech = Technologies::default();
    for t in ["technologies", "catalogTechnologies"].iter().flat_map(|k| rows(v.get(*k))) {
        tech.add(&mut r, &t);
    }
    let mut teams: Vec<Value> = vec![];
    for t in rows(v.get("teams")) {
        r.rest("teams", &t, &["id", "name", "color", "description"]);
        let c = t.get("color").and_then(Value::as_str).map(color).unwrap_or_default();
        teams.push(json!({ "id": t.get("id"), "name": t.get("name"), "color": c }));
    }
    let known_teams: BTreeSet<String> = teams.iter().filter_map(|t| t["id"].as_str().map(String::from)).collect();
    let only = |l: Vec<Value>, known: &BTreeSet<String>, what: &str, left: &mut BTreeMap<String, usize>| -> Vec<Value> {
        let (fine, not): (Vec<Value>, Vec<Value>) = l.into_iter().partition(|v| v.as_str().is_some_and(|s| known.contains(s)));
        if !not.is_empty() {
            *left.entry(format!("{what} that aren't in the file")).or_default() += not.len();
        }
        fine
    };
    let mut out_objects: Vec<Value> = vec![];
    for o in &objects {
        let kind = o.get("type").and_then(Value::as_str).unwrap_or("system");
        if kind == "root" {
            continue;
        }
        r.rest(
            "modelObjects",
            o,
            &["id", "name", "type", "parentId", "domainId", "external", "status", "caption", "description", "tagIds", "technologyIds", "technologies", "icon", "teamIds", "groupIds", "links"],
        );
        let parent = o.get("parentId").and_then(Value::as_str);
        let root = parent.and_then(|p| roots.get(p));
        let domain = text(o, "domainId").as_str().map(String::from).or_else(|| root.cloned().flatten());
        let mut n = json!({
            "id": o.get("id"), "name": o.get("name"), "type": kind, "external": o.get("external").and_then(Value::as_bool).unwrap_or(false),
            "caption": text(o, "caption"), "description": text(o, "description"),
            "tags": ids(o, &["tagIds"]),
            "technologies": tech.of(&mut r, o),
            "teams": only(ids(o, &["teamIds"]), &known_teams, "teams", &mut r.left),
            "links": r.links(o),
        });
        if let Some(s) = o.get("status").and_then(Value::as_str) {
            n["status"] = json!(s);
        }
        // a group in a group is said the same way as an object in one
        let within = ids(o, &["groupIds"]);
        if kind == "group" {
            n["groupParent"] = within.first().cloned().unwrap_or(Value::Null);
        } else {
            n["groups"] = json!(within);
        }
        if let Some(d) = domain {
            n["domain"] = json!(d);
        }
        if let Some(p) = parent.filter(|_| root.is_none()) {
            n["parent"] = json!(p);
        }
        out_objects.push(n);
    }
    let mut connections: Vec<Value> = vec![];
    for c in rows(v.get("modelConnections")) {
        r.rest(
            "modelConnections",
            &c,
            &["id", "name", "originId", "targetId", "viaId", "direction", "status", "description", "tagIds", "technologyIds", "technologies", "icon", "links"],
        );
        let direction = match c.get("direction").and_then(Value::as_str) {
            Some("bidirectional") => "both",
            Some("outgoing") => "outgoing",
            None if c.contains_key("direction") => "none",
            _ => "outgoing",
        };
        let mut n = json!({
            "id": c.get("id"), "name": text(&c, "name"), "from": c.get("originId"), "to": c.get("targetId"), "via": text(&c, "viaId"),
            "direction": direction, "description": text(&c, "description"), "tags": ids(&c, &["tagIds"]),
            "technologies": tech.of(&mut r, &c),
            "links": r.links(&c),
        });
        if let Some(s) = c.get("status").and_then(Value::as_str) {
            n["status"] = json!(s);
        }
        connections.push(n);
    }
    for k in v.as_object().into_iter().flat_map(|o| o.keys()) {
        let known = ["domains", "modelObjects", "modelConnections", "tags", "tagGroups", "technologies", "catalogTechnologies", "teams", "name", "id", "namespace", "$schema"];
        let n = rows(v.get(k)).len();
        if !known.contains(&k.as_str()) && n > 0 {
            r.left.insert(k.clone(), n);
        }
    }
    if !tech.nameless.is_empty() {
        r.left.insert(ONLY_IDS.into(), tech.nameless.len());
    }
    let out = json!({
        "format": super::FORMAT, "version": super::FORMAT_VERSION, "name": v.get("name").and_then(Value::as_str).unwrap_or_default(),
        "domains": domains, "tagGroups": tag_groups, "technologies": tech.all, "teams": teams, "objects": out_objects, "connections": connections,
    });
    (out, r.left.into_iter().collect())
}
