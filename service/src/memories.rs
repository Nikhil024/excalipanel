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

fn all(db: &Connection, landscape: &str) -> Result<Vec<Memory>> {
    let rows: Vec<String> = db.prepare_cached("SELECT record FROM memories WHERE landscape = ? ORDER BY confirmed DESC, id")?.query_map([landscape], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    Ok(rows.iter().map(|r| serde_json::from_str(r)).collect::<std::result::Result<_, _>>()?)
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
    for r in l.iter().filter(|r| memory::trouble(r).is_none() && checked(&r.id).is_ok()).take(MOST as usize) {
        let about = r.about.iter().map(|s| Seen { extra: Map::new(), ..s.clone() }).collect();
        keep(t, landscape, user, &Memory { about, extra: Map::new(), session: None, ..r.clone() })?;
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
        all(&self.store.db(), landscape)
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
        let said = n.about.as_ref().map(|l| m.about(l)).transpose()?;
        let mut told: Vec<Memory> = vec![];
        let out = self.store.all(|t| {
            Self::may_note(t, landscape, user)?;
            let (author, program) = self.told_as(t, user)?;
            let there = all(t, landscape)?;
            let old = n.replaces.as_ref().and_then(|o| there.iter().find(|r| r.id == *o));
            let about = said.clone().unwrap_or_else(|| old.map(|o| o.about.iter().map(|s| m.now().seen(&s.id).unwrap_or_else(|| s.clone())).collect()).unwrap_or_default());
            let session = match &n.session {
                Some(s) => Some(crate::work::noted_in(t, landscape, user, s)?),
                None => None,
            };
            let new = Memory { id: id.clone(), kind: n.kind.or(old.map(|o| o.kind)).unwrap_or_default(), title: title.clone(), text: text.clone(), about, author, program, session, ..Default::default() };
            if let Some(x) = there.iter().find(|r| r.id == id) {
                // only the answer got lost
                let same = (&x.title, &x.text, x.kind) == (&new.title, &new.text, new.kind);
                return if same { Ok(Remembered { outcome: Outcome::New, memory: Some(x.clone()), similar: vec![] }) } else { Err(Error::Conflict("There's a memory with this id already. Change that one, or use another id.".into())) };
            }
            let heard = memory::hear(&there, new, &Meant { replaces: n.replaces.clone(), anyway: n.anyway }, time).map_err(|(_, why)| Error::Bad(why))?;
            Ok(match heard {
                Heard::Near(l) => Remembered { outcome: Outcome::Similar, memory: None, similar: l.iter().map(|s| SimilarMemory { memory: there[s.at].clone(), how: s.how, much: s.much }).collect() },
                Heard::New(r) => {
                    room(t, landscape)?;
                    keep(t, landscape, user, &r)?;
                    told.push(r.clone());
                    Remembered { outcome: Outcome::New, memory: Some(r), similar: vec![] }
                }
                Heard::Confirmed(r) => {
                    keep(t, landscape, user, &r)?;
                    told.push(r.clone());
                    Remembered { outcome: Outcome::Confirmed, memory: Some(r), similar: vec![] }
                }
                Heard::InPlaceOf(r, old) => {
                    room(t, landscape)?;
                    keep(t, landscape, user, &r)?;
                    keep(t, landscape, user, &old)?;
                    told.extend([r.clone(), *old]);
                    Remembered { outcome: Outcome::InPlace, memory: Some(r), similar: vec![] }
                }
            })
        })?;
        if let (Some(s), Some(r), Outcome::New | Outcome::InPlace) = (&n.session, &out.memory, out.outcome) {
            self.noted(landscape, s, r)?;
        }
        told.iter().for_each(|r| self.hub.tell(landscape, "memory", json!(r), None));
        Ok(out)
    }

    pub fn change_memory(&self, landscape: &str, user: &str, id: &str, n: &MemoryFields) -> Result<Memory> {
        Self::may_note(&self.store.db(), landscape, user)?;
        let about = match &n.about {
            Some(l) => {
                // what's gone by now stays what it was called, unless it's left out
                let (m, was) = (self.as_now(landscape)?, self.memory(landscape, id)?);
                let (known, new): (Vec<&String>, Vec<&String>) = l.iter().partition(|o| was.about.iter().any(|s| s.id == **o));
                let mut out: Vec<Seen> = known.into_iter().filter_map(|o| was.about.iter().find(|s| s.id == *o).cloned()).collect();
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
            Ok((r, true))
        })?;
        if other {
            self.hub.tell(landscape, "memory", json!(r), None);
        }
        Ok(r)
    }

    /// Has one be confirmed by whoever asks, with what it's about as that is now.
    pub fn confirm_memories(&self, landscape: &str, user: &str, ids: &[Id]) -> Result<Vec<Memory>> {
        Self::may_note(&self.store.db(), landscape, user)?;
        let (m, time) = (self.as_now(landscape)?, self.now());
        let now = m.now();
        let out = self.store.all(|t| {
            Self::may_note(t, landscape, user)?;
            let by = self.told_as(t, user)?.0;
            let mut out = vec![];
            for id in ids {
                let was = one(t, landscape, id)?.ok_or(Error::NotFound)?;
                if was.replaced_by.is_some() {
                    return Err(Error::Conflict("A newer one took its place. Confirm that one.".into()));
                }
                let r = excalidraw_rs::memory_tools::again(&now, &was, &by, time.max(was.updated + 1));
                keep(t, landscape, user, &r)?;
                out.push(r);
            }
            Ok(out)
        })?;
        out.iter().for_each(|r| self.hub.tell(landscape, "memory", json!(r), None));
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
            let again: Vec<Memory> = all(t, landscape)?.into_iter().filter(|r| r.replaced_by.as_deref() == Some(id)).map(|r| Memory { replaced_by: None, updated: time.max(r.updated + 1), ..r }).collect();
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
    apart(move || Ok(Json(json!(s.confirm_memories(&l, &me.user, &[m])?)))).await
}
