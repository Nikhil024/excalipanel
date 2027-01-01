//! The pages of the server for people who are signed in, and for signing in. All of it is in the program: nothing is loaded from
//! elsewhere, and the pages ask for what they show the same way as the app does.

use crate::api::{App, apart};
use crate::asked::Who;
use crate::error::{Error, Result};
use crate::{activity, copies, invites, joining, library, teams};
use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{Value, json};

const PAGE: &str = include_str!("../web/admin/index.html");
const SCRIPT: &str = include_str!("../web/admin/app.js");
const STYLE: &str = include_str!("../web/admin/app.css");
const PROGRAMS: &str = include_str!("../web/admin/programs.js");
const ACCOUNTS: &str = include_str!("../web/admin/accounts.js");
const SIGN_IN: &str = include_str!("../web/admin/sso.js");
const AUDIT: &str = include_str!("../web/admin/audit.js");
const SERVER: &str = include_str!("../web/admin/server.js");
const ASSISTANTS: &str = include_str!("../web/admin/assistants.js");
const BOARDS: &str = include_str!("../web/admin/boards.js");
const REFERENCE: &str = include_str!("../web/admin/reference.js");
const ICON: &str = include_str!("../web/admin/icon.svg");

/// Only what's from this server, and no script or style that's in the page itself.
pub(crate) const POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; connect-src 'self'; form-action 'self'; base-uri 'none'; frame-ancestors 'none'";

/// What can be asked about organizations and their people, besides what's in `api`.
pub fn api_routes() -> Router<App> {
    let all = [crate::accounts::routes(), invites::routes(), joining::routes(), teams::routes(), crate::team_access::routes(), copies::routes(), activity::routes(), crate::pins::routes(), library::routes(), crate::keys::routes(), crate::assistants::api_routes(), crate::hooks::routes(), crate::sso::api_routes(), crate::audit::routes(), crate::stream::routes(), crate::place::routes(), crate::releases::routes(), crate::doors::api_routes(), crate::plans::routes(), crate::recap::routes()];
    all.into_iter().fold(Router::new().route("/about", get(about)), Router::merge)
}

pub fn routes() -> Router<App> {
    let mut r = Router::new();
    // which page it is, is up to the script
    for p in ["/", "/account", "/proposals", "/operations", "/assistants/new", "/reference", "/sign-in/choose", "/sign-in/password", "/o/{o}", "/o/{o}/{part}", "/landscapes/{l}", "/boards/{b}", "/invitations/{i}"] {
        r = r.route(p, get(page));
    }
    r.route("/schemas/landscape.json", get(schema))
        .route("/schemas/by-hand.json", get(async || described(excalidraw_rs::architecture::hand::SCHEMA)))
        .route("/admin/app.js", get(async || file("text/javascript; charset=utf-8", SCRIPT)))
        .route("/admin/programs.js", get(async || file("text/javascript; charset=utf-8", PROGRAMS)))
        .route("/admin/accounts.js", get(async || file("text/javascript; charset=utf-8", ACCOUNTS)))
        .route("/admin/sso.js", get(async || file("text/javascript; charset=utf-8", SIGN_IN)))
        .route("/admin/audit.js", get(async || file("text/javascript; charset=utf-8", AUDIT)))
        .route("/admin/server.js", get(async || file("text/javascript; charset=utf-8", SERVER)))
        .route("/admin/assistants.js", get(async || file("text/javascript; charset=utf-8", ASSISTANTS)))
        .route("/admin/boards.js", get(async || file("text/javascript; charset=utf-8", BOARDS)))
        .route("/admin/reference.js", get(async || file("text/javascript; charset=utf-8", REFERENCE)))
        .route("/admin/app.css", get(async || file("text/css; charset=utf-8", STYLE)))
        .route("/admin/icon.svg", get(async || file("image/svg+xml", ICON)))
}

fn file(mime: &'static str, text: &'static str) -> Response {
    // asked for again each time, so that a new version of the server has its own at once
    ([(header::CONTENT_TYPE, mime), (header::CACHE_CONTROL, "no-cache")], text).into_response()
}

