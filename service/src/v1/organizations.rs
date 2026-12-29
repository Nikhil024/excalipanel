//! The organization of a key, its landscapes, its members, and invitations. Whatever may be done is decided where the pages of the
//! organization ask as well. What a key can't do though an admin can is in `docs/architecture/api-people.md`.

use super::call::{by_name, by_time};
use super::{Answer, Call, Operation, op};
use crate::copies::{Both, Copying};
use crate::error::{Error, Result, checked};
use crate::invites::{Grants, Invitation, Invited, NewInvitations, Person};
use crate::keys::{Level, Meter};
use crate::orgs::{LandscapeInfo, Organization};
use crate::policy::{Access, Right, Role};
use axum::http::Method;
use excalidraw_rs::architecture::{Command, Id, Kind};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

/// The key of the organization that something is copied to. A key only ever has to do with one organization, so it takes two.
pub const TO_KEY: &str = "x-excalipanel-to-key";

/// Which decisions of the organization to change. Those that are left out stay.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct SettingsFields {
    /// `curved`, `straight` or `orthogonal`.
    line: Option<String>,
    editors_invite: Option<bool>,
    links: Option<bool>,
    editors_share: Option<bool>,
    ai: Option<bool>,
    ai_models: Option<Vec<String>>,
    /// Only a person changes this.
    integrations: Option<bool>,
    /// Only a person changes this.
    assistants: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct OrganizationFields {
    name: Option<String>,
    settings: Option<SettingsFields>,
}

/// A landscape, without what's in it.
#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct LandscapeSummary {
    id: Id,
    organization: Id,
    name: String,
    /// That of its last change.
    revision: u64,
    created: i64,
    changed: i64,
}

impl From<LandscapeInfo> for LandscapeSummary {
    fn from(l: LandscapeInfo) -> Self {
        LandscapeSummary { id: l.id, organization: l.organization, name: l.name, revision: l.seq, created: l.created, changed: l.changed }
    }
}

/// A landscape with what's written about it.
#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct LandscapeDetails {
    #[serde(flatten)]
    summary: LandscapeSummary,
    description: String,
    /// The domain that's shown first.
    #[serde(skip_serializing_if = "Option::is_none")]
    default_domain: Option<Id>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct Search {
    /// Words in the name.
    text: Option<String>,
}

/// An empty one with a name, or one with what's in a project.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NewLandscape {
    /// Needed without a project. With one, it's called this instead of what's in there.
    name: Option<String>,
    /// What's in a file of the app (`.excalipanel`), with its images.
    project: Option<Value>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(dead_code)]
struct LandscapeFields {
    name: Option<String>,
    description: Option<String>,
    default_domain: Option<Id>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Duplicating {
    /// Without it, it's called the same with `copy` behind it.
    name: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CopyingTo {
    /// The organization that it's copied to. It has to be the one of the key in `X-Excalipanel-To-Key`.
    organization: Id,
    /// Without it, it's called the same.
    name: Option<String>,
}

/// What a copy would be.
#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct CopyPreview {
    name: String,
    /// Send it as `Expected-Revision` to copy exactly this.
    revision: u64,
    /// What the other organization is called.
    organization: String,
    /// How many of each kind there would be in it.
    has: BTreeMap<String, usize>,
    /// What would stay behind, and how much of it.
    left_out: BTreeMap<String, usize>,
    /// How many people of the other organization would see it at once.
    seen_by: usize,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichMembers {
    /// Letters in the name, or for a key of an admin in the mail address.
    text: Option<String>,
    role: Option<Role>,
}

/// What to change of what a member may do. What's left out stays.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct MemberFields {
    /// `viewer` or `editor`. Only people make admins.
    role: Option<Role>,
    /// For landscapes without a grant of their own, also for those that come later.
    everywhere: Option<Access>,
    /// By landscape. Null takes a grant away, so that `everywhere` counts again.
    #[serde(default)]
    grants: HashMap<Id, Option<Access>>,
}

#[derive(Clone, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Inviting {
    /// Up to 50 mail addresses.
    emails: Vec<String>,
    /// `viewer` or `editor`. Only people make admins.
    role: Role,
    /// For all landscapes, also those that come later. If nothing is said, `none`, so only those in `grants`.
    #[serde(default = "nothing")]
    everywhere: Access,
    /// By landscape.
    #[serde(default)]
    grants: Grants,
}

