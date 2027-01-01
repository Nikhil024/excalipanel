//! The text of an `.excalipanel` file. Reading and writing the disk is up to the app.

use super::data::{Level, Model, Project, Words};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What `type` says in a project's file.
pub const TYPE: &str = "excalipanel";
/// The newest version of the format this app reads. It writes the oldest one that has all that's in a project, so that older apps
/// still open those that use nothing new.
pub const SCHEMA: u64 = 3;

/// Why a text can't be opened as a project. Nothing was changed in any of these cases.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadError {
    /// It isn't JSON, or it's cut off.
    NotJson(String),
    /// It's something else, such as a plain drawing. Has its `type`, if there is one.
    NotProject(Option<String>),
    /// A newer app wrote it. It has to be left as it is.
    Newer(u64),
    /// It says it's a project, but a part of it can't be read.
    Malformed(String),
}

impl std::fmt::Display for ReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            ReadError::NotJson(e) => write!(f, "This isn't an Excalipanel project ({e})."),
            ReadError::NotProject(None) => write!(f, "This isn't an Excalipanel project."),
            ReadError::NotProject(Some(t)) => write!(f, "This isn't an Excalipanel project, its type is \"{t}\"."),
            ReadError::Newer(n) => {
                write!(f, "This project needs a newer version of the app (schema {n}, and this one reads {SCHEMA}).")
            }
            ReadError::Malformed(e) => write!(f, "This project is damaged ({e})."),
        }
    }
}

impl std::error::Error for ReadError {}

#[derive(Deserialize)]
struct Head {
    #[serde(rename = "type")]
    kind: Option<Value>,
    schema: Option<Value>,
}

#[derive(Serialize)]
struct Written<'a> {
    #[serde(rename = "type")]
    kind: &'a str,
    schema: u64,
    #[serde(flatten)]
    project: &'a Project,
}

impl Model {
    /// The oldest version of the format that has room for it.
    pub fn schema(&self) -> u64 {
        let object = |o: &super::Object| o.kind.is_deployed() || o.kind == super::ObjectKind::Code || o.subtype.is_some() || o.of.is_some() || o.count.is_some();
        let diagram = |d: &super::Diagram| matches!(d.level, Level::Landscape | Level::Code | Level::Deployment) || d.environment.is_some() || d.key.is_some();
        let new = !self.environments.is_empty() || self.landscape.words != Words::App || self.objects.values().any(|o| object(o)) || self.diagrams.values().any(|d| diagram(d))
            // it can be left over without any diagram in it
            || self.diagram_groups.values().any(|g| g.scope == self.landscape.id);
        match () {
            _ if self.is_third() => 3,
            _ if new => 2,
            _ => 1,
        }
    }

    /// Whether there's something in it that only the third has room for.
    fn is_third(&self) -> bool {
        !self.contracts.is_empty() || !self.channels.is_empty() || !self.documents.is_empty()
    }
}

impl Project {
    /// The same for all of it, with what's in versions and proposals.
    pub fn schema(&self) -> u64 {
        let models = std::iter::once(&self.model).chain(self.versions.iter().map(|v| &*v.model)).chain(self.drafts.iter().flat_map(|d| [&*d.base, &d.model]));
        // what's beside the model came with the third
        let least = if self.releases.is_empty() && self.memories.is_empty() && self.looks.is_empty() && self.dashboards.is_empty() { 1 } else { 3 };
        models.map(Model::schema).max().unwrap_or(1).max(least)
    }

    /// Reads a project. Whether its records fit together isn't checked here.
    pub fn parse(text: &str) -> Result<Project, ReadError> {
        let text = text.trim_start_matches('\u{feff}');
        let head: Head = serde_json::from_str(text).map_err(|e| match e.is_data() {
            true => ReadError::NotProject(None),
            false => ReadError::NotJson(e.to_string()),
        })?;
        let kind = head.kind.as_ref().and_then(Value::as_str);
        if kind != Some(TYPE) {
            return Err(ReadError::NotProject(kind.map(Into::into)));
        }
        match head.schema.as_ref().and_then(Value::as_u64) {
            None | Some(0) => return Err(ReadError::Malformed("no usable `schema`".into())),
            Some(n) if n > SCHEMA => return Err(ReadError::Newer(n)),
            Some(_) => {}
        }
        // straight from the text, as a `Value` would hide ids that are there twice
        let mut p: Project = serde_json::from_str(text).map_err(|e| ReadError::Malformed(e.to_string()))?;
        p.extra.remove("type");
        p.extra.remove("schema");
        Ok(p)
    }

    pub fn to_file(&self) -> String {
        let w = Written { kind: TYPE, schema: self.schema(), project: self };
        serde_json::to_string_pretty(&w).expect("projects are plain data")
    }
}
