//! What's shown clearly, dimmed or hidden of a model, going by tags, technologies, status, teams and kinds. This is only a way to
//! look at it: nothing in the model or on its diagrams changes.
//!
//! What's focused has to fit one of the choices in each category that has any. What's hidden only has to fit one at all.

use super::{Connection, Diagram, Id, Model, Object, ObjectKind, Status, Subtype};
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// The categories.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum About {
    Tag,
    Technology,
    Status,
    Team,
    /// What kind of an app or a store it is.
    Type,
    /// What kind of a connection it is. The ends of those that fit are seen as well.
    Relation,
}

impl About {
    pub const ALL: [About; 6] = [About::Tag, About::Technology, About::Status, About::Team, About::Type, About::Relation];
}

/// A tag, a technology and the like, by its id. A status is given by its name in the file.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Facet {
    pub about: About,
    pub value: Id,
}

pub fn status_id(s: Status) -> &'static str {
    match s {
        Status::Live => "live",
        Status::Future => "future",
        Status::Deprecated => "deprecated",
        Status::Removed => "removed",
    }
}

impl Facet {
    pub fn new(about: About, value: &str) -> Facet {
        Facet { about, value: value.into() }
    }

    pub fn status(s: Status) -> Facet {
        Facet::new(About::Status, status_id(s))
    }

    pub fn is_there(&self, m: &Model) -> bool {
        match self.about {
            About::Tag => m.tags.contains_key(&self.value),
            About::Technology => m.technologies.contains_key(&self.value),
            About::Status | About::Type | About::Relation => true,
            About::Team => m.teams.contains_key(&self.value),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Seen {
    #[default]
    Clear,
    Dimmed,
    Hidden,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Overlay {
    pub focus: BTreeSet<Facet>,
    pub hide: BTreeSet<Facet>,
    /// Those that stay when another diagram is opened.
    pub pinned: BTreeSet<Facet>,
    /// Whether everything has the colour of who owns it. It hides nothing, and stays until it's switched off.
    pub by_owner: bool,
}

fn of<'a>(tags: &'a [Id], technologies: &'a [Id], teams: &'a [Id], status: Option<Status>, subtype: Option<Subtype>) -> impl Fn(&Facet) -> bool + 'a {
    move |f| match f.about {
        About::Tag => tags.contains(&f.value),
        About::Technology => technologies.contains(&f.value),
        About::Status => status.is_some_and(|s| status_id(s) == f.value),
        About::Team => teams.contains(&f.value),
        About::Type => subtype.is_some_and(|s| s.id() == f.value),
        About::Relation => false,
    }
}

/// Whether an object has something. Groups have no status, as in the tables.
fn of_object(o: &Object) -> impl Fn(&Facet) -> bool + '_ {
    of(&o.tags, &o.technologies, &o.teams, (o.kind != ObjectKind::Group).then_some(o.status), o.subtype)
}

/// The same, where an instance also has what the thing has that it's an instance of. Its status is its own.
fn of_shown<'a>(m: &'a Model, o: &'a Object) -> impl Fn(&Facet) -> bool + 'a {
    let of = m.meant(o);
    move |f| of_object(o)(f) || !std::ptr::eq(of, o) && f.about != About::Status && of_object(of)(f)
}

/// The same for a connection, which belongs to no team.
fn of_connection(c: &Connection) -> impl Fn(&Facet) -> bool + '_ {
    let has = of(&c.tags, &c.technologies, &[], Some(c.status), None);
    move |f| if f.about == About::Relation { c.relation.is_some_and(|r| r.id() == f.value) } else { has(f) }
}

impl Overlay {
    pub fn is_empty(&self) -> bool {
        self.focus.is_empty() && self.hide.is_empty()
    }

    fn fits(&self, has: impl Fn(&Facet) -> bool) -> bool {
        About::ALL.iter().all(|a| {
            let mut some = self.focus.iter().filter(|f| f.about == *a).peekable();
            some.peek().is_none() || some.any(&has)
        })
    }

    /// Whether an object is one of those that are focused. All are if nothing is.
    pub fn fits_object(&self, m: &Model, o: &Object) -> bool {
        o.kind != ObjectKind::Root && self.fits(of_shown(m, o))
    }

