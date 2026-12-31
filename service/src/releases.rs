//! Updates of the server that are announced before they're done (E07), and what shows afterwards that they were. Whoever runs the server says when
//! one is planned, and everybody who's concerned hears of it in time. What's promised to whom is between people, and not in here.

use crate::api::{App, apart};
use crate::asked::Who;
use crate::error::{Error, Result, checked};
use crate::identity::Me;
use crate::mail::{self, Mail};
use crate::sql::{OptionalExtension, Row, params};
use crate::store::Store;
use crate::{Service, new_id, record};
use axum::extract::{Path, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const TABLES: &str = "
CREATE TABLE releases (
  id TEXT PRIMARY KEY, version TEXT NOT NULL, starts INTEGER NOT NULL, minutes INTEGER NOT NULL, about TEXT NOT NULL, urgent TEXT NOT NULL, created INTEGER NOT NULL,
  reminded INTEGER, ended INTEGER, outcome TEXT NOT NULL DEFAULT ''
) STRICT;
";

const HOUR: i64 = 60 * 60 * 1000;
/// Whoever was told is told again so long before it.
const AGAIN: i64 = 24 * HOUR;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub id: String,
    pub version: String,
    pub starts: i64,
    /// How long nobody can work, about.
    pub minutes: i64,
    /// What's new or different.
    pub about: String,
    /// Why there wasn't as much notice as usual, if so.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub urgent: String,
    pub created: i64,
    pub ended: Option<i64>,
    /// `done` or `called-off`, once it's over.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub outcome: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Planned {
    pub version: String,
    pub starts: i64,
    pub minutes: i64,
    pub about: String,
    #[serde(default)]
    pub urgent: String,
}

const FIELDS: &str = "SELECT id, version, starts, minutes, about, urgent, created, ended, outcome FROM releases";

fn read(r: &Row) -> rusqlite::Result<Release> {
    Ok(Release { id: r.get(0)?, version: r.get(1)?, starts: r.get(2)?, minutes: r.get(3)?, about: r.get(4)?, urgent: r.get(5)?, created: r.get(6)?, ended: r.get(7)?, outcome: r.get(8)? })
}

fn at(t: i64) -> String {
    chrono::DateTime::from_timestamp_millis(t).unwrap_or_default().format("%Y-%m-%d %H:%M UTC").to_string()
}

impl Service {
    pub fn runs_it(&self, me: &Me) -> Result<()> {
        // others aren't told that there's something to look at
        if self.is_operator(me) { Ok(()) } else { Err(Error::NotFound) }
    }

    /// Announces an update. Admins of all organizations get a mail, and everybody sees it on the pages.
    pub fn plan_release(&self, me: &Me, n: &Planned) -> Result<Release> {
        self.runs_it(me)?;
        let now = self.now();
        let [version, about, urgent] = [&n.version, &n.about, &n.urgent].map(|s| s.trim().to_string());
        if version.is_empty() || version.len() > 60 || about.is_empty() || about.len() > 4000 || urgent.len() > 1000 {
            return Err(Error::Bad("Say which version it is, and what changes.".into()));
        }
        if !(1..=24 * 60).contains(&n.minutes) || n.starts <= now || n.starts > now + 365 * 24 * HOUR {
            return Err(Error::Bad("Say when it begins, within a year, and how many minutes it takes, a day at most.".into()));
        }
        let notice = i64::from(self.config.notice);
        if n.starts - now < notice * HOUR && urgent.is_empty() {
            return Err(Error::Conflict(format!("People are told {notice} hours before. If it can't wait for that long, say why.")));
        }
        let id = new_id();
        self.store.all(|t| {
            if t.query_row("SELECT 1 FROM releases WHERE ended IS NULL", [], |_| Ok(())).optional()?.is_some() {
                return Err(Error::Conflict("There's an update planned already. Call that one off first, or say that it's done.".into()));
            }
            let q = "INSERT INTO releases (id, version, starts, minutes, about, urgent, created) VALUES (?, ?, ?, ?, ?, ?, ?)";
            t.execute(q, params![id, version, n.starts, n.minutes, about, urgent, now])?;
            let told = self.tell_admins(t, &id, "planned", &format!("Diagrams: an update on {}", at(n.starts)), &words(&version, n.starts, n.minutes, &about, &urgent, &self.config.address))?;
            let details = json!({ "release": id, "version": version, "starts": n.starts, "minutes": n.minutes, "hoursOfNotice": (n.starts - now) / HOUR, "told": told, "urgent": urgent, "by": me.email });
            record::add(t, now, "release.announced", true, &details)?;
            one(t, &id)
        })
    }

