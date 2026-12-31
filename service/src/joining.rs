//! Joining by the address one has at work (C07). An organization shows that a domain is its own by putting a record into the DNS,
//! which only whoever runs the domain can. After that, people with a confirmed address at exactly this domain can join, or ask to.

use crate::api::{App, apart};
use crate::asked::Who;
use crate::error::{Error, Result, checked};
use crate::identity::Me;
use crate::invites::{DAY, Given, Grants, are_here, enter, organization_name};
use crate::mail::{self, Mail};
use crate::orgs::{admin, read, word};
use crate::policy::{Access, Role};
use crate::sql::{Connection, OptionalExtension, params};
use crate::{Service, new_id, request, secret};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use excalidraw_rs::architecture::Id;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Admins are told of somebody who asks at once, and again after these. Then no more.
const REMIND: [i64; 3] = [0, 3 * DAY, 10 * DAY];
/// However many ask, admins don't get more than one mail in this time.
const QUIET: i64 = DAY;
/// Whoever was turned down can ask again after this.
const ONCE_MORE: i64 = 30 * DAY;
/// How often it's looked at whether a record is still there, and how long it can be missing.
const LOOK: i64 = 7 * DAY;
const PATIENCE: i64 = 3 * DAY;

/// Hosts of mail that anybody can have an address at. Nobody can prove that one of these is theirs, but some would try.
const PUBLIC: [&str; 72] = [
    "gmail.com", "googlemail.com", "outlook.com", "outlook.de", "outlook.fr", "hotmail.com", "hotmail.co.uk", "hotmail.de", "hotmail.fr", "hotmail.it",
    "live.com", "live.co.uk", "live.de", "live.nl", "msn.com", "yahoo.com", "yahoo.co.uk", "yahoo.co.in", "yahoo.co.jp", "yahoo.de", "yahoo.fr",
    "yahoo.in", "yahoo.it", "ymail.com", "rocketmail.com", "aol.com", "icloud.com", "me.com", "mac.com", "proton.me", "protonmail.com", "pm.me",
    "gmx.com", "gmx.net", "gmx.de", "gmx.at", "gmx.ch", "web.de", "t-online.de", "freenet.de", "mail.com", "email.com", "zoho.com", "zohomail.com",
    "fastmail.com", "fastmail.fm", "hey.com", "tutanota.com", "tuta.com", "tuta.io", "posteo.de", "mailbox.org", "mail.ru", "yandex.ru", "yandex.com",
    "qq.com", "163.com", "126.com", "sina.com", "naver.com", "daum.net", "hanmail.net", "rediffmail.com", "orange.fr", "wanadoo.fr", "free.fr",
    "laposte.net", "libero.it", "comcast.net", "verizon.net", "bigpond.com", "mailinator.com",
];

/// Where it's looked up what a domain says of itself.
pub trait Dns: Send + Sync + std::fmt::Debug {
    /// The TXT records of a name. None at all is an answer too, and something else than not getting one.
    fn txt(&self, name: &str) -> std::result::Result<Vec<String>, String>;
}

/// As this computer looks up everything else.
#[derive(Debug)]
pub struct System;

