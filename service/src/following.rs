//! What people hear of besides comments: what they follow, reviews, and tasks. Following is by choice, but whoever is in a team follows what's theirs by
//! itself, and can stop it. What was changed is worked out from the changes that the server keeps anyway, once a minute, so that no change takes
//! longer for it. `architecture::following` says what counts. `docs/architecture/releases-and-reviews.md` has the rules.

use crate::api::{App, apart};
use crate::asked::Who;
use crate::comments::WAIT;
use crate::error::{Error, Result, checked};
use crate::keys::hears;
use crate::orgs::{caller, read, word};
use crate::policy::Right;
use crate::sql::{Connection, OptionalExtension, params};
use crate::{Service, new_id};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, put};
use axum::{Json, Router};
use excalidraw_rs::architecture::Id;
use excalidraw_rs::architecture::following::{Followed, News, TOGETHER, is_there, news};
use excalidraw_rs::architecture::shared::{Delta, DraftNews};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// `follows` has what somebody chose, and with `stopped` what they don't want to hear of although it's their team's. `followed` is how far the changes of a
/// landscape were told. `word` of a tiding keeps it from being told twice.
pub const TABLES: &str = "
CREATE TABLE follows (
  user TEXT NOT NULL REFERENCES users ON DELETE CASCADE, landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, what TEXT NOT NULL, item TEXT NOT NULL,
  stopped INTEGER NOT NULL, created INTEGER NOT NULL, PRIMARY KEY (user, landscape, what, item)
) STRICT;
CREATE INDEX follows_of ON follows (landscape, what, item);
CREATE TABLE followed (
  landscape TEXT PRIMARY KEY REFERENCES landscapes ON DELETE CASCADE, seq INTEGER NOT NULL
) STRICT;
CREATE TABLE tidings (
  id TEXT PRIMARY KEY, user TEXT NOT NULL REFERENCES users ON DELETE CASCADE, landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE,
  kind TEXT NOT NULL, what TEXT NOT NULL, item TEXT NOT NULL, name TEXT NOT NULL, text TEXT NOT NULL, by TEXT, made INTEGER NOT NULL, last INTEGER NOT NULL,
  times INTEGER NOT NULL DEFAULT 1, seen INTEGER, mailed INTEGER, word TEXT UNIQUE
) STRICT;
CREATE INDEX tidings_by_user ON tidings (user, last);
CREATE INDEX tidings_of ON tidings (landscape, last);
CREATE INDEX tidings_to_mail ON tidings (last) WHERE mailed IS NULL;
CREATE TABLE tasks (
  thread TEXT PRIMARY KEY REFERENCES threads ON DELETE CASCADE, user TEXT REFERENCES users ON DELETE SET NULL, day TEXT, by TEXT NOT NULL, created INTEGER NOT NULL
) STRICT;
CREATE INDEX tasks_of ON tasks (user, day);
";

const DAY: i64 = 24 * 60 * 60 * 1000;
/// How long somebody finds what they were told.
const KEPT: i64 = 90 * DAY;
/// How much somebody can follow in one landscape by choice.
const MOST: i64 = 1000;
/// If more than this of what somebody follows is changed at once, they hear of it as one thing.
const AT_ONCE: usize = 20;

/// Something to be told.
pub(crate) struct Tidings<'a> {
    pub landscape: &'a str,
    pub kind: &'a str,
    /// What it's about, as `Followed` has it, or `task`.
    pub what: &'a str,
    pub item: &'a str,
    pub name: &'a str,
    pub text: &'a str,
}

/// Which of the mails somebody can have a kind belongs to.
fn mail_of(kind: &str) -> &'static str {
    match kind.split('-').next() {
        Some("review" | "proposal") => "reviews",
        Some("task") => "tasks",
        _ => "following",
    }
}

fn short(s: &str, most: usize) -> String {
    let s: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() > most { format!("{}…", s.chars().take(most - 1).collect::<String>()) } else { s }
}

