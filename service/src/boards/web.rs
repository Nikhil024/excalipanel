//! What can be asked about boards over HTTP: by people in the organization, and with a link to one.

use super::access::NewAccess;
use super::keeping::{Came, Told, done, since, whole};
use super::links::{self, ChangedLink, NewLink, reach};
use super::{ChangedBoard, NewBoard, seen};
use crate::api::{App, Asking, apart, as_download};
use crate::asked::Who;
use crate::error::{Error, checked};
use crate::identity::Me;
use crate::links::{Shut, body};
use crate::policy::Right;
use crate::request;
use crate::viewer::{SESSION, answer, edition, fresh, from, typed, unpacked};
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::sse::{self, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use excalidraw_rs::architecture::Id;
use excalidraw_rs::board::mirror::Change;
use excalidraw_rs::board::reference::Reference;
use excalidraw_rs::model::FileData;
use serde::Deserialize;
use serde_json::{Value, json};
use std::convert::Infallible;
use std::time::Duration;
use tokio::sync::broadcast::error::RecvError;

type Result<T, E = Error> = std::result::Result<T, E>;

const MB: usize = 1 << 20;
const PAGE: &str = include_str!("../../web/viewer/board.html");

/// Below `/api`.
pub fn routes() -> Router<App> {
    Router::new()
        .route("/organizations/{o}/boards", get(list).post(add))
        .route("/organizations/{o}/references", post(references))
        .route("/boards/{b}", get(info).patch(change).delete(remove))
        .route("/boards/{b}/restore", post(restore))
        .route("/boards/{b}/drawing", get(drawing))
        .route("/boards/{b}/events", get(events))
        .route("/boards/{b}/changes", post(draw).layer(DefaultBodyLimit::max(40 * MB)))
        .route("/boards/{b}/images/{i}", get(image).put(put_image).layer(DefaultBodyLimit::max(21 * MB)))
        .route("/boards/{b}/presence", post(presence).layer(DefaultBodyLimit::max(4096)))
        .route("/boards/{b}/picture", get(picture))
        .route("/boards/{b}/file", get(file))
        .route("/boards/{b}/access", get(access).put(change_access))
        .route("/boards/{b}/links", get(all_links).post(add_link))
        .route("/boards/{b}/links/{i}", patch(change_link).delete(revoke_link))
}

/// For whoever has a link.
pub fn for_guests() -> Router<App> {
    Router::new()
        .route("/board/{token}", get(page))
        .route("/board/{token}/about", get(about))
        .route("/board/{token}/picture", get(large))
        .route("/board/{token}/events", get(watch))
        .route("/board/{token}/sso", get(leave).post(come_back))
        .route("/board/{token}/password", post(password).layer(DefaultBodyLimit::max(4096)))
}

async fn list(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Query(q): Query<Asking>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || Ok(Json(json!(s.boards(&o, &me.user, q.contains_key("deleted"))?)))).await
}

async fn add(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Json(n): Json<NewBoard>) -> Result<(StatusCode, Json<Value>)> {
    let o = checked(&o)?;
    apart(move || {
        let id = s.new_board(&o, &me.user, &n)?;
        Ok((StatusCode::CREATED, Json(json!(s.board_info(&id, &me.user)?))))
    }).await
}

#[derive(Deserialize)]
struct Objects {
    objects: Vec<Reference>,
}

async fn references(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Json(r): Json<Objects>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || {
        crate::orgs::role(&s.store.db(), &o, &me.user)?;
        Ok(Json(json!(s.references(&o, &me.user, &r.objects)?)))
    }).await
}

async fn info(State(s): State<App>, Who(me): Who, Path(b): Path<String>) -> Result<Json<Value>> {
    let b = checked(&b)?;
    apart(move || {
        let (mut v, rights, settings) = {
            let i = s.board_info(&b, &me.user)?;
            let x = seen(&s.store.db(), &b, &me.user, Right::Browse)?;
            let all = [("change", Right::Change), ("export", Right::Export), ("share", Right::Share), ("manage", Right::Manage)];
            (json!(i), all.into_iter().filter(|r| x.check(r.1).is_ok()).map(|r| r.0).collect::<Vec<_>>(), json!(x.who.settings))
        };
        (v["may"], v["role"], v["settings"]) = (json!(rights), v["access"].clone(), settings);
        Ok(Json(v))
    }).await
}

