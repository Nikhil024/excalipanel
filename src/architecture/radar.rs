//! The technologies of a model as a radar: what they're for makes the four sectors, and how much they're used or what was decided
//! about them makes the rings. Where each of them is in its part is worked out here too, so that every picture of it is the same.

use super::inventory::{Uses, ranked, uses};
use super::technologies::{self, Known};
use super::{Id, Model, Technology, plain_name};
use crate::geom::Pt;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};

/// What a technology is for, as far as the radar tells it apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum Area {
    Languages,
    /// Frameworks and libraries, also those of pages and of apps on phones.
    Frameworks,
    /// Where data is kept, passed on and looked into.
    Data,
    /// What things run on, and all else.
    Infrastructure,
}

/// What was decided about a technology.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum Ring {
    /// The usual choice.
    Adopt,
    /// To be tried where it does little harm.
    Trial,
    /// To be looked at, and not used for real yet.
    Assess,
    /// Not for anything new.
    Hold,
}

/// A decision about a technology, with who made it and why. It's one thing: a new one takes the place of all of it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Verdict {
    pub ring: Ring,
    #[serde(default, skip_serializing_if = "String::is_empty")]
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

impl Area {
    pub const ALL: [Area; 4] = [Area::Languages, Area::Frameworks, Area::Data, Area::Infrastructure];

    pub fn id(self) -> &'static str {
        match self {
            Area::Languages => "languages",
            Area::Frameworks => "frameworks",
            Area::Data => "data",
            Area::Infrastructure => "infrastructure",
        }
    }

    /// In plain English.
    pub fn name(self) -> &'static str {
        match self {
            Area::Languages => "Languages",
            Area::Frameworks => "Frameworks and libraries",
            Area::Data => "Data and messages",
            Area::Infrastructure => "Infrastructure and other",
        }
    }
}

impl Ring {
    pub const ALL: [Ring; 4] = [Ring::Adopt, Ring::Trial, Ring::Assess, Ring::Hold];

    pub fn id(self) -> &'static str {
        match self {
            Ring::Adopt => "adopt",
            Ring::Trial => "trial",
            Ring::Assess => "assess",
            Ring::Hold => "hold",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Ring::Adopt => "Adopt",
            Ring::Trial => "Trial",
            Ring::Assess => "Assess",
            Ring::Hold => "Hold",
        }
    }
}

/// Those of the large clouds that keep or pass on data. The others of these are what things run on.
const DATA_OF_CLOUDS: [&str; 26] = [
    "aws-s3", "aws-rds", "aws-aurora", "aws-dynamodb", "aws-elasticache", "aws-redshift", "aws-sqs", "aws-sns", "aws-eventbridge", "aws-kinesis", "aws-msk", "azure-blob", "azure-sql",
    "azure-cosmosdb", "azure-servicebus", "azure-eventhubs", "azure-eventgrid", "gcp-storage", "gcp-sql", "gcp-spanner", "gcp-firestore", "gcp-bigtable", "gcp-bigquery", "gcp-pubsub",
    "gcp-dataflow", "firebase",
];

/// What something of the catalog is for.
pub fn area_of_known(k: &Known) -> Area {
    match k.category {
        "Language" => Area::Languages,
        "Framework" | "Client" => Area::Frameworks,
        "Database" | "Messaging" | "Data" => Area::Data,
        _ if DATA_OF_CLOUDS.contains(&k.key) => Area::Data,
        _ => Area::Infrastructure,
    }
}

/// The one of the catalog that a technology is, by its icon or by its name.
pub fn known(t: &Technology) -> Option<&'static Known> {
    let own = if t.custom { None } else { technologies::find(&t.icon) };
    own.or_else(|| technologies::CATALOG.iter().find(|k| plain_name(k.name) == plain_name(&t.name)))
}

/// What a technology is for: what somebody said, or else what the catalog has. What nobody knows is with the infrastructure.
pub fn area_of(t: &Technology) -> Area {
    t.area.or_else(|| known(t).map(area_of_known)).unwrap_or(Area::Infrastructure)
}

/// What the rings are by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum By {
    #[default]
    Use,
    Verdict,
}

/// How many uses it takes to be in each ring but the last, where nothing uses it. Something is widely used if it's at a tenth of all
/// that has any technology, and it takes at least five uses for that. It's used now and then from a fiftieth of that, and from two.
pub fn steps(m: &Model) -> [usize; 3] {
    let all = m.objects.values().filter(|o| !o.technologies.is_empty()).count() + m.connections.values().filter(|c| !c.technologies.is_empty()).count();
    [5.max(all.div_ceil(10)), 2.max(all.div_ceil(50)), 1]
}

