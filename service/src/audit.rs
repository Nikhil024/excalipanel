//! What was done in an organization, by whom, from where, and whether it worked, for its admins (E03). `docs/architecture/audit-log.md` lists all
//! that's in it.
//!
//! Every request goes through `kept`, which knows by its address what it's about, see `rule`. So nothing that's added later is left out by
//! mistake: a test looks at all addresses there are. What was changed in a landscape is written together with the change itself.
//! Nothing here is ever changed, only added, and forgotten after a while. What lets somebody in, such as a key or a password, is never in it.

use crate::api::{App, apart};
use crate::asked::Who;
use crate::error::{Error, Result, checked};
use crate::keys::people_only;
use crate::orgs::{admin, settings_of, word};
use crate::policy::{Access, Role};
use crate::request::{self, Request};
use crate::sql::{Connection, OptionalExtension, Row, params};
use crate::{Service, new_id};
use axum::body::{Body, Bytes};
use axum::extract::{MatchedPath, Path, Query, Request as Asked, State};
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use excalidraw_rs::architecture::shared::Delta;
use excalidraw_rs::architecture::{Id, without_secrets};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub const TABLES: &str = "
ALTER TABLE organizations ADD COLUMN audited INTEGER NOT NULL DEFAULT 0;
CREATE TABLE audit (
  organization TEXT NOT NULL REFERENCES organizations ON DELETE CASCADE, seq INTEGER NOT NULL, id TEXT NOT NULL UNIQUE, time INTEGER NOT NULL,
  kind TEXT NOT NULL, actor TEXT, name TEXT NOT NULL, email TEXT, address TEXT NOT NULL, how TEXT NOT NULL, action TEXT NOT NULL,
  landscape TEXT, landscape_name TEXT, about TEXT, target TEXT, target_name TEXT, outcome TEXT NOT NULL, details TEXT NOT NULL, PRIMARY KEY (organization, seq)
) STRICT;
CREATE INDEX audit_by_time ON audit (organization, time);
CREATE TRIGGER audit_stays BEFORE UPDATE ON audit BEGIN SELECT RAISE(ABORT, 'what is in the log stays as it is'); END;
";

const MINUTE: i64 = 60 * 1000;
const DAY: i64 = 24 * 60 * MINUTE;
/// Looking at the same again within this time is noted once.
const SAME: i64 = 10 * MINUTE;
/// How long details are at most.
const MOST: usize = 8 * 1024;
/// For so many days it's kept at least, so that nobody gets rid of what they did.
pub const SHORTEST: i64 = 30;
pub const LONGEST: i64 = 3650;
/// What wasn't sent to where it's to go yet stays for so many days more.
const WAITS: i64 = 30;

