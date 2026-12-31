//! What's worth a look in how things are put together: rings, single points, too many connections and the like. It's worked out from
//! the model alone, so the same model always gives the same.
//!
//! Something in a system stands for that system towards all that's outside of it. So each connection is looked at between the two
//! things right next to each other that its ends are in, or are: the systems of two apps in different ones, and else the apps
//! themselves. What was removed isn't looked at, and neither are groups and where things run.

use super::overlay::status_id;
use super::relation::told_by_name;
use super::{Connection, Direction, Graph, Id, Kind, Model, Object, ObjectKind, Relation, Status, Subtype, suggested};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::Arc;

/// What's looked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum Rule {
    /// Things that need each other in a ring.
    Ring,
    /// One thing that many others need.
    SinglePoint,
    /// Something outside that's connected with a database.
    OutsideAtData,
    /// Something that's gone, or on its way out, and is still needed.
    StillNeeded,
    /// A store that several systems write to.
    SharedStore,
    ManyIn,
    ManyOut,
    /// In and out together, where neither is too many by itself.
    ManyInAll,
    /// Something without any connection.
    Alone,
    /// Names that differ only in case, signs or a letter.
    AlmostTheSame,
    NoDescription,
    /// A channel that messages go into, and nobody takes them out.
    NobodyConsumes,
    /// The other way round.
    NobodyProduces,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum Severity {
    High,
    Medium,
    Low,
}

impl Severity {
    pub const ALL: [Severity; 3] = [Severity::High, Severity::Medium, Severity::Low];

    pub fn name(self) -> &'static str {
        match self {
            Severity::High => "High",
            Severity::Medium => "Medium",
            Severity::Low => "Low",
        }
    }
}

impl Rule {
    pub const ALL: [Rule; 13] = {
        use Rule::*;
        [Ring, SinglePoint, OutsideAtData, StillNeeded, SharedStore, ManyIn, ManyOut, ManyInAll, Alone, NobodyConsumes, NobodyProduces, AlmostTheSame, NoDescription]
    };

    /// As it's in files.
    pub fn id(self) -> &'static str {
        match self {
            Rule::Ring => "ring",
            Rule::SinglePoint => "single-point",
            Rule::OutsideAtData => "outside-at-data",
            Rule::StillNeeded => "still-needed",
            Rule::SharedStore => "shared-store",
            Rule::ManyIn => "many-in",
            Rule::ManyOut => "many-out",
            Rule::ManyInAll => "many-in-all",
            Rule::Alone => "alone",
            Rule::AlmostTheSame => "almost-the-same",
            Rule::NoDescription => "no-description",
            Rule::NobodyConsumes => "nobody-consumes",
            Rule::NobodyProduces => "nobody-produces",
        }
    }

    /// In plain English.
    pub fn name(self) -> &'static str {
        match self {
            Rule::Ring => "Rings of dependencies",
            Rule::SinglePoint => "Single points that many depend on",
            Rule::OutsideAtData => "Outsiders at a database",
            Rule::StillNeeded => "Gone or going, but still needed",
            Rule::SharedStore => "Stores that several systems write to",
            Rule::ManyIn => "Many connections in",
            Rule::ManyOut => "Many connections out",
            Rule::ManyInAll => "Many connections in all",
            Rule::Alone => "Without any connection",
            Rule::AlmostTheSame => "Almost the same name",
            Rule::NoDescription => "Without a description",
            Rule::NobodyConsumes => "Channels that nobody takes from",
            Rule::NobodyProduces => "Channels that nobody puts into",
        }
    }

    /// From how many on something is found, unless a landscape says otherwise. For those that aren't about a number it's 1 for yes, and
    /// for descriptions how far down they're looked for: 1 for systems, 2 with apps and stores, 3 with components.
    pub fn usual(self) -> u32 {
        match self {
            Rule::SinglePoint => 5,
            Rule::ManyIn | Rule::ManyOut => 8,
            Rule::ManyInAll => 12,
            Rule::SharedStore | Rule::NoDescription => 2,
            _ => 1,
        }
    }

    /// The least and the most that a limit can be, besides 0 for not looking for it. The same where it's only yes or no.
    pub fn range(self) -> (u32, u32) {
        match self {
            Rule::SinglePoint | Rule::ManyIn | Rule::ManyOut | Rule::ManyInAll => (2, 200),
            Rule::SharedStore => (2, 20),
            Rule::NoDescription => (1, 3),
            _ => (1, 1),
        }
    }
}

/// What a landscape says about its findings: other limits, and what became of some.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Checks {
    /// Limits that aren't the usual ones, by the word for the rule. 0 is for not looking for it.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub limits: BTreeMap<String, u32>,
    /// By the key of the finding.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub notes: BTreeMap<String, Note>,
    #[serde(flatten)]
    #[cfg_attr(feature = "schema", schemars(skip))]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Note {
    /// The team that looks after it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub team: Option<Id>,
    /// Set if it stays as it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left: Option<Left>,
    /// What it was about when this was said. With anything new in it, it's no longer left as it is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub about: Vec<String>,
    #[serde(flatten)]
    #[cfg_attr(feature = "schema", schemars(skip))]
    pub extra: Map<String, Value>,
}

/// Why something was left as it is.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Left {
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

impl Checks {
    pub fn limit(&self, r: Rule) -> u32 {
        let (least, most) = r.range();
        match self.limits.get(r.id()) {
            Some(0) => 0,
            Some(n) => (*n).clamp(least, most),
            None => r.usual(),
        }
    }

    /// The same with other ids for what it's about.
    pub(super) fn remap(&mut self, ids: &HashMap<Id, Id>) {
        let other = |id: &str| ids.get(id).cloned().unwrap_or_else(|| id.into());
        self.notes = std::mem::take(&mut self.notes).into_iter().map(|(k, mut n)| {
            n.team = n.team.as_deref().map(other);
            n.about.iter_mut().for_each(|a| *a = other(a));
            (k.split(':').map(other).collect::<Vec<_>>().join(":"), n)
        }).collect();
    }
}

/// A text with what's to be put in it, so that it can be in another language as well.
#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    pub key: &'static str,
    pub english: &'static str,
    pub values: Vec<(&'static str, String)>,
}

