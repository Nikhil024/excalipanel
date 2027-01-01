//! Invitations, and the people of an organization (C06). An invitation is for one address: whoever is signed in with it, confirmed
//! by their provider, can take it, once. The address of its page alone is of no use to anybody else.

use crate::api::{App, apart};
use crate::asked::Who;
use crate::error::{Error, Result, checked};
use crate::identity::Me;
use crate::keys::{is_key, people_only};
use crate::mail::{self, Mail};
use crate::orgs::{ABOUT_ADMINS, caller, read, role, settings_of, word};
use crate::policy::{Access, Role};
use crate::sql::{Connection, OptionalExtension, params};
use crate::{Service, new_id, print_of, secret};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use excalidraw_rs::architecture::{Id, plain_name};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};

pub const DAY: i64 = 24 * 60 * 60 * 1000;
/// How long an invitation can be taken.
pub const GOOD_FOR: i64 = 14 * DAY;
const MOST_AT_ONCE: usize = 50;
/// So that nobody fills the mailboxes of others from here.
const MOST_A_DAY: i64 = 300;
const MOST_TO_ONE: i64 = 5;
const BETWEEN: i64 = 60 * 1000;

pub type Grants = BTreeMap<Id, Access>;

#[derive(Clone, Debug, Deserialize)]
pub struct NewInvitations {
    pub emails: Vec<String>,
    pub role: Role,
    /// For all landscapes, also those that come later. `none` for only those in `grants`.
    pub everywhere: Access,
    #[serde(default)]
    pub grants: Grants,
}

/// What came of inviting one address.
#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
pub struct Invited {
    pub email: String,
    /// `invited`, or why not: `member`, `bad-address`, `too-many`, or for a key `invited-as-admin`, as somebody else did that and it stays.
    pub outcome: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<Id>,
    /// Where it can be taken, if there's no mail to tell it, so that it can be passed on by hand.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
}

#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Invitation {
    pub id: Id,
    pub email: String,
    pub role: Role,
    pub everywhere: Access,
    pub grants: Grants,
    /// The name of whoever invited them.
    pub by: String,
    pub created: i64,
    pub ends: i64,
    /// When they were told last, and how often.
    pub told: i64,
    pub times: i64,
    /// `pending`, `expired`, `used` or `revoked`.
    pub state: &'static str,
    /// What became of the last mail: `waiting`, `sent` or `failed`. Nothing if it's passed on by hand.
    pub mail: Option<&'static str>,
}

/// Somebody in an organization, with what they may do.
#[derive(Clone, Debug, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(rename = "Member")]
pub struct Person {
    pub user: Id,
    pub name: String,
    pub role: Role,
    pub joined: i64,
    pub teams: Vec<Id>,
    // the rest is only for admins
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub everywhere: Option<Access>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grants: Option<Grants>,
    /// What they have by the teams that they're in, by landscape. The most of this and of what they have by themselves counts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_teams: Option<BTreeMap<Id, Vec<ByTeam>>>,
    /// When they were last there. 0 if they never were since they joined.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seen: Option<i64>,
}

/// What somebody has because they're in a team.
#[derive(Clone, Debug, PartialEq, Serialize, schemars::JsonSchema)]
pub struct ByTeam {
    pub team: Id,
    pub access: Access,
}

fn state_of(ends: i64, used: Option<i64>, revoked: Option<i64>, now: i64) -> &'static str {
    match (used, revoked) {
        (Some(_), _) => "used",
        (_, Some(_)) => "revoked",
        _ if ends <= now => "expired",
        _ => "pending",
    }
}

pub(crate) fn organization_name(t: &Connection, id: &str) -> Result<String> {
    t.query_row("SELECT name FROM organizations WHERE id = ?", [id], |r| r.get(0)).optional()?.ok_or(Error::NotFound)
}

/// Only landscapes that are in the organization can be given.
pub(crate) fn are_here(t: &Connection, organization: &str, grants: &Grants) -> Result<()> {
    for l in grants.keys() {
        let here = t.query_row("SELECT 1 FROM landscapes WHERE id = ? AND organization = ? AND deleted IS NULL", params![l, organization], |_| Ok(())).optional()?;
        here.ok_or(Error::NotFound)?;
    }
    Ok(())
}

