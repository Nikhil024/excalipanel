//! What runs in Kubernetes, held against the model: reading what `kubectl` or a cluster says, what of that is known, and what's different.
//! `docs/architecture/what-runs.md` has the rules.
//!
//! Only names, images and counts are ever taken from what's read. Environment variables, annotations, labels and secrets are passed over while it's
//! being read, so none of them gets any further than here. What was found is beside the model, as releases are. What people said about it, which object
//! something is or why it's left out, is in the environment, so that it can be undone, proposed and merged like all else.

pub use super::webpage::is_odd;
use super::delivery::{Named, Release, ReleaseStatus, Whereabouts};
use super::{Command, Graph, Id, Kind, Model, Object, ObjectKind, Record, Status, instance_of, plain_name};
use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

/// How much is read at once of what `kubectl` wrote, and of manifests.
pub const MOST_BYTES: usize = 64 << 20;
pub const MOST_MANIFEST: usize = 4 << 20;
/// How many things are kept of one look, how many looks a file has, and how much is said about one thing.
pub const MOST_THINGS: usize = 5000;
pub const MOST_LOOKS: usize = 30;
pub const MOST_TIES: usize = 5000;
const MOST_IMAGES: usize = 20;
const MOST_LEADS: usize = 50;
/// What `kubectl` is asked for, and a cluster too.
pub const KINDS: [ThingKind; 6] = [ThingKind::Deployment, ThingKind::StatefulSet, ThingKind::DaemonSet, ThingKind::CronJob, ThingKind::Service, ThingKind::Ingress];

fn unset<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "RunningThingKind"))]
#[serde(rename_all = "kebab-case")]
pub enum ThingKind {
    Deployment,
    StatefulSet,
    DaemonSet,
    CronJob,
    Service,
    Ingress,
}

impl ThingKind {
    pub fn word(self) -> &'static str {
        match self {
            ThingKind::Deployment => "Deployment",
            ThingKind::StatefulSet => "StatefulSet",
            ThingKind::DaemonSet => "DaemonSet",
            ThingKind::CronJob => "CronJob",
            ThingKind::Service => "Service",
            ThingKind::Ingress => "Ingress",
        }
    }

    fn of(word: &str) -> Option<ThingKind> {
        KINDS.into_iter().find(|k| k.word() == word)
    }

    /// Whether containers come of it, and it isn't only a way to them.
    pub fn is_work(self) -> bool {
        !matches!(self, ThingKind::Service | ThingKind::Ingress)
    }

    /// Where a cluster has them, after its address.
    pub fn path(self, namespace: Option<&str>) -> String {
        let (group, plural) = match self {
            ThingKind::Deployment => ("/apis/apps/v1", "deployments"),
            ThingKind::StatefulSet => ("/apis/apps/v1", "statefulsets"),
            ThingKind::DaemonSet => ("/apis/apps/v1", "daemonsets"),
            ThingKind::CronJob => ("/apis/batch/v1", "cronjobs"),
            ThingKind::Service => ("/api/v1", "services"),
            ThingKind::Ingress => ("/apis/networking.k8s.io/v1", "ingresses"),
        };
        match namespace {
            Some(n) => format!("{group}/namespaces/{n}/{plural}"),
            None => format!("{group}/{plural}"),
        }
    }
}

/// Something that was found.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "RunningThing"))]
#[serde(rename_all = "camelCase")]
pub struct Thing {
    pub kind: ThingKind,
    #[serde(default, skip_serializing_if = "unset")]
    pub namespace: String,
    pub name: String,
    /// The images of its containers, in their order.
    #[serde(default, skip_serializing_if = "unset")]
    pub images: Vec<String>,
    /// How many there are to be.
    #[serde(default, skip_serializing_if = "unset")]
    pub wanted: Option<u32>,
    /// How many of them are ready. It isn't known from a manifest.
    #[serde(default, skip_serializing_if = "unset")]
    pub ready: Option<u32>,
    /// It's turned off for now.
    #[serde(default, skip_serializing_if = "unset")]
    pub off: bool,
    /// What a service or an ingress leads to, as `namespace/kind/name`.
    #[serde(default, skip_serializing_if = "unset")]
    pub leads: Vec<String>,
    /// The names under which an ingress can be reached, or the ports of a service.
    #[serde(default, skip_serializing_if = "unset")]
    pub at: Vec<String>,
    #[serde(flatten)]
    #[cfg_attr(feature = "schema", schemars(skip))]
    pub extra: Map<String, Value>,
}

impl Thing {
    /// What people's words about it are kept under.
    pub fn key(&self) -> String {
        format!("{}/{}/{}", if self.namespace.is_empty() { "default" } else { &self.namespace }, self.kind.word().to_lowercase(), self.name)
    }

    pub fn health(&self) -> Health {
        match (self.wanted, self.ready) {
            _ if self.off || self.wanted == Some(0) => Health::Off,
            (Some(w), Some(r)) if r >= w => Health::Fine,
            (Some(_), Some(0)) => Health::Down,
            (Some(_), Some(_)) => Health::Partly,
            _ => Health::Unknown,
        }
    }
}