/// Tells people of something, each of them once, and nobody of what they did themselves. A program has nobody to tell.
pub(crate) fn tell(t: &Connection, x: &Tidings, to: Vec<Id>, by: Option<&str>, now: i64) -> Result<()> {
    let own = by.map(|b| hears(t, b)).transpose()?.flatten();
    let mut told: BTreeSet<Id> = BTreeSet::new();
    for u in to {
        let Some(u) = hears(t, &u)? else { continue };
        if Some(&u) == own.as_ref() || !told.insert(u.clone()) || caller(t, x.landscape, &u).is_err() {
            continue;
        }
        put_one(t, x, &u, by, now, None)?;
    }
    Ok(())
}

fn put_one(t: &Connection, x: &Tidings, user: &str, by: Option<&str>, now: i64, word: Option<&str>) -> Result<()> {
    let q = "INSERT OR IGNORE INTO tidings (id, user, landscape, kind, what, item, name, text, by, made, last, word) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?10, ?11)";
    t.prepare_cached(q)?.execute(params![new_id(), user, x.landscape, x.kind, x.what, x.item, short(x.name, 200), short(x.text, 500), by, now, word])?;
    Ok(())
}

/// Something isn't asked of somebody any more, or they did it.
pub(crate) fn take_back(t: &Connection, user: &str, landscape: &str, kind: &str, item: &str) -> Result<()> {
    t.execute("DELETE FROM tidings WHERE user = ? AND landscape = ? AND kind = ? AND item = ? AND seen IS NULL", [user, landscape, kind, item])?;
    Ok(())
}

