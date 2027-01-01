//! Webhooks: other programs are told of what was changed (I14 to I16). Events are worked out from the changes that the server keeps
//! anyway, so there's none of a change that wasn't kept, and none is lost if the server ends in between. Where they're sent, and how it's
//! made sure that this isn't a way into the network of the server, is in `outside`. `docs/architecture/api-events.md` says what's promised.

use crate::api::{App, apart, me};
use crate::error::{Error, Result, checked};
use crate::mail::{self, Mail};
use crate::chat::{Form, Piece, Said};
use crate::orgs::{admin, named, read, settings_of, word};
use crate::outside::{Refused, Reply};
use crate::sql::{Connection, OptionalExtension, params};
use crate::{Service, new_id, print_of, secret};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, Method, StatusCode};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use excalidraw_rs::architecture::shared::{Delta, VersionNews};
use excalidraw_rs::architecture::{Change, Id};
use hmac::{Hmac, KeyInit, Mac};
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value, json};
use sha2::Sha256;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;
use tokio::task::JoinSet;

pub const TABLES: &str = "
CREATE TABLE hooks (
  id TEXT PRIMARY KEY, organization TEXT NOT NULL REFERENCES organizations ON DELETE CASCADE, name TEXT NOT NULL, url TEXT NOT NULL, events TEXT NOT NULL,
  everywhere INTEGER NOT NULL, active INTEGER NOT NULL, off_why TEXT, salt TEXT NOT NULL, print TEXT NOT NULL, old_salt TEXT, old_ends INTEGER,
  made_by TEXT NOT NULL, created INTEGER NOT NULL, edited INTEGER NOT NULL DEFAULT 0, worked INTEGER, failing INTEGER, why TEXT,
  asked TEXT
) STRICT;
CREATE INDEX hooks_of ON hooks (organization);
CREATE TABLE hook_landscapes (
  hook TEXT NOT NULL REFERENCES hooks ON DELETE CASCADE, landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE, seq INTEGER NOT NULL,
  chosen INTEGER NOT NULL, PRIMARY KEY (hook, landscape)
) STRICT;
CREATE INDEX hook_landscapes_of ON hook_landscapes (landscape);
CREATE TABLE deliveries (
  n INTEGER PRIMARY KEY AUTOINCREMENT, hook TEXT NOT NULL REFERENCES hooks ON DELETE CASCADE, landscape TEXT NOT NULL REFERENCES landscapes ON DELETE CASCADE,
  event TEXT NOT NULL, type TEXT NOT NULL, record TEXT NOT NULL, name TEXT NOT NULL, revision INTEGER NOT NULL, time INTEGER NOT NULL, body TEXT NOT NULL,
  state TEXT NOT NULL DEFAULT 'waiting', due INTEGER NOT NULL, tries INTEGER NOT NULL DEFAULT 0, by_hand INTEGER NOT NULL DEFAULT 0, taken INTEGER,
  first INTEGER, last INTEGER, status INTEGER, why TEXT, UNIQUE (hook, event)
) STRICT;
CREATE INDEX deliveries_waiting ON deliveries (by_hand, hook, landscape, n) WHERE state = 'waiting';
CREATE INDEX deliveries_by_hook ON deliveries (hook, n);
CREATE INDEX deliveries_of ON deliveries (landscape);
";

/// `form` is who it's for. For Slack, Teams and Discord the address is a secret: it's encrypted in `sealed`, and `url` only has the server. Nothing is sent before `quiet`.
pub const MORE: &str = "
ALTER TABLE hooks ADD COLUMN form TEXT NOT NULL DEFAULT 'signed';
ALTER TABLE hooks ADD COLUMN sealed TEXT;
ALTER TABLE hooks ADD COLUMN texts INTEGER NOT NULL DEFAULT 0;
ALTER TABLE hooks ADD COLUMN quiet INTEGER;
ALTER TABLE hooks ADD COLUMN tried INTEGER;
";

const SECOND: i64 = 1000;
const MINUTE: i64 = 60 * SECOND;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;
/// How long it waits after each time that it didn't work. After the last one it's given up.
pub const AGAIN: [i64; 7] = [10 * SECOND, MINUTE, 5 * MINUTE, 30 * MINUTE, 2 * HOUR, 5 * HOUR, 10 * HOUR];
/// Whoever took one and says nothing for this long isn't there any more.
const SENDING: i64 = MINUTE;
/// How long it's kept what was sent.
const KEPT: i64 = 30 * DAY;
/// And how many of one webhook at most.
pub const HISTORY: i64 = 5000;
/// How many of one webhook wait at most. What's after that stays where it is until there's room.
const WAITING: i64 = 1000;
/// How many of an organization there can be.
const MOST: i64 = 50;
/// How many are sent at once: for everybody, for an organization, and from there to one server.
const AT_ONCE: (usize, usize, usize) = (64, 8, 4);
/// Longer than this, an event only says what it's about.
const LONGEST: usize = 64 * 1024;

/// How long it's quiet after each message for people. Slack and Teams want no more than one in a second.
const PAUSE: i64 = SECOND;
/// The longest that somebody else can have it wait, whatever they ask for.
const LONGEST_WAIT: i64 = HOUR;
/// The type of a message for people about several things at once.
const SEVERAL: &str = "several";

/// What there are events of, each as created, changed and deleted. Teams belong to the organization. From `proposal` on they're beside the landscape,
/// and are told by `tell`, but for decisions, of which there's nothing before they're decided.
pub const FAMILIES: [&str; 17] = [
    "object", "connection", "domain", "diagram", "diagram-group", "flow", "tag", "tag-group", "technology", "version", "proposal", "review", "release", "decision", "comment", "task", "violation",
];
/// The order in which what was changed at once is told, so that something is there before what needs it. What's deleted goes the other way.
const FIRST: [&str; 11] = ["technology", "tag-group", "tag", "domain", "object", "connection", "diagram-group", "diagram", "flow", "decision", "version"];
pub const HOW: [&str; 3] = ["created", "changed", "deleted"];

/// What can happen to one of a family. What was said about a proposal stays as it was said, and a rule is broken or it isn't.
pub fn happens(family: &str) -> &'static [&'static str] {
    match family {
        "review" => &HOW[..1],
        "violation" => &["created", "deleted"],
        _ => &HOW,
    }
}

// ------------------------------------------------------------------------ what's told

/// What another program is sent. `R` is the record as it is in the model.
#[derive(Clone, Debug, Serialize, JsonSchema)]
#[schemars(rename = "{R}Event")]
pub struct Event<R> {
    /// Such as `object.changed`.
    #[serde(rename = "type")]
    kind: String,
    /// When it was changed, such as `2027-01-01T12:00:00.000Z`. When it's sent is in the header `webhook-timestamp`.
    timestamp: String,
    data: Told<R>,
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(rename = "{R}Told")]
pub struct Told<R> {
    organization: Id,
    landscape: Id,
    /// The revision that the landscape got with it, as in the header `Revision`. All that was changed at once has the same.
    revision: u64,
    /// The id of who did it, a person or a key. Null if the server did it by itself.
    by: Option<Id>,
    /// Of the record that it's about.
    id: Id,
    /// As it is after it. If it was deleted, as it was before.
    #[serde(skip_serializing_if = "Option::is_none")]
    record: Option<R>,
    /// If it was changed, how the fields that are different now were. Null for what wasn't there.
    /// Of a version it isn't known.
    #[serde(skip_serializing_if = "Option::is_none")]
    before: Option<Map<String, Value>>,
    /// The record is too large to be sent. Ask for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    too_large: Option<bool>,
}

struct News {
    event: String,
    kind: String,
    record: Id,
    name: String,
    body: String,
    /// The same as it's told to people.
    now: Option<Map<String, Value>>,
    before: Option<Map<String, Value>>,
}

impl News {
    fn piece(&self) -> Piece<'_> {
        let (family, how) = self.kind.split_once('.').unwrap_or_default();
        Piece { family, how, name: &self.name, record: self.now.as_ref(), before: self.before.as_ref() }
    }
}

/// Something beside a landscape that's told.
pub(crate) struct Tale<'a> {
    pub kind: (&'a str, &'a str),
    pub id: &'a str,
    pub name: &'a str,
    pub record: Map<String, Value>,
    pub before: Option<Map<String, Value>>,
    /// What people wrote, which is only in it for webhooks that are to have that.
    pub texts: Option<Map<String, Value>>,
}