impl Text {
    pub(super) fn new(key: &'static str, english: &'static str, values: &[(&'static str, String)]) -> Text {
        Text { key, english, values: values.to_vec() }
    }

    pub fn plain(&self) -> String {
        self.values.iter().fold(self.english.to_string(), |s, (k, v)| s.replace(&format!("{{{k}}}"), v))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Finding {
    /// Stays the same for as long as it's about the same.
    pub key: String,
    pub rule: Rule,
    pub severity: Severity,
    /// What it's about, the most important first. For a ring these are its things in their order.
    pub objects: Vec<Id>,
    pub connections: Vec<Id>,
    /// The channel that it's about, if it's about one. Then `objects` are those that have a part in it, and can be none.
    pub channel: Option<Id>,
    /// How many there are of what's counted.
    pub count: usize,
    pub limit: u32,
    /// Why it's as severe as that.
    pub why: Text,
    /// All that would make it another one if it changed.
    pub about: Vec<String>,
    pub team: Option<Id>,
    /// Set if it stays as it is, and is still the one that was looked at.
    pub left: Option<Left>,
}

/// What a connection is between, seen from outside: its ends and all that they're in, up to what's next to each other.
struct Line<'a> {
    c: &'a Arc<Connection>,
    from: Vec<&'a Arc<Object>>,
    to: Vec<&'a Arc<Object>>,
}

/// An object, what it's in, what that is in, and so on.
pub(super) type Chain<'a> = Vec<&'a Arc<Object>>;

impl<'a> Line<'a> {
    fn outer(&self) -> (&'a Arc<Object>, &'a Arc<Object>) {
        (self.from[self.from.len() - 1], self.to[self.to.len() - 1])
    }

    /// The ways that something is needed: along it, and back as well if it goes both ways. None if it has no direction.
    fn ways(&self) -> Vec<(&Chain<'a>, &Chain<'a>)> {
        match self.c.direction {
            Direction::Outgoing => vec![(&self.from, &self.to)],
            Direction::Both => vec![(&self.from, &self.to), (&self.to, &self.from)],
            Direction::None => vec![],
        }
    }
}

/// An object and what it's in, without the domain.
pub(super) fn chain<'a>(m: &'a Model, id: &str) -> Vec<&'a Arc<Object>> {
    let mut out: Vec<&Arc<Object>> = vec![];
    let mut next = m.objects.get(id);
    while let Some(o) = next.filter(|o| o.kind != ObjectKind::Root && out.len() < 100) {
        out.push(o);
        next = o.parent.as_ref().and_then(|p| m.objects.get(p));
    }
    out
}

/// All that something is in, or itself, is none of one's own.
fn is_outside(chain: &[&Arc<Object>]) -> bool {
    chain.iter().any(|o| o.external)
}

fn quoted(m: &Model, ids: &[Id], most: usize) -> String {
    let mut l: Vec<String> = ids.iter().take(most).map(|i| format!("“{}”", m.name_of(Kind::Object, i))).collect();
    if ids.len() > most {
        l.push(format!("+{}", ids.len() - most));
    }
    l.join(", ")
}

struct Looker<'a> {
    m: &'a Model,
    g: &'a Graph,
    lines: Vec<Line<'a>>,
    out: Vec<Finding>,
}

/// What a finding is about, before it's known what was said about it.
struct Found<'a> {
    rule: Rule,
    key: String,
    severity: Severity,
    objects: Vec<Id>,
    connections: Vec<Id>,
    count: usize,
    why: Text,
    more: Vec<&'a str>,
}

impl<'a> Looker<'a> {
    fn limit(&self, r: Rule) -> usize {
        self.m.landscape.checks.limit(r) as usize
    }

    fn put(&mut self, f: Found) {
        let mut about: Vec<String> = f.objects.iter().chain(&f.connections).cloned().chain(f.more.iter().map(|s| s.to_string())).collect();
        about.sort();
        about.dedup();
        // what's less than it was is still the same, and what's new in it isn't
        let same = |n: &Note| { let was: HashSet<&String> = n.about.iter().collect(); about.iter().all(|a| was.contains(a)) };
        let notes = &self.m.landscape.checks.notes;
        // the first by its id isn't the first any more in a copy
        let elsewhere = || {
            let of = matches!(f.rule, Rule::Ring | Rule::AlmostTheSame).then(|| format!("{}:", f.rule.id()))?;
            notes.range(of.clone()..).take_while(|n| n.0.starts_with(&of)).find(|n| same(n.1))
        };
        let found = notes.get_key_value(&f.key).or_else(elsewhere);
        let note = found.map(|n| n.1);
        let left = note.filter(|n| same(n)).and_then(|n| n.left.clone());
        let key = found.map_or(f.key, |n| n.0.clone());
        self.out.push(Finding {
            limit: self.limit(f.rule) as u32,
            team: note.and_then(|n| n.team.clone()).filter(|t| self.m.teams.contains_key(t)),
            left,
            key,
            rule: f.rule,
            severity: f.severity,
            channel: if matches!(f.rule, Rule::NobodyConsumes | Rule::NobodyProduces) { f.more.first().map(|c| Id::from(*c)) } else { None },
            objects: f.objects,
            connections: f.connections,
            count: f.count,
            why: f.why,
            about,
        });
    }

    /// Those that aren't told of already by something in them.
    fn innermost(&self, all: HashMap<&'a str, usize>) -> Vec<(&'a str, usize)> {
        let mut covered: HashSet<&str> = HashSet::new();
        for id in all.keys() {
            covered.extend(chain(self.m, id).into_iter().skip(1).map(|o| o.id.as_str()));
        }
        let mut out: Vec<(&str, usize)> = all.into_iter().filter(|(id, _)| !covered.contains(id)).collect();
        out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
        out
    }

    // -------------------------------------------------------------------------- rings