    /// The ends of the connections that fit, if it's asked for a kind of these. Objects have none, so nothing else would be left
    /// of what they're between.
    fn ends(&self, m: &Model, connections: impl Iterator<Item = Id>) -> HashSet<Id> {
        if !self.focus.iter().any(|f| f.about == About::Relation) {
            return HashSet::new();
        }
        let fitting = connections.filter_map(|c| m.connections.get(&c)).filter(|c| self.fits_connection(c) && !self.hides_connection(c));
        fitting.flat_map(|c| [c.from.clone(), c.to.clone()]).collect()
    }

    pub fn fits_connection(&self, c: &Connection) -> bool {
        self.fits(of_connection(c))
    }

    pub fn hides_object(&self, m: &Model, o: &Object) -> bool {
        o.kind != ObjectKind::Root && self.hide.iter().any(of_shown(m, o))
    }

    pub fn hides_connection(&self, c: &Connection) -> bool {
        self.hide.iter().any(of_connection(c))
    }

    /// All objects that are hidden, with what's in them.
    pub fn hidden(&self, m: &Model) -> HashSet<Id> {
        if self.hide.is_empty() {
            return HashSet::new();
        }
        let own: HashSet<&Id> = m.objects.values().filter(|o| o.kind != ObjectKind::Group && self.hides_object(m, o)).map(|o| &o.id).collect();
        // this is for each frame, so it goes up without making a list of what it passes. Nothing whole is in more than three
        let within = |o: &Object| {
            let mut now = Some(o);
            for _ in 0..100 {
                match now {
                    Some(o) if own.contains(&o.id) => return true,
                    Some(o) => now = o.parent.as_ref().and_then(|p| m.objects.get(p)).map(|p| &**p),
                    None => return false,
                }
            }
            false
        };
        m.objects.values().filter(|o| within(o) || o.kind == ObjectKind::Group && self.hides_object(m, o)).map(|o| o.id.clone()).collect()
    }

    /// Takes one up, or lets go of it. It can't be focused and hidden at once.
    pub fn toggle_focus(&mut self, f: &Facet) {
        self.hide.remove(f);
        if !self.focus.remove(f) {
            self.focus.insert(f.clone());
        }
        self.tidy();
    }

    pub fn toggle_hide(&mut self, f: &Facet) {
        self.focus.remove(f);
        if !self.hide.remove(f) {
            self.hide.insert(f.clone());
        }
        self.tidy();
    }

    /// Something that's neither focused nor hidden is focused by it.
    pub fn toggle_pin(&mut self, f: &Facet) {
        if !self.pinned.remove(f) {
            self.pinned.insert(f.clone());
            if !self.hide.contains(f) {
                self.focus.insert(f.clone());
            }
        }
    }

    pub fn drop_facet(&mut self, f: &Facet) {
        self.focus.remove(f);
        self.hide.remove(f);
        self.tidy();
    }

    pub fn clear(&mut self) {
        *self = Overlay { by_owner: self.by_owner, ..Default::default() };
    }

    /// What's left of it on another diagram.
    pub fn keep_pinned(&mut self) {
        let pinned = self.pinned.clone();
        self.focus.retain(|f| pinned.contains(f));
        self.hide.retain(|f| pinned.contains(f));
    }

    fn tidy(&mut self) {
        let (focus, hide) = (&self.focus, &self.hide);
        self.pinned.retain(|f| focus.contains(f) || hide.contains(f));
    }

    /// Lets go of what's no longer in the model.
    pub fn mend(&mut self, m: &Model) {
        self.focus.retain(|f| f.is_there(m));
        self.hide.retain(|f| f.is_there(m));
        self.tidy();
    }

    /// How each placement and edge of a diagram is seen. Those that aren't in here are clear. No edge is left whose ends aren't there.
    pub fn on(&self, m: &Model, d: &Diagram) -> BTreeMap<Id, Seen> {
        let mut out = BTreeMap::new();
        if self.is_empty() {
            return out;
        }
        let hidden = self.hidden(m);
        let ends = self.ends(m, d.edges.values().map(|e| e.connection.clone()));
        // what's shown for something inside of it is an end of a line as well
        let lines: HashSet<&Id> = if ends.is_empty() { HashSet::new() } else {
            let on = |e: &&super::EdgeView| m.connections.get(&e.connection).is_some_and(|c| self.fits_connection(c) && !self.hides_connection(c));
            d.edges.values().filter(on).flat_map(|e| [&e.from, &e.to]).collect()
        };
        let mut fits: HashSet<&Id> = HashSet::new();
        for p in d.placements.values() {
            let Some(o) = m.objects.get(&p.object) else { continue };
            if hidden.contains(&o.id) {
                out.insert(p.id.clone(), Seen::Hidden);
            } else if lines.contains(&p.id) {
                // it's seen, but a line of another kind between two of these isn't
            } else if self.fits_object(m, o) {
                fits.insert(&p.id);
            } else {
                out.insert(p.id.clone(), Seen::Dimmed);
            }
        }
        for e in d.edges.values() {
            let Some(c) = m.connections.get(&e.connection) else { continue };
            let gone = |x: &Id| out.get(x) == Some(&Seen::Hidden);
            let ends_gone = gone(&e.from) || gone(&e.to) || hidden.contains(&c.from) || hidden.contains(&c.to);
            // a line between two that are focused belongs to what's looked at
            let between = !self.focus.is_empty() && fits.contains(&e.from) && fits.contains(&e.to);
            if ends_gone || self.hides_connection(c) {
                out.insert(e.id.clone(), Seen::Hidden);
            } else if !self.fits_connection(c) && !between {
                out.insert(e.id.clone(), Seen::Dimmed);
            }
        }
        out
    }