/// A record without what it's in, or nothing if there's none.
fn plain(r: &Option<excalidraw_rs::architecture::Record>) -> Result<Option<Map<String, Value>>> {
    let Some(r) = r else { return Ok(None) };
    Ok(match crate::v1::records::plain(r)? {
        Value::Object(m) => Some(m),
        _ => None,
    })
}

/// All that a change of a landscape has to tell.
fn news(organization: &str, landscape: &str, by: Option<&str>, d: &Delta) -> Result<Vec<News>> {
    let time = chrono::DateTime::from_timestamp_millis(d.time).unwrap_or_default().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
    let mut out = vec![];
    let mut tell = |family: &str, id: &str, before: Option<Map<String, Value>>, after: Option<Map<String, Value>>| -> Result<()> {
        let how = match (&before, &after) {
            (None, _) => "created",
            (_, Some(_)) => "changed",
            (_, None) => "deleted",
        };
        let different = before.as_ref().zip(after.as_ref()).map(|(b, a)| {
            let keys: std::collections::BTreeSet<&String> = b.keys().chain(a.keys()).collect();
            keys.into_iter().filter(|k| b.get(*k) != a.get(*k)).map(|k| (k.clone(), b.get(k).cloned().unwrap_or_default())).collect::<Map<_, _>>()
        }).filter(|d| !d.is_empty());
        let record = after.or(before);
        let (shown, was) = (record.clone(), different.clone());
        let name = record.as_ref().and_then(|r| r.get("name").or_else(|| r.get("title"))).and_then(Value::as_str).unwrap_or_default().chars().take(200).collect();
        let kind = format!("{family}.{how}");
        let mut e = Event {
            kind: kind.clone(),
            timestamp: time.clone(),
            data: Told { organization: organization.into(), landscape: landscape.into(), revision: d.seq, by: by.map(Into::into), id: id.into(), record, before: different, too_large: None },
        };
        let mut body = serde_json::to_string(&e)?;
        if body.len() > LONGEST {
            (e.data.record, e.data.before, e.data.too_large) = (None, None, Some(true));
            body = serde_json::to_string(&e)?;
        }
        // a backup that's gone back to counts on from there, so the number alone could stand for something else one day
        let event = format!("evt_{}", &print_of(&format!("{landscape} {} {} {} {family} {id}", d.seq, d.request, d.time))[..32]);
        out.push(News { event, kind, record: id.into(), name, body, now: shown, before: was });
        Ok(())
    };
    for Change { kind, id, before, after } in &d.changes {
        let family = word(kind);
        if family == "decision" {
            // somebody still thinks about it, so there's nothing to tell yet
            let decided = |r: Option<Map<String, Value>>| r.filter(|r| r.get("status").is_some_and(|s| s != "draft"));
            let (before, after) = (decided(plain(before)?), decided(plain(after)?));
            if before.is_some() || after.is_some() {
                tell(&family, id, before, after)?;
            }
        } else if FAMILIES.contains(&family.as_str()) {
            tell(&family, id, plain(before)?, plain(after)?)?;
        }
    }
    let version = |v: Value| v.as_object().cloned();
    for v in &d.versions {
        match v {
            VersionNews::New(v, _) => tell("version", &v.id, None, version(json!({ "id": v.id, "name": v.name, "notes": v.notes, "author": v.author })))?,
            // what it was called before isn't kept with the change
            VersionNews::Described { id, name, notes } => tell("version", id, version(json!({ "id": id, "name": name, "notes": notes })), version(json!({ "id": id, "name": name, "notes": notes })))?,
            VersionNews::Gone(id) => tell("version", id, version(json!({ "id": id })), None)?,
        }
    }
    out.sort_by_key(|n: &News| {
        let (family, how) = n.kind.split_once('.').unwrap_or_default();
        let at = FIRST.iter().position(|f| *f == family).unwrap_or_default();
        if how == "deleted" { (true, FIRST.len() - at) } else { (false, at) }
    });
    Ok(out)
}

/// Tells of something beside a landscape, as a part of what's done to it: a proposal, what was said about one, or a release. It has the revision that the
/// landscape is at just then. Whoever isn't told of it now isn't later either.
#[allow(clippy::too_many_arguments)]
pub(crate) fn tell(t: &Connection, landscape: &str, by: Option<&str>, kind: (&str, &str), id: &str, name: &str, record: Map<String, Value>, before: Option<Map<String, Value>>, now: i64) -> Result<()> {
    tell_all(t, landscape, by, &[Tale { kind, id, name, record, before, texts: None }], now)
}

/// The same for several at once, which are one message for people.
pub(crate) fn tell_all(t: &Connection, landscape: &str, by: Option<&str>, tales: &[Tale], now: i64) -> Result<()> {
    if tales.is_empty() {
        return Ok(());
    }
    let q = "SELECT h.id, h.events, h.form, h.texts, l.organization, l.seq, l.name FROM landscapes l JOIN hooks h ON h.organization = l.organization WHERE l.id = ?1 AND h.active <> 0
        AND (h.everywhere <> 0 OR EXISTS (SELECT 1 FROM hook_landscapes x WHERE x.hook = h.id AND x.landscape = l.id AND x.chosen <> 0)) ORDER BY h.id";
    type Row = (Id, String, Form, bool, Id, i64, String);
    let all: Vec<Row> = t.prepare_cached(q)?.query_map([landscape], |r| Ok((r.get(0)?, r.get(1)?, read(r.get(2)?)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?)))?.collect::<rusqlite::Result<_>>()?;
    let Some((.., organization, seq, within)) = all.first() else { return Ok(()) };
    if !settings_of(t, organization)?.integrations {
        return Ok(());
    }
    let time = chrono::DateTime::from_timestamp_millis(now).unwrap_or_default().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
    // the same wherever one of them is sent, and another one each time that it's told
    let mark = new_id();
    for (hook, events, form, texts, ..) in &all {
        let events: Vec<String> = serde_json::from_str(events)?;
        let wanted: Vec<&Tale> = tales.iter().filter(|x| wants(&events, &format!("{}.{}", x.kind.0, x.kind.1))).collect();
        let whole = |x: &Tale| {
            let mut r = x.record.clone();
            if *texts {
                r.extend(x.texts.clone().unwrap_or_default());
            }
            r
        };
        if form.is_chat() {
            let mut records: Vec<Map<String, Value>> = wanted.iter().take(crate::chat::LINES).map(|x| whole(x)).collect();
            // what was said in a review or about a proposal is a text like any other
            if !*texts {
                let text = |x: &Tale| match x.kind.0 {
                    "review" => Some("text"),
                    "proposal" => Some("description"),
                    _ => None,
                };
                records.iter_mut().zip(&wanted).for_each(|(r, x)| drop(text(x).map(|k| r.remove(k))));
            }
            let pieces: Vec<Piece> = wanted.iter().enumerate().map(|(i, x)| Piece { family: x.kind.0, how: x.kind.1, name: x.name, record: records.get(i), before: x.before.as_ref() }).collect();
            put_message(t, (hook, *form), (landscape, within, *seq, now), by, &pieces, wanted.first().map_or("", |x| x.id), &format!("{landscape} {mark}"))?;
            continue;
        }
        for x in wanted {
            let kind = format!("{}.{}", x.kind.0, x.kind.1);
            let data = Told { organization: organization.clone(), landscape: landscape.into(), revision: *seq as u64, by: by.map(Into::into), id: x.id.into(), record: Some(whole(x)), before: x.before.clone(), too_large: None };
            let mut e = Event { kind: kind.clone(), timestamp: time.clone(), data };
            let mut body = serde_json::to_string(&e)?;
            if body.len() > LONGEST {
                (e.data.record, e.data.before, e.data.too_large) = (None, None, Some(true));
                body = serde_json::to_string(&e)?;
            }
            let event = format!("evt_{}", &print_of(&format!("{landscape} {kind} {} {mark}", x.id))[..32]);
            let name: String = x.name.chars().take(200).collect();
            let q = "INSERT INTO deliveries (hook, landscape, event, type, record, name, revision, time, body, due) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)";
            t.prepare_cached(q)?.execute(params![hook, landscape, event, kind, x.id, name, seq, now, body, now])?;
        }
    }
    Ok(())
}