async fn change(State(s): State<App>, Who(me): Who, Path(b): Path<String>, Json(n): Json<ChangedBoard>) -> Result<Json<Value>> {
    let b = checked(&b)?;
    apart(move || Ok(Json(json!(s.change_board(&b, &me.user, &n)?)))).await
}

async fn remove(State(s): State<App>, Who(me): Who, Path(b): Path<String>) -> Result<StatusCode> {
    let b = checked(&b)?;
    apart(move || s.delete_board(&b, &me.user)).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn restore(State(s): State<App>, Who(me): Who, Path(b): Path<String>) -> Result<Json<Value>> {
    let b = checked(&b)?;
    apart(move || Ok(Json(json!(s.restore_board(&b, &me.user)?)))).await
}

/// What whoever asks sent before and never got an answer to, so that they're told whether it was done.
fn asked(q: &Asking) -> Vec<Id> {
    q.get("asked").into_iter().flat_map(|a| a.split(',')).filter_map(|a| checked(a).ok()).take(40).collect()
}

/// All that's on a board but for its images.
async fn drawing(State(s): State<App>, Who(me): Who, Path(b): Path<String>, Query(q): Query<Asking>) -> Result<Json<Value>> {
    let b = checked(&b)?;
    apart(move || {
        let of = s.store.name()?;
        let db = s.store.db();
        seen(&db, &b, &me.user, Right::Browse)?;
        let mut v = serde_json::to_value(whole(&db, &b, of)?)?;
        v["done"] = json!(done(&db, &b, &asked(&q))?);
        Ok(Json(v))
    }).await
}

async fn draw(State(s): State<App>, Who(me): Who, Path(b): Path<String>, Json(c): Json<Change>) -> Result<Response> {
    let b = checked(&b)?;
    apart(move || {
        Ok(match s.draw(&b, &me.user, &c)? {
            Came::Done(seq) => Json(json!({ "seq": seq })).into_response(),
            Came::Late(seq) => (StatusCode::CONFLICT, Json(json!({ "error": "late", "message": "Somebody else changed the same elements since.", "seq": seq }))).into_response(),
        })
    }).await
}

async fn image(State(s): State<App>, Who(me): Who, Path((b, i)): Path<(String, String)>) -> Result<Response> {
    let b = checked(&b)?;
    apart(move || {
        let db = s.store.db();
        seen(&db, &b, &me.user, Right::Browse)?;
        let f = super::keeping::image(&db, &b, &i)?.ok_or(Error::NotFound)?;
        let bytes = f.bytes().ok_or(Error::NotFound)?;
        // whatever it says it is, it's never run
        let mime = HeaderValue::from_str(&f.mime_type).ok().filter(|_| f.mime_type.starts_with("image/")).unwrap_or(HeaderValue::from_static("application/octet-stream"));
        let mut r = ([(header::CONTENT_TYPE, mime), (header::CONTENT_DISPOSITION, HeaderValue::from_static("attachment"))], bytes).into_response();
        r.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("default-src 'none'; sandbox"));
        Ok(r)
    }).await
}

