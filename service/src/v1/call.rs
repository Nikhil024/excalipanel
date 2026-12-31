//! One request of a program, and what an operation can do with it.

use super::{EXPECTED, IDEMPOTENCY, Operation, REVISION};
use crate::Service;
use crate::error::{Error, Result, checked};
use crate::keys::{ANSWERED, Key};
use crate::orgs::{Caller, caller};
use crate::policy::Right;
use crate::sql::params;
use axum::body::{Body, Bytes};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::Response;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use excalidraw_rs::architecture::shared::{Deed, Delta, Request};
use excalidraw_rs::architecture::{Command, Id, Model, Project};
use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Arc;

const MOST: usize = 200;

/// A part of a list. With `next` as `cursor` there's more of it.
#[derive(Clone, Debug, Serialize, JsonSchema)]
#[schemars(rename = "{T}Page")]
pub struct Page<T> {
    pub items: Vec<T>,
    /// Missing at the end.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

/// Which part of a list.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
pub struct Paging {
    /// How many at most, up to 200. Without it 50.
    pub limit: Option<usize>,
    /// The `next` of the page before.
    pub cursor: Option<String>,
}

/// Which state of a landscape. Without either it's as it is now.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, JsonSchema)]
pub struct At {
    /// A proposal.
    pub draft: Option<String>,
    /// A version, which can only be looked at.
    pub version: Option<String>,
}

pub struct Call {
    pub s: Arc<Service>,
    pub key: Key,
    pub body: Bytes,
    pub raw_query: String,
    op: &'static Operation,
    path: HashMap<String, String>,
    headers: HeaderMap,
    made: Cell<u32>,
    /// What new ids are made from if it's asked for again, see `begin`.
    seed: String,
    /// Whether somebody was faster, so that all of it has to be looked at again.
    raced: Cell<bool>,
}

/// What's sent back.
pub enum Answer {
    Nothing,
    Json { status: u16, value: Value, revision: Option<u64> },
    File { mime: &'static str, name: String, bytes: Vec<u8>, revision: Option<u64> },
    /// Has something in it that's told this once and never kept, such as an address that lets people in. Whoever asks again gets the other one.
    Once { now: Box<Answer>, again: Box<Answer> },
}

type Parts = (u16, Vec<(String, String)>, Vec<u8>);

impl Answer {
    pub fn json(v: impl Serialize) -> Result<Answer> {
        Ok(Answer::Json { status: 200, value: serde_json::to_value(v)?, revision: None })
    }
    /// Something new.
    pub fn made(v: impl Serialize) -> Result<Answer> {
        Ok(Answer::Json { status: 201, value: serde_json::to_value(v)?, revision: None })
    }
    /// Something that's being done, and can be asked about.
    pub fn begun(v: impl Serialize) -> Result<Answer> {
        Ok(Answer::Json { status: 202, value: serde_json::to_value(v)?, revision: None })
    }
    pub fn once(now: Answer, again: Answer) -> Answer {
        Answer::Once { now: now.into(), again: again.into() }
    }
    pub fn file(mime: &'static str, name: &str, bytes: Vec<u8>) -> Answer {
        Answer::File { mime, name: name.into(), bytes, revision: None }
    }
    /// Says which revision of the landscape it's of.
    pub fn of_revision(mut self, r: u64) -> Answer {
        if let Answer::Json { revision, .. } | Answer::File { revision, .. } = &mut self {
            *revision = Some(r);
        }
        self
    }

    pub(super) fn parts(self) -> Result<Parts> {
        let (mut headers, mut revision): (Vec<(String, String)>, _) = (vec![], None);
        let (status, body) = match self {
            Answer::Once { now, .. } => return now.parts(),
            Answer::Nothing => (204, vec![]),
            Answer::Json { status, value, revision: r } => {
                headers.push((header::CONTENT_TYPE.to_string(), "application/json".into()));
                revision = r;
                (status, serde_json::to_vec(&value)?)
            }
            Answer::File { mime, name, bytes, revision: r } => {
                // names have no quotes, line breaks or letters that a header can't have
                let name: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || " .-_".contains(c) { c } else { '-' }).collect();
                headers.push((header::CONTENT_TYPE.to_string(), mime.into()));
                headers.push((header::CONTENT_DISPOSITION.to_string(), format!("attachment; filename=\"{name}\"")));
                revision = r;
                (200, bytes)
            }
        };
        headers.extend(revision.map(|r| (REVISION.to_string(), r.to_string())));
        Ok((status, headers, body))
    }

