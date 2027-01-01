//! Links that show a landscape, or a part of it, to people who aren't members. Who makes them, what's kept of them, and [`reach`],
//! which every request with one goes through. `docs/architecture/links.md` tells what they can and can't show.
//!
//! Nothing here asks who's signed in when a link is used: whoever has it sees the same. An organization can have everybody say who they are
//! first (E02). They're a guest then, with a session for this one link, and still nobody in the organization.

use crate::api::{App, apart, on_landscape};
use crate::error::{Error, checked};
use crate::orgs::{Caller, named, settings_of};
use crate::policy::Right;
use crate::shown::{Label, Shown, View};
pub use crate::shown_written::Beside;
use crate::request::{self, Guest};
use crate::sql::{OptionalExtension, Row, params};
use crate::{Service, new_id, print_of, secret};
use argon2::password_hash::{PasswordHash, SaltString};
use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use axum::extract::{Path, State};
use axum::http::{HeaderMap, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use excalidraw_rs::architecture::{DraftStatus, Id, Model, Project, Scope, redacted};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::Semaphore;

type Result<T, E = Error> = std::result::Result<T, E>;

const MINUTE: i64 = 60 * 1000;
/// How long somebody can look after the password, before it's asked for again.
pub const SESSION: i64 = 8 * 60 * MINUTE;
/// How long wrong passwords count, and how many there can be: from one address for one link, from one address for all links, and
/// for one link from everywhere.
pub const WINDOW: i64 = 15 * MINUTE;
pub const TRIES: usize = 5;
const TRIES_OF_ONE: usize = 20;
const TRIES_FOR_LINK: usize = 60;
/// How many links a landscape can have, and how many browsers can listen with one at once.
const MOST: i64 = 500;
const MOST_LISTENING: usize = 200;
/// The same from one address, so that nobody takes all of these places.
const MOST_FROM_ONE: usize = 40;
/// How many requests with links are worked on at once, and for how many of these something is drawn.
const WORKING: usize = 6;
const DRAWING: usize = 2;
/// About how much of what links show is kept in memory.
const KEPT: usize = 100 << 20;

/// Which model a link shows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "kebab-case", tag = "kind", content = "id")]
pub enum Source {
    /// How things are now, and each change to it.
    Live,
    Version(Id),
    Draft(Id),
}

/// Whether a link also has what's written next to the objects, and the files of documents. Those of before have neither.
pub const MORE: &str = "
ALTER TABLE links ADD COLUMN written INTEGER NOT NULL DEFAULT 0;
ALTER TABLE links ADD COLUMN files INTEGER NOT NULL DEFAULT 0;
";

pub struct Link {
    pub id: Id,
    pub landscape: Id,
    pub organization: Id,
    /// Only for those who manage it.
    pub name: String,
    pub what: Scope,
    pub inside: bool,
    pub beside: Beside,
    pub source: Source,
    /// The names that it has for records are made with it.
    salt: String,
    /// A hash, and never told.
    password: Option<String>,
    /// The pages that may have it in a frame.
    pub hosts: Vec<String>,
    pub ends: Option<i64>,
    pub created: i64,
    made_by: Option<String>,
    /// Whether the version or proposal that it was for was deleted.
    gone: bool,
}

const FIELDS: &str = "k.id, k.landscape, l.organization, k.name, k.what, k.inside, k.source, k.salt, k.password, k.hosts, k.ends, k.created,
    (SELECT u.name FROM names u WHERE u.id = k.made_by), k.gone, k.written, k.files FROM links k JOIN landscapes l ON l.id = k.landscape AND l.deleted IS NULL";

fn read<T: serde::de::DeserializeOwned>(r: &Row, i: usize) -> rusqlite::Result<T> {
    let s: String = r.get(i)?;
    serde_json::from_str(&s).map_err(|e| rusqlite::Error::FromSqlConversionFailure(i, rusqlite::types::Type::Text, Box::new(e)))
}

fn link(r: &Row) -> rusqlite::Result<Link> {
    Ok(Link {
        id: r.get(0)?,
        landscape: r.get(1)?,
        organization: r.get(2)?,
        name: r.get(3)?,
        what: read(r, 4)?,
        inside: r.get(5)?,
        source: read(r, 6)?,
        salt: r.get(7)?,
        password: r.get(8)?,
        hosts: read(r, 9)?,
        ends: r.get(10)?,
        created: r.get(11)?,
        made_by: r.get(12)?,
        gone: r.get(13)?,
        beside: Beside { written: r.get(14)?, files: r.get(15)? },
    })
}

// ------------------------------------------------------------- using a link

/// Why a link shows nothing.
#[derive(Debug, PartialEq)]
pub enum Shut {
    /// There's no such link, or not any more, or links are turned off. Which of these isn't told.
    Unknown,
    Ended,
    /// It has a password, which wasn't given yet or doesn't count any more.
    Password,
    /// Whoever wants to look has to say who they are first, or somebody may who isn't them.
    Sso,
    Wrong,
    TooMany,
    /// What it was for isn't there any more. How things are now is never shown instead.
    Gone(&'static str),
    Else(Error),
}

const VERSION_GONE: &str = "The version that this link showed was deleted.";
const DRAFT_GONE: &str = "The proposal that this link showed was merged, put aside or deleted.";
const PART_GONE: &str = "What this link showed was deleted.";

impl From<Error> for Shut {
    fn from(e: Error) -> Self {
        match e {
            Error::NotFound => Shut::Unknown,
            Error::TooMany => Shut::TooMany,
            e => Shut::Else(e),
        }
    }
}

impl From<rusqlite::Error> for Shut {
    fn from(e: rusqlite::Error) -> Self {
        Shut::Else(e.into())
    }
}

impl IntoResponse for Shut {
    fn into_response(self) -> Response {
        const ASK: &str = "Ask whoever gave it to you for a new one.";
        let (status, word, message) = match self {
            Shut::Unknown => (StatusCode::NOT_FOUND, "unknown", format!("This link doesn't work, or not any more. {ASK}")),
            Shut::Ended => (StatusCode::GONE, "ended", format!("This link was only for some time, and that's over. {ASK}")),
            Shut::Password => (StatusCode::UNAUTHORIZED, "password", "This link needs a password.".into()),
            Shut::Sso => (StatusCode::UNAUTHORIZED, "sso", "Whoever looks at this has to sign in first, with the single sign-on of the organization that it's from.".into()),
            Shut::Wrong => (StatusCode::UNAUTHORIZED, "wrong-password", "That isn't the password.".into()),
            Shut::TooMany => (StatusCode::TOO_MANY_REQUESTS, "too-many", "That was tried too often. Try again in a quarter of an hour.".into()),
            Shut::Gone(m) => (StatusCode::GONE, "gone", format!("{m} {ASK}")),
            Shut::Else(e) => return e.into_response(),
        };
        (status, Json(json!({ "error": word, "message": message }))).into_response()
    }
}

/// What a link shows, for as long as the landscape is the same, and what's set for the link.
struct Kept {
    seq: u64,
    inside: bool,
    beside: Beside,
    embeds: bool,
    shown: Arc<Shown>,
}

/// What's kept in memory for links that are used. Nothing in here lets anybody in.
pub struct Gate {
    pub work: Arc<Semaphore>,
    pub drawing: Arc<Semaphore>,
    /// Whoever makes something has one of these, by what it is, so that the others wait for it and don't make it too.
    turns: [Mutex<()>; 32],
    shown: Mutex<HashMap<Id, Kept>>,
    pictures: Mutex<Pictures>,
    tries: Mutex<HashMap<String, Vec<i64>>>,
    listening: Mutex<HashMap<Id, usize>>,
}

/// By what the link showed, the diagram, and whether it's dark.
type Which = (String, String, bool);

#[derive(Default)]
struct Pictures {
    /// Packed, as their many lines are several times as large.
    all: HashMap<Which, Arc<Vec<u8>>>,
    size: usize,
}

fn held<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Default for Gate {
    fn default() -> Self {
        Gate {
            work: Arc::new(Semaphore::new(WORKING)), drawing: Arc::new(Semaphore::new(DRAWING)), turns: std::array::from_fn(|_| Mutex::default()),
            shown: Default::default(), pictures: Default::default(), tries: Default::default(), listening: Default::default(),
        }
    }
}

impl Gate {
    pub(crate) fn turn(&self, what: &impl std::hash::Hash) -> std::sync::MutexGuard<'_, ()> {
        use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
        let n = BuildHasherDefault::<DefaultHasher>::default().hash_one(what) as usize;
        held(&self.turns[n % self.turns.len()])
    }

    /// A picture that was drawn before, or a new one.
    pub fn picture(&self, which: Which, draw: impl FnOnce() -> Result<Vec<u8>>) -> Result<Arc<Vec<u8>>> {
        if let Some(p) = held(&self.pictures).all.get(&which) {
            return Ok(p.clone());
        }
        let _turn = self.turn(&which);
        if let Some(p) = held(&self.pictures).all.get(&which) {
            return Ok(p.clone());
        }
        let p = Arc::new(draw()?);
        let mut kept = held(&self.pictures);
        if kept.size + p.len() > 64 << 20 {
            *kept = Pictures::default();
        }
        kept.size += p.len();
        kept.all.insert(which, p.clone());
        Ok(p)
    }

    /// Counts a try for a password, before it's looked at, so that many at once don't get around it.
    pub(crate) fn count_try(&self, link: &str, from: &str, now: i64) -> Result<(), Shut> {
        let mut all = held(&self.tries);
        if all.len() > 10_000 {
            all.retain(|_, l| l.iter().any(|t| now - t < WINDOW));
        }
        let keys = [(format!("{link} {from}"), TRIES), (format!("* {from}"), TRIES_OF_ONE), (format!("{link} *"), TRIES_FOR_LINK)];
        for (k, most) in &keys {
            let l = all.entry(k.clone()).or_default();
            l.retain(|t| now - t < WINDOW);
            if l.len() >= *most {
                return Err(Shut::TooMany);
            }
        }
        keys.into_iter().for_each(|(k, _)| all.entry(k).or_default().push(now));
        Ok(())
    }

    /// The last try was right, so it doesn't count.
    pub(crate) fn was_right(&self, link: &str, from: &str) {
        let mut all = held(&self.tries);
        all.remove(&format!("{link} {from}"));
        for k in [format!("* {from}"), format!("{link} *")] {
            all.get_mut(&k).map(Vec::pop);
        }
    }

    /// Somebody begins to listen, until what this gives is dropped.
    pub fn listens(self: &Arc<Self>, link: &str, from: &str) -> Result<Listening, Shut> {
        let mut all = held(&self.listening);
        let one = format!("{link} {from}");
        let n = |k: &str| all.get(k).copied().unwrap_or_default();
        // without knowing where they come from all would be one
        if n(link) >= MOST_LISTENING || from != "unknown" && n(&one) >= MOST_FROM_ONE {
            return Err(Shut::TooMany);
        }
        let keys = [link.to_string(), one];
        keys.iter().for_each(|k| *all.entry(k.clone()).or_default() += 1);
        Ok(Listening { gate: self.clone(), keys })
    }
}

pub struct Listening {
    gate: Arc<Gate>,
    keys: [String; 2],
}

impl Drop for Listening {
    fn drop(&mut self) {
        let mut all = held(&self.gate.listening);
        for k in &self.keys {
            if let Some(n) = all.get_mut(k) {
                *n -= 1;
                if *n == 0 {
                    all.remove(k);
                }
            }
        }
    }
}

/// A link that's there, in an organization that has links turned on. This alone doesn't let anybody see anything of a landscape.
pub fn known(s: &Service, token: &str) -> Result<Link, Shut> {
    let db = s.store.db();
    let l = db.query_row(&format!("SELECT {FIELDS} WHERE k.print = ?"), [print_of(token)], link).optional()?.ok_or(Shut::Unknown)?;
    if !settings_of(&db, &l.organization)?.links {
        return Err(Shut::Unknown);
    }
    crate::doors::fits(&db, &l.organization)?;
    if l.ends.is_some_and(|e| e <= s.now()) {
        return Err(Shut::Ended);
    }
    request::note(|n| (n.organization, n.landscape, n.target) = (Some(l.organization.clone()), Some(l.landscape.clone()), Some(("link", l.id.clone(), l.name.clone()))));
    Ok(l)
}

/// Finds the model that a link is for.
fn model_of(p: &Project, of: &Source) -> Result<(Model, Option<Label>), Shut> {
    match of {
        Source::Live => Ok((p.model.clone(), None)),
        Source::Version(id) => {
            let v = p.versions.iter().find(|v| v.id == *id).ok_or(Shut::Gone(VERSION_GONE))?;
            Ok(((*v.model).clone(), Some(Label::Version { name: redacted(&v.name), time: v.time })))
        }
        Source::Draft(id) => {
            let d = p.drafts.iter().find(|d| d.id == *id && d.status == DraftStatus::InProgress).ok_or(Shut::Gone(DRAFT_GONE))?;
            Ok((d.model.clone(), Some(Label::Proposal { name: redacted(&d.name) })))
        }
    }
}

/// What whoever has a link may see now. Everything that can be asked for with one begins here, each time, and is only ever taken
/// out of what this gives. `session` is what somebody got for the password.
pub fn reach(s: &Service, gate: &Gate, token: &str, session: Option<&str>) -> Result<(Link, Arc<Shown>), Shut> {
    let l = known(s, token)?;
    let mut guest = Guest::default();
    {
        let db = s.store.db();
        let named = settings_of(&db, &l.organization)?.links_sso;
        if named || l.password.is_some() {
            let has = session.map(|x| said(&db, &l.id, x, s.now())).transpose()?.flatten();
            if named {
                // it's asked each time, as the organization can have thought better of somebody
                let who = has.as_ref().and_then(|h| h.0.as_ref()).ok_or(Shut::Sso)?;
                if !crate::sso::is_active(&db, &l.organization)? || !crate::sso::is_guest(&db, &l.organization, who)? {
                    return Err(Shut::Sso);
                }
                guest.email = Some(who.clone());
            }
            if l.password.is_some() && !has.is_some_and(|h| h.1) {
                return Err(Shut::Password);
            }
        }
    }
    if let Some(r) = request::now() {
        let _ = r.guest.set(guest);
    }
    if l.gone {
        return Err(Shut::Gone(if matches!(l.source, Source::Version(_)) { VERSION_GONE } else { DRAFT_GONE }));
    }
    let (seq, found) = s.hub.look(&l.landscape, |x| (x.seq, model_of(x.project(), &l.source)))?;
    let (m, label) = found?;
    let embeds = !l.hosts.is_empty();
    let there = || held(&gate.shown).get(&l.id).filter(|k| (k.seq, k.inside, k.beside, k.embeds) == (seq, l.inside, l.beside, embeds)).map(|k| k.shown.clone());
    if let Some(x) = there() {
        return Ok((l, x));
    }
    let _turn = gate.turn(&l.id);
    if let Some(x) = there() {
        return Ok((l, x));
    }
    let x = Arc::new(Shown::with(&m, &l.what, l.inside, l.beside, label, embeds, &l.salt).ok_or(Shut::Gone(PART_GONE))?);
    let mut all = held(&gate.shown);
    // what's kept besides what's sent takes about three times as much
    if all.len() >= 64 || all.values().map(|k| 4 * k.shown.json.len()).sum::<usize>() + 4 * x.json.len() > KEPT {
        all.clear();
    }
    all.insert(l.id.clone(), Kept { seq, inside: l.inside, beside: l.beside, embeds, shown: x.clone() });
    Ok((l, x))
}

/// What a session for a link stands for: who that is, if they said so, and whether they know the password.
fn said(db: &crate::sql::Connection, link: &str, session: &str, now: i64) -> Result<Option<(Option<String>, bool)>> {
    let q = "SELECT who, password FROM link_sessions WHERE print = ? AND link = ? AND ends > ?";
    Ok(db.query_row(q, params![print_of(session), link, now], |r| Ok((r.get(0)?, r.get(1)?))).optional()?)
}

/// Gives a session to somebody who said who they are. They aren't in the organization by that, and have no account.
pub(crate) fn enter_as(s: &Service, token: &str, email: &str, until: Option<i64>) -> Result<String> {
    let l = known(s, token).map_err(|e| match e {
        Shut::Else(e) => e,
        _ => Error::Conflict("This link doesn't work, or not any more. Ask whoever gave it to you for a new one.".into()),
    })?;
    let (now, session) = (s.now(), secret());
    s.store.all(|t| {
        if !crate::sso::is_guest(t, &l.organization, email)? {
            return Err(Error::NotAllowed(format!("{email} isn't an address that this is shared with. Ask whoever gave you the link.")));
        }
        t.execute("DELETE FROM link_sessions WHERE ends <= ?", [now])?;
        let ends = until.unwrap_or(i64::MAX).min(now + SESSION);
        t.execute("INSERT INTO link_sessions (print, link, ends, who, password) VALUES (?, ?, ?, ?, 0)", params![print_of(&session), l.id, ends, email])?;
        Ok(())
    })?;
    Ok(session)
}

/// Gives a session for the right password. `from` is the address that it's tried from. If they said who they are before, as `had`, that still counts.
pub fn enter(s: &Service, gate: &Gate, token: &str, password: &str, from: &str, had: Option<&str>) -> Result<String, Shut> {
    let l = known(s, token)?;
    let now = s.now();
    if let Some(r) = request::now() {
        let _ = r.guest.set(Guest::default());
    }
    let Some(hash) = &l.password else { return Err(Shut::Unknown) };
    gate.count_try(&l.id, from, now)?;
    let hash_ = PasswordHash::new(hash).map_err(|e| Error::Broken(format!("the password of a link: {e}")))?;
    if password.len() > LONGEST || Argon2::default().verify_password(password.as_bytes(), &hash_).is_err() {
        return Err(Shut::Wrong);
    }
    gate.was_right(&l.id, from);
    let session = secret();
    let added = s.store.all(|t| {
        t.execute("DELETE FROM link_sessions WHERE ends <= ?", [now])?;
        // it can have been changed while this was worked out
        let q = "INSERT INTO link_sessions (print, link, ends, who) SELECT ?1, k.id, min(?2, COALESCE(h.ends, ?2)), h.who FROM links k LEFT JOIN link_sessions h ON h.print = ?5 AND h.link = k.id AND h.ends > ?6
            WHERE k.id = ?3 AND k.password = ?4";
        Ok(t.execute(q, params![print_of(&session), now + SESSION, l.id, hash, had.map(print_of), now])?)
    })?;
    if added == 1 { Ok(session) } else { Err(Shut::Wrong) }
}

// ---------------------------------------------------------- looking after them

const SHORTEST: usize = 8;
pub(crate) const LONGEST: usize = 200;

/// Argon2id, with what its own authors have as usual.
pub(crate) fn hashed(password: &str) -> Result<String> {
    if password.chars().count() < SHORTEST || password.len() > LONGEST {
        return Err(Error::Bad(format!("The password needs at least {SHORTEST} letters or signs, and at most {LONGEST}.")));
    }
    let salt = SaltString::encode_b64(&rand::random::<[u8; 16]>()).map_err(|e| Error::Broken(format!("a salt: {e}")))?;
    Ok(Argon2::default().hash_password(password.as_bytes(), &salt).map_err(|e| Error::Broken(format!("a password: {e}")))?.to_string())
}

/// A page that may have a link in a frame, as it's written for browsers: `https://wiki.example.com`, or `https://*.example.com` for all
/// that are below it. Anything else could be read as something more.
fn host(h: &str) -> Result<String> {
    let h = h.trim().trim_end_matches('/').to_ascii_lowercase();
    let bad = || Error::Bad(format!("“{h}” can't have a link in a frame. Write it like https://wiki.example.com or https://*.example.com."));
    let (scheme, rest) = h.split_once("://").ok_or_else(bad)?;
    let (name, port) = rest.split_once(':').map_or((rest, None), |(n, p)| (n, Some(p)));
    let plain = |n: &str| !n.is_empty() && n.len() < 250 && n.split('.').all(|l| !l.is_empty() && !l.starts_with('-') && !l.ends_with('-') && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
    let here = matches!(name, "localhost" | "127.0.0.1");
    let fine = match name.strip_prefix("*.") {
        // all pages there are would be too many
        Some(n) => plain(n) && n.contains('.'),
        None => plain(name) && (here || name.contains('.')),
    };
    let port_fine = port.is_none_or(|p| p.parse::<u16>().is_ok_and(|p| p > 0) && p.bytes().all(|b| b.is_ascii_digit()));
    let scheme_fine = scheme == "https" || scheme == "http" && here;
    if fine && port_fine && scheme_fine { Ok(h) } else { Err(bad()) }
}

fn hosts(l: &[String]) -> Result<Vec<String>> {
    if l.len() > 20 {
        return Err(Error::Bad("At most 20 pages can have a link in a frame.".into()));
    }
    let mut out: Vec<String> = vec![];
    for h in l.iter().filter(|h| !h.trim().is_empty()) {
        let h = host(h)?;
        if !out.contains(&h) {
            out.push(h);
        }
    }
    Ok(out)
}

/// Something that's missing, or there and empty, or there.
pub(crate) fn given<'de, T: Deserialize<'de>, D: Deserializer<'de>>(d: D) -> Result<Option<Option<T>>, D::Error> {
    Option::<T>::deserialize(d).map(Some)
}

/// What's asked for to have a new link. It has a password in it, so it's never written anywhere.
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NewLink {
    #[serde(default)]
    pub name: String,
    pub what: Scope,
    #[serde(default)]
    pub inside: bool,
    /// Also the contracts, channels and documents that are about what it shows.
    #[serde(default)]
    pub written: bool,
    /// Also the files that are attached to these documents.
    #[serde(default)]
    pub files: bool,
    #[serde(default = "live")]
    pub source: Source,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default)]
    pub hosts: Vec<String>,
    #[serde(default)]
    pub ends: Option<i64>,
    #[serde(default)]
    pub view: Option<View>,
}

