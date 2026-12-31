//! By which names organizations are reached, and from where (E06). An organization can have a domain of its own for its pages, its API and its
//! links, and say from which addresses and countries these can be opened.
//!
//! A name is only good for the organization that has shown it to be its own, and at that name nothing else is there. Whoever has a domain can
//! also have what goes there pass through their own hands. So a session that was begun there is good for nothing else, and nobody is
//! made known there who isn't in the organization.

use crate::api::{App, Asking, apart, device_of, set_cookie, waiting};
use crate::asked::Who;
use crate::error::{Error, Result, checked};
use crate::identity::{COOKIE, cookie};
use crate::joining::{domain, record_of, value_of};
use crate::keys::people_only;
use crate::orgs::{admin, member_role};
use crate::request;
use crate::sql::{Connection, OptionalExtension, params};
use crate::sso::{Proof, only_here};
use crate::{Service, audit, new_id, print_of, secret};
use axum::extract::{ConnectInfo, Path, Query, RawQuery, Request, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use excalidraw_rs::architecture::Id;
use ipnet::IpNet;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, RwLock};

pub const TABLES: &str = "
CREATE TABLE hosts (
  id TEXT PRIMARY KEY, organization TEXT NOT NULL REFERENCES organizations ON DELETE CASCADE, host TEXT NOT NULL, word TEXT NOT NULL, created INTEGER NOT NULL,
  proven INTEGER, checked INTEGER, missing INTEGER, UNIQUE (organization, host)
) STRICT;
CREATE UNIQUE INDEX hosts_proven ON hosts (host) WHERE proven IS NOT NULL;
CREATE TABLE doors (organization TEXT PRIMARY KEY REFERENCES organizations ON DELETE CASCADE, rules TEXT NOT NULL) STRICT;
ALTER TABLE sessions ADD COLUMN only_in TEXT REFERENCES organizations ON DELETE CASCADE;
";

const DAY: i64 = 24 * 60 * 60 * 1000;
const LOOK: i64 = 7 * DAY;
const PATIENCE: i64 = 3 * DAY;
/// How long somebody has to get from one name to the other.
const HOP: i64 = 60 * 1000;
/// The cookie of whoever sets out to sign in. With this beginning, no neighbour of the name can set it: `a.example.com` could else do that for
/// `b.example.com`, and have somebody be signed in as somebody else.
fn arrives(s: &Service) -> &'static str {
    if s.config.is_secure() { "__Host-excalipanel-arrives" } else { "excalipanel-arrives" }
}
/// How many a session is held for at once.
const MOST: usize = 10_000;

// ------------------------------------------------------------------- from where

/// From where an organization can be opened. All of it if nothing is said.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct Rules {
    /// Networks such as `203.0.113.0/24`, or single addresses. These always can, but for those in `deny`.
    pub allow: Vec<String>,
    pub deny: Vec<String>,
    /// Two letters each.
    pub allow_countries: Vec<String>,
    pub deny_countries: Vec<String>,
}

fn network(s: &str) -> Option<IpNet> {
    let s = s.trim();
    s.parse::<IpNet>().ok().or_else(|| s.parse::<IpAddr>().ok().map(IpNet::from)).map(|n| n.trunc())
}

/// Whether it's an address that nobody has on the internet, such as one at home.
fn is_near(a: IpAddr) -> bool {
    match a.to_canonical() {
        IpAddr::V4(a) => a.is_loopback() || a.is_private() || a.is_link_local(),
        IpAddr::V6(a) => a.is_loopback() || a.is_unique_local() || a.is_unicast_link_local(),
    }
}

