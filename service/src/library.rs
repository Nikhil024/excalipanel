//! What an organization decides about AI, and technologies of its own with their pictures (C18). A technology is private until
//! somebody proposes it for all organizations of this server, and whoever runs it agrees. What all have then is a copy: nothing
//! that's done to the first one later takes it away from others.

use crate::api::{App, apart};
use crate::asked::Who;
use crate::error::{Error, Result, checked};
use crate::identity::Me;
use crate::orgs::{admin, caller, named, role};
use crate::sql::{Connection, OptionalExtension, params};
use crate::{Service, new_id};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, patch, post};
use axum::{Json, Router};
use excalidraw_rs::architecture::links::{Target, target};
use excalidraw_rs::architecture::radar::{Area, Verdict};
use excalidraw_rs::architecture::technologies::{BadPicture, picture};
use excalidraw_rs::architecture::{Id, plain_name};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;

/// What a technology is for, and what the organization decided about it: a word, and a record of the app as JSON.
pub const MORE: &str = "
ALTER TABLE technologies ADD COLUMN area TEXT;
ALTER TABLE technologies ADD COLUMN verdict TEXT;
";

/// So many technologies of its own an organization can have.
const MOST: i64 = 500;
/// A picture for an icon is never larger than this as SVG.
const MOST_SVG: usize = 256 << 10;

/// Whether AI may be used on a landscape, as its organization has it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AiPolicy {
    pub allowed: bool,
    /// Only these, if there are any.
    pub models: Vec<String>,
    /// In words, if it isn't allowed.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why: String,
}

#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(rename = "OrganizationTechnology")]
pub struct Own {
    pub id: Id,
    pub name: String,
    pub description: String,
    pub url: String,
    /// Whether it has one. It's under `…/picture`.
    pub picture: bool,
    pub changed: i64,
    /// `private`, `proposed`, `accepted` or `rejected`: what became of the last time that it was proposed.
    pub state: String,
    /// Why it was rejected.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub reason: String,
    /// What it's for, if that was said.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub area: Option<Area>,
    /// What the organization decided about it. Those that all have don't have any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub verdict: Option<Verdict>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct NewTechnology {
    pub name: Option<String>,
    pub description: Option<String>,
    pub url: Option<String>,
    /// In base64: a PNG, JPEG, GIF, WebP, BMP or SVG. Empty to take it away.
    pub picture: Option<String>,
    /// `languages`, `frameworks`, `data` or `infrastructure`. Empty to go by what's known of it.
    pub area: Option<String>,
    /// `adopt`, `trial`, `assess` or `hold`. Empty to take the decision back. Who decides it, and when, is noted.
    pub ring: Option<String>,
    /// Why. Only along with `ring`.
    pub why: Option<String>,
}

/// One of a few words, or nothing for an empty one.
fn word<T: serde::de::DeserializeOwned>(s: &str, all: &str) -> Result<Option<T>> {
    if s.trim().is_empty() {
        return Ok(None);
    }
    serde_json::from_value(json!(s.trim())).map(Some).map_err(|_| Error::Bad(format!("This has to be {all}.")))
}

impl NewTechnology {
    fn area(&self) -> Result<Option<Option<Area>>> {
        self.area.as_deref().map(|a| word(a, "languages, frameworks, data or infrastructure")).transpose()
    }

    /// What's decided by somebody now.
    fn verdict(&self, t: &Connection, user: &str, now: i64) -> Result<Option<Option<Verdict>>> {
        let why = self.why.as_deref().unwrap_or_default().trim();
        let Some(r) = &self.ring else {
            return if why.is_empty() { Ok(None) } else { Err(Error::Bad("Say what's decided along with why.".into())) };
        };
        if why.chars().count() > 1000 {
            return Err(Error::Bad("The reason is too long.".into()));
        }
        let Some(ring) = word(r, "adopt, trial, assess or hold")? else { return Ok(Some(None)) };
        let author = t.query_row("SELECT name FROM users WHERE id = ?", [user], |r| r.get(0)).optional()?.unwrap_or_default();
        Ok(Some(Some(Verdict { ring, reason: why.into(), author, time: now, extra: Default::default() })))
    }
}

