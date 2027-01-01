//! Letting an assistant in: somebody signs in, sees which program asks, and says what it may do in their name, and where. This is the part of
//! OAuth 2.1 that MCP asks for. What was allowed is kept as a key that's theirs, see `keys`, and ends with it.
//!
//! Any program can register, as none is known beforehand. So a name says nothing, and where somebody is sent back to is what they're shown.

use crate::api::{App, Asking, apart, me};
use crate::error::{Error, checked};
use crate::keys::{Key, Level, NewKey};
use crate::orgs::read;
use crate::policy::Access;
use crate::sql::{OptionalExtension, params};
use crate::{Service, new_id, print_of, secret};
use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use base64::Engine;
use excalidraw_rs::architecture::Id;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::Digest;
use std::collections::HashMap;

type Result<T, E = Error> = std::result::Result<T, E>;

pub const TABLES: &str = "
CREATE TABLE assistant_clients (
  id TEXT PRIMARY KEY, name TEXT NOT NULL, back TEXT NOT NULL, origin TEXT NOT NULL, created INTEGER NOT NULL, used INTEGER
) STRICT;
CREATE INDEX assistant_clients_since ON assistant_clients (created);
CREATE TABLE assistant_codes (
  print TEXT PRIMARY KEY, client TEXT NOT NULL REFERENCES assistant_clients ON DELETE CASCADE, key TEXT NOT NULL REFERENCES keys ON DELETE CASCADE,
  back TEXT NOT NULL, challenge TEXT NOT NULL, ends INTEGER NOT NULL, used INTEGER
) STRICT;
CREATE TABLE assistant_tokens (
  print TEXT PRIMARY KEY, client TEXT NOT NULL REFERENCES assistant_clients ON DELETE CASCADE, key TEXT NOT NULL REFERENCES keys ON DELETE CASCADE,
  kind TEXT NOT NULL, ends INTEGER NOT NULL, used INTEGER
) STRICT;
CREATE INDEX assistant_tokens_of ON assistant_tokens (key);
";

const MINUTE: i64 = 60 * 1000;
const DAY: i64 = 24 * 60 * MINUTE;
/// How long a program has to fetch its token after somebody said yes.
const CODE: i64 = 2 * MINUTE;
const TOKEN: i64 = 60 * MINUTE;
/// An assistant that wasn't used for so long has to ask again.
const REFRESH: i64 = 60 * DAY;
/// The answer with the next one can get lost, so the last one still does for this long.
const AGAIN: i64 = MINUTE;
/// How many programs can register in an hour from one place, and how many are kept that nobody has let in yet.
const NEW_FROM_ONE: i64 = 30;
const NEW: i64 = 5000;
/// How long one is known that was let in once, and one that never was.
const KNOWN: i64 = 400 * DAY;
const WAITS: i64 = 30 * DAY;
const START: &str = "exa_";

