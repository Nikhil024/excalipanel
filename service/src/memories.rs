//! What people and programs note beside a shared landscape. It's in a table of its own, as agents write many of them: they're no changes of a landscape,
//! so neither opening nor changing one gets slower by them, and no version or proposal has a copy. What's alike, what's found and what's to be looked at
//! is worked out by `architecture::memory`, the same as in the app. `docs/architecture/memory-and-sessions.md` has the rules.

use crate::api::{App, apart};
use crate::asked::Who;
use crate::error::{Error, Result, checked};
use crate::orgs::{Caller, caller};
use crate::policy::Right;
use crate::sql::{Connection, OptionalExtension, params};
use crate::{Service, new_id};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use excalidraw_rs::architecture::memory::{self, Alike, Heard, Meant, Memory, MemoryKind, Now, Seen};
use excalidraw_rs::architecture::work::find_object;
use excalidraw_rs::architecture::{Graph, Id, Model};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::HashSet;

pub const TABLES: &str = "
CREATE TABLE memories (
  landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, id TEXT NOT NULL, made_by TEXT NOT NULL, confirmed INTEGER NOT NULL, record TEXT NOT NULL,
  PRIMARY KEY (landscape, id)
) STRICT;
CREATE TABLE work_sessions (
  landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, id TEXT NOT NULL, made_by TEXT NOT NULL, begun INTEGER NOT NULL, record TEXT NOT NULL,
  PRIMARY KEY (landscape, id)
) STRICT;
";

/// How many a landscape has at most. None ever goes by itself, as nobody can tell which one somebody needs.
pub const MOST: i64 = 5000;

/// A memory as it's said.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct NewMemory {
    /// Up to 64 letters, digits, - and _. With one of your own, asking again does nothing twice.
    pub id: Option<Id>,
    /// What it says, in one sentence.
    pub title: String,
    /// Markdown. `[[Order service]]` names an object, another memory or a decision, also one that isn't there yet.
    pub text: String,
    /// Without it, it's a note.
    pub kind: Option<MemoryKind>,
    /// The objects that it's about: ids or names. Say what something is in if several have its name, as in `Shop / Web`. Without any it's about all of the landscape.
    pub about: Option<Vec<String>>,
    /// The id of an older one that this one takes the place of. That one stays, and says so. Without `about` and `kind` it has those of the older one.
    pub replaces: Option<Id>,
    /// Whether to add it although there are some like it.
    pub anyway: bool,
    /// The session of yours that it comes from.
    pub session: Option<Id>,
}

/// What to change of one. If it says something else by now, rather say a new one that takes its place.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct MemoryFields {
    pub title: Option<String>,
    pub text: Option<String>,
    pub kind: Option<MemoryKind>,
    pub about: Option<Vec<String>>,
}

