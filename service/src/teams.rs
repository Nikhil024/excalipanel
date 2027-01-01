//! Teams of an organization (C08): who's in them, and what they own. In a landscape a team is a record with the same id, so that
//! objects can refer to it. What it's called is decided here, and brought to each landscape that knows it.

use crate::api::{App, apart};
use crate::asked::Who;
use crate::error::{Error, Result, checked};
use crate::orgs::{self, admin, caller, named, read, role};
use crate::policy::{self, Access, Role};
use crate::team_access::{self, Grants, give, in_team};
use crate::sql::{Connection, OptionalExtension, params};
use crate::{Service, new_id};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, put};
use axum::{Json, Router};
use excalidraw_rs::architecture::{Command, Id, Kind, Model, Object, ObjectKind, Record, Team, Transaction, plain_name};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::hash::{Hash, Hasher};
use std::sync::Arc;

/// So many objects are listed for each landscape. How many there are is always told.
const MOST: usize = 200;

#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct TeamInfo {
    pub id: Id,
    pub name: String,
    pub color: String,
    pub description: String,
    pub members: Vec<TeamMember>,
    /// What everybody in it may do, by landscape. Only for admins.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Option<BTreeMap<Id, Access>>")]
    pub grants: Option<Grants>,
}

#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
pub struct TeamMember {
    pub user: Id,
    pub name: String,
    #[schemars(with = "String")]
    pub role: Role,
    /// Only for admins.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
}

/// What becomes of an object once something is taken away.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Then {
    /// It stays locked, and nobody is left in its teams, so only admins can change it.
    AdminsOnly,
    /// It stays locked for others who are in its teams.
    OtherTeams,
    /// It has no team any more, so its lock is nobody's, and everybody who edits can change it.
    Open,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Owned {
    pub id: Id,
    pub name: String,
    pub kind: ObjectKind,
    pub locked: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub then: Option<Then>,
}

/// What a team owns in one landscape.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Holding {
    pub landscape: Id,
    pub name: String,
    pub count: usize,
    pub objects: Vec<Owned>,
}

