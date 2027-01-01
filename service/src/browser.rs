//! Editing in a browser: the app itself, made for browsers and put onto a page. The server only hands it out, to whoever may change the
//! landscape in the address. All that's done there is asked for by `api` like from the app on a computer, with the cookie of whoever is
//! signed in, so nobody can do more with it than without. How it's made is in `docs/architecture/browser.md`.

use crate::api::{App, on_landscape};
use crate::error::{Error, checked};
use crate::pages::escaped;
use crate::policy::Right;
use axum::Router;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::response::{Html, IntoResponse, Redirect, Response};
use axum::routing::get;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::{Read, Write};

/// Only what's from this server. It's `wasm-unsafe-eval` that lets the app itself run, and nothing else gets anything of it. See `policy` for
/// the one address that can be added.
const POLICY: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self'; connect-src 'self'; form-action 'none'; base-uri 'none'; frame-ancestors 'none'";

const TYPES: [(&str, &str); 3] = [("js", "text/javascript; charset=utf-8"), ("wasm", "application/wasm"), ("css", "text/css; charset=utf-8")];

struct File {
    mime: &'static str,
    gzip: Vec<u8>,
    /// Smaller still, if whoever built it had what makes these.
    brotli: Option<Vec<u8>>,
}

/// What `service/editor/build.sh` made. It's read once, so that a page never gets half of an older one.
pub struct Editor {
    page: String,
    files: HashMap<String, File>,
    /// Another one for other files, so that browsers can keep these for good.
    edition: String,
}

impl std::fmt::Debug for Editor {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{} files, {}", self.files.len(), self.edition)
    }
}

impl Editor {
    pub fn open(dir: &std::path::Path) -> Result<Editor, String> {
        let odd = |e: String| format!("EXCALIPANEL_EDITOR has to be a folder with what service/editor/build.sh made, and {} isn't: {e}", dir.display());
        let read = |name: &str| std::fs::read(dir.join(name)).map_err(|e| odd(format!("{name}: {e}")));
        let page = String::from_utf8(read("index.html")?).map_err(|e| odd(e.to_string()))?;
        let mut names: Vec<String> = std::fs::read_dir(dir).map_err(|e| odd(e.to_string()))?.flatten().map(|f| f.file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        let (mut files, mut hash) = (HashMap::new(), Sha256::new());
        hash.update(&page);
        for n in &names {
            // the large ones may only be there packed
            let name = n.strip_suffix(".gz").unwrap_or(n);
            let Some((_, mime)) = TYPES.iter().find(|t| name.rsplit_once('.').is_some_and(|x| x.1 == t.0)) else { continue };
            if files.contains_key(name) {
                continue;
            }
            let there = |end: &str| names.contains(&format!("{name}{end}")).then(|| read(&format!("{name}{end}"))).transpose();
            let gzip = match there(".gz")? {
                Some(z) => z,
                None => {
                    let mut z = flate2::write::GzEncoder::new(vec![], flate2::Compression::default());
                    z.write_all(&read(name)?).and_then(|()| z.finish()).map_err(|e| odd(e.to_string()))?
                }
            };
            hash.update(name);
            hash.update(&gzip);
            files.insert(name.to_string(), File { mime, gzip, brotli: there(".br")? });
        }
        if !files.keys().any(|n| n.ends_with(".wasm")) || !page.contains("{edition}") {
            return Err(odd("the app is missing".into()));
        }
        let edition = crate::hex(&hash.finalize())[..16].to_string();
        Ok(Editor { page: page.replace("{edition}", &edition), files, edition })
    }
}

/// The policy with one more address that the page may ask: that of the AI service that whoever is signed in chose for themselves.
fn policy(asks: Option<&str>) -> HeaderValue {
    let p = asks.and_then(|a| HeaderValue::from_str(&POLICY.replace("connect-src 'self'", &format!("connect-src 'self' {a}"))).ok());
    p.unwrap_or(HeaderValue::from_static(POLICY))
}

#[derive(serde::Deserialize)]
struct Asks {
    /// Where the service is, such as `https://api.example.com/v1`. Nothing if none is to be asked any more.
    address: Option<String>,
}

/// Notes which AI service somebody wants to ask from the app in their browser. It's only the address: keys never come here.
async fn change_asks(State(s): State<App>, crate::asked::Who(me): crate::asked::Who, axum::Json(a): axum::Json<Asks>) -> crate::Result<axum::Json<serde_json::Value>> {
    let at = match &a.address {
        Some(a) => Some(excalidraw_rs::ai::origin(a).ok_or_else(|| Error::Bad("This isn't an address that a browser can be let ask. It has to begin with https://, or be on this computer.".into()))?),
        None => None,
    };
    crate::api::apart(move || {
        let mut all = s.preferences(&me)?;
        all["asks"] = serde_json::json!(at);
        s.change_me(&me, None, Some(&all))?;
        Ok(axum::Json(serde_json::json!({ "asks": at })))
    }).await
}

/// Below `/api`.
pub fn api_routes() -> Router<App> {
    Router::new().route("/me/asks", axum::routing::put(change_asks))
}

/// What the page of a landscape may ask: nothing, unless the organization lets AI be used and whoever looks chose a service.
async fn asks_of(s: &App, me: crate::identity::Me, ai: bool) -> Option<String> {
    if !ai {
        return None;
    }
    let t = s.clone();
    let all = crate::api::apart(move || t.preferences(&me)).await.ok()?;
    // looked at again, as it ends up in a header
    excalidraw_rs::ai::origin(all["asks"].as_str()?)
}

pub fn routes() -> Router<App> {
    Router::new().route("/edit/{l}", get(page)).route("/edit/{l}/signed-in", get(signed_in)).route("/edit/board/{b}", get(board)).route("/edit/board/{b}/signed-in", get(signed_in_for_board)).route("/editor/{edition}/{file}", get(file))
}

fn framed(mut r: Response, status: StatusCode) -> Response {
    *r.status_mut() = status;
    r.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(POLICY));
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r
}

