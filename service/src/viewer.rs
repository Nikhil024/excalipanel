//! What a browser without an account is given: the page, what a link shows as JSON and as pictures, and word of changes. Each request
//! brings the link, and goes through [`links::reach`].
//!
//! The page itself is the same for everybody, and says nothing of any landscape.

use crate::api::App;
use crate::error::Error;
use crate::hub::Event;
use crate::links::{self, Gate, Shut};
use crate::request;
use crate::shown::Shown;
use crate::store::digest;
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Extension, Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::sse::{self, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;
use std::collections::HashMap;
use std::convert::Infallible;
use std::io::{Read, Write};
use std::net::IpAddr;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::sync::broadcast::error::RecvError;

/// The header with what somebody got for the password of a link. No cookie: these aren't sent from inside of a frame, and are sent by
/// themselves everywhere else.
pub const SESSION: &str = "x-excalipanel-link";

const PAGE: &str = include_str!("../web/viewer/index.html");
const FRAME: &str = include_str!("../web/viewer/embed.html");
/// What the pages load.
const FILES: [(&str, &str, &str); 12] = [
    ("viewer.css", "text/css; charset=utf-8", include_str!("../web/viewer/viewer.css")),
    ("viewer.js", "text/javascript; charset=utf-8", include_str!("../web/viewer/viewer.js")),
    ("canvas.js", "text/javascript; charset=utf-8", include_str!("../web/viewer/canvas.js")),
    ("play.js", "text/javascript; charset=utf-8", include_str!("../web/viewer/play.js")),
    ("filters.js", "text/javascript; charset=utf-8", include_str!("../web/viewer/filters.js")),
    ("through.js", "text/javascript; charset=utf-8", include_str!("../web/viewer/through.js")),
    ("dashboards.js", "text/javascript; charset=utf-8", include_str!("../web/viewer/dashboards.js")),
    ("words.js", "text/javascript; charset=utf-8", include_str!("../web/viewer/words.js")),
    ("written.js", "text/javascript; charset=utf-8", include_str!("../web/viewer/written.js")),
    ("board.css", "text/css; charset=utf-8", include_str!("../web/viewer/board.css")),
    ("board.js", "text/javascript; charset=utf-8", include_str!("../web/viewer/board.js")),
    ("embed.js", "text/javascript; charset=utf-8", include_str!("../web/viewer/embed.js")),
];

/// Changes with the files, so that browsers can keep them for as long as they like.
pub(crate) fn edition() -> &'static str {
    static E: OnceLock<String> = OnceLock::new();
    E.get_or_init(|| digest(FILES.map(|f| f.2).join("\n").as_bytes())[..16].into())
}

/// Working out a password takes memory, so only so many are at once.
struct Few(Semaphore);

pub fn routes() -> Router<App> {
    Router::new()
        .route("/view/{token}", get(async |State(s): State<App>, Path(t): Path<String>| page(s, t, PAGE).await))
        .route("/embed/{token}", get(async |State(s): State<App>, Path(t): Path<String>| page(s, t, FRAME).await))
        .route("/view/{token}/about", get(about))
        .route("/view/{token}/model", get(model))
        .route("/view/{token}/diagrams/{d}", get(picture))
        .route("/view/{token}/contracts/{c}", get(contract))
        .route("/view/{token}/dashboards", get(dashboards))
        .route("/view/{token}/files/{f}", get(attached))
        .route("/view/{token}/events", get(events))
        .route("/view/{token}/sso", get(leave).post(come_back))
        .route("/view/{token}/password", post(password).layer(DefaultBodyLimit::max(4096)))
        .route("/viewer/{edition}/{file}", get(file))
        .layer(Extension(Arc::new(Gate::default())))
        .layer(Extension(Arc::new(Few(Semaphore::new(2)))))
}

type Gated = Extension<Arc<Gate>>;

/// Has an answer never be kept by anybody on the way, nor by the browser.
pub(crate) fn fresh(mut r: Response) -> Response {
    r.headers_mut().insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    r.headers_mut().insert("x-robots-tag", HeaderValue::from_static("noindex, nofollow"));
    r
}

