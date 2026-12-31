//! What somebody wants to be so, in the model and in the code: names look like this, that isn't used by these, everything has an owner.
//! Rules are made of a few kinds of checks with something to fill in, and are kept in the landscape. The same model and the same files
//! always give the same.
//!
//! What's referred to is by its id. If that's gone, the rule can't be told any more and says so, rather than being about something else.

mod files;
mod model;
mod sets;
pub mod told;

pub use files::{Source, check_code};
pub use model::{about, check_model, count};
pub use sets::{SETS, Set, from_set};

use super::findings::{Severity, Text};
use super::radar::Ring;
use super::{Id, Kind, Model, ObjectKind, Relation, Status, Subtype};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap};

/// How many rules a landscape can have, and how much one of them tells of at the most.
pub const MOST_RULES: usize = 500;
pub const MOST_BREACHES: usize = 1000;

fn unset<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

/// Some objects. All that's said has to fit, and of each list one. If no kinds are said it's about systems, apps, stores and components.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "WhichObjects"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Which {
    #[serde(default, skip_serializing_if = "unset")]
    pub kinds: Vec<ObjectKind>,
    #[serde(default, skip_serializing_if = "unset")]
    pub subtypes: Vec<Subtype>,
    /// These, and what's in them.
    #[serde(default, skip_serializing_if = "unset")]
    pub objects: Vec<Id>,
    /// It has one of them, or something that it's in does.
    #[serde(default, skip_serializing_if = "unset")]
    pub tags: Vec<Id>,
    /// The same.
    #[serde(default, skip_serializing_if = "unset")]
    pub groups: Vec<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub domains: Vec<Id>,
    /// Who owns it, or the nearest thing that it's in and that has an owner.
    #[serde(default, skip_serializing_if = "unset")]
    pub teams: Vec<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub technologies: Vec<Id>,
    /// Live if nothing is said here, with what's deprecated. What was removed is never looked at.
    #[serde(default, skip_serializing_if = "unset")]
    pub status: Vec<Status>,
    /// Only what's external, or only what isn't.
    #[serde(default, skip_serializing_if = "unset")]
    pub external: Option<bool>,
    /// Only what somebody or something from outside uses: a person, or what's external.
    #[serde(default, skip_serializing_if = "unset")]
    pub used_from_outside: bool,
    /// A regular expression that's somewhere in the name.
    #[serde(default, skip_serializing_if = "unset")]
    pub name: String,
}

/// Something that can be said of an object.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum Need {
    /// Its own, or that of what it's in.
    Owner,
    Description,
    Caption,
    Technology,
    Tag,
    Link,
    /// Where it is in the code.
    Place,
    /// It's on a diagram.
    Diagram,
}

/// Something that can be said of a connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum LineNeed {
    Name,
    /// What kind of a connection it is.
    Relation,
    Technology,
    Description,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "WhatIsCounted"))]
#[serde(rename_all = "kebab-case")]
pub enum Counted {
    /// What's right in it.
    #[default]
    Parts,
    /// Others that it uses.
    Uses,
    /// Others that use it.
    UsedBy,
}