/// What a file for an import looks like, for editors that help with writing one. It says nothing about anybody, so it's for all pages.
async fn schema() -> Response {
    described(excalidraw_rs::architecture_ui::import_schema())
}

fn described(schema: &'static str) -> Response {
    ([(header::CONTENT_TYPE, "application/schema+json"), (header::CACHE_CONTROL, "public, max-age=3600"), (header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")], schema).into_response()
}

async fn page() -> Response {
    let mut r = file("text/html; charset=utf-8", PAGE);
    r.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(POLICY));
    r
}

/// What a page has to know of the server. Who one signs in with isn't a secret, the rest is for those who are signed in.
async fn about(State(s): State<App>, who: std::result::Result<Who, Error>) -> Result<Json<Value>> {
    let provider = s.identity.provider().map(str::to_string);
    let t = s.clone();
    let sso = apart(move || Ok(t.store.db().query_row("SELECT EXISTS (SELECT 1 FROM sso WHERE active <> 0)", [], |r| r.get::<_, bool>(0))?)).await?;
    let me = match who {
        Ok(Who(me)) => me,
        Err(Error::SignIn) => return Ok(Json(json!({ "accounts": s.accounts.on, "mail": s.accounts.on && s.has_mail(), "provider": provider, "sso": sso, "signedIn": false }))),
        Err(e) => return Err(e),
    };
    apart(move || {
        let only = crate::request::now().and_then(|r| r.only.clone());
        let address = only.map_or_else(|| Ok(s.config.address.clone()), |o| s.address_of(&s.store.db(), &o))?;
        let planned = s.planned()?.map(|r| json!({ "version": r.version, "starts": r.starts, "minutes": r.minutes, "about": r.about }));
        Ok(Json(json!({ "accounts": s.accounts.on, "account": s.has_account(&me.user)?, "plans": s.config.plans.is_some(), "planned": planned, "provider": provider, "sso": sso, "signedIn": true, "address": address, "mail": s.has_mail(), "operator": s.is_operator(&me), "editor": s.config.editor.is_some(), "version": env!("CARGO_PKG_VERSION") })))
    }).await
}

pub(crate) fn escaped(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Whoever comes back from signing in with a browser gets a page if it went wrong, and not what programs are told.
pub async fn told(r: Request, next: Next) -> Response {
    let html = ["/sign-in", "/saml"].iter().any(|p| r.uri().path().starts_with(p)) && r.headers().get(header::ACCEPT).and_then(|h| h.to_str().ok()).is_some_and(|a| a.contains("text/html"));
    let a = next.run(r).await;
    if !html || a.status().is_success() || a.status().is_redirection() {
        return a;
    }
    let (mut head, body) = a.into_parts();
    let bytes = axum::body::to_bytes(body, 64 << 10).await.unwrap_or_default();
    let said: Value = serde_json::from_slice(&bytes).unwrap_or_default();
    let message = said["message"].as_str().unwrap_or("Signing in didn't work out.");
    let text = format!(
        "<!doctype html>\n<html lang=\"en\">\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width\">\n<title>Not signed in · Excalipanel</title>\n\
         <link rel=\"stylesheet\" href=\"/admin/app.css\">\n<link rel=\"icon\" href=\"/admin/icon.svg\">\n<main class=\"alone\">\n<h1>You aren't signed in</h1>\n<p>{}</p>\n\
         <p><a class=\"button main\" href=\"/sign-in?other=1\">Try again</a> <a class=\"button\" href=\"/\">Back to the beginning</a></p>\n</main>\n</html>\n",
        escaped(message)
    );
    head.headers.remove(header::CONTENT_LENGTH);
    head.headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"));
    head.headers.insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(POLICY));
    if head.status == StatusCode::UNAUTHORIZED {
        head.status = StatusCode::FORBIDDEN;
    }
    Response::from_parts(head, Body::from(text))
}
