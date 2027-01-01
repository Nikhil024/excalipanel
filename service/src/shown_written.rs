//! Contracts, channels and documents in links, for those that say that they have them: only what's about objects that the link shows as a
//! whole, or about its diagrams. Files are only there if that's said as well.

use crate::shown::{Block, Names, blocks};
use excalidraw_rs::architecture::documents::is_picture;
use excalidraw_rs::architecture::report::web_address;
use excalidraw_rs::architecture::{Address, Attachment, Channel, Contract, Document, Id, Kind, Model, contracts, markdown, mentions, redacted, redacted_source, written_told};
use serde::Serialize;
use std::collections::BTreeSet;
use std::sync::Arc;

/// What a link has besides objects and diagrams.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Beside {
    /// Contracts, channels and documents.
    pub written: bool,
    /// What's attached to documents.
    pub files: bool,
}

/// How something is told of that a text names and the link doesn't show.
pub(crate) const HIDDEN: &str = "something that isn’t shown";

/// The records of these kinds that a link has.
#[derive(Default)]
pub(crate) struct Written(pub BTreeSet<(Kind, Id)>);

impl Written {
    /// `whole` are the objects that all is told of.
    pub fn new(m: &Model, b: Beside, whole: &dyn Fn(&str) -> bool, diagrams: &BTreeSet<Id>) -> Written {
        let mut out = BTreeSet::new();
        if b.written {
            let any = |l: &[&[Id]]| l.iter().any(|l| l.iter().any(|o| whole(o)));
            out.extend(m.contracts.values().filter(|c| any(&[&c.providers, &c.consumers])).map(|c| (Kind::Contract, c.id.clone())));
            out.extend(m.channels.values().filter(|c| any(&[&c.producers, &c.consumers, c.object.as_slice()])).map(|c| (Kind::Channel, c.id.clone())));
            out.extend(m.documents.values().filter(|d| any(&[&d.objects]) || d.diagrams.iter().any(|x| diagrams.contains(x))).map(|d| (Kind::Document, d.id.clone())));
        }
        Written(out)
    }

    pub fn has(&self, kind: Kind, id: &str) -> bool {
        self.0.contains(&(kind, id.to_string()))
    }
}

/// A text where what the link shows is named as it is now, by the names that the link has for it. All else that's named isn't told.
pub(crate) fn told(m: &Model, names: &Names, shows: &dyn Fn(Kind, &str) -> bool, files: Option<&Document>, text: &str) -> String {
    let text = redacted(&markdown::without_local_links(text));
    if !text.contains("](") {
        return text;
    }
    // what's in brackets can have such a link in it as well
    let plain = |label: &str| told(m, names, shows, None, label);
    markdown::with_links(&text, &mut |label, a| {
        if let Some((k, i)) = mentions::read(a) {
            return Some(match mentions::name(m, k, &i).filter(|_| shows(k, &i)) {
                Some(n) => mentions::written(&redacted(&n), k, &names.record(&i)),
                None => HIDDEN.into(),
            });
        }
        // of a kind that can't be named
        if a.starts_with("record:") {
            return Some(HIDDEN.into());
        }
        let id = mentions::attached(a)?;
        Some(match files.filter(|d| d.attachments.contains_key(id)) {
            Some(_) => format!("[{}]({}{})", plain(label), mentions::ATTACHED, names.record(id)),
            None => plain(label),
        })
    })
}

/// Puts what the link has of these into the model that's made for it.
pub(crate) fn put(m: &Model, w: &Written, b: Beside, new: &mut Model, known: &dyn Fn(&str) -> bool, long: &dyn Fn(&str, Option<&Document>) -> String) {
    let some = |l: &[Id]| l.iter().filter(|o| known(o)).cloned().collect::<Vec<_>>();
    for (kind, id) in &w.0 {
        match kind {
            Kind::Contract => {
                let Some(c) = m.contracts.get(id) else { continue };
                let servers = c.servers.iter().filter(|s| web_address(&s.url, true).is_some()).map(|s| Address { url: s.url.clone(), description: redacted(&s.description), extra: Default::default() });
                let c = Contract {
                    id: id.clone(), name: redacted(&c.name), kind: c.kind, version: redacted(&c.version), description: long(&c.description, None), text: redacted_source(&c.text), servers: servers.collect(),
                    providers: some(&c.providers), consumers: some(&c.consumers), ..Default::default()
                };
                new.contracts.insert(id.clone(), Arc::new(c));
            }
            Kind::Channel => {
                let Some(c) = m.channels.get(id) else { continue };
                let c = Channel {
                    id: id.clone(), name: redacted(&c.name), broker: c.broker, topic: redacted_source(&c.topic), format: c.format, schema: redacted_source(&c.schema), description: long(&c.description, None),
                    object: c.object.clone().filter(|o| known(o)), producers: some(&c.producers), consumers: some(&c.consumers), ..Default::default()
                };
                new.channels.insert(id.clone(), Arc::new(c));
            }
            _ => {
                let Some(d) = m.documents.get(id) else { continue };
                let own = d.clone();
                let attachments = if b.files { d.attachments.iter().map(|(i, a)| (i.clone(), Attachment { name: redacted(&a.name), size: a.size, extra: Default::default() })).collect() } else { Default::default() };
                let d = Document {
                    id: id.clone(), title: redacted(&d.title), text: long(&d.text, b.files.then_some(&*own)), objects: some(&d.objects), diagrams: d.diagrams.iter().filter(|x| new.diagrams.contains_key(*x)).cloned().collect(),
                    attachments, ..Default::default()
                };
                new.documents.insert(id.clone(), Arc::new(d));
            }
        }
    }
}