/// A page that only says something. The first link is what most want next.
fn says(status: StatusCode, title: &str, text: &str, links: &[(&str, &str)]) -> Response {
    let links: String = links.iter().enumerate().map(|(i, (to, name))| format!("<a class=\"button{}\" href=\"{}\">{}</a> ", if i == 0 { " main" } else { "" }, escaped(to), escaped(name))).collect();
    let page = format!(
        "<!doctype html>\n<html lang=\"en\">\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width\">\n<title>{title} · Excalipanel</title>\n\
         <link rel=\"stylesheet\" href=\"/admin/app.css\">\n<link rel=\"icon\" href=\"/admin/icon.svg\">\n<main class=\"alone\">\n<h1>{title}</h1>\n<p>{}</p>\n<p>{links}</p>\n</main>\n</html>\n",
        escaped(text)
    );
    framed(Html(page).into_response(), status)
}

/// Whatever the reason, there's nothing here.
fn nothing() -> Response {
    says(StatusCode::NOT_FOUND, "There’s nothing here", "It was deleted, or it isn’t for the account that you’re signed in with.", &[("/", "To the first page")])
}

/// Leads to where people say who they are, and back.
async fn to_sign_in(s: &App, page: &str, next: &str, other: bool) -> Response {
    let t = s.clone();
    let choice = crate::api::apart(move || Ok(t.store.db().query_row("SELECT EXISTS (SELECT 1 FROM sso WHERE active <> 0)", [], |r| r.get::<_, bool>(0))?)).await;
    if choice.unwrap_or(true) || s.identity.provider().is_none() {
        // that page knows all the ways to sign in, and leads on to here
        return Redirect::to(page).into_response();
    }
    Redirect::to(&format!("/sign-in?{}next={next}", if other { "other=1&" } else { "" })).into_response()
}

async fn page(State(s): State<App>, method: Method, headers: HeaderMap, Path(l): Path<String>, Query(q): Query<HashMap<String, String>>) -> Response {
    let (Some(e), Ok(l)) = (s.config.editor.clone(), checked(&l)) else { return nothing() };
    match on_landscape(&s, &headers, &method, &l, Right::Change).await {
        Ok((me, c)) => {
            let asks = asks_of(&s, me, c.settings.ai).await;
            let page = match &asks {
                Some(a) => e.page.replacen("</head>", &format!("<meta name=\"asks\" content=\"{}\">\n</head>", escaped(a)), 1),
                None => e.page.clone(),
            };
            let mut r = framed(Html(page).into_response(), StatusCode::OK);
            r.headers_mut().insert(header::CONTENT_SECURITY_POLICY, policy(asks.as_deref()));
            r
        }
        Err(Error::SignIn) => {
            let about = ["thread", "object"].into_iter().find_map(|k| Some(format!("%3F{k}%3D{}", checked(q.get(k)?).ok()?))).unwrap_or_default();
            to_sign_in(&s, &format!("/landscapes/{l}"), &format!("/edit/{l}{about}"), false).await
        }
        Err(Error::Sso(o)) => Redirect::to(&format!("/sign-in/saml/{o}?next=/edit/{l}")).into_response(),
        Err(Error::NotAllowed(_)) => says(StatusCode::FORBIDDEN, "You may only look at this", "Your account can’t change this landscape. Whoever looks after your organization can let it.", &[(&format!("/landscapes/{l}"), "To the landscape")]),
        Err(Error::NotFound) => nothing(),
        Err(e) => e.into_response(),
    }
}

