//! Whom a board is for. Whoever made it decides that, and admins: people and teams of the organization, and whether it's for those alone.

use super::rights::{Rights, known, seen};
use super::{Board, Seen};
use crate::Service;
use crate::error::{Error, Result};
use crate::orgs::{member_role, read, word};
use crate::policy::{Access, Right, Role};
use crate::request;
use crate::sql::{Connection, OptionalExtension, params};
use crate::team_access::{Allowed, Reason, TeamAllowed, allowed, in_team};
use excalidraw_rs::architecture::Id;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// What to change of it. What's left out stays, and nothing takes away what somebody was given.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NewAccess {
    pub closed: Option<bool>,
    pub people: BTreeMap<Id, Option<Access>>,
    pub teams: BTreeMap<Id, Option<Access>>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct AccessInfo {
    pub closed: bool,
    pub teams: Vec<TeamAllowed>,
    /// Those who may at least look at it, and those who were told that they may not. The rest is only for admins, who know it from elsewhere.
    pub people: Vec<Allowed>,
}

fn of(db: &Connection, b: &Board) -> Result<AccessInfo> {
    let q = "SELECT x.id, x.name, g.access, (SELECT count(*) FROM team_members m WHERE m.team = x.id) FROM board_team_grants g JOIN teams x ON x.id = g.team WHERE g.board = ? ORDER BY x.name COLLATE NOCASE, x.id";
    let teams: Vec<TeamAllowed> = db.prepare_cached(q)?.query_map([&b.id], |r| Ok(TeamAllowed { team: r.get(0)?, name: r.get(1)?, access: read(r.get(2)?)?, people: r.get::<_, i64>(3)? as usize }))?.collect::<rusqlite::Result<_>>()?;
    let mut by: BTreeMap<Id, Vec<Reason>> = BTreeMap::new();
    for t in &teams {
        for u in in_team(db, &t.team)? {
            by.entry(u).or_default().push(Reason::Team { team: t.team.clone(), name: t.name.clone(), access: t.access });
        }
    }
    let all: Vec<Id> = db.prepare_cached("SELECT m.user FROM members m JOIN users u ON u.id = m.user WHERE m.organization = ? ORDER BY u.name COLLATE NOCASE, u.id")?.query_map([&b.organization], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    let mut people = vec![];
    for u in all {
        // what somebody has isn't less because they'd have to sign in once more
        let Ok(r) = Rights::new(db, &b.organization, &u, Some(&b.id)) else { continue };
        let Ok(Some((name, role, own))) = r.why(b) else { continue };
        let teams = by.remove(&u).unwrap_or_default();
        let a = allowed(u, name, role, own, teams);
        if a.access > Access::None || a.why.iter().any(|r| matches!(r, Reason::Own { .. })) {
            people.push(a);
        }
    }
    Ok(AccessInfo { closed: b.closed, teams, people })
}

impl Service {
    pub fn board_access(&self, board: &str, user: &str) -> Result<AccessInfo> {
        let db = self.store.db();
        of(&db, &seen(&db, board, user, Right::Manage)?.board)
    }

    pub fn change_board_access(&self, board: &str, user: &str, n: &NewAccess) -> Result<AccessInfo> {
        let (organization, out) = self.store.all(|t| {
            let Seen { board: b, .. } = seen(t, board, user, Right::Manage)?;
            let maker = crate::keys::hears(t, &b.made_by)?.unwrap_or_default();
            if let Some(c) = n.closed {
                t.execute("UPDATE boards SET closed = ? WHERE id = ?", params![c, board])?;
                // whoever decides it mustn't lock themselves out of it
                if c && maker == user && member_role(t, &b.organization, user).is_ok_and(|r| r != Role::Admin) {
                    t.execute("INSERT INTO board_grants (board, user, access) VALUES (?, ?, 'edit') ON CONFLICT (board, user) DO UPDATE SET access = 'edit'", params![board, user])?;
                }
                if !c && b.closed && b.landscape.is_some() {
                    // it goes by the landscape again, for whoever made it as well
                    t.execute("DELETE FROM board_grants WHERE board = ? AND user = ? AND access = 'edit'", params![board, maker])?;
                }
            }
            for (u, a) in &n.people {
                // also somebody who'd have to sign in once more to get in
                is_member(t, &b.organization, u)?.ok_or(Error::NotFound)?;
                if *u == maker && *a != Some(Access::Edit) {
                    return Err(Error::Conflict("Whoever made a board can always change it.".into()));
                }
                match a {
                    Some(a) => t.execute("INSERT INTO board_grants (board, user, access) VALUES (?, ?, ?) ON CONFLICT (board, user) DO UPDATE SET access = excluded.access", params![board, u, word(a)])?,
                    None => t.execute("DELETE FROM board_grants WHERE board = ? AND user = ?", params![board, u])?,
                };
            }
            for (x, a) in &n.teams {
                t.query_row("SELECT 1 FROM teams WHERE id = ? AND organization = ?", params![x, b.organization], |_| Ok(())).optional()?.ok_or(Error::NotFound)?;
                match a.filter(|a| *a > Access::None) {
                    Some(a) => t.execute("INSERT INTO board_team_grants (board, team, access) VALUES (?, ?, ?) ON CONFLICT (board, team) DO UPDATE SET access = excluded.access", params![board, x, word(a)])?,
                    None => t.execute("DELETE FROM board_team_grants WHERE board = ? AND team = ?", params![board, x])?,
                };
            }
            let told = |m: &BTreeMap<Id, Option<Access>>| Value::Object(m.iter().map(|(k, a)| (k.clone(), json!(a.map(word)))).collect::<Map<_, _>>());
            request::detail("grants", told(&n.people));
            if !n.teams.is_empty() {
                request::detail("teams", told(&n.teams));
            }
            if let Some(c) = n.closed {
                request::detail("closed", c);
            }
            let b = known(t, board)?;
            Ok((b.organization.clone(), of(t, &b)?))
        })?;
        self.hub.rights_changed(&organization, None);
        Ok(out)
    }
}

fn is_member(t: &Connection, organization: &str, user: &str) -> Result<Option<Role>> {
    Ok(t.query_row("SELECT role FROM members WHERE organization = ? AND user = ?", params![organization, user], |r| read(r.get(0)?)).optional()?)
}
