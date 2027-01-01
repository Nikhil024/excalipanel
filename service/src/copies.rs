//! Copying a landscape to another organization (C11). Admins of both can. The copy has ids of its own, and nothing in it leads back:
//! no people, no teams, no locks, no comments or links that let somebody in, and none of what was kept of the past.

use crate::api::{App, apart};
use crate::asked::Who;
use crate::error::{Error, Result, checked};
use crate::hub::with_images;
use crate::orgs::{admin, caller, named};
use crate::policy::Right;
use crate::store::add_landscape;
use crate::Service;
use crate::sql::{OptionalExtension, params};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use excalidraw_rs::architecture::{Id, Kind, Model, Project, copied_into, redacted, redacted_source};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// So many ids are shown before copying. All of them are new, however many there are.
const MOST_SHOWN: usize = 1000;

#[derive(Clone, Debug, Deserialize)]
pub struct Copying {
    /// The organization that it's copied to.
    pub to: Id,
    /// Made by whoever asks. The same one makes the same ids, and one copy.
    pub request: Id,
    /// What the copy is called. As the landscape, if nothing is said.
    pub name: Option<String>,
    /// The number of the last change that was looked at. The copy is only made if nothing has changed since.
    pub seq: Option<u64>,
}

/// What a copy will be, before there is one.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    pub name: String,
    pub seq: u64,
    pub organization: String,
    /// How many of each kind there are in it.
    pub has: BTreeMap<&'static str, usize>,
    pub left_out: LeftOut,
    /// How many people of the other organization will see it at once.
    pub seen_by: usize,
    pub ids: Vec<Mapped>,
    /// How many more ids there are.
    pub more: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct Mapped {
    pub kind: Kind,
    pub name: String,
    pub from: Id,
    pub to: Id,
}

/// What stays behind, and how much of it.
type LeftOut = BTreeMap<&'static str, usize>;

/// Ids that look like any other, and are the same each time for the same request.
fn ids_for(request: &str) -> impl FnMut() -> Id {
    use base64::Engine;
    let mut n = 0u64;
    let request = request.to_string();
    move || {
        n += 1;
        let d = Sha256::digest(format!("copy/{request}/{n}"));
        let mut s = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(d);
        s.truncate(21);
        s
    }
}

/// Takes out whatever is about people or lets somebody in.
struct Cleaner {
    /// Where this server is. Addresses at it only mean something to those who may.
    here: String,
    left: LeftOut,
    unnamed: usize,
}

impl Cleaner {
    fn out(&mut self, what: &'static str, n: usize) {
        if n > 0 {
            *self.left.entry(what).or_default() += n;
        }
    }

    fn text(&self, s: &str) -> String {
        redacted(&self.away(s, &[]))
    }

    /// Without addresses of this server. `also` has signs that end one as well.
    fn away(&self, s: &str, also: &[char]) -> String {
        let mut out = String::with_capacity(s.len());
        let (small, mut from) = (s.to_ascii_lowercase(), 0);
        while let Some(at) = small[from..].find(&self.here) {
            let url = &s[from + at..];
            let len = url.find(|c: char| c.is_whitespace() || matches!(c, ')' | ']' | '>' | '"' | '<' | '`') || also.contains(&c)).unwrap_or(url.len());
            out += &s[from..from + at];
            out += "(link left out)";
            from += at + len;
        }
        out + &s[from..]
    }

    /// The same for what's written in a language of its own, where other signs are around an address.
    fn source(&self, s: &str) -> String {
        redacted_source(&self.away(s, &['\'', ',', '}', ';']))
    }

    /// Goes through all of a model as JSON, so that nothing that comes to it later is forgotten.
    fn clean(&mut self, v: &mut Value) {
        match v {
            Value::Array(l) => l.iter_mut().for_each(|v| self.clean(v)),
            Value::Object(m) => {
                self.fields(m);
                m.values_mut().for_each(|v| self.clean(v));
            }
            _ => {}
        }
    }

