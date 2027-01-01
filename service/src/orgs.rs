//! Organizations, who's in them, and what they've been given. Every question about rights ends up at `caller`.

use crate::error::{Error, Result};
use crate::keys::people_only;
use crate::policy::{self, Access, Right, Role};
use crate::sql::{Connection, OptionalExtension, params};
use crate::{Service, new_id, request};
use excalidraw_rs::architecture::{Id, Project};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::collections::BTreeSet;
use std::sync::Arc;

/// What an organization has decided for itself. What's missing is as it is by default.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// How new lines are drawn: `curved`, `straight` or `orthogonal`.
    pub line: String,
    /// Whether editors may invite people. Admins always do.
    pub editors_invite: bool,
    /// Whether there can be links to landscapes at all, and whether editors make them.
    pub links: bool,
    pub editors_share: bool,
    /// Whether AI may be used on landscapes of the organization.
    pub ai: bool,
    /// Only these models of AI, if there are any in here.
    pub ai_models: Vec<String>,
    /// Whether apps get at it with keys of their own.
    pub integrations: bool,
    /// What assistants may do in the name of whoever lets them in: `off`, `read` or `write`.
    pub assistants: String,
    /// Whether whoever has a link also has to say who they are, by the single sign-on of the organization.
    pub links_sso: bool,
    /// People with an address at one of these may use links then, besides those at the domains of the organization.
    pub guest_domains: Vec<String>,
    /// For how many days it's kept who did what.
    pub audit_days: u32,
    /// Whether people who want to can look back at a year.
    pub recap: bool,
}

