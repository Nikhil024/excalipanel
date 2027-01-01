//! Single sign-on of an organization: its people come in with the identity provider of their company, by SAML (E01). `saml` reads what a
//! provider says. Here is which provider an organization has, who somebody is there, and what a session is good for after it.
//!
//! What a provider says counts in the organization that chose it, and nowhere else, as its admins could have it say anything. So a session has a
//! proof for each organization that somebody signed in to this way, see `fits`. One that began like this is good for nothing besides.
//! `docs/architecture/single-sign-on.md` tells how all of it is meant.

use crate::api::{App, Asking, apart, set_cookie};
use crate::asked::Who;
use crate::audit;
use crate::error::{Error, Result, checked};
use crate::identity::{COOKIE, Me, Waiting, cookie};
use crate::invites::{Given, Grants, enter, organization_name};
use crate::keys::people_only;
use crate::mail::{self, Mail};
use crate::orgs::{admin, another_admin, read, settings_of};
use crate::policy::{Access, Role};
use crate::saml::{self, Here, Provider, Said};
use crate::sql::{Connection, OptionalExtension, params};
use crate::{Service, new_id, print_of, request, secret};
use axum::extract::{DefaultBodyLimit, Form, Path, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{delete, get, patch, post, put};
use axum::{Json, Router};
use excalidraw_rs::architecture::Id;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Mutex;

pub const TABLES: &str = "
ALTER TABLE sessions ADD COLUMN alone INTEGER NOT NULL DEFAULT 0;
CREATE TABLE proofs (
  session TEXT NOT NULL REFERENCES sessions (id) ON DELETE CASCADE, organization TEXT NOT NULL REFERENCES organizations ON DELETE CASCADE,
  ends INTEGER NOT NULL, PRIMARY KEY (session, organization)
) STRICT;
CREATE INDEX proofs_of ON proofs (organization);
CREATE TABLE sso (
  organization TEXT PRIMARY KEY REFERENCES organizations ON DELETE CASCADE, now TEXT, next TEXT, tried TEXT, rules TEXT NOT NULL DEFAULT '{}',
  active INTEGER NOT NULL DEFAULT 0, required INTEGER NOT NULL DEFAULT 0, recovery TEXT NOT NULL DEFAULT '[]', certificate TEXT, used INTEGER,
  looked INTEGER, look_failed TEXT
) STRICT;
CREATE TABLE sso_people (
  organization TEXT NOT NULL REFERENCES organizations ON DELETE CASCADE, subject TEXT NOT NULL, user TEXT NOT NULL REFERENCES users ON DELETE CASCADE,
  last INTEGER NOT NULL, PRIMARY KEY (organization, subject), UNIQUE (organization, user)
) STRICT;
ALTER TABLE link_sessions ADD COLUMN who TEXT;
ALTER TABLE link_sessions ADD COLUMN password INTEGER NOT NULL DEFAULT 1;
";

const MINUTE: i64 = 60 * 1000;
const DAY: i64 = 24 * 60 * MINUTE;
/// How long somebody has to sign in at the provider.
const PATIENCE: i64 = 10 * MINUTE;
/// And how long the browser takes to go on after that.
const GOING_ON: i64 = 2 * MINUTE;
/// A trial counts for this long.
const TRIED: i64 = DAY;
/// Admins are told when what a provider signs with ends in so many days.
const TELL: [i64; 3] = [30, 7, 1];
const STATE: &str = "excalipanel-sso";

/// What somebody gets who's in a group at the provider.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Group {
    pub group: String,
    pub role: Role,
    pub everywhere: Access,
}

/// What becomes of whoever comes in.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Rules {
    /// After so many days somebody has to sign in again.
    pub days: i64,
    /// Whether people get in who weren't invited, and as what.
    pub join: bool,
    pub role: Role,
    pub everywhere: Access,
    /// If there's any, the provider decides who may do what, each time that somebody signs in. Whoever is in none of them gets the same as somebody new.
    pub groups: Vec<Group>,
}

impl Default for Rules {
    fn default() -> Self {
        Rules { days: 7, join: false, role: Role::Viewer, everywhere: Access::View, groups: vec![] }
    }
}

/// What came of trying out a provider.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Tried {
    /// Of what was tried, so that it doesn't count for something else.
    print: String,
    time: i64,
    by: Id,
    problem: Option<String>,
    said: Option<Value>,
    /// Whether it calls people something else than the one in use, so that they have to be found by their address once more.
    #[serde(default)]
    anew: bool,
}

/// All that's set for an organization.
#[derive(Clone, Debug, Default)]
struct Row {
    now: Option<Provider>,
    next: Option<Provider>,
    tried: Option<Tried>,
    rules: Rules,
    active: bool,
    required: bool,
    recovery: Vec<Id>,
    certificate: Option<String>,
    used: Option<i64>,
    looked: Option<i64>,
    look_failed: Option<String>,
}

fn row(db: &Connection, organization: &str) -> Result<Option<Row>> {
    let q = "SELECT now, next, tried, rules, active, required, recovery, certificate, used, looked, look_failed FROM sso WHERE organization = ?";
    let found = db.prepare_cached(q)?.query_row([organization], |r| {
        let s = |i: usize| r.get::<_, Option<String>>(i);
        Ok(([s(0)?, s(1)?, s(2)?, s(3)?, s(6)?], Row { active: r.get(4)?, required: r.get(5)?, certificate: r.get(7)?, used: r.get(8)?, looked: r.get(9)?, look_failed: r.get(10)?, ..Default::default() }))
    }).optional()?;
    let Some(([now, next, tried, rules, recovery], mut x)) = found else { return Ok(None) };
    fn of<T: serde::de::DeserializeOwned>(s: &Option<String>) -> Result<Option<T>> {
        Ok(s.as_deref().map(serde_json::from_str).transpose()?)
    }
    (x.now, x.next, x.tried) = (of(&now)?, of(&next)?, of(&tried)?);
    (x.rules, x.recovery) = (of(&rules)?.unwrap_or_default(), of(&recovery)?.unwrap_or_default());
    Ok(Some(x))
}

/// The provider that an organization uses at the moment.
fn in_use(db: &Connection, organization: &str) -> Result<Option<(Provider, Row)>> {
    Ok(row(db, organization)?.filter(|r| r.active).and_then(|mut r| Some((r.now.take()?, r))))
}

pub fn is_active(db: &Connection, organization: &str) -> Result<bool> {
    Ok(db.prepare_cached("SELECT active FROM sso WHERE organization = ?")?.query_row([organization], |r| r.get(0)).optional()?.unwrap_or(false))
}

pub(crate) fn is_required(db: &Connection, organization: &str) -> Result<bool> {
    Ok(db.prepare_cached("SELECT required FROM sso WHERE organization = ?")?.query_row([organization], |r| r.get(0)).optional()?.unwrap_or(false))
}