/// Puts one message for people into the queue, about all that happened at once. Gives how many that makes.
fn put_message(t: &Connection, (hook, form): (&str, Form), (landscape, within, seq, now): (&str, &str, i64, i64), by: Option<&str>, pieces: &[Piece], record: &str, mark: &str) -> Result<usize> {
    let Some(first) = pieces.first() else { return Ok(0) };
    let who: Option<String> = match by {
        Some(b) => t.prepare_cached("SELECT name FROM names WHERE id = ?")?.query_row([b], |r| r.get(0)).optional()?,
        None => None,
    };
    let address: String = t.prepare_cached("SELECT value FROM about WHERE key = 'address'")?.query_row([], |r| r.get(0)).optional()?.unwrap_or_default();
    let said = crate::chat::message(pieces, who, within, format!("{address}/landscapes/{landscape}"));
    let kind = if pieces.len() == 1 { format!("{}.{}", first.family, first.how) } else { SEVERAL.into() };
    let event = format!("evt_{}", &print_of(&format!("{mark} {}", form.name()))[..32]);
    let name: String = (if pieces.len() == 1 { first.name.to_string() } else { format!("{} changes", pieces.len()) }).chars().take(200).collect();
    let q = "INSERT OR IGNORE INTO deliveries (hook, landscape, event, type, record, name, revision, time, body, due) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)";
    Ok(t.prepare_cached(q)?.execute(params![hook, landscape, event, kind, record, name, seq, now, said.body(form).to_string(), now])?)
}

fn wants(events: &[String], kind: &str) -> bool {
    events.iter().any(|e| e == kind || kind.split('.').next() == Some(e))
}

/// The events as they're kept: each once, in order, and none that's in another one already.
fn known_events(l: &[String]) -> Result<Vec<String>> {
    let is_one = |e: &str| e.split_once('.').map_or(FAMILIES.contains(&e), |(f, h)| FAMILIES.contains(&f) && happens(f).contains(&h));
    if let Some(e) = l.iter().find(|e| !is_one(e)) {
        return Err(Error::Bad(format!("There's no event {}. There's {}, each also as .created, .changed and .deleted, a review only as .created, and a violation without .changed.", e.chars().take(60).collect::<String>(), FAMILIES.join(", "))));
    }
    let mut out = vec![];
    for f in FAMILIES {
        if l.iter().any(|e| e == f) {
            out.push(f.to_string());
        } else {
            out.extend(happens(f).iter().map(|h| format!("{f}.{h}")).filter(|e| l.contains(e)));
        }
    }
    if out.is_empty() { Err(Error::Bad("Choose what it's told of.".into())) } else { Ok(out) }
}

// ------------------------------------------------------------------------ what's kept

/// What a webhook should be.
#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NewHook {
    pub name: String,
    /// Where it's sent, beginning with `https://`. For Slack, Teams and Discord it's a secret, so it's encrypted and never told again.
    pub url: String,
    /// Who it's for: signed events for a program, or messages for people as Slack, Teams or Discord take them.
    #[serde(default)]
    pub form: Form,
    /// Whether it also has what people wrote in comments and tasks, and for people also in reviews and about proposals. Without it there's only where that is.
    #[serde(default)]
    pub texts: bool,
    /// Such as `object` for all that happens to objects, or `object.deleted` for only that.
    pub events: Vec<String>,
    /// The only landscapes that it's told of. Without it all of them, also those that come later.
    #[serde(default)]
    pub landscapes: Option<Vec<Id>>,
}

/// What of a webhook should be different.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct HookFields {
    pub name: Option<String>,
    pub url: Option<String>,
    pub texts: Option<bool>,
    pub events: Option<Vec<String>>,
    /// Null for all of them.
    #[serde(deserialize_with = "there")]
    #[schemars(with = "Option<Vec<Id>>")]
    pub landscapes: Option<Option<Vec<Id>>>,
    /// Whether it's on. What happens while it's off is never told, also not later.
    pub active: Option<bool>,
}

/// Tells null from what isn't there at all.
fn there<'de, D: Deserializer<'de>>(d: D) -> std::result::Result<Option<Option<Vec<Id>>>, D::Error> {
    Option::deserialize(d).map(Some)
}

/// A webhook as it's listed. Its secret was shown once, and is in no list.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct HookInfo {
    pub id: Id,
    pub name: String,
    /// For Slack, Teams and Discord only the server, as the rest is a secret.
    pub url: String,
    pub form: Form,
    /// Whether it also has what people wrote.
    pub texts: bool,
    pub events: Vec<String>,
    /// Null for all of them, also those that come later.
    pub landscapes: Option<Vec<Id>>,
    pub active: bool,
    /// If the server turned it off: `failing` as nothing got through for too long, `gone` as the answer was 410, or `secret-gone` as
    /// the server can't make its secret any more.
    pub off_why: Option<String>,
    /// Since when nothing gets through.
    pub failing: Option<i64>,
    /// Why that is: `answered`, `no-address`, `no-connection` or `too-slow`.
    pub why: Option<String>,
    /// When something got through the last time.
    pub worked: Option<i64>,
    /// How many events weren't sent yet.
    pub waiting: i64,
    pub made_by: String,
    pub created: i64,
    /// Until when it's also signed with the secret before this one.
    pub old_ends: Option<i64>,
}

/// An event that was sent, or is about to be.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Delivery {
    /// The same however often it's sent. It's in the header `webhook-id`.
    pub id: String,
    pub webhook: Id,
    pub landscape: Id,
    #[serde(rename = "type")]
    pub kind: String,
    /// Of the record that it's about.
    pub record: Id,
    pub name: String,
    pub revision: i64,
    pub time: i64,
    /// `waiting`, `delivered`, `failed`, or `stopped` as the webhook was turned off before.
    pub state: String,
    pub tries: i64,
    /// When it was tried last.
    pub tried: Option<i64>,
    /// When it's tried next.
    pub next: Option<i64>,
    /// What was answered the last time. What else was in the answer isn't looked at.
    pub status: Option<i64>,
    /// Why it didn't work the last time: `answered`, `no-address`, `no-connection` or `too-slow`.
    pub why: Option<String>,
}

/// What came of a test.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[schemars(rename = "WebhookTest")]
pub struct Tried {
    pub arrived: bool,
    /// What was answered.
    pub status: Option<u16>,
    /// Why it didn't work: `answered`, `no-address`, `no-connection` or `too-slow`.
    pub why: Option<String>,
}

/// Which deliveries.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
pub struct Which {
    pub webhook: Option<Id>,
    pub landscape: Option<Id>,
    /// `waiting`, `delivered`, `failed` or `stopped`.
    pub state: Option<String>,
    /// Such as `object.changed`.
    #[serde(rename = "type")]
    pub kind: Option<String>,
}

pub(crate) fn mac(key: &[u8], what: &[u8]) -> Vec<u8> {
    let mut m = <Hmac<Sha256> as KeyInit>::new_from_slice(key).expect("a key of any length");
    m.update(what);
    m.finalize().into_bytes().to_vec()
}

/// The header `webhook-signature`, as Standard Webhooks has it: one for each secret.
pub(crate) fn signature(secrets: &[Vec<u8>], id: &str, seconds: i64, body: &str) -> String {
    let what = format!("{id}.{seconds}.{body}");
    secrets.iter().map(|s| format!("v1,{}", STANDARD.encode(mac(s, what.as_bytes())))).collect::<Vec<_>>().join(" ")
}

/// A secret as whoever checks signatures needs it.
pub(crate) fn shown(secret: &[u8]) -> String {
    format!("whsec_{}", STANDARD.encode(secret))
}

fn there_is(t: &Connection, organization: &str, id: &str) -> Result<()> {
    t.query_row("SELECT 1 FROM hooks WHERE id = ? AND organization = ?", params![id, organization], |_| Ok(())).optional()?.ok_or(Error::NotFound)
}