impl Default for Settings {
    fn default() -> Self {
        // what gives something away has to be turned on
        Settings { line: "curved".into(), editors_invite: false, links: false, editors_share: false, ai: false, ai_models: vec![], integrations: false, assistants: "off".into(), links_sso: false, guest_domains: vec![], audit_days: 90, recap: false }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct Organization {
    pub id: Id,
    pub name: String,
    pub settings: Settings,
    /// Of whoever asks.
    pub role: Role,
    /// Where they have to sign in before they can do anything there, if that's so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(skip)]
    pub sign_in: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LandscapeInfo {
    pub id: Id,
    pub organization: Id,
    pub name: String,
    /// What whoever asks may do with it.
    pub access: Access,
    pub role: Role,
    pub seq: u64,
    pub created: i64,
    pub changed: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Member {
    pub user: Id,
    pub name: String,
    /// Only for admins.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    pub role: Role,
    /// For landscapes without a grant of their own, also for those that come later. This and the last one are only for admins as well.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub everywhere: Option<Access>,
    pub joined: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen: Option<i64>,
}

/// Somebody, as far as one landscape is concerned.
#[derive(Clone, Debug, PartialEq)]
pub struct Caller {
    pub user: Id,
    /// As they're called now. What they do is noted under it.
    pub name: String,
    pub organization: Id,
    pub role: Role,
    /// Already with what the role makes of it.
    pub access: Access,
    pub teams: BTreeSet<Id>,
    pub settings: Settings,
    /// Nobody pays for the organization any more, so nothing can be changed.
    pub over: bool,
}

impl Caller {
    pub fn may(&self, r: Right) -> bool {
        if self.over && matches!(r, Right::Change | Right::Replace | Right::Share) {
            return false;
        }
        policy::may(self.role, self.access, r, self.settings.links && self.settings.editors_share)
    }

    pub fn check(&self, r: Right) -> Result<()> {
        if self.may(r) {
            return Ok(());
        }
        if self.over && self.access != Access::None {
            return Err(Error::NotAllowed(crate::plans::OVER.into()));
        }
        Err(Error::NotAllowed(match r {
            Right::Browse => return Err(Error::NotFound),
            Right::Change => "You can look at this landscape, but not change it.",
            Right::Comment => "You can't comment here.",
            Right::Export => "You can't export this.",
            Right::Share => "You can't make links to this.",
            Right::Replace => "Only an admin can do this with the whole landscape.",
            Right::Manage => "Only an admin can do this.",
        }.into()))
    }
}

/// A key never decides who decides. Else one that got to the wrong people could make an admin who stays, or keep all others out.
pub(crate) const ABOUT_ADMINS: &str = "Only a person can make somebody an admin, or change or remove one.";

/// Words are kept as they're in JSON.
pub(crate) fn word<T: Serialize>(v: T) -> String {
    serde_json::to_value(v).ok().and_then(|v| v.as_str().map(Into::into)).unwrap_or_default()
}

pub(crate) fn read<T: DeserializeOwned>(s: String) -> rusqlite::Result<T> {
    serde_json::from_value(serde_json::Value::String(s)).map_err(|e| rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e)))
}

pub(crate) fn settings_of(db: &Connection, organization: &str) -> Result<Settings> {
    let s: String = db.query_row("SELECT settings FROM organizations WHERE id = ?", [organization], |r| r.get(0)).optional()?.ok_or(Error::NotFound)?;
    Ok(serde_json::from_str(&s)?)
}

/// The role of somebody in an organization, or of a key. If they aren't in it, it's as if it weren't there.
pub fn role(db: &Connection, organization: &str, user: &str) -> Result<Role> {
    match member_role(db, organization, user) {
        Err(Error::NotFound) => crate::keys::role(db, organization, user),
        r => r,
    }
}

pub(crate) fn member_role(db: &Connection, organization: &str, user: &str) -> Result<Role> {
    let r = db.query_row("SELECT role FROM members WHERE organization = ? AND user = ?", params![organization, user], |r| read::<Role>(r.get(0)?)).optional()?;
    let r = r.ok_or(Error::NotFound)?;
    crate::sso::fits(db, organization, user)?;
    Ok(r)
}

pub fn admin(db: &Connection, organization: &str, user: &str) -> Result<()> {
    match role(db, organization, user)? {
        Role::Admin => Ok(()),
        _ => Err(Error::NotAllowed("Only an admin can do this.".into())),
    }
}

/// What somebody may do with a landscape, or a key. If that's nothing, it's as if it weren't there.
pub fn caller(db: &Connection, landscape: &str, user: &str) -> Result<Caller> {
    match member(db, landscape, user) {
        Err(Error::NotFound) => crate::keys::caller(db, landscape, user),
        r => r,
    }
}

pub(crate) fn member(db: &Connection, landscape: &str, user: &str) -> Result<Caller> {
    let q = "SELECT l.organization, m.role, m.everywhere, g.access, u.name FROM landscapes l
        JOIN members m ON m.organization = l.organization AND m.user = ?2
        JOIN users u ON u.id = m.user
        LEFT JOIN grants g ON g.landscape = l.id AND g.user = m.user
        WHERE l.id = ?1 AND l.deleted IS NULL";
    let found = db.query_row(q, params![landscape, user], |r| {
        let given: Option<String> = r.get(3)?;
        Ok((r.get::<_, String>(0)?, read::<Role>(r.get(1)?)?, read::<Access>(match given {
            Some(g) => g,
            None => r.get(2)?,
        })?, r.get::<_, String>(4)?))
    });
    let (organization, role, given, name) = found.optional()?.ok_or(Error::NotFound)?;
    in_there(db, organization, user, name, role, policy::most(given, [crate::team_access::by_teams(db, landscape, user)?]))
}

/// Somebody in an organization, as far as one thing in it is concerned, for which they were given something. If that's nothing, it's as if it weren't
/// there.
pub(crate) fn in_there(db: &Connection, organization: Id, user: &str, name: String, role: Role, given: Access) -> Result<Caller> {
    let access = policy::access(role, given);
    if access == Access::None {
        return Err(Error::NotFound);
    }
    crate::sso::fits(db, &organization, user)?;
    let mut q = db.prepare_cached("SELECT t.team FROM team_members t JOIN teams x ON x.id = t.team WHERE t.user = ? AND x.organization = ? ORDER BY t.team")?;
    let teams = q.query_map(params![user, organization], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    let settings = settings_of(db, &organization)?;
    let over = crate::plans::is_over(db, &organization, request::now().map_or(0, |r| r.time))?;
    // so that whoever has it open is told that it can only be looked at
    let access = if over { access.min(Access::View) } else { access };
    Ok(Caller { user: user.into(), name, organization, role, access, teams, settings, over })
}

pub(crate) fn named(name: &str) -> Result<String> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    match name.chars().count() {
        0 => Err(Error::Bad("It needs a name.".into())),
        n if n > 120 => Err(Error::Bad("The name is too long.".into())),
        _ => Ok(name),
    }
}

impl Service {
    pub fn organizations(&self, user: &str) -> Result<Vec<Organization>> {
        let db = self.store.db();
        let mut q = db.prepare_cached("SELECT o.id, o.name, o.settings, m.role FROM organizations o JOIN members m ON m.organization = o.id WHERE m.user = ? ORDER BY o.name COLLATE NOCASE, o.id")?;
        let rows = q.query_map([user], |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, String>(2)?, read::<Role>(r.get(3)?)?)))?;
        let all: Vec<Organization> = rows.map(|r| {
            let (id, name, settings, role) = r?;
            Ok(Organization { id, name, settings: serde_json::from_str(&settings)?, role, sign_in: None })
        }).collect::<Result<_>>()?;
        let mut fitting = vec![];
        for mut o in all {
            match crate::sso::fits(&db, &o.id, user) {
                Ok(()) => {}
                // that they're in there isn't news to them, but nothing else is told
                Err(Error::Sso(id)) => (o.settings, o.sign_in) = (Settings::default(), Some(format!("/sign-in/saml/{id}"))),
                Err(Error::NotFound | Error::Place) => continue,
                Err(e) => return Err(e),
            }
            fitting.push(o);
        }
        let all = fitting;
        if let (true, Some(id)) = (all.is_empty(), crate::keys::organization_of(&db, user)?) {
            let name = db.query_row("SELECT name FROM organizations WHERE id = ?", [&id], |r| r.get(0))?;
            return Ok(vec![Organization { settings: settings_of(&db, &id)?, role: role(&db, &id, user)?, sign_in: None, id, name }]);
        }
        Ok(all)
    }

