//! What other programs can ask for, with a key: `/api/v1`. Each operation says here what it takes and what it gives, and from that
//! come its address, what's checked before it, what it counts as, and its description in OpenAPI. So none of these can differ.

mod boards;
mod call;
mod diagrams;
mod discussions;
mod doc;
mod findings;
mod rules;
mod flows;
mod history;
mod hooks;
pub mod jobs;
mod labels;
mod ledger;
mod logs;
mod memories;
mod model;
mod organizations;
mod pictures;
pub mod records;
mod releases;
mod reviews;
mod runs;
mod written;

pub use call::{Answer, At, Call, Page, Paging};
pub use doc::{Fault, openapi};
pub use ledger::{GAPS, ledger};

use crate::api::{App, apart};
use crate::error::{Error, Result};
use crate::keys::{Allowance, Level, Meter};
use crate::sql::{OptionalExtension, params};
use axum::body::{Body, Bytes};
use axum::extract::{Path, RawQuery, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodFilter, get, on};
use axum::{Json, Router};
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde_json::json;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock, Mutex};
use tokio::sync::Semaphore;

pub const VERSION: &str = "1.0";
/// Asking again with the same one does it once.
pub const IDEMPOTENCY: &str = "idempotency-key";
/// The revision that whoever asks had seen. If somebody changed the same since, it's refused.
pub const EXPECTED: &str = "expected-revision";
/// The revision after it.
pub const REVISION: &str = "revision";

pub type SchemaOf = fn(&mut SchemaGenerator) -> Schema;

fn schema_of<T: JsonSchema>(g: &mut SchemaGenerator) -> Schema {
    g.subschema_for::<T>()
}

pub enum Gives {
    Nothing,
    Json(SchemaOf),
    /// A file, with what it can be.
    File(&'static [&'static str]),
}

type Does = Box<dyn Fn(&Call) -> Result<Answer> + Send + Sync>;

/// One thing that can be asked for.
pub struct Operation {
    pub method: Method,
    /// After `/api/v1`.
    pub path: &'static str,
    /// What clients call it, such as `objects.list`.
    pub id: &'static str,
    /// One line for people.
    pub title: &'static str,
    pub needs: Level,
    pub meter: Meter,
    /// What it's an equivalent of, in the list of what was looked at: `docs/architecture/api-operations.csv`.
    pub like: &'static [&'static str],
    pub query: Option<SchemaOf>,
    pub body: Option<(&'static str, SchemaOf)>,
    pub gives: Gives,
    pub paged: bool,
    /// Whether it can also look at a proposal or a version, or change a proposal.
    pub at: bool,
    /// Whether it changes something beside a landscape, which has no revisions.
    pub beside: bool,
    /// Whether what's sent can have a password in it, so that nothing is kept from which it could be guessed.
    pub hides: bool,
    /// Whether a key that only tells of releases can ask for it as well.
    pub reports: bool,
    /// A header that's only for this, and what it's for.
    pub header: Option<(&'static str, &'static str)>,
    /// The names of what can be after `?`, once somebody asked.
    queries: std::sync::OnceLock<Vec<String>>,
    /// How much can be sent, in bytes.
    pub most: usize,
    does: Does,
}

/// An operation that's being described. `does` ends it.
pub struct Describe(Operation);

/// Begins one. What only looks needs a key that reads, and all else one that writes.
pub fn op(method: Method, path: &'static str, id: &'static str, title: &'static str) -> Describe {
    let looks = method == Method::GET;
    let (needs, meter) = if looks { (Level::Read, Meter::Read) } else { (Level::Write, Meter::Write) };
    let does: Does = Box::new(|_| Err(Error::Broken("nothing is done".into())));
    Describe(Operation { method, path, id, title, needs, meter, like: &[], query: None, body: None, gives: Gives::Nothing, paged: false, at: false, beside: false, hides: false, reports: false, header: None, queries: Default::default(), most: 4 << 20, does })
}