    fn tell_admins(&self, t: &crate::sql::Connection, id: &str, what: &str, subject: &str, text: &str) -> Result<usize> {
        if !self.has_mail() {
            return Ok(0);
        }
        let q = "SELECT DISTINCT u.id, u.email FROM members m JOIN users u ON u.id = m.user WHERE m.role = 'admin' ORDER BY u.id";
        let all: Vec<(String, String)> = t.prepare_cached(q)?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
        for (user, to) in &all {
            mail::put(t, &format!("release/{id}/{what}/{user}"), &Mail { to: to.clone(), subject: subject.into(), text: text.into() }, self.now())?;
        }
        Ok(all.len())
    }

    /// The one that's planned, for everybody.
    pub fn planned(&self) -> Result<Option<Release>> {
        Ok(self.store.db().query_row(&format!("{FIELDS} WHERE ended IS NULL"), [], read).optional()?)
    }

    pub fn releases(&self, me: &Me) -> Result<Vec<Release>> {
        self.runs_it(me)?;
        let db = self.store.db();
        let mut q = db.prepare_cached(&format!("{FIELDS} ORDER BY starts DESC LIMIT 100"))?;
        Ok(q.query_map([], read)?.collect::<rusqlite::Result<_>>()?)
    }

    /// Says that it's done, or that nothing comes of it. If it's called off, whoever was told of it is told that as well.
    pub fn end_release(&self, me: &Me, id: &str, done: bool) -> Result<()> {
        self.runs_it(me)?;
        let now = self.now();
        self.store.all(|t| {
            let r = one(t, id)?;
            if r.ended.is_some() {
                return Err(Error::Conflict("It's over already.".into()));
            }
            if done && now < r.starts {
                return Err(Error::Conflict("It hasn't begun yet.".into()));
            }
            t.execute("UPDATE releases SET ended = ?, outcome = ? WHERE id = ?", params![now, if done { "done" } else { "called-off" }, id])?;
            if !done {
                mail::take_back(t, &format!("release/{id}/"))?;
                self.tell_admins(t, id, "called-off", "Diagrams: the update is called off", &format!("The update to {} that was planned for {} is called off. Everything stays as it is.\n", r.version, at(r.starts)))?;
            }
            record::add(t, now, if done { "release.done" } else { "release.called-off" }, true, &json!({ "release": id, "version": r.version, "by": me.email }))
        })
    }

    /// Tells everybody again a day before.
    pub fn remind_of_release(&self) -> Result<usize> {
        let now = self.now();
        self.store.all(|t| {
            let q = format!("{FIELDS} WHERE ended IS NULL AND reminded IS NULL AND starts > ?1 AND starts < ?1 + ?2 AND created < starts - ?2 - ?3");
            let Some(r) = t.query_row(&q, params![now, AGAIN, HOUR], read).optional()? else { return Ok(0) };
            t.execute("UPDATE releases SET reminded = ? WHERE id = ?", params![now, r.id])?;
            let n = self.tell_admins(t, &r.id, "soon", &format!("Diagrams: the update is on {}", at(r.starts)), &words(&r.version, r.starts, r.minutes, &r.about, "", &self.config.address))?;
            record::add(t, now, "release.reminded", true, &json!({ "release": r.id, "version": r.version, "told": n }))?;
            Ok(1)
        })
    }

