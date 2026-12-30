//! How a page reaches the server that it came from: with `fetch`, which sends the cookie of whoever is signed in by itself. The page
//! never gets to see that, and has nothing else that anybody could be known by. What it's like on a computer is in `shared/wire.rs`.

use super::Asked;
use egui::Context;
use js_sys::Uint8Array;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::pin::pin;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, channel};
use std::task::{Poll, Waker};
use std::time::Duration;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{AbortController, Headers, ReadableStreamDefaultReader, RequestCache, RequestInit, RequestRedirect, Response};

/// How long the server has for a first answer to something that goes on.
const PATIENCE: Duration = Duration::from_secs(20);

pub(super) fn begin<F: Future<Output = ()> + 'static>(work: impl FnOnce() -> F) {
    spawn_local(work());
}

/// Asks the server on the side, and wakes the page when that's done.
pub fn asking<T: 'static, F: Future<Output = T> + 'static>(ctx: &Context, work: impl FnOnce() -> F) -> Receiver<T> {
    let (tx, rx) = channel();
    let (ctx, work) = (ctx.clone(), work());
    spawn_local(async move {
        let _ = tx.send(work.await);
        ctx.request_repaint();
    });
    rx
}

pub(super) async fn rest(d: Duration) {
    let wait = js_sys::Promise::new(&mut |done, _| {
        let w = web_sys::window().expect("it's in a page");
        let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(&done, d.as_millis() as i32);
    });
    let _ = JsFuture::from(wait).await;
}

/// Does it until it's done, or until `over` says what's to be said instead. That's asked twice a second, or less often if nobody
/// looks at the page.
pub(super) async fn unless<T, F: Future<Output = T>>(work: impl FnOnce() -> F, over: impl Fn() -> Option<T>) -> T {
    let mut work = pin!(work());
    loop {
        let mut pause = pin!(rest(Duration::from_millis(500)));
        let done = std::future::poll_fn(|cx| match work.as_mut().poll(cx) {
            Poll::Ready(t) => Poll::Ready(Some(t)),
            Poll::Pending => pause.as_mut().poll(cx).map(|()| None),
        });
        if let Some(t) = done.await.or_else(&over) {
            return t;
        }
    }
}

struct Line<T> {
    waits: VecDeque<T>,
    wakes: Option<Waker>,
    ended: bool,
}

/// What's to be done, one after the other.
pub(super) struct Queue<T>(Rc<RefCell<Line<T>>>);

pub(super) struct Sender<T>(Rc<RefCell<Line<T>>>);

pub(super) fn queue<T>() -> (Sender<T>, Queue<T>) {
    let l = Rc::new(RefCell::new(Line { waits: VecDeque::new(), wakes: None, ended: false }));
    (Sender(l.clone()), Queue(l))
}

impl<T> Sender<T> {
    pub(super) fn send(&self, t: T) -> Result<(), T> {
        let mut l = self.0.borrow_mut();
        if l.ended {
            return Err(t);
        }
        l.waits.push_back(t);
        l.wakes.take().iter().for_each(Waker::wake_by_ref);
        Ok(())
    }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        let mut l = self.0.borrow_mut();
        l.ended = true;
        l.wakes.take().iter().for_each(Waker::wake_by_ref);
    }
}

impl<T> Drop for Queue<T> {
    fn drop(&mut self) {
        self.0.borrow_mut().ended = true;
    }
}

impl<T> Queue<T> {
    /// Nothing once nobody can add anything any more.
    pub(super) async fn next(&self) -> Option<T> {
        std::future::poll_fn(|cx| {
            let mut l = self.0.borrow_mut();
            match l.waits.pop_front() {
                None if !l.ended => {
                    l.wakes = Some(cx.waker().clone());
                    Poll::Pending
                }
                t => Poll::Ready(t),
            }
        }).await
    }

    /// The last thing that's there already.
    pub(super) fn last(&self) -> Option<T> {
        self.0.borrow_mut().waits.drain(..).last()
    }
}

/// Ends what's asked if nobody waits for it any more.
struct Ends(AbortController);

impl Drop for Ends {
    fn drop(&mut self) {
        self.0.abort();
    }
}

