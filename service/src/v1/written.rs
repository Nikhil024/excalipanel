//! Contracts, channels and documents of a landscape, with what's in a contract, what differs between two texts of one, and files.

use super::call::by_name;
use super::records;
use super::{Answer, Call, Operation, op};
use crate::error::{Error, Result};
use crate::keys::{Level, Meter};
use crate::policy::Right;
use axum::http::Method;
use excalidraw_rs::architecture::documents::{TooMuch, file_name, room_for, type_of};
use excalidraw_rs::architecture::written_told;
use excalidraw_rs::architecture::{Address, Attachment, Broker, Channel, Command, Contract, ContractKind, Document, Id, Kind, MOST_ATTACHED, MOST_ATTACHED_IN_ALL, MessageFormat, Model, Record, links, mentions, plain_name};
use excalidraw_rs::model::FileData;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

// ------------------------------------------------------------------------------ contracts

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichContract {
    /// Words in its name, its version, its description or the names of those that offer or use it.
    text: Option<String>,
    #[serde(rename = "type")]
    kind: Option<ContractKind>,
    /// An object that offers or uses it.
    object: Option<Id>,
}

/// A contract without its text, which can be long.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct ContractRow {
    id: Id,
    name: String,
    kind: ContractKind,
    version: String,
    description: String,
    url: String,
    servers: Vec<Address>,
    providers: Vec<Id>,
    consumers: Vec<Id>,
    /// How long its text is, in bytes.
    size: usize,
    created: i64,
    updated: i64,
}

fn contract_row(c: &Contract) -> ContractRow {
    ContractRow {
        id: c.id.clone(), name: c.name.clone(), kind: c.kind, version: c.version.clone(), description: c.description.clone(), url: c.url.clone(), servers: c.servers.clone(), providers: c.providers.clone(),
        consumers: c.consumers.clone(), size: c.text.len(), created: c.created, updated: c.updated,
    }
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewContract {
    /// Made by the server if there's none.
    id: Option<Id>,
    name: String,
    kind: ContractKind,
    #[serde(default)]
    version: String,
    /// Markdown.
    #[serde(default)]
    description: String,
    /// The contract itself, 1 MB at most.
    #[serde(default)]
    text: String,
    /// The page where it can be looked at.
    #[serde(default)]
    url: String,
    #[serde(default)]
    servers: Vec<Address>,
    /// The objects that offer it.
    #[serde(default)]
    providers: Vec<Id>,
    /// The objects that use it.
    #[serde(default)]
    consumers: Vec<Id>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct ContractFields {
    name: Option<String>,
    kind: Option<ContractKind>,
    version: Option<String>,
    description: Option<String>,
    text: Option<String>,
    url: Option<String>,
    servers: Option<Vec<Address>>,
    providers: Option<Vec<Id>>,
    consumers: Option<Vec<Id>>,
}

/// What's read of the text of a contract.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct Contents {
    /// The language with its version, such as OpenAPI 3.1.0, what it calls itself, its servers, its operations in groups, its types, and
    /// notes on what wasn't read. Without a text there's nothing in here.
    contents: Value,
    /// Why it can't be read, with the line if that's known.
    #[serde(skip_serializing_if = "Option::is_none")]
    trouble: Option<String>,
}

/// One of the two. A version is what it's compared with, and a text is what would take its place.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Against {
    /// The id of a version of the landscape in which it was another one.
    version: Option<Id>,
    /// Another text of it.
    text: Option<String>,
}

/// What differs between an earlier and a later text of a contract.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct Compared {
    /// Whether anything of it breaks others.
    breaks: bool,
    /// How many of each weight there are, and as `texts` how many descriptions are others.
    count: BTreeMap<String, u64>,
    /// Whether there are more than are listed.
    cut: bool,
    differences: Vec<Different>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
struct Different {
    /// `breaks`, `look` for what depends on how others use it, or `fine`.
    weight: String,
    /// `added`, `changed` or `removed`.
    how: String,
    /// Where it is, from the outside in: an operation or a type, a part of it, and a field.
    at: Vec<String>,
    what: String,
}

/// An address that's opened by a click has to be one of a page.
fn page(url: &str) -> Result<()> {
    let fine = url.is_empty() || matches!(links::target(url), links::Target::Web(_));
    if fine { Ok(()) } else { Err(Error::Bad("`url` has to be the address of a page.".into())) }
}

