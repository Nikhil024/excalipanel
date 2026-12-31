//! Two numbers for how good a landscape is: how complete it is, and how right it's thought to be.
//!
//! Both are plain shares, with nothing weighed. **How complete:** of all that could be told about what's there, how much is. For each object
//! that's its caption, description, technology, team, a diagram it's on, and a diagram of what's in it if it's of a kind that has one. For
//! each connection it's the name, description, technology and a diagram. These are the gaps of `inventory`, and each counts as one, since
//! nobody can say for others which of them they'd miss most. **How right:** of all objects, connections and diagrams, how many nobody has a
//! reason to doubt. Something with several reasons counts once, so that the number says how much there is to look at, and not how loud it is.
//!
//! The numbers are rounded down, so that 100 % is only said if nothing is left.

use super::inventory::{Filter, Finder, Gap, all_told, has_inside};
use super::talk::{Category, Thread};
use super::{Diagram, Graph, Id, Kind, Model, Object, ObjectKind, Status};
use std::collections::{BTreeMap, BTreeSet};

/// After so many days without anybody opening or changing it, it's no longer known whether something still is as it's told. That's half a
/// year, so that what a team goes through each quarter never gets there, even if it's late once.
pub const LONG: i64 = 182;
const DAY: i64 = 24 * 60 * 60 * 1000;

/// What the numbers are about.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum About {
    #[default]
    All,
    Domain(Id),
    /// What's on a diagram, and the diagram itself.
    Diagram(Id),
}

/// A share of something.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Share {
    pub of: usize,
    pub missing: usize,
}

impl Share {
    /// In percent. Nothing if there's nothing to tell it by.
    pub fn percent(self) -> Option<usize> {
        (self.of > 0).then(|| (self.of - self.missing.min(self.of)) * 100 / self.of)
    }
}

/// What's in a place: its objects without groups and nodes, its connections and its diagrams.
struct There<'a> {
    objects: Vec<&'a Object>,
    connections: Vec<&'a super::Connection>,
    diagrams: Vec<&'a Diagram>,
}

fn there<'a>(m: &'a Model, about: &About) -> There<'a> {
    // nothing is missing in what only holds others together, as in the tables
    let own = |o: &&Object| !matches!(o.kind, ObjectKind::Root | ObjectKind::Group) && !o.kind.is_deployed();
    let objects = m.objects.values().map(|o| &**o).filter(own);
    let connections = m.connections.values().map(|c| &**c);
    let diagrams = m.diagrams.values().map(|d| &**d);
    match about {
        About::All => There { objects: objects.collect(), connections: connections.collect(), diagrams: diagrams.collect() },
        About::Domain(d) => {
            let is_in = |o: &Id| m.objects.get(o).is_some_and(|o| o.domain == *d);
            There {
                objects: objects.filter(|o| o.domain == *d).collect(),
                connections: connections.filter(|c| is_in(&c.from) || is_in(&c.to)).collect(),
                diagrams: diagrams.filter(|x| is_in(&x.scope)).collect(),
            }
        }
        About::Diagram(d) => {
            let Some(d) = m.diagrams.get(d) else { return There { objects: vec![], connections: vec![], diagrams: vec![] } };
            // what runs somewhere is what it's an instance of
            let on: BTreeSet<&Id> = d.placements.values().filter_map(|p| m.objects.get(&p.object)).map(|o| &m.meant(o).id).collect();
            let lines: BTreeSet<&Id> = d.edges.values().map(|e| &e.connection).collect();
            There { objects: objects.filter(|o| on.contains(&o.id)).collect(), connections: connections.filter(|c| lines.contains(&c.id)).collect(), diagrams: vec![d] }
        }
    }
}

/// What isn't known, by what it is.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Complete {
    pub share: Share,
    /// Each gap with those that have it, the most first. Only those that somebody has.
    pub gaps: Vec<(Kind, Gap, Vec<Id>)>,
}