/// How something is. What's worse comes later.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "RunningHealth"))]
#[serde(rename_all = "kebab-case")]
pub enum Health {
    /// It isn't said how many are ready.
    #[default]
    Unknown,
    /// There are to be none of it just now.
    Off,
    Fine,
    /// Some of those that there are to be aren't ready.
    Partly,
    /// None is.
    Down,
}

/// Where it's known from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "ClusterSeenBy"))]
#[serde(rename_all = "kebab-case")]
pub enum SeenBy {
    /// What `kubectl` wrote into a file.
    #[default]
    File,
    /// Files that say what there's to be, and not what there is.
    Manifests,
    Kubectl,
    /// A server asked the cluster.
    Server,
    /// The cluster told of itself, or another program did.
    Told,
}

/// What was found at one look at one place.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "ClusterLook"))]
#[serde(rename_all = "camelCase")]
pub struct Look {
    pub id: Id,
    pub environment: Id,
    /// What the cluster is called. A later look at the same one in the same environment takes the place of this.
    pub cluster: String,
    #[serde(default)]
    pub by: SeenBy,
    /// In milliseconds since 1970.
    pub time: i64,
    pub things: Vec<Thing>,
    /// Whether there was more than is kept.
    #[serde(default, skip_serializing_if = "unset")]
    pub more: bool,
    #[serde(flatten)]
    #[cfg_attr(feature = "schema", schemars(skip))]
    pub extra: Map<String, Value>,
}

/// What somebody said about a thing: which object it is, or why it's left out. One of the two.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "RunningTie"))]
#[serde(rename_all = "camelCase")]
pub struct Tie {
    #[serde(default, skip_serializing_if = "unset")]
    pub of: Option<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub left: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

pub type Ties = BTreeMap<String, Tie>;

// -------------------------------------------------------------------------- reading

/// Something that's only taken if it's as expected. Else it's as if it weren't there.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Loose<T> {
    Is(T),
    Other(IgnoredAny),
}

impl<T> Default for Loose<T> {
    fn default() -> Self {
        Loose::Other(IgnoredAny)
    }
}

impl<T: Default> Loose<T> {
    fn take(self) -> T {
        match self {
            Loose::Is(t) => t,
            Loose::Other(_) => T::default(),
        }
    }
}

