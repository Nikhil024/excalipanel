//! What can be asked over HTTP. Nothing is decided here: each answer is one question to `Service` or `Hub`.

use crate::error::{Error, Result, checked};
use crate::hub::{Event, MOST_MISSED, with_images};
use crate::identity::{COOKIE, Me, STATE, Signed, Waiting, cookie};
use crate::orgs::{Caller, caller};
use crate::policy::{Access, Right, Role};
use crate::{Service, audit, request, store};
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Query, RawQuery, Request as Asked, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::sse::{self, Sse};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use excalidraw_rs::architecture::review::{Told, told_to};
use excalidraw_rs::architecture::shared::Request;
use excalidraw_rs::architecture::{Id, Project, SCHEMA, Scope};
use excalidraw_rs::model::FileData;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::broadcast::error::RecvError;

pub type App = Arc<Service>;
pub(crate) type Asking = HashMap<String, String>;

const MB: usize = 1 << 20;

/// Does something with the database away from what waits for others.
pub async fn apart<T: Send + 'static>(f: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
    tokio::task::spawn_blocking(request::carried(f)).await.map_err(|e| Error::Broken(format!("a task: {e}")))?
}

/// Who asks. What changes something can't be asked for by a page of somebody else, for which the browser would send the cookie.
pub async fn me(s: &App, headers: &HeaderMap, method: &Method) -> Result<Me> {
    let (s, headers, changes) = (s.clone(), headers.clone(), !matches!(*method, Method::GET | Method::HEAD));
    apart(move || {
        let me = s.whose(&headers)?;
        if changes && me.by_cookie && headers.get("x-excalipanel").is_none() {
            return Err(Error::NotAllowed("The header X-Excalipanel is missing.".into()));
        }
        // a page that somebody edits on is for them alone, even if somebody else signs in with the same browser
        if headers.get("x-excalipanel-as").is_some_and(|u| u.as_bytes() != me.user.as_bytes()) {
            return Err(Error::SignIn);
        }
        is_asking(&me);
        Ok(me)
    }).await
}

/// From here on it's known who the request that's being answered is from.
pub(crate) fn is_asking(me: &Me) {
    if let Some(r) = request::now() {
        let _ = r.me.set(me.clone());
    }
}

/// Who asks, and what they may do with the landscape in the address.
pub async fn on_landscape(s: &App, headers: &HeaderMap, method: &Method, id: &str, right: Right) -> Result<(Me, Caller)> {
    let me = me(s, headers, method).await?;
    let (s, id, user) = (s.clone(), checked(id)?, me.user.clone());
    let c = apart(move || {
        let c = caller(&s.store.db(), &id, &user)?;
        c.check(right)?;
        Ok(c)
    }).await?;
    Ok((me, c))
}

pub fn router(s: App) -> Router {
    let api = Router::new()
        .route("/me", get(who_am_i).patch(change_me))
        .route("/sessions", get(sessions).delete(end_others))
        .route("/sessions/{id}", delete(end_session))
        .route("/sessions/app", post(hand_off))
        .route("/sign-out", post(sign_out))
        .route("/organizations", get(organizations).post(add_organization))
        .route("/organizations/{o}", get(organization).patch(change_organization).delete(delete_organization))
        .route("/organizations/{o}/members", get(members))
        .route("/organizations/{o}/members/{u}", get(grants).patch(change_member).delete(remove_member))
        .route("/organizations/{o}/landscapes", get(landscapes).post(add_landscape))
        .route("/organizations/{o}/search", get(search))
        .route("/landscapes/{l}", get(landscape).delete(delete_landscape))
        .route("/landscapes/{l}/project", get(project))
        .route("/landscapes/{l}/events", get(events))
        .route("/landscapes/{l}/requests", post(ask))
        .route("/landscapes/{l}/images/{i}", get(image).put(put_image))
        .route("/landscapes/{l}/files/{i}", get(attached).put(put_attached))
        .route("/landscapes/{l}/export", get(export))
        .route("/landscapes/{l}/file", get(file))
        .route("/landscapes/{l}/presence", post(presence))
        .merge(crate::pages::api_routes())
        .merge(crate::browser::api_routes())
        .merge(crate::comments::routes())
        .merge(crate::links::routes())
        .merge(crate::boards::routes())
        .merge(crate::delivery::api_routes())
        .merge(crate::memories::api_routes())
        .merge(crate::running::api_routes())
        .merge(crate::dashboards::api_routes())
        .merge(crate::webpage::api_routes())
        .merge(crate::reviews::routes())
        .merge(crate::following::routes())
        .merge(crate::digests::api_routes())
        .merge(crate::v1::routes())
        .fallback(async || Error::NotFound)
        .layer(DefaultBodyLimit::max(64 * MB))
        .layer(middleware::from_fn_with_state(s.clone(), known_first));
    Router::new()
        .route("/health", get(health))
        .route("/sign-in", get(sign_in))
        .route("/sign-in/back", get(signed_in))
        .nest("/api", api)
        .merge(crate::pages::routes())
        .merge(crate::browser::routes())
        .merge(crate::sso::routes())
        .merge(crate::delivery::routes())
        .merge(crate::digests::routes())
        .merge(crate::doors::routes())
        .merge(crate::assistants::routes())
        .merge(crate::mcp::routes())
        .layer(middleware::from_fn(crate::pages::told))
        .merge(crate::viewer::routes())
        .merge(crate::boards::for_guests())
        .layer(middleware::from_fn_with_state(s.clone(), audit::kept))
        .layer(middleware::from_fn_with_state(s.clone(), crate::doors::gate))
        .layer(middleware::from_fn_with_state(s.clone(), locked))
        .layer(middleware::from_fn(careful))
        .with_state(s)
}