/// What came of saying something.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
#[schemars(rename = "MemoryOutcome")]
pub enum Outcome {
    New,
    /// It was there already, and is confirmed by that.
    Confirmed,
    /// It took the place of an older one.
    InPlace,
    /// Nothing was kept, as there are some like it. Confirm one of these, take its place with `replaces`, or send it again with `anyway`.
    Similar,
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SimilarMemory {
    pub memory: Memory,
    pub how: Alike,
    /// How many words both have out of all that either has, from 0 to 1.
    pub much: f32,
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Remembered {
    pub outcome: Outcome,
    /// The one that's kept. Missing if nothing was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory: Option<Memory>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub similar: Vec<SimilarMemory>,
}

/// All of them as they're written down.
fn rows(db: &Connection, landscape: &str) -> Result<Vec<String>> {
    Ok(db.prepare_cached("SELECT record FROM memories WHERE landscape = ? ORDER BY confirmed DESC, id")?.query_map([landscape], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
}

fn read(rows: &[String]) -> Result<Vec<Memory>> {
    Ok(rows.iter().map(|r| serde_json::from_str(r)).collect::<std::result::Result<_, _>>()?)
}

/// Has one count again if the newer one in its place isn't there.
fn whole(l: &mut [Memory]) {
    let there: HashSet<Id> = l.iter().map(|r| r.id.clone()).collect();
    l.iter_mut().for_each(|r| r.replaced_by = r.replaced_by.take().filter(|b| there.contains(b)));
}

fn one(db: &Connection, landscape: &str, id: &str) -> Result<Option<Memory>> {
    let r: Option<String> = db.prepare_cached("SELECT record FROM memories WHERE landscape = ? AND id = ?")?.query_row([landscape, id], |r| r.get(0)).optional()?;
    Ok(r.map(|r| serde_json::from_str(&r)).transpose()?)
}

/// Keeps one as it is, whether it was there or not. Who made it stays.
pub(crate) fn keep(t: &Connection, landscape: &str, by: &str, r: &Memory) -> Result<()> {
    let q = "INSERT INTO memories (landscape, id, made_by, confirmed, record) VALUES (?, ?, ?, ?, ?) ON CONFLICT (landscape, id) DO UPDATE SET confirmed = excluded.confirmed, record = excluded.record";
    t.prepare_cached(q)?.execute(params![landscape, r.id, by, r.confirmed, serde_json::to_string(r)?])?;
    Ok(())
}

fn room(t: &Connection, landscape: &str) -> Result<()> {
    let n: i64 = t.query_row("SELECT count(*) FROM memories WHERE landscape = ?", [landscape], |r| r.get(0))?;
    if n >= MOST { Err(Error::Conflict(format!("A landscape has {MOST} memories at most. Delete some that aren't needed first."))) } else { Ok(()) }
}

fn fine(r: &Memory) -> Result<()> {
    memory::trouble(r).map_or(Ok(()), |(_, why)| Err(Error::Bad(why)))
}

/// Takes the memories out of a file that becomes a landscape, as a server keeps them beside it.
pub(crate) fn arrived(t: &Connection, landscape: &str, user: &str, l: &[Memory]) -> Result<()> {
    let mut l: Vec<Memory> = l.iter().filter(|r| memory::trouble(r).is_none() && checked(&r.id).is_ok()).take(MOST as usize).cloned().collect();
    whole(&mut l);
    for r in l {
        let about = r.about.iter().map(|s| Seen { extra: Map::new(), ..s.clone() }).collect();
        keep(t, landscape, user, &Memory { about, extra: Map::new(), session: None, ..r })?;
    }
    Ok(())
}

/// A model with what its parts are connected with, to tell how something is now.
pub(crate) struct AsNow {
    pub model: Model,
    pub graph: Graph,
}

impl AsNow {
    pub fn now(&self) -> Now<'_> {
        Now::new(&self.model, &self.graph)
    }

    /// What somebody says that one is about, as it is now.
    fn about(&self, l: &[String]) -> Result<Vec<Seen>> {
        if l.len() > memory::MOST_ABOUT {
            return Err(Error::Bad(format!("It can be about {} things at most.", memory::MOST_ABOUT)));
        }
        let now = self.now();
        let mut out: Vec<Seen> = vec![];
        for o in l {
            let id = find_object(&self.model, o).map_err(Error::Bad)?;
            if !out.iter().any(|s| s.id == id) {
                out.extend(now.seen(&id));
            }
        }
        Ok(out)
    }

    /// The same for a newer one in the place of another: what that one was about and is gone by now stays what it was called.
    fn about_still(&self, l: &[String], was: &[Seen]) -> Result<Vec<Seen>> {
        let gone = |o: &String| was.iter().find(|s| s.id == *o && !self.model.objects.contains_key(o)).cloned();
        let mut out = self.about(&l.iter().filter(|o| gone(o).is_none()).cloned().collect::<Vec<_>>())?;
        was.iter().filter(|s| l.iter().any(|o| *o == s.id && gone(o).is_some())).for_each(|s| out.push(s.clone()));
        Ok(out)
    }
}

impl Service {
    pub(crate) fn as_now(&self, landscape: &str) -> Result<AsNow> {
        let model = self.hub.look(landscape, |l| l.project().model.clone())?;
        Ok(AsNow { graph: Graph::new(&model), model })
    }

    /// Who asks as they're told to others, and whether that's a program.
    pub(crate) fn told_as(&self, t: &Connection, user: &str) -> Result<(String, bool)> {
        Ok(t.query_row("SELECT name, program FROM names WHERE id = ?", [user], |r| Ok((r.get(0)?, r.get(1)?)))?)
    }

    fn may_note(t: &Connection, landscape: &str, user: &str) -> Result<Caller> {
        let c = caller(t, landscape, user)?;
        c.check(Right::Change)?;
        Ok(c)
    }

    pub fn memories(&self, landscape: &str) -> Result<Vec<Memory>> {
        let rows = rows(&self.store.db(), landscape)?;
        read(&rows)
    }

    pub fn memory(&self, landscape: &str, id: &str) -> Result<Memory> {
        one(&self.store.db(), landscape, id)?.ok_or(Error::NotFound)
    }

    /// Takes in something that somebody says: it's new, confirms one that's there, or takes the place of an older one.
    pub fn remember(&self, landscape: &str, user: &str, id: Id, n: &NewMemory) -> Result<Remembered> {
        // whoever may not isn't told what there is
        Self::may_note(&self.store.db(), landscape, user)?;
        let m = self.as_now(landscape)?;
        let (time, (title, text)) = (self.now(), memory::tidied(&n.title, &n.text));
        let (author, program) = self.told_as(&self.store.db(), user)?;
        let session = n.session.as_ref().map(|s| crate::work::noted_in(&self.store.db(), landscape, user, s)).transpose()?;
        // what comes of it, with those that are changed by it
        let weigh = |there: &[Memory]| -> Result<(Remembered, Vec<Memory>)> {
            let old = n.replaces.as_ref().and_then(|o| there.iter().find(|r| r.id == *o));
            let was = old.map_or(&[][..], |o| &o.about);
            let about = match &n.about {
                Some(l) => m.about_still(l, was)?,
                None => was.iter().map(|s| m.now().seen(&s.id).unwrap_or_else(|| s.clone())).collect(),
            };
            let new = Memory {
                id: id.clone(), kind: n.kind.or(old.map(|o| o.kind)).unwrap_or_default(), title: title.clone(), text: text.clone(), about, author: author.clone(), program, session: session.clone(), ..Default::default()
            };
            if let Some(x) = there.iter().find(|r| r.id == id) {
                // only the answer got lost
                let same = (&x.title, &x.text, x.kind) == (&new.title, &new.text, new.kind);
                return if same { Ok((Remembered { outcome: Outcome::New, memory: Some(x.clone()), similar: vec![] }, vec![])) } else { Err(Error::Conflict("There's a memory with this id already. Change that one, or use another id.".into())) };
            }
            let heard = memory::hear(there, new, &Meant { replaces: n.replaces.clone(), anyway: n.anyway }, time).map_err(|(_, why)| Error::Bad(why))?;
            let kept = |outcome, r: &Memory| Remembered { outcome, memory: Some(r.clone()), similar: vec![] };
            Ok(match heard {
                Heard::Near(l) => (Remembered { outcome: Outcome::Similar, memory: None, similar: l.iter().map(|s| SimilarMemory { memory: there[s.at].clone(), how: s.how, much: s.much }).collect() }, vec![]),
                Heard::New(r) => (kept(Outcome::New, &r), vec![r]),
                Heard::Confirmed(r) => (kept(Outcome::Confirmed, &r), vec![r]),
                Heard::InPlaceOf(r, old) => (kept(Outcome::InPlace, &r), vec![r, *old]),
            })
        };
        // looking through thousands of them takes a while, so nobody else waits for that. It's only done again if something was noted meanwhile, and in the
        // end while others wait, or it could go on like that for ever
        let mut tries = 0;
        let (out, changed) = loop {
            tries += 1;
            let before = rows(&self.store.db(), landscape)?;
            let weighed = weigh(&read(&before)?)?;
            let done = self.store.all(|t| {
                Self::may_note(t, landscape, user)?;
                let now = rows(t, landscape)?;
                let (out, changed) = match now == before {
                    true => weighed,
                    false if tries < 4 => return Ok(None),
                    false => weigh(&read(&now)?)?,
                };
                if let Some(r) = changed.first() {
                    let confirmed = out.outcome == Outcome::Confirmed;
                    if !confirmed {
                        room(t, landscape)?;
                    }
                    changed.iter().try_for_each(|r| keep(t, landscape, user, r))?;
                    crate::audit::beside(t, landscape, if confirmed { "memory.changed" } else { "memory.added" }, "memory", &r.id, time)?;
                }
                Ok(Some((out, changed)))
            })?;
            if let Some(d) = done {
                break d;
            }
        };
        if let (Some(s), Some(r), Outcome::New | Outcome::InPlace) = (&n.session, &out.memory, out.outcome) {
            self.noted(landscape, s, r)?;
        }
        changed.iter().for_each(|r| self.hub.tell(landscape, "memory", json!(r), None));
        Ok(out)
    }

    pub fn change_memory(&self, landscape: &str, user: &str, id: &str, n: &MemoryFields) -> Result<Memory> {
        Self::may_note(&self.store.db(), landscape, user)?;
        let about = match &n.about {
            Some(l) => {
                // what's gone by now stays what it was called, unless it's left out
                let (m, was) = (self.as_now(landscape)?, self.memory(landscape, id)?);
                let new: Vec<&String> = l.iter().filter(|o| !was.about.iter().any(|s| s.id == **o)).collect();
                let mut out: Vec<Seen> = was.about.iter().filter(|s| l.contains(&s.id)).cloned().collect();
                m.about(&new.into_iter().cloned().collect::<Vec<_>>())?.into_iter().for_each(|s| if !out.iter().any(|x| x.id == s.id) { out.push(s) });
                Some(out)
            }
            None => None,
        };
        let time = self.now();
        let (r, other) = self.store.all(|t| {
            Self::may_note(t, landscape, user)?;
            let was = one(t, landscape, id)?.ok_or(Error::NotFound)?;
            let (title, text) = memory::tidied(n.title.as_ref().unwrap_or(&was.title), n.text.as_ref().unwrap_or(&was.text));
            let r = Memory { title, text, kind: n.kind.unwrap_or(was.kind), about: about.clone().unwrap_or_else(|| was.about.clone()), ..was.clone() };
            fine(&r)?;
            if r == was {
                return Ok((r, false));
            }
            let r = Memory { updated: time.max(was.updated + 1), ..r };
            keep(t, landscape, user, &r)?;
            crate::audit::beside(t, landscape, "memory.changed", "memory", &r.id, time)?;
            Ok((r, true))
        })?;
        if other {
            self.hub.tell(landscape, "memory", json!(r), None);
        }
        Ok(r)
    }

    /// Has one be confirmed by whoever asks, with what it's about as that is now.
    pub fn confirm_memory(&self, landscape: &str, user: &str, id: &str) -> Result<Memory> {
        Self::may_note(&self.store.db(), landscape, user)?;
        let (m, time) = (self.as_now(landscape)?, self.now());
        let r = self.store.all(|t| {
            Self::may_note(t, landscape, user)?;
            let was = one(t, landscape, id)?.ok_or(Error::NotFound)?;
            if was.replaced_by.is_some() {
                return Err(Error::Conflict("A newer one took its place. Confirm that one.".into()));
            }
            self.confirmed(t, landscape, user, &m, &was, time)
        })?;
        self.hub.tell(landscape, "memory", json!(r), None);
        Ok(r)
    }

    fn confirmed(&self, t: &Connection, landscape: &str, user: &str, m: &AsNow, was: &Memory, time: i64) -> Result<Memory> {
        let r = excalidraw_rs::memory_tools::again(&m.now(), was, &self.told_as(t, user)?.0, time.max(was.updated + 1));
        keep(t, landscape, user, &r)?;
        crate::audit::beside(t, landscape, "memory.changed", "memory", &r.id, time)?;
        Ok(r)
    }

    /// The same for several along with something else. One that was deleted or replaced just now is left alone, as the rest is right all the same.
    pub(crate) fn confirm_along(&self, t: &Connection, landscape: &str, user: &str, m: &AsNow, ids: &[Id], time: i64) -> Result<Vec<Memory>> {
        let mut out = vec![];
        for id in ids.iter().collect::<HashSet<_>>() {
            if let Some(was) = one(t, landscape, id)?.filter(|r| r.replaced_by.is_none()) {
                out.push(self.confirmed(t, landscape, user, m, &was, time)?);
            }
        }
        Ok(out)
    }

    /// Deletes one. Those that it took the place of count again.
    pub fn delete_memory(&self, landscape: &str, user: &str, id: &str) -> Result<()> {
        let time = self.now();
        let again = self.store.all(|t| {
            Self::may_note(t, landscape, user)?;
            if t.execute("DELETE FROM memories WHERE landscape = ? AND id = ?", [landscape, id])? == 0 {
                return Err(Error::NotFound);
            }
            crate::audit::beside(t, landscape, "memory.deleted", "memory", id, time)?;
            // most have nothing to do with it, and needn't be read for that
            let some: Vec<String> = rows(t, landscape)?.into_iter().filter(|r| r.contains(id)).collect();
            let again: Vec<Memory> = read(&some)?.into_iter().filter(|r| r.replaced_by.as_deref() == Some(id)).map(|r| Memory { replaced_by: None, updated: time.max(r.updated + 1), ..r }).collect();
            again.iter().try_for_each(|r| keep(t, landscape, user, r))?;
            Ok(again)
        })?;
        self.hub.tell(landscape, "memory", json!({ "id": id, "gone": true }), None);
        again.iter().for_each(|r| self.hub.tell(landscape, "memory", json!(r), None));
        Ok(())
    }
}

/// A file with the memories that a server has beside the landscape, as many as a file can have, those that were confirmed last first.
pub(crate) fn into_file(s: &Service, landscape: &str, p: &mut excalidraw_rs::architecture::Project) -> Result<()> {
    p.memories = s.memories(landscape)?;
    p.memories.truncate(memory::MOST_IN_FILE);
    whole(&mut p.memories);
    // what a session made is only known here
    p.memories.iter_mut().for_each(|r| r.session = None);
    Ok(())
}

// ------------------------------------------------------------------------- over HTTP

pub fn api_routes() -> Router<App> {
    Router::new()
        .route("/landscapes/{l}/memories", get(list).post(add))
        .route("/landscapes/{l}/memories/{m}", patch(change).delete(remove))
        .route("/landscapes/{l}/memories/{m}/confirm", post(confirm))
        .merge(crate::work::api_routes())
}

async fn list(State(s): State<App>, Who(me): Who, Path(l): Path<String>) -> Result<Json<Value>> {
    let l = checked(&l)?;
    apart(move || {
        caller(&s.store.db(), &l, &me.user)?.check(Right::Browse)?;
        Ok(Json(json!({ "memories": s.memories(&l)? })))
    }).await
}

async fn add(State(s): State<App>, Who(me): Who, Path(l): Path<String>, Json(n): Json<NewMemory>) -> Result<(StatusCode, Json<Value>)> {
    let l = checked(&l)?;
    apart(move || {
        let id = n.id.as_deref().map_or_else(|| Ok(new_id()), checked)?;
        let r = s.remember(&l, &me.user, id, &n)?;
        Ok((if r.outcome == Outcome::Similar { StatusCode::OK } else { StatusCode::CREATED }, Json(json!(r))))
    }).await
}

async fn change(State(s): State<App>, Who(me): Who, Path((l, m)): Path<(String, String)>, Json(n): Json<MemoryFields>) -> Result<Json<Value>> {
    let (l, m) = (checked(&l)?, checked(&m)?);
    apart(move || Ok(Json(json!(s.change_memory(&l, &me.user, &m, &n)?)))).await
}

async fn remove(State(s): State<App>, Who(me): Who, Path((l, m)): Path<(String, String)>) -> Result<StatusCode> {
    let (l, m) = (checked(&l)?, checked(&m)?);
    apart(move || s.delete_memory(&l, &me.user, &m)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn confirm(State(s): State<App>, Who(me): Who, Path((l, m)): Path<(String, String)>) -> Result<Json<Value>> {
    let (l, m) = (checked(&l)?, checked(&m)?);
    apart(move || Ok(Json(json!(s.confirm_memory(&l, &me.user, &m)?)))).await
}