impl Rules {
    fn checked(&self) -> Result<Rules> {
        let nets = |l: &[String]| -> Result<Vec<String>> {
            let mut out = vec![];
            for s in l.iter().filter(|s| !s.trim().is_empty()) {
                let n = network(s).ok_or_else(|| Error::Bad(format!("{} isn't an address or a network. It's like 203.0.113.7 or 203.0.113.0/24.", s.trim())))?;
                out.push(if n.prefix_len() == n.max_prefix_len() { n.addr().to_string() } else { n.to_string() });
            }
            Ok(out)
        };
        let lands = |l: &[String]| -> Result<Vec<String>> {
            let l: Vec<String> = l.iter().map(|s| s.trim().to_uppercase()).filter(|s| !s.is_empty()).collect();
            match l.iter().find(|s| s.len() != 2 || !s.bytes().all(|b| b.is_ascii_uppercase())) {
                Some(s) => Err(Error::Bad(format!("{s} isn't a country. They're two letters each, such as DE or US."))),
                None => Ok(l),
            }
        };
        let mut r = Rules { allow: nets(&self.allow)?, deny: nets(&self.deny)?, allow_countries: lands(&self.allow_countries)?, deny_countries: lands(&self.deny_countries)? };
        for l in [&mut r.allow, &mut r.deny, &mut r.allow_countries, &mut r.deny_countries] {
            l.sort();
            l.dedup();
            if l.len() > 300 {
                return Err(Error::Bad("That's more than 300 of one kind.".into()));
            }
        }
        Ok(r)
    }

    /// Whether somebody gets in from there. What isn't known isn't let through if it matters.
    pub fn let_in(&self, ip: Option<IpAddr>, country: Option<&str>) -> bool {
        if *self == Rules::default() {
            return true;
        }
        let Some(ip) = ip.map(|i| i.to_canonical()) else { return false };
        let within = |l: &[String]| l.iter().filter_map(|s| network(s)).any(|n| n.contains(&ip));
        if within(&self.deny) {
            return false;
        }
        if within(&self.allow) {
            return true;
        }
        let is = |l: &[String]| country.is_some_and(|c| l.iter().any(|x| x == c));
        if !self.deny_countries.is_empty() && (is(&self.deny_countries) || country.is_none() && !is_near(ip)) {
            return false;
        }
        self.allow.is_empty() && self.allow_countries.is_empty() || is(&self.allow_countries)
    }
}

fn rules_of(db: &Connection, organization: &str) -> Result<Rules> {
    let s: Option<String> = db.prepare_cached("SELECT rules FROM doors WHERE organization = ?")?.query_row([organization], |r| r.get(0)).optional()?;
    Ok(s.map(|s| serde_json::from_str(&s)).transpose()?.unwrap_or_default())
}

/// Whether the request that's being answered may be about an organization: by the name it came to, and from where. It's asked wherever it's
/// looked up what somebody may do there, and for every link. What the server does by itself comes from nowhere.
pub fn fits(db: &Connection, organization: &str) -> Result<()> {
    let Some(r) = request::now() else { return Ok(()) };
    if r.only.as_deref().is_some_and(|o| o != organization) {
        return Err(Error::NotFound);
    }
    if rules_of(db, organization)?.let_in(r.ip, r.country.as_deref()) { Ok(()) } else { Err(Error::Place) }
}

/// Which country an address is in, by a file that whoever runs the server got from somebody who knows.
#[derive(Default)]
pub struct Countries(RwLock<Option<(std::time::SystemTime, maxminddb::Reader<Vec<u8>>)>>);

impl Countries {
    /// Reads the file again if it's another one by now.
    fn read(&self, at: &std::path::Path) -> std::result::Result<(), String> {
        let changed = std::fs::metadata(at).and_then(|m| m.modified()).map_err(|e| e.to_string())?;
        if self.0.read().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|c| c.0 == changed) {
            return Ok(());
        }
        let r = maxminddb::Reader::open_readfile(at).map_err(|e| e.to_string())?;
        *self.0.write().unwrap_or_else(|e| e.into_inner()) = Some((changed, r));
        Ok(())
    }

    fn is_there(&self) -> bool {
        self.0.read().unwrap_or_else(|e| e.into_inner()).is_some()
    }

    fn of(&self, ip: IpAddr) -> Option<String> {
        let c = self.0.read().unwrap_or_else(|e| e.into_inner());
        let found: maxminddb::geoip2::Country = c.as_ref()?.1.lookup(ip).ok()?.decode().ok()??;
        found.country.iso_code.map(Into::into)
    }
}