/// What programs are told if they ask for a token in vain. The words are those of OAuth.
struct No(&'static str, String);

impl From<Error> for No {
    fn from(e: Error) -> Self {
        No("server_error", e.told().2)
    }
}

impl From<rusqlite::Error> for No {
    fn from(e: rusqlite::Error) -> Self {
        Error::from(e).into()
    }
}

impl IntoResponse for No {
    fn into_response(self) -> Response {
        let status = match self.0 {
            "server_error" => StatusCode::INTERNAL_SERVER_ERROR,
            "invalid_client" => StatusCode::UNAUTHORIZED,
            _ => StatusCode::BAD_REQUEST,
        };
        (status, [(header::CACHE_CONTROL, "no-store")], Json(json!({ "error": self.0, "error_description": self.1 }))).into_response()
    }
}

/// Whether somebody can be sent there with a code. It's a page with a certificate, something on their own computer, or an app that has such
/// addresses for itself. What a browser would run or show by itself isn't.
fn can_go_back(url: &str) -> bool {
    if url.len() > 2000 || url.contains('#') || !url.bytes().all(|b| b.is_ascii_graphic() && !b"\\\"<>`{}|^".contains(&b)) {
        return false;
    }
    let Ok(u) = url::Url::parse(url) else { return false };
    match u.scheme() {
        "https" => u.host().is_some() && u.username().is_empty() && u.password().is_none(),
        "http" => is_here(&u) && u.username().is_empty(),
        s => !matches!(s, "javascript" | "data" | "vbscript" | "file" | "blob" | "about" | "ws" | "wss" | "ftp" | "view-source" | "filesystem" | "excalipanel") && !s.starts_with("ms-"),
    }
}

fn is_here(u: &url::Url) -> bool {
    match u.host() {
        Some(url::Host::Ipv4(a)) => a.is_loopback(),
        Some(url::Host::Ipv6(a)) => a.is_loopback(),
        Some(url::Host::Domain(d)) => d == "localhost",
        None => false,
    }
}

/// On somebody's own computer the port is another one each time.
fn is_same_place(known: &str, asked: &str) -> bool {
    if known == asked {
        return true;
    }
    let (Ok(mut a), Ok(mut b)) = (url::Url::parse(known), url::Url::parse(asked)) else { return false };
    if a.scheme() != "http" || !is_here(&a) || !is_here(&b) {
        return false;
    }
    let _ = (a.set_port(None), b.set_port(None));
    a == b
}

/// Where somebody goes back to, as they're shown it.
fn place(back: &str) -> String {
    match url::Url::parse(back) {
        Ok(u) if is_here(&u) => "a program on this computer".into(),
        Ok(u) if u.scheme() == "https" => u.host_str().unwrap_or_default().into(),
        Ok(u) => format!("the app that opens {}: addresses", u.scheme()),
        Err(_) => String::new(),
    }
}

#[derive(Deserialize)]
struct NewClient {
    client_name: Option<String>,
    redirect_uris: Vec<String>,
}

/// What somebody says yes to.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Yes {
    pub client: Id,
    pub back: String,
    pub challenge: String,
    pub organization: Id,
    #[serde(default)]
    pub landscapes: Option<Vec<Id>>,
    #[serde(default)]
    pub write: bool,
    #[serde(default)]
    pub days: Option<u32>,
}

impl Service {
    fn add_client(&self, name: &str, back: &[String], origin: &str) -> Result<Id> {
        let now = self.now();
        self.store.all(|t| {
            let since = now - 60 * MINUTE;
            if t.query_row("SELECT count(*) FROM assistant_clients WHERE created > ? AND origin = ?", params![since, origin], |r| r.get::<_, i64>(0))? >= NEW_FROM_ONE {
                return Err(Error::TooMany);
            }
            // many together don't fill it up either, nor keep others out: those go that were never let in
            let q = "DELETE FROM assistant_clients WHERE used IS NULL AND id IN (SELECT id FROM assistant_clients WHERE used IS NULL ORDER BY created DESC, id LIMIT 9223372036854775807 OFFSET ?)";
            t.execute(q, [NEW - 1])?;
            let id = new_id();
            t.execute("INSERT INTO assistant_clients (id, name, back, origin, created) VALUES (?, ?, ?, ?, ?)", params![id, name, serde_json::to_string(back)?, origin, now])?;
            Ok(id)
        })
    }

