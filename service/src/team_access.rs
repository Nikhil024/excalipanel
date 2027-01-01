//! What teams were given (D13): everybody in one has it, for as long as they're in it. It's added to what they have by themselves, see
//! `policy::most`. Who may do what with a landscape in the end, and by what, is told here as well.

use crate::api::{App, apart};
use crate::asked::Who;
use crate::error::{Error, Result, checked};
use crate::orgs::{admin, caller, read, with_less, word};
use crate::policy::{self, Access, Right, Role};
use crate::sql::{Connection, OptionalExtension, params};
use crate::{Service, request};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, put};
use axum::{Json, Router};
use excalidraw_rs::architecture::Id;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub const TABLES: &str = "
CREATE TABLE team_grants (
  landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, team TEXT NOT NULL REFERENCES teams ON DELETE CASCADE,
  access TEXT NOT NULL, PRIMARY KEY (landscape, team)
) STRICT;
CREATE INDEX team_grants_of ON team_grants (team);
";

/// By landscape.
pub type Grants = BTreeMap<Id, Access>;

/// What somebody has for a landscape by the teams that they're in.
pub(crate) fn by_teams(db: &Connection, landscape: &str, user: &str) -> Result<Access> {
    let mut q = db.prepare_cached("SELECT g.access FROM team_grants g JOIN team_members m ON m.team = g.team WHERE g.landscape = ? AND m.user = ?")?;
    let all = q.query_map([landscape, user], |r| read::<Access>(r.get(0)?))?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(all.into_iter().max().unwrap_or(Access::None))
}

/// The same for all landscapes of an organization, where that's more than nothing.
pub(crate) fn all_by_teams(db: &Connection, organization: &str, user: &str) -> Result<Grants> {
    let q = "SELECT g.landscape, g.access FROM team_grants g JOIN team_members m ON m.team = g.team JOIN landscapes l ON l.id = g.landscape
        WHERE l.organization = ? AND l.deleted IS NULL AND m.user = ?";
    let mut out = Grants::new();
    for r in db.prepare_cached(q)?.query_map([organization, user], |r| Ok((r.get::<_, String>(0)?, read::<Access>(r.get(1)?)?)))? {
        let (l, a) = r?;
        let has = out.entry(l).or_insert(Access::None);
        *has = a.max(*has);
    }
    Ok(out)
}

/// What each team of an organization was given.
pub(crate) fn of_teams(db: &Connection, organization: &str) -> Result<BTreeMap<Id, Grants>> {
    let q = "SELECT g.team, g.landscape, g.access FROM team_grants g JOIN landscapes l ON l.id = g.landscape WHERE l.organization = ? AND l.deleted IS NULL";
    let mut out: BTreeMap<Id, Grants> = BTreeMap::new();
    for r in db.prepare_cached(q)?.query_map([organization], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, read::<Access>(r.get(2)?)?)))? {
        let (t, l, a) = r?;
        out.entry(t).or_default().insert(l, a);
    }
    Ok(out)
}

/// Gives a team something for some landscapes, or takes that away. Whoever has less by it is treated as if it had been taken from them.
pub(crate) fn give(t: &Connection, organization: &str, team: &str, grants: &BTreeMap<Id, Option<Access>>, now: i64) -> Result<()> {
    if grants.is_empty() {
        return Ok(());
    }
    with_less(t, organization, &in_team(t, team)?, now, || {
        for (l, a) in grants {
            t.query_row("SELECT 1 FROM landscapes WHERE id = ? AND organization = ? AND deleted IS NULL", params![l, organization], |_| Ok(())).optional()?.ok_or(Error::NotFound)?;
            match a.filter(|a| *a > Access::None) {
                Some(a) => t.execute("INSERT INTO team_grants (landscape, team, access) VALUES (?, ?, ?) ON CONFLICT (landscape, team) DO UPDATE SET access = excluded.access", params![l, team, word(a)])?,
                None => t.execute("DELETE FROM team_grants WHERE landscape = ? AND team = ?", params![l, team])?,
            };
        }
        Ok(())
    })?;
    request::detail("grants", grants.iter().map(|(l, a)| (l.clone(), json!(a.map(word)))).collect::<serde_json::Map<_, _>>());
    Ok(())
}

