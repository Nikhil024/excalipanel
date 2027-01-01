//! Webhooks: which there are, what they're told of, and what became of it.

use super::call::{Page, Paging};
use super::{Answer, Call, Operation, op};
use crate::error::{Error, Result, checked};
use crate::hooks::{Delivery, Event, FAMILIES, HookFields, HookInfo, NewHook, Rotation, Tried, Which};
use crate::keys::Level;
use axum::http::Method;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use excalidraw_rs::architecture::{Connection, Diagram, DiagramGroup, Domain, Flow, Id, Object, Tag, TagGroup, Technology};
use schemars::{JsonSchema, Schema, SchemaGenerator};
use serde::Serialize;
use serde_json::{Value, json};

/// A version, without the model in it.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct VersionRecord {
    id: Id,
    name: Option<String>,
    notes: Option<String>,
    /// Who kept it. Only if it's new.
    author: Option<String>,
}

/// Something that there are events of.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct Family {
    /// To be told of all of it.
    name: String,
    /// To be told of only one of them.
    events: Vec<String>,
}

/// A webhook with what signatures are checked with. It's told this once.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct WithSecret {
    #[serde(flatten)]
    webhook: HookInfo,
    /// Missing if it's the same request again, with an `Idempotency-Key`.
    #[serde(skip_serializing_if = "Option::is_none")]
    secret: Option<String>,
}

#[derive(Clone, Debug, Serialize, JsonSchema)]
struct Secret {
    /// Missing if it's the same request again, with an `Idempotency-Key`.
    #[serde(skip_serializing_if = "Option::is_none")]
    secret: Option<String>,
}

/// A proposal, without the model in it.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct ProposalRecord {
    id: Id,
    name: Option<String>,
    description: Option<String>,
    author: Option<String>,
    contributors: Option<Vec<String>>,
    /// Of the proposal, and not of the landscape.
    revision: Option<u64>,
    state: excalidraw_rs::architecture::review::ProposalState,
    /// How many approvals count, and how many there have to be.
    approvals: Option<usize>,
    needed: Option<usize>,
}

/// Something that was said about a proposal.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct ReviewRecord {
    id: Id,
    /// The id of the proposal, and what it's called.
    proposal: Id,
    name: String,
    user: Id,
    /// What they're called.
    by: String,
    verdict: excalidraw_rs::architecture::review::Verdict,
    text: String,
    /// Of the proposal that was looked at.
    revision: u64,
}

/// Something that was said about a diagram or what's on it.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct CommentRecord {
    id: Id,
    diagram: Id,
    object: Option<Id>,
    /// If it's about a proposal.
    proposal: Option<Id>,
    /// What the diagram or the object is called.
    about: String,
    category: excalidraw_rs::architecture::talk::Category,
    resolved: bool,
    /// How many there are, with the answers.
    messages: usize,
    /// `new`, `answered`, `edited`, `resolved`, `reopened` or `deleted`.
    what: String,
    /// What somebody wrote. Only if the webhook is to have that.
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
}

/// What somebody has to do about a comment. It has the id of that.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct TaskRecord {
    #[serde(flatten)]
    comment: CommentRecord,
    /// Whose it is, and what they're called.
    to: Option<Id>,
    name: String,
    /// Until when, as in 2027-01-31.
    day: Option<String>,
    done: bool,
}

/// An object with its name.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct NamedObject {
    id: Id,
    name: String,
}

/// Something that isn't as a rule wants it. It's told once it's so, and with `.deleted` once it isn't any more.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct ViolationRecord {
    /// The same for as long as it's about the same.
    id: String,
    rule: Id,
    /// What the rule is called, and why it's there.
    name: String,
    why: Option<String>,
    severity: excalidraw_rs::architecture::findings::Severity,
    text: String,
    objects: Vec<NamedObject>,
    /// `broken`, or with `.deleted` why it isn't told any more: `kept`, `left` as somebody said why it may be so, or `unchecked` as the rule is gone or off.
    what: String,
}

/// What's sent, for the part of the description that's about it.
pub(super) fn described(g: &mut SchemaGenerator) -> Value {
    let of: [fn(&mut SchemaGenerator) -> Schema; 17] = [
        |g| g.subschema_for::<Event<Object>>(), |g| g.subschema_for::<Event<Connection>>(), |g| g.subschema_for::<Event<Domain>>(), |g| g.subschema_for::<Event<Diagram>>(),
        |g| g.subschema_for::<Event<DiagramGroup>>(), |g| g.subschema_for::<Event<Flow>>(), |g| g.subschema_for::<Event<Tag>>(), |g| g.subschema_for::<Event<TagGroup>>(),
        |g| g.subschema_for::<Event<Technology>>(), |g| g.subschema_for::<Event<VersionRecord>>(),
        |g| g.subschema_for::<Event<ProposalRecord>>(), |g| g.subschema_for::<Event<ReviewRecord>>(), |g| g.subschema_for::<Event<excalidraw_rs::architecture::delivery::Release>>(),
        |g| g.subschema_for::<Event<excalidraw_rs::architecture::Decision>>(), |g| g.subschema_for::<Event<CommentRecord>>(), |g| g.subschema_for::<Event<TaskRecord>>(), |g| g.subschema_for::<Event<ViolationRecord>>(),
    ];
    let header = |name: &str, about: &str| json!({ "name": name, "in": "header", "required": true, "schema": { "type": "string" }, "description": about });
    FAMILIES.iter().zip(of).map(|(f, s)| {
        let schema = s(g).to_value();
        (f.to_string(), json!({ "post": {
            "summary": format!("Something of the kind {f} was created, changed or deleted"),
            "parameters": [
                header("webhook-id", "The id of the event. It stays the same if it's sent again."),
                header("webhook-timestamp", "When it's sent, in seconds since 1970."),
                header("webhook-signature", "What tells that it's from here, as in Standard Webhooks: v1, and HMAC-SHA-256 over id, time and body."),
            ],
            "requestBody": { "required": true, "content": { "application/json": { "schema": schema } } },
            "responses": { "2XX": { "description": "It arrived. Anything else is tried again." }, "410": { "description": "Nothing more is wanted. The webhook is turned off." } },
        } }))
    }).collect::<serde_json::Map<_, _>>().into()
}

