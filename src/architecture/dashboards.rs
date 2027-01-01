//! Pages with tiles: numbers of a landscape, how they were over time, lists, notes, and what other programs say. `docs/architecture/dashboards.md` has
//! what each number counts.
//!
//! They're beside the model, as releases are. Nothing is fetched here: an address and a question are only put together, and what came back is read.
//! No secret is ever in one. That a tile has one is known by whoever keeps it.

use super::delivery::{About, Missing, Numbers, Release, SPANS, main_environment, numbers};
use super::findings::{Severity, Text, findings};
use super::rules::{self, State};
use super::runs::{self, Against, Health, Look, Standing};
use super::talk::{Thread, by_day, day};
use super::{Graph, Id, Kind, Model, Status};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::{BTreeSet, HashSet};

/// How many are next to each other.
pub const COLUMNS: u32 = 12;
/// How many dashboards there are, and tiles on one.
pub const MOST_BOARDS: usize = 30;
pub const MOST_TILES: usize = 40;
const MOST_HIGH: u32 = 12;
const MOST_ROWS: u32 = MOST_HIGH * MOST_TILES as u32;
/// How many lines of a list and points of a line are kept.
pub const MOST_LINES: usize = 50;
pub const MOST_POINTS: usize = 750;
/// How much is read of what another program answers.
pub const MOST_ANSWER: usize = 1 << 20;
const MOST_NOTE: usize = 10_000;
const DAY: i64 = 24 * 60 * 60 * 1000;

fn unset<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

/// A number that a landscape has of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "TileMeasure"))]
#[serde(rename_all = "kebab-case")]
pub enum Measure {
    Objects,
    Connections,
    /// What's worth a look, without what was left as it is.
    Findings,
    /// How often a rule about the model is broken.
    BrokenRules,
    /// How much of the model was found in the code when that was looked at last, in percent.
    InCode,
    HowOften,
    LeadTime,
    FailureRate,
    TimeToRight,
    /// Open ones. Only on a server.
    Tasks,
    /// How many things run that the model doesn't know, or otherwise than it says.
    Runs,
    /// How much of what there's to be is ready, in percent.
    Ready,
}

impl Measure {
    pub const ALL: [Measure; 12] = [
        Measure::Objects, Measure::Connections, Measure::Findings, Measure::BrokenRules, Measure::InCode, Measure::HowOften, Measure::LeadTime, Measure::FailureRate, Measure::TimeToRight, Measure::Tasks,
        Measure::Runs, Measure::Ready,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Measure::Objects => "objects",
            Measure::Connections => "connections",
            Measure::Findings => "findings",
            Measure::BrokenRules => "broken-rules",
            Measure::InCode => "in-code",
            Measure::HowOften => "how-often",
            Measure::LeadTime => "lead-time",
            Measure::FailureRate => "failure-rate",
            Measure::TimeToRight => "time-to-right",
            Measure::Tasks => "tasks",
            Measure::Runs => "runs",
            Measure::Ready => "ready",
        }
    }

    /// The four about how things are brought to where people use them.
    pub fn is_of_delivery(self) -> bool {
        matches!(self, Measure::HowOften | Measure::LeadTime | Measure::FailureRate | Measure::TimeToRight)
    }

    /// Whether it can be asked for one domain.
    pub fn has_domain(self) -> bool {
        matches!(self, Measure::Objects | Measure::Connections | Measure::Findings | Measure::BrokenRules)
    }

    pub fn has_environment(self) -> bool {
        self.is_of_delivery() || matches!(self, Measure::Runs | Measure::Ready)
    }

    /// Whether there are single things behind it that can be listed.
    pub fn has_list(self) -> bool {
        !self.is_of_delivery() && !matches!(self, Measure::InCode)
    }

    /// Whether more of it is worse, for a status. Nothing if neither is better.
    pub fn is_worse_higher(self) -> Option<bool> {
        match self {
            Measure::Objects | Measure::Connections => None,
            Measure::InCode | Measure::HowOften | Measure::Ready => Some(false),
            _ => Some(true),
        }
    }

    pub fn unit(self) -> Unit {
        match self {
            Measure::InCode | Measure::FailureRate | Measure::Ready => Unit::Percent,
            Measure::LeadTime | Measure::TimeToRight => Unit::Time,
            Measure::HowOften => Unit::PerWeek,
            _ => Unit::Count,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum Unit {
    #[default]
    Count,
    Percent,
    /// Milliseconds.
    Time,
    PerWeek,
    /// As somebody wrote it.
    Own(String),
}

/// What a tile tells about.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "TileSource"))]
#[serde(tag = "kind", rename_all = "kebab-case", rename_all_fields = "camelCase")]
pub enum Source {
    Own {
        measure: Measure,
        /// Only what's in this domain.
        #[serde(default, skip_serializing_if = "unset")]
        domain: Option<Id>,
        /// For what's about one. Without it the one that people use.
        #[serde(default, skip_serializing_if = "unset")]
        environment: Option<Id>,
        /// For the numbers about releases: 4, 13, 26 or 52.
        #[serde(default, skip_serializing_if = "unset")]
        weeks: Option<i64>,
    },
    /// Markdown.
    Note { text: String },
    /// A question to Prometheus.
    Prometheus {
        /// Such as `https://prometheus.example.com`.
        address: String,
        query: String,
        /// How far back a line goes, in hours.
        #[serde(default, skip_serializing_if = "unset")]
        hours: Option<u32>,
    },
    /// Any address that answers with JSON.
    Json {
        address: String,
        /// Where in the answer it is, such as `data.items[0].count`.
        path: String,
    },
}

/// The same, or one that a newer version of the app made. That's kept and not shown.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(untagged, rename = "AnyTileSource"))]
#[serde(untagged)]
pub enum AnySource {
    Known(Source),
    Newer(Value),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "TileShow"))]
#[serde(rename_all = "kebab-case")]
pub enum Show {
    #[default]
    Number,
    /// How it was over time.
    Line,
    List,
    /// Whether it's fine, by the two limits.
    Status,
}