async fn page(s: App, token: String, html: &'static str) -> Response {
    let found = tokio::task::spawn_blocking(move || links::known(&s, &token)).await;
    let hosts = match found {
        Ok(Ok(l)) if !l.hosts.is_empty() => l.hosts.join(" "),
        _ => "'none'".into(),
    };
    // a link that doesn't work has the same page, which finds out by itself
    let policy = format!("default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data:; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors {hosts}");
    let mut r = ([(header::CONTENT_TYPE, "text/html; charset=utf-8")], html.replace("{edition}", edition())).into_response();
    match HeaderValue::from_str(&policy) {
        Ok(p) => drop(r.headers_mut().insert(header::CONTENT_SECURITY_POLICY, p)),
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
    fresh(r)
}

async fn file(Path((e, name)): Path<(String, String)>) -> Response {
    let Some(f) = FILES.iter().find(|f| f.0 == name && e == edition()) else { return Error::NotFound.into_response() };
    ([(header::CONTENT_TYPE, f.1), (header::CACHE_CONTROL, "public, max-age=31536000, immutable")], f.2).into_response()
}

/// Looks at what a link shows, and makes an answer of it.
async fn with<T: Send + 'static>(s: App, gate: Arc<Gate>, token: String, headers: &HeaderMap, f: impl FnOnce(&App, &links::Link, &Shown) -> Result<T, Error> + Send + 'static) -> Result<T, Shut> {
    let session = headers.get(SESSION).and_then(|h| h.to_str().ok()).map(str::to_string);
    // however many ask, they leave room for the people who work here
    let Ok(_turn) = gate.clone().work.clone().acquire_owned().await else { return Err(Shut::TooMany) };
    let done = tokio::task::spawn_blocking(request::carried(move || {
        let (l, x) = links::reach(&s, &gate, &token, session.as_deref())?;
        // something that isn't in it isn't there, whatever else it may be
        f(&s, &l, &x).map_err(|e| if e == Error::NotFound { Shut::Else(e) } else { e.into() })
    }));
    done.await.unwrap_or_else(|e| Err(Shut::Else(Error::Broken(format!("a task: {e}")))))
}

pub(crate) fn answer(r: Result<impl IntoResponse, Shut>) -> Response {
    fresh(match r {
        Ok(r) => r.into_response(),
        Err(e) => e.into_response(),
    })
}

/// Pictures and models are long and much the same all over, so they're sent packed to those who say that they can read that.
pub(crate) fn packed(b: &[u8]) -> Result<Vec<u8>, Error> {
    let mut z = flate2::write::GzEncoder::new(vec![], flate2::Compression::fast());
    z.write_all(b)?;
    Ok(z.finish()?)
}

pub(crate) fn unpacked(headers: &HeaderMap, z: &[u8]) -> Result<Response, Error> {
    if headers.get(header::ACCEPT_ENCODING).and_then(|h| h.to_str().ok()).is_some_and(|h| h.contains("gzip")) {
        return Ok(([(header::CONTENT_ENCODING, "gzip")], z.to_vec()).into_response());
    }
    let mut out = vec![];
    flate2::read::GzDecoder::new(z).read_to_end(&mut out)?;
    Ok(out.into_response())
}

pub(crate) fn typed(mut r: Response, mime: &'static str) -> Response {
    r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static(mime));
    r
}

const JSON: &str = "application/json";

/// What it's called and what comes first, for a page that has only a picture to begin with.
async fn about(State(s): State<App>, Extension(g): Gated, headers: HeaderMap, Path(t): Path<String>) -> Response {
    answer(with(s, g, t, &headers, |_, _, x| Ok(typed(x.about.clone().into_response(), JSON))).await)
}

async fn model(State(s): State<App>, Extension(g): Gated, headers: HeaderMap, Path(t): Path<String>) -> Response {
    let h = headers.clone();
    answer(with(s, g, t, &headers, move |_, _, x| Ok(typed(unpacked(&h, &packed(x.json.as_bytes())?)?, JSON))).await)
}

/// What's in a contract that a link shows.
async fn contract(State(s): State<App>, Extension(g): Gated, headers: HeaderMap, Path((t, c)): Path<(String, String)>) -> Response {
    let h = headers.clone();
    answer(with(s, g, t, &headers, move |_, _, x| Ok(typed(unpacked(&h, &packed(x.contract(&c)?.as_bytes())?)?, JSON))).await)
}

/// The dashboards that are to be in links, if this one is for more than a diagram and for how things are now.
async fn dashboards(State(s): State<App>, Extension(g): Gated, headers: HeaderMap, Path(t): Path<String>) -> Response {
    use excalidraw_rs::architecture::{Kind, Scope};
    let h = headers.clone();
    answer(with(s, g, t, &headers, move |s, l, x| {
        let fits = matches!(l.source, crate::links::Source::Live) && matches!(l.what, Scope::Landscape | Scope::Domain(_) | Scope::Object(_));
        let all = if fits { s.dashboards_in_link(&l.landscape, x.model(), l.what == Scope::Landscape, &|o| x.name_for(Kind::Object, o), &|t| x.note(t))? } else { vec![] };
        Ok(typed(unpacked(&h, &packed(serde_json::json!({ "dashboards": all }).to_string().as_bytes())?)?, JSON))
    }).await)
}

