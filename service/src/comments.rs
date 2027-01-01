//! What people say about landscapes (N01, N02, N03, N05). It's kept beside them: nothing that's made of a project has any of it, and going
//! back to a version leaves it alone.

use crate::api::{App, apart, on_landscape};
use crate::error::{Error, Result, checked};
use crate::keys::hears;
use crate::orgs::{Caller, caller};
use crate::policy::Right;
use crate::sql::{Connection, OptionalExtension, params};
use crate::{Service, new_id};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, Method, StatusCode};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use excalidraw_rs::architecture::talk::{Anchor, Category, Message, Task, Thread, mentioned, with_names};
use excalidraw_rs::architecture::{Id, Model};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

pub const TABLES: &str = "
CREATE TABLE threads (
  id TEXT PRIMARY KEY, landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, revision INTEGER NOT NULL, anchor TEXT NOT NULL,
  about TEXT NOT NULL, category TEXT NOT NULL, pinned INTEGER NOT NULL DEFAULT 0, created INTEGER NOT NULL, resolved INTEGER, resolved_by TEXT
) STRICT;
CREATE INDEX threads_by_landscape ON threads (landscape, created);
CREATE TABLE messages (
  id TEXT PRIMARY KEY, thread TEXT NOT NULL REFERENCES threads ON DELETE CASCADE, user TEXT NOT NULL REFERENCES users, text TEXT NOT NULL,
  time INTEGER NOT NULL, edited INTEGER
) STRICT;
CREATE INDEX messages_by_thread ON messages (thread, time);
CREATE TABLE notices (
  id TEXT PRIMARY KEY, user TEXT NOT NULL REFERENCES users ON DELETE CASCADE, landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE,
  thread TEXT NOT NULL REFERENCES threads ON DELETE CASCADE, message TEXT NOT NULL, kind TEXT NOT NULL, by TEXT NOT NULL REFERENCES users,
  created INTEGER NOT NULL, seen INTEGER, mailed INTEGER, UNIQUE (user, message, kind)
) STRICT;
CREATE INDEX notices_by_user ON notices (user, created);
CREATE INDEX notices_to_mail ON notices (created) WHERE mailed IS NULL;
";

const LONGEST: usize = 10_000;
const MOST_MESSAGES: i64 = 1000;
const MOST_THREADS: i64 = 20_000;
/// Mail waits this long, so that whoever is there and sees it needs none, and a slip can be mended.
pub const WAIT: i64 = 60 * 1000;