/// Only what's named here is read. There's no field for variables, annotations or data, on purpose.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Raw {
    kind: Loose<String>,
    items: Option<Vec<Raw>>,
    metadata: Loose<Meta>,
    spec: Loose<Spec>,
    status: Option<Loose<State>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Meta {
    name: String,
    namespace: String,
    /// Only to tell what a service leads to. They aren't kept.
    labels: Loose<BTreeMap<String, String>>,
    #[serde(rename = "continue")]
    more: Loose<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Spec {
    replicas: Loose<u32>,
    suspend: Loose<bool>,
    selector: Loose<BTreeMap<String, String>>,
    template: Loose<Template>,
    job_template: Loose<Box<Job>>,
    containers: Loose<Vec<Container>>,
    ports: Loose<Vec<Port>>,
    rules: Loose<Vec<Gate>>,
    default_backend: Loose<Backend>,
    external_name: Loose<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Job {
    spec: Loose<JobSpec>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct JobSpec {
    template: Loose<Template>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Template {
    metadata: Loose<Meta>,
    spec: Loose<Pod>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Pod {
    containers: Loose<Vec<Container>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Container {
    image: Loose<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Port {
    port: Loose<u32>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Gate {
    host: Loose<String>,
    http: Loose<Ways>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Ways {
    paths: Loose<Vec<Way>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Way {
    backend: Loose<Backend>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Backend {
    service: Loose<Meta>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct State {
    ready_replicas: Loose<u32>,
    desired_number_scheduled: Loose<u32>,
    number_ready: Loose<u32>,
}

/// What came of reading.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    pub things: Vec<Thing>,
    /// How many others there were, which aren't of use here.
    pub others: usize,
    /// Whether there was more than is kept.
    pub more: bool,
    /// Whether it says how things are, and not only how they're to be.
    pub is_live: bool,
}

/// What belongs to the cluster itself, and is only looked at if somebody names it.
pub fn is_own(namespace: &str) -> bool {
    namespace.starts_with("kube-")
}

fn clean(s: &str, most: usize) -> String {
    s.chars().filter(|c| !is_odd(*c)).take(most).collect::<String>().trim().to_string()
}

/// Puts together what several texts say: answers of a cluster, or files.
#[derive(Default)]
pub struct Reader {
    /// Only these namespaces. All but those of the cluster itself if it's empty.
    pub namespaces: Vec<String>,
    things: BTreeMap<String, Thing>,
    /// The labels of what runs, and what services ask for. They're only needed until it's known what leads where.
    labels: HashMap<String, BTreeMap<String, String>>,
    asks: HashMap<String, BTreeMap<String, String>>,
    others: usize,
    more: bool,
    live: bool,
}

impl Reader {
    pub fn new(namespaces: &[String]) -> Reader {
        Reader { namespaces: namespaces.iter().map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).collect(), ..Default::default() }
    }

    fn is_wanted(&self, namespace: &str) -> bool {
        if self.namespaces.is_empty() { !is_own(namespace) } else { self.namespaces.iter().any(|n| n == namespace) }
    }

    /// Takes in JSON, as `kubectl get -o json` and a cluster write it. Several one after the other are fine. Gives where the cluster has more, if it says so.
    pub fn json(&mut self, text: &str) -> Result<Option<String>, String> {
        if text.len() > MOST_BYTES {
            return Err(format!("It's larger than {} MB. Ask for fewer namespaces.", MOST_BYTES >> 20));
        }
        let mut next = None;
        let mut any = false;
        for r in serde_json::Deserializer::from_str(text.trim_start_matches('\u{feff}')).into_iter::<Raw>() {
            let r = r.map_err(|e| format!("It isn't JSON as kubectl writes it with -o json: {e}"))?;
            any = true;
            next = self.take(r, None, 0).or(next);
        }
        if any { Ok(next) } else { Err("There's nothing in it.".into()) }
    }

    /// Takes in manifests, as they're given to `kubectl apply`, or JSON. Several with `---` between them can be both.
    pub fn text(&mut self, text: &str) -> Result<(), String> {
        let text = text.trim_start_matches('\u{feff}');
        if text.len() > MOST_BYTES {
            return Err(format!("It's larger than {} MB. Ask for fewer namespaces.", MOST_BYTES >> 20));
        }
        if text.trim_start().starts_with('{') && !text.contains("\n---") {
            return self.json(text).map(|_| ());
        }
        let mut manifests = 0;
        let mut part = String::new();
        let mut first = 1;
        let mut read = |part: &str, first: usize| -> Result<(), String> {
            if part.lines().all(|l| l.trim().is_empty() || l.trim_start().starts_with('#')) {
                return Ok(());
            }
            if part.trim_start_matches('\u{feff}').trim_start().starts_with('{') {
                let was = self.things.len() + self.others;
                match self.json(part) {
                    Ok(_) => return Ok(()),
                    // short YAML can begin with the same sign
                    Err(e) if part.len() > MOST_MANIFEST || was != self.things.len() + self.others => return Err(e),
                    Err(_) => {}
                }
            }
            manifests += part.len();
            if manifests > MOST_MANIFEST {
                return Err(format!("It's larger than {} MB.", MOST_MANIFEST >> 20));
            }
            let n = super::contracts::node::read(part).map_err(|t| format!("It can't be read{}: {}", t.line.map(|l| format!(" at line {}", first + l.saturating_sub(1))).unwrap_or_default(), t.why))?;
            if let Ok(r) = serde_json::from_value::<Raw>(as_json(&n)) {
                self.take(r, None, 0);
            }
            Ok(())
        };
        for (i, l) in text.lines().enumerate() {
            if l == "---" || l.starts_with("--- ") || l == "..." {
                read(&part, first)?;
                part.clear();
                first = i + 2;
            } else {
                part.push_str(l);
                part.push('\n');
            }
        }
        read(&part, first)
    }

    fn take(&mut self, r: Raw, of: Option<&str>, deep: usize) -> Option<String> {
        let kind = r.kind.take();
        let meta = r.metadata.take();
        if let Some(items) = r.items {
            // a cluster doesn't say of each what it is, only of all of them
            let inner = kind.strip_suffix("List").filter(|k| !k.is_empty()).map(String::from);
            if deep < 3 {
                items.into_iter().for_each(|i| drop(self.take(i, inner.as_deref(), deep + 1)));
            }
            return Some(meta.more.take()).filter(|m| !m.is_empty());
        }
        let Some(kind) = ThingKind::of(if kind.is_empty() { of.unwrap_or_default() } else { &kind }) else {
            self.others += 1;
            return None;
        };
        let (name, namespace) = (clean(&meta.name, 253), clean(&meta.namespace, 63));
        let namespace = if namespace.is_empty() { "default".to_string() } else { namespace };
        // such names aren't possible, and would be another one's key
        if name.is_empty() || name.contains('/') || namespace.contains('/') || !self.is_wanted(&namespace) {
            self.others += 1;
            return None;
        }
        let spec = r.spec.take();
        let state = r.status.map(Loose::take);
        let mut t = Thing { kind, namespace, name, images: vec![], wanted: None, ready: None, off: false, leads: vec![], at: vec![], extra: Map::new() };
        let key = t.key();
        if self.things.len() >= MOST_THINGS && !self.things.contains_key(&key) {
            self.more = true;
            return None;
        }
        let replicas = if let Loose::Is(n) = spec.replicas { n } else { 1 };
        let template = if kind == ThingKind::CronJob { spec.job_template.take().spec.take().template.take() } else { spec.template.take() };
        match kind {
            ThingKind::Deployment | ThingKind::StatefulSet => {
                t.wanted = Some(replicas);
                // what isn't ready isn't said at all
                t.ready = state.as_ref().map(|_| 0);
                if let Some(Loose::Is(n)) = state.map(|s| s.ready_replicas) {
                    t.ready = Some(n);
                }
            }
            ThingKind::DaemonSet => {
                if let Some(s) = state {
                    (t.wanted, t.ready) = (Some(s.desired_number_scheduled.take()), Some(s.number_ready.take()));
                }
            }
            ThingKind::CronJob => t.off = spec.suspend.take(),
            ThingKind::Service => {
                t.at = spec.ports.take().into_iter().take(MOST_IMAGES).filter_map(|p| if let Loose::Is(n) = p.port { Some(n.to_string()) } else { None }).collect();
                let other = clean(&spec.external_name.take(), 253);
                if !other.is_empty() {
                    t.at = vec![other];
                }
                self.asks.insert(key.clone(), spec.selector.take());
            }
            ThingKind::Ingress => {
                let mut to = BTreeSet::new();
                let mut lead = |b: Backend| {
                    let s = clean(&b.service.take().name, 253);
                    if !s.is_empty() && !s.contains('/') && to.len() < MOST_LEADS {
                        to.insert(format!("{}/service/{s}", t.namespace));
                    }
                };
                lead(spec.default_backend.take());
                let mut hosts = BTreeSet::new();
                for g in spec.rules.take().into_iter().take(1000) {
                    let h = clean(&g.host.take(), 253);
                    if !h.is_empty() && hosts.len() < MOST_IMAGES {
                        hosts.insert(h);
                    }
                    g.http.take().paths.take().into_iter().take(1000).for_each(|w| lead(w.backend.take()));
                }
                (t.leads, t.at) = (to.into_iter().collect(), hosts.into_iter().collect());
            }
        }
        if kind.is_work() {
            self.live |= t.ready.is_some();
            t.images = template.spec.take().containers.take().into_iter().take(MOST_IMAGES).map(|c| clean(&c.image.take(), 300)).filter(|i| !i.is_empty()).collect();
            self.labels.insert(key.clone(), template.metadata.take().labels.take());
        }
        self.things.insert(key, t);
        None
    }

    /// All of it, with what leads where.
    pub fn done(mut self) -> Found {
        // by one of their labels, so that not each is held against each
        let mut by: HashMap<(&str, &str, &str), Vec<&String>> = HashMap::new();
        for (key, l) in &self.labels {
            let Some(t) = self.things.get(key) else { continue };
            l.iter().for_each(|(k, v)| by.entry((&t.namespace, k, v)).or_default().push(key));
        }
        let mut leads: HashMap<String, Vec<String>> = HashMap::new();
        for (key, asks) in self.asks.iter().filter(|a| !a.1.is_empty()) {
            let Some(t) = self.things.get(key) else { continue };
            let none = vec![];
            let all = asks.iter().map(|(k, v)| by.get(&(t.namespace.as_str(), k.as_str(), v.as_str())).unwrap_or(&none)).min_by_key(|l| l.len()).unwrap_or(&none);
            let fits = |k: &String| asks.iter().all(|(a, v)| self.labels[k].get(a) == Some(v));
            let mut to: Vec<String> = all.iter().filter(|k| fits(k)).take(MOST_LEADS).map(|k| k.to_string()).collect();
            to.sort();
            leads.insert(key.clone(), to);
        }
        for (k, l) in leads {
            if let Some(t) = self.things.get_mut(&k) {
                t.leads = l;
            }
        }
        Found { others: self.others, more: self.more, is_live: self.live, things: self.things.into_values().collect() }
    }
}

fn as_json(n: &super::contracts::node::Node) -> Value {
    use super::contracts::node::Node;
    match n {
        Node::Nothing => Value::Null,
        Node::Flag(b) => json!(b),
        Node::Number(s) => s.parse::<u64>().map(|n| json!(n)).unwrap_or_else(|_| json!(s)),
        Node::Text(s) => json!(s),
        Node::List(l) => Value::Array(l.iter().map(as_json).collect()),
        Node::Map(_) => Value::Object(n.map().map(|(k, v)| (k.to_string(), as_json(v))).collect()),
    }
}

/// Reads one text: what `kubectl` wrote, or manifests.
pub fn read(text: &str, namespaces: &[String]) -> Result<Found, String> {
    let mut r = Reader::new(namespaces);
    r.text(text)?;
    Ok(r.done())
}

/// What's wrong with a look that somebody else made, in one sentence. What's fine is tidied up, so that nothing else is in it.
pub fn tidied(mut l: Look, now: i64) -> Result<Look, String> {
    l.cluster = clean(&l.cluster, 100);
    if l.cluster.is_empty() {
        return Err("Say what the cluster is called.".into());
    }
    if l.things.len() > MOST_THINGS {
        return Err(format!("There can be {MOST_THINGS} things in one look at most."));
    }
    if !(946_684_800_000..=now.saturating_add(60 * 60 * 1000)).contains(&l.time) {
        return Err("The time of the look can't be right.".into());
    }
    l.extra.clear();
    let mut all = BTreeMap::new();
    for t in l.things {
        let (name, namespace) = (clean(&t.name, 253), clean(&t.namespace, 63));
        if name.is_empty() || name.contains('/') || namespace.contains('/') {
            return Err("Each thing needs a name, without a slash in it.".into());
        }
        let texts = |l: Vec<String>, n: usize, most: usize| -> Vec<String> { l.iter().take(n).map(|s| clean(s, most)).filter(|s| !s.is_empty()).collect() };
        let t = Thing { name, namespace, images: texts(t.images, MOST_IMAGES, 300), leads: texts(t.leads, MOST_LEADS, 400), at: texts(t.at, MOST_IMAGES, 253), extra: Map::new(), ..t };
        all.insert(t.key(), t);
    }
    l.things = all.into_values().collect();
    Ok(l)
}

/// The version that an image says it has: what's behind its colon. Nothing for `latest`, and for one that's only known by its print.
pub fn version_of(image: &str) -> Option<&str> {
    let name = image.split('@').next().unwrap_or_default();
    let last = name.rsplit('/').next().unwrap_or_default();
    last.split_once(':').map(|x| x.1).filter(|v| !v.is_empty() && *v != "latest")
}

fn same_version(a: &str, b: &str) -> bool {
    let plain = |s: &str| { let s = s.trim(); s.strip_prefix(['v', 'V']).filter(|r| r.starts_with(|c: char| c.is_ascii_digit())).unwrap_or(s).to_string() };
    plain(a) == plain(b)
}

// ------------------------------------------------------------------- held against the model

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "RunningStanding"))]
#[serde(rename_all = "kebab-case")]
pub enum Standing {
    /// It's known, and something about it isn't as the model says.
    Different,
    /// It runs, and the model doesn't know of it.
    OnlyRuns,
    /// It's in the model, and nothing that runs is it.
    OnlyModel,
    Known,
    LeftOut,
}

impl Standing {
    pub const ALL: [Standing; 5] = [Standing::Different, Standing::OnlyRuns, Standing::OnlyModel, Standing::Known, Standing::LeftOut];
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "RunningDifference"))]
#[serde(rename_all = "kebab-case", tag = "what")]
pub enum Difference {
    /// The object has no instance in this environment.
    NoInstance,
    Count { model: u64, runs: u64 },
    Version { released: String, runs: String },
}

/// One line of the comparison: an object with all that's it, or one thing that's none.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub standing: Standing,
    /// Places in the list of things that it was asked for with.
    pub things: Vec<usize>,
    pub object: Option<Id>,
    /// Where it is in the environment: itself, or what it's in.
    pub instances: Vec<Id>,
    /// Whether somebody said what it is. Else it's by its name.
    pub said: bool,
    pub left: Option<String>,
    pub differences: Vec<Difference>,
    pub health: Health,
    /// How many are ready and how many there are to be, of all things that say so.
    pub ready: Option<(u64, u64)>,
    pub version: Option<String>,
}

/// What was found in an environment, held against it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Against {
    pub things: Vec<Thing>,
    pub rows: Vec<Row>,
    /// When it was looked at: the look that's longest ago, as the whole is only as new as that.
    pub time: Option<i64>,
    /// By the name of each cluster, with its time and where that's known from.
    pub looks: Vec<(String, i64, SeenBy)>,
    pub more: bool,
}

impl Against {
    pub fn count(&self, s: Standing) -> usize {
        self.rows.iter().filter(|r| r.standing == s).count()
    }

    /// How an instance is, with how many are ready of how many. Nothing if nothing that runs is it.
    pub fn of_instance(&self, id: &str) -> Option<(Health, Option<(u64, u64)>)> {
        let mut all = self.rows.iter().filter(|r| r.object.is_some() && !r.things.is_empty() && r.instances.iter().any(|i| i == id)).peekable();
        all.peek()?;
        Some(all.fold((Health::Unknown, None), |(h, n), r| (h.max(r.health), added(n, r.ready))))
    }
}

pub fn added(a: Option<(u64, u64)>, b: Option<(u64, u64)>) -> Option<(u64, u64)> {
    match (a, b) {
        (Some(a), Some(b)) => Some((a.0.saturating_add(b.0), a.1.saturating_add(b.1))),
        (a, b) => a.or(b),
    }
}

/// A name by its words alone, as names in a cluster have no other signs.
fn words(s: &str) -> String {
    plain_name(s).split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/// The objects by what a cluster could call them. Nothing for a name that several have.
struct Names<'a>(HashMap<String, Option<&'a str>>);

impl<'a> Names<'a> {
    fn of(m: &'a Model, here: &HashSet<&str>) -> Names<'a> {
        let mut own: Vec<(String, &'a str)> = vec![];
        for o in m.objects.values().filter(|o| o.kind.runs()) {
            own.push((words(&o.name), &o.id));
            own.extend(o.handles.iter().take(20).map(|h| (words(h), o.id.as_str())));
            if let Some(p) = o.parent.as_ref().and_then(|p| m.objects.get(p)).filter(|p| p.kind.runs()) {
                own.push((format!("{} {}", words(&p.name), words(&o.name)), &o.id));
            }
        }
        own.sort();
        own.dedup();
        let mut out: HashMap<String, Option<&'a str>> = HashMap::new();
        for (n, id) in own.into_iter().filter(|x| !x.0.is_empty()) {
            out.entry(n).and_modify(|x| {
                // what's in this environment is rather meant than what isn't
                *x = match *x {
                    Some(was) if here.contains(was) && !here.contains(id) => Some(was),
                    Some(was) if !here.contains(was) && here.contains(id) => Some(id),
                    _ => None,
                }
            }).or_insert(Some(id));
        }
        Names(out)
    }

    fn find(&self, t: &Thing) -> Option<&'a str> {
        let (name, namespace) = (words(&t.name), words(&t.namespace));
        let short = name.strip_prefix(&format!("{namespace} ")).map(String::from);
        let long = format!("{namespace} {name}");
        [Some(name), short, Some(long)].into_iter().flatten().find_map(|n| self.0.get(&n).copied().flatten())
    }
}

/// Holds all that was found in an environment against it. `releases` are those that the version is looked up in.
pub fn against(m: &Model, environment: &str, looks: &[Look], releases: &[Release]) -> Against {
    let mine: Vec<&Look> = looks.iter().filter(|l| l.environment == environment).collect();
    let mut out = Against {
        time: mine.iter().map(|l| l.time).min(),
        looks: mine.iter().map(|l| (l.cluster.clone(), l.time, l.by)).collect(),
        more: mine.iter().any(|l| l.more),
        things: mine.iter().flat_map(|l| l.things.iter().cloned()).collect(),
        rows: vec![],
    };
    out.looks.sort();
    let none = Ties::new();
    let ties = m.environments.get(environment).map_or(&none, |e| &e.ties);
    // what's here of each object
    let mut here: BTreeMap<&str, Vec<&Arc<Object>>> = BTreeMap::new();
    for i in m.objects.values().filter(|o| o.kind == ObjectKind::Instance && o.domain == environment && o.status != Status::Removed) {
        here.entry(&m.meant(i).id).or_default().push(i);
    }
    let names = Names::of(m, &here.keys().copied().collect());
    let can = |id: &str| m.objects.get(id).is_some_and(|o| o.kind.runs() || o.kind == ObjectKind::Infrastructure && o.domain == environment);
    // ways that lead to something that's here are told along with that
    let there: HashSet<String> = out.things.iter().map(Thing::key).collect();
    let mut known: BTreeMap<&str, (Vec<usize>, bool)> = BTreeMap::new();
    for (i, t) in out.things.iter().enumerate() {
        let key = t.key();
        let row = |standing, left: Option<String>| Row { standing, things: vec![i], object: None, instances: vec![], said: left.is_some(), left, differences: vec![], health: t.health(), ready: counted(t), version: version(&[t]) };
        match ties.get(&key) {
            Some(Tie { of: Some(o), .. }) if can(o) => {
                let x = known.entry(m.objects.get(o).map_or("", |o| &o.id)).or_default();
                x.0.push(i);
                x.1 = true;
                continue;
            }
            Some(Tie { left: Some(why), .. }) => {
                out.rows.push(row(Standing::LeftOut, Some(why.clone())));
                continue;
            }
            _ => {}
        }
        if !t.kind.is_work() {
            if !t.leads.iter().any(|l| there.contains(l)) {
                out.rows.push(row(Standing::OnlyRuns, None));
            }
            continue;
        }
        match names.find(t) {
            Some(o) => known.entry(o).or_default().0.push(i),
            None => out.rows.push(row(Standing::OnlyRuns, None)),
        }
    }
    let live = Whereabouts::of(releases);
    for (o, (things, said)) in &known {
        let things: Vec<usize> = things.clone();
        let all: Vec<&Thing> = things.iter().map(|i| &out.things[*i]).collect();
        let Some(object) = m.objects.get(*o) else { continue };
        let own = here.get(o).cloned().unwrap_or_default();
        // a system can be there as a whole
        let whole = || m.above(o).iter().find_map(|a| here.get(a.id.as_str()).cloned()).unwrap_or_default();
        let (instances, is_own) = if object.kind == ObjectKind::Infrastructure { (vec![object], true) } else if own.is_empty() { (whole(), false) } else { (own, true) };
        let mut differences = vec![];
        if instances.is_empty() {
            differences.push(Difference::NoInstance);
        }
        let (ready, health) = all.iter().fold((None, Health::Unknown), |(n, h), t| (added(n, counted(t)), h.max(t.health())));
        // only if somebody said how many there are
        let says = |i: &&Arc<Object>| i.count.is_some() || m.above(&i.id).iter().any(|n| n.kind == ObjectKind::Node && n.count.is_some());
        let runs: u64 = all.iter().filter(|t| matches!(t.kind, ThingKind::Deployment | ThingKind::StatefulSet | ThingKind::DaemonSet)).filter_map(|t| t.wanted).map(u64::from).sum();
        let model = instances.iter().fold(0u64, |n, i| n.saturating_add(m.total_count(&i.id)));
        let counts = all.iter().any(|t| t.wanted.is_some());
        if is_own && counts && instances.iter().any(says) && model != runs {
            differences.push(Difference::Count { model, runs });
        }
        let is = version(&all);
        let released = live.with_above(m, o, environment).live.map(|i| releases[i].version.trim().to_string());
        if let (Some(is), Some(r)) = (&is, released) {
            let fits = all.iter().flat_map(|t| &t.images).filter_map(|i| version_of(i)).any(|v| same_version(v, &r));
            if !fits {
                differences.push(Difference::Version { released: r, runs: is.clone() });
            }
        }
        let standing = if differences.is_empty() { Standing::Known } else { Standing::Different };
        let instances = instances.iter().map(|i| i.id.clone()).collect();
        out.rows.push(Row { standing, things, object: Some((*o).into()), instances, said: *said, left: None, differences, health, ready, version: is });
    }
    // what nobody runs oneself isn't missed, and nothing is before it was looked at
    if !mine.is_empty() {
        // with all that they're in, so that not each is held against each
        let within: HashSet<Id> = known.keys().flat_map(|k| m.above(k)).map(|o| o.id.clone()).chain(known.keys().map(|k| Id::from(*k))).collect();
        for (o, instances) in here {
            let Some(object) = m.objects.get(o).filter(|x| !x.external && x.status != Status::Future) else { continue };
            let runs = within.contains(o);
            // what's in a system that's told of as a whole goes with that
            if !runs && !known.contains_key(object.parent.as_deref().unwrap_or_default()) {
                out.rows.push(Row { standing: Standing::OnlyModel, things: vec![], object: Some(o.into()), instances: instances.iter().map(|i| i.id.clone()).collect(), said: false, left: None, differences: vec![], health: Health::Unknown, ready: None, version: None });
            }
        }
    }
    let name = |r: &Row| r.object.as_ref().map(|o| plain_name(&m.path_of(o))).unwrap_or_else(|| r.things.first().map(|i| out.things[*i].key()).unwrap_or_default());
    out.rows.sort_by_cached_key(|r| (r.standing, name(r), r.things.clone()));
    out
}

fn counted(t: &Thing) -> Option<(u64, u64)> {
    t.ready.zip(t.wanted).map(|(r, w)| (r.into(), w.into()))
}

/// The version of what runs first. Of several it's the one that all else goes by.
fn version(all: &[&Thing]) -> Option<String> {
    all.iter().filter(|t| t.kind.is_work()).flat_map(|t| t.images.first()).find_map(|i| version_of(i)).map(Into::into)
}

// ------------------------------------------------------------------------- what's done about it

/// Says something about a thing, or takes back what was said.
pub fn say(environment: &str, key: &str, t: Option<Tie>) -> Command {
    // what was said before goes, whatever it was
    let v = match t {
        Some(t) => json!({ "of": t.of, "left": t.left }),
        None => Value::Null,
    };
    let fields = json!({ "ties": { key: v } });
    Command::Patch { kind: Kind::Environment, id: environment.into(), fields: fields.as_object().cloned().unwrap_or_default() }
}

/// What one is taken over as.
#[derive(Clone, Debug, PartialEq)]
pub enum As {
    Object(Id),
    /// Something new of this name in a system.
    New { name: String, system: Id, store: bool },
}

/// Takes a thing over: it's told what it is, and there's an instance of that where it runs. Gives the commands and the object.
pub fn taken_over(m: &Model, environment: &str, t: &Thing, of: &As, node: Option<&str>, new_id: &mut dyn FnMut() -> Id) -> Option<(Vec<Command>, Id)> {
    let e = m.environments.get(environment)?;
    let mut out = vec![];
    let (object, name) = match of {
        As::Object(o) => (o.clone(), m.objects.get(o).filter(|o| o.kind.runs())?.name.clone()),
        As::New { name, system, store } => {
            let s = m.objects.get(system).filter(|o| o.kind == ObjectKind::System)?;
            let o = Object { id: new_id(), name: name.trim().into(), kind: if *store { ObjectKind::Store } else { ObjectKind::App }, parent: Some(s.id.clone()), domain: s.domain.clone(), ..Default::default() };
            let id = o.id.clone();
            let n = o.name.clone();
            out.push(Command::Put { record: Record::Object(Arc::new(o)) });
            (id, n)
        }
    };
    let there = m.objects.values().any(|o| o.kind == ObjectKind::Instance && o.domain == environment && o.of.as_ref() == Some(&object));
    if !there {
        let node = match node.and_then(|n| m.objects.get(n)).filter(|n| n.kind == ObjectKind::Node && n.domain == environment) {
            Some(n) => n.id.clone(),
            None => {
                let taken: BTreeSet<String> = m.objects.values().filter(|o| o.parent.as_deref() == Some(environment)).map(|o| plain_name(&o.name)).collect();
                let n = Object { id: new_id(), name: if taken.contains("kubernetes") { super::free_name("Kubernetes", |n| taken.contains(n)) } else { "Kubernetes".into() }, kind: ObjectKind::Node, parent: Some(e.id.clone()), domain: e.id.clone(), ..Default::default() };
                let id = n.id.clone();
                out.push(Command::Put { record: Record::Object(Arc::new(n)) });
                id
            }
        };
        let count = t.wanted.filter(|n| *n > 1);
        let i = match m.objects.get(&object).and_then(|_| instance_of(m, &object, &node, new_id())) {
            Some(i) => i,
            None => Object { id: new_id(), name, kind: ObjectKind::Instance, of: Some(object.clone()), parent: Some(node), domain: e.id.clone(), ..Default::default() },
        };
        out.push(Command::Put { record: Record::Object(Arc::new(Object { count, ..i })) });
    }
    out.push(say(environment, &t.key(), Some(Tie { of: Some(object.clone()), ..Default::default() })));
    Some((out, object))
}

/// The node that something is most likely on: where the most instances are of its kind that run in the same namespace, or else the most of all.
pub fn likely_node(m: &Model, a: &Against, t: &Thing, environment: &str) -> Option<Id> {
    let mut all: BTreeMap<&Id, (usize, usize, usize)> = m.objects.values().filter(|o| o.kind == ObjectKind::Node && o.domain == environment).map(|o| (&o.id, (0, 0, 0))).collect();
    for i in m.objects.values().filter(|o| o.kind == ObjectKind::Instance && o.domain == environment) {
        if let Some(x) = i.parent.as_ref().and_then(|p| all.get_mut(p)) {
            x.2 += 1;
        }
    }
    for r in a.rows.iter().filter(|r| r.things.iter().any(|i| a.things[*i].namespace == t.namespace)) {
        for p in r.instances.iter().filter_map(|i| m.objects.get(i)?.parent.as_ref()) {
            if let Some(x) = all.get_mut(p) {
                x.0 += usize::from(r.things.iter().any(|i| a.things[*i].kind == t.kind));
                x.1 += 1;
            }
        }
    }
    all.into_iter().max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(a.0))).map(|x| x.0.clone())
}

/// Has the instance say how many there are. Only if there's one of it, as nobody knows how several share them.
pub fn with_count(m: &Model, r: &Row) -> Option<Command> {
    let [i] = &r.instances[..] else { return None };
    let Some(Difference::Count { runs, .. }) = r.differences.iter().find(|d| matches!(d, Difference::Count { .. })) else { return None };
    // each of the nodes that it's on has as many
    let each = m.above(i).iter().fold(1u64, |n, o| n.saturating_mul(u64::from(o.count.unwrap_or(1))));
    let n = u32::try_from(runs.checked_div(each)?).ok().filter(|n| *n > 0 && u64::from(*n) * each == *runs)?;
    Some(Command::Patch { kind: Kind::Object, id: i.clone(), fields: json!({ "count": n }).as_object().cloned().unwrap_or_default() })
}

/// The looks without those of environments that are gone.
pub fn gone(m: &Model, looks: &[Look]) -> Vec<Id> {
    looks.iter().filter(|l| !m.environments.contains_key(&l.environment)).map(|l| l.id.clone()).collect()
}

/// A release that says the version that runs, for whoever wants to note it. It isn't known when it went live.
pub fn as_release(m: &Model, environment: &str, r: &Row, now: i64, id: Id) -> Option<Release> {
    use super::delivery::Named;
    let (o, e) = (m.objects.get(r.object.as_ref()?).filter(|o| o.kind.runs())?, m.environments.get(environment)?);
    Some(Release {
        id, version: r.version.clone()?, objects: vec![Named::of(o.id.clone(), o.name.clone())], environment: Named::of(e.id.clone(), e.name.clone()), status: ReleaseStatus::Live, time: now, created: now, updated: now, ..Default::default()
    })
}

/// What runs in an environment held against the model, for programs.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "RunsAgainstModel"))]
pub struct Told {
    pub environment: Named,
    /// When it was looked at: the look that's longest ago.
    pub time: Option<i64>,
    pub clusters: Vec<ToldCluster>,
    pub counts: BTreeMap<Standing, usize>,
    pub rows: Vec<ToldRow>,
    /// There was more than is kept.
    pub more: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "RunsAgainstCluster"))]