/// A file of a document that a link shows, if it has these. It's only ever given to be saved, and pictures without what's hidden in them.
async fn attached(State(s): State<App>, Extension(g): Gated, headers: HeaderMap, Path((t, f)): Path<(String, String)>) -> Response {
    // pictures are made anew, which takes memory
    let Ok(_one) = g.drawing.clone().acquire_owned().await else { return answer(Err::<(), _>(Shut::TooMany)) };
    answer(with(s, g, t, &headers, move |s, l, x| {
        let (id, name) = x.file(&f)?;
        let f = s.store.image(&l.landscape, &id)?.ok_or(Error::NotFound)?;
        let f = if crate::shown_written::is_shown(&f.mime_type) { crate::shown::clean_for(&f, None, None).ok_or(Error::NotFound)?.0 } else { f };
        Ok(crate::api::as_download(&name, &f.mime_type, f.bytes().ok_or(Error::NotFound)?))
    }).await)
}

async fn picture(State(s): State<App>, Extension(g): Gated, headers: HeaderMap, Path((t, d)): Path<(String, String)>, Query(q): Query<HashMap<String, String>>) -> Response {
    let dark = q.contains_key("dark");
    let gate = g.clone();
    // drawing takes a lot of memory, so not many are drawn at once
    let Ok(_one) = g.drawing.clone().acquire_owned().await else { return answer(Err::<(), _>(Shut::TooMany)) };
    let made = with(s, g, t, &headers, move |s, l, x| {
        let of = l.landscape.clone();
        gate.picture((x.print.clone(), d.clone(), dark), || packed(x.picture(&d, dark, &|i| s.store.image(&of, i))?.as_bytes()))
    });
    answer(match made.await {
        Ok(p) => unpacked(&headers, &p).map(|r| {
            let mut r = typed(r, "image/svg+xml");
            // opened by itself it can do nothing either
            let policy = "default-src 'none'; img-src data:; style-src 'none'; frame-ancestors 'none'; sandbox";
            r.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(policy));
            r
        }).map_err(Shut::Else),
        Err(e) => Err(e),
    })
}

#[derive(Deserialize)]
struct Password {
    password: String,
}

/// Where a request comes from, as it's told and counted. Somebody with a line of their own has many addresses that begin alike.
pub(crate) fn line_of(ip: Option<IpAddr>) -> String {
    match ip {
        Some(IpAddr::V6(a)) => a.segments()[..4].iter().map(|s| format!("{s:x}:")).collect(),
        Some(a) => a.to_string(),
        // without a proxy all of them count as one
        None => "unknown".into(),
    }
}

/// The same for the request that's being answered.
pub(crate) fn from() -> String {
    line_of(request::now().and_then(|r| r.ip))
}

async fn password(State(s): State<App>, Extension(g): Gated, Extension(few): Extension<Arc<Few>>, headers: HeaderMap, Path(t): Path<String>, b: Bytes) -> Response {
    let Ok(p) = serde_json::from_slice::<Password>(&b) else { return answer(Err::<(), _>(Shut::Else(Error::Bad("The password is missing.".into())))) };
    let from = from();
    let had = headers.get(SESSION).and_then(|h| h.to_str().ok()).map(str::to_string);
    let Ok(_one) = few.0.acquire().await else { return answer(Err::<(), _>(Shut::TooMany)) };
    let done = tokio::task::spawn_blocking(request::carried(move || links::enter(&s, &g, &t, &p.password, &from, had.as_deref()))).await;
    let done = done.unwrap_or_else(|e| Err(Shut::Else(Error::Broken(format!("a task: {e}")))));
    answer(done.map(|session| Json(json!({ "session": session }))))
}

/// Leads to where people say who they are.
async fn leave(State(s): State<App>, Path(t): Path<String>) -> Response {
    let (s2, t2) = (s.clone(), t.clone());
    let found = tokio::task::spawn_blocking(request::carried(move || links::known(&s2, &t2))).await.unwrap_or_else(|e| Err(Shut::Else(Error::Broken(format!("a task: {e}")))));
    fresh(match found {
        Ok(l) => crate::sso::for_link(s, l.organization, t).await.unwrap_or_else(IntoResponse::into_response),
        Err(e) => e.into_response(),
    })
}

