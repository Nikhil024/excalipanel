//! What was brought where and when. Releases are told by people in the app, by pipelines with a key, and by GitHub and GitLab with webhooks that come
//! in here. They're kept in a table of their own: they're no changes of a landscape, so neither opening nor changing one gets slower by them.
//! What they add up to is worked out by `architecture::delivery`, the same as in the app. `docs/architecture/releases-and-reviews.md` has the rules.

use crate::api::{App, apart};
use crate::asked::Who;
use crate::error::{Error, Result, checked};
use crate::hooks::mac;
use crate::keys::{people_only, reporter};
use crate::orgs::{caller, named, read, settings_of, word};
use crate::policy::Right;
use crate::sql::{Connection, OptionalExtension, Row, params};
use crate::{Service, new_id, print_of};
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use excalidraw_rs::architecture::delivery::{MOST_OBJECTS, Named, Release, ReleaseStatus, ReportedBy, find_environment, find_object, trouble};
use excalidraw_rs::architecture::{Id, Model, Project};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::BTreeSet;

/// `word` is what GitHub and GitLab know one by, so that telling of it again is no other one. `made_by` is who told of it: a person, a key or a webhook.
pub const TABLES: &str = "
CREATE TABLE landscape_releases (
  landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, id TEXT NOT NULL, version TEXT NOT NULL, objects TEXT NOT NULL, environment TEXT NOT NULL,
  environment_name TEXT NOT NULL, status TEXT NOT NULL, time INTEGER NOT NULL, back INTEGER, notes TEXT NOT NULL, author TEXT NOT NULL, source TEXT NOT NULL,
  made_from TEXT NOT NULL, made_from_time INTEGER, url TEXT NOT NULL, made_by TEXT NOT NULL, word TEXT, created INTEGER NOT NULL, updated INTEGER NOT NULL,
  PRIMARY KEY (landscape, id), UNIQUE (landscape, word)
) STRICT;
CREATE INDEX landscape_releases_by_time ON landscape_releases (landscape, time);
CREATE TABLE release_hooks (
  id TEXT PRIMARY KEY, landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, name TEXT NOT NULL, kind TEXT NOT NULL, salt TEXT NOT NULL, print TEXT NOT NULL,
  pattern TEXT NOT NULL, tells TEXT NOT NULL, status TEXT NOT NULL, environment TEXT NOT NULL, objects TEXT NOT NULL, active INTEGER NOT NULL, made_by TEXT NOT NULL,
  created INTEGER NOT NULL, worked INTEGER, trouble TEXT, trouble_time INTEGER
) STRICT;
CREATE INDEX release_hooks_of ON release_hooks (landscape);
";

/// How many are kept of a landscape. Beyond that the oldest go, so that a pipeline that tells of each never comes to a stop.
pub const MOST: i64 = 20_000;
/// How many the app gets at once, the last ones first.
pub const AT_ONCE: usize = 5000;
const MOST_HOOKS: i64 = 50;
/// How much GitHub and GitLab can send. What's told of a release is far less.
const LARGEST: usize = 5 << 20;

/// A time in milliseconds since 1970, or as text such as `2027-01-31T12:00:00Z`, which is what `git` and `date` write.
#[derive(Clone, Debug, PartialEq, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum When {
    Number(i64),
    Text(String),
}

/// Reads the ways in which times are written by the programs that tell of releases.
pub fn time_of(s: &str) -> Option<i64> {
    let s = s.trim();
    let whole = chrono::DateTime::parse_from_rfc3339(s).or_else(|_| chrono::DateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S %z")).map(|t| t.timestamp_millis());
    let utc = |s: &str| ["%Y-%m-%d %H:%M:%S%.f", "%Y-%m-%dT%H:%M:%S%.f"].iter().find_map(|f| chrono::NaiveDateTime::parse_from_str(s, f).ok()).map(|t| t.and_utc().timestamp_millis());
    whole.ok().or_else(|| utc(s.strip_suffix("UTC")?.trim_end())).or_else(|| s.parse::<i64>().ok())
}

impl When {
    pub fn ms(&self) -> Result<i64> {
        match self {
            When::Number(n) => Ok(*n),
            When::Text(s) => time_of(s).ok_or_else(|| Error::Bad(format!("“{}” isn't a time. Write it as in 2027-01-31T12:00:00Z.", s.chars().take(60).collect::<String>()))),
        }
    }
}

/// A release as it's told. What isn't said is as usual: it's live, since now.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct NewRelease {
    /// Up to 64 letters, digits, - and _. With one of your own you can change it later without looking for it.
    pub id: Option<Id>,
    pub version: String,
    /// The systems, apps or stores that it brings: their ids, what programs know them by, or their names. If there are several of a name, say what it's in, as in `Shop / Web`.
    pub objects: Vec<String>,
    /// The id or the name of an environment of the landscape.
    pub environment: String,
    pub status: Option<ReleaseStatus>,
    /// When it went live, failed or began, or for when it's planned.
    pub time: Option<When>,
    /// When it was taken back.
    pub back: Option<When>,
    /// Markdown.
    pub notes: String,
    /// Who it was, if a program tells of what somebody did. Else it's what the key is called.
    pub author: Option<String>,
    pub commit: String,
    /// When the commit was made. Without it there's no telling how long it took from there until it's live.
    pub committed: Option<When>,
    /// Where there's more about it, such as the run of a pipeline.
    pub url: String,
}

