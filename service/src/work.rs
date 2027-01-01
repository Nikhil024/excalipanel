//! Sessions of agents that work on something in a shared landscape: what they said they'd do, whether they're still heard of, and what came of it. They're
//! beside the landscape and in no history of it. `architecture::work` has what holds for them, the same as for a file on somebody's computer.

use crate::api::{App, apart};
use crate::asked::Who;
use crate::error::{Error, Result, checked};
use crate::keys::{hears, people_only};
use crate::orgs::caller;
use crate::policy::Right;
use crate::sql::{Connection, OptionalExtension, params};
use crate::{Service, new_id};
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use excalidraw_rs::architecture::delivery::Named;
use excalidraw_rs::architecture::memory::Memory;
use excalidraw_rs::architecture::work::{self, Around, Begins, Ends, Guarded, MOST_KEPT, MOST_OBJECTS, Work, WorkState};
use excalidraw_rs::architecture::{Id, Project, code};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn all(db: &Connection, landscape: &str) -> Result<Vec<Work>> {
    let rows: Vec<String> = db.prepare_cached("SELECT record FROM work_sessions WHERE landscape = ? ORDER BY begun DESC, id")?.query_map([landscape], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    Ok(rows.iter().map(|r| serde_json::from_str(r)).collect::<std::result::Result<_, _>>()?)
}

fn one(t: &Connection, landscape: &str, id: &str) -> Result<Option<Work>> {
    let r: Option<String> = t.prepare_cached("SELECT record FROM work_sessions WHERE landscape = ? AND id = ?")?.query_row([landscape, id], |r| r.get(0)).optional()?;
    Ok(r.map(|r| serde_json::from_str(&r)).transpose()?)
}

fn keep(t: &Connection, landscape: &str, by: &str, w: &Work) -> Result<()> {
    let q = "INSERT INTO work_sessions (landscape, id, made_by, begun, record) VALUES (?, ?, ?, ?, ?) ON CONFLICT (landscape, id) DO UPDATE SET record = excluded.record";
    t.prepare_cached(q)?.execute(params![landscape, w.id, by, w.begun, serde_json::to_string(w)?])?;
    Ok(())
}

/// One that somebody began. Others aren't told whether there's one.
fn own(t: &Connection, landscape: &str, user: &str, id: &str) -> Result<Work> {
    let r: Option<String> = t.prepare_cached("SELECT record FROM work_sessions WHERE landscape = ? AND id = ? AND made_by = ?")?.query_row([landscape, id, user], |r| r.get(0)).optional()?;
    Ok(serde_json::from_str(&r.ok_or(Error::NotFound)?)?)
}

/// The same if it still goes on.
fn going_on(t: &Connection, landscape: &str, user: &str, id: &str, now: i64) -> Result<Work> {
    let mut l = [own(t, landscape, user, id)?.by_now(now)];
    excalidraw_rs::memory_tools::going_on(&mut l, id).map_err(|e| Error::Conflict(format!("{e}.")))?;
    let [w] = l;
    Ok(w)
}

/// Looks whether a memory can come from a session: it has to be one of whoever says so. It can be over by now.
pub(crate) fn noted_in(t: &Connection, landscape: &str, user: &str, id: &str) -> Result<Id> {
    own(t, landscape, user, id).map(|w| w.id).map_err(|_| Error::Bad("There's no session of yours with this id.".into()))
}

impl Service {
    /// Whom somebody sees private proposals as: themselves, or whoever let an assistant in. A key of the organization sees none.
    pub(crate) fn sees_as(&self, user: &str) -> Result<Id> {
        // a key never made a private one, so its own id stands for nobody
        Ok(hears(&self.store.db(), user)?.unwrap_or_else(|| user.into()))
    }

    /// The proposals that somebody can see, with their names.
    fn proposals_for(&self, landscape: &str, user: &str) -> Result<BTreeMap<Id, String>> {
        let sees = self.sees_as(user)?;
        self.hub.look(landscape, |l| l.project_for(&sees).drafts.iter().map(|d| (d.id.clone(), d.name.clone())).collect())
    }

    fn proposal(&self, landscape: &str, user: &str, id: &Option<Id>) -> Result<Option<Named>> {
        let Some(id) = id else { return Ok(None) };
        let there = self.proposals_for(landscape, user)?;
        there.get(id).map(|n| Some(Named::of(id.clone(), n.clone()))).ok_or_else(|| Error::Bad("There's no proposal with this id.".into()))
    }

    /// All sessions as they are by now, the last one first. A proposal is only told to those who see it, by the name it has now.
    pub fn work(&self, landscape: &str, user: &str) -> Result<Vec<Work>> {
        let now = self.now();
        let mut l: Vec<Work> = all(&self.store.db(), landscape)?.into_iter().map(|w| w.by_now(now)).collect();
        if l.iter().any(|w| w.proposal.is_some()) {
            let there = self.proposals_for(landscape, user)?;
            for w in &mut l {
                w.proposal = w.proposal.take().and_then(|p| Some(Named::of(p.id.clone(), there.get(&p.id)?.clone())));
            }
        }
        Ok(l)
    }

    /// Others only hear that something is new, as not everybody sees the same of it.
    fn tell_of_work(&self, landscape: &str) {
        self.hub.tell(landscape, "work", json!({}), None);
    }

    pub fn begin_work(&self, landscape: &str, user: &str, id: Id, b: &Begins) -> Result<Work> {
        caller(&self.store.db(), landscape, user)?.check(Right::Change)?;
        let model = self.hub.look(landscape, |l| l.project().model.clone())?;
        let proposal = self.proposal(landscape, user, &b.proposal)?;
        let now = self.now();
        // looking at the others and beginning are one, or two could be there alone at the same time
        let w = self.store.all(|t| {
            caller(t, landscape, user)?.check(Right::Change)?;
            let name = self.told_as(t, user)?.0;
            if let Ok(w) = own(t, landscape, user, &id) {
                return Ok(w);
            }
            let there: Vec<Work> = all(t, landscape)?.into_iter().map(|w| w.by_now(now)).collect();
            if there.iter().any(|w| w.id == id) {
                return Err(Error::Conflict("There's a session with this id already.".into()));
            }
            let w = work::begin(&model, &there, b, id.clone(), &name, &name, now).map_err(Error::Conflict)?;
            let w = Work { proposal: proposal.clone(), ..w };
            keep(t, landscape, user, &w)?;
            crate::audit::beside(t, landscape, "work.begun", "session", &w.id, now)?;
            let mut over: Vec<(i64, &Id)> = there.iter().filter(|w| w.state != WorkState::Working).map(|w| (w.ended.unwrap_or(w.beat), &w.id)).collect();
            over.sort();
            for (_, id) in over.iter().take(over.len().saturating_sub(MOST_KEPT)) {
                t.execute("DELETE FROM work_sessions WHERE landscape = ? AND id = ?", [landscape, id])?;
            }
            Ok(w)
        })?;
        self.tell_of_work(landscape);
        Ok(w)
    }

    /// Hears that one still goes on.
    pub fn beat_work(&self, landscape: &str, user: &str, id: &str) -> Result<Work> {
        let now = self.now();
        let w = self.store.all(|t| {
            caller(t, landscape, user)?.check(Right::Change)?;
            let w = Work { beat: now, ..going_on(t, landscape, user, id, now)? };
            keep(t, landscape, user, &w)?;
            Ok(w)
        })?;
        self.tell_of_work(landscape);
        Ok(w)
    }

    /// Ends one, with what came of it. What it says was right is confirmed along with that.
    pub fn finish_work(&self, landscape: &str, user: &str, id: &str, e: &Ends) -> Result<Work> {
        caller(&self.store.db(), landscape, user)?.check(Right::Change)?;
        let m = self.as_now(landscape)?;
        let proposal = self.proposal(landscape, user, &e.proposal)?;
        let (now, memories) = (self.now(), self.memories(landscape)?);
        // both or neither, or it'd be over and said that it isn't
        let (w, right) = self.store.all(|t| {
            caller(t, landscape, user)?.check(Right::Change)?;
            let w = going_on(t, landscape, user, id, now)?;
            let w = work::end(&m.model, &w, e, &memories, proposal.clone(), now).map_err(Error::Bad)?;
            keep(t, landscape, user, &w)?;
            crate::audit::beside(t, landscape, "work.ended", "session", &w.id, now)?;
            Ok((w, self.confirm_along(t, landscape, user, &m, &e.confirmed, now)?))
        })?;
        right.iter().for_each(|r| self.hub.tell(landscape, "memory", json!(r), None));
        self.tell_of_work(landscape);
        Ok(w)
    }

    /// Ends the session of an agent that's gone. Only people do that, as an agent could keep another one from its work by it.
    pub fn end_work(&self, landscape: &str, user: &str, id: &str) -> Result<Work> {
        let now = self.now();
        let w = self.store.all(|t| {
            caller(t, landscape, user)?.check(Right::Change)?;
            people_only(t, user, "Only a person ends the session of somebody else.")?;
            let w = one(t, landscape, id)?.ok_or(Error::NotFound)?.by_now(now);
            if w.state != WorkState::Working {
                return Ok(w);
            }
            let w = Work { state: WorkState::GivenUp, ended: Some(now), ..w };
            keep(t, landscape, user, &w)?;
            crate::audit::beside(t, landscape, "work.ended", "session", &w.id, now)?;
            Ok(w)
        })?;
        self.tell_of_work(landscape);
        let there = self.proposals_for(landscape, user)?;
        let proposal = w.proposal.clone().filter(|p| there.contains_key(&p.id));
        Ok(Work { proposal, ..w })
    }

    /// Has a session know of a memory that came from it.
    pub(crate) fn noted(&self, landscape: &str, session: &str, r: &Memory) -> Result<()> {
        self.store.all(|t| {
            let Some(mut w) = one(t, landscape, session)? else { return Ok(()) };
            if w.memories.len() < MOST_OBJECTS && !w.memories.iter().any(|n| n.id == r.id) {
                w.memories.push(Named::of(r.id.clone(), r.title.clone()));
                keep(t, landscape, "", &w)?;
            }
            Ok(())
        })?;
        self.tell_of_work(landscape);
        Ok(())
    }

    /// What to know for a task, as a page and for programs.
    pub fn briefing(&self, landscape: &str, user: &str, w: &Work, by_words: bool) -> Result<Value> {
        let (m, memories, there, now) = (self.as_now(landscape)?, self.memories(landscape)?, self.work(landscape, user)?, self.now());
        let around = Around { memories: &memories, work: &there };
        let b = work::briefing(&m.model, &m.graph, around, w, by_words, now);
        let mut v = b.told(&m.model, &m.graph, around, now);
        v["page"] = json!(b.page(&m.model, &m.graph, around, now));
        Ok(v)
    }

    /// The same for one that's only thought of.
    pub fn brief_for(&self, landscape: &str, user: &str, b: &Begins) -> Result<Value> {
        let model = self.hub.look(landscape, |l| l.project().model.clone())?;
        let (objects, files, by_words) = work::about(&model, b).map_err(Error::Bad)?;
        if b.task.trim().is_empty() && by_words {
            return Err(Error::Bad("Say what's to be done.".into()));
        }
        let w = Work { task: b.task.clone(), objects: objects.into_iter().map(|o| Named::of(o, "")).collect(), files, ..Default::default() };
        self.briefing(landscape, user, &w, by_words)
    }

    /// What holds for a file before it's changed, with the rules about code whole, so that whoever asks can look at the file with them. Nothing of the
    /// file itself ever comes here.
    pub fn guard(&self, landscape: &str, user: &str, path: &str, repository: Option<&str>, session: Option<&str>) -> Result<Value> {
        let path = code::tidy(path).ok_or_else(|| Error::Bad("The path has to be a file in the repository, such as src/api/main.rs.".into()))?;
        let m = self.as_now(landscape)?;
        let (memories, there, now) = (self.memories(landscape)?, self.work(landscape, user)?, self.now());
        let known = &m.model.landscape.code.repositories;
        let repository = match repository {
            Some(r) => code::repository_named(&m.model, r),
            None => known.keys().next().filter(|_| known.len() == 1).cloned(),
        };
        let around = Around { memories: &memories, work: &there };
        let p = Project { model: m.model.clone(), ..Project::empty("", "") };
        let own: Vec<Id> = session.map(Id::from).into_iter().collect();
        // whoever changes files is still there
        if let Some(s) = session && there.iter().any(|w| w.id == s && w.is_on(now) && now - w.beat > work::BEAT / 2) {
            // it can be a key that only reads, or a session of somebody else, and then it isn't
            let _ = self.beat_work(landscape, user, s);
        }
        let g: Guarded = work::guarded(&p, &m.graph, around, repository.as_deref().unwrap_or_default(), &path, &own, now);
        let at = m.now();
        let m = &m.model;
        Ok(json!({
            "path": path, "repository": repository, "objects": g.objects.iter().map(|o| excalidraw_rs::architecture::brief::row(m, o)).collect::<Vec<_>>(), "owners": g.owners,
            "rules": g.rules.iter().filter_map(|r| Some((r.clone(), json!(m.landscape.rules.get(r)?)))).collect::<BTreeMap<_, _>>(),
            "others": g.claims.iter().map(|i| work::told(m, &there[*i], now)).collect::<Vec<_>>(),
            "memories": g.memories.iter().map(|i| excalidraw_rs::architecture::memory::told(m, &at, &memories[*i], now)).collect::<Vec<_>>(),
        }))
    }
}

pub fn api_routes() -> Router<App> {
    Router::new().route("/landscapes/{l}/work", get(list)).route("/landscapes/{l}/work/{w}/end", post(end))
}

async fn list(State(s): State<App>, Who(me): Who, Path(l): Path<String>) -> Result<Json<Value>> {
    let l = checked(&l)?;
    apart(move || {
        caller(&s.store.db(), &l, &me.user)?.check(Right::Browse)?;
        Ok(Json(json!({ "sessions": s.work(&l, &me.user)? })))
    }).await
}

async fn end(State(s): State<App>, Who(me): Who, Path((l, w)): Path<(String, String)>) -> Result<Json<Value>> {
    let (l, w) = (checked(&l)?, checked(&w)?);
    apart(move || Ok(Json(json!(s.end_work(&l, &me.user, &w)?)))).await
}

/// A new id for a session, for those who don't bring one.
pub(crate) fn id_of(given: Option<&str>) -> Result<Id> {
    given.map_or_else(|| Ok(new_id()), checked)
}