/// What's checked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "RuleCheck"))]
#[serde(tag = "kind", rename_all = "kebab-case", rename_all_fields = "camelCase", deny_unknown_fields)]
pub enum What {
    /// The names of these look like a regular expression, or don't.
    Names {
        #[serde(default, skip_serializing_if = "unset")]
        of: Which,
        like: String,
        #[serde(default, skip_serializing_if = "unset")]
        not: bool,
    },
    /// These mustn't use those. With `only`, they mustn't use anything else.
    Uses {
        #[serde(default, skip_serializing_if = "unset")]
        from: Which,
        #[serde(default, skip_serializing_if = "unset")]
        to: Which,
        #[serde(default, skip_serializing_if = "unset")]
        only: bool,
        /// Only connections of these kinds. All of them if there are none.
        #[serde(default, skip_serializing_if = "unset")]
        relations: Vec<Relation>,
    },
    /// At most so many systems use each of these. The one that it's in is one of them.
    Shared {
        #[serde(default, skip_serializing_if = "unset")]
        of: Which,
        most: u32,
    },
    /// All of this is said of these.
    Has {
        #[serde(default, skip_serializing_if = "unset")]
        of: Which,
        needs: Vec<Need>,
    },
    /// The same of the connections between these.
    LinesHave {
        #[serde(default, skip_serializing_if = "unset")]
        from: Which,
        #[serde(default, skip_serializing_if = "unset")]
        to: Which,
        needs: Vec<LineNeed>,
    },
    /// These have one of the tags, or one of a group of tags.
    Tagged {
        #[serde(default, skip_serializing_if = "unset")]
        of: Which,
        #[serde(default, skip_serializing_if = "unset")]
        tags: Vec<Id>,
        #[serde(default, skip_serializing_if = "unset")]
        group: Option<Id>,
    },
    /// These aren't made with technologies that are on one of the rings, or in the list. With `only`, with nothing else.
    MadeWith {
        #[serde(default, skip_serializing_if = "unset")]
        of: Which,
        #[serde(default, skip_serializing_if = "unset")]
        rings: Vec<Ring>,
        #[serde(default, skip_serializing_if = "unset")]
        technologies: Vec<Id>,
        #[serde(default, skip_serializing_if = "unset")]
        only: bool,
    },
    /// These don't need each other in a ring.
    NoRings {
        #[serde(default, skip_serializing_if = "unset")]
        of: Which,
    },
    /// What's in these isn't further down than so many levels, with themselves as the first.
    Levels {
        #[serde(default, skip_serializing_if = "unset")]
        of: Which,
        most: u32,
    },
    /// Each of these has at most so many.
    AtMost {
        #[serde(default, skip_serializing_if = "unset")]
        of: Which,
        #[serde(default)]
        what: Counted,
        most: u32,
    },
    /// Words in files, as regular expressions for one line.
    Text {
        #[serde(default, skip_serializing_if = "unset")]
        files: String,
        /// Is in none of them.
        #[serde(default, skip_serializing_if = "unset")]
        never: String,
        /// Is in each of them.
        #[serde(default, skip_serializing_if = "unset")]
        always: String,
    },
    /// The names of files, without their folders, look like a regular expression, or don't.
    FileNames {
        #[serde(default, skip_serializing_if = "unset")]
        files: String,
        like: String,
        #[serde(default, skip_serializing_if = "unset")]
        not: bool,
    },
    /// What files mustn't import: files and folders of the repository, by a glob, and modules by their names. With `only`, they import
    /// nothing else of the repository than what `paths` has, and themselves.
    Imports {
        #[serde(default, skip_serializing_if = "unset")]
        files: String,
        #[serde(default, skip_serializing_if = "unset")]
        paths: String,
        #[serde(default, skip_serializing_if = "unset")]
        modules: Vec<String>,
        #[serde(default, skip_serializing_if = "unset")]
        only: bool,
    },
}

/// The same, or one that a newer version of the app made. That's kept and not checked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(untagged, rename = "AnyRuleCheck"))]
#[serde(untagged)]
pub enum Check {
    Known(Box<What>),
    Newer(Value),
}

/// Why something is left as it is.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "RuleException"))]
#[serde(rename_all = "camelCase")]
pub struct Except {
    pub reason: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub author: String,
    /// In milliseconds since 1970.
    #[serde(default)]
    pub time: i64,
    #[serde(flatten)]
    #[cfg_attr(feature = "schema", schemars(skip))]
    pub extra: Map<String, Value>,
}