fn nothing() -> Access {
    Access::None
}

/// What came of inviting each address.
#[derive(Clone, Debug, Serialize, JsonSchema)]
struct AllInvited {
    items: Vec<Invited>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum InvitationState {
    Pending,
    Expired,
    Used,
    Revoked,
}

#[derive(Clone, Debug, Default, Deserialize, JsonSchema)]
struct WhichInvitations {
    state: Option<InvitationState>,
}

/// The organization in the address. For a key there's only its own.
fn organization(c: &Call) -> Result<Id> {
    let o = c.id("organization")?;
    if o == c.key.organization { Ok(o) } else { Err(Error::NotFound) }
}

fn details(c: &Call, id: &str) -> Result<(LandscapeDetails, u64)> {
    let summary: LandscapeSummary = c.s.landscape_info(id, &c.key.id)?.into();
    c.look(id, |p| {
        let l = &p.model.landscape;
        Ok(LandscapeDetails { summary, description: l.description.clone(), default_domain: l.default_domain.clone() })
    })
}

/// One that was just made.
fn made(c: &Call, id: &str) -> Result<Answer> {
    let (l, r) = details(c, id)?;
    Ok(Answer::made(l)?.of_revision(r))
}

fn member(c: &Call, organization: &str, user: &str) -> Result<Person> {
    c.s.people(organization, &c.key.id, "")?.into_iter().find(|p| p.user == user).ok_or(Error::NotFound)
}

/// The second key, for the organization that something is copied to. What goes wrong with it doesn't look like something with the first one.
fn copying(c: &Call) -> Result<(Id, Copying)> {
    let to: CopyingTo = c.body()?;
    let token = c.header(TO_KEY).ok_or_else(|| Error::Bad("It needs a key of the other organization too, in the header X-Excalipanel-To-Key.".into()))?;
    let key = c.s.key(token).map_err(|e| if e == Error::SignIn { Error::NotAllowed("The key for the other organization doesn't work, or not any more.".into()) } else { e })?;
    if !c.s.count(&key, Meter::Import).fine {
        return Err(Error::TooMany);
    }
    if key.organization != to.organization {
        return Err(Error::NotAllowed("The key in X-Excalipanel-To-Key isn't one of the organization that this is to go to.".into()));
    }
    if key.level != Level::Admin {
        return Err(Error::NotAllowed("The key for the other organization has to be one for admins.".into()));
    }
    Ok((key.id, Copying { to: to.organization, request: c.new_id(), name: to.name, seq: c.expected()? }))
}

pub fn operations() -> Vec<Operation> {
    vec![
        // --------------------------------------------------------------- organizations
        op(Method::GET, "/organizations", "organizations.list", "Lists the organization of the key, which is the only one").like(&["organizations/list"]).lists::<Organization>()
            .does(|c| c.page(c.s.organizations(&c.key.id)?.into_iter().map(|o| (by_name(&o.name, &o.id), o)))),
        op(Method::GET, "/organizations/{organization}", "organizations.get", "Gives the organization, with what it decided").like(&["organizations/get"]).gives::<Organization>()
            .does(|c| Answer::json(c.s.organization(&organization(c)?, &c.key.id)?)),
        op(Method::PATCH, "/organizations/{organization}", "organizations.update", "Changes the name of the organization, or its settings one by one").like(&["organizations/update"])
            .needs(Level::Admin).body::<OrganizationFields>().gives::<Organization>()
            .does(|c| {
                let (o, n) = (organization(c)?, c.body::<OrganizationFields>()?);
                let settings = c.body::<Value>()?["settings"].as_object().cloned().unwrap_or_default();
                Answer::json(c.s.change_organization(&o, &c.key.id, n.name.as_deref(), &settings)?)
            }),
        // --------------------------------------------------------------- landscapes
        op(Method::GET, "/landscapes", "landscapes.list", "Lists the landscapes that the key is for, by name").like(&["organizations/landscapes/list"]).query::<Search>().lists::<LandscapeSummary>()
            .does(|c| {
                let wanted = excalidraw_rs::architecture::plain_name(&c.query::<Search>()?.text.unwrap_or_default());
                let all = c.s.landscapes(&c.key.organization, &c.key.id)?;
                let all = all.into_iter().filter(|l| excalidraw_rs::architecture::plain_name(&l.name).contains(&wanted));
                c.page(all.map(|l| (by_name(&l.name, &l.id), LandscapeSummary::from(l))))
            }),
        op(Method::POST, "/landscapes", "landscapes.create", "Adds a landscape: an empty one, or with what's in a project").like(&["organizations/landscapes/create"])
            .needs(Level::Admin).counts_as(Meter::Import).body::<NewLandscape>().gives::<LandscapeDetails>()
            .most(64).does(|c| {
                let n: NewLandscape = c.body()?;
                made(c, &c.s.new_landscape(&c.key.organization, &c.key.id, &c.new_id(), n.name.as_deref(), n.project)?)
            }),
        op(Method::GET, "/landscapes/{landscape}", "landscapes.get", "Gives a landscape, without what's in it").like(&["landscapes/get"]).gives::<LandscapeDetails>()
            .does(|c| {
                let (l, r) = details(c, &c.id("landscape")?)?;
                Ok(Answer::json(l)?.of_revision(r))
            }),
        op(Method::PATCH, "/landscapes/{landscape}", "landscapes.update", "Changes the name or the description of a landscape").like(&["landscapes/update"]).body::<LandscapeFields>().gives::<LandscapeDetails>()
            .does(|c| {
                let (l, fields) = (c.id("landscape")?, c.fields::<LandscapeFields>()?);
                c.change(&l, "Change the landscape", |m| Ok(vec![Command::Patch { kind: Kind::Landscape, id: m.landscape.id.clone(), fields }]))?;
                let (l, r) = details(c, &l)?;
                Ok(Answer::json(l)?.of_revision(r))
            }),
        op(Method::DELETE, "/landscapes/{landscape}", "landscapes.delete", "Takes a landscape away from everybody").like(&["landscapes/delete"]).needs(Level::Admin)
            .does(|c| {
                let l = c.id("landscape")?;
                c.may(&l, Right::Manage)?;
                if c.expected()?.is_some_and(|r| c.s.store.seq(&l).is_ok_and(|now| now != r)) {
                    return Err(Error::Conflict("The landscape was changed since you looked.".into()));
                }
                c.s.delete_landscape(&l, &c.key.id)?;
                Ok(Answer::Nothing)
            }),
        op(Method::POST, "/landscapes/{landscape}/duplicate", "landscapes.duplicate", "Makes another landscape in the same organization with all that's in this one now").like(&["landscapes/duplicate"])
            .needs(Level::Admin).counts_as(Meter::Import).body::<Duplicating>().gives::<LandscapeDetails>()
            .does(|c| {
                let (l, n) = (c.id("landscape")?, c.body::<Duplicating>()?);
                made(c, &c.s.duplicate_landscape(&l, &c.key.id, &c.new_id(), n.name.as_deref(), c.expected()?)?)
            }),
        op(Method::POST, "/landscapes/{landscape}/copy", "landscapes.copy", "Copies a landscape to another organization, for which it needs a key too").like(&["landscapes/copy"])
            .needs(Level::Admin).counts_as(Meter::Import).header("X-Excalipanel-To-Key", WHAT_TO_KEY).body::<CopyingTo>().gives::<LandscapeSummary>()
            .does(|c| {
                let l = c.id("landscape")?;
                c.may(&l, Right::Manage)?;
                let (there, to) = copying(c)?;
                let id = c.s.copy_landscape(&l, Both { here: &c.key.id, there: &there }, &to)?;
                let made: LandscapeSummary = c.s.landscape_info(&id, &there)?.into();
                let r = made.revision;
                Ok(Answer::made(made)?.of_revision(r))
            }),
        op(Method::POST, "/landscapes/{landscape}/copy/preview", "landscapes.previewCopy", "Tells what a copy to another organization would have, and what would stay behind")
            .needs(Level::Admin).counts_as(Meter::Import).header("X-Excalipanel-To-Key", WHAT_TO_KEY).body::<CopyingTo>().gives::<CopyPreview>()
            .does(|c| {
                let l = c.id("landscape")?;
                c.may(&l, Right::Manage)?;
                let (there, to) = copying(c)?;
                let p = c.s.preview_copy(&l, Both { here: &c.key.id, there: &there }, &to)?;
                let named = |m: BTreeMap<&'static str, usize>| m.into_iter().map(|(k, n)| (k.to_string(), n)).collect();
                Ok(Answer::json(CopyPreview { name: p.name, revision: p.seq, organization: p.organization, has: named(p.has), left_out: named(p.left_out), seen_by: p.seen_by })?.of_revision(p.seq))
            }),
        // --------------------------------------------------------------- members
        op(Method::GET, "/organizations/{organization}/members", "members.list", "Lists the people of the organization by name. Only a key for admins sees their addresses and what they were given")
            .like(&["organizations/users/list"]).query::<WhichMembers>().lists::<Person>()
            .does(|c| {
                let (o, w) = (organization(c)?, c.query::<WhichMembers>()?);
                let all = c.s.people(&o, &c.key.id, w.text.as_deref().unwrap_or_default())?;
                c.page(all.into_iter().filter(|p| w.role.is_none_or(|r| p.role == r)).map(|p| (by_name(&p.name, &p.user), p)))
            }),
        op(Method::GET, "/organizations/{organization}/members/{member}", "members.get", "Gives somebody of the organization").gives::<Person>()
            .does(|c| Answer::json(member(c, &organization(c)?, &c.id("member")?)?)),
        op(Method::PATCH, "/organizations/{organization}/members/{member}", "members.update", "Changes what somebody may do. Admins are only made and changed by people").like(&["organizations/users/update"])
            .needs(Level::Admin).body::<MemberFields>().gives::<Person>()
            .does(|c| {
                let (o, u, n) = (organization(c)?, c.id("member")?, c.body::<MemberFields>()?);
                n.grants.keys().try_for_each(|l| checked(l).map(drop))?;
                c.s.change_member(&o, &c.key.id, &u, n.role, n.everywhere, &n.grants.into_iter().collect::<Vec<_>>())?;
                Answer::json(member(c, &o, &u)?)
            }),
        op(Method::DELETE, "/organizations/{organization}/members/{member}", "members.delete", "Takes somebody out of the organization, unless they're an admin").like(&["organizations/users/delete"]).needs(Level::Admin)
            .does(|c| {
                c.s.remove_member(&organization(c)?, &c.key.id, &c.id("member")?)?;
                Ok(Answer::Nothing)
            }),
        // --------------------------------------------------------------- invitations
        op(Method::GET, "/organizations/{organization}/invitations", "invitations.list", "Lists invitations, the newest first").like(&["organizations/users/invites/list"])
            .needs(Level::Admin).query::<WhichInvitations>().lists::<Invitation>()
            .does(|c| {
                let (o, w) = (organization(c)?, c.query::<WhichInvitations>()?);
                let state = w.state.map(|s| match s {
                    InvitationState::Pending => "pending",
                    InvitationState::Expired => "expired",
                    InvitationState::Used => "used",
                    InvitationState::Revoked => "revoked",
                });
                c.page_back(c.s.invitations(&o, &c.key.id)?.into_iter().filter(|i| state.is_none_or(|s| i.state == s)).map(|i| (by_time(i.created, &i.id), i)))
            }),
        op(Method::POST, "/organizations/{organization}/invitations", "invitations.create", "Invites people by mail. If the server sends none, the answer has the address of each invitation, this once")
            .like(&["organizations/users/invites/create"]).needs(Level::Admin).body::<Inviting>().gives::<AllInvited>()
            .does(|c| {
                let (o, n) = (organization(c)?, c.body::<Inviting>()?);
                let items = c.s.invite(&o, &c.key.id, &NewInvitations { emails: n.emails, role: n.role, everywhere: n.everywhere, grants: n.grants })?;
                let without = items.iter().map(|i| Invited { address: None, ..i.clone() }).collect();
                Ok(Answer::once(Answer::made(AllInvited { items })?, Answer::made(AllInvited { items: without })?))
            }),
        op(Method::DELETE, "/organizations/{organization}/invitations/{invitation}", "invitations.revoke", "Withdraws an invitation that nobody accepted yet").like(&["organizations/users/invites/revoke"]).needs(Level::Admin)
            .does(|c| {
                c.s.revoke_invitation(&organization(c)?, &c.key.id, &c.id("invitation")?)?;
                Ok(Answer::Nothing)
            }),
    ]
}

const WHAT_TO_KEY: &str = "A key for admins of the organization that it's copied to, as it is. It's only looked at for this request, and kept nowhere.";