fn list(c: &Call) -> Result<Answer> {
    let p: Paging = c.query()?;
    let limit = p.limit.unwrap_or(50);
    if !(1..=200).contains(&limit) {
        return Err(Error::Bad("The limit is from 1 to 200.".into()));
    }
    let bad = || Error::Bad("The cursor isn't one of a page before.".into());
    let before = p.cursor.map(|c| URL_SAFE_NO_PAD.decode(c).ok().and_then(|b| String::from_utf8(b).ok()).and_then(|n| n.parse().ok()).ok_or_else(bad)).transpose()?;
    let (items, next) = c.s.deliveries(&c.key.organization, &c.key.id, &c.query::<Which>()?, before, limit)?;
    Answer::json(Page { items, next: next.map(|n| URL_SAFE_NO_PAD.encode(n.to_string())) })
}

pub fn operations() -> Vec<Operation> {
    vec![
        op(Method::GET, "/webhooks", "webhooks.list", "Lists the webhooks of the organization by name").needs(Level::Admin).lists::<HookInfo>()
            .does(|c| c.page(c.s.hooks(&c.key.organization, &c.key.id)?.into_iter().map(|h| (super::call::by_name(&h.name, &h.id), h)))),
        op(Method::GET, "/webhooks/{webhook}", "webhooks.get", "Gives a webhook").needs(Level::Admin).gives::<HookInfo>()
            .does(|c| Answer::json(c.s.hook(&c.key.organization, &c.key.id, &c.id("webhook")?)?)),
        op(Method::POST, "/webhooks", "webhooks.create", "Adds a webhook, and gives its secret this once").needs(Level::Admin).hides().body::<NewHook>().gives::<WithSecret>()
            .does(|c| {
                let id = c.new_id();
                // it was made, and only the answer got lost
                if let Ok(webhook) = c.s.hook(&c.key.organization, &c.key.id, &id) {
                    return Answer::made(WithSecret { webhook, secret: None });
                }
                let (webhook, secret) = c.s.add_hook(&c.key.organization, &c.key.id, id, &c.body()?)?;
                // whoever asks again gets it without the secret, as that isn't kept
                Ok(Answer::once(Answer::made(WithSecret { webhook: webhook.clone(), secret: Some(secret) })?, Answer::made(WithSecret { webhook, secret: None })?))
            }),
        op(Method::PATCH, "/webhooks/{webhook}", "webhooks.update", "Changes a webhook, or turns it on or off").needs(Level::Admin).hides().body::<HookFields>().gives::<HookInfo>()
            .does(|c| Answer::json(c.s.change_hook(&c.key.organization, &c.key.id, &c.id("webhook")?, &c.body()?)?)),
        op(Method::DELETE, "/webhooks/{webhook}", "webhooks.delete", "Deletes a webhook with its history").needs(Level::Admin)
            .does(|c| c.s.delete_hook(&c.key.organization, &c.key.id, &c.id("webhook")?).map(|()| Answer::Nothing)),
        op(Method::POST, "/webhooks/{webhook}/secret", "webhooks.secret", "Gives a webhook another secret").needs(Level::Admin).body::<Rotation>().gives::<Secret>()
            .does(|c| {
                let secret = c.s.change_hook_secret(&c.key.organization, &c.key.id, &c.id("webhook")?, c.body::<Rotation>()?.hours, &c.new_id())?;
                Ok(Answer::once(Answer::json(Secret { secret })?, Answer::json(Secret { secret: None })?))
            }),
        op(Method::POST, "/webhooks/{webhook}/test", "webhooks.test", "Sends a test there at once, and tells what came of it").needs(Level::Admin).gives::<Tried>()
            .does(|c| Answer::json(c.s.try_hook(&c.key.organization, &c.key.id, &c.id("webhook")?)?)),
        op(Method::GET, "/webhook-events", "webhookEvents.list", "Lists what was sent in the last 30 days, the last first").like(&["organizations/webhook-events/list"]).needs(Level::Admin)
            .query::<Which>().lists::<Delivery>().does(list),
        op(Method::POST, "/webhooks/{webhook}/events/{event}/resend", "webhookEvents.resend", "Sends an event again, with the same id").needs(Level::Admin)
            .does(|c| c.s.send_again(&c.key.organization, &c.key.id, &c.id("webhook")?, &checked(c.word("event")?)?).map(|()| Answer::Nothing)),
        op(Method::GET, "/webhook-events/types", "webhookEvents.types", "Lists what a webhook can be told of")
            .like(&[
                "webhook-events/on-diagram", "webhook-events/on-diagram-group", "webhook-events/on-flow", "webhook-events/on-model-connection", "webhook-events/on-model-object", "webhook-events/on-tag",
                "webhook-events/on-tag-group",
            ])
            .needs(Level::Admin).gives::<Vec<Family>>()
            .does(|_| Answer::json(FAMILIES.map(|f| Family { name: f.into(), events: crate::hooks::happens(f).iter().map(|h| format!("{f}.{h}")).collect() }))),
    ]
}