    /// The name that a program gave itself, if it may have somebody sent back to that place.
    fn client(&self, id: &str, back: &str) -> Result<String> {
        let found = self.store.db().query_row("SELECT name, back FROM assistant_clients WHERE id = ?", [id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))).optional()?;
        let (name, known) = found.ok_or(Error::NotFound)?;
        let known: Vec<String> = serde_json::from_str(&known)?;
        if !can_go_back(back) || !known.iter().any(|k| is_same_place(k, back)) {
            return Err(Error::NotFound);
        }
        Ok(name)
    }

    /// Lets a program in, and gives the code that it gets its token for.
    pub fn allow(&self, user: &str, y: &Yes) -> Result<String> {
        let name = self.client(&y.client, &y.back)?;
        if y.challenge.len() != 43 || !y.challenge.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
            return Err(Error::Bad("The program asked in a way that isn't safe. Tell whoever made it.".into()));
        }
        let n = NewKey { name, level: if y.write { Level::Write } else { Level::Read }, landscapes: y.landscapes.clone(), days: y.days };
        // the key itself isn't told to anybody, only what's made from it
        let (key, _) = self.add_assistant(&y.organization, user, &n)?;
        crate::request::note(|n| n.organization = Some(y.organization.clone()));
        let code = secret();
        self.store.db().execute("UPDATE assistant_clients SET used = ? WHERE id = ?", params![self.now(), y.client])?;
        let q = "INSERT INTO assistant_codes (print, client, key, back, challenge, ends) VALUES (?, ?, ?, ?, ?, ?)";
        self.store.db().execute(q, params![print_of(&code), y.client, key, y.back, y.challenge, self.now() + CODE])?;
        Ok(code)
    }

    /// Gives a token for a code, once. If it's tried again, somebody else has it too, so all of it ends.
    fn redeem(&self, client: &str, code: &str, back: &str, verifier: &str) -> Result<Value, No> {
        let now = self.now();
        let grant = |m: &str| No("invalid_grant", m.into());
        let found = {
            let db = self.store.db();
            let q = "SELECT c.key, c.back, c.challenge, c.ends, c.used FROM assistant_codes c WHERE c.print = ? AND c.client = ?";
            db.query_row(q, params![print_of(code), client], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, i64>(3)?, r.get::<_, Option<i64>>(4)?))).optional()?
        };
        let (key, known, challenge, ends, used) = found.ok_or_else(|| grant("There's no such code."))?;
        if used.is_some() {
            self.end_assistant(&key)?;
            return Err(grant("The code was used already."));
        }
        let made = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sha2::Sha256::digest(verifier.as_bytes()));
        if ends < now || known != back || made != challenge || !(43..=128).contains(&verifier.len()) {
            return Err(grant("The code doesn't fit, or it's too old."));
        }
        if self.store.db().execute("UPDATE assistant_codes SET used = ? WHERE print = ? AND used IS NULL", params![now, print_of(code)])? == 0 {
            self.end_assistant(&key)?;
            return Err(grant("The code was used already."));
        }
        self.tokens(client, &key)
    }

    /// Gives the next token for the one that's only there for that. Each does once.
    fn refresh(&self, client: &str, token: &str) -> Result<Value, No> {
        let now = self.now();
        let gone = || No("invalid_grant", "It doesn't work any more. Ask to be let in again.".into());
        let q = "SELECT key, ends, used FROM assistant_tokens WHERE print = ? AND client = ? AND kind = 'refresh'";
        let found = self.store.db().query_row(q, params![print_of(token), client], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, Option<i64>>(2)?))).optional()?;
        let (key, ends, used) = found.ok_or_else(gone)?;
        if used.is_some_and(|u| now - u > AGAIN) {
            // somebody else has it too
            self.end_assistant(&key)?;
        }
        if ends < now || used.is_some_and(|u| now - u > AGAIN) || !self.is_alive(&key)? {
            return Err(gone());
        }
        self.store.db().execute("UPDATE assistant_tokens SET used = COALESCE(used, ?) WHERE print = ?", params![now, print_of(token)])?;
        self.tokens(client, &key)
    }

    fn is_alive(&self, key: &str) -> Result<bool> {
        let q = "SELECT 1 FROM keys WHERE id = ? AND revoked IS NULL AND (ends IS NULL OR ends > ?)";
        Ok(self.store.db().query_row(q, params![key, self.now()], |_| Ok(())).optional()?.is_some())
    }

    fn end_assistant(&self, key: &str) -> Result<()> {
        self.store.db().execute("UPDATE keys SET revoked = ? WHERE id = ? AND revoked IS NULL", params![self.now(), key])?;
        Ok(())
    }

    fn tokens(&self, client: &str, key: &str) -> Result<Value, No> {
        let (now, token, next) = (self.now(), format!("{START}{}", secret()), secret());
        let level = self.store.all(|t| {
            for (what, kind, ends) in [(&token, "access", now + TOKEN), (&next, "refresh", now + REFRESH)] {
                t.execute("INSERT INTO assistant_tokens (print, client, key, kind, ends) VALUES (?, ?, ?, ?, ?)", params![print_of(what), client, key, kind, ends])?;
            }
            Ok(t.query_row("SELECT level FROM keys WHERE id = ?", [key], |r| r.get::<_, String>(0))?)
        })?;
        let scope = if level == "write" { "read write" } else { "read" };
        Ok(json!({ "access_token": token, "token_type": "Bearer", "expires_in": TOKEN / 1000, "refresh_token": next, "scope": scope }))
    }

    /// Who comes with a token to talk as an assistant does: somebody's assistant, or a program with a key of the organization. What the
    /// organization has decided about assistants goes for both.
    pub fn assistant(&self, token: &str) -> Result<Key> {
        let mut k = if token.starts_with(START) && token.len() < 100 {
            let now = self.now();
            let q = "SELECT k.id, k.organization, k.name, k.level, k.person FROM assistant_tokens t JOIN keys k ON k.id = t.key
                WHERE t.print = ?1 AND t.kind = 'access' AND t.ends > ?2 AND k.revoked IS NULL AND (k.ends IS NULL OR k.ends > ?2)";
            let found = self.store.db().query_row(q, params![print_of(token), now], |r| Ok(Key { id: r.get(0)?, organization: r.get(1)?, name: r.get(2)?, level: read(r.get(3)?)?, person: r.get(4)? })).optional()?;
            let k = found.ok_or(Error::SignIn)?;
            self.store.db().execute("UPDATE keys SET used = ?1 WHERE id = ?2 AND (used IS NULL OR used < ?1 - 300000)", params![now, k.id])?;
            k
        } else {
            self.key(token)?
        };
        if k.level == Level::Report {
            return Err(Error::NotAllowed("This key only tells of releases and of what runs.".into()));
        }
        match crate::orgs::settings_of(&self.store.db(), &k.organization)?.assistants.as_str() {
            "write" => k.level = k.level.min(Level::Write),
            "read" => k.level = Level::Read,
            _ => return Err(Error::NotAllowed("The organization doesn't let assistants in.".into())),
        }
        crate::keys::is_asking(&k);
        Ok(k)
    }

    /// Lets go of what can't be used any more.
    pub fn forget_assistants(&self) -> Result<usize> {
        let now = self.now();
        let db = self.store.db();
        // one that can't get another token any more isn't let in, so it shouldn't look like it
        let q = "UPDATE keys SET revoked = ?1 WHERE person IS NOT NULL AND revoked IS NULL AND created < ?2
            AND NOT EXISTS (SELECT 1 FROM assistant_tokens t WHERE t.key = keys.id AND t.kind = 'refresh' AND t.used IS NULL AND t.ends > ?1)";
        db.execute(q, params![now, now - DAY])?;
        let mut n = db.execute("DELETE FROM assistant_tokens WHERE ends < ?", [now - DAY])?;
        n += db.execute("DELETE FROM assistant_codes WHERE ends < ?", [now - DAY])?;
        let q = "DELETE FROM assistant_clients WHERE COALESCE(used, created) < CASE WHEN used IS NULL THEN ?1 ELSE ?2 END
            AND NOT EXISTS (SELECT 1 FROM assistant_tokens t WHERE t.client = assistant_clients.id)";
        n += db.execute(q, params![now - WAITS, now - KNOWN])?;
        Ok(n)
    }
}

