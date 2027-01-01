//! What the web page of a technology says about it, for whoever fills that in. The server only asks computers on the internet, and only what's in the page's
//! own tags comes back. There are no exceptions to that, as anybody who may change a landscape can ask.

use crate::api::{App, apart};
use crate::asked::Who;
use crate::error::{Error, Result, checked};
use crate::orgs::caller;
use crate::outside::{Outside, Page, Refused};
use crate::policy::Right;
use crate::Service;
use axum::extract::{Path, State};
use axum::routing::post;
use axum::{Json, Router};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use excalidraw_rs::architecture::technologies::{self, picture};
use excalidraw_rs::architecture::webpage::{MOST_BYTES, Said};
use excalidraw_rs::shared::ask;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex};

/// How many pages somebody can have asked for in a minute, and how many are asked at once for everybody. Each can take a minute if it's slow on purpose.
const MOST: usize = 20;
const AT_ONCE: usize = 8;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Asking {
    /// Such as `https://kafka.apache.org`.
    pub url: String,
    /// Whether it's the address of a picture, as the page said it before. It can be at another server, so it's asked for by itself.
    #[serde(default)]
    pub picture: bool,
}

fn get(o: &Outside, url: &str, accept: &str, most: usize) -> std::result::Result<Page, String> {
    // it's never asked where others can read along or write something else, unless whoever tests this says so
    if url.trim().get(..7).is_some_and(|s| s.eq_ignore_ascii_case("http://")) && o.inside.is_empty() {
        return Err("Only addresses that begin with https:// are asked".into());
    }
    let handle = tokio::runtime::Handle::try_current().map_err(|e| e.to_string())?;
    handle.block_on(o.ask(url, None, None, accept, most)).map_err(|e| match e {
        Refused::NoAddress => "There's no such address on the internet".into(),
        Refused::TooSlow => "It takes too long to answer".into(),
        _ => "Nobody answers there".into(),
    })
}

impl Service {
    /// What a page says. The mistake is a sentence about the page.
    pub fn page_says(&self, url: &str) -> std::result::Result<Said, String> {
        ask::said(url, &|u| {
            let p = get(&self.config.web, u, "text/html,application/xhtml+xml", MOST_BYTES)?;
            Ok(ask::Page { status: p.status, kind: p.kind, to: p.to, body: p.body, cut: p.cut })
        })
    }

    /// A picture made small, as others for technologies are. Gives it as PNG.
    pub fn page_picture(&self, url: &str) -> std::result::Result<Vec<u8>, String> {
        let p = get(&self.config.web, url, "image/*", technologies::MOST_BYTES)?;
        if !(200..300).contains(&p.status) || p.cut {
            return Err(if p.cut { "That picture has more than 4 MB".into() } else { format!("It answered with {}", p.status) });
        }
        picture(&p.body).ok().and_then(|f| f.bytes()).ok_or("That isn't a picture that can be read".into())
    }
}

pub fn api_routes() -> Router<App> {
    Router::new().route("/landscapes/{l}/web-page", post(asked))
}

/// Who asked how often in this minute.
type Minute = (i64, HashMap<String, usize>);

fn is_too_much(user: &str, now: i64) -> bool {
    static ALL: LazyLock<Mutex<Minute>> = LazyLock::new(Default::default);
    let mut all = ALL.lock().unwrap_or_else(|e| e.into_inner());
    if all.0 != now.div_euclid(60_000) {
        *all = (now.div_euclid(60_000), HashMap::new());
    }
    let n = all.1.entry(user.into()).or_default();
    *n += 1;
    *n > MOST
}

/// One of those that are asked at once, until it's let go of.
struct Turn;

static GOING: AtomicUsize = AtomicUsize::new(0);

impl Turn {
    fn take() -> Option<Turn> {
        let n = GOING.fetch_add(1, Ordering::SeqCst);
        // one that's too much is let go of right away
        (n < AT_ONCE).then_some(Turn)
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        GOING.fetch_sub(1, Ordering::SeqCst);
    }
}

async fn asked(State(s): State<App>, Who(me): Who, Path(l): Path<String>, Json(n): Json<Asking>) -> Result<Json<Value>> {
    let l = checked(&l)?;
    apart(move || {
        caller(&s.store.db(), &l, &me.user)?.check(Right::Change)?;
        if is_too_much(&me.user, s.now()) {
            return Err(Error::TooMany);
        }
        let _turn = Turn::take().ok_or(Error::TooMany)?;
        if n.picture {
            return Ok(Json(json!({ "picture": STANDARD.encode(s.page_picture(&n.url).map_err(Error::Bad)?) })));
        }
        Ok(Json(json!(s.page_says(&n.url).map_err(Error::Bad)?)))
    }).await
}