fn why(e: JsValue) -> String {
    let said = e.dyn_ref::<js_sys::Error>().map_or_else(|| format!("{e:?}"), |e| String::from(e.message()));
    format!("The server can't be reached: {said}")
}

async fn fetch(a: &Asked<'_>, seconds: Option<u64>) -> Result<(Response, Ends), String> {
    let ends = Ends(AbortController::new().map_err(why)?);
    let (o, h) = (RequestInit::new(), Headers::new().map_err(why)?);
    o.set_method(a.method);
    o.set_signal(Some(&ends.0.signal()));
    o.set_cache(RequestCache::NoStore);
    // whoever leads elsewhere isn't the server
    o.set_redirect(RequestRedirect::Error);
    // a page of somebody else can't send this
    h.set("x-excalipanel", "browser").map_err(why)?;
    // somebody else may have signed in with another page of this browser since
    if !a.account.user.is_empty() {
        h.set("x-excalipanel-as", &a.account.user).map_err(why)?;
    }
    if let Some((mime, b)) = a.body {
        h.set("content-type", mime).map_err(why)?;
        o.set_body(&Uint8Array::from(b));
    }
    o.set_headers(&h);
    let w = web_sys::window().expect("it's in a page");
    let answer = JsFuture::from(w.fetch_with_str_and_init(&a.url, &o));
    let late = async {
        rest(seconds.map_or(PATIENCE, Duration::from_secs)).await;
        None
    };
    let (mut answer, mut late) = (pin!(async { Some(answer.await) }), pin!(late));
    let first = std::future::poll_fn(|cx| match answer.as_mut().poll(cx) {
        Poll::Pending => late.as_mut().poll(cx),
        r => r,
    });
    let r = first.await.ok_or("The server took too long to answer")?.map_err(why)?;
    Ok((r.unchecked_into(), ends))
}

async fn all_of(r: &Response) -> Result<Vec<u8>, String> {
    let b = JsFuture::from(r.array_buffer().map_err(why)?).await.map_err(why)?;
    Ok(Uint8Array::new(&b).to_vec())
}

/// Gives the status and what came, or why nothing did.
pub(super) async fn send(a: &Asked<'_>, seconds: u64) -> Result<(u16, Vec<u8>), String> {
    let (r, _ends) = fetch(a, Some(seconds)).await?;
    let b = all_of(&r).await?;
    Ok((r.status(), b))
}

/// An answer that goes on for as long as there's something to tell.
pub(super) struct Lines {
    from: ReadableStreamDefaultReader,
    had: Vec<u8>,
    /// How much of that was looked at.
    seen: usize,
    _ends: Ends,
}

/// The same as `send`, if there's no such answer.
pub(super) async fn listen(a: &Asked<'_>) -> Result<Result<Lines, (u16, Vec<u8>)>, String> {
    let (r, ends) = fetch(a, None).await?;
    if r.status() != 200 {
        return Ok(Err((r.status(), all_of(&r).await.unwrap_or_default())));
    }
    let from = r.body().ok_or("there's nothing in it")?.get_reader().unchecked_into();
    Ok(Ok(Lines { from, had: vec![], seen: 0, _ends: ends }))
}

impl Lines {
    pub(super) async fn next(&mut self) -> Option<Result<String, String>> {
        loop {
            if let Some(n) = self.had[self.seen..].iter().position(|b| *b == b'\n') {
                let rest = self.had.split_off(self.seen + n + 1);
                let mut line = std::mem::replace(&mut self.had, rest);
                self.seen = 0;
                line.pop();
                if line.last() == Some(&b'\r') {
                    line.pop();
                }
                return Some(String::from_utf8(line).map_err(|e| e.to_string()));
            }
            self.seen = self.had.len();
            let part = match JsFuture::from(self.from.read()).await {
                Ok(p) => p,
                Err(e) => return Some(Err(why(e))),
            };
            let get = |k: &str| js_sys::Reflect::get(&part, &k.into()).unwrap_or_default();
            if get("done").is_truthy() {
                return None;
            }
            self.had.extend(Uint8Array::new(&get("value")).to_vec());
        }
    }
}