/// For the pages of people who are signed in.
pub fn api_routes() -> Router<App> {
    Router::new().route("/assistants", get(assistants).post(allow)).route("/assistants/{k}", delete(revoke)).route("/assistants/asks", get(asks))
}

/// For the programs themselves.
pub fn routes() -> Router<App> {
    Router::new()
        .route("/.well-known/oauth-protected-resource", get(resource))
        .route("/.well-known/oauth-protected-resource/mcp", get(resource))
        .route("/.well-known/oauth-authorization-server", get(server))
        .route("/oauth/register", post(register))
        .route("/oauth/token", post(token))
}

async fn resource(State(s): State<App>) -> Json<Value> {
    let a = &s.config.address;
    Json(json!({
        "resource": format!("{a}/mcp"), "resource_name": "Excalipanel", "authorization_servers": [a], "scopes_supported": ["read", "write"], "bearer_methods_supported": ["header"],
    }))
}

async fn server(State(s): State<App>) -> Json<Value> {
    let a = &s.config.address;
    Json(json!({
        "issuer": a, "authorization_endpoint": format!("{a}/assistants/new"), "token_endpoint": format!("{a}/oauth/token"), "registration_endpoint": format!("{a}/oauth/register"),
        "response_types_supported": ["code"], "response_modes_supported": ["query"], "grant_types_supported": ["authorization_code", "refresh_token"],
        "token_endpoint_auth_methods_supported": ["none"], "code_challenge_methods_supported": ["S256"], "scopes_supported": ["read", "write"],
        "authorization_response_iss_parameter_supported": true,
    }))
}

