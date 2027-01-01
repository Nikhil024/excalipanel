//! Asks an AI service from a page, with a key that only this page has. The server of the page has nothing to do with it. Which services the browser
//! lets it ask at all is in the content security policy that the page came with: none, unless whoever is signed in chose one.

use super::js;
use crate::ai::Service;
use crate::app::App;
use crate::shared::Account;
use js_sys::Uint8Array;
use std::pin::pin;
use std::task::Poll;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{AbortController, Headers, RequestCache, RequestCredentials, RequestInit, RequestMode, RequestRedirect, Response};

pub(crate) enum NoAnswer {
    Late,
    /// It's there, but lets no page ask it.
    Forbidden,
    Away(String),
}

/// Gives the status and what was said.
pub(crate) async fn ask(url: &str, headers: &[(&'static str, String)], body: Option<String>, seconds: i32) -> Result<(u16, String), NoAnswer> {
    let odd = |e: JsValue| NoAnswer::Away(format!("{e:?}"));
    let ends = AbortController::new().map_err(odd)?;
    let (o, h) = (RequestInit::new(), Headers::new().map_err(odd)?);
    o.set_method(if body.is_some() { "POST" } else { "GET" });
    o.set_signal(Some(&ends.signal()));
    o.set_cache(RequestCache::NoStore);
    // the key goes nowhere else, and nothing of this page goes along with it
    o.set_redirect(RequestRedirect::Error);
    o.set_credentials(RequestCredentials::Omit);
    for (k, v) in headers {
        h.set(k, v).map_err(|_| NoAnswer::Away("the key has signs that can't be sent".into()))?;
    }
    if let Some(b) = &body {
        h.set("content-type", "application/json").map_err(odd)?;
        o.set_body(&Uint8Array::from(b.as_bytes()));
    }
    o.set_headers(&h);
    let w = web_sys::window().ok_or_else(|| NoAnswer::Away("there's no page".into()))?;
    let work = async {
        let r: Response = JsFuture::from(w.fetch_with_str_and_init(url, &o)).await?.unchecked_into();
        let b = JsFuture::from(r.array_buffer()?).await?;
        Ok::<_, JsValue>((r.status(), String::from_utf8_lossy(&Uint8Array::new(&b).to_vec()).into_owned()))
    };
    let (mut work, mut late) = (pin!(work), pin!(super::rest(seconds * 1000)));
    let done = std::future::poll_fn(|cx| match work.as_mut().poll(cx) {
        Poll::Ready(r) => Poll::Ready(Some(r)),
        Poll::Pending => late.as_mut().poll(cx).map(|()| None),
    }).await;
    match done {
        Some(Ok(r)) => Ok(r),
        None => {
            ends.abort();
            Err(NoAnswer::Late)
        }
        // browsers don't say why to a page. Without asking for anything to be read it's found out whether something is there
        Some(Err(_)) if is_there(url).await => Err(NoAnswer::Forbidden),
        Some(Err(e)) => Err(NoAnswer::Away(e.dyn_ref::<js_sys::Error>().map_or_else(|| format!("{e:?}"), |e| String::from(e.message())))),
    }
}

/// Whether anything answers at an address. It gets neither the key nor what was to be asked.
async fn is_there(url: &str) -> bool {
    let Some(at) = crate::ai::origin(url) else { return false };
    let o = RequestInit::new();
    o.set_mode(RequestMode::NoCors);
    o.set_cache(RequestCache::NoStore);
    o.set_credentials(RequestCredentials::Omit);
    let Some(w) = web_sys::window() else { return false };
    JsFuture::from(w.fetch_with_str_and_init(&format!("{at}/"), &o)).await.is_ok()
}

/// What a key is remembered under. Where a service can be anywhere that's in it, as somebody else in this browser can have chosen another one meanwhile.
fn name(user: &str, s: Service, address: &str) -> String {
    let s = match s {
        Service::Claude => "claude",
        Service::OpenAi => "openai",
        Service::Gemini => "gemini",
        Service::Compatible => &format!("other {}", crate::ai::origin(address).unwrap_or_default()),
    };
    format!("{user} {s}")
}

impl App {
    /// The keys that this browser remembers for somebody.
    pub(super) fn known_keys(&mut self, a: &Account) {
        for s in Service::ALL {
            if let Some(k) = js::key(&name(&a.user, s, self.prefs.ai.address_of(s))) {
                self.prefs.ai.here.insert(s, k);
            }
        }
    }

    fn user_of_page(&self) -> String {
        self.shared().map(|x| x.account.user.clone()).unwrap_or_default()
    }

    /// Whether the browser remembers the key of the service that's chosen.
    pub(crate) fn remembers_key(&self) -> bool {
        js::key(&name(&self.user_of_page(), self.prefs.ai.service, self.prefs.ai.address())).is_some()
    }

    /// Has the browser remember it, or forget it again.
    pub(crate) fn remember_key(&self, on: bool) {
        let key = self.prefs.ai.here.get(&self.prefs.ai.service).filter(|_| on);
        js::keep_key(&name(&self.user_of_page(), self.prefs.ai.service, self.prefs.ai.address()), key.map_or("", |k| k));
    }

    /// The one address besides the server's that the browser lets this page ask, if there's one.
    pub(crate) fn page_may_ask() -> Option<String> {
        js::may_ask()
    }
}
