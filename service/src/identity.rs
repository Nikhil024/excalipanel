//! Who somebody is. They sign in with an identity provider that speaks OpenID Connect, which knows their password, confirms their
//! address and helps them if they forgot. Here is only who they are, and which browsers and apps they're signed in with.

use crate::config::{Config, Provider};
use crate::error::{Error, Result};
use crate::sql::{OptionalExtension, params};
use crate::sso::{Proof, only_here};
use crate::{Service, audit, new_id, print_of, secret};
use axum::http::{HeaderMap, header};
use excalidraw_rs::architecture::Id;
use openidconnect::core::{CoreAuthenticationFlow, CoreClient, CoreProviderMetadata};
use openidconnect::{AuthorizationCode, ClientId, ClientSecret, CsrfToken, IssuerUrl, Nonce, PkceCodeChallenge, PkceCodeVerifier, RedirectUrl, Scope, TokenResponse, reqwest};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Mutex;

const DAY: i64 = 24 * 60 * 60 * 1000;
/// A session ends after this, whatever is done with it, and after `UNUSED` if nothing is.
const LONGEST: i64 = 30 * DAY;
const UNUSED: i64 = 14 * DAY;
/// How long somebody has to sign in at the provider.
const PATIENCE: i64 = 10 * 60 * 1000;
/// And how long the app has to fetch its session after that.
const HANDOFF: i64 = 60 * 1000;
pub const COOKIE: &str = "excalipanel-session";
pub const STATE: &str = "excalipanel-sign-in";

/// Whoever a request comes from.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Me {
    pub user: Id,
    pub name: String,
    pub email: String,
    pub session: Id,
    /// Whether they came by the single sign-on of an organization and by nothing else, so that they're nobody outside of it.
    #[serde(skip)]
    pub alone: bool,
    /// The only organization that they're here for, if they came by its own name. Then `alone` is so as well, but that they're who they are
    /// was found out in the usual way.
    #[serde(skip)]
    pub only: Option<Id>,
    /// Whether it came with a cookie, which a browser sends by itself.
    #[serde(skip)]
    pub by_cookie: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionInfo {
    pub id: Id,
    pub device: String,
    pub created: i64,
    pub seen: i64,
    pub this_one: bool,
}

/// The app on somebody's computer that waits for them to sign in with their browser.
#[derive(Clone, Debug)]
pub struct Waiting {
    pub port: u16,
    pub state: String,
    /// Only whoever knows what this is made from gets the session.
    pub challenge: String,
    pub device: String,
}

struct Begun {
    nonce: Nonce,
    verifier: PkceCodeVerifier,
    next: String,
    app: Option<Waiting>,
    time: i64,
}

struct Handoff {
    user: Id,
    app: Waiting,
    proof: Option<Proof>,
    /// The only organization that the session is for, if so.
    only: Option<Id>,
    time: i64,
}

pub struct Identity {
    provider: Option<Provider>,
    back: String,
    /// A file with certificates of those who are trusted besides whom everybody trusts. It's read each time, as a proxy at home makes its own once
    /// it's started, and another one after some years.
    trusted: Option<std::path::PathBuf>,
    begun: Mutex<HashMap<String, Begun>>,
    handoffs: Mutex<HashMap<String, Handoff>>,
}

/// Where to go once somebody is signed in.
pub enum Signed {
    /// With what goes into the cookie.
    Browser { token: String, next: String },
    App(String),
}

fn lost(e: impl std::fmt::Display) -> Error {
    eprintln!("signing in: {e}");
    Error::Conflict("Signing in didn't work out. Try it once more.".into())
}

impl Identity {
    pub fn new(c: &Config) -> Identity {
        Identity { provider: c.provider.clone(), back: format!("{}/sign-in/back", c.address), trusted: c.ca.clone(), begun: Mutex::default(), handoffs: Mutex::default() }
    }