fn ring_of(uses: usize, steps: &[usize; 3]) -> usize {
    steps.iter().position(|s| uses >= *s).unwrap_or(3)
}

/// One technology on the radar.
#[derive(Clone, Debug, PartialEq)]
pub struct Blip {
    pub technology: Id,
    pub name: String,
    /// What it's called by where there's no room for its name. The most inner ones come first, sector by sector.
    pub number: usize,
    pub area: Area,
    /// From 0 in the middle to 3. There's none if nothing was decided, which only is with rings by that.
    pub ring: Option<usize>,
    pub uses: Uses,
    pub verdict: Option<Verdict>,
    /// Whether the decision is that of the organization, and not one of this landscape.
    pub shared: bool,
    /// Where it is, as parts of the radius from the middle, with y down. Outside of the rings for one without any.
    pub at: Pt,
}

/// What an organization decided, by the plain names of technologies.
pub type Verdicts = HashMap<String, Verdict>;

/// What was decided about a technology: here, or else by the organization. Tells which.
pub fn verdict_of(t: &Technology, shared: &Verdicts) -> Option<(Verdict, bool)> {
    t.verdict.clone().map(|v| (v, false)).or_else(|| shared.get(&plain_name(&t.name)).cloned().map(|v| (v, true)))
}

/// All technologies of a model, in a domain or everywhere, each in its place.
pub fn radar(m: &Model, domain: Option<&Id>, by: By, shared: &Verdicts) -> Vec<Blip> {
    let (count, steps) = (uses(m, domain), steps(m));
    let mut all: Vec<Blip> = ranked(m, &count).into_iter().map(|(id, uses)| {
        let t = &m.technologies[&id];
        let verdict = verdict_of(t, shared);
        let ring = match by {
            By::Use => Some(ring_of(uses.all(), &steps)),
            By::Verdict => verdict.as_ref().map(|v| v.0.ring as usize),
        };
        let shared = verdict.as_ref().is_some_and(|v| v.1);
        Blip { technology: id, name: t.name.clone(), number: 0, area: area_of(t), ring, uses, verdict: verdict.map(|v| v.0), shared, at: [0.0; 2] }
    }).collect();
    all.sort_by_cached_key(|b| (b.area, b.ring.unwrap_or(4), plain_name(&b.name), b.technology.clone()));
    let mut cells: BTreeMap<(Area, usize), Vec<usize>> = BTreeMap::new();
    for (i, b) in all.iter_mut().enumerate() {
        b.number = i + 1;
        cells.entry((b.area, b.ring.unwrap_or(4))).or_default().push(i);
    }
    for ((area, ring), l) in cells {
        for (i, at) in l.iter().zip(places(area, ring, l.len())) {
            all[*i].at = at;
        }
    }
    all
}

/// How far out each ring goes, the innermost first. The inner ones are wider, as what matters most is in there and has less room
/// around the middle. What's beyond the last one is for those without a ring.
pub const EDGES: [f64; 5] = [0.40, 0.64, 0.83, 1.0, 1.13];
/// How large a mark is, as a part of the radius. With many in one place they're smaller.
pub const SIZE: f64 = 0.062;

/// How far marks are from the line that goes up and down through the middle, where the names of the rings are.
pub const AISLE: f64 = 0.085;

/// How much of a quarter a row leaves free at that line and at the other one, for marks of a size.
fn margins(r: f64, size: f64) -> (f64, f64) {
    (((AISLE + size / 2.0) / r).min(1.0).asin(), ((0.65 * size) / r).min(1.0).asin())
}

/// How large the marks of a part are that has so many of them, and its rows with how many there's room for in each.
fn fitting(ring: usize, n: usize) -> (f64, Vec<(f64, usize)>) {
    let (from, to) = (if ring == 0 { 0.07 } else { EDGES[ring - 1] }, EDGES[ring]);
    let mut size = SIZE;
    loop {
        // some space between two of them, and to the edges of the part
        let step = size * 1.18;
        let rows = (((to - from) / step).floor() as usize).max(1);
        let high = (to - from) / rows as f64;
        let all: Vec<(f64, usize)> = (0..rows).map(|i| {
            let r = from + high * (i as f64 + 0.5);
            let (a, b) = margins(r, size);
            let long = r * (std::f64::consts::FRAC_PI_2 - a - b);
            (r, if long < 0.0 { 0 } else { (long / step).floor() as usize + 1 })
        }).filter(|r| r.0 - from >= size / 2.0 && r.1 > 0).collect();
        if all.iter().map(|r| r.1).sum::<usize>() >= n || size < 0.004 {
            return (size, all);
        }
        size *= 0.9;
    }
}