    fn rings(&mut self) {
        if self.limit(Rule::Ring) == 0 {
            return;
        }
        let mut number: HashMap<&str, usize> = HashMap::new();
        let mut names: Vec<&'a Arc<Object>> = vec![];
        let mut lines: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
        for (i, l) in self.lines.iter().enumerate() {
            let (a, b) = l.outer();
            // people don't depend on anything the way things do
            if a.kind == ObjectKind::Actor || b.kind == ObjectKind::Actor {
                continue;
            }
            let mut of = |o: &'a Arc<Object>| *number.entry(o.id.as_str()).or_insert_with(|| { names.push(o); names.len() - 1 });
            let (a, b) = (of(a), of(b));
            if l.c.direction != Direction::None {
                lines.entry((a, b)).or_default().push(i);
            }
            if l.c.direction == Direction::Both {
                lines.entry((b, a)).or_default().push(i);
            }
        }
        let mut next: Vec<Vec<usize>> = vec![vec![]; names.len()];
        let mut keys: Vec<&(usize, usize)> = lines.keys().collect();
        keys.sort();
        keys.into_iter().for_each(|(a, b)| next[*a].push(*b));
        let mut found = vec![];
        for part in strong_parts(&next) {
            if let Some(ring) = shortest_ring(&next, &part, &lines) {
                found.push((ring, part));
            }
        }
        for (ring, part) in found {
            let all: Vec<&Arc<Object>> = ring.iter().map(|i| names[*i]).collect();
            // begins with the one whose name does, so that it's always told the same way
            let first = (0..all.len()).min_by_key(|i| (all[*i].name.to_lowercase(), all[*i].id.clone())).unwrap_or(0);
            let ring: Vec<usize> = ring.iter().cycle().skip(first).take(ring.len()).copied().collect();
            let objects: Vec<Id> = ring.iter().map(|i| names[*i].id.clone()).collect();
            let mut own: Vec<Vec<&Line>> = vec![];
            for (i, a) in ring.iter().enumerate() {
                let b = ring[(i + 1) % ring.len()];
                own.push(lines[&(*a, b)].iter().map(|l| &self.lines[*l]).collect());
            }
            // whether what's asked is also what asks, or only something beside it in the same system
            let touches = |x: &str, y: &str| self.m.is_within(x, y) || self.m.is_within(y, x);
            let ends = |l: &Line, into: usize| { let there = l.outer().0.id == names[ring[into]].id; if there { (l.c.to.clone(), l.c.from.clone()) } else { (l.c.from.clone(), l.c.to.clone()) } };
            let tight = (0..ring.len()).all(|i| {
                let (before, after) = (&own[i], &own[(i + 1) % ring.len()]);
                before.iter().any(|x| after.iter().any(|y| { let (come, _) = ends(x, i); let (_, go) = ends(y, (i + 1) % ring.len()); touches(&come, &go) }))
            });
            // if a step of it only has connections that nobody waits for, the ring doesn't hang
            let loose = own.iter().any(|l| l.iter().all(|l| l.c.via.is_some() || l.c.relation.is_some_and(Relation::is_loose)));
            let inner = all.iter().all(|o| matches!(o.kind, ObjectKind::Component | ObjectKind::Code));
            let n = [("n", part.len().to_string())];
            let (severity, why) = match () {
                _ if inner => (Severity::Medium, Text::new("arch.why_ring_inner", "They're parts of the same thing, so they're at least released together. Things that need each other here: {n}.", &n)),
                _ if loose => (Severity::Medium, Text::new("arch.why_ring_loose", "Somewhere in it nobody waits for an answer, so it doesn't hang. What's sent still has to fit all of them. Things that need each other here: {n}.", &n)),
                _ if !tight => (Severity::Medium, Text::new("arch.why_ring_whole", "It's only so for them as a whole: different parts of them do the asking and the answering. Things that need each other here: {n}.", &n)),
                _ => (Severity::High, Text::new("arch.why_ring", "Each one needs the next, so none of them can be changed, started or tested without the others. Things that need each other here: {n}.", &n)),
            };
            let members: BTreeSet<&str> = part.iter().map(|i| names[*i].id.as_str()).collect();
            let mut seen = HashSet::new();
            let connections: Vec<Id> = own.iter().flatten().map(|l| l.c.id.clone()).filter(|c| seen.insert(c.clone())).collect();
            let key = format!("{}:{}", Rule::Ring.id(), members.first().copied().unwrap_or_default());
            self.put(Found { rule: Rule::Ring, key, severity, count: objects.len(), objects, connections, why, more: members.into_iter().collect() });
        }
    }

    // ------------------------------------------------------------------ how many there are

    fn counted(&mut self) {
        let m = self.m;
        let mut needed: HashMap<&'a str, BTreeSet<&'a str>> = HashMap::new();
        let mut into: HashMap<&'a str, Vec<&'a str>> = HashMap::new();
        let mut out: HashMap<&'a str, Vec<&'a str>> = HashMap::new();
        let mut any: HashMap<&'a str, Vec<&'a str>> = HashMap::new();
        for l in &self.lines {
            for (from, to) in l.ways() {
                let who = from[from.len() - 1];
                for o in to {
                    into.entry(&o.id).or_default().push(&l.c.id);
                    if who.kind != ObjectKind::Actor && matches!(o.kind, ObjectKind::System | ObjectKind::App | ObjectKind::Store) {
                        needed.entry(&o.id).or_default().insert(&who.id);
                    }
                }
                from.iter().for_each(|o| out.entry(&o.id).or_default().push(&l.c.id));
            }
            l.from.iter().chain(&l.to).for_each(|o| any.entry(&o.id).or_default().push(&l.c.id));
        }
        // a person has as many connections as they have things to do
        let own = |id: &str| m.objects.get(id).is_some_and(|o| o.kind != ObjectKind::Actor);
        let least = |all: &HashMap<&'a str, usize>, n: usize| -> HashMap<&'a str, usize> { if n == 0 { HashMap::new() } else { all.iter().filter(|(id, k)| **k >= n && own(id)).map(|(a, b)| (*a, *b)).collect() } };
        let ids = |l: &[&str]| l.iter().map(|s| Id::from(*s)).collect::<Vec<_>>();
        let mut told: HashSet<&str> = HashSet::new();
        let limit = self.limit(Rule::SinglePoint);
        for (id, n) in self.innermost(least(&needed.iter().map(|(k, v)| (*k, v.len())).collect(), limit)) {
            told.insert(id);
            let who: Vec<&str> = needed[id].iter().copied().collect();
            let spare = self.spare(id);
            let numbers = [("limit", limit.to_string()), ("twice", (limit * 2).to_string())];
            let (severity, why) = match spare {
                Some((k, place)) => (Severity::Low, Text::new("arch.why_spare", "It runs {n} times in {place}, so one of them can fail.", &[("n", k.to_string()), ("place", place)])),
                None if n >= limit * 2 => (Severity::High, Text::new("arch.why_single_much", "If it fails, so do they. It's twice as many as the limit of {limit}, or more.", &numbers)),
                None => (Severity::Medium, Text::new("arch.why_single", "If it fails, so do they. The limit is {limit}, and from {twice} on it's severe.", &numbers)),
            };
            let who_ids: HashSet<&str> = who.iter().copied().collect();
            let c: Vec<Id> = into[id].iter().filter(|c| self.outer_of(c).is_some_and(|(a, b)| who_ids.contains(a) || who_ids.contains(b))).map(|c| Id::from(*c)).collect();
            self.put(Found { rule: Rule::SinglePoint, key: format!("{}:{id}", Rule::SinglePoint.id()), severity, objects: [vec![Id::from(id)], ids(&who)].concat(), connections: c, count: n, why, more: vec![] });
        }
        for (rule, all) in [(Rule::ManyIn, &into), (Rule::ManyOut, &out), (Rule::ManyInAll, &any)] {
            let limit = self.limit(rule);
            let counts = all.iter().map(|(k, v)| (*k, v.len())).collect();
            for (id, n) in self.innermost(least(&counts, limit)) {
                // the same connections aren't told of twice
                if rule != Rule::ManyOut && told.contains(id) {
                    continue;
                }
                told.insert(id);
                let numbers = [("limit", limit.to_string()), ("twice", (limit * 2).to_string())];
                let (severity, why) = if n >= limit * 2 {
                    (Severity::High, Text::new("arch.why_many_much", "It's twice as many as the limit of {limit}, or more.", &numbers))
                } else {
                    (Severity::Medium, Text::new("arch.why_many", "The limit is {limit}, and from {twice} on it's severe.", &numbers))
                };
                self.put(Found { rule, key: format!("{}:{id}", rule.id()), severity, objects: vec![id.into()], connections: ids(&all[id]), count: n, why, more: vec![] });
            }
        }
    }