pub struct ToldCluster {
    pub name: String,
    pub time: i64,
    pub by: SeenBy,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema), schemars(rename = "RunsAgainstRow"))]
pub struct ToldRow {
    pub standing: Standing,
    /// Which object it is, with the names of what it's in.
    pub object: Option<Named>,
    /// Somebody said what it is. Otherwise it's known by its name.
    pub said: bool,
    /// Why it's left out.
    pub left: Option<String>,
    pub differences: Vec<Difference>,
    pub health: Health,
    pub ready: Option<u64>,
    pub wanted: Option<u64>,
    pub version: Option<String>,
    /// What runs, each as `namespace/kind/name`.
    pub things: Vec<String>,
}

pub fn told(m: &Model, environment: &str, a: &Against) -> Told {
    let rows = a.rows.iter().map(|r| ToldRow {
        standing: r.standing, object: r.object.as_ref().map(|o| Named::of(o.clone(), m.path_of(o))), said: r.said, left: r.left.clone(), differences: r.differences.clone(), health: r.health,
        ready: r.ready.map(|x| x.0), wanted: r.ready.map(|x| x.1), version: r.version.clone(), things: r.things.iter().map(|i| a.things[*i].key()).collect(),
    }).collect();
    Told {
        environment: Named::of(environment, m.name_of(Kind::Environment, environment)), time: a.time, clusters: a.looks.iter().map(|l| ToldCluster { name: l.0.clone(), time: l.1, by: l.2 }).collect(),
        counts: Standing::ALL.iter().map(|s| (*s, a.count(*s))).collect(), rows, more: a.more,
    }
}

/// What belongs to one environment of what's known, for whoever looks at a single diagram.
pub fn rings(m: &Model, _g: &Graph, a: &Against, environment: &str) -> HashMap<Id, (Health, Option<(u64, u64)>)> {
    let mut out: HashMap<Id, (Health, Option<(u64, u64)>)> = HashMap::new();
    for r in a.rows.iter().filter(|r| r.object.is_some() && !r.things.is_empty()) {
        for i in &r.instances {
            let x = out.entry(i.clone()).or_default();
            *x = (x.0.max(r.health), added(x.1, r.ready));
        }
    }
    // what's on a node makes up how that is
    let own = out.clone();
    for (i, v) in own {
        for n in m.above(&i).iter().filter(|n| n.kind == ObjectKind::Node && n.domain == environment) {
            let x = out.entry(n.id.clone()).or_default();
            *x = (x.0.max(v.0), added(x.1, v.1));
        }
    }
    out
}