fn live() -> Source {
    Source::Live
}

/// What to change of a link. What's left out stays, and null takes away a password or an end.
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChangedLink {
    name: Option<String>,
    inside: Option<bool>,
    written: Option<bool>,
    files: Option<bool>,
    #[serde(default, deserialize_with = "given")]
    password: Option<Option<String>>,
    hosts: Option<Vec<String>>,
    #[serde(default, deserialize_with = "given")]
    ends: Option<Option<i64>>,
}

/// A link for those who manage it. The address isn't in here, as nobody has it any more.
#[derive(Clone, Debug, PartialEq, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct LinkInfo {
    pub id: Id,
    pub name: String,
    pub what: Scope,
    /// What that's called now, if it's still there.
    pub what_name: Option<String>,
    pub inside: bool,
    /// Whether it also has the contracts, channels and documents that are about what it shows.
    pub written: bool,
    /// Whether it also has the files that are attached to these documents.
    pub files: bool,
    pub source: Source,
    pub source_name: Option<String>,
    pub password: bool,
    pub hosts: Vec<String>,
    pub ends: Option<i64>,
    pub created: i64,
    pub made_by: Option<String>,
    /// `works`, `off` if the organization has links turned off, `ended`, or `gone` if what it's for isn't there.
    pub state: &'static str,
}

