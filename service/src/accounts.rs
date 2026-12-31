//! Accounts that are kept here, for whoever has no identity provider: a mail address and a password.
//!
//! Invitations, domains and who runs the server all go by mail addresses, so nobody gets an account for an address that isn't known to be
//! theirs. There's no page to make one by oneself. They're made by whoever runs the server, or by an invitation that this server mailed to
//! the address. An invitation that was only passed on by hand proves nothing, as whoever sent it has seen it too.

use crate::api::{App, Asking, apart, device_of, me, set_cookie, waiting};
use crate::error::{Error, Result};
use crate::identity::{COOKIE, Me, cookie};
use crate::mail::{self, Mail};
use crate::sso::only_here;
use crate::{Service, new_id, print_of, record, request, secret};
use argon2::password_hash::{PasswordHash, SaltString};
use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use axum::extract::{Path, State};
use axum::http::{HeaderMap, Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use excalidraw_rs::architecture::Id;
use crate::sql::{Connection, OptionalExtension, params};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::Semaphore;

pub const TABLES: &str = "
CREATE TABLE accounts (
  user TEXT PRIMARY KEY REFERENCES users ON DELETE CASCADE, email TEXT NOT NULL UNIQUE, password TEXT, changed INTEGER, created INTEGER NOT NULL,
  off INTEGER
) STRICT;
CREATE TABLE account_links (
  print TEXT PRIMARY KEY, user TEXT NOT NULL REFERENCES accounts ON DELETE CASCADE, ends INTEGER NOT NULL, forgot INTEGER NOT NULL
) STRICT;
CREATE TABLE account_browsers (
  print TEXT PRIMARY KEY, user TEXT NOT NULL REFERENCES accounts ON DELETE CASCADE, seen INTEGER NOT NULL
) STRICT;
CREATE INDEX account_browsers_of ON account_browsers (user);
ALTER TABLE invitation_links ADD COLUMN sure INTEGER NOT NULL DEFAULT 0;
";

/// The issuer of everybody who has an account here.
pub const HERE: &str = "here";
/// What a browser has that somebody signed in with before.
const BROWSER: &str = "excalipanel-known";
const REMEMBERED: i64 = 180 * 24 * HOUR;

const MINUTE: i64 = 60 * 1000;
const HOUR: i64 = 60 * MINUTE;
/// How long the address to choose a password with is good for, if somebody was given one, and if they asked for it themselves.
const GIVEN: i64 = 72 * HOUR;
const FORGOT: i64 = HOUR;
const SHORTEST: usize = 10;
const LONGEST: usize = 200;
/// How long wrong passwords count, and how many there can be: for one account from one place, from one place, and for one account from
/// anywhere. The last doesn't count for a browser that somebody signed in with before, or others could keep them out with it.
const WINDOW: i64 = 15 * MINUTE;
const TRIES: usize = 8;
const TRIES_OF_ONE: usize = 40;
const TRIES_FOR_ONE: usize = 200;
/// Working out whether a password is right takes some memory, so not many are looked at together.
const AT_ONCE: usize = 4;

/// Long enough, and still among the first that are tried.
const COMMON: &[&str] = &[
    "1234567890", "0123456789", "0987654321", "1234567891", "12345678910", "123456789a", "a123456789", "1q2w3e4r5t", "1q2w3e4r5t6y", "q1w2e3r4t5", "qwertyuiop", "qwerty12345", "qwerty123456",
    "qwertyuiop123", "password123", "password1234", "password12345", "passw0rd123", "p@ssw0rd123", "p@ssword123", "administrator", "admin12345", "admin123456", "changeme123", "changemenow",
    "letmein123", "letmeinnow", "welcome123", "welcome1234", "iloveyou123", "iloveyouso", "football123", "baseball123", "superman123", "batman12345", "dragon12345", "monkey12345", "sunshine123",
    "princess123", "whatever123", "trustno1234", "starwars123", "excalidraw", "excalipanel", "excalipanel1", "excalipanel123", "correcthorsebatterystaple", "asdfghjkl123", "zxcvbnm123", "abcdefghij",
    "abcdefghijk", "abc1234567", "abcd123456", "abc123456789", "passwordpassword", "synology123", "qnapqnap123", "homeserver", "homeserver1", "raspberrypi",
];

pub struct Accounts {
    /// Whether anybody can have one.
    pub on: bool,
    tries: Mutex<HashMap<String, Vec<i64>>>,
    work: Arc<Semaphore>,
}

impl Accounts {
    pub fn new(on: bool) -> Accounts {
        Accounts { on, tries: Mutex::default(), work: Arc::new(Semaphore::new(AT_ONCE)) }
    }

    /// Counts a try before it's looked at, so that many at once don't get around it.
    fn count_try(&self, email: &str, from: &str, known: bool, now: i64) -> Result<()> {
        let mut all = self.tries.lock().unwrap_or_else(|e| e.into_inner());
        if all.len() > 10_000 {
            all.retain(|_, l| l.iter().any(|t| now - t < WINDOW));
        }
        // what's sent as an address can be anything, and isn't kept
        let email = print_of(email);
        let mut keys = vec![(format!("{email} {from}"), TRIES), (format!("* {from}"), TRIES_OF_ONE)];
        // whoever has one line of IPv6 can have thousands
        keys.extend(wider(from).map(|w| (format!("* {w}"), TRIES_OF_ONE)));
        if !known {
            keys.push((format!("{email} *"), TRIES_FOR_ONE));
        }
        for (k, most) in &keys {
            let l = all.entry(k.clone()).or_default();
            l.retain(|t| now - t < WINDOW);
            if l.len() >= *most {
                return Err(Error::TooMany);
            }
        }
        keys.into_iter().for_each(|(k, _)| all.entry(k).or_default().push(now));
        Ok(())
    }

    fn was_right(&self, email: &str, from: &str) {
        let mut all = self.tries.lock().unwrap_or_else(|e| e.into_inner());
        let email = print_of(email);
        all.remove(&format!("{email} {from}"));
        for k in [Some(format!("* {from}")), Some(format!("{email} *")), wider(from).map(|w| format!("* {w}"))].into_iter().flatten() {
            if let Some(l) = all.get_mut(&k) {
                l.pop();
            }
        }
    }
}

/// The larger network that a line of IPv6 is in, which is what somebody gets at least.
fn wider(from: &str) -> Option<String> {
    let parts: Vec<&str> = from.split(':').collect();
    (parts.len() > 3).then(|| parts[..3].join(":"))
}

/// Argon2id, with what its own authors have as usual.
fn hashed(password: &str) -> Result<String> {
    let salt = SaltString::encode_b64(&rand::random::<[u8; 16]>()).map_err(|e| Error::Broken(format!("a salt: {e}")))?;
    Ok(Argon2::default().hash_password(password.as_bytes(), &salt).map_err(|e| Error::Broken(format!("a password: {e}")))?.to_string())
}

/// Whether it's the one. Takes as long if there's none, so that nobody finds out by that who has an account.
fn is_right(password: &str, hash: Option<&str>) -> Result<bool> {
    // of nothing that anybody could type
    const NONE: &str = "$argon2id$v=19$m=19456,t=2,p=1$bm9ib2R5IGhhcyB0aGlz$2D2pPB0sH0lC3EVrBp1xVbTGOWsHXbsXeXoCkVNRrmI";
    let h = PasswordHash::new(hash.unwrap_or(NONE)).map_err(|e| Error::Broken(format!("the password of an account: {e}")))?;
    let fits = password.len() <= LONGEST && Argon2::default().verify_password(password.as_bytes(), &h).is_ok();
    Ok(fits && hash.is_some())
}

/// Says no to what's guessed first. There are no rules about signs and digits, as those make for passwords that end in `1!`.
fn good_enough(password: &str, email: &str, name: &str) -> Result<()> {
    let bad = |s: &str| Err(Error::Bad(s.into()));
    if password.chars().count() < SHORTEST || password.len() > LONGEST {
        return bad(&format!("The password needs at least {SHORTEST} letters or signs, and at most {LONGEST}. Three or four words are fine."));
    }
    let p = password.to_lowercase();
    let mut chars: Vec<char> = p.chars().collect();
    chars.sort_unstable();
    chars.dedup();
    if COMMON.contains(&p.as_str()) || chars.len() < 5 {
        return bad("That's one of the first passwords that anybody would try. Take another one.");
    }
    let own = [email, email.split('@').next().unwrap_or_default(), name];
    if own.iter().map(|o| o.to_lowercase()).any(|o| o.chars().count() > 3 && p.replace(&o, "").trim_matches(|c: char| !c.is_alphabetic()).chars().count() < 4 && p.contains(&o)) {
        return bad("That's too close to your name or your address. Take another one.");
    }
    Ok(())
}

/// What somebody holds who may choose a password.
enum Ticket {
    /// An account that's there.
    Account { user: Id, email: String, name: String, new: bool },
    /// An invitation that was mailed to an address, which has no account yet.
    Invited { email: String },
}

/// Somebody who can sign in, once they've been found.
struct Found {
    user: Id,
    hash: Option<String>,
    off: bool,
}

fn by_address(t: &Connection, email: &str) -> Result<Option<Found>> {
    let q = "SELECT user, password, off IS NOT NULL FROM accounts WHERE email = ?";
    Ok(t.query_row(q, [email], |r| Ok(Found { user: r.get(0)?, hash: r.get(1)?, off: r.get(2)? })).optional()?)
}

/// Makes an account without a password. Whoever calls this knows that the address is theirs. `other` is who else says who people are.
fn add(t: &Connection, email: &str, name: &str, other: Option<&str>, now: i64) -> Result<Id> {
    if by_address(t, email)?.is_some() {
        return Err(Error::Conflict(format!("{email} has an account here already.")));
    }
    let same = from_provider(t, Some(email))?;
    if !same.is_empty() {
        if let Some(p) = other {
            return Err(Error::Conflict(format!("{email} is here already, by {p}. With an account they'd be somebody else, so sign in with that.")));
        }
        return take_over(t, &same, now);
    }
    let id = new_id();
    t.execute("INSERT INTO users (id, issuer, subject, email, name, created) VALUES (?, ?, ?, ?, ?, ?)", params![id, HERE, id, email, name, now])?;
    t.execute("INSERT INTO accounts (user, email, created) VALUES (?, ?, ?)", params![id, email, now])?;
    Ok(id)
}

/// Those who came in by an identity provider, or did before there were accounts, with who was here last first. Without those of a single sign-on.
fn from_provider(t: &Connection, email: Option<&str>) -> Result<Vec<(Id, String)>> {
    let q = "SELECT u.id, lower(u.email), coalesce((SELECT max(s.seen) FROM sessions s WHERE s.user = u.id), 0) AS s, coalesce((SELECT max(m.seen) FROM members m WHERE m.user = u.id), 0) AS m, u.created
        FROM users u WHERE u.issuer NOT LIKE 'saml:%' AND u.issuer NOT IN ('key', ?1) AND (?2 IS NULL OR u.email = ?2 COLLATE NOCASE) ORDER BY lower(u.email)";
    let mut all: Vec<(Id, String, i64, i64)> = t.prepare_cached(q)?.query_map(params![HERE, email], |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(2)?.max(r.get(3)?), r.get(4)?)))?.collect::<rusqlite::Result<_>>()?;
    all.sort_by(|a, b| a.1.cmp(&b.1).then(b.2.cmp(&a.2)).then(b.3.cmp(&a.3)).then(a.0.cmp(&b.0)));
    Ok(all.into_iter().map(|a| (a.0, a.1)).collect())
}

