//! How the app reaches servers from a computer. In a browser `web/wire.rs` is there instead of it, where nothing can be waited for,
//! which is why whatever asks a server is written as if it could wait. Here it does so by itself: each of these is done once it's called.

use super::Asked;
use crate::lang;
use egui::Context;
use std::io::{BufRead, BufReader};
use std::pin::pin;
pub(super) use std::sync::mpsc::Sender;
use std::sync::mpsc::{Receiver, channel};
use std::task::{Poll, Waker};
use std::time::Duration;

/// What comes of something that never waits for anything but the server.
pub fn now<F: Future>(f: F) -> F::Output {
    match pin!(f).poll(&mut std::task::Context::from_waker(Waker::noop())) {
        Poll::Ready(t) => t,
        Poll::Pending => unreachable!("nothing on a computer waits this way"),
    }
}

/// Does it on the side.
pub(super) fn begin<F: Future<Output = ()>>(work: impl FnOnce() -> F + Send + 'static) {
    std::thread::spawn(move || now(work()));
}

/// Asks servers on the side, and wakes the window when that's done.
pub fn asking<T: Send + 'static, F: Future<Output = T>>(ctx: &Context, work: impl FnOnce() -> F + Send + 'static) -> Receiver<T> {
    let (tx, rx) = channel();
    let (ctx, language) = (ctx.clone(), lang::code());
    std::thread::spawn(move || {
        lang::set(language);
        let _ = tx.send(now(work()));
        ctx.request_repaint();
    });
    rx
}

/// Does it until it's done, or until `over` says what's to be said instead. That's asked twice a second.
pub(super) async fn unless<T: Send + 'static, F: Future<Output = T>>(work: impl FnOnce() -> F + Send + 'static, over: impl Fn() -> Option<T>) -> T {
    let (tx, rx) = channel();
    // whoever reads from a connection that's only half there reads forever, so that's left to a thread that's let go of
    std::thread::spawn(move || drop(tx.send(now(work()))));
    loop {
        if let Ok(t) = rx.recv_timeout(Duration::from_millis(500)) {
            return t;
        }
        if let Some(t) = over() {
            return t;
        }
    }
}

pub(super) async fn rest(d: Duration) {
    std::thread::sleep(d);
}

/// What's to be done, one after the other.
pub(super) struct Queue<T>(Receiver<T>);

pub(super) fn queue<T>() -> (Sender<T>, Queue<T>) {
    let (tx, rx) = channel();
    (tx, Queue(rx))
}

impl<T> Queue<T> {
    /// Nothing once nobody can add anything any more.
    pub(super) async fn next(&self) -> Option<T> {
        self.0.recv().ok()
    }

    /// The last thing that's there already.
    pub(super) fn last(&self) -> Option<T> {
        self.0.try_iter().last()
    }
}

pub(super) fn agent(timeout: Option<u64>, here: bool) -> ureq::Agent {
    let c = ureq::Agent::config_builder().tls_config(crate::ai::tls()).http_status_as_error(false).max_redirects(0).timeout_connect(Some(Duration::from_secs(10)));
    let c = if here { c.proxy(None) } else { c };
    let c = match timeout {
        Some(s) => c.timeout_global(Some(Duration::from_secs(s))),
        // it lasts as long as something is open, but not until there's a first answer
        None => c.timeout_recv_response(Some(Duration::from_secs(20))),
    };
    c.build().into()
}

/// For asking whether pages are there, without anything that says who asks. Nothing is followed further than a few steps.
pub(crate) fn agent_for_pages() -> ureq::Agent {
    let c = ureq::Agent::config_builder().tls_config(crate::ai::tls()).http_status_as_error(false).max_redirects(4).max_redirects_will_error(false);
    c.timeout_connect(Some(Duration::from_secs(6))).timeout_global(Some(Duration::from_secs(12))).build().into()
}

fn away(e: ureq::Error) -> String {
    match e {
        ureq::Error::Timeout(_) => "The server took too long to answer".into(),
        e => format!("The server can't be reached: {e}"),
    }
}

/// Gives the status and what came, or why nothing did.
pub(super) async fn send(a: &Asked<'_>, seconds: u64) -> Result<(u16, Vec<u8>), String> {
    let r = ureq::http::Request::builder().method(a.method).uri(&a.url).header("authorization", format!("Bearer {}", a.account.token));
    let agent = agent(Some(seconds), crate::ai::is_here(&a.account.server));
    let odd = |e: ureq::http::Error| e.to_string();
    let mut r = match a.body {
        Some((mime, b)) => agent.run(r.header("content-type", mime).body(b).map_err(odd)?),
        None => agent.run(r.body(()).map_err(odd)?),
    }.map_err(away)?;
    let bytes = r.body_mut().with_config().limit(256 << 20).read_to_vec().map_err(away)?;
    Ok((r.status().as_u16(), bytes))
}

/// An answer that goes on for as long as there's something to tell.
pub(super) struct Lines(std::io::Lines<BufReader<ureq::BodyReader<'static>>>);

/// The same as `send`, if there's no such answer.
pub(super) async fn listen(a: &Asked<'_>) -> Result<Result<Lines, (u16, Vec<u8>)>, String> {
    let agent = agent(None, crate::ai::is_here(&a.account.server));
    let mut r = agent.get(&a.url).header("authorization", format!("Bearer {}", a.account.token)).call().map_err(|e| e.to_string())?;
    let status = r.status().as_u16();
    if status != 200 {
        return Ok(Err((status, r.body_mut().read_to_vec().unwrap_or_default())));
    }
    Ok(Ok(Lines(BufReader::new(r.into_body().into_reader()).lines())))
}

impl Lines {
    pub(super) async fn next(&mut self) -> Option<Result<String, String>> {
        self.0.next().map(|l| l.map_err(|e| e.to_string()))
    }
}
