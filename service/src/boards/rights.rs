//! Who may do what with a board. It's decided by the same rules as for landscapes, in `policy`: the most of what somebody has by themselves and
//! by teams counts. By themselves they have what they were given for the board, or else what they have for the landscape that it's in, or for all
//! landscapes if it's in none. A board can also be closed: then it's only for those who were named, and for admins.

use crate::error::{Error, Result};
use crate::orgs::{self, Caller, in_there, read};
use crate::policy::{Access, Right, Role, most};
use crate::request;
use crate::sql::{Connection, OptionalExtension, Row};
use crate::team_access::Reason;
use excalidraw_rs::architecture::Id;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

/// A board without what's drawn on it.
#[derive(Clone, Debug, PartialEq)]
pub struct Board {
    pub id: Id,
    pub organization: Id,
    /// The one that it's in, if it isn't beside them.
    pub landscape: Option<Id>,
    pub folder: String,
    pub name: String,
    pub closed: bool,
    pub made_by: Id,
    pub created: i64,
    pub changed: i64,
    pub changed_by: Option<Id>,
    pub deleted: Option<i64>,
    pub seq: u64,
}

pub(super) const FIELDS: &str = "b.id, b.organization, b.landscape, b.folder, b.name, b.closed, b.made_by, b.created, b.changed, b.changed_by, b.deleted, b.seq";

pub(super) fn row(r: &Row) -> rusqlite::Result<Board> {
    Ok(Board {
        id: r.get(0)?, organization: r.get(1)?, landscape: r.get(2)?, folder: r.get(3)?, name: r.get(4)?, closed: r.get(5)?, made_by: r.get(6)?, created: r.get(7)?, changed: r.get(8)?,
        changed_by: r.get(9)?, deleted: r.get(10)?, seq: r.get::<_, i64>(11)? as u64,
    })
}

/// A board and somebody who may at least look at it.
#[derive(Clone, Debug, PartialEq)]
pub struct Seen {
    pub board: Board,
    pub who: Caller,
    /// Whether they made it, or an assistant of theirs did.
    pub made: bool,
}

impl Seen {
    /// Who decides whom it's for, and whether it's there at all: whoever made it, as long as they may change it, and admins.
    pub fn manages(&self) -> bool {
        self.who.role == Role::Admin || self.made && self.who.access == Access::Edit
    }

    pub fn check(&self, r: Right) -> Result<()> {
        if r == Right::Manage {
            return if self.manages() && !self.who.over { Ok(()) } else { Err(Error::NotAllowed("Only whoever made this board and admins can do that.".into())) };
        }
        self.who.check(r).map_err(|e| match (e, r) {
            (Error::NotAllowed(_), Right::Change) if !self.who.over => Error::NotAllowed("You can look at this board, but not change it.".into()),
            (e, _) => e,
        })
    }
}

/// What somebody was given, for one board or for all of an organization. Each question about rights to a board ends up at [`Rights::of`].
pub(super) struct Rights<'a> {
    db: &'a Connection,
    user: &'a str,
    /// Nothing for a key, and for whoever isn't in the organization.
    person: Option<(String, Role, Access)>,
    own: BTreeMap<Id, Access>,
    teams: BTreeMap<Id, Access>,
    /// What acts for them.
    assistants: BTreeSet<Id>,
    /// What they have for landscapes, which is the same for all boards in one.
    landscapes: RefCell<BTreeMap<Id, Access>>,
}

