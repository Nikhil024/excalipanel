//! Links that show a board to people who aren't members (D10). They only look, and at nothing but this board. Who can make them, passwords, ends, and
//! that guests may have to say who they are first is as for links to landscapes, see `crate::links`. They're kept apart from those, so that one never
//! opens what the other is for.

use super::pictures::large;
use super::rights::{Board, known, seen};
use super::scene_of;
use crate::error::{Error, checked};
use crate::links::{Gate, LONGEST, SESSION, Shut, ends_later, given, hashed, turned_on};
use crate::orgs::{named, settings_of};
use crate::policy::Right;
use crate::request::{self, Guest};
use crate::sql::{Connection, OptionalExtension, Row, params};
use crate::{Service, new_id, print_of, secret};
use argon2::password_hash::PasswordHash;
use argon2::{Argon2, PasswordVerifier};
use excalidraw_rs::architecture::Id;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;

const MOST: i64 = 50;

pub struct Link {
    pub id: Id,
    pub board: Id,
    name: String,
    password: Option<String>,
    ends: Option<i64>,
    created: i64,
    made_by: Option<String>,
}

const FIELDS: &str = "k.id, k.board, k.name, k.password, k.ends, k.created, (SELECT u.name FROM names u WHERE u.id = k.made_by) FROM board_links k";