    fn outer_of(&self, connection: &str) -> Option<(&'a str, &'a str)> {
        let c = self.m.connections.get(connection)?;
        let (a, b) = sides(chain(self.m, &c.from), chain(self.m, &c.to))?;
        Some((a.last()?.id.as_str(), b.last()?.id.as_str()))
    }

    /// Where something runs more than once, and how often. Nothing if it isn't said, or if it doesn't.
    fn spare(&self, id: &str) -> Option<(u64, String)> {
        let mut by: BTreeMap<&str, u64> = BTreeMap::new();
        for i in self.g.instances(id) {
            *by.entry(self.m.objects[i].domain.as_str()).or_default() += self.m.total_count(i);
        }
        by.into_iter().filter(|e| e.1 > 1).max_by_key(|e| e.1).map(|(place, n)| (n, self.m.place_name(place)))
    }

    // ------------------------------------------------------------------------- stores

    /// Whether something keeps data that others shouldn't get at by themselves. Queues, topics and files are there to be shared.
    fn keeps_data(&self, o: &Object) -> bool {
        o.kind == ObjectKind::Store && matches!(o.subtype.or_else(|| suggested(self.m, o)), None | Some(Subtype::Database | Subtype::Cache | Subtype::Search))
    }

    fn stores(&mut self) {
        let mut outside: BTreeMap<&str, (Vec<Id>, Vec<Id>)> = BTreeMap::new();
        // who's known to write, who might, and by what
        type Writers<'a> = (BTreeSet<&'a str>, BTreeSet<&'a str>, Vec<Id>);
        let mut writing: BTreeMap<&str, Writers> = BTreeMap::new();
        for l in &self.lines {
            for (a, b, along) in [(&l.from, &l.to, true), (&l.to, &l.from, false)] {
                let store = b[0];
                if !self.keeps_data(store) || is_outside(&chain(self.m, &store.id)) {
                    continue;
                }
                let whole = chain(self.m, &a[0].id);
                if is_outside(&whole) {
                    let e = outside.entry(&store.id).or_default();
                    e.0.push(a[0].id.clone());
                    e.1.push(l.c.id.clone());
                }
                let Some(system) = whole.last().filter(|o| o.kind == ObjectKind::System) else { continue };
                let (reads, writes) = told_by_name(l.c);
                let sure = match l.c.relation {
                    Some(r) => if r.writes() && along { Some(true) } else { None },
                    None if along || l.c.direction == Direction::Both => if writes { Some(true) } else if reads { None } else { Some(false) },
                    None => None,
                };
                if let Some(sure) = sure {
                    let e = writing.entry(&store.id).or_default();
                    if sure { e.0.insert(&system.id) } else { e.1.insert(&system.id) };
                    e.2.push(l.c.id.clone());
                }
            }
        }
        if self.limit(Rule::OutsideAtData) > 0 {
            for (store, (mut who, connections)) in outside {
                who.sort();
                who.dedup();
                let why = Text::new("arch.why_outside", "Whoever changes this database has to ask somebody outside first, and nothing stands between them and the data.", &[]);
                let objects = [vec![Id::from(store)], who.clone()].concat();
                self.put(Found { rule: Rule::OutsideAtData, key: format!("{}:{store}", Rule::OutsideAtData.id()), severity: Severity::High, count: who.len(), objects, connections, why, more: vec![] });
            }
        }
        let limit = self.limit(Rule::SharedStore);
        for (store, (sure, maybe, connections)) in writing.into_iter().filter(|_| limit > 0) {
            let all: BTreeSet<&str> = sure.union(&maybe).copied().collect();
            if all.len() < limit {
                continue;
            }
            let (severity, why) = if sure.len() >= limit {
                (Severity::Medium, Text::new("arch.why_shared", "What one of them writes the others have to understand, so its form can only change for all at once.", &[]))
            } else {
                (Severity::Low, Text::new("arch.why_shared_maybe", "It isn't said of all of these whether they write or only read. Give the connections a kind to be sure.", &[]))
            };
            let objects = std::iter::once(store).chain(all.iter().copied()).map(Id::from).collect();
            self.put(Found { rule: Rule::SharedStore, key: format!("{}:{store}", Rule::SharedStore.id()), severity, objects, connections, count: all.len(), why, more: vec![] });
        }
    }

    // --------------------------------------------------------------------- by themselves

    fn still_needed(&mut self) {
        let going = |s: Status| matches!(s, Status::Removed | Status::Deprecated);
        if self.limit(Rule::StillNeeded) == 0 {
            return;
        }
        let mut all: BTreeMap<&str, (BTreeSet<&str>, Vec<Id>)> = BTreeMap::new();
        for c in self.m.connections.values().filter(|c| !going(c.status)) {
            let Some((from, to)) = sides(chain(self.m, &c.from), chain(self.m, &c.to)) else { continue };
            for (a, b) in [(&from, &to), (&to, &from)].into_iter().take(match c.direction { Direction::Both => 2, Direction::Outgoing => 1, Direction::None => 0 }) {
                if chain(self.m, &a[0].id).iter().any(|o| going(o.status)) {
                    continue;
                }
                // the outermost that's going stands for all that's in it
                if let Some(o) = b.iter().rev().find(|o| going(o.status)) {
                    let e = all.entry(&o.id).or_default();
                    e.0.insert(&a[0].id);
                    e.1.push(c.id.clone());
                }
            }
        }
        for (id, (who, connections)) in all {
            let gone = self.m.objects[id].status == Status::Removed;
            let (severity, why) = if gone {
                (Severity::High, Text::new("arch.why_gone", "It's said to run no longer, so either these don't work or the model is wrong.", &[]))
            } else {
                (Severity::Medium, Text::new("arch.why_going", "It can't be switched off before these have something else.", &[]))
            };
            let objects = std::iter::once(id).chain(who.iter().copied()).map(Id::from).collect();
            let key = format!("{}:{id}", Rule::StillNeeded.id());
            self.put(Found { rule: Rule::StillNeeded, key, severity, objects, connections, count: who.len(), why, more: vec![status_id(self.m.objects[id].status)] });
        }
    }