impl<'a> Rights<'a> {
    pub fn new(db: &'a Connection, organization: &str, user: &'a str, only: Option<&str>) -> Result<Rights<'a>> {
        let q = "SELECT u.name, m.role, m.everywhere FROM members m JOIN users u ON u.id = m.user WHERE m.organization = ? AND m.user = ?";
        let person = db.prepare_cached(q)?.query_row([organization, user], |r| Ok((r.get(0)?, read(r.get(1)?)?, read(r.get(2)?)?))).optional()?;
        let all = |q: &str| -> Result<BTreeMap<Id, Access>> {
            let mut out = BTreeMap::new();
            let mut q = db.prepare_cached(q)?;
            for r in q.query_map(crate::sql::params![user, organization, only], |r| Ok((r.get::<_, String>(0)?, read::<Access>(r.get(1)?)?)))? {
                let (b, a) = r?;
                out.entry(b).and_modify(|has: &mut Access| *has = most(*has, [a])).or_insert(a);
            }
            Ok(out)
        };
        let (own, teams) = if person.is_some() {
            (
                all("SELECT g.board, g.access FROM board_grants g JOIN boards b ON b.id = g.board WHERE g.user = ?1 AND b.organization = ?2 AND (?3 IS NULL OR b.id = ?3)")?,
                all("SELECT g.board, g.access FROM board_team_grants g JOIN team_members m ON m.team = g.team JOIN boards b ON b.id = g.board WHERE m.user = ?1 AND b.organization = ?2 AND (?3 IS NULL OR b.id = ?3)")?,
            )
        } else {
            Default::default()
        };
        let mut q = db.prepare_cached("SELECT id FROM keys WHERE person = ? AND organization = ?")?;
        let assistants = q.query_map([user, organization], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        Ok(Rights { db, user, person, own, teams, assistants, landscapes: RefCell::default() })
    }

    pub fn made(&self, b: &Board) -> bool {
        b.made_by == self.user || self.assistants.contains(&b.made_by)
    }

    fn landscape(&self, l: &str) -> Result<Access> {
        if let Some(a) = self.landscapes.borrow().get(l) {
            return Ok(*a);
        }
        let a = match orgs::member(self.db, l, self.user) {
            Ok(c) => c.access,
            Err(Error::NotFound) => Access::None,
            Err(e) => return Err(e),
        };
        self.landscapes.borrow_mut().insert(l.into(), a);
        Ok(a)
    }

    /// What somebody has by themselves, and by what.
    fn by_themselves(&self, b: &Board, everywhere: Access) -> Result<Reason> {
        Ok(match (self.own.get(&b.id), &b.landscape) {
            (Some(a), _) => Reason::Own { access: *a },
            _ if b.closed => Reason::Everywhere { access: Access::None },
            (None, Some(l)) => Reason::Landscape { access: self.landscape(l)? },
            (None, None) => Reason::Everywhere { access: everywhere },
        })
    }

    /// Somebody as far as a board is concerned. If they may nothing with it, it's as if it weren't there.
    pub fn of(&self, b: &Board) -> Result<Caller> {
        let Some((name, role, everywhere)) = &self.person else {
            return crate::keys::caller_of_board(self.db, b.organization.clone(), b.landscape.as_deref(), b.closed, self.user, |p| Rights::new(self.db, &b.organization, p, Some(&b.id))?.of(b));
        };
        let own = self.by_themselves(b, *everywhere)?;
        let given = most(own.access(), self.teams.get(&b.id).copied());
        in_there(self.db, b.organization.clone(), self.user, name.clone(), *role, given)
    }

    /// The same as a reason, for whoever decides about the board.
    pub fn why(&self, b: &Board) -> Result<Option<(String, Role, Reason)>> {
        self.person.as_ref().map(|(n, r, e)| Ok((n.clone(), *r, self.by_themselves(b, *e)?))).transpose()
    }
}

/// A board as it's kept, also one that was deleted. This doesn't ask who wants to know.
pub(super) fn known(db: &Connection, board: &str) -> Result<Board> {
    // one in a landscape is gone with it, and back with it too
    let q = format!("SELECT {FIELDS} FROM boards b LEFT JOIN landscapes l ON l.id = b.landscape WHERE b.id = ? AND (b.landscape IS NULL OR l.deleted IS NULL)");
    db.prepare_cached(&q)?.query_row([board], row).optional()?.ok_or(Error::NotFound)
}

/// A board for somebody, if they may do this with it.
pub fn seen(db: &Connection, board: &str, user: &str, right: Right) -> Result<Seen> {
    let b = known(db, board)?;
    let rights = Rights::new(db, &b.organization, user, Some(board))?;
    let s = Seen { who: rights.of(&b)?, made: rights.made(&b), board: b };
    request::note(|n| {
        n.organization = Some(s.board.organization.clone());
        n.landscape = s.board.landscape.clone();
        n.target.get_or_insert_with(|| ("board", s.board.id.clone(), s.board.name.clone()));
    });
    if s.board.deleted.is_some() && !(right == Right::Manage && s.manages()) {
        return Err(Error::NotFound);
    }
    s.check(right)?;
    Ok(s)
}