impl Describe {
    pub fn like(mut self, l: &'static [&'static str]) -> Self {
        self.0.like = l;
        self
    }
    pub fn needs(mut self, l: Level) -> Self {
        self.0.needs = l;
        self
    }
    pub fn counts_as(mut self, m: Meter) -> Self {
        self.0.meter = m;
        self
    }
    /// What can be in the address after `?`: the fields of a struct.
    pub fn query<T: JsonSchema>(mut self) -> Self {
        self.0.query = Some(schema_of::<T>);
        self
    }
    pub fn body<T: JsonSchema>(mut self) -> Self {
        self.0.body = Some(("application/json", schema_of::<T>));
        self
    }
    pub fn takes_file<T: JsonSchema>(mut self, mime: &'static str) -> Self {
        self.0.body = Some((mime, schema_of::<T>));
        self
    }
    pub fn gives<T: JsonSchema>(mut self) -> Self {
        self.0.gives = Gives::Json(schema_of::<T>);
        self
    }
    /// A page of a list of these.
    pub fn lists<T: JsonSchema>(mut self) -> Self {
        self.0.gives = Gives::Json(schema_of::<Page<T>>);
        self.0.paged = true;
        self
    }
    pub fn gives_file(mut self, mimes: &'static [&'static str]) -> Self {
        self.0.gives = Gives::File(mimes);
        self
    }
    /// More can be sent than usually, in MB.
    pub fn most(mut self, mb: usize) -> Self {
        self.0.most = mb << 20;
        self
    }
    /// It works on a proposal too with `?draft=`, and if it only looks also on a version with `?version=`.
    pub fn at(mut self) -> Self {
        self.0.at = true;
        self
    }
    /// It's about something beside a landscape, such as comments, so an expected revision makes no sense.
    pub fn beside(mut self) -> Self {
        self.0.beside = true;
        self
    }
    pub fn hides(mut self) -> Self {
        self.0.hides = true;
        self
    }
    pub fn reports(mut self) -> Self {
        self.0.reports = true;
        self
    }
    pub fn header(mut self, name: &'static str, about: &'static str) -> Self {
        self.0.header = Some((name, about));
        self
    }
    pub fn does(mut self, f: impl Fn(&Call) -> Result<Answer> + Send + Sync + 'static) -> Operation {
        self.0.does = Box::new(f);
        self.0
    }
}

impl Operation {
    /// Whether a key that reaches so far can ask for this at all.
    fn is_for(&self, l: Level) -> bool {
        if l == Level::Report { self.reports } else { self.needs <= l }
    }
}

/// All of them, by address.
pub static ALL: LazyLock<Vec<Operation>> = LazyLock::new(|| {
    let all = [
        model::operations(), labels::operations(), history::operations(), organizations::operations(), discussions::operations(), logs::operations(), hooks::operations(),
        diagrams::operations(), flows::operations(), jobs::operations(), findings::operations(), rules::operations(), written::operations(),
        releases::operations(), reviews::operations(), memories::operations(), boards::operations(), runs::operations(),
    ];
    let mut all: Vec<Operation> = all.into_iter().flatten().collect();
    all.sort_by_key(|o| (o.path, o.method.as_str().to_string()));
    all
});

/// What's being done now, so that nobody can have too much of it, or the same twice at once.
pub struct Asked {
    work: Arc<Semaphore>,
    drawing: Arc<Semaphore>,
    /// For files that are looked through, which can take a while.
    reading: Arc<Semaphore>,
    doing: Arc<Mutex<HashSet<(String, String)>>>,
    /// Imports, exports and pictures that somebody comes back for.
    jobs: Arc<Semaphore>,
    small: crate::links::Gate,
}