fn what_name(m: &Model, what: &Scope) -> Option<String> {
    match what {
        Scope::Landscape => Some(m.landscape.name.clone()),
        Scope::Domain(i) => m.domains.get(i).map(|d| d.name.clone()),
        Scope::Object(i) => m.objects.get(i).map(|d| d.name.clone()),
        Scope::Diagram(i) => m.diagrams.get(i).map(|d| d.name.clone()),
        Scope::Flow(i) => m.flows.get(i).map(|d| d.name.clone()),
    }
}

fn source_name(p: &Project, of: &Source) -> Option<String> {
    match of {
        Source::Live => None,
        Source::Version(i) => p.versions.iter().find(|v| v.id == *i).map(|v| v.name.clone()),
        Source::Draft(i) => p.drafts.iter().find(|v| v.id == *i).map(|v| v.name.clone()),
    }
}

/// The code for a page that has a link in a frame. It's as wide as there's room, or as said.
pub fn snippet(address: &str, title: &str) -> String {
    let e = excalidraw_rs::export::escape;
    format!(
        "<iframe src=\"{}\" title=\"{}\" width=\"100%\" height=\"480\" style=\"border: 0\" loading=\"lazy\" referrerpolicy=\"no-referrer\" sandbox=\"allow-scripts allow-same-origin allow-popups allow-popups-to-escape-sandbox\"></iframe>",
        e(address),
        e(title)
    )
}

