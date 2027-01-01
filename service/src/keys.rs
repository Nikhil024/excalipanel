//! Keys for other programs, and what somebody lets an assistant do in their name. Each is somebody of its own, whose name is on what it
//! does. What it may do is asked for in the same places as for people: see `orgs::role` and `orgs::caller`.

use crate::api::{App, Asking, apart, me};
use crate::error::{Error, Result, checked};
use crate::orgs::{Caller, admin, named, read, settings_of, word};
use crate::policy::{Access, Role};
use crate::sql::{Connection, OptionalExtension, params};
use crate::{Service, new_id, print_of, secret};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, Method, StatusCode};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use excalidraw_rs::architecture::Id;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Mutex;

pub const TABLES: &str = "
CREATE TABLE keys (
  id TEXT PRIMARY KEY REFERENCES users ON DELETE CASCADE, organization TEXT NOT NULL REFERENCES organizations ON DELETE CASCADE,
  name TEXT NOT NULL, start TEXT NOT NULL, print TEXT NOT NULL UNIQUE, level TEXT NOT NULL, everywhere INTEGER NOT NULL,
  person TEXT REFERENCES users ON DELETE CASCADE, made_by TEXT NOT NULL, created INTEGER NOT NULL, used INTEGER, ends INTEGER, revoked INTEGER,
  old_print TEXT, old_ends INTEGER
) STRICT;
CREATE INDEX keys_of ON keys (organization);
CREATE INDEX keys_before ON keys (old_print) WHERE old_print IS NOT NULL;
CREATE TABLE key_landscapes (
  key TEXT NOT NULL REFERENCES keys ON DELETE CASCADE, landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, PRIMARY KEY (key, landscape)
) STRICT;
CREATE TABLE meters (
  organization TEXT NOT NULL REFERENCES organizations ON DELETE CASCADE, key TEXT NOT NULL, day INTEGER NOT NULL, meter TEXT NOT NULL,
  count INTEGER NOT NULL, refused INTEGER NOT NULL, PRIMARY KEY (organization, key, day, meter)
) STRICT;
CREATE TABLE answers (
  key TEXT NOT NULL REFERENCES keys ON DELETE CASCADE, request TEXT NOT NULL, print TEXT NOT NULL, status INTEGER NOT NULL, headers TEXT NOT NULL,
  body BLOB NOT NULL, time INTEGER NOT NULL, PRIMARY KEY (key, request)
) STRICT;
CREATE TABLE words (
  key TEXT NOT NULL REFERENCES keys ON DELETE CASCADE, request TEXT NOT NULL, seed TEXT NOT NULL, time INTEGER NOT NULL, PRIMARY KEY (key, request)
) STRICT;
";

/// What each begins with, so that a key that got somewhere it shouldn't be can be told from other words.
pub const START: &str = "exk_";
const DAY: i64 = 24 * 60 * 60 * 1000;
const MOST: i64 = 200;
/// How long what was counted is kept.
const COUNTED: i64 = 400;
/// How long an answer is kept for whoever asks again because it got lost.
pub const ANSWERED: i64 = DAY;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Level {
    /// Only tells what was brought where, and reads nothing else.
    Report,
    Read,
    Write,
    /// Also the organization, its people and which landscapes there are, but never keys.
    Admin,
}

/// What requests are counted as, each with a limit of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Meter {
    Read,
    Write,
    Import,
    Export,
}

/// How many requests an organization has for each minute.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limits {
    pub read: u32,
    pub write: u32,
    pub import: u32,
    pub export: u32,
}

impl Default for Limits {
    fn default() -> Self {
        Limits { read: 600, write: 180, import: 10, export: 30 }
    }
}

impl Limits {
    /// Such as `read=600,write=100`. What's not in it stays as it is.
    pub fn parse(s: &str) -> Option<Limits> {
        let mut l = Limits::default();
        for p in s.split(',') {
            let (k, v) = p.split_once('=')?;
            let v = v.trim().parse().ok().filter(|v| *v > 0)?;
            *match k.trim() {
                "read" => &mut l.read,
                "write" => &mut l.write,
                "import" => &mut l.import,
                "export" => &mut l.export,
                _ => return None,
            } = v;
        }
        Some(l)
    }

