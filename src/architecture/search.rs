//! Finds things all over a model by their names and by what they're in.

use super::{Diagram, Graph, Id, Kind, Model, ObjectKind, Project, flows, plain_name};

/// Where something that was found is.
#[derive(Clone, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Target {
    Domain(Id),
    Object(Id),
    Connection(Id),
    Diagram(Id),
    Flow(Id),
    Step { flow: Id, step: Id },
    Decision(Id),
    Environment(Id),
    Contract(Id),
    Channel(Id),
    Document(Id),
    /// It's beside the model, so only whoever has those finds them. See `memory::search`.
    Memory(Id),
    /// A diagram of a draft. What's in drafts has the same ids as in the project itself.
    Draft { draft: Id, diagram: Id },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    pub target: Target,
    pub name: String,
    /// What it's in, from the domain down.
    pub place: String,
    /// The fewer the better.
    pub rank: (usize, usize),
}

/// The domain and all the objects that something is in, and the object itself.
fn place_of(m: &Model, object: &str) -> String {
    let Some(o) = m.objects.get(object) else { return String::new() };
    let domain = m.place_name(&o.domain);
    if o.kind == ObjectKind::Root { domain } else { format!("{domain} / {}", m.path_of(object)) }
}

/// What fits all the words, wherever in a name and its place they are, the best first. `on` leaves out what isn't on that
/// diagram. `m` is what's shown of the project, which may be a version or a draft.
pub fn search(p: &Project, m: &Model, g: &Graph, text: &str, on: Option<&Diagram>) -> Vec<Hit> {
    let wanted = plain_name(text);
    let words: Vec<&str> = wanted.split_whitespace().collect();
    if words.is_empty() {
        return vec![];
    }
    let mut out: Vec<Hit> = vec![];
    // an earlier kind comes first among those that fit as well
    let mut add = |order: usize, target: Target, name: String, place: String| {
        let plain = plain_name(&name);
        let whole = format!("{plain} {}", plain_name(&place));
        // what kind of a connection it is counts as its own
        let kind = match &target {
            Target::Connection(c) => m.connections[c].relation.map(|r| plain_name(r.name())).unwrap_or_default(),
            // it can be called something else than its topic is
            Target::Channel(c) => plain_name(&m.channels[c].topic),
            _ => String::new(),
        };
        // something of its own name has to fit, or all that's in a system would be found by the name of that
        if !words.iter().all(|w| whole.contains(w)) || !words.iter().any(|w| plain.contains(w) || kind.contains(w)) {
            return;
        }
        let rank = match () {
            _ if plain == wanted => 0,
            _ if plain.starts_with(&wanted) => 1,
            _ if plain.contains(&wanted) => 2,
            _ if words.iter().all(|w| plain.contains(w)) => 3,
            _ => 4,
        };
        out.push(Hit { target, name, place, rank: (rank, order) });
    };
    let objects: Vec<&Id> = on.map(|d| d.placements.values().map(|p| &p.object).collect()).unwrap_or_else(|| m.objects.keys().collect());
    for o in objects.into_iter().filter_map(|o| m.objects.get(o)).filter(|o| o.kind != ObjectKind::Root) {
        // what's right in an environment is in no object
        let above = o.parent.as_ref().map(|p| if m.is_environment(p) { m.place_name(p) } else { place_of(m, p) }).unwrap_or_default();
        add(0, Target::Object(o.id.clone()), o.name.clone(), above);
    }
    let connections: Vec<&Id> = on.map(|d| d.edges.values().map(|e| &e.connection).collect()).unwrap_or_else(|| m.connections.keys().collect());
    for c in connections.into_iter().filter_map(|c| m.connections.get(c)) {
        let ends = [&c.from, &c.to].map(|o| m.name_of(Kind::Object, o));
        let between = format!("{} {} {}", ends[0], c.relation.map_or("to".into(), |r| r.name().to_lowercase()), ends[1]);
        let name = if c.name.trim().is_empty() { between.clone() } else { c.name.clone() };
        add(2, Target::Connection(c.id.clone()), name, between);
    }
    for f in m.flows.values().filter(|f| on.is_none_or(|d| f.diagram == d.id)) {
        let place = m.diagrams.get(&f.diagram).map(|d| format!("{} / {}", place_of(m, &d.scope), d.name)).unwrap_or_default();
        let numbers = flows::numbers(&f.steps);
        for s in flows::all(&f.steps).into_iter().filter(|s| !s.title.trim().is_empty()) {
            let place = format!("{place} / {} / {}", f.name, numbers[&s.id]);
            add(4, Target::Step { flow: f.id.clone(), step: s.id.clone() }, s.title.clone(), place);
        }
        add(3, Target::Flow(f.id.clone()), f.name.clone(), place);
    }
    if on.is_none() {
        for d in m.domains.values() {
            add(5, Target::Domain(d.id.clone()), d.name.clone(), String::new());
        }
        for d in m.diagrams.values() {
            let place = if d.scope == m.landscape.id { m.landscape.name.clone() } else { place_of(m, &d.scope) };
            let at = d.environment.as_ref().map(|e| format!("{place} / {}", m.place_name(e)));
            add(1, Target::Diagram(d.id.clone()), d.name.clone(), at.unwrap_or(place));
        }
        for e in m.environments.values() {
            add(5, Target::Environment(e.id.clone()), e.name.clone(), String::new());
        }
        for x in m.decisions.values() {
            add(4, Target::Decision(x.id.clone()), x.title.clone(), format!("{}. {}", x.number, x.summary));
        }
        let names = |l: &[Id]| l.iter().take(6).map(|o| m.name_of(Kind::Object, o)).collect::<Vec<_>>().join(", ");
        for c in m.contracts.values() {
            add(4, Target::Contract(c.id.clone()), c.name.clone(), [c.kind.name().to_string(), c.version.clone(), names(&c.providers)].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", "));
        }
        for c in m.channels.values() {
            add(4, Target::Channel(c.id.clone()), c.name.clone(), [c.broker.name(), &c.topic].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", "));
        }
        for d in m.documents.values() {
            add(4, Target::Document(d.id.clone()), d.title.clone(), names(&d.objects));
        }
        // those that are closed are only found on their page
        for x in p.drafts.iter().filter(|d| d.status == super::DraftStatus::InProgress) {
            // those that are the same as in the project are found there
            for d in x.model.diagrams.values().filter(|d| m.diagrams.get(&d.id) != Some(d)) {
                add(6, Target::Draft { draft: x.id.clone(), diagram: d.id.clone() }, d.name.clone(), format!("{} / {}", x.name, place_of(&x.model, &d.scope)));
            }
        }
    }
    // those that are drawn before those that aren't
    let nowhere = |t: &Target| matches!(t, Target::Object(o) if g.shown_in(o).is_empty()) || matches!(t, Target::Connection(c) if g.drawn_in(c).is_empty());
    out.sort_by_cached_key(|h| (h.rank, nowhere(&h.target), plain_name(&h.name), plain_name(&h.place)));
    out.dedup_by(|a, b| a.target == b.target);
    out
}

impl Hit {
    /// The kind of record it is, with its id.
    pub fn record(&self) -> (Kind, &Id) {
        match &self.target {
            Target::Domain(id) => (Kind::Domain, id),
            Target::Object(id) => (Kind::Object, id),
            Target::Connection(id) => (Kind::Connection, id),
            Target::Diagram(id) | Target::Draft { diagram: id, .. } => (Kind::Diagram, id),
            Target::Decision(id) => (Kind::Decision, id),
            Target::Environment(id) => (Kind::Environment, id),
            Target::Contract(id) => (Kind::Contract, id),
            Target::Channel(id) => (Kind::Channel, id),
            Target::Document(id) => (Kind::Document, id),
            // it's no record, and about all of it at the least
            Target::Memory(id) => (Kind::Landscape, id),
            Target::Flow(id) | Target::Step { flow: id, .. } => (Kind::Flow, id),
        }
    }
}