/// Nobody sends something large before it's known who they are. Operations for programs look at that themselves.
async fn known_first(State(s): State<App>, r: Asked, next: Next) -> Response {
    let length = r.headers().get(header::CONTENT_LENGTH).and_then(|l| l.to_str().ok()?.parse::<usize>().ok());
    let small = r.method() == Method::GET || length.is_some_and(|l| l <= 64 << 10) || length.is_none() && !r.headers().contains_key(header::TRANSFER_ENCODING);
    if !small && !r.uri().path().starts_with("/v1/") {
        let (headers, method) = (r.headers().clone(), r.method().clone());
        if let Err(e) = me(&s, &headers, &method).await {
            return e.into_response();
        }
    }
    next.run(r).await
}

/// Without the key of the data there's nothing to answer with.
async fn locked(State(s): State<App>, r: Asked, next: Next) -> Response {
    if s.store.is_locked() { Error::Locked.into_response() } else { next.run(r).await }
}

/// What every answer has, whatever it is.
async fn careful(r: Asked, next: Next) -> Response {
    let private = ["/api", "/sign-in", "/saml"].iter().any(|p| r.uri().path().starts_with(p));
    let mut a = next.run(r).await;
    let h = a.headers_mut();
    let mut put = |k: header::HeaderName, v: &'static str| {
        h.entry(k).or_insert(HeaderValue::from_static(v));
    };
    put(header::X_CONTENT_TYPE_OPTIONS, "nosniff");
    put(header::REFERRER_POLICY, "no-referrer");
    put(header::CONTENT_SECURITY_POLICY, "default-src 'none'; frame-ancestors 'none'");
    if private {
        put(header::CACHE_CONTROL, "no-store");
    }
    a
}

async fn health(State(s): State<App>) -> Result<Json<Value>> {
    apart(move || {
        s.store.db().query_row("SELECT 1", [], |_| Ok(()))?;
        Ok(Json(json!({ "fine": true, "version": env!("CARGO_PKG_VERSION") })))
    }).await
}

// ----------------------------------------------------------------------- signing in

pub(crate) fn device_of(h: &HeaderMap) -> String {
    let agent = h.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).unwrap_or_default();
    let find = |l: &[&'static str]| l.iter().find(|w| agent.contains(**w)).copied();
    let browser = find(&["Firefox", "Edg", "Chrome", "Safari"]).map_or("A browser", |b| if b == "Edg" { "Edge" } else { b });
    match find(&["Windows", "Android", "iPhone", "iPad", "Mac OS", "Linux"]) {
        Some(on) => format!("{browser} on {}", on.replace("Mac OS", "a Mac")),
        None => browser.into(),
    }
}

pub(crate) fn set_cookie(s: &App, name: &str, value: &str, seconds: i64) -> HeaderValue {
    let secure = if s.config.is_secure() { "; Secure" } else { "" };
    HeaderValue::from_str(&format!("{name}={value}; Path=/; HttpOnly; SameSite=Lax; Max-Age={seconds}{secure}")).expect("nothing odd is in it")
}