    pub fn of(&self, m: Meter) -> u32 {
        match m {
            Meter::Read => self.read,
            Meter::Write => self.write,
            Meter::Import => self.import,
            Meter::Export => self.export,
        }
    }
}

/// A key that somebody came with.
#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub id: Id,
    pub organization: Id,
    pub name: String,
    pub level: Level,
    /// Whose it is, for what somebody lets an assistant do. A key belongs to the organization.
    pub person: Option<Id>,
}

/// A key as it's listed. The key itself was shown once and isn't anywhere.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeyInfo {
    pub id: Id,
    pub name: String,
    /// The first letters, to tell which one it is.
    pub start: String,
    pub level: Level,
    /// Nothing for all of them, also those that come later.
    pub landscapes: Option<Vec<Id>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub person: Option<String>,
    pub made_by: String,
    pub created: i64,
    pub used: Option<i64>,
    pub ends: Option<i64>,
    pub revoked: Option<i64>,
    /// Until when the one before it still works.
    pub old_ends: Option<i64>,
}

/// What a new one should be.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NewKey {
    pub name: String,
    pub level: Level,
    #[serde(default)]
    pub landscapes: Option<Vec<Id>>,
    #[serde(default)]
    pub days: Option<u32>,
}

/// How a request stands with the limit of its organization.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Allowance {
    pub limit: u32,
    pub left: u32,
    /// In seconds.
    pub again: u32,
    pub fine: bool,
}

type Counted = HashMap<(Id, Id, i64, Meter), (u32, u32)>;
/// Which minute it is, and what each organization asked for in it.
type Minute = (i64, HashMap<(Id, Meter), u32>);

/// What's counted since it was last kept. Restarting the server gives everybody a new minute.
#[derive(Default)]
pub struct Meters {
    minute: Mutex<Minute>,
    counted: Mutex<Counted>,
}

fn held<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// A key as far as rights go. Nothing if there's none that still works.
struct Standing {
    organization: Id,
    level: Level,
    everywhere: bool,
    person: Option<Id>,
    name: String,
}

fn standing(db: &Connection, id: &str) -> Result<Option<Standing>> {
    let q = "SELECT k.organization, k.level, k.everywhere, k.person, u.name FROM keys k JOIN users u ON u.id = k.id WHERE k.id = ? AND k.revoked IS NULL";
    let found = db.prepare_cached(q)?.query_row([id], |r| Ok(Standing { organization: r.get(0)?, level: read(r.get(1)?)?, everywhere: r.get(2)?, person: r.get(3)?, name: r.get(4)? })).optional()?;
    let Some(mut k) = found else { return Ok(None) };
    if let Some(p) = &k.person && crate::accounts::is_off(db, p)? {
        return Ok(None);
    }
    let s = settings_of(db, &k.organization)?;
    let fine = match &k.person {
        None => s.integrations,
        Some(_) => {
            if s.assistants != "write" {
                k.level = Level::Read;
            }
            // whoever isn't let in by their company any more doesn't go on by way of an assistant
            let known = crate::request::now().map_or(Ok(true), |r| crate::sso::still_known(db, &k.organization, k.person.as_deref().unwrap_or_default(), r.time))?;
            known && s.assistants != "off"
        }
    };
    Ok(fine.then_some(k))
}

/// The role that a key has in an organization. One for some landscapes only is never an admin of all of it.
pub fn role(db: &Connection, organization: &str, id: &str) -> Result<Role> {
    let k = standing(db, id)?.filter(|k| k.organization == organization).ok_or(Error::NotFound)?;
    if k.level == Level::Report {
        return Err(Error::NotFound);
    }
    crate::doors::fits(db, organization)?;
    let role = match k.level {
        Level::Admin if k.everywhere => Role::Admin,
        Level::Read => Role::Viewer,
        _ => Role::Editor,
    };
    match &k.person {
        Some(p) => Ok(crate::orgs::member_role(db, organization, p)?.min(role)),
        None => Ok(role),
    }
}