async fn put_image(State(s): State<App>, Who(me): Who, headers: HeaderMap, Path((b, i)): Path<(String, String)>, bytes: Bytes) -> Result<StatusCode> {
    let (b, i) = (checked(&b)?, checked(&i).map_err(|_| Error::Bad("The image has an id that can't be.".into()))?);
    let mime = headers.get(header::CONTENT_TYPE).and_then(|h| h.to_str().ok()).unwrap_or_default().to_string();
    apart(move || s.put_board_image(&b, &me.user, &FileData { id: i, ..FileData::from_bytes(&mime, &bytes) })).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Where somebody is, and what they've selected, for others who look at the same. It's told on and never kept.
#[derive(Deserialize)]
struct Place {
    /// Another one for each window, made by it.
    at: Id,
    #[serde(default)]
    point: Option<[f64; 2]>,
    #[serde(default)]
    gone: bool,
}

async fn presence(State(s): State<App>, Who(me): Who, Path(b): Path<String>, Json(p): Json<Place>) -> Result<StatusCode> {
    let (b, at) = (checked(&b)?, checked(&p.at)?);
    if p.point.is_some_and(|x| !x.iter().all(|v| v.is_finite())) {
        return Err(Error::Bad("This isn't a place.".into()));
    }
    apart(move || {
        seen(&s.store.db(), &b, &me.user, Right::Browse)?;
        let gone = p.gone || s.preferences(&me)?["presence"] == false;
        s.boards.tell(&b, "presence", if gone { json!({ "at": at, "gone": true }) } else { json!({ "at": at, "user": me.user, "name": me.name, "point": p.point }) });
        Ok(())
    }).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// A small one for lists. There's none if there's nothing on the board.
async fn picture(State(s): State<App>, Who(me): Who, Path(b): Path<String>, Query(q): Query<Asking>) -> Result<Response> {
    let b = checked(&b)?;
    // many are asked for at once, and each takes memory while it's drawn
    let _one = s.board_gate.drawing.clone().acquire_owned().await.map_err(|_| Error::TooMany)?;
    let t = s.clone();
    let p = apart(move || t.board_picture(&b, &me.user, q.contains_key("dark"))).await?;
    Ok(match p {
        Some(p) => ([(header::CONTENT_TYPE, HeaderValue::from_static("image/png"))], p.to_vec()).into_response(),
        None => StatusCode::NO_CONTENT.into_response(),
    })
}

async fn file(State(s): State<App>, Who(me): Who, Path(b): Path<String>) -> Result<Response> {
    let b = checked(&b)?;
    apart(move || {
        let (name, text) = s.board_file(&b, &me.user)?;
        Ok(as_download(&format!("{name}.excalidraw"), "application/json", text.into_bytes()))
    }).await
}

async fn access(State(s): State<App>, Who(me): Who, Path(b): Path<String>) -> Result<Json<Value>> {
    let b = checked(&b)?;
    apart(move || Ok(Json(json!(s.board_access(&b, &me.user)?)))).await
}

async fn change_access(State(s): State<App>, Who(me): Who, Path(b): Path<String>, Json(n): Json<NewAccess>) -> Result<Json<Value>> {
    let b = checked(&b)?;
    apart(move || Ok(Json(json!(s.change_board_access(&b, &me.user, &n)?)))).await
}

async fn all_links(State(s): State<App>, Who(me): Who, Path(b): Path<String>) -> Result<Json<Value>> {
    let b = checked(&b)?;
    apart(move || {
        let (on, links) = s.board_links(&b, &me.user)?;
        Ok(Json(json!({ "on": on, "links": links })))
    }).await
}

// what's sent can have a password in it, so no error repeats it
async fn add_link(State(s): State<App>, Who(me): Who, Path(b): Path<String>, n: Bytes) -> Result<(StatusCode, Json<Value>)> {
    let b = checked(&b)?;
    apart(move || Ok((StatusCode::CREATED, Json(s.add_board_link(&b, &me.user, &body::<NewLink>(&n)?)?)))).await
}

async fn change_link(State(s): State<App>, Who(me): Who, Path((b, i)): Path<(String, String)>, c: Bytes) -> Result<Json<Value>> {
    let (b, i) = (checked(&b)?, checked(&i)?);
    apart(move || Ok(Json(json!(s.change_board_link(&b, &i, &me.user, &body::<ChangedLink>(&c)?)?)))).await
}

async fn revoke_link(State(s): State<App>, Who(me): Who, Path((b, i)): Path<(String, String)>) -> Result<StatusCode> {
    let (b, i) = (checked(&b)?, checked(&i)?);
    apart(move || s.revoke_board_link(&b, &i, &me.user)).await?;
    Ok(StatusCode::NO_CONTENT)
}

// --------------------------------------------------------------------------- events

/// Whoever stops to listen isn't there any more, however that comes.
struct Left {
    s: App,
    board: Id,
    at: Option<Id>,
}

impl Drop for Left {
    fn drop(&mut self) {
        if let Some(at) = self.at.take() {
            self.s.boards.tell(&self.board, "presence", json!({ "at": at, "gone": true }));
        }
    }
}

/// Whether somebody still may look at a board. Nothing if they're only to sign in once more, or if it can't be known just now.
async fn still(s: &App, me: &Me, board: &str, asking: Option<&std::sync::Arc<request::Request>>) -> Option<bool> {
    let (t, b, me) = (s.clone(), board.to_string(), me.clone());
    let done = request::within(request::later(asking, s.now()), apart(move || {
        if !t.is_session(&me.session)? {
            return Ok(Some(false));
        }
        let c = seen(&t.store.db(), &b, &me.user, Right::Browse);
        Ok(if matches!(c, Err(Error::Sso(_))) { None } else { Some(c.is_ok()) })
    })).await;
    if s.store.is_locked() { None } else { done.unwrap_or(Some(false)) }
}

/// Tells what's new since a change, and then each that comes, for as long as whoever listens may. What was missed is told in one.
async fn events(State(s): State<App>, Who(me): Who, headers: HeaderMap, Path(b): Path<String>, Query(q): Query<Asking>) -> Result<Response> {
    let b = checked(&b)?;
    let last = headers.get("last-event-id").and_then(|h| h.to_str().ok()).or(q.get("after").map(|a| a.as_str()));
    let after: u64 = last.and_then(|a| a.parse().ok()).ok_or_else(|| Error::Bad("It has to say after which change.".into()))?;
    let (send, get) = tokio::sync::mpsc::channel::<Result<sse::Event, Infallible>>(64);
    let mut rights = s.hub.rights();
    let (t, id, of, user, sent) = (s.clone(), b.clone(), q.get("of").cloned(), me.user.clone(), asked(&q));
    let (missed, mut news) = apart(move || {
        seen(&t.store.db(), &id, &user, Right::Browse)?;
        // listening begins before what was missed is looked up, so nothing falls in between
        let news = t.boards.listen(&id);
        // a copy of what came after a backup that the server went back to has nothing in common with it
        let ours = of.is_none_or(|n| t.store.name().is_ok_and(|x| x == n));
        Ok((if ours { since(&t.store.db(), &id, after, &sent)? } else { None }, news))
    }).await?;
    let asking = request::now();
    let left = Left { s: s.clone(), board: b.clone(), at: q.get("as").and_then(|a| checked(a).ok()) };
    tokio::spawn(async move {
        let _left = left;
        let word = |w: &str| sse::Event::default().event(w).data("{}");
        let tell = |n: &excalidraw_rs::board::mirror::News| sse::Event::default().event("news").id(n.seq.to_string()).data(serde_json::to_string(n).unwrap_or_default());
        let Some(missed) = missed else {
            let _ = send.send(Ok(word("behind"))).await;
            return;
        };
        let mut at = missed.seq;
        // also if nothing is new, as it says what became of what was sent
        if send.send(Ok(tell(&missed))).await.is_err() || send.send(Ok(word("ready"))).await.is_err() {
            return;
        }
        let mut look = tokio::time::interval(s.config.look);
        look.tick().await;
        loop {
            let ask = tokio::select! {
                // whether they still may comes before what there is to tell
                biased;
                () = send.closed() => return,
                r = rights.recv() => match r {
                    Ok(r) => r.user.as_ref().is_none_or(|u| *u == me.user).then_some(true),
                    Err(_) => Some(true),
                },
                _ = look.tick() => Some(false),
                e = news.recv() => match e {
                    Ok(Told::News(n)) if n.seq <= at => None,
                    Ok(Told::News(n)) if n.seq == at + 1 => {
                        at = n.seq;
                        if send.send(Ok(tell(&n))).await.is_err() {
                            return;
                        }
                        None
                    }
                    Ok(Told::Other(name, v)) => {
                        // links are nothing that whoever draws has to do with
                        if name != crate::links::CHANGED && send.send(Ok(sse::Event::default().event(name).data(v.to_string()))).await.is_err() {
                            return;
                        }
                        None
                    }
                    // one was missed as it was too slow, or the board was closed. It asks again from where it was
                    Ok(Told::News(_)) | Err(RecvError::Lagged(_) | RecvError::Closed) => return,
                },
            };
            let Some(tells) = ask else { continue };
            match still(&s, &me, &b, asking.as_ref()).await {
                Some(true) if tells => {
                    if send.send(Ok(word("access"))).await.is_err() {
                        return;
                    }
                }
                Some(true) => {}
                Some(false) => {
                    let _ = send.send(Ok(word("no-access"))).await;
                    return;
                }
                // it asks again, and is told why there's nothing
                None => return,
            }
        }
    });
    Ok(streamed(get))
}

fn streamed(get: tokio::sync::mpsc::Receiver<Result<sse::Event, Infallible>>) -> Response {
    let keep = sse::KeepAlive::new().interval(Duration::from_secs(20));
    let mut r = Sse::new(tokio_stream::wrappers::ReceiverStream::new(get)).keep_alive(keep).into_response();
    // so that a proxy passes it on at once
    r.headers_mut().insert("x-accel-buffering", HeaderValue::from_static("no"));
    r
}

// --------------------------------------------------------------------- with a link

fn session(headers: &HeaderMap) -> Option<String> {
    headers.get(SESSION).and_then(|h| h.to_str().ok()).map(str::to_string)
}

async fn page() -> Response {
    // a link that doesn't work has the same page, which finds out by itself
    const POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' blob: data:; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";
    let mut r = ([(header::CONTENT_TYPE, "text/html; charset=utf-8")], PAGE.replace("{edition}", edition())).into_response();
    r.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static(POLICY));
    fresh(r)
}

/// However many ask with links, they leave room for the people who work here.
async fn guest<T: Send + 'static>(s: &App, f: impl FnOnce(&App) -> Result<T, Shut> + Send + 'static) -> Result<T, Shut> {
    let Ok(_turn) = s.board_gate.work.clone().acquire_owned().await else { return Err(Shut::TooMany) };
    let t = s.clone();
    tokio::task::spawn_blocking(request::carried(move || f(&t))).await.unwrap_or_else(|e| Err(Shut::Else(Error::Broken(format!("a task: {e}")))))
}