/// Something that's to be so.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "OwnRule"))]
#[serde(rename_all = "camelCase")]
pub struct Rule {
    pub name: String,
    /// Why it's there. Whoever breaks it reads this.
    #[serde(default, skip_serializing_if = "unset")]
    pub why: String,
    pub severity: Severity,
    #[serde(default, skip_serializing_if = "unset")]
    pub off: bool,
    pub check: Check,
    /// What's left as it is: objects and connections by their ids, and files by globs.
    #[serde(default, skip_serializing_if = "unset")]
    pub except: BTreeMap<String, Except>,
    /// The collection that it was taken from, and which of that it is, as in `basics/owner`.
    #[serde(default, skip_serializing_if = "unset")]
    pub from: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub order: f64,
    #[serde(flatten)]
    #[cfg_attr(feature = "schema", schemars(skip))]
    pub extra: Map<String, Value>,
}

impl Default for Rule {
    fn default() -> Self {
        let what = What::Has { of: Which::default(), needs: vec![Need::Owner] };
        Rule { name: String::new(), why: String::new(), severity: Severity::Medium, off: false, check: Check::Known(what.into()), except: BTreeMap::new(), from: String::new(), order: 0.0, extra: Map::new() }
    }
}

/// The kinds of things that a rule refers to.
pub type Refers<'a> = Vec<(Kind, &'a mut Id)>;

impl Which {
    fn refers<'a>(&'a mut self, out: &mut Refers<'a>) {
        let mut all = |k: Kind, l: &'a mut Vec<Id>| out.extend(l.iter_mut().map(|i| (k, i)));
        all(Kind::Object, &mut self.objects);
        all(Kind::Tag, &mut self.tags);
        all(Kind::Object, &mut self.groups);
        all(Kind::Domain, &mut self.domains);
        all(Kind::Team, &mut self.teams);
        all(Kind::Technology, &mut self.technologies);
    }
}

impl What {
    /// Whether it's about files, and not about the model.
    pub fn is_of_code(&self) -> bool {
        matches!(self, What::Text { .. } | What::FileNames { .. } | What::Imports { .. })
    }

    /// The word for it in files.
    pub fn id(&self) -> &'static str {
        match self {
            What::Names { .. } => "names",
            What::Uses { .. } => "uses",
            What::Shared { .. } => "shared",
            What::Has { .. } => "has",
            What::LinesHave { .. } => "lines-have",
            What::Tagged { .. } => "tagged",
            What::MadeWith { .. } => "made-with",
            What::NoRings { .. } => "no-rings",
            What::Levels { .. } => "levels",
            What::AtMost { .. } => "at-most",
            What::Text { .. } => "text",
            What::FileNames { .. } => "file-names",
            What::Imports { .. } => "imports",
        }
    }

    /// All ids in it, each with the kind of what it's of.
    pub fn refers(&mut self) -> Refers<'_> {
        let mut out = vec![];
        match self {
            What::Names { of, .. } | What::Shared { of, .. } | What::Has { of, .. } | What::NoRings { of } | What::Levels { of, .. } | What::AtMost { of, .. } => of.refers(&mut out),
            What::Uses { from, to, .. } | What::LinesHave { from, to, .. } => {
                from.refers(&mut out);
                to.refers(&mut out);
            }
            What::Tagged { of, tags, group } => {
                of.refers(&mut out);
                out.extend(tags.iter_mut().map(|t| (Kind::Tag, t)));
                out.extend(group.iter_mut().map(|g| (Kind::TagGroup, g)));
            }
            What::MadeWith { of, technologies, .. } => {
                of.refers(&mut out);
                out.extend(technologies.iter_mut().map(|t| (Kind::Technology, t)));
            }
            What::Text { .. } | What::FileNames { .. } | What::Imports { .. } => {}
        }
        out
    }

    /// The parts that say which objects it's about.
    pub fn which_mut(&mut self) -> Vec<&mut Which> {
        match self {
            What::Names { of, .. } | What::Shared { of, .. } | What::Has { of, .. } | What::NoRings { of } | What::Levels { of, .. } | What::AtMost { of, .. } | What::Tagged { of, .. } | What::MadeWith { of, .. } => vec![of],
            What::Uses { from, to, .. } | What::LinesHave { from, to, .. } => vec![from, to],
            _ => vec![],
        }
    }
}