    /// Takes back what somebody was given to fetch a session with.
    pub(crate) fn forget_ways(&self, user: &str) {
        self.handoffs.lock().unwrap_or_else(|e| e.into_inner()).retain(|_, h| h.user != user);
    }

    pub fn provider(&self) -> Option<&str> {
        self.provider.as_ref().map(|p| p.name.as_str())
    }

    /// Asks the provider what it is each time, as its keys change.
    async fn client(&self) -> Result<(CoreClientReady, reqwest::Client)> {
        let p = self.provider.as_ref().ok_or(Error::Conflict("Nobody can sign in here yet, as no identity provider is set.".into()))?;
        // whatever it answers, it isn't followed elsewhere
        let mut http = reqwest::ClientBuilder::new().redirect(reqwest::redirect::Policy::none()).timeout(std::time::Duration::from_secs(15));
        for c in self.trusted.as_deref().map(crate::crypt::authorities).transpose().map_err(lost)?.into_iter().flatten() {
            http = http.add_root_certificate(reqwest::Certificate::from_der(&c).map_err(lost)?);
        }
        let http = http.build().map_err(lost)?;
        let meta = CoreProviderMetadata::discover_async(IssuerUrl::new(p.issuer.clone()).map_err(lost)?, &http).await.map_err(lost)?;
        let secret = Some(p.secret.clone()).filter(|s| !s.is_empty()).map(ClientSecret::new);
        let client = CoreClient::from_provider_metadata(meta, ClientId::new(p.client.clone()), secret).set_redirect_uri(RedirectUrl::new(self.back.clone()).map_err(lost)?);
        Ok((client, http))
    }

    /// Gives where to send the browser, and what it has to bring along when it's back.
    pub async fn begin(&self, now: i64, next: &str, app: Option<Waiting>, other: bool) -> Result<(String, String)> {
        let (client, _) = self.client().await?;
        let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
        let mut ask = client.authorize_url(CoreAuthenticationFlow::AuthorizationCode, || CsrfToken::new(secret()), Nonce::new_random);
        ask = ask.add_scope(Scope::new("email".into())).add_scope(Scope::new("profile".into())).set_pkce_challenge(challenge);
        if other {
            ask = ask.add_extra_param("prompt", "select_account");
        }
        let (url, state, nonce) = ask.url();
        let mut begun = self.begun.lock().unwrap_or_else(|e| e.into_inner());
        begun.retain(|_, b| now - b.time < PATIENCE);
        if begun.len() >= 20_000
            && let Some(oldest) = begun.iter().min_by_key(|(_, b)| b.time).map(|(k, _)| k.clone())
        {
            // whoever comes in large numbers doesn't keep all others out
            begun.remove(&oldest);
        }
        begun.insert(state.secret().clone(), Begun { nonce, verifier, next: only_here(next).into(), app, time: now });
        Ok((url.to_string(), state.secret().clone()))
    }
}

type CoreClientReady = CoreClient<
    openidconnect::EndpointSet,
    openidconnect::EndpointNotSet,
    openidconnect::EndpointNotSet,
    openidconnect::EndpointNotSet,
    openidconnect::EndpointMaybeSet,
    openidconnect::EndpointMaybeSet,
>;

pub fn cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    let all = headers.get_all(header::COOKIE).iter().filter_map(|h| h.to_str().ok()).flat_map(|h| h.split(';'));
    all.filter_map(|c| c.trim().split_once('=')).find(|c| c.0 == name).map(|c| c.1.to_string())
}