fn compared(c: &Call) -> Result<Answer> {
    let (l, id, n) = (c.id("landscape")?, c.id("contract")?, c.body::<Against>()?);
    c.may(&l, Right::Browse)?;
    let find = |m: &Model| m.contracts.get(&id).cloned().ok_or(Error::NotFound);
    let (now, r) = c.model(&l, find)?;
    let (before, after) = match (n.version, n.text) {
        (Some(v), None) => {
            let (then, _) = c.look(&l, |p| find(&p.versions.iter().find(|x| x.id == v).ok_or(Error::NotFound)?.model))?;
            (then, now)
        }
        (None, Some(t)) => (now.clone(), Arc::new(Contract { text: t, ..Contract::clone(&now) })),
        _ => return Err(Error::Bad("It has to say either a version or a text.".into())),
    };
    let d = written_told::compared(&before, &after).map_err(|e| Error::Bad(e.to_string()))?;
    let v = written_told::comparison(&d);
    let count = v["count"].as_object().into_iter().flatten().filter_map(|(k, n)| Some((k.clone(), n.as_u64()?))).collect();
    let all = Compared { breaks: v["breaks"] == true, count, cut: d.cut, differences: serde_json::from_value(v["differences"].clone())? };
    Ok(Answer::json(all)?.of_revision(r))
}

fn contract_operations() -> Vec<Operation> {
    vec![
        op(Method::GET, "/landscapes/{landscape}/contracts", "contracts.list", "Lists the contracts of interfaces by name, without their texts").query::<WhichContract>().lists::<ContractRow>().at().does(|c| {
            let (l, w) = (c.id("landscape")?, c.query::<WhichContract>()?);
            let text = plain_name(w.text.as_deref().unwrap_or_default());
            let (all, r) = c.model(&l, |m| {
                let names = |l: &[Id]| l.iter().map(|o| m.name_of(Kind::Object, o)).collect::<Vec<_>>().join(" ");
                let says = |c: &Contract| plain_name(&format!("{} {} {} {} {}", c.name, c.version, c.description, names(&c.providers), names(&c.consumers))).contains(&text);
                let fits = |c: &Contract| w.kind.is_none_or(|k| c.kind == k) && w.object.as_ref().is_none_or(|o| c.providers.contains(o) || c.consumers.contains(o)) && says(c);
                Ok(m.contracts.values().filter(|c| fits(c)).map(|c| (by_name(&c.name, &c.id), contract_row(c))).collect::<Vec<_>>())
            })?;
            Ok(c.page(all)?.of_revision(r))
        }),
        op(Method::GET, "/landscapes/{landscape}/contracts/{contract}", "contracts.get", "Gives a contract with its text").gives::<Contract>().at().does(|c| records::get(c, Kind::Contract, "contract")),
        op(Method::GET, "/landscapes/{landscape}/contracts/{contract}/contents", "contracts.contents", "Gives what's in a contract: its operations with what they take and give, and its types").gives::<Contents>().at().does(|c| {
            let (l, id) = (c.id("landscape")?, c.id("contract")?);
            let (x, r) = c.model(&l, |m| m.contracts.get(&id).cloned().ok_or(Error::NotFound))?;
            let v = match x.outline() {
                _ if x.is_empty() => Contents { contents: json!({}), trouble: None },
                Ok(o) => Contents { contents: written_told::outline(&o, true), trouble: None },
                Err(e) => Contents { contents: json!({}), trouble: Some(e.to_string()) },
            };
            Ok(Answer::json(v)?.of_revision(r))
        }),
        op(Method::POST, "/landscapes/{landscape}/contracts/{contract}/compare", "contracts.compare", "Says what differs from how a contract was in a version, or from another text, and what of it breaks others. Nothing is changed")
            .needs(Level::Read).counts_as(Meter::Read).body::<Against>().gives::<Compared>().at().most(4).does(compared),
        op(Method::POST, "/landscapes/{landscape}/contracts", "contracts.create", "Adds a contract").body::<NewContract>().gives::<Contract>().at().most(4).does(|c| {
            let n: NewContract = c.body()?;
            page(&n.url)?;
            records::create(c, Kind::Contract, n.id.as_deref(), &format!("Add {}", n.name), |_, id| {
                let n = n.clone();
                let x = Contract { id, name: n.name, kind: n.kind, version: n.version, description: n.description, text: n.text, url: n.url, servers: n.servers, providers: n.providers, consumers: n.consumers, ..Default::default() };
                Ok(vec![Command::Put { record: Record::Contract(x.into()) }])
            })
        }),
        op(Method::PATCH, "/landscapes/{landscape}/contracts/{contract}", "contracts.update", "Changes some fields of a contract").body::<ContractFields>().gives::<Contract>().at().most(4).does(|c| {
            page(c.body::<ContractFields>()?.url.as_deref().unwrap_or_default())?;
            records::update::<ContractFields>(c, Kind::Contract, "contract", "Change a contract")
        }),
        op(Method::DELETE, "/landscapes/{landscape}/contracts/{contract}", "contracts.delete", "Deletes a contract").at().does(|c| records::delete(c, Kind::Contract, "contract", "Delete a contract")),
    ]
}

