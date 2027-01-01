//! What runs in clusters, as it was found. A server asks a cluster with a token that only reads, or a cluster or somebody's app tells. What was found is
//! beside the landscape, and never changes it. What people say about it is in the model: see `architecture::runs`.
//!
//! Only names, images and counts are taken out of what a cluster answers, and nothing else of it is kept. `docs/architecture/what-runs.md` has the rest.

use crate::api::{App, apart};
use crate::asked::Who;
use crate::error::{Error, Result, checked};
use crate::keys::{is_key, people_only, reporter};
use crate::orgs::{caller, named, read, word};
use crate::outside::Refused;
use crate::policy::Right;
use crate::sql::{Connection, OptionalExtension, params};
use crate::{Service, new_id};
use axum::extract::{DefaultBodyLimit, Path, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, patch, post};
use axum::{Json, Router};
use excalidraw_rs::architecture::delivery::find_environment;
use excalidraw_rs::architecture::runs::{self, KINDS, Look, MOST_LOOKS, MOST_THINGS, Reader, SeenBy, Thing};
use excalidraw_rs::architecture::{Id, Project};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

/// `sealed` is the token, encrypted. `ca` has certificates, which are no secret.
pub const TABLES: &str = "
CREATE TABLE looks (
  landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, id TEXT NOT NULL, environment TEXT NOT NULL, cluster TEXT NOT NULL, seen_by TEXT NOT NULL,
  time INTEGER NOT NULL, things TEXT NOT NULL, cut INTEGER NOT NULL, made_by TEXT NOT NULL, PRIMARY KEY (landscape, id), UNIQUE (landscape, environment, cluster)
) STRICT;
CREATE TABLE clusters (
  id TEXT PRIMARY KEY, landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, environment TEXT NOT NULL, name TEXT NOT NULL, address TEXT NOT NULL,
  sealed TEXT NOT NULL, ca TEXT NOT NULL, namespaces TEXT NOT NULL, minutes INTEGER NOT NULL, active INTEGER NOT NULL, made_by TEXT NOT NULL, created INTEGER NOT NULL,
  due INTEGER NOT NULL, taken INTEGER, worked INTEGER, trouble TEXT, edited INTEGER NOT NULL DEFAULT 0, UNIQUE (landscape, environment, name)
) STRICT;
CREATE INDEX clusters_due ON clusters (due) WHERE active <> 0;
";

const MINUTE: i64 = 60 * 1000;
/// Whoever took one and says nothing for this long isn't there any more.
const ASKING: i64 = 10 * MINUTE;
const MOST_CLUSTERS: i64 = 10;
const MOST_NAMESPACES: usize = 20;
/// How much a cluster may answer at once, and how often it's asked for more of a kind.
const ANSWER: usize = 16 << 20;
const PAGES: usize = 20;
/// How many clusters are asked at once: for everybody, and for one organization, as one that's slow isn't to keep others from theirs.
const AT_ONCE: (usize, usize) = (4, 2);
/// How much somebody can tell in one request.
const LARGEST: usize = 8 << 20;

/// What was found, as it's told by a cluster or by another program.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[schemars(rename = "NewClusterLook")]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NewLook {
    /// The id or the name of an environment of the landscape.
    pub environment: String,
    /// What the cluster is called. What it told before is replaced.
    pub cluster: String,
    /// When it was looked at, in milliseconds since 1970. Now if it isn't said.
    #[serde(default)]
    pub time: Option<i64>,
    pub things: Vec<Thing>,
    /// Whether there was more than is told.
    #[serde(default)]
    pub more: bool,
    /// Where it's known from, if it's not a cluster that tells of itself.
    #[serde(default)]
    pub by: Option<SeenBy>,
}