impl Service {
    /// The browser is back from the provider. `brought` is what `begin` gave it.
    pub async fn signed_in(self: &std::sync::Arc<Self>, state: &str, code: &str, brought: Option<&str>, device: &str) -> Result<Signed> {
        let now = self.now();
        let begun = self.identity.begun.lock().unwrap_or_else(|e| e.into_inner()).remove(state);
        let begun = begun.filter(|b| now - b.time < PATIENCE).ok_or_else(|| Error::Conflict("It took too long to sign in. Try it once more.".into()))?;
        if brought != Some(state) {
            // somebody was sent here by somebody else
            return Err(Error::Conflict("This browser didn't begin to sign in. Try it once more.".into()));
        }
        let (client, http) = self.identity.client().await?;
        let answer = client.exchange_code(AuthorizationCode::new(code.into())).map_err(lost)?.set_pkce_verifier(begun.verifier).request_async(&http).await.map_err(lost)?;
        let id = answer.id_token().ok_or_else(|| lost("the provider sent no id token"))?;
        let claims = id.claims(&client.id_token_verifier(), &begun.nonce).map_err(lost)?;
        let email = claims.email().map(|e| e.as_str().trim().to_lowercase()).filter(|e| e.contains('@'));
        let email = email.ok_or_else(|| Error::NotAllowed("Your identity provider didn't tell your mail address, which is needed here.".into()))?;
        if claims.email_verified() != Some(true) {
            return Err(Error::NotAllowed(format!("{email} isn't confirmed yet. Confirm it with your identity provider, and sign in again.")));
        }
        let name = claims.name().and_then(|n| n.get(None)).map(|n| n.as_str().trim().to_string()).filter(|n| !n.is_empty());
        let (s, issuer, subject, device) = (self.clone(), claims.issuer().to_string(), claims.subject().to_string(), device.to_string());
        crate::api::apart(move || {
            let user = s.known_user(&issuer, &subject, &email, name.as_deref())?;
            if let Some(app) = begun.app {
                return Ok(Signed::App(s.hand_over(user, app, None)));
            }
            let token = s.add_session(&user, &device)?;
            Ok(Signed::Browser { token, next: begun.next })
        }).await
    }

    /// Gives where the app waits for somebody who's signed in now, with something to fetch the session with.
    pub(crate) fn hand_over(&self, user: Id, app: Waiting, proof: Option<Proof>) -> String {
        self.hand_over_in(user, app, proof, None)
    }

    pub(crate) fn hand_over_in(&self, user: Id, app: Waiting, proof: Option<Proof>, only: Option<Id>) -> String {
        let (code, now) = (secret(), self.now());
        let to = format!("http://127.0.0.1:{}/signed-in?code={code}&state={}", app.port, app.state);
        let mut all = self.identity.handoffs.lock().unwrap_or_else(|e| e.into_inner());
        all.retain(|_, h| now - h.time < HANDOFF);
        all.insert(print_of(&code), Handoff { user, app, proof, only, time: now });
        to
    }