impl Service {
    pub(crate) fn info(&self, l: Link, on: bool) -> Result<LinkInfo> {
        let (what_name, source_name, there) = self.hub.look(&l.landscape, |x| {
            let m = model_of(x.project(), &l.source);
            (m.as_ref().ok().and_then(|m| what_name(&m.0, &l.what)), source_name(x.project(), &l.source), m.is_ok())
        })?;
        let state = match () {
            _ if !on => "off",
            _ if l.ends.is_some_and(|e| e <= self.now()) => "ended",
            _ if !there || what_name.is_none() => "gone",
            _ => "works",
        };
        Ok(LinkInfo {
            id: l.id,
            name: l.name,
            what: l.what,
            what_name,
            inside: l.inside,
            written: l.beside.written,
            files: l.beside.files,
            source: l.source,
            source_name,
            password: l.password.is_some(),
            hosts: l.hosts,
            ends: l.ends,
            created: l.created,
            made_by: l.made_by,
            state,
        })
    }

    pub(crate) fn link(&self, landscape: &str, id: &str) -> Result<Link> {
        let l = self.store.db().query_row(&format!("SELECT {FIELDS} WHERE k.landscape = ? AND k.id = ?"), params![landscape, id], link).optional()?;
        l.ok_or(Error::NotFound)
    }

