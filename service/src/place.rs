//! Where everything of a server is, and who else gets something of it (E04). It's worked out from what's set, so that it can't say something
//! else than what's done. Where in the world the server stands is only what whoever runs it says, and it's told as that.
//!
//! What backups are worth is shown by getting everything back from one, now and then and by itself: a rehearsal.

use crate::api::{App, apart};
use crate::asked::Who;
use crate::error::{Error, Result, checked};
use crate::orgs::{admin, settings_of};
use crate::sql::{Connection, OptionalExtension};
use crate::store::{Store, digest, project_at};
use crate::{Service, backups, crypt, hex, new_id, record};
use axum::extract::{Path, State};
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::path::{Path as File, PathBuf};

const DAY: i64 = 24 * 60 * 60 * 1000;
/// How often the newest backup is tried out.
const EVERY: i64 = 7 * DAY;

/// Somebody else who gets something.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Other {
    /// The server it goes to, or what kind of one if that's up to this computer.
    pub who: String,
    pub what: &'static str,
    pub why: &'static str,
    /// Whether the organization chose it, or whoever runs the server.
    pub chosen: &'static str,
}

fn host(url: &str) -> String {
    url::Url::parse(url).ok().and_then(|u| u.host_str().map(Into::into)).unwrap_or_else(|| url.split("://").last().unwrap_or(url).split('/').next().unwrap_or_default().into())
}

/// What came of getting everything back from a backup.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rehearsal {
    pub backup: String,
    /// When the backup was made, by what's in it.
    pub until: i64,
    pub landscapes: usize,
    pub changes: i64,
    pub images: i64,
    pub people: i64,
    pub encrypted: bool,
    pub took: i64,
}

/// How much more fits onto the disk, if that can be told.
fn free(at: &File) -> Option<u64> {
    #[cfg(unix)]
    return rustix::fs::statvfs(at).ok().map(|s| s.f_bavail * s.f_frsize);
    #[cfg(not(unix))]
    {
        let _ = at;
        None
    }
}