impl Dns for System {
    fn txt(&self, name: &str) -> std::result::Result<Vec<String>, String> {
        use hickory_resolver::proto::rr::RData;
        let handle = tokio::runtime::Handle::try_current().map_err(|e| e.to_string())?;
        // with the dot at the end it's never looked for within the domain of this computer
        let name = format!("{name}.");
        handle.block_on(async move {
            let r = hickory_resolver::TokioResolver::builder_tokio().and_then(|b| b.build()).map_err(|e| e.to_string())?;
            match r.txt_lookup(name).await {
                Ok(l) => Ok(l.answers().iter().filter_map(|r| match &r.data {
                    RData::TXT(t) => Some(t.txt_data.iter().map(|p| String::from_utf8_lossy(p)).collect::<String>()),
                    _ => None,
                }).collect()),
                Err(e) if e.is_no_records_found() || e.is_nx_domain() => Ok(vec![]),
                Err(e) => Err(e.to_string()),
            }
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    /// Whoever has an address there is in as soon as they want to.
    Join,
    /// They ask, and an admin decides.
    Ask,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Domain {
    pub id: Id,
    pub domain: String,
    pub mode: Mode,
    /// What whoever comes this way may do.
    pub role: Role,
    pub everywhere: Access,
    /// Since when it's proven. Nobody joins before that.
    pub proven: Option<i64>,
    /// When it was looked at last.
    pub checked: Option<i64>,
    /// Since when the record isn't there any more, if it was once.
    pub missing: Option<i64>,
    /// The record that shows it: its name, and what's in it.
    pub record: String,
    pub value: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JoinRequest {
    pub id: Id,
    pub name: String,
    pub email: String,
    /// What they wrote with it.
    pub words: String,
    pub created: i64,
    pub settled: Option<i64>,
    /// `accepted` or `declined`, once it's settled.
    pub outcome: String,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Joinable {
    pub organization: Id,
    pub name: String,
    pub mode: Mode,
    /// `open`, `asked` or `declined`.
    pub state: &'static str,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub reason: String,
}

/// A domain as it's kept. Only as it's in the DNS, so that one that only looks like another never passes for it.
pub(crate) fn domain(s: &str) -> Result<String> {
    let s = s.trim().trim_start_matches('@').trim_end_matches('.').to_lowercase();
    if !s.is_ascii() {
        return Err(Error::Bad("Write the domain as it's in the DNS, which begins with xn-- if it has other letters than a to z.".into()));
    }
    let label = |l: &str| !l.is_empty() && l.len() <= 63 && !l.starts_with('-') && !l.ends_with('-') && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    let last = s.rsplit('.').next().unwrap_or_default();
    if s.len() > 200 || !s.contains('.') || !s.split('.').all(label) || last.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error::Bad("This isn't a domain. It's what's behind the @ of your addresses, such as example.com.".into()));
    }
    if PUBLIC.contains(&s.as_str()) {
        return Err(Error::Bad(format!("Anybody can have an address at {s}, so it can't be the domain of an organization.")));
    }
    Ok(s)
}

/// Domains of people from outside. Nobody has to show that these are theirs, as all they get is what a link shows.
pub(crate) fn guests(l: &[String]) -> Result<Vec<String>> {
    if l.len() > 100 {
        return Err(Error::Bad("There can be 100 domains at most.".into()));
    }
    let mut out: Vec<String> = l.iter().filter(|d| !d.trim().is_empty()).map(|d| domain(d)).collect::<Result<_>>()?;
    out.sort();
    out.dedup();
    Ok(out)
}

pub(crate) fn record_of(domain: &str) -> String {
    format!("_excalipanel.{domain}")
}

pub(crate) fn value_of(word: &str) -> String {
    format!("excalipanel={word}")
}

const DOMAIN: &str = "SELECT id, domain, mode, role, everywhere, proven, checked, missing, word FROM domains";

fn read_domain(r: &crate::sql::Row) -> rusqlite::Result<Domain> {
    let domain: String = r.get(1)?;
    Ok(Domain {
        id: r.get(0)?, mode: read(r.get(2)?)?, role: read(r.get(3)?)?, everywhere: read(r.get(4)?)?, proven: r.get(5)?, checked: r.get(6)?, missing: r.get(7)?,
        record: record_of(&domain), value: value_of(&r.get::<_, String>(8)?), domain,
    })
}

/// How somebody can get in by their address, if they can: the strictest of what fits.
fn way_in(t: &Connection, organization: &str, me: &Me) -> Result<(Mode, Role, Access)> {
    let email: String = t.query_row("SELECT email FROM users WHERE id = ?", [&me.user], |r| r.get(0))?;
    let q = "SELECT mode, role, everywhere FROM domains WHERE organization = ? AND domain = ? AND proven IS NOT NULL";
    let found = t.query_row(q, params![organization, mail::domain_of(&email)], |r| Ok((read::<Mode>(r.get(0)?)?, read(r.get(1)?)?, read(r.get(2)?)?))).optional()?;
    // that there's such an organization isn't told to others
    let (mode, role, everywhere) = found.ok_or(Error::NotFound)?;
    let q = "SELECT 1 FROM removed WHERE organization = ? AND (user = ? OR email = ?)";
    let was_removed = t.query_row(q, params![organization, me.user, email], |_| Ok(())).optional()?.is_some();
    Ok((if was_removed { Mode::Ask } else { mode }, role, everywhere))
}

impl Service {
    pub fn domains(&self, organization: &str, user: &str) -> Result<Vec<Domain>> {
        let db = self.store.db();
        admin(&db, organization, user)?;
        let mut q = db.prepare_cached(&format!("{DOMAIN} WHERE organization = ? ORDER BY domain"))?;
        let rows = q.query_map([organization], read_domain)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    fn one_domain(t: &Connection, organization: &str, id: &str) -> Result<Domain> {
        t.query_row(&format!("{DOMAIN} WHERE organization = ? AND id = ?"), params![organization, id], read_domain).optional()?.ok_or(Error::NotFound)
    }

    /// Says that a domain is the organization's. It counts for nothing until that's shown.
    pub fn add_domain(&self, organization: &str, user: &str, name: &str) -> Result<Domain> {
        self.store.all(|t| {
            admin(t, organization, user)?;
            let name = domain(name)?;
            let n: i64 = t.query_row("SELECT count(*) FROM domains WHERE organization = ?", [organization], |r| r.get(0))?;
            if n >= 20 {
                return Err(Error::Conflict("An organization can have 20 domains.".into()));
            }
            let id = new_id();
            let new = t.execute(
                "INSERT OR IGNORE INTO domains (id, organization, domain, word, mode, role, everywhere, created) VALUES (?, ?, ?, ?, 'ask', 'viewer', 'view', ?)",
                params![id, organization, name, secret(), self.now()],
            )?;
            if new == 0 {
                return Err(Error::Conflict(format!("{name} is in the list already.")));
            }
            Self::one_domain(t, organization, &id)
        })
    }

    pub fn change_domain(&self, organization: &str, user: &str, id: &str, mode: Option<Mode>, role: Option<Role>, everywhere: Option<Access>) -> Result<Domain> {
        self.store.all(|t| {
            admin(t, organization, user)?;
            let d = Self::one_domain(t, organization, id)?;
            let role = role.unwrap_or(d.role);
            if role == Role::Admin {
                return Err(Error::Bad("Nobody becomes an admin by their address.".into()));
            }
            t.execute(
                "UPDATE domains SET mode = ?, role = ?, everywhere = ? WHERE id = ?",
                params![word(mode.unwrap_or(d.mode)), word(role), word(everywhere.unwrap_or(d.everywhere)), id],
            )?;
            Self::one_domain(t, organization, id)
        })
    }

    pub fn delete_domain(&self, organization: &str, user: &str, id: &str) -> Result<()> {
        self.store.all(|t| {
            admin(t, organization, user)?;
            Self::one_domain(t, organization, id)?;
            t.execute("DELETE FROM domains WHERE id = ?", [id])?;
            let left: i64 = t.query_row("SELECT count(*) FROM domains WHERE organization = ? AND proven IS NOT NULL", [organization], |r| r.get(0))?;
            if left == 0 && crate::sso::is_active(t, organization)? {
                return Err(Error::Conflict("Single sign-on only lets people in who have an address at a domain of yours, and this is the last one. Turn it off first.".into()));
            }
            Ok(())
        })
    }

    /// Looks whether the record is there. Nothing waits for that but whoever asks.
    pub fn check_domain(&self, organization: &str, user: &str, id: &str) -> Result<Domain> {
        let d = {
            let db = self.store.db();
            admin(&db, organization, user)?;
            Self::one_domain(&db, organization, id)?
        };
        let found = self.config.dns.txt(&d.record).map_err(|e| {
            eprintln!("looking up {}: {e}", d.record);
            Error::Conflict("The DNS didn't answer. Try it again in a while.".into())
        })?;
        self.store.all(|t| {
            admin(t, organization, user)?;
            self.note_domain(t, &d, &found)?;
            Self::one_domain(t, organization, id)
        })
    }

    fn note_domain(&self, t: &Connection, d: &Domain, found: &[String]) -> Result<()> {
        let now = self.now();
        // it may have been taken out of the list and put back meanwhile, with another word
        let same = "id = ? AND word = ?";
        let word = d.value.strip_prefix("excalipanel=").unwrap_or_default();
        if found.iter().any(|f| f.trim() == d.value) {
            t.execute(&format!("UPDATE domains SET proven = coalesce(proven, ?), checked = ?, missing = NULL WHERE {same}"), params![now, now, d.id, word])?;
        } else if d.proven.is_some() && d.missing.is_none_or(|m| now - m < PATIENCE) {
            t.execute(&format!("UPDATE domains SET checked = ?, missing = coalesce(missing, ?) WHERE {same}"), params![now, now, d.id, word])?;
        } else {
            // somebody else may have the domain by now
            t.execute(&format!("UPDATE domains SET checked = ?, proven = NULL, missing = NULL WHERE {same}"), params![now, d.id, word])?;
        }
        Ok(())
    }

    /// Looks again at domains that were proven a while ago, as they can become somebody else's. Gives how many it looked at. One that
    /// people come in by goes on being looked for once it's lost, as there may be nobody left who could ask for that.
    pub fn look_at_domains(&self) -> Result<usize> {
        let now = self.now();
        let due: Vec<Domain> = {
            let db = self.store.db();
            let mut q = db.prepare_cached(&format!("{DOMAIN} WHERE proven IS NOT NULL AND checked < ?1 - CASE WHEN missing IS NULL THEN ?2 ELSE ?3 END
                OR proven IS NULL AND checked < ?1 - ?3 AND EXISTS (SELECT 1 FROM sso s WHERE s.organization = domains.organization AND s.active <> 0) LIMIT 20"))?;
            q.query_map(params![now, LOOK, DAY], read_domain)?.collect::<rusqlite::Result<_>>()?
        };
        for d in &due {
            match self.config.dns.txt(&d.record) {
                Ok(found) => self.store.all(|t| self.note_domain(t, d, &found))?,
                Err(e) => {
                    // no answer says nothing about the domain. It's tried again tomorrow
                    eprintln!("looking up {}: {e}", d.record);
                    self.store.db().execute("UPDATE domains SET checked = ? WHERE id = ?", params![if d.missing.is_some() { now } else { now - LOOK + DAY }, d.id])?;
                }
            }
        }
        Ok(due.len())
    }

    // ------------------------------------------------------------------ for whoever joins

    /// The organizations that whoever asks can get into by their address.
    pub fn joinable(&self, me: &Me) -> Result<Vec<Joinable>> {
        if me.alone {
            return Ok(vec![]);
        }
        let db = self.store.db();
        let q = "SELECT d.organization, o.name FROM domains d JOIN organizations o ON o.id = d.organization WHERE d.proven IS NOT NULL
            AND d.domain = ?1 AND NOT EXISTS (SELECT 1 FROM members m WHERE m.organization = d.organization AND m.user = ?2) ORDER BY o.name COLLATE NOCASE";
        let mut q = db.prepare_cached(q)?;
        let all: Vec<(Id, String)> = q.query_map(params![mail::domain_of(&me.email), me.user], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
        let mut out = vec![];
        for (organization, name) in all {
            let mode = match way_in(&db, &organization, me) {
                Ok(w) => w.0,
                Err(Error::NotFound) => continue,
                Err(e) => return Err(e),
            };
            let (state, reason) = self.asked_before(&db, &organization, me)?;
            out.push(Joinable { organization, name, mode, state, reason });
        }
        Ok(out)
    }

    fn asked_before(&self, t: &Connection, organization: &str, me: &Me) -> Result<(&'static str, String)> {
        let q = "SELECT settled, outcome, reason FROM join_requests WHERE organization = ? AND user = ? ORDER BY settled IS NULL DESC, settled DESC LIMIT 1";
        let last = t.query_row(q, params![organization, me.user], |r| Ok((r.get::<_, Option<i64>>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))).optional()?;
        Ok(match last {
            Some((None, ..)) => ("asked", String::new()),
            Some((Some(at), o, reason)) if o == "declined" && self.now() - at < ONCE_MORE => ("declined", reason),
            _ => ("open", String::new()),
        })
    }

    /// Joins, or asks to. Gives whether they're in.
    pub fn join(&self, me: &Me, organization: &str, words: &str) -> Result<bool> {
        if me.alone {
            return Err(Error::NotFound);
        }
        request::note(|n| n.organization = Some(organization.into()));
        let now = self.now();
        let words: String = words.chars().filter(|c| !c.is_control() || *c == '\n').take(500).collect();
        let is_in = self.store.all(|t| {
            let (mode, role, everywhere) = way_in(t, organization, me)?;
            if t.query_row("SELECT 1 FROM members WHERE organization = ? AND user = ?", params![organization, me.user], |_| Ok(())).optional()?.is_some() {
                return Err(Error::Conflict("You're in this organization already.".into()));
            }
            if mode == Mode::Join {
                enter(t, organization, &me.user, &Given { role, everywhere, grants: &Grants::new() }, None, now)?;
                return Ok(true);
            }
            match self.asked_before(t, organization, me)?.0 {
                "asked" => Err(Error::Conflict("You've asked already. An admin has to look at it.".into())),
                "declined" => Err(Error::Conflict("An admin turned this down. Talk to them, or ask again in a month.".into())),
                _ => {
                    let q = "UPDATE join_requests SET settled = NULL, outcome = '', words = ? WHERE id = (SELECT id FROM join_requests WHERE organization = ? AND user = ? AND outcome = 'withdrawn' ORDER BY settled DESC LIMIT 1)";
                    if t.execute(q, params![words.trim(), organization, me.user])? > 0 {
                        return Ok(false);
                    }
                    t.execute("INSERT INTO join_requests (id, organization, user, words, created) VALUES (?, ?, ?, ?, ?)", params![new_id(), organization, me.user, words.trim(), now])?;
                    Ok(false)
                }
            }
        })?;
        if is_in {
            self.hub.rights_changed(organization, Some(&me.user));
        }
        Ok(is_in)
    }

    /// Takes back that one asked. It's kept that they did, so that asking again isn't a way to have admins told again.
    pub fn dont_join(&self, me: &Me, organization: &str) -> Result<()> {
        if me.alone {
            return Err(Error::NotFound);
        }
        request::note(|n| n.organization = Some(organization.into()));
        let n = self.store.db().execute("UPDATE join_requests SET settled = ?, outcome = 'withdrawn' WHERE organization = ? AND user = ? AND settled IS NULL", params![self.now(), organization, me.user])?;
        if n > 0 { Ok(()) } else { Err(Error::NotFound) }
    }

    // ------------------------------------------------------------------------ for admins

    pub fn join_requests(&self, organization: &str, user: &str) -> Result<Vec<JoinRequest>> {
        let db = self.store.db();
        admin(&db, organization, user)?;
        let q = "SELECT r.id, u.name, u.email, r.words, r.created, r.settled, r.outcome, r.reason FROM join_requests r JOIN users u ON u.id = r.user
            WHERE r.organization = ? AND r.outcome <> 'withdrawn' ORDER BY r.settled IS NOT NULL, r.created DESC, r.id";
        let mut q = db.prepare_cached(q)?;
        let rows = q.query_map([organization], |r| {
            Ok(JoinRequest { id: r.get(0)?, name: r.get(1)?, email: r.get(2)?, words: r.get(3)?, created: r.get(4)?, settled: r.get(5)?, outcome: r.get(6)?, reason: r.get(7)? })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn settle_request(&self, organization: &str, by: &str, id: &str, a: &Settle) -> Result<()> {
        let now = self.now();
        let user = self.store.all(|t| {
            admin(t, organization, by)?;
            let q = "SELECT user, settled IS NOT NULL FROM join_requests WHERE id = ? AND organization = ?";
            let (user, settled): (Id, bool) = t.query_row(q, params![id, organization], |r| Ok((r.get(0)?, r.get(1)?))).optional()?.ok_or(Error::NotFound)?;
            if settled {
                return Err(Error::Conflict("Somebody has decided this already.".into()));
            }
            let outcome = if a.accept {
                if a.role == Role::Admin {
                    return Err(Error::Bad("Let them in first. You can make them an admin after that.".into()));
                }
                are_here(t, organization, &a.grants)?;
                enter(t, organization, &user, &Given { role: a.role, everywhere: a.everywhere, grants: &a.grants }, Some(by), now)?;
                "accepted"
            } else {
                "declined"
            };
            let reason: String = a.reason.trim().chars().take(500).collect();
            t.execute("UPDATE join_requests SET settled = ?, settled_by = ?, outcome = ?, reason = ? WHERE id = ?", params![now, by, outcome, reason, id])?;
            let left: i64 = t.query_row("SELECT count(*) FROM join_requests WHERE organization = ? AND settled IS NULL", [organization], |r| r.get(0))?;
            if left == 0 {
                mail::take_back(t, &format!("asking/{organization}/"))?;
            }
            Ok(user)
        })?;
        if a.accept {
            self.hub.rights_changed(organization, Some(&user));
        }
        Ok(())
    }

    /// Tells admins of those who wait: at once, twice more, and then not again. Gives how many mails that makes.
    pub fn remind(&self) -> Result<usize> {
        if !self.has_mail() {
            return Ok(0);
        }
        let now = self.now();
        self.store.all(|t| {
            let mut q = t.prepare("SELECT organization, created, times, (SELECT max(told) FROM join_requests x WHERE x.organization = r.organization) FROM join_requests r WHERE settled IS NULL")?;
            let waiting: Vec<(Id, i64, i64, Option<i64>)> = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?.collect::<rusqlite::Result<_>>()?;
            let due: std::collections::BTreeSet<&Id> = waiting.iter()
                .filter(|(_, created, times, last)| REMIND.get(*times as usize).is_some_and(|wait| created + wait <= now) && last.is_none_or(|l| now - l >= QUIET))
                .map(|w| &w.0).collect();
            let mut made = 0;
            for o in due {
                let name = mail::name(&organization_name(t, o)?);
                let n = waiting.iter().filter(|w| w.0 == *o).count();
                let who = if n == 1 { "Somebody".into() } else { format!("{n} people") };
                let text = format!(
                    "{who} with an address of your company would like to join {name} on Excalipanel.\n\nLook at it here:\n\n{}/o/{o}/requests\n\n\
                     You're told because you're an admin there. Once it's decided, there are no more mails about it.\n",
                    self.config.address
                );
                let mut q = t.prepare_cached("SELECT u.id, u.email FROM members m JOIN users u ON u.id = m.user WHERE m.organization = ? AND m.role = 'admin'")?;
                for a in q.query_map([o], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
                    let (user, to) = a?;
                    mail::put(t, &format!("asking/{o}/{now}/{user}"), &Mail { to, subject: format!("{who} would like to join {name}"), text: text.clone() }, now)?;
                    made += 1;
                }
                t.execute("UPDATE join_requests SET told = ?, times = times + 1 WHERE organization = ? AND settled IS NULL", params![now, o])?;
            }
            Ok(made)
        })
    }

    // ------------------------------------------------------------------- the first steps

    /// What somebody new does first, and whether they did. Nothing once it's all done, or they don't want to see it.
    pub fn first_steps(&self, organization: &str, user: &str) -> Result<Vec<Value>> {
        let db = self.store.db();
        crate::orgs::member_role(&db, organization, user)?;
        let q = "SELECT role, steps_hidden FROM members WHERE organization = ? AND user = ?";
        let (role, hidden) = db.query_row(q, params![organization, user], |r| Ok((read::<Role>(r.get(0)?)?, r.get::<_, bool>(1)?))).optional()?.ok_or(Error::NotFound)?;
        // the app tells of what's opened, so that's how it's known that there is one
        let q = "SELECT count(*) FROM activity a JOIN landscapes l ON l.id = a.landscape WHERE l.organization = ? AND a.user = ? AND a.what = 'view'";
        let opened = db.query_row(q, params![organization, user], |r| r.get::<_, i64>(0))? > 0;
        let q = "SELECT count(*) FROM changes c JOIN landscapes l ON l.id = c.landscape WHERE l.organization = ? AND c.user = ?";
        let changed = db.query_row(q, params![organization, user], |r| r.get::<_, i64>(0))? > 0;
        let mut out = vec![json!({ "step": "app", "done": opened }), json!({ "step": "open", "done": opened })];
        if role != Role::Viewer {
            out.push(json!({ "step": "change", "done": changed }));
        }
        if hidden || out.iter().all(|s| s["done"] == true) {
            out.clear();
        }
        Ok(out)
    }

    pub fn hide_first_steps(&self, organization: &str, user: &str) -> Result<()> {
        crate::orgs::member_role(&self.store.db(), organization, user)?;
        let n = self.store.db().execute("UPDATE members SET steps_hidden = 1 WHERE organization = ? AND user = ?", params![organization, user])?;
        if n > 0 { Ok(()) } else { Err(Error::NotFound) }
    }
}

pub fn routes() -> Router<App> {
    Router::new()
        .route("/organizations/{o}/domains", get(domains).post(add))
        .route("/organizations/{o}/domains/{d}", patch(change).delete(remove))
        .route("/organizations/{o}/domains/{d}/check", post(check))
        .route("/organizations/{o}/requests", get(requests))
        .route("/organizations/{o}/requests/{r}", post(settle))
        .route("/organizations/{o}/first-steps", get(steps).delete(hide_steps))
        .route("/joinable", get(joinable))
        .route("/joinable/{o}", post(join).delete(dont_join))
}

async fn domains(State(s): State<App>, Who(me): Who, Path(o): Path<String>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || Ok(Json(json!(s.domains(&o, &me.user)?)))).await
}

#[derive(Deserialize)]
struct NewDomain {
    domain: String,
}

async fn add(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Json(n): Json<NewDomain>) -> Result<(StatusCode, Json<Value>)> {
    let o = checked(&o)?;
    apart(move || Ok((StatusCode::CREATED, Json(json!(s.add_domain(&o, &me.user, &n.domain)?))))).await
}

#[derive(Deserialize)]
struct Change {
    mode: Option<Mode>,
    role: Option<Role>,
    everywhere: Option<Access>,
}

async fn change(State(s): State<App>, Who(me): Who, Path((o, d)): Path<(String, String)>, Json(c): Json<Change>) -> Result<Json<Value>> {
    let (o, d) = (checked(&o)?, checked(&d)?);
    apart(move || Ok(Json(json!(s.change_domain(&o, &me.user, &d, c.mode, c.role, c.everywhere)?)))).await
}

async fn remove(State(s): State<App>, Who(me): Who, Path((o, d)): Path<(String, String)>) -> Result<StatusCode> {
    let (o, d) = (checked(&o)?, checked(&d)?);
    apart(move || s.delete_domain(&o, &me.user, &d)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn check(State(s): State<App>, Who(me): Who, Path((o, d)): Path<(String, String)>) -> Result<Json<Value>> {
    let (o, d) = (checked(&o)?, checked(&d)?);
    apart(move || Ok(Json(json!(s.check_domain(&o, &me.user, &d)?)))).await
}

async fn requests(State(s): State<App>, Who(me): Who, Path(o): Path<String>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || Ok(Json(json!(s.join_requests(&o, &me.user)?)))).await
}

#[derive(Clone, Debug, Deserialize)]
pub struct Settle {
    pub accept: bool,
    #[serde(default = "viewer")]
    pub role: Role,
    #[serde(default = "nothing")]
    pub everywhere: Access,
    #[serde(default)]
    pub grants: Grants,
    /// Told to whoever asked, if it's turned down.
    #[serde(default)]
    pub reason: String,
}

fn viewer() -> Role {
    Role::Viewer
}

fn nothing() -> Access {
    Access::None
}

async fn settle(State(s): State<App>, Who(me): Who, Path((o, r)): Path<(String, String)>, Json(a): Json<Settle>) -> Result<StatusCode> {
    let (o, r) = (checked(&o)?, checked(&r)?);
    apart(move || s.settle_request(&o, &me.user, &r, &a)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn steps(State(s): State<App>, Who(me): Who, Path(o): Path<String>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || Ok(Json(json!(s.first_steps(&o, &me.user)?)))).await
}

async fn hide_steps(State(s): State<App>, Who(me): Who, Path(o): Path<String>) -> Result<StatusCode> {
    let o = checked(&o)?;
    apart(move || s.hide_first_steps(&o, &me.user)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn joinable(State(s): State<App>, Who(me): Who) -> Result<Json<Value>> {
    apart(move || Ok(Json(json!(s.joinable(&me)?)))).await
}

#[derive(Deserialize)]
struct Join {
    #[serde(default)]
    words: String,
}

async fn join(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Json(j): Json<Join>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || Ok(Json(json!({ "joined": s.join(&me, &o, &j.words)? })))).await
}

async fn dont_join(State(s): State<App>, Who(me): Who, Path(o): Path<String>) -> Result<StatusCode> {
    let o = checked(&o)?;
    apart(move || s.dont_join(&me, &o)).await?;
    Ok(StatusCode::NO_CONTENT)
}