    pub fn organization(&self, id: &str, user: &str) -> Result<Organization> {
        if role(&self.store.db(), id, user) == Err(Error::Place) {
            return Err(Error::Place);
        }
        let o = self.organizations(user)?.into_iter().find(|o| o.id == id).ok_or(Error::NotFound)?;
        if o.sign_in.is_some() { Err(Error::Sso(o.id)) } else { Ok(o) }
    }

    pub fn add_organization(&self, user: &str, name: &str) -> Result<Organization> {
        let name = named(name)?;
        let now = self.now();
        let id = self.store.all(|t| {
            let email: String = t.query_row("SELECT email FROM users WHERE id = ?", [user], |r| r.get(0))?;
            if request::is_alone() {
                return Err(Error::NotAllowed("With the single sign-on of an organization you can't make another one. Sign in the other way for that.".into()));
            }
            if !self.config.founders.is_empty() && !self.config.founders.contains(&email.to_lowercase()) {
                return Err(Error::NotAllowed("Whoever runs this server decides who can make organizations. Ask them, or have somebody invite you.".into()));
            }
            if !self.has_room(t)? {
                return Err(Error::NotAllowed("This server is for one organization only, which is there already. Have somebody invite you.".into()));
            }
            let id = new_id();
            t.execute("INSERT INTO organizations (id, name, created) VALUES (?, ?, ?)", params![id, name, now])?;
            request::note(|n| n.organization = Some(id.clone()));
            t.execute("INSERT INTO members (organization, user, role, everywhere, joined, seen) VALUES (?, ?, 'admin', 'edit', ?, ?)", params![id, user, now, now])?;
            if let Some(o) = &self.config.plans {
                t.execute("INSERT INTO subscriptions (organization, trial_ends) VALUES (?, ?)", params![id, now + o.trial_days * 24 * 60 * 60 * 1000])?;
            }
            Ok(id)
        })?;
        self.organization(&id, user)
    }