impl Rule {
    pub fn new(name: &str, severity: Severity, what: What) -> Rule {
        Rule { name: name.into(), severity, check: Check::Known(what.into()), ..Default::default() }
    }

    pub fn what(&self) -> Option<&What> {
        match &self.check {
            Check::Known(w) => Some(w),
            Check::Newer(_) => None,
        }
    }

    pub fn is_of_code(&self) -> bool {
        self.what().is_some_and(What::is_of_code)
    }

    /// The same with other ids for what it's about.
    pub(super) fn remap(&mut self, ids: &HashMap<Id, Id>) {
        if let Check::Known(w) = &mut self.check {
            w.refers().into_iter().for_each(|(_, i)| if let Some(n) = ids.get(i) { *i = n.clone() });
        }
        self.except = std::mem::take(&mut self.except).into_iter().map(|(k, e)| (ids.get(&k).cloned().unwrap_or(k), e)).collect();
    }

    /// Whether something that it's about is no longer there.
    pub fn is_adrift(&self, m: &Model) -> bool {
        self.what().is_some_and(|w| w.clone().refers().iter().any(|(k, i)| m.get(*k, i).is_none()))
    }

    /// Why it can't be told, if so. In plain English, and to be put behind "because".
    pub fn trouble(&self, m: &Model) -> Option<Text> {
        let text = |key, english, values: &[(&'static str, String)]| Some(Text::new(key, english, values));
        let Some(what) = self.what() else { return text("arch.rule_newer", "a newer version of the app made it", &[]) };
        let mut w = what.clone();
        if w.refers().iter().any(|(k, i)| m.get(*k, i).is_none()) {
            return text("arch.rule_about_gone", "something that it's about is gone", &[]);
        }
        let bad = |what: &'static str, e: String| text("arch.rule_pattern", "“{what}” can't be understood: {why}", &[("what", what.into()), ("why", e)]);
        for x in w.which_mut() {
            if let Err(e) = super::code::pattern(&x.name) {
                return bad("name", e);
            }
        }
        let empty = || text("arch.rule_empty", "it doesn't say yet what's to be so", &[]);
        let (patterns, globs): (Vec<&String>, Vec<&String>) = match &w {
            What::Names { like, .. } if like.is_empty() => return empty(),
            What::Names { like, .. } => (vec![like], vec![]),
            What::Has { needs, .. } if needs.is_empty() => return empty(),
            What::LinesHave { needs, .. } if needs.is_empty() => return empty(),
            What::Tagged { tags, group: None, .. } if tags.is_empty() => return empty(),
            What::MadeWith { rings, technologies, .. } if rings.is_empty() && technologies.is_empty() => return empty(),
            What::Text { never, always, .. } if never.is_empty() && always.is_empty() => return empty(),
            What::Text { files, never, always } => (vec![never, always], vec![files]),
            What::FileNames { like, .. } if like.is_empty() => return empty(),
            What::FileNames { files, like, .. } => (vec![like], vec![files]),
            What::Imports { paths, modules, .. } if paths.trim().is_empty() && modules.iter().all(|m| m.trim().is_empty()) => return empty(),
            What::Imports { files, paths, .. } => (vec![], vec![files, paths]),
            _ => (vec![], vec![]),
        };
        patterns.into_iter().find_map(|p| super::code::pattern(p).err()).and_then(|e| bad("pattern", e)).or_else(|| globs.into_iter().find_map(|g| super::code::Glob::new(g).err()).and_then(|e| bad("files", e)))
    }
}

/// Something that isn't as a rule wants it.
#[derive(Clone, Debug, PartialEq)]
pub struct Breach {
    pub rule: Id,
    pub severity: Severity,
    /// The same for as long as it's about the same.
    pub key: String,
    pub text: Text,
    /// What it's about, the most important first.
    pub objects: Vec<Id>,
    pub connections: Vec<Id>,
    /// For code: the repository, the file and the line.
    pub file: Option<(Id, String, Option<usize>)>,
    /// Set if it's left as it is.
    pub except: Option<Except>,
}

/// How a rule came out.
#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Kept,
    /// How often it's broken, without what's left as it is.
    Broken(usize),
    Off,
    /// It can't be told. Has why.
    Unclear(Text),
    /// It's about code, and there's none to look at.
    NoCode,
}

/// What came of looking at rules.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    /// The most severe first.
    pub breaches: Vec<Breach>,
    pub states: BTreeMap<Id, State>,
    pub objects: usize,
    pub connections: usize,
    pub files: usize,
    /// Files that weren't read, by why: how many, and the first few.
    pub left_out: BTreeMap<&'static str, (usize, Vec<String>)>,
    /// Whether there's more than what's told of.
    pub cut: bool,
}