    pub fn links(&self, landscape: &str, on: bool) -> Result<Vec<LinkInfo>> {
        let all: Vec<Link> = {
            let db = self.store.db();
            let mut q = db.prepare(&format!("SELECT {FIELDS} WHERE k.landscape = ? ORDER BY k.created DESC, k.id"))?;
            q.query_map([landscape], link)?.collect::<rusqlite::Result<_>>()?
        };
        all.into_iter().map(|l| self.info(l, on)).collect()
    }

    /// At the name of the organization, if it has one.
    fn address(&self, id: &str, token: &str, view: &str) -> Result<[String; 2]> {
        let at = {
            let db = self.store.db();
            let o: Id = db.query_row("SELECT l.organization FROM landscapes l JOIN links k ON k.landscape = l.id WHERE k.id = ?", [id], |r| r.get(0))?;
            self.address_of(&db, &o)?
        };
        Ok(["view", "embed"].map(|p| format!("{at}/{p}/{token}{}{view}", if view.is_empty() { "" } else { "#" })))
    }

    /// Makes a link, and gives it with its address. That's the only time anybody sees the address.
    pub fn add_link(&self, landscape: &str, by: &Caller, n: &NewLink) -> Result<Value> {
        self.add_link_as(&new_id(), landscape, by, n)
    }

