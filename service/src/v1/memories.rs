//! What people and programs note beside a landscape, and sessions of agents that work on it. For agents and hooks that don't speak MCP.

use super::{Answer, Call, Operation, op};
use crate::error::{Error, Result, checked};
use crate::keys::{Level, Meter};
use crate::memories::{MemoryFields, NewMemory, Outcome, Remembered};
use crate::policy::Right;
use axum::http::Method;
use excalidraw_rs::architecture::Id;
use excalidraw_rs::architecture::memory::{self, Memory, MemoryKind, State, Wanted};
use excalidraw_rs::architecture::work::{Begins, Ends, Work, WorkState};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// Which memories. Without any of these it's all that no newer one took the place of.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichMemory {
    kind: Option<MemoryKind>,
    /// Those about this object, something in it or something that it's in, by its id.
    object: Option<Id>,
    /// Words that all have to be in it.
    text: Option<String>,
    state: Option<State>,
}

/// What somebody wants to know.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct MemoryQuestion {
    /// In words. It goes by these and not by what they mean.
    question: String,
    /// Only those about this object, something in it or something that it's in, by its id.
    object: Option<Id>,
    /// How many, 50 at most. Without it 10.
    limit: Option<usize>,
}

/// A memory with whether it's to be looked at.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct LandscapeMemory {
    #[serde(flatten)]
    memory: Memory,
    /// Why it's to be looked at again. Missing if it isn't.
    #[serde(skip_serializing_if = "Option::is_none")]
    look: Option<String>,
}

/// The ones that come closest, the closest first.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct RecalledMemories {
    memories: Vec<LandscapeMemory>,
}

/// Which sessions. Without any of these it's all of them, the last one first.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichWork {
    state: Option<WorkState>,
    /// Those on this object or something in it, by its id.
    object: Option<Id>,
}

/// A session that begins.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct NewWork {
    /// Up to 64 letters, digits, - and _. With one of your own, asking again begins no other one.
    #[serde(default)]
    id: Option<Id>,
    #[serde(flatten)]
    begins: Begins,
}

/// What one has to know for a task.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct TaskBriefing {
    /// The same as a page of Markdown, for an agent.
    page: String,
    /// What it's about, with who owns each and where its code is.
    objects: Vec<Value>,
    /// Whether the objects were only found by the words of the task.
    found_by_words: bool,
    decisions: Vec<Value>,
    rules: Vec<Value>,
    memories: Vec<Value>,
    /// Sessions of others that are on the same just now.
    others: Vec<Value>,
}

/// A session that began, with what to know for it.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct WorkBegun {
    session: Work,
    briefing: TaskBriefing,
}

/// Which file is about to be changed.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct GuardedFile {
    /// From the top of the repository on.
    path: String,
    /// The name, the address or the id of the repository. Only needed if there are several.
    repository: Option<String>,
    /// Your own session, which isn't told of.
    session: Option<Id>,
}

/// What holds for a file.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct FileGuard {
    path: String,
    repository: Option<Id>,
    /// The objects that it belongs to.
    objects: Vec<Value>,
    owners: Vec<String>,
    /// The rules for the file and for what it belongs to, by their ids. Those about code can be checked where the file is.
    rules: BTreeMap<Id, Value>,
    others: Vec<Value>,
    memories: Vec<Value>,
}

fn id(c: &Call) -> Result<Id> {
    c.id("landscape")
}

fn with_look(c: &Call, l: &str, all: Vec<Memory>) -> Result<Vec<LandscapeMemory>> {
    let (m, time) = (c.s.as_now(l)?, c.s.now());
    let now = m.now();
    Ok(all.into_iter().map(|r| { let look = now.look(&r, time); LandscapeMemory { look: look.is_needed().then(|| look.told(&r)), memory: r } }).collect())
}

fn list(c: &Call) -> Result<Answer> {
    let (l, w) = (id(c)?, c.query::<WhichMemory>()?);
    c.may(&l, Right::Browse)?;
    let (m, all, time) = (c.s.as_now(&l)?, c.s.memories(&l)?, c.s.now());
    let wanted = Wanted { text: w.text.unwrap_or_default(), kind: w.kind, object: w.object, state: w.state.unwrap_or_default() };
    let now = m.now();
    c.page(wanted.of(&m.model, &now, &all, time).into_iter().map(|i| {
        let (r, look) = (&all[i], now.look(&all[i], time));
        // those that were confirmed last come first
        (format!("{:020}\n{}", i64::MAX - r.confirmed.max(0), r.id), LandscapeMemory { look: look.is_needed().then(|| look.told(r)), memory: r.clone() })
    }))
}

fn recall(c: &Call) -> Result<Answer> {
    let (l, q) = (id(c)?, c.query::<MemoryQuestion>()?);
    c.may(&l, Right::Browse)?;
    if q.question.trim().is_empty() {
        return Err(Error::Bad("Say what you want to know.".into()));
    }
    let (m, all, time) = (c.s.as_now(&l)?, c.s.memories(&l)?, c.s.now());
    let found = memory::recall(&m.model, &m.now(), &all, &q.question, q.object.as_deref(), time, q.limit.unwrap_or(10).clamp(1, 50));
    Answer::json(RecalledMemories { memories: with_look(c, &l, found.iter().map(|f| all[f.at].clone()).collect())? })
}

fn add(c: &Call) -> Result<Answer> {
    let (l, n) = (id(c)?, c.body::<NewMemory>()?);
    let own = match &n.id {
        Some(i) => checked(i).map_err(|_| Error::Bad("An id has up to 64 letters, digits, - and _.".into()))?,
        None => c.new_id(),
    };
    let r = c.s.remember(&l, &c.key.id, own, &n)?;
    if r.outcome == Outcome::Similar { Answer::json(r) } else { Answer::made(r) }
}

