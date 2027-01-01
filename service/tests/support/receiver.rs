//! Somebody who's sent webhooks: a server that notes what comes and answers what a test wants, and names that stand for what a test says.

use super::*;
use axum::body::Bytes;
use axum::extract::{Request, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use excalipanel_service::hooks;
use excalipanel_service::outside::{Names, Outside};
use hmac::{Hmac, KeyInit, Mac};
use std::collections::VecDeque;
use std::net::IpAddr;
use std::sync::atomic::AtomicUsize;

#[derive(Clone, Debug)]
pub struct Got {
    pub path: String,
    pub id: String,
    pub timestamp: i64,
    pub signature: String,
    pub body: String,
    pub json: Value,
    pub headers: HeaderMap,
}

#[derive(Default)]
struct Inside {
    all: Mutex<Vec<Got>>,
    /// What's answered next. After that it's 204.
    answers: Mutex<VecDeque<u16>>,
    /// How long each takes.
    wait: AtomicI64,
    /// After how many seconds more may come, if it's too much.
    again: AtomicI64,
    now: AtomicUsize,
    most: AtomicUsize,
}

#[derive(Clone)]
pub struct Receiver {
    pub origin: String,
    pub port: u16,
    inside: Arc<Inside>,
}

async fn come(State(i): State<Arc<Inside>>, r: Request) -> impl IntoResponse {
    let n = i.now.fetch_add(1, Ordering::SeqCst) + 1;
    i.most.fetch_max(n, Ordering::SeqCst);
    let (path, headers) = (r.uri().to_string(), r.headers().clone());
    let body: Bytes = axum::body::to_bytes(r.into_body(), 10 << 20).await.unwrap();
    let h = |k: &str| headers.get(k).map(|v| v.to_str().unwrap().to_string()).unwrap_or_default();
    let body = String::from_utf8(body.to_vec()).unwrap();
    let g = Got { path, id: h("webhook-id"), timestamp: h("webhook-timestamp").parse().unwrap_or_default(), signature: h("webhook-signature"), json: serde_json::from_str(&body).unwrap_or_default(), body, headers: headers.clone() };
    i.all.lock().unwrap().push(g);
    tokio::time::sleep(Duration::from_millis(i.wait.load(Ordering::SeqCst) as u64)).await;
    i.now.fetch_sub(1, Ordering::SeqCst);
    let status = i.answers.lock().unwrap().pop_front().unwrap_or(204);
    let mut h = HeaderMap::new();
    if status == 429 && i.again.load(Ordering::SeqCst) > 0 {
        h.insert("retry-after", i.again.load(Ordering::SeqCst).into());
    }
    if (300..400).contains(&status) {
        h.insert("location", "/elsewhere".parse().unwrap());
    }
    (StatusCode::from_u16(status).unwrap(), h, "words that nobody should see")
}

impl Receiver {
    pub fn start() -> Receiver {
        let inside = Arc::new(Inside::default());
        let at = listen(axum::Router::new().fallback(come).with_state(inside.clone()));
        Receiver { origin: format!("http://127.0.0.1:{}", at.port()), port: at.port(), inside }
    }
    pub fn at(&self, path: &str) -> String {
        format!("{}{path}", self.origin)
    }
    /// What's answered to the next ones.
    pub fn answers(&self, l: &[u16]) {
        self.inside.answers.lock().unwrap().extend(l);
    }
    /// What's too much is to come again after so many seconds.
    pub fn again_after(&self, seconds: i64) {
        self.inside.again.store(seconds, Ordering::SeqCst);
    }
    pub fn takes(&self, ms: i64) {
        self.inside.wait.store(ms, Ordering::SeqCst);
    }
    pub fn most_at_once(&self) -> usize {
        self.inside.most.load(Ordering::SeqCst)
    }
    /// What came since it was last asked.
    pub fn take(&self) -> Vec<Got> {
        std::mem::take(&mut self.inside.all.lock().unwrap())
    }
    pub fn count(&self) -> usize {
        self.inside.all.lock().unwrap().len()
    }
}

impl Got {
    pub fn kind(&self) -> &str {
        self.json["type"].as_str().unwrap()
    }
    /// The signature as somebody else works it out, by the words of Standard Webhooks.
    pub fn is_signed_with(&self, secret: &str) -> bool {
        let key = STANDARD.decode(secret.strip_prefix("whsec_").unwrap()).unwrap();
        let mut m = <Hmac<sha2::Sha256> as KeyInit>::new_from_slice(&key).unwrap();
        m.update(format!("{}.{}.{}", self.id, self.timestamp, self.body).as_bytes());
        let ours = format!("v1,{}", STANDARD.encode(m.finalize().into_bytes()));
        self.signature.split(' ').any(|s| s == ours)
    }
}

/// Names that stand for what a test says. Each answer can be another one, and the last stays.
#[derive(Debug, Default)]
pub struct Book {
    pub all: Mutex<HashMap<String, Vec<Vec<IpAddr>>>>,
    pub asked: AtomicUsize,
}

impl Book {
    pub fn says(&self, host: &str, l: &[&[&str]]) {
        self.all.lock().unwrap().insert(host.into(), l.iter().map(|a| a.iter().map(|a| a.parse().unwrap()).collect()).collect());
    }
}

impl Names for Book {
    fn find(&self, host: &str) -> std::io::Result<Vec<IpAddr>> {
        self.asked.fetch_add(1, Ordering::SeqCst);
        let mut all = self.all.lock().unwrap();
        let l = all.get_mut(host).ok_or(std::io::ErrorKind::NotFound)?;
        Ok(if l.len() > 1 { l.remove(0) } else { l[0].clone() })
    }
}

/// Lets a server send to some receivers, with a book of names.
pub fn sending(c: &mut Config, to: &[&str], book: &Arc<Book>) {
    c.outside = Outside { inside: to.iter().map(|s| s.to_string()).collect(), names: book.clone() };
}

impl Server {
    /// Sends all that's due, until nothing is left.
    pub fn send_events(&self) -> usize {
        runtime().block_on(hooks::send(self.s.clone(), false)).unwrap()
    }
}