    pub(super) fn of(status: u16, headers: Vec<(String, String)>, body: Vec<u8>) -> Result<Response> {
        let mut r = Response::new(Body::from(body));
        *r.status_mut() = StatusCode::from_u16(status).unwrap_or_default();
        for (k, v) in headers {
            let v = HeaderValue::try_from(v).map_err(|e| Error::Broken(format!("a header: {e}")))?;
            r.headers_mut().insert(axum::http::HeaderName::try_from(k).map_err(|e| Error::Broken(format!("a header: {e}")))?, v);
        }
        Ok(r)
    }

    pub(super) fn response(self) -> Result<Response> {
        let (status, headers, body) = self.parts()?;
        Answer::of(status, headers, body)
    }
}

impl Call {
    pub(super) fn new(s: Arc<Service>, key: Key, op: &'static Operation, path: HashMap<String, String>, raw_query: String, headers: HeaderMap, body: Bytes) -> Call {
        Call { s, key, body, raw_query, op, path, headers, made: Cell::new(0), seed: String::new(), raced: Cell::new(false) }
    }

    pub(super) fn whole_path(&self) -> String {
        self.path.iter().fold(self.op.path.to_string(), |p, (k, v)| p.replace(&format!("{{{k}}}"), v))
    }

    /// What only whoever has the key knows. It's never kept.
    pub(super) fn secret(&self) -> Result<&str> {
        super::bearer(&self.headers)
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|v| v.to_str().ok()).map(str::trim).filter(|v| !v.is_empty())
    }

    pub(super) fn idempotency(&self) -> Result<Option<String>> {
        match self.header(IDEMPOTENCY) {
            None => Ok(None),
            Some(k) if k.len() <= 200 => Ok(Some(k.into())),
            Some(_) => Err(Error::Bad("The Idempotency-Key is too long.".into())),
        }
    }

    /// The revision that whoever asks had seen, if they say so.
    pub fn expected(&self) -> Result<Option<u64>> {
        self.header(EXPECTED).map(|v| v.trim_matches('"').parse().map_err(|_| Error::Bad("Expected-Revision has to be a number.".into()))).transpose()
    }

    /// An id in the address.
    pub fn id(&self, name: &str) -> Result<Id> {
        checked(self.path.get(name).ok_or(Error::NotFound)?)
    }

    /// What's in the address as it is, for what isn't an id.
    pub fn word(&self, name: &str) -> Result<&str> {
        self.path.get(name).map(String::as_str).ok_or(Error::NotFound)
    }

    /// Whether all that's after `?` is known, and what's expected can be. What isn't would look as if it had been heeded.
    pub(super) fn known(&self) -> Result<()> {
        let has_none = self.op.beside || !self.op.path.starts_with("/landscapes/{landscape}");
        if has_none && self.header(EXPECTED).is_some() {
            return Err(Error::Bad("This has no revision, so none can be expected.".into()));
        }
        let known = self.op.known_queries();
        for (k, _) in serde_urlencoded::from_str::<Vec<(String, String)>>(&self.raw_query).map_err(|e| Error::Bad(format!("The query can't be read: {e}.")))? {
            if known.is_empty() {
                return Err(Error::Bad("This has nothing after a ?.".into()));
            }
            if !known.contains(&k) {
                return Err(Error::Bad(format!("There's no {k} here. There's: {}.", known.join(", "))));
            }
        }
        Ok(())
    }

    /// What's after `?`.
    pub fn query<T: DeserializeOwned>(&self) -> Result<T> {
        serde_urlencoded::from_str(&self.raw_query).map_err(|e| Error::Bad(format!("The query can't be read: {e}.")))
    }