/// What to change of one. Without a time, one that's another status now has it since now.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct ReleaseFields {
    pub version: Option<String>,
    pub objects: Option<Vec<String>>,
    pub environment: Option<String>,
    pub status: Option<ReleaseStatus>,
    pub time: Option<When>,
    pub back: Option<When>,
    pub notes: Option<String>,
    pub commit: Option<String>,
    /// Null takes one out that was wrong.
    #[serde(deserialize_with = "crate::comments::there")]
    #[schemars(with = "Option<When>")]
    pub committed: Option<Option<When>>,
    pub url: Option<String>,
}

const FIELDS: &str = "id, version, objects, environment, environment_name, status, time, back, notes, author, source, made_from, made_from_time, url, created, updated";

fn release(r: &Row) -> rusqlite::Result<Release> {
    let objects: String = r.get(2)?;
    Ok(Release {
        id: r.get(0)?, version: r.get(1)?, objects: serde_json::from_str(&objects).unwrap_or_default(), environment: Named::of(r.get::<_, Id>(3)?, r.get::<_, String>(4)?), status: read(r.get(5)?)?, time: r.get(6)?, back: r.get(7)?,
        notes: r.get(8)?, author: r.get(9)?, source: read(r.get(10)?)?, commit: r.get(11)?, committed: r.get(12)?, url: r.get(13)?, created: r.get(14)?, updated: r.get(15)?, extra: Map::new(),
    })
}

fn one(db: &Connection, landscape: &str, id: &str) -> Result<Option<(Release, String)>> {
    let q = format!("SELECT {FIELDS}, made_by FROM landscape_releases WHERE landscape = ? AND id = ?");
    Ok(db.prepare_cached(&q)?.query_row([landscape, id], |r| Ok((release(r)?, r.get(16)?))).optional()?)
}

/// The one that GitHub or GitLab told of by a word.
fn told_as(db: &Connection, landscape: &str, word: &str) -> Result<Option<Id>> {
    Ok(db.prepare_cached("SELECT id FROM landscape_releases WHERE landscape = ? AND word = ?")?.query_row([landscape, word], |r| r.get(0)).optional()?)
}

/// Keeps one as it is, whether it was there or not.
fn keep(t: &Connection, landscape: &str, r: &Release, by: &str, known_by: Option<&str>) -> Result<()> {
    let q = "INSERT INTO landscape_releases (landscape, id, version, objects, environment, environment_name, status, time, back, notes, author, source, made_from, made_from_time, url, made_by, word, created, updated)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) ON CONFLICT (landscape, id) DO UPDATE SET version = excluded.version, objects = excluded.objects, environment = excluded.environment,
        environment_name = excluded.environment_name, status = excluded.status, time = excluded.time, back = excluded.back, notes = excluded.notes, author = excluded.author, made_from = excluded.made_from,
        made_from_time = excluded.made_from_time, url = excluded.url, updated = excluded.updated";
    t.prepare_cached(q)?.execute(params![
        landscape, r.id, r.version, serde_json::to_string(&r.objects)?, r.environment.id, r.environment.name, word(r.status), r.time, r.back, r.notes, r.author, word(r.source), r.commit, r.committed, r.url, by, known_by, r.created, r.updated
    ])?;
    Ok(())
}

/// Lets the oldest go if there are too many.
fn thin(t: &Connection, landscape: &str) -> Result<()> {
    let n: i64 = t.query_row("SELECT count(*) FROM landscape_releases WHERE landscape = ?", [landscape], |r| r.get(0))?;
    if n > MOST {
        let q = "DELETE FROM landscape_releases WHERE landscape = ?1 AND id IN (SELECT id FROM landscape_releases WHERE landscape = ?1 ORDER BY time, id LIMIT ?2)";
        t.execute(q, params![landscape, n - MOST])?;
    }
    Ok(())
}

fn fine(r: &Release, now: i64) -> Result<()> {
    trouble(r, now).map_or(Ok(()), |(_, why)| Err(Error::Bad(why)))
}

fn plain(r: &Release) -> Map<String, Value> {
    serde_json::to_value(r).ok().and_then(|v| v.as_object().cloned()).unwrap_or_default()
}

/// Tells webhooks of one, with how the fields that are others now were.
fn tell_of(t: &Connection, landscape: &str, by: Option<&str>, was: Option<&Release>, is: Option<&Release>, now: i64) -> Result<()> {
    let Some(r) = is.or(was) else { return Ok(()) };
    let how = match (was, is) {
        (None, _) => "created",
        (_, None) => "deleted",
        _ => "changed",
    };
    let before = was.zip(is).map(|(a, b)| {
        let (a, b) = (plain(a), plain(b));
        let keys: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
        keys.into_iter().filter(|k| a.get(*k) != b.get(*k)).map(|k| (k.clone(), a.get(k).cloned().unwrap_or_default())).collect::<Map<_, _>>()
    });
    crate::hooks::tell(t, landscape, by, ("release", how), &r.id, &r.version, plain(r), before, now)
}

/// Whether a text fits a pattern in which a * stands for anything.
pub fn fits(pattern: &str, s: &str) -> bool {
    let (p, s): (Vec<char>, Vec<char>) = (pattern.chars().collect(), s.chars().collect());
    let (mut i, mut j, mut star) = (0, 0, None);
    while j < s.len() {
        if i < p.len() && p[i] == '*' {
            (star, i) = (Some((i, j)), i + 1);
        } else if i < p.len() && p[i] == s[j] {
            (i, j) = (i + 1, j + 1);
        } else if let Some((at, from)) = star {
            // the last star takes one more
            (star, i, j) = (Some((at, from + 1)), at + 1, from + 1);
        } else {
            return false;
        }
    }
    p[i..].iter().all(|c| *c == '*')
}