    /// Changes the name, or settings one by one.
    pub fn change_organization(&self, id: &str, user: &str, name: Option<&str>, settings: &serde_json::Map<String, serde_json::Value>) -> Result<Organization> {
        let name = name.map(named).transpose()?;
        self.store.all(|t| {
            admin(t, id, user)?;
            if let Some(n) = &name {
                t.execute("UPDATE organizations SET name = ? WHERE id = ?", params![n, id])?;
            }
            let mut now = serde_json::to_value(settings_of(t, id)?)?;
            // a key that got to the wrong people doesn't open other doors, and doesn't close those of all others
            if ["integrations", "assistants", "links", "ai", "aiModels", "linksSso", "guestDomains", "auditDays"].iter().any(|k| settings.get(*k).is_some_and(|v| now.get(*k) != Some(v))) {
                people_only(t, user, "Only a person decides whether there are links and who they are for, whether programs, assistants and AI are let in, and how long the log is kept.")?;
            }
            let was = now.clone();
            let usual = serde_json::to_value(Settings::default())?;
            for (k, v) in settings {
                // null is how it is if nobody decided anything
                let v = if v.is_null() { &usual[k] } else { v };
                let known = now.get(k).ok_or_else(|| Error::Bad(format!("There's no setting {k}.")))?;
                if std::mem::discriminant(known) != std::mem::discriminant(v) {
                    return Err(Error::Bad(format!("{k} can't be that.")));
                }
                now[k] = v.clone();
            }
            let mut s: Settings = serde_json::from_value(now).map_err(|e| Error::Bad(format!("The settings can't be read: {e}.")))?;
            s.guest_domains = crate::joining::guests(&s.guest_domains)?;
            if !(crate::audit::SHORTEST..=crate::audit::LONGEST).contains(&i64::from(s.audit_days)) {
                return Err(Error::Bad(format!("The log is kept for {} to {} days.", crate::audit::SHORTEST, crate::audit::LONGEST)));
            }
            if s.links_sso && !crate::sso::is_active(t, id)? {
                return Err(Error::Conflict("Set up single sign-on first, so that people can say who they are.".into()));
            }
            if !matches!(s.line.as_str(), "curved" | "straight" | "orthogonal") {
                return Err(Error::Bad("Lines are curved, straight or orthogonal.".into()));
            }
            if !matches!(s.assistants.as_str(), "off" | "read" | "write") {
                return Err(Error::Bad("Assistants are off, or they read or write.".into()));
            }
            let is = serde_json::to_value(&s)?;
            let different: serde_json::Map<_, _> = is.as_object().into_iter().flatten().filter(|(k, v)| was.get(*k) != Some(*v)).map(|(k, v)| (k.clone(), v.clone())).collect();
            request::detail("settings", serde_json::Value::Object(different));
            t.execute("UPDATE organizations SET settings = ? WHERE id = ?", params![serde_json::to_string(&s)?, id])?;
            Ok(())
        })?;
        self.hub.rights_changed(id, None);
        self.organization(id, user)
    }

    /// Deletes one that has no landscapes any more.
    pub fn delete_organization(&self, id: &str, user: &str) -> Result<()> {
        self.store.all(|t| {
            admin(t, id, user)?;
            let left: i64 = t.query_row("SELECT count(*) FROM landscapes WHERE organization = ? AND deleted IS NULL", [id], |r| r.get(0))?;
            if left > 0 {
                return Err(Error::Conflict(format!("There are still {left} landscapes in it. Delete them, or copy them to another organization first.")));
            }
            let boards = crate::boards::count(t, id, None)?;
            if boards > 0 {
                return Err(Error::Conflict(format!("There are still {boards} boards in it. Delete them first, or download those that somebody still needs.")));
            }
            t.execute("DELETE FROM landscapes WHERE organization = ?", [id])?;
            t.execute("DELETE FROM organizations WHERE id = ?", [id])?;
            Ok(())
        })?;
        self.hub.rights_changed(id, None);
        Ok(())
    }

    // ------------------------------------------------------------------ people