    pub fn body<T: DeserializeOwned>(&self) -> Result<T> {
        serde_json::from_slice(&self.body).map_err(|e| Error::Bad(format!("What was sent can't be read: {e}.")))
    }

    /// Some fields of something, to change only these. `T` has all that can be changed, and nothing else gets through. Null
    /// brings back what's there by default.
    pub fn fields<T: DeserializeOwned>(&self) -> Result<Map<String, Value>> {
        self.body::<T>()?;
        self.body()
    }

    /// Has an `Idempotency-Key` give the same ids again for a day, for the same request. `print` is what tells that from others.
    pub(super) fn begin(&mut self, word: &str, print: &str) -> Result<()> {
        let (now, db) = (self.s.now(), self.s.store.db());
        let q = "INSERT INTO words (key, request, seed, time) VALUES (?1, ?2, ?3, ?4) ON CONFLICT (key, request) DO UPDATE SET seed = excluded.seed, time = excluded.time WHERE words.time <= ?5";
        db.execute(q, params![self.key.id, word, crate::new_id(), now, now - ANSWERED])?;
        let seed: String = db.query_row("SELECT seed FROM words WHERE key = ? AND request = ?", params![self.key.id, word], |r| r.get(0))?;
        self.seed = format!("{seed} {print}");
        Ok(())
    }

    /// Does it, and once more if somebody else changed something in the meantime and nobody said by which revision they go.
    pub(super) fn carried_out(&self, does: impl Fn(&Call) -> Result<Answer>) -> Result<Answer> {
        for _ in 0..60 {
            self.made.set(0);
            self.raced.set(false);
            match does(self) {
                Err(_) if self.raced.get() => {}
                done => return done,
            }
        }
        Err(Error::Conflict("Others change this all the time. Try again.".into()))
    }

    /// A new id. If the same is asked for again, with an `Idempotency-Key`, it's the same one.
    pub fn new_id(&self) -> Id {
        self.made.set(self.made.get() + 1);
        if self.seed.is_empty() { crate::new_id() } else { crate::print_of(&format!("{} {}", self.made.get(), self.seed))[..24].into() }
    }

    /// What the key may do with a landscape. Fails if it isn't enough.
    pub fn may(&self, landscape: &str, right: Right) -> Result<Caller> {
        let c = caller(&self.s.store.db(), landscape, &self.key.id)?;
        c.check(right)?;
        Ok(c)
    }

    /// Looks at a landscape, with the revision it has.
    pub fn look<T>(&self, landscape: &str, f: impl FnOnce(&Project) -> Result<T>) -> Result<(T, u64)> {
        self.may(landscape, Right::Browse)?;
        let (out, seq) = self.s.hub.look(landscape, |l| (f(l.project()), l.seq))?;
        Ok((out?, seq))
    }

    /// Looks at the model that `?draft=` or `?version=` say, or at how it is now.
    pub fn model<T>(&self, landscape: &str, f: impl FnOnce(&Model) -> Result<T>) -> Result<(T, u64)> {
        let at = self.at()?;
        self.look(landscape, |p| f(state(p, &at)?))
    }

    pub fn at(&self) -> Result<At> {
        let at: At = serde_urlencoded::from_str(&self.raw_query).map_err(|e| Error::Bad(format!("The query can't be read: {e}.")))?;
        if at.draft.is_some() && at.version.is_some() {
            return Err(Error::Bad("It's either a draft or a version.".into()));
        }
        Ok(at)
    }

    /// Changes how a landscape is now, or the proposal in `?draft=`. `f` says how, from the model as it is. Others may change something
    /// else at the same time. If they changed the same since `Expected-Revision`, it's refused.
    pub fn change(&self, landscape: &str, label: &str, f: impl FnOnce(&Model) -> Result<Vec<Command>>) -> Result<Arc<Delta>> {
        let at = self.at()?;
        if at.version.is_some() {
            return Err(Error::NotAllowed("A version is what it was, and can't be changed.".into()));
        }
        self.may(landscape, Right::Change)?;
        let (commands, seq) = self.look(landscape, |p| f(state(p, &at)?))?;
        self.ask(landscape, seq, Deed::Change { draft: at.draft, label: label.into(), commands })
    }