    /// Channels with nobody at one end, or at both. What's removed takes no part any more.
    fn channels(&mut self) {
        let m = self.m;
        for c in m.channels.values() {
            let there = |l: &[Id]| super::channels::present(m, l).map(|o| o.id.clone()).collect::<Vec<_>>();
            let (from, to) = (there(&c.producers), there(&c.consumers));
            let (rule, severity, why) = match (from.is_empty(), to.is_empty()) {
                (false, false) => continue,
                (false, true) => (Rule::NobodyConsumes, Severity::Medium, Text::new("arch.why_no_consumer", "What's put in there is made and kept for nobody, or it isn't said yet who uses it.", &[])),
                (true, false) => (Rule::NobodyProduces, Severity::Medium, Text::new("arch.why_no_producer", "Those that wait for something there never get anything, or it isn't said yet where it comes from.", &[])),
                // said once, and not twice
                (true, true) => (Rule::NobodyProduces, Severity::Low, Text::new("arch.why_nobody", "Neither is it said who puts something in, nor who takes it out.", &[])),
            };
            if self.limit(rule) == 0 {
                continue;
            }
            let objects: Vec<Id> = c.object.iter().filter(|o| m.objects.contains_key(*o)).cloned().chain(from).chain(to).collect();
            self.put(Found { rule, key: format!("{}:{}", rule.id(), c.id), severity, count: objects.len(), objects, connections: vec![], why, more: vec![&c.id] });
        }
    }

    fn alone(&mut self) {
        if self.limit(Rule::Alone) == 0 {
            return;
        }
        let mut joined: HashSet<&str> = HashSet::new();
        for l in &self.lines {
            joined.extend(l.from.iter().chain(&l.to).map(|o| o.id.as_str()));
        }
        for v in self.m.connections.values().filter_map(|c| c.via.as_ref()) {
            joined.extend(chain(self.m, v).iter().map(|o| o.id.as_str()));
        }
        let counts = |o: &Object| matches!(o.kind, ObjectKind::Actor | ObjectKind::System | ObjectKind::App | ObjectKind::Store | ObjectKind::Component) && matches!(o.status, Status::Live | Status::Deprecated);
        // the domain stands for all that's right in one of these
        let place = |o: &Object| o.parent.as_ref().filter(|p| self.m.objects.get(*p).is_some_and(|p| p.kind != ObjectKind::Root)).cloned();
        let mut beside: HashMap<Option<Id>, usize> = HashMap::new();
        self.m.objects.values().filter(|o| counts(o)).for_each(|o| *beside.entry(place(o)).or_default() += 1);
        let is = |o: &Object| counts(o) && !joined.contains(o.id.as_str());
        let all: Vec<&Arc<Object>> = self.m.objects.values().filter(|o| is(o) && beside[&place(o)] > 1 && !chain(self.m, &o.id).iter().skip(1).any(|p| is(p))).collect();
        for o in all {
            let small = matches!(o.kind, ObjectKind::Actor | ObjectKind::Component);
            let (severity, why) = if small {
                (Severity::Low, Text::new("arch.why_alone_small", "Nobody can tell from the model what it's there for.", &[]))
            } else {
                (Severity::Medium, Text::new("arch.why_alone", "Either something isn't in the model yet, or nobody needs it any more.", &[]))
            };
            self.put(Found { rule: Rule::Alone, key: format!("{}:{}", Rule::Alone.id(), o.id), severity, objects: vec![o.id.clone()], connections: vec![], count: 0, why, more: vec![] });
        }
    }

    fn undescribed(&mut self) {
        let deep = self.limit(Rule::NoDescription);
        let counts = |k: ObjectKind| match k {
            ObjectKind::System => deep > 0,
            ObjectKind::App | ObjectKind::Store => deep > 1,
            ObjectKind::Component => deep > 2,
            _ => false,
        };
        let blank = |o: &&Arc<Object>| counts(o.kind) && o.status != Status::Removed && o.description.trim().is_empty() && o.caption.trim().is_empty();
        for o in self.m.objects.values().filter(blank) {
            let why = Text::new("arch.why_undescribed", "Whoever is new here has only its name to go by.", &[]);
            self.put(Found { rule: Rule::NoDescription, key: format!("{}:{}", Rule::NoDescription.id(), o.id), severity: Severity::Low, objects: vec![o.id.clone()], connections: vec![], count: 0, why, more: vec![] });
        }
    }

    // --------------------------------------------------------------------------- names

    fn alike(&mut self) {
        if self.limit(Rule::AlmostTheSame) == 0 {
            return;
        }
        let counts = |o: &&Arc<Object>| matches!(o.kind, ObjectKind::Actor | ObjectKind::System | ObjectKind::App | ObjectKind::Store | ObjectKind::Component) && o.status != Status::Removed;
        // each spelling once, with those that have it
        let mut spelled: BTreeMap<&str, Vec<&Arc<Object>>> = BTreeMap::new();
        self.m.objects.values().filter(counts).for_each(|o| spelled.entry(o.name.trim()).or_default().push(o));
        let mut plain: BTreeMap<Vec<char>, Vec<&str>> = BTreeMap::new();
        for s in spelled.keys() {
            let p: Vec<char> = s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect();
            if !p.is_empty() {
                plain.entry(p).or_default().push(s);
            }
        }
        let names: Vec<&Vec<char>> = plain.keys().collect();
        // whatever is one letter away from another is the same as that without one letter of each
        let mut less: HashMap<Vec<char>, Vec<usize>> = HashMap::new();
        for (i, n) in names.iter().enumerate().filter(|n| n.1.len() >= LONG_ENOUGH) {
            less.entry((*n).clone()).or_default().push(i);
            for at in 0..n.len() {
                if at > 0 && n[at] == n[at - 1] {
                    continue;
                }
                let mut s = (*n).clone();
                s.remove(at);
                less.entry(s).or_default().push(i);
            }
        }
        let mut near: BTreeSet<(usize, usize)> = BTreeSet::new();
        for l in less.values().filter(|l| l.len() > 1 && l.len() < 200) {
            for (k, i) in l.iter().enumerate() {
                for j in l[k + 1..].iter().filter(|j| *j != i) {
                    let (a, b) = (*i.min(j), *i.max(j));
                    if !near.contains(&(a, b)) && is_typo(names[a], names[b]) {
                        near.insert((a, b));
                    }
                }
            }
        }
        let of = |i: usize| -> Vec<&'a Arc<Object>> { plain[names[i]].iter().flat_map(|s| spelled[s].iter().copied()).collect() };
        // something in another of nearly that name is most often on purpose
        let kin = |a: &Object, b: &Object| self.m.is_within(&a.id, &b.id) || self.m.is_within(&b.id, &a.id);
        let mut out: Vec<(Vec<&Arc<Object>>, bool)> = vec![];
        for i in 0..names.len() {
            let l = of(i);
            if plain[names[i]].len() > 1 && l.iter().enumerate().any(|(k, a)| l[k + 1..].iter().any(|b| a.name.trim() != b.name.trim() && !kin(a, b))) {
                out.push((l, false));
            }
        }
        for (a, b) in near {
            let (x, y) = (of(a), of(b));
            let lettered = names[a].len() == names[b].len() && x.iter().chain(&y).any(|o| is_lettered(&o.name));
            if !lettered && x.iter().any(|x| y.iter().any(|y| !kin(x, y))) {
                out.push((x.into_iter().chain(y).collect(), true));
            }
        }
        for (mut l, typo) in out {
            l.sort_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id)));
            let why = if typo {
                Text::new("arch.why_typo", "They differ in one letter only, so one of them may be a slip, or both the same thing.", &[])
            } else {
                Text::new("arch.why_same", "They differ only in case, spaces or signs, so they may be the same thing twice.", &[])
            };
            let objects: Vec<Id> = l.iter().map(|o| o.id.clone()).collect();
            let least = objects.iter().min().cloned().unwrap_or_default();
            let more: Vec<&str> = l.iter().map(|o| o.name.as_str()).collect();
            let key = format!("{}:{least}:{}", Rule::AlmostTheSame.id(), objects.iter().max().cloned().unwrap_or_default());
            self.put(Found { rule: Rule::AlmostTheSame, key, severity: Severity::Low, count: l.len(), objects, connections: vec![], why, more });
        }
    }
}