/// How large the marks are where a ring of a sector has so many.
pub fn size_for(ring: usize, n: usize) -> f64 {
    fitting(ring, n).0
}

/// Places for so many marks in a ring of a sector, none of which touch. The sectors begin at the top left and go around.
fn places(area: Area, ring: usize, n: usize) -> Vec<Pt> {
    let (size, rows) = fitting(ring, n);
    // each row gets its share of them, so that they're as far apart as they can be
    let mut rest: usize = rows.iter().map(|r| r.1).sum();
    let mut left = n.min(rest.max(1));
    let mut out = vec![];
    let quarter = std::f64::consts::FRAC_PI_2;
    // where each begins, and whether that's at the line that goes up and down
    let (start, upright) = [(2.0, false), (3.0, true), (0.0, false), (1.0, true)][area as usize];
    for (row, (r, most)) in rows.iter().enumerate() {
        let share = if rest == 0 { 0 } else { (left as f64 * *most as f64 / rest as f64).round() as usize };
        rest -= most;
        let k = share.clamp(left.saturating_sub(rest), *most).min(left);
        let (a, b) = margins(*r, size);
        let (a, b) = if upright { (a, b) } else { (b, a) };
        for i in 0..k {
            // with room to spare they keep away from the ends, and one row isn't right above another
            let even = r * (quarter - a - b) / k as f64 >= size * 1.4;
            let shift = if row % 2 == 0 { -0.12 } else { 0.12 };
            let part = if even { (i as f64 + 0.5 + shift) / k as f64 } else { i as f64 / (k - 1).max(1) as f64 };
            let turn = start * quarter + a + (quarter - a - b) * part;
            out.push([r * turn.cos(), r * turn.sin()]);
        }
        left -= k;
    }
    // only for more than there could ever be room for
    out.resize(n, out.last().copied().unwrap_or([0.0; 2]));
    out
}

/// What's often used along with a technology, by how many objects and connections have both. Those that are most often first.
pub fn together(m: &Model, technology: &str) -> Vec<(Id, usize)> {
    let mut out: HashMap<&Id, usize> = HashMap::new();
    let lists = m.objects.values().map(|o| &o.technologies).chain(m.connections.values().map(|c| &c.technologies));
    for l in lists.filter(|l| l.iter().any(|t| t == technology)) {
        let once: HashSet<&Id> = l.iter().filter(|t| *t != technology && m.technologies.contains_key(*t)).collect();
        once.into_iter().for_each(|t| *out.entry(t).or_default() += 1);
    }
    let mut out: Vec<(Id, usize)> = out.into_iter().map(|(t, n)| (t.clone(), n)).collect();
    out.sort_by_cached_key(|(t, n)| (std::cmp::Reverse(*n), plain_name(&m.technologies[t].name), t.clone()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_never_touch_and_stay_in_their_part() {
        for ring in 0..5 {
            for n in [1, 2, 3, 7, 20, 60, 193] {
                let size = size_for(ring, n);
                for area in Area::ALL {
                    let all = places(area, ring, n);
                    assert_eq!(all.len(), n);
                    let (from, to) = (if ring == 0 { 0.0 } else { EDGES[ring - 1] }, EDGES[ring]);
                    for (i, p) in all.iter().enumerate() {
                        let r = p[0].hypot(p[1]);
                        assert!(r - size / 2.0 > from - 1e-9 && r + size / 2.0 < to + 1e-9, "{ring} {n}: {r} of {from} to {to}");
                        let own = match area {
                            Area::Languages => p[0] < 0.0 && p[1] < 0.0,
                            Area::Frameworks => p[0] > 0.0 && p[1] < 0.0,
                            Area::Data => p[0] > 0.0 && p[1] > 0.0,
                            Area::Infrastructure => p[0] < 0.0 && p[1] > 0.0,
                        };
                        assert!(own && p[1].abs() > size / 2.0 && p[0].abs() > AISLE + size / 2.0 - 1e-9, "{area:?} {p:?}");
                        assert!(all[..i].iter().all(|q| (p[0] - q[0]).hypot(p[1] - q[1]) > size), "{ring} {n} {area:?}");
                    }
                }
            }
        }
    }
}