/// Where they're told of: once for each, with who did it.
struct By<'a> {
    /// The id of a person, a key or a webhook.
    id: &'a str,
    /// Whether it's a person or a key, whose rights are asked about.
    asks: bool,
    name: String,
    source: ReportedBy,
}

impl Service {
    /// Looks at who asks, and what they're called.
    fn may_tell(&self, t: &Connection, landscape: &str, user: &str) -> Result<()> {
        if crate::keys::is_key(t, user)? { reporter(t, landscape, user) } else { caller(t, landscape, user)?.check(Right::Change) }
    }

    fn named_in(&self, landscape: &str, objects: &[String], environment: &str) -> Result<(Vec<Named>, Named)> {
        let found = self.hub.look(landscape, |l| names_in(&l.project().model, objects, environment))?;
        found.map_err(Error::Bad)
    }

    /// Notes one that somebody tells of, or a key. The same one again, by its id, is fine if it says the same.
    pub fn add_release(&self, landscape: &str, user: &str, id: Id, n: &NewRelease) -> Result<Release> {
        // whoever may not isn't told what there is
        self.may_tell(&self.store.db(), landscape, user)?;
        let (objects, environment) = self.named_in(landscape, &n.objects, &n.environment)?;
        let is_key = crate::keys::is_key(&self.store.db(), user)?;
        let name: String = self.store.db().query_row("SELECT name FROM names WHERE id = ?", [user], |r| r.get(0))?;
        let author = n.author.as_ref().map(|a| a.trim().to_string()).filter(|a| is_key && !a.is_empty()).unwrap_or(name);
        let now = self.now();
        let r = Release {
            id, version: n.version.trim().into(), objects, environment, status: n.status.unwrap_or_default(), time: n.time.as_ref().map_or(Ok(now), When::ms)?, back: n.back.as_ref().map(When::ms).transpose()?,
            notes: n.notes.trim().into(), author, source: if is_key { ReportedBy::Api } else { ReportedBy::Hand }, commit: n.commit.trim().into(), committed: n.committed.as_ref().map(When::ms).transpose()?,
            url: n.url.trim().into(), created: now, updated: now, extra: Map::new(),
        };
        let r = Release { back: r.back.or((r.status == ReleaseStatus::TakenBack).then_some(now)), ..r };
        self.put_release(landscape, &By { id: user, asks: true, name: String::new(), source: r.source }, r, None)
    }

    fn put_release(&self, landscape: &str, by: &By, r: Release, known_by: Option<&str>) -> Result<Release> {
        let now = self.now();
        fine(&r, now)?;
        let (r, new) = self.store.all(|t| {
            if by.asks {
                self.may_tell(t, landscape, by.id)?;
            }
            if let Some((there, _)) = one(t, landscape, &r.id)? {
                // only the answer got lost, or a pipeline is run once more
                let same = |a: &Release| Release { time: 0, back: None, created: 0, updated: 0, ..a.clone() };
                return if same(&there) == same(&r) { Ok((there, false)) } else { Err(Error::Conflict("There's a release with this id already. Change that one, or use another id.".into())) };
            }
            if let Some(w) = known_by && told_as(t, landscape, w)?.is_some() {
                return Err(Error::Behind);
            }
            keep(t, landscape, &r, by.id, known_by)?;
            thin(t, landscape)?;
            tell_of(t, landscape, by.asks.then_some(by.id), None, Some(&r), now)?;
            Ok((r, true))
        })?;
        if new {
            self.hub.tell(landscape, "release", json!(r), None);
        }
        Ok(r)
    }

    /// Changes one. A key that's only for this changes what it told of itself, and nothing else.
    pub fn change_release(&self, landscape: &str, user: &str, id: &str, n: &ReleaseFields) -> Result<Release> {
        self.may_tell(&self.store.db(), landscape, user)?;
        let now = self.now();
        one(&self.store.db(), landscape, id)?.ok_or(Error::NotFound)?;
        // what isn't there any more stays what it was called, unless it's said anew
        let objects = n.objects.as_ref().map(|l| self.hub.look(landscape, |x| all_of(&x.project().model, l))?.map_err(Error::Bad)).transpose()?;
        let environment = n.environment.as_ref().map(|e| self.hub.look(landscape, |x| find_environment(&x.project().model, e))?.map_err(Error::Bad)).transpose()?;
        let (time, back, committed) = (n.time.as_ref().map(When::ms).transpose()?, n.back.as_ref().map(When::ms).transpose()?, n.committed.as_ref().map(|c| c.as_ref().map(When::ms).transpose()).transpose()?);
        let (r, other) = self.store.all(|t| {
            self.may_tell(t, landscape, user)?;
            let (was, made_by) = one(t, landscape, id)?.ok_or(Error::NotFound)?;
            if made_by != user && caller(t, landscape, user).is_err() {
                return Err(Error::NotAllowed("This key only changes the releases that it told of itself.".into()));
            }
            let mut r = was.clone();
            let text = |new: &Option<String>, old: &mut String| if let Some(s) = new { *old = s.trim().into() };
            text(&n.version, &mut r.version);
            text(&n.notes, &mut r.notes);
            text(&n.commit, &mut r.commit);
            text(&n.url, &mut r.url);
            r.objects = objects.clone().unwrap_or(r.objects);
            r.environment = environment.clone().unwrap_or(r.environment);
            r.committed = committed.unwrap_or(r.committed);
            if let Some(s) = n.status.filter(|s| *s != was.status) {
                r.status = s;
                // it was live since then, and is taken back now
                if s != ReleaseStatus::TakenBack || !was.status.was_live() {
                    r.time = now;
                }
                r.back = (s == ReleaseStatus::TakenBack).then_some(now.max(r.time));
            }
            (r.time, r.back) = (time.unwrap_or(r.time), back.or(r.back));
            fine(&r, now)?;
            if r == was {
                return Ok((r, false));
            }
            r.updated = now;
            keep(t, landscape, &r, &made_by, None)?;
            tell_of(t, landscape, Some(user), Some(&was), Some(&r), now)?;
            Ok((r, true))
        })?;
        if other {
            self.hub.tell(landscape, "release", json!(r), None);
        }
        Ok(r)
    }