impl Default for Asked {
    fn default() -> Self {
        Asked { work: Arc::new(Semaphore::new(12)), drawing: Arc::new(Semaphore::new(2)), reading: Arc::new(Semaphore::new(3)), doing: Arc::default(), jobs: Arc::new(Semaphore::new(2)), small: Default::default() }
    }
}

impl Asked {
    /// Waits until there's room to do something.
    pub async fn turn(&self) -> Result<tokio::sync::OwnedSemaphorePermit> {
        self.work.clone().acquire_owned().await.map_err(|_| Error::TooMany)
    }
}

struct Doing {
    all: Arc<Mutex<HashSet<(String, String)>>>,
    this: (String, String),
}

impl Drop for Doing {
    fn drop(&mut self) {
        self.all.lock().unwrap_or_else(|e| e.into_inner()).remove(&self.this);
    }
}

pub fn routes() -> Router<App> {
    let mut r = Router::new().route("/v1/openapi.json", get(async || {
        static DOC: LazyLock<Bytes> = LazyLock::new(|| serde_json::to_vec(&openapi()).unwrap_or_default().into());
        ([(header::CONTENT_TYPE, "application/json"), (header::CACHE_CONTROL, "public, max-age=300")], DOC.clone())
    }));
    for (i, o) in ALL.iter().enumerate() {
        let does = move |State(s): State<App>, path: Path<HashMap<String, String>>, RawQuery(q): RawQuery, headers: HeaderMap, body: Body| asked(s, i, path.0, q, headers, body);
        let on = on(MethodFilter::try_from(o.method.clone()).expect("a common method"), does);
        r = r.route(&format!("/v1{}", o.path), on);
    }
    r
}

/// The token in `Authorization: Bearer …`. Nothing else is looked at, so a browser never asks by itself.
pub fn bearer(headers: &HeaderMap) -> Result<&str> {
    headers.get(header::AUTHORIZATION).and_then(|h| h.to_str().ok()).and_then(|h| h.strip_prefix("Bearer ")).map(str::trim).ok_or(Error::SignIn)
}

fn told(r: &mut Response, a: &Allowance) {
    let mut put = |k: &'static str, v: u32| drop(r.headers_mut().insert(HeaderName::from_static(k), v.into()));
    put("ratelimit-limit", a.limit);
    put("ratelimit-remaining", a.left);
    put("ratelimit-reset", a.again);
    if !a.fine {
        put("retry-after", a.again);
    }
}

async fn asked(s: App, i: usize, path: HashMap<String, String>, query: Option<String>, headers: HeaderMap, body: Body) -> Response {
    let o = &ALL[i];
    let who = async {
        let (token, t) = (bearer(&headers)?.to_string(), s.clone());
        apart(move || t.key(&token)).await
    };
    let key = match who.await {
        Ok(k) => k,
        Err(e) => {
            let mut r = e.into_response();
            if r.status() == StatusCode::UNAUTHORIZED {
                r.headers_mut().insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
            }
            return r;
        }
    };
    // what a key can't do anyway only counts as having looked
    let a = s.count(&key, if !o.is_for(key.level) { Meter::Read } else { o.meter });
    let mut r = if a.fine {
        // not before it's known who sends it
        let body = match axum::body::to_bytes(body, o.most).await {
            Ok(b) => b,
            Err(_) => {
                let mut r = Error::Bad(format!("What was sent didn't arrive, or it's more than {} MB.", o.most >> 20)).into_response();
                told(&mut r, &a);
                return r;
            }
        };
        let c = Call::new(s, key, o, path, query.unwrap_or_default(), headers, body);
        done(o, c).await.unwrap_or_else(|e| e.into_response())
    } else {
        Error::TooMany.into_response()
    };
    told(&mut r, &a);
    if r.status() == StatusCode::SERVICE_UNAVAILABLE {
        r.headers_mut().insert(header::RETRY_AFTER, 2.into());
    }
    if r.status() == StatusCode::TOO_MANY_REQUESTS && a.fine {
        // it was too much for something else, such as another organization
        r.headers_mut().insert(header::RETRY_AFTER, a.again.into());
    }
    r
}