    /// Notes that another version runs than the last time, and what was done for that. If it's the one that was planned, that's done.
    pub(crate) fn note_version(&self) -> Result<()> {
        let (now, new) = (self.now(), env!("CARGO_PKG_VERSION"));
        let left = self.config.data.join(crate::backups::WENT_BACK);
        if let Ok(note) = std::fs::read_to_string(&left) {
            let v: Value = serde_json::from_str(&note).unwrap_or_default();
            self.store.all(|t| record::add(t, v["time"].as_i64().unwrap_or(now), "version.went-back", true, &v))?;
            std::fs::remove_file(&left)?;
        }
        self.store.all(|t| {
            let get = |k: &str| t.query_row("SELECT value FROM about WHERE key = ?", [k], |r| r.get::<_, String>(0)).optional();
            let (was, stage, before) = (get("version")?, get("steps")?, get("before")?);
            let steps = Store::steps().to_string();
            if was.as_deref() == Some(new) && stage.as_deref() == Some(steps.as_str()) {
                return Ok(());
            }
            let planned = t.query_row(&format!("{FIELDS} WHERE ended IS NULL AND starts <= ? AND version = ?"), params![now, new], read).optional()?;
            if let Some(r) = &planned {
                t.execute("UPDATE releases SET ended = ?, outcome = 'done' WHERE id = ?", params![now, r.id])?;
            }
            for (k, v) in [("version", new), ("steps", steps.as_str())] {
                t.execute("INSERT INTO about (key, value) VALUES (?, ?) ON CONFLICT (key) DO UPDATE SET value = excluded.value", [k, v])?;
            }
            t.execute("DELETE FROM about WHERE key = 'before'", [])?;
            let details = json!({ "version": new, "before": was, "database": steps, "databaseBefore": stage, "backup": before, "release": planned.map(|r| r.id) });
            record::add(t, now, "version.started", true, &details)
        })
    }

    /// What there is to show, as it is and was. What nobody did or tried says so.
    pub fn evidence(&self) -> Result<Value> {
        let place = self.whereabouts(None)?;
        let db = self.store.db();
        let count = |q: &str| db.query_row(q, [], |r| r.get::<_, i64>(0));
        let needed = count("SELECT count(*) FROM sso WHERE required <> 0")?;
        let last = |k: &str| record::last(&db, k);
        let check = |what: &str, state: &str, shown: Value| json!({ "what": what, "state": state, "shown": shown });
        let yes = |b: bool| if b { "yes" } else { "no" };
        let (rehearsed, started, announced) = (last("restore.rehearsed")?, last("version.started")?, last("release.announced")?);
        let went_back = last("version.went-back")?;
        let checks = vec![
            check("It's only reached with encryption", yes(self.config.is_secure()), json!(self.config.address)),
            check("What it keeps is encrypted", match &self.config.key {
                None if self.config.database.is_some() => "not by this server: it's in Postgres, and whoever runs that has to see to it. Backups aren't",
                Some(_) if self.config.database.is_some() => "only backups. The rest is in Postgres, and whoever runs that has to see to it",
                None => "no",
                Some(k) if k.host().is_some() => "yes, with a key that a key service has",
                // where that is, the program can't know
                Some(_) => "yes, with a key in a file. It only helps if that's somewhere else",
            }, if self.config.database.is_some() { place["database"].clone() } else { place["encryption"].clone() }),
            check("There's a backup from the last two days", yes(place["backups"]["last"].as_i64().is_some_and(|t| self.now() - t < 48 * HOUR)), place["backups"].clone()),
            check("Everything was got back from a backup in the last month", yes(rehearsed.as_ref().is_some_and(|r| r["worked"] == true && self.now() - r["time"].as_i64().unwrap_or(0) < 31 * 24 * HOUR)), json!(rehearsed)),
            check("The version before can be gone back to", if went_back.is_some() { "done once" } else { "not tried here" }, json!(went_back)),
            check("Updates are announced", if announced.is_some() { "yes" } else { "none was yet" }, json!(announced)),
            check("Which version runs since when is known", yes(started.is_some()), json!(started)),
            check("Organizations that need single sign-on", &format!("{needed} of {}", count("SELECT count(*) FROM organizations")?), Value::Null),
        ];
        let releases: Vec<Release> = db.prepare(&format!("{FIELDS} ORDER BY starts"))?.query_map([], read)?.collect::<rusqlite::Result<_>>()?;
        Ok(json!({
            "made": self.now(), "place": place, "checks": checks, "releases": releases, "record": record::all(&db, 10_000)?,
            "notClaimed": ["A certification, such as ISO 27001 or SOC 2", "A test by an independent company", "How often it can be reached, or how soon somebody helps", "Where in the world the server stands: that's what whoever runs it says"],
        }))
    }
}