/// Whether an SVG has only what an icon needs, and not too much of it. It goes by what's read of it, as a name can be written in many ways.
fn is_plain_svg(text: &str) -> bool {
    // entities can be anything, and an icon has none
    let Ok(x) = roxmltree::Document::parse_with_options(text, roxmltree::ParsingOptions { allow_dtd: false, nodes_limit: 5000, ..Default::default() }) else { return false };
    let names: Vec<String> = x.descendants().filter(|n| n.is_element()).map(|n| n.tag_name().name().to_lowercase()).collect();
    let count = |all: &[&str]| names.iter().filter(|n| all.contains(&n.as_str())).count();
    let odd = count(&["image", "feimage", "filter", "pattern", "foreignobject", "script", "marker"]);
    let runs = x.descendants().flat_map(|n| n.attributes()).any(|a| a.value().to_lowercase().contains("javascript:") || a.name().to_lowercase().starts_with("on"));
    odd == 0 && !runs && count(&["use"]) <= 16 && count(&["mask", "clippath"]) <= 32
}

/// Any picture as a small PNG. An SVG is drawn here, once and with nothing from elsewhere, so nobody ever gets the SVG itself. What
/// could take very long to draw is refused before that.
pub fn safe_picture(bytes: &[u8]) -> Result<Vec<u8>> {
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(1000)]).to_lowercase();
    let vector = head.contains("<svg") || head.contains("<?xml") || head.contains("<!doctype");
    if vector && (bytes.len() > MOST_SVG || !is_plain_svg(&String::from_utf8_lossy(bytes))) {
        return Err(Error::Bad("This SVG is too large, or has things in it that an icon doesn't need, such as scripts, filters or other pictures. Try it as PNG.".into()));
    }
    // a packed one could be anything
    if bytes.starts_with(&[0x1f, 0x8b]) {
        return Err(Error::Bad("That isn't a picture that can be read. Use PNG, JPEG, GIF, WebP, BMP or SVG.".into()));
    }
    let f = picture(bytes).map_err(|e| {
        Error::Bad(match e {
            BadPicture::TooHeavy => "The picture has more than 4 MB.",
            BadPicture::TooLarge => "The picture has more than 4096 dots at one side.",
            BadPicture::Unreadable => "That isn't a picture that can be read. Use PNG, JPEG, GIF, WebP, BMP or SVG.",
        }.into())
    })?;
    f.bytes().map(|b| b.to_vec()).ok_or_else(|| Error::Bad("That isn't a picture that can be read.".into()))
}

fn decoded(s: &str) -> Result<Vec<u8>> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.decode(s.trim()).map_err(|_| Error::Bad("The picture has to be in base64.".into()))
}

/// A technology as it's kept, whoever has it.
struct Kept {
    name: String,
    description: String,
    url: String,
    picture: Option<Vec<u8>>,
}

fn kept(t: &Connection, table: &str, id: &str, organization: Option<&str>) -> Result<Kept> {
    let whose = if organization.is_some() { "organization = ?2" } else { "?2 IS NULL" };
    let q = format!("SELECT name, description, url, picture FROM {table} WHERE id = ?1 AND {whose}");
    let found = t.query_row(&q, params![id, organization], |r| Ok(Kept { name: r.get(0)?, description: r.get(1)?, url: r.get(2)?, picture: r.get(3)? })).optional()?;
    found.ok_or(Error::NotFound)
}

fn free_name(t: &Connection, organization: &str, name: &str, but: &str) -> Result<String> {
    let name = named(name)?;
    let mut q = t.prepare_cached("SELECT name FROM technologies WHERE organization = ? AND id <> ?")?;
    for n in q.query_map([organization, but], |r| r.get::<_, String>(0))? {
        if plain_name(&n?) == plain_name(&name) {
            return Err(Error::Conflict(format!("There's already a technology called “{name}”.")));
        }
    }
    Ok(name)
}

fn kept_word(s: Option<String>) -> Option<Area> {
    s.and_then(|s| serde_json::from_value(json!(s)).ok())
}

/// The texts of one, looked at. An address has to be of a page.
fn texts(description: &str, url: &str) -> Result<(String, String)> {
    let (description, url) = (description.trim(), url.trim());
    if description.chars().count() > 2000 {
        return Err(Error::Bad("The description is too long.".into()));
    }
    if !url.is_empty() && (url.len() > 1000 || !matches!(target(url), Target::Web(_)) || !url.to_lowercase().starts_with("http")) {
        return Err(Error::Bad("The address has to begin with https://.".into()));
    }
    Ok((description.into(), url.into()))
}

