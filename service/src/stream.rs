//! Sends the log on to where a company collects such things (E10). It has nothing to do with webhooks: it's one place for each organization,
//! chosen by a person, with a secret of its own, and it's told of all that's in the log and not only of what's changed.
//!
//! What's sent is read from the log itself, in order, and how far it got is only noted once the other side said that it has it. So nothing is
//! left out, however long it was away and whatever ended in between. The same can come twice, with the same ids.

use crate::api::{App, apart};
use crate::asked::Who;
use crate::audit::{Entry, after};
use crate::error::{Error, Result, checked};
use crate::hooks::{Rotation, mac, shown, signature};
use crate::keys::people_only;
use crate::mail::{self, Mail};
use crate::orgs::admin;
use crate::outside::Refused;
use crate::sql::{Connection, OptionalExtension, params};
use crate::{Service, new_id, print_of, request};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use excalidraw_rs::architecture::Id;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::Duration;
use tokio::task::JoinSet;

pub const TABLES: &str = "
CREATE TABLE audit_streams (
  organization TEXT PRIMARY KEY REFERENCES organizations ON DELETE CASCADE, id TEXT NOT NULL, url TEXT NOT NULL, actions TEXT NOT NULL, active INTEGER NOT NULL,
  salt TEXT NOT NULL, print TEXT NOT NULL, old_salt TEXT, old_ends INTEGER, made_by TEXT NOT NULL, created INTEGER NOT NULL, edited INTEGER NOT NULL DEFAULT 0,
  at INTEGER NOT NULL, worked INTEGER, failing INTEGER, why TEXT, status INTEGER, tries INTEGER NOT NULL DEFAULT 0, due INTEGER NOT NULL DEFAULT 0, taken INTEGER,
  told INTEGER, lost INTEGER NOT NULL DEFAULT 0
) STRICT;
";

const SECOND: i64 = 1000;
const MINUTE: i64 = 60 * SECOND;
const HOUR: i64 = 60 * MINUTE;
/// How long it waits after it didn't work, and from then on after each time. It never gives up.
const AGAIN: [i64; 5] = [10 * SECOND, MINUTE, 5 * MINUTE, 30 * MINUTE, HOUR];
/// Whoever took some and says nothing for this long isn't there any more.
const SENDING: i64 = MINUTE;
/// How many are sent at once.
const MOST: usize = 100;
/// And about how much that is at most.
const LONGEST: usize = 512 * 1024;
/// Admins are told if nothing gets through for this long.
const QUIET: i64 = 6 * HOUR;

