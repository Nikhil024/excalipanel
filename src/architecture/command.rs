//! How a model is changed: what can be asked for, what comes of it, and why it can be refused.
//!
//! Only the types are here. Every id and time is in the request, so carrying it out again gives the same model.

use super::data::{EdgeView, Id, Kind, Placement, Record};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Commands that are carried out together or not at all. They make one revision and one step to undo.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Transaction {
    /// The revision that whoever asks has seen. Any other is refused as stale.
    pub revision: u64,
    pub author: String,
    /// In milliseconds since 1970. Becomes the `updated` of the records that change.
    pub time: i64,
    /// What it's called in the history, such as "Rename Shop".
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    pub commands: Vec<Command>,
}

/// The model is checked after the last command of a transaction, so its commands may refer to each other.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "kebab-case")]
pub enum Command {
    /// Adds a record. Its id has to be new.
    Put { record: Record },
    /// Changes some fields of a record, as a JSON merge patch (RFC 7396): what's inside objects is merged, lists
    /// are replaced, and null brings back the default. Can't change `id`, nor the `parent` and `domain` of an object.
    Patch { kind: Kind, id: Id, fields: Map<String, Value> },
    /// Deletes a record for good, with all that can't be without it.
    Delete { kind: Kind, id: Id },
    /// Moves an object, and all inside it, to another parent. They get the domain of the new parent.
    Move { object: Id, parent: Id },
    /// Puts an object that's in the model on a diagram.
    Place { diagram: Id, placement: Placement },
    /// Takes an object off a diagram, with the connections that are drawn to it. The model keeps them.
    Unplace { diagram: Id, placement: Id },
    /// Draws a connection that's in the model between two objects on a diagram.
    Show { diagram: Id, edge: EdgeView },
    /// Takes a connection off a diagram. The model keeps it.
    Hide { diagram: Id, edge: Id },
}

/// All a transaction did. Swapping `before` and `after`, last change first, undoes it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChangeSet {
    /// The revision it made.
    pub revision: u64,
    pub changes: Vec<Change>,
}

/// One record that changed. It has no `before` if it's new, and no `after` if it's gone.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Change {
    pub kind: Kind,
    pub id: Id,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<Record>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after: Option<Record>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Code {
    /// The project has another revision than was expected.
    Stale,
    /// It's a version, a proposal that was merged, or an accepted decision.
    ReadOnly,
    /// What's to be changed isn't there.
    NotFound,
    /// The id is already used.
    DuplicateId,
    /// A field refers to something that isn't there.
    MissingReference,
    /// A field refers to something that's there, but can't be used for this.
    WrongTarget,
    /// Something would be inside itself.
    Cycle,
    /// The object or connection is already on that diagram.
    AlreadyPlaced,
    /// A connection is drawn between objects that aren't its ends.
    DetachedEdge,
    EmptyName,
    /// Something next to it has the same name.
    DuplicateName,
    /// Something it's in has the same name.
    EnclosingName,
    /// It can't be deleted, as it's the last one or is needed by something unknown.
    InUse,
    /// A value has the wrong type, or can't be set this way.
    InvalidField,
}

/// Why a transaction was refused, or what's wrong with a project.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Error {
    pub code: Code,
    /// In plain English, with the names of what's concerned.
    pub message: String,
    /// The record that's wrong, not what it refers to. Empty for `stale`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: Id,
    /// The field that's wrong, such as `parent` or `placements.<id>.object`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub field: String,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}