async fn done(o: &'static Operation, mut c: Call) -> Result<Response> {
    if !o.is_for(c.key.level) {
        return Err(Error::NotAllowed(match c.key.level {
            Level::Report => "This key only tells of releases and of what runs.".into(),
            Level::Read => "This key can only read.".into(),
            _ => "This needs a key for admins.".into(),
        }));
    }
    c.known()?;
    // an AI takes long, but not here
    let draws = o.meter == Meter::Export && o.id != "connections.suggest";
    let gate = if draws { c.s.asked.drawing.clone() } else if o.meter == Meter::Import { c.s.asked.reading.clone() } else { c.s.asked.work.clone() };
    let again = if o.method == Method::GET { None } else { c.idempotency()? };
    let turn = || async { gate.clone().acquire_owned().await.map_err(|_| Error::TooMany) };
    let Some(again) = again else {
        let _turn = turn().await?;
        return apart(move || c.carried_out(&o.does)?.response()).await;
    };
    // whoever asks again because it took too long gets the answer once it's there
    let mut waited = 0;
    let doing = loop {
        let this = (c.key.id.clone(), again.clone());
        if c.s.asked.doing.lock().unwrap_or_else(|e| e.into_inner()).insert(this.clone()) {
            break Doing { all: c.s.asked.doing.clone(), this };
        }
        if waited > 300 {
            return Err(Error::Busy);
        }
        waited += 1;
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    };
    let _turn = turn().await?;
    apart(move || {
        let _doing = doing;
        let own = if o.hides { c.secret()? } else { "" };
        let print = crate::print_of(&format!("{} {}\n{}\n{}{own}", o.id, c.whole_path(), c.raw_query, crate::store::digest(&c.body)));
        let q = "SELECT print, status, headers, body FROM answers WHERE key = ? AND request = ? AND time > ?";
        let known = c.s.store.db().query_row(q, params![c.key.id, again, c.s.now() - crate::keys::ANSWERED], |r| Ok((r.get::<_, String>(0)?, r.get::<_, u16>(1)?, r.get::<_, String>(2)?, r.get::<_, Vec<u8>>(3)?))).optional()?;
        if let Some((p, status, headers, body)) = known {
            if p != print {
                return Err(Error::Conflict("This Idempotency-Key was used for something else.".into()));
            }
            let mut r = Response::new(Body::from(body));
            *r.status_mut() = StatusCode::from_u16(status).unwrap_or_default();
            for (k, v) in serde_json::from_str::<Vec<(String, String)>>(&headers)? {
                if let (Ok(k), Ok(v)) = (HeaderName::try_from(k), HeaderValue::try_from(v)) {
                    r.headers_mut().insert(k, v);
                }
            }
            r.headers_mut().insert("idempotent-replay", HeaderValue::from_static("true"));
            return Ok(r);
        }
        c.begin(&again, &print)?;
        // only what was done is kept. What went wrong changed nothing, and can be asked for again
        let (a, kept) = match c.carried_out(&o.does)? {
            Answer::Once { now, again } => (*now, Some(again.parts()?)),
            a => (a, None),
        };
        let told = a.parts()?;
        let (status, headers, body) = kept.as_ref().unwrap_or(&told);
        let q = "INSERT INTO answers (key, request, print, status, headers, body, time) VALUES (?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT (key, request) DO UPDATE SET print = excluded.print, status = excluded.status, headers = excluded.headers, body = excluded.body, time = excluded.time";
        c.s.store.db().execute(q, params![c.key.id, again, print, status, serde_json::to_string(headers)?, body, c.s.now()])?;
        Answer::of(told.0, told.1, told.2)
    }).await
}

/// For answers that are only a word.
pub fn fine() -> Json<serde_json::Value> {
    Json(json!({ "fine": true }))
}