/// What was changed until now isn't told any more: `which` are the landscapes that this is about, of `?1`.
fn from_now_on(t: &Connection, hook: &str, which: &str) -> Result<()> {
    let q = format!("INSERT INTO hook_landscapes (hook, landscape, seq, chosen) SELECT h.id, l.id, l.seq, 0 FROM hooks h JOIN landscapes l ON l.organization = h.organization
        LEFT JOIN hook_landscapes x ON x.hook = h.id AND x.landscape = l.id WHERE h.id = ?1 AND ({which}) ON CONFLICT (hook, landscape) DO UPDATE SET seq = excluded.seq");
    t.execute(&q, [hook])?;
    Ok(())
}

/// Chooses the landscapes that a webhook is told of.
fn choose(t: &Connection, organization: &str, hook: &str, landscapes: Option<&[Id]>) -> Result<()> {
    t.execute("UPDATE hooks SET everywhere = ? WHERE id = ?", params![landscapes.is_none(), hook])?;
    t.execute("UPDATE hook_landscapes SET chosen = 0 WHERE hook = ?", [hook])?;
    if landscapes.is_some_and(|l| l.is_empty()) {
        return Err(Error::Bad("Choose a landscape, or all of them.".into()));
    }
    for l in landscapes.into_iter().flatten() {
        let q = "INSERT INTO hook_landscapes (hook, landscape, seq, chosen) SELECT ?1, id, seq, 1 FROM landscapes WHERE id = ?2 AND organization = ?3 AND deleted IS NULL
            ON CONFLICT (hook, landscape) DO UPDATE SET chosen = 1";
        if t.execute(q, params![hook, l, organization])? != 1 {
            return Err(Error::Bad("One of the landscapes isn't in this organization.".into()));
        }
    }
    Ok(())
}

/// What's still waiting isn't sent any more. It stays in the history, and can be sent by hand.
fn stop(t: &Connection, hook: &str, which: &str) -> Result<()> {
    t.execute(&format!("UPDATE deliveries SET state = 'stopped', taken = NULL WHERE hook = ? AND state = 'waiting' AND ({which})"), [hook])?;
    Ok(())
}

fn list(db: &Connection, organization: &str, one: Option<&str>) -> Result<Vec<HookInfo>> {
    let q = "SELECT h.id, h.name, h.url, h.events, h.everywhere, h.active, h.off_why, h.failing, h.why, h.worked, (SELECT count(*) FROM deliveries d WHERE d.hook = h.id AND d.state = 'waiting'),
        COALESCE(u.name, ''), h.created, h.old_ends, h.form, h.texts FROM hooks h LEFT JOIN users u ON u.id = h.made_by WHERE h.organization = ?1 AND (?2 IS NULL OR h.id = ?2) ORDER BY h.name COLLATE NOCASE, h.id";
    let mut q = db.prepare_cached(q)?;
    let all = q.query_map(params![organization, one], |r| {
        let everywhere: bool = r.get(4)?;
        let i = HookInfo {
            id: r.get(0)?, name: r.get(1)?, url: r.get(2)?, events: vec![], landscapes: (!everywhere).then(Vec::new), active: r.get(5)?, off_why: r.get(6)?, failing: r.get(7)?, why: r.get(8)?,
            worked: r.get(9)?, waiting: r.get(10)?, made_by: r.get(11)?, created: r.get(12)?, old_ends: r.get(13)?, form: read(r.get(14)?)?, texts: r.get(15)?,
        };
        Ok((i, r.get::<_, String>(3)?))
    })?.collect::<rusqlite::Result<Vec<_>>>()?;
    all.into_iter().map(|(mut i, events)| {
        i.events = serde_json::from_str(&events)?;
        if let Some(l) = &mut i.landscapes {
            let mut q = db.prepare_cached("SELECT l.id FROM hook_landscapes x JOIN landscapes l ON l.id = x.landscape WHERE x.hook = ? AND x.chosen <> 0 AND l.deleted IS NULL ORDER BY l.name COLLATE NOCASE, l.id")?;
            *l = q.query_map([&i.id], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        }
        Ok(i)
    }).collect()
}

impl Service {
    /// What secrets are made with. It's in a file next to the database and in none of its backups, so a copy of the database alone doesn't
    /// let anybody sign. Nothing if there's none and it isn't to be made.
    pub fn hook_key(&self, make: bool) -> Result<Option<Vec<u8>>> {
        let at = self.config.data.join("webhooks.key");
        if make {
            use std::io::Write;
            // only one makes it, if several want to
            let _one = self.store.db();
            if !at.exists() {
                let new = self.config.data.join(format!("webhooks-{}.key", new_id()));
                let mut o = std::fs::OpenOptions::new();
                o.write(true).create_new(true);
                #[cfg(unix)]
                std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
                let mut f = o.open(&new)?;
                f.write_all(crate::crypt::closed(secret().as_bytes(), self.store.key().as_ref())?.as_bytes())?;
                f.sync_all()?;
                std::fs::rename(&new, &at)?;
            }
        }
        match std::fs::read(&at).map(|b| crate::crypt::opened(&b, self.store.key().as_slice()).map(|k| k.to_vec()).unwrap_or_default()) {
            Ok(k) if k.len() >= 32 => Ok(Some(k)),
            Ok(_) => Err(Error::Broken(format!("{} is damaged", at.display()))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Something to make a secret of, and the secret.
    pub(crate) fn new_hook_secret(&self) -> Result<(String, Vec<u8>)> {
        let key = self.hook_key(true)?.ok_or_else(|| Error::Broken("there's no key for webhooks".into()))?;
        let salt = secret();
        let s = mac(&key, salt.as_bytes());
        Ok((salt, s))
    }

    /// Whether whoever asks looks after an organization, which lets other programs in.
    fn may_hook(&self, organization: &str, user: &str) -> Result<()> {
        let db = self.store.db();
        admin(&db, organization, user)?;
        if settings_of(&db, organization)?.integrations { Ok(()) } else { Err(Error::Conflict("Let other programs in first, in the settings of the organization.".into())) }
    }

    pub fn hooks(&self, organization: &str, user: &str) -> Result<Vec<HookInfo>> {
        let db = self.store.db();
        admin(&db, organization, user)?;
        list(&db, organization, None)
    }

    pub fn hook(&self, organization: &str, user: &str, id: &str) -> Result<HookInfo> {
        let db = self.store.db();
        admin(&db, organization, user)?;
        list(&db, organization, Some(id))?.pop().ok_or(Error::NotFound)
    }

    /// An address as it's kept, and the whole of it encrypted if it's a secret.
    fn hook_address(&self, id: &str, form: Form, url: &str) -> Result<(String, Option<String>)> {
        if !form.is_chat() {
            return Ok((self.config.outside.may_be(url)?.to_string(), None));
        }
        // before anything is looked up, as it's known where it has to be
        let u = reqwest::Url::parse(url.trim()).map_err(|_| Error::Bad(format!("The address can't be read. Copy it from {}.", form.name())))?;
        form.takes(&u, &self.config.chats.inside)?;
        let u = self.config.chats.may_be(url)?;
        Ok((u.origin().ascii_serialization(), Some(self.sealed(&format!("hook {id}"), u.as_str())?)))
    }

    /// Adds a webhook, and gives the secret that signatures are checked with. It's never told again.
    pub fn add_hook(&self, organization: &str, user: &str, id: Id, n: &NewHook) -> Result<(HookInfo, String)> {
        let (name, events) = (named(&n.name)?, known_events(&n.events)?);
        // before anything is looked up for them
        self.may_hook(organization, user)?;
        let (url, sealed) = self.hook_address(&id, n.form, &n.url)?;
        let (salt, secret) = self.new_hook_secret()?;
        self.store.all(|t| {
            admin(t, organization, user)?;
            if t.query_row("SELECT count(*) FROM hooks WHERE organization = ?", [organization], |r| r.get::<_, i64>(0))? >= MOST {
                return Err(Error::Conflict(format!("There can be {MOST} at most. Delete those that aren't needed.")));
            }
            t.execute(
                "INSERT INTO hooks (id, organization, name, url, events, everywhere, active, salt, print, made_by, created, form, sealed, texts) VALUES (?, ?, ?, ?, ?, 0, 1, ?, ?, ?, ?, ?, ?, ?)",
                params![id, organization, name, url, serde_json::to_string(&events)?, salt, print_of(&shown(&secret)), user, self.now(), word(n.form), sealed, n.texts],
            )?;
            from_now_on(t, &id, "1 = 1")?;
            choose(t, organization, &id, n.landscapes.as_deref())
        })?;
        Ok((self.hook(organization, user, &id)?, shown(&secret)))
    }

    /// Changes some of a webhook, or turns it on or off.
    pub fn change_hook(&self, organization: &str, user: &str, id: &str, f: &HookFields) -> Result<HookInfo> {
        let (name, events) = (f.name.as_deref().map(named).transpose()?, f.events.as_deref().map(known_events).transpose()?);
        let before = self.hook(organization, user, id)?;
        if f.active == Some(true) && !before.active {
            self.may_hook(organization, user)?;
        }
        let url = f.url.as_ref().map(|u| self.hook_address(id, before.form, u)).transpose()?;
        // what was changed until now is told the way it was set until now
        if before.active {
            self.gather_all(None)?;
            self.gather_all(Some(id))?;
        }
        let key = self.hook_key(false)?;
        self.store.all(|t| {
            admin(t, organization, user)?;
            there_is(t, organization, id)?;
            let (active, everywhere, salt, print): (bool, bool, String, String) =
                t.query_row("SELECT active, everywhere, salt, print FROM hooks WHERE id = ?", [id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
            t.execute("UPDATE hooks SET edited = edited + 1, name = COALESCE(?, name), url = COALESCE(?, url), sealed = COALESCE(?, sealed), texts = COALESCE(?, texts), events = COALESCE(?, events) WHERE id = ?",
                params![name, url.as_ref().map(|u| &u.0), url.as_ref().and_then(|u| u.1.as_ref()), f.texts, events.as_ref().map(serde_json::to_string).transpose()?, id])?;
            if let Some(l) = &f.landscapes {
                // it isn't told of what was changed before it was to know of a landscape
                if everywhere {
                    // these came later, and none of what was changed there was looked at yet
                    let q = "INSERT OR IGNORE INTO hook_landscapes (hook, landscape, seq, chosen) SELECT h.id, l.id, 0, 0 FROM hooks h JOIN landscapes l ON l.organization = h.organization WHERE h.id = ?";
                    t.execute(q, [id])?;
                } else {
                    from_now_on(t, id, "COALESCE(x.chosen, 0) = 0")?;
                }
                choose(t, organization, id, l.as_deref())?;
                if l.is_some() {
                    stop(t, id, "landscape NOT IN (SELECT x.landscape FROM hook_landscapes x WHERE x.hook = deliveries.hook AND x.chosen <> 0)")?;
                }
            }
            if let Some(e) = &events {
                let kinds: Vec<String> = t.prepare_cached("SELECT DISTINCT type FROM deliveries WHERE hook = ? AND state = 'waiting'")?.query_map([id], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
                for k in kinds.iter().filter(|k| *k != SEVERAL && !wants(e, k)) {
                    t.execute("UPDATE deliveries SET state = 'stopped', taken = NULL WHERE hook = ? AND state = 'waiting' AND type = ?", params![id, k])?;
                }
            }
            match f.active {
                Some(true) if !active => {
                    if key.as_ref().is_none_or(|k| print_of(&shown(&mac(k, salt.as_bytes()))) != print) {
                        return Err(Error::Conflict("Its secret can't be used any more. Change it first.".into()));
                    }
                    from_now_on(t, id, "1 = 1")?;
                    t.execute("UPDATE hooks SET active = 1, off_why = NULL, failing = NULL, why = NULL WHERE id = ?", [id])?;
                }
                Some(false) => {
                    t.execute("UPDATE hooks SET active = 0, off_why = CASE WHEN active <> 0 THEN NULL ELSE off_why END WHERE id = ?", [id])?;
                    stop(t, id, "1 = 1")?;
                }
                _ => {}
            }
            Ok(())
        })?;
        self.hook(organization, user, id)
    }

    /// Gives a webhook another secret. For some hours it can be signed with the one before too, to have time to change it.
    /// If the same is asked for again, by its `request`, it isn't changed once more, and the secret isn't told a second time.
    pub fn change_hook_secret(&self, organization: &str, user: &str, id: &str, hours: u32, request: &str) -> Result<Option<String>> {
        if hours > 7 * 24 {
            return Err(Error::Bad("The one before it can go on for a week at most.".into()));
        }
        admin(&self.store.db(), organization, user)?;
        let (salt, secret) = self.new_hook_secret()?;
        self.store.all(|t| {
            admin(t, organization, user)?;
            there_is(t, organization, id)?;
            if t.query_row("SELECT asked = ? FROM hooks WHERE id = ?", [request, id], |r| r.get::<_, Option<bool>>(0))? == Some(true) {
                return Ok(None);
            }
            t.execute("UPDATE hooks SET old_salt = CASE WHEN ?1 > 0 THEN salt END, old_ends = CASE WHEN ?1 > 0 THEN ?2 END, salt = ?3, print = ?4, asked = ?6 WHERE id = ?5",
                params![hours, self.now() + i64::from(hours) * HOUR, salt, print_of(&shown(&secret)), id, request])?;
            Ok(Some(shown(&secret)))
        })
    }

    /// Deletes one for good, with its history.
    pub fn delete_hook(&self, organization: &str, user: &str, id: &str) -> Result<()> {
        self.store.all(|t| {
            admin(t, organization, user)?;
            there_is(t, organization, id)?;
            t.execute("DELETE FROM hooks WHERE id = ?", [id])?;
            Ok(())
        })
    }

    /// What was sent to the webhooks of an organization, the last first. With the number that the ones after these come before.
    pub fn deliveries(&self, organization: &str, user: &str, w: &Which, before: Option<i64>, most: usize) -> Result<(Vec<Delivery>, Option<i64>)> {
        if w.state.as_ref().is_some_and(|s| !["waiting", "delivered", "failed", "stopped"].contains(&s.as_str())) {
            return Err(Error::Bad("The state is waiting, delivered, failed or stopped.".into()));
        }
        let db = self.store.db();
        admin(&db, organization, user)?;
        let q = "SELECT d.n, d.event, d.hook, d.landscape, d.type, d.record, d.name, d.revision, d.time, d.state, d.tries, d.last, CASE WHEN d.state = 'waiting' THEN d.due END, d.status, d.why
            FROM deliveries d JOIN hooks h ON h.id = d.hook JOIN landscapes l ON l.id = d.landscape
            WHERE h.organization = ?1 AND l.deleted IS NULL AND (?2 IS NULL OR d.hook = ?2) AND (?3 IS NULL OR d.landscape = ?3) AND (?4 IS NULL OR d.state = ?4) AND (?5 IS NULL OR d.type = ?5)
            AND (?6 IS NULL OR d.n < ?6) ORDER BY d.n DESC LIMIT ?7";
        let mut all: Vec<(i64, Delivery)> = db.prepare_cached(q)?.query_map(params![organization, w.webhook, w.landscape, w.state, w.kind, before, most as i64 + 1], |r| {
            Ok((r.get(0)?, Delivery {
                id: r.get(1)?, webhook: r.get(2)?, landscape: r.get(3)?, kind: r.get(4)?, record: r.get(5)?, name: r.get(6)?, revision: r.get(7)?, time: r.get(8)?, state: r.get(9)?,
                tries: r.get(10)?, tried: r.get(11)?, next: r.get(12)?, status: r.get(13)?, why: r.get(14)?,
            }))
        })?.collect::<rusqlite::Result<_>>()?;
        let next = (all.len() > most).then(|| all[most - 1].0);
        all.truncate(most);
        Ok((all.into_iter().map(|x| x.1).collect(), next))
    }

    /// Sends one again as it was, with the same id. It's tried once, and what comes after it doesn't wait for it.
    pub fn send_again(&self, organization: &str, user: &str, hook: &str, event: &str) -> Result<()> {
        self.may_hook(organization, user)?;
        self.store.all(|t| {
            admin(t, organization, user)?;
            there_is(t, organization, hook)?;
            let q = "SELECT d.state, h.active, h.everywhere <> 0 OR EXISTS (SELECT 1 FROM hook_landscapes x WHERE x.hook = h.id AND x.landscape = d.landscape AND x.chosen <> 0)
                FROM deliveries d JOIN hooks h ON h.id = d.hook JOIN landscapes l ON l.id = d.landscape WHERE d.hook = ? AND d.event = ? AND l.deleted IS NULL";
            let (state, active, told): (String, bool, bool) = t.query_row(q, params![hook, event], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).optional()?.ok_or(Error::NotFound)?;
            if state == "waiting" {
                return Err(Error::Conflict("It's still being sent.".into()));
            }
            if !active || !told {
                return Err(Error::Conflict(if active { "The webhook isn't told of this landscape any more." } else { "The webhook is off. Turn it on first." }.into()));
            }
            t.execute("UPDATE deliveries SET state = 'waiting', by_hand = 1, tries = 0, first = NULL, taken = NULL, due = ? WHERE hook = ? AND event = ?", params![self.now(), hook, event])?;
            Ok(())
        })
    }

    /// Sends a test there at once, and tells what came of it. It's no event, so it's in no list.
    pub fn try_hook(self: &Arc<Self>, organization: &str, user: &str, id: &str) -> Result<Tried> {
        self.may_hook(organization, user)?;
        let now = self.now();
        let (key, sealing) = (self.hook_key(false)?, self.sealing(false)?);
        let (form, url, salt, print, sealed, name) = self.store.all(|t| {
            admin(t, organization, user)?;
            there_is(t, organization, id)?;
            // one click is enough, and somebody else has the other end
            if t.execute("UPDATE hooks SET tried = ?1 WHERE id = ?2 AND (tried IS NULL OR tried < ?3)", params![now, id, now - 5 * SECOND])? == 0 {
                return Err(Error::TooMany);
            }
            let q = "SELECT h.form, h.url, h.salt, h.print, h.sealed, u.name FROM hooks h JOIN names u ON u.id = ?2 WHERE h.id = ?1";
            Ok(t.query_row(q, [id, user], |r| Ok((read::<Form>(r.get(0)?)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?, r.get::<_, Option<String>>(4)?, r.get::<_, String>(5)?)))?)
        })?;
        let gone = || Error::Conflict("Its secret can't be used any more. Change it first.".into());
        let (event, mut secrets) = (format!("evt_{}", &print_of(&new_id())[..32]), vec![]);
        let (url, body) = match &sealed {
            Some(x) => {
                let url = sealing.and_then(|k| k.unseal(&format!("hook {id}"), x)).and_then(|b| String::from_utf8(b.to_vec()).ok()).ok_or_else(gone)?;
                let said = Said { title: "This is a test".into(), lines: vec!["What happens in the landscapes comes here from now on.".into()], by: Some(name), within: "Excalipanel".into(), link: format!("{}/o/{organization}/programs", self.config.address), ..Default::default() };
                (url, said.body(form).to_string())
            }
            None => {
                secrets.push(key.map(|k| mac(&k, salt.as_bytes())).filter(|s| print_of(&shown(s)) == print).ok_or_else(gone)?);
                let time = chrono::DateTime::from_timestamp_millis(now).unwrap_or_default().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
                (url, json!({ "type": "webhook.test", "timestamp": time, "data": { "organization": organization, "by": user } }).to_string())
            }
        };
        let handle = tokio::runtime::Handle::try_current().map_err(|e| Error::Broken(e.to_string()))?;
        let done = handle.block_on(posted(self, form, &url, &event, &secrets, body));
        Ok(match done {
            Ok(r) => Tried { arrived: (200..300).contains(&r.status), status: Some(r.status), why: (!(200..300).contains(&r.status)).then(|| "answered".into()) },
            Err(e) => Tried { arrived: false, status: None, why: Some(e.word().into()) },
        })
    }

    // ------------------------------------------------------------------- the way out

    /// Puts what was changed since the last time into the queue of each webhook that's told of it, and gives how many events that makes. How
    /// far it got is kept along with them, so each is there once, whatever is cut off.
    pub fn gather_events(&self) -> Result<usize> {
        self.gather_all(None)
    }

    /// The same for one webhook only, and then to the end, however much is waiting.
    fn gather_all(&self, only: Option<&str>) -> Result<usize> {
        let most = if only.is_some() { i64::MAX } else { WAITING };
        // an organization that lets no programs in isn't talked about, and also isn't later
        const CLOSED: &str = "h.active <> 0 AND COALESCE(o.settings -> 'integrations', 'false') = 'false'";
        let closed: Vec<Id> = {
            let db = self.store.db();
            let q = format!("SELECT h.id FROM hooks h JOIN organizations o ON o.id = h.organization WHERE {CLOSED} AND (EXISTS (SELECT 1 FROM deliveries d WHERE d.hook = h.id AND d.state = 'waiting')
                OR EXISTS (SELECT 1 FROM landscapes l LEFT JOIN hook_landscapes x ON x.hook = h.id AND x.landscape = l.id WHERE l.organization = o.id AND l.seq > COALESCE(x.seq, 0)))");
            db.prepare_cached(&q)?.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?
        };
        if !closed.is_empty() {
            self.store.all(|t| {
                for h in &closed {
                    let q = format!("SELECT 1 FROM hooks h JOIN organizations o ON o.id = h.organization WHERE h.id = ? AND {CLOSED}");
                    if t.query_row(&q, [h], |_| Ok(())).optional()?.is_some() {
                        from_now_on(t, h, "1 = 1")?;
                        stop(t, h, "1 = 1")?;
                    }
                }
                Ok(())
            })?;
        }
        let behind: Vec<Behind> = {
            let db = self.store.db();
            let q = "SELECT h.id, h.organization, l.id, COALESCE(x.seq, 0), h.events, h.edited, h.form, l.name FROM hooks h JOIN landscapes l ON l.organization = h.organization
                LEFT JOIN hook_landscapes x ON x.hook = h.id AND x.landscape = l.id WHERE h.active <> 0 AND l.seq > COALESCE(x.seq, 0) AND (h.everywhere <> 0 OR x.chosen <> 0)
                AND (SELECT count(*) FROM deliveries d WHERE d.hook = h.id AND d.state = 'waiting') < ?1 AND (?2 IS NULL OR h.id = ?2) ORDER BY l.changed";
            db.prepare_cached(q)?.query_map(params![most, only], |r| {
                let events: String = r.get(4)?;
                Ok(Behind { hook: r.get(0)?, organization: r.get(1)?, landscape: r.get(2)?, at: r.get(3)?, events: serde_json::from_str(&events).unwrap_or_default(), edited: r.get(5)?, form: read(r.get(6)?)?, within: r.get(7)? })
            })?.collect::<rusqlite::Result<_>>()?
        };
        let mut made = 0;
        for b in behind {
            // one that's damaged doesn't keep others from theirs
            match self.gather(&b, most) {
                Ok(n) => made += n,
                Err(e) => eprintln!("events of {}: {e}", b.landscape),
            }
        }
        Ok(made)
    }

    fn gather(&self, b: &Behind, most: i64) -> Result<usize> {
        let Behind { hook, organization, landscape, events, edited, form, within, .. } = b;
        let (mut at, mut made) = (b.at, 0);
        loop {
            let rows: Vec<(i64, Option<String>, String)> = {
                let db = self.store.db();
                let mut q = db.prepare_cached("SELECT seq, user, delta FROM changes WHERE landscape = ? AND seq > ? ORDER BY seq LIMIT 50")?;
                q.query_map(params![landscape, at], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<rusqlite::Result<_>>()?
            };
            let Some(last) = rows.last().map(|r| r.0) else { return Ok(made) };
            if rows[0].0 != at + 1 || last != at + rows.len() as i64 {
                return Err(Error::Broken(format!("a change after {at} is missing")));
            }
            let mut all = vec![];
            for (seq, user, delta) in &rows {
                let d: Delta = serde_json::from_str(delta)?;
                let l: Vec<News> = news(organization, landscape, user.as_deref(), &d)?.into_iter().filter(|n| wants(events, &n.kind)).collect();
                if !l.is_empty() {
                    all.push((*seq, d.time, user.clone(), format!("{landscape} {seq} {} {}", d.request, d.time), l));
                }
            }
            let more = self.store.all(|t| {
                let q = "SELECT h.active <> 0 AND h.edited = ?2 AND COALESCE(x.seq, 0) = ?4 FROM hooks h LEFT JOIN hook_landscapes x ON x.hook = h.id AND x.landscape = ?3 WHERE h.id = ?1";
                if !t.query_row(q, params![hook, edited, landscape, at], |r| r.get::<_, bool>(0)).optional()?.unwrap_or(false) {
                    // somebody else did it, or it's another one now. Then it's looked at again the next time
                    return Ok(false);
                }
                let mut q = t.prepare_cached("INSERT OR IGNORE INTO deliveries (hook, landscape, event, type, record, name, revision, time, body, due) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)")?;
                for (seq, time, user, mark, l) in &all {
                    if form.is_chat() {
                        let pieces: Vec<Piece> = l.iter().map(News::piece).collect();
                        made += put_message(t, (hook, *form), (landscape, within, *seq, *time), user.as_deref(), &pieces, &l[0].record, mark)?;
                        continue;
                    }
                    for n in l {
                        made += q.execute(params![hook, landscape, n.event, n.kind, n.record, n.name, seq, time, n.body, self.now()])?;
                    }
                }
                t.execute("INSERT INTO hook_landscapes (hook, landscape, seq, chosen) VALUES (?, ?, ?, 0) ON CONFLICT (hook, landscape) DO UPDATE SET seq = excluded.seq", params![hook, landscape, last])?;
                Ok(rows.len() == 50 && t.query_row("SELECT count(*) FROM deliveries WHERE hook = ? AND state = 'waiting'", [hook], |r| r.get::<_, i64>(0))? < most)
            })?;
            if !more {
                return Ok(made);
            }
            at = last;
        }
    }

    /// Takes what's due now, as much as may be sent at once. In a landscape each waits for the one before it.
    fn take_events(&self) -> Result<Vec<Job>> {
        let now = self.now();
        let (key, sealing) = (self.hook_key(false)?, self.sealing(false)?);
        self.store.all(|t| {
            let mut going: HashMap<Id, (usize, HashMap<String, usize>)> = HashMap::new();
            let mut all = 0;
            let server = |url: &str| crate::outside::origin(url).unwrap_or_default();
            // those for people are sent one by one
            let mut talking: HashSet<Id> = HashSet::new();
            let mut q = t.prepare_cached("SELECT h.organization, h.url, h.id FROM deliveries d JOIN hooks h ON h.id = d.hook WHERE d.state = 'waiting' AND d.taken > ?")?;
            for r in q.query_map([now - SENDING], |r| Ok((r.get::<_, Id>(0)?, r.get::<_, String>(1)?, r.get::<_, Id>(2)?)))? {
                let (o, url, hook) = r?;
                talking.insert(hook);
                let x = going.entry(o).or_default();
                (x.0, all) = (x.0 + 1, all + 1);
                *x.1.entry(server(&url)).or_default() += 1;
            }
            let q = "WITH heads (n) AS (SELECT min(n) FROM deliveries WHERE state = 'waiting' AND by_hand = 0 GROUP BY hook, landscape UNION ALL SELECT n FROM deliveries WHERE state = 'waiting' AND by_hand = 1)
                SELECT d.n, d.hook, d.event, d.body, d.tries, d.by_hand, h.organization, h.url, h.salt, h.print, CASE WHEN h.old_ends > ?1 THEN h.old_salt END, h.form, h.sealed
                FROM heads JOIN deliveries d ON d.n = heads.n JOIN hooks h ON h.id = d.hook WHERE h.active <> 0 AND (h.quiet IS NULL OR h.quiet <= ?1) AND d.due <= ?1 AND (d.taken IS NULL OR d.taken <= ?2) ORDER BY d.due, d.n";
            let mut q = t.prepare_cached(q)?;
            let rows = q.query_map(params![now, now - SENDING], |r| {
                let (salt, print, old): (String, String, Option<String>) = (r.get(8)?, r.get(9)?, r.get(10)?);
                let j = Job { n: r.get(0)?, hook: r.get(1)?, event: r.get(2)?, body: r.get(3)?, tries: r.get::<_, i64>(4)? + 1, by_hand: r.get(5)?, organization: r.get(6)?, url: r.get(7)?, form: read(r.get(11)?)?, secrets: vec![] };
                Ok((j, salt, print, old, r.get::<_, Option<String>>(12)?))
            })?.collect::<rusqlite::Result<Vec<_>>>()?;
            let mut out: Vec<Job> = vec![];
            let mut without: Vec<Id> = vec![];
            for (mut j, salt, print, old, sealed) in rows {
                if without.contains(&j.hook) || j.form.is_chat() && talking.contains(&j.hook) {
                    continue;
                }
                let origin = server(&j.url);
                if let Some(x) = &sealed {
                    let Some(k) = sealing.as_ref().and_then(|k| k.unseal(&format!("hook {}", j.hook), x)).and_then(|b| String::from_utf8(b.to_vec()).ok()) else {
                        // nobody knows any more where it was to go
                        self.turn_off(t, &j.hook, "secret-gone", now)?;
                        without.push(j.hook);
                        continue;
                    };
                    j.url = k;
                }
                let made = |salt: &str| key.as_ref().map(|k| mac(k, salt.as_bytes()));
                match made(&salt).filter(|s| print_of(&shown(s)) == print) {
                    Some(s) => j.secrets = [Some(s), old.as_deref().and_then(made)].into_iter().flatten().collect(),
                    None => {
                        // whoever gets it couldn't tell that it's from here
                        self.turn_off(t, &j.hook, "secret-gone", now)?;
                        without.push(j.hook);
                        continue;
                    }
                }
                let x = going.entry(j.organization.clone()).or_default();
                let there = x.1.entry(origin).or_default();
                if all >= AT_ONCE.0 || x.0 >= AT_ONCE.1 || *there >= AT_ONCE.2 {
                    continue;
                }
                (all, x.0, *there) = (all + 1, x.0 + 1, *there + 1);
                talking.insert(j.hook.clone());
                t.execute("UPDATE deliveries SET taken = ?1, tries = tries + 1, first = COALESCE(first, ?1), last = ?1 WHERE n = ?2", params![now, j.n])?;
                out.push(j);
            }
            Ok(out)
        })
    }

    /// Turns a webhook off that's of no use as it is, and tells the admins.
    fn turn_off(&self, t: &Connection, hook: &str, why: &str, now: i64) -> Result<()> {
        if t.execute("UPDATE hooks SET active = 0, off_why = ?, edited = edited + 1 WHERE id = ? AND active <> 0", params![why, hook])? == 0 {
            return Ok(());
        }
        stop(t, hook, "1 = 1")?;
        if !self.has_mail() {
            return Ok(());
        }
        let (o, name, called): (Id, String, String) = t.query_row("SELECT o.id, o.name, h.name FROM hooks h JOIN organizations o ON o.id = h.organization WHERE h.id = ?", [hook], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
        let (name, called) = (mail::name(&name), mail::name(&called));
        let because = match why {
            "gone" => "The other side answered that it isn't wanted there any more.",
            "secret-gone" => "The server can't make its secret any more, as a file is missing or is another one. Whoever runs the server knows more.",
            _ => "Nothing got through for hours, however often it was tried.",
        };
        let text = format!("The webhook {called} of {name} on Excalipanel was turned off. {because}\n\nLook at it here:\n\n{}/o/{o}/programs\n\nYou're told because you're an admin there.\n", self.config.address);
        let mut q = t.prepare_cached("SELECT u.id, u.email FROM members m JOIN users u ON u.id = m.user WHERE m.organization = ? AND m.role = 'admin'")?;
        for a in q.query_map([&o], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
            let (user, to) = a?;
            mail::put(t, &format!("webhook/{hook}/{now}/{user}"), &Mail { to, subject: format!("The webhook {called} was turned off"), text: text.clone() }, now)?;
        }
        Ok(())
    }

    /// Notes what became of one.
    fn settle(&self, j: &Job, done: std::result::Result<Reply, Refused>) -> Result<()> {
        let now = self.now();
        let pause = if j.form.is_chat() { PAUSE } else { 0 };
        // they don't want so much at once. It didn't go wrong, so it isn't counted, but not for ever either
        if let Ok(Reply { status: 429, again }) = done
            && !j.by_hand
            && self.store.db().query_row("SELECT first FROM deliveries WHERE n = ?", [j.n], |r| r.get::<_, Option<i64>>(0)).optional()?.flatten().is_none_or(|f| now - f < AGAIN.iter().sum::<i64>())
        {
            let wait = again.map_or(MINUTE, |s| (s * SECOND).clamp(SECOND, LONGEST_WAIT));
            return self.store.all(|t| {
                t.execute("UPDATE deliveries SET taken = NULL, tries = tries - 1, status = 429, why = 'answered', due = ? WHERE n = ? AND state = 'waiting'", params![now + wait, j.n])?;
                t.execute("UPDATE hooks SET quiet = ? WHERE id = ?", params![now + wait, j.hook])?;
                Ok(())
            });
        }
        let done = done.map(|r| r.status);
        let (status, why) = match done {
            Ok(s) if (200..300).contains(&s) => (Some(s), None),
            Ok(s) => (Some(s), Some("answered")),
            Err(r) => (None, Some(r.word())),
        };
        self.store.all(|t| {
            if pause > 0 {
                t.execute("UPDATE hooks SET quiet = ? WHERE id = ?", params![now + pause, j.hook])?;
            }
            let Some(why) = why else {
                t.execute("UPDATE deliveries SET state = 'delivered', taken = NULL, status = ?, why = NULL WHERE n = ?", params![status, j.n])?;
                t.execute("UPDATE hooks SET worked = ?, failing = NULL, why = NULL WHERE id = ?", params![now, j.hook])?;
                return Ok(());
            };
            // a message that a service can't read is the same the next time, and those behind it needn't wait for that
            let hopeless = j.form.is_chat() && matches!(status, Some(400 | 413 | 422));
            let next = AGAIN.get(j.tries as usize - 1).filter(|_| !j.by_hand && !hopeless && status != Some(410));
            let q = "UPDATE deliveries SET state = ?1, taken = NULL, status = ?2, why = ?3, due = ?4 WHERE n = ?5 AND state = 'waiting'";
            if t.execute(q, params![if next.is_some() { "waiting" } else { "failed" }, status, why, now + next.unwrap_or(&0), j.n])? == 0 || j.by_hand {
                return Ok(());
            }
            t.execute("UPDATE hooks SET failing = COALESCE(failing, ?), why = ? WHERE id = ?", params![now, why, j.hook])?;
            if status == Some(410) {
                return self.turn_off(t, &j.hook, "gone", now);
            }
            let whole = "SELECT h.worked IS NULL OR h.worked < d.first FROM deliveries d JOIN hooks h ON h.id = d.hook WHERE d.n = ?";
            let useless = |t: &Connection| if hopeless {
                // one alone says little about the others
                t.query_row("SELECT failing <= ? FROM hooks WHERE id = ?", params![now - AGAIN.iter().sum::<i64>(), j.hook], |r| r.get(0))
            } else {
                t.query_row(whole, [j.n], |r| r.get::<_, bool>(0))
            };
            if next.is_none() && useless(t)? {
                self.turn_off(t, &j.hook, "failing", now)?;
            }
            Ok(())
        })
    }

    /// Forgets what was sent long ago.
    pub fn forget_events(&self) -> Result<usize> {
        self.store.all(|t| {
            let old = t.execute("DELETE FROM deliveries WHERE state <> 'waiting' AND max(time, COALESCE(last, 0)) < ?", [self.now() - KEPT])?;
            let hooks: Vec<Id> = t.prepare_cached("SELECT id FROM hooks")?.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
            let mut many = 0;
            for h in hooks {
                let q = "DELETE FROM deliveries WHERE state <> 'waiting' AND hook = ?1 AND n <= (SELECT n FROM deliveries WHERE hook = ?1 ORDER BY n DESC LIMIT 1 OFFSET ?2)";
                many += t.execute(q, params![h, HISTORY])?;
            }
            Ok(old + many)
        })
    }
}

/// A landscape that a webhook isn't told all of yet.
struct Behind {
    hook: Id,
    organization: Id,
    landscape: Id,
    at: i64,
    events: Vec<String>,
    edited: i64,
    form: Form,
    within: String,
}

/// An event on its way.
struct Job {
    n: i64,
    hook: Id,
    organization: Id,
    event: String,
    body: String,
    url: String,
    form: Form,
    tries: i64,
    by_hand: bool,
    secrets: Vec<Vec<u8>>,
}

/// Sends one in its form. What's for people has no signature, as nobody there would look at it.
async fn posted(s: &Arc<Service>, form: Form, url: &str, event: &str, secrets: &[Vec<u8>], body: String) -> std::result::Result<Reply, Refused> {
    if form.is_chat() {
        return s.config.chats.send(&form.asked_at(url), &[], body).await;
    }
    let seconds = s.now().div_euclid(1000);
    let headers = [("webhook-id", event.to_string()), ("webhook-timestamp", seconds.to_string()), ("webhook-signature", signature(secrets, event, seconds, &body))];
    s.config.outside.send(url, &headers, body).await
}

async fn sent(s: Arc<Service>, j: Job) {
    let done = posted(&s, j.form, &j.url, &j.event, &j.secrets, j.body.clone()).await;
    if let Err(e) = apart(move || s.settle(&j, done)).await {
        eprintln!("an event that was sent: {e}");
    }
}

/// Sends all that's due, and gives how many times that was. With `forever` it goes on with what comes.
pub async fn send(s: Arc<Service>, forever: bool) -> Result<usize> {
    let (mut going, mut count) = (JoinSet::new(), 0);
    loop {
        s.usable().await;
        let t = s.clone();
        let jobs = apart(move || {
            t.gather_events()?;
            t.take_events()
        }).await;
        match jobs {
            Ok(l) => l.into_iter().for_each(|j| drop(going.spawn(sent(s.clone(), j)))),
            Err(e) if forever => eprintln!("events: {e}"),
            Err(e) => return Err(e),
        }
        if going.is_empty() && !forever {
            return Ok(count);
        }
        tokio::select! {
            Some(_) = going.join_next() => count += 1,
            _ = tokio::time::sleep(Duration::from_secs(1)) => {}
        }
    }
}

/// Sends for as long as the server runs.
pub async fn run(s: Arc<Service>) {
    let t = s.clone();
    tokio::spawn(async move {
        loop {
            t.usable().await;
            let t = t.clone();
            if let Err(e) = apart(move || t.forget_events()).await {
                eprintln!("old events: {e}");
            }
            tokio::time::sleep(Duration::from_secs(60 * 60)).await;
        }
    });
    let _ = send(s, true).await;
}

// -------------------------------------------------------- for the page of an organization

pub fn routes() -> Router<App> {
    Router::new()
        .route("/organizations/{o}/webhooks", get(hooks).post(add))
        .route("/organizations/{o}/webhooks/{h}", patch(change).delete(delete))
        .route("/organizations/{o}/webhooks/{h}/secret", post(change_secret))
        .route("/organizations/{o}/webhooks/{h}/test", post(test))
        .route("/organizations/{o}/webhooks/{h}/events/{e}/resend", post(again))
        .route("/organizations/{o}/webhook-events", get(events))
}

async fn hooks(State(s): State<App>, method: Method, headers: HeaderMap, Path(o): Path<String>) -> Result<Json<Value>> {
    let (me, o) = (me(&s, &headers, &method).await?, checked(&o)?);
    apart(move || Ok(Json(json!({ "webhooks": s.hooks(&o, &me.user)?, "families": FAMILIES })))).await
}

async fn add(State(s): State<App>, method: Method, headers: HeaderMap, Path(o): Path<String>, Json(n): Json<NewHook>) -> Result<(StatusCode, Json<Value>)> {
    let (me, o) = (me(&s, &headers, &method).await?, checked(&o)?);
    apart(move || {
        let (h, secret) = s.add_hook(&o, &me.user, new_id(), &n)?;
        Ok((StatusCode::CREATED, Json(json!({ "id": h.id, "secret": secret }))))
    }).await
}

async fn change(State(s): State<App>, method: Method, headers: HeaderMap, Path((o, h)): Path<(String, String)>, Json(f): Json<HookFields>) -> Result<Json<Value>> {
    let (me, o, h) = (me(&s, &headers, &method).await?, checked(&o)?, checked(&h)?);
    apart(move || Ok(Json(json!(s.change_hook(&o, &me.user, &h, &f)?)))).await
}

async fn delete(State(s): State<App>, method: Method, headers: HeaderMap, Path((o, h)): Path<(String, String)>) -> Result<StatusCode> {
    let (me, o, h) = (me(&s, &headers, &method).await?, checked(&o)?, checked(&h)?);
    apart(move || s.delete_hook(&o, &me.user, &h)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// How long the secret before goes on.
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rotation {
    /// For so many hours it's signed with both secrets, up to 168. Without it only with the new one.
    #[serde(default)]
    pub hours: u32,
}

async fn change_secret(State(s): State<App>, method: Method, headers: HeaderMap, Path((o, h)): Path<(String, String)>, Json(r): Json<Rotation>) -> Result<Json<Value>> {
    let (me, o, h) = (me(&s, &headers, &method).await?, checked(&o)?, checked(&h)?);
    apart(move || Ok(Json(json!({ "secret": s.change_hook_secret(&o, &me.user, &h, r.hours, &crate::new_id())? })))).await
}

async fn test(State(s): State<App>, method: Method, headers: HeaderMap, Path((o, h)): Path<(String, String)>) -> Result<Json<Tried>> {
    let (me, o, h) = (me(&s, &headers, &method).await?, checked(&o)?, checked(&h)?);
    apart(move || Ok(Json(s.try_hook(&o, &me.user, &h)?))).await
}

async fn again(State(s): State<App>, method: Method, headers: HeaderMap, Path((o, h, e)): Path<(String, String, String)>) -> Result<StatusCode> {
    let (me, o, h, e) = (me(&s, &headers, &method).await?, checked(&o)?, checked(&h)?, checked(&e)?);
    apart(move || s.send_again(&o, &me.user, &h, &e)).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct Before {
    before: Option<i64>,
}

async fn events(State(s): State<App>, method: Method, headers: HeaderMap, Path(o): Path<String>, Query(w): Query<Which>, Query(b): Query<Before>) -> Result<Json<Value>> {
    let (me, o) = (me(&s, &headers, &method).await?, checked(&o)?);
    apart(move || {
        let (events, next) = s.deliveries(&o, &me.user, &w, b.before, 25)?;
        Ok(Json(json!({ "events": events, "next": next })))
    }).await
}
