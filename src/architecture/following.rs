//! What of a change is worth telling to those who follow something. Where things are on a diagram and how they look isn't, and neither is what other
//! programs note for themselves.

use super::history::kind_id;
use super::ownership::owners;
use super::{Change, Id, Kind, Model, ObjectKind, Record};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

/// What can be followed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum Followed {
    Landscape,
    Object,
    Diagram,
    Decision,
    Proposal,
}

/// Edits of the same thing by the same person within this time are one.
pub const TOGETHER: i64 = 60 * 60 * 1000;

/// Fields that say where something is, how it looks, or what programs know it by.
const LOOKS: [&str; 17] = [
    "created", "updated", "camera", "order", "icon", "background", "drawing", "under", "key", "landings", "handles", "externalId", "labels", "color", "transitions", "number", "words",
];

fn inner(r: &Record) -> Map<String, Value> {
    match serde_json::to_value(r) {
        Ok(Value::Object(o)) => o.into_iter().next().and_then(|(_, v)| if let Value::Object(v) = v { Some(v) } else { None }).unwrap_or_default(),
        _ => Map::new(),
    }
}

/// The names of the fields that are another now, in order. None if there's nothing worth telling. If it's new or gone there are no fields.
pub fn what_counts(c: &Change) -> Option<Vec<String>> {
    let (a, b) = match (&c.before, &c.after) {
        (Some(a), Some(b)) => (a, b),
        (None, None) => return None,
        _ => return Some(vec![]),
    };
    let mut out = vec![];
    if let (Record::Diagram(a), Record::Diagram(b)) = (a, b) {
        // large ones aren't written out for this
        let on = |d: &super::Diagram| (d.placements.values().map(|p| p.object.clone()).collect::<BTreeSet<Id>>(), d.edges.values().map(|e| e.connection.clone()).collect::<BTreeSet<Id>>());
        let ((o, k), (p, l)) = (on(a), on(b));
        let all = [("name", a.name != b.name), ("description", a.description != b.description), ("group", a.group != b.group), ("environment", a.environment != b.environment), ("placements", o != p), ("edges", k != l)];
        out.extend(all.iter().filter(|x| x.1).map(|x| x.0.to_string()));
    } else {
        let (x, y) = (inner(a), inner(b));
        let keys: BTreeSet<&String> = x.keys().chain(y.keys()).collect();
        let follows = |k: &str| matches!(b, Record::Object(o) if o.kind == ObjectKind::Instance) && k == "name";
        out.extend(keys.into_iter().filter(|k| x.get(*k) != y.get(*k) && !LOOKS.contains(&k.as_str()) && !follows(k)).cloned());
    }
    (!out.is_empty()).then_some(out)
}

/// Something that's told of a change: what it's about, what it's called, and what of it.
#[derive(Clone, Debug, PartialEq)]
pub struct News {
    pub what: Followed,
    pub item: Id,
    pub name: String,
    /// `added`, `changed` or `removed`.
    pub how: &'static str,
    pub fields: Vec<String>,
    /// The teams that hear of it as it's theirs.
    pub teams: BTreeSet<Id>,
}

/// What a change has to tell, each thing once. `m` is the model after it, for who owns what. A connection is told at both of its ends, and a flow at its
/// diagram.
pub fn news(m: &Model, changes: &[Change]) -> Vec<News> {
    let mut out: BTreeMap<(Followed, Id), News> = BTreeMap::new();
    let mut tell = |what: Followed, item: &str, name: String, how: &'static str, fields: Vec<String>, teams: BTreeSet<Id>| {
        let n = out.entry((what, item.into())).or_insert_with(|| News { what, item: item.into(), name, how, fields: vec![], teams: BTreeSet::new() });
        n.teams.extend(teams);
        // that something is new or gone says more than what else was done to it
        if how != "changed" {
            n.how = how;
        }
        fields.into_iter().for_each(|f| if !n.fields.contains(&f) { n.fields.push(f) });
    };
    for c in changes {
        let Some(fields) = what_counts(c) else { continue };
        let how = match (&c.before, &c.after) {
            (None, _) => "added",
            (_, None) => "removed",
            _ => "changed",
        };
        let Some(r) = c.after.as_ref().or(c.before.as_ref()) else { continue };
        // who owned it before counts too, as it's gone or somebody else's now
        let teams = |id: &str| -> BTreeSet<Id> {
            let now = m.objects.get(id).map(|o| owners(m, m.meant(o)).0.into_iter().cloned().collect::<BTreeSet<Id>>()).unwrap_or_default();
            let was = match &c.before {
                Some(Record::Object(o)) if o.id == id => o.teams.iter().cloned().collect(),
                _ => BTreeSet::new(),
            };
            now.into_iter().chain(was).collect()
        };
        match r {
            Record::Object(o) if o.kind == ObjectKind::Root => {}
            Record::Object(o) => tell(Followed::Object, &o.id, o.name.clone(), how, fields, teams(&o.id)),
            Record::Connection(k) => {
                for end in [&k.from, &k.to] {
                    if let Some(o) = m.objects.get(end) {
                        tell(Followed::Object, end, o.name.clone(), "changed", vec!["connections".into()], teams(end));
                    }
                }
            }
            Record::Diagram(d) => tell(Followed::Diagram, &d.id, d.name.clone(), how, fields, teams(&d.scope)),
            Record::Flow(f) => {
                if let Some(d) = m.diagrams.get(&f.diagram) {
                    tell(Followed::Diagram, &d.id, d.name.clone(), "changed", vec!["flows".into()], teams(&d.scope));
                }
            }
            Record::Decision(d) => {
                let about: BTreeSet<Id> = d.objects.iter().flat_map(|o| teams(o)).collect();
                tell(Followed::Decision, &d.id, format!("{}. {}", d.number, d.title), how, fields, about);
            }
            // of these only the landscape as a whole hears
            r => tell(Followed::Landscape, r.id(), kind_id(r.kind()), how, vec![], BTreeSet::new()),
        }
    }
    out.into_values().collect()
}

/// Whether something of a kind that can be followed is there.
pub fn is_there(m: &Model, what: Followed, id: &str) -> bool {
    match what {
        Followed::Landscape => id.is_empty(),
        Followed::Object => m.objects.get(id).is_some_and(|o| o.kind != ObjectKind::Root),
        Followed::Diagram => m.diagrams.contains_key(id),
        Followed::Decision => m.decisions.contains_key(id),
        Followed::Proposal => false,
    }
}

/// The kind of a record that it's one of.
pub fn kind_of(what: Followed) -> Option<Kind> {
    match what {
        Followed::Object => Some(Kind::Object),
        Followed::Diagram => Some(Kind::Diagram),
        Followed::Decision => Some(Kind::Decision),
        Followed::Landscape | Followed::Proposal => None,
    }
}