    pub fn delete_release(&self, landscape: &str, user: &str, id: &str) -> Result<()> {
        let now = self.now();
        self.store.all(|t| {
            caller(t, landscape, user)?.check(Right::Change)?;
            let (was, _) = one(t, landscape, id)?.ok_or(Error::NotFound)?;
            t.execute("DELETE FROM landscape_releases WHERE landscape = ? AND id = ?", [landscape, id])?;
            tell_of(t, landscape, Some(user), Some(&was), None, now)
        })?;
        self.hub.tell(landscape, "release", json!({ "id": id, "gone": true }), None);
        Ok(())
    }

    pub fn release(&self, landscape: &str, id: &str) -> Result<Release> {
        Ok(one(&self.store.db(), landscape, id)?.ok_or(Error::NotFound)?.0)
    }

    /// The last ones, and whether there are more. `before` is the time and the id of one that these come before.
    pub fn releases_of(&self, landscape: &str, environment: Option<&str>, status: Option<ReleaseStatus>, before: Option<(i64, Id)>, most: usize) -> Result<(Vec<Release>, bool)> {
        let q = format!("SELECT {FIELDS} FROM landscape_releases WHERE landscape = ?1 AND (?2 IS NULL OR environment = ?2) AND (?3 IS NULL OR status = ?3) AND (?4 IS NULL OR time < ?4 OR time = ?4 AND id < ?5) ORDER BY time DESC, id DESC LIMIT ?6");
        let (at, id) = before.unzip();
        let db = self.store.db();
        let mut all: Vec<Release> = db.prepare_cached(&q)?.query_map(params![landscape, environment, status.map(word), at, id.unwrap_or_default(), most as i64 + 1], release)?.collect::<rusqlite::Result<_>>()?;
        let more = all.len() > most;
        all.truncate(most);
        Ok((all, more))
    }

    /// The last ones, with those before them that are still live somewhere, so that whoever has them can tell what's where.
    pub fn last_releases(&self, landscape: &str, most: usize) -> Result<(Vec<Release>, bool)> {
        let (mut all, more) = self.releases_of(landscape, None, None, None, most)?;
        if !more {
            return Ok((all, false));
        }
        let mut known: BTreeSet<(Id, Id)> = all.iter().filter(|r| r.status == ReleaseStatus::Live).flat_map(|r| r.objects.iter().map(|o| (o.id.clone(), r.environment.id.clone()))).collect();
        let mut at = all.last().map(|r| (r.time, r.id.clone()));
        while let Some(b) = at.take() {
            let (old, more) = self.releases_of(landscape, None, Some(ReleaseStatus::Live), Some(b), 2000)?;
            at = old.last().filter(|_| more).map(|r| (r.time, r.id.clone()));
            all.extend(old.into_iter().filter(|r| r.objects.iter().filter(|o| known.insert((o.id.clone(), r.environment.id.clone()))).count() > 0));
        }
        Ok((all, true))
    }

    // ------------------------------------------------------------ what comes in