/// What the organization of a landscape decided about technologies, by their names.
pub(crate) fn verdicts(db: &Connection, landscape: &str) -> Result<excalidraw_rs::architecture::radar::Verdicts> {
    let q = "SELECT t.name, t.verdict FROM technologies t JOIN landscapes l ON l.organization = t.organization WHERE l.id = ? AND t.verdict IS NOT NULL";
    let all = db.prepare_cached(q)?.query_map([landscape], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(all.into_iter().filter_map(|(n, v)| Some((excalidraw_rs::architecture::plain_name(&n), serde_json::from_str(&v).ok()?))).collect())
}

impl Service {
    /// What an organization says about AI on a landscape. The app asks for this each time before it uses AI there. If it gets no
    /// answer, that's a no.
    pub fn ai_policy(&self, landscape: &str, user: &str, model: Option<&str>) -> Result<AiPolicy> {
        let s = caller(&self.store.db(), landscape, user)?.settings;
        let models: Vec<String> = s.ai_models.iter().map(|m| m.trim().to_string()).filter(|m| !m.is_empty()).collect();
        let no = |why: &str| AiPolicy { allowed: false, models: if s.ai { models.clone() } else { vec![] }, why: why.into() };
        Ok(match model {
            _ if !s.ai => no("The organization doesn't allow AI on its landscapes. An admin can change that."),
            Some(m) if !models.is_empty() && !models.iter().any(|x| x.eq_ignore_ascii_case(m.trim())) => no("The organization only allows other models."),
            _ => AiPolicy { allowed: true, models, why: String::new() },
        })
    }

    /// Whether somebody runs this server, going by their address.
    pub fn is_operator(&self, me: &Me) -> bool {
        // an organization could have its single sign-on say any address
        !me.alone && self.config.operators.contains(&me.email.to_lowercase())
    }

    fn operator(&self, me: &Me) -> Result<()> {
        // others aren't told that there's something to look at
        if self.is_operator(me) { Ok(()) } else { Err(Error::NotFound) }
    }

    /// The technologies that an organization has for itself, and those that all have.
    pub fn technologies(&self, organization: &str, user: &str) -> Result<(Vec<Own>, Vec<Own>)> {
        let db = self.store.db();
        role(&db, organization, user)?;
        let q = "SELECT t.id, t.name, t.description, t.url, t.picture IS NOT NULL, t.changed,
                (SELECT CASE WHEN p.settled IS NULL THEN 'proposed' ELSE p.outcome END || char(10) || p.reason FROM proposed_technologies p
                    WHERE p.technology = t.id AND p.outcome <> 'withdrawn' ORDER BY p.created DESC, p.settled IS NULL DESC LIMIT 1)
            , t.area, t.verdict FROM technologies t WHERE t.organization = ? ORDER BY t.name COLLATE NOCASE, t.id";
        let read = |r: &crate::sql::Row| -> rusqlite::Result<Own> {
            let last: Option<String> = r.get(6)?;
            let (state, reason) = last.as_deref().and_then(|l| l.split_once('\n')).unwrap_or(("private", ""));
            Ok(Own { id: r.get(0)?, name: r.get(1)?, description: r.get(2)?, url: r.get(3)?, picture: r.get(4)?, changed: r.get(5)?, state: state.into(), reason: reason.into(), area: kept_word(r.get(7)?), verdict: r.get::<_, Option<String>>(8)?.and_then(|v| serde_json::from_str(&v).ok()) })
        };
        let own = db.prepare_cached(q)?.query_map([organization], read)?.collect::<rusqlite::Result<_>>()?;
        Ok((own, common(&db)?))
    }

    pub fn add_technology(&self, organization: &str, user: &str, n: &NewTechnology) -> Result<Id> {
        // before anything is drawn for somebody who may not
        admin(&self.store.db(), organization, user)?;
        let picture = n.picture.as_deref().filter(|p| !p.is_empty()).map(|p| safe_picture(&decoded(p)?)).transpose()?;
        let (description, url) = texts(n.description.as_deref().unwrap_or_default(), n.url.as_deref().unwrap_or_default())?;
        let area = n.area()?.flatten().map(Area::id);
        let now = self.now();
        self.store.all(|t| {
            admin(t, organization, user)?;
            let verdict = n.verdict(t, user, now)?.flatten().map(|v| serde_json::to_string(&v)).transpose()?;
            let name = free_name(t, organization, n.name.as_deref().unwrap_or_default(), "")?;
            let count: i64 = t.query_row("SELECT count(*) FROM technologies WHERE organization = ?", [organization], |r| r.get(0))?;
            if count >= MOST {
                return Err(Error::Conflict(format!("An organization can have {MOST} technologies of its own.")));
            }
            let id = new_id();
            t.execute(
                "INSERT INTO technologies (id, organization, name, description, url, picture, made_by, created, changed, area, verdict) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                params![id, organization, name, description, url, picture, user, now, now, area, verdict],
            )?;
            Ok(id)
        })
    }

    /// Changes one. If it's proposed at the moment, that's taken back, so that nobody agrees to something else than they saw.
    pub fn change_technology(&self, organization: &str, user: &str, id: &str, n: &NewTechnology) -> Result<()> {
        admin(&self.store.db(), organization, user)?;
        let picture = match n.picture.as_deref() {
            Some("") => Some(None),
            Some(p) => Some(Some(safe_picture(&decoded(p)?)?)),
            None => None,
        };
        let area = n.area()?;
        self.store.all(|t| {
            admin(t, organization, user)?;
            // what's decided is the organization's own, and is no part of what's proposed for all
            if let Some(a) = &area {
                t.execute("UPDATE technologies SET area = ? WHERE id = ? AND organization = ?", params![a.map(Area::id), id, organization])?;
            }
            if let Some(v) = n.verdict(t, user, self.now())? {
                let v = v.map(|v| serde_json::to_string(&v)).transpose()?;
                t.execute("UPDATE technologies SET verdict = ? WHERE id = ? AND organization = ?", params![v, id, organization])?;
            }
            let own = (&n.name, &n.description, &n.url, &n.picture);
            if own == (&None, &None, &None, &None) {
                return kept(t, "technologies", id, Some(organization)).map(drop);
            }
            let was = kept(t, "technologies", id, Some(organization))?;
            let name = match &n.name {
                Some(name) => free_name(t, organization, name, id)?,
                None => was.name,
            };
            let (description, url) = texts(n.description.as_deref().unwrap_or(&was.description), n.url.as_deref().unwrap_or(&was.url))?;
            let picture = picture.unwrap_or(was.picture);
            t.execute("UPDATE technologies SET name = ?, description = ?, url = ?, picture = ?, changed = ? WHERE id = ?", params![name, description, url, picture, self.now(), id])?;
            withdraw(t, id, user, self.now())?;
            Ok(())
        })
    }

    /// Takes one out of the list of an organization. Landscapes that use it have their own copy, and so has the list for all.
    pub fn delete_technology(&self, organization: &str, user: &str, id: &str) -> Result<()> {
        self.store.all(|t| {
            admin(t, organization, user)?;
            kept(t, "technologies", id, Some(organization))?;
            withdraw(t, id, user, self.now())?;
            t.execute("DELETE FROM technologies WHERE id = ?", [id])?;
            Ok(())
        })
    }

    /// Proposes one for all organizations, as it is now. Only an admin can, and only if they say that it may be given away.
    pub fn propose_technology(&self, organization: &str, user: &str, id: &str, consent: bool) -> Result<()> {
        if self.config.operators.is_empty() {
            return Err(Error::Conflict("Whoever runs this server hasn't said who looks at proposals, so nothing can be proposed.".into()));
        }
        self.store.all(|t| {
            admin(t, organization, user)?;
            let k = kept(t, "technologies", id, Some(organization))?;
            if !consent {
                return Err(Error::Bad("Say first that its name, description, address and picture may be given to all organizations here.".into()));
            }
            if t.query_row("SELECT 1 FROM proposed_technologies WHERE technology = ? AND settled IS NULL", [id], |_| Ok(())).optional()?.is_some() {
                return Err(Error::Conflict("It's proposed already.".into()));
            }
            t.execute(
                "INSERT INTO proposed_technologies (id, technology, organization, name, description, url, picture, made_by, created) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
                params![new_id(), id, organization, k.name, k.description, k.url, k.picture, user, self.now()],
            )?;
            Ok(())
        })
    }

    pub fn withdraw_technology(&self, organization: &str, user: &str, id: &str) -> Result<()> {
        self.store.all(|t| {
            admin(t, organization, user)?;
            kept(t, "technologies", id, Some(organization))?;
            if withdraw(t, id, user, self.now())? { Ok(()) } else { Err(Error::Conflict("It isn't proposed at the moment.".into())) }
        })
    }

    /// The picture of one that an organization has for itself, or without one of those that all have. These also if they were taken out
    /// of the list since.
    pub fn technology_picture(&self, own: Option<(&str, &str)>, id: &str) -> Result<Vec<u8>> {
        let db = self.store.db();
        let k = match own {
            Some((organization, user)) => {
                role(&db, organization, user)?;
                kept(&db, "technologies", id, Some(organization))?
            }
            None => kept(&db, "common_technologies", id, None)?,
        };
        k.picture.ok_or(Error::NotFound)
    }

    // ------------------------------------------------------------- for whoever runs the server

    pub fn proposals(&self, me: &Me) -> Result<Vec<Value>> {
        self.operator(me)?;
        let db = self.store.db();
        let q = "SELECT p.id, p.name, p.description, p.url, p.picture IS NOT NULL, p.created, o.name FROM proposed_technologies p JOIN organizations o ON o.id = p.organization
            WHERE p.settled IS NULL ORDER BY p.created, p.id";
        let mut q = db.prepare_cached(q)?;
        let rows = q.query_map([], |r| {
            Ok(json!({
                "id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "description": r.get::<_, String>(2)?, "url": r.get::<_, String>(3)?,
                "picture": r.get::<_, bool>(4)?, "created": r.get::<_, i64>(5)?, "organization": r.get::<_, String>(6)?,
            }))
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Accepts or rejects one. If it's rejected, the organization keeps it for itself, and is told why.
    pub fn settle_proposal(&self, me: &Me, id: &str, accept: bool, reason: &str) -> Result<()> {
        self.operator(me)?;
        let reason: String = reason.trim().chars().take(500).collect();
        if !accept && reason.is_empty() {
            return Err(Error::Bad("Say why, so that they know what to change.".into()));
        }
        let now = self.now();
        self.store.all(|t| {
            let k = kept(t, "proposed_technologies", id, None)?;
            let outcome = if accept { "accepted" } else { "rejected" };
            let q = "UPDATE proposed_technologies SET settled = ?, settled_by = ?, outcome = ?, reason = ? WHERE id = ? AND settled IS NULL";
            if t.execute(q, params![now, me.user, outcome, reason, id])? != 1 {
                return Err(Error::Conflict("It was taken back, or somebody has decided it already.".into()));
            }
            if accept {
                if common(t)?.iter().any(|c| plain_name(&c.name) == plain_name(&k.name)) {
                    return Err(Error::Conflict(format!("All have a technology called “{}” already.", k.name)));
                }
                t.execute(
                    "INSERT INTO common_technologies (id, name, description, url, picture, created) VALUES (?, ?, ?, ?, ?, ?)",
                    params![new_id(), k.name, k.description, k.url, k.picture, now],
                )?;
            }
            Ok(())
        })
    }

    /// Takes one out of the list for all. Landscapes that have it keep it.
    pub fn retire_technology(&self, me: &Me, id: &str) -> Result<()> {
        self.operator(me)?;
        let n = self.store.db().execute("UPDATE common_technologies SET retired = ? WHERE id = ? AND retired IS NULL", params![self.now(), id])?;
        if n > 0 { Ok(()) } else { Err(Error::NotFound) }
    }
}

fn common(t: &Connection) -> Result<Vec<Own>> {
    let mut q = t.prepare_cached("SELECT id, name, description, url, picture IS NOT NULL, created FROM common_technologies WHERE retired IS NULL ORDER BY name COLLATE NOCASE, id")?;
    let rows = q.query_map([], |r| {
        Ok(Own { id: r.get(0)?, name: r.get(1)?, description: r.get(2)?, url: r.get(3)?, picture: r.get(4)?, changed: r.get(5)?, state: "common".into(), reason: String::new(), area: None, verdict: None })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn withdraw(t: &Connection, technology: &str, by: &str, now: i64) -> Result<bool> {
    let q = "UPDATE proposed_technologies SET settled = ?, settled_by = ?, outcome = 'withdrawn' WHERE technology = ? AND settled IS NULL";
    Ok(t.execute(q, params![now, by, technology])? > 0)
}

pub fn routes() -> Router<App> {
    Router::new()
        .route("/landscapes/{l}/ai", get(ai))
        .route("/organizations/{o}/technologies", get(all).post(add))
        .route("/organizations/{o}/technologies/{t}", patch(change).delete(remove))
        .route("/organizations/{o}/technologies/{t}/picture", get(own_picture))
        .route("/organizations/{o}/technologies/{t}/proposal", post(propose).delete(take_back))
        .route("/technologies/{t}/picture", get(common_picture))
        .route("/technologies/{t}", delete(retire))
        .route("/proposals", get(proposals))
        .route("/proposals/{p}", post(settle))
        .route("/proposals/{p}/picture", get(proposed_picture))
}

/// `?model=` asks about one of them.
async fn ai(State(s): State<App>, Who(me): Who, Path(l): Path<String>, Query(q): Query<HashMap<String, String>>) -> Result<Json<Value>> {
    let l = checked(&l)?;
    apart(move || Ok(Json(json!(s.ai_policy(&l, &me.user, q.get("model").map(|m| m.as_str()))?)))).await
}

async fn all(State(s): State<App>, Who(me): Who, Path(o): Path<String>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || {
        let (own, common) = s.technologies(&o, &me.user)?;
        Ok(Json(json!({ "own": own, "common": common, "canPropose": !s.config.operators.is_empty() })))
    }).await
}

async fn add(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Json(n): Json<NewTechnology>) -> Result<(StatusCode, Json<Value>)> {
    let o = checked(&o)?;
    apart(move || Ok((StatusCode::CREATED, Json(json!({ "id": s.add_technology(&o, &me.user, &n)? }))))).await
}

async fn change(State(s): State<App>, Who(me): Who, Path((o, t)): Path<(String, String)>, Json(n): Json<NewTechnology>) -> Result<StatusCode> {
    let (o, t) = (checked(&o)?, checked(&t)?);
    apart(move || s.change_technology(&o, &me.user, &t, &n)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove(State(s): State<App>, Who(me): Who, Path((o, t)): Path<(String, String)>) -> Result<StatusCode> {
    let (o, t) = (checked(&o)?, checked(&t)?);
    apart(move || s.delete_technology(&o, &me.user, &t)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// What's in here was drawn by this server, so it's a PNG whatever was sent.
fn shown(png: Vec<u8>) -> Response {
    ([(header::CONTENT_TYPE, HeaderValue::from_static("image/png")), (header::CACHE_CONTROL, HeaderValue::from_static("private, no-cache"))], png).into_response()
}

async fn own_picture(State(s): State<App>, Who(me): Who, Path((o, t)): Path<(String, String)>) -> Result<Response> {
    let (o, t) = (checked(&o)?, checked(&t)?);
    apart(move || Ok(shown(s.technology_picture(Some((&o, &me.user)), &t)?))).await
}

/// Also of those that were taken out of the list since, for whoever has it open.
async fn common_picture(State(s): State<App>, Who(_): Who, Path(t): Path<String>) -> Result<Response> {
    let t = checked(&t)?;
    apart(move || Ok(shown(s.technology_picture(None, &t)?))).await
}

async fn proposed_picture(State(s): State<App>, Who(me): Who, Path(p): Path<String>) -> Result<Response> {
    let p = checked(&p)?;
    apart(move || {
        s.operator(&me)?;
        Ok(shown(kept(&s.store.db(), "proposed_technologies", &p, None)?.picture.ok_or(Error::NotFound)?))
    }).await
}

#[derive(Deserialize)]
struct Consent {
    /// Whether they say that it may be given to all.
    #[serde(default)]
    consent: bool,
}

async fn propose(State(s): State<App>, Who(me): Who, Path((o, t)): Path<(String, String)>, Json(c): Json<Consent>) -> Result<StatusCode> {
    let (o, t) = (checked(&o)?, checked(&t)?);
    apart(move || s.propose_technology(&o, &me.user, &t, c.consent)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn take_back(State(s): State<App>, Who(me): Who, Path((o, t)): Path<(String, String)>) -> Result<StatusCode> {
    let (o, t) = (checked(&o)?, checked(&t)?);
    apart(move || s.withdraw_technology(&o, &me.user, &t)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn retire(State(s): State<App>, Who(me): Who, Path(t): Path<String>) -> Result<StatusCode> {
    let t = checked(&t)?;
    apart(move || s.retire_technology(&me, &t)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn proposals(State(s): State<App>, Who(me): Who) -> Result<Json<Value>> {
    apart(move || Ok(Json(json!(s.proposals(&me)?)))).await
}

#[derive(Deserialize)]
struct Decision {
    accept: bool,
    #[serde(default)]
    reason: String,
}

async fn settle(State(s): State<App>, Who(me): Who, Path(p): Path<String>, Json(d): Json<Decision>) -> Result<StatusCode> {
    let p = checked(&p)?;
    apart(move || s.settle_proposal(&me, &p, d.accept, &d.reason)).await?;
    Ok(StatusCode::NO_CONTENT)
}