/// Puts a backup where a server would have it, opens it as a server does, and puts every landscape together again. All of it happens in a
/// folder of its own within `data`, so on the same disk, and nothing of it stays.
pub fn rehearse(backup: &File, data: &File, by: backups::Keys, clock: &dyn Fn() -> i64) -> Result<Rehearsal> {
    struct Gone(PathBuf);
    impl Drop for Gone {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let begun = clock();
    // a full disk would keep everybody from working
    let (needs, has) = (std::fs::metadata(backup)?.len(), free(data));
    if has.is_some_and(|h| h < needs.saturating_mul(2) + (100 << 20)) {
        return Err(Error::Conflict(format!("There isn't enough room on the disk to try {} out", backup.display())));
    }
    let dir = data.join(format!("rehearsal-{}", new_id()));
    excalidraw_rs::app::private_dir(&dir)?;
    let _gone = Gone(dir.clone());
    let at = dir.join("server.db");
    std::fs::copy(backup, &at)?;
    if crypt::is_plain(backup)? == Some(false) {
        std::fs::copy(crypt::key_file(backup), crypt::key_file(&at))?;
    }
    let key = crypt::for_file(&at, by)?;
    let encrypted = key.is_some();
    backups::whole(&crate::store::connect(&at, key.as_ref(), true)?, backup)?;
    let s = Store::open(&at, key)?;
    let db = s.db();
    let all: Vec<String> = db.prepare("SELECT id FROM landscapes")?.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    for l in &all {
        let (p, _) = project_at(&db, l, None)?;
        if let Some(e) = p.model.problems().first() {
            return Err(Error::Broken(format!("{l} doesn't fit together: {e}")));
        }
    }
    let mut images = 0;
    let mut q = db.prepare("SELECT landscape, id, print, bytes FROM images")?;
    let mut rows = q.query([])?;
    while let Some(r) = rows.next()? {
        images += 1;
        if digest(r.get_ref(3)?.as_blob().map_err(|e| Error::Broken(e.to_string()))?) != r.get::<_, String>(2)? {
            return Err(Error::Broken(format!("the image {} of {} is damaged", r.get::<_, String>(1)?, r.get::<_, String>(0)?)));
        }
    }
    let count = |q: &str| db.query_row(q, [], |r| r.get::<_, i64>(0));
    let until = count("SELECT max(coalesce((SELECT max(time) FROM changes), 0), coalesce((SELECT max(created) FROM landscapes), 0), coalesce((SELECT max(seen) FROM sessions), 0))")?;
    let name = backup.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    Ok(Rehearsal { backup: name, until, landscapes: all.len(), changes: count("SELECT count(*) FROM changes")?, images, people: count("SELECT count(*) FROM users")?, encrypted, took: clock() - begun })
}

impl Service {
    /// Everybody who gets something, for one organization or for the server as a whole.
    pub fn others(&self, db: &Connection, organization: Option<&str>) -> Result<Vec<Other>> {
        let c = &self.config;
        let (server, own) = ("whoever runs the server", "an admin of the organization");
        let mut out = vec![];
        if let Some(a) = &c.database {
            out.push(Other { who: a.host().into(), what: "All of it. This server keeps nothing encrypted there", why: "The database is there", chosen: server });
        }
        // with accounts that are kept here nobody else gets anything for that
        if let Some(p) = &c.provider {
            out.push(Other { who: host(&p.issuer), what: "Names and mail addresses of people, and when they sign in. It has their passwords, which this server never sees", why: "Signing in", chosen: server });
        }
        if c.mail.is_some() {
            out.push(Other { who: c.mail_host.clone().unwrap_or("a mail server".into()), what: "Mail addresses, names of people, organizations and landscapes, and what a comment is on", why: "Invitations and news by mail", chosen: server });
        }
        if let Some(k) = c.key.as_ref().and_then(|k| k.host()) {
            out.push(Other { who: k, what: "The key of the data, to be encrypted and decrypted. None of the data", why: "Encryption", chosen: server });
        }
        let settings = organization.map(|o| settings_of(db, o)).transpose()?;
        if let Some(a) = c.ai.as_ref().filter(|_| settings.as_ref().is_none_or(|s| s.ai)) {
            out.push(Other { who: host(a.at()), what: "Parts of a landscape around a connection, each time that somebody asks for a suggestion", why: "Suggested descriptions", chosen: "both: the server has it, and the organization allows it" });
        }
        out.push(Other { who: "the DNS that this computer asks".into(), what: "Names of domains and servers that are looked up", why: "Finding other servers, and seeing whose a domain is", chosen: server });
        let q = "SELECT coalesce(now, next) FROM sso WHERE (?1 IS NULL OR organization = ?1) AND coalesce(now, next) IS NOT NULL";
        for p in db.prepare(q)?.query_map([organization], |r| r.get::<_, String>(0))? {
            let v: Value = serde_json::from_str(&p?)?;
            let at = v["url"].as_str().unwrap_or_default().to_string();
            out.push(Other { who: host(&at), what: "Who signs in, and when", why: "The single sign-on of an organization", chosen: own });
        }
        for (q, what, why) in [
            ("SELECT DISTINCT url FROM hooks WHERE (?1 IS NULL OR organization = ?1) AND active <> 0 ORDER BY url", "What changes in the landscapes that a webhook is for, and who did it", "Webhooks"),
            ("SELECT DISTINCT url FROM audit_streams WHERE (?1 IS NULL OR organization = ?1) AND active <> 0 ORDER BY url", "The audit log, with names and mail addresses", "Sending the log on"),
        ] {
            for u in db.prepare(q)?.query_map([organization], |r| r.get::<_, String>(0))? {
                let o = Other { who: host(&u?), what, why, chosen: own };
                if !out.contains(&o) {
                    out.push(o);
                }
            }
        }
        Ok(out)
    }

    /// What's to be told of a database that isn't a file of this server, least of all that it's encrypted: that isn't known here.
    fn database(&self, all: bool) -> Option<Value> {
        let a = self.config.database.as_ref()?;
        let backups = match &self.config.key {
            None => "Backups aren't encrypted either.".into(),
            Some(k) if all => format!("Backups are, with {}.", k.about()),
            Some(_) => "Backups are, with a key that somebody else can turn off.".to_string(),
        };
        let at = if all { a.to_string() } else { "Postgres".into() };
        Some(json!({ "at": at, "encryption": format!("The data is in {at}. This server doesn't encrypt it there: only whoever runs that database can, and this server can't tell whether they do. {backups}") }))
    }

    /// All of it, for an admin of an organization, or for whoever runs the server if there's none.
    pub fn whereabouts(&self, organization: Option<&str>) -> Result<Value> {
        let db = self.store.db();
        let c = &self.config;
        let made = c.backups.as_deref().map(backups::made).unwrap_or_default();
        let last = made.last().and_then(|b| std::fs::metadata(b).ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_millis() as i64);
        let here = "On the server";
        let there = if c.database.is_some() { "In a Postgres database, wherever whoever runs the server has that" } else { here };
        let mut stored = vec![
            json!({ "what": "Landscapes with their history, pictures, comments, people, and the audit log", "where": there, "kept": "Until it's deleted, and 30 days longer for landscapes" }),
            json!({ "what": "Backups of all that", "where": if c.backups.is_some() { "On the server, or where whoever runs it has that folder" } else { "Nowhere: no folder for them is set" }, "kept": format!("The last {}", backups::KEPT) }),
            json!({ "what": "A copy from before the last update that changed the database, and what was put aside when a backup was got back", "where": here, "kept": "The first until the next such update, the second until whoever runs it deletes it" }),
            json!({ "what": "What the program says while it runs", "where": here, "kept": "As long as whoever runs it keeps it. Mail addresses can be in it, and nothing of a landscape" }),
        ];
        if organization.is_none() {
            stored[0]["folder"] = c.database.as_ref().map_or_else(|| json!(c.data), |a| json!(a.to_string()));
            stored[1]["folder"] = json!(c.backups);
        }
        if c.database.is_some() {
            let mut own = json!({ "what": "What goes with that: what secrets of webhooks are made of, and the key of backups if there's one", "where": here, "kept": "As long as the server is used" });
            if organization.is_none() {
                own["folder"] = json!(c.data);
            }
            stored.insert(1, own);
        }
        let rehearsal = record::last(&db, "restore.rehearsed")?;
        let mut v = json!({
            "place": c.place, "dedicated": c.dedicated, "address": c.address, "version": env!("CARGO_PKG_VERSION"), "stored": stored,
            "encryption": c.key.as_ref().filter(|_| c.database.is_none()).map(|k| if organization.is_some() { "On, with a key that somebody else can turn off".to_string() } else { k.about() }),
            "backups": { "count": made.len(), "last": last }, "rehearsal": rehearsal, "others": self.others(&db, organization)?,
        });
        if let Some(d) = self.database(organization.is_none()) {
            v["database"] = d;
        }
        Ok(v)
    }

    /// Tries the newest backup out if that's due, and writes down what came of it. Whoever runs the server is told if it went wrong.
    pub fn rehearse_now_and_then(&self) -> Result<usize> {
        let Some(newest) = self.config.backups.as_deref().map(backups::made).and_then(|mut l| l.pop()) else { return Ok(0) };
        let last = record::last(&self.store.db(), "restore.rehearsed")?;
        if last.is_some_and(|l| (0..EVERY).contains(&(self.now() - l["time"].as_i64().unwrap_or(0)))) {
            return Ok(0);
        }
        self.rehearse(&newest).map(|_| 1)
    }

    pub fn rehearse(&self, backup: &File) -> Result<Rehearsal> {
        let done = rehearse(backup, &self.config.data, self.config.key.as_deref(), &|| self.now());
        let name = backup.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let (worked, details) = match &done {
            Ok(r) => (true, serde_json::to_value(r)?),
            Err(e) => (false, json!({ "backup": name, "why": e.to_string() })),
        };
        self.store.all(|t| {
            record::add(t, self.now(), "restore.rehearsed", worked, &details)?;
            if !worked {
                let text = format!("Everything was to be got back from the backup {name}, only to see whether that works, and it doesn't:\n\n{}\n\nNothing was changed. Look at the disk that has the backups, and make a new one:\n\n    excalipanel-server backup <file>\n", done.as_ref().err().map(ToString::to_string).unwrap_or_default());
                self.tell_operators(t, &format!("rehearsal/{name}"), "A backup can't be used", &text)?;
            }
            Ok(())
        })?;
        done
    }

    pub(crate) fn tell_operators(&self, t: &Connection, key: &str, subject: &str, text: &str) -> Result<()> {
        for to in self.config.operators.iter().filter(|_| self.config.mail.is_some()) {
            crate::mail::put(t, &format!("{key}/{}", hex(&Sha256::digest(to)[..6])), &crate::mail::Mail { to: to.clone(), subject: subject.into(), text: text.into() }, self.now())?;
        }
        Ok(())
    }

    /// Whether there can be another organization.
    pub(crate) fn has_room(&self, t: &Connection) -> Result<bool> {
        Ok(!self.config.dedicated || t.query_row("SELECT 1 FROM organizations LIMIT 1", [], |_| Ok(())).optional()?.is_none())
    }
}

pub fn routes() -> Router<App> {
    Router::new().route("/organizations/{o}/whereabouts", get(look))
}

async fn look(State(s): State<App>, Who(me): Who, Path(o): Path<String>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || {
        admin(&s.store.db(), &o, &me.user)?;
        Ok(Json(s.whereabouts(Some(&o))?))
    }).await
}