    /// What GitHub or GitLab tell. `body` is as it came, as that's what's signed. Gives a word about what came of it.
    pub fn told_by_hook(&self, id: &str, headers: &dyn Fn(&str) -> Option<String>, body: &[u8]) -> Result<&'static str> {
        let q = "SELECT h.landscape, l.organization, h.kind, h.salt, h.print, h.pattern, h.tells, h.status, h.environment, h.objects, h.name FROM release_hooks h JOIN landscapes l ON l.id = h.landscape
            WHERE h.id = ? AND h.active <> 0 AND l.deleted IS NULL";
        let h = self.store.db().prepare_cached(q)?.query_row([id], |r| {
            Ok(Hook { landscape: r.get(0)?, organization: r.get(1)?, kind: read(r.get(2)?)?, salt: r.get(3)?, print: r.get(4)?, pattern: r.get(5)?, tells: read(r.get(6)?)?, status: read(r.get(7)?)?, environment: r.get(8)?, objects: r.get(9)?, name: r.get(10)? })
        }).optional()?;
        // whether there's none or the secret is wrong isn't told
        let no = || Error::NotAllowed("The secret isn't right, or there's nothing here.".into());
        let h = h.ok_or_else(no)?;
        let key = self.hook_key(false)?.ok_or_else(no)?;
        let secret = shown(&mac(&key, h.salt.as_bytes()));
        if print_of(&secret) != h.print || !h.kind.is_signed(&secret, headers, body) {
            return Err(no());
        }
        {
            let db = self.store.db();
            crate::doors::fits(&db, &h.organization)?;
            if !settings_of(&db, &h.organization)?.integrations || crate::plans::is_over(&db, &h.organization, self.now())? {
                return Err(Error::NotAllowed("The organization doesn't let other programs in.".into()));
            }
        }
        let v: Value = serde_json::from_slice(body).map_err(|_| Error::Bad("This isn't JSON.".into()))?;
        let told = match h.kind.read(headers, &v, h.tells) {
            Heard::Release(x) => x,
            Heard::Nothing(why) => return Ok(why),
        };
        if !fits(&h.pattern, &told.version) {
            return Ok("The tag doesn't fit the pattern, so it's left out.");
        }
        let done = match self.note_told(id, &h, told.clone()) {
            // a tag and the release that's made of it come at the same moment, so the other one is there by now
            Err(Error::Behind) => self.note_told(id, &h, told),
            r => r,
        };
        let (now, why) = (self.now(), done.as_ref().err().map(|e| e.to_string()));
        let q = if why.is_some() { "UPDATE release_hooks SET trouble = ?1, trouble_time = ?2 WHERE id = ?3" } else { "UPDATE release_hooks SET worked = ?2, trouble = ?1, trouble_time = NULL WHERE id = ?3" };
        self.store.db().execute(q, params![why, now, id])?;
        done.map(|()| "Noted.")
    }

    fn note_told(&self, id: &str, h: &Hook, x: Told) -> Result<()> {
        let objects: Vec<String> = serde_json::from_str(&h.objects)?;
        let (objects, environment) = self.named_in(&h.landscape, &objects, &h.environment)?;
        let now = self.now();
        let known_by = format!("{id}/{}", x.version);
        // a tag and the release that's made of it are one
        let there = told_as(&self.store.db(), &h.landscape, &known_by)?;
        let source = if h.kind == Forge::Github { ReportedBy::Github } else { ReportedBy::Gitlab };
        let cut = |s: String, n: usize| s.chars().filter(|c| !c.is_control() || *c == '\n').take(n).collect::<String>();
        let line = |s: String, n: usize| cut(s, n).replace('\n', " ");
        let url = Some(x.url).filter(|u| u.starts_with("https://") && u.len() <= 2000).unwrap_or_default();
        let new = Release {
            id: new_id(), version: line(x.version, 100), objects, environment, status: h.status, time: x.time.unwrap_or(now), notes: cut(x.notes, 10_000), author: line(if x.author.is_empty() { h.name.clone() } else { x.author }, 200), source,
            commit: line(x.commit, 200), committed: x.committed, url, created: now, updated: now, ..Default::default()
        };
        // what's planned can be told for later, and all else was already
        let new = Release { time: if h.status == ReleaseStatus::Planned { new.time } else { new.time.min(now) }, ..new };
        let by = By { id, asks: false, name: h.name.clone(), source };
        let Some(there) = there else {
            let r = self.put_release(&h.landscape, &by, new, Some(&known_by))?;
            return self.note_in_log(h, &by, &r);
        };
        let r = self.store.all(|t| {
            let Some((was, _)) = one(t, &h.landscape, &there)? else { return Ok(None) };
            // what's known stays, and what isn't yet is filled in. What somebody did to it since isn't undone
            let or = |a: &String, b: String| if a.is_empty() { b } else { a.clone() };
            let r = Release { notes: or(&was.notes, new.notes), commit: or(&was.commit, new.commit), committed: was.committed.or(new.committed), url: or(&was.url, new.url), ..was.clone() };
            if r == was {
                return Ok(None);
            }
            let r = Release { updated: now, ..r };
            fine(&r, now)?;
            keep(t, &h.landscape, &r, id, Some(&known_by))?;
            tell_of(t, &h.landscape, None, Some(&was), Some(&r), now)?;
            Ok(Some(r))
        })?;
        if let Some(r) = r {
            self.hub.tell(&h.landscape, "release", json!(r), None);
        }
        Ok(())
    }

    fn note_in_log(&self, h: &Hook, by: &By, r: &Release) -> Result<()> {
        let details = json!({ "webhook": by.name, "from": word(by.source), "version": r.version, "landscape": h.landscape });
        self.store.all(|t| crate::audit::by_server(t, &h.organization, "release.reported", details, self.now()))
    }

    // ----------------------------------------------------------- looking after them

    pub fn release_hooks(&self, landscape: &str) -> Result<Vec<HookInfo>> {
        let db = self.store.db();
        let q = "SELECT h.id, h.name, h.kind, h.pattern, h.tells, h.status, h.environment, h.objects, h.active, h.worked, h.trouble, h.trouble_time, COALESCE(u.name, ''), h.created, l.organization FROM release_hooks h
            JOIN landscapes l ON l.id = h.landscape LEFT JOIN users u ON u.id = h.made_by WHERE h.landscape = ? ORDER BY h.name COLLATE NOCASE, h.id";
        let all = db.prepare_cached(q)?.query_map([landscape], |r| {
            let objects: String = r.get(7)?;
            Ok((HookInfo {
                id: r.get(0)?, name: r.get(1)?, kind: read(r.get(2)?)?, pattern: r.get(3)?, tells: read(r.get(4)?)?, status: read(r.get(5)?)?, environment: r.get(6)?, objects: serde_json::from_str(&objects).unwrap_or_default(), active: r.get(8)?,
                worked: r.get(9)?, trouble: r.get(10)?, trouble_time: r.get(11)?, made_by: r.get(12)?, created: r.get(13)?, address: String::new(),
            }, r.get::<_, Id>(14)?))
        })?.collect::<rusqlite::Result<Vec<_>>>()?;
        all.into_iter().map(|(h, o)| Ok(HookInfo { address: format!("{}/incoming/{}", self.address_of(&db, &o)?, h.id), ..h })).collect()
    }

    /// Whether somebody may let another program tell of releases. A key never does, as it would outlive it.
    fn may_let_in(&self, t: &Connection, landscape: &str, user: &str) -> Result<()> {
        let c = caller(t, landscape, user)?;
        c.check(Right::Manage)?;
        people_only(t, user, "Only a person lets other programs in.")?;
        if c.settings.integrations { Ok(()) } else { Err(Error::Conflict("Let other programs in first, in the settings of the organization.".into())) }
    }

    /// Makes one, and gives the secret for the other side this once.
    pub fn add_release_hook(&self, landscape: &str, user: &str, n: &NewReleaseHook) -> Result<(HookInfo, String)> {
        self.may_let_in(&self.store.db(), landscape, user)?;
        let name = named(&n.name)?;
        let pattern = pattern(&n.pattern)?;
        if n.status.went_wrong() {
            return Err(Error::Bad("What comes in is live, under way or planned.".into()));
        }
        let (objects, environment) = self.named_in(landscape, &n.objects, &n.environment)?;
        let (id, (salt, secret), now) = (new_id(), self.new_hook_secret()?, self.now());
        let secret = shown(&secret);
        self.store.all(|t| {
            self.may_let_in(t, landscape, user)?;
            if t.query_row("SELECT count(*) FROM release_hooks WHERE landscape = ?", [landscape], |r| r.get::<_, i64>(0))? >= MOST_HOOKS {
                return Err(Error::Conflict(format!("There can be {MOST_HOOKS} at most. Delete those that aren't needed.")));
            }
            let q = "INSERT INTO release_hooks (id, landscape, name, kind, salt, print, pattern, tells, status, environment, objects, active, made_by, created) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 1, ?, ?)";
            let ids: Vec<&Id> = objects.iter().map(|o| &o.id).collect();
            t.execute(q, params![id, landscape, name, word(n.kind), salt, print_of(&secret), pattern, word(n.tells), word(n.status), environment.id, serde_json::to_string(&ids)?, user, now])?;
            Ok(())
        })?;
        let h = self.release_hooks(landscape)?.into_iter().find(|h| h.id == id).ok_or(Error::NotFound)?;
        Ok((h, secret))
    }

    /// Changes what comes of what it tells, or turns it on or off.
    pub fn change_release_hook(&self, landscape: &str, user: &str, id: &str, n: &ReleaseHookFields) -> Result<HookInfo> {
        caller(&self.store.db(), landscape, user)?.check(Right::Manage)?;
        let was = self.release_hooks(landscape)?.into_iter().find(|h| h.id == id).ok_or(Error::NotFound)?;
        let name = n.name.as_deref().map_or(Ok(was.name.clone()), named)?;
        let pattern = n.pattern.as_deref().map_or(Ok(was.pattern.clone()), pattern)?;
        let status = n.status.unwrap_or(was.status);
        if status.went_wrong() {
            return Err(Error::Bad("What comes in is live, under way or planned.".into()));
        }
        let (mut objects, mut environment) = (was.objects.clone(), was.environment.clone());
        if n.objects.is_some() || n.environment.is_some() {
            let found = self.named_in(landscape, n.objects.as_ref().unwrap_or(&was.objects), n.environment.as_ref().unwrap_or(&was.environment))?;
            (objects, environment) = (found.0.into_iter().map(|o| o.id).collect(), found.1.id);
        }
        self.store.all(|t| {
            self.may_let_in(t, landscape, user)?;
            let q = "UPDATE release_hooks SET name = ?, pattern = ?, tells = ?, status = ?, environment = ?, objects = ?, active = ?, trouble = NULL, trouble_time = NULL WHERE id = ? AND landscape = ?";
            t.execute(q, params![name, pattern, word(n.tells.unwrap_or(was.tells)), word(status), environment, serde_json::to_string(&objects)?, n.active.unwrap_or(was.active), id, landscape])?;
            Ok(())
        })?;
        self.release_hooks(landscape)?.into_iter().find(|h| h.id == id).ok_or(Error::NotFound)
    }

    pub fn delete_release_hook(&self, landscape: &str, user: &str, id: &str) -> Result<()> {
        self.store.all(|t| {
            caller(t, landscape, user)?.check(Right::Manage)?;
            match t.execute("DELETE FROM release_hooks WHERE id = ? AND landscape = ?", [id, landscape])? {
                0 => Err(Error::NotFound),
                _ => Ok(()),
            }
        })
    }
}