pub(crate) fn in_team(t: &Connection, team: &str) -> Result<Vec<Id>> {
    Ok(t.prepare_cached("SELECT user FROM team_members WHERE team = ?")?.query_map([team], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
}

/// Why somebody has what they have.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "by")]
pub enum Reason {
    /// Admins may do everything.
    Admin,
    /// It was given to them for this one.
    Own { access: Access },
    /// It's what they have for all that say nothing else.
    Everywhere { access: Access },
    /// It's what they have for the landscape that this is in.
    Landscape { access: Access },
    Team { team: Id, name: String, access: Access },
}

impl Reason {
    pub(crate) fn access(&self) -> Access {
        match self {
            Reason::Admin => Access::Edit,
            Reason::Own { access } | Reason::Everywhere { access } | Reason::Landscape { access } | Reason::Team { access, .. } => *access,
        }
    }
}

/// Somebody, with what they may do and by what.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Allowed {
    pub user: Id,
    pub name: String,
    pub role: Role,
    pub access: Access,
    pub why: Vec<Reason>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TeamAllowed {
    pub team: Id,
    pub name: String,
    pub access: Access,
    /// How many are in it.
    pub people: usize,
}

/// Puts together what somebody may from what they have by themselves and by teams.
pub(crate) fn allowed(user: Id, name: String, role: Role, own: Reason, teams: Vec<Reason>) -> Allowed {
    if role == Role::Admin {
        return Allowed { user, name, role, access: Access::Edit, why: vec![Reason::Admin] };
    }
    let access = policy::access(role, policy::most(own.access(), teams.iter().map(Reason::access)));
    Allowed { user, name, role, access, why: std::iter::once(own).chain(teams).filter(|r| r.access() > Access::None || matches!(r, Reason::Own { .. })).collect() }
}

impl Service {
    /// Who may do what with a landscape, and by what, for whoever decides about it.
    pub fn allowed(&self, landscape: &str, user: &str) -> Result<(Vec<TeamAllowed>, Vec<Allowed>)> {
        let db = self.store.db();
        let c = caller(&db, landscape, user)?;
        c.check(Right::Manage)?;
        admin(&db, &c.organization, user)?;
        allowed_for(&db, &c.organization, landscape)
    }

    /// Gives a team something for a landscape, or takes that away with nothing.
    pub fn give_team(&self, landscape: &str, user: &str, team: &str, access: Option<Access>) -> Result<()> {
        let organization = self.store.all(|t| {
            let c = caller(t, landscape, user)?;
            c.check(Right::Manage)?;
            admin(t, &c.organization, user)?;
            t.query_row("SELECT 1 FROM teams WHERE id = ? AND organization = ?", params![team, c.organization], |_| Ok(())).optional()?.ok_or(Error::NotFound)?;
            give(t, &c.organization, team, &BTreeMap::from([(landscape.into(), access)]), self.now())?;
            Ok(c.organization)
        })?;
        self.hub.rights_changed(&organization, None);
        Ok(())
    }
}

fn allowed_for(db: &Connection, organization: &str, landscape: &str) -> Result<(Vec<TeamAllowed>, Vec<Allowed>)> {
    let q = "SELECT x.id, x.name, g.access, (SELECT count(*) FROM team_members m WHERE m.team = x.id) FROM team_grants g JOIN teams x ON x.id = g.team WHERE g.landscape = ? ORDER BY x.name COLLATE NOCASE, x.id";
    let teams: Vec<TeamAllowed> = db.prepare_cached(q)?.query_map([landscape], |r| Ok(TeamAllowed { team: r.get(0)?, name: r.get(1)?, access: read(r.get(2)?)?, people: r.get::<_, i64>(3)? as usize }))?.collect::<rusqlite::Result<_>>()?;
    let mut by: BTreeMap<Id, Vec<Reason>> = BTreeMap::new();
    for t in &teams {
        for u in in_team(db, &t.team)? {
            by.entry(u).or_default().push(Reason::Team { team: t.team.clone(), name: t.name.clone(), access: t.access });
        }
    }
    let q = "SELECT u.id, u.name, m.role, m.everywhere, g.access FROM members m JOIN users u ON u.id = m.user LEFT JOIN grants g ON g.landscape = ?2 AND g.user = m.user
        WHERE m.organization = ?1 ORDER BY u.name COLLATE NOCASE, u.id";
    let mut q = db.prepare_cached(q)?;
    let all = q.query_map([organization, landscape], |r| {
        let own: Option<String> = r.get(4)?;
        let own = match own {
            Some(a) => Reason::Own { access: read(a)? },
            None => Reason::Everywhere { access: read(r.get(3)?)? },
        };
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, read::<Role>(r.get(2)?)?, own))
    })?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok((teams, all.into_iter().map(|(u, name, role, own)| { let t = by.remove(&u).unwrap_or_default(); allowed(u, name, role, own, t) }).collect()))
}

pub fn routes() -> Router<App> {
    Router::new().route("/landscapes/{l}/access", get(look)).route("/landscapes/{l}/access/teams/{t}", put(change))
}

async fn look(State(s): State<App>, Who(me): Who, Path(l): Path<String>) -> Result<Json<Value>> {
    let l = checked(&l)?;
    apart(move || {
        let (teams, people) = s.allowed(&l, &me.user)?;
        Ok(Json(json!({ "teams": teams, "people": people })))
    }).await
}

#[derive(Deserialize)]
struct NewAccess {
    /// Nothing takes it away.
    access: Option<Access>,
}

async fn change(State(s): State<App>, Who(me): Who, Path((l, t)): Path<(String, String)>, Json(n): Json<NewAccess>) -> Result<StatusCode> {
    let (l, t) = (checked(&l)?, checked(&t)?);
    apart(move || s.give_team(&l, &me.user, &t, n.access)).await?;
    Ok(StatusCode::NO_CONTENT)
}
