//! Contracts, channels and documents in the files that other programs read and write. They're there since version 3.

use super::exchange::{redacted, redacted_source};
use super::report::web_address;
use super::{Address, Broker, ContractKind, Id, Kind, MOST_IN_DOCUMENT, MOST_WRITTEN, MessageFormat, Model, Record, Scope, links, markdown, mentions};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

fn unset<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct XContract {
    pub id: Id,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: ContractKind,
    #[serde(default, skip_serializing_if = "unset")]
    pub version: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
    /// The contract itself.
    #[serde(default, skip_serializing_if = "unset")]
    pub text: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub url: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub servers: Vec<XServer>,
    /// The objects that offer it.
    #[serde(default, skip_serializing_if = "unset")]
    pub providers: Vec<Id>,
    /// The objects that use it.
    #[serde(default, skip_serializing_if = "unset")]
    pub consumers: Vec<Id>,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct XServer {
    pub url: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct XChannel {
    pub id: Id,
    pub name: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub broker: Broker,
    #[serde(default, skip_serializing_if = "unset")]
    pub topic: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub format: MessageFormat,
    #[serde(default, skip_serializing_if = "unset")]
    pub schema: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
    /// What stands for it on diagrams.
    #[serde(default, skip_serializing_if = "unset")]
    pub object: Option<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub producers: Vec<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub consumers: Vec<Id>,
}

/// Without what's attached to it.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct XDocument {
    pub id: Id,
    pub title: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub text: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub tags: Vec<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub objects: Vec<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub diagrams: Vec<Id>,
}

/// Those that are about a part of a model, ready to be written.
#[derive(Default)]
pub(super) struct Written {
    pub contracts: Vec<XContract>,
    pub channels: Vec<XChannel>,
    pub documents: Vec<XDocument>,
    /// How many files are attached to these.
    pub files: usize,
    /// How many addresses and links to decisions were left out.
    pub private: usize,
    pub decisions: usize,
    pub unknown: usize,
}

/// What others get of a text.
fn shared_text(s: &str) -> String {
    redacted(&markdown::without_local_links(s))
}

fn shared_servers(l: &[Address]) -> Vec<XServer> {
    l.iter().filter(|s| web_address(&s.url, true).is_some()).map(|s| XServer { url: s.url.clone(), description: shared_text(&s.description) }).collect()
}

/// Has fields that were read be what's there already, if they're only that without what others don't get. So an export that comes back takes
/// nothing away.
pub(super) fn as_it_was(x: &Record, f: &mut Value) {
    let mut keep = |field: &str, shared: Value, was: Value| {
        if f[field] == shared {
            f[field] = was;
        }
    };
    match x {
        Record::Contract(c) => {
            keep("description", json!(shared_text(&c.description)), json!(c.description));
            keep("servers", json!(shared_servers(&c.servers).into_iter().map(|s| Address { url: s.url, description: s.description, extra: Default::default() }).collect::<Vec<_>>()), json!(c.servers));
        }
        Record::Channel(c) => keep("description", json!(shared_text(&c.description)), json!(c.description)),
        Record::Document(d) => keep("text", json!(shared_text(&d.text)), json!(d.text)),
        _ => {}
    }
}

pub(super) fn written(m: &Model, scope: &Scope, objects: &BTreeSet<Id>, diagrams: &BTreeSet<Id>, redact: bool) -> Written {
    let mut out = Written::default();
    let text = |s: &str| if redact { shared_text(s) } else { s.to_string() };
    let source = |s: &str| if redact { redacted_source(s) } else { s.to_string() };
    let public = |u: &str| !redact || web_address(u, true).is_some();
    for (kind, id) in super::report_written::told_of(m, scope, objects, diagrams) {
        match m.get(kind, &id) {
            Some(Record::Contract(c)) => {
                let servers: Vec<XServer> = if redact { shared_servers(&c.servers) } else { c.servers.iter().map(|s| XServer { url: s.url.clone(), description: s.description.clone() }).collect() };
                let url = if public(&c.url) { c.url.clone() } else { String::new() };
                out.private += c.servers.len() - servers.len() + usize::from(url != c.url);
                out.unknown += c.extra.len();
                out.contracts.push(XContract { id, name: text(&c.name), kind: c.kind, version: text(&c.version), description: text(&c.description), text: source(&c.text), url, servers, providers: c.providers.clone(), consumers: c.consumers.clone() });
            }
            Some(Record::Channel(c)) => {
                out.unknown += c.extra.len();
                out.channels.push(XChannel {
                    id, name: text(&c.name), broker: c.broker, topic: source(&c.topic), format: c.format, schema: source(&c.schema), description: text(&c.description), object: c.object.clone(),
                    producers: c.producers.clone(), consumers: c.consumers.clone(),
                });
            }
            Some(Record::Document(d)) => {
                out.unknown += d.extra.len();
                out.files += d.attachments.len();
                out.decisions += d.decisions.len();
                out.documents.push(XDocument { id, title: text(&d.title), text: text(&d.text), tags: d.tags.clone(), objects: d.objects.clone(), diagrams: d.diagrams.clone() });
            }
            _ => {}
        }
    }
    out
}

impl Written {
    pub fn is_empty(&self) -> bool {
        self.contracts.is_empty() && self.channels.is_empty() && self.documents.is_empty()
    }

    /// What they refer to.
    pub fn wanted(&self) -> BTreeSet<(Kind, Id)> {
        let objects = self.contracts.iter().flat_map(|c| c.providers.iter().chain(&c.consumers)).chain(self.channels.iter().flat_map(|c| c.producers.iter().chain(&c.consumers).chain(&c.object)));
        let mut out: BTreeSet<(Kind, Id)> = objects.chain(self.documents.iter().flat_map(|d| &d.objects)).map(|o| (Kind::Object, o.clone())).collect();
        out.extend(self.documents.iter().flat_map(|d| &d.diagrams).map(|d| (Kind::Diagram, d.clone())));
        out
    }
}

/// How long a text of a list can be.
pub(super) fn longest(list: &str, field: &str) -> Option<usize> {
    match (list, field) {
        ("contracts", "text") | ("channels", "schema") => Some(MOST_WRITTEN),
        ("documents", "text") => Some(MOST_IN_DOCUMENT),
        _ => None,
    }
}

/// A record of the file as its fields, with other ids, or what's wrong with it as a field and why.
pub(super) type Read = Result<Value, (String, String)>;

fn all(l: &[Id], field: &str, find: &dyn Fn(&str) -> Option<Id>) -> Result<Vec<Id>, (String, String)> {
    let mut out: Vec<Id> = vec![];
    for (i, x) in l.iter().enumerate() {
        let id = find(x).ok_or_else(|| (format!("{field}[{i}]"), format!("There's nothing with the id `{x}`.")))?;
        if !out.contains(&id) {
            out.push(id);
        }
    }
    Ok(out)
}

impl XContract {
    pub(super) fn fields(&self, find: &dyn Fn(&str) -> Option<Id>) -> Read {
        for (field, u) in std::iter::once(("url".to_string(), &self.url)).chain(self.servers.iter().enumerate().map(|(i, s)| (format!("servers[{i}].url"), &s.url))) {
            // a server can be named in any way, but what's opened by a click has to be a page
            if field == "url" && !u.is_empty() && !matches!(links::target(u), links::Target::Web(_)) {
                return Err((field, format!("`{}` isn't the address of a page.", u.chars().take(60).collect::<String>())));
            }
        }
        let servers: Vec<Address> = self.servers.iter().map(|s| Address { url: s.url.clone(), description: s.description.clone(), extra: Default::default() }).collect();
        Ok(json!({
            "name": self.name, "kind": self.kind, "version": self.version, "description": self.description, "text": self.text, "url": self.url, "servers": servers,
            "providers": all(&self.providers, "providers", find)?, "consumers": all(&self.consumers, "consumers", find)?,
        }))
    }
}

impl XChannel {
    pub(super) fn fields(&self, find: &dyn Fn(&str) -> Option<Id>) -> Read {
        let object = self.object.as_ref().map(|o| find(o).ok_or_else(|| ("object".to_string(), format!("There's nothing with the id `{o}`.")))).transpose()?;
        Ok(json!({
            "name": self.name, "broker": self.broker, "topic": self.topic, "format": self.format, "schema": self.schema, "description": self.description, "object": object,
            "producers": all(&self.producers, "producers", find)?, "consumers": all(&self.consumers, "consumers", find)?,
        }))
    }
}

impl XDocument {
    /// Diagrams of the file aren't read, so only those that are there already are linked.
    pub(super) fn fields(&self, m: &Model, tag: &dyn Fn(&str) -> Option<Id>, find: &dyn Fn(&str) -> Option<Id>) -> Read {
        let diagrams: Vec<&Id> = self.diagrams.iter().filter(|d| m.diagrams.contains_key(*d)).collect();
        Ok(json!({ "title": self.title, "text": self.text, "tags": all(&self.tags, "tags", tag)?, "objects": all(&self.objects, "objects", find)?, "diagrams": diagrams }))
    }
}

/// Without what's usual, as it isn't written.
pub(super) fn record(kind: Kind, id: &str, mut f: Value) -> Option<Record> {
    let o = f.as_object_mut()?;
    o.retain(|_, v| !(v.is_null() || *v == "" || *v == json!([])));
    o.insert("id".into(), json!(id));
    if kind == Kind::Document && let Some(Value::String(t)) = o.get_mut("text") {
        // files aren't in an exchange file, so what's new here has none
        *t = markdown::with_links(t, &mut |label, a| mentions::attached(a).map(|_| label.to_string()));
    }
    serde_json::from_value(json!({ super::history::kind_id(kind): f })).ok()
}

/// Has texts name the records that came of those in the file. What's new and names something that didn't come along, such as a decision, has
/// only what that was called.
pub(super) fn renamed(commands: &mut [super::Command], ids: &HashMap<Id, Id>, m: &super::Model) {
    let new: std::collections::HashSet<&Id> = ids.values().collect();
    let named = |s: &mut String| {
        mentions::remap(s, ids);
        *s = markdown::with_links(s, &mut |label, a| mentions::read(a).filter(|(k, i)| !new.contains(i) && m.get(*k, i).is_none()).map(|_| label.to_string()));
    };
    for c in commands {
        match c {
            super::Command::Put { record } => match record {
                Record::Object(o) => named(&mut Arc::make_mut(o).description),
                Record::Connection(c) => named(&mut Arc::make_mut(c).description),
                Record::Contract(c) => named(&mut Arc::make_mut(c).description),
                Record::Channel(c) => named(&mut Arc::make_mut(c).description),
                Record::Document(d) => named(&mut Arc::make_mut(d).text),
                _ => {}
            },
            super::Command::Patch { kind, fields, .. } => {
                for (_, v) in fields.iter_mut().filter(|(k, _)| *k == "description" || *k == "text" && *kind == Kind::Document) {
                    if let Value::String(s) = v {
                        mentions::remap(s, ids);
                    }
                }
            }
            _ => {}
        }
    }
}