/// A cluster that the server asks. Its token is never told again.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClusterInfo {
    pub id: Id,
    pub environment: Id,
    pub name: String,
    pub address: String,
    /// Whether it's only trusted with certificates of its own.
    pub own_ca: bool,
    pub namespaces: Vec<String>,
    pub minutes: i64,
    pub active: bool,
    pub made_by: String,
    pub created: i64,
    pub worked: Option<i64>,
    /// Why the last time didn't work.
    pub trouble: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NewCluster {
    pub environment: String,
    pub name: String,
    /// Such as `https://192.168.1.10:6443`.
    pub address: String,
    pub token: String,
    /// In PEM, for a cluster that made its own.
    #[serde(default)]
    pub ca: String,
    #[serde(default)]
    pub namespaces: Vec<String>,
    #[serde(default)]
    pub minutes: Option<i64>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct ClusterFields {
    pub name: Option<String>,
    pub address: Option<String>,
    pub token: Option<String>,
    pub ca: Option<String>,
    pub namespaces: Option<Vec<String>>,
    pub minutes: Option<i64>,
    pub active: Option<bool>,
}

struct Ask {
    id: Id,
    landscape: Id,
    environment: Id,
    name: String,
    address: String,
    sealed: String,
    ca: String,
    namespaces: Vec<String>,
    minutes: i64,
    edited: i64,
}

fn spaces(l: &[String]) -> Result<Vec<String>> {
    let l: Vec<String> = l.iter().map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).collect();
    let fine = |n: &String| n.len() <= 63 && n.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if l.len() > MOST_NAMESPACES || !l.iter().all(fine) {
        return Err(Error::Bad(format!("Namespaces have small letters, digits and -, and there can be {MOST_NAMESPACES}.")));
    }
    Ok(l)
}

fn minutes(n: Option<i64>) -> Result<i64> {
    let n = n.unwrap_or(15);
    if (5..=24 * 60).contains(&n) { Ok(n) } else { Err(Error::Bad("It's asked every 5 minutes at most, and once a day at least.".into())) }
}

fn certificates(s: &str) -> Result<String> {
    let s = s.trim();
    if s.is_empty() {
        return Ok(String::new());
    }
    let fine = s.len() <= 64 << 10 && reqwest::Certificate::from_pem_bundle(s.as_bytes()).is_ok_and(|l| !l.is_empty() && l.len() <= 20);
    if fine && !s.contains("PRIVATE KEY") { Ok(s.into()) } else { Err(Error::Bad("The certificates begin with -----BEGIN CERTIFICATE-----. There's no private key in them.".into())) }
}

fn token(s: &str) -> Result<&str> {
    let s = s.trim();
    if s.is_empty() || s.len() > 8000 || !s.bytes().all(|b| b.is_ascii_graphic()) {
        return Err(Error::Bad("The token is one line without spaces.".into()));
    }
    Ok(s)
}

/// The address of a cluster without what's behind its name, which is put there.
fn base(s: &str) -> Result<String> {
    let u = reqwest::Url::parse(s.trim()).map_err(|_| Error::Bad("The address can't be read. It's like https://192.168.1.10:6443.".into()))?;
    if u.query().is_some() {
        return Err(Error::Bad("There can't be a ? in the address of a cluster.".into()));
    }
    Ok(u.as_str().trim_end_matches('/').into())
}

fn keep(t: &Connection, landscape: &str, l: &Look, by: &str) -> Result<()> {
    let q = "INSERT INTO looks (landscape, id, environment, cluster, seen_by, time, things, cut, made_by) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) ON CONFLICT (landscape, environment, cluster)
        DO UPDATE SET seen_by = excluded.seen_by, time = excluded.time, things = excluded.things, cut = excluded.cut, made_by = excluded.made_by WHERE looks.time <= excluded.time";
    match t.prepare_cached(q)?.execute(params![landscape, l.id, l.environment, l.cluster, word(l.by), l.time, serde_json::to_string(&l.things)?, l.more, by])? {
        0 => Err(Error::Conflict("It was looked at later than that already.".into())),
        _ => Ok(()),
    }
}

impl Service {
    /// All that was found in a landscape, for environments that are still there.
    pub fn looks(&self, landscape: &str) -> Result<Vec<Look>> {
        let here: std::collections::BTreeSet<Id> = self.hub.look(landscape, |l| l.project().model.environments.keys().cloned().collect())?;
        let db = self.store.db();
        let mut q = db.prepare_cached("SELECT id, environment, cluster, seen_by, time, things, cut FROM looks WHERE landscape = ? ORDER BY environment, cluster")?;
        let all: Vec<Look> = q.query_map([landscape], |r| {
            let things: String = r.get(5)?;
            Ok(Look { id: r.get(0)?, environment: r.get(1)?, cluster: r.get(2)?, by: read(r.get(3)?)?, time: r.get(4)?, things: serde_json::from_str(&things).unwrap_or_default(), more: r.get(6)?, extra: Map::new() })
        })?.collect::<rusqlite::Result<_>>()?;
        Ok(all.into_iter().filter(|l| here.contains(&l.environment)).collect())
    }