#[derive(Deserialize)]
struct Code {
    code: String,
}

/// Gives the page the session that somebody came back with. It was only told where to get it, as addresses are kept in many places.
async fn come_back(State(s): State<App>, Path(t): Path<String>, Json(c): Json<Code>) -> Response {
    let done = crate::api::apart(move || {
        links::known(&s, &t).map_err(|_| Error::NotFound)?;
        crate::sso::fetch(&s, &c.code)
    }).await;
    fresh(done.map_or_else(IntoResponse::into_response, |session| Json(json!({ "session": session })).into_response()))
}

/// Tells when something that this link shows was changed, and when it doesn't show anything any more. It never tells what it was, nor
/// by whom, nor that something else was changed.
async fn events(State(s): State<App>, Extension(g): Gated, headers: HeaderMap, Path(t): Path<String>) -> Response {
    let mut rights = s.hub.rights();
    let (s2, gate) = (s.clone(), g.clone());
    // listening begins before it's looked at, so nothing falls in between
    let begun = with(s.clone(), g.clone(), t.clone(), &headers, move |_, l, x| {
        let (_, news) = s2.hub.listen(&l.landscape)?;
        Ok((l.id.clone(), l.organization.clone(), x.print.clone(), news))
    }).await;
    let (id, organization, _, mut news) = match begun {
        Ok(b) => b,
        Err(e) => return answer(Err::<(), _>(e)),
    };
    let one = match gate.listens(&id, &from()) {
        Ok(o) => o,
        Err(e) => return answer(Err::<(), _>(e)),
    };
    let (send, get) = tokio::sync::mpsc::channel::<Result<sse::Event, Infallible>>(8);
    let asking = request::now();
    tokio::spawn(async move {
        let _one = one;
        let word = |w: &str, print: &str| sse::Event::default().event(w).data(json!({ "print": print }).to_string());
        // it's still whoever began, from where they did
        let now = async || request::within(request::later(asking.as_ref(), s.now()), with(s.clone(), g.clone(), t.clone(), &headers, |_, _, x| Ok(x.print.clone()))).await;
        let mut told = String::new();
        loop {
            // whatever happened, it's asked again whether anything may be seen, and what
            match now().await {
                Ok(p) if told.is_empty() => {
                    if send.send(Ok(word("ready", &p))).await.is_err() {
                        return;
                    }
                    told = p;
                }
                Ok(p) if p != told => {
                    if send.send(Ok(word("changed", &p))).await.is_err() {
                        return;
                    }
                    told = p;
                }
                Ok(_) => {}
                Err(Shut::Else(e)) => {
                    eprintln!("a link that somebody listens with: {e}");
                    return;
                }
                Err(_) => {
                    let _ = send.send(Ok(sse::Event::default().event("closed").data("{}"))).await;
                    return;
                }
            }
            let later = tokio::time::Instant::now() + Duration::from_secs(30);
            loop {
                tokio::select! {
                    () = send.closed() => return,
                    e = news.recv() => match e {
                        // much can happen at once, and it's looked at once
                        Ok(Event::Change(_)) => {
                            tokio::time::sleep(Duration::from_millis(60)).await;
                            break;
                        }
                        Ok(Event::Other { name, .. }) if name == links::CHANGED => break,
                        Ok(Event::Other { .. }) => {}
                        Err(RecvError::Lagged(_)) => break,
                        // the landscape was closed, so there's nothing more to come. If it's still there, the browser asks again
                        Err(RecvError::Closed) => {
                            if now().await.is_err() {
                                let _ = send.send(Ok(sse::Event::default().event("closed").data("{}"))).await;
                            }
                            return;
                        }
                    },
                    r = rights.recv() => match r {
                        Ok(r) if r.organization == organization => break,
                        Ok(_) => {}
                        Err(RecvError::Lagged(_)) => break,
                        Err(RecvError::Closed) => return,
                    },
                    // a link and a session also end by themselves
                    () = tokio::time::sleep_until(later) => break,
                }
            }
            while news.try_recv().is_ok() {}
        }
    });
    let keep = sse::KeepAlive::new().interval(Duration::from_secs(20));
    let mut r = Sse::new(tokio_stream::wrappers::ReceiverStream::new(get)).keep_alive(keep).into_response();
    r.headers_mut().insert("x-accel-buffering", HeaderValue::from_static("no"));
    fresh(r)
}