    /// Has something done with a landscape. `seen` is the revision it was worked out from.
    pub fn ask(&self, landscape: &str, seen: u64, deed: Deed) -> Result<Arc<Delta>> {
        self.send(landscape, self.new_id(), seen, deed)
    }

    /// The same with an id for the request. If others changed something since `Expected-Revision`, a change is put together with that. Anything
    /// else is only done if it's still as it was when it was looked at.
    pub(super) fn send(&self, landscape: &str, id: Id, seen: u64, deed: Deed) -> Result<Arc<Delta>> {
        let expected = self.expected()?;
        if let Some(e) = expected.filter(|e| *e > seen) {
            return Err(Error::Bad(format!("There's no revision {e} yet.")));
        }
        let hub = &self.s.hub;
        if let (Some(base), Deed::Change { .. }) = (expected, &deed) {
            return hub.ask_whole(landscape, &self.key.id, &Request { id, base, deed });
        }
        let done = hub.ask_as_it_is(landscape, &self.key.id, &Request { id, base: seen, deed });
        self.raced.set(done == Err(Error::Behind));
        done
    }

    /// How many are asked for, and what the ones before end with. For lists that are too long to be looked through as a whole.
    pub fn paging(&self) -> Result<(usize, Option<String>)> {
        let p: Paging = serde_urlencoded::from_str(&self.raw_query).map_err(|e| Error::Bad(format!("The query can't be read: {e}.")))?;
        let limit = p.limit.unwrap_or(50);
        if !(1..=MOST).contains(&limit) {
            return Err(Error::Bad(format!("The limit is from 1 to {MOST}.")));
        }
        let wrong = || Error::Bad("The cursor isn't one of a page before.".into());
        let after = p.cursor.map(|c| URL_SAFE_NO_PAD.decode(c).ok().and_then(|b| String::from_utf8(b).ok()).ok_or_else(wrong)).transpose()?;
        Ok((limit, after))
    }

    /// The part of a list that was asked for. Each has what it's sorted by, which has to be different for each.
    pub fn page<T: Serialize>(&self, all: impl IntoIterator<Item = (String, T)>) -> Result<Answer> {
        self.paged(all.into_iter().collect(), false)
    }

    /// The same from the last to the first.
    pub fn page_back<T: Serialize>(&self, all: impl IntoIterator<Item = (String, T)>) -> Result<Answer> {
        self.paged(all.into_iter().collect(), true)
    }

    fn paged<T: Serialize>(&self, mut all: Vec<(String, T)>, back: bool) -> Result<Answer> {
        let (limit, after) = self.paging()?;
        if let Some(after) = after {
            all.retain(|(k, _)| if back { *k < after } else { *k > after });
        }
        all.sort_by(|a, b| if back { b.0.cmp(&a.0) } else { a.0.cmp(&b.0) });
        let next = (all.len() > limit).then(|| URL_SAFE_NO_PAD.encode(&all[limit - 1].0));
        all.truncate(limit);
        Answer::json(Page { items: all.into_iter().map(|x| x.1).collect(), next })
    }
}

/// What a list by name is sorted by.
pub fn by_name(name: &str, id: &str) -> String {
    format!("{}\n{id}", name.to_lowercase())
}

/// What a list by time is sorted by.
pub fn by_time(time: i64, id: &str) -> String {
    format!("{time:020}\n{id}")
}

fn state<'a>(p: &'a Project, at: &At) -> Result<&'a Model> {
    match at {
        At { draft: Some(d), .. } => p.drafts.iter().find(|x| x.id == *d).map(|d| &d.model).ok_or(Error::NotFound),
        At { version: Some(v), .. } => p.versions.iter().find(|x| x.id == *v).map(|v| &*v.model).ok_or(Error::NotFound),
        _ => Ok(&p.model),
    }
}