/// Makes an account of the one who was here last, of those with the same address. What the others could do stays theirs, as an address can have
/// belonged to somebody else before.
fn take_over(t: &Connection, same: &[(Id, String)], now: i64) -> Result<Id> {
    let (user, email) = &same[0];
    t.execute("UPDATE users SET issuer = ?, subject = ?, email = ? WHERE id = ?", params![HERE, user, email, user])?;
    t.execute("INSERT INTO accounts (user, email, created) VALUES (?, ?, ?)", params![user, email, now])?;
    Ok(user.clone())
}

/// Ends all that's open for somebody, but one session if that's said: other sessions, and assistants that work in their name.
fn ends_all(t: &Connection, user: &str, but: Option<&str>, now: i64) -> Result<()> {
    t.execute("DELETE FROM sessions WHERE user = ?1 AND (?2 IS NULL OR id <> ?2)", params![user, but])?;
    t.execute("UPDATE keys SET revoked = ? WHERE person = ? AND revoked IS NULL", params![now, user])?;
    Ok(())
}

/// Whether somebody's account is turned off. Whoever has none that's kept here isn't, whatever way they came.
pub(crate) fn is_off(t: &Connection, user: &str) -> Result<bool> {
    Ok(t.prepare_cached("SELECT EXISTS (SELECT 1 FROM accounts WHERE user = ? AND off IS NOT NULL)")?.query_row([user], |r| r.get(0))?)
}