/// What a key may do with a landscape. What somebody lets an assistant do is never more than what they may themselves.
pub fn caller(db: &Connection, landscape: &str, id: &str) -> Result<Caller> {
    let k = standing(db, id)?.ok_or(Error::NotFound)?;
    let q = "SELECT organization, EXISTS (SELECT 1 FROM key_landscapes WHERE key = ?2 AND landscape = ?1) FROM landscapes WHERE id = ?1 AND deleted IS NULL";
    let (organization, named): (Id, bool) = db.prepare_cached(q)?.query_row(params![landscape, id], |r| Ok((r.get(0)?, r.get(1)?))).optional()?.ok_or(Error::NotFound)?;
    acting(db, k, id, organization, named, |p| crate::orgs::member(db, landscape, p))
}

/// The same for a board, which is in an organization or in one of its landscapes. One that's only for some people is for no key but those of admins
/// for all landscapes, and for an assistant if it is for whoever let that in.
pub(crate) fn caller_of_board(db: &Connection, organization: Id, landscape: Option<&str>, closed: bool, id: &str, person: impl FnOnce(&str) -> Result<Caller>) -> Result<Caller> {
    let k = standing(db, id)?.ok_or(Error::NotFound)?;
    let named = match landscape {
        Some(l) => db.prepare_cached("SELECT EXISTS (SELECT 1 FROM key_landscapes WHERE key = ? AND landscape = ?)")?.query_row([id, l], |r| r.get(0))?,
        None => false,
    };
    if closed && k.person.is_none() && !(k.level == Level::Admin && k.everywhere) {
        return Err(Error::NotFound);
    }
    acting(db, k, id, organization, named, person)
}

fn acting(db: &Connection, k: Standing, id: &str, organization: Id, named: bool, person: impl FnOnce(&str) -> Result<Caller>) -> Result<Caller> {
    if organization != k.organization || !k.everywhere && !named {
        return Err(Error::NotFound);
    }
    crate::doors::fits(db, &organization)?;
    let (role, access) = match k.level {
        // whatever forgets to ask for this level by itself doesn't let it in. See `reporter`
        Level::Report => return Err(Error::NotFound),
        Level::Read => (Role::Viewer, Access::View),
        Level::Write => (Role::Editor, Access::Edit),
        Level::Admin => (Role::Admin, Access::Edit),
    };
    let settings = settings_of(db, &organization)?;
    let over = crate::plans::is_over(db, &organization, crate::request::now().map_or(0, |r| r.time))?;
    let access = if over { access.min(Access::View) } else { access };
    let mut c = Caller { user: id.into(), name: k.name, organization, role, access, teams: Default::default(), settings, over };
    if let Some(p) = &k.person {
        let p = person(p)?;
        (c.role, c.access, c.teams) = (c.role.min(p.role), c.access.min(p.access), p.teams);
    }
    Ok(c)
}

/// Whether a key may tell of what was brought where in a landscape: one that's only for that, or one that writes. Nothing if it's neither.
pub fn reporter(db: &Connection, landscape: &str, id: &str) -> Result<()> {
    let k = standing(db, id)?.ok_or(Error::NotFound)?;
    if k.level != Level::Report {
        return crate::orgs::caller(db, landscape, id)?.check(crate::policy::Right::Change);
    }
    let q = "SELECT organization, EXISTS (SELECT 1 FROM key_landscapes WHERE key = ?2 AND landscape = ?1) FROM landscapes WHERE id = ?1 AND deleted IS NULL";
    let (organization, named): (Id, bool) = db.prepare_cached(q)?.query_row(params![landscape, id], |r| Ok((r.get(0)?, r.get(1)?))).optional()?.ok_or(Error::NotFound)?;
    if organization != k.organization || !k.everywhere && !named {
        return Err(Error::NotFound);
    }
    crate::doors::fits(db, &organization)?;
    if crate::plans::is_over(db, &organization, crate::request::now().map_or(0, |r| r.time))? {
        return Err(Error::NotAllowed(crate::plans::OVER.into()));
    }
    Ok(())
}