    fn fields(&mut self, m: &mut Map<String, Value>) {
        for (key, what) in [("author", "people"), ("handles", "handles"), ("externalId", "handles"), ("labels", "handles")] {
            if m.get(key).is_some_and(|v| v.is_string() || v.is_array() || key == "labels" && v.is_object()) {
                m.remove(key);
                self.out(what, 1);
            }
        }
        // of an object, and not the teams themselves
        if m.get("teams").is_some_and(Value::is_array) {
            m.remove("teams");
            self.out("owners", 1);
        }
        // elements can be locked too, which only keeps them from being moved
        if m.contains_key("domain") && m.contains_key("kind") && m.remove("locked").is_some() {
            self.out("locks", 1);
        }
        if let Some(Value::Array(l)) = m.get_mut("links") {
            let all = l.len();
            l.retain(|l| l["url"].as_str().is_some_and(|u| self.text(u) == u));
            let gone = all - l.len();
            self.out("links", gone);
        }
        // the same for where a contract answers, each of which has to have an address
        if let Some(Value::Array(l)) = m.get_mut("servers") {
            let all = l.len();
            l.retain(|l| l["url"].as_str().is_some_and(|u| self.text(u) == u || u.starts_with('/') && self.source(u) == u));
            let gone = all - l.len();
            self.out("links", gone);
        }
        for key in ["url", "docs", "news", "link"] {
            if m.get(key).and_then(Value::as_str).is_some_and(|u| self.text(u) != u) {
                m.remove(key);
                self.out("links", 1);
            }
        }
        // what's written in a language of its own has paths that aren't of a computer. A channel has `schema` and a contract `providers`
        let source = m.contains_key("schema") || m.contains_key("topic") || m.contains_key("providers") || matches!(m.get("kind").and_then(Value::as_str), Some("openapi" | "grpc" | "graphql" | "asyncapi" | "mcp"));
        if source {
            for key in ["text", "schema", "topic"] {
                let Some(Value::String(s)) = m.get(key) else { continue };
                let new = self.source(s);
                if new != *s {
                    self.out("texts", 1);
                    m.insert(key.into(), Value::String(new));
                }
            }
            if m.remove("file").is_some() {
                self.out("links", 1);
            }
        }
        for (key, v) in m.iter_mut() {
            let Value::String(s) = v else { continue };
            if source && key == "text" {
                continue;
            }
            let is_name = matches!(key.as_str(), "name" | "title");
            if is_name || matches!(key.as_str(), "caption" | "description" | "summary" | "context" | "decision" | "notes" | "detail" | "text" | "originalText") {
                let new = self.text(s);
                if new != *s {
                    self.out("texts", 1);
                    // two things next to each other mustn't have the same name
                    self.unnamed += usize::from(is_name);
                    *v = Value::String(if is_name { format!("{new} {}", self.unnamed) } else { new });
                }
            }
        }
    }
}

/// The copy itself, the ids of its records by those they had, and what was left out.
fn copy_of(p: &Project, name: &str, request: &str, here: &str, time: i64) -> Result<(Project, Vec<Mapped>, LeftOut)> {
    let mut c = Cleaner { here: here.to_ascii_lowercase(), left: BTreeMap::new(), unnamed: 0 };
    let people: BTreeSet<&str> = p.journal.iter().map(|e| e.author.as_str()).chain(p.versions.iter().map(|v| v.author.as_str())).filter(|a| !a.is_empty()).collect();
    let past = [("people", people.len()), ("history", p.journal.len()), ("versions", p.versions.len()), ("proposals", p.drafts.len()), ("teams", p.model.teams.len())];
    past.into_iter().for_each(|(what, n)| c.out(what, n));
    let mut v = serde_json::to_value(&p.model)?;
    if let Some(m) = v.as_object_mut() {
        m.remove("teams");
    }
    c.clean(&mut v);
    let model: Model = serde_json::from_value(v)?;
    // the same ids as `duplicate` makes, as it begins with this
    let (_, ids) = copied_into(&Model::default(), &model, &mut ids_for(request));
    let copy = Project { model, versions: vec![], drafts: vec![], journal: vec![], schedule: None, ..p.clone() }.duplicate(name, &mut ids_for(request), time);
    if let Some(e) = copy.model.problems().into_iter().next() {
        return Err(e.into());
    }
    let mut all = vec![];
    for kind in Kind::ALL {
        for (from, to) in &ids {
            if let Some(r) = copy.model.get(*kind, to) {
                all.push(Mapped { kind: *kind, name: copy.model.title(&r), from: from.clone(), to: to.clone() });
            }
        }
    }
    all.sort_by(|a, b| (a.kind, &a.name, &a.from).cmp(&(b.kind, &b.name, &b.from)));
    Ok((copy, all, c.left))
}