// ------------------------------------------------------------------------------ channels

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichChannel {
    /// Words in its name, its topic, its description or the names of those that have a part in it.
    text: Option<String>,
    broker: Option<Broker>,
    /// An object that puts something in, takes something out, or stands for it.
    object: Option<Id>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewChannel {
    /// Made by the server if there's none.
    id: Option<Id>,
    name: String,
    #[serde(default)]
    broker: Broker,
    /// What the broker calls it.
    #[serde(default)]
    topic: String,
    #[serde(default)]
    format: MessageFormat,
    /// What a message looks like, 1 MB at most.
    #[serde(default)]
    schema: String,
    /// Markdown.
    #[serde(default)]
    description: String,
    /// What stands for it on diagrams.
    #[serde(default)]
    object: Option<Id>,
    #[serde(default)]
    producers: Vec<Id>,
    #[serde(default)]
    consumers: Vec<Id>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct ChannelFields {
    name: Option<String>,
    broker: Option<Broker>,
    topic: Option<String>,
    format: Option<MessageFormat>,
    schema: Option<String>,
    description: Option<String>,
    object: Option<Id>,
    producers: Option<Vec<Id>>,
    consumers: Option<Vec<Id>>,
}

fn channel_operations() -> Vec<Operation> {
    vec![
        op(Method::GET, "/landscapes/{landscape}/channels", "channels.list", "Lists the channels that messages go through, by name").query::<WhichChannel>().lists::<Channel>().at().does(|c| {
            let (l, w) = (c.id("landscape")?, c.query::<WhichChannel>()?);
            let text = plain_name(w.text.as_deref().unwrap_or_default());
            let (all, r) = c.model(&l, |m| {
                let names = |l: &[Id]| l.iter().map(|o| m.name_of(Kind::Object, o)).collect::<Vec<_>>().join(" ");
                let says = |c: &Channel| plain_name(&format!("{} {} {} {} {}", c.name, c.topic, c.description, names(&c.producers), names(&c.consumers))).contains(&text);
                let has = |c: &Channel, o: &Id| c.producers.contains(o) || c.consumers.contains(o) || c.object.as_ref() == Some(o);
                let fits = |c: &Channel| w.broker.is_none_or(|b| c.broker == b) && w.object.as_ref().is_none_or(|o| has(c, o)) && says(c);
                Ok(m.channels.values().filter(|c| fits(c)).map(|c| (by_name(&c.name, &c.id), records::Kept(c.clone()))).collect::<Vec<_>>())
            })?;
            Ok(c.page(all)?.of_revision(r))
        }),
        op(Method::GET, "/landscapes/{landscape}/channels/{channel}", "channels.get", "Gives a channel").gives::<Channel>().at().does(|c| records::get(c, Kind::Channel, "channel")),
        op(Method::POST, "/landscapes/{landscape}/channels", "channels.create", "Adds a channel").body::<NewChannel>().gives::<Channel>().at().most(4).does(|c| {
            let n: NewChannel = c.body()?;
            records::create(c, Kind::Channel, n.id.as_deref(), &format!("Add {}", n.name), |_, id| {
                let n = n.clone();
                let x = Channel { id, name: n.name, broker: n.broker, topic: n.topic, format: n.format, schema: n.schema, description: n.description, object: n.object, producers: n.producers, consumers: n.consumers, ..Default::default() };
                Ok(vec![Command::Put { record: Record::Channel(x.into()) }])
            })
        }),
        op(Method::PATCH, "/landscapes/{landscape}/channels/{channel}", "channels.update", "Changes some fields of a channel").body::<ChannelFields>().gives::<Channel>().at().most(4)
            .does(|c| records::update::<ChannelFields>(c, Kind::Channel, "channel", "Change a channel")),
        op(Method::DELETE, "/landscapes/{landscape}/channels/{channel}", "channels.delete", "Deletes a channel. What puts something in and takes something out stays").at()
            .does(|c| records::delete(c, Kind::Channel, "channel", "Delete a channel")),
    ]
}

// ------------------------------------------------------------------------------ documents

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichDocument {
    /// Words in it.
    text: Option<String>,
    tag: Option<Id>,
    /// An object that it's about.
    object: Option<Id>,
    /// A diagram that it's about.
    diagram: Option<Id>,
}

/// A document without its text.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct DocumentRow {
    id: Id,
    title: String,
    tags: Vec<Id>,
    objects: Vec<Id>,
    diagrams: Vec<Id>,
    decisions: Vec<Id>,
    /// The files that are attached to it, by their ids.
    attachments: BTreeMap<Id, Attachment>,
    created: i64,
    updated: i64,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewDocument {
    /// Made by the server if there's none.
    id: Option<Id>,
    title: String,
    /// Markdown, 256 kB at most. `[Shop](record:object/x)` names an object, a diagram, a decision, a document, a contract or a channel.
    #[serde(default)]
    text: String,
    #[serde(default)]
    tags: Vec<Id>,
    #[serde(default)]
    objects: Vec<Id>,
    #[serde(default)]
    diagrams: Vec<Id>,
    #[serde(default)]
    decisions: Vec<Id>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct DocumentFields {
    title: Option<String>,
    text: Option<String>,
    tags: Option<Vec<Id>>,
    objects: Option<Vec<Id>>,
    diagrams: Option<Vec<Id>>,
    decisions: Option<Vec<Id>>,
}

#[derive(Clone, Debug, Deserialize, JsonSchema)]
struct Named {
    /// What the file is called.
    name: String,
}

/// The bytes of a file.
#[derive(JsonSchema)]
#[allow(dead_code)]
struct Bytes(String);

/// Types that a browser does no harm with. Anything else is only bytes, and all of them are only given to be saved.
const TYPES: [&str; 8] = ["application/octet-stream", "image/png", "image/jpeg", "image/gif", "image/webp", "image/bmp", "application/pdf", "text/plain"];

fn attach(c: &Call) -> Result<Answer> {
    let (l, id, n) = (c.id("landscape")?, c.id("document")?, c.query::<Named>()?);
    c.may(&l, Right::Change)?;
    let (name, size) = (file_name(&n.name), c.body.len() as u64);
    let (fits, _) = c.model(&l, |m| m.documents.get(&id).map(|_| room_for(m, size)).ok_or(Error::NotFound))?;
    fits.map_err(|e| Error::Bad(match e {
        TooMuch::Empty => "There's nothing in this file.".into(),
        TooMuch::One => format!("This file is larger than {} MB.", MOST_ATTACHED >> 20),
        TooMuch::InAll => format!("All attached files of a landscape together can have {} MB.", MOST_ATTACHED_IN_ALL >> 20),
    }))?;
    let mut f = FileData::from_bytes(type_of(&name, &c.body), &c.body);
    f.id = c.new_id();
    // it has to be there before anything refers to it
    c.s.store.put_image(&l, &f)?;
    c.change(&l, &format!("Attach {name}"), |m| {
        records::found(m, Kind::Document, &id)?;
        let fields = json!({ "attachments": { f.id.clone(): { "name": name, "size": size } } });
        Ok(vec![Command::Patch { kind: Kind::Document, id: id.clone(), fields: fields.as_object().cloned().unwrap_or_default() }])
    })?;
    let (v, r) = records::after(c, &l, Kind::Document, &id)?;
    Ok(Answer::made(v)?.of_revision(r))
}

fn document_operations() -> Vec<Operation> {
    vec![
        op(Method::GET, "/landscapes/{landscape}/documents", "documents.list", "Lists documents by title, without their texts").query::<WhichDocument>().lists::<DocumentRow>().at().does(|c| {
            let (l, w) = (c.id("landscape")?, c.query::<WhichDocument>()?);
            let text = plain_name(w.text.as_deref().unwrap_or_default());
            let (all, r) = c.model(&l, |m| {
                let fits = |d: &Document| {
                    w.tag.as_ref().is_none_or(|t| d.tags.contains(t)) && w.object.as_ref().is_none_or(|o| d.objects.contains(o)) && w.diagram.as_ref().is_none_or(|x| d.diagrams.contains(x))
                        && (text.is_empty() || plain_name(&d.title).contains(&text) || plain_name(&mentions::as_names(m, &d.text)).contains(&text))
                };
                let row = |d: &Arc<Document>| DocumentRow {
                    id: d.id.clone(), title: d.title.clone(), tags: d.tags.clone(), objects: d.objects.clone(), diagrams: d.diagrams.clone(), decisions: d.decisions.clone(), attachments: d.attachments.clone(),
                    created: d.created, updated: d.updated,
                };
                Ok(m.documents.values().filter(|d| fits(d)).map(|d| (by_name(&d.title, &d.id), row(d))).collect::<Vec<_>>())
            })?;
            Ok(c.page(all)?.of_revision(r))
        }),
        op(Method::GET, "/landscapes/{landscape}/documents/{document}", "documents.get", "Gives a document with its text").gives::<Document>().at().does(|c| records::get(c, Kind::Document, "document")),
        op(Method::POST, "/landscapes/{landscape}/documents", "documents.create", "Adds a document").body::<NewDocument>().gives::<Document>().at().does(|c| {
            let n: NewDocument = c.body()?;
            records::create(c, Kind::Document, n.id.as_deref(), &format!("Add {}", n.title), |_, id| {
                let n = n.clone();
                let d = Document { id, title: n.title, text: n.text, tags: n.tags, objects: n.objects, diagrams: n.diagrams, decisions: n.decisions, ..Default::default() };
                Ok(vec![Command::Put { record: Record::Document(d.into()) }])
            })
        }),
        op(Method::PATCH, "/landscapes/{landscape}/documents/{document}", "documents.update", "Changes some fields of a document").body::<DocumentFields>().gives::<Document>().at()
            .does(|c| records::update::<DocumentFields>(c, Kind::Document, "document", "Change a document")),
        op(Method::DELETE, "/landscapes/{landscape}/documents/{document}", "documents.delete", "Deletes a document. Versions still have it, with its files").at()
            .does(|c| records::delete(c, Kind::Document, "document", "Delete a document")),
        op(Method::POST, "/landscapes/{landscape}/documents/{document}/attachments", "documents.attach", "Attaches a file of up to 10 MB to a document").query::<Named>().takes_file::<Bytes>("application/octet-stream")
            .gives::<Document>().at().most(11).does(attach),
        op(Method::GET, "/landscapes/{landscape}/documents/{document}/attachments/{attachment}", "documents.attachment", "Gives a file that's attached to a document, to be saved").gives_file(&TYPES).at().does(|c| {
            let (l, id, file) = (c.id("landscape")?, c.id("document")?, c.id("attachment")?);
            let (name, r) = c.model(&l, |m| m.documents.get(&id).and_then(|d| d.attachments.get(&file)).map(|a| file_name(&a.name)).ok_or(Error::NotFound))?;
            let f = c.s.store.image(&l, &file)?.ok_or(Error::NotFound)?;
            let mime = TYPES.into_iter().find(|t| *t == f.mime_type).unwrap_or(TYPES[0]);
            Ok(Answer::file(mime, &name, f.bytes().ok_or(Error::NotFound)?).of_revision(r))
        }),
        op(Method::DELETE, "/landscapes/{landscape}/documents/{document}/attachments/{attachment}", "documents.detach", "Takes a file off a document").at().does(|c| {
            let (l, id, file) = (c.id("landscape")?, c.id("document")?, c.id("attachment")?);
            c.change(&l, "Remove an attached file", |m| {
                m.documents.get(&id).filter(|d| d.attachments.contains_key(&file)).ok_or(Error::NotFound)?;
                let fields = json!({ "attachments": { file.clone(): null } });
                Ok(vec![Command::Patch { kind: Kind::Document, id: id.clone(), fields: fields.as_object().cloned().unwrap_or_default() }])
            })?;
            Ok(Answer::Nothing)
        }),
    ]
}

pub fn operations() -> Vec<Operation> {
    contract_operations().into_iter().chain(channel_operations()).chain(document_operations()).collect()
}