/// Takes the releases out of a file that becomes a landscape, as a server keeps them beside it.
pub(crate) fn arrived(t: &Connection, landscape: &str, user: &str, all: &[Release], now: i64) -> Result<()> {
    for r in all.iter().filter(|r| trouble(r, now).is_none() && checked(&r.id).is_ok()) {
        let plain = |n: &Named| Named::of(n.id.clone(), n.name.clone());
        keep(t, landscape, &Release { extra: Map::new(), objects: r.objects.iter().map(plain).collect(), environment: plain(&r.environment), ..r.clone() }, user, None)?;
    }
    thin(t, landscape)
}

fn all_of(m: &Model, objects: &[String]) -> std::result::Result<Vec<Named>, String> {
    if objects.is_empty() {
        return Err("Say what was brought: a system, an app or a store.".into());
    }
    if objects.len() > MOST_OBJECTS {
        return Err(format!("It can bring {MOST_OBJECTS} things at most."));
    }
    let mut out: Vec<Named> = vec![];
    for o in objects {
        let n = find_object(m, o)?;
        if !out.contains(&n) {
            out.push(n);
        }
    }
    Ok(out)
}

fn names_in(m: &Model, objects: &[String], environment: &str) -> std::result::Result<(Vec<Named>, Named), String> {
    if environment.trim().is_empty() {
        return Err("Say to which environment.".into());
    }
    Ok((all_of(m, objects)?, find_environment(m, environment)?))
}