/// Whoever asks here and there is the same person, or two keys, as each only has to do with one organization.
#[derive(Clone, Copy, Debug)]
pub struct Both<'a> {
    pub here: &'a str,
    pub there: &'a str,
}

fn admins_of_both(t: &crate::sql::Connection, landscape: &str, to: &str, by: Both) -> Result<()> {
    let c = caller(t, landscape, by.here)?;
    c.check(Right::Manage)?;
    admin(t, &c.organization, by.here)?;
    admin(t, to, by.there)?;
    if c.organization == to {
        return Err(Error::Bad("It's in this organization already. Choose another one.".into()));
    }
    Ok(())
}

impl Service {
    fn prepared(&self, landscape: &str, by: Both, c: &Copying) -> Result<(Project, u64, Vec<Mapped>, LeftOut)> {
        checked(&c.request).map_err(|_| Error::Bad("The request needs an id of its own.".into()))?;
        admins_of_both(&self.store.db(), landscape, &c.to, by)?;
        let (p, seq) = self.hub.look(landscape, |x| (x.project().clone(), x.seq))?;
        if c.seq.is_some_and(|s| s != seq) {
            return Err(Error::Conflict("The landscape was changed since you looked. Look at it again before you copy it.".into()));
        }
        let name = named(c.name.as_deref().filter(|n| !n.trim().is_empty()).unwrap_or(&p.model.landscape.name))?;
        let (copy, ids, left) = copy_of(&with_images(&self.store, landscape, p)?, &name, &c.request, &self.config.address, self.now())?;
        Ok((copy, seq, ids, left))
    }

    /// What would come of it. Nothing is made.
    pub fn preview_copy(&self, landscape: &str, by: Both, c: &Copying) -> Result<Preview> {
        let (p, seq, mut ids, left_out) = self.prepared(landscape, by, c)?;
        let db = self.store.db();
        let organization = db.query_row("SELECT name FROM organizations WHERE id = ?", [&c.to], |r| r.get(0))?;
        let q = "SELECT count(*) FROM members WHERE organization = ? AND (role = 'admin' OR everywhere <> 'none')";
        let seen_by: i64 = db.query_row(q, [&c.to], |r| r.get(0))?;
        let m = &p.model;
        let objects = m.objects.values().filter(|o| o.parent.is_some()).count();
        let has = [
            ("objects", objects), ("connections", m.connections.len()), ("diagrams", m.diagrams.len()), ("flows", m.flows.len()),
            ("technologies", m.technologies.len()), ("tags", m.tags.len()), ("decisions", m.decisions.len()), ("contracts", m.contracts.len()), ("channels", m.channels.len()), ("documents", m.documents.len()), ("images", p.files.len()),
        ].into_iter().collect();
        let more = ids.len().saturating_sub(MOST_SHOWN);
        ids.truncate(MOST_SHOWN);
        Ok(Preview { name: p.model.landscape.name.clone(), seq, organization, has, left_out, seen_by: seen_by as usize, ids, more })
    }

    pub fn copy_landscape(&self, landscape: &str, by: Both, c: &Copying) -> Result<Id> {
        let (p, seq, ..) = self.prepared(landscape, by, c)?;
        self.store.all(|t| {
            // rights can be taken away while it was worked out, and the landscape can be changed
            admins_of_both(t, landscape, &c.to, by)?;
            let now: i64 = t.query_row("SELECT seq FROM landscapes WHERE id = ?", params![landscape], |r| r.get(0))?;
            if now as u64 != seq {
                return Err(Error::Conflict("The landscape was changed just now. Look at it again before you copy it.".into()));
            }
            self.has_room_for(t, &c.to)?;
            let id = add_landscape(t, &c.to, by.there, Some(&format!("copy-{}", c.request)), &p, self.now())?;
            crate::audit::arrived(t, &c.to, by.there, &id, self.now())?;
            Ok(id)
        })
    }
}