    /// Who may tell: whoever may change the landscape, or a key that only tells.
    fn may_tell_runs(&self, t: &Connection, landscape: &str, user: &str) -> Result<()> {
        if is_key(t, user)? { reporter(t, landscape, user) } else { caller(t, landscape, user)?.check(Right::Change) }
    }

    /// Keeps what somebody tells that they found.
    pub fn tell_runs(&self, landscape: &str, user: &str, n: NewLook) -> Result<Look> {
        self.may_tell_runs(&self.store.db(), landscape, user)?;
        let program = is_key(&self.store.db(), user)?;
        let environment = self.hub.look(landscape, |l| find_environment(&l.project().model, &n.environment))?.map_err(Error::Bad)?;
        // what a server itself found is never said by somebody else
        let by = n.by.filter(|b| !program && *b != SeenBy::Server).unwrap_or(SeenBy::Told);
        let l = Look { id: new_id(), environment: environment.id, cluster: n.cluster, by, time: n.time.unwrap_or(self.now()), things: n.things, more: n.more, extra: Map::new() };
        let l = runs::tidied(l, self.now()).map_err(Error::Bad)?;
        self.found(landscape, l, user, &|t| self.may_tell_runs(t, landscape, user))
    }

    fn found(&self, landscape: &str, l: Look, by: &str, may: &dyn Fn(&Connection) -> Result<()>) -> Result<Look> {
        let here: Vec<Id> = self.hub.look(landscape, |x| x.project().model.environments.keys().cloned().collect())?;
        let l = self.store.all(|t| {
            may(t)?;
            // what's of environments that are gone goes now, as somebody could have taken back that they are until then
            let all: Vec<(Id, Id, String)> = t.prepare_cached("SELECT id, environment, cluster FROM looks WHERE landscape = ?")?.query_map([landscape], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<rusqlite::Result<_>>()?;
            for (id, ..) in all.iter().filter(|x| !here.contains(&x.1)) {
                t.execute("DELETE FROM looks WHERE landscape = ? AND id = ?", [landscape, id])?;
            }
            let there = all.iter().find(|x| x.1 == l.environment && x.2 == l.cluster);
            if there.is_none() && all.iter().filter(|x| here.contains(&x.1)).count() >= MOST_LOOKS {
                return Err(Error::Conflict(format!("There can be {MOST_LOOKS} clusters at most. Forget those that are gone.")));
            }
            let l = Look { id: there.map_or(l.id.clone(), |x| x.0.clone()), ..l.clone() };
            keep(t, landscape, &l, by)?;
            Ok(l)
        })?;
        // it can be much, so whoever needs it asks for it
        self.hub.tell(landscape, "runs", json!({ "id": l.id, "environment": l.environment, "time": l.time }), None);
        Ok(l)
    }

    pub fn forget_runs(&self, landscape: &str, user: &str, id: &str) -> Result<()> {
        self.store.all(|t| {
            caller(t, landscape, user)?.check(Right::Change)?;
            match t.execute("DELETE FROM looks WHERE landscape = ? AND id = ?", [landscape, id])? {
                0 => Err(Error::NotFound),
                _ => Ok(()),
            }
        })?;
        self.hub.tell(landscape, "runs", json!({ "id": id, "gone": true }), None);
        Ok(())
    }

    // ----------------------------------------------------------------- clusters that are asked

    /// Only a person who looks after the landscape lets the server ask somewhere, and only if the organization lets programs in.
    fn may_connect(&self, t: &Connection, landscape: &str, user: &str) -> Result<()> {
        let c = caller(t, landscape, user)?;
        c.check(Right::Manage)?;
        people_only(t, user, "Only a person connects a cluster.")?;
        if c.settings.integrations { Ok(()) } else { Err(Error::Conflict("Let other programs in first, in the settings of the organization.".into())) }
    }

    pub fn clusters(&self, landscape: &str) -> Result<Vec<ClusterInfo>> {
        let db = self.store.db();
        let q = "SELECT c.id, c.environment, c.name, c.address, c.ca <> '', c.namespaces, c.minutes, c.active, COALESCE(u.name, ''), c.created, c.worked, c.trouble FROM clusters c LEFT JOIN users u ON u.id = c.made_by
            WHERE c.landscape = ? ORDER BY c.name COLLATE NOCASE, c.id";
        Ok(db.prepare_cached(q)?.query_map([landscape], |r| {
            let n: String = r.get(5)?;
            Ok(ClusterInfo {
                id: r.get(0)?, environment: r.get(1)?, name: r.get(2)?, address: r.get(3)?, own_ca: r.get(4)?, namespaces: serde_json::from_str(&n).unwrap_or_default(), minutes: r.get(6)?, active: r.get(7)?, made_by: r.get(8)?,
                created: r.get(9)?, worked: r.get(10)?, trouble: r.get(11)?,
            })
        })?.collect::<rusqlite::Result<_>>()?)
    }

    fn cluster(&self, landscape: &str, id: &str) -> Result<ClusterInfo> {
        self.clusters(landscape)?.into_iter().find(|c| c.id == id).ok_or(Error::NotFound)
    }

    pub fn add_cluster(&self, landscape: &str, user: &str, n: &NewCluster) -> Result<ClusterInfo> {
        self.may_connect(&self.store.db(), landscape, user)?;
        let (name, spaces, minutes, ca) = (named(&n.name)?, spaces(&n.namespaces)?, minutes(n.minutes)?, certificates(&n.ca)?);
        let environment = self.hub.look(landscape, |l| find_environment(&l.project().model, &n.environment))?.map_err(Error::Bad)?;
        let address = base(&n.address)?;
        self.config.asks.may_be(&address)?;
        let (id, now) = (new_id(), self.now());
        // it only goes to the address that it was given for
        let sealed = self.sealed(&format!("cluster {id} {address}"), token(&n.token)?)?;
        self.store.all(|t| {
            self.may_connect(t, landscape, user)?;
            if t.query_row("SELECT count(*) FROM clusters WHERE landscape = ?", [landscape], |r| r.get::<_, i64>(0))? >= MOST_CLUSTERS {
                return Err(Error::Conflict(format!("There can be {MOST_CLUSTERS} at most.")));
            }
            if t.query_row("SELECT 1 FROM clusters WHERE landscape = ? AND environment = ? AND name = ?", params![landscape, environment.id, name], |_| Ok(())).optional()?.is_some() {
                return Err(Error::Conflict("There's one with this name in this environment already.".into()));
            }
            let q = "INSERT INTO clusters (id, landscape, environment, name, address, sealed, ca, namespaces, minutes, active, made_by, created, due) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, 1, ?, ?, ?)";
            t.execute(q, params![id, landscape, environment.id, name, address, sealed, ca, serde_json::to_string(&spaces)?, minutes, user, now, now])?;
            Ok(())
        })?;
        self.cluster(landscape, &id)
    }

    /// Changes one. Another address needs the token again, so that nobody has it sent somewhere else.
    pub fn change_cluster(&self, landscape: &str, user: &str, id: &str, n: &ClusterFields) -> Result<ClusterInfo> {
        self.may_connect(&self.store.db(), landscape, user)?;
        let was = self.cluster(landscape, id)?;
        let name = n.name.as_deref().map_or(Ok(was.name.clone()), named)?;
        let address = n.address.as_deref().map_or(Ok(was.address.clone()), base)?;
        let namespaces = n.namespaces.as_deref().map_or(Ok(was.namespaces.clone()), spaces)?;
        let every = minutes(Some(n.minutes.unwrap_or(was.minutes)))?;
        let ca = n.ca.as_deref().map(certificates).transpose()?;
        if address != was.address {
            self.config.asks.may_be(&address)?;
            if n.token.is_none() {
                return Err(Error::Bad("Give it a token as well. The one that's there is only for the address before.".into()));
            }
        }
        let sealed = n.token.as_deref().map(|k| self.sealed(&format!("cluster {id} {address}"), token(k)?)).transpose()?;
        self.store.all(|t| {
            self.may_connect(t, landscape, user)?;
            if t.query_row("SELECT 1 FROM clusters WHERE landscape = ? AND environment = ? AND name = ? AND id <> ?", params![landscape, was.environment, name, id], |_| Ok(())).optional()?.is_some() {
                return Err(Error::Conflict("There's one with this name in this environment already.".into()));
            }
            let q = "UPDATE clusters SET name = ?, address = ?, namespaces = ?, minutes = ?, ca = COALESCE(?, ca), sealed = COALESCE(?, sealed), active = ?, due = ?, trouble = NULL, edited = edited + 1, taken = NULL
                WHERE id = ? AND landscape = ? AND address = ?";
            match t.execute(q, params![name, address, serde_json::to_string(&namespaces)?, every, ca, sealed, n.active.unwrap_or(was.active), self.now(), id, landscape, was.address])? {
                0 => Err(Error::Conflict("Somebody changed it just now. Look again.".into())),
                _ => Ok(()),
            }
        })?;
        self.cluster(landscape, id)
    }

    /// Forgets one with its token. What was found there last stays until somebody forgets that as well.
    pub fn delete_cluster(&self, landscape: &str, user: &str, id: &str) -> Result<()> {
        self.store.all(|t| {
            caller(t, landscape, user)?.check(Right::Manage)?;
            people_only(t, user, "Only a person does that.")?;
            match t.execute("DELETE FROM clusters WHERE id = ? AND landscape = ?", [id, landscape])? {
                0 => Err(Error::NotFound),
                _ => Ok(()),
            }
        })
    }

    /// Has one be asked at once.
    pub fn ask_cluster(&self, landscape: &str, user: &str, id: &str) -> Result<()> {
        self.store.all(|t| {
            self.may_connect(t, landscape, user)?;
            match t.execute("UPDATE clusters SET due = ? WHERE id = ? AND landscape = ? AND active <> 0", params![self.now(), id, landscape])? {
                0 => Err(Error::Conflict("It's turned off.".into())),
                _ => Ok(()),
            }
        })
    }

    /// Takes the clusters that are due. Each is only asked by one at a time.
    fn take_clusters(&self) -> Result<Vec<Ask>> {
        let now = self.now();
        self.store.all(|t| {
            let mut going: BTreeMap<Id, usize> = BTreeMap::new();
            for o in t.prepare_cached("SELECT l.organization FROM clusters c JOIN landscapes l ON l.id = c.landscape WHERE c.taken > ?")?.query_map([now - ASKING], |r| r.get::<_, Id>(0))? {
                *going.entry(o?).or_default() += 1;
            }
            let q = "SELECT c.id, l.organization FROM clusters c JOIN landscapes l ON l.id = c.landscape JOIN organizations o ON o.id = l.organization
                WHERE c.active <> 0 AND c.due <= ?1 AND (c.taken IS NULL OR c.taken <= ?2) AND l.deleted IS NULL AND COALESCE(o.settings -> 'integrations', 'false') <> 'false' ORDER BY c.due, c.id";
            let due: Vec<(Id, Id)> = t.prepare_cached(q)?.query_map(params![now, now - ASKING], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
            let mut all = vec![];
            for (id, organization) in due {
                if going.values().sum::<usize>() >= AT_ONCE.0 {
                    break;
                }
                let n = going.entry(organization).or_default();
                if *n >= AT_ONCE.1 {
                    continue;
                }
                *n += 1;
                let q = "SELECT id, landscape, environment, name, address, sealed, ca, namespaces, minutes, edited FROM clusters WHERE id = ?";
                all.push(t.query_row(q, [&id], |r| {
                    let n: String = r.get(7)?;
                    Ok(Ask { id: r.get(0)?, landscape: r.get(1)?, environment: r.get(2)?, name: r.get(3)?, address: r.get(4)?, sealed: r.get(5)?, ca: r.get(6)?, namespaces: serde_json::from_str(&n).unwrap_or_default(), minutes: r.get(8)?, edited: r.get(9)? })
                })?);
                t.execute("UPDATE clusters SET taken = ? WHERE id = ?", params![now, id])?;
            }
            Ok(all)
        })
    }

    fn asked_cluster(&self, a: &Ask, done: std::result::Result<(runs::Found, Option<String>), String>) -> Result<()> {
        let now = self.now();
        let same = |t: &Connection| -> Result<()> {
            // somebody turned it off or changed it while it was asked
            t.query_row("SELECT 1 FROM clusters WHERE id = ? AND edited = ? AND active <> 0", params![a.id, a.edited], |_| Ok(())).optional()?.ok_or(Error::Behind)
        };
        let done = done.and_then(|(f, note)| {
            let l = Look { id: new_id(), environment: a.environment.clone(), cluster: a.name.clone(), by: SeenBy::Server, time: now, things: f.things, more: f.more, extra: Map::new() };
            let there = self.hub.look(&a.landscape, |l| l.project().model.environments.contains_key(&a.environment)).map_err(|e| e.to_string())?;
            if !there {
                return Err("The environment isn't there any more.".into());
            }
            match self.found(&a.landscape, l, &a.id, &same) {
                Ok(_) | Err(Error::Behind) => Ok(note),
                Err(e) => Err(e.to_string()),
            }
        });
        let q = "UPDATE clusters SET taken = NULL, due = ?1, trouble = ?2, worked = COALESCE(?3, worked) WHERE id = ?4 AND edited = ?5";
        self.store.db().execute(q, params![now + a.minutes * MINUTE, done.as_ref().map_or_else(Some, |n| n.as_ref()), done.is_ok().then_some(now), a.id, a.edited])?;
        if done.is_err() {
            // nothing was found, and whoever looks at the clusters sees why
            self.hub.tell(&a.landscape, "runs", json!({ "environment": a.environment, "time": now }), None);
        }
        Ok(())
    }

    /// Asks a cluster for each kind, a part at a time.
    async fn ask_all(&self, a: &Ask) -> std::result::Result<(runs::Found, Option<String>), String> {
        let secret = self.unsealed(&format!("cluster {} {}", a.id, a.address), &a.sealed).map_err(|e| e.to_string())?.ok_or("The server can't read the token any more. Give it again.")?;
        let mut r = Reader::new(&a.namespaces);
        let within: Vec<Option<&str>> = if a.namespaces.is_empty() { vec![None] } else { a.namespaces.iter().map(|n| Some(n.as_str())).collect() };
        let (mut no, mut yes, mut cut) = (vec![], 0, false);
        for kind in KINDS {
            for n in &within {
                let mut more = String::new();
                for page in 0.. {
                    let next = if more.is_empty() { String::new() } else { format!("&continue={}", url::form_urlencoded::byte_serialize(more.as_bytes()).collect::<String>()) };
                    let at = format!("{}{}?limit=500{next}", a.address, kind.path(*n));
                    let p = self.config.asks.ask(&at, Some(&secret), (!a.ca.is_empty()).then_some(a.ca.as_str()), "application/json", ANSWER).await.map_err(|e| match e {
                        Refused::NoAddress => "Its address isn't found, or whoever runs this server doesn't let it be asked there.".to_string(),
                        Refused::TooSlow => "It takes too long to answer.".into(),
                        _ => "Nobody answers there, or its certificate isn't one that's trusted.".into(),
                    })?;
                    match p.status {
                        401 => return Err("It doesn't know the token.".into()),
                        403 | 404 => {
                            no.push(kind.word());
                            break;
                        }
                        200 if !p.cut => {}
                        200 => return Err("It answers with too much at once. Name the namespaces that matter.".into()),
                        s => return Err(format!("It answered with {s}.")),
                    }
                    yes += 1;
                    let text = String::from_utf8(p.body).map_err(|_| "What it answers can't be read.")?;
                    // it's pages of thousands of things, and others wait
                    let (back, next) = tokio::task::spawn_blocking(move || {
                        let next = r.json(&text);
                        (r, next)
                    }).await.map_err(|e| e.to_string())?;
                    r = back;
                    more = next.map_err(|_| "What answers there isn't a cluster.".to_string())?.unwrap_or_default();
                    if !more.is_empty() && page + 1 >= PAGES {
                        // it isn't asked any further, and that's said
                        cut = true;
                        break;
                    }
                    if more.is_empty() {
                        break;
                    }
                }
            }
        }
        if yes == 0 {
            return Err(format!("The token may read none of: {}.", KINDS.map(|k| k.word()).join(", ")));
        }
        no.sort_unstable();
        no.dedup();
        let mut found = r.done();
        found.more |= cut;
        Ok((found, (!no.is_empty()).then(|| format!("The token may not read: {}.", no.join(", ")))))
    }
}

/// Begins to ask all that may be asked now, and gives how many these are.
async fn begin(s: &Arc<Service>, going: &mut tokio::task::JoinSet<()>) -> Result<usize> {
    let t = s.clone();
    let all = apart(move || t.take_clusters()).await?;
    let n = all.len();
    for a in all {
        let s = s.clone();
        going.spawn(async move {
            let done = match tokio::time::timeout(Duration::from_secs(300), s.ask_all(&a)).await {
                Ok(d) => d,
                Err(_) => Err("It takes too long to answer.".into()),
            };
            if let Err(e) = apart(move || s.asked_cluster(&a, done)).await {
                eprintln!("a cluster that was asked: {e}");
            }
        });
    }
    Ok(n)
}

/// Asks all that are due and waits for them, and gives how many that were. For tests.
pub async fn ask_due(s: Arc<Service>) -> Result<usize> {
    let mut going = tokio::task::JoinSet::new();
    let n = begin(&s, &mut going).await?;
    while going.join_next().await.is_some() {}
    Ok(n)
}

/// Asks for as long as the server runs. Those that are slow aren't waited for before others are asked.
pub async fn run(s: Arc<Service>) {
    let mut going = tokio::task::JoinSet::new();
    loop {
        s.usable().await;
        if let Err(e) = begin(&s, &mut going).await {
            eprintln!("clusters: {e}");
        }
        while going.try_join_next().is_some() {}
        tokio::time::sleep(Duration::from_secs(5)).await;
    }
}

/// Takes what was found out of a file that becomes a landscape, as a server keeps that beside it.
pub(crate) fn arrived(t: &Connection, landscape: &str, user: &str, p: &Project, now: i64) -> Result<()> {
    for l in p.looks.iter().filter(|l| checked(&l.id).is_ok() && p.model.environments.contains_key(&l.environment) && l.things.len() <= MOST_THINGS).take(MOST_LOOKS) {
        if let Ok(l) = runs::tidied(l.clone(), now) {
            // of two of the same cluster the later one counts
            match keep(t, landscape, &l, user) {
                Ok(()) | Err(Error::Conflict(_)) => {}
                e => return e,
            }
        }
    }
    Ok(())
}

// --------------------------------------------------------------------------- over HTTP

pub fn api_routes() -> Router<App> {
    Router::new()
        .route("/landscapes/{l}/runs", get(all).put(tell).layer(DefaultBodyLimit::max(LARGEST)))
        .route("/landscapes/{l}/runs/{r}", delete(forget))
        .route("/landscapes/{l}/clusters", post(add))
        .route("/landscapes/{l}/clusters/{c}", patch(change).delete(remove))
        .route("/landscapes/{l}/clusters/{c}/ask", post(ask))
}

async fn all(State(s): State<App>, Who(me): Who, Path(l): Path<String>) -> Result<Json<Value>> {
    let l = checked(&l)?;
    apart(move || {
        let c = caller(&s.store.db(), &l, &me.user)?;
        c.check(Right::Browse)?;
        // where a cluster is, is only for those who can change it
        let clusters = if c.check(Right::Manage).is_ok() { json!(s.clusters(&l)?) } else { Value::Null };
        Ok(Json(json!({ "looks": s.looks(&l)?, "clusters": clusters })))
    }).await
}

async fn tell(State(s): State<App>, Who(me): Who, Path(l): Path<String>, Json(n): Json<NewLook>) -> Result<Json<Value>> {
    let l = checked(&l)?;
    apart(move || Ok(Json(json!(s.tell_runs(&l, &me.user, n)?)))).await
}

async fn forget(State(s): State<App>, Who(me): Who, Path((l, r)): Path<(String, String)>) -> Result<StatusCode> {
    let (l, r) = (checked(&l)?, checked(&r)?);
    apart(move || s.forget_runs(&l, &me.user, &r)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn add(State(s): State<App>, Who(me): Who, Path(l): Path<String>, Json(n): Json<NewCluster>) -> Result<(StatusCode, Json<Value>)> {
    let l = checked(&l)?;
    apart(move || Ok((StatusCode::CREATED, Json(json!(s.add_cluster(&l, &me.user, &n)?))))).await
}

async fn change(State(s): State<App>, Who(me): Who, Path((l, c)): Path<(String, String)>, Json(n): Json<ClusterFields>) -> Result<Json<Value>> {
    let (l, c) = (checked(&l)?, checked(&c)?);
    apart(move || Ok(Json(json!(s.change_cluster(&l, &me.user, &c, &n)?)))).await
}

async fn remove(State(s): State<App>, Who(me): Who, Path((l, c)): Path<(String, String)>) -> Result<StatusCode> {
    let (l, c) = (checked(&l)?, checked(&c)?);
    apart(move || s.delete_cluster(&l, &me.user, &c)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn ask(State(s): State<App>, Who(me): Who, Path((l, c)): Path<(String, String)>) -> Result<StatusCode> {
    let (l, c) = (checked(&l)?, checked(&c)?);
    apart(move || s.ask_cluster(&l, &me.user, &c)).await?;
    Ok(StatusCode::NO_CONTENT)
}