impl Outcome {
    /// Those that aren't left as they are.
    pub fn open(&self) -> impl Iterator<Item = &Breach> {
        self.breaches.iter().filter(|b| b.except.is_none())
    }

    /// Puts what another look came to with it.
    pub fn and(mut self, more: Outcome) -> Outcome {
        self.breaches.extend(more.breaches);
        for (r, s) in more.states {
            match self.states.get(&r) {
                Some(State::NoCode) | None => drop(self.states.insert(r, s)),
                _ => {}
            }
        }
        (self.objects, self.connections, self.files) = (self.objects.max(more.objects), self.connections.max(more.connections), self.files + more.files);
        self.left_out.extend(more.left_out);
        self.cut |= more.cut;
        self
    }

    /// Counts what came of one rule, and keeps as much of it as is told.
    fn put(&mut self, id: &Id, rule: &Rule, mut l: Vec<Breach>) {
        let open = l.iter().filter(|b| b.except.is_none()).count();
        if l.len() > MOST_BREACHES {
            // what's left as it is goes first
            l.sort_by_key(|b| b.except.is_some());
            l.truncate(MOST_BREACHES);
            self.cut = true;
        }
        l.iter_mut().for_each(|b| b.severity = rule.severity);
        self.states.insert(id.clone(), if open == 0 { State::Kept } else { State::Broken(open) });
        self.breaches.extend(l);
    }

    fn sort(&mut self, m: &Model) {
        let order = |r: &Id| m.landscape.rules.get(r).map(|x| (x.order, x.name.to_lowercase()));
        let place: HashMap<&Id, usize> = {
            let mut all: Vec<&Id> = m.landscape.rules.keys().collect();
            all.sort_by(|a, b| { let (a, b) = (order(a), order(b)); a.as_ref().map(|x| x.0).partial_cmp(&b.as_ref().map(|x| x.0)).unwrap_or(std::cmp::Ordering::Equal).then_with(|| a.map(|x| x.1).cmp(&b.map(|x| x.1))) });
            all.into_iter().enumerate().map(|(i, r)| (r, i)).collect()
        };
        self.breaches.sort_by_cached_key(|b| {
            let name = b.objects.first().map(|o| m.path_of(o).to_lowercase()).unwrap_or_default();
            (b.severity, place.get(&b.rule).copied(), b.file.clone(), name, b.key.clone())
        });
    }
}

/// The rules of a landscape in the order they're listed.
pub fn in_order(m: &Model) -> Vec<(&Id, &Rule)> {
    let mut all: Vec<(&Id, &Rule)> = m.landscape.rules.iter().collect();
    all.sort_by(|a, b| a.1.order.total_cmp(&b.1.order).then_with(|| a.1.name.to_lowercase().cmp(&b.1.name.to_lowercase())).then_with(|| a.0.cmp(b.0)));
    all
}