impl Service {
    /// Another landscape in the same organization with all that's in this one now, as the app makes of a file, but with the teams that own things.
    /// Its past stays behind. Whoever was given something else for this one than for all has the same for the other, so nobody sees more by it.
    pub fn duplicate_landscape(&self, landscape: &str, user: &str, request: &str, name: Option<&str>, seen: Option<u64>) -> Result<Id> {
        let may = |t: &crate::sql::Connection| -> Result<Id> {
            let c = caller(t, landscape, user)?;
            c.check(Right::Export)?;
            admin(t, &c.organization, user)?;
            Ok(c.organization)
        };
        let organization = may(&self.store.db())?;
        let (p, seq) = self.hub.look(landscape, |x| (x.project().clone(), x.seq))?;
        if seen.is_some_and(|s| s != seq) {
            return Err(Error::Conflict("The landscape was changed since you looked.".into()));
        }
        let name = named(&name.map_or_else(|| format!("{} copy", p.model.landscape.name), Into::into))?;
        let p = Project { versions: vec![], drafts: vec![], journal: vec![], releases: vec![], memories: vec![], looks: vec![], dashboards: vec![], ..p };
        let p = with_images(&self.store, landscape, p)?;
        let (_, ids) = copied_into(&Model::default(), &p.model, &mut ids_for(request));
        let mut copy = p.duplicate(&name, &mut ids_for(request), self.now());
        // teams are those of the organization, wherever they own something
        let teams: BTreeMap<&Id, &Id> = p.model.teams.keys().filter_map(|t| Some((ids.get(t)?, t))).collect();
        for (new, old) in &teams {
            copy.model.teams.remove(*new);
            copy.model.teams.insert((*old).clone(), p.model.teams[*old].clone());
        }
        for o in copy.model.objects.values_mut().filter(|o| !o.teams.is_empty()) {
            Arc::make_mut(o).teams.iter_mut().for_each(|t| *t = teams.get(t).map_or_else(|| t.clone(), |x| (*x).clone()));
        }
        if let Some(e) = copy.model.problems().into_iter().next() {
            return Err(e.into());
        }
        self.store.all(|t| {
            may(t)?;
            let request = format!("duplicate-{request}");
            let q = "SELECT id FROM landscapes WHERE organization = ? AND request = ?";
            if let Some(id) = t.query_row(q, params![organization, request], |r| r.get(0)).optional()? {
                return Ok(id);
            }
            self.has_room_for(t, &organization)?;
            let id = add_landscape(t, &organization, user, Some(&request), &copy, self.now())?;
            t.execute("INSERT INTO grants (landscape, user, access) SELECT ?, user, access FROM grants WHERE landscape = ?", params![id, landscape])?;
            t.execute("INSERT INTO team_grants (landscape, team, access) SELECT ?, team, access FROM team_grants WHERE landscape = ?", params![id, landscape])?;
            // the same for whoever hasn't accepted yet
            let mut q = t.prepare_cached("SELECT id, grants FROM invitations WHERE organization = ? AND used IS NULL AND revoked IS NULL")?;
            for r in q.query_map([&organization], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
                let (invitation, grants) = r?;
                let mut grants: crate::invites::Grants = serde_json::from_str(&grants)?;
                if let Some(a) = grants.get(landscape).copied() {
                    grants.insert(id.clone(), a);
                    t.execute("UPDATE invitations SET grants = ? WHERE id = ?", params![serde_json::to_string(&grants)?, invitation])?;
                }
            }
            Ok(id)
        })
    }
}

#[derive(Deserialize)]
struct Another {
    request: Id,
    name: Option<String>,
}

async fn duplicate(State(s): State<App>, Who(me): Who, Path(l): Path<String>, Json(n): Json<Another>) -> Result<(StatusCode, Json<Value>)> {
    let (l, r) = (checked(&l)?, checked(&n.request)?);
    apart(move || Ok((StatusCode::CREATED, Json(json!({ "id": s.duplicate_landscape(&l, &me.user, &r, n.name.as_deref(), None)? }))))).await
}

pub fn routes() -> Router<App> {
    Router::new().route("/landscapes/{l}/copy/preview", post(preview)).route("/landscapes/{l}/copy", post(copy)).route("/landscapes/{l}/duplicate", post(duplicate))
}

async fn preview(State(s): State<App>, Who(me): Who, Path(l): Path<String>, Json(c): Json<Copying>) -> Result<Json<Value>> {
    let l = checked(&l)?;
    apart(move || Ok(Json(json!(s.preview_copy(&l, Both { here: &me.user, there: &me.user }, &c)?)))).await
}

async fn copy(State(s): State<App>, Who(me): Who, Path(l): Path<String>, Json(c): Json<Copying>) -> Result<(StatusCode, Json<Value>)> {
    let l = checked(&l)?;
    apart(move || {
        let id = s.copy_landscape(&l, Both { here: &me.user, there: &me.user }, &c)?;
        Ok((StatusCode::CREATED, Json(json!(s.landscape_info(&id, &me.user)?))))
    }).await
}