#[derive(Serialize)]
pub(crate) struct PAddress {
    url: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    about: String,
}

/// A contract without what's in it, which is asked for by itself.
#[derive(Serialize)]
pub(crate) struct PContract {
    id: String,
    name: String,
    kind: &'static str,
    version: String,
    description: Vec<Block>,
    servers: Vec<PAddress>,
    providers: Vec<String>,
    consumers: Vec<String>,
    /// Whether there's something in it.
    has: bool,
}

#[derive(Serialize)]
pub(crate) struct PField {
    name: String,
    kind: String,
    needed: bool,
    about: String,
}

#[derive(Serialize)]
pub(crate) struct PChannel {
    id: String,
    name: String,
    broker: &'static str,
    topic: String,
    description: Vec<Block>,
    producers: Vec<String>,
    consumers: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    object: Option<String>,
    fields: Vec<PField>,
}

#[derive(Serialize)]
pub(crate) struct PFile {
    id: String,
    name: String,
    size: String,
    /// Whether it's shown where the text has it.
    picture: bool,
}

#[derive(Serialize)]
pub(crate) struct PDocument {
    id: String,
    name: String,
    text: Vec<Block>,
    objects: Vec<String>,
    diagrams: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    files: Vec<PFile>,
}

/// All of them as they're sent, each kind by name.
pub(crate) fn sent(m: &Model, names: &Names) -> (Vec<PContract>, Vec<PChannel>, Vec<PDocument>) {
    let id = |i: &Id| names.record(i);
    let ids = |l: &[Id]| l.iter().map(id).collect::<Vec<_>>();
    let mut a: Vec<_> = m.contracts.values().collect();
    a.sort_by_cached_key(|c| (c.name.to_lowercase(), c.version.clone(), c.id.clone()));
    let mut b: Vec<_> = m.channels.values().collect();
    b.sort_by_cached_key(|c| (c.name.to_lowercase(), c.id.clone()));
    let mut c: Vec<_> = m.documents.values().collect();
    c.sort_by_cached_key(|d| (d.title.to_lowercase(), d.id.clone()));
    let contracts = a.into_iter().map(|c| PContract {
        id: id(&c.id), name: c.name.clone(), kind: c.kind.name(), version: c.version.clone(), description: blocks(&c.description),
        servers: c.servers.iter().map(|s| PAddress { url: s.url.clone(), about: s.description.clone() }).collect(), providers: ids(&c.providers), consumers: ids(&c.consumers), has: !c.is_empty(),
    });
    let fields = |c: &Channel| -> Vec<PField> {
        let Ok(o) = contracts::message(c.format, &c.schema) else { return vec![] };
        let own = o.groups.iter().flat_map(|g| &g.items).flat_map(|i| &i.parts).flat_map(|p| &p.fields).map(|f| (String::new(), f));
        let types = o.types.iter().flat_map(|(n, t)| t.fields.iter().map(move |f| (format!("{n}."), f)));
        own.chain(types).take(200).map(|(of, f)| PField { name: format!("{of}{}", f.name), kind: f.kind.clone(), needed: f.needed, about: f.about.clone() }).collect()
    };
    let channels = b.into_iter().map(|c| PChannel {
        id: id(&c.id), name: c.name.clone(), broker: c.broker.name(), topic: c.topic.clone(), description: blocks(&c.description), producers: ids(&c.producers), consumers: ids(&c.consumers), object: c.object.as_ref().map(id), fields: fields(c),
    });
    let documents = c.into_iter().map(|d| PDocument {
        id: id(&d.id), name: d.title.clone(), text: blocks(&d.text), objects: ids(&d.objects), diagrams: ids(&d.diagrams),
        files: d.attachments.iter().map(|(i, a)| PFile { id: id(i), name: a.name.clone(), size: excalidraw_rs::architecture::documents::size_text(a.size), picture: looks_like_one(&a.name) }).collect(),
    });
    (contracts.collect(), channels.collect(), documents.collect())
}

/// Only by its name, as what's in it isn't at hand. If it isn't one after all, nothing is shown of it.
fn looks_like_one(name: &str) -> bool {
    name.rsplit_once('.').is_some_and(|(_, e)| matches!(e.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp"))
}

/// What's in a contract, as JSON, or why it can't be read.
pub(crate) fn contents(c: &Contract) -> String {
    match c.outline() {
        Ok(o) => written_told::outline(&o, true).to_string(),
        Err(e) => serde_json::json!({ "trouble": e.to_string() }).to_string(),
    }
}

/// Whether a file is one that a browser shows as a picture.
pub(crate) fn is_shown(mime: &str) -> bool {
    is_picture(mime) && mime != "image/svg+xml"
}