impl Show {
    pub const ALL: [Show; 4] = [Show::Number, Show::Line, Show::List, Show::Status];
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Tile {
    pub id: Id,
    /// What it's called. Without one it's what it tells about.
    #[serde(default, skip_serializing_if = "unset")]
    pub title: String,
    pub source: AnySource,
    #[serde(default, skip_serializing_if = "unset")]
    pub show: Show,
    /// Where it is, in columns and rows from the top left, and how large.
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    /// What's behind a number of another program, such as `ms`.
    #[serde(default, skip_serializing_if = "unset")]
    pub unit: String,
    /// For a status: from where on it's worth a look, and from where on it's bad. If the second is lower, less is worse.
    #[serde(default, skip_serializing_if = "unset")]
    pub look: Option<f64>,
    #[serde(default, skip_serializing_if = "unset")]
    pub bad: Option<f64>,
    #[serde(flatten)]
    #[cfg_attr(feature = "schema", schemars(skip))]
    pub extra: Map<String, Value>,
}

/// A page with tiles.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Dashboard {
    pub id: Id,
    pub name: String,
    #[serde(default)]
    pub tiles: Vec<Tile>,
    /// Whether links to the whole landscape and to parts of it have it too.
    #[serde(default, skip_serializing_if = "unset")]
    pub in_links: bool,
    #[serde(default, skip_serializing_if = "unset")]
    pub order: f64,
    #[serde(default, skip_serializing_if = "unset")]
    pub created: i64,
    #[serde(default, skip_serializing_if = "unset")]
    pub updated: i64,
    #[serde(flatten)]
    #[cfg_attr(feature = "schema", schemars(skip))]
    pub extra: Map<String, Value>,
}

impl Tile {
    pub fn new(id: Id, source: Source, show: Show) -> Tile {
        let (w, h) = usual(&source, show);
        Tile { id, title: String::new(), source: AnySource::Known(source), show, x: 0, y: 0, w, h, unit: String::new(), look: None, bad: None, extra: Map::new() }
    }

    pub fn known(&self) -> Option<&Source> {
        match &self.source {
            AnySource::Known(s) => Some(s),
            AnySource::Newer(_) => None,
        }
    }

    /// Whether another program is asked for it.
    pub fn is_outside(&self) -> bool {
        matches!(self.known(), Some(Source::Prometheus { .. } | Source::Json { .. }))
    }

    pub fn outside_address(&self) -> Option<&str> {
        match self.known()? {
            Source::Prometheus { address, .. } | Source::Json { address, .. } => Some(address),
            _ => None,
        }
    }

    /// What its numbers are kept under from day to day. Nothing if it has none.
    pub fn kept_as(&self) -> Option<String> {
        match self.known()? {
            Source::Own { measure, domain, environment, weeks } => {
                let part = |x: &Option<Id>, on: bool| x.as_ref().filter(|_| on).cloned().unwrap_or_default();
                let weeks = weeks.filter(|_| measure.is_of_delivery()).unwrap_or_default();
                Some(format!("{}/{}/{}/{weeks}", measure.id(), part(domain, measure.has_domain()), part(environment, measure.has_environment())))
            }
            Source::Note { .. } => None,
            // another question is another number
            s => Some(format!("tile/{}/{:x}", self.id, print(&serde_json::to_string(s).unwrap_or_default()))),
        }
    }
}

/// FNV-1a, which is the same wherever it's worked out.
fn print(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3))
}

/// How large one is to begin with.
pub fn usual(s: &Source, show: Show) -> (u32, u32) {
    match (s, show) {
        (Source::Note { .. }, _) => (6, 2),
        (_, Show::Number | Show::Status) => (3, 2),
        (_, Show::Line) => (6, 3),
        (_, Show::List) => (6, 4),
    }
}

// --------------------------------------------------------------------------- the grid

fn meet(a: &Tile, b: &Tile) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

/// Puts a size and a place into what there can be.
fn fitted(t: &mut Tile) {
    t.w = t.w.clamp(2, COLUMNS);
    t.h = t.h.clamp(1, MOST_HIGH);
    t.x = t.x.min(COLUMNS - t.w);
    t.y = t.y.min(MOST_ROWS);
}

/// Has no two tiles lie over each other and leaves no gaps above them. `first` keeps its place, and the others make room for it.
pub fn arrange(tiles: &mut [Tile], first: Option<&str>) {
    tiles.iter_mut().for_each(fitted);
    let mut order: Vec<usize> = (0..tiles.len()).collect();
    order.sort_by_key(|i| (first != Some(tiles[*i].id.as_str()), tiles[*i].y, tiles[*i].x, *i));
    for n in 0..order.len() {
        // as far down as it takes. Each step leads below one of those that are placed, so it ends
        while let Some(y) = order[..n].iter().filter(|j| meet(&tiles[**j], &tiles[order[n]])).map(|j| tiles[*j].y + tiles[*j].h).max() {
            tiles[order[n]].y = y;
        }
    }
    order.sort_by_key(|i| (tiles[*i].y, tiles[*i].x, *i));
    for n in 0..order.len() {
        let t = &tiles[order[n]];
        let y = order[..n].iter().map(|j| &tiles[*j]).filter(|o| o.x < t.x + t.w && t.x < o.x + o.w).map(|o| o.y + o.h).max().unwrap_or(0);
        tiles[order[n]].y = y;
    }
}

/// The places of the tiles in the order that they're read.
pub fn in_order(tiles: &[Tile]) -> Vec<usize> {
    let mut all: Vec<usize> = (0..tiles.len()).collect();
    all.sort_by_key(|i| (tiles[*i].y, tiles[*i].x, *i));
    all
}