pub fn organization_of(db: &Connection, id: &str) -> Result<Option<Id>> {
    Ok(standing(db, id)?.map(|k| k.organization))
}

/// From here on it's known which program the request that's being answered is from.
pub(crate) fn is_asking(k: &Key) {
    if let Some(r) = crate::request::now() {
        let _ = r.program.set(crate::request::Program { id: k.id.clone(), organization: k.organization.clone() });
    }
}

impl Service {
    /// Who a key is, if it still works.
    pub fn key(&self, token: &str) -> Result<Key> {
        if !token.starts_with(START) || token.len() > 100 {
            return Err(Error::SignIn);
        }
        let (now, print) = (self.now(), print_of(token));
        let db = self.store.db();
        let q = "SELECT k.id, k.organization, k.name, k.level, k.person, k.used FROM keys k
            WHERE (k.print = ?1 OR k.old_print = ?1 AND k.old_ends > ?2) AND k.revoked IS NULL AND (k.ends IS NULL OR k.ends > ?2)";
        let found = db.prepare_cached(q)?.query_row(params![print, now], |r| {
            Ok((Key { id: r.get(0)?, organization: r.get(1)?, name: r.get(2)?, level: read(r.get(3)?)?, person: r.get(4)? }, r.get::<_, Option<i64>>(5)?))
        }).optional()?;
        let (mut k, used) = found.ok_or(Error::SignIn)?;
        // it's still a key, but the organization doesn't want any
        let s = standing(&db, &k.id)?.ok_or_else(|| Error::NotAllowed("The organization doesn't let other programs in.".into()))?;
        k.level = s.level;
        is_asking(&k);
        crate::doors::fits(&db, &k.organization)?;
        if used.is_none_or(|u| now - u > 5 * 60 * 1000) {
            db.execute("UPDATE keys SET used = ? WHERE id = ?", params![now, k.id])?;
        }
        Ok(k)
    }

    pub fn keys(&self, organization: &str, user: &str) -> Result<Vec<KeyInfo>> {
        let db = self.store.db();
        admin(&db, organization, user)?;
        list(&db, "k.organization = ?1", organization)
    }

    /// What somebody lets assistants do in their name, wherever.
    pub fn assistants(&self, user: &str) -> Result<Vec<KeyInfo>> {
        list(&self.store.db(), "k.person = ?1", user)
    }

    /// Makes a key and gives it. It's never told again.
    pub fn add_key(&self, organization: &str, user: &str, n: &NewKey) -> Result<(Id, String)> {
        self.store.all(|t| {
            person_only(t, user)?;
            admin(t, organization, user)?;
            if !settings_of(t, organization)?.integrations {
                return Err(Error::Conflict("Let other programs in first, in the settings of the organization.".into()));
            }
            add(t, organization, user, None, n, self.now())
        })
    }

    /// Lets an assistant do something in somebody's name.
    pub fn add_assistant(&self, organization: &str, user: &str, n: &NewKey) -> Result<(Id, String)> {
        self.store.all(|t| {
            person_only(t, user)?;
            crate::orgs::role(t, organization, user)?;
            let s = settings_of(t, organization)?;
            if s.assistants == "off" || matches!(n.level, Level::Admin | Level::Report) || n.level == Level::Write && s.assistants != "write" {
                return Err(Error::NotAllowed("The organization doesn't allow this for assistants.".into()));
            }
            for l in n.landscapes.iter().flatten() {
                crate::orgs::caller(t, l, user)?;
            }
            add(t, organization, user, Some(user), n, self.now())
        })
    }

    /// Gives a key another secret. The one before it can go on for some hours, to have time to change it everywhere.
    pub fn rotate_key(&self, organization: &str, user: &str, id: &str, hours: u32) -> Result<String> {
        if hours > 7 * 24 {
            return Err(Error::Bad("The one before it can go on for a week at most.".into()));
        }
        let (token, now) = (format!("{START}{}", secret()), self.now());
        self.store.all(|t| {
            admin(t, organization, user)?;
            let q = "UPDATE keys SET old_print = CASE WHEN ?1 > ?2 THEN print END, old_ends = CASE WHEN ?1 > ?2 THEN ?1 END, print = ?3, start = ?4
                WHERE id = ?5 AND organization = ?6 AND revoked IS NULL AND person IS NULL";
            match t.execute(q, params![now + i64::from(hours) * 60 * 60 * 1000, now, print_of(&token), start_of(&token), id, organization])? {
                0 => Err(Error::NotFound),
                _ => Ok(()),
            }
        })?;
        Ok(token)
    }