pub fn complete(m: &Model, g: &Graph, about: &About) -> Complete {
    let t = there(m, about);
    let mut out = Complete::default();
    let everywhere = !matches!(about, About::Diagram(_));
    for (kind, list) in [(Kind::Object, Gap::OBJECTS), (Kind::Connection, Gap::CONNECTIONS)] {
        // what's on a diagram is on one
        for gap in list.iter().filter(|x| everywhere || **x != Gap::Diagram) {
            let mut f = Filter::default();
            gap.set(&mut f, true);
            let find = Finder::new(m, g, &f);
            let (asked, l): (usize, Vec<Id>) = match kind {
                Kind::Object => (
                    t.objects.iter().filter(|o| *gap != Gap::Inside || has_inside(g, o)).count(),
                    t.objects.iter().filter(|o| find.object(o)).map(|o| o.id.clone()).collect(),
                ),
                _ => (t.connections.len(), t.connections.iter().filter(|c| find.connection(c)).map(|c| c.id.clone()).collect()),
            };
            out.share.of += asked;
            out.share.missing += l.len();
            if !l.is_empty() {
                out.gaps.push((kind, *gap, l));
            }
        }
    }
    out.gaps.sort_by_key(|x| std::cmp::Reverse(x.2.len()));
    out
}

/// What there's a reason to doubt, by that reason.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Right {
    pub share: Share,
    /// Open comments that say that something is wrong, or ask about it, by their ids.
    pub said: Vec<Id>,
    /// What nobody looked at for long.
    pub unseen: Vec<(Kind, Id)>,
    /// What's said not to be there any more, and yet something that is there goes to it, comes from it or tells of it.
    pub in_use: Vec<Id>,
}

/// `seen` has when a diagram was last opened or changed by those that this is known of, in milliseconds. Something of which it isn't known when
/// it was made isn't doubted for that, as in files that others programs wrote.
pub fn right<'a>(m: &Model, g: &Graph, about: &About, threads: impl Iterator<Item = &'a Thread>, seen: impl Fn(&Id) -> Option<i64>, now: i64) -> Right {
    let t = there(m, about);
    let mut out = Right::default();
    let mut doubted: BTreeSet<Id> = BTreeSet::new();
    let own: BTreeSet<&Id> = t.objects.iter().map(|o| &o.id).chain(t.diagrams.iter().map(|d| &d.id)).collect();
    for x in threads.filter(|x| x.resolved.is_none() && x.anchor.draft.is_none() && matches!(x.category, Category::Inaccuracy | Category::Question)) {
        // on a diagram it's that one's only if it was said there
        if matches!(about, About::Diagram(d) if *d != x.anchor.diagram) {
            continue;
        }
        let on = match &x.anchor.object {
            Some(o) => m.objects.get(o).map(|o| &m.meant(o).id),
            None => m.diagrams.get(&x.anchor.diagram).map(|d| &d.id),
        };
        // what's on a node or a group is about the diagram, as those aren't counted themselves
        let on = on.map(|o| if own.contains(o) { o } else { &x.anchor.diagram });
        if let Some(o) = on.filter(|o| own.contains(*o)) {
            doubted.insert(o.clone());
            out.said.push(x.id.clone());
        }
    }
    let old = |times: &[i64]| {
        let last = times.iter().copied().max().unwrap_or(0);
        last > 0 && now - last > LONG * DAY
    };
    let last_on: BTreeMap<&Id, i64> = m.diagrams.values().map(|d| (&d.id, seen(&d.id).unwrap_or(0).max(d.updated).max(d.created))).collect();
    let on = |l: &[Id]| l.iter().filter_map(|d| last_on.get(d).copied()).max().unwrap_or(0);
    for d in &t.diagrams {
        if old(&[on(std::slice::from_ref(&d.id))]) {
            out.unseen.push((Kind::Diagram, d.id.clone()));
        }
    }
    for o in &t.objects {
        if old(&[o.created, o.updated, on(g.shown_in(&o.id))]) {
            out.unseen.push((Kind::Object, o.id.clone()));
        }
    }
    for c in &t.connections {
        if old(&[c.created, c.updated, on(g.drawn_in(&c.id))]) {
            out.unseen.push((Kind::Connection, c.id.clone()));
        }
    }
    doubted.extend(out.unseen.iter().map(|x| x.1.clone()));
    let told = all_told(m);
    let removed = |id: &Id| m.objects.get(id).is_some_and(|o| o.status == Status::Removed);
    for o in t.objects.iter().filter(|o| o.status == Status::Removed) {
        let lines = g.outgoing(&o.id).iter().chain(g.incoming(&o.id)).chain(g.through(&o.id)).filter_map(|c| m.connections.get(c));
        let used = lines.into_iter().any(|c| c.status != Status::Removed && !(removed(&c.from) && removed(&c.to)));
        if used || told.contains_key(&o.id) || g.instances(&o.id).iter().any(|i| !removed(i)) {
            out.in_use.push(o.id.clone());
        }
    }
    doubted.extend(out.in_use.iter().cloned());
    out.share = Share { of: t.objects.len() + t.connections.len() + t.diagrams.len(), missing: doubted.len() };
    out
}