/// Moves or sizes one by so many columns and rows. Up and down goes past the tile that's there, and not only into it.
pub fn nudge(tiles: &mut [Tile], id: &str, (x, y): (i32, i32), size: bool) {
    let Some(i) = tiles.iter().position(|t| t.id == id) else { return };
    let t = tiles[i].clone();
    let plus = |a: u32, b: i32| (i64::from(a) + i64::from(b)).clamp(0, i64::from(MOST_ROWS)) as u32;
    if size {
        (tiles[i].w, tiles[i].h) = (plus(t.w, x).min(COLUMNS - t.x.min(COLUMNS - 2)), plus(t.h, y));
        return arrange(tiles, Some(id));
    }
    tiles[i].x = plus(t.x, x);
    let beside = |o: &&Tile| o.id != t.id && o.x < t.x + t.w && t.x < o.x + o.w;
    if y > 0 {
        // behind the next one under it, which goes up then
        if let Some(below) = tiles.iter().filter(beside).filter(|o| o.y >= t.y + t.h).map(|o| (o.y, o.y + o.h)).min() {
            tiles[i].y = below.1;
        }
    }
    if y < 0 && let Some(above) = tiles.iter().filter(beside).filter(|o| o.y + o.h <= t.y).map(|o| (o.y + o.h, o.y)).max() {
        tiles[i].y = above.1;
    }
    arrange(tiles, Some(id));
}

// ----------------------------------------------------------------------------- what's fine

fn line(s: &str, most: usize) -> String {
    s.chars().filter(|c| !runs::is_odd(*c)).take(most).collect::<String>().trim().to_string()
}

/// Whether an address could be asked, as far as that can be told from how it's written.
pub fn address_trouble(a: &str) -> Option<&'static str> {
    let rest = a.strip_prefix("https://").or_else(|| a.strip_prefix("http://"));
    match rest {
        None => Some("The address begins with https:// or http://."),
        Some(r) if r.is_empty() || r.starts_with(['/', '?', '#', ':']) => Some("The address needs a name of a server."),
        Some(r) if r.split(['/', '?', '#']).next().is_some_and(|h| h.contains('@')) => Some("There can't be a name or a password in the address. Give it a secret of its own."),
        Some(_) if a.len() > 2000 || a.chars().any(|c| c.is_whitespace() || runs::is_odd(c)) => Some("The address is too long, or has signs in it that can't be there."),
        Some(r) if r.contains('#') => Some("There can't be a # in the address."),
        Some(_) => None,
    }
}

/// Makes one fit: texts that aren't too long, and tiles that lie next to each other. The mistake is a sentence.
pub fn tidied(mut d: Dashboard) -> Result<Dashboard, String> {
    d.name = line(&d.name, 100);
    if d.name.is_empty() {
        return Err("It needs a name.".into());
    }
    if d.tiles.len() > MOST_TILES {
        return Err(format!("A dashboard has {MOST_TILES} tiles at most."));
    }
    if !d.order.is_finite() {
        d.order = 0.0;
    }
    let mut ids = HashSet::new();
    for t in &mut d.tiles {
        if t.id.is_empty() || t.id.len() > 64 || !ids.insert(t.id.clone()) {
            return Err("Each tile needs an id of its own.".into());
        }
        (t.title, t.unit) = (line(&t.title, 100), line(&t.unit, 20));
        t.look = t.look.filter(|v| v.is_finite());
        t.bad = t.bad.filter(|v| v.is_finite());
        match &mut t.source {
            AnySource::Known(Source::Note { text }) if text.chars().count() > MOST_NOTE => return Err(format!("A note has up to {MOST_NOTE} letters.")),
            AnySource::Known(Source::Own { weeks: Some(w), .. }) if !SPANS.iter().any(|s| s.0 == *w) => return Err("There are 4, 13, 26 or 52 weeks.".into()),
            AnySource::Known(Source::Prometheus { address, query, hours }) => {
                *address = address.trim().trim_end_matches('/').into();
                *query = query.trim().into();
                *hours = hours.map(|h| h.clamp(1, 24 * 90));
                if let Some(e) = address_trouble(address) {
                    return Err(e.into());
                }
                if address.contains('?') {
                    return Err("The address of Prometheus has no question in it. That goes into its own field.".into());
                }
                if query.is_empty() || query.len() > 4000 {
                    return Err("Say what Prometheus is asked, in up to 4000 letters.".into());
                }
            }
            AnySource::Known(Source::Json { address, path }) => {
                (*address, *path) = (address.trim().into(), path.trim().into());
                if let Some(e) = address_trouble(address) {
                    return Err(e.into());
                }
                steps(path)?;
            }
            AnySource::Newer(v) if v.to_string().len() > 10_000 => return Err("A tile is too large.".into()),
            _ => {}
        }
    }
    arrange(&mut d.tiles, None);
    Ok(d)
}

/// Those of a file as they can be shown. Whoever wrote it may not have been this app, so tiles can lie outside of the grid or over each other, and there can
/// be far too many. The file itself stays as it is until somebody changes one.
pub fn to_show(all: &[Dashboard]) -> Vec<Dashboard> {
    all.iter().take(MOST_BOARDS).map(|d| {
        let mut ids = HashSet::new();
        let l = &d.tiles;
        let placed = |t: &Tile| (2..=COLUMNS).contains(&t.w) && (1..=MOST_HIGH).contains(&t.h) && t.x <= COLUMNS - t.w && t.y <= MOST_ROWS;
        if l.len() <= MOST_TILES && l.iter().all(|t| placed(t) && ids.insert(t.id.as_str())) && !l.iter().enumerate().any(|(i, a)| l[i + 1..].iter().any(|b| meet(a, b))) {
            return d.clone();
        }
        ids.clear();
        let mut tiles: Vec<Tile> = l.iter().filter(|t| ids.insert(t.id.as_str())).take(MOST_TILES).cloned().collect();
        arrange(&mut tiles, None);
        Dashboard { tiles, id: d.id.clone(), name: d.name.clone(), extra: d.extra.clone(), ..*d }
    }).collect()
}

// ---------------------------------------------------------------------------- what a tile says

/// Why there's no number.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "WhyNoValue"))]
#[serde(rename_all = "kebab-case")]
pub enum Why {
    Releases(Missing),
    NoEnvironment,
    NoRules,
    /// The code wasn't looked at yet.
    NoCode,
    /// Tasks are between people, so there are none in a file.
    NoTasks,
    /// What runs wasn't looked at yet.
    NotLooked,
    /// The domain or the environment is gone.
    Gone,
    /// Nobody asked yet, or nothing came yet.
    NotAsked,
    /// Whoever looks isn't shown this.
    NotShown,
    /// It's from a newer version of the app.
    Newer,
    /// What went wrong, in a sentence.
    Failed(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "TileTone"))]