/// Shorter names differ in a letter for good reasons.
const LONG_ENOUGH: usize = 6;

/// Whether two names are the same but for one slip: a letter that's missing, another one, or two that changed places. Another number, a
/// plural and another first letter are no slips.
fn is_typo(a: &[char], b: &[char]) -> bool {
    let (a, b) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    if a == b || b.len() - a.len() > 1 || a.len() < LONG_ENOUGH {
        return false;
    }
    let same = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    if same == 0 {
        return false;
    }
    let tail = |a: &[char], b: &[char]| a == b;
    if a.len() < b.len() {
        let more = b[same];
        return tail(&a[same..], &b[same + 1..]) && !more.is_ascii_digit() && !(same == a.len() && matches!(more, 's' | 'n'));
    }
    let digit = a[same].is_ascii_digit() || b[same].is_ascii_digit();
    let other = tail(&a[same + 1..], &b[same + 1..]) && !digit;
    let swapped = same + 1 < a.len() && a[same] == b[same + 1] && a[same + 1] == b[same] && tail(&a[same + 2..], &b[same + 2..]);
    other || swapped && !digit
}

/// Whether the last word is only a letter, which tells two apart, as in `Zone A` and `Zone B`.
fn is_lettered(name: &str) -> bool {
    name.split(|c: char| !c.is_alphanumeric()).rfind(|w| !w.is_empty()).is_some_and(|w| w.chars().count() == 1)
}

/// What two chains don't have in common, or nothing if one is in the other.
pub(super) fn sides<'a>(mut a: Chain<'a>, mut b: Chain<'a>) -> Option<(Chain<'a>, Chain<'a>)> {
    while let (Some(x), Some(y)) = (a.last(), b.last()) {
        if x.id != y.id {
            break;
        }
        a.pop();
        b.pop();
    }
    (!a.is_empty() && !b.is_empty()).then_some((a, b))
}

/// Parts of a graph in which each leads to each other, of two or more (Tarjan, without calling itself).
pub(super) fn strong_parts(next: &[Vec<usize>]) -> Vec<Vec<usize>> {
    const NEW: usize = usize::MAX;
    let n = next.len();
    let (mut index, mut low, mut on) = (vec![NEW; n], vec![0; n], vec![false; n]);
    let (mut stack, mut out, mut count) = (vec![], vec![], 0);
    for s in 0..n {
        if index[s] != NEW {
            continue;
        }
        let mut way = vec![(s, 0)];
        while let Some((v, i)) = way.pop() {
            if i == 0 {
                (index[v], low[v], on[v]) = (count, count, true);
                count += 1;
                stack.push(v);
            }
            if let Some(w) = next[v].get(i) {
                way.push((v, i + 1));
                if index[*w] == NEW {
                    way.push((*w, 0));
                } else if on[*w] {
                    low[v] = low[v].min(index[*w]);
                }
                continue;
            }
            if low[v] == index[v] {
                let mut part = vec![];
                while let Some(w) = stack.pop() {
                    on[w] = false;
                    part.push(w);
                    if w == v {
                        break;
                    }
                }
                if part.len() > 1 {
                    part.sort();
                    out.push(part);
                }
            }
            if let Some((p, _)) = way.last() {
                low[*p] = low[*p].min(low[v]);
            }
        }
    }
    out
}

/// The shortest ring in a part where each leads to each other, or nothing if it's only held together by connections that go both ways. One
/// such connection is no ring by itself.
pub(super) fn shortest_ring(next: &[Vec<usize>], part: &[usize], lines: &HashMap<(usize, usize), Vec<usize>>) -> Option<Vec<usize>> {
    let inside: HashSet<usize> = part.iter().copied().collect();
    // whether going there and back is by the very same connection
    let same = |a: usize, b: usize| matches!((lines.get(&(a, b)), lines.get(&(b, a))), (Some(x), Some(y)) if x.len() == 1 && x == y);
    // those at the end of such a line are in no ring, and neither are those that only have these left then
    let mut left: HashMap<usize, HashSet<usize>> = part.iter().map(|v| (*v, next[*v].iter().copied().filter(|w| inside.contains(w)).collect())).collect();
    let back: HashMap<usize, Vec<usize>> = part.iter().fold(HashMap::new(), |mut h: HashMap<usize, Vec<usize>>, v| { left[v].iter().for_each(|w| h.entry(*w).or_default().push(*v)); h });
    let mut ends: Vec<usize> = part.to_vec();
    while let Some(v) = ends.pop() {
        let Some(l) = left.get(&v) else { continue };
        let into = back.get(&v).into_iter().flatten().filter(|p| left.get(p).is_some_and(|l| l.contains(&v))).count();
        let only = match (l.len(), l.iter().next()) {
            (1, Some(w)) if into == 1 && same(v, *w) => Some(*w),
            (0, _) => None,
            _ => continue,
        };
        left.remove(&v);
        if let Some(w) = only {
            left.get_mut(&w).into_iter().for_each(|l| { l.remove(&v); });
            ends.push(w);
        }
    }
    // every ring has something in it that also leads elsewhere, unless all there is is one ring
    let mut starts: Vec<usize> = left.iter().filter(|(_, l)| l.len() > 1).map(|e| *e.0).collect();
    starts.extend(if starts.is_empty() { left.keys().min().copied() } else { None });
    starts.sort();
    let mut best: Option<Vec<usize>> = None;
    // the way from one to another in fewer steps than `most`, without going straight there if that's not to be
    let way = |from: usize, to: usize, most: usize, straight: bool| -> Option<Vec<usize>> {
        let mut came: HashMap<usize, usize> = HashMap::from([(from, from)]);
        let mut queue = VecDeque::from([(from, 0)]);
        while let Some((v, d)) = queue.pop_front() {
            if d + 1 >= most {
                return None;
            }
            for w in next[v].iter().filter(|w| left.contains_key(w)) {
                if v == from && *w == to && !straight || came.contains_key(w) {
                    continue;
                }
                came.insert(*w, v);
                if *w == to {
                    let mut out = vec![to];
                    while out[out.len() - 1] != from {
                        out.push(came[&out[out.len() - 1]]);
                    }
                    out.reverse();
                    return Some(out);
                }
                queue.push_back((*w, d + 1));
            }
        }
        None
    };
    for s in &starts {
        let mut most = best.as_ref().map_or(usize::MAX, Vec::len);
        if most == 2 {
            break;
        }
        // all that lead back here are looked for at once, but for those that would go back by the way they came
        let mut came: HashMap<usize, usize> = HashMap::from([(*s, *s)]);
        let mut queue = VecDeque::from([(*s, 0usize)]);
        'all: while let Some((v, d)) = queue.pop_front() {
            if d + 1 >= most {
                break;
            }
            for w in next[v].iter().filter(|w| left.contains_key(w)) {
                if w == s {
                    if d == 1 && same(*s, v) {
                        continue;
                    }
                    let mut out = vec![v];
                    while out[out.len() - 1] != *s {
                        out.push(came[&out[out.len() - 1]]);
                    }
                    out.reverse();
                    best = Some(out);
                    break 'all;
                }
                if !came.contains_key(w) {
                    came.insert(*w, v);
                    queue.push_back((*w, d + 1));
                }
            }
        }
        for u in next[*s].iter().filter(|u| left.contains_key(u) && same(*s, **u)) {
            most = best.as_ref().map_or(usize::MAX, Vec::len);
            if let Some(w) = way(*s, *u, most.saturating_sub(1).max(1), false) {
                best = Some(w);
            }
        }
    }
    best
}

