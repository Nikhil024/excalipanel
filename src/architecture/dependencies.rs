//! What an object needs and what needs it, however often that's drawn.

use super::{Connection, Direction, Graph, Id, Model, Object, ObjectKind};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

/// A connection as it's seen from an object.
#[derive(Clone, Debug)]
pub struct Dependency {
    pub connection: Arc<Connection>,
    /// The end that's the object, or in it.
    pub near: Id,
    pub far: Id,
    /// Whether it comes in, and whether it goes out. Both if it goes both ways or has no direction.
    pub incoming: bool,
    pub outgoing: bool,
    /// Whether it's of something in the object, and not of the object itself.
    pub lower: bool,
    /// Whether it only goes through the object, such as a queue. See [`through`].
    pub through: bool,
}

/// All connections of an object with something outside of it, each once. Direct ones are first, and then it goes by name.
pub fn dependencies(m: &Model, g: &Graph, object: &str) -> Vec<Dependency> {
    let inside = g.with_inside(object);
    let mut seen: BTreeSet<&Id> = BTreeSet::new();
    let mut out = vec![];
    for near in &inside {
        for c in g.outgoing(near).iter().chain(g.incoming(near)) {
            let c = &m.connections[c];
            let from = m.is_within(&c.from, object);
            // what's between its own parts isn't about anything else
            if from == m.is_within(&c.to, object) && near != object || !seen.insert(&c.id) {
                continue;
            }
            let two = c.direction != Direction::Outgoing;
            out.push(Dependency {
                near: near.clone(),
                far: if from { c.to.clone() } else { c.from.clone() },
                incoming: !from || two,
                outgoing: from || two,
                lower: near != object,
                through: false,
                connection: c.clone(),
            });
        }
    }
    sort(m, &mut out);
    out
}

fn sort(m: &Model, all: &mut [Dependency]) {
    all.sort_by_cached_key(|d| (d.lower, m.path_of(&d.far).to_lowercase(), d.connection.name.to_lowercase(), d.connection.id.clone()));
}

/// The connections that go through an object, or through something in it, such as those of a queue or a topic. Each is there
/// twice: as it comes in from its sender, and as it goes out to its receiver.
pub fn through(m: &Model, g: &Graph, object: &str) -> Vec<Dependency> {
    let mut out = vec![];
    for near in g.with_inside(object) {
        for c in g.through(&near).iter().filter_map(|c| m.connections.get(c)) {
            // those that begin or end here are listed as such
            if m.is_within(&c.from, object) || m.is_within(&c.to, object) {
                continue;
            }
            let two = c.direction != Direction::Outgoing;
            for (far, incoming) in [(&c.from, true), (&c.to, false)] {
                let (incoming, outgoing) = (incoming || two, !incoming || two);
                out.push(Dependency { near: near.clone(), far: far.clone(), incoming, outgoing, lower: near != object, through: true, connection: c.clone() });
            }
        }
    }
    sort(m, &mut out);
    out
}

/// What can be reached from an object by going along connections, or against them, with the number of steps. What's in
/// it isn't told apart from it.
pub fn reach(m: &Model, g: &Graph, object: &str, forward: bool) -> BTreeMap<Id, usize> {
    let mut found: BTreeMap<Id, usize> = BTreeMap::new();
    let mut next: VecDeque<(Id, usize)> = g.with_inside(object).into_iter().map(|o| (o, 0)).collect();
    let mut seen: BTreeSet<Id> = next.iter().map(|n| n.0.clone()).collect();
    while let Some((o, steps)) = next.pop_front() {
        for c in g.outgoing(&o).iter().chain(g.incoming(&o)).map(|c| &m.connections[c]) {
            let out = c.from == o;
            if out != forward && c.direction == Direction::Outgoing {
                continue;
            }
            let to = if out { &c.to } else { &c.from };
            if seen.insert(to.clone()) {
                found.insert(to.clone(), steps + 1);
                next.push_back((to.clone(), steps + 1));
            }
        }
    }
    found
}

/// Where to start looking: the system of one's own with the most connections.
pub fn most_connected(m: &Model, g: &Graph, domain: Option<&str>) -> Option<Id> {
    let own = |o: &&Arc<Object>| o.kind == ObjectKind::System && domain.is_none_or(|d| o.domain == d);
    let count = |o: &Arc<Object>| m.counts(g, &o.id).direct;
    let mut all: Vec<&Arc<Object>> = m.objects.values().filter(own).collect();
    all.sort_by_cached_key(|o| (o.external, std::cmp::Reverse(count(o)), o.name.to_lowercase(), o.id.clone()));
    all.first().map(|o| o.id.clone()).or_else(|| m.objects.values().find(|o| !matches!(o.kind, ObjectKind::Root | ObjectKind::Group)).map(|o| o.id.clone()))
}