#[serde(rename_all = "kebab-case")]
pub enum Tone {
    #[default]
    Plain,
    Fine,
    Look,
    Bad,
}

/// One line of a list.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub text: Text,
    pub about: Text,
    pub object: Option<Id>,
    pub tone: Tone,
}

/// What a tile shows.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Said {
    pub number: Option<f64>,
    /// What another program says in words.
    pub word: Option<String>,
    pub why: Option<Why>,
    pub unit: Unit,
    /// In how many of how many it's known, for what's below a number.
    pub of: Option<(usize, usize)>,
    pub lines: Vec<Line>,
    /// How many there are in all, if it's more than the lines.
    pub all: usize,
    /// Times with their numbers, the first one first.
    pub past: Vec<(i64, f64)>,
    /// Since when that's known.
    pub time: Option<i64>,
}

impl Said {
    pub fn no(w: Why) -> Said {
        Said { why: Some(w), ..Default::default() }
    }
}

/// All that numbers are worked out from.
pub struct Facts<'a> {
    pub model: &'a Model,
    pub graph: &'a Graph,
    pub releases: &'a [Release],
    pub looks: &'a [Look],
    /// Nothing in a file, as there's nobody to do any.
    pub tasks: Option<&'a [Thread]>,
    /// What the organization decided about technologies.
    pub shared: &'a super::radar::Verdicts,
    pub now: i64,
    /// Today, as in 2027-01-31.
    pub today: String,
}

fn severity(s: Severity) -> Tone {
    match s {
        Severity::High => Tone::Bad,
        Severity::Medium => Tone::Look,
        _ => Tone::Plain,
    }
}

fn severity_text(s: Severity) -> Text {
    match s {
        Severity::High => Text::new("arch.high", "High", &[]),
        Severity::Medium => Text::new("arch.medium", "Medium", &[]),
        Severity::Low => Text::new("arch.low", "Low", &[]),
    }
}

fn plain(s: impl Into<String>) -> Text {
    Text::new("arch.as_it_is", "{text}", &[("text", s.into())])
}

/// What's found in a model, of things that whoever looks is shown.
pub fn found(m: &Model, g: &Graph, domain: Option<&str>, shown: &dyn Fn(&Id) -> bool) -> Said {
    let mut all: Vec<Line> = findings(m, g, domain).iter().filter(|x| x.left.is_none() && x.objects.iter().all(shown))
        .map(|x| Line { text: x.title(m), about: severity_text(x.severity), object: x.objects.first().cloned(), tone: severity(x.severity) }).collect();
    let n = all.len();
    all.truncate(MOST_LINES);
    Said { number: Some(n as f64), all: n, lines: all, ..Default::default() }
}