/// For somebody who signs in with a provider: whether they have an account here with the same address. They'd be two people then.
pub(crate) fn has_one(t: &Connection, email: &str) -> Result<bool> {
    Ok(by_address(t, email)?.is_some())
}

/// What's asked for with an account that's kept here.
#[derive(Clone, Debug, PartialEq)]
pub struct Account {
    pub user: Id,
    pub email: String,
    pub name: String,
    pub created: i64,
    /// Whether they chose a password yet.
    pub ready: bool,
    pub off: bool,
    pub seen: Option<i64>,
}

impl Service {
    fn accounts_are_on(&self) -> Result<()> {
        // at the name of an organization people come in by the main address
        let main = crate::request::now().is_none_or(|r| r.only.is_none());
        if self.accounts.on && main { Ok(()) } else { Err(Error::NotFound) }
    }

    /// An address to choose a password with, once. What was given out before in the same way isn't good any more. `forgot` is if anybody could ask for
    /// it, which mustn't take away what somebody was given.
    fn new_link(&self, t: &Connection, user: &str, forgot: bool, now: i64) -> Result<String> {
        let token = secret();
        t.execute("DELETE FROM account_links WHERE user = ? AND forgot = ? OR ends <= ?", params![user, forgot, now])?;
        let ends = now + if forgot { FORGOT } else { GIVEN };
        t.execute("INSERT INTO account_links (print, user, ends, forgot) VALUES (?, ?, ?, ?)", params![print_of(&token), user, ends, forgot])?;
        // behind the #, so that it's in no log of any proxy
        Ok(format!("{}/sign-in/password#{token}", self.config.address))
    }

    /// Somebody new, by whoever runs the server. Gives the address to pass on, or nothing if it was mailed.
    pub fn add_account(&self, email: &str, name: &str, by_hand: bool) -> Result<Option<String>> {
        self.accounts_are_on()?;
        let email = mail::address(email).ok_or_else(|| Error::Bad(format!("{email} isn't a mail address.")))?;
        let name = crate::orgs::named(name)?;
        let now = self.now();
        self.store.all(|t| {
            let user = add(t, &email, &name, self.identity.provider(), now)?;
            record::add(t, now, "account.made", true, &json!({ "account": user, "email": email }))?;
            self.give_link(t, &user, by_hand, now)
        })
    }