/// All that's found in a model, or what's about something in a domain. The most severe first. Those that were left as they are are in
/// it too, and say so.
pub fn findings(m: &Model, g: &Graph, domain: Option<&str>) -> Vec<Finding> {
    let gone = |l: &[&Arc<Object>]| l.iter().any(|o| o.status == Status::Removed);
    let there = |c: &&Arc<Connection>| c.status != Status::Removed;
    let lines = m.connections.values().filter(there).filter_map(|c| {
        let (a, b) = (chain(m, &c.from), chain(m, &c.to));
        let plain = |l: &[&Arc<Object>]| l.first().is_some_and(|o| !o.kind.is_deployed() && o.kind != ObjectKind::Group);
        if gone(&a) || gone(&b) || !plain(&a) || !plain(&b) {
            return None;
        }
        let (from, to) = sides(a, b)?;
        Some(Line { c, from, to })
    });
    let mut l = Looker { m, g, lines: lines.collect(), out: vec![] };
    l.rings();
    l.counted();
    l.stores();
    l.still_needed();
    l.alone();
    l.channels();
    l.undescribed();
    l.alike();
    let mut out = l.out;
    out.retain(|f| domain.is_none_or(|d| f.objects.iter().any(|o| m.objects.get(o).is_some_and(|o| o.domain == d))));
    let name = |f: &Finding| f.channel.as_ref().map(|c| m.name_of(Kind::Channel, c)).or_else(|| f.objects.first().map(|o| m.path_of(o))).unwrap_or_default().to_lowercase();
    out.sort_by_cached_key(|f| (f.severity, f.rule, std::cmp::Reverse(f.count), name(f), f.key.clone()));
    out
}

impl Finding {
    /// What was found, in one line.
    pub fn title(&self, m: &Model) -> Text {
        if let Some(c) = &self.channel {
            let name = [("name", m.name_of(Kind::Channel, c))];
            return match self.rule {
                Rule::NobodyConsumes => Text::new("arch.found_no_consumer", "Nobody takes messages out of {name}", &name),
                _ => Text::new("arch.found_no_producer", "Nobody puts messages into {name}", &name),
            };
        }
        let name = |i: usize| self.objects.get(i).map(|o| m.name_of(Kind::Object, o)).unwrap_or_default();
        let one = [("name", name(0)), ("n", self.count.to_string())];
        let others = quoted(m, self.objects.get(1..).unwrap_or_default(), 4);
        let with = [("name", name(0)), ("n", self.count.to_string()), ("others", others)];
        match self.rule {
            Rule::Ring => {
                let way: Vec<String> = self.objects.iter().chain(self.objects.first()).map(|o| m.name_of(Kind::Object, o)).collect();
                let way = if way.len() > 8 { [&way[..6], &["…".to_string()], &way[way.len() - 1..]].concat() } else { way };
                Text::new("arch.found_ring", "In a ring: {way}", &[("way", way.join(" > "))])
            }
            Rule::SinglePoint => Text::new("arch.found_single", "{n} others depend on {name}", &one),
            Rule::OutsideAtData => Text::new("arch.found_outside", "{others} from outside straight at {name}", &with),
            Rule::StillNeeded if self.about.iter().any(|a| a == "removed") => Text::new("arch.found_gone", "{name} is removed, but still needed by {others}", &with),
            Rule::StillNeeded => Text::new("arch.found_going", "{name} is deprecated, but still needed by {others}", &with),
            Rule::SharedStore => Text::new("arch.found_shared", "{n} systems write to {name}: {others}", &with),
            Rule::ManyIn => Text::new("arch.found_many_in", "{n} connections lead to {name}", &one),
            Rule::ManyOut => Text::new("arch.found_many_out", "{n} connections start at {name}", &one),
            Rule::ManyInAll => Text::new("arch.found_many", "{name} has {n} connections in all", &one),
            Rule::Alone => Text::new("arch.found_alone", "{name} isn't connected with anything", &one),
            Rule::NoDescription => Text::new("arch.found_undescribed", "{name} has no description", &one),
            // told of by its channel above
            Rule::NobodyConsumes | Rule::NobodyProduces => Text::new("arch.found_channel", "A channel has nobody at one end", &[]),
            Rule::AlmostTheSame => {
                let mut names: Vec<String> = self.objects.iter().map(|o| format!("“{}”", m.name_of(Kind::Object, o))).collect();
                names.dedup();
                Text::new("arch.found_alike", "{names} have almost the same name", &[("names", names.join(", "))])
            }
        }
    }

    /// Whether it's found from a number on.
    pub fn is_counted(&self) -> bool {
        self.rule.range().0 != self.rule.range().1 && self.rule != Rule::NoDescription
    }