/// The issuer of people who are only known by the provider of an organization.
fn issuer(organization: &str) -> String {
    format!("saml:{organization}")
}

/// Whether the session of whoever asks is good for an organization. That's asked wherever it's looked up what somebody may do there, and only
/// about themselves. What isn't asked by a person isn't held up by it.
pub fn fits(db: &Connection, organization: &str, user: &str) -> Result<()> {
    let Some(r) = request::now() else { return Ok(()) };
    crate::doors::fits(db, organization)?;
    let Some(me) = r.me.get().filter(|m| m.user == user) else { return Ok(()) };
    let q = "SELECT 1 FROM proofs WHERE session = ? AND organization = ? AND ends > ?";
    if db.prepare_cached(q)?.query_row(params![me.session, organization, r.time], |_| Ok(())).optional()?.is_some() {
        return Ok(());
    }
    if me.alone && me.only.is_none() {
        // it's as if they weren't in there
        return Err(Error::NotFound);
    }
    if is_required(db, organization)? && !is_recovery(db, organization, user)? {
        return Err(Error::Sso(organization.into()));
    }
    Ok(())
}

/// Whether somebody's assistants may still be there. They're gone soon after the provider doesn't let their person in any more.
pub fn still_known(db: &Connection, organization: &str, person: &str, time: i64) -> Result<bool> {
    let Some(x) = row(db, organization)?.filter(|x| x.required) else { return Ok(true) };
    if x.recovery.iter().any(|r| r == person) {
        return Ok(true);
    }
    let last: Option<i64> = db.query_row("SELECT last FROM sso_people WHERE organization = ? AND user = ?", [organization, person], |r| r.get(0)).optional()?;
    Ok(last.is_some_and(|l| time - l < x.rules.days * DAY))
}

fn is_recovery(db: &Connection, organization: &str, user: &str) -> Result<bool> {
    let q = "SELECT 1 FROM sso s, json_each(s.recovery) r JOIN users u ON u.id = r.value WHERE s.organization = ?1 AND r.value = ?2 AND u.issuer NOT LIKE 'saml:%'
        AND EXISTS (SELECT 1 FROM members m WHERE m.organization = ?1 AND m.user = ?2 AND m.role = 'admin')";
    Ok(db.prepare_cached(q)?.query_row([organization, user], |_| Ok(())).optional()?.is_some())
}

/// Fails if somebody can't stop to be an admin, as nobody could get in any more if the provider fails, or isn't wanted any more.
pub(crate) fn can_go(t: &Connection, organization: &str, user: &str) -> Result<()> {
    let q = "SELECT EXISTS (SELECT 1 FROM users WHERE id = ?2 AND issuer LIKE 'saml:%') OR EXISTS (SELECT 1 FROM members m JOIN users u ON u.id = m.user
        WHERE m.organization = ?1 AND m.role = 'admin' AND m.user <> ?2 AND u.issuer NOT LIKE 'saml:%')";
    if row(t, organization)?.is_some_and(|x| x.now.is_some()) && !t.query_row(q, [organization, user], |r| r.get::<_, bool>(0))? {
        return Err(Error::Conflict("They're the last admin who can also sign in without single sign-on. Make somebody else one first who can, or nobody could get in if it fails.".into()));
    }
    let Some(x) = row(t, organization)?.filter(|x| x.required && x.recovery.iter().any(|r| r == user)) else { return Ok(()) };
    for other in x.recovery.iter().filter(|r| *r != user) {
        if is_recovery(t, organization, other)? {
            return Ok(());
        }
    }
    Err(Error::Conflict("They're the one who gets in if single sign-on fails. Choose somebody else for that first, under Single sign-on.".into()))
}

/// Whether the domain of an address is one that the organization has shown to be its own.
fn is_own(db: &Connection, organization: &str, email: &str) -> Result<bool> {
    let q = "SELECT 1 FROM domains WHERE organization = ? AND domain = ? AND proven IS NOT NULL";
    Ok(db.query_row(q, params![organization, mail::domain_of(email)], |_| Ok(())).optional()?.is_some())
}