    /// The edges of a diagram that go through something that's hidden, which they mustn't name.
    pub fn hidden_ways(&self, m: &Model, d: &Diagram) -> BTreeSet<Id> {
        let hidden = self.hidden(m);
        let through = |e: &&super::EdgeView| m.connections.get(&e.connection).and_then(|c| c.via.as_ref()).is_some_and(|v| hidden.contains(v));
        d.edges.values().filter(through).map(|e| e.id.clone()).collect()
    }

    /// How many objects and connections out of these are focused and not hidden.
    pub fn count<'a>(&self, m: &Model, objects: impl Iterator<Item = &'a Id>, connections: impl Iterator<Item = &'a Id>) -> (usize, usize) {
        let hidden = self.hidden(m);
        let objects: BTreeSet<&Id> = objects.collect();
        let connections: BTreeSet<&Id> = connections.collect();
        let ends = self.ends(m, connections.iter().map(|c| (*c).clone()));
        let fine = |c: &Connection| self.fits_connection(c) && !self.hides_connection(c) && !hidden.contains(&c.from) && !hidden.contains(&c.to);
        (
            objects.into_iter().filter_map(|o| m.objects.get(o)).filter(|o| (ends.contains(&o.id) || self.fits_object(m, o)) && !hidden.contains(&o.id)).count(),
            connections.into_iter().filter_map(|c| m.connections.get(c)).filter(|c| fine(c)).count(),
        )
    }
}

/// How many of these objects and connections have each tag, technology, status and team.
pub fn facets<'a>(m: &Model, objects: impl Iterator<Item = &'a Id>, connections: impl Iterator<Item = &'a Id>) -> BTreeMap<Facet, (usize, usize)> {
    let mut out: BTreeMap<Facet, (usize, usize)> = BTreeMap::new();
    let all = |tags: &[Id], technologies: &[Id], teams: &[Id], status: Option<Status>, subtype: Option<Subtype>| -> BTreeSet<Facet> {
        let lists = [(About::Tag, tags), (About::Technology, technologies), (About::Team, teams)];
        let some = lists.into_iter().flat_map(|(a, l)| l.iter().map(move |v| Facet::new(a, v)));
        some.chain(status.map(Facet::status)).chain(subtype.map(|s| Facet::new(About::Type, &s.id()))).collect()
    };
    for o in objects.collect::<BTreeSet<_>>().into_iter().filter_map(|o| m.objects.get(o)).filter(|o| o.kind != ObjectKind::Root) {
        let status = (o.kind != ObjectKind::Group).then_some(o.status);
        let mut has = all(&o.tags, &o.technologies, &o.teams, status, o.subtype);
        if o.kind == ObjectKind::Instance {
            let of = m.meant(o);
            has.extend(all(&of.tags, &of.technologies, &of.teams, None, of.subtype));
        }
        has.into_iter().for_each(|f| out.entry(f).or_default().0 += 1);
    }
    for c in connections.collect::<BTreeSet<_>>().into_iter().filter_map(|c| m.connections.get(c)) {
        let kind = c.relation.map(|r| Facet::new(About::Relation, r.id()));
        all(&c.tags, &c.technologies, &[], Some(c.status), None).into_iter().chain(kind).for_each(|f| out.entry(f).or_default().1 += 1);
    }
    out
}

/// The objects and connections that are on a diagram.
pub fn shown_on(d: &Diagram) -> (Vec<Id>, Vec<Id>) {
    (d.placements.values().map(|p| p.object.clone()).collect(), d.edges.values().map(|e| e.connection.clone()).collect())
}