/// Who was told something right now, so that it's there at once if they have the landscape open.
pub(crate) fn just_told(t: &Connection, landscape: &str, now: i64) -> Result<Vec<Id>> {
    let mut q = t.prepare_cached("SELECT DISTINCT user FROM tidings WHERE landscape = ? AND last = ?")?;
    Ok(q.query_map(params![landscape, now], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
}

/// Those who chose to follow something, or all of the landscape, and didn't stop it for this.
pub(crate) fn followers(t: &Connection, landscape: &str, what: &str, item: &str) -> Result<Vec<Id>> {
    let q = "SELECT DISTINCT f.user FROM follows f WHERE f.landscape = ?1 AND f.stopped = 0 AND (f.what = ?2 AND f.item = ?3 OR f.what = 'landscape')
        AND NOT EXISTS (SELECT 1 FROM follows x WHERE x.user = f.user AND x.landscape = f.landscape AND x.what = ?2 AND x.item = ?3 AND x.stopped <> 0)";
    Ok(t.prepare_cached(q)?.query_map([landscape, what, item], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
}

/// Who, whether they stopped it, and since when.
type Choice = (Id, bool, i64);
/// An address, and what's told there: the ids, what it says and in which landscape.
type Waiting = (String, Vec<(Id, String, Id)>);

/// Who hears of what in a landscape.
struct Hearing {
    /// By what it's about.
    chosen: BTreeMap<(Followed, Id), Vec<Choice>>,
    /// The people of each team.
    teams: BTreeMap<Id, Vec<Id>>,
}

impl Hearing {
    fn of(t: &Connection, landscape: &str) -> Result<Hearing> {
        let mut h = Hearing { chosen: BTreeMap::new(), teams: BTreeMap::new() };
        let mut q = t.prepare_cached("SELECT what, item, user, stopped, created FROM follows WHERE landscape = ?")?;
        for r in q.query_map([landscape], |r| Ok((read::<Followed>(r.get(0)?)?, r.get::<_, Id>(1)?, r.get::<_, Id>(2)?, r.get::<_, bool>(3)?, r.get::<_, i64>(4)?)))? {
            let (what, item, user, stopped, since) = r?;
            h.chosen.entry((what, item)).or_default().push((user, stopped, since));
        }
        let mut q = t.prepare_cached("SELECT x.id, m.user FROM landscapes l JOIN teams x ON x.organization = l.organization JOIN team_members m ON m.team = x.id WHERE l.id = ?")?;
        for r in q.query_map([landscape], |r| Ok((r.get::<_, Id>(0)?, r.get::<_, Id>(1)?)))? {
            let (team, user) = r?;
            h.teams.entry(team).or_default().push(user);
        }
        Ok(h)
    }

    fn is_empty(&self) -> bool {
        self.chosen.values().flatten().all(|x| x.1) && self.teams.is_empty()
    }

    /// Those that hear of something that was done then, and whether only as a part of the whole landscape.
    fn who(&self, n: &News, time: i64) -> BTreeMap<Id, bool> {
        // what was done before somebody asked for it isn't news to them
        let of = |what, item: &str| self.chosen.get(&(what, item.to_string())).into_iter().flatten().filter(move |x| x.2 <= time);
        let mut out: BTreeMap<Id, bool> = of(Followed::Landscape, "").filter(|x| !x.1).map(|x| (x.0.clone(), true)).collect();
        out.extend(n.teams.iter().filter_map(|t| self.teams.get(t)).flatten().map(|u| (u.clone(), false)));
        if n.what != Followed::Landscape {
            for (u, stopped, _) in of(n.what, &n.item) {
                if *stopped { out.remove(u) } else { out.insert(u.clone(), false) };
            }
        }
        out
    }
}

/// Tells somebody of a change, or adds it to what they were told within the last hour of the same person and the same thing.
fn add(t: &Connection, x: &Tidings, user: &str, by: &str, time: i64) -> Result<()> {
    let q = "SELECT id, kind, text FROM tidings WHERE user = ?1 AND landscape = ?2 AND what = ?3 AND item = ?4 AND by = ?5 AND substr(kind, 1, 5) = 'item-' AND made > ?6 AND made <= ?7 ORDER BY made DESC LIMIT 1";
    let there: Option<(Id, String, String)> = t.prepare_cached(q)?.query_row(params![user, x.landscape, x.what, x.item, by, time - TOGETHER, time], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).optional()?;
    let Some((id, kind, text)) = there else { return put_one(t, x, user, Some(by), time, None) };
    let mut all: Vec<&str> = text.split(',').filter(|f| !f.is_empty()).collect();
    x.text.split(',').filter(|f| !f.is_empty()).for_each(|f| if !all.contains(&f) && all.len() < 12 { all.push(f) });
    // what's new stays new while its maker goes on with it, unless it's gone again
    let kind = if x.kind == "item-changed" { kind.as_str() } else { x.kind };
    t.prepare_cached("UPDATE tidings SET kind = ?, text = ?, name = ?, last = ?, times = times + 1, seen = NULL WHERE id = ?")?.execute(params![kind, all.join(","), short(x.name, 200), time, id])?;
    Ok(())
}

impl Service {
    /// Tells followers of what was changed since the last time. How far it got is kept along with it, so each change is told once, whatever is cut off.
    pub fn tell_followers(&self) -> Result<usize> {
        let q = "SELECT l.id, COALESCE(f.seq, -1), l.seq FROM landscapes l LEFT JOIN followed f ON f.landscape = l.id WHERE l.deleted IS NULL AND (f.seq IS NULL OR f.seq < l.seq)";
        let all: Vec<(Id, i64, i64)> = self.store.db().prepare_cached(q)?.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<rusqlite::Result<_>>()?;
        let mut n = 0;
        for (l, at, now) in all {
            // one that's damaged doesn't keep others from theirs
            match self.tell_followers_of(&l, at, now) {
                Ok(x) => n += x,
                Err(e) => eprintln!("telling followers of {l}: {e}"),
            }
        }
        Ok(n)
    }

    fn tell_followers_of(&self, landscape: &str, at: i64, now: i64) -> Result<usize> {
        let keep = |t: &Connection, seq: i64| t.execute("INSERT INTO followed (landscape, seq) VALUES (?, ?) ON CONFLICT (landscape) DO UPDATE SET seq = excluded.seq", params![landscape, seq]);
        // what was changed before anybody could follow anything isn't news
        if at < 0 || Hearing::of(&self.store.db(), landscape)?.is_empty() {
            keep(&self.store.db(), now)?;
            return Ok(0);
        }
        let m = self.hub.look(landscape, |l| l.project().model.clone())?;
        let (mut at, mut told) = (at, BTreeSet::new());
        loop {
            let rows: Vec<(i64, Option<Id>, i64, String)> = {
                let db = self.store.db();
                let mut q = db.prepare_cached("SELECT seq, user, time, delta FROM changes WHERE landscape = ? AND seq > ? ORDER BY seq LIMIT 100")?;
                q.query_map(params![landscape, at], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?.collect::<rusqlite::Result<_>>()?
            };
            let Some(last) = rows.last().map(|r| r.0) else { break };
            self.store.all(|t| {
                let h = Hearing::of(t, landscape)?;
                let mut may: BTreeMap<Id, bool> = BTreeMap::new();
                for (_, user, time, delta) in &rows {
                    // what the server does by itself is nobody's work
                    let Some(by) = user else { continue };
                    let own = hears(t, by)?;
                    let d: Delta = serde_json::from_str(delta)?;
                    let mut each: BTreeMap<Id, Vec<News>> = BTreeMap::new();
                    let mut whole: BTreeMap<Id, usize> = BTreeMap::new();
                    let proposed = d.drafts.iter().filter_map(|n| match n {
                        DraftNews::Changed(x, c) if !c.is_empty() && excalidraw_rs::architecture::review::private_to(x).is_none() => {
                            Some(News { what: Followed::Proposal, item: x.id.clone(), name: x.name.clone(), how: "changed", fields: vec![], teams: BTreeSet::new() })
                        }
                        _ => None,
                    });
                    for n in news(&m, &d.changes).into_iter().chain(proposed) {
                        for (u, only_as_part) in h.who(&n, *time) {
                            if Some(&u) == own.as_ref() || !*may.entry(u.clone()).or_insert_with(|| caller(t, landscape, &u).is_ok()) {
                                continue;
                            }
                            // that's no change of the landscape yet, and once it's merged it's told
                            if only_as_part && n.what == Followed::Proposal {
                                continue;
                            }
                            // of a whole landscape somebody hears that there was something, and not each bit of it
                            if only_as_part || n.what == Followed::Landscape { *whole.entry(u).or_default() += 1 } else { each.entry(u).or_default().push(n.clone()) }
                        }
                    }
                    for (u, l) in each {
                        if l.len() > AT_ONCE {
                            *whole.entry(u).or_default() += l.len();
                            continue;
                        }
                        for n in l {
                            let what = word(n.what);
                            add(t, &Tidings { landscape, kind: &format!("item-{}", n.how), what: &what, item: &n.item, name: &n.name, text: &n.fields.join(",") }, &u, by, *time)?;
                            told.insert(u.clone());
                        }
                    }
                    for u in whole.into_keys() {
                        add(t, &Tidings { landscape, kind: "item-changed", what: "landscape", item: "", name: &m.landscape.name, text: "" }, &u, by, *time)?;
                        told.insert(u);
                    }
                }
                keep(t, last)?;
                Ok(())
            })?;
            at = last;
        }
        for u in &told {
            self.hub.tell(landscape, "notice", json!({}), Some(u.clone()));
        }
        Ok(told.len())
    }

    /// Reminds people of tasks on their day, once for each day that was set.
    pub fn remind_of_tasks(&self) -> Result<usize> {
        let now = self.now();
        let today = chrono::DateTime::from_timestamp_millis(now).unwrap_or_default().with_timezone(&chrono::Local).format("%Y-%m-%d").to_string();
        let told = self.store.all(|t| {
            let q = "SELECT k.thread, k.user, k.day, h.landscape, h.about, m.text FROM tasks k JOIN threads h ON h.id = k.thread JOIN landscapes l ON l.id = h.landscape LEFT JOIN messages m ON m.id = h.id
                WHERE h.resolved IS NULL AND l.deleted IS NULL AND k.user IS NOT NULL AND k.day IS NOT NULL AND k.day <= ?1
                AND NOT EXISTS (SELECT 1 FROM tidings x WHERE x.word = 'task-due/' || k.thread || '/' || k.day || '/' || k.user) ORDER BY k.day, k.thread LIMIT 500";
            let s = |r: &crate::sql::Row, i: usize| r.get::<_, String>(i);
            let rows = t.prepare_cached(q)?.query_map([&today], |r| Ok((s(r, 0)?, s(r, 1)?, s(r, 2)?, s(r, 3)?, s(r, 4)?, r.get::<_, Option<String>>(5)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
            let mut told = vec![];
            for (thread, user, day, landscape, about, text) in rows {
                if caller(t, &landscape, &user).is_err() {
                    continue;
                }
                let word = format!("task-due/{thread}/{day}/{user}");
                put_one(t, &Tidings { landscape: &landscape, kind: "task-due", what: "task", item: &thread, name: &about, text: &plain(t, &text.unwrap_or_default())? }, &user, None, now, Some(&word))?;
                told.push((landscape, user));
            }
            Ok(told)
        })?;
        for (l, u) in &told {
            self.hub.tell(l, "notice", json!({}), Some(u.clone()));
        }
        Ok(told.len())
    }

    /// Writes to those who want that and didn't see it by themselves. Who may still look is asked at this moment. What was changed waits until the hour is over
    /// in which more of it could come.
    pub fn mail_tidings(&self) -> Result<usize> {
        let now = self.now();
        self.store.all(|t| {
            let q = "SELECT x.id, x.user, x.landscape, l.name, l.organization, x.kind, x.name, x.what, COALESCE(b.name, ''), u.email, u.preferences, x.seen IS NOT NULL FROM tidings x
                JOIN landscapes l ON l.id = x.landscape JOIN users u ON u.id = x.user LEFT JOIN names b ON b.id = x.by
                WHERE x.mailed IS NULL AND (x.last <= ?1 AND substr(x.kind, 1, 5) <> 'item-' OR x.made <= ?2) ORDER BY x.last, x.rowid LIMIT 500";
            let s = |r: &crate::sql::Row, i: usize| r.get::<_, String>(i);
            let due = t.prepare_cached(q)?.query_map([now - WAIT, now - TOGETHER], |r| Ok(((s(r, 0)?, s(r, 1)?, s(r, 2)?, s(r, 3)?, s(r, 4)?), (s(r, 5)?, s(r, 6)?, s(r, 7)?, s(r, 8)?), (s(r, 9)?, s(r, 10)?, r.get::<_, bool>(11)?))))?.collect::<rusqlite::Result<Vec<_>>>()?;
            // what one person hears at once is one mail
            let mut all: BTreeMap<(Id, Id, String), Waiting> = BTreeMap::new();
            for ((id, user, landscape, within, organization), (kind, name, what, by), (email, preferences, seen)) in due {
                t.execute("UPDATE tidings SET mailed = ? WHERE id = ?", params![now, id])?;
                let wants = serde_json::from_str::<Value>(&preferences).unwrap_or_default()["mails"][mail_of(&kind)] == true;
                if seen || !wants || !self.has_mail() || email.is_empty() || caller(t, &landscape, &user).is_err() {
                    continue;
                }
                let line = sentence(&kind, &what, &by, &name, &within);
                all.entry((organization, user, mail_of(&kind).into())).or_insert_with(|| (email, vec![])).1.push((id, line, landscape));
            }
            for ((organization, user, _), (to, lines)) in &all {
                let at = self.address_of(t, organization)?;
                // one landscape has its own address in it, and its mail is taken back if somebody can't look at it any more
                let mut by: BTreeMap<&Id, Vec<&(Id, String, Id)>> = BTreeMap::new();
                lines.iter().for_each(|l| by.entry(&l.2).or_default().push(l));
                for (landscape, l) in by {
                    let subject = if let [one] = &l[..] { one.1.trim_end_matches('.').to_string() } else { format!("{} things for you in Excalipanel", l.len()) };
                    let text: String = l.iter().take(50).map(|x| format!("{}\n", x.1)).collect();
                    let text = format!("{text}\nLook at it in Excalipanel, or here:\n{at}/landscapes/{landscape}\n\nYou can turn off these mails in your account, or where they're listed in the app.\n");
                    crate::mail::put(t, &format!("comment/{organization}/{user}/{landscape}/{}", l[0].0), &crate::mail::Mail { to: to.clone(), subject, text }, now)?;
                }
            }
            Ok(all.len())
        })
    }

    /// Forgets what was told long ago.
    pub fn forget_tidings(&self) -> Result<usize> {
        // a task that's still open isn't reminded of once more, so those stay as long as the task
        let q = "DELETE FROM tidings WHERE last < ? AND NOT (kind = 'task-due' AND item IN (SELECT thread FROM tasks))";
        Ok(self.store.db().execute(q, [self.now() - KEPT])?)
    }

    /// What somebody follows in a landscape by choice, and what they stopped. What's their team's isn't in it.
    pub fn follows(&self, landscape: &str, user: &str) -> Result<Vec<Value>> {
        let db = self.store.db();
        caller(&db, landscape, user)?;
        let mut q = db.prepare_cached("SELECT what, item, stopped FROM follows WHERE user = ? AND landscape = ? ORDER BY what, item")?;
        Ok(q.query_map([user, landscape], |r| Ok(json!({ "what": r.get::<_, String>(0)?, "item": r.get::<_, String>(1)?, "stopped": r.get::<_, bool>(2)? })))?.collect::<rusqlite::Result<_>>()?)
    }

    /// Has somebody follow something, not hear of it although it's their team's, or neither.
    pub fn follow(&self, landscape: &str, user: &str, what: Followed, item: &str, how: How) -> Result<()> {
        let there = how == How::Usual || self.hub.look(landscape, |l| match what {
            Followed::Proposal => l.project_for(user).drafts.iter().any(|d| d.id == item),
            what => is_there(&l.project().model, what, item),
        })?;
        let now = self.now();
        self.store.all(|t| {
            caller(t, landscape, user)?.check(Right::Browse)?;
            if hears(t, user)?.as_deref() != Some(user) {
                return Err(Error::NotAllowed("Only people follow something.".into()));
            }
            if !there {
                return Err(Error::NotFound);
            }
            t.execute("DELETE FROM follows WHERE user = ? AND landscape = ? AND what = ? AND item = ?", params![user, landscape, word(what), item])?;
            if how != How::Usual {
                let n: i64 = t.query_row("SELECT count(*) FROM follows WHERE user = ? AND landscape = ?", [user, landscape], |r| r.get(0))?;
                if n >= MOST {
                    return Err(Error::Conflict(format!("{MOST} things are the most that can be followed in a landscape. Follow all of it instead.")));
                }
                t.execute("INSERT INTO follows (user, landscape, what, item, stopped, created) VALUES (?, ?, ?, ?, ?, ?)", params![user, landscape, word(what), item, how == How::Stopped, now])?;
            }
            // what's changed from now on is told, also if nobody has looked at this landscape for that yet
            t.execute("INSERT INTO followed (landscape, seq) SELECT id, seq FROM landscapes WHERE id = ? ON CONFLICT (landscape) DO NOTHING", [landscape])?;
            Ok(())
        })
    }

    /// What somebody was told lately, the last one first. What they may not look at any more isn't in it.
    pub fn tidings(&self, user: &str) -> Result<Vec<Tiding>> {
        let db = self.store.db();
        let q = "SELECT x.id, x.landscape, l.name, x.kind, x.what, x.item, x.name, x.text, COALESCE(b.name, ''), x.last, x.times, x.seen IS NOT NULL FROM tidings x JOIN landscapes l ON l.id = x.landscape
            LEFT JOIN names b ON b.id = x.by WHERE x.user = ? ORDER BY x.last DESC, x.rowid DESC LIMIT 500";
        let all: Vec<Tiding> = db.prepare_cached(q)?.query_map([user], |r| {
            let (what, item): (String, Id) = (r.get(4)?, r.get(5)?);
            Ok(Tiding {
                id: r.get(0)?, landscape: r.get(1)?, within: r.get(2)?, kind: r.get(3)?, thread: if what == "task" { item.clone() } else { Id::new() }, what, item, about: r.get(6)?, text: r.get(7)?, by: r.get(8)?, time: r.get(9)?,
                times: r.get(10)?, seen: r.get(11)?,
            })
        })?.collect::<rusqlite::Result<_>>()?;
        let mut may: BTreeMap<Id, bool> = BTreeMap::new();
        Ok(all.into_iter().filter(|x| *may.entry(x.landscape.clone()).or_insert_with(|| caller(&db, &x.landscape, user).is_ok())).collect())
    }

    /// Has one be seen, or all that somebody was shown.
    pub fn seen_tidings(&self, user: &str, one: Option<&str>) -> Result<()> {
        let shown: BTreeSet<Id> = self.tidings(user)?.into_iter().filter(|x| !x.seen && one.is_none_or(|o| x.id == o || !x.thread.is_empty() && x.thread == o)).map(|x| x.id).collect();
        let now = self.now();
        self.store.all(|t| {
            for id in &shown {
                t.prepare_cached("UPDATE tidings SET seen = ? WHERE id = ? AND user = ?")?.execute(params![now, id, user])?;
            }
            Ok(())
        })
    }
}

/// A text of a comment without ids of people in it.
pub(crate) fn plain(t: &Connection, text: &str) -> Result<String> {
    let mut q = t.prepare_cached("SELECT name FROM names WHERE id = ?")?;
    Ok(excalidraw_rs::architecture::talk::with_names(text, |u| q.query_row([u], |r| r.get(0)).ok()))
}

/// What a mail says of one. Names are such as can't lead anywhere, and nothing else of the landscape is in it.
fn sentence(kind: &str, what: &str, by: &str, name: &str, within: &str) -> String {
    let [by, name, within] = [by, name, within].map(crate::mail::name);
    let by = if by.is_empty() { "Somebody".into() } else { by };
    match kind {
        "review-asked" => format!("{by} asks you to look at the proposal {name} in {within}."),
        "review-approved" => format!("{by} approved the proposal {name} in {within}."),
        "review-changes" => format!("{by} asked for changes to the proposal {name} in {within}."),
        "review-comment" => format!("{by} said something about the proposal {name} in {within}."),
        "proposal-ready" => format!("The proposal {name} in {within} is ready for review."),
        "proposal-merged" => format!("{by} merged the proposal {name} in {within}."),
        "proposal-closed" => format!("{by} closed the proposal {name} in {within}."),
        "task-given" => format!("{by} gave you a task about {name} in {within}."),
        "task-due" => format!("A task about {name} in {within} is due."),
        "task-done" => format!("{by} did a task about {name} in {within}."),
        "item-added" => format!("{by} added {name} in {within}."),
        "item-removed" => format!("{by} removed {name} in {within}."),
        _ if what == "landscape" => format!("{by} changed {within}."),
        _ => format!("{by} changed {name} in {within}."),
    }
}

/// Something for somebody to look at that isn't about a comment. It has the fields of a notice, and more.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tiding {
    pub id: Id,
    pub landscape: Id,
    pub within: String,
    /// The comment that a task is of. Else it's empty.
    pub thread: Id,
    pub kind: String,
    pub what: String,
    pub item: Id,
    pub about: String,
    pub text: String,
    pub by: String,
    pub time: i64,
    /// How many edits that was.
    pub times: i64,
    pub seen: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum How {
    Following,
    /// Not even if it's their team's.
    Stopped,
    /// Only if it's their team's.
    Usual,
}

// ------------------------------------------------------------------------- over HTTP

pub fn routes() -> Router<App> {
    Router::new().route("/landscapes/{l}/follows", get(all).put(follow_all)).route("/landscapes/{l}/follows/{w}/{i}", put(follow))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Said {
    how: How,
}

async fn all(State(s): State<App>, Who(me): Who, Path(l): Path<String>) -> Result<Json<Value>> {
    let l = checked(&l)?;
    apart(move || Ok(Json(json!(s.follows(&l, &me.user)?)))).await
}

async fn follow_all(State(s): State<App>, Who(me): Who, Path(l): Path<String>, Json(n): Json<Said>) -> Result<StatusCode> {
    let l = checked(&l)?;
    apart(move || {
        caller(&s.store.db(), &l, &me.user)?;
        s.follow(&l, &me.user, Followed::Landscape, "", n.how)
    }).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn follow(State(s): State<App>, Who(me): Who, Path((l, w, i)): Path<(String, String, String)>, Json(n): Json<Said>) -> Result<StatusCode> {
    let (l, i) = (checked(&l)?, checked(&i)?);
    let what: Followed = serde_json::from_value(json!(w)).map_err(|_| Error::NotFound)?;
    if what == Followed::Landscape {
        return Err(Error::NotFound);
    }
    apart(move || {
        caller(&s.store.db(), &l, &me.user)?;
        s.follow(&l, &me.user, what, &i, n.how)
    }).await?;
    Ok(StatusCode::NO_CONTENT)
}