/// Something that was done, as it's told.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub id: String,
    /// One more than the one before it in the same organization. If one is missing, it's missing.
    pub number: i64,
    /// Such as `2027-01-01T12:00:00.000Z`.
    pub time: String,
    pub organization: Id,
    pub actor: Actor,
    /// Such as `landscape.changed`.
    pub action: String,
    /// `done`, `denied`, or `failed`.
    pub outcome: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub landscape: Option<Named>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<Target>,
    pub details: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Actor {
    /// `person`, `program`, `assistant`, `guest` for whoever has a link, `outsider` for somebody who isn't in the organization, or `server`.
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<Id>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Where it came from. Of IPv6 only the half that says whose line it is.
    pub address: String,
    /// `browser`, `app`, `api`, `assistant`, `link` or `server`.
    pub by: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Named {
    pub id: Id,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Target {
    pub kind: String,
    pub id: Id,
    pub name: String,
}

// --------------------------------------------------------------------- what's written

#[derive(Clone, Debug, PartialEq)]
pub enum Rule {
    /// Isn't about an organization, only shows what the page around it needs, or is noted elsewhere.
    Skip,
    /// Looks at something. It's noted once in a while, and each time that it's refused.
    Look(&'static str),
    /// Does something.
    Do(&'static str),
    /// Has to do with all organizations that somebody is in.
    Everywhere(&'static str),
}

/// What a request is about, by its address as it's in the router.
pub fn rule(method: &Method, path: &str) -> Rule {
    use Rule::{Do, Everywhere, Look, Skip};
    let api = path.starts_with("/api/v1/");
    let Some(p) = path.strip_prefix("/api/v1").or(path.strip_prefix("/api")) else {
        return match path {
            // in the page of somebody else there's only the picture at first
            "/view/{token}/model" | "/view/{token}/about" | "/view/{token}/diagrams/{d}" => Look("link.opened"),
            "/view/{token}/password" | "/view/{token}/sso" | "/board/{token}/password" | "/board/{token}/sso" => Look("link.unlocked"),
            "/board/{token}/about" | "/board/{token}/picture" => Look("link.opened"),
            // what a tool looks at is noted by it, and the rest isn't about anything
            "/mcp" => Look(""),
            _ => Skip,
        };
    };
    let parts: Vec<&str> = p.split('/').skip(1).map(|s| if s.starts_with('{') { "*" } else { s }).collect();
    let get = method == Method::GET;
    match (method.as_str(), &parts[..]) {
        // oneself
        ("POST", ["sign-out"]) | ("DELETE", ["sessions", ..]) => Everywhere("session.ended"),
        ("PATCH", ["me"]) | ("PUT", ["me", "asks"]) | (_, ["inbox"]) | (_, ["organizations", "*", "first-steps"]) => Skip,
        ("POST", ["sessions", "app"]) => Skip,
        ("POST", ["invitations", "*"]) => Do("invitation.accepted"),
        ("POST", ["joinable", "*"]) => Do("request.made"),
        ("DELETE", ["joinable", "*"]) => Do("request.withdrawn"),
        // what operators of the server do isn't an organization's
        (_, ["accounts" | "proposals" | "operations" | "releases", ..]) | ("DELETE", ["technologies", "*"]) => Skip,

        ("POST", ["organizations"]) => Do("organization.created"),
        ("PATCH", ["organizations", "*"]) => Do("organization.changed"),
        // the log is gone with it
        ("DELETE", ["organizations", "*"]) => Do("organization.deleted"),
        ("GET", ["organizations", "*", "members" | "people", ..]) => Look("people.read"),
        ("PATCH", ["organizations", "*", "members", "*"]) => Do("member.changed"),
        ("DELETE", ["organizations", "*", "members", "*"]) => Do("member.removed"),
        ("POST", ["organizations", "*", "landscapes"]) | ("POST", ["landscapes"]) => Do("landscape.created"),
        ("GET", ["organizations", "*", "search" | "owners"]) | ("GET", ["search"]) => Look("organization.searched"),
        ("GET", ["organizations", "*", "news" | "activity" | "removal"]) | ("GET", ["organizations", "*", "teams", "*", "owns"]) => Look("organization.read"),
        ("GET", ["organizations", "*", "history", ..]) => Look("landscape.read"),
        ("GET", ["organizations", "*", "recap"]) => Skip,
        ("GET", ["organizations", "*", "bills"]) => Look("bills.read"),
        ("PUT", ["organizations", "*", "bills", "plan"]) => Do("bills.plan-chosen"),
        ("DELETE", ["organizations", "*", "bills", "plan"]) | ("POST", ["organizations", "*", "bills", "plan", "keep"]) => Do("bills.plan-changed"),
        ("PUT", ["organizations", "*", "bills", "card"]) => Do("bills.card-changed"),
        ("PUT", ["organizations", "*", "bills", "people"]) => Do("bills.people-changed"),
        ("GET", ["organizations", "*", "whereabouts"]) => Look("organization.read"),

        ("POST", ["organizations", "*", "teams"]) => Do("team.created"),
        ("DELETE", ["organizations", "*", "teams", "*"]) => Do("team.deleted"),
        ("PATCH" | "PUT" | "DELETE", ["organizations", "*", "teams", ..]) => Do("team.changed"),

        ("POST", ["organizations", "*", "invitations"]) => Do("invitation.sent"),
        ("POST", ["organizations", "*", "invitations", "*", "again"]) => Do("invitation.sent"),
        ("DELETE", ["organizations", "*", "invitations", "*"]) => Do("invitation.withdrawn"),
        ("POST", ["organizations", "*", "requests", "*"]) => Do("request.settled"),
        ("GET", ["organizations", "*", "doors"]) => Skip,
        ("PUT", ["organizations", "*", "doors"]) => Do("doors.rules-changed"),
        ("POST", ["organizations", "*", "hosts"]) => Do("doors.name-added"),
        ("POST", ["organizations", "*", "hosts", "*", "check"]) => Do("doors.name-checked"),
        ("DELETE", ["organizations", "*", "hosts", "*"]) => Do("doors.name-removed"),
        ("POST", ["organizations", "*", "domains"]) => Do("domain.added"),
        ("POST", ["organizations", "*", "domains", "*", "check"]) => Do("domain.checked"),
        ("PATCH", ["organizations", "*", "domains", "*"]) => Do("domain.changed"),
        ("DELETE", ["organizations", "*", "domains", "*"]) => Do("domain.removed"),

        ("POST", ["organizations", "*", "technologies"]) => Do("technology.added"),
        ("DELETE", ["organizations", "*", "technologies", "*"]) => Do("technology.removed"),
        ("PATCH" | "PUT" | "POST" | "DELETE", ["organizations", "*", "technologies", ..]) => Do("technology.changed"),

        ("POST", ["organizations", "*", "keys"]) => Do("key.created"),
        ("POST", ["organizations", "*", "keys", "*", "rotate"]) => Do("key.secret-changed"),
        ("DELETE", ["organizations", "*", "keys", "*"]) => Do("key.revoked"),
        ("POST", ["assistants"]) => Do("assistant.allowed"),
        ("DELETE", ["assistants", "*"]) => Do("assistant.revoked"),
        ("POST", ["organizations", "*", "webhooks"]) | ("POST", ["webhooks"]) => Do("webhook.created"),
        ("PATCH", ["organizations", "*", "webhooks", "*"]) | ("PATCH", ["webhooks", "*"]) => Do("webhook.changed"),
        ("DELETE", ["organizations", "*", "webhooks", "*"]) | ("DELETE", ["webhooks", "*"]) => Do("webhook.deleted"),
        ("POST", ["organizations", "*", "webhooks", "*", "secret"]) | ("POST", ["webhooks", "*", "secret"]) => Do("webhook.secret-changed"),
        ("POST", ["organizations", "*", "webhooks", "*", "events", "*", "resend"]) | ("POST", ["webhooks", "*", "events", "*", "resend"]) => Do("webhook.resent"),

        ("POST", ["organizations", "*", "webhooks", "*", "test"]) | ("POST", ["webhooks", "*", "test"]) => Do("webhook.tested"),

        ("GET", ["organizations", "*", "digests"]) | ("POST", ["organizations", "*", "digests", "preview" | "test"]) | ("PATCH", ["organizations", "*", "digests", "*"]) => Skip,
        ("PUT", ["organizations", "*", "digests"]) => Do("digest.set"),
        ("DELETE", ["organizations", "*", "digests", "*"]) => Do("digest.deleted"),

        ("GET", ["organizations", "*", "sso"]) => Look("sso.read"),
        ("PATCH", ["organizations", "*", "sso"]) => Do("sso.changed"),
        ("PUT", ["organizations", "*", "sso", "next"]) => Do("sso.prepared"),
        ("DELETE", ["organizations", "*", "sso", "next"]) => Do("sso.discarded"),
        ("POST", ["organizations", "*", "sso", "use"]) => Do("sso.used"),
        ("POST" | "DELETE", ["organizations", "*", "sso", "certificates", ..]) => Do("sso.certificates-changed"),
        ("DELETE", ["organizations", "*", "sso", "people", "*"]) => Do("sso.person-forgotten"),

        ("GET", ["organizations", "*", "audit"]) => Look("audit.read"),
        ("GET", ["organizations", "*", "audit.csv"]) => Do("audit.exported"),
        ("GET", ["organizations", "*", "audit", "stream"]) => Skip,
        ("PUT", ["organizations", "*", "audit", "stream"]) => Do("audit.stream-changed"),
        ("DELETE", ["organizations", "*", "audit", "stream"]) => Do("audit.stream-deleted"),
        ("POST", ["organizations", "*", "audit", "stream", "secret"]) => Do("audit.stream-secret-changed"),
        ("POST", ["organizations", "*", "audit", "stream", "test"]) => Do("audit.stream-tested"),

        ("POST", ["organizations", "*", "boards"]) | ("POST", ["boards"]) => Do("board.created"),
        ("GET", ["organizations", "*", "boards"]) | ("POST", ["organizations", "*", "references"]) | (_, ["boards", "*", "presence" | "images" | "picture", ..]) => Skip,
        // who draws on one is noted once in a while, as there are thousands of strokes
        ("POST", ["boards", "*", "changes"]) => Look("board.changed"),
        ("GET", ["boards", "*", "events" | "drawing"]) => Look("board.opened"),
        ("GET", ["boards", "*", "file"]) => Do("board.exported"),
        ("GET", ["boards", "*", "access"]) => Look("people.read"),
        ("PUT", ["boards", "*", "access"]) => Do("board.access-changed"),
        ("POST", ["boards", "*", "restore"]) => Do("board.restored"),
        ("POST", ["boards", "*", "links"]) => Do("link.created"),
        ("PATCH", ["boards", "*", "links", "*"]) => Do("link.changed"),
        ("DELETE", ["boards", "*", "links", "*"]) => Do("link.revoked"),
        ("PATCH", ["boards", "*"]) => Do("board.changed"),
        ("DELETE", ["boards", "*"]) => Do("board.deleted"),
        ("GET", ["boards", ..]) => if api { Look("board.read") } else { Skip },
        ("GET", ["landscapes", "*", "access"]) => Look("people.read"),
        ("PUT", ["landscapes", "*", "access", ..]) => Do("landscape.access-changed"),
        ("DELETE", ["landscapes", "*"]) => Do("landscape.deleted"),
        ("GET", ["landscapes", "*", "project" | "events"]) => Look("landscape.opened"),
        ("GET", ["landscapes", "*", "export" | "file" | "objects.csv" | "connections.csv" | "dependencies.json"]) => Do("landscape.exported"),
        ("POST", ["landscapes", "*", "exports"]) | ("POST", ["landscapes", "*", "diagrams", "*", "pictures"]) => Do("landscape.exported"),
        ("GET", ["landscapes", "*", "jobs", "*", "result"]) => Look("landscape.exported"),
        (_, ["landscapes", "*", "jobs", ..]) => Skip,
        ("POST", ["landscapes", "*", "imports"]) => Do("landscape.imported"),
        ("POST", ["landscapes", "*", "imports", "check"]) => Look("landscape.read"),
        ("POST", ["landscapes", "*", "copy" | "duplicate"]) => Do("landscape.copied"),
        ("POST", ["landscapes", "*", "copy", "preview"]) => Look("landscape.read"),
        ("POST", ["landscapes", "*", "contracts", "*", "compare"]) => Look("landscape.read"),
        ("POST", ["landscapes", "*", "views"]) => Look("diagram.opened"),
        // where somebody is just now is told to others and never kept, and images are a part of the change that shows them
        (_, ["landscapes", "*", "presence" | "images", ..]) | ("PUT", ["landscapes", "*", "files", ..]) => Skip,
        ("GET", ["landscapes", "*", "files", ..]) => Look("landscape.read"),

        ("GET", ["landscapes", "*", "links", ..]) | ("POST", ["landscapes", "*", "links", "*", "view"]) => Skip,
        ("POST", ["landscapes", "*", "links"]) => Do("link.created"),
        ("PATCH", ["landscapes", "*", "links", "*"]) => Do("link.changed"),
        ("POST", ["landscapes", "*", "links", "*", "rotate"]) => Do("link.address-changed"),
        ("DELETE", ["landscapes", "*", "links", ..]) => Do("link.revoked"),

        ("GET", ["landscapes", "*", "threads" | "comments", ..]) => if api { Look("comment.read") } else { Skip },
        ("POST", ["landscapes", "*", "threads" | "comments", ..]) => Do("comment.added"),
        ("PATCH", ["landscapes", "*", "threads" | "comments", ..]) => Do("comment.changed"),
        ("DELETE", ["landscapes", "*", "threads" | "comments", ..]) => Do("comment.deleted"),
        ("POST", ["landscapes", "*", "releases"]) => Do("release.reported"),
        ("PATCH", ["landscapes", "*", "releases", "*"]) => Do("release.changed"),
        ("DELETE", ["landscapes", "*", "releases", "*"]) => Do("release.deleted"),
        ("POST", ["landscapes", "*", "memories"]) => Do("memory.added"),
        ("PATCH", ["landscapes", "*", "memories", "*"]) | ("POST", ["landscapes", "*", "memories", "*", "confirm"]) => Do("memory.changed"),
        ("DELETE", ["landscapes", "*", "memories", "*"]) => Do("memory.deleted"),
        ("POST", ["landscapes", "*", "work-sessions"]) => Do("work.begun"),
        ("POST", ["landscapes", "*", "work-sessions", "*", "finish"]) | ("POST", ["landscapes", "*", "work", "*", "end"]) => Do("work.ended"),
        // that somebody is still there says nothing, and comes every few minutes
        ("POST", ["landscapes", "*", "work-sessions", "*", "beat"]) => Skip,
        ("POST", ["landscapes", "*", "briefing"]) => Look("landscape.read"),
        // a cluster tells of itself every few minutes
        ("PUT", ["landscapes", "*", "runs"]) => Look("runs.told"),
        ("DELETE", ["landscapes", "*", "runs", "*"]) => Do("runs.forgotten"),
        ("POST", ["landscapes", "*", "clusters"]) => Do("cluster.connected"),
        ("PATCH", ["landscapes", "*", "clusters", "*"]) => Do("cluster.changed"),
        ("DELETE", ["landscapes", "*", "clusters", "*"]) => Do("cluster.disconnected"),
        ("POST", ["landscapes", "*", "clusters", "*", "ask"]) | ("POST", ["landscapes", "*", "dashboards", "*", "ask"]) => Skip,
        ("PUT", ["landscapes", "*", "dashboards", "*", "tiles", "*", "secret"]) => Do("dashboard.secret-changed"),
        ("PUT", ["landscapes", "*", "dashboards", "*"]) => Do("dashboard.changed"),
        ("DELETE", ["landscapes", "*", "dashboards", "*"]) => Do("dashboard.deleted"),
        ("POST", ["landscapes", "*", "web-page"]) => Look("technology.page-asked"),
        ("POST", ["landscapes", "*", "release-hooks"]) => Do("release-hook.created"),
        ("PATCH", ["landscapes", "*", "release-hooks", "*"]) => Do("release-hook.changed"),
        ("DELETE", ["landscapes", "*", "release-hooks", "*"]) => Do("release-hook.deleted"),
        ("POST", ["landscapes", "*", "proposals" | "drafts", "*", "reviews"]) => Do("proposal.reviewed"),
        ("PATCH", ["landscapes", "*", "proposals", "*"]) | ("PATCH", ["landscapes", "*", "drafts", "*", "review"]) | (_, ["landscapes", "*", "proposals", "*", "reviewers", "*"]) => Do("proposal.review-asked"),
        ("PUT", ["landscapes", "*", "rules"]) => Do("landscape.rules-changed"),
        // what somebody hears of is their own business
        (_, ["landscapes", "*", "follows", ..]) => Skip,
        // it says who's asked about a text, and changes nothing
        ("POST", ["landscapes", "*", "connections", "*", "suggest-description"]) => Do("landscape.ai-asked"),
        ("GET", ["landscapes", "*", _, ..]) if api => Look("landscape.read"),
        ("GET", _) => Skip,
        (_, ["landscapes", "*", ..]) => Do("landscape.changed"),
        _ if get => Skip,
        _ => Do("other"),
    }
}

struct New<'a> {
    kind: &'a str,
    actor: Option<Id>,
    name: String,
    email: Option<String>,
    address: &'a str,
    how: &'a str,
    action: &'a str,
    landscape: Option<(Id, String)>,
    target: Option<(String, Id, String)>,
    outcome: &'a str,
    details: Map<String, Value>,
}

/// Writes one down, with the next number.
fn write(t: &Connection, organization: &str, n: New, time: i64) -> Result<()> {
    let seq: Option<i64> = t.prepare_cached("UPDATE organizations SET audited = audited + 1 WHERE id = ? RETURNING audited")?.query_row([organization], |r| r.get(0)).optional()?;
    // it was deleted just now, and its log with it
    let Some(seq) = seq else { return Ok(()) };
    let (landscape, landscape_name) = n.landscape.map(|l| (l.0, tidy(&l.1))).unzip();
    let (about, target, target_name) = n.target.map_or((None, None, None), |t| (Some(t.0), Some(t.1), Some(tidy(&t.2))));
    let mut details = serde_json::to_string(&clean(Value::Object(n.details)))?;
    if details.len() > MOST {
        details = json!({ "tooLong": true }).to_string();
    }
    t.prepare_cached("INSERT INTO audit (organization, seq, id, time, kind, actor, name, email, address, how, action, landscape, landscape_name, about, target, target_name, outcome, details)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)")?.execute(params![
        organization, seq, format!("aud_{}", new_id()), time, n.kind, n.actor, tidy(&n.name), n.email, n.address, n.how, n.action, landscape, landscape_name, about, target, target_name, n.outcome, details
    ])?;
    Ok(())
}

/// A text that somebody chose, without what looks like a key or a password in it.
fn tidy(s: &str) -> String {
    let s = without_secrets(&s.chars().filter(|c| !c.is_control()).collect::<String>());
    said_aloud(&s).chars().take(200).collect()
}

/// Leaves out what comes after a word like `password=`, which somebody could have put into the name of something.
fn said_aloud(s: &str) -> String {
    const WORDS: [&str; 7] = ["password", "passwd", "pwd", "secret", "token", "apikey", "api_key"];
    let mut out: Vec<String> = vec![];
    let mut next = false;
    for w in s.split(' ') {
        let low = w.to_ascii_lowercase();
        let at = w.find(['=', ':']).filter(|i| WORDS.iter().any(|x| low[..*i].ends_with(x)));
        out.push(match at {
            _ if std::mem::take(&mut next) && !w.is_empty() => "(left out)".into(),
            Some(i) if i + 1 < w.len() => format!("{}(left out)", &w[..=i]),
            Some(_) => {
                next = true;
                w.into()
            }
            None => w.into(),
        });
    }
    out.join(" ")
}

fn clean(v: Value) -> Value {
    match v {
        Value::String(s) => Value::String(tidy(&s)),
        Value::Array(l) => Value::Array(l.into_iter().take(50).map(clean).collect()),
        Value::Object(m) => Value::Object(m.into_iter().map(|(k, v)| (k, clean(v))).collect()),
        v => v,
    }
}

/// Who asks, as far as an organization is concerned.
fn who<'a>(t: &Connection, r: &'a Request, organization: &str) -> Result<New<'a>> {
    let mut n = New {
        kind: "server", actor: None, name: "The server".into(), email: None, address: &r.address, how: "server", action: "", landscape: None, target: None, outcome: "done", details: Map::new(),
    };
    if let Some(me) = r.me.get() {
        n.how = if me.by_cookie { "browser" } else { "app" };
        let here = t.prepare_cached("SELECT 1 FROM members WHERE organization = ? AND user = ?")?.query_row([organization, &me.user], |_| Ok(())).optional()?.is_some();
        if here {
            (n.kind, n.actor, n.name, n.email) = ("person", Some(me.user.clone()), me.name.clone(), Some(me.email.clone()));
        } else {
            // who that is isn't the organization's business
            (n.kind, n.name) = ("outsider", "Somebody who isn't a member".into());
        }
    } else if let Some(p) = r.program.get() {
        if p.organization != organization {
            (n.kind, n.how, n.name) = ("outsider", "api", "A program of somebody else".into());
            return Ok(n);
        }
        let found: Option<(String, bool)> = t.prepare_cached("SELECT u.name, k.person IS NOT NULL FROM keys k JOIN users u ON u.id = k.id WHERE k.id = ?")?.query_row([&p.id], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
        let (name, assistant) = found.unwrap_or_default();
        (n.kind, n.actor, n.name) = (if assistant { "assistant" } else { "program" }, Some(p.id.clone()), name);
        n.how = if assistant { "assistant" } else { "api" };
    } else if let Some(g) = r.guest.get() {
        (n.kind, n.how, n.name, n.email) = ("guest", "link", g.email.clone().unwrap_or("Somebody with a link".into()), g.email.clone());
    }
    Ok(n)
}

/// A change of a landscape, along with the change. Whoever asked for it is known by the request.
pub(crate) fn changed(t: &Connection, landscape: &str, user: Option<&str>, d: &Delta, name: &str) -> Result<()> {
    let organization: Id = t.query_row("SELECT organization FROM landscapes WHERE id = ?", [landscape], |r| r.get(0))?;
    let r = request::now().filter(|r| r.me.get().map(|m| &m.user).or(r.program.get().map(|p| &p.id)).is_some_and(|u| Some(u.as_str()) == user));
    let none = Request::default();
    let mut n = who(t, r.as_deref().unwrap_or(&none), &organization)?;
    if let Some(u) = user.filter(|_| r.is_none()) {
        // something that was asked for before, and took a while
        let q = "SELECT u.name, CASE WHEN k.id IS NULL THEN 'person' WHEN k.person IS NULL THEN 'program' ELSE 'assistant' END FROM users u LEFT JOIN keys k ON k.id = u.id WHERE u.id = ?";
        let (name, kind): (String, String) = t.query_row(q, [u], |r| Ok((r.get(0)?, r.get(1)?)))?;
        n.kind = match kind.as_str() { "person" => "person", "program" => "program", _ => "assistant" };
        (n.actor, n.name) = (Some(u.into()), name);
    }
    (n.action, n.landscape) = ("landscape.changed", Some((landscape.into(), name.into())));
    let around = request::now().and_then(|r| r.notes.lock().unwrap_or_else(|e| e.into_inner()).around.take());
    if let Some(why) = around.filter(|_| r.is_some()) {
        n.action = "landscape.changed-around-rules";
        n.details.insert("reason".into(), why.into());
    }
    n.details.insert("revision".into(), d.seq.into());
    let mut kinds: std::collections::BTreeMap<String, u64> = Default::default();
    d.changes.iter().for_each(|c| *kinds.entry(word(c.kind)).or_default() += 1);
    for (k, many) in [("version", d.versions.len()), ("draft", d.drafts.len())] {
        if many > 0 {
            kinds.insert(k.into(), many as u64);
        }
    }
    n.details.insert("changed".into(), json!(kinds));
    write(t, &organization, n, d.time)?;
    request::note(|n| n.written = true);
    Ok(())
}

/// What was noted beside a landscape or said of work on it, along with that, whichever way it came in: what's asked over MCP has one address for
/// everything. Only which one it was is told.
pub(crate) fn beside(t: &Connection, landscape: &str, action: &str, what: &str, id: &str, now: i64) -> Result<()> {
    let Some((organization, name)) = self::landscape(t, landscape)? else { return Ok(()) };
    let r = request::now();
    let none = Request::default();
    let mut n = who(t, r.as_deref().unwrap_or(&none), &organization)?;
    (n.action, n.landscape) = (action, Some((landscape.into(), name)));
    n.details.insert(what.into(), id.into());
    write(t, &organization, n, now)?;
    request::note(|n| n.written = true);
    Ok(())
}

/// Somebody is in an organization from now on.
pub(crate) fn joined(t: &Connection, organization: &str, user: &str, role: Role, by: Option<&str>, now: i64) -> Result<()> {
    let r = request::now();
    let none = Request::default();
    let mut n = who(t, r.as_deref().unwrap_or(&none), organization)?;
    let (name, email): (String, String) = t.query_row("SELECT name, email FROM users WHERE id = ?", [user], |r| Ok((r.get(0)?, r.get(1)?)))?;
    if by.is_none() && n.kind != "person" {
        // they came by themselves, and nobody knew them a moment ago
        (n.kind, n.actor, n.name, n.email, n.how) = ("person", Some(user.into()), name.clone(), Some(email), "browser");
    }
    (n.action, n.target) = ("member.joined", Some(("person".into(), user.into(), name)));
    n.details.insert("role".into(), json!(word(role)));
    write(t, organization, n, now)
}

/// The provider of an organization decided what somebody may do.
pub(crate) fn by_provider(t: &Connection, organization: &str, user: &str, was: Option<(Role, Access)>, is: (Role, Access), now: i64) -> Result<()> {
    let r = request::now();
    let none = Request::default();
    let mut n = who(t, r.as_deref().unwrap_or(&none), organization)?;
    let name: String = t.query_row("SELECT name FROM users WHERE id = ?", [user], |r| r.get(0))?;
    (n.kind, n.actor, n.name, n.email) = ("server", None, "Single sign-on".into(), None);
    (n.action, n.target) = ("member.changed", Some(("person".into(), user.into(), name)));
    n.details.insert("role".into(), json!(word(is.0)));
    n.details.insert("everywhere".into(), json!(word(is.1)));
    if let Some(w) = was {
        n.details.insert("was".into(), json!({ "role": word(w.0), "everywhere": word(w.1) }));
    }
    write(t, organization, n, now)
}

/// Something that the server did by itself.
pub(crate) fn by_server(t: &Connection, organization: &str, action: &str, details: Value, now: i64) -> Result<()> {
    let n = New {
        kind: "server", actor: None, name: "The server".into(), email: None, address: "", how: "server", action, landscape: None, target: None, outcome: "done",
        details: if let Value::Object(m) = details { m } else { Map::new() },
    };
    write(t, organization, n, now)
}

/// A copy from another organization is here from now on. Where it's from isn't told, as that can be somebody else's business.
pub(crate) fn arrived(t: &Connection, organization: &str, user: &str, landscape: &str, now: i64) -> Result<()> {
    let r = request::now();
    let none = Request::default();
    let mut n = who(t, r.as_deref().unwrap_or(&none), organization)?;
    let (name, email): (String, Option<String>) = t.query_row("SELECT name, NULLIF(email, '') FROM users WHERE id = ?", [user], |r| Ok((r.get(0)?, r.get(1)?)))?;
    if n.kind == "outsider" {
        // it was done with the key of the one, and with that of the other
        (n.kind, n.actor, n.name, n.email) = ("program", Some(user.into()), name, email);
    }
    let name: String = t.query_row("SELECT name FROM landscapes WHERE id = ?", [landscape], |r| r.get(0))?;
    (n.action, n.landscape) = ("landscape.created", Some((landscape.into(), name)));
    n.details.insert("copied".into(), json!(true));
    write(t, organization, n, now)
}

/// Somebody signed in. It's told to all organizations that they get into with it.
pub(crate) fn signed_in(t: &Connection, user: &str, only: Option<&str>, device: &str, now: i64) -> Result<()> {
    let r = request::now();
    let address = r.map(|r| r.address.clone()).unwrap_or_default();
    let (name, email, here): (String, String, bool) = t.query_row("SELECT name, email, issuer = ? FROM users WHERE id = ?", [crate::accounts::HERE, user], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
    let all: Vec<Id> = t.prepare_cached("SELECT organization FROM members WHERE user = ?1 AND (?2 IS NULL OR organization = ?2)")?.query_map(params![user, only], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    for o in all {
        let mut details = Map::from_iter([("device".into(), json!(device)), ("with".into(), json!(if only.is_some() { "single-sign-on" } else if here { "password" } else { "password-provider" }))]);
        if only.is_none() && crate::sso::is_required(t, &o)? {
            // either they get no further there, or they're the one who may without it
            details.insert("singleSignOnMissing".into(), json!(true));
        }
        let n = New {
            kind: "person", actor: Some(user.into()), name: name.clone(), email: Some(email.clone()), address: &address, how: if device.starts_with("Excalipanel") { "app" } else { "browser" }, action: "session.started",
            landscape: None, target: None, outcome: "done", details,
        };
        write(t, &o, n, now)?;
    }
    Ok(())
}

/// Somebody didn't get in by single sign-on. Gives the error on.
pub(crate) fn refused(s: &Service, organization: &str, email: &str, e: Error) -> Error {
    let address = request::now().map(|r| r.address.clone()).unwrap_or_default();
    let mail = Some(email.to_string()).filter(|e| !e.is_empty());
    // what a provider writes to whoever it refuses isn't signed, so anybody could have written it
    let told = e.to_string();
    let why = if told.starts_with(crate::saml::REFUSED) { "The identity provider said no.".to_string() } else { told };
    let n = New {
        kind: "outsider", actor: None, name: mail.clone().unwrap_or("Somebody".into()), email: mail, address: &address, how: "browser", action: "session.refused", landscape: None, target: None,
        outcome: "denied", details: Map::from_iter([("why".to_string(), json!(why))]),
    };
    if s.audited.is_new(format!("{organization} refused {address} {email}"), s.now())
        && let Err(e) = s.store.all(|t| write(t, organization, n, s.now()))
    {
        eprintln!("the log: {e}");
    }
    e
}

/// What was noted lately, so that looking at the same for a while doesn't fill the log.
#[derive(Default)]
pub struct Lately(Mutex<HashMap<String, i64>>);

impl Lately {
    fn is_new(&self, what: String, now: i64) -> bool {
        let mut all = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if all.len() > 50_000 {
            all.retain(|_, t| now - *t < SAME);
            if all.len() > 50_000 {
                all.clear();
            }
        }
        match all.get(&what) {
            Some(t) if (0..SAME).contains(&(now - t)) => false,
            _ => {
                all.insert(what, now);
                true
            }
        }
    }
}

/// The parts of an address that stand for something, by the word before them.
fn parts(pattern: &str, path: &str) -> Vec<(String, String)> {
    let (mut out, mut before) = (vec![], "");
    for (p, v) in pattern.split('/').zip(path.split('/')) {
        if p.starts_with('{') {
            out.push((before.to_string(), v.to_string()));
        } else {
            before = p;
        }
    }
    out
}

/// What something is called that a request is about, or was before it's gone.
fn called(t: &Connection, organization: &str, part: &str, id: &str) -> Result<Option<(&'static str, String)>> {
    let (kind, q) = match part {
        "members" => ("person", "SELECT u.name FROM members m JOIN users u ON u.id = m.user WHERE m.organization = ? AND m.user = ?"),
        "people" => ("person", "SELECT u.name FROM sso_people p JOIN users u ON u.id = p.user WHERE p.organization = ? AND p.user = ?"),
        "teams" => ("team", "SELECT name FROM teams WHERE organization = ? AND id = ?"),
        "keys" | "assistants" => ("key", "SELECT name FROM keys WHERE organization = ? AND id = ?"),
        "webhooks" => ("webhook", "SELECT name FROM hooks WHERE organization = ? AND id = ?"),
        "domains" => ("domain", "SELECT domain FROM domains WHERE organization = ? AND id = ?"),
        "technologies" => ("technology", "SELECT name FROM technologies WHERE organization = ? AND id = ?"),
        "invitations" => ("invitation", "SELECT email FROM invitations WHERE organization = ? AND id = ?"),
        "requests" => ("person", "SELECT u.name FROM join_requests j JOIN users u ON u.id = j.user WHERE j.organization = ? AND j.id = ?"),
        "releases" => ("release", "SELECT r.version FROM landscape_releases r JOIN landscapes l ON l.id = r.landscape WHERE l.organization = ? AND r.id = ?"),
        "clusters" => ("cluster", "SELECT c.name FROM clusters c JOIN landscapes l ON l.id = c.landscape WHERE l.organization = ? AND c.id = ?"),
        "release-hooks" => ("webhook", "SELECT h.name FROM release_hooks h JOIN landscapes l ON l.id = h.landscape WHERE l.organization = ? AND h.id = ?"),
        "boards" => ("board", "SELECT name FROM boards WHERE organization = ? AND id = ?"),
        "links" => ("link", "SELECT k.name FROM links k JOIN landscapes l ON l.id = k.landscape WHERE l.organization = ? AND k.id = ?"),
        _ => return Ok(None),
    };
    Ok(t.prepare_cached(q)?.query_row([organization, id], |r| r.get::<_, String>(0)).optional()?.map(|n| (kind, n)))
}

/// What of a request says what was asked for. Only what's known to be harmless is taken.
fn told(v: &Value) -> Map<String, Value> {
    const PLAIN: [&str; 33] = [
        "name", "role", "everywhere", "grants", "level", "days", "hours", "mode", "active", "events", "landscapes", "inside", "ends", "hosts", "accept", "settings", "emails", "to", "domain", "required",
        "recovery", "rules", "write", "organization", "what", "source", "color", "version", "status", "verdict", "ready", "team", "rhythm",
    ];
    let Value::Object(m) = v else { return Map::new() };
    let mut out = Map::new();
    for (k, v) in m.iter().filter(|x| !x.1.is_null()) {
        match k.as_str() {
            // that there's one is enough
            "password" => drop(out.insert(k.clone(), json!(v.as_str().is_some_and(|p| !p.is_empty())))),
            // there can be something secret behind the name of the server
            "url" => drop(v.as_str().and_then(crate::outside::origin).map(|o| out.insert("where".into(), json!(o)))),
            k if PLAIN.contains(&k) => drop(out.insert(k.into(), v.clone())),
            _ => {}
        }
    }
    out
}

/// Has each request be known to whatever answers it, and writes down what became of it.
pub async fn kept(State(s): State<App>, mut asked: Asked, next: Next) -> Response {
    let pattern = asked.extensions().get::<MatchedPath>().map(|m| m.as_str().to_string()).unwrap_or_default();
    let rule = rule(asked.method(), &pattern);
    let d = asked.extensions().get::<Arc<crate::doors::Door>>().cloned().unwrap_or_default();
    let r = Arc::new(Request { address: crate::viewer::line_of(d.ip), ip: d.ip, peer: d.peer, country: d.country.clone(), only: d.only.clone(), time: s.now(), ..Default::default() });
    if rule == Rule::Skip {
        return request::within(r, next.run(asked)).await;
    }
    let parts = parts(&pattern, asked.uri().path());
    let mut about = Map::new();
    let length = asked.headers().get(header::CONTENT_LENGTH).and_then(|l| l.to_str().ok()?.parse::<usize>().ok());
    let small = length.is_some_and(|l| l > 0 && l <= 64 << 10);
    if matches!(rule, Rule::Do(_)) && !small && (length.is_some_and(|l| l > 0) || asked.headers().contains_key(header::TRANSFER_ENCODING)) {
        // a file for example. What matters most is noted where it's done, whatever was sent
        about.insert("large".into(), json!(true));
    }
    if small && matches!(rule, Rule::Do(_)) {
        let (head, body) = asked.into_parts();
        // it isn't more than it says, or it's broken anyway
        let Ok(b) = axum::body::to_bytes(body, 64 << 10).await else { return Error::Bad("What was sent didn't arrive.".into()).into_response() };
        about = told(&serde_json::from_slice(&b).unwrap_or_default());
        asked = Asked::from_parts(head, Body::from(b));
    }
    // what's deleted has no name after it, and what's changed was something before
    let (t, p) = (s.clone(), parts.clone());
    let before = match rule {
        Rule::Do(_) => apart(move || before(&t.store.db(), &p)).await.unwrap_or_default(),
        _ => Before::default(),
    };
    // it goes on and is noted also if whoever asked doesn't wait for the answer
    let done = tokio::spawn(async move {
        let a = request::within(r.clone(), next.run(asked)).await;
        written(s, rule, pattern, parts, r, before, about, a).await
    });
    done.await.unwrap_or_else(|e| Error::Broken(format!("a task: {e}")).into_response())
}

/// Writes down what became of a request.
#[allow(clippy::too_many_arguments)]
async fn written(s: App, rule: Rule, pattern: String, mut parts: Vec<(String, String)>, r: Arc<Request>, before: Before, about: Map<String, Value>, mut a: Response) -> Response {
    if a.status() == StatusCode::CREATED && matches!(rule, Rule::Do(_)) {
        // what's new has an id only now. Nothing else of the answer is looked at, as there can be a secret in it
        let (head, body) = a.into_parts();
        let Ok(b) = axum::body::to_bytes(body, 64 << 20).await else { return Error::Broken("an answer that was cut off".into()).into_response() };
        let v: Value = serde_json::from_slice(&b).unwrap_or_default();
        let id = v["id"].as_str().or(v["link"]["id"].as_str());
        parts.extend(pattern.rsplit('/').find(|p| !p.starts_with('{')).zip(id).map(|(p, i)| (p.to_string(), i.to_string())));
        a = Response::from_parts(head, Body::from(b));
    }
    let status = a.status();
    let done = apart(move || {
        let again = (before.clone(), about.clone());
        let mut done = note(&s, &rule, &r, &parts, before, about, status);
        if matches!(done, Err(Error::Away(_))) {
            // better twice than not at all, if nobody heard whether it was kept
            done = note(&s, &rule, &r, &parts, again.0, again.1, status);
        }
        if let Err(e) = done {
            eprintln!("the log: {e}");
        }
        Ok(())
    }).await;
    drop(done);
    a
}

#[derive(Clone, Default)]
struct Before {
    organization: Option<Id>,
    landscape: Option<(Id, String)>,
    target: Option<(&'static str, Id, String)>,
    was: Option<Value>,
}

fn landscape(t: &Connection, id: &str) -> Result<Option<(Id, String)>> {
    Ok(t.prepare_cached("SELECT organization, name FROM landscapes WHERE id = ?")?.query_row([id], |r| Ok((r.get(0)?, r.get(1)?))).optional()?)
}

fn before(t: &Connection, parts: &[(String, String)]) -> Result<Before> {
    let mut b = Before::default();
    let get = |k: &str| parts.iter().find(|p| p.0 == k).map(|p| p.1.as_str());
    if let Some(l) = get("landscapes")
        && let Some((o, name)) = landscape(t, l)?
    {
        (b.organization, b.landscape) = (Some(o), Some((l.into(), name)));
    }
    if let Some(x) = get("boards") {
        let of: Option<(Id, Option<Id>)> = t.query_row("SELECT organization, landscape FROM boards WHERE id = ?", [x], |r| Ok((r.get(0)?, r.get(1)?))).optional()?;
        if let Some((o, l)) = of {
            b.landscape = l.map(|l| landscape(t, &l).map(|n| (l, n.map(|n| n.1).unwrap_or_default()))).transpose()?;
            b.organization = Some(o);
        }
    }
    if let Some(o) = get("organizations") {
        b.organization = Some(o.into());
    }
    let program = request::now().and_then(|r| r.program.get().map(|p| p.organization.clone()));
    b.organization = b.organization.take().or(program);
    if b.organization.is_none()
        && let Some(k) = get("assistants")
    {
        b.organization = t.query_row("SELECT organization FROM keys WHERE id = ?", [k], |r| r.get(0)).optional()?;
    }
    if let Some(o) = &b.organization {
        for (part, id) in parts.iter().rev() {
            if let Some((kind, name)) = called(t, o, part, id)? {
                b.target = Some((kind, id.clone(), name));
                break;
            }
        }
        if let Some(u) = get("members") {
            let q = "SELECT role, everywhere FROM members WHERE organization = ? AND user = ?";
            b.was = t.query_row(q, [o, u], |r| Ok(json!({ "role": r.get::<_, String>(0)?, "everywhere": r.get::<_, String>(1)? }))).optional()?;
        }
    }
    Ok(b)
}

fn note(s: &Service, rule: &Rule, r: &Request, parts: &[(String, String)], mut b: Before, mut details: Map<String, Value>, status: StatusCode) -> Result<()> {
    let notes = r.notes.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let (mut action, looks) = match rule {
        Rule::Skip => return Ok(()),
        Rule::Look(a) => (*a, true),
        Rule::Do(a) => (*a, false),
        Rule::Everywhere(a) => (*a, false),
    };
    let nobody = r.me.get().is_none() && r.program.get().is_none() && r.guest.get().is_none();
    let fine = !notes.denied && (status.is_success() || status.is_redirection());
    if fine && notes.written && !looks && matches!(action, "landscape.changed" | "comment.added" | "other") || nobody {
        // it's in there already, or there's nobody whom it could be about
        return Ok(());
    }
    if fine && action == "landscape.changed" && r.program.get().is_none() {
        // nothing had to be changed
        return Ok(());
    }
    if fine && !looks && matches!(action.split('.').next(), Some("memory" | "work")) {
        // these write down themselves what was done. Without that it was nothing, such as if there's one like it already
        return Ok(());
    }
    action = notes.action.unwrap_or(action);
    if action.is_empty() || looks && notes.written {
        return Ok(());
    }
    let outcome = match status.as_u16() {
        _ if fine => "done",
        401 | 403 | 404 => "denied",
        _ if notes.denied => "denied",
        _ => "failed",
    };
    if looks && outcome == "failed" {
        return Ok(());
    }
    s.store.all(|t| {
        if let Rule::Everywhere(_) = rule {
            let Some(me) = r.me.get().filter(|_| fine) else { return Ok(()) };
            let q = "SELECT m.organization FROM members m WHERE m.user = ?1 AND (?2 = 0 OR EXISTS (SELECT 1 FROM proofs p WHERE p.session = ?3 AND p.organization = m.organization))";
            let mut all: Vec<Id> = match &me.only {
                Some(o) => vec![o.clone()],
                None => t.prepare_cached(q)?.query_map(params![me.user, me.alone, me.session], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?,
            };
            // the proofs of a session that was ended are gone with it
            all.extend(notes.organization.clone().filter(|o| !all.contains(o)));
            for o in all {
                let mut n = who(t, r, &o)?;
                (n.action, n.details) = (action, notes.details.clone());
                write(t, &o, n, s.now())?;
            }
            return Ok(());
        }
        if b.target.is_none() || b.organization.is_none() {
            // what's only looked at isn't looked up before, and what's new couldn't be
            request::as_part_of(None, || -> Result<()> {
                b = before(t, parts)?;
                Ok(())
            })?;
        }
        if let Some(l) = &notes.landscape
            && let Some((o, name)) = landscape(t, l)?
        {
            (b.organization, b.landscape) = (Some(o), Some((l.clone(), name)));
        }
        let organization = notes.organization.clone().or(b.organization).or(r.program.get().map(|p| p.organization.clone()));
        let Some(organization) = organization else { return Ok(()) };
        let mut n = who(t, r, &organization)?;
        let target = notes.target.clone().or(b.target);
        if n.kind == "outsider" {
            // nobody puts words into the log of others
            details.clear();
        } else {
            details.extend(notes.details.clone());
        }
        if looks || outcome != "done" {
            let place = b.landscape.as_ref().map_or("", |l| l.0.as_str());
            let whom = n.actor.clone().or(n.email.clone()).unwrap_or(r.address.clone());
            let what = format!("{organization} {} {whom} {action} {place} {} {outcome}", n.kind, target.as_ref().map_or("", |t| t.1.as_str()));
            if !s.audited.is_new(what, s.now()) {
                return Ok(());
            }
        }
        if let Some(w) = b.was.filter(|w| *w != Value::Null && action == "member.changed") {
            details.insert("was".into(), w);
        }
        (n.action, n.outcome, n.details, n.landscape) = (action, outcome, details, b.landscape);
        n.target = target.map(|(k, i, name)| (k.to_string(), i, name));
        write(t, &organization, n, s.now())
    })
}

// ------------------------------------------------------------------------ for admins

/// Which of them.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Which {
    /// Such as `landscape` for all that's done with landscapes, or `landscape.changed` for only that.
    pub action: Option<String>,
    /// The id of somebody, or a kind of them, such as `guest`.
    pub actor: Option<String>,
    pub landscape: Option<Id>,
    pub outcome: Option<String>,
    /// From and until when.
    pub since: Option<i64>,
    pub until: Option<i64>,
    /// Only what's before this number.
    pub before: Option<i64>,
}

const FIELDS: &str = "seq, id, time, kind, actor, name, email, address, how, action, landscape, landscape_name, about, target, target_name, outcome, details, organization";

fn entry(r: &Row) -> rusqlite::Result<Entry> {
    let landscape: Option<Id> = r.get(10)?;
    let target: Option<Id> = r.get(13)?;
    let name = |i: usize| r.get::<_, Option<String>>(i).map(Option::unwrap_or_default);
    Ok(Entry {
        number: r.get(0)?, id: r.get(1)?, time: chrono::DateTime::from_timestamp_millis(r.get(2)?).unwrap_or_default().to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
        actor: Actor { kind: r.get(3)?, id: r.get(4)?, name: r.get(5)?, email: r.get(6)?, address: r.get(7)?, by: r.get(8)? },
        action: r.get(9)?, outcome: r.get(15)?, organization: r.get(17)?,
        landscape: match landscape { Some(id) => Some(Named { id, name: name(11)? }), None => None },
        target: match target { Some(id) => Some(Target { kind: name(12)?, id, name: name(14)? }), None => None },
        details: serde_json::from_str(&r.get::<_, String>(16)?).unwrap_or_default(),
    })
}

fn find(db: &Connection, organization: &str, w: &Which, most: usize) -> Result<Vec<Entry>> {
    let q = format!("SELECT {FIELDS} FROM audit WHERE organization = ?1 AND (?2 IS NULL OR action = ?2 OR substr(action, 1, length(?2) + 1) = ?2 || '.') AND (?3 IS NULL OR actor = ?3 OR kind = ?3)
        AND (?4 IS NULL OR landscape = ?4) AND (?5 IS NULL OR outcome = ?5) AND (?6 IS NULL OR time >= ?6) AND (?7 IS NULL OR time < ?7) AND (?8 IS NULL OR seq < ?8) ORDER BY seq DESC LIMIT ?9");
    let mut q = db.prepare_cached(&q)?;
    let all = q.query_map(params![organization, w.action, w.actor, w.landscape, w.outcome, w.since, w.until, w.before, most as i64], entry)?.collect::<rusqlite::Result<_>>()?;
    Ok(all)
}

/// Those after a number, in order.
pub(crate) fn after(db: &Connection, organization: &str, number: i64, most: usize) -> Result<Vec<Entry>> {
    let mut q = db.prepare_cached(&format!("SELECT {FIELDS} FROM audit WHERE organization = ? AND seq > ? ORDER BY seq LIMIT ?"))?;
    let all = q.query_map(params![organization, number, most as i64], entry)?.collect::<rusqlite::Result<_>>()?;
    Ok(all)
}

/// A cell of a table. A program that opens it doesn't take what somebody wrote for a formula.
fn cell(s: &str) -> String {
    let s = if s.starts_with(['=', '+', '-', '@', '\t', '\r']) { format!("'{s}") } else { s.to_string() };
    if s.contains(['"', ',', '\n', '\r', ';']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s }
}

const HEAD: &str = "number,time,id,who,kind,email,who id,from,by,action,outcome,landscape,landscape id,about,about id,kind of that,details\r\n";

fn line(e: &Entry) -> String {
    let (l, t) = (e.landscape.as_ref(), e.target.as_ref());
    let or = |s: Option<&String>| s.cloned().unwrap_or_default();
    let details = if e.details.is_empty() { String::new() } else { Value::Object(e.details.clone()).to_string() };
    let all = [
        e.number.to_string(), e.time.clone(), e.id.clone(), e.actor.name.clone(), e.actor.kind.clone(), or(e.actor.email.as_ref()), or(e.actor.id.as_ref()), e.actor.address.clone(), e.actor.by.clone(),
        e.action.clone(), e.outcome.clone(), or(l.map(|l| &l.name)), or(l.map(|l| &l.id)), or(t.map(|t| &t.name)), or(t.map(|t| &t.id)), or(t.map(|t| &t.kind)), details,
    ];
    all.map(|c| cell(&c)).join(",") + "\r\n"
}

impl Service {
    /// Only for people who are admins. A key could read all that everybody does.
    pub(crate) fn may_audit(&self, organization: &str, user: &str) -> Result<()> {
        let db = self.store.db();
        admin(&db, organization, user)?;
        people_only(&db, user, "Only a person can look at the log.")
    }

    pub fn audit(&self, organization: &str, user: &str, w: &Which, most: usize) -> Result<(Vec<Entry>, Option<i64>)> {
        self.may_audit(organization, user)?;
        let mut all = find(&self.store.db(), organization, w, most + 1)?;
        let more = all.len() > most;
        all.truncate(most);
        let next = all.last().map(|e| e.number).filter(|_| more);
        Ok((all, next))
    }

    /// Forgets what's older than an organization wants it to be. What's still to be sent on waits a while longer.
    pub fn forget_audit(&self) -> Result<usize> {
        let now = self.now();
        self.store.all(|t| {
            let all: Vec<Id> = t.prepare_cached("SELECT id FROM organizations")?.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
            let mut n = 0;
            for o in all {
                let before = now - i64::from(settings_of(t, &o)?.audit_days) * DAY;
                let q = "DELETE FROM audit WHERE organization = ?1 AND time < ?2 AND (time < ?3 OR seq <= COALESCE((SELECT at FROM audit_streams WHERE organization = ?1 AND active <> 0), seq))";
                n += t.prepare_cached(q)?.execute(params![o, before, before - WAITS * DAY])?;
            }
            Ok(n)
        })
    }
}

pub fn routes() -> Router<App> {
    Router::new().route("/organizations/{o}/audit", get(look)).route("/organizations/{o}/audit.csv", get(csv))
}

async fn look(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Query(w): Query<Which>) -> Result<Json<Value>> {
    let o = checked(&o)?;
    apart(move || {
        let (entries, next) = s.audit(&o, &me.user, &w, 50)?;
        let mut v = json!({ "entries": entries, "next": next });
        if w.before.is_none() {
            // what there is to choose from
            let db = s.store.db();
            let l = |q: &str| -> Result<Vec<String>> { Ok(db.prepare_cached(q)?.query_map([&o], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?) };
            v["actions"] = json!(l("SELECT DISTINCT action FROM audit WHERE organization = ? ORDER BY action")?);
            let mut q = db.prepare_cached("SELECT a.actor, a.name, a.kind FROM audit a JOIN (SELECT max(seq) AS last FROM audit WHERE organization = ?1 AND actor IS NOT NULL GROUP BY actor) x ON x.last = a.seq
                WHERE a.organization = ?1 ORDER BY a.name COLLATE NOCASE, a.actor LIMIT 1000")?;
            v["actors"] = q.query_map([&o], |r| Ok(json!({ "id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "kind": r.get::<_, String>(2)? })))?.collect::<rusqlite::Result<_>>()?;
            v["days"] = json!(settings_of(&db, &o)?.audit_days);
        }
        Ok(Json(v))
    }).await
}

/// All that fits, as a table. It's sent piece by piece, however long it is.
async fn csv(State(s): State<App>, Who(me): Who, Path(o): Path<String>, Query(mut w): Query<Which>) -> Result<Response> {
    let o = checked(&o)?;
    let (t, p, user) = (s.clone(), o.clone(), me.user.clone());
    let day = chrono::DateTime::from_timestamp_millis(s.now()).unwrap_or_default().format("%Y-%m-%d").to_string();
    apart(move || t.may_audit(&p, &user)).await?;
    let (send, get) = tokio::sync::mpsc::channel::<std::result::Result<Bytes, std::io::Error>>(4);
    tokio::spawn(async move {
        if send.send(Ok(Bytes::from_static(HEAD.as_bytes()))).await.is_err() {
            return;
        }
        loop {
            let (t, p, q) = (s.clone(), o.clone(), w.clone());
            let all = match apart(move || find(&t.store.db(), &p, &q, 1000)).await {
                Ok(a) => a,
                Err(e) => {
                    eprintln!("the log as a table: {e}");
                    // so that what came until now isn't taken for all of it
                    let _ = send.send(Err(std::io::Error::other("it broke off"))).await;
                    return;
                }
            };
            let Some(last) = all.last().map(|e| e.number) else { return };
            w.before = Some(last);
            if send.send(Ok(all.iter().map(line).collect::<String>().into())).await.is_err() {
                return;
            }
        }
    });
    let mut r = Response::new(Body::from_stream(tokio_stream::wrappers::ReceiverStream::new(get)));
    r.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static("text/csv; charset=utf-8"));
    r.headers_mut().insert(header::CONTENT_DISPOSITION, HeaderValue::try_from(format!("attachment; filename=\"audit-log-{day}.csv\"")).map_err(|e| Error::Broken(e.to_string()))?);
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells_are_never_formulas() {
        for (s, is) in [("=1+1", "'=1+1"), ("+1", "'+1"), ("-1", "'-1"), ("@a", "'@a"), ("a,b", "\"a,b\""), ("a\"b", "\"a\"\"b\""), ("Ann", "Ann"), ("=a,\"b\"", "\"'=a,\"\"b\"\"\"")] {
            assert_eq!(cell(s), is);
        }
    }

    #[test]
    fn secrets_in_names_are_left_out() {
        for (s, is) in [
            ("password=abc123 for Bob", "password=(left out) for Bob"), ("Token: abc123", "Token: (left out)"), ("DB_PASSWORD:x", "DB_PASSWORD:(left out)"), ("Password policy", "Password policy"), ("Ann <ann@example.com>", "Ann <ann@example.com>"),
        ] {
            assert_eq!(tidy(s), is);
        }
        assert!(!tidy("Key exk_abcdefghijklmnopqrstuvwxyz0123456789ABCDEFG").contains("abcdefghijkl"));
    }

    #[test]
    fn what_was_sent_is_only_told_as_far_as_its_harmless() {
        let v = json!({ "name": "A", "password": "hunter22", "url": "https://hooks.example.com/T0/secret", "key": "exk_1", "certificate": "MII", "metadata": "<x/>", "text": "what I said", "role": null });
        assert_eq!(Value::Object(told(&v)), json!({ "name": "A", "password": true, "where": "https://hooks.example.com" }));
    }
}