    /// The same with an id that was made before. If it's there already, only the answer got lost, and the address along with it.
    pub fn add_link_as(&self, id: &str, landscape: &str, by: &Caller, n: &NewLink) -> Result<Value> {
        turned_on(by)?;
        match self.link(landscape, id) {
            Ok(l) => return Ok(json!({ "link": self.info(l, true)? })),
            Err(Error::NotFound) => {}
            Err(e) => return Err(e),
        }
        let hosts = hosts(&n.hosts)?;
        ends_later(n.ends, self.now())?;
        let password = n.password.as_deref().filter(|p| !p.is_empty()).map(hashed).transpose()?;
        let (m, label) = self.hub.look(landscape, |x| model_of(x.project(), &n.source))?.map_err(|_| Error::Bad("The version or proposal isn't there, or it's closed.".into()))?;
        let there = what_name(&m, &n.what).ok_or_else(|| Error::Bad("What the link is to show isn't there.".into()))?;
        let salt = secret();
        let shown = Shown::with(&m, &n.what, n.inside, Beside { written: n.written, files: n.written && n.files }, label, !hosts.is_empty(), &salt).ok_or_else(|| Error::Bad("There can't be a link to that.".into()))?;
        let view = n.view.as_ref().map(|v| shown.fragment(v)).transpose()?.unwrap_or_default();
        let name = if n.name.trim().is_empty() { there.clone() } else { n.name.clone() };
        let token = secret();
        self.store.all(|t| {
            let many: i64 = t.query_row("SELECT count(*) FROM links WHERE landscape = ?", [landscape], |r| r.get(0))?;
            if many >= MOST {
                return Err(Error::Conflict(format!("There are {MOST} links already. Revoke some that nobody needs any more.")));
            }
            t.execute(
                "INSERT INTO links (id, landscape, print, salt, name, what, inside, source, password, hosts, ends, made_by, created, written, files) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                params![id, landscape, print_of(&token), salt, named(&name)?, serde_json::to_string(&n.what)?, n.inside, serde_json::to_string(&n.source)?, password, serde_json::to_string(&hosts)?, n.ends, by.user, self.now(), n.written, n.written && n.files],
            )?;
            Ok(())
        })?;
        self.links_changed(landscape);
        let info = self.info(self.link(landscape, id)?, true)?;
        // whoever puts it into a page shouldn't give away a title that needs a password
        self.with_address(&info, &token, &view, if password.is_some() { "A diagram" } else { &there })
    }