/// What the other side gets. In the header `webhook-signature` is what shows that it's from here, as Standard Webhooks has it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Batch {
    /// `audit.entries`, or `audit.test` for one that was only sent to see whether it gets there.
    #[serde(rename = "type")]
    pub kind: String,
    pub organization: Id,
    /// In order, the oldest first.
    pub entries: Vec<Entry>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Stream {
    pub url: String,
    /// Such as `session` or `landscape.changed`. Everything, if there's none.
    pub actions: Vec<String>,
    pub active: bool,
    /// The number of the last entry that got there, and of the last one there is.
    pub at: i64,
    pub last: i64,
    /// How many are still to be sent.
    pub waiting: i64,
    pub worked: Option<i64>,
    pub failing: Option<i64>,
    /// `answered`, `no-address`, `no-connection`, `too-slow` or `secret-gone`.
    pub why: Option<String>,
    pub status: Option<i64>,
    /// When it's tried next.
    pub next: Option<i64>,
    pub old_ends: Option<i64>,
    /// How many were forgotten before they could be sent.
    pub lost: i64,
    pub made_by: String,
    pub created: i64,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NewStream {
    pub url: String,
    #[serde(default)]
    pub actions: Vec<String>,
    #[serde(default = "yes")]
    pub active: bool,
    /// For a new one: whether what's in the log already is sent too.
    #[serde(default)]
    pub all: bool,
}

fn yes() -> bool {
    true
}

fn wants(actions: &[String], a: &str) -> bool {
    actions.is_empty() || actions.iter().any(|x| x == a || a.strip_prefix(x.as_str()).is_some_and(|r| r.starts_with('.')))
}

struct Job {
    organization: Id,
    id: Id,
    edited: i64,
    url: String,
    secrets: Vec<Vec<u8>>,
    /// The number of the last one in here, or of the last one that isn't wanted after it.
    at: i64,
    event: String,
    body: String,
}

impl Service {
    pub fn stream(&self, organization: &str, user: &str) -> Result<Option<Stream>> {
        self.may_audit(organization, user)?;
        let db = self.store.db();
        let q = "SELECT s.url, s.actions, s.active, s.at, o.audited, s.worked, s.failing, s.why, s.status, CASE WHEN s.failing IS NOT NULL THEN s.due END, s.old_ends, s.lost, COALESCE(u.name, ''), s.created
            FROM audit_streams s JOIN organizations o ON o.id = s.organization LEFT JOIN users u ON u.id = s.made_by WHERE s.organization = ?";
        let found = db.query_row(q, [organization], |r| {
            let (at, last): (i64, i64) = (r.get(3)?, r.get(4)?);
            Ok((r.get::<_, String>(1)?, Stream {
                url: r.get(0)?, actions: vec![], active: r.get(2)?, at, last, waiting: last - at, worked: r.get(5)?, failing: r.get(6)?, why: r.get(7)?, status: r.get(8)?, next: r.get(9)?, old_ends: r.get(10)?,
                lost: r.get(11)?, made_by: r.get(12)?, created: r.get(13)?,
            }))
        }).optional()?;
        found.map(|(a, mut s)| {
            s.actions = serde_json::from_str(&a)?;
            Ok(s)
        }).transpose()
    }

    /// Sets where the log goes. Gives the secret if it's a new one, or goes somewhere else now, as whoever was there before knows the old one.
    pub fn set_stream(&self, organization: &str, user: &str, n: &NewStream) -> Result<Option<String>> {
        self.may_audit(organization, user)?;
        let actions: Vec<String> = n.actions.iter().map(|a| a.trim().to_string()).filter(|a| !a.is_empty()).collect();
        if actions.len() > 50 || actions.iter().any(|a| a.len() > 60 || !a.bytes().all(|b| b.is_ascii_lowercase() || b == b'.' || b == b'-')) {
            return Err(Error::Bad("What's to be sent is like session, or landscape.changed.".into()));
        }
        let url = self.config.outside.may_be(&n.url)?;
        let (salt, secret) = self.new_hook_secret()?;
        self.store.all(|t| {
            admin(t, organization, user)?;
            people_only(t, user, "Only a person decides where the log goes.")?;
            let was: Option<(String, bool)> = t.query_row("SELECT url, active FROM audit_streams WHERE organization = ?", [organization], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
            let last: i64 = t.query_row("SELECT audited FROM organizations WHERE id = ?", [organization], |r| r.get(0))?;
            let actions = serde_json::to_string(&actions)?;
            let elsewhere = was.as_ref().is_none_or(|w| crate::outside::origin(&w.0) != crate::outside::origin(url.as_str()));
            if was.is_none() {
                let q = "INSERT INTO audit_streams (organization, id, url, actions, active, salt, print, made_by, created, at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)";
                t.execute(q, params![organization, new_id(), url.as_str(), actions, n.active, salt, print_of(&shown(&secret)), user, self.now(), if n.all { 0 } else { last }])?;
            } else {
                // it goes on where it was
                let q = "UPDATE audit_streams SET url = ?1, actions = ?2, active = ?3, edited = edited + 1, due = 0, tries = 0, taken = NULL, failing = NULL, why = NULL, status = NULL, told = NULL WHERE organization = ?4";
                t.execute(q, params![url.as_str(), actions, n.active, organization])?;
                if elsewhere {
                    let q = "UPDATE audit_streams SET salt = ?, print = ?, old_salt = NULL, old_ends = NULL WHERE organization = ?";
                    t.execute(q, params![salt, print_of(&shown(&secret)), organization])?;
                }
            }
            request::detail("actions", serde_json::from_str::<Value>(&actions)?);
            Ok(elsewhere.then(|| shown(&secret)))
        })
    }

    pub fn delete_stream(&self, organization: &str, user: &str) -> Result<()> {
        self.may_audit(organization, user)?;
        match self.store.db().execute("DELETE FROM audit_streams WHERE organization = ?", [organization])? {
            0 => Err(Error::NotFound),
            _ => Ok(()),
        }
    }

    /// Gives it another secret. For some hours it's signed with the one before too.
    pub fn change_stream_secret(&self, organization: &str, user: &str, hours: u32) -> Result<String> {
        self.may_audit(organization, user)?;
        if hours > 7 * 24 {
            return Err(Error::Bad("The one before it can go on for a week at most.".into()));
        }
        let (salt, secret) = self.new_hook_secret()?;
        let q = "UPDATE audit_streams SET old_salt = CASE WHEN ?1 > 0 THEN salt END, old_ends = CASE WHEN ?1 > 0 THEN ?2 END, salt = ?3, print = ?4, edited = edited + 1, taken = NULL, due = 0 WHERE organization = ?5";
        match self.store.db().execute(q, params![hours, self.now() + i64::from(hours) * HOUR, salt, print_of(&shown(&secret)), organization])? {
            0 => Err(Error::NotFound),
            _ => Ok(shown(&secret)),
        }
    }

    fn stream_secrets(&self, t: &Connection, organization: &str) -> Result<Option<Vec<Vec<u8>>>> {
        let q = "SELECT salt, print, CASE WHEN old_ends > ? THEN old_salt END FROM audit_streams WHERE organization = ?";
        let (salt, print, old): (String, String, Option<String>) = t.query_row(q, params![self.now(), organization], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
        let Some(key) = self.hook_key(false)? else { return Ok(None) };
        let now = mac(&key, salt.as_bytes());
        Ok((print_of(&shown(&now)) == print).then(|| [Some(now), old.map(|o| mac(&key, o.as_bytes()))].into_iter().flatten().collect()))
    }

    /// Takes what each of them gets next. Nobody else sends to the same one until it's settled.
    fn take_entries(&self) -> Result<Vec<Job>> {
        let now = self.now();
        self.store.all(|t| {
            let q = "SELECT s.organization, s.id, s.edited, s.url, s.actions, s.at FROM audit_streams s JOIN organizations o ON o.id = s.organization
                WHERE s.active <> 0 AND o.audited > s.at AND s.due <= ?1 AND (s.taken IS NULL OR s.taken <= ?2) ORDER BY s.due LIMIT 32";
            type Due = (Id, Id, i64, String, String, i64);
            let due: Vec<Due> = t.prepare_cached(q)?.query_map(params![now, now - SENDING], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)))?.collect::<rusqlite::Result<_>>()?;
            let mut out = vec![];
            for (organization, id, edited, url, actions, at) in due {
                let actions: Vec<String> = serde_json::from_str(&actions)?;
                let mut all = after(t, &organization, at, MOST)?;
                let mut size = 0;
                let fit = all.iter().take_while(|e| {
                    size += e.details.values().map(|v| v.to_string().len()).sum::<usize>() + 1000;
                    size <= LONGEST
                }).count();
                all.truncate(fit.max(1));
                let last: i64 = match all.last() {
                    Some(e) => e.number,
                    None => t.query_row("SELECT audited FROM organizations WHERE id = ?", [&organization], |r| r.get(0))?,
                };
                // what was forgotten while nothing got through
                let gap = all.first().map_or(last, |e| e.number - 1) - at;
                if gap > 0 {
                    t.execute("UPDATE audit_streams SET lost = lost + ?1, at = at + ?1 WHERE organization = ?2", params![gap, organization])?;
                }
                let entries: Vec<Entry> = all.into_iter().filter(|e| wants(&actions, &e.action)).collect();
                if entries.is_empty() {
                    t.execute("UPDATE audit_streams SET at = ? WHERE organization = ?", params![last, organization])?;
                    continue;
                }
                let Some(secrets) = self.stream_secrets(t, &organization)? else {
                    t.execute("UPDATE audit_streams SET failing = COALESCE(failing, ?1), why = 'secret-gone', due = ?2 WHERE organization = ?3", params![now, now + HOUR, organization])?;
                    continue;
                };
                let event = format!("aud_{}", &print_of(&format!("{id} {} {}", entries[0].id, entries[entries.len() - 1].id))[..32]);
                let body = serde_json::to_string(&Batch { kind: "audit.entries".into(), organization: organization.clone(), entries })?;
                t.execute("UPDATE audit_streams SET taken = ?, tries = tries + 1 WHERE organization = ?", params![now, organization])?;
                out.push(Job { organization, id, edited, url, secrets, at: last, event, body });
            }
            Ok(out)
        })
    }

    fn settle_entries(&self, j: &Job, done: std::result::Result<u16, Refused>) -> Result<()> {
        let now = self.now();
        self.store.all(|t| {
            // somebody changed it meanwhile, so it's another one
            let same = "organization = ? AND id = ? AND edited = ?";
            if let Ok(s) = done
                && (200..300).contains(&s)
            {
                let q = format!("UPDATE audit_streams SET at = max(at, ?), worked = ?, failing = NULL, why = NULL, status = ?, tries = 0, due = 0, taken = NULL, told = NULL WHERE {same}");
                t.execute(&q, params![j.at, now, s, j.organization, j.id, j.edited])?;
                return Ok(());
            }
            let (status, why) = match done {
                Ok(s) => (Some(s), "answered"),
                Err(r) => (None, r.word()),
            };
            let tries: Option<i64> = t.query_row(&format!("SELECT tries FROM audit_streams WHERE {same}"), params![j.organization, j.id, j.edited], |r| r.get(0)).optional()?;
            let Some(tries) = tries else { return Ok(()) };
            let wait = AGAIN[(tries.max(1) as usize - 1).min(AGAIN.len() - 1)];
            let q = "UPDATE audit_streams SET failing = COALESCE(failing, ?1), why = ?2, status = ?3, due = ?4, taken = NULL WHERE organization = ?5 RETURNING failing, told IS NOT NULL";
            let (failing, told): (i64, bool) = t.query_row(q, params![now, why, status, now + wait, j.organization], |r| Ok((r.get(0)?, r.get(1)?)))?;
            if now - failing >= QUIET && !told {
                t.execute("UPDATE audit_streams SET told = ? WHERE organization = ?", params![now, j.organization])?;
                self.tell_of_stream(t, &j.organization, failing)?;
            }
            Ok(())
        })
    }

    fn tell_of_stream(&self, t: &Connection, organization: &str, since: i64) -> Result<()> {
        if !self.has_mail() {
            return Ok(());
        }
        let name = mail::name(&crate::invites::organization_name(t, organization)?);
        let text = format!("The log of {name} on Excalipanel hasn't got to where it's to be sent for hours. Nothing is lost: it's kept, and tried again each hour.\n\nLook at it here:\n\n{}/o/{organization}/audit\n\nYou're told because you're an admin there.\n", self.config.address);
        let mut q = t.prepare_cached("SELECT u.id, u.email FROM members m JOIN users u ON u.id = m.user WHERE m.organization = ? AND m.role = 'admin'")?;
        for a in q.query_map([organization], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
            let (user, to) = a?;
            mail::put(t, &format!("audit/{organization}/{since}/{user}"), &Mail { to, subject: format!("The log of {name} isn't getting through"), text: text.clone() }, self.now())?;
        }
        Ok(())
    }
}

async fn post_to(s: &Arc<Service>, url: &str, secrets: &[Vec<u8>], event: &str, body: String) -> std::result::Result<u16, Refused> {
    let seconds = s.now().div_euclid(1000);
    let headers = [("webhook-id", event.to_string()), ("webhook-timestamp", seconds.to_string()), ("webhook-signature", signature(secrets, event, seconds, &body))];
    s.config.outside.post(url, headers, body).await
}

/// Sends all that's due, and gives how many times that was. With `forever` it goes on with what comes.
pub async fn send(s: Arc<Service>, forever: bool) -> Result<usize> {
    let (mut going, mut count) = (JoinSet::new(), 0);
    loop {
        s.usable().await;
        let t = s.clone();
        match apart(move || t.take_entries()).await {
            Ok(l) => {
                for j in l {
                    let s = s.clone();
                    going.spawn(async move {
                        let done = post_to(&s, &j.url, &j.secrets, &j.event, j.body.clone()).await;
                        if let Err(e) = apart(move || s.settle_entries(&j, done)).await {
                            eprintln!("the log that was sent: {e}");
                        }
                    });
                }
            }
            Err(e) if forever => eprintln!("sending the log: {e}"),
            Err(e) => return Err(e),
        }
        if going.is_empty() && !forever {
            return Ok(count);
        }
        tokio::select! {
            Some(_) = going.join_next() => count += 1,
            _ = tokio::time::sleep(Duration::from_secs(1)) => {}
        }
    }
}

// -------------------------------------------------------- for the page of an organization

pub fn routes() -> Router<App> {
    Router::new()
        .route("/organizations/{o}/audit/stream", get(look).put(set).delete(remove))
        .route("/organizations/{o}/audit/stream/secret", post(secret))
        .route("/organizations/{o}/audit/stream/test", post(test))
}

async fn look(State(s): State<App>, Who(me): Who, Path(o): Path<String>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || Ok(Json(json!({ "stream": s.stream(&o, &me.user)? })))).await
}

