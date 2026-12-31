//! What people say about a shared landscape. It's never a part of a project: a file, a version, a copy or an export has none of it.
//! It only says which diagram and object it's about, by their ids.

use super::{Id, Model};
use serde::{Deserialize, Serialize};

/// What somebody means by it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum Category {
    #[default]
    Comment,
    Idea,
    Question,
    Inaccuracy,
    Todo,
}

pub const CATEGORIES: [Category; 5] = [Category::Comment, Category::Idea, Category::Question, Category::Inaccuracy, Category::Todo];

impl Category {
    /// Whether it says that something isn't right or isn't known, so that the landscape is the worse for it.
    pub fn is_a_problem(self) -> bool {
        matches!(self, Category::Question | Category::Inaccuracy | Category::Todo)
    }
}

/// Where the marker is.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Anchor {
    pub diagram: Id,
    /// The proposal that it's about. Nothing for how things are now.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub draft: Option<Id>,
    /// The object that it's on, which it goes along with. Nothing if it's in an empty place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub object: Option<Id>,
    /// From 0 to 1 over the object's box, or a place on the diagram.
    pub x: f64,
    pub y: f64,
}

impl Anchor {
    pub fn is_fine(&self) -> bool {
        let most = if self.object.is_some() { 2.0 } else { 1e7 };
        self.x.is_finite() && self.y.is_finite() && self.x.abs() <= most && self.y.abs() <= most
    }

    /// Where it's on the diagram, if that and what it's on are still there.
    pub fn place(&self, m: &Model) -> Option<[f64; 2]> {
        let d = m.diagrams.get(&self.diagram)?;
        match &self.object {
            None => Some([self.x, self.y]),
            Some(o) => {
                let p = d.placements.values().find(|p| p.object == *o)?;
                Some([p.x + p.width * self.x, p.y + p.height * self.y])
            }
        }
    }

    /// The domain that it's about.
    pub fn domain<'a>(&self, m: &'a Model) -> Option<&'a Id> {
        let of = |o: &Id| m.objects.get(o).map(|o| &o.domain);
        self.object.as_ref().and_then(of).or_else(|| m.diagrams.get(&self.diagram).and_then(|d| of(&d.scope)))
    }
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Message {
    pub id: Id,
    pub user: Id,
    pub name: String,
    /// Whoever is mentioned stands in it as `<@id>`.
    pub text: String,
    pub time: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edited: Option<i64>,
}

/// What makes a task of a comment. It's done once the comment is resolved.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", default)]
pub struct Task {
    /// Whose it is. Nobody's yet if it isn't there.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub to: Option<Id>,
    /// What they're called.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Until when, as in 2027-01-31.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub day: Option<String>,
    /// Who made a task of it.
    pub by: Id,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Thread {
    pub id: Id,
    /// Goes up with each change of it, so that the newest is known whatever comes first.
    pub revision: u64,
    pub anchor: Anchor,
    /// What it was on, for when that's gone.
    pub about: String,
    pub category: Category,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolved: Option<i64>,
    /// The name of who did that.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resolved_by: Option<String>,
    /// The first one began it.
    pub messages: Vec<Message>,
    /// The names of those who are mentioned, by their ids.
    #[serde(default)]
    pub people: std::collections::BTreeMap<Id, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<Task>,
}

impl Thread {
    pub fn author(&self) -> Option<&Id> {
        self.messages.first().map(|m| &m.user)
    }

    pub fn last(&self) -> i64 {
        self.messages.last().map_or(0, |m| m.time)
    }

    pub fn mentions(&self, user: &str) -> bool {
        self.messages.iter().any(|m| mentioned(&m.text).iter().any(|u| u == user))
    }
}

/// A day as it's written in a task, if it's one.
pub fn day(s: &str) -> Option<String> {
    let d = chrono::NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d").ok()?;
    let y = chrono::Datelike::year(&d);
    (2000..2200).contains(&y).then(|| d.format("%Y-%m-%d").to_string())
}

/// What tasks are listed by: those that are open first, by their day, and those without one at the end.
pub fn by_day(t: &Thread) -> (bool, bool, String, i64, Id) {
    let day = t.task.as_ref().and_then(|t| t.day.clone());
    (t.resolved.is_some(), day.is_none(), day.unwrap_or_default(), t.messages.first().map_or(0, |m| m.time), t.id.clone())
}

/// The ids of those who are mentioned in a text, each once.
pub fn mentioned(text: &str) -> Vec<Id> {
    let mut out: Vec<Id> = vec![];
    for p in text.split("<@").skip(1) {
        let Some((id, _)) = p.split_once('>') else { continue };
        let fits = !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        if fits && !out.iter().any(|o| o == id) {
            out.push(id.into());
        }
    }
    out
}

/// A text as people read it.
pub fn with_names(text: &str, mut name: impl FnMut(&str) -> Option<String>) -> String {
    let mut out = text.to_string();
    for id in mentioned(text) {
        let n = name(&id).unwrap_or_else(|| "somebody".into());
        out = out.replace(&format!("<@{id}>"), &format!("@{n}"));
    }
    out
}

/// How many there are of what's open, for all of a landscape or one domain. What it was about may be gone, and then it only counts for all.
pub fn open_in<'a>(threads: impl Iterator<Item = &'a Thread>, m: &'a Model, domain: Option<&'a str>) -> impl Iterator<Item = &'a Thread> {
    threads.filter(move |t| t.resolved.is_none() && domain.is_none_or(|d| t.anchor.domain(m).is_some_and(|x| x == d)))
}
