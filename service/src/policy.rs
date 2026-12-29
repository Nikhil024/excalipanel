//! Who may do what. All of it is decided here, and nowhere else: `docs/architecture/sharing.md` has it as a table.

use excalidraw_rs::architecture::shared::Deed;
use excalidraw_rs::architecture::{Change, ChangeSet, Code, Error, Id, Kind, Model, Object, Record, Team};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Role {
    Viewer,
    Editor,
    Admin,
}

/// What somebody has been given for a landscape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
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

/// Whether an object is for its teams only. Without any, a lock has nobody it's for, so it's none.
pub fn is_locked(o: &Object) -> bool {
    o.locked && !o.teams.is_empty()
}

fn owns(o: &Object, teams: &BTreeSet<Id>) -> bool {
    !is_locked(o) || o.teams.iter().any(|t| teams.contains(t))
}

/// Fields that change along with others, and don't count as changing something.
fn differs(a: &Record, b: &Record) -> bool {
    let bare = |r: &Record| match r.clone() {
        Record::Object(o) => Record::Object(Object { updated: 0, ..(*o).clone() }.into()),
        Record::Connection(mut c) => {
            std::sync::Arc::make_mut(&mut c).updated = 0;
            Record::Connection(c)
        }
        Record::Diagram(mut d) => {
            let x = std::sync::Arc::make_mut(&mut d);
            (x.updated, x.camera) = (0, None);
            Record::Diagram(d)
        }
        Record::Flow(mut f) => {
            std::sync::Arc::make_mut(&mut f).updated = 0;
            Record::Flow(f)
        }
        r => r,
    };
    bare(a) != bare(b)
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

/// Says no if a change of how things are now touches something that's locked for others. It looks at what came of a request
/// and not at what was asked, so it's the same for many at once, for merging and for importing. `teams` are those that
/// whoever asks is in. Admins don't have to be asked about.
pub fn locks(before: &Model, after: &Model, set: &ChangeSet, teams: &BTreeSet<Id>) -> Result<(), Error> {
    let no = |o: &Object, what: &str| Error {
        code: Code::ReadOnly,
        message: format!("“{}” is locked by its owners, so {what}.", o.name),
        id: o.id.clone(),
        field: "locked".into(),
    };
    // whoever changes something has to be allowed by how it was, and by how it is after that
    let locked = |id: &str| [before, after].into_iter().filter_map(|m| m.objects.get(id)).find(|o| !owns(o, teams));
    for c in &set.changes {
        if let (Some(a), Some(b)) = (&c.before, &c.after)
            && !differs(a, b)
        {
            continue;
        }
        for r in [&c.before, &c.after].into_iter().flatten() {
            match r {
                Record::Object(_) => {
                    if let Some(o) = locked(&c.id) {
                        return Err(no(o, "only they can change it"));
                    }
                }
                Record::Connection(k) => {
                    if let Some(o) = locked(&k.from) {
                        return Err(no(o, "only they can change what goes out of it"));
                    }
                }
                Record::Diagram(d) => {
                    if let Some(o) = locked(&d.scope) {
                        return Err(no(o, "only they can change its diagrams"));
                    }
                }
                Record::DiagramGroup(g) => {
                    if let Some(o) = locked(&g.scope) {
                        return Err(no(o, "only they can change its diagrams"));
                    }
                }
                Record::Flow(f) => {
                    let scope = [before, after].into_iter().find_map(|m| m.diagrams.get(&f.diagram)).map(|d| d.scope.clone());
                    if let Some(o) = scope.and_then(|s| locked(&s)) {
                        return Err(no(o, "only they can change its flows"));
                    }
                }
                _ => {}
            }
        }
    }
    Ok(())
}