/// What somebody gets when they come in.
pub(crate) struct Given<'a> {
    pub role: Role,
    pub everywhere: Access,
    pub grants: &'a Grants,
}

/// Puts somebody into an organization. `by` is whoever let them in, if they didn't come by themselves. Whatever else they had open there is settled by it: invitations, and having asked.
pub(crate) fn enter(t: &Connection, organization: &str, user: &str, g: &Given, by: Option<&str>, now: i64) -> Result<()> {
    crate::plans::needs_seat(t, organization, user, g.role, now)?;
    t.execute(
        "INSERT INTO members (organization, user, role, everywhere, joined, seen) VALUES (?, ?, ?, ?, ?, ?)",
        // unless somebody else let them in, they're there right now
        params![organization, user, word(g.role), word(g.everywhere), now, if by.is_some() { 0 } else { now }],
    )?;
    for (l, a) in g.grants {
        // one that was deleted since is left out
        t.execute(
            "INSERT INTO grants (landscape, user, access) SELECT id, ?2, ?3 FROM landscapes WHERE id = ?1 AND organization = ?4 AND deleted IS NULL
                ON CONFLICT (landscape, user) DO UPDATE SET access = excluded.access",
            params![l, user, word(*a), organization],
        )?;
    }
    t.execute("DELETE FROM removed WHERE organization = ? AND user = ?", params![organization, user])?;
    t.execute(
        "UPDATE join_requests SET settled = ?, settled_by = ?, outcome = 'accepted' WHERE organization = ? AND user = ? AND settled IS NULL",
        params![now, by, organization, user],
    )?;
    let mut q = t.prepare_cached("UPDATE invitations SET used = ?1, used_by = ?2 WHERE organization = ?3 AND used IS NULL AND revoked IS NULL AND email = (SELECT email FROM users WHERE id = ?2) RETURNING id")?;
    let settled: Vec<Id> = q.query_map(params![now, user, organization], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    settled.iter().try_for_each(|i| mail::take_back(t, &format!("invitation/{i}/")))?;
    crate::audit::joined(t, organization, user, g.role, by, now)
}

/// What somebody invited others to is off, as they may do less than they did then.
pub(crate) fn withdraw_all(t: &Connection, organization: &str, user: &str, now: i64) -> Result<()> {
    let mut q = t.prepare_cached("UPDATE invitations SET revoked = ? WHERE organization = ? AND made_by = ? AND used IS NULL AND revoked IS NULL RETURNING id")?;
    let off: Vec<Id> = q.query_map(params![now, organization, user], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    off.iter().try_for_each(|i| mail::take_back(t, &format!("invitation/{i}/")))
}

/// Somebody isn't in an organization any more. If they were taken out, they don't get back in by their address alone.
pub(crate) fn left(t: &Connection, organization: &str, user: &str, taken_out: bool, now: i64) -> Result<()> {
    withdraw_all(t, organization, user, now)?;
    t.execute("DELETE FROM billers WHERE organization = ? AND user = ?", params![organization, user])?;
    // whoever they let in goes with them, and doesn't come back by itself if they do
    t.execute("UPDATE keys SET revoked = ? WHERE organization = ? AND person = ? AND revoked IS NULL", params![now, organization, user])?;
    // nor do they hear of what's said there any more
    crate::comments::take_back_mail(t, organization, user)?;
    if taken_out {
        let q = "INSERT INTO removed (organization, user, email, time) SELECT ?, id, email, ? FROM users WHERE id = ? ON CONFLICT (organization, user) DO UPDATE SET email = excluded.email, time = excluded.time";
        t.execute(q, params![organization, now, user])?;
    }
    Ok(())
}

/// Whether somebody may invite others at all, and as whom.
fn may_invite(t: &Connection, organization: &str, user: &str) -> Result<Role> {
    match role(t, organization, user)? {
        Role::Admin => Ok(Role::Admin),
        // a key that isn't for all of it isn't an editor who was let in and may bring others
        Role::Editor if settings_of(t, organization)?.editors_invite && !is_key(t, user)? => Ok(Role::Editor),
        _ => Err(Error::NotAllowed("Only an admin can invite people here.".into())),
    }
}

impl Service {
    /// Makes a new address for an invitation, and tells whoever it's for. Gives the address if that has to be done by hand.
    fn tell_invited(&self, t: &Connection, id: &str, asks: &str, by_hand: bool, now: i64) -> Result<Option<String>> {
        let q = "SELECT i.email, i.role, i.times, i.ends, o.name, u.name, n.program FROM invitations i JOIN organizations o ON o.id = i.organization JOIN users u ON u.id = i.made_by JOIN names n ON n.id = u.id WHERE i.id = ?";
        let (email, role, times, ends, organization, by, program) = t.query_row(q, [id], |r| {
            Ok((r.get::<_, String>(0)?, read::<Role>(r.get(1)?)?, r.get::<_, i64>(2)?, r.get::<_, i64>(3)?, r.get::<_, String>(4)?, r.get::<_, String>(5)?, r.get::<_, bool>(6)?))
        })?;
        let token = secret();
        let by_hand = by_hand || !self.has_mail();
        // whoever opens it has the address, if it was sent there. Else it's as good as the word of whoever passes it on
        let sure = !by_hand || self.vouches(t, asks)?;
        t.execute("INSERT INTO invitation_links (print, invitation, sure) VALUES (?, ?, ?)", params![print_of(&token), id, sure])?;
        let address = format!("{}/invitations/{token}", self.config.address);
        if by_hand {
            return Ok(Some(address));
        }
        let (organization, by) = (mail::name(&organization), mail::name(&by));
        let what = match role {
            Role::Admin => "look after it as an admin",
            Role::Editor => "work on its landscapes",
            Role::Viewer => "look at its landscapes",
        };
        let until = chrono::DateTime::from_timestamp_millis(ends).unwrap_or_default().format("%Y-%m-%d");
        // nobody knows a program by its name, so it's said what that is
        let (who, sent) = if program { ("You're invited".into(), format!(" This was sent by {by}, a program of {organization}.")) } else { (format!("{by} invites you"), String::new()) };
        let how = if self.config.accounts { "sign in, or make an account, with" } else { "sign in with" };
        let text = format!(
            "{who} to {organization} on Excalipanel, to {what}.{sent}\n\nTo accept, open this and {how} {email}:\n\n{address}\n\n\
             It works once, until {until}. If you don't know what this is about, you can leave it. Nothing happens then.\n"
        );
        mail::put(t, &format!("invitation/{id}/{times}"), &Mail { to: email, subject: format!("{who} to {organization}"), text }, now)?;
        Ok(None)
    }

    pub fn invite(&self, organization: &str, user: &str, n: &NewInvitations) -> Result<Vec<Invited>> {
        let mut emails: Vec<String> = n.emails.iter().map(|e| e.trim().to_lowercase()).filter(|e| !e.is_empty()).collect();
        let mut had = std::collections::HashSet::new();
        emails.retain(|e| had.insert(e.clone()));
        if emails.is_empty() || emails.len() > MOST_AT_ONCE {
            return Err(Error::Bad(format!("Enter mail addresses, {MOST_AT_ONCE} at most at once.")));
        }
        let now = self.now();
        self.store.all(|t| {
            let own = may_invite(t, organization, user)?;
            are_here(t, organization, &n.grants)?;
            let by_key = is_key(t, user)?;
            if n.role == Role::Admin {
                people_only(t, user, ABOUT_ADMINS)?;
            }
            if own != Role::Admin {
                // nobody gives what they don't have themselves
                let mine: Access = t.query_row("SELECT everywhere FROM members WHERE organization = ? AND user = ?", params![organization, user], |r| read(r.get(0)?))?;
                let mut fine = n.role != Role::Admin && n.everywhere <= mine;
                for (l, a) in &n.grants {
                    fine &= *a == Access::None || caller(t, l, user)?.access >= *a;
                }
                // what's hidden from them would come along with all landscapes
                if n.everywhere > Access::None {
                    let mut q = t.prepare_cached("SELECT id FROM landscapes WHERE organization = ? AND deleted IS NULL")?;
                    for l in q.query_map([organization], |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()? {
                        let has = caller(t, &l, user).map_or(Access::None, |c| c.access);
                        fine &= has >= n.grants.get(&l).copied().unwrap_or(n.everywhere);
                    }
                }
                if !fine {
                    return Err(Error::NotAllowed("You can't give more than you have yourself.".into()));
                }
            }
            let mut out = vec![];
            let mut today: i64 = t.query_row("SELECT count(*) FROM invitations WHERE organization = ? AND created > ?", params![organization, now - DAY], |r| r.get(0))?;
            for typed in &emails {
                let mut say = |outcome, id, address| out.push(Invited { email: typed.clone(), outcome, id, address });
                let Some(email) = mail::address(typed) else {
                    say("bad-address", None, None);
                    continue;
                };
                // whose address belongs to somebody here is only for admins to know
                let q = "SELECT 1 FROM members m JOIN users u ON u.id = m.user WHERE m.organization = ? AND u.email = ?";
                if own == Role::Admin && t.query_row(q, params![organization, email], |_| Ok(())).optional()?.is_some() {
                    say("member", None, None);
                    continue;
                }
                let q = "SELECT count(*) FROM invitations WHERE organization = ? AND email = ? AND created > ?";
                let to_them: i64 = t.query_row(q, params![organization, email, now - DAY], |r| r.get(0))?;
                if today >= MOST_A_DAY || to_them >= MOST_TO_ONE {
                    say("too-many", None, None);
                    continue;
                }
                // there's one for each address at a time, and the newest counts
                let mut q = t.prepare_cached("UPDATE invitations SET revoked = ? WHERE organization = ? AND email = ? AND used IS NULL AND revoked IS NULL RETURNING id, made_by, ends, role = 'admin'")?;
                let old = q.query_row(params![now, organization, email], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?, r.get::<_, bool>(3)?))).optional()?;
                if let Some((old, by, ends, as_admin)) = old {
                    if (own != Role::Admin && by != user || by_key && as_admin) && ends > now {
                        // somebody else's stays as it is
                        t.execute("UPDATE invitations SET revoked = NULL WHERE id = ?", [&old])?;
                        say(if by_key { "invited-as-admin" } else { "invited" }, None, None);
                        continue;
                    }
                    mail::take_back(t, &format!("invitation/{old}/"))?;
                }
                let id = new_id();
                t.execute(
                    "INSERT INTO invitations (id, organization, email, role, everywhere, grants, made_by, created, ends, told) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                    params![id, organization, email, word(n.role), word(n.everywhere), serde_json::to_string(&n.grants)?, user, now, now + GOOD_FOR, now],
                )?;
                today += 1;
                let address = self.tell_invited(t, &id, user, false, now)?;
                say("invited", Some(id), address);
            }
            Ok(out)
        })
    }

    /// Admins see all of an organization, and others who may invite those that they made.
    pub fn invitations(&self, organization: &str, user: &str) -> Result<Vec<Invitation>> {
        let db = self.store.db();
        let all = may_invite(&db, organization, user)? == Role::Admin;
        let now = self.now();
        let q = "SELECT i.id, i.email, i.role, i.everywhere, i.grants, u.name, i.created, i.ends, i.told, i.times, i.used, i.revoked FROM invitations i
            JOIN names u ON u.id = i.made_by WHERE i.organization = ? AND (? <> 0 OR i.made_by = ?) ORDER BY i.created DESC, i.email";
        let mut q = db.prepare_cached(q)?;
        let rows = q.query_map(params![organization, all, user], |r| {
            let grants: String = r.get(4)?;
            let ends = r.get(7)?;
            Ok(Invitation {
                id: r.get(0)?, email: r.get(1)?, role: read(r.get(2)?)?, everywhere: read(r.get(3)?)?, grants: serde_json::from_str(&grants).unwrap_or_default(),
                by: r.get(5)?, created: r.get(6)?, ends, told: r.get(8)?, times: r.get(9)?, state: state_of(ends, r.get(10)?, r.get(11)?, now), mail: None,
            })
        })?;
        let mut out: Vec<Invitation> = rows.collect::<rusqlite::Result<_>>()?;
        for i in &mut out {
            i.mail = mail::state(&db, &format!("invitation/{}/{}", i.id, i.times))?;
        }
        Ok(out)
    }

    /// One that can still be taken, for whoever may do something with it.
    fn open_invitation(t: &Connection, organization: &str, user: &str, id: &str) -> Result<()> {
        let all = may_invite(t, organization, user)? == Role::Admin;
        let q = "SELECT used IS NOT NULL, revoked IS NOT NULL FROM invitations WHERE id = ? AND organization = ? AND (? <> 0 OR made_by = ?)";
        let found = t.query_row(q, params![id, organization, all, user], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
        match found.ok_or(Error::NotFound)? {
            (true, _) => Err(Error::Conflict("It was used already.".into())),
            (_, true) => Err(Error::Conflict("It was withdrawn already. Invite them again instead.".into())),
            _ => Ok(()),
        }
    }

    /// Sends one again, or gives another address of it to pass on. It's good for the whole time again.
    pub fn invite_again(&self, organization: &str, user: &str, id: &str, by_hand: bool) -> Result<Option<String>> {
        let now = self.now();
        self.store.all(|t| {
            Self::open_invitation(t, organization, user, id)?;
            let (told, times): (i64, i64) = t.query_row("SELECT told, times FROM invitations WHERE id = ?", [id], |r| Ok((r.get(0)?, r.get(1)?)))?;
            if !by_hand && self.has_mail() && (now - told < BETWEEN || times >= 10) {
                return Err(Error::TooMany);
            }
            mail::take_back(t, &format!("invitation/{id}/"))?;
            t.execute("UPDATE invitations SET told = ?, times = times + 1, ends = ? WHERE id = ?", params![now, now + GOOD_FOR, id])?;
            self.tell_invited(t, id, user, by_hand, now)
        })
    }

    pub fn revoke_invitation(&self, organization: &str, user: &str, id: &str) -> Result<()> {
        self.store.all(|t| {
            Self::open_invitation(t, organization, user, id)?;
            if t.query_row("SELECT role = 'admin' FROM invitations WHERE id = ?", [id], |r| r.get(0))? {
                people_only(t, user, ABOUT_ADMINS)?;
            }
            mail::take_back(t, &format!("invitation/{id}/"))?;
            t.execute("UPDATE invitations SET revoked = ? WHERE id = ?", params![self.now(), id])?;
            Ok(())
        })
    }

    /// Those that wait for whoever asks.
    pub fn my_invitations(&self, me: &Me) -> Result<Vec<Value>> {
        if me.alone {
            // whoever says who they are is only believed in one organization, where they are already
            return Ok(vec![]);
        }
        let db = self.store.db();
        let q = "SELECT i.id, i.role, i.ends, o.name, u.name FROM invitations i JOIN organizations o ON o.id = i.organization JOIN names u ON u.id = i.made_by
            WHERE i.email = ? AND i.used IS NULL AND i.revoked IS NULL AND i.ends > ? ORDER BY i.created";
        let mut q = db.prepare_cached(q)?;
        let rows = q.query_map(params![me.email, self.now()], |r| {
            Ok(json!({ "id": r.get::<_, String>(0)?, "role": r.get::<_, String>(1)?, "ends": r.get::<_, i64>(2)?, "organization": r.get::<_, String>(3)?, "by": r.get::<_, String>(4)? }))
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Looks at one by what's in its address, or by its id. If it can't be taken, it's told why.
    fn invitation_for(t: &Connection, me: &Me, which: &str, now: i64) -> Result<std::result::Result<Offer, (&'static str, String)>> {
        let q = "SELECT i.id, i.organization, o.name, u.name, i.email, i.role, i.everywhere, i.grants, i.ends, i.used, i.revoked, i.used_by, u.program FROM invitations i
            JOIN organizations o ON o.id = i.organization JOIN names u ON u.id = i.made_by
            WHERE i.id = ?1 OR i.id = (SELECT invitation FROM invitation_links WHERE print = ?2)";
        let found = t.query_row(q, params![which, print_of(which)], |r| {
            let grants: String = r.get(7)?;
            let o = Offer { id: r.get(0)?, organization: r.get(1)?, name: r.get(2)?, by: r.get(3)?, role: read(r.get(5)?)?, everywhere: read(r.get(6)?)?, grants: serde_json::from_str(&grants).unwrap_or_default(), program: r.get(12)? };
            Ok((o, r.get::<_, String>(4)?, state_of(r.get(8)?, r.get(9)?, r.get(10)?, now), r.get::<_, Option<String>>(11)?))
        }).optional()?;
        let no = |state, s: String| Ok(Err((state, s)));
        if me.alone {
            return no("other-address", "You signed in with the single sign-on of an organization, which counts only there. Sign in the other way to take this.".into());
        }
        let Some((o, email, state, used_by)) = found else {
            return no("unknown", "There's no such invitation. Look whether the whole address was copied, or ask for a new one.".into());
        };
        // the address as it is now, and not as it was when the session began
        let mine: String = t.query_row("SELECT email FROM users WHERE id = ?", [&me.user], |r| r.get(0))?;
        if email != mine {
            return no("other-address", format!("This invitation is for another address than {mine}. Sign in with the account that has the address it was sent to."));
        }
        match state {
            "used" if used_by.as_deref() == Some(me.user.as_str()) => no("used", format!("You've accepted this invitation to {} already. It works once.", o.name)),
            "used" => no("used", "This invitation was used already. It works once. Ask for a new one.".into()),
            "revoked" => no("revoked", format!("This invitation was withdrawn. If you should be in {}, ask an admin there for a new one.", o.name)),
            "expired" => no("expired", format!("This invitation has run out. Ask {} for a new one.", if o.program { "an admin there" } else { &o.by })),
            _ => Ok(Ok(o)),
        }
    }

    /// Takes one. Gives the organization, and whether they were in it already, which leaves what they may do as it is.
    pub fn accept_invitation(&self, me: &Me, which: &str) -> Result<(Id, bool)> {
        let now = self.now();
        let (organization, already) = self.store.all(|t| {
            let o = Self::invitation_for(t, me, which, now)?.map_err(|(state, m)| if state == "other-address" { Error::NotAllowed(m) } else { Error::Conflict(m) })?;
            let already = match role(t, &o.organization, &me.user) {
                Ok(_) => true,
                Err(Error::NotFound) => false,
                Err(e) => return Err(e),
            };
            if t.execute("UPDATE invitations SET used = ?, used_by = ? WHERE id = ? AND used IS NULL AND revoked IS NULL", params![now, me.user, o.id])? != 1 {
                return Err(Error::Conflict("This invitation was used already.".into()));
            }
            mail::take_back(t, &format!("invitation/{}/", o.id))?;
            crate::request::note(|n| n.organization = Some(o.organization.clone()));
            if !already {
                enter(t, &o.organization, &me.user, &Given { role: o.role, everywhere: o.everywhere, grants: &o.grants }, None, now)?;
            }
            Ok((o.organization, already))
        })?;
        self.hub.rights_changed(&organization, Some(&me.user));
        Ok((organization, already))
    }

    /// The people of an organization that fit a search. What each may do, their address and when they were there is for admins.
    pub fn people(&self, organization: &str, user: &str, search: &str) -> Result<Vec<Person>> {
        let db = self.store.db();
        let all = role(&db, organization, user)? == Role::Admin;
        let mut q = db.prepare_cached("SELECT m.user, u.name, u.email, m.role, m.everywhere, m.joined, m.seen FROM members m JOIN users u ON u.id = m.user WHERE m.organization = ? ORDER BY u.name COLLATE NOCASE, u.id")?;
        let rows = q.query_map([organization], |r| {
            let (email, everywhere, seen): (String, Access, i64) = (r.get(2)?, read(r.get(4)?)?, r.get(6)?);
            Ok(Person {
                user: r.get(0)?, name: r.get(1)?, role: read(r.get(3)?)?, joined: r.get(5)?, teams: vec![],
                email: all.then_some(email), everywhere: all.then_some(everywhere), grants: all.then(Grants::new), by_teams: all.then(BTreeMap::new), seen: all.then_some(seen),
            })
        })?;
        let mut out: Vec<Person> = rows.collect::<rusqlite::Result<_>>()?;
        let given = crate::team_access::of_teams(&db, organization)?;
        let mut by_user: HashMap<Id, usize> = out.iter().enumerate().map(|(i, p)| (p.user.clone(), i)).collect();
        let mut q = db.prepare_cached("SELECT m.user, m.team FROM team_members m JOIN teams t ON t.id = m.team WHERE t.organization = ? ORDER BY t.name COLLATE NOCASE")?;
        for r in q.query_map([organization], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
            let (u, team) = r?;
            if let Some(p) = by_user.get(&u) {
                for (l, access) in given.get(&team).into_iter().flatten() {
                    if let Some(b) = out[*p].by_teams.as_mut() {
                        b.entry(l.clone()).or_default().push(ByTeam { team: team.clone(), access: *access });
                    }
                }
                out[*p].teams.push(team);
            }
        }
        if !all {
            by_user.clear();
        }
        let mut q = db.prepare_cached("SELECT g.user, g.landscape, g.access FROM grants g JOIN landscapes l ON l.id = g.landscape WHERE l.organization = ? AND l.deleted IS NULL")?;
        for r in q.query_map([organization], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, read::<Access>(r.get(2)?)?)))? {
            let (u, l, a) = r?;
            if let Some(g) = by_user.get(&u).and_then(|p| out[*p].grants.as_mut()) {
                g.insert(l, a);
            }
        }
        let wanted = plain_name(search);
        out.retain(|p| plain_name(&p.name).contains(&wanted) || p.email.as_ref().is_some_and(|e| e.contains(&wanted)));
        Ok(out)
    }

    /// Forgets what was settled long ago: invitations and requests to join with the addresses in them, and that mail was sent.
    pub fn forget_settled(&self) -> Result<usize> {
        let before = self.now() - 90 * DAY;
        self.store.all(|t| {
            let mut n = t.execute("DELETE FROM invitations WHERE used < ?1 OR revoked < ?1 OR ends < ?1", [before])?;
            n += t.execute("DELETE FROM join_requests WHERE settled < ?", [before])?;
            n += t.execute("DELETE FROM mail WHERE sent < ?1 OR failed < ?1", [before])?;
            Ok(n)
        })
    }
}

/// What an invitation gives.
struct Offer {
    id: Id,
    organization: Id,
    name: String,
    by: String,
    /// Whether that's a key.
    program: bool,
    role: Role,
    everywhere: Access,
    grants: Grants,
}

pub fn routes() -> Router<App> {
    Router::new()
        .route("/organizations/{o}/people", get(people))
        .route("/organizations/{o}/invitations", get(all).post(add))
        .route("/organizations/{o}/invitations/{i}", delete(revoke))
        .route("/organizations/{o}/invitations/{i}/again", post(again))
        .route("/invitations", get(mine))
        .route("/invitations/{i}", get(look).post(accept))
}

async fn people(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Query(q): Query<HashMap<String, String>>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || Ok(Json(json!(s.people(&o, &me.user, q.get("q").map_or("", |q| q.as_str()))?)))).await
}

async fn all(State(s): State<App>, Who(me): Who, Path(o): Path<String>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || Ok(Json(json!(s.invitations(&o, &me.user)?)))).await
}

async fn add(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Json(n): Json<NewInvitations>) -> Result<(StatusCode, Json<Value>)> {
    let o = checked(&o)?;
    apart(move || Ok((StatusCode::CREATED, Json(json!(s.invite(&o, &me.user, &n)?))))).await
}

async fn revoke(State(s): State<App>, Who(me): Who, Path((o, i)): Path<(String, String)>) -> Result<StatusCode> {
    let (o, i) = (checked(&o)?, checked(&i)?);
    apart(move || s.revoke_invitation(&o, &me.user, &i)).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct Again {
    /// To get an address to pass on, though there's mail.
    by_hand: bool,
}

async fn again(State(s): State<App>, Who(me): Who, Path((o, i)): Path<(String, String)>, Json(a): Json<Again>) -> Result<Json<Value>> {
    let (o, i) = (checked(&o)?, checked(&i)?);
    apart(move || Ok(Json(json!({ "address": s.invite_again(&o, &me.user, &i, a.by_hand)? })))).await
}

async fn mine(State(s): State<App>, Who(me): Who) -> Result<Json<Value>> {
    apart(move || Ok(Json(json!(s.my_invitations(&me)?)))).await
}

/// What it's to, before it's taken, or why it can't be.
async fn look(State(s): State<App>, Who(me): Who, Path(i): Path<String>) -> Result<Json<Value>> {
    let i = checked(&i)?;
    apart(move || {
        Ok(Json(match Service::invitation_for(&s.store.db(), &me, &i, s.now())? {
            Ok(o) => json!({ "state": "pending", "organization": o.name, "by": o.by, "role": o.role }),
            Err((state, message)) => json!({ "state": state, "message": message }),
        }))
    }).await
}

async fn accept(State(s): State<App>, Who(me): Who, Path(i): Path<String>) -> Result<Json<Value>> {
    let i = checked(&i)?;
    apart(move || {
        let (organization, already) = s.accept_invitation(&me, &i)?;
        Ok(Json(json!({ "organization": organization, "already": already })))
    }).await
}