/// The app that somebody signs in from, if they do.
pub(crate) fn waiting(q: &Asking) -> Result<Option<Waiting>> {
    Ok(match q.get("app") {
        None => None,
        Some(p) => {
            let port = p.parse::<u16>().ok().filter(|p| *p >= 1024).ok_or_else(|| Error::Bad("The app can't be reached there.".into()))?;
            let word = |k: &str| q.get(k).filter(|v| (20..=128).contains(&v.len()) && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')).cloned();
            let (Some(state), Some(challenge)) = (word("state"), word("challenge")) else { return Err(Error::Bad("The app didn't say all that's needed.".into())) };
            Some(Waiting { port, state, challenge, device: q.get("device").cloned().unwrap_or("Excalipanel".into()) })
        }
    })
}

async fn sign_in(State(s): State<App>, RawQuery(raw): RawQuery, Query(q): Query<Asking>) -> Result<Response> {
    let app = waiting(&q)?;
    if !q.contains_key("with") && (app.is_some() || s.accounts.on) {
        // from the app nobody has said yet how they'd like to sign in, if there's a choice. And a password is asked for by a page
        let t = s.clone();
        if s.accounts.on || apart(move || Ok(t.store.db().query_row("SELECT EXISTS (SELECT 1 FROM sso WHERE active <> 0)", [], |r| r.get::<_, bool>(0))?)).await? {
            return Ok(Redirect::to(&format!("/sign-in/choose?{}", raw.unwrap_or_default())).into_response());
        }
    }
    let next = q.get("next").map_or("/", |n| n.as_str());
    let (to, state) = s.identity.begin(s.now(), next, app, q.contains_key("other")).await?;
    let mut r = Redirect::to(&to).into_response();
    r.headers_mut().append(header::SET_COOKIE, set_cookie(&s, STATE, &state, 600));
    Ok(r)
}

async fn signed_in(State(s): State<App>, headers: HeaderMap, Query(q): Query<Asking>) -> Result<Response> {
    let get = |k: &str| q.get(k).cloned().unwrap_or_default();
    if let Some(e) = q.get("error") {
        eprintln!("signing in: the provider says {e:?}");
        return Err(Error::Conflict("The identity provider didn't sign you in.".into()));
    }
    let done = s.signed_in(&get("state"), &get("code"), cookie(&headers, STATE).as_deref(), &device_of(&headers)).await?;
    let mut r = match done {
        Signed::Browser { token, next } => {
            let mut r = Redirect::to(&next).into_response();
            r.headers_mut().append(header::SET_COOKIE, set_cookie(&s, COOKIE, &token, 30 * 24 * 60 * 60));
            r
        }
        Signed::App(to) => Redirect::to(&to).into_response(),
    };
    r.headers_mut().append(header::SET_COOKIE, set_cookie(&s, STATE, "", 0));
    Ok(r)
}

#[derive(Deserialize)]
struct HandOff {
    code: String,
    verifier: String,
}

async fn hand_off(State(s): State<App>, headers: HeaderMap, Json(h): Json<HandOff>) -> Result<Json<Value>> {
    let had = crate::v1::bearer(&headers).ok().map(String::from);
    apart(move || Ok(Json(json!({ "token": s.hand_off(&h.code, &h.verifier, had.as_deref())? })))).await
}

async fn sign_out(State(s): State<App>, method: Method, headers: HeaderMap) -> Result<Response> {
    let me = me(&s, &headers, &method).await?;
    let t = s.clone();
    apart(move || t.end_session(&me, Some(&me.session))).await?;
    let mut r = StatusCode::NO_CONTENT.into_response();
    r.headers_mut().append(header::SET_COOKIE, set_cookie(&s, COOKIE, "", 0));
    Ok(r)
}

async fn who_am_i(State(s): State<App>, method: Method, headers: HeaderMap) -> Result<Json<Value>> {
    let me = me(&s, &headers, &method).await?;
    apart(move || {
        let founder = !me.alone && (s.config.founders.is_empty() || s.config.founders.contains(&me.email.to_lowercase())) && s.has_room(&s.store.db())?;
        Ok(Json(json!({
            "user": me.user, "name": me.name, "email": me.email, "session": me.session, "alone": me.alone, "preferences": s.preferences(&me)?,
            "organizations": s.organizations(&me.user)?, "canAddOrganizations": founder,
        })))
    }).await
}

#[derive(Deserialize)]
struct NewMe {
    name: Option<String>,
    preferences: Option<Value>,
}

async fn change_me(State(s): State<App>, method: Method, headers: HeaderMap, Json(n): Json<NewMe>) -> Result<StatusCode> {
    let me = me(&s, &headers, &method).await?;
    apart(move || s.change_me(&me, n.name.as_deref(), n.preferences.as_ref())).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn sessions(State(s): State<App>, method: Method, headers: HeaderMap) -> Result<Json<Value>> {
    let me = me(&s, &headers, &method).await?;
    apart(move || Ok(Json(json!(s.sessions(&me)?)))).await
}

async fn end_session(State(s): State<App>, method: Method, headers: HeaderMap, Path(id): Path<String>) -> Result<StatusCode> {
    let (me, id) = (me(&s, &headers, &method).await?, checked(&id)?);
    apart(move || s.end_session(&me, Some(&id))).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn end_others(State(s): State<App>, method: Method, headers: HeaderMap) -> Result<StatusCode> {
    let me = me(&s, &headers, &method).await?;
    apart(move || s.end_session(&me, None)).await?;
    Ok(StatusCode::NO_CONTENT)
}

// -------------------------------------------------------------------- organizations

async fn organizations(State(s): State<App>, method: Method, headers: HeaderMap) -> Result<Json<Value>> {
    let me = me(&s, &headers, &method).await?;
    apart(move || Ok(Json(json!(s.organizations(&me.user)?)))).await
}

#[derive(Deserialize)]
struct Named {
    name: String,
}

async fn add_organization(State(s): State<App>, method: Method, headers: HeaderMap, Json(n): Json<Named>) -> Result<(StatusCode, Json<Value>)> {
    let me = me(&s, &headers, &method).await?;
    apart(move || Ok((StatusCode::CREATED, Json(json!(s.add_organization(&me.user, &n.name)?))))).await
}

async fn organization(State(s): State<App>, method: Method, headers: HeaderMap, Path(o): Path<String>) -> Result<Json<Value>> {
    let (me, o) = (me(&s, &headers, &method).await?, checked(&o)?);
    apart(move || Ok(Json(json!(s.organization(&o, &me.user)?)))).await
}

#[derive(Deserialize)]
struct NewOrganization {
    name: Option<String>,
    #[serde(default)]
    settings: Map<String, Value>,
}

async fn change_organization(State(s): State<App>, method: Method, headers: HeaderMap, Path(o): Path<String>, Json(n): Json<NewOrganization>) -> Result<Json<Value>> {
    let (me, o) = (me(&s, &headers, &method).await?, checked(&o)?);
    apart(move || Ok(Json(json!(s.change_organization(&o, &me.user, n.name.as_deref(), &n.settings)?)))).await
}

async fn delete_organization(State(s): State<App>, method: Method, headers: HeaderMap, Path(o): Path<String>) -> Result<StatusCode> {
    let (me, o) = (me(&s, &headers, &method).await?, checked(&o)?);
    apart(move || s.delete_organization(&o, &me.user)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn members(State(s): State<App>, method: Method, headers: HeaderMap, Path(o): Path<String>) -> Result<Json<Value>> {
    let (me, o) = (me(&s, &headers, &method).await?, checked(&o)?);
    apart(move || Ok(Json(json!(s.members(&o, &me.user)?)))).await
}

async fn grants(State(s): State<App>, method: Method, headers: HeaderMap, Path((o, u)): Path<(String, String)>) -> Result<Json<Value>> {
    let (me, o, u) = (me(&s, &headers, &method).await?, checked(&o)?, checked(&u)?);
    apart(move || Ok(Json(json!({ "grants": s.grants(&o, &me.user, &u)?.into_iter().collect::<HashMap<_, _>>() })))).await
}

#[derive(Deserialize)]
struct NewMember {
    role: Option<Role>,
    everywhere: Option<Access>,
    /// By landscape. Nothing takes the grant away, so `everywhere` counts again.
    #[serde(default)]
    grants: HashMap<Id, Option<Access>>,
}

async fn change_member(State(s): State<App>, method: Method, headers: HeaderMap, Path((o, u)): Path<(String, String)>, Json(n): Json<NewMember>) -> Result<StatusCode> {
    let (me, o, u) = (me(&s, &headers, &method).await?, checked(&o)?, checked(&u)?);
    apart(move || s.change_member(&o, &me.user, &u, n.role, n.everywhere, &n.grants.into_iter().collect::<Vec<_>>())).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn remove_member(State(s): State<App>, method: Method, headers: HeaderMap, Path((o, u)): Path<(String, String)>) -> Result<StatusCode> {
    let (me, o, u) = (me(&s, &headers, &method).await?, checked(&o)?, checked(&u)?);
    apart(move || s.remove_member(&o, &me.user, &u)).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ----------------------------------------------------------------------- landscapes

async fn landscapes(State(s): State<App>, method: Method, headers: HeaderMap, Path(o): Path<String>) -> Result<Json<Value>> {
    let (me, o) = (me(&s, &headers, &method).await?, checked(&o)?);
    apart(move || Ok(Json(json!(s.landscapes(&o, &me.user)?)))).await
}

#[derive(Deserialize)]
struct NewLandscape {
    /// The same one again gives the landscape that's there already.
    request: Id,
    /// For an empty one.
    name: Option<String>,
    /// As in a file, with its images.
    project: Option<Value>,
}

async fn add_landscape(State(s): State<App>, method: Method, headers: HeaderMap, Path(o): Path<String>, Json(n): Json<NewLandscape>) -> Result<(StatusCode, Json<Value>)> {
    let (me, o) = (me(&s, &headers, &method).await?, checked(&o)?);
    apart(move || {
        // one with a project has the name that's in it
        let name = n.name.filter(|_| n.project.is_none());
        let id = s.new_landscape(&o, &me.user, &n.request, name.as_deref(), n.project)?;
        Ok((StatusCode::CREATED, Json(json!(s.landscape_info(&id, &me.user)?))))
    }).await
}

async fn landscape(State(s): State<App>, method: Method, headers: HeaderMap, Path(l): Path<String>) -> Result<Json<Value>> {
    let (me, c) = on_landscape(&s, &headers, &method, &l, Right::Browse).await?;
    apart(move || {
        let mut v = json!(s.landscape_info(&l, &me.user)?);
        (v["teams"], v["settings"]) = (json!(c.teams), json!(c.settings));
        let rights = [("change", Right::Change), ("comment", Right::Comment), ("export", Right::Export), ("share", Right::Share), ("replace", Right::Replace), ("manage", Right::Manage)];
        v["may"] = rights.into_iter().filter(|r| c.may(r.1)).map(|r| r.0).collect();
        Ok(Json(v))
    }).await
}

async fn delete_landscape(State(s): State<App>, method: Method, headers: HeaderMap, Path(l): Path<String>) -> Result<StatusCode> {
    let (me, _) = on_landscape(&s, &headers, &method, &l, Right::Manage).await?;
    apart(move || s.delete_landscape(&l, &me.user)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Which version of a project's file an app reads. Those of before the third don't say.
fn reads(q: &Asking) -> u64 {
    q.get("reads").and_then(|r| r.parse().ok()).unwrap_or(2)
}

/// Says why an app can't have a landscape, in place of sending it what it can't read.
fn readable(p: &excalidraw_rs::architecture::Project, reads: u64) -> Result<()> {
    match p.schema() {
        n if n > reads => Err(Error::Conflict("There are contracts, channels or documents in this landscape, which this version of the app doesn't know. Get the newer version, or open it in a browser. What you did here and isn't sent yet stays on this computer.".into())),
        _ => Ok(()),
    }
}

/// All of a landscape but for its images, and the number of its last change.
async fn project(State(s): State<App>, method: Method, headers: HeaderMap, Path(l): Path<String>, Query(q): Query<Asking>) -> Result<Response> {
    let (me, _) = on_landscape(&s, &headers, &method, &l, Right::Browse).await?;
    apart(move || {
        let (p, seq, hidden) = s.hub.look(&l, |x| (x.project_for(&me.user), x.seq, x.images_hidden_from(&me.user)))?;
        readable(&p, reads(&q))?;
        let project = String::from_utf8(store::to_json(&p)?).expect("JSON is text");
        let images = serde_json::to_string(&s.store.image_prints(&l)?.into_iter().map(|i| i.0).filter(|i| !hidden.contains(i)).collect::<Vec<_>>())?;
        Ok(([(header::CONTENT_TYPE, "application/json")], format!("{{\"seq\":{seq},\"of\":\"{}\",\"images\":{images},\"project\":{project}}}", s.store.name()?)).into_response())
    }).await
}

/// `?reason=` is why an admin does it although the landscape is only changed by proposals.
async fn ask(State(s): State<App>, method: Method, headers: HeaderMap, Path(l): Path<String>, Query(q): Query<Asking>, Json(r): Json<Request>) -> Result<Response> {
    let (me, _) = on_landscape(&s, &headers, &method, &l, Right::Browse).await?;
    if let (Some(why), Some(now)) = (q.get("reason"), request::now()) {
        let _ = now.around.set(why.clone());
    }
    let d = apart(move || s.hub.ask(&l, &me.user, &r)).await?;
    Ok(Json(&*d).into_response())
}

async fn image(State(s): State<App>, method: Method, headers: HeaderMap, Path((l, i)): Path<(String, String)>) -> Result<Response> {
    on_landscape(&s, &headers, &method, &l, Right::Browse).await?;
    apart(move || {
        let f = s.store.image(&l, &i)?.ok_or(Error::NotFound)?;
        let bytes = f.bytes().ok_or(Error::NotFound)?;
        // whatever it says it is, it's never run
        let mime = if f.mime_type.starts_with("image/") { f.mime_type } else { "application/octet-stream".into() };
        let mime = HeaderValue::from_str(&mime).map_err(|_| Error::NotFound)?;
        Ok(([(header::CONTENT_TYPE, mime), (header::CONTENT_DISPOSITION, HeaderValue::from_static("attachment"))], bytes).into_response())
    }).await
}

async fn put_image(State(s): State<App>, method: Method, headers: HeaderMap, Path((l, i)): Path<(String, String)>, body: Bytes) -> Result<StatusCode> {
    on_landscape(&s, &headers, &method, &l, Right::Change).await?;
    let i = checked(&i).map_err(|_| Error::Bad("The image has an id that can't be.".into()))?;
    let mime = headers.get(header::CONTENT_TYPE).and_then(|h| h.to_str().ok()).unwrap_or_default().to_string();
    if !mime.starts_with("image/") || body.is_empty() || body.len() > 20 * MB {
        return Err(Error::Bad("This isn't an image, or it's too large.".into()));
    }
    apart(move || {
        let mut f = FileData::from_bytes(&mime, &body);
        f.id = i;
        s.store.put_image(&l, &f)
    }).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Types of files that a browser does nothing with but show them, if it shows them at all. Everything else is only bytes.
const HARMLESS: [&str; 7] = ["image/png", "image/jpeg", "image/gif", "image/webp", "image/bmp", "application/pdf", "text/plain"];

/// What's attached to a document, to be saved. It's never shown as a page of this server, whatever is in it.
async fn attached(State(s): State<App>, method: Method, headers: HeaderMap, Path((l, i)): Path<(String, String)>) -> Result<Response> {
    on_landscape(&s, &headers, &method, &l, Right::Browse).await?;
    apart(move || {
        // only what something that they can see has, and not whatever was ever sent
        let name = s.hub.look(&l, |x| x.project().attached_name(&i))?.ok_or(Error::NotFound)?;
        let f = s.store.image(&l, &i)?.ok_or(Error::NotFound)?;
        Ok(as_download(&name, &f.mime_type, f.bytes().ok_or(Error::NotFound)?))
    }).await
}

pub(crate) fn as_download(name: &str, mime: &str, bytes: Vec<u8>) -> Response {
    let mime = HARMLESS.into_iter().find(|h| *h == mime).unwrap_or("application/octet-stream");
    let name = excalidraw_rs::architecture::documents::file_name(name);
    // the letters that every program knows, and then the name as it is
    let plain: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ' ') { c } else { '_' }).collect();
    let whole: String = name.bytes().map(|b| if b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_') { char::from(b).to_string() } else { format!("%{b:02X}") }).collect();
    let about = HeaderValue::from_str(&format!("attachment; filename=\"{plain}\"; filename*=UTF-8''{whole}")).unwrap_or(HeaderValue::from_static("attachment"));
    let mut r = ([(header::CONTENT_TYPE, HeaderValue::from_static(mime)), (header::CONTENT_DISPOSITION, about)], bytes).into_response();
    r.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("default-src 'none'; sandbox"));
    r
}

/// Keeps a file before the change that attaches it is asked for, as with images.
async fn put_attached(State(s): State<App>, method: Method, headers: HeaderMap, Path((l, i)): Path<(String, String)>, body: Bytes) -> Result<StatusCode> {
    on_landscape(&s, &headers, &method, &l, Right::Change).await?;
    let i = checked(&i).map_err(|_| Error::Bad("The file has an id that can't be.".into()))?;
    if body.is_empty() || body.len() as u64 > excalidraw_rs::architecture::MOST_ATTACHED {
        return Err(Error::Bad("There's nothing in this file, or it's too large.".into()));
    }
    // what it says it is counts for nothing
    apart(move || {
        let mut f = FileData::from_bytes(excalidraw_rs::architecture::documents::type_of("", &body), &body);
        f.id = i;
        s.store.put_image(&l, &f)
    }).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The names of what somebody may look at, in all landscapes of an organization.
async fn search(State(s): State<App>, method: Method, headers: HeaderMap, Path(o): Path<String>, Query(q): Query<Asking>) -> Result<Json<Value>> {
    let (me, o) = (me(&s, &headers, &method).await?, checked(&o)?);
    apart(move || {
        let all = s.search(&o, &me.user, q.get("q").map_or("", |t| t.as_str()), None, 20)?;
        Ok(Json(all.into_iter().take(100).map(|f| json!({ "landscape": f.landscape, "in": f.within, "target": f.hit.target, "name": f.hit.name, "place": f.hit.place })).collect()))
    }).await
}

/// The model as JSON, for other programs. Which version or proposal it's of is said by its id.
async fn export(State(s): State<App>, method: Method, headers: HeaderMap, Path(l): Path<String>, Query(q): Query<Asking>) -> Result<Json<Value>> {
    let (_, c) = on_landscape(&s, &headers, &method, &l, Right::Export).await?;
    debug_assert!(c.may(Right::Export));
    apart(move || {
        let of = |k: &str| q.get(k).map(|v| checked(v)).transpose();
        let scope = match (of("object")?, of("diagram")?, of("domain")?, of("flow")?) {
            (Some(i), ..) => Scope::Object(i),
            (_, Some(i), ..) => Scope::Diagram(i),
            (_, _, Some(i), _) => Scope::Domain(i),
            (.., Some(i)) => Scope::Flow(i),
            _ => Scope::Landscape,
        };
        let (version, draft) = (of("version")?, of("draft")?);
        let made = s.hub.look(&l, |x| {
            let p = x.project();
            let (m, revision, label) = match (&version, &draft) {
                // one that isn't there is never replaced by how things are now
                (Some(v), _) => p.versions.iter().find(|x| x.id == *v).map(|v| (&*v.model, v.revision, format!("Version “{}”, revision {}", v.name, v.revision)))?,
                (_, Some(d)) => p.drafts.iter().find(|x| x.id == *d).map(|d| (&d.model, d.revision, format!("Proposal “{}”, revision {}", d.name, d.revision)))?,
                _ => (&p.model, p.revision, String::new()),
            };
            excalidraw_rs::architecture::Export { model: m, project: &p.id, revision, label, scope, redact: true, time: s.now() }.run()
        })?;
        Ok(Json(json!(made.ok_or(Error::NotFound)?)))
    }).await
}

/// All of it as a file of one's own, with images. It's a copy: nothing leads back from it.
async fn file(State(s): State<App>, method: Method, headers: HeaderMap, Path(l): Path<String>) -> Result<Response> {
    on_landscape(&s, &headers, &method, &l, Right::Export).await?;
    apart(move || {
        let mut p = as_file(&s, &l)?;
        // another project than the one that's here, so that neither is ever taken for the other
        p.id = crate::new_id();
        Ok(([(header::CONTENT_TYPE, "application/json"), (header::CONTENT_DISPOSITION, "attachment")], p.to_file()).into_response())
    }).await
}

/// Where somebody is, for others who look at the same. It's told on and never kept.
#[derive(Deserialize)]
struct Place {
    /// Another one for each window, made by it.
    at: Id,
    #[serde(default)]
    diagram: Option<Id>,
    /// The version or proposal that's looked at. Nothing for how things are now.
    #[serde(default)]
    shown: Option<Id>,
    #[serde(default)]
    point: Option<[f64; 2]>,
    #[serde(default)]
    gone: bool,
}

async fn presence(State(s): State<App>, method: Method, headers: HeaderMap, Path(l): Path<String>, Json(p): Json<Place>) -> Result<StatusCode> {
    let (me, _) = on_landscape(&s, &headers, &method, &l, Right::Browse).await?;
    checked(&p.at)?;
    for i in p.diagram.iter().chain(&p.shown) {
        checked(i)?;
    }
    if p.point.is_some_and(|x| !x.iter().all(|v| v.is_finite())) {
        return Err(Error::Bad("This isn't a place.".into()));
    }
    apart(move || {
        let hidden = s.preferences(&me)?["presence"] == false;
        // whoever works on what only they see isn't anywhere for others
        let gone = p.gone || hidden || p.shown.as_ref().is_some_and(|d| s.hub.look(&l, |x| x.is_hidden(d)).unwrap_or(true));
        let data = if gone { json!({ "at": p.at, "gone": true }) } else { json!({ "at": p.at, "user": me.user, "name": me.name, "diagram": p.diagram, "shown": p.shown, "point": p.point }) };
        s.hub.tell(&l, "presence", data, None);
        Ok(())
    }).await?;
    Ok(StatusCode::NO_CONTENT)
}

// --------------------------------------------------------------------------- events

/// Whoever stops to listen isn't there any more, however that comes.
struct Left {
    s: App,
    landscape: Id,
    at: Option<Id>,
}

impl Drop for Left {
    fn drop(&mut self) {
        if let Some(at) = self.at.take() {
            self.s.hub.tell(&self.landscape, "presence", json!({ "at": at, "gone": true }), None);
        }
    }
}

/// Tells of each change after a number, in order, and of what else happens, for as long as whoever listens may.
async fn events(State(s): State<App>, method: Method, headers: HeaderMap, Path(l): Path<String>, Query(q): Query<Asking>) -> Result<Response> {
    let (me, _) = on_landscape(&s, &headers, &method, &l, Right::Browse).await?;
    let last = headers.get("last-event-id").and_then(|h| h.to_str().ok()).or(q.get("after").map(|a| a.as_str()));
    let after: u64 = last.and_then(|a| a.parse().ok()).ok_or_else(|| Error::Bad("It has to say after which change.".into()))?;
    let (send, get) = tokio::sync::mpsc::channel::<std::result::Result<sse::Event, std::convert::Infallible>>(64);
    let mut rights = s.hub.rights();
    let (t, id, of) = (s.clone(), l.clone(), q.get("of").cloned());
    let (level, who) = (reads(&q), me.user.clone());
    // listening begins before what was missed is looked up, so nothing falls in between
    let (missed, mut news) = apart(move || {
        let (_, news) = t.hub.listen(&id)?;
        if level < SCHEMA {
            t.hub.look(&id, |x| readable(&x.project_for(&who), level))??;
        }
        // a copy of what came after a backup that the server went back to has nothing in common with it
        let ours = of.is_none_or(|n| t.store.name().is_ok_and(|x| x == n)) && after <= t.store.seq(&id)?;
        Ok((if ours { t.store.changes_after(&id, after, MOST_MISSED)? } else { None }, news))
    }).await?;
    // the task that listens isn't a part of this request any more, but it's still this person who does
    let asking = request::now();
    let left = Left { s: s.clone(), landscape: l.clone(), at: q.get("as").and_then(|a| checked(a).ok()) };
    tokio::spawn(async move {
        let _left = left;
        let change = |d: &excalidraw_rs::architecture::shared::Delta| sse::Event::default().event("change").id(d.seq.to_string()).data(serde_json::to_string(d).unwrap_or_default());
        let word = |w: &str| sse::Event::default().event(w).data("{}");
        // what's only for somebody else isn't told, and what they see for the first time they get with all the rest. So is what their app doesn't know
        let known = |d: &excalidraw_rs::architecture::shared::Delta| (level >= SCHEMA || d.schema() <= level).then(|| change(d));
        let for_me = |d: &excalidraw_rs::architecture::shared::Delta| match told_to(d, Some(&me.user)) {
            Told::All => known(d),
            Told::Some(d) => known(&d),
            Told::Anew => None,
        };
        let missed = missed.filter(|l| l.iter().all(|d| told_to(d, Some(&me.user)) != Told::Anew));
        let Some(missed) = missed else {
            let _ = send.send(Ok(word("behind"))).await;
            return;
        };
        let mut at = after;
        for d in &missed {
            at = d.seq;
            // it asks for all of it then, and is told why it can't have that, or gets it if that's gone by now
            let Some(e) = for_me(d) else {
                let _ = send.send(Ok(word("behind"))).await;
                return;
            };
            if send.send(Ok(e)).await.is_err() {
                return;
            }
        }
        // from here on whoever listens has everything
        if send.send(Ok(word("ready"))).await.is_err() {
            return;
        }
        // nothing if they're only to sign in once more
        let still = async |s: &App| -> Option<bool> {
            let (s, l, user, session) = (s.clone(), l.clone(), me.user.clone(), me.session.clone());
            let r = request::later(asking.as_ref(), s.now());
            let t = s.clone();
            let done = request::within(r, apart(move || {
                if !s.is_session(&session)? {
                    return Ok(Some(false));
                }
                let c = caller(&s.store.db(), &l, &user);
                Ok(if matches!(c, Err(Error::Sso(_))) { None } else { Some(c.is_ok()) })
            })).await;
            // that nothing can be read just now says nothing about them
            if t.store.is_locked() { None } else { done.unwrap_or(Some(false)) }
        };
        // a session also ends by itself, however much happens meanwhile
        let mut look = tokio::time::interval(s.config.look);
        look.tick().await;
        loop {
            tokio::select! {
                // whether they still may comes before what there is to tell
                biased;
                () = send.closed() => return,
                r = rights.recv() => {
                    let mine = match &r {
                        Ok(r) => r.user.as_ref().is_none_or(|u| *u == me.user),
                        Err(_) => true,
                    };
                    if mine {
                        match still(&s).await {
                            Some(true) => {}
                            Some(false) => {
                                let _ = send.send(Ok(word("no-access"))).await;
                                return;
                            }
                            // it asks again, and is told why there's nothing
                            None => return,
                        }
                        if send.send(Ok(word("access"))).await.is_err() {
                            return;
                        }
                    }
                }
                _ = look.tick() => match still(&s).await {
                    Some(true) => {}
                    Some(false) => {
                        let _ = send.send(Ok(word("no-access"))).await;
                        return;
                    }
                    None => return,
                },
                e = news.recv() => match e {
                    Ok(Event::Change(d)) if d.seq <= at => {}
                    Ok(Event::Change(d)) if d.seq == at + 1 => {
                        at = d.seq;
                        let Some(e) = for_me(&d) else {
                            let _ = send.send(Ok(word("behind"))).await;
                            return;
                        };
                        if send.send(Ok(e)).await.is_err() {
                            return;
                        }
                    }
                    Ok(Event::Other { name, data, only }) => {
                        if only.is_none_or(|o| o == me.user) && send.send(Ok(sse::Event::default().event(name).data(data.to_string()))).await.is_err() {
                            return;
                        }
                    }
                    // one was missed as it was too slow, or the landscape was closed. It asks again from where it was
                    Ok(Event::Change(_)) | Err(RecvError::Lagged(_)) | Err(RecvError::Closed) => return,
                },
            }
        }
    });
    let keep = sse::KeepAlive::new().interval(std::time::Duration::from_secs(20));
    let mut r = Sse::new(tokio_stream::wrappers::ReceiverStream::new(get)).keep_alive(keep).into_response();
    // so that a proxy passes it on at once
    r.headers_mut().insert("x-accel-buffering", HeaderValue::from_static("no"));
    Ok(r)
}

/// A landscape as a file of one's own, with its images.
pub fn as_file(s: &Service, landscape: &str) -> Result<Project> {
    let mut p = s.hub.look(landscape, |x| x.project().clone())?;
    crate::delivery::into_file(s, landscape, &mut p)?;
    crate::memories::into_file(s, landscape, &mut p)?;
    crate::dashboards::into_file(s, landscape, &mut p)?;
    with_images(&s.store, landscape, p)
}