fn one(t: &crate::sql::Connection, id: &str) -> Result<Release> {
    t.query_row(&format!("{FIELDS} WHERE id = ?"), [id], read).optional()?.ok_or(Error::NotFound)
}

fn words(version: &str, starts: i64, minutes: i64, about: &str, urgent: &str, address: &str) -> String {
    let why = if urgent.is_empty() { String::new() } else { format!("\nIt comes at shorter notice than usual: {urgent}\n") };
    format!("The server with your diagrams, {address}, is brought to version {version} on {}. That takes about {minutes} minutes.\n{why}\nWhat changes:\n\n{about}\n\nWhoever has a landscape open in the app can go on. What they change is kept there, and sent once the server is back.\n", at(starts))
}

pub fn routes() -> Router<App> {
    Router::new()
        .route("/operations", get(look))
        .route("/operations/evidence", get(evidence))
        .route("/operations/rehearsal", post(rehearse))
        .route("/releases", post(plan))
        .route("/releases/{r}", delete(call_off))
        .route("/releases/{r}/done", post(done))
}

async fn look(State(s): State<App>, Who(me): Who) -> Result<Json<Value>> {
    apart(move || {
        let releases = s.releases(&me)?;
        let place = s.whereabouts(None)?;
        Ok(Json(json!({ "releases": releases, "notice": s.config.notice, "place": place, "record": record::all(&s.store.db(), 100)? })))
    }).await
}

async fn evidence(State(s): State<App>, Who(me): Who) -> Result<Response> {
    apart(move || {
        s.runs_it(&me)?;
        let mut r = Json(s.evidence()?).into_response();
        r.headers_mut().insert(header::CONTENT_DISPOSITION, HeaderValue::from_static("attachment; filename=\"excalipanel-evidence.json\""));
        Ok(r)
    }).await
}

async fn rehearse(State(s): State<App>, Who(me): Who) -> Result<Json<Value>> {
    apart(move || {
        s.runs_it(&me)?;
        let newest = s.config.backups.as_deref().map(crate::backups::made).and_then(|mut l| l.pop()).ok_or_else(|| Error::Conflict("There's no backup yet.".into()))?;
        s.rehearse(&newest).map(|r| Json(json!(r))).map_err(|e| Error::Conflict(format!("It doesn't work: {e}.")))
    }).await
}

async fn plan(State(s): State<App>, Who(me): Who, Json(n): Json<Planned>) -> Result<(StatusCode, Json<Release>)> {
    apart(move || Ok((StatusCode::CREATED, Json(s.plan_release(&me, &n)?)))).await
}

async fn call_off(State(s): State<App>, Who(me): Who, Path(r): Path<String>) -> Result<StatusCode> {
    let r = checked(&r)?;
    apart(move || s.end_release(&me, &r, false)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn done(State(s): State<App>, Who(me): Who, Path(r): Path<String>) -> Result<StatusCode> {
    let r = checked(&r)?;
    apart(move || s.end_release(&me, &r, true)).await?;
    Ok(StatusCode::NO_CONTENT)
}