fn link(r: &Row) -> rusqlite::Result<Link> {
    Ok(Link { id: r.get(0)?, board: r.get(1)?, name: r.get(2)?, password: r.get(3)?, ends: r.get(4)?, created: r.get(5)?, made_by: r.get(6)? })
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NewLink {
    name: String,
    password: Option<String>,
    ends: Option<i64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ChangedLink {
    name: Option<String>,
    #[serde(deserialize_with = "given")]
    password: Option<Option<String>>,
    #[serde(deserialize_with = "given")]
    ends: Option<Option<i64>>,
}

/// One for those who look after them. The address isn't in here, as nobody has it any more.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkInfo {
    pub id: Id,
    pub name: String,
    pub password: bool,
    pub ends: Option<i64>,
    pub created: i64,
    pub made_by: Option<String>,
    /// `works`, `off` if the organization has links turned off, or `ended`.
    pub state: &'static str,
}

impl Service {
    fn link_info(&self, l: Link, on: bool) -> LinkInfo {
        let state = if !on { "off" } else if l.ends.is_some_and(|e| e <= self.now()) { "ended" } else { "works" };
        LinkInfo { id: l.id, name: l.name, password: l.password.is_some(), ends: l.ends, created: l.created, made_by: l.made_by, state }
    }

    pub fn board_links(&self, board: &str, user: &str) -> Result<(bool, Vec<LinkInfo>), Error> {
        let db = self.store.db();
        let on = seen(&db, board, user, Right::Share)?.who.settings.links;
        let all: Vec<Link> = db.prepare_cached(&format!("SELECT {FIELDS} WHERE k.board = ? ORDER BY k.created DESC, k.id"))?.query_map([board], link)?.collect::<rusqlite::Result<_>>()?;
        Ok((on, all.into_iter().map(|l| self.link_info(l, on)).collect()))
    }

    /// Makes a link, and gives it with its address. That's the only time anybody sees it.
    pub fn add_board_link(&self, board: &str, user: &str, n: &NewLink) -> Result<Value, Error> {
        let who = seen(&self.store.db(), board, user, Right::Share)?.who;
        turned_on(&who)?;
        ends_later(n.ends, self.now())?;
        let password = n.password.as_deref().filter(|p| !p.is_empty()).map(hashed).transpose()?;
        let (id, token) = (new_id(), secret());
        let (l, at) = self.store.all(|t| {
            let s = seen(t, board, user, Right::Share)?;
            let many: i64 = t.query_row("SELECT count(*) FROM board_links WHERE board = ?", [board], |r| r.get(0))?;
            if many >= MOST {
                return Err(Error::Conflict(format!("There are {MOST} links already. Revoke some that nobody needs any more.")));
            }
            let name = if n.name.trim().is_empty() { s.board.name.clone() } else { named(&n.name)? };
            t.execute("INSERT INTO board_links (id, board, print, name, password, ends, made_by, created) VALUES (?, ?, ?, ?, ?, ?, ?, ?)", params![id, board, print_of(&token), name, password, n.ends, user, self.now()])?;
            Ok((t.query_row(&format!("SELECT {FIELDS} WHERE k.id = ?"), [&id], link)?, self.address_of(t, &s.board.organization)?))
        })?;
        request::note(|n| n.target = Some(("link", l.id.clone(), l.name.clone())));
        Ok(json!({ "link": self.link_info(l, true), "address": format!("{at}/board/{token}") }))
    }

    pub fn change_board_link(&self, board: &str, id: &str, user: &str, c: &ChangedLink) -> Result<LinkInfo, Error> {
        if let Some(e) = c.ends {
            ends_later(e, self.now())?;
        }
        let password = c.password.as_ref().map(|p| p.as_deref().filter(|p| !p.is_empty()).map(hashed).transpose()).transpose()?;
        let out = self.store.all(|t| {
            let on = seen(t, board, user, Right::Share)?.who.settings.links;
            let set = |field: &str, v: &dyn crate::sql::ToSql| t.execute(&format!("UPDATE board_links SET {field} = ? WHERE board = ? AND id = ?"), params![v, board, id]);
            if let Some(n) = &c.name {
                set("name", &named(n)?)?;
            }
            if let Some(e) = &c.ends {
                set("ends", e)?;
            }
            if let Some(p) = &password {
                set("password", p)?;
                // whoever knew the old one has to know the new one too
                t.execute("DELETE FROM board_link_sessions WHERE link = ?", [id])?;
            }
            let l = t.query_row(&format!("SELECT {FIELDS} WHERE k.board = ? AND k.id = ?"), params![board, id], link).optional()?.ok_or(Error::NotFound)?;
            Ok(self.link_info(l, on))
        })?;
        self.boards.tell(board, crate::links::CHANGED, json!({}));
        Ok(out)
    }

    /// Takes a link away for good. Whoever has it open sees nothing any more.
    pub fn revoke_board_link(&self, board: &str, id: &str, user: &str) -> Result<(), Error> {
        let n = self.store.all(|t| {
            seen(t, board, user, Right::Share)?;
            Ok(t.execute("DELETE FROM board_links WHERE board = ? AND id = ?", params![board, id])?)
        })?;
        self.boards.tell(board, crate::links::CHANGED, json!({}));
        if n > 0 { Ok(()) } else { Err(Error::NotFound) }
    }
}

// ------------------------------------------------------------- using one

/// Whether a link is to a board, and not to a landscape.
pub(crate) fn is_one(s: &Service, token: &str) -> Result<bool, Error> {
    Ok(s.store.db().query_row("SELECT 1 FROM board_links WHERE print = ?", [print_of(token)], |_| Ok(())).optional()?.is_some())
}

/// A link that's there, in an organization that has links turned on. This alone doesn't let anybody see anything.
pub(crate) fn opened(s: &Service, db: &Connection, token: &str) -> Result<(Link, Board), Shut> {
    let l = db.query_row(&format!("SELECT {FIELDS} WHERE k.print = ?"), [print_of(token)], link).optional()?.ok_or(Shut::Unknown)?;
    let b = known(db, &l.board)?;
    if b.deleted.is_some() || !settings_of(db, &b.organization)?.links {
        return Err(Shut::Unknown);
    }
    crate::doors::fits(db, &b.organization)?;
    if l.ends.is_some_and(|e| e <= s.now()) {
        return Err(Shut::Ended);
    }
    request::note(|n| (n.organization, n.landscape, n.target) = (Some(b.organization.clone()), b.landscape.clone(), Some(("link", l.id.clone(), l.name.clone()))));
    Ok((l, b))
}

/// What whoever has a link may see now. All that can be asked for with one begins here, each time. `session` is what somebody got for the password,
/// or for saying who they are.
pub(super) fn reach(s: &Service, token: &str, session: Option<&str>) -> Result<(Link, Board), Shut> {
    let db = s.store.db();
    let (l, b) = opened(s, &db, token)?;
    let mut guest = Guest::default();
    let sso = settings_of(&db, &b.organization)?.links_sso;
    if sso || l.password.is_some() {
        let q = "SELECT who, password FROM board_link_sessions WHERE print = ? AND link = ? AND ends > ?";
        let has: Option<(Option<String>, bool)> = match session {
            Some(x) => db.query_row(q, params![print_of(x), l.id, s.now()], |r| Ok((r.get(0)?, r.get(1)?))).optional()?,
            None => None,
        };
        if sso {
            let who = has.as_ref().and_then(|h| h.0.clone()).ok_or(Shut::Sso)?;
            if !crate::sso::is_active(&db, &b.organization)? || !crate::sso::is_guest(&db, &b.organization, &who)? {
                return Err(Shut::Sso);
            }
            guest.email = Some(who);
        }
        if l.password.is_some() && !has.is_some_and(|h| h.1) {
            return Err(Shut::Password);
        }
    }
    if let Some(r) = request::now() {
        let _ = r.guest.set(guest);
    }
    Ok((l, b))
}

/// Gives a session for the right password. Who somebody said they are before, as `had`, still counts.
pub(super) fn enter(s: &Service, gate: &Gate, token: &str, password: &str, from: &str, had: Option<&str>) -> Result<String, Shut> {
    let (l, _) = opened(s, &s.store.db(), token)?;
    let now = s.now();
    if let Some(r) = request::now() {
        let _ = r.guest.set(Guest::default());
    }
    let Some(hash) = &l.password else { return Err(Shut::Unknown) };
    gate.count_try(&l.id, from, now)?;
    let right = PasswordHash::new(hash).map_err(|e| Error::Broken(format!("the password of a link: {e}")))?;
    if password.len() > LONGEST || Argon2::default().verify_password(password.as_bytes(), &right).is_err() {
        return Err(Shut::Wrong);
    }
    gate.was_right(&l.id, from);
    let session = secret();
    let added = s.store.all(|t| {
        // it can have been changed while this was worked out
        let q = "INSERT INTO board_link_sessions (print, link, ends, who) SELECT ?1, k.id, min(?2, COALESCE(h.ends, ?2)), h.who FROM board_links k
            LEFT JOIN board_link_sessions h ON h.print = ?5 AND h.link = k.id AND h.ends > ?6 WHERE k.id = ?3 AND k.password = ?4";
        Ok(t.execute(q, params![print_of(&session), now + SESSION, l.id, hash, had.map(print_of), now])?)
    })?;
    if added == 1 { Ok(session) } else { Err(Shut::Wrong) }
}

/// Gives a session to somebody who said who they are, for this one link. They aren't in the organization by that.
pub(crate) fn enter_as(s: &Service, token: &str, email: &str, until: Option<i64>) -> Result<String, Error> {
    let gone = || Error::Conflict("This link doesn't work, or not any more. Ask whoever gave it to you for a new one.".into());
    let (l, b) = opened(s, &s.store.db(), token).map_err(|e| if let Shut::Else(e) = e { e } else { gone() })?;
    let (now, session) = (s.now(), secret());
    s.store.all(|t| {
        if !crate::sso::is_guest(t, &b.organization, email)? {
            return Err(Error::NotAllowed(format!("{email} isn't an address that this is shared with. Ask whoever gave you the link.")));
        }
        let ends = until.unwrap_or(i64::MAX).min(now + SESSION);
        t.execute("INSERT INTO board_link_sessions (print, link, ends, who, password) VALUES (?, ?, ?, ?, 0)", params![print_of(&session), l.id, ends, email])?;
        Ok(())
    })?;
    Ok(session)
}

/// The picture of a board for somebody with a link, packed.
pub(super) fn picture(s: &Service, token: &str, session: Option<&str>, dark: bool) -> Result<Arc<Vec<u8>>, Shut> {
    let (_, b) = reach(s, token, session)?;
    checked(&b.id)?;
    Ok(s.board_gate.picture((format!("{} {}", b.id, b.seq), "large".into(), dark), || {
        let scene = scene_of(&s.store.db(), &b.id)?;
        crate::viewer::packed(large(&scene, dark)?.as_bytes())
    })?)
}
