//! What's the same for all kinds of records of a model: looking one up, adding, changing and deleting it.

use super::call::by_name;
use super::{Answer, Call};
use crate::error::{Error, Result};
use excalidraw_rs::architecture::{Command, Id, Kind, Model, Record};
use serde_json::{Map, Value};
use schemars::JsonSchema;
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Whether something is there.
#[derive(Clone, Copy, Debug, Serialize, JsonSchema)]
pub struct Exists {
    pub exists: bool,
}

/// A record without what it's in: as it is in a file.
pub fn plain(r: &Record) -> Result<serde_json::Value> {
    // `{"object": {…}}`
    let mut v = serde_json::to_value(r)?;
    Ok(v.as_object_mut().and_then(|m| m.values_mut().next()).map(serde_json::Value::take).unwrap_or_default())
}

/// A record that's shared, in a list.
pub struct Kept<T>(pub Arc<T>);

impl<T: Serialize> Serialize for Kept<T> {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        self.0.serialize(s)
    }
}

pub fn found(m: &Model, kind: Kind, id: &str) -> Result<Record> {
    m.get(kind, id).ok_or(Error::NotFound)
}

/// Gives the one whose id is in the address as `{name}`.
pub fn get(c: &Call, kind: Kind, name: &str) -> Result<Answer> {
    let (l, id) = (c.id("landscape")?, c.id(name)?);
    let (v, r) = c.model(&l, |m| plain(&found(m, kind, &id)?))?;
    Ok(Answer::json(v)?.of_revision(r))
}

pub fn exists(c: &Call, kind: Kind, name: &str) -> Result<Answer> {
    let (l, id) = (c.id("landscape")?, c.id(name)?);
    let (exists, r) = c.model(&l, |m| Ok(m.get(kind, &id).is_some()))?;
    Ok(Answer::json(Exists { exists })?.of_revision(r))
}

/// Gives a record as it is after a change.
pub fn after(c: &Call, landscape: &str, kind: Kind, id: &str) -> Result<(serde_json::Value, u64)> {
    c.model(landscape, |m| plain(&found(m, kind, id)?))
}

/// Adds a record, and what it can't be without. `f` makes the commands, for the id it's to have.
pub fn create(c: &Call, kind: Kind, id: Option<&str>, label: &str, f: impl FnOnce(&Model, Id) -> Result<Vec<Command>>) -> Result<Answer> {
    let l = c.id("landscape")?;
    let id = match id {
        Some(i) => crate::error::checked(i).map_err(|_| Error::Bad("An id has up to 64 letters, digits, - and _.".into()))?,
        None => c.new_id(),
    };
    c.change(&l, label, |m| f(m, id.clone()))?;
    let (v, r) = after(c, &l, kind, &id)?;
    Ok(Answer::made(v)?.of_revision(r))
}

/// Changes some fields of a record. `T` has those that can be.
pub fn update<T: DeserializeOwned>(c: &Call, kind: Kind, name: &str, label: &str) -> Result<Answer> {
    let (l, id, fields) = (c.id("landscape")?, c.id(name)?, c.fields::<T>()?);
    c.change(&l, label, |m| {
        found(m, kind, &id)?;
        Ok(vec![Command::Patch { kind, id: id.clone(), fields }])
    })?;
    let (v, r) = after(c, &l, kind, &id)?;
    Ok(Answer::json(v)?.of_revision(r))
}

/// Deletes one for good, with all that can't be without it.
pub fn delete(c: &Call, kind: Kind, name: &str, label: &str) -> Result<Answer> {
    let (l, id) = (c.id("landscape")?, c.id(name)?);
    c.change(&l, label, |m| {
        found(m, kind, &id)?;
        Ok(vec![Command::Delete { kind, id: id.clone() }])
    })?;
    Ok(Answer::Nothing)
}

/// A page of records by name.
pub fn list<T: Serialize>(c: &Call, f: impl FnOnce(&Model) -> Result<Vec<Arc<T>>>, name: impl Fn(&T) -> (&str, &str)) -> Result<Answer> {
    let l = c.id("landscape")?;
    let (all, r) = c.model(&l, f)?;
    let all: Vec<_> = all.into_iter().map(|t| {
        let (n, id) = name(&t);
        (by_name(n, id), Kept(t))
    }).collect();
    Ok(c.page(all)?.of_revision(r))
}

/// Whether what other programs want to note is short enough.
pub fn labels(l: &BTreeMap<String, String>) -> Result<()> {
    if l.len() > 50 || l.iter().any(|(k, v)| k.is_empty() || k.len() > 64 || v.len() > 1000 || k.chars().any(char::is_control)) {
        return Err(Error::Bad("There can be 50 labels, with names of up to 64 letters and values of up to 1,000.".into()));
    }
    Ok(())
}

/// The same for labels that are changed one by one: it's about what comes of it.
pub fn labels_after(now: &BTreeMap<String, String>, fields: &Map<String, Value>) -> Result<()> {
    let mut all = now.clone();
    for (k, v) in fields.get("labels").and_then(Value::as_object).into_iter().flatten() {
        match v.as_str() {
            Some(v) => drop(all.insert(k.clone(), v.into())),
            None => drop(all.remove(k)),
        }
    }
    // what's there already may be from elsewhere, and doesn't keep anybody from changing something else
    if fields.get("labels").is_some_and(Value::is_object) { labels(&all) } else { Ok(()) }
}