    /// What one can do about it.
    pub fn advice(&self) -> Text {
        let (key, english) = match self.rule {
            Rule::Ring => ("arch.do_ring", "Turn one of these connections around, or move what both sides need into something of its own. Where an answer can wait, send a message in place of asking."),
            Rule::SinglePoint => ("arch.do_single", "Run it more than once, or have those that need it go on without it for a while. If it does run more than once, say so where things run, and this gets less severe."),
            Rule::OutsideAtData => ("arch.do_outside", "Put an API of yours in between that gives out only what they need. If it has to be this way, give them a copy to read from."),
            Rule::StillNeeded => ("arch.do_needed", "Lead these connections to what takes its place, or give it back the status that it really has."),
            Rule::SharedStore => ("arch.do_shared", "Have one system own the data, and the others ask that one or be told of changes."),
            Rule::ManyIn => ("arch.do_many_in", "See if it does several things at once, and split it by what the others come for."),
            Rule::ManyOut => ("arch.do_many_out", "See if it knows too much about others. Something in between, or telling of what happened in place of asking everybody, takes some of these away."),
            Rule::ManyInAll => ("arch.do_many", "See if it's really one thing, or if some of what it does belongs somewhere else."),
            Rule::Alone => ("arch.do_alone", "Connect it with what it works with, or take it out if it's gone."),
            Rule::AlmostTheSame => ("arch.do_alike", "If it's one thing, keep one of them and lead the connections there. If they're two, call one something else."),
            Rule::NobodyConsumes => ("arch.do_no_consumer", "Add who takes the messages out. If that's really nobody, stop sending them, or say why they're kept."),
            Rule::NobodyProduces => ("arch.do_no_producer", "Add who puts the messages in. If that's really nobody, those that wait for them can do without."),
            Rule::NoDescription => ("arch.do_undescribed", "Write one sentence on what it's for. A caption is enough."),
        };
        Text::new(key, english, &[])
    }

    /// As others get it: an API, an assistant, or a check in a pipeline.
    pub fn told(&self, m: &Model) -> Value {
        let mut v = json!({
            "key": self.key, "rule": self.rule, "severity": self.severity, "title": self.title(m).plain(), "why": self.why.plain(), "advice": self.advice().plain(),
            "objects": self.objects.iter().map(|o| json!({ "id": o, "name": m.name_of(Kind::Object, o) })).collect::<Vec<_>>(), "connections": self.connections,
        });
        if self.is_counted() {
            (v["count"], v["limit"]) = (json!(self.count), json!(self.limit));
        }
        if let Some(c) = &self.channel {
            v["channel"] = json!({ "id": c, "name": m.name_of(Kind::Channel, c) });
        }
        if let Some(t) = &self.team {
            v["team"] = json!({ "id": t, "name": m.name_of(Kind::Team, t) });
        }
        if let Some(l) = &self.left {
            v["left"] = json!({ "reason": l.reason, "author": l.author, "time": l.time });
        }
        v
    }
}

/// The diagram that shows most of what a finding is about, if there's one that shows any.
pub fn best_diagram(m: &Model, g: &Graph, f: &Finding) -> Option<Id> {
    best_of(m, g, &f.objects, &f.connections)
}

/// The diagram that shows most of these.
pub fn best_of(m: &Model, g: &Graph, objects: &[Id], connections: &[Id]) -> Option<Id> {
    let mut count: BTreeMap<&Id, usize> = BTreeMap::new();
    for o in objects {
        g.shown_in(o).iter().for_each(|d| *count.entry(d).or_default() += 2);
    }
    for c in connections {
        g.drawn_in(c).iter().for_each(|d| *count.entry(d).or_default() += 1);
    }
    // of those that show as much, the one with the least else on it
    let size = |d: &Id| m.diagrams.get(d).map_or(usize::MAX, |d| d.placements.len());
    count.into_iter().max_by_key(|(d, n)| (*n, std::cmp::Reverse(size(d)), std::cmp::Reverse((*d).clone()))).map(|e| e.0.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The length of the shortest ring by trying all ways, each connection used once at most.
    fn shortest(n: usize, all: &[(usize, usize, bool)]) -> Option<usize> {
        fn go(at: usize, start: usize, all: &[(usize, usize, bool)], used: &mut Vec<usize>, seen: &mut Vec<usize>, best: &mut Option<usize>) {
            for (i, (a, b, both)) in all.iter().enumerate() {
                let to = if *a == at { *b } else if *both && *b == at { *a } else { continue };
                if used.contains(&i) {
                    continue;
                }
                if to == start {
                    *best = Some(best.map_or(seen.len(), |x| x.min(seen.len())));
                } else if !seen.contains(&to) {
                    used.push(i);
                    seen.push(to);
                    go(to, start, all, used, seen, best);
                    used.pop();
                    seen.pop();
                }
            }
        }
        let mut best = None;
        (0..n).for_each(|s| go(s, s, all, &mut vec![], &mut vec![s], &mut best));
        best
    }

    #[test]
    fn the_shortest_ring_is_the_one_that_trying_everything_finds() {
        let mut x = 88_172_645_463_325_252u64;
        let mut roll = |n: usize| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x % n as u64) as usize
        };
        let mut with = 0;
        for _ in 0..3000 {
            let n = 2 + roll(6);
            let all: Vec<(usize, usize, bool)> = (0..roll(2 * n) + 1).map(|_| (roll(n), roll(n), roll(3) == 0)).filter(|c| c.0 != c.1).collect();
            let mut lines: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
            for (i, (a, b, both)) in all.iter().enumerate() {
                lines.entry((*a, *b)).or_default().push(i);
                if *both {
                    lines.entry((*b, *a)).or_default().push(i);
                }
            }
            let mut next = vec![vec![]; n];
            lines.keys().for_each(|(a, b)| next[*a].push(*b));
            next.iter_mut().for_each(|l| l.sort());
            let ours = strong_parts(&next).iter().filter_map(|p| shortest_ring(&next, p, &lines)).map(|r| r.len()).min();
            assert_eq!(ours, shortest(n, &all), "{all:?}");
            with += usize::from(ours.is_some());
        }
        assert!(with > 500, "{with}");
    }

    #[test]
    fn slips_are_told_from_what_is_meant() {
        let is = |a: &str, b: &str| is_typo(&a.chars().collect::<Vec<_>>(), &b.chars().collect::<Vec<_>>());
        for (a, b) in [("payments", "paymnets"), ("payments", "paymets"), ("catalogue", "catalogus"), ("inventory", "inventry")] {
            assert!(is(a, b) && is(b, a), "{a} {b}");
        }
        for (a, b) in [("order", "ordre"), ("worker1", "worker2"), ("report", "reports"), ("billing", "filling"), ("payments", "payments"), ("payments", "pay")] {
            assert!(!is(a, b) && !is(b, a), "{a} {b}");
        }
    }
}