async fn about(State(s): State<App>, headers: HeaderMap, Path(t): Path<String>) -> Response {
    let had = session(&headers);
    answer(guest(&s, move |s| reach(s, &t, had.as_deref()).map(|(_, b)| Json(json!({ "name": b.name, "revision": b.seq })))).await)
}

async fn large(State(s): State<App>, headers: HeaderMap, Path(t): Path<String>, Query(q): Query<Asking>) -> Response {
    let had = session(&headers);
    let Ok(_one) = s.board_gate.drawing.clone().acquire_owned().await else { return answer(Err::<(), _>(Shut::TooMany)) };
    let made = guest(&s, move |s| links::picture(s, &t, had.as_deref(), q.contains_key("dark"))).await;
    answer(made.and_then(|p| unpacked(&headers, &p).map_err(Shut::Else)).map(|r| {
        let mut r = typed(r, "image/svg+xml");
        // opened by itself it can do nothing either
        r.headers_mut().insert(header::CONTENT_SECURITY_POLICY, HeaderValue::from_static("default-src 'none'; img-src data:; style-src 'none'; frame-ancestors 'none'; sandbox"));
        r
    }))
}

#[derive(Deserialize)]
struct Password {
    password: String,
}

async fn password(State(s): State<App>, headers: HeaderMap, Path(t): Path<String>, b: Bytes) -> Response {
    let Ok(p) = serde_json::from_slice::<Password>(&b) else { return answer(Err::<(), _>(Shut::Else(Error::Bad("The password is missing.".into())))) };
    let (from, had) = (from(), session(&headers));
    // working out a password takes memory
    let Ok(_one) = s.board_gate.drawing.clone().acquire_owned().await else { return answer(Err::<(), _>(Shut::TooMany)) };
    answer(guest(&s, move |s| links::enter(s, &s.board_gate, &t, &p.password, &from, had.as_deref())).await.map(|x| Json(json!({ "session": x }))))
}