async fn set(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Json(n): Json<NewStream>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || {
        let secret = s.set_stream(&o, &me.user, &n)?;
        Ok(Json(json!({ "stream": s.stream(&o, &me.user)?, "secret": secret })))
    }).await
}

async fn remove(State(s): State<App>, Who(me): Who, Path(o): Path<String>) -> Result<StatusCode> {
    let o = checked(&o)?;
    apart(move || s.delete_stream(&o, &me.user)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn secret(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Json(r): Json<Rotation>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || Ok(Json(json!({ "secret": s.change_stream_secret(&o, &me.user, r.hours)? })))).await
}

/// Sends one with nothing in it, and tells what was answered. How far it got stays as it is.
async fn test(State(s): State<App>, Who(me): Who, Path(o): Path<String>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    let (t, p) = (s.clone(), o.clone());
    let (url, secrets) = apart(move || {
        t.may_audit(&p, &me.user)?;
        let db = t.store.db();
        let url: String = db.query_row("SELECT url FROM audit_streams WHERE organization = ?", [&p], |r| r.get(0)).optional()?.ok_or(Error::NotFound)?;
        let secrets = t.stream_secrets(&db, &p)?.ok_or_else(|| Error::Conflict("Its secret can't be used any more. Change it first.".into()))?;
        Ok((url, secrets))
    }).await?;
    let body = serde_json::to_string(&Batch { kind: "audit.test".into(), organization: o, entries: vec![] })?;
    Ok(Json(match post_to(&s, &url, &secrets, &format!("aud_{}", new_id()), body).await {
        Ok(status) => json!({ "arrived": (200..300).contains(&status), "status": status }),
        Err(r) => json!({ "arrived": false, "why": r.word() }),
    }))
}