    /// Whoever is in an organization. Addresses are only for admins.
    pub fn members(&self, organization: &str, user: &str) -> Result<Vec<Member>> {
        let db = self.store.db();
        let all = role(&db, organization, user)? == Role::Admin;
        let mut q = db.prepare_cached("SELECT m.user, u.name, u.email, m.role, m.everywhere, m.joined, m.seen FROM members m JOIN users u ON u.id = m.user WHERE m.organization = ? ORDER BY u.name COLLATE NOCASE, u.id")?;
        let rows = q.query_map([organization], |r| {
            let (email, everywhere, seen) = (r.get(2)?, read(r.get(4)?)?, r.get(6)?);
            Ok(Member { user: r.get(0)?, name: r.get(1)?, email: all.then_some(email), role: read(r.get(3)?)?, everywhere: all.then_some(everywhere), joined: r.get(5)?, seen: all.then_some(seen) })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Changes the role of somebody, or what they've been given. The last admin stays one.
    pub fn change_member(&self, organization: &str, by: &str, user: &str, new_role: Option<Role>, everywhere: Option<Access>, grants: &[(Id, Option<Access>)]) -> Result<()> {
        self.store.all(|t| {
            admin(t, organization, by)?;
            let was = member_role(t, organization, user)?;
            if was == Role::Admin || new_role == Some(Role::Admin) {
                people_only(t, by, ABOUT_ADMINS)?;
            }
            let could = given(t, organization, user)?;
            if was == Role::Admin && new_role.is_some_and(|r| r != Role::Admin) {
                another_admin(t, organization, user)?;
                crate::sso::can_go(t, organization, user)?;
            }
            if let Some(r) = new_role {
                crate::plans::needs_seat(t, organization, user, r, self.now())?;
            }
            set(t, organization, user, new_role, everywhere)?;
            // whatever else was sent, this is what was done
            for (k, v) in [("role", new_role.map(word)), ("everywhere", everywhere.map(word))] {
                if let Some(v) = v {
                    request::detail(k, v);
                }
            }
            if !grants.is_empty() {
                request::detail("grants", grants.iter().map(|(l, a)| (l.clone(), serde_json::json!(a.map(word)))).collect::<serde_json::Map<_, _>>());
            }
            for (l, a) in grants {
                let here: Option<String> = t.query_row("SELECT organization FROM landscapes WHERE id = ? AND deleted IS NULL", [l], |r| r.get(0)).optional()?;
                if here.as_deref() != Some(organization) {
                    return Err(Error::NotFound);
                }
                match a {
                    Some(a) => t.execute("INSERT INTO grants (landscape, user, access) VALUES (?, ?, ?) ON CONFLICT (landscape, user) DO UPDATE SET access = excluded.access", params![l, user, word(a)])?,
                    None => t.execute("DELETE FROM grants WHERE landscape = ? AND user = ?", params![l, user])?,
                };
            }
            has_less(t, organization, user, was, &could, self.now())
        })?;
        self.hub.rights_changed(organization, Some(user));
        Ok(())
    }

    /// What somebody has been given one by one, for whoever manages it.
    pub fn grants(&self, organization: &str, by: &str, user: &str) -> Result<Vec<(Id, Access)>> {
        let db = self.store.db();
        admin(&db, organization, by)?;
        let mut q = db.prepare_cached("SELECT g.landscape, g.access FROM grants g JOIN landscapes l ON l.id = g.landscape WHERE l.organization = ? AND l.deleted IS NULL AND g.user = ? ORDER BY g.landscape")?;
        let rows = q.query_map(params![organization, user], |r| Ok((r.get(0)?, read(r.get(1)?)?)))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Takes somebody out, or oneself. What they did stays under their name.
    pub fn remove_member(&self, organization: &str, by: &str, user: &str) -> Result<()> {
        let now = self.now();
        self.store.all(|t| {
            if by != user {
                admin(t, organization, by)?;
            }
            if member_role(t, organization, user)? == Role::Admin {
                people_only(t, by, ABOUT_ADMINS)?;
                another_admin(t, organization, user)?;
                crate::sso::can_go(t, organization, user)?;
            }
            t.execute("DELETE FROM grants WHERE user = ? AND landscape IN (SELECT id FROM landscapes WHERE organization = ?)", params![user, organization])?;
            t.execute("DELETE FROM team_members WHERE user = ? AND team IN (SELECT id FROM teams WHERE organization = ?)", params![user, organization])?;
            t.execute("DELETE FROM members WHERE organization = ? AND user = ?", params![organization, user])?;
            t.execute("DELETE FROM proofs WHERE organization = ? AND session IN (SELECT id FROM sessions WHERE user = ?)", params![organization, user])?;
            crate::boards::left(t, organization, user)?;
            crate::invites::left(t, organization, user, by != user, now)?;
            Ok(())
        })?;
        self.hub.rights_changed(organization, Some(user));
        Ok(())
    }

    // -------------------------------------------------------------- landscapes

    /// Those that somebody may look at. Others aren't mentioned.
    pub fn landscapes(&self, organization: &str, user: &str) -> Result<Vec<LandscapeInfo>> {
        let db = self.store.db();
        role(&db, organization, user)?;
        let mut q = db.prepare_cached("SELECT id, name, seq, created, changed FROM landscapes WHERE organization = ? AND deleted IS NULL ORDER BY name COLLATE NOCASE, id")?;
        let all = q.query_map([organization], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?, r.get(3)?, r.get(4)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
        let mut out = vec![];
        for (id, name, seq, created, changed) in all {
            match caller(&db, &id, user) {
                Ok(c) => out.push(LandscapeInfo { id, organization: organization.into(), name, access: c.access, role: c.role, seq: seq as u64, created, changed }),
                Err(Error::NotFound) => {}
                Err(e) => return Err(e),
            }
        }
        Ok(out)
    }

    pub fn landscape_info(&self, landscape: &str, user: &str) -> Result<LandscapeInfo> {
        let db = self.store.db();
        let c = caller(&db, landscape, user)?;
        let info = db.query_row("SELECT name, seq, created, changed FROM landscapes WHERE id = ?", [landscape], |r| {
            Ok(LandscapeInfo { id: landscape.into(), organization: c.organization.clone(), name: r.get(0)?, access: c.access, role: c.role, seq: r.get::<_, i64>(1)? as u64, created: r.get(2)?, changed: r.get(3)? })
        })?;
        Ok(info)
    }

    /// Adds a landscape with what's in a project, as in a file, or an empty one. The same request again gives the one that's there already.
    pub fn new_landscape(&self, organization: &str, user: &str, request: &str, name: Option<&str>, project: Option<serde_json::Value>) -> Result<Id> {
        let request = crate::error::checked(request).map_err(|_| Error::Bad("The request needs an id of its own.".into()))?;
        // before all of it is read, and again when it's kept
        admin(&self.store.db(), organization, user)?;
        let name = name.map(named).transpose()?;
        let mut p = match project {
            Some(v) => Project::parse(&v.to_string()).map_err(|e| Error::Bad(format!("The project can't be read: {e}")))?,
            None => Project::empty(name.as_deref().ok_or_else(|| Error::Bad("It needs a name.".into()))?, "Main"),
        };
        if let Some(n) = name {
            Arc::make_mut(&mut p.model.landscape).name = n;
        }
        if let Some(e) = p.model.problems().into_iter().next() {
            return Err(e.into());
        }
        self.store.all(|t| {
            admin(t, organization, user)?;
            let q = "SELECT 1 FROM landscapes WHERE organization = ? AND request = ?";
            if t.query_row(q, params![organization, request], |_| Ok(())).optional()?.is_none() {
                self.has_room_for(t, organization)?;
            }
            crate::store::add_landscape(t, organization, user, Some(&request), &p, self.now())
        })
    }

    /// Takes a landscape away from everybody. For 30 days whoever runs the server can still get at it.
    pub fn delete_landscape(&self, landscape: &str, user: &str) -> Result<()> {
        let organization = self.store.all(|t| {
            let c = caller(t, landscape, user)?;
            c.check(Right::Manage)?;
            // a key for only some landscapes doesn't decide which there are
            admin(t, &c.organization, user)?;
            t.execute("UPDATE landscapes SET deleted = ? WHERE id = ?", params![self.now(), landscape])?;
            Ok(c.organization)
        })?;
        self.hub.rights_changed(&organization, None);
        self.hub.close(landscape);
        Ok(())
    }
}

fn set(t: &Connection, organization: &str, user: &str, role: Option<Role>, everywhere: Option<Access>) -> Result<()> {
    let q = "UPDATE members SET role = COALESCE(?, role), everywhere = COALESCE(?, everywhere) WHERE organization = ? AND user = ?";
    t.execute(q, params![role.map(word), everywhere.map(word), organization, user])?;
    Ok(())
}

/// Does something to what people may by the teams that they're in. Whoever has less after it is treated as if it had been taken from them alone.
pub(crate) fn with_less<T>(t: &Connection, organization: &str, users: &[Id], now: i64, f: impl FnOnce() -> Result<T>) -> Result<T> {
    let of = |u: &Id| t.query_row("SELECT role FROM members WHERE organization = ? AND user = ?", params![organization, u], |r| read::<Role>(r.get(0)?)).optional();
    let mut before = vec![];
    for u in users {
        if let Some(role) = of(u)? {
            before.push((u, role, given(t, organization, u)?));
        }
    }
    let done = f()?;
    for (u, role, could) in before {
        has_less(t, organization, u, role, &could, now)?;
    }
    Ok(done)
}

/// Whoever may do less in any way than before doesn't let in others with what they had, and doesn't hear of what they can't see any more.
fn has_less(t: &Connection, organization: &str, user: &str, was: Role, could: &std::collections::BTreeMap<Id, Access>, now: i64) -> Result<()> {
    let can = given(t, organization, user)?;
    let is = t.query_row("SELECT role FROM members WHERE organization = ? AND user = ?", params![organization, user], |r| read::<Role>(r.get(0)?))?;
    if is < was || could.iter().any(|(l, a)| can.get(l).is_none_or(|b| b < a)) {
        crate::invites::withdraw_all(t, organization, user, now)?;
    }
    crate::comments::take_back_mail(t, organization, user)
}

/// Changes what somebody may do without anybody asking for it, as their identity provider says so.
pub(crate) fn set_role(t: &Connection, organization: &str, user: &str, role: Option<Role>, everywhere: Option<Access>, now: i64) -> Result<()> {
    let was = t.query_row("SELECT role FROM members WHERE organization = ? AND user = ?", params![organization, user], |r| read::<Role>(r.get(0)?))?;
    let could = given(t, organization, user)?;
    // nobody is kept from signing in because there's no seat for them
    let role = match role {
        // whoever was less than that stays what they were, and whoever was more isn't any longer
        Some(r) if !crate::plans::has_seat(t, organization, user, r, now)? => Some(if was < r { was } else { Role::Viewer }),
        r => r,
    };
    set(t, organization, user, role, everywhere)?;
    has_less(t, organization, user, was, &could, now)
}

/// What somebody was given: for each landscape, and with an empty id for those that come later.
fn given(t: &Connection, organization: &str, user: &str) -> Result<std::collections::BTreeMap<Id, Access>> {
    let q = "SELECT '', m.everywhere FROM members m WHERE m.organization = ?1 AND m.user = ?2 UNION ALL
        SELECT l.id, COALESCE(g.access, m.everywhere) FROM landscapes l JOIN members m ON m.organization = l.organization AND m.user = ?2
        LEFT JOIN grants g ON g.landscape = l.id AND g.user = m.user WHERE l.organization = ?1 AND l.deleted IS NULL";
    let mut q = t.prepare_cached(q)?;
    let mut all: std::collections::BTreeMap<Id, Access> = q.query_map(params![organization, user], |r| Ok((r.get(0)?, read(r.get(1)?)?)))?.collect::<rusqlite::Result<_>>()?;
    for (l, a) in crate::team_access::all_by_teams(t, organization, user)? {
        all.entry(l).and_modify(|has| *has = policy::most(*has, [a]));
    }
    Ok(all)
}

pub(crate) fn another_admin(db: &Connection, organization: &str, but: &str) -> Result<()> {
    let n: i64 = db.query_row("SELECT count(*) FROM members WHERE organization = ? AND role = 'admin' AND user <> ?", params![organization, but], |r| r.get(0))?;
    if n > 0 { Ok(()) } else { Err(Error::Conflict("An organization needs an admin. Make somebody else one first.".into())) }
}