    fn with_address(&self, info: &LinkInfo, token: &str, view: &str, title: &str) -> Result<Value> {
        let [address, embed] = self.address(&info.id, token, view)?;
        Ok(json!({ "link": info, "address": address, "embed": snippet(&embed, title) }))
    }

    /// Gives a link another address, and closes the old one.
    pub fn rotate_link(&self, landscape: &str, id: &str, by: &Caller) -> Result<Value> {
        turned_on(by)?;
        let token = secret();
        self.store.all(|t| {
            if t.execute("UPDATE links SET print = ? WHERE landscape = ? AND id = ?", params![print_of(&token), landscape, id])? == 0 {
                return Err(Error::NotFound);
            }
            t.execute("DELETE FROM link_sessions WHERE link = ?", [id])?;
            Ok(())
        })?;
        self.links_changed(landscape);
        let info = self.info(self.link(landscape, id)?, true)?;
        let title = info.what_name.clone().filter(|_| !info.password).unwrap_or("A diagram".into());
        self.with_address(&info, &token, "", &title)
    }

    pub fn change_link(&self, landscape: &str, id: &str, on: bool, c: &ChangedLink) -> Result<LinkInfo> {
        let name = c.name.as_deref().map(named).transpose()?;
        let hosts = c.hosts.as_deref().map(hosts).transpose()?;
        if let Some(e) = c.ends {
            ends_later(e, self.now())?;
        }
        let password = c.password.as_ref().map(|p| p.as_deref().filter(|p| !p.is_empty()).map(hashed).transpose()).transpose()?;
        self.store.all(|t| {
            let set = |field: &str, v: &dyn crate::sql::ToSql| t.execute(&format!("UPDATE links SET {field} = ? WHERE landscape = ? AND id = ?"), params![v, landscape, id]);
            if set("landscape", &landscape)? == 0 {
                return Err(Error::NotFound);
            }
            if let Some(n) = &name {
                set("name", n)?;
            }
            if let Some(i) = &c.inside {
                set("inside", i)?;
            }
            if let Some(w) = &c.written {
                set("written", w)?;
            }
            if let Some(f) = &c.files {
                set("files", f)?;
            }
            if let Some(h) = &hosts {
                set("hosts", &serde_json::to_string(h)?)?;
            }
            if let Some(e) = &c.ends {
                set("ends", e)?;
            }
            if let Some(p) = &password {
                set("password", p)?;
                // whoever knew the old one has to know the new one too
                t.execute("DELETE FROM link_sessions WHERE link = ?", [id])?;
            }
            Ok(())
        })?;
        self.links_changed(landscape);
        self.info(self.link(landscape, id)?, on)
    }

    /// Takes a link away for good, or all of them. Whoever has it open sees nothing any more.
    pub fn revoke_links(&self, landscape: &str, id: Option<&str>) -> Result<()> {
        let n = match id {
            Some(id) => self.store.db().execute("DELETE FROM links WHERE landscape = ? AND id = ?", params![landscape, id])?,
            None => self.store.db().execute("DELETE FROM links WHERE landscape = ?", [landscape])?.max(1),
        };
        self.links_changed(landscape);
        if n > 0 { Ok(()) } else { Err(Error::NotFound) }
    }