/// Works out one of the landscape's own numbers as it is now.
pub fn own(f: &Facts, s: &Source) -> Said {
    let Source::Own { measure, domain, environment, weeks } = s else { return Said::no(Why::NotAsked) };
    let m = f.model;
    let unit = measure.unit();
    let domain = domain.as_ref().filter(|_| measure.has_domain());
    if domain.is_some_and(|d| !m.domains.contains_key(d)) || environment.as_ref().is_some_and(|e| measure.has_environment() && !m.environments.contains_key(e)) {
        return Said::no(Why::Gone);
    }
    let of_domain = |o: &Id| domain.is_none_or(|d| m.objects.get(o).is_some_and(|o| o.domain == *d));
    let listed = |mut all: Vec<Line>, unit: Unit| {
        let n = all.len();
        all.truncate(MOST_LINES);
        Said { number: Some(n as f64), all: n, lines: all, unit, ..Default::default() }
    };
    match measure {
        Measure::Objects => {
            let counts = |k: super::ObjectKind| m.objects.values().filter(|o| o.kind == k && o.status != Status::Removed && of_domain(&o.id)).count();
            use super::ObjectKind::{Actor, App, Code, Component, Store, System};
            let all: Vec<(super::ObjectKind, usize)> = [Actor, System, App, Store, Component, Code].into_iter().map(|k| (k, counts(k))).filter(|x| x.1 > 0).collect();
            let n: usize = all.iter().map(|x| x.1).sum();
            let word = |k: super::ObjectKind| match k {
                Actor => ("arch.many_actors", "Actors"),
                System => ("arch.many_systems", "Systems"),
                App => ("arch.many_apps", "Apps"),
                Store => ("arch.many_stores", "Stores"),
                Component => ("arch.many_components", "Components"),
                _ => ("arch.many_code", "Code"),
            };
            let lines = all.into_iter().map(|(k, n)| { let w = word(k); Line { text: Text::new(w.0, w.1, &[]), about: plain(n.to_string()), object: None, tone: Tone::Plain } }).collect::<Vec<_>>();
            Said { number: Some(n as f64), all: lines.len(), lines, unit, ..Default::default() }
        }
        Measure::Connections => {
            // the most connected first, as a list of all says nothing
            let real = |o: &Id| m.objects.get(o).is_some_and(|o| !o.kind.is_deployed());
            let all: Vec<_> = m.connections.values().filter(|c| c.status != Status::Removed && real(&c.from) && real(&c.to) && (of_domain(&c.from) || of_domain(&c.to))).collect();
            let mut by: std::collections::HashMap<&Id, usize> = Default::default();
            all.iter().for_each(|c| [&c.from, &c.to].into_iter().filter(|o| of_domain(o)).for_each(|o| *by.entry(o).or_default() += 1));
            let mut by: Vec<(&Id, usize)> = by.into_iter().collect();
            by.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
            let n = by.len();
            let lines = by.into_iter().take(MOST_LINES).map(|(o, n)| Line { text: plain(m.path_of(o)), about: plain(n.to_string()), object: Some(o.clone()), tone: Tone::Plain }).collect();
            Said { number: Some(all.len() as f64), all: n, lines, unit, ..Default::default() }
        }
        Measure::Findings => found(m, f.graph, domain.map(|d| d.as_str()), &|_| true),
        Measure::BrokenRules => {
            if m.landscape.rules.is_empty() {
                return Said::no(Why::NoRules);
            }
            let o = rules::check_model(m, f.graph, f.shared);
            let name = |r: &Id| m.landscape.rules.get(r).map(|r| r.name.clone()).unwrap_or_default();
            let lines: Vec<Line> = o.open().filter(|b| domain.is_none() || b.objects.iter().any(of_domain)).map(|b| Line { text: b.text.clone(), about: plain(name(&b.rule)), object: b.objects.first().cloned(), tone: severity(b.severity) }).collect();
            let told = o.states.values().filter(|s| matches!(s, State::Kept | State::Broken(_))).count();
            let kept = o.states.values().filter(|s| matches!(s, State::Kept)).count();
            Said { of: Some((kept, told)), ..listed(lines, unit) }
        }
        Measure::InCode => {
            let all: Vec<(i64, f64)> = m.landscape.code.days.iter().filter_map(|(d, n)| Some((day_ms(d)?, f64::from(n.number()?)))).collect();
            let Some((_, d)) = m.landscape.code.days.iter().rev().find(|(_, n)| n.number().is_some()) else { return Said::no(Why::NoCode) };
            let last = all.last().copied();
            Said { number: last.map(|l| l.1), time: last.map(|l| l.0), of: Some((d.found as usize, d.counted as usize)), past: tail(all), unit, ..Default::default() }
        }
        Measure::HowOften | Measure::LeadTime | Measure::FailureRate | Measure::TimeToRight => {
            let Some(e) = environment.clone().or_else(|| main_environment(m)) else { return Said::no(Why::NoEnvironment) };
            let n = numbers(m, f.releases, &About { environment: e, objects: None, until: f.now, weeks: weeks.unwrap_or(13) });
            four(*measure, &n)
        }
        Measure::Tasks => {
            let Some(all) = f.tasks else { return Said::no(Why::NoTasks) };
            let mut open: Vec<&Thread> = all.iter().filter(|t| t.task.is_some() && t.resolved.is_none()).collect();
            open.sort_by_cached_key(|t| by_day(t));
            let line = |t: &&Thread| {
                let task = t.task.clone().unwrap_or_default();
                let text = super::talk::with_names(t.messages.first().map_or("", |m| &m.text), |u| t.people.get(u).cloned());
                let late = task.day.as_deref().and_then(day).is_some_and(|d| d < f.today);
                let about = [task.name, task.day.unwrap_or_default()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
                Line { text: plain(text.lines().next().unwrap_or_default().chars().take(200).collect::<String>()), about: plain(about), object: t.anchor.object.clone(), tone: if late { Tone::Bad } else { Tone::Plain } }
            };
            listed(open.iter().map(line).collect(), unit)
        }
        Measure::Runs | Measure::Ready => {
            let Some(e) = environment.clone().or_else(|| main_environment(m)) else { return Said::no(Why::NoEnvironment) };
            if !f.looks.iter().any(|l| l.environment == e) {
                return Said::no(Why::NotLooked);
            }
            let a = runs::against(m, &e, f.looks, f.releases);
            if *measure == Measure::Runs { otherwise(m, &a) } else { ready(m, &a) }
        }
    }
}

fn four(m: Measure, n: &Numbers) -> Said {
    let x = &n.whole;
    let part = |f: &dyn Fn(&super::delivery::Counted) -> Option<f64>| n.parts.iter().filter_map(|p| Some((p.until, f(p)?))).collect::<Vec<_>>();
    let days = n.parts.first().map_or(7.0, |p| (p.until - p.from) as f64 / DAY as f64).max(1.0);
    let (v, of, past) = match m {
        Measure::HowOften => (n.often(), None, part(&|p| Some(p.live as f64 * 7.0 / days))),
        Measure::LeadTime => (n.lead().map(|v| v as f64), Some((x.lead_of, x.live)), part(&|p| p.lead.map(|v| v as f64))),
        Measure::FailureRate => (n.wrong().map(|v| v * 100.0), Some((x.wrong, x.ended)), part(&|p| (p.ended > 0).then(|| p.wrong as f64 * 100.0 / p.ended as f64))),
        _ => (n.mended().map(|v| v as f64), Some((x.mended_of, x.wrong)), part(&|p| p.mended.map(|v| v as f64))),
    };
    let why = v.as_ref().err().map(|w| Why::Releases(*w));
    // a line of nothing but noughts isn't one
    Said { number: v.ok(), past: if why == Some(Why::Releases(Missing::NoReleases)) { vec![] } else { past }, why, of, unit: m.unit(), ..Default::default() }
}

/// What a row of the comparison is called, and what's different or how many are ready.
pub fn row_line(m: &Model, a: &Against, r: &runs::Row, differs: bool) -> Line {
    let name = r.object.as_ref().map(|o| m.path_of(o)).or_else(|| r.things.first().map(|i| a.things[*i].key())).unwrap_or_default();
    let n = |v: u64| v.to_string();
    let about = match (r.standing, r.differences.first()) {
        _ if !differs => plain(r.ready.map(|x| format!("{}/{}", x.0, x.1)).unwrap_or_default()),
        (Standing::OnlyRuns, _) => Text::new("arch.k_short_runs", "not in the model", &[]),
        (_, Some(runs::Difference::NoInstance)) => Text::new("arch.k_short_none", "no instance", &[]),
        (Standing::OnlyModel, _) => Text::new("arch.k_short_model", "not running", &[]),
        (_, Some(runs::Difference::Count { model, runs })) => Text::new("arch.k_short_count", "{runs}, not {model}", &[("runs", n(*runs)), ("model", n(*model))]),
        (_, Some(runs::Difference::Version { released, runs })) => Text::new("arch.k_short_version", "{runs}, not {released}", &[("runs", runs.clone()), ("released", released.clone())]),
        _ => plain(""),
    };
    let tone = match r.health {
        Health::Down => Tone::Bad,
        Health::Partly => Tone::Look,
        Health::Fine if !differs => Tone::Fine,
        _ => Tone::Plain,
    };
    Line { text: plain(name), about, object: r.object.clone(), tone }
}

fn otherwise(m: &Model, a: &Against) -> Said {
    let all: Vec<&runs::Row> = a.rows.iter().filter(|r| matches!(r.standing, Standing::Different | Standing::OnlyRuns | Standing::OnlyModel)).collect();
    let n = all.len();
    let whole = a.rows.iter().filter(|r| r.standing != Standing::LeftOut).count();
    Said { number: Some(n as f64), all: n, lines: all.into_iter().take(MOST_LINES).map(|r| row_line(m, a, r, true)).collect(), of: Some((whole - n, whole)), time: a.time, ..Default::default() }
}

fn ready(m: &Model, a: &Against) -> Said {
    let mut all: Vec<&runs::Row> = a.rows.iter().filter(|r| r.ready.is_some() && r.standing != Standing::LeftOut).collect();
    all.sort_by_key(|r| std::cmp::Reverse(r.health));
    // more than there are to be, as while one takes the place of another, doesn't make up for what's missing elsewhere
    let (r, w) = all.iter().filter_map(|r| r.ready).fold((0u64, 0u64), |x, y| (x.0.saturating_add(y.0.min(y.1)), x.1.saturating_add(y.1)));
    if w == 0 {
        return Said { time: a.time, ..Said::no(Why::NotLooked) };
    }
    let lines = all.iter().take(MOST_LINES).map(|r| row_line(m, a, r, false)).collect();
    Said { number: Some((r as f64 * 100.0 / w as f64).floor()), unit: Unit::Percent, of: Some((r as usize, w as usize)), all: all.len(), lines, time: a.time, ..Default::default() }
}

/// The last ones, if there are too many.
fn tail(mut l: Vec<(i64, f64)>) -> Vec<(i64, f64)> {
    l.drain(..l.len().saturating_sub(MOST_POINTS));
    l
}

/// The middle of a day such as 2027-01-31.
pub fn day_ms(d: &str) -> Option<i64> {
    chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").ok()?.and_hms_opt(12, 0, 0).map(|t| t.and_utc().timestamp_millis())
}

/// How a number was in the versions that were kept, for a file that has nobody to note it each day. Only of what the model alone tells.
pub fn from_versions(versions: &[super::Version], s: &Source, shared: &super::radar::Verdicts) -> Vec<(i64, f64)> {
    let Source::Own { measure, .. } = s else { return vec![] };
    if !matches!(measure, Measure::Objects | Measure::Connections | Measure::Findings | Measure::BrokenRules) {
        return vec![];
    }
    let mut all: Vec<&super::Version> = versions.iter().collect();
    all.sort_by_key(|v| v.time);
    let most = if matches!(measure, Measure::Objects | Measure::Connections) { 200 } else { 30 };
    all[all.len().saturating_sub(most)..].iter().filter_map(|v| {
        let graph = Graph::new(&v.model);
        let f = Facts { model: &v.model, graph: &graph, releases: &[], looks: &[], tasks: None, shared, now: v.time, today: String::new() };
        Some((v.time, own(&f, s).number?))
    }).collect()
}

/// How it stands by the limits of a tile. Nothing if it has none, or if there's no number.
pub fn tone(t: &Tile, s: &Said) -> Option<Tone> {
    let n = s.number?;
    let (look, bad) = match (t.look, t.bad) {
        (None, None) => {
            // what's counted as a mistake is fine if there's none
            let Some(Source::Own { measure: Measure::Findings | Measure::BrokenRules | Measure::Runs | Measure::Tasks, .. }) = t.known() else { return None };
            (Some(1.0), None)
        }
        x => x,
    };
    let higher = match (look, bad, t.known()) {
        (Some(l), Some(b), _) if l != b => b > l,
        (_, _, Some(Source::Own { measure, .. })) => measure.is_worse_higher().unwrap_or(true),
        _ => true,
    };
    let beyond = |l: Option<f64>| l.is_some_and(|l| if higher { n >= l } else { n <= l });
    Some(if beyond(bad) { Tone::Bad } else if beyond(look) { Tone::Look } else { Tone::Fine })
}

// ------------------------------------------------------------------------------ from outside

/// What came of asking another program.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "TileAnswer"))]
#[serde(rename_all = "camelCase", default)]
pub struct Got {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub word: Option<String>,
    /// Times in milliseconds with their numbers.
    #[serde(skip_serializing_if = "unset")]
    pub past: Vec<(i64, f64)>,
    /// What's in a list, each with what it's worth.
    #[serde(skip_serializing_if = "unset")]
    pub lines: Vec<(String, String)>,
    /// When it was asked.
    pub time: i64,
    /// What went wrong, in a sentence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trouble: Option<String>,
}

fn escaped(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// The address that's asked for a tile.
pub fn question(t: &Tile, now: i64) -> Option<String> {
    match t.known()? {
        Source::Json { address, .. } => Some(address.clone()),
        Source::Prometheus { address, query, hours } => {
            let now = now.div_euclid(1000);
            Some(if t.show == Show::Line {
                let long = i64::from(hours.unwrap_or(24).clamp(1, 24 * 90)) * 3600;
                // about a hundred points are as many as can be told apart
                let step = (long / 120).max(15);
                let until = now - now % step;
                format!("{address}/api/v1/query_range?query={}&start={}&end={until}&step={step}", escaped(query), until - long)
            } else {
                format!("{address}/api/v1/query?query={}&time={now}", escaped(query))
            })
        }
        _ => None,
    }
}

/// Reads what came back for a tile.
pub fn answer(t: &Tile, text: &str, now: i64) -> Got {
    let read = || -> Result<Got, String> {
        if text.len() > MOST_ANSWER {
            return Err("The answer is larger than 1 MB.".into());
        }
        let v: Value = serde_json::from_str(text).map_err(|_| "The answer isn't JSON.".to_string())?;
        match t.known() {
            Some(Source::Prometheus { .. }) => prometheus(&v, t.show),
            Some(Source::Json { path, .. }) => from_json(&v, path, t.show),
            _ => Err("There's nothing to ask.".into()),
        }
    };
    match read() {
        Ok(g) => Got { time: now, ..g },
        Err(e) => Got { time: now, trouble: Some(e), ..Default::default() },
    }
}

fn number(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse().ok(),
        Value::Bool(b) => Some(f64::from(u8::from(*b))),
        _ => None,
    }.filter(|n: &f64| n.is_finite())
}

fn in_words(v: &Value) -> String {
    match v {
        Value::String(s) => line(s, 200),
        Value::Null => "–".into(),
        v => line(&v.to_string(), 200),
    }
}

/// What's called something in a list by its labels, as Prometheus writes it.
fn labels(v: &Value) -> String {
    let all: Vec<String> = v.as_object().into_iter().flatten().filter(|x| x.0 != "__name__").map(|(k, v)| format!("{k}={}", v.as_str().unwrap_or_default())).collect();
    let name = v["__name__"].as_str().unwrap_or_default();
    let s = if all.is_empty() { name.to_string() } else { all.join(", ") };
    if s.is_empty() { "–".into() } else { line(&s, 200) }
}

fn prometheus(v: &Value, show: Show) -> Result<Got, String> {
    if v["status"] != "success" {
        let e = line(v["error"].as_str().unwrap_or_default(), 300);
        return Err(if e.is_empty() { "That isn't an answer of Prometheus.".into() } else { format!("Prometheus says: {e}") });
    }
    let (kind, all) = (v["data"]["resultType"].as_str().unwrap_or_default(), &v["data"]["result"]);
    let point = |p: &Value| Some(((p[0].as_f64()? * 1000.0) as i64, number(&p[1])?));
    if kind == "scalar" {
        return Ok(Got { number: point(all).map(|p| p.1), ..Default::default() });
    }
    let all = all.as_array().ok_or("That isn't an answer of Prometheus.")?;
    let several = || format!("It gives {} series. Ask for one, such as with sum(…), or show it as a list.", all.len());
    match kind {
        "matrix" if all.len() > 1 => Err(several()),
        "matrix" => {
            let past = tail(all.first().and_then(|s| s["values"].as_array()).into_iter().flatten().take(20_000).filter_map(point).collect());
            Ok(Got { number: past.last().map(|p| p.1), past, ..Default::default() })
        }
        "vector" if show == Show::List => {
            let lines = all.iter().take(MOST_LINES).map(|s| (labels(&s["metric"]), number(&s["value"][1]).map_or("–".into(), short))).collect();
            Ok(Got { number: Some(all.len() as f64), lines, ..Default::default() })
        }
        "vector" if all.len() > 1 => Err(several()),
        // no series isn't nought
        "vector" if all.is_empty() => Err("Prometheus knows nothing of that.".into()),
        "vector" => Ok(Got { number: number(&all[0]["value"][1]), ..Default::default() }),
        _ => Err("That isn't an answer of Prometheus.".into()),
    }
}

/// A number in few letters.
pub fn short(n: f64) -> String {
    if n.abs() >= 1e15 { return format!("{n:.2e}") }
    let digits = if n == n.trunc() || n.abs() >= 1000.0 { 0 } else if n.abs() >= 10.0 { 1 } else if n.abs() >= 0.1 { 2 } else { 4 };
    let s = format!("{n:.digits$}");
    if digits > 0 { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

enum Step {
    Name(String),
    At(usize),
    Each,
}

/// Reads a path such as `data.items[0]["a.b"]`, or `items[*].count` for each of a list.
fn steps(path: &str) -> Result<Vec<Step>, String> {
    let odd = || "The path can't be read. It's like data.items[0].count, or items[*].count for each of a list.".to_string();
    if path.len() > 500 {
        return Err("The path is too long.".into());
    }
    let (mut out, mut rest) = (vec![], path.trim().trim_start_matches('$').trim_start_matches('.'));
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix('[') {
            let quote = r.chars().next().filter(|c| matches!(c, '"' | '\''));
            let (inner, after) = match quote {
                Some(q) => r[1..].split_once(&format!("{q}]")).ok_or_else(odd)?,
                None => r.split_once(']').ok_or_else(odd)?,
            };
            out.push(match inner {
                i if quote.is_some() => Step::Name(i.into()),
                "*" => Step::Each,
                i => Step::At(i.trim().parse().map_err(|_| odd())?),
            });
            rest = after.strip_prefix('.').unwrap_or(after);
        } else {
            let end = rest.find(['.', '[']).unwrap_or(rest.len());
            if end == 0 {
                return Err(odd());
            }
            out.push(Step::Name(rest[..end].into()));
            rest = rest[end..].strip_prefix('.').unwrap_or(&rest[end..]);
        }
        if out.len() > 30 {
            return Err(odd());
        }
    }
    Ok(out)
}

fn from_json(v: &Value, path: &str, show: Show) -> Result<Got, String> {
    let mut at: Vec<&Value> = vec![v];
    for s in steps(path)? {
        at = at.into_iter().flat_map(|v| match &s {
            Step::Name(n) => v.get(n).into_iter().collect::<Vec<_>>(),
            Step::At(i) => v.get(*i).into_iter().collect(),
            Step::Each => v.as_array().map(|l| l.iter().take(5000).collect()).unwrap_or_default(),
        }).take(5000).collect();
    }
    if at.is_empty() {
        return Err(format!("There's nothing at {} in the answer.", if path.is_empty() { "the top" } else { path }));
    }
    // a list that isn't taken apart is meant as one
    let all: Vec<&Value> = match &at[..] {
        [Value::Array(l)] => l.iter().take(5000).collect(),
        _ => at.clone(),
    };
    match show {
        Show::List => {
            let called = |v: &Value| ["name", "title", "id"].iter().find_map(|k| v.get(k).filter(|x| !x.is_null())).map(in_words);
            let line = |(i, v): (usize, &&Value)| match v {
                Value::Object(o) => {
                    let first = called(v).unwrap_or_else(|| (i + 1).to_string());
                    let rest = ["value", "count", "status", "state"].iter().find_map(|k| o.get(*k)).map(in_words).unwrap_or_default();
                    (first, rest)
                }
                v => (in_words(v), String::new()),
            };
            Ok(Got { number: Some(all.len() as f64), lines: all.iter().enumerate().take(MOST_LINES).map(line).collect(), ..Default::default() })
        }
        Show::Line if all.len() > 1 => {
            // pairs of a time and a number, in seconds or in milliseconds
            let point = |v: &&Value| {
                let (t, n) = (number(v.get(0)?)?, number(v.get(1)?)?);
                let t = if t.abs() < 1e11 { t * 1000.0 } else { t };
                (t.abs() < 1e15).then_some((t as i64, n))
            };
            let mut past: Vec<(i64, f64)> = all.iter().filter_map(point).collect();
            if past.is_empty() {
                return Err("A line needs pairs of a time and a number, or a single number that's kept each day.".into());
            }
            past.sort_by_key(|p| p.0);
            Ok(Got { number: past.last().map(|p| p.1), past: tail(past), ..Default::default() })
        }
        _ => match at[..] {
            [v @ (Value::Array(_) | Value::Object(_))] => Err(format!("What's there is {}, and not a number. Go further into it with the path.", if v.is_array() { "a list" } else { "an object" })),
            [v] => Ok(Got { number: number(v), word: if number(v).is_none() || v.is_boolean() { Some(in_words(v)) } else { None }, ..Default::default() }),
            _ => Err(format!("There are {} there. Choose one, such as with [0], or show it as a list.", at.len())),
        },
    }
}

/// What a tile shows of that. `kept` is what was noted day by day.
pub fn outside(t: &Tile, g: Option<&Got>, kept: &[(i64, f64)]) -> Said {
    let Some(g) = g else { return Said::no(Why::NotAsked) };
    let unit = if t.unit.is_empty() { Unit::Count } else { Unit::Own(t.unit.clone()) };
    let past = if g.past.is_empty() { with_now(kept, g.number.map(|n| (g.time, n))) } else { g.past.clone() };
    let lines: Vec<Line> = g.lines.iter().map(|(a, b)| Line { text: plain(a.clone()), about: plain(b.clone()), object: None, tone: Tone::Plain }).collect();
    Said { number: g.number, word: g.word.clone(), why: g.trouble.clone().map(Why::Failed), unit, of: None, all: g.number.filter(|_| !lines.is_empty()).map_or(lines.len(), |n| n as usize), lines, past, time: Some(g.time) }
}

/// What was kept, with how it is now at its end.
pub fn with_now(kept: &[(i64, f64)], now: Option<(i64, f64)>) -> Vec<(i64, f64)> {
    let mut all: Vec<(i64, f64)> = kept.iter().filter(|k| now.is_none_or(|n| k.0 < n.0 - DAY / 2)).copied().collect();
    all.extend(now);
    tail(all)
}

/// A dashboard to begin with, of what there is to tell.
pub fn example(m: &Model, name: &str, has_releases: bool, has_looks: bool, has_tasks: bool, new_id: &mut dyn FnMut() -> Id) -> Dashboard {
    let own = |measure| Source::Own { measure, domain: None, environment: None, weeks: None };
    let mut all = vec![(Measure::Objects, Show::Number), (Measure::Connections, Show::Number), (Measure::Findings, Show::Status)];
    if !m.landscape.rules.is_empty() {
        all.push((Measure::BrokenRules, Show::Status));
    }
    if !m.landscape.code.days.is_empty() {
        all.push((Measure::InCode, Show::Line));
    }
    if has_releases {
        all.push((Measure::HowOften, Show::Line));
        all.push((Measure::FailureRate, Show::Number));
    }
    if has_looks {
        all.push((Measure::Ready, Show::Status));
        all.push((Measure::Runs, Show::List));
    }
    if has_tasks {
        all.push((Measure::Tasks, Show::List));
    }
    all.push((Measure::Findings, Show::List));
    let mut tiles: Vec<Tile> = vec![];
    for (measure, show) in all {
        add(&mut tiles, Tile::new(new_id(), own(measure), show));
    }
    Dashboard { id: new_id(), name: name.into(), tiles, ..Default::default() }
}

/// Puts one more where there's room for it first.
pub fn add(tiles: &mut Vec<Tile>, mut t: Tile) {
    fitted(&mut t);
    let most = tiles.iter().map(|o| o.y + o.h).max().unwrap_or(0);
    let free = |x: u32, y: u32| { let n = Tile { x, y, ..t.clone() }; tiles.iter().all(|o| !meet(o, &n)) };
    let at = (0..=most).flat_map(|y| (0..=COLUMNS - t.w).map(move |x| (x, y))).find(|(x, y)| free(*x, *y)).unwrap_or((0, most));
    (t.x, t.y) = at;
    tiles.push(t);
    arrange(tiles, None);
}

/// The dashboard without what was about records that are gone, for whoever copies a landscape: what they were about has other ids there.
pub fn remapped(d: &Dashboard, ids: &std::collections::HashMap<Id, Id>, new_id: &mut dyn FnMut() -> Id) -> Dashboard {
    let mut d = Dashboard { id: new_id(), ..d.clone() };
    for t in &mut d.tiles {
        t.id = new_id();
        if let AnySource::Known(Source::Own { domain, environment, .. }) = &mut t.source {
            [domain, environment].into_iter().flatten().for_each(|i| if let Some(n) = ids.get(i) { *i = n.clone() });
        }
    }
    d
}

/// The names of what its tiles are about, for a title that nobody wrote.
pub fn about(m: &Model, s: &Source) -> Option<String> {
    let Source::Own { measure, domain, environment, .. } = s else { return None };
    let d = domain.as_ref().filter(|_| measure.has_domain()).map(|d| m.name_of(Kind::Domain, d));
    d.or_else(|| environment.clone().or_else(|| main_environment(m)).filter(|_| measure.has_environment()).map(|e| m.name_of(Kind::Environment, &e)))
}

/// All that's to be noted each day, each once.
pub fn to_keep(all: &[Dashboard]) -> Vec<(String, Tile)> {
    let mut known = BTreeSet::new();
    all.iter().flat_map(|d| &d.tiles).filter_map(|t| Some((t.kept_as()?, t.clone()))).filter(|x| known.insert(x.0.clone())).collect()
}

/// How it's told to programs: what the tile shows, as values.
pub fn told(t: &Tile, s: &Said) -> Value {
    json!({
        "number": s.number, "word": s.word, "why": s.why, "unit": s.unit, "tone": tone(t, s), "of": s.of.map(|o| json!([o.0, o.1])), "past": s.past, "time": s.time, "all": s.all,
        "lines": s.lines.iter().map(|l| json!({ "text": l.text.plain(), "about": l.about.plain(), "object": l.object, "tone": l.tone })).collect::<Vec<_>>(),
    })
}