fn pattern(s: &str) -> Result<String> {
    let s = s.trim();
    if s.is_empty() || s.chars().count() > 100 || s.chars().any(char::is_control) || s.matches('*').count() > 10 {
        return Err(Error::Bad("The pattern is like v* and has up to 100 letters. A * alone is for all tags.".into()));
    }
    Ok(s.into())
}

/// A secret as it's put in at the other side.
fn shown(secret: &[u8]) -> String {
    format!("exr_{}", crate::hex(secret))
}

// ------------------------------------------------------------ how GitHub and GitLab say it

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Forge {
    Github,
    Gitlab,
}

/// What counts as a release there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tells {
    /// Those that are published.
    Releases,
    Tags,
    #[default]
    Both,
}

struct Hook {
    landscape: Id,
    organization: Id,
    kind: Forge,
    salt: String,
    print: String,
    pattern: String,
    tells: Tells,
    status: ReleaseStatus,
    environment: String,
    objects: String,
    name: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Told {
    pub version: String,
    pub notes: String,
    pub author: String,
    pub commit: String,
    pub committed: Option<i64>,
    pub time: Option<i64>,
    pub url: String,
}

#[derive(Debug, PartialEq)]
pub enum Heard {
    Release(Told),
    /// It's nothing that's noted, with why.
    Nothing(&'static str),
}

/// Compares two in the same time, wherever they differ.
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |d, (x, y)| d | (x ^ y)) == 0
}

impl Forge {
    /// Whether it's from whoever has the secret. GitHub signs what it sends, and GitLab sends the secret itself.
    pub fn is_signed(self, secret: &str, headers: &dyn Fn(&str) -> Option<String>, body: &[u8]) -> bool {
        match self {
            Forge::Github => {
                let is = format!("sha256={}", crate::hex(&mac(secret.as_bytes(), body)));
                headers("x-hub-signature-256").is_some_and(|h| same(h.trim().to_ascii_lowercase().as_bytes(), is.as_bytes()))
            }
            // by what's worked out of both, so that not even how long it is can be told by the time that takes
            Forge::Gitlab => headers("x-gitlab-token").is_some_and(|h| same(print_of(&h).as_bytes(), print_of(secret).as_bytes())),
        }
    }

    pub fn read(self, headers: &dyn Fn(&str) -> Option<String>, v: &Value, tells: Tells) -> Heard {
        let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
        let time = |v: &Value| v.as_str().and_then(time_of);
        let tag = |v: &Value| v["ref"].as_str().and_then(|r| r.strip_prefix("refs/tags/")).map(String::from);
        const OTHER: Heard = Heard::Nothing("Only releases and tags are noted.");
        const GONE: Heard = Heard::Nothing("What's taken away there stays here. Change it here if that's wrong.");
        match self {
            Forge::Github => match headers("x-github-event").as_deref() {
                Some("ping") => Heard::Nothing("It gets through."),
                Some("release") if tells != Tells::Tags => {
                    let r = &v["release"];
                    match v["action"].as_str() {
                        Some("published") if r["draft"] != true => {}
                        Some("deleted" | "unpublished") => return GONE,
                        _ => return Heard::Nothing("It's noted once it's published."),
                    }
                    let commit = r["target_commitish"].as_str().filter(|c| c.len() == 40 && c.bytes().all(|b| b.is_ascii_hexdigit())).unwrap_or_default();
                    // as GitHub has it, a release is created when its commit was
                    Heard::Release(Told { version: text(&r["tag_name"]), notes: text(&r["body"]), author: text(&r["author"]["login"]), commit: commit.into(), committed: time(&r["created_at"]), time: time(&r["published_at"]), url: text(&r["html_url"]) })
                }
                Some("push") if tells != Tells::Releases => {
                    let Some(version) = tag(v) else { return OTHER };
                    if v["deleted"] == true {
                        return GONE;
                    }
                    let c = &v["head_commit"];
                    let url = v["repository"]["html_url"].as_str().map(|u| format!("{u}/tree/{version}")).unwrap_or_default();
                    Heard::Release(Told { version, author: text(&v["pusher"]["name"]), commit: text(&c["id"]), committed: time(&c["timestamp"]), url, ..Default::default() })
                }
                Some("create") => Heard::Nothing("Tags are told by pushes, which have the commit with them."),
                _ => OTHER,
            },
            Forge::Gitlab => match v["object_kind"].as_str() {
                Some("release") if tells != Tells::Tags => {
                    match v["action"].as_str() {
                        Some("create" | "update") => {}
                        Some("delete") => return GONE,
                        _ => return OTHER,
                    }
                    let c = &v["commit"];
                    Heard::Release(Told { version: text(&v["tag"]), notes: text(&v["description"]), author: String::new(), commit: text(&c["id"]), committed: time(&c["timestamp"]), time: time(&v["released_at"]), url: text(&v["url"]) })
                }
                Some("tag_push") if tells != Tells::Releases => {
                    let Some(version) = tag(v) else { return OTHER };
                    let commit = text(&v["checkout_sha"]);
                    if commit.is_empty() || v["after"].as_str().is_some_and(|a| a.bytes().all(|b| b == b'0')) {
                        return GONE;
                    }
                    let c = v["commits"].as_array().and_then(|l| l.iter().find(|c| c["id"] == commit.as_str()));
                    let url = v["project"]["web_url"].as_str().map(|u| format!("{u}/-/tags/{version}")).unwrap_or_default();
                    Heard::Release(Told { version, notes: text(&v["message"]), author: text(&v["user_name"]), committed: c.and_then(|c| time(&c["timestamp"])), commit, url, ..Default::default() })
                }
                _ => OTHER,
            },
        }
    }
}