    /// Ends one at once. It stays in the list, as its name is on what it did.
    pub fn revoke_key(&self, organization: &str, user: &str, id: &str) -> Result<()> {
        self.store.all(|t| {
            let whose: Option<Option<String>> = t.query_row("SELECT person FROM keys WHERE id = ? AND organization = ?", params![id, organization], |r| r.get(0)).optional()?;
            // what somebody allowed themselves they also take back
            if whose.ok_or(Error::NotFound)?.is_none_or(|p| p != user) {
                admin(t, organization, user)?;
            }
            t.execute("UPDATE keys SET revoked = ?, old_print = NULL, old_ends = NULL WHERE id = ? AND revoked IS NULL", params![self.now(), id])?;
            // if it got to the wrong people, nobody comes in by what they did with it
            crate::invites::withdraw_all(t, organization, id, self.now())?;
            Ok(())
        })?;
        self.hub.rights_changed(organization, Some(id));
        Ok(())
    }

    // ----------------------------------------------------------------- counting

    /// Counts a request. `fine` tells whether it may be done.
    pub fn count(&self, k: &Key, m: Meter) -> Allowance {
        let (now, limit) = (self.now(), self.config.limits.of(m));
        let again = (60 - now.div_euclid(1000).rem_euclid(60)) as u32;
        let used = {
            let mut x = held(&self.meters.minute);
            if x.0 != now.div_euclid(60_000) {
                *x = (now.div_euclid(60_000), HashMap::new());
            }
            let n = x.1.entry((k.organization.clone(), m)).or_default();
            *n = n.saturating_add(1);
            *n
        };
        let fine = used <= limit;
        let mut c = held(&self.meters.counted);
        let n = c.entry((k.organization.clone(), k.id.clone(), now.div_euclid(DAY), m)).or_default();
        *(if fine { &mut n.0 } else { &mut n.1 }) += 1;
        Allowance { limit, left: limit.saturating_sub(used), again, fine }
    }

    /// Keeps what was counted. Also when the server ends.
    pub fn keep_meters(&self) -> Result<usize> {
        let all = std::mem::take(&mut *held(&self.meters.counted));
        if all.is_empty() {
            return Ok(0);
        }
        let done = self.store.all(|t| {
            for ((o, k, day, m), (count, refused)) in &all {
                // the organization may be gone
                let q = "INSERT INTO meters (organization, key, day, meter, count, refused) SELECT ?1, ?2, ?3, ?4, ?5, ?6 WHERE EXISTS (SELECT 1 FROM organizations WHERE id = ?1)
                    ON CONFLICT (organization, key, day, meter) DO UPDATE SET count = meters.count + excluded.count, refused = meters.refused + excluded.refused";
                t.execute(q, params![o, k, day, word(m), count, refused])?;
            }
            let now = self.now();
            t.execute("DELETE FROM meters WHERE day < ?", [now.div_euclid(DAY) - COUNTED])?;
            t.execute("DELETE FROM answers WHERE time <= ?", [now - ANSWERED])?;
            t.execute("DELETE FROM words WHERE time <= ?", [now - ANSWERED])?;
            Ok(all.len())
        });
        if done.is_err() {
            let mut c = held(&self.meters.counted);
            for (k, v) in all {
                let n = c.entry(k).or_default();
                *n = (n.0 + v.0, n.1 + v.1);
            }
        }
        done
    }