/// Leads to where people say who they are.
async fn leave(State(s): State<App>, Path(t): Path<String>) -> Response {
    let u = t.clone();
    let found = guest(&s, move |s| links::opened(s, &s.store.db(), &u).map(|x| x.1.organization)).await;
    fresh(match found {
        Ok(o) => crate::sso::for_link(s, o, t).await.unwrap_or_else(IntoResponse::into_response),
        Err(e) => e.into_response(),
    })
}

#[derive(Deserialize)]
struct Code {
    code: String,
}

async fn come_back(State(s): State<App>, Path(t): Path<String>, Json(c): Json<Code>) -> Response {
    let done = apart(move || {
        links::opened(&s, &s.store.db(), &t).map_err(|_| Error::NotFound)?;
        crate::sso::fetch(&s, &c.code)
    }).await;
    fresh(done.map_or_else(IntoResponse::into_response, |session| Json(json!({ "session": session })).into_response()))
}

/// Tells that something was changed, and when there's nothing to be seen any more. Never what it was, nor by whom.
async fn watch(State(s): State<App>, headers: HeaderMap, Path(t): Path<String>) -> Response {
    let (had, mut rights) = (session(&headers), s.hub.rights());
    let (u, h) = (t.clone(), had.clone());
    let (link, board, mut news) = match guest(&s, move |s| reach(s, &u, h.as_deref()).map(|(l, b)| (l.id, b.id.clone(), s.boards.listen(&b.id)))).await {
        Ok(x) => x,
        Err(e) => return answer(Err::<(), _>(e)),
    };
    let one = match s.board_gate.listens(&link, &from()) {
        Ok(o) => o,
        Err(e) => return answer(Err::<(), _>(e)),
    };
    drop(board);
    let (send, get) = tokio::sync::mpsc::channel::<Result<sse::Event, Infallible>>(8);
    let asking = request::now();
    tokio::spawn(async move {
        let _one = one;
        let mut told = None;
        loop {
            // whatever happened, it's asked again whether anything may be seen
            let (u, h) = (t.clone(), had.clone());
            let now = request::within(request::later(asking.as_ref(), s.now()), guest(&s, move |s| reach(s, &u, h.as_deref()).map(|x| x.1.seq))).await;
            match now {
                Ok(n) if told != Some(n) => {
                    let name = if told.is_none() { "ready" } else { "changed" };
                    if send.send(Ok(sse::Event::default().event(name).data(json!({ "revision": n }).to_string()))).await.is_err() {
                        return;
                    }
                    told = Some(n);
                }
                Ok(_) => {}
                Err(Shut::Else(_)) => return,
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
                        Ok(Told::News(_)) => {
                            tokio::time::sleep(Duration::from_millis(400)).await;
                            break;
                        }
                        Ok(Told::Other(name, _)) if name == crate::links::CHANGED => break,
                        Ok(_) => {}
                        Err(RecvError::Lagged(_)) => break,
                        Err(RecvError::Closed) => {
                            // nobody has it open any more, or it was deleted, which the next look tells
                            tokio::time::sleep(Duration::from_millis(400)).await;
                            let (u, h) = (t.clone(), had.clone());
                            let Ok(n) = guest(&s, move |s| reach(s, &u, h.as_deref()).map(|(_, b)| s.boards.listen(&b.id))).await else { break };
                            news = n;
                            break;
                        }
                    },
                    r = rights.recv() => if matches!(r, Err(RecvError::Closed)) { return } else { break },
                    () = tokio::time::sleep_until(later) => break,
                }
            }
        }
    });
    fresh(streamed(get))
}