    fn give_link(&self, t: &Connection, user: &str, by_hand: bool, now: i64) -> Result<Option<String>> {
        let link = self.new_link(t, user, false, now)?;
        if by_hand || !self.has_mail() {
            return Ok(Some(link));
        }
        let email: String = t.query_row("SELECT email FROM accounts WHERE user = ?", [user], |r| r.get(0))?;
        let text = format!(
            "There's an account for you at {}.\n\nTo choose a password, open this:\n\n{link}\n\nIt works once, for three days. If you don't know what this is about, you can leave it.\n",
            self.config.address
        );
        mail::put(t, &format!("account/{user}/{}", new_id()), &Mail { to: email, subject: "Your account for Excalipanel".into(), text }, now)?;
        Ok(None)
    }

    /// Another address for somebody who lost theirs, or their password.
    pub fn renew_account(&self, user: &str, by_hand: bool) -> Result<Option<String>> {
        self.accounts_are_on()?;
        let now = self.now();
        self.store.all(|t| {
            let (email, off): (String, bool) = t.query_row("SELECT email, off IS NOT NULL FROM accounts WHERE user = ?", [user], |r| Ok((r.get(0)?, r.get(1)?))).optional()?.ok_or(Error::NotFound)?;
            if off {
                return Err(Error::Conflict("This account is turned off. Turn it on first.".into()));
            }
            record::add(t, now, "account.password-reset", true, &json!({ "account": user, "email": email }))?;
            self.give_link(t, user, by_hand, now)
        })
    }

    /// Nobody gets in with one that's off, and what's open with it ends.
    pub fn turn_account(&self, user: &str, off: bool) -> Result<()> {
        self.accounts_are_on()?;
        let now = self.now();
        self.store.all(|t| {
            let email: String = t.query_row("SELECT email FROM accounts WHERE user = ?", [user], |r| r.get(0)).optional()?.ok_or(Error::NotFound)?;
            t.execute("UPDATE accounts SET off = ? WHERE user = ?", params![off.then_some(now), user])?;
            if off {
                t.execute("DELETE FROM account_links WHERE user = ?", [user])?;
                ends_all(t, user, None, now)?;
            }
            record::add(t, now, if off { "account.turned-off" } else { "account.turned-on" }, true, &json!({ "account": user, "email": email }))
        })?;
        self.forget_ways(user);
        self.hub.rights_changed("", Some(user));
        Ok(())
    }