/// One as it's listed. Its secret was shown once.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HookInfo {
    pub id: Id,
    pub name: String,
    pub kind: Forge,
    /// Where the other side sends it.
    pub address: String,
    pub pattern: String,
    pub tells: Tells,
    pub status: ReleaseStatus,
    pub environment: Id,
    pub objects: Vec<Id>,
    pub active: bool,
    pub worked: Option<i64>,
    /// Why the last one couldn't be noted, if that's so.
    pub trouble: Option<String>,
    pub trouble_time: Option<i64>,
    pub made_by: String,
    pub created: i64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NewReleaseHook {
    pub name: String,
    pub kind: Forge,
    pub pattern: String,
    #[serde(default)]
    pub tells: Tells,
    #[serde(default)]
    pub status: ReleaseStatus,
    pub environment: String,
    pub objects: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct ReleaseHookFields {
    pub name: Option<String>,
    pub pattern: Option<String>,
    pub tells: Option<Tells>,
    pub status: Option<ReleaseStatus>,
    pub environment: Option<String>,
    pub objects: Option<Vec<String>>,
    pub active: Option<bool>,
}

// ------------------------------------------------------------------------- over HTTP

/// Where GitHub and GitLab send to. It isn't below `/api`, as nobody is signed in there and what they send can be large.
pub fn routes() -> Router<App> {
    Router::new().route("/incoming/{h}", post(incoming)).layer(DefaultBodyLimit::max(LARGEST))
}

async fn incoming(State(s): State<App>, Path(h): Path<String>, headers: HeaderMap, body: Bytes) -> Result<Json<Value>> {
    let h = checked(&h)?;
    let done = apart(move || s.told_by_hook(&h, &|n| headers.get(n).and_then(|v| v.to_str().ok()).map(String::from), &body)).await?;
    Ok(Json(json!({ "message": done })))
}

pub fn api_routes() -> Router<App> {
    Router::new()
        .route("/landscapes/{l}/releases", get(all).post(add))
        .route("/landscapes/{l}/releases/{r}", patch(change).delete(remove))
        .route("/landscapes/{l}/release-hooks", get(hooks).post(add_hook))
        .route("/landscapes/{l}/release-hooks/{h}", patch(change_hook).delete(remove_hook))
}

async fn all(State(s): State<App>, Who(me): Who, Path(l): Path<String>) -> Result<Json<Value>> {
    let l = checked(&l)?;
    apart(move || {
        caller(&s.store.db(), &l, &me.user)?.check(Right::Browse)?;
        let (releases, more) = s.last_releases(&l, AT_ONCE)?;
        Ok(Json(json!({ "releases": releases, "more": more })))
    }).await
}

async fn add(State(s): State<App>, Who(me): Who, Path(l): Path<String>, Json(n): Json<NewRelease>) -> Result<(StatusCode, Json<Value>)> {
    let l = checked(&l)?;
    apart(move || {
        let id = n.id.as_deref().map_or_else(|| Ok(new_id()), checked)?;
        Ok((StatusCode::CREATED, Json(json!(s.add_release(&l, &me.user, id, &n)?))))
    }).await
}

async fn change(State(s): State<App>, Who(me): Who, Path((l, r)): Path<(String, String)>, Json(n): Json<ReleaseFields>) -> Result<Json<Value>> {
    let (l, r) = (checked(&l)?, checked(&r)?);
    apart(move || Ok(Json(json!(s.change_release(&l, &me.user, &r, &n)?)))).await
}

async fn remove(State(s): State<App>, Who(me): Who, Path((l, r)): Path<(String, String)>) -> Result<StatusCode> {
    let (l, r) = (checked(&l)?, checked(&r)?);
    apart(move || s.delete_release(&l, &me.user, &r)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn hooks(State(s): State<App>, Who(me): Who, Path(l): Path<String>) -> Result<Json<Value>> {
    let l = checked(&l)?;
    apart(move || {
        caller(&s.store.db(), &l, &me.user)?.check(Right::Manage)?;
        Ok(Json(json!(s.release_hooks(&l)?)))
    }).await
}

async fn add_hook(State(s): State<App>, Who(me): Who, Path(l): Path<String>, Json(n): Json<NewReleaseHook>) -> Result<(StatusCode, Json<Value>)> {
    let l = checked(&l)?;
    apart(move || {
        let (h, secret) = s.add_release_hook(&l, &me.user, &n)?;
        let mut v = json!(h);
        v["secret"] = json!(secret);
        Ok((StatusCode::CREATED, Json(v)))
    }).await
}

async fn change_hook(State(s): State<App>, Who(me): Who, Path((l, h)): Path<(String, String)>, Json(n): Json<ReleaseHookFields>) -> Result<Json<Value>> {
    let (l, h) = (checked(&l)?, checked(&h)?);
    apart(move || Ok(Json(json!(s.change_release_hook(&l, &me.user, &h, &n)?)))).await
}

async fn remove_hook(State(s): State<App>, Who(me): Who, Path((l, h)): Path<(String, String)>) -> Result<StatusCode> {
    let (l, h) = (checked(&l)?, checked(&h)?);
    apart(move || s.delete_release_hook(&l, &me.user, &h)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// A file with the releases that a server has beside the landscape, as many as a file can have.
pub(crate) fn into_file(s: &Service, landscape: &str, p: &mut Project) -> Result<()> {
    p.releases = s.releases_of(landscape, None, None, None, excalidraw_rs::architecture::delivery::MOST_IN_FILE)?.0;
    Ok(())
}