    /// How much each key asked for, by day.
    pub fn usage(&self, organization: &str, user: &str, days: i64) -> Result<Value> {
        self.keep_meters()?;
        let db = self.store.db();
        admin(&db, organization, user)?;
        let since = self.now().div_euclid(DAY) - days.clamp(1, COUNTED) + 1;
        let mut q = db.prepare_cached("SELECT key, day, meter, count, refused FROM meters WHERE organization = ? AND day >= ? ORDER BY day, key, meter")?;
        let all = q.query_map(params![organization, since], |r| {
            Ok(json!({ "key": r.get::<_, String>(0)?, "day": r.get::<_, i64>(1)? * DAY, "meter": r.get::<_, String>(2)?, "count": r.get::<_, i64>(3)?, "refused": r.get::<_, i64>(4)? }))
        })?.collect::<rusqlite::Result<Vec<_>>>()?;
        let l = self.config.limits;
        Ok(json!({ "days": all, "limits": { "read": l.read, "write": l.write, "import": l.import, "export": l.export } }))
    }
}

/// Whether it's a person, and not a key, that asks. A key never makes others.
pub fn person_only(db: &Connection, user: &str) -> Result<()> {
    people_only(db, user, "Only a person can do this.")
}

/// The same, with what's told to a key.
pub fn people_only(db: &Connection, user: &str, why: &str) -> Result<()> {
    if is_key(db, user)? { Err(Error::NotAllowed(why.into())) } else { Ok(()) }
}

pub fn is_key(db: &Connection, id: &str) -> Result<bool> {
    Ok(db.query_row("SELECT 1 FROM keys WHERE id = ?", [id], |_| Ok(())).optional()?.is_some())
}

/// Who hears of something that's for somebody. What's for an assistant is for whoever let it in, and what's for a key is for nobody.
pub fn hears(db: &Connection, id: &str) -> Result<Option<Id>> {
    let key: Option<Option<Id>> = db.prepare_cached("SELECT person FROM keys WHERE id = ?")?.query_row([id], |r| r.get(0)).optional()?;
    Ok(key.unwrap_or_else(|| Some(id.into())))
}

fn start_of(token: &str) -> String {
    token.chars().take(START.len() + 4).collect()
}

fn add(t: &Connection, organization: &str, user: &str, person: Option<&str>, n: &NewKey, now: i64) -> Result<(Id, String)> {
    let name = named(&n.name)?;
    let there: i64 = t.query_row("SELECT count(*) FROM keys WHERE organization = ? AND revoked IS NULL AND person IS ?", params![organization, person], |r| r.get(0))?;
    if there >= MOST {
        return Err(Error::Conflict(format!("There can be {MOST} at most. Revoke those that aren't needed.")));
    }
    if n.landscapes.as_ref().is_some_and(|l| l.is_empty()) {
        return Err(Error::Bad("Choose a landscape, or all of them.".into()));
    }
    if n.days.is_some_and(|d| !(1..=3650).contains(&d)) {
        return Err(Error::Bad("It has to end within ten years, or not at all.".into()));
    }
    let (id, token) = (new_id(), format!("{START}{}", secret()));
    let called = match person {
        None => name.clone(),
        Some(p) => format!("{} with {name}", t.query_row("SELECT name FROM users WHERE id = ?", [p], |r| r.get::<_, String>(0))?),
    };
    t.execute("INSERT INTO users (id, issuer, subject, email, name, created) VALUES (?1, 'key', ?1, '', ?2, ?3)", params![id, called, now])?;
    let ends = n.days.map(|d| now + i64::from(d) * DAY);
    t.execute(
        "INSERT INTO keys (id, organization, name, start, print, level, everywhere, person, made_by, created, ends) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        params![id, organization, name, start_of(&token), print_of(&token), word(n.level), n.landscapes.is_none(), person, user, now, ends],
    )?;
    for l in n.landscapes.iter().flatten() {
        let q = "INSERT OR IGNORE INTO key_landscapes (key, landscape) SELECT ?1, id FROM landscapes WHERE id = ?2 AND organization = ?3 AND deleted IS NULL";
        t.execute(q, params![id, l, organization])?;
        if t.query_row("SELECT 1 FROM key_landscapes WHERE key = ? AND landscape = ?", params![id, l], |_| Ok(())).optional()?.is_none() {
            return Err(Error::Bad("One of the landscapes isn't in this organization.".into()));
        }
    }
    Ok((id, token))
}