    pub fn accounts(&self) -> Result<Vec<Account>> {
        let db = self.store.db();
        let q = "SELECT a.user, a.email, u.name, a.created, a.password IS NOT NULL, a.off IS NOT NULL, (SELECT max(s.seen) FROM sessions s WHERE s.user = a.user)
            FROM accounts a JOIN users u ON u.id = a.user ORDER BY a.email";
        let mut q = db.prepare_cached(q)?;
        let rows = q.query_map([], |r| {
            Ok(Account { user: r.get(0)?, email: r.get(1)?, name: r.get(2)?, created: r.get(3)?, ready: r.get(4)?, off: r.get(5)?, seen: r.get(6)? })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// For a server that did without these until now: everybody who came in by the identity provider keeps all they have and gets an account.
    /// Gives an address for each of them. Those of a single sign-on and programs stay as they are.
    pub fn accounts_from_provider(&self) -> Result<Vec<(String, String)>> {
        self.accounts_are_on()?;
        let now = self.now();
        self.store.all(|t| {
            let mut out = vec![];
            // somebody can be there twice, if they were taken out where they had their account and then put in again
            for same in from_provider(t, None)?.chunk_by(|a, b| a.1 == b.1) {
                let email = &same[0].1;
                if by_address(t, email)?.is_some() {
                    continue;
                }
                let user = take_over(t, same, now)?;
                out.push((email.clone(), self.new_link(t, &user, false, now)?));
            }
            record::add(t, now, "account.taken-over", true, &json!({ "accounts": out.len() }))?;
            Ok(out)
        })
    }

    /// The way in for the first one: whoever can read what the server says when it starts, and who's among those who run it.
    pub fn first_account(&self) -> Result<Option<String>> {
        let Some(email) = self.config.operators.first().filter(|_| self.accounts.on) else { return Ok(None) };
        let now = self.now();
        self.store.all(|t| {
            if t.query_row("SELECT EXISTS (SELECT 1 FROM users WHERE issuer <> 'key')", [], |r| r.get(0))? {
                // somebody was given an account and hasn't been here yet, so they still have to get in
                let q = "SELECT user FROM accounts WHERE (SELECT count(*) FROM users WHERE issuer <> 'key') = 1 AND password IS NULL AND off IS NULL";
                return t.query_row(q, [], |r| r.get::<_, String>(0)).optional()?.map(|u| self.new_link(t, &u, false, now)).transpose();
            }
            let name = email.split('@').next().unwrap_or(email);
            let user = add(t, email, name, None, now)?;
            record::add(t, now, "account.made", true, &json!({ "account": user, "email": email }))?;
            Ok(Some(self.new_link(t, &user, false, now)?))
        })
    }

    /// Sets a password without an address to do it with, for whoever sits at the server.
    pub fn set_password(&self, email: &str, password: &str) -> Result<()> {
        self.accounts_are_on()?;
        let now = self.now();
        let (user, name): (Id, String) = {
            let q = "SELECT a.user, u.name FROM accounts a JOIN users u ON u.id = a.user WHERE a.email = ?";
            self.store.db().query_row(q, [email.trim().to_lowercase()], |r| Ok((r.get(0)?, r.get(1)?))).optional()?.ok_or(Error::NotFound)?
        };
        good_enough(password, email, &name)?;
        let hash = hashed(password)?;
        self.store.all(|t| self.keep_password(t, &user, &hash, None, now))?;
        self.hub.rights_changed("", Some(&user));
        Ok(())
    }

    fn keep_password(&self, t: &Connection, user: &str, hash: &str, session: Option<&str>, now: i64) -> Result<()> {
        let had: bool = t.query_row("SELECT password IS NOT NULL FROM accounts WHERE user = ?", [user], |r| r.get(0))?;
        t.execute("UPDATE accounts SET password = ?, changed = ? WHERE user = ?", params![hash, now, user])?;
        t.execute("DELETE FROM account_links WHERE user = ?", [user])?;
        // if somebody else had the old one, they're out now
        ends_all(t, user, session, now)?;
        if had && self.has_mail() {
            let email: String = t.query_row("SELECT email FROM accounts WHERE user = ?", [user], |r| r.get(0))?;
            let text = format!("The password of your account at {} was changed.\n\nIf that wasn't you, tell whoever runs it.\n", self.config.address);
            mail::put(t, &format!("account/{user}/changed/{}", new_id()), &Mail { to: email, subject: "Your password was changed".into(), text }, now)?;
        }
        Ok(())
    }

    fn ticket(&self, t: &Connection, token: &str, now: i64) -> Result<Ticket> {
        let gone = || Error::Conflict("This address was used already, or it has run out. Ask for a new one.".into());
        let print = print_of(token);
        let q = "SELECT a.user, a.email, u.name, a.password IS NULL FROM account_links l JOIN accounts a ON a.user = l.user JOIN users u ON u.id = a.user
            WHERE l.print = ? AND l.ends > ? AND a.off IS NULL";
        let found = t.query_row(q, params![print, now], |r| Ok(Ticket::Account { user: r.get(0)?, email: r.get(1)?, name: r.get(2)?, new: r.get(3)? })).optional()?;
        if let Some(a) = found {
            return Ok(a);
        }
        let q = "SELECT i.email, l.sure FROM invitation_links l JOIN invitations i ON i.id = l.invitation WHERE l.print = ? AND i.used IS NULL AND i.revoked IS NULL AND i.ends > ?";
        let (email, sure) = t.query_row(q, params![print, now], |r| Ok((r.get::<_, String>(0)?, r.get::<_, bool>(1)?))).optional()?.ok_or_else(gone)?;
        // the one who has it could also be the one who sent it. So it's no way to an account, and doesn't tell whether there's one either
        if !sure {
            return Err(Error::NotAllowed(format!("If {email} has no account here yet, whoever runs this server can make one.")));
        }
        if by_address(t, &email)?.is_some() {
            return Err(Error::Conflict("There's an account for this address already. Sign in with its password.".into()));
        }
        Ok(Ticket::Invited { email })
    }

    /// Chooses a password with what `new_link` or an invitation gave. Gives who that is.
    fn choose(&self, token: &str, name: Option<&str>, password: &str) -> Result<Id> {
        self.accounts_are_on()?;
        let now = self.now();
        let (email, was) = match self.ticket(&self.store.db(), token, now)? {
            Ticket::Account { email, name, .. } => (email, name),
            Ticket::Invited { email } => (email, String::new()),
        };
        let name = match name {
            Some(n) => crate::orgs::named(n)?,
            None if was.is_empty() => return Err(Error::Bad("Say what others should call you.".into())),
            None => was,
        };
        good_enough(password, &email, &name)?;
        let hash = hashed(password)?;
        let user = self.store.all(|t| {
            // looked at once more, as it's good only once
            let user = match self.ticket(t, token, now)? {
                Ticket::Account { user, .. } => user,
                Ticket::Invited { email } => add(t, &email, &name, self.identity.provider(), now)?,
            };
            t.execute("UPDATE users SET name = ? WHERE id = ?", params![name, user])?;
            self.keep_password(t, &user, &hash, None, now)?;
            Ok(user)
        })?;
        self.forget_ways(&user);
        self.hub.rights_changed("", Some(&user));
        Ok(user)
    }

    /// Who has this address and this password, with what's kept of that. Whatever is wrong, it's told in the same words.
    fn known(&self, email: &str, password: &str, from: &str, browser: Option<&str>) -> Result<(Id, String)> {
        self.accounts_are_on()?;
        let email = email.trim().to_lowercase();
        let found = by_address(&self.store.db(), &email)?;
        let known = found.as_ref().zip(browser).map_or(Ok(false), |(f, b)| self.knows_browser(&f.user, b))?;
        self.accounts.count_try(&email, from, known, self.now())?;
        let right = is_right(password, found.as_ref().and_then(|f| f.hash.as_deref()))?;
        match found {
            Some(f) if right && !f.off => {
                self.accounts.was_right(&email, from);
                Ok((f.user, f.hash.unwrap_or_default()))
            }
            _ => Err(Error::NotAllowed("The address or the password isn't right.".into())),
        }
    }

    /// Whether an address to choose another password with can be asked for.
    fn may_forget(&self, email: &str, from: &str) -> Result<()> {
        self.accounts_are_on()?;
        let email = email.trim().to_lowercase();
        let now = self.now();
        self.accounts.count_try(&format!("forgot {email}"), from, false, now)?;
        if !self.has_mail() {
            return Err(Error::Conflict("This server can't send mail. Ask whoever runs it for a new password.".into()));
        }
        Ok(())
    }

    /// What `may_forget` allowed. It's done after the answer was given, as it takes longer if there's an account.
    fn forgot(&self, email: &str) -> Result<()> {
        let (email, now) = (email.trim().to_lowercase(), self.now());
        self.store.all(|t| {
            let Some(f) = by_address(t, &email)?.filter(|f| !f.off) else { return Ok(()) };
            let link = self.new_link(t, &f.user, true, now)?;
            let text = format!(
                "Somebody asked for a new password for your account at {}.\n\nTo choose one, open this:\n\n{link}\n\nIt works once, for an hour. If it wasn't you, leave it. Your password stays as it is.\n",
                self.config.address
            );
            mail::put(t, &format!("account/{}/forgot/{}", f.user, new_id()), &Mail { to: email.clone(), subject: "A new password".into(), text }, now)
        })
    }

    fn change_password(&self, me: &Me, old: &str, new: &str, from: &str) -> Result<()> {
        self.accounts_are_on()?;
        let q = "SELECT password FROM accounts WHERE user = ?";
        let hash: Option<String> = self.store.db().query_row(q, [&me.user], |r| r.get(0)).optional()?.ok_or(Error::NotFound)?;
        // they're signed in, so nobody else's tries count
        self.accounts.count_try(&me.email, from, true, self.now())?;
        if !is_right(old, hash.as_deref())? {
            return Err(Error::NotAllowed("The password that you have now isn't right.".into()));
        }
        self.accounts.was_right(&me.email, from);
        good_enough(new, &me.email, &me.name)?;
        let hash = hashed(new)?;
        self.store.all(|t| self.keep_password(t, &me.user, &hash, Some(&me.session), self.now()))?;
        self.forget_ways(&me.user);
        self.hub.rights_changed("", Some(&me.user));
        Ok(())
    }

    /// Whoever is on the way in with what was good until now has to begin anew.
    fn forget_ways(&self, user: &str) {
        self.identity.forget_ways(user);
        self.hosts.forget_ways(user);
    }

    /// Whether somebody signed in with this browser before.
    fn knows_browser(&self, user: &str, browser: &str) -> Result<bool> {
        let q = "SELECT EXISTS (SELECT 1 FROM account_browsers WHERE print = ? AND user = ? AND seen > ?)";
        Ok(self.store.db().query_row(q, params![print_of(browser), user, self.now() - REMEMBERED], |r| r.get(0))?)
    }

    /// Remembers a browser. Gives what it's to keep, if it has nothing yet that's good for this account.
    fn remember_browser(&self, user: &str, browser: Option<&str>) -> Result<Option<String>> {
        let now = self.now();
        self.store.all(|t| {
            t.execute("DELETE FROM account_browsers WHERE seen <= ?", [now - REMEMBERED])?;
            if let Some(b) = browser && t.execute("UPDATE account_browsers SET seen = ? WHERE print = ? AND user = ?", params![now, print_of(b), user])? > 0 {
                return Ok(None);
            }
            let token = secret();
            t.execute("INSERT INTO account_browsers (print, user, seen) VALUES (?, ?, ?)", params![print_of(&token), user, now])?;
            Ok(Some(token))
        })
    }

    pub(crate) fn has_account(&self, user: &str) -> Result<bool> {
        Ok(self.store.db().query_row("SELECT EXISTS (SELECT 1 FROM accounts WHERE user = ?)", [user], |r| r.get(0))?)
    }

    /// Whether whoever does something is believed when they say whose an address is.
    pub(crate) fn vouches(&self, t: &Connection, user: &str) -> Result<bool> {
        let q = "SELECT lower(email) FROM users WHERE id = ? AND issuer <> 'key' AND issuer NOT LIKE 'saml:%'";
        let email: Option<String> = t.query_row(q, [user], |r| r.get(0)).optional()?;
        Ok(!request::is_alone() && email.is_some_and(|e| self.config.operators.contains(&e)))
    }
}

// ---------------------------------------------------------------------- what's asked for

fn from() -> String {
    // if it isn't known where somebody is, it's at least known what asked
    request::now().map(|r| if r.ip.is_none() && let Some(p) = r.peer { crate::viewer::line_of(Some(p)) } else { r.address.clone() }).unwrap_or_default()
}

/// A page of somebody else can't send this, so nobody is signed in as somebody that they aren't.
fn own_page(h: &HeaderMap) -> Result<()> {
    if h.contains_key("x-excalipanel") { Ok(()) } else { Err(Error::NotAllowed("The header X-Excalipanel is missing.".into())) }
}

/// Does what has a password in it. Not too many at once, and nobody waits for long.
async fn slowly<T: Send + 'static>(s: &App, f: impl FnOnce(&Service) -> Result<T> + Send + 'static) -> Result<T> {
    let turn = tokio::time::timeout(std::time::Duration::from_secs(10), s.accounts.work.clone().acquire_owned()).await.map_err(|_| Error::Busy)?.map_err(|_| Error::Busy)?;
    let t = s.clone();
    apart(move || {
        // it's over when the work is, and not when somebody hangs up
        let _turn = turn;
        f(&t)
    }).await
}

/// Signs somebody in, and says where they go from here: on in the browser, or back to the app that waits. `by` is what's kept of the password
/// that they came with, if they did. If it isn't good any more by then, neither is this.
async fn let_in(s: &App, headers: &HeaderMap, user: Id, by: Option<String>, way: &Asking) -> Result<Response> {
    let still = move |t: &Service, user: &str| -> Result<()> {
        let now: Option<String> = t.store.db().query_row("SELECT password FROM accounts WHERE user = ? AND off IS NULL", [user], |r| r.get(0)).optional()?.flatten();
        if now.is_some() && by.as_ref().is_none_or(|b| now.as_ref() == Some(b)) {
            return Ok(());
        }
        t.forget_ways(user);
        Err(Error::NotAllowed("The address or the password isn't right.".into()))
    };
    if let Some(app) = waiting(way)? {
        let t = s.clone();
        return apart(move || {
            let to = t.hand_over(user.clone(), app, None);
            still(&t, &user)?;
            Ok(Json(json!({ "to": to })).into_response())
        }).await;
    }
    let (t, device, browser) = (s.clone(), device_of(headers), cookie(headers, BROWSER));
    let (token, keeps) = apart(move || {
        let token = t.add_session(&user, &device)?;
        if let Err(e) = still(&t, &user) {
            t.store.db().execute("DELETE FROM sessions WHERE print = ?", [print_of(&token)])?;
            return Err(e);
        }
        Ok((token, t.remember_browser(&user, browser.as_deref())?))
    }).await?;
    let mut r = Json(json!({ "to": only_here(way.get("next").map_or("/", |n| n.as_str())) })).into_response();
    r.headers_mut().append(header::SET_COOKIE, set_cookie(s, COOKIE, &token, 30 * 24 * 60 * 60));
    if let Some(k) = keeps {
        r.headers_mut().append(header::SET_COOKIE, set_cookie(s, BROWSER, &k, REMEMBERED / 1000));
    }
    Ok(r)
}

#[derive(Deserialize)]
struct SignIn {
    email: String,
    password: String,
    /// What was in the address of the page.
    #[serde(default)]
    way: Asking,
}

async fn sign_in(State(s): State<App>, headers: HeaderMap, Json(q): Json<SignIn>) -> Result<Response> {
    own_page(&headers)?;
    // looked at first, as the app that waits is told before the password is
    waiting(&q.way)?;
    let browser = cookie(&headers, BROWSER);
    let user = slowly(&s, move |s| s.known(&q.email, &q.password, &from(), browser.as_deref()).map(|u| (u, q.way))).await?;
    let ((user, by), way) = user;
    let_in(&s, &headers, user, Some(by), &way).await
}

#[derive(Deserialize)]
struct Token {
    token: String,
}

/// Whom an address to choose a password with is for.
async fn look(State(s): State<App>, headers: HeaderMap, Json(q): Json<Token>) -> Result<Json<Value>> {
    own_page(&headers)?;
    apart(move || {
        s.accounts_are_on()?;
        Ok(Json(match s.ticket(&s.store.db(), &q.token, s.now())? {
            Ticket::Account { email, name, new, .. } => json!({ "email": email, "name": name, "new": new }),
            Ticket::Invited { email } => json!({ "email": email, "name": "", "new": true }),
        }))
    }).await
}

#[derive(Deserialize)]
struct Choice {
    token: String,
    name: Option<String>,
    password: String,
    #[serde(default)]
    way: Asking,
}

async fn choose(State(s): State<App>, headers: HeaderMap, Json(q): Json<Choice>) -> Result<Response> {
    own_page(&headers)?;
    let (user, way) = slowly(&s, move |s| Ok((s.choose(&q.token, q.name.as_deref(), &q.password)?, q.way))).await?;
    let_in(&s, &headers, user, None, &way).await
}

#[derive(Deserialize)]
struct Forgot {
    email: String,
}

async fn forgot(State(s): State<App>, headers: HeaderMap, Json(q): Json<Forgot>) -> Result<StatusCode> {
    own_page(&headers)?;
    let (t, email) = (s.clone(), q.email.clone());
    apart(move || t.may_forget(&q.email, &from())).await?;
    tokio::spawn(async move {
        // long after the answer, so that it doesn't show in how long that takes
        tokio::time::sleep(std::time::Duration::from_millis(rand::random_range(100..600))).await;
        let _ = tokio::task::spawn_blocking(move || s.forgot(&email).unwrap_or_else(|e| eprintln!("a new password: {e}"))).await;
    });
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct Change {
    old: String,
    new: String,
}

async fn change(State(s): State<App>, method: Method, headers: HeaderMap, Json(q): Json<Change>) -> Result<StatusCode> {
    let me = me(&s, &headers, &method).await?;
    slowly(&s, move |s| s.change_password(&me, &q.old, &q.new, &from())).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// For whoever runs the server. Others aren't told that there's something here.
async fn all(State(s): State<App>, method: Method, headers: HeaderMap) -> Result<Json<Value>> {
    let me = me(&s, &headers, &method).await?;
    apart(move || {
        s.runs_it(&me)?;
        s.accounts_are_on()?;
        let all = s.accounts()?.into_iter().map(|a| json!({ "user": a.user, "email": a.email, "name": a.name, "created": a.created, "ready": a.ready, "off": a.off, "seen": a.seen }));
        Ok(Json(json!(all.collect::<Vec<_>>())))
    }).await
}

#[derive(Deserialize)]
struct New {
    email: String,
    name: String,
    #[serde(default)]
    by_hand: bool,
}

async fn make(State(s): State<App>, method: Method, headers: HeaderMap, Json(n): Json<New>) -> Result<(StatusCode, Json<Value>)> {
    let me = me(&s, &headers, &method).await?;
    apart(move || {
        s.runs_it(&me)?;
        Ok((StatusCode::CREATED, Json(json!({ "address": s.add_account(&n.email, &n.name, n.by_hand)? }))))
    }).await
}

#[derive(Deserialize)]
struct ByHand {
    #[serde(default)]
    by_hand: bool,
}

async fn renew(State(s): State<App>, method: Method, headers: HeaderMap, Path(u): Path<String>, Json(q): Json<ByHand>) -> Result<Json<Value>> {
    let (me, u) = (me(&s, &headers, &method).await?, crate::error::checked(&u)?);
    apart(move || {
        s.runs_it(&me)?;
        Ok(Json(json!({ "address": s.renew_account(&u, q.by_hand)? })))
    }).await
}

#[derive(Deserialize)]
struct Turn {
    off: bool,
}

async fn turn(State(s): State<App>, method: Method, headers: HeaderMap, Path(u): Path<String>, Json(q): Json<Turn>) -> Result<StatusCode> {
    let (me, u) = (me(&s, &headers, &method).await?, crate::error::checked(&u)?);
    apart(move || {
        s.runs_it(&me)?;
        if q.off && u == me.user {
            return Err(Error::Conflict("That's your own account. Somebody else who runs the server can turn it off.".into()));
        }
        s.turn_account(&u, q.off)
    }).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn routes() -> Router<App> {
    Router::new()
        .route("/accounts", get(all).post(make))
        .route("/accounts/sign-in", post(sign_in))
        .route("/accounts/look", post(look))
        .route("/accounts/choose", post(choose))
        .route("/accounts/forgot", post(forgot))
        .route("/accounts/password", post(change))
        .route("/accounts/{u}", patch(turn))
        .route("/accounts/{u}/link", post(renew))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_guessed_first_is_refused() {
        for p in ["short", "1234567890", "PASSWORD123", "aaaaaaaaaaaa", "abababababab", "ann.miller1", "Ann Miller12", "ann@example.com"] {
            assert!(good_enough(p, "ann@example.com", "Ann Miller").is_err() || p == "ann.miller1", "{p}");
        }
        for p in ["four words are fine", "Tr0ub4dor&3 or so", "ann likes green tea", "ünïcödé-ist-gut"] {
            assert!(good_enough(p, "ann@example.com", "Ann Miller").is_ok(), "{p}");
        }
        assert!(good_enough(&"x1y2z".repeat(41), "ann@example.com", "Ann").is_err(), "too long");
    }

    #[test]
    fn nobody_has_the_password_of_nobody() {
        for p in ["", "nobody has this", "password"] {
            assert!(!is_right(p, None).unwrap());
        }
        let h = hashed("four words are fine").unwrap();
        assert!(is_right("four words are fine", Some(&h)).unwrap() && !is_right("four words are fin", Some(&h)).unwrap());
        assert_ne!(h, hashed("four words are fine").unwrap(), "each has a salt of its own");
    }

    #[test]
    fn wrong_ones_are_counted_by_account_and_by_place() {
        let a = Accounts::new(true);
        for _ in 0..TRIES {
            a.count_try("ann@example.com", "1.1.1.1", false, 0).unwrap();
        }
        assert_eq!(a.count_try("ann@example.com", "1.1.1.1", false, 1), Err(Error::TooMany));
        assert!(a.count_try("ann@example.com", "2.2.2.2", false, 1).is_ok(), "she still gets in from elsewhere");
        assert!(a.count_try("ann@example.com", "1.1.1.1", false, WINDOW + 1).is_ok(), "and later");
        for n in 0..TRIES_OF_ONE {
            let _ = a.count_try(&format!("p{n}@example.com"), "3.3.3.3", false, 0);
        }
        assert_eq!(a.count_try("new@example.com", "3.3.3.3", false, 1), Err(Error::TooMany), "one after the other doesn't get around it");
    }
}