/// Where somebody ends up who signed in again for a page that's open in another tab, and still has what they did.
async fn signed_in(State(s): State<App>, method: Method, headers: HeaderMap, Path(l): Path<String>, Query(q): Query<HashMap<String, String>>) -> Response {
    let (Some(_), Ok(l), Some(Ok(who))) = (&s.config.editor, checked(&l), q.get("as").map(|w| checked(w))) else { return nothing() };
    let here = format!("/edit/{l}/signed-in%3Fas%3D{who}");
    match on_landscape(&s, &headers, &method, &l, Right::Browse).await {
        Ok((me, _)) if me.user == who => says(StatusCode::OK, "You’re signed in", "You can close this tab now, and go back to the one with your landscape.", &[]),
        Err(Error::SignIn) => to_sign_in(&s, &format!("/landscapes/{l}"), &here, false).await,
        Err(Error::Sso(o)) => Redirect::to(&format!("/sign-in/saml/{o}?next={here}")).into_response(),
        // it's somebody else
        _ if q.contains_key("other") => to_sign_in(&s, &format!("/landscapes/{l}"), &here, true).await,
        _ => says(StatusCode::OK, "This is another account", "The landscape in your other tab was opened with another account than the one that you’re signed in with now.", &[(&format!("/edit/{l}/signed-in?as={who}&other=1"), "Sign in with the other one")]),
    }
}

/// The same with a board. Whoever may only look at one sees it here as well, as there's no other page with what's on it.
async fn board(State(s): State<App>, method: Method, headers: HeaderMap, Path(b): Path<String>) -> Response {
    let (Some(e), Ok(b)) = (s.config.editor.clone(), checked(&b)) else { return nothing() };
    match on_board(&s, &headers, &method, &b).await {
        Ok(_) => framed(Html(e.page.clone()).into_response(), StatusCode::OK),
        Err(Error::SignIn) => to_sign_in(&s, &format!("/boards/{b}"), &format!("/edit/board/{b}"), false).await,
        Err(Error::Sso(o)) => Redirect::to(&format!("/sign-in/saml/{o}?next=/edit/board/{b}")).into_response(),
        Err(Error::NotFound) => nothing(),
        Err(e) => e.into_response(),
    }
}

async fn on_board(s: &App, headers: &HeaderMap, method: &Method, b: &str) -> crate::Result<String> {
    let me = crate::api::me(s, headers, method).await?;
    let (t, b) = (s.clone(), b.to_string());
    crate::api::apart(move || crate::boards::seen(&t.store.db(), &b, &me.user, Right::Browse).map(|_| me.user)).await
}

async fn signed_in_for_board(State(s): State<App>, method: Method, headers: HeaderMap, Path(b): Path<String>, Query(q): Query<HashMap<String, String>>) -> Response {
    let (Some(_), Ok(b), Some(Ok(who))) = (&s.config.editor, checked(&b), q.get("as").map(|w| checked(w))) else { return nothing() };
    let (page, here) = (format!("/boards/{b}"), format!("/edit/board/{b}/signed-in%3Fas%3D{who}"));
    match on_board(&s, &headers, &method, &b).await {
        Ok(me) if me == who => says(StatusCode::OK, "You’re signed in", "You can close this tab now, and go back to the one with your board.", &[]),
        Err(Error::SignIn) => to_sign_in(&s, &page, &here, false).await,
        Err(Error::Sso(o)) => Redirect::to(&format!("/sign-in/saml/{o}?next={here}")).into_response(),
        // it's somebody else
        _ if q.contains_key("other") => to_sign_in(&s, &page, &here, true).await,
        _ => says(StatusCode::OK, "This is another account", "The board in your other tab was opened with another account than the one that you’re signed in with now.", &[(&format!("/edit/board/{b}/signed-in?as={who}&other=1"), "Sign in with the other one")]),
    }
}

async fn file(State(s): State<App>, headers: HeaderMap, Path((edition, name)): Path<(String, String)>) -> Response {
    let Some(f) = s.config.editor.as_ref().filter(|e| e.edition == edition).and_then(|e| e.files.get(&name)) else { return Error::NotFound.into_response() };
    let reads = |what: &str| headers.get(header::ACCEPT_ENCODING).and_then(|h| h.to_str().ok()).is_some_and(|h| h.split(',').any(|e| e.split(';').next().is_some_and(|e| e.trim() == what)));
    let (bytes, how) = match &f.brotli {
        Some(b) if reads("br") => (b.clone(), Some("br")),
        _ if reads("gzip") => (f.gzip.clone(), Some("gzip")),
        _ => {
            let mut out = vec![];
            if let Err(e) = flate2::read::GzDecoder::new(&*f.gzip).read_to_end(&mut out) {
                return Error::Broken(format!("{name}: {e}")).into_response();
            }
            (out, None)
        }
    };
    let mut r = Response::new(Body::from(bytes));
    let h = r.headers_mut();
    h.insert(header::CONTENT_TYPE, HeaderValue::from_static(f.mime));
    h.insert(header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=31536000, immutable"));
    h.insert(header::VARY, HeaderValue::from_static("accept-encoding"));
    if let Some(how) = how {
        h.insert(header::CONTENT_ENCODING, HeaderValue::from_static(how));
    }
    r
}