fn list(db: &Connection, which: &str, of: &str) -> Result<Vec<KeyInfo>> {
    let q = format!("SELECT k.id, k.name, k.start, k.level, k.everywhere, p.name, COALESCE(m.name, ''), k.created, k.used, k.ends, k.revoked, k.old_ends
        FROM keys k LEFT JOIN users p ON p.id = k.person LEFT JOIN users m ON m.id = k.made_by WHERE {which} ORDER BY k.revoked IS NOT NULL, k.created DESC, k.id");
    let mut q = db.prepare_cached(&q)?;
    let all = q.query_map([of], |r| {
        let everywhere: bool = r.get(4)?;
        Ok(KeyInfo {
            id: r.get(0)?, name: r.get(1)?, start: r.get(2)?, level: read(r.get(3)?)?, landscapes: (!everywhere).then(Vec::new), person: r.get(5)?, made_by: r.get(6)?,
            created: r.get(7)?, used: r.get(8)?, ends: r.get(9)?, revoked: r.get(10)?, old_ends: r.get(11)?,
        })
    })?.collect::<rusqlite::Result<Vec<_>>>()?;
    all.into_iter().map(|mut k| {
        if let Some(l) = &mut k.landscapes {
            let mut q = db.prepare_cached("SELECT x.landscape FROM key_landscapes x JOIN landscapes l ON l.id = x.landscape WHERE x.key = ? AND l.deleted IS NULL ORDER BY l.name COLLATE NOCASE, l.id")?;
            *l = q.query_map([&k.id], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        }
        Ok(k)
    }).collect()
}

// -------------------------------------------------------- for the page of an organization

pub fn routes() -> Router<App> {
    Router::new()
        .route("/organizations/{o}/keys", get(keys).post(add_key))
        .route("/organizations/{o}/keys/{k}", delete(revoke))
        .route("/organizations/{o}/keys/{k}/rotate", post(rotate))
        .route("/organizations/{o}/usage", get(usage))
}

async fn keys(State(s): State<App>, method: Method, headers: HeaderMap, Path(o): Path<String>) -> Result<Json<Value>> {
    let (me, o) = (me(&s, &headers, &method).await?, checked(&o)?);
    apart(move || Ok(Json(json!(s.keys(&o, &me.user)?)))).await
}

async fn add_key(State(s): State<App>, method: Method, headers: HeaderMap, Path(o): Path<String>, Json(n): Json<NewKey>) -> Result<(StatusCode, Json<Value>)> {
    let (me, o) = (me(&s, &headers, &method).await?, checked(&o)?);
    apart(move || {
        let (id, key) = s.add_key(&o, &me.user, &n)?;
        Ok((StatusCode::CREATED, Json(json!({ "id": id, "key": key }))))
    }).await
}

async fn revoke(State(s): State<App>, method: Method, headers: HeaderMap, Path((o, k)): Path<(String, String)>) -> Result<StatusCode> {
    let (me, o, k) = (me(&s, &headers, &method).await?, checked(&o)?, checked(&k)?);
    apart(move || s.revoke_key(&o, &me.user, &k)).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct Rotation {
    #[serde(default)]
    hours: u32,
}

async fn rotate(State(s): State<App>, method: Method, headers: HeaderMap, Path((o, k)): Path<(String, String)>, Json(r): Json<Rotation>) -> Result<Json<Value>> {
    let (me, o, k) = (me(&s, &headers, &method).await?, checked(&o)?, checked(&k)?);
    apart(move || Ok(Json(json!({ "key": s.rotate_key(&o, &me.user, &k, r.hours)? })))).await
}

async fn usage(State(s): State<App>, method: Method, headers: HeaderMap, Path(o): Path<String>, Query(q): Query<Asking>) -> Result<Json<Value>> {
    let (me, o) = (me(&s, &headers, &method).await?, checked(&o)?);
    let days = q.get("days").and_then(|d| d.parse().ok()).unwrap_or(30);
    apart(move || Ok(Json(s.usage(&o, &me.user, days)?))).await
}