    /// Has whoever listens with a link look again whether they still may. Members are only told that something about links changed.
    fn links_changed(&self, landscape: &str) {
        self.hub.tell(landscape, CHANGED, json!({}), None);
    }
}

/// The name of the event for it.
pub const CHANGED: &str = "links";

pub(crate) fn turned_on(c: &Caller) -> Result<()> {
    if c.settings.links { Ok(()) } else { Err(Error::NotAllowed("Links are turned off for this organization. An admin can turn them on.".into())) }
}

pub(crate) fn ends_later(e: Option<i64>, now: i64) -> Result<()> {
    if e.is_some_and(|e| e <= now) { Err(Error::Bad("The link would have ended already.".into())) } else { Ok(()) }
}

// ----------------------------------------------------------------- over HTTP

/// For whoever may share a landscape. `docs/architecture/links.md` has what's sent.
pub fn routes() -> Router<App> {
    Router::new()
        .route("/landscapes/{l}/links", get(list).post(add).delete(revoke_all))
        .route("/landscapes/{l}/links/{i}", axum::routing::patch(change).delete(revoke))
        .route("/landscapes/{l}/links/{i}/rotate", post(rotate))
        .route("/landscapes/{l}/links/{i}/view", post(view))
}

/// What was sent, with an answer that doesn't repeat it, as there can be a password in it.
pub(crate) fn body<T: serde::de::DeserializeOwned>(b: &[u8]) -> Result<T> {
    serde_json::from_slice(b).map_err(|e| match e.classify() {
        serde_json::error::Category::Data => Error::Bad(format!("Something in this request isn't as it has to be, at line {}, column {}.", e.line(), e.column())),
        _ => Error::Bad("This isn't JSON.".into()),
    })
}

async fn list(State(s): State<App>, method: Method, headers: HeaderMap, Path(l): Path<String>) -> Result<Json<Value>> {
    let (_, c) = on_landscape(&s, &headers, &method, &l, Right::Share).await?;
    apart(move || Ok(Json(json!({ "on": c.settings.links, "links": s.links(&l, c.settings.links)? })))).await
}

async fn add(State(s): State<App>, method: Method, headers: HeaderMap, Path(l): Path<String>, b: axum::body::Bytes) -> Result<(StatusCode, Json<Value>)> {
    let (_, c) = on_landscape(&s, &headers, &method, &l, Right::Share).await?;
    apart(move || Ok((StatusCode::CREATED, Json(s.add_link(&l, &c, &body(&b)?)?)))).await
}

async fn change(State(s): State<App>, method: Method, headers: HeaderMap, Path((l, i)): Path<(String, String)>, b: axum::body::Bytes) -> Result<Json<Value>> {
    let ((_, c), i) = (on_landscape(&s, &headers, &method, &l, Right::Share).await?, checked(&i)?);
    apart(move || Ok(Json(json!(s.change_link(&l, &i, c.settings.links, &body(&b)?)?)))).await
}

async fn rotate(State(s): State<App>, method: Method, headers: HeaderMap, Path((l, i)): Path<(String, String)>) -> Result<Json<Value>> {
    let ((_, c), i) = (on_landscape(&s, &headers, &method, &l, Right::Share).await?, checked(&i)?);
    apart(move || Ok(Json(s.rotate_link(&l, &i, &c)?))).await
}

async fn revoke(State(s): State<App>, method: Method, headers: HeaderMap, Path((l, i)): Path<(String, String)>) -> Result<StatusCode> {
    let (_, i) = (on_landscape(&s, &headers, &method, &l, Right::Share).await?, checked(&i)?);
    apart(move || s.revoke_links(&l, Some(&i))).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn revoke_all(State(s): State<App>, method: Method, headers: HeaderMap, Path(l): Path<String>) -> Result<StatusCode> {
    on_landscape(&s, &headers, &method, &l, Right::Share).await?;
    apart(move || s.revoke_links(&l, None)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// What goes behind the `#` of a link that somebody has, to have it begin with something else.
async fn view(State(s): State<App>, method: Method, headers: HeaderMap, Path((l, i)): Path<(String, String)>, b: axum::body::Bytes) -> Result<Json<Value>> {
    let (_, i) = (on_landscape(&s, &headers, &method, &l, Right::Share).await?, checked(&i)?);
    apart(move || {
        let k = s.link(&l, &i)?;
        let gone = |_| Error::Conflict("What this link shows isn't there any more.".into());
        let (m, label) = s.hub.look(&l, |x| model_of(x.project(), &k.source))?.map_err(gone)?;
        let x = Shown::with(&m, &k.what, k.inside, k.beside, label, false, &k.salt).ok_or_else(|| Error::Conflict("What this link shows isn't there any more.".into()))?;
        Ok(Json(json!({ "fragment": x.fragment(&body::<View>(&b)?)? })))
    }).await
}