/// The teams of an organization, as they are in its landscapes.
pub fn records(db: &Connection, organization: &str) -> Result<BTreeMap<Id, Team>> {
    let mut q = db.prepare_cached("SELECT id, name, color, description FROM teams WHERE organization = ?")?;
    let rows = q.query_map([organization], |r| {
        let t = Team { id: r.get(0)?, name: r.get(1)?, color: r.get(2)?, description: r.get(3)?, ..Default::default() };
        Ok((t.id.clone(), t))
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub(crate) fn is_color(c: &str) -> bool {
    c.is_empty() || c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

/// Teams that were deleted, by their ids: what they were called, and who has what was theirs.
type Gone = BTreeMap<Id, (String, Option<Id>)>;

/// What's left to do in a model so that its teams are those of the organization.
fn mending(m: &Model, teams: &BTreeMap<Id, Team>, gone: &Gone) -> Vec<(String, Vec<Command>)> {
    let mut out = vec![];
    let mut put: Vec<Id> = vec![];
    for t in m.teams.values() {
        if let Some(n) = teams.get(&t.id) {
            if (&t.name, &t.color, &t.description) != (&n.name, &n.color, &n.description) {
                let fields = json!({ "name": n.name, "color": n.color, "description": n.description });
                let label = if t.name == n.name { format!("Change team {}", n.name) } else { format!("Rename team {} to {}", t.name, n.name) };
                out.push((label, vec![Command::Patch { kind: Kind::Team, id: t.id.clone(), fields: fields.as_object().cloned().unwrap_or_default() }]));
            }
        } else if let Some((_, heir)) = gone.get(&t.id) {
            // whoever got it may be gone by now too
            let mut heir = heir.as_ref();
            let mut left = gone.len();
            while let Some(g) = heir.and_then(|h| gone.get(h)).filter(|_| left > 0) {
                (heir, left) = (g.1.as_ref(), left - 1);
            }
            let heir = heir.and_then(|h| teams.get(h));
            let mut c = vec![];
            if let Some(h) = heir {
                if !m.teams.contains_key(&h.id) && !put.contains(&h.id) {
                    c.push(Command::Put { record: Record::Team(Arc::new(h.clone())) });
                    put.push(h.id.clone());
                }
                for o in m.objects.values().filter(|o| o.teams.contains(&t.id)) {
                    let mut l: Vec<Id> = o.teams.iter().map(|x| if *x == t.id { h.id.clone() } else { x.clone() }).collect();
                    let mut had = std::collections::HashSet::new();
                    l.retain(|x| had.insert(x.clone()));
                    let fields = json!({ "teams": l });
                    c.push(Command::Patch { kind: Kind::Object, id: o.id.clone(), fields: fields.as_object().cloned().unwrap_or_default() });
                }
            }
            c.push(Command::Delete { kind: Kind::Team, id: t.id.clone() });
            let label = match heir {
                Some(h) => format!("Delete team {}, and give what it owns to {}", t.name, h.name),
                None => format!("Delete team {}", t.name),
            };
            out.push((label, c));
        }
    }
    out
}

impl Service {
    pub fn teams(&self, organization: &str, user: &str) -> Result<Vec<TeamInfo>> {
        teams_of(&self.store.db(), organization, user)
    }

    /// Whether a name can be used for a team. Two with the same can't be told apart on a diagram.
    fn free_team_name(t: &Connection, organization: &str, name: &str, but: &str) -> Result<String> {
        let name = named(name)?;
        if records(t, organization)?.values().any(|x| x.id != but && plain_name(&x.name) == plain_name(&name)) {
            return Err(Error::Conflict(format!("There's already a team called “{name}”.")));
        }
        Ok(name)
    }

    pub fn add_team(&self, organization: &str, user: &str, n: &NewTeam) -> Result<TeamInfo> {
        self.store.all(|t| {
            admin(t, organization, user)?;
            let name = Self::free_team_name(t, organization, n.name.as_deref().unwrap_or_default(), "")?;
            let (color, description) = n.looks("", "")?;
            let id = new_id();
            t.execute("INSERT INTO teams (id, organization, name, color, description) VALUES (?, ?, ?, ?, ?)", params![id, organization, name, color, description])?;
            give(t, organization, &id, &n.grants, self.now())?;
            let grants = n.grants.iter().filter_map(|(l, a)| Some((l.clone(), (*a)?))).filter(|g| g.1 > Access::None).collect();
            Ok(TeamInfo { id, name, color, description, members: vec![], grants: Some(grants) })
        })
    }

    /// Changes what a team is called and looks like, here and in each landscape that knows it.
    pub fn change_team(&self, organization: &str, user: &str, team: &str, n: &NewTeam) -> Result<()> {
        let by = self.store.all(|t| {
            admin(t, organization, user)?;
            let was = records(t, organization)?.remove(team).ok_or(Error::NotFound)?;
            let name = match &n.name {
                Some(name) => Self::free_team_name(t, organization, name, team)?,
                None => was.name.clone(),
            };
            let (color, description) = n.looks(&was.color, &was.description)?;
            t.execute("UPDATE teams SET name = ?, color = ?, description = ? WHERE id = ?", params![name, color, description, team])?;
            give(t, organization, team, &n.grants, self.now())?;
            Ok(t.query_row("SELECT name FROM users WHERE id = ?", [user], |r| r.get::<_, String>(0))?)
        })?;
        if !n.grants.is_empty() {
            self.hub.rights_changed(organization, None);
        }
        self.mend_teams_of(Some(organization), &by)?;
        Ok(())
    }

    /// Deletes a team. What it owns goes to `heir`, or has one owner less.
    pub fn delete_team(&self, organization: &str, user: &str, team: &str, heir: Option<&str>) -> Result<()> {
        let by = self.store.all(|t| {
            admin(t, organization, user)?;
            let all = records(t, organization)?;
            let was = all.get(team).ok_or(Error::NotFound)?;
            if heir.is_some_and(|h| h == team || !all.contains_key(h)) {
                return Err(Error::Bad("Choose another team of this organization.".into()));
            }
            t.execute("INSERT INTO gone_teams (team, organization, name, heir) VALUES (?, ?, ?, ?)", params![team, organization, was.name, heir])?;
            // what they had by it is gone with it, and doesn't go to the heir
            orgs::with_less(t, organization, &in_team(t, team)?, self.now(), || Ok(t.execute("DELETE FROM teams WHERE id = ?", [team])?))?;
            Ok(t.query_row("SELECT name FROM users WHERE id = ?", [user], |r| r.get::<_, String>(0))?)
        })?;
        self.hub.rights_changed(organization, None);
        self.mend_teams_of(Some(organization), &by)?;
        Ok(())
    }

    /// Puts somebody into a team, or takes them out.
    pub fn set_team_member(&self, organization: &str, by: &str, team: &str, user: &str, is_in: bool) -> Result<()> {
        self.store.all(|t| {
            admin(t, organization, by)?;
            t.query_row("SELECT 1 FROM teams WHERE id = ? AND organization = ?", params![team, organization], |_| Ok(())).optional()?.ok_or(Error::NotFound)?;
            // a key has a role too, but it's nobody who could be in a team
            crate::orgs::member_role(t, organization, user)?;
            let q = if is_in { "INSERT OR IGNORE INTO team_members (team, user) VALUES (?, ?)" } else { "DELETE FROM team_members WHERE team = ? AND user = ?" };
            orgs::with_less(t, organization, &[user.into()], self.now(), || Ok(t.execute(q, params![team, user])?))?;
            Ok(())
        })?;
        self.hub.rights_changed(organization, Some(user));
        Ok(())
    }

    /// Has the landscapes of an organization, or all, know its teams as they are. What was missed, say by a restart in the middle of
    /// it, is made up for later, so it doesn't matter if one of them can't be changed now. Gives how many were changed.
    fn mend_teams_of(&self, organization: Option<&str>, by: &str) -> Result<usize> {
        let mut known: HashMap<Id, (BTreeMap<Id, Team>, Gone)> = HashMap::new();
        let all: Vec<(Id, Id)> = {
            let db = self.store.db();
            let mut q = db.prepare_cached("SELECT id, organization FROM landscapes WHERE deleted IS NULL AND (?1 IS NULL OR organization = ?1)")?;
            let all: Vec<(Id, Id)> = q.query_map([organization], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
            for (_, o) in &all {
                if !known.contains_key(o) {
                    let mut q = db.prepare_cached("SELECT team, name, heir FROM gone_teams WHERE organization = ?")?;
                    let gone = q.query_map([o], |r| Ok((r.get(0)?, (r.get(1)?, r.get(2)?))))?.collect::<rusqlite::Result<_>>()?;
                    known.insert(o.clone(), (records(&db, o)?, gone));
                }
            }
            all
        };
        let mut n = 0;
        for (l, o) in all {
            let (teams, gone) = &known[&o];
            if teams.is_empty() && gone.is_empty() {
                continue;
            }
            let time = self.now();
            let mut h = std::hash::DefaultHasher::new();
            format!("{teams:?} {:?}", gone.iter().collect::<BTreeMap<_, _>>()).hash(&mut h);
            let done = self.hub.find(&l, "teams", h.finish(), |p| json!(!mending(&p.model, teams, gone).is_empty())).and_then(|needed| {
                if needed == true {
                    self.hub.by_itself(&l, |s| {
                        s.show(excalidraw_rs::architecture::Showing::Current)?;
                        // worked out again, as somebody could have changed it since
                        for (label, commands) in mending(s.current(), teams, gone) {
                            s.carry_out(&Transaction { revision: s.revision(), author: by.into(), time, label, commands }, None)?;
                        }
                        Ok(())
                    })?;
                    n += 1;
                }
                Ok(())
            });
            match done {
                // it was deleted meanwhile
                Ok(()) | Err(Error::NotFound) => {}
                Err(e) => eprintln!("the teams of {l}: {e}"),
            }
        }
        Ok(n)
    }

    pub fn mend_teams(&self) -> Result<usize> {
        self.mend_teams_of(None, "")
    }

    /// What teams own in the landscapes that somebody may look at, with so many objects of each at most. `then` says what becomes of a lock.
    fn holdings(&self, organization: &str, user: &str, most: usize, fits: impl Fn(&Object) -> bool, then: impl Fn(&Object) -> Option<Then>) -> Result<Vec<Holding>> {
        let mut out = vec![];
        for l in self.landscapes(organization, user)? {
            let (count, objects) = self.hub.look(&l.id, |x| {
                let mut all: Vec<&Arc<Object>> = x.project().model.objects.values().filter(|o| o.kind != ObjectKind::Root && fits(o)).collect();
                all.sort_by_cached_key(|o| (!policy::is_locked(o), plain_name(&o.name), o.id.clone()));
                let owned = |o: &&Arc<Object>| Owned { id: o.id.clone(), name: o.name.clone(), kind: o.kind, locked: policy::is_locked(o), then: then(o) };
                (all.len(), all.iter().take(most).map(owned).collect())
            })?;
            if count > 0 {
                out.push(Holding { landscape: l.id, name: l.name, count, objects });
            }
        }
        Ok(out)
    }

    pub fn owned_by(&self, organization: &str, user: &str, team: &str) -> Result<Vec<Holding>> {
        self.team_there(organization, user, team)?;
        self.holdings(organization, user, MOST, |o| o.teams.iter().any(|t| t == team), |_| None)
    }

    /// The same with every object, for whoever takes it in parts.
    pub fn all_owned_by(&self, organization: &str, user: &str, team: &str) -> Result<Vec<Holding>> {
        self.team_there(organization, user, team)?;
        self.holdings(organization, user, usize::MAX, |o| o.teams.iter().any(|t| t == team), |_| None)
    }

    fn team_there(&self, organization: &str, user: &str, team: &str) -> Result<()> {
        let db = self.store.db();
        role(&db, organization, user)?;
        if records(&db, organization)?.contains_key(team) { Ok(()) } else { Err(Error::NotFound) }
    }

    /// The locks that something would change, before an admin does it: deleting a team, taking somebody out of one, or out of the
    /// organization. Only those that change are in it.
    pub fn removal(&self, organization: &str, by: &str, team: Option<&str>, user: Option<&str>) -> Result<Vec<Holding>> {
        // who's in each team after it
        let mut after: BTreeMap<Id, Vec<Id>> = BTreeMap::new();
        {
            let db = self.store.db();
            admin(&db, organization, by)?;
            for t in teams_of(&db, organization, by)? {
                after.insert(t.id, t.members.into_iter().filter(|m| m.role != Role::Viewer).map(|m| m.user).collect());
            }
        }
        if team.is_some_and(|t| !after.contains_key(t)) || team.is_none() && user.is_none() {
            return Err(Error::NotFound);
        }
        let before = after.clone();
        match (team, user) {
            (Some(t), Some(u)) => after.entry(t.into()).or_default().retain(|x| x != u),
            (Some(t), None) => drop(after.remove(t)),
            (None, u) => after.values_mut().for_each(|l| l.retain(|x| Some(x.as_str()) != u)),
        }
        // admins can always change it, so only editors count
        let open = |o: &Object, teams: &BTreeMap<Id, Vec<Id>>| o.teams.iter().any(|t| teams.get(t).is_some_and(|l| !l.is_empty()));
        let is_owner = |o: &Object, teams: &BTreeMap<Id, Vec<Id>>, u: &str| o.teams.iter().any(|t| teams.get(t).is_some_and(|l| l.iter().any(|x| x == u)));
        let then = |o: &Object| -> Option<Then> {
            if !policy::is_locked(o) || !o.teams.iter().any(|t| before.get(t) != after.get(t)) {
                return None;
            }
            if let (Some(t), None) = (team, user)
                && o.teams.iter().all(|x| x == t)
            {
                return Some(Then::Open);
            }
            match (open(o, &before), open(o, &after)) {
                (_, true) if team.is_some() && user.is_none() => Some(Then::OtherTeams),
                (true, false) => Some(Then::AdminsOnly),
                (false, false) if user.is_none() => Some(Then::AdminsOnly),
                // others are left, but whoever goes can't change it any more
                (true, true) if user.is_some_and(|u| is_owner(o, &before, u) && !is_owner(o, &after, u)) => Some(Then::OtherTeams),
                _ => None,
            }
        };
        self.holdings(organization, by, MOST, |o| then(o).is_some(), then)
    }

    /// Who owns what's called something, for anybody who may look at it.
    pub fn owners(&self, organization: &str, user: &str, search: &str) -> Result<Vec<Value>> {
        let wanted = plain_name(search);
        let mut out = vec![];
        for l in self.landscapes(organization, user)?.into_iter().filter(|_| !wanted.is_empty()) {
            self.hub.look(&l.id, |x| {
                let m = &x.project().model;
                for o in m.objects.values().filter(|o| o.kind != ObjectKind::Root && plain_name(&o.name).contains(&wanted)) {
                    let teams: Vec<Value> = o.teams.iter().filter_map(|t| m.teams.get(t)).map(|t| json!({ "id": t.id, "name": t.name })).collect();
                    out.push(json!({ "landscape": l.id, "in": l.name, "id": o.id, "name": o.name, "kind": o.kind, "locked": policy::is_locked(o), "teams": teams }));
                }
            })?;
        }
        out.truncate(100);
        Ok(out)
    }

    /// Whether whoever asks may look at a landscape, and the teams of the organization, for choosing owners in it.
    pub fn teams_for(&self, landscape: &str, user: &str) -> Result<Vec<TeamInfo>> {
        let db = self.store.db();
        let c = caller(&db, landscape, user)?;
        teams_of(&db, &c.organization, user)
    }
}

fn teams_of(db: &Connection, organization: &str, user: &str) -> Result<Vec<TeamInfo>> {
    let all = role(db, organization, user)? == Role::Admin;
    let mut out: Vec<TeamInfo> = records(db, organization)?.into_values().map(|t| TeamInfo { id: t.id, name: t.name, color: t.color, description: t.description, members: vec![], grants: None }).collect();
    out.sort_by_cached_key(|t| (plain_name(&t.name), t.id.clone()));
    let q = "SELECT u.id, u.name, m.role, u.email FROM team_members x JOIN users u ON u.id = x.user JOIN members m ON m.user = u.id AND m.organization = ?
        WHERE x.team = ? ORDER BY u.name COLLATE NOCASE, u.id";
    let mut q = db.prepare_cached(q)?;
    for t in &mut out {
        let rows = q.query_map(params![organization, t.id], |r| Ok(TeamMember { user: r.get(0)?, name: r.get(1)?, role: read(r.get(2)?)?, email: if all { r.get(3)? } else { None } }))?;
        t.members = rows.collect::<rusqlite::Result<_>>()?;
    }
    if all {
        let mut given = team_access::of_teams(db, organization)?;
        out.iter_mut().for_each(|t| t.grants = Some(given.remove(&t.id).unwrap_or_default()));
    }
    Ok(out)
}

#[derive(Clone, Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct NewTeam {
    pub name: Option<String>,
    /// As in `#1971c2`, or empty.
    pub color: Option<String>,
    pub description: Option<String>,
    /// What everybody in it may do, by landscape. Null takes that away. Landscapes that aren't in here stay as they are.
    #[serde(default)]
    #[schemars(with = "BTreeMap<Id, Option<Access>>")]
    pub grants: BTreeMap<Id, Option<Access>>,
}

impl NewTeam {
    fn looks(&self, color: &str, description: &str) -> Result<(String, String)> {
        let color = self.color.as_deref().unwrap_or(color).trim().to_lowercase();
        if !is_color(&color) {
            return Err(Error::Bad("The color has to be like #1971c2.".into()));
        }
        let d = self.description.as_deref().unwrap_or(description).trim();
        if d.chars().count() > 2000 {
            return Err(Error::Bad("The description is too long.".into()));
        }
        Ok((color, d.into()))
    }
}

pub fn routes() -> Router<App> {
    Router::new()
        .route("/organizations/{o}/teams", get(all).post(add))
        .route("/organizations/{o}/teams/{t}", patch(change).delete(remove))
        .route("/organizations/{o}/teams/{t}/owns", get(owns))
        .route("/organizations/{o}/teams/{t}/members/{u}", put(member_in).delete(member_out))
        .route("/organizations/{o}/removal", get(removal))
        .route("/organizations/{o}/owners", get(owners))
        .route("/landscapes/{l}/teams", get(of_landscape))
}

type Asking = Query<HashMap<String, String>>;

async fn all(State(s): State<App>, Who(me): Who, Path(o): Path<String>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || Ok(Json(json!(s.teams(&o, &me.user)?)))).await
}

async fn add(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Json(n): Json<NewTeam>) -> Result<(StatusCode, Json<Value>)> {
    let o = checked(&o)?;
    apart(move || Ok((StatusCode::CREATED, Json(json!(s.add_team(&o, &me.user, &n)?))))).await
}

async fn change(State(s): State<App>, Who(me): Who, Path((o, t)): Path<(String, String)>, Json(n): Json<NewTeam>) -> Result<StatusCode> {
    let (o, t) = (checked(&o)?, checked(&t)?);
    apart(move || s.change_team(&o, &me.user, &t, &n)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove(State(s): State<App>, Who(me): Who, Path((o, t)): Path<(String, String)>, Query(q): Asking) -> Result<StatusCode> {
    let (o, t) = (checked(&o)?, checked(&t)?);
    apart(move || s.delete_team(&o, &me.user, &t, q.get("heir").map(|h| h.as_str()).filter(|h| !h.is_empty()))).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn owns(State(s): State<App>, Who(me): Who, Path((o, t)): Path<(String, String)>) -> Result<Json<Value>> {
    let (o, t) = (checked(&o)?, checked(&t)?);
    apart(move || Ok(Json(json!(s.owned_by(&o, &me.user, &t)?)))).await
}

async fn member_in(State(s): State<App>, Who(me): Who, Path((o, t, u)): Path<(String, String, String)>) -> Result<StatusCode> {
    let (o, t, u) = (checked(&o)?, checked(&t)?, checked(&u)?);
    apart(move || s.set_team_member(&o, &me.user, &t, &u, true)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn member_out(State(s): State<App>, Who(me): Who, Path((o, t, u)): Path<(String, String, String)>) -> Result<StatusCode> {
    let (o, t, u) = (checked(&o)?, checked(&t)?, checked(&u)?);
    apart(move || s.set_team_member(&o, &me.user, &t, &u, false)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// What becomes of locks if `team` is deleted, `user` leaves it, or `user` leaves the organization.
async fn removal(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Query(q): Asking) -> Result<Json<Value>> {
    let o = checked(&o)?;
    let of = |k: &str| q.get(k).map(|v| checked(v)).transpose();
    let (team, user) = (of("team")?, of("user")?);
    apart(move || Ok(Json(json!(s.removal(&o, &me.user, team.as_deref(), user.as_deref())?)))).await
}

async fn owners(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Query(q): Asking) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || Ok(Json(json!(s.owners(&o, &me.user, q.get("q").map_or("", |q| q.as_str()))?)))).await
}

async fn of_landscape(State(s): State<App>, Who(me): Who, Path(l): Path<String>) -> Result<Json<Value>> {
    let l = checked(&l)?;
    apart(move || Ok(Json(json!(s.teams_for(&l, &me.user)?)))).await
}