/// Where a request comes from. What a proxy says counts only if it's one, and what's before that in the list can be made up. Without any
/// that are named, each address of this computer or a network at home is taken for one.
pub(crate) fn came_from(s: &Service, peer: Option<IpAddr>, headers: &HeaderMap) -> Option<IpAddr> {
    let named = &s.config.proxies;
    let is_proxy = |a: IpAddr| if named.is_empty() { is_near(a) } else { named.iter().any(|n| n.contains(&a.to_canonical())) };
    let peer = peer.map(|p| p.to_canonical());
    if peer.is_some_and(|p| !is_proxy(p)) || peer.is_none() && !named.is_empty() {
        return peer;
    }
    let all: Vec<&str> = headers.get_all("x-forwarded-for").iter().filter_map(|h| h.to_str().ok()).flat_map(|h| h.split(',')).collect();
    let mut last = None;
    for a in all.iter().rev() {
        // something that can't be read could be anybody
        let a = a.trim().parse::<IpAddr>().ok()?.to_canonical();
        last = Some(a);
        // only those that were named are looked behind, as somebody at home could say anything too
        if named.is_empty() || !is_proxy(a) {
            break;
        }
    }
    // one that was named and says nothing is asking by itself. Else it isn't known who does
    last.or(peer.filter(|_| !named.is_empty()))
}

// ------------------------------------------------------------------- by which name

/// The names that are somebody's, so that not every request has to look them up.
#[derive(Default)]
pub struct Hosts {
    known: RwLock<HashMap<String, Id>>,
    arriving: Mutex<HashMap<String, Arriving>>,
}

impl Hosts {
    /// Whoever is on the way to one has to begin anew.
    pub(crate) fn forget_ways(&self, user: &str) {
        self.arriving.lock().unwrap_or_else(|e| e.into_inner()).retain(|_, a| a.user != user);
    }
}

/// Somebody who's signed in at the main address, on the way to that of an organization.
struct Arriving {
    user: Id,
    organization: Id,
    host: String,
    state: String,
    next: String,
    proof: Option<Proof>,
    time: i64,
}

#[derive(Clone, Debug, PartialEq)]
enum Name {
    /// That of the server itself.
    Main,
    Of(Id, String),
    Nobodys,
}

/// Which organization a request is only about, by the name it came to.
#[derive(Clone, Debug, Default)]
pub struct Door {
    pub only: Option<Id>,
    pub ip: Option<IpAddr>,
    /// What the connection itself comes from, which can be a proxy.
    pub peer: Option<IpAddr>,
    pub country: Option<String>,
}

fn host_of(r: &Request) -> String {
    let h = r.headers().get(header::HOST).and_then(|h| h.to_str().ok()).or(r.uri().authority().map(|a| a.as_str())).unwrap_or_default();
    bare(h)
}

