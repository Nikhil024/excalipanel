//! Who may do what. All of it is decided here, and nowhere else: `docs/architecture/sharing.md` has it as a table.

use excalidraw_rs::architecture::shared::Deed;
pub use excalidraw_rs::architecture::locks::{is_locked, locks};
use excalidraw_rs::architecture::{Change, Code, Error, Id, Kind, Record, Team};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Role {
    Viewer,
    Editor,
    Admin,
}

/// What somebody has been given for a landscape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Access {
    None,
    View,
    Edit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Right {
    /// Look at a landscape, and at what's said about it.
    Browse,
    /// Change what isn't locked. Locks are looked at for each change, by `locks`.
    Change,
    Comment,
    Export,
    /// Make and revoke links.
    Share,
    /// Go back with the whole landscape, or import into it.
    Replace,
    /// Members, teams, settings, and which landscapes there are.
    Manage,
}

pub const ROLES: [Role; 3] = [Role::Viewer, Role::Editor, Role::Admin];
pub const RIGHTS: [Right; 7] = [Right::Browse, Right::Change, Right::Comment, Right::Export, Right::Share, Right::Replace, Right::Manage];

/// What comes of a role and what was given. A viewer never edits, whatever was given, and an admin always does.
pub fn access(role: Role, given: Access) -> Access {
    match role {
        Role::Admin => Access::Edit,
        Role::Editor => given,
        Role::Viewer => given.min(Access::View),
    }
}

/// What somebody has by themselves and by the teams that they're in, put together: the most of it counts.
pub fn most(own: Access, teams: impl IntoIterator<Item = Access>) -> Access {
    teams.into_iter().fold(own, Access::max)
}

/// Whether somebody may. `editors_share` is what the organization lets its editors do with links.
pub fn may(role: Role, given: Access, right: Right, editors_share: bool) -> bool {
    let has = access(role, given);
    match right {
        Right::Browse | Right::Comment | Right::Export => has >= Access::View,
        Right::Change => has == Access::Edit,
        Right::Share => role == Role::Admin || role == Role::Editor && has == Access::Edit && editors_share,
        Right::Replace | Right::Manage => role == Role::Admin,
    }
}

/// What right a deed needs.
pub fn needed(d: &Deed) -> Right {
    match d {
        Deed::Revert { .. } => Right::Replace,
        // when versions are made by themselves is a setting of the landscape
        Deed::Plan { .. } => Right::Manage,
        _ => Right::Change,
    }
}

/// A team of the organization is changed on its page and nowhere else, and only by admins. Others can have a landscape know one
/// that it didn't know yet, exactly as it is. `teams` are those of the organization. Admins don't have to be asked about.
pub fn teams(changes: &[Change], teams: &BTreeMap<Id, Team>) -> Result<(), Error> {
    for c in changes.iter().filter(|c| c.kind == Kind::Team) {
        let Some(known) = teams.get(&c.id) else { continue };
        if c.before.is_some() || !matches!(&c.after, Some(Record::Team(t)) if **t == *known) {
            let message = format!("“{}” is a team of the organization, so only an admin can change it.", known.name);
            return Err(Error { code: Code::ReadOnly, message, id: c.id.clone(), field: "name".into() });
        }
    }
    Ok(())
}