async fn register(State(s): State<App>, b: Bytes) -> Result<Response, No> {
    // whoever has a line has many addresses there: what's given out to one begins with the same three groups
    let from = crate::viewer::from();
    let from = if from.ends_with(':') { from.split_inclusive(':').take(3).collect() } else { from };
    let n: NewClient = serde_json::from_slice(&b[..b.len().min(64 << 10)]).map_err(|e| No("invalid_client_metadata", format!("It can't be read: {e}.")))?;
    if n.redirect_uris.is_empty() || n.redirect_uris.len() > 10 || !n.redirect_uris.iter().all(|u| can_go_back(u)) {
        return Err(No("invalid_redirect_uri", "It has to be https, http on the same computer, or an address of the app's own.".into()));
    }
    // signs that turn text around or hide in it could make another name of it
    let hides = |c: char| c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}');
    let name: String = n.client_name.unwrap_or_default().chars().filter(|c| !hides(*c)).collect();
    let name: String = name.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(60).collect();
    let name = if name.is_empty() { "An assistant".to_string() } else { name };
    let (back, called) = (n.redirect_uris.clone(), name.clone());
    let id = match apart(move || s.add_client(&called, &back, &from)).await {
        Err(Error::TooMany) => return Ok(Error::TooMany.into_response()),
        r => r?,
    };
    Ok((StatusCode::CREATED, [(header::CACHE_CONTROL, "no-store")], Json(json!({
        "client_id": id, "client_name": name, "redirect_uris": n.redirect_uris, "token_endpoint_auth_method": "none", "grant_types": ["authorization_code", "refresh_token"], "response_types": ["code"],
    }))).into_response())
}