/// A name without its port.
fn bare(h: &str) -> String {
    let h = h.trim().trim_end_matches('.').to_lowercase();
    match h.rsplit_once(':') {
        Some((n, p)) if p.bytes().all(|b| b.is_ascii_digit()) && !n.ends_with(':') => n.trim_end_matches('.').into(),
        _ => h,
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Host {
    pub id: Id,
    pub host: String,
    pub address: String,
    pub proven: Option<i64>,
    pub checked: Option<i64>,
    pub missing: Option<i64>,
    pub record: String,
    pub value: String,
    pub created: i64,
}

impl Service {
    fn name(&self, host: &str) -> Name {
        // an address or a name without a dot is none that anybody could have shown to be theirs
        if host == self.main_host() || !host.contains('.') || host.parse::<IpAddr>().is_ok() || host.starts_with('[') {
            return Name::Main;
        }
        let known = self.hosts.known.read().unwrap_or_else(|e| e.into_inner());
        match known.get(host) {
            Some(o) => Name::Of(o.clone(), host.into()),
            // as long as nobody has a name of their own, it doesn't matter by which one the server is reached
            None if known.is_empty() || self.config.names.iter().any(|n| n == host) => Name::Main,
            None => Name::Nobodys,
        }
    }

    fn main_host(&self) -> String {
        url::Url::parse(&self.config.address).ok().and_then(|u| u.host_str().map(str::to_lowercase)).unwrap_or_default()
    }

    /// The same as the main address, with another name.
    fn at_host(&self, host: &str) -> String {
        let u = url::Url::parse(&self.config.address).ok();
        let port = u.as_ref().and_then(|u| u.port()).map(|p| format!(":{p}")).unwrap_or_default();
        format!("{}://{host}{port}", if self.config.is_secure() { "https" } else { "http" })
    }

    /// Where the people of an organization find it.
    pub fn address_of(&self, db: &Connection, organization: &str) -> Result<String> {
        let q = "SELECT host FROM hosts WHERE organization = ? AND proven IS NOT NULL ORDER BY created, id LIMIT 1";
        let h: Option<String> = db.prepare_cached(q)?.query_row([organization], |r| r.get(0)).optional()?;
        Ok(h.map_or_else(|| self.config.address.clone(), |h| self.at_host(&h)))
    }

    /// Reads which names there are, and the file with countries.
    pub fn look_at_doors(&self) -> Result<usize> {
        let all: HashMap<String, Id> = {
            let db = self.store.db();
            let mut q = db.prepare_cached("SELECT host, organization FROM hosts WHERE proven IS NOT NULL")?;
            q.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?
        };
        let n = all.len();
        *self.hosts.known.write().unwrap_or_else(|e| e.into_inner()) = all;
        if let Some(at) = &self.config.countries {
            // the one before goes on being used
            self.countries.read(at).map_err(|e| Error::Broken(format!("the countries in {}: {e}", at.display())))?;
        }
        Ok(n)
    }

    pub fn hosts_of(&self, organization: &str, user: &str) -> Result<Vec<Host>> {
        let db = self.store.db();
        admin(&db, organization, user)?;
        let mut q = db.prepare_cached(&format!("{HOST} WHERE organization = ? ORDER BY created, id"))?;
        Ok(q.query_map([organization], |r| self.read_host(r))?.collect::<rusqlite::Result<_>>()?)
    }

    fn read_host(&self, r: &crate::sql::Row) -> rusqlite::Result<Host> {
        let host: String = r.get(1)?;
        Ok(Host { id: r.get(0)?, address: self.at_host(&host), proven: r.get(2)?, checked: r.get(3)?, missing: r.get(4)?, record: record_of(&host), value: value_of(&r.get::<_, String>(5)?), created: r.get(6)?, host })
    }

    fn one_host(&self, t: &Connection, organization: &str, id: &str) -> Result<Host> {
        t.query_row(&format!("{HOST} WHERE organization = ? AND id = ?"), [organization, id], |r| self.read_host(r)).optional()?.ok_or(Error::NotFound)
    }

    /// Says that a name is the organization's. It leads nowhere until that's shown.
    pub fn add_host(&self, organization: &str, user: &str, name: &str) -> Result<Host> {
        let host = domain(name)?;
        let main = self.main_host();
        if host == main || main.ends_with(&format!(".{host}")) || host.ends_with(&format!(".{main}")) {
            return Err(Error::Bad("That's the name of this server itself, or belongs to it.".into()));
        }
        let h = self.store.all(|t| {
            admin(t, organization, user)?;
            people_only(t, user, "Only a person decides by which name an organization is reached.")?;
            let n: i64 = t.query_row("SELECT count(*) FROM hosts WHERE organization = ?", [organization], |r| r.get(0))?;
            if n >= 5 {
                return Err(Error::Conflict("An organization can have 5 names.".into()));
            }
            let id = new_id();
            let q = "INSERT OR IGNORE INTO hosts (id, organization, host, word, created) VALUES (?, ?, ?, ?, ?)";
            if t.execute(q, params![id, organization, host, secret(), self.now()])? == 0 {
                return Err(Error::Conflict(format!("{host} is in the list already.")));
            }
            self.one_host(t, organization, &id)
        })?;
        request::detail("host", h.host.clone());
        Ok(h)
    }

    pub fn check_host(&self, organization: &str, user: &str, id: &str) -> Result<Host> {
        let h = {
            let db = self.store.db();
            admin(&db, organization, user)?;
            self.one_host(&db, organization, id)?
        };
        let found = self.config.dns.txt(&h.record).map_err(|e| {
            eprintln!("looking up {}: {e}", h.record);
            Error::Conflict("The DNS didn't answer. Try it again in a while.".into())
        })?;
        let h = self.store.all(|t| {
            admin(t, organization, user)?;
            self.note_host(t, &h, &found)?;
            self.one_host(t, organization, id)
        })?;
        request::detail("host", h.host.clone());
        self.look_at_doors()?;
        Ok(h)
    }

    fn note_host(&self, t: &Connection, h: &Host, found: &[String]) -> Result<()> {
        let now = self.now();
        if found.iter().any(|f| f.trim() == h.value) {
            // whoever has the domain now has the name, whoever had it before
            t.execute("UPDATE hosts SET proven = NULL, checked = ? WHERE host = ? AND id <> ? AND proven IS NOT NULL", params![now, h.host, h.id])?;
            t.execute("UPDATE hosts SET proven = coalesce(proven, ?1), checked = ?1, missing = NULL WHERE id = ?2", params![now, h.id])?;
        } else if h.proven.is_some() && h.missing.is_none_or(|m| now - m < PATIENCE) {
            t.execute("UPDATE hosts SET checked = ?1, missing = coalesce(missing, ?1) WHERE id = ?2", params![now, h.id])?;
        } else {
            t.execute("UPDATE hosts SET checked = ?, proven = NULL, missing = NULL WHERE id = ?", params![now, h.id])?;
        }
        Ok(())
    }

    /// Looks again at names that were shown to be somebody's a while ago. Whoever doesn't have the domain any more loses the name.
    pub fn look_at_hosts(&self) -> Result<usize> {
        let now = self.now();
        let due: Vec<Host> = {
            let db = self.store.db();
            let mut q = db.prepare_cached(&format!("{HOST} WHERE proven IS NOT NULL AND checked < ?1 - CASE WHEN missing IS NULL THEN ?2 ELSE ?3 END LIMIT 20"))?;
            q.query_map([now, LOOK, DAY], |r| self.read_host(r))?.collect::<rusqlite::Result<_>>()?
        };
        for h in &due {
            match self.config.dns.txt(&h.record) {
                Ok(found) => self.store.all(|t| self.note_host(t, h, &found))?,
                Err(e) => {
                    eprintln!("looking up {}: {e}", h.record);
                    self.store.db().execute("UPDATE hosts SET checked = ? WHERE id = ?", params![if h.missing.is_some() { now } else { now - LOOK + DAY }, h.id])?;
                }
            }
        }
        self.look_at_doors()?;
        Ok(due.len())
    }

    pub fn remove_host(&self, organization: &str, user: &str, id: &str) -> Result<()> {
        self.store.all(|t| {
            admin(t, organization, user)?;
            people_only(t, user, "Only a person decides by which name an organization is reached.")?;
            let h = self.one_host(t, organization, id)?;
            request::detail("host", h.host);
            t.execute("DELETE FROM hosts WHERE id = ?", [id])?;
            Ok(())
        })?;
        self.look_at_doors().map(drop)
    }

    /// Decides from where an organization can be opened. Nobody can keep themselves out.
    pub fn set_rules(&self, organization: &str, user: &str, new: &Rules) -> Result<Rules> {
        let new = new.checked()?;
        let r = request::now();
        self.store.all(|t| {
            admin(t, organization, user)?;
            people_only(t, user, "Only a person decides from where an organization can be opened.")?;
            if !(new.allow_countries.is_empty() && new.deny_countries.is_empty()) && !self.countries.is_there() {
                return Err(Error::Conflict("This server doesn't know which address is in which country. Whoever runs it has to give it a file for that first.".into()));
            }
            if let Some(r) = &r
                && !new.let_in(r.ip, r.country.as_deref())
            {
                let from = r.ip.map_or("an address that this server isn't told".into(), |i| i.to_string());
                return Err(Error::Conflict(format!("You'd keep yourself out: you come from {from}{}. Add that first.", r.country.as_ref().map(|c| format!(", in {c}")).unwrap_or_default())));
            }
            request::detail("rules", json!(new));
            t.execute("INSERT INTO doors (organization, rules) VALUES (?, ?) ON CONFLICT (organization) DO UPDATE SET rules = excluded.rules", params![organization, serde_json::to_string(&new)?])?;
            Ok(())
        })?;
        // whoever listens from somewhere else is asked again
        self.hub.rights_changed(organization, None);
        Ok(new)
    }

    /// Opens an organization from everywhere again, for whoever runs the server, if nobody else can.
    pub fn lift_rules(&self, organization: &str) -> Result<()> {
        self.store.all(|t| {
            if t.execute("DELETE FROM doors WHERE organization = ?", [organization])? == 0 {
                return Err(Error::Conflict("This organization can be opened from everywhere already, or there's no such organization.".into()));
            }
            audit::by_server(t, organization, "doors.rules-lifted", json!({}), self.now())
        })
    }

    /// Whether somebody may be told of at the name of an organization: only if they're in there, or could be by their address.
    fn belongs(&self, db: &Connection, organization: &str, user: &str) -> Result<()> {
        match member_role(db, organization, user) {
            Err(Error::NotFound) => Err(Error::NotAllowed("You aren't in this organization. Look whether you're signed in with the account that you have for it, or ask somebody there to invite you.".into())),
            r => r.map(drop),
        }
    }
}

const HOST: &str = "SELECT id, host, proven, checked, missing, word, created FROM hosts";

/// Every request comes through here first: it's found out by which name and from where, and a name that's nobody's leads nowhere.
pub async fn gate(State(s): State<App>, mut r: Request, next: Next) -> Response {
    let peer = r.extensions().get::<ConnectInfo<SocketAddr>>().map(|c| c.0.ip());
    let ip = came_from(&s, peer, r.headers());
    let country = ip.and_then(|i| s.countries.of(i));
    let path = r.uri().path();
    // for what's next to the server, which calls it by a name of its own
    let for_neighbours = matches!(path, "/health" | "/certificates/allowed");
    let host = host_of(&r);
    let only = match s.name(&host) {
        _ if for_neighbours => None,
        Name::Main => None,
        Name::Nobodys => {
            return (StatusCode::MISDIRECTED_REQUEST, Json(json!({ "error": "unknown-host", "message": "There's nothing here by this name." }))).into_response();
        }
        Name::Of(o, host) => {
            if let Some(to) = elsewhere(&s, &r, &host) {
                return to;
            }
            Some(o)
        }
    };
    r.extensions_mut().insert(Arc::new(Door { only, ip, peer, country }));
    next.run(r).await
}

/// People sign in at the main address, wherever they come from, as identity providers only know that one. What has nothing to do with one
/// organization isn't at the name of one.
fn elsewhere(s: &App, r: &Request, host: &str) -> Option<Response> {
    let path = r.uri().path();
    let query = r.uri().query().map(|q| format!("?{q}")).unwrap_or_default();
    let main = &s.config.address;
    if path == "/sign-in/arrive" {
        return None;
    }
    let is = |p: &str| path == p || path.starts_with(&format!("{p}/"));
    if is("/saml") || is("/mcp") || is("/oauth") || is("/.well-known") || is("/assistants") || is("/proposals") || is("/operations") || path == "/sign-in/back" || path == "/sign-in/saml/back" || path == "/sign-in/for" {
        return Some(Error::NotFound.into_response());
    }
    if path.starts_with("/view/") && path.ends_with("/sso") && r.method() == axum::http::Method::GET || is("/sign-in/saml") && query.contains("try=") {
        return Some(Redirect::to(&format!("{main}{path}{query}")).into_response());
    }
    if !is("/sign-in") {
        return None;
    }
    let mut q: Asking = Query::try_from_uri(r.uri()).map(|q: Query<Asking>| q.0).unwrap_or_default();
    let state = secret();
    q.insert("host".into(), host.into());
    let mut to = Redirect::to("/").into_response();
    if !q.contains_key("app") {
        q.insert("state".into(), print_of(&state));
        to.headers_mut().append(header::SET_COOKIE, set_cookie(s, arrives(s), &state, 600));
    }
    let at = format!("{main}/sign-in/for?{}", serde_urlencoded::to_string(&q).unwrap_or_default());
    to.headers_mut().insert(header::LOCATION, at.parse().ok()?);
    Some(to)
}

/// At the main address: whoever is signed in goes on to the name of an organization, with something to fetch a session with. Whoever isn't
/// signs in first, by whatever the organization wants.
async fn hop(State(s): State<App>, headers: HeaderMap, RawQuery(raw): RawQuery, Query(mut q): Query<Asking>) -> Result<Response> {
    let host = bare(q.get("host").map_or("", |h| h.as_str()));
    let Name::Of(o, host) = s.name(&host) else { return Err(Error::NotFound) };
    let app = waiting(&q)?;
    let t = s.clone();
    let (o2, h2, q2) = (o.clone(), headers.clone(), q.clone());
    let anew = q.contains_key("other");
    let gone = apart(move || {
        // whoever can choose is asked
        let sso = {
            let db = t.store.db();
            if !crate::sso::is_active(&db, &o2)? { "/sign-in" } else if crate::sso::is_required(&db, &o2)? { "" } else { "/sign-in/choose" }
        };
        let me = match t.whose(&h2) {
            Ok(me) if !anew => me,
            Ok(_) | Err(Error::SignIn) => return Ok(Err(sso)),
            Err(e) => return Err(e),
        };
        crate::api::is_asking(&me);
        let proof = {
            let db = t.store.db();
            match t.belongs(&db, &o2, &me.user) {
                Err(Error::Sso(_)) => return Ok(Err("")),
                r => r?,
            }
            let q = "SELECT ends FROM proofs WHERE session = ? AND organization = ? AND ends > ?";
            db.query_row(q, params![me.session, o2, t.now()], |r| r.get::<_, i64>(0)).optional()?.map(|ends| Proof { organization: o2.clone(), ends })
        };
        if let Some(app) = app {
            return Ok(Ok(t.hand_over_in(me.user, app, proof, Some(o2))));
        }
        let state = q2.get("state").filter(|s| s.len() == 64).cloned().ok_or_else(|| Error::Bad("Begin at the page of the organization.".into()))?;
        let (code, now) = (secret(), t.now());
        let mut all = t.hosts.arriving.lock().unwrap_or_else(|e| e.into_inner());
        all.retain(|_, a| now - a.time < HOP);
        if all.len() >= MOST {
            return Err(Error::TooMany);
        }
        let next = only_here(q2.get("next").map_or("/", |n| n.as_str())).to_string();
        all.insert(print_of(&code), Arriving { user: me.user, organization: o2, host: host.clone(), state, next, proof, time: now });
        Ok(Ok(format!("{}/sign-in/arrive?code={code}", t.at_host(&host))))
    }).await?;
    Ok(Redirect::to(&match gone {
        Ok(to) => to,
        Err(sso) => {
            // once is enough, or it would go round in circles
            q.remove("other");
            let back = if anew { serde_urlencoded::to_string(&q).unwrap_or_default() } else { raw.unwrap_or_default() };
            let next = serde_urlencoded::to_string([("next", format!("/sign-in/for?{back}"))]).unwrap_or_default();
            format!("{}?{next}{}", if sso.is_empty() { format!("/sign-in/saml/{o}") } else { sso.into() }, if anew { "&other=1" } else { "" })
        }
    }).into_response())
}

/// And back at that name. Only the browser that set out from there gets anything.
async fn arrive(State(s): State<App>, r: Request) -> Result<Response> {
    let headers = r.headers().clone();
    let host = host_of(&r);
    let code = Query::<Asking>::try_from_uri(r.uri()).ok().and_then(|q| q.0.get("code").cloned()).unwrap_or_default();
    let t = s.clone();
    let (next, token) = apart(move || {
        let a = t.hosts.arriving.lock().unwrap_or_else(|e| e.into_inner()).remove(&print_of(&code));
        let a = a.filter(|a| t.now() - a.time < HOP && a.host == host).ok_or_else(|| Error::Conflict("It took too long to sign in, or it was done already. Try it once more.".into()))?;
        if cookie(&headers, arrives(&t)).map(|c| print_of(&c)).as_deref() != Some(a.state.as_str()) {
            return Err(Error::Conflict("This browser didn't begin to sign in. Try it once more.".into()));
        }
        Ok((a.next, t.begin_session_in(&a.user, &device_of(&headers), a.proof.as_ref(), &a.organization)?))
    }).await?;
    let mut r = Redirect::to(&next).into_response();
    r.headers_mut().append(header::SET_COOKIE, set_cookie(&s, COOKIE, &token, 30 * 24 * 60 * 60));
    r.headers_mut().append(header::SET_COOKIE, set_cookie(&s, arrives(&s), "", 0));
    Ok(r)
}

/// Whether there's to be a certificate for a name, for a proxy that gets these by itself.
async fn allowed(State(s): State<App>, Query(q): Query<Asking>) -> StatusCode {
    let host = bare(q.get("domain").map_or("", |h| h.as_str()));
    if host == s.main_host() || s.config.names.contains(&host) || matches!(s.name(&host), Name::Of(..)) { StatusCode::OK } else { StatusCode::NOT_FOUND }
}

pub fn routes() -> Router<App> {
    Router::new().route("/sign-in/for", get(hop)).route("/sign-in/arrive", get(arrive)).route("/certificates/allowed", get(allowed))
}

pub fn api_routes() -> Router<App> {
    Router::new()
        .route("/organizations/{o}/doors", get(look).put(change))
        .route("/organizations/{o}/hosts", post(add))
        .route("/organizations/{o}/hosts/{h}", delete(remove))
        .route("/organizations/{o}/hosts/{h}/check", post(check))
}

async fn look(State(s): State<App>, Who(me): Who, Path(o): Path<String>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || {
        let hosts = s.hosts_of(&o, &me.user)?;
        let rules = rules_of(&s.store.db(), &o)?;
        let r = request::now();
        let (ip, country) = r.as_ref().map(|r| (r.ip, r.country.clone())).unwrap_or_default();
        Ok(Json(json!({ "hosts": hosts, "rules": rules, "you": { "address": ip, "country": country }, "knowsCountries": s.countries.is_there(), "server": s.main_host() })))
    }).await
}

async fn change(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Json(r): Json<Rules>) -> Result<Json<Rules>> {
    let o = checked(&o)?;
    apart(move || s.set_rules(&o, &me.user, &r).map(Json)).await
}

#[derive(Deserialize)]
struct NewHost {
    host: String,
}

async fn add(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Json(n): Json<NewHost>) -> Result<(StatusCode, Json<Host>)> {
    let o = checked(&o)?;
    apart(move || Ok((StatusCode::CREATED, Json(s.add_host(&o, &me.user, &n.host)?)))).await
}

async fn check(State(s): State<App>, Who(me): Who, Path((o, h)): Path<(String, String)>) -> Result<Json<Host>> {
    let (o, h) = (checked(&o)?, checked(&h)?);
    apart(move || s.check_host(&o, &me.user, &h).map(Json)).await
}

async fn remove(State(s): State<App>, Who(me): Who, Path((o, h)): Path<(String, String)>) -> Result<StatusCode> {
    let (o, h) = (checked(&o)?, checked(&h)?);
    apart(move || s.remove_host(&o, &me.user, &h)).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(allow: &[&str], deny: &[&str], a: &[&str], d: &[&str]) -> Rules {
        let l = |l: &[&str]| l.iter().map(|s| s.to_string()).collect();
        Rules { allow: l(allow), deny: l(deny), allow_countries: l(a), deny_countries: l(d) }.checked().unwrap()
    }

    #[test]
    fn who_gets_in_from_where() {
        let ip = |s: &str| Some(s.parse::<IpAddr>().unwrap());
        let r = rules(&["203.0.113.0/24", "2001:db8::/32", "192.168.1.5"], &["203.0.113.66"], &[], &[]);
        for (a, fine) in [("203.0.113.1", true), ("203.0.113.66", false), ("198.51.100.1", false), ("2001:db8:1::1", true), ("2001:db9::1", false), ("::ffff:203.0.113.9", true), ("192.168.1.5", true), ("192.168.1.6", false)] {
            assert_eq!(r.let_in(ip(a), None), fine, "{a}");
        }
        assert!(!r.let_in(None, None) && Rules::default().let_in(None, None), "what isn't known isn't let in if there's a rule");
        let r = rules(&["203.0.113.7"], &[], &["de", "AT"], &[]);
        assert!(r.let_in(ip("8.8.8.8"), Some("DE")) && !r.let_in(ip("8.8.8.8"), Some("US")) && !r.let_in(ip("8.8.8.8"), None) && r.let_in(ip("203.0.113.7"), Some("US")));
        let r = rules(&[], &[], &[], &["US"]);
        assert!(r.let_in(ip("8.8.8.8"), Some("DE")) && !r.let_in(ip("8.8.8.8"), Some("US")) && !r.let_in(ip("8.8.8.8"), None) && r.let_in(ip("192.168.1.6"), None), "at home there's no country");
        for bad in ["here", "1.2.3", "1.2.3.4/33", "::/129"] {
            assert!(Rules { allow: vec![bad.into()], ..Default::default() }.checked().is_err(), "{bad}");
        }
        assert!(Rules { allow_countries: vec!["Germany".into()], ..Default::default() }.checked().is_err());
    }

    #[test]
    fn names_without_ports() {
        for (a, b) in [("Diagrams.Example.com:443", "diagrams.example.com"), ("a.example.", "a.example"), ("[::1]:80", "[::1]"), ("127.0.0.1:8080", "127.0.0.1"), ("", ""), ("a.example.:80", "a.example")] {
            assert_eq!(bare(a), b);
        }
    }
}