fn begun(c: &Call) -> Result<Answer> {
    let (l, n) = (id(c)?, c.body::<NewWork>()?);
    let own = if n.id.is_some() { crate::work::id_of(n.id.as_deref())? } else { c.new_id() };
    let w = c.s.begin_work(&l, &c.key.id, own, &n.begins)?;
    let by_words = n.begins.objects.is_empty() && n.begins.files.is_empty();
    let briefing = c.s.briefing(&l, &c.key.id, &w, by_words)?;
    Answer::made(serde_json::json!({ "session": w, "briefing": briefing }))
}

fn sessions(c: &Call) -> Result<Answer> {
    let (l, w) = (id(c)?, c.query::<WhichWork>()?);
    c.may(&l, Right::Browse)?;
    let all = c.s.work(&l, &c.key.id)?;
    let (m, _) = c.look(&l, |p| Ok(p.model.clone()))?;
    let fits = |x: &Work| w.state.is_none_or(|s| x.state == s) && w.object.as_ref().is_none_or(|o| x.objects.iter().any(|y| m.is_within(&y.id, o)));
    c.page(all.into_iter().filter(fits).map(|x| (format!("{:020}\n{}", i64::MAX - x.begun.max(0), x.id), x)))
}

pub fn operations() -> Vec<Operation> {
    vec![
        op(Method::GET, "/landscapes/{landscape}/memories", "memories.list", "Lists what people and programs noted, what was confirmed last first").query::<WhichMemory>().lists::<LandscapeMemory>().does(list),
        op(Method::GET, "/landscapes/{landscape}/memories/{memory}", "memories.get", "Gives a memory").gives::<LandscapeMemory>().does(|c| {
            let l = id(c)?;
            c.may(&l, Right::Browse)?;
            let r = c.s.memory(&l, &c.id("memory")?)?;
            with_look(c, &l, vec![r])?.pop().ok_or(Error::NotFound).and_then(Answer::json)
        }),
        op(Method::POST, "/landscapes/{landscape}/memories", "memories.create", "Notes something, confirms the same that's there, or takes the place of an older one. If there are some like it, nothing is kept and they're told").beside()
            .body::<NewMemory>().gives::<Remembered>().does(add),
        op(Method::PATCH, "/landscapes/{landscape}/memories/{memory}", "memories.update", "Changes how a memory is written").beside().body::<MemoryFields>().gives::<Memory>()
            .does(|c| Answer::json(c.s.change_memory(&id(c)?, &c.key.id, &c.id("memory")?, &c.body()?)?)),
        op(Method::DELETE, "/landscapes/{landscape}/memories/{memory}", "memories.delete", "Deletes a memory. Those that it took the place of count again").beside()
            .does(|c| c.s.delete_memory(&id(c)?, &c.key.id, &c.id("memory")?).map(|()| Answer::Nothing)),
        op(Method::POST, "/landscapes/{landscape}/memories/{memory}/confirm", "memories.confirm", "Says that a memory is still right").beside().gives::<Memory>()
            .does(|c| c.s.confirm_memories(&id(c)?, &c.key.id, &[c.id("memory")?])?.pop().ok_or(Error::NotFound).and_then(Answer::json)),
        op(Method::GET, "/landscapes/{landscape}/memory-answers", "memories.recall", "Finds the memories that come closest to a question by their words").query::<MemoryQuestion>().gives::<RecalledMemories>().does(recall),
        op(Method::GET, "/landscapes/{landscape}/work-sessions", "work.list", "Lists the sessions of agents, the last one first").query::<WhichWork>().lists::<Work>().does(sessions),
        op(Method::POST, "/landscapes/{landscape}/work-sessions", "work.begin", "Says what an agent is about to do and where, and gives it what to know for that").beside().body::<NewWork>().gives::<WorkBegun>().does(begun),
        op(Method::POST, "/landscapes/{landscape}/work-sessions/{session}/beat", "work.beat", "Says that an agent is still at it. It ends by itself after 30 minutes without").beside().gives::<Work>()
            .does(|c| Answer::json(c.s.beat_work(&id(c)?, &c.key.id, &c.id("session")?)?)),
        op(Method::POST, "/landscapes/{landscape}/work-sessions/{session}/finish", "work.finish", "Ends a session, with what came of it and what's left to do").beside().body::<Ends>().gives::<Work>()
            .does(|c| Answer::json(c.s.finish_work(&id(c)?, &c.key.id, &c.id("session")?, &c.body()?)?)),
        // it only looks, but a task can be long and have many files
        op(Method::POST, "/landscapes/{landscape}/briefing", "work.brief", "Gives what one has to know for a task: objects, owners, decisions, rules, memories and who else works there. It changes nothing").needs(Level::Read).counts_as(Meter::Read).beside()
            .body::<Begins>().gives::<TaskBriefing>().does(|c| {
                let l = id(c)?;
                c.may(&l, Right::Browse)?;
                Answer::json(c.s.brief_for(&l, &c.key.id, &c.body()?)?)
            }),
        op(Method::GET, "/landscapes/{landscape}/guard", "work.guard", "Gives what holds for a file before it's changed: rules, who works there and memories").query::<GuardedFile>().gives::<FileGuard>().does(|c| {
            let (l, q) = (id(c)?, c.query::<GuardedFile>()?);
            c.may(&l, Right::Browse)?;
            Answer::json(c.s.guard(&l, &c.key.id, &q.path, q.repository.as_deref(), q.session.as_deref())?)
        }),
    ]
}