async fn token(State(s): State<App>, b: Bytes) -> Result<Response, No> {
    let f: HashMap<String, String> = serde_urlencoded::from_bytes(&b).map_err(|_| No("invalid_request", "It has to be a form.".into()))?;
    let given = |k: &str| f.get(k).cloned().ok_or_else(|| No("invalid_request", format!("{k} is missing.")));
    // a token is only ever for the one thing that's here
    if f.get("resource").is_some_and(|r| r.trim_end_matches('/') != format!("{}/mcp", s.config.address) && r.trim_end_matches('/') != s.config.address) {
        return Err(No("invalid_target", "That isn't here.".into()));
    }
    let client = given("client_id")?;
    let (t, c) = (s.clone(), client.clone());
    if !apart(move || Ok(t.store.db().query_row("SELECT 1 FROM assistant_clients WHERE id = ?", [c], |_| Ok(())).optional()?.is_some())).await? {
        // so that it registers again
        return Err(No("invalid_client", "It isn't known here, or not any more.".into()));
    }
    let done = match given("grant_type")?.as_str() {
        "authorization_code" => {
            let (code, back, verifier) = (given("code")?, given("redirect_uri")?, given("code_verifier")?);
            tokio::task::spawn_blocking(crate::request::carried(move || s.redeem(&client, &code, &back, &verifier))).await
        }
        "refresh_token" => {
            let token = given("refresh_token")?;
            tokio::task::spawn_blocking(crate::request::carried(move || s.refresh(&client, &token))).await
        }
        _ => return Err(No("unsupported_grant_type", "There's authorization_code and refresh_token.".into())),
    };
    let v = done.map_err(|e| No("server_error", e.to_string()))??;
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(v)).into_response())
}

/// Who asks to be let in, for the page where somebody decides.
async fn asks(State(s): State<App>, method: Method, headers: HeaderMap, Query(q): Query<Asking>) -> Result<Json<Value>> {
    let me = me(&s, &headers, &method).await?;
    apart(move || {
        let get = |k: &str| q.get(k).cloned().unwrap_or_default();
        let (client, back) = (checked(&get("client"))?, get("back"));
        let name = s.client(&client, &back)?;
        let mut all = vec![];
        // one that needs its single sign-on isn't offered until they came in by that
        for o in s.organizations(&me.user)?.into_iter().filter(|o| o.sign_in.is_none()) {
            let landscapes: Vec<Value> = s.landscapes(&o.id, &me.user)?.into_iter().map(|l| json!({ "id": l.id, "name": l.name, "edit": l.access == Access::Edit })).collect();
            all.push(json!({ "id": o.id, "name": o.name, "assistants": o.settings.assistants, "landscapes": landscapes }));
        }
        Ok(Json(json!({ "name": name, "place": place(&back), "organizations": all })))
    }).await
}

async fn allow(State(s): State<App>, method: Method, headers: HeaderMap, Json(y): Json<Yes>) -> Result<(StatusCode, Json<Value>)> {
    let me = me(&s, &headers, &method).await?;
    apart(move || Ok((StatusCode::CREATED, Json(json!({ "code": s.allow(&me.user, &y)?, "from": s.config.address }))))).await
}

async fn assistants(State(s): State<App>, method: Method, headers: HeaderMap) -> Result<Json<Value>> {
    let me = me(&s, &headers, &method).await?;
    apart(move || {
        let names: HashMap<Id, String> = s.organizations(&me.user)?.into_iter().map(|o| (o.id, o.name)).collect();
        let mut all = vec![];
        for k in s.assistants(&me.user)?.into_iter().filter(|k| k.revoked.is_none() && k.ends.is_none_or(|e| e > s.now())) {
            let o: Id = s.store.db().query_row("SELECT organization FROM keys WHERE id = ?", [&k.id], |r| r.get(0))?;
            if me.alone && !names.contains_key(&o) {
                continue;
            }
            let mut v = json!(k);
            v["organization"] = json!(names.get(&o));
            all.push(v);
        }
        Ok(Json(json!(all)))
    }).await
}

async fn revoke(State(s): State<App>, method: Method, headers: HeaderMap, Path(k): Path<String>) -> Result<StatusCode> {
    let (me, k) = (me(&s, &headers, &method).await?, checked(&k)?);
    apart(move || {
        // also after leaving the organization
        let o: Option<Id> = s.store.db().query_row("SELECT organization FROM keys WHERE id = ? AND person = ?", params![k, me.user], |r| r.get(0)).optional()?;
        if me.alone && let Some(o) = &o {
            crate::sso::fits(&s.store.db(), o, &me.user)?;
        }
        s.revoke_key(&o.ok_or(Error::NotFound)?, &me.user, &k)
    }).await?;
    Ok(StatusCode::NO_CONTENT)
}