    /// The app fetches its session, once, with what only it knows. If it has one of the same person already, as `had`, single sign-on only
    /// makes that good for more.
    pub fn hand_off(&self, code: &str, verifier: &str, had: Option<&str>) -> Result<String> {
        use base64::Engine;
        use sha2::Digest;
        let h = self.identity.handoffs.lock().unwrap_or_else(|e| e.into_inner()).remove(&print_of(code));
        let made = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sha2::Sha256::digest(verifier.as_bytes()));
        let h = h.filter(|h| self.now() - h.time < HANDOFF && h.app.challenge == made).ok_or(Error::SignIn)?;
        if h.only != crate::request::now().and_then(|r| r.only.clone()) {
            // it's fetched where it's good
            return Err(Error::SignIn);
        }
        if let Some(o) = &h.only {
            return self.begin_session_in(&h.user, &h.app.device, h.proof.as_ref(), o);
        }
        let Some(p) = &h.proof else { return self.add_session(&h.user, &h.app.device) };
        if let Some((token, me)) = had.and_then(|t| Some((t, self.who_has(t, false).ok()?))).filter(|x| x.1.user == h.user) {
            self.prove(&me, p)?;
            return Ok(token.into());
        }
        self.add_proven_session(&h.user, &h.app.device, p)
    }

    /// Somebody who was here before is found by what the provider calls them, and never by their address, which can become
    /// somebody else's.
    pub fn known_user(&self, issuer: &str, subject: &str, email: &str, name: Option<&str>) -> Result<Id> {
        let now = self.now();
        self.store.all(|t| {
            let known: Option<String> = t.query_row("SELECT id FROM users WHERE issuer = ? AND subject = ?", params![issuer, subject], |r| r.get(0)).optional()?;
            // they were only known by the single sign-on of an organization, which doesn't use that any more. Else they'd be strangers to it now
            let q = "SELECT u.id FROM users u JOIN members m ON m.user = u.id JOIN domains d ON d.organization = m.organization AND d.proven IS NOT NULL
                WHERE u.email = ?1 COLLATE NOCASE AND u.issuer = 'saml:' || m.organization AND d.domain = ?2
                AND NOT EXISTS (SELECT 1 FROM sso s WHERE s.organization = m.organization AND s.active <> 0)";
            let left: Vec<Id> = t.prepare_cached(q)?.query_map([email, crate::mail::domain_of(email)], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
            if let Some(id) = known {
                // whoever has an account for it here is known by that address
                if !crate::accounts::has_one(t, email)? {
                    t.execute("UPDATE users SET email = ? WHERE id = ?", params![email, id])?;
                }
                // they're in there as somebody else, whom nobody can be any more. What they may do goes over to who they are now
                for other in left {
                    let q = "SELECT m.organization FROM members m WHERE m.user = ?1 AND NOT EXISTS (SELECT 1 FROM members x WHERE x.organization = m.organization AND x.user = ?2)";
                    let all: Vec<Id> = t.prepare_cached(q)?.query_map([&other, &id], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
                    for o in all {
                        let q = "UPDATE team_members SET user = ?1 WHERE user = ?2 AND team IN (SELECT id FROM teams WHERE organization = ?3) AND team NOT IN (SELECT x.team FROM team_members x WHERE x.user = ?1)";
                        t.execute(q, params![id, other, o])?;
                        let q = "UPDATE grants SET user = ?1 WHERE user = ?2 AND landscape IN (SELECT id FROM landscapes WHERE organization = ?3) AND landscape NOT IN (SELECT x.landscape FROM grants x WHERE x.user = ?1)";
                        t.execute(q, params![id, other, o])?;
                        crate::boards::became(t, &o, &other, &id)?;
                        t.execute("UPDATE members SET user = ?1 WHERE user = ?2 AND organization = ?3", params![id, other, o])?;
                    }
                }
                return Ok(id);
            }
            if let [id] = &left[..] {
                t.execute("UPDATE users SET issuer = ?, subject = ?, email = ? WHERE id = ?", params![issuer, subject, email, id])?;
                return Ok(id.clone());
            }
            if crate::accounts::has_one(t, email)? {
                return Err(Error::NotAllowed(format!("{email} has an account with a password here. Sign in with that.")));
            }
            let id = new_id();
            let name: String = name.unwrap_or(email.split('@').next().unwrap_or(email)).chars().filter(|c| !c.is_control()).take(80).collect();
            t.execute("INSERT INTO users (id, issuer, subject, email, name, created) VALUES (?, ?, ?, ?, ?, ?)", params![id, issuer, subject, email, name, now])?;
            Ok(id)
        })
    }

    pub fn add_session(&self, user: &str, device: &str) -> Result<String> {
        self.begin_session(user, device, None, None)
    }

    /// A session for somebody who came by the single sign-on of an organization. It's good for nothing else.
    pub(crate) fn add_proven_session(&self, user: &str, device: &str, p: &Proof) -> Result<String> {
        self.begin_session(user, device, Some(p), None)
    }

    /// A session that's only good for one organization, at a name of its own.
    pub(crate) fn begin_session_in(&self, user: &str, device: &str, proof: Option<&Proof>, organization: &str) -> Result<String> {
        self.begin_session(user, device, proof, Some(organization))
    }

    fn begin_session(&self, user: &str, device: &str, proof: Option<&Proof>, only_in: Option<&str>) -> Result<String> {
        let (token, id, now) = (secret(), new_id(), self.now());
        let device: String = device.chars().filter(|c| !c.is_control()).take(120).collect();
        self.store.all(|t| {
            // whichever way they came
            if crate::accounts::is_off(t, user)? {
                return Err(Error::NotAllowed("This account is turned off. Whoever runs this server can turn it on again.".into()));
            }
            t.execute("DELETE FROM sessions WHERE ends < ?1 OR seen < ?1 - ?2", params![now, UNUSED])?;
            let ends = proof.map_or(i64::MAX, |p| p.ends).min(now + LONGEST);
            let q = "INSERT INTO sessions (print, id, user, device, created, seen, ends, alone, only_in) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)";
            t.execute(q, params![print_of(&token), id, user, device, now, now, ends, proof.is_some() && only_in.is_none(), only_in])?;
            if let Some(p) = proof {
                t.execute("INSERT INTO proofs (session, organization, ends) VALUES (?, ?, ?)", params![id, p.organization, p.ends])?;
            }
            let only = only_in.or(proof.map(|p| p.organization.as_str()));
            t.execute("UPDATE members SET seen = ?1 WHERE user = ?2 AND (?3 IS NULL OR organization = ?3)", params![now, user, only])?;
            audit::signed_in(t, user, only, &device, now)
        })?;
        Ok(token)
    }

    /// Has a session that's there already be good for an organization that needs its single sign-on.
    pub(crate) fn prove(&self, me: &Me, p: &Proof) -> Result<()> {
        let now = self.now();
        self.store.all(|t| {
            t.execute("INSERT INTO proofs (session, organization, ends) VALUES (?, ?, ?) ON CONFLICT (session, organization) DO UPDATE SET ends = excluded.ends", params![me.session, p.organization, p.ends])?;
            if me.alone {
                t.execute("UPDATE sessions SET ends = max(ends, min(?, created + ?)) WHERE id = ?", params![p.ends, LONGEST, me.session])?;
            }
            let device: String = t.query_row("SELECT device FROM sessions WHERE id = ?", [&me.session], |r| r.get(0))?;
            audit::signed_in(t, &me.user, Some(&p.organization), &device, now)
        })?;
        self.hub.rights_changed(&p.organization, Some(&me.user));
        Ok(())
    }

    /// Who a request comes from.
    pub fn whose(&self, headers: &HeaderMap) -> Result<Me> {
        let bearer = headers.get(header::AUTHORIZATION).and_then(|h| h.to_str().ok()).and_then(|h| h.strip_prefix("Bearer ")).map(str::to_string);
        let by_cookie = bearer.is_none();
        let token = bearer.or_else(|| cookie(headers, COOKIE)).ok_or(Error::SignIn)?;
        self.who_has(&token, by_cookie)
    }

    pub fn who_has(&self, token: &str, by_cookie: bool) -> Result<Me> {
        let (now, print) = (self.now(), print_of(token));
        let db = self.store.db();
        let q = "SELECT s.user, u.name, u.email, s.id, s.seen, s.alone <> 0 OR s.only_in IS NOT NULL, s.only_in FROM sessions s JOIN users u ON u.id = s.user WHERE s.print = ?1 AND s.ends > ?2 AND s.seen > ?2 - ?3";
        let found = db.query_row(q, params![print, now, UNUSED], |r| Ok((Me { user: r.get(0)?, name: r.get(1)?, email: r.get(2)?, session: r.get(3)?, alone: r.get(5)?, only: r.get(6)?, by_cookie }, r.get::<_, i64>(4)?))).optional()?;
        let (me, seen) = found.ok_or(Error::SignIn)?;
        if crate::accounts::is_off(&db, &me.user)? {
            return Err(Error::SignIn);
        }
        // one that was begun at the name of an organization is good there and nowhere else, and no other one is good there
        if crate::request::now().is_some_and(|r| r.only != me.only) {
            return Err(Error::SignIn);
        }
        // not with every request
        if now - seen > 5 * 60 * 1000 {
            db.execute("UPDATE sessions SET seen = ? WHERE print = ?", params![now, print])?;
            let q = "UPDATE members SET seen = ?1 WHERE user = ?2 AND (?3 = 0 OR organization = ?5 OR organization IN (SELECT organization FROM proofs WHERE session = ?4))";
            db.execute(q, params![now, me.user, me.alone, me.session, me.only])?;
        }
        Ok(me)
    }

    /// Whether a session is still one. For what stays open for long.
    pub fn is_session(&self, id: &str) -> Result<bool> {
        let now = self.now();
        let q = "SELECT 1 FROM sessions WHERE id = ?1 AND ends > ?2 AND seen > ?2 - ?3";
        Ok(self.store.db().query_row(q, params![id, now, UNUSED], |_| Ok(())).optional()?.is_some())
    }

    pub fn sessions(&self, me: &Me) -> Result<Vec<SessionInfo>> {
        let db = self.store.db();
        let mut q = db.prepare_cached("SELECT id, device, created, seen FROM sessions WHERE user = ?1 AND ends > ?2 AND (?3 = 0 OR id = ?4) ORDER BY seen DESC, id")?;
        let rows = q.query_map(params![me.user, self.now(), me.alone, me.session], |r| {
            let id: String = r.get(0)?;
            Ok(SessionInfo { this_one: id == me.session, id, device: r.get(1)?, created: r.get(2)?, seen: r.get(3)? })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Ends a session of one's own, or all but this one.
    pub fn end_session(&self, me: &Me, id: Option<&str>) -> Result<()> {
        if me.alone && id != Some(me.session.as_str()) {
            // where else somebody is signed in isn't for the organization that says who they are
            return if id.is_some() { Err(Error::NotFound) } else { Ok(()) };
        }
        let n = match id {
            Some(id) => self.store.db().execute("DELETE FROM sessions WHERE user = ? AND id = ?", params![me.user, id])?,
            None => self.store.db().execute("DELETE FROM sessions WHERE user = ? AND id <> ?", params![me.user, me.session])?.max(1),
        };
        // whoever listens with it finds out
        self.hub.rights_changed("", Some(&me.user));
        if n > 0 { Ok(()) } else { Err(Error::NotFound) }
    }

    pub fn change_me(&self, me: &Me, name: Option<&str>, preferences: Option<&serde_json::Value>) -> Result<()> {
        if me.alone {
            let own: bool = self.store.db().query_row("SELECT issuer LIKE 'saml:%' FROM users WHERE id = ?", [&me.user], |r| r.get(0))?;
            if !own {
                return Err(Error::NotAllowed("This is for all that you do here, and not only for this organization. Sign in without single sign-on to change it.".into()));
            }
        }
        let name = name.map(crate::orgs::named).transpose()?;
        if preferences.is_some_and(|p| !p.is_object() || p.to_string().len() > 20_000) {
            return Err(Error::Bad("These preferences can't be kept.".into()));
        }
        self.store.all(|t| {
            if let Some(n) = &name {
                t.execute("UPDATE users SET name = ? WHERE id = ?", params![n, me.user])?;
            }
            if let Some(p) = preferences {
                if p["recap"] != true {
                    crate::recap::forget_whose(t, &me.user)?;
                }
                t.execute("UPDATE users SET preferences = ? WHERE id = ?", params![p.to_string(), me.user])?;
            }
            Ok(())
        })
    }

    pub fn preferences(&self, me: &Me) -> Result<serde_json::Value> {
        let s: String = self.store.db().query_row("SELECT preferences FROM users WHERE id = ?", [&me.user], |r| r.get(0))?;
        Ok(serde_json::from_str(&s)?)
    }
}