/// Something for somebody to look at.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Notice {
    pub id: Id,
    pub landscape: Id,
    /// What the landscape is called.
    pub within: String,
    pub thread: Id,
    pub about: String,
    /// `mention`, `reply` or `resolved`.
    pub kind: String,
    pub by: String,
    pub text: String,
    pub time: i64,
    pub seen: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Person {
    pub user: Id,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct NewThread {
    /// Made by whoever asks, so that asking again doesn't make another one. The first message has it too.
    pub id: Id,
    pub anchor: Anchor,
    #[serde(default)]
    pub category: Category,
    pub text: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Change {
    pub anchor: Option<Anchor>,
    pub category: Option<Category>,
    pub pinned: Option<bool>,
    pub resolved: Option<bool>,
    /// What the first message says.
    pub text: Option<String>,
    /// Makes a task of it, or null for none.
    #[serde(default, deserialize_with = "there")]
    pub task: Option<Option<NewTask>>,
}

/// Whose a task is, and until when.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields, default)]
pub struct NewTask {
    /// Somebody who may look at the landscape. Without it it's nobody's yet.
    pub to: Option<Id>,
    /// Such as 2027-01-31.
    pub day: Option<String>,
}

/// Tells null from what isn't there at all.
pub(crate) fn there<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(d: D) -> std::result::Result<Option<Option<T>>, D::Error> {
    Option::deserialize(d).map(Some)
}

fn said(text: &str) -> Result<String> {
    let text = text.trim();
    match text.chars().count() {
        0 => Err(Error::Bad("There's nothing in it.".into())),
        n if n > LONGEST => Err(Error::Bad(format!("This is too long. {LONGEST} characters are the most."))),
        _ => Ok(text.chars().filter(|c| !c.is_control() || matches!(c, '\n' | '\t')).collect()),
    }
}

/// What it's on, as people call it. Nothing if that isn't there, which can't be commented on.
fn about(m: &Model, a: &Anchor) -> Option<String> {
    let d = m.diagrams.get(&a.diagram)?;
    match &a.object {
        None => Some(d.name.clone()),
        Some(o) => d.placements.values().any(|p| p.object == *o).then(|| m.objects.get(o).map(|o| o.name.clone()))?,
    }
}

fn read(db: &Connection, landscape: &str, only: Option<&str>) -> Result<Vec<Thread>> {
    let q = "SELECT t.id, t.revision, t.anchor, t.about, t.category, t.pinned, t.resolved, u.name, k.user, COALESCE(w.name, ''), k.day, k.by FROM threads t LEFT JOIN names u ON u.id = t.resolved_by
        LEFT JOIN tasks k ON k.thread = t.id LEFT JOIN names w ON w.id = k.user
        WHERE t.landscape = ?1 AND (?2 IS NULL OR t.id = ?2) ORDER BY t.created, t.id";
    let mut q = db.prepare_cached(q)?;
    let rows = q.query_map(params![landscape, only], |r| {
        let anchor: String = r.get(2)?;
        let category: String = r.get(4)?;
        Ok(Thread {
            id: r.get(0)?, revision: r.get::<_, i64>(1)? as u64, anchor: serde_json::from_str(&anchor).unwrap_or_default(), about: r.get(3)?,
            category: serde_json::from_value(Value::String(category)).unwrap_or_default(), pinned: r.get(5)?, resolved: r.get(6)?, resolved_by: r.get(7)?,
            messages: vec![], people: BTreeMap::new(),
            task: match r.get::<_, Option<Id>>(11)? {
                Some(by) => Some(Task { to: r.get(8)?, name: r.get(9)?, day: r.get(10)?, by }),
                None => None,
            },
        })
    })?;
    let mut all: Vec<Thread> = rows.collect::<rusqlite::Result<_>>()?;
    let at: BTreeMap<Id, usize> = all.iter().enumerate().map(|(i, t)| (t.id.clone(), i)).collect();
    let q = "SELECT m.thread, m.id, m.user, u.name, m.text, m.time, m.edited FROM messages m JOIN threads t ON t.id = m.thread JOIN names u ON u.id = m.user
        WHERE t.landscape = ?1 AND (?2 IS NULL OR t.id = ?2) ORDER BY m.time, m.rowid";
    let mut q = db.prepare_cached(q)?;
    let rows = q.query_map(params![landscape, only], |r| {
        Ok((r.get::<_, String>(0)?, Message { id: r.get(1)?, user: r.get(2)?, name: r.get(3)?, text: r.get(4)?, time: r.get(5)?, edited: r.get(6)? }))
    })?;
    for r in rows {
        let (t, m) = r?;
        if let Some(i) = at.get(&t) {
            all[*i].messages.push(m);
        }
    }
    let mut name = db.prepare_cached("SELECT name FROM names WHERE id = ?")?;
    for t in &mut all {
        for u in t.messages.iter().flat_map(|m| mentioned(&m.text)).collect::<BTreeSet<_>>() {
            if let Some(n) = name.query_row([&u], |r| r.get::<_, String>(0)).optional()? {
                t.people.insert(u, n);
            }
        }
    }
    Ok(all)
}

fn one(db: &Connection, landscape: &str, id: &str) -> Result<Thread> {
    read(db, landscape, Some(id))?.pop().ok_or(Error::NotFound)
}

/// Whoever is mentioned has to be able to look at it. Others are taken out, as they'd never hear of it.
fn only_who_may(db: &Connection, landscape: &str, text: &str) -> Result<String> {
    let mut out = text.to_string();
    for u in mentioned(text) {
        if caller(db, landscape, &u).is_err() || hears(db, &u)?.as_ref() != Some(&u) {
            out = out.replace(&format!("<@{u}>"), "@somebody");
        }
    }
    Ok(out)
}

impl Caller {
    /// What somebody else began is changed by those who may also change the landscape.
    fn may_settle(&self, t: &Thread) -> Result<()> {
        if t.author() == Some(&self.user) || self.may(Right::Change) {
            return Ok(());
        }
        Err(Error::NotAllowed("Only whoever began this, or who may change the landscape, can do that.".into()))
    }

    fn is_admin(&self) -> bool {
        self.may(Right::Manage)
    }
}

/// Has the others hear of it, each of them once for each message.
fn notify(t: &Connection, thread: &Thread, landscape: &str, (by, now): (&str, i64), message: &str, mentions: &[Id], kind: &str) -> Result<Vec<Id>> {
    let known = |u: &Id| caller(t, landscape, u).is_ok();
    let mut all: Vec<(Id, &str)> = mentions.iter().map(|u| (u.clone(), "mention")).collect();
    if kind != "mention" {
        let before = thread.messages.iter().flat_map(|m| mentioned(&m.text));
        all.extend(thread.author().cloned().into_iter().chain(before).map(|u| (u, kind)));
    }
    let mut told: Vec<Id> = vec![];
    for (u, kind) in all {
        // a program reads for itself what's new, and has no mailbox
        let Some(u) = hears(t, &u)? else { continue };
        if u == by || told.contains(&u) || !known(&u) {
            continue;
        }
        let q = "INSERT OR IGNORE INTO notices (id, user, landscape, thread, message, kind, by, created) VALUES (?, ?, ?, ?, ?, ?, ?, ?)";
        if t.execute(q, params![new_id(), u, landscape, thread.id, message, kind, by, now])? > 0 {
            told.push(u);
        }
    }
    Ok(told)
}

/// Takes back what waits to be sent to somebody about landscapes that they may not look at any more.
pub(crate) fn take_back_mail(t: &Connection, organization: &str, user: &str) -> Result<()> {
    // one of these can be about several, and the next one goes by what they may then
    crate::mail::take_back(t, &format!("digest/{organization}/{user}/"))?;
    let keys = format!("comment/{organization}/{user}/");
    let mut q = t.prepare_cached("SELECT key FROM mail WHERE sent IS NULL AND substr(key, 1, length(?1)) = ?1")?;
    let all: Vec<String> = q.query_map([&keys], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    let landscapes: BTreeSet<&str> = all.iter().filter_map(|k| k[keys.len()..].split('/').next()).collect();
    for l in landscapes {
        if caller(t, l, user).is_err() {
            crate::mail::take_back(t, &format!("{keys}{l}/"))?;
        }
    }
    Ok(())
}

/// Has a message say something else. Gives who hears of it.
fn rewrite(t: &Connection, c: &Caller, landscape: &str, was: &Thread, id: &str, text: &str, now: i64) -> Result<Vec<Id>> {
    let m = was.messages.iter().find(|m| m.id == id).ok_or(Error::NotFound)?;
    if m.user != c.user {
        return Err(Error::NotAllowed("Only whoever wrote this can change it.".into()));
    }
    let text = only_who_may(t, landscape, text)?;
    if text == m.text {
        return Ok(vec![]);
    }
    t.execute("UPDATE messages SET text = ?, edited = ? WHERE id = ?", params![text, now, id])?;
    touch(t, &was.id)?;
    // whoever isn't mentioned any more needn't hear of it, and who was already doesn't hear of it twice
    let (before, after) = (mentioned(&m.text), mentioned(&text));
    for u in before.iter().filter(|u| !after.contains(u)) {
        t.execute("DELETE FROM notices WHERE user = ? AND message = ? AND kind = 'mention' AND mailed IS NULL", params![u, id])?;
    }
    let new: Vec<Id> = after.into_iter().filter(|u| !before.contains(u)).collect();
    notify(t, was, landscape, (&c.user, now), id, &new, "mention")
}

/// Makes a task of a comment, changes it, or has it be none.
fn set_task(t: &Connection, landscape: &str, user: &str, was: &Thread, n: Option<&NewTask>, now: i64) -> Result<()> {
    let given = |u: &str| crate::following::take_back(t, u, landscape, "task-given", &was.id);
    let before = was.task.as_ref().and_then(|x| x.to.clone());
    let Some(n) = n else {
        t.execute("DELETE FROM tasks WHERE thread = ?", [&was.id])?;
        return before.as_deref().map_or(Ok(()), given);
    };
    let day = n.day.as_deref().map(|d| excalidraw_rs::architecture::talk::day(d).ok_or_else(|| Error::Bad("The day is written as in 2027-01-31.".into()))).transpose()?;
    if let Some(u) = &n.to
        && before.as_ref() != Some(u)
        && (hears(t, u)?.as_ref() != Some(u) || caller(t, landscape, u).is_err())
    {
        return Err(Error::Bad("Only somebody who may look at this landscape can have a task in it.".into()));
    }
    let q = "INSERT INTO tasks (thread, user, day, by, created) VALUES (?, ?, ?, ?, ?) ON CONFLICT (thread) DO UPDATE SET user = excluded.user, day = excluded.day";
    t.execute(q, params![was.id, n.to, day, user, now])?;
    if n.to != before {
        before.as_deref().map_or(Ok(()), given)?;
        let text = crate::following::plain(t, was.messages.first().map_or("", |m| m.text.as_str()))?;
        let x = crate::following::Tidings { landscape, kind: "task-given", what: "task", item: &was.id, name: &was.about, text: &text };
        crate::following::tell(t, &x, n.to.iter().cloned().collect(), Some(user), now)?;
    }
    Ok(())
}

fn touch(t: &Connection, id: &str) -> Result<()> {
    t.execute("UPDATE threads SET revision = revision + 1 WHERE id = ?", [id])?;
    Ok(())
}

/// Tells webhooks what became of a comment, and of the task that it is. What's about a proposal that only its maker sees isn't told.
fn tell_programs(t: &Connection, landscape: &str, by: &str, was: Option<&Thread>, is: Option<&Thread>, now: i64) -> Result<()> {
    let Some(x) = is.or(was) else { return Ok(()) };
    if was.zip(is).is_some_and(|(a, b)| a.revision == b.revision) {
        return Ok(());
    }
    // those that somebody else sees are in there from the beginning
    let shown = |d: &Id| t.prepare_cached("SELECT 1 FROM proposals WHERE landscape = ? AND draft = ?")?.query_row([landscape, d], |_| Ok(())).optional();
    for d in was.iter().chain(&is).filter_map(|x| x.anchor.draft.as_ref()) {
        if shown(d)?.is_none() {
            return Ok(());
        }
    }
    let names = |s: &str| with_names(s, |u| x.people.get(u).cloned());
    let base = || {
        let v = json!({ "id": x.id, "diagram": x.anchor.diagram, "object": x.anchor.object, "proposal": x.anchor.draft, "about": x.about, "category": x.category, "resolved": x.resolved.is_some(), "messages": x.messages.len() });
        v.as_object().cloned().unwrap_or_default()
    };
    let text = |s: &str| Some(serde_json::Map::from_iter([("text".to_string(), json!(names(s)))]));
    let mut all = vec![];
    let settled = match (was.is_some_and(|w| w.resolved.is_some()), is.is_some_and(|i| i.resolved.is_some())) {
        (false, true) => Some("resolved"),
        (true, false) if is.is_some() => Some("reopened"),
        _ => None,
    };
    let (task, other) = (|x: Option<&Thread>| x.and_then(|x| x.task.clone()), was.and_then(|w| w.task.clone()) != is.and_then(|i| i.task.clone()));
    let (how, what, said) = match (was, is) {
        (None, _) => ("created", "new", x.messages.first().map(|m| m.text.clone())),
        (_, None) => ("deleted", "deleted", None),
        (Some(w), Some(i)) if i.messages.len() > w.messages.len() => ("changed", "answered", i.messages.last().map(|m| m.text.clone())),
        _ => ("changed", settled.unwrap_or("edited"), None),
    };
    // that it's a task now is told as that alone
    if !other || is.is_none() {
        let mut r = base();
        r.insert("what".into(), json!(what));
        all.push((("comment", how), r, said));
    }
    let how = match (task(was), task(is)) {
        (None, None) => None,
        (None, _) => Some(("created", "new")),
        (_, None) => Some(("deleted", "deleted")),
        _ if settled.is_some() => Some(("changed", if settled == Some("resolved") { "done" } else { "reopened" })),
        _ => other.then_some(("changed", "changed")),
    };
    if let (Some((how, what)), Some(k)) = (how, task(is).or(task(was))) {
        let mut r = base();
        r.extend([("what".to_string(), json!(what)), ("to".into(), json!(k.to)), ("name".into(), json!(k.name)), ("day".into(), json!(k.day)), ("done".into(), json!(x.resolved.is_some()))]);
        all.push((("task", how), r, x.messages.first().map(|m| m.text.clone())));
    }
    let tales: Vec<crate::hooks::Tale> = all.iter().map(|(kind, r, s)| crate::hooks::Tale { kind: *kind, id: &x.id, name: &x.about, record: r.clone(), before: None, texts: s.as_deref().and_then(text) }).collect();
    crate::hooks::tell_all(t, landscape, Some(by), &tales, now)
}

impl Service {
    pub fn threads(&self, landscape: &str) -> Result<Vec<Thread>> {
        read(&self.store.db(), landscape, None)
    }

    pub fn thread(&self, landscape: &str, id: &str) -> Result<Thread> {
        one(&self.store.db(), landscape, id)
    }

    /// Who can be mentioned: whoever may look at it. Addresses aren't told.
    pub fn people_of(&self, landscape: &str) -> Result<Vec<Person>> {
        let db = self.store.db();
        let mut q = db.prepare_cached("SELECT u.id, u.name FROM landscapes l JOIN members m ON m.organization = l.organization JOIN users u ON u.id = m.user WHERE l.id = ? ORDER BY u.name, u.id")?;
        let all: Vec<Person> = q.query_map([landscape], |r| Ok(Person { user: r.get(0)?, name: r.get(1)? }))?.collect::<rusqlite::Result<_>>()?;
        Ok(all.into_iter().filter(|p| caller(&db, landscape, &p.user).is_ok()).collect())
    }

    /// Looks at who asks and does it as one, then tells of it whoever has the landscape open, and those that it's about.
    fn with_thread(&self, landscape: &str, user: &str, id: &str, f: impl FnOnce(&Connection, &Caller) -> Result<Vec<Id>>) -> Result<Option<Thread>> {
        let time = self.now();
        let (now, told) = self.store.all(|t| {
            let c = caller(t, landscape, user)?;
            c.check(Right::Comment)?;
            let was = read(t, landscape, Some(id))?.pop();
            let mut told = f(t, &c)?;
            told.extend(crate::following::just_told(t, landscape, time)?);
            let is = read(t, landscape, Some(id))?.pop();
            tell_programs(t, landscape, user, was.as_ref(), is.as_ref(), time)?;
            Ok((is, told))
        })?;
        let data = match &now {
            Some(t) => serde_json::to_value(t)?,
            None => json!({ "id": id, "gone": true }),
        };
        self.hub.tell(landscape, "thread", data, None);
        for u in told {
            self.hub.tell(landscape, "notice", json!({}), Some(u));
        }
        Ok(now)
    }

    fn about(&self, landscape: &str, a: &Anchor) -> Result<String> {
        checked(&a.diagram)?;
        a.draft.iter().chain(&a.object).try_for_each(|i| checked(i).map(drop))?;
        if !a.is_fine() {
            return Err(Error::Bad("This isn't a place on a diagram. On an object, x and y go from 0 to 1 over its box.".into()));
        }
        let found = self.hub.look(landscape, |x| {
            let p = x.project();
            match &a.draft {
                None => about(&p.model, a),
                Some(d) => p.drafts.iter().find(|x| x.id == *d).and_then(|d| about(&d.model, a)),
            }
        })?;
        found.ok_or_else(|| Error::Conflict("What this is about isn't there any more.".into()))
    }

    pub fn add_thread(&self, landscape: &str, user: &str, n: &NewThread) -> Result<Thread> {
        let (id, text, about, now) = (checked(&n.id)?, said(&n.text)?, self.about(landscape, &n.anchor)?, self.now());
        let made = self.with_thread(landscape, user, &id, |t, _| {
            let there: Option<(String, String)> = t.query_row("SELECT t.landscape, m.user FROM threads t JOIN messages m ON m.thread = t.id WHERE t.id = ? AND m.id = t.id", [&id], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
            if let Some((l, by)) = there {
                // only the answer got lost
                return if l == landscape && by == user { Ok(vec![]) } else { Err(Error::Conflict("There's something with this id already.".into())) };
            }
            let count: i64 = t.query_row("SELECT count(*) FROM threads WHERE landscape = ?", [landscape], |r| r.get(0))?;
            if count >= MOST_THREADS {
                return Err(Error::Conflict("There are too many comments here. Delete some first.".into()));
            }
            let text = only_who_may(t, landscape, &text)?;
            let category = serde_json::to_value(n.category)?;
            t.execute(
                "INSERT INTO threads (id, landscape, revision, anchor, about, category, created) VALUES (?, ?, 1, ?, ?, ?, ?)",
                params![id, landscape, serde_json::to_string(&n.anchor)?, about, category.as_str(), now],
            )?;
            t.execute("INSERT INTO messages (id, thread, user, text, time) VALUES (?, ?, ?, ?, ?)", params![id, id, user, text, now])?;
            let thread = one(t, landscape, &id)?;
            notify(t, &thread, landscape, (user, now), &id, &mentioned(&text), "mention")
        })?;
        made.ok_or(Error::NotFound)
    }

    pub fn change_thread(&self, landscape: &str, user: &str, id: &str, n: &Change) -> Result<Thread> {
        let (about, now) = (n.anchor.as_ref().map(|a| self.about(landscape, a)).transpose()?, self.now());
        let text = n.text.as_deref().map(said).transpose()?;
        let made = self.with_thread(landscape, user, id, |t, c| {
            let was = one(t, landscape, id)?;
            let mut told = text.as_deref().map(|x| rewrite(t, c, landscape, &was, id, x, now)).transpose()?.unwrap_or_default();
            if let (Some(a), Some(about)) = (&n.anchor, &about) {
                c.may_settle(&was)?;
                t.execute("UPDATE threads SET anchor = ?, about = ? WHERE id = ?", params![serde_json::to_string(a)?, about, id])?;
            }
            if let Some(k) = n.category {
                c.may_settle(&was)?;
                t.execute("UPDATE threads SET category = ? WHERE id = ?", params![serde_json::to_value(k)?.as_str(), id])?;
            }
            if let Some(p) = n.pinned {
                c.may_settle(&was)?;
                t.execute("UPDATE threads SET pinned = ? WHERE id = ?", params![p, id])?;
            }
            if let Some(k) = &n.task {
                c.may_settle(&was)?;
                set_task(t, landscape, user, &was, k.as_ref(), now)?;
            }
            match n.resolved {
                Some(true) if was.resolved.is_none() => {
                    if let Some(k) = &was.task {
                        let text = crate::following::plain(t, was.messages.first().map_or("", |m| m.text.as_str()))?;
                        let x = crate::following::Tidings { landscape, kind: "task-done", what: "task", item: id, name: &was.about, text: &text };
                        // whoever began it hears that it's resolved already
                        crate::following::tell(t, &x, Some(k.by.clone()).filter(|b| was.author() != Some(b)).into_iter().collect(), Some(user), now)?;
                        if let Some(u) = &k.to {
                            crate::following::take_back(t, u, landscape, "task-given", id)?;
                        }
                    }
                    t.execute("UPDATE threads SET resolved = ?, resolved_by = ? WHERE id = ?", params![now, user, id])?;
                    // once for each time that it's settled
                    told.extend(notify(t, &was, landscape, (user, now), &format!("{id} {now}"), &[], "resolved")?);
                }
                Some(false) if was.resolved.is_some() => {
                    t.execute("UPDATE threads SET resolved = NULL, resolved_by = NULL WHERE id = ?", [id])?;
                    // it isn't true any more, so nobody needs to be told by mail
                    t.execute("DELETE FROM notices WHERE thread = ? AND kind = 'resolved' AND mailed IS NULL", [id])?;
                }
                _ => {}
            }
            touch(t, id)?;
            Ok(told)
        })?;
        made.ok_or(Error::NotFound)
    }

    pub fn delete_thread(&self, landscape: &str, user: &str, id: &str) -> Result<()> {
        self.with_thread(landscape, user, id, |t, c| {
            let was = one(t, landscape, id)?;
            // nobody takes away what somebody else said
            if !c.is_admin() && was.messages.iter().any(|m| m.user != c.user) {
                return Err(Error::NotAllowed("Others answered to this, so only an admin can delete it. You can resolve it.".into()));
            }
            t.execute("DELETE FROM threads WHERE id = ?", [id])?;
            t.execute("DELETE FROM tidings WHERE landscape = ? AND what = 'task' AND item = ?", [landscape, id])?;
            Ok(vec![])
        }).map(drop)
    }

    pub fn answer(&self, landscape: &str, user: &str, thread: &str, id: &str, text: &str) -> Result<Thread> {
        let (id, text, now) = (checked(id)?, said(text)?, self.now());
        let made = self.with_thread(landscape, user, thread, |t, _| {
            let was = one(t, landscape, thread)?;
            let there: Option<(String, String)> = t.query_row("SELECT thread, user FROM messages WHERE id = ?", [&id], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
            if let Some((x, by)) = there {
                return if x == thread && by == user { Ok(vec![]) } else { Err(Error::Conflict("There's something with this id already.".into())) };
            }
            if was.messages.len() as i64 >= MOST_MESSAGES {
                return Err(Error::Conflict("There are too many answers here. Begin a new comment.".into()));
            }
            let text = only_who_may(t, landscape, &text)?;
            t.execute("INSERT INTO messages (id, thread, user, text, time) VALUES (?, ?, ?, ?, ?)", params![id, thread, user, text, now])?;
            touch(t, thread)?;
            notify(t, &was, landscape, (user, now), &id, &mentioned(&text), "reply")
        })?;
        made.ok_or(Error::NotFound)
    }

    pub fn edit_message(&self, landscape: &str, user: &str, thread: &str, id: &str, text: &str) -> Result<Thread> {
        let (text, now) = (said(text)?, self.now());
        let made = self.with_thread(landscape, user, thread, |t, c| {
            rewrite(t, c, landscape, &one(t, landscape, thread)?, id, &text, now)
        })?;
        made.ok_or(Error::NotFound)
    }

    /// Without its first message there's nothing to answer to, so then all of it goes, if it can.
    pub fn delete_message(&self, landscape: &str, user: &str, thread: &str, id: &str) -> Result<()> {
        if thread == id {
            return self.delete_thread(landscape, user, thread);
        }
        self.with_thread(landscape, user, thread, |t, c| {
            let was = one(t, landscape, thread)?;
            let m = was.messages.iter().find(|m| m.id == id).ok_or(Error::NotFound)?;
            if m.user != c.user && !c.is_admin() {
                return Err(Error::NotAllowed("Only whoever wrote this, or an admin, can delete it.".into()));
            }
            t.execute("DELETE FROM messages WHERE id = ?", [id])?;
            t.execute("DELETE FROM notices WHERE message = ?", [id])?;
            touch(t, thread)?;
            Ok(vec![])
        }).map(drop)
    }

    /// What's for somebody to look at, the newest first. What they may not look at any more isn't told.
    pub fn inbox(&self, user: &str) -> Result<Vec<Notice>> {
        let db = self.store.db();
        let q = "SELECT n.id, n.landscape, l.name, n.thread, t.about, n.kind, u.name, m.text, n.created, n.seen IS NOT NULL FROM notices n
            JOIN landscapes l ON l.id = n.landscape JOIN threads t ON t.id = n.thread JOIN names u ON u.id = n.by
            LEFT JOIN messages m ON m.id = CASE n.kind WHEN 'resolved' THEN n.thread ELSE n.message END
            WHERE n.user = ? ORDER BY n.created DESC, n.rowid DESC LIMIT 500";
        let mut q = db.prepare_cached(q)?;
        let all: Vec<Notice> = q.query_map([user], |r| {
            Ok(Notice {
                id: r.get(0)?, landscape: r.get(1)?, within: r.get(2)?, thread: r.get(3)?, about: r.get(4)?, kind: r.get(5)?, by: r.get(6)?,
                text: r.get::<_, Option<String>>(7)?.unwrap_or_default(), time: r.get(8)?, seen: r.get(9)?,
            })
        })?.collect::<rusqlite::Result<_>>()?;
        let mut may: BTreeMap<Id, bool> = BTreeMap::new();
        let mut name = db.prepare_cached("SELECT name FROM names WHERE id = ?")?;
        let mut out = vec![];
        for mut n in all {
            if !*may.entry(n.landscape.clone()).or_insert_with(|| caller(&db, &n.landscape, user).is_ok()) {
                continue;
            }
            n.text = with_names(&n.text, |u| name.query_row([u], |r| r.get(0)).ok());
            out.push(n);
        }
        Ok(out)
    }

    /// `thread` has all of one be seen, and nothing has all there is be.
    pub fn seen(&self, user: &str, thread: Option<&str>) -> Result<()> {
        // only what they were shown. Whoever came by the single sign-on of an organization wasn't shown anything of others
        let (session, only): (Option<String>, Option<Option<Id>>) = crate::request::now().and_then(|r| r.me.get().filter(|m| m.alone).map(|m| (m.session.clone(), m.only.clone()))).unzip();
        let q = "UPDATE notices SET seen = ?1 WHERE user = ?2 AND seen IS NULL AND (?3 IS NULL OR thread = ?3)
            AND (?4 IS NULL OR landscape IN (SELECT l.id FROM landscapes l JOIN proofs p ON p.organization = l.organization WHERE p.session = ?4)
                OR landscape IN (SELECT id FROM landscapes WHERE organization = ?5))";
        self.store.db().execute(q, params![self.now(), user, thread, session, only.flatten()])?;
        Ok(())
    }

    /// Writes to those who weren't there. Who may still look at it is asked at this moment, and not when it was said.
    pub fn mail_notices(&self) -> Result<usize> {
        let now = self.now();
        let mut sent = 0;
        let q = "SELECT n.id, n.user, n.landscape, l.name, l.organization, n.kind, b.name, t.about, u.email, u.preferences, n.seen IS NOT NULL FROM notices n
            JOIN landscapes l ON l.id = n.landscape JOIN threads t ON t.id = n.thread JOIN users u ON u.id = n.user JOIN names b ON b.id = n.by
            WHERE n.mailed IS NULL AND n.created <= ? ORDER BY n.created, n.rowid LIMIT 200";
        self.store.all(|t| {
            let mut q = t.prepare_cached(q)?;
            let s = |r: &crate::sql::Row, i: usize| r.get::<_, String>(i);
            let due = q.query_map([now - WAIT], |r| Ok(((s(r, 0)?, s(r, 1)?, s(r, 2)?, s(r, 3)?, s(r, 4)?), (s(r, 5)?, s(r, 6)?, s(r, 7)?, s(r, 8)?, s(r, 9)?, r.get::<_, bool>(10)?))))?;
            for r in due.collect::<rusqlite::Result<Vec<_>>>()? {
                let ((id, user, landscape, within, organization), (kind, by, about, email, preferences, seen)) = r;
                let wants = serde_json::from_str::<Value>(&preferences).unwrap_or_default()["mail"] != false;
                if !seen && wants && caller(t, &landscape, &user).is_ok() && self.config.mail.is_some() {
                    let [by, within, about] = [by, within, about].map(|n| crate::mail::name(&n));
                    let what = match kind.as_str() {
                        "mention" => format!("{by} mentioned you in a comment on {about} in {within}."),
                        "reply" => format!("{by} answered a comment on {about} in {within}."),
                        _ => format!("{by} resolved a comment on {about} in {within}."),
                    };
                    let text = format!("{what}\n\nLook at it in Excalipanel, or here:\n{}/landscapes/{landscape}\n\nYou can turn off these mails in your account.\n", self.address_of(t, &organization)?);
                    let m = crate::mail::Mail { to: email, subject: what.trim_end_matches('.').into(), text };
                    crate::mail::put(t, &format!("comment/{organization}/{user}/{landscape}/{id}"), &m, now)?;
                    sent += 1;
                }
                t.execute("UPDATE notices SET mailed = ? WHERE id = ?", params![now, id])?;
            }
            Ok(())
        })?;
        Ok(sent)
    }
}

// ------------------------------------------------------------------------- over HTTP

pub fn routes() -> Router<App> {
    Router::new()
        .route("/landscapes/{l}/threads", get(threads).post(add))
        .route("/landscapes/{l}/threads/{t}", patch(change).delete(remove))
        .route("/landscapes/{l}/threads/{t}/messages", post(answer))
        .route("/landscapes/{l}/threads/{t}/messages/{m}", patch(edit).delete(take_back))
        .route("/landscapes/{l}/people", get(people))
        .route("/inbox", get(inbox).post(seen))
}

#[derive(Deserialize)]
struct Said {
    #[serde(default)]
    id: Id,
    text: String,
}

async fn threads(State(s): State<App>, method: Method, headers: HeaderMap, Path(l): Path<String>) -> Result<Json<Value>> {
    on_landscape(&s, &headers, &method, &l, Right::Browse).await?;
    apart(move || Ok(Json(json!(s.threads(&l)?)))).await
}

async fn people(State(s): State<App>, method: Method, headers: HeaderMap, Path(l): Path<String>) -> Result<Json<Value>> {
    on_landscape(&s, &headers, &method, &l, Right::Comment).await?;
    apart(move || Ok(Json(json!(s.people_of(&l)?)))).await
}

async fn add(State(s): State<App>, method: Method, headers: HeaderMap, Path(l): Path<String>, Json(n): Json<NewThread>) -> Result<Json<Thread>> {
    let (me, _) = on_landscape(&s, &headers, &method, &l, Right::Comment).await?;
    apart(move || s.add_thread(&l, &me.user, &n).map(Json)).await
}

async fn change(State(s): State<App>, method: Method, headers: HeaderMap, Path((l, t)): Path<(String, String)>, Json(n): Json<Change>) -> Result<Json<Thread>> {
    let (me, _) = on_landscape(&s, &headers, &method, &l, Right::Comment).await?;
    apart(move || s.change_thread(&l, &me.user, &t, &n).map(Json)).await
}

async fn remove(State(s): State<App>, method: Method, headers: HeaderMap, Path((l, t)): Path<(String, String)>) -> Result<StatusCode> {
    let (me, _) = on_landscape(&s, &headers, &method, &l, Right::Comment).await?;
    apart(move || s.delete_thread(&l, &me.user, &t)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn answer(State(s): State<App>, method: Method, headers: HeaderMap, Path((l, t)): Path<(String, String)>, Json(n): Json<Said>) -> Result<Json<Thread>> {
    let (me, _) = on_landscape(&s, &headers, &method, &l, Right::Comment).await?;
    apart(move || s.answer(&l, &me.user, &t, &n.id, &n.text).map(Json)).await
}

async fn edit(State(s): State<App>, method: Method, headers: HeaderMap, Path((l, t, m)): Path<(String, String, String)>, Json(n): Json<Said>) -> Result<Json<Thread>> {
    let (me, _) = on_landscape(&s, &headers, &method, &l, Right::Comment).await?;
    apart(move || s.edit_message(&l, &me.user, &t, &m, &n.text).map(Json)).await
}

async fn take_back(State(s): State<App>, method: Method, headers: HeaderMap, Path((l, t, m)): Path<(String, String, String)>) -> Result<StatusCode> {
    let (me, _) = on_landscape(&s, &headers, &method, &l, Right::Comment).await?;
    apart(move || s.delete_message(&l, &me.user, &t, &m)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// What's about comments, and with `?all=1` the rest too. Older apps only know the first, and don't ask for more.
async fn inbox(State(s): State<App>, method: Method, headers: HeaderMap, Query(q): Query<crate::api::Asking>) -> Result<Json<Value>> {
    let me = crate::api::me(&s, &headers, &method).await?;
    apart(move || {
        let mut all: Vec<Value> = s.inbox(&me.user)?.into_iter().map(|n| json!(n)).collect();
        if q.contains_key("all") {
            all.extend(s.tidings(&me.user)?.into_iter().map(|n| json!(n)));
            all.sort_by_key(|n| std::cmp::Reverse(n["time"].as_i64()));
            all.truncate(500);
        }
        Ok(Json(all.into()))
    }).await
}

#[derive(Deserialize)]
struct Seen {
    #[serde(default)]
    thread: Option<Id>,
    /// Something that isn't about a comment.
    #[serde(default)]
    tiding: Option<Id>,
    /// Whether whoever asks was shown these at all, which older apps weren't.
    #[serde(default)]
    all: bool,
}

async fn seen(State(s): State<App>, method: Method, headers: HeaderMap, Json(n): Json<Seen>) -> Result<StatusCode> {
    let me = crate::api::me(&s, &headers, &method).await?;
    apart(move || {
        if n.tiding.is_none() {
            s.seen(&me.user, n.thread.as_deref())?;
        }
        if n.all || n.tiding.is_some() {
            s.seen_tidings(&me.user, n.tiding.as_deref().or(n.thread.as_deref()))?;
        }
        Ok(())
    }).await?;
    Ok(StatusCode::NO_CONTENT)
}