fn own_domains(db: &Connection, organization: &str) -> Result<Vec<String>> {
    let mut q = db.prepare_cached("SELECT domain FROM domains WHERE organization = ? AND proven IS NOT NULL ORDER BY domain")?;
    Ok(q.query_map([organization], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
}

/// Whether somebody with this address may use links, if these need a sign-in.
pub(crate) fn is_guest(db: &Connection, organization: &str, email: &str) -> Result<bool> {
    let d = mail::domain_of(email).to_string();
    Ok(is_own(db, organization, email)? || settings_of(db, organization)?.guest_domains.contains(&d))
}

// ------------------------------------------------------------------------- on the way

/// What somebody signs in for.
enum Goal {
    /// To be here, or to have a session that's here already be good for the organization.
    Here { next: String, app: Option<Waiting> },
    /// To see whether what's set works.
    Try { user: Id, session: Id, print: String },
    /// To see what a link shows, and nothing else.
    Link { token: String },
}

struct Begun {
    organization: Id,
    /// What the provider has to answer to.
    id: String,
    /// The print of the provider that was asked. It's looked up again when it answers.
    provider: String,
    goal: Goal,
    /// From where, so that nobody takes the places of all others.
    from: String,
    time: i64,
}

struct Arrived {
    /// What the browser has to bring along, so that nobody is signed in by somebody else.
    state: String,
    begun: Begun,
    said: Heard,
    time: i64,
}

/// How many can be on the way: all in all, and from one address.
const MOST: usize = 20_000;
const MOST_FROM_ONE: usize = 200;

/// What a provider said, or what's wrong with it.
type Heard = std::result::Result<Said, String>;

/// Everybody who's on their way to a provider or back. It's gone when the server ends, and then they try it once more.
#[derive(Default)]
pub struct Flows {
    begun: Mutex<HashMap<String, Begun>>,
    arrived: Mutex<HashMap<String, Arrived>>,
    /// Sessions for links, until the page fetches them.
    fetched: Mutex<HashMap<String, (String, i64)>>,
}

fn held<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn too_late() -> Error {
    Error::Conflict("It took too long to sign in, or it was done already. Try it once more.".into())
}

/// The session that comes of it.
pub struct Proof {
    pub organization: Id,
    pub ends: i64,
}

impl Service {
    fn here(&self, organization: &str) -> Here {
        Here::new(&self.config.address, organization)
    }

    /// Gives where to send the browser, and what it has to bring along when it's back.
    fn set_out(&self, organization: &str, provider: Provider, goal: Goal, anew: bool) -> Result<(String, String)> {
        let (now, relay) = (self.now(), secret());
        // it has to begin with a letter
        let id = format!("_{}", secret());
        let to = saml::ask(&self.here(organization), &provider, &id, &relay, now, anew).map_err(Error::Broken)?;
        let from = request::now().map(|r| r.address.clone()).unwrap_or_default();
        let mut all = held(&self.flows.begun);
        all.retain(|_, b| now - b.time < PATIENCE);
        // whoever comes too often only pushes out themselves. Without knowing where they come from all would be one
        let mine = all.values().filter(|b| b.from == from).count();
        let full = |b: &Begun| all.len() >= MOST || from != "unknown" && mine >= MOST_FROM_ONE && b.from == from;
        let oldest = all.iter().filter(|(_, b)| full(b)).min_by_key(|(_, b)| b.time).map(|(k, _)| k.clone());
        if let Some(k) = oldest {
            all.remove(&k);
        }
        all.insert(relay.clone(), Begun { organization: organization.into(), id, provider: print_of_provider(&provider), goal, from, time: now });
        Ok((to, relay))
    }

    /// An answer has come. Gives where to go on with it, in the same browser and without anything of it in the address.
    fn answered(&self, organization: &str, form: &str, relay: &str) -> Result<String> {
        let now = self.now();
        let xml = saml::unpacked(form).map_err(Error::Bad)?;
        let begun = {
            let mut all = held(&self.flows.begun);
            // one for another organization stays, as this isn't its answer
            if all.get(relay).is_some_and(|b| b.organization == organization) { all.remove(relay) } else { None }
        };
        let Some(begun) = begun.filter(|b| now - b.time < PATIENCE) else {
            // somebody clicked on it at their provider. What it sent isn't used, as anybody could have, but it's a reason to ask it
            if !saml::answers_something(&xml) && in_use(&self.store.db(), organization)?.is_some() {
                return Ok(format!("/sign-in/saml/{organization}"));
            }
            return Err(too_late());
        };
        // the one that was asked. If there's another one by now, it's begun anew
        let asked = row(&self.store.db(), organization)?.and_then(|x| if matches!(begun.goal, Goal::Try { .. }) { x.next } else { x.now.filter(|_| x.active) });
        let provider = asked.filter(|p| print_of_provider(p) == begun.provider).ok_or_else(too_late)?;
        let said = saml::answer(&xml, &self.here(organization), &provider, &begun.id, now);
        let code = secret();
        let mut all = held(&self.flows.arrived);
        all.retain(|_, a| now - a.time < GOING_ON);
        if all.len() >= MOST {
            return Err(Error::TooMany);
        }
        all.insert(print_of(&code), Arrived { state: relay.into(), begun, said, time: now });
        Ok(format!("/sign-in/saml/back?code={code}"))
    }

    /// Whoever the provider says somebody is, as somebody here. They're a member of the organization after it, or it fails.
    fn known_by_provider(&self, organization: &str, said: &Said) -> Result<(Id, Proof)> {
        let now = self.now();
        let (user, proof, came) = self.store.all(|t| {
            let (provider, x) = in_use(t, organization)?.ok_or_else(|| Error::Conflict("Single sign-on was turned off just now.".into()))?;
            let name = organization_name(t, organization)?;
            if !provider.certificates.iter().any(|c| saml::print(c) == said.certificate) {
                return Err(too_late());
            }
            if !is_own(t, organization, &said.email)? {
                return Err(Error::NotAllowed(format!("{} isn't an address at a domain of {name}, so its single sign-on doesn't let you in.", said.email)));
            }
            let user = self.whoever_that_is(t, organization, said)?;
            let was = t.query_row("SELECT role, everywhere FROM members WHERE organization = ? AND user = ?", [organization, &user], |r| Ok((read::<Role>(r.get(0)?)?, read::<Access>(r.get(1)?)?))).optional()?;
            let given = x.rules.given(&said.groups);
            if was.is_none() {
                self.let_in(t, organization, &name, &user, said, &x.rules, given, now)?;
            } else if let Some((role, everywhere)) = given.filter(|g| Some(*g) != was) {
                // nobody is locked out by a group that somebody forgot
                let must_stay = another_admin(t, organization, &user).is_err() || can_go(t, organization, &user).is_err();
                if !(was.is_some_and(|w| w.0 == Role::Admin) && must_stay) {
                    crate::orgs::set_role(t, organization, &user, Some(role), Some(everywhere), now)?;
                    audit::by_provider(t, organization, &user, was, (role, everywhere), now)?;
                }
            }
            t.execute("UPDATE sso_people SET last = ? WHERE organization = ? AND user = ?", params![now, organization, user])?;
            t.execute("UPDATE sso SET certificate = ?, used = ? WHERE organization = ?", params![said.certificate, now, organization])?;
            let ends = said.ends.unwrap_or(i64::MAX).min(now + x.rules.days * DAY);
            Ok((user, Proof { organization: organization.into(), ends }, was.is_none()))
        })?;
        self.hub.rights_changed(organization, Some(&user));
        request::detail("new", came);
        Ok((user, proof))
    }

    /// Finds somebody by what the provider calls them. The first time it's by their address, among those who are in the organization already.
    fn whoever_that_is(&self, t: &Connection, organization: &str, said: &Said) -> Result<Id> {
        let now = self.now();
        let known: Option<(Id, String)> = t.query_row(
            "SELECT u.id, u.issuer FROM sso_people p JOIN users u ON u.id = p.user WHERE p.organization = ? AND p.subject = ?", [organization, &said.subject], |r| Ok((r.get(0)?, r.get(1)?)),
        ).optional()?;
        if let Some((id, i)) = known {
            // for who has an account of their own here that one's provider tells the address
            if i == issuer(organization) {
                t.execute("UPDATE users SET email = ? WHERE id = ?", params![said.email, id])?;
            }
            return Ok(id);
        }
        let mut q = t.prepare_cached("SELECT u.id, EXISTS (SELECT 1 FROM sso_people p WHERE p.organization = m.organization AND p.user = u.id) FROM members m JOIN users u ON u.id = m.user
            WHERE m.organization = ? AND u.email = ? COLLATE NOCASE")?;
        let same: Vec<(Id, bool)> = q.query_map([organization, &said.email], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
        let id = match &same[..] {
            [] => {
                // somebody who was here before, and whose way in was forgotten since
                let q = "SELECT id FROM users WHERE issuer = ? AND subject = ?";
                let before: Option<Id> = t.query_row(q, [issuer(organization), said.subject.clone()], |r| r.get(0)).optional()?;
                if let Some(id) = before {
                    t.execute("UPDATE users SET email = ? WHERE id = ?", params![said.email, id])?;
                    t.execute("INSERT INTO sso_people (organization, subject, user, last) VALUES (?, ?, ?, ?)", params![organization, said.subject, id, now])?;
                    return Ok(id);
                }
                let id = new_id();
                let name = said.name.clone().unwrap_or_else(|| said.email.split('@').next().unwrap_or_default().into());
                let name: String = name.chars().filter(|c| !c.is_control()).take(80).collect();
                t.execute("INSERT INTO users (id, issuer, subject, email, name, created) VALUES (?, ?, ?, ?, ?, ?)", params![id, issuer(organization), said.subject, said.email, name, now])?;
                id
            }
            [(id, false)] => id.clone(),
            [(_, true)] => {
                // the address can belong to somebody else by now
                return Err(Error::NotAllowed(format!("Somebody else with the address {} came in by single sign-on before. If that was you, have an admin forget how you came in, under Single sign-on.", said.email)));
            }
            _ => return Err(Error::Conflict(format!("There are several members with the address {}. An admin has to remove those that aren't used any more.", said.email))),
        };
        t.execute("INSERT INTO sso_people (organization, subject, user, last) VALUES (?, ?, ?, ?)", params![organization, said.subject, id, now])?;
        Ok(id)
    }

    /// Lets somebody in who isn't a member yet, if they were invited, or if everybody whom the provider knows may come.
    #[allow(clippy::too_many_arguments)]
    fn let_in(&self, t: &Connection, organization: &str, name: &str, user: &str, said: &Said, rules: &Rules, given: Option<(Role, Access)>, now: i64) -> Result<()> {
        if t.query_row("SELECT 1 FROM removed WHERE organization = ? AND (user = ? OR email = ?)", params![organization, user, said.email], |_| Ok(())).optional()?.is_some()
            && self.invited(t, organization, &said.email, now)?.is_none()
        {
            return Err(Error::NotAllowed(format!("An admin took you out of {name}. Ask them for an invitation if you should be back.")));
        }
        let invited = self.invited(t, organization, &said.email, now)?;
        let used = invited.as_ref().map(|i| i.3.clone());
        let (role, everywhere, grants) = match invited {
            Some((role, everywhere, grants, _)) => given.map_or((role, everywhere, grants.clone()), |g| (g.0, g.1, grants)),
            None if rules.join => {
                let g = given.unwrap_or((rules.role, rules.everywhere));
                (g.0, g.1, Grants::new())
            }
            None => return Err(Error::NotAllowed(format!("You aren't in {name} yet. Ask an admin there to invite {}.", said.email))),
        };
        // whom the provider sends can come in any case, only not change anything without a seat
        let mut role = role;
        for less in [Role::Editor, Role::Viewer] {
            if !crate::plans::has_seat(t, organization, user, role, now)? {
                role = role.min(less);
            }
        }
        enter(t, organization, user, &Given { role, everywhere, grants: &grants }, None, now)?;
        if let Some(i) = used {
            // it was for the address that the provider tells, which can be another one than they have here
            t.execute("UPDATE invitations SET used = ?, used_by = ? WHERE id = ? AND used IS NULL", params![now, user, i])?;
            mail::take_back(t, &format!("invitation/{i}/"))?;
        }
        Ok(())
    }

    /// What somebody was invited to, with the id of the invitation.
    fn invited(&self, t: &Connection, organization: &str, email: &str, now: i64) -> Result<Option<(Role, Access, Grants, Id)>> {
        let q = "SELECT role, everywhere, grants, id FROM invitations WHERE organization = ? AND email = ? AND used IS NULL AND revoked IS NULL AND ends > ?";
        let found = t.query_row(q, params![organization, email, now], |r| Ok((read(r.get(0)?)?, read(r.get(1)?)?, r.get::<_, String>(2)?, r.get(3)?))).optional()?;
        found.map(|(r, e, g, i)| Ok((r, e, serde_json::from_str(&g)?, i))).transpose()
    }

    /// Notes what came of a trial. Whoever tried has to be there still, as an admin, in the same browser.
    fn note_trial(&self, organization: &str, user: &str, print: &str, said: &Heard) -> Result<()> {
        self.store.all(|t| {
            admin(t, organization, user)?;
            let mut problem = said.as_ref().err().cloned();
            if let Ok(s) = said
                && !is_own(t, organization, &s.email)?
            {
                problem = Some(format!("It works, but {} isn't an address at a domain of yours. Only people at your own domains get in, so show that the domain is yours first, in the settings.", s.email));
            }
            // whoever tries is a sample of how everybody is called
            let q = "SELECT subject FROM sso_people WHERE organization = ?1 AND user = COALESCE((SELECT m.user FROM members m JOIN users u ON u.id = m.user WHERE m.organization = ?1 AND u.email = ?2 COLLATE NOCASE LIMIT 1), ?3)";
            let called: Option<String> = match said {
                Ok(s) => t.query_row(q, params![organization, s.email, user], |r| r.get(0)).optional()?,
                Err(_) => None,
            };
            let anew = said.as_ref().is_ok_and(|s| called.is_some_and(|c| c != s.subject));
            let tried = Tried { anew, print: print.into(), time: self.now(), by: user.into(), said: said.as_ref().ok().map(|s| json!(s)), problem };
            request::note(|n| {
                (n.organization, n.action) = (Some(organization.into()), Some("sso.tried"));
                n.details.insert("worked".into(), json!(tried.problem.is_none()));
            });
            t.execute("UPDATE sso SET tried = ? WHERE organization = ?", params![serde_json::to_string(&tried)?, organization])?;
            Ok(())
        })
    }

    // -------------------------------------------------------------------- for admins

    /// All that an admin has to know of it.
    pub fn sso(&self, organization: &str, me: &Me) -> Result<Value> {
        let db = self.store.db();
        admin(&db, organization, &me.user)?;
        let x = row(&db, organization)?.unwrap_or_default();
        let provider = |p: &Provider| {
            let certificates: Vec<Value> = p.certificates.iter().filter_map(|c| saml::shown(c)).map(|c| {
                let used = x.certificate.as_ref() == Some(&c.print);
                let mut v = json!(c);
                v["used"] = json!(used);
                v
            }).collect();
            json!({ "entity": p.entity, "url": p.url, "metadataUrl": p.metadata_url, "email": p.email, "name": p.name, "groups": p.groups, "certificates": certificates })
        };
        let h = self.here(organization);
        let mut q = db.prepare_cached("SELECT u.id, u.name, u.email, m.role, u.issuer LIKE 'saml:%', p.last FROM members m JOIN users u ON u.id = m.user
            LEFT JOIN sso_people p ON p.organization = m.organization AND p.user = m.user WHERE m.organization = ? ORDER BY u.name COLLATE NOCASE, u.id")?;
        let domains = own_domains(&db, organization)?;
        let people: Vec<Value> = q.query_map([organization], |r| {
            let email: String = r.get(2)?;
            let own = domains.iter().any(|d| d == mail::domain_of(&email));
            Ok(json!({ "user": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "email": email, "role": r.get::<_, String>(3)?, "only": r.get::<_, bool>(4)?, "last": r.get::<_, Option<i64>>(5)?, "own": own }))
        })?.collect::<rusqlite::Result<_>>()?;
        let proven = db.query_row("SELECT 1 FROM proofs WHERE session = ? AND organization = ? AND ends > ?", params![me.session, organization, self.now()], |_| Ok(())).optional()?.is_some();
        let fits = x.next.as_ref().zip(x.tried.as_ref()).is_some_and(|(n, t)| t.print == print_of_provider(n));
        Ok(json!({
            "here": { "entity": h.entity, "answers": h.answers, "metadata": format!("{}/metadata", h.entity), "start": format!("{}/sign-in/saml/{organization}", self.config.address) },
            "now": x.now.as_ref().map(provider), "next": x.next.as_ref().map(provider), "tried": x.tried.filter(|_| fits), "active": x.active, "required": x.required, "recovery": x.recovery,
            "rules": x.rules, "domains": domains, "people": people, "proven": proven, "used": x.used, "looked": x.looked, "lookFailed": x.look_failed,
        }))
    }

    fn change_sso<T>(&self, organization: &str, user: &str, f: impl FnOnce(&Connection, Row) -> Result<T>) -> Result<T> {
        let done = self.store.all(|t| {
            admin(t, organization, user)?;
            people_only(t, user, "Only a person decides how people sign in.")?;
            t.execute("INSERT OR IGNORE INTO sso (organization) VALUES (?)", [organization])?;
            f(t, row(t, organization)?.unwrap_or_default())
        })?;
        self.hub.rights_changed(organization, None);
        Ok(done)
    }

    /// Prepares a provider, to be tried before anybody depends on it. What's in use stays as it is meanwhile.
    pub fn prepare_sso(&self, organization: &str, user: &str, n: &NewProvider) -> Result<()> {
        admin(&self.store.db(), organization, user)?;
        let mut p = match (&n.metadata, &n.metadata_url) {
            (Some(xml), _) if !xml.trim().is_empty() => saml::metadata(xml).map_err(Error::Bad)?,
            (_, Some(url)) if !url.trim().is_empty() => self.metadata_at(url)?,
            _ => Provider { entity: n.entity.clone(), url: n.url.clone(), certificates: n.certificates.clone(), ..Default::default() },
        };
        p.metadata_url = n.metadata_url.clone().map(|u| u.trim().to_string()).filter(|u| !u.is_empty());
        (p.email, p.name, p.groups) = (n.email.clone(), n.name.clone(), n.groups.clone());
        let p = saml::checked(p).map_err(Error::Bad)?;
        request::detail("provider", p.entity.clone());
        self.change_sso(organization, user, |t, _| {
            t.execute("UPDATE sso SET next = ?, tried = NULL WHERE organization = ?", params![serde_json::to_string(&p)?, organization])?;
            Ok(())
        })
    }

    pub fn forget_prepared(&self, organization: &str, user: &str) -> Result<()> {
        self.change_sso(organization, user, |t, _| {
            t.execute("UPDATE sso SET next = NULL, tried = NULL WHERE organization = ?", [organization])?;
            Ok(())
        })
    }

    /// Uses what was prepared from now on, once it was shown to work.
    pub fn use_prepared(&self, organization: &str, me: &Me) -> Result<()> {
        self.change_sso(organization, &me.user, |t, x| {
            let next = x.next.ok_or_else(|| Error::Conflict("Nothing is prepared.".into()))?;
            let anew = x.tried.as_ref().is_some_and(|t| t.anew);
            let fine = x.tried.is_some_and(|t| t.problem.is_none() && t.print == print_of_provider(&next) && self.now() - t.time < TRIED);
            if !fine {
                return Err(Error::Conflict("Try it first. It's only used once somebody got through with it, so that nobody is locked out.".into()));
            }
            let another = x.now.as_ref().is_some_and(|n| n.entity != next.entity);
            if another || anew {
                // it calls people something else, so they're found by their address once more
                t.execute("DELETE FROM sso_people WHERE organization = ?", [organization])?;
            }
            if another {
                // what the one before said isn't worth anything any more. Whoever does this got through with the new one just now
                t.execute("DELETE FROM proofs WHERE organization = ? AND session <> ?", params![organization, me.session])?;
            }
            request::detail("provider", next.entity.clone());
            t.execute("UPDATE sso SET now = next, next = NULL, tried = NULL, active = 1, certificate = NULL, looked = ?, look_failed = NULL WHERE organization = ?", params![self.now(), organization])?;
            Ok(())
        })
    }

    /// Adds a certificate next to those that are there, so that the provider can change to it at any time.
    pub fn add_certificate(&self, organization: &str, user: &str, pem: &str) -> Result<()> {
        let c = saml::tidy(pem).map_err(Error::Bad)?;
        self.change_sso(organization, user, |t, x| {
            let mut p = x.now.ok_or_else(|| Error::Conflict("There's no provider yet.".into()))?;
            if p.certificates.contains(&c) {
                return Err(Error::Conflict("This certificate is there already.".into()));
            }
            p.certificates.push(c);
            keep_provider(t, organization, p)
        })
    }

    pub fn remove_certificate(&self, organization: &str, user: &str, print: &str) -> Result<()> {
        self.change_sso(organization, user, |t, x| {
            let mut p = x.now.ok_or(Error::NotFound)?;
            let n = p.certificates.len();
            p.certificates.retain(|c| saml::print(c) != print);
            if p.certificates.len() == n {
                return Err(Error::NotFound);
            }
            if x.certificate.as_deref() == Some(print) || p.certificates.is_empty() {
                return Err(Error::Conflict("The provider still signs with this one. Without it nobody could sign in. Remove it once somebody came in with the new one.".into()));
            }
            keep_provider(t, organization, p)
        })
    }

    /// Changes what becomes of people, and whether they have to come this way.
    pub fn change_rules(&self, organization: &str, me: &Me, c: &Changed) -> Result<()> {
        self.change_sso(organization, &me.user, |t, x| {
            if let Some(r) = &c.rules {
                r.checked()?;
                t.execute("UPDATE sso SET rules = ? WHERE organization = ?", params![serde_json::to_string(r)?, organization])?;
            }
            let active = c.active.unwrap_or(x.active);
            let required = c.required.unwrap_or(x.required);
            if c.active == Some(true) && x.now.is_none() {
                return Err(Error::Conflict("Prepare a provider first, and try it.".into()));
            }
            if !active && required {
                return Err(Error::Conflict("Single sign-on is needed to get in at the moment. Change that first.".into()));
            }
            if !active && settings_of(t, organization)?.links_sso {
                return Err(Error::Conflict("Links need it at the moment. Change that first, in the settings.".into()));
            }
            for (k, was, is) in [("active", x.active, active), ("required", x.required, required)] {
                if was != is {
                    request::detail(k, is);
                }
            }
            if let Some(r) = c.rules.as_ref().filter(|r| **r != x.rules) {
                request::detail("rules", json!(r));
            }
            if let Some(l) = &c.recovery {
                request::detail("recovery", json!(l));
                t.execute("UPDATE sso SET recovery = ? WHERE organization = ?", params![serde_json::to_string(l)?, organization])?;
            }
            t.execute("UPDATE sso SET active = ?, required = ? WHERE organization = ?", params![active, required, organization])?;
            if required && (c.recovery.is_some() || !x.required) {
                let recovery = row(t, organization)?.unwrap_or_default().recovery;
                if recovery.is_empty() {
                    return Err(Error::Conflict("Choose an admin who still gets in if single sign-on fails.".into()));
                }
                for r in &recovery {
                    if !is_recovery(t, organization, r)? {
                        return Err(Error::Conflict("Only an admin who can also sign in without single sign-on is of use if it fails.".into()));
                    }
                }
            }
            if required && !x.required {
                // whoever turns it on has shown just now that it works
                let q = "SELECT 1 FROM proofs WHERE session = ? AND organization = ? AND ends > ?";
                t.query_row(q, params![me.session, organization, self.now()], |_| Ok(())).optional()?.ok_or_else(|| Error::Conflict("Sign in with single sign-on yourself first. Then it's sure that it works.".into()))?;
            }
            if !active && x.active {
                let q = "SELECT EXISTS (SELECT 1 FROM members m JOIN users u ON u.id = m.user WHERE m.organization = ? AND m.role = 'admin' AND u.issuer NOT LIKE 'saml:%')";
                if !t.query_row(q, [organization], |r| r.get::<_, bool>(0))? {
                    return Err(Error::Conflict("No admin could get in after that. Make somebody one first who can also sign in without it.".into()));
                }
                t.execute("DELETE FROM proofs WHERE organization = ?", [organization])?;
            }
            Ok(())
        })
    }

    /// Forgets which account at the provider somebody has, for when that's another one now.
    pub fn forget_person(&self, organization: &str, by: &str, user: &str) -> Result<()> {
        self.change_sso(organization, by, |t, _| {
            let q = "DELETE FROM sso_people WHERE organization = ? AND user = ?";
            if t.execute(q, [organization, user])? == 0 {
                return Err(Error::NotFound);
            }
            t.execute("DELETE FROM proofs WHERE organization = ? AND session IN (SELECT id FROM sessions WHERE user = ?)", [organization, user])?;
            Ok(())
        })
    }

    /// Lets everybody in again without it, for whoever runs the server, if nobody else can.
    pub fn lift_sso(&self, organization: &str) -> Result<()> {
        self.store.all(|t| {
            if t.execute("UPDATE sso SET required = 0 WHERE organization = ? AND required <> 0", [organization])? == 0 {
                return Err(Error::Conflict("Single sign-on isn't needed to get into this organization, or there's no such organization.".into()));
            }
            audit::by_server(t, organization, "sso.requirement-lifted", json!({}), self.now())
        })
    }

    /// Makes somebody an admin who's in an organization already, for whoever runs the server, if there's none who gets in.
    pub fn make_admin(&self, organization: &str, email: &str) -> Result<()> {
        self.store.all(|t| {
            let q = "UPDATE members SET role = 'admin' WHERE organization = ?1 AND user IN (SELECT id FROM users WHERE email = ?2 COLLATE NOCASE) RETURNING user";
            let all: Vec<Id> = t.prepare(q)?.query_map([organization, email], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
            if all.is_empty() {
                return Err(Error::Conflict(format!("Nobody with the address {email} is in this organization, or there's no such organization.")));
            }
            audit::by_server(t, organization, "member.changed", json!({ "role": "admin", "people": all }), self.now())
        })
    }

    // --------------------------------------------------------------------- by itself

    fn metadata_at(&self, url: &str) -> Result<Provider> {
        let handle = tokio::runtime::Handle::try_current().map_err(|e| Error::Broken(e.to_string()))?;
        let u = self.config.outside.may_be(url)?;
        let text = handle.block_on(self.config.outside.get(u.as_str(), saml::LONGEST)).map_err(|r| Error::Bad(format!("The metadata couldn't be loaded from there ({}).", r.word())))?;
        saml::metadata(&text).map_err(Error::Bad)
    }

    /// Looks once a day what providers sign with now, where it's known where they say that. So a new certificate is there before it's used.
    pub fn look_at_providers(&self) -> Result<usize> {
        let now = self.now();
        let due: Vec<Id> = {
            let db = self.store.db();
            let q = "SELECT organization FROM sso WHERE active <> 0 AND now ->> 'metadataUrl' IS NOT NULL AND COALESCE(looked, 0) <= ? LIMIT 20";
            db.prepare_cached(q)?.query_map([now - DAY], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?
        };
        for o in &due {
            let Some((p, _)) = in_use(&self.store.db(), o)? else { continue };
            let found = self.metadata_at(p.metadata_url.as_deref().unwrap_or_default());
            self.store.all(|t| {
                let Some((mut now_p, x)) = in_use(t, o)?.filter(|n| n.0 == p) else { return Ok(()) };
                let failed = match found {
                    Ok(f) if f.entity == now_p.entity => {
                        let was = now_p.certificates.clone();
                        now_p.url = f.url;
                        // the one that's still used stays, whatever is said there
                        now_p.certificates.retain(|c| f.certificates.contains(c) || x.certificate == Some(saml::print(c)));
                        now_p.certificates.extend(f.certificates.iter().filter(|c| !was.contains(c)).cloned());
                        now_p.certificates.truncate(saml::CERTIFICATES);
                        if now_p != p {
                            let l: Vec<String> = now_p.certificates.iter().map(|c| saml::print(c)).collect();
                            keep_provider(t, o, now_p)?;
                            audit::by_server(t, o, "sso.certificates-changed", json!({ "certificates": l }), now)?;
                        }
                        None
                    }
                    Ok(_) => Some("It's about another provider now.".to_string()),
                    Err(e) => Some(e.to_string()),
                };
                t.execute("UPDATE sso SET looked = ?, look_failed = ? WHERE organization = ?", params![now, failed, o])?;
                Ok(())
            })?;
        }
        Ok(due.len())
    }

    /// Writes to admins when what their provider signs with ends soon, and there's nothing after it.
    pub fn tell_of_certificates(&self) -> Result<usize> {
        if !self.has_mail() {
            return Ok(0);
        }
        let now = self.now();
        self.store.all(|t| {
            let all: Vec<Id> = t.prepare_cached("SELECT organization FROM sso WHERE active <> 0")?.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
            let mut n = 0;
            for o in all {
                let Some((p, _)) = in_use(t, &o)? else { continue };
                let Some(last) = p.certificates.iter().filter_map(|c| saml::shown(c)).max_by_key(|c| c.ends) else { continue };
                let Some(days) = TELL.iter().rfind(|d| last.ends - now < **d * DAY) else { continue };
                let name = mail::name(&organization_name(t, &o)?);
                let day = chrono::DateTime::from_timestamp_millis(last.ends).unwrap_or_default().format("%Y-%m-%d");
                let text = format!("The certificate that the identity provider of {name} signs with ends on {day}. People still get in after that, but it's time for a new one.\n\nMake one at your provider and add it here before the provider uses it:\n\n{}/o/{o}/sign-in\n\nYou're told because you're an admin there.\n", self.config.address);
                let mut q = t.prepare_cached("SELECT u.id, u.email FROM members m JOIN users u ON u.id = m.user WHERE m.organization = ? AND m.role = 'admin'")?;
                for a in q.query_map([&o], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
                    let (user, to) = a?;
                    mail::put(t, &format!("sso/{o}/{}/{days}/{user}", last.print), &Mail { to, subject: format!("The certificate for signing in to {name} ends soon"), text: text.clone() }, now)?;
                    n += 1;
                }
            }
            Ok(n)
        })
    }
}

impl Rules {
    fn checked(&self) -> Result<()> {
        if !(1..=30).contains(&self.days) {
            return Err(Error::Bad("People have to sign in again after 1 to 30 days.".into()));
        }
        if self.role == Role::Admin {
            return Err(Error::Bad("Nobody becomes an admin only by being known. Choose a group for that.".into()));
        }
        if self.groups.len() > 50 || self.groups.iter().any(|g| g.group.trim().is_empty() || g.group.len() > 500) {
            return Err(Error::Bad("There can be 50 groups at most, and each needs its name.".into()));
        }
        Ok(())
    }

    /// What somebody gets by their groups: the most that any of these gives. Nothing if groups don't matter.
    fn given(&self, groups: &[String]) -> Option<(Role, Access)> {
        if self.groups.is_empty() {
            return None;
        }
        let mine = self.groups.iter().filter(|g| groups.iter().any(|m| m.trim() == g.group.trim())).map(|g| (g.role, g.everywhere)).max();
        Some(mine.unwrap_or((self.role, self.everywhere)))
    }
}

fn print_of_provider(p: &Provider) -> String {
    print_of(&serde_json::to_string(p).unwrap_or_default())
}

fn keep_provider(t: &Connection, organization: &str, p: Provider) -> Result<()> {
    let p = saml::checked(p).map_err(Error::Bad)?;
    t.execute("UPDATE sso SET now = ? WHERE organization = ?", params![serde_json::to_string(&p)?, organization])?;
    Ok(())
}

// -------------------------------------------------------------------------- over HTTP

/// What a provider should be: by its metadata, by where that is, or one by one.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct NewProvider {
    metadata: Option<String>,
    metadata_url: Option<String>,
    entity: String,
    url: String,
    certificates: Vec<String>,
    email: Option<String>,
    name: Option<String>,
    groups: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct Changed {
    rules: Option<Rules>,
    active: Option<bool>,
    required: Option<bool>,
    /// The admins who also get in without it.
    recovery: Option<Vec<Id>>,
}

/// For the page of an organization.
pub fn api_routes() -> Router<App> {
    Router::new()
        .route("/organizations/{o}/sso", get(look).merge(patch(change)))
        .route("/organizations/{o}/sso/next", put(prepare).delete(forget))
        .route("/organizations/{o}/sso/use", post(use_it))
        .route("/organizations/{o}/sso/certificates", post(add_certificate))
        .route("/organizations/{o}/sso/certificates/{c}", delete(remove_certificate))
        .route("/organizations/{o}/sso/people/{u}", delete(forget_person))
}

/// For browsers that sign in, and for providers.
pub fn routes() -> Router<App> {
    Router::new()
        .route("/sign-in/sso", get(by_address))
        .route("/sign-in/saml/{o}", get(begin))
        .route("/sign-in/saml/back", get(back))
        .route("/saml/{o}", get(metadata))
        .route("/saml/{o}/metadata", get(metadata))
        .route("/saml/{o}/acs", post(acs).layer(DefaultBodyLimit::max(4 << 20)))
}

async fn look(State(s): State<App>, Who(me): Who, Path(o): Path<String>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || Ok(Json(s.sso(&o, &me)?))).await
}

async fn change(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Json(c): Json<Changed>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || {
        s.change_rules(&o, &me, &c)?;
        Ok(Json(s.sso(&o, &me)?))
    }).await
}

async fn prepare(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Json(n): Json<NewProvider>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || {
        s.prepare_sso(&o, &me.user, &n)?;
        Ok(Json(s.sso(&o, &me)?))
    }).await
}

async fn forget(State(s): State<App>, Who(me): Who, Path(o): Path<String>) -> Result<StatusCode> {
    let o = checked(&o)?;
    apart(move || s.forget_prepared(&o, &me.user)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn use_it(State(s): State<App>, Who(me): Who, Path(o): Path<String>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || {
        s.use_prepared(&o, &me)?;
        Ok(Json(s.sso(&o, &me)?))
    }).await
}

#[derive(Deserialize)]
struct Certificate {
    certificate: String,
}

async fn add_certificate(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Json(c): Json<Certificate>) -> Result<StatusCode> {
    let o = checked(&o)?;
    apart(move || s.add_certificate(&o, &me.user, &c.certificate)).await?;
    Ok(StatusCode::CREATED)
}

async fn remove_certificate(State(s): State<App>, Who(me): Who, Path((o, c)): Path<(String, String)>) -> Result<StatusCode> {
    let (o, c) = (checked(&o)?, checked(&c)?);
    apart(move || s.remove_certificate(&o, &me.user, &c)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn forget_person(State(s): State<App>, Who(me): Who, Path((o, u)): Path<(String, String)>) -> Result<StatusCode> {
    let (o, u) = (checked(&o)?, checked(&u)?);
    apart(move || s.forget_person(&o, &me.user, &u)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn metadata(State(s): State<App>, Path(o): Path<String>) -> Result<Response> {
    let here = s.here(&checked(&o)?);
    Ok(([(header::CONTENT_TYPE, "application/samlmetadata+xml; charset=utf-8"), (header::CACHE_CONTROL, "no-cache")], here.metadata()).into_response())
}

/// Finds the organization by an address, and goes on there. What came along for signing in goes with it.
async fn by_address(State(s): State<App>, Query(mut q): Query<Asking>) -> Result<Response> {
    let email = q.remove("email").unwrap_or_default().trim().to_lowercase();
    let o = apart(move || {
        let q = "SELECT d.organization FROM domains d JOIN sso x ON x.organization = d.organization AND x.active <> 0 WHERE d.domain = ? AND d.proven IS NOT NULL ORDER BY x.required DESC, d.created LIMIT 1";
        let found: Option<Id> = s.store.db().query_row(q, [mail::domain_of(&email)], |r| r.get(0)).optional()?;
        found.ok_or_else(|| Error::Conflict("There's no single sign-on here for this address. Look whether it's the one you have at work, or sign in the other way.".into()))
    }).await?;
    let rest = serde_urlencoded::to_string(&q).unwrap_or_default();
    Ok(Redirect::to(&format!("/sign-in/saml/{o}{}{rest}", if rest.is_empty() { "" } else { "?" })).into_response())
}

/// To a page of this server, and nowhere else.
pub(crate) fn only_here(next: &str) -> &str {
    // browsers leave out some characters, which would make another address of it
    if next.starts_with('/') && !next.starts_with("//") && next.bytes().all(|b| b.is_ascii_graphic() && b != b'\\') { next } else { "/" }
}

async fn begin(State(s): State<App>, headers: HeaderMap, Path(o): Path<String>, Query(q): Query<Asking>) -> Result<Response> {
    let o = checked(&o)?;
    let (app, anew) = (crate::api::waiting(&q)?, q.contains_key("other"));
    let next = only_here(q.get("next").map_or("/", |n| n.as_str())).to_string();
    let tries = q.contains_key("try");
    let t = s.clone();
    let (to, relay) = apart(move || {
        if tries {
            let me = t.whose(&headers)?;
            crate::api::is_asking(&me);
            admin(&t.store.db(), &o, &me.user)?;
            let p = row(&t.store.db(), &o)?.and_then(|r| r.next).ok_or_else(|| Error::Conflict("Nothing is prepared.".into()))?;
            let goal = Goal::Try { user: me.user, session: me.session, print: print_of_provider(&p) };
            return t.set_out(&o, p, goal, false);
        }
        // that there's such an organization isn't told
        let (p, _) = in_use(&t.store.db(), &o)?.ok_or_else(|| Error::Conflict("There's no single sign-on here. Sign in the other way.".into()))?;
        t.set_out(&o, p, Goal::Here { next, app }, anew)
    }).await?;
    Ok(leaving(&s, &to, &relay))
}

fn leaving(s: &App, to: &str, relay: &str) -> Response {
    let mut r = Redirect::to(to).into_response();
    r.headers_mut().append(header::SET_COOKIE, set_cookie(s, STATE, relay, PATIENCE / 1000));
    r
}

/// Has somebody say who they are, to see what a link shows.
pub(crate) async fn for_link(s: App, organization: Id, token: String) -> Result<Response> {
    let t = s.clone();
    let (to, relay) = apart(move || {
        let (p, _) = in_use(&t.store.db(), &organization)?.ok_or(Error::NotFound)?;
        t.set_out(&organization, p, Goal::Link { token }, false)
    }).await?;
    Ok(leaving(&s, &to, &relay))
}

/// The session for a link that somebody came back for.
pub(crate) fn fetch(s: &Service, code: &str) -> Result<String> {
    let found = held(&s.flows.fetched).remove(&print_of(code));
    found.filter(|f| s.now() - f.1 < GOING_ON).map(|f| f.0).ok_or_else(too_late)
}

#[derive(Deserialize)]
struct Answered {
    #[serde(rename = "SAMLResponse")]
    response: String,
    #[serde(rename = "RelayState", default)]
    relay: String,
}

/// Where providers have browsers bring their answer. A cookie isn't sent along with that, so it goes on at a page of this server, where it is.
async fn acs(State(s): State<App>, Path(o): Path<String>, Form(f): Form<Answered>) -> Result<Response> {
    let o = checked(&o)?;
    let to = apart(move || s.answered(&o, &f.response, &f.relay)).await?;
    Ok(Redirect::to(&to).into_response())
}

async fn back(State(s): State<App>, headers: HeaderMap, Query(q): Query<Asking>) -> Result<Response> {
    let (brought, device) = (cookie(&headers, STATE), crate::api::device_of(&headers));
    let code = q.get("code").cloned().unwrap_or_default();
    let t = s.clone();
    let (to, token) = apart(move || {
        let found = held(&t.flows.arrived).remove(&print_of(&code)).filter(|a| t.now() - a.time < GOING_ON);
        let Arrived { state, begun, said, .. } = found.ok_or_else(too_late)?;
        if brought.as_deref() != Some(state.as_str()) {
            return Err(Error::Conflict("This browser didn't begin to sign in. Try it once more.".into()));
        }
        let o = begun.organization;
        match begun.goal {
            Goal::Try { user, session, print } => {
                let me = t.whose(&headers)?;
                if (&me.user, &me.session) != (&user, &session) {
                    return Err(Error::SignIn);
                }
                crate::api::is_asking(&me);
                t.note_trial(&o, &user, &print, &said)?;
                Ok((format!("/o/{o}/sign-in"), None))
            }
            Goal::Link { token } => {
                let said = refused(&t, &o, said)?;
                let board = crate::boards::links::is_one(&t, &token)?;
                let enter = if board { crate::boards::links::enter_as } else { crate::links::enter_as };
                let session = enter(&t, &token, &said.email, said.ends).map_err(|e| audit::refused(&t, &o, &said.email, e))?;
                let code = secret();
                let mut all = held(&t.flows.fetched);
                all.retain(|_, f| t.now() - f.1 < GOING_ON);
                all.insert(print_of(&code), (session, t.now()));
                Ok((format!("/{}/{token}#sso={code}", if board { "board" } else { "view" }), None))
            }
            Goal::Here { next, app } => {
                let said = refused(&t, &o, said)?;
                let (user, proof) = t.known_by_provider(&o, &said).map_err(|e| audit::refused(&t, &o, &said.email, e))?;
                if let Some(app) = app {
                    return Ok((t.hand_over(user, app, Some(proof)), None));
                }
                // somebody who's here already goes on with the same session, which is then good for this too
                let here = cookie(&headers, COOKIE).and_then(|c| t.who_has(&c, true).ok()).filter(|m| m.user == user);
                let token = match here {
                    Some(me) => {
                        t.prove(&me, &proof)?;
                        None
                    }
                    None => Some(t.add_proven_session(&user, &device, &proof)?),
                };
                Ok((next, token))
            }
        }
    }).await?;
    let mut r = Redirect::to(&to).into_response();
    r.headers_mut().append(header::SET_COOKIE, set_cookie(&s, STATE, "", 0));
    if let Some(t) = token {
        r.headers_mut().append(header::SET_COOKIE, set_cookie(&s, COOKIE, &t, 30 * 24 * 60 * 60));
    }
    Ok(r)
}

/// What the provider said, or why that's nothing, which is also in the log then.
fn refused(s: &Service, organization: &str, said: Heard) -> Result<Said> {
    said.map_err(|m| audit::refused(s, organization, "", Error::NotAllowed(m)))
}
