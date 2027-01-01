//! What a project holds. Records refer to each other by id only.
//!
//! Defaults are left out when writing. Fields this app doesn't know are kept in the `extra` maps.

use super::{Channel, Contract, Document};
use crate::geom::Pt;
use crate::model::{Element, Files};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Made by `crate::model::new_id`. Unique among all records of a model, and never used again for another.
pub type Id = String;

/// How deep the paths of a flow can be nested. JSON that's much deeper can't be read again.
pub const MAX_PATH_DEPTH: usize = 16;

fn unset<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

/// A project as it's in its file. It's never made from a plain drawing without being asked.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    /// Stays the same when it's saved elsewhere, and is new for a copy.
    pub id: Id,
    /// Goes up by one with every change of `model`.
    pub revision: u64,
    pub model: Model,
    /// The images of `model`, the versions and the drafts, by file id.
    #[serde(default, skip_serializing_if = "Files::is_empty", with = "images")]
    pub files: Files,
    #[serde(default, skip_serializing_if = "unset")]
    pub versions: Vec<Version>,
    #[serde(default, skip_serializing_if = "unset")]
    pub drafts: Vec<Draft>,
    /// Oldest first. Entries are only ever added.
    #[serde(default, skip_serializing_if = "unset")]
    pub journal: Vec<JournalEntry>,
    /// When versions are made by themselves, if they are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule: Option<super::Schedule>,
    /// What was brought where, in no order. A server keeps them beside its landscapes, so there it's always empty.
    #[serde(default, skip_serializing_if = "unset")]
    pub releases: Vec<super::delivery::Release>,
    /// What people and programs noted, in no order. A server keeps them beside its landscapes as well.
    #[serde(default, skip_serializing_if = "unset")]
    pub memories: Vec<super::memory::Memory>,
    /// What was found running the last time, one for each cluster in an environment. The same goes for these.
    #[serde(default, skip_serializing_if = "unset")]
    pub looks: Vec<super::runs::Look>,
    #[serde(default, skip_serializing_if = "unset")]
    pub dashboards: Vec<super::dashboards::Dashboard>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// The records of one kind by their ids. Copies share the whole of it until one of them changes, as the interface has a copy
/// for each frame and every transaction works on one. It's used like the map that's in it.
#[derive(Debug)]
pub struct Shared<T>(Arc<BTreeMap<Id, Arc<T>>>);

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Shared(self.0.clone())
    }
}

impl<T> Default for Shared<T> {
    fn default() -> Self {
        Shared(Arc::default())
    }
}

impl<T: PartialEq> PartialEq for Shared<T> {
    fn eq(&self, other: &Self) -> bool {
        // most records of two models are the very same, so they aren't looked into
        self.same(other) || self.len() == other.len() && self.iter().zip(other.iter()).all(|(a, b)| a.0 == b.0 && (Arc::ptr_eq(a.1, b.1) || a.1 == b.1))
    }
}

impl<T> std::ops::Deref for Shared<T> {
    type Target = BTreeMap<Id, Arc<T>>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> std::ops::DerefMut for Shared<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        Arc::make_mut(&mut self.0)
    }
}

impl<T> From<BTreeMap<Id, Arc<T>>> for Shared<T> {
    fn from(m: BTreeMap<Id, Arc<T>>) -> Self {
        Shared(Arc::new(m))
    }
}

impl<'a, T> IntoIterator for &'a Shared<T> {
    type Item = (&'a Id, &'a Arc<T>);
    type IntoIter = std::collections::btree_map::Iter<'a, Id, Arc<T>>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl<T> Shared<T> {
    /// Whether nothing in it can differ, without looking.
    pub fn same(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

fn no_records<T>(s: &Shared<T>) -> bool {
    s.is_empty()
}

/// Everything that a version or a draft has its own copy of. Copying it is cheap, as all that's in it is shared.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Model {
    #[serde(with = "arc")]
    pub landscape: Arc<Landscape>,
    #[serde(default, skip_serializing_if = "no_records", with = "shared")]
    pub domains: Shared<Domain>,
    #[serde(default, skip_serializing_if = "no_records", with = "shared")]
    pub objects: Shared<Object>,
    #[serde(default, skip_serializing_if = "no_records", with = "shared")]
    pub connections: Shared<Connection>,
    #[serde(default, skip_serializing_if = "no_records", with = "shared")]
    pub diagrams: Shared<Diagram>,
    #[serde(default, skip_serializing_if = "no_records", with = "shared")]
    pub diagram_groups: Shared<DiagramGroup>,
    #[serde(default, skip_serializing_if = "no_records", with = "shared")]
    pub flows: Shared<Flow>,
    #[serde(default, skip_serializing_if = "no_records", with = "shared")]
    pub tag_groups: Shared<TagGroup>,
    #[serde(default, skip_serializing_if = "no_records", with = "shared")]
    pub tags: Shared<Tag>,
    #[serde(default, skip_serializing_if = "no_records", with = "shared")]
    pub technologies: Shared<Technology>,
    #[serde(default, skip_serializing_if = "no_records", with = "shared")]
    pub teams: Shared<Team>,
    #[serde(default, skip_serializing_if = "no_records", with = "shared")]
    pub decisions: Shared<Decision>,
    /// Where things run, such as Live and Staging.
    #[serde(default, skip_serializing_if = "no_records", with = "shared")]
    pub environments: Shared<Environment>,
    /// Since schema 3, and so are the next two.
    #[serde(default, skip_serializing_if = "no_records", with = "shared")]
    pub contracts: Shared<Contract>,
    #[serde(default, skip_serializing_if = "no_records", with = "shared")]
    pub channels: Shared<Channel>,
    #[serde(default, skip_serializing_if = "no_records", with = "shared")]
    pub documents: Shared<Document>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Landscape {
    pub id: Id,
    pub name: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
    /// The domain that's shown first.
    #[serde(default, skip_serializing_if = "unset")]
    pub default_domain: Option<Id>,
    /// What the kinds of things are called everywhere.
    #[serde(default, skip_serializing_if = "unset")]
    pub words: Words,
    /// Limits for what's worth a look in it, and what became of that.
    #[serde(default, skip_serializing_if = "unset")]
    pub checks: super::findings::Checks,
    /// Its repositories, and how much of it was found in them.
    #[serde(default, skip_serializing_if = "unset")]
    pub code: super::code::CodeNotes,
    /// What somebody wants to be so, by their ids.
    #[serde(default, skip_serializing_if = "unset")]
    pub rules: BTreeMap<Id, super::rules::Rule>,
    #[serde(default, skip_serializing_if = "unset")]
    pub created: i64,
    #[serde(default, skip_serializing_if = "unset")]
    pub updated: i64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Whose words are used for the kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum Words {
    /// Actor, system, app, store.
    #[default]
    App,
    /// Those of the C4 model: person, software system, container.
    C4,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Domain {
    pub id: Id,
    pub name: String,
    /// The hidden object that all others of the domain are in.
    pub root: Id,
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
    /// What apps that look at code call it, to find it again whatever its name is. See `proposal::kept_name`.
    #[serde(default, skip_serializing_if = "unset")]
    pub handles: Vec<String>,
    #[serde(default, skip_serializing_if = "unset")]
    pub order: f64,
    #[serde(default, skip_serializing_if = "unset")]
    pub created: i64,
    #[serde(default, skip_serializing_if = "unset")]
    pub updated: i64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum ObjectKind {
    /// The hidden top of a domain. Never shown on a diagram.
    Root,
    Actor,
    #[default]
    System,
    App,
    Store,
    Component,
    /// A class, a function, a table and the like, in a component or right in an app or store.
    Code,
    Group,
    /// Where something runs, in an environment or in another node: a cloud, a cluster, a server.
    Node,
    /// What's needed to run things and is none of them: a load balancer, a firewall, DNS.
    Infrastructure,
    /// A system, app or store as it runs on a node.
    Instance,
}

/// What kind of an app, a store, a piece of code or a node something is. Each kind of object has some of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum Subtype {
    WebApp,
    MobileApp,
    DesktopApp,
    Service,
    Api,
    /// Of an app one that runs when it's called, and else one in the code.
    Function,
    Job,
    CommandLine,
    Database,
    Cache,
    Queue,
    Topic,
    FileStorage,
    Search,
    Class,
    Interface,
    Struct,
    Enum,
    Table,
    Type,
    Cloud,
    Region,
    Cluster,
    Server,
    ContainerRuntime,
    LoadBalancer,
    Firewall,
    Dns,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    #[default]
    Live,
    Future,
    Deprecated,
    /// Says that it no longer runs. The record is still there.
    Removed,
}

/// Something in the model. Where it's shown, and how large, is up to the diagrams.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Object {
    pub id: Id,
    pub name: String,
    pub kind: ObjectKind,
    /// What kind of an app, a store and so on it is, if somebody said so.
    #[serde(default, skip_serializing_if = "unset")]
    pub subtype: Option<Subtype>,
    /// What it's part of. Only a root has none. For what isn't on another node it's the environment.
    #[serde(default, skip_serializing_if = "unset")]
    pub parent: Option<Id>,
    /// The domain of its parent, kept here to have it at hand. For nodes and what's on them it's the environment.
    pub domain: Id,
    /// The system, app or store that this is an instance of. An instance has the name of that.
    #[serde(default, skip_serializing_if = "unset")]
    pub of: Option<Id>,
    /// How many of a node or an instance there are. One if it isn't said.
    #[serde(default, skip_serializing_if = "unset")]
    pub count: Option<u32>,
    #[serde(default, skip_serializing_if = "unset")]
    pub external: bool,
    #[serde(default, skip_serializing_if = "unset")]
    pub status: Status,
    /// The short text on the diagrams.
    #[serde(default, skip_serializing_if = "unset")]
    pub caption: String,
    /// Markdown.
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub links: Vec<Link>,
    /// Where it is in the code. Links to code say so as well.
    #[serde(default, skip_serializing_if = "unset")]
    pub places: Vec<super::code::Place>,
    #[serde(default, skip_serializing_if = "unset")]
    pub tags: Vec<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub technologies: Vec<Id>,
    /// The technology whose icon it has. The first one if there's none, or if it's not in `technologies`.
    #[serde(default, skip_serializing_if = "unset")]
    pub icon: Option<Id>,
    /// Who owns it. Says nothing about what's in it.
    #[serde(default, skip_serializing_if = "unset")]
    pub teams: Vec<Id>,
    /// Whether only its teams change it, on a server that knows who's in them. A file is whoever's who has it.
    #[serde(default, skip_serializing_if = "unset")]
    pub locked: bool,
    /// The groups it belongs to, which has nothing to do with `parent`.
    #[serde(default, skip_serializing_if = "unset")]
    pub groups: Vec<Id>,
    /// The group that a group is in.
    #[serde(default, skip_serializing_if = "unset")]
    pub group_parent: Option<Id>,
    /// What it's called where it was imported from.
    #[serde(default, skip_serializing_if = "unset")]
    pub external_id: Option<String>,
    /// What apps that look at code call it, to find it again whatever its name is. See `proposal::kept_name`.
    #[serde(default, skip_serializing_if = "unset")]
    pub handles: Vec<String>,
    /// What other programs noted about it, under names of their own.
    #[serde(default, skip_serializing_if = "unset")]
    pub labels: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "unset")]
    pub created: i64,
    #[serde(default, skip_serializing_if = "unset")]
    pub updated: i64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Link {
    pub id: Id,
    #[serde(default, skip_serializing_if = "unset")]
    pub name: String,
    /// An address or a local path.
    pub url: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Which ends of a connection have an arrowhead.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum Direction {
    #[default]
    Outgoing,
    None,
    Both,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Connection {
    pub id: Id,
    /// What's written on it. Can be empty.
    #[serde(default, skip_serializing_if = "unset")]
    pub name: String,
    pub from: Id,
    pub to: Id,
    /// What it goes through, such as a queue.
    #[serde(default, skip_serializing_if = "unset")]
    pub via: Option<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub direction: Direction,
    /// What kind of a connection it is, if somebody said so.
    #[serde(default, skip_serializing_if = "unset")]
    pub relation: Option<super::Relation>,
    #[serde(default, skip_serializing_if = "unset")]
    pub status: Status,
    /// Markdown.
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub links: Vec<Link>,
    #[serde(default, skip_serializing_if = "unset")]
    pub tags: Vec<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub technologies: Vec<Id>,
    /// What it's called where it was imported from.
    #[serde(default, skip_serializing_if = "unset")]
    pub external_id: Option<String>,
    /// What apps that look at code call it, to find it again whatever its name is. See `proposal::kept_name`.
    #[serde(default, skip_serializing_if = "unset")]
    pub handles: Vec<String>,
    /// What other programs noted about it, under names of their own.
    #[serde(default, skip_serializing_if = "unset")]
    pub labels: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "unset")]
    pub created: i64,
    #[serde(default, skip_serializing_if = "unset")]
    pub updated: i64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum Level {
    /// The actors and systems of all domains.
    Landscape,
    /// The actors and systems of a domain.
    #[default]
    Context,
    /// The apps and stores of a system.
    App,
    /// The components of an app or a store.
    Component,
    /// The code of a component, or of an app or a store without any.
    Code,
    /// What of a system or a domain runs where, in one environment.
    Deployment,
}

/// A view of a part of the model. Nothing gets on it by itself.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Diagram {
    pub id: Id,
    pub name: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
    pub level: Level,
    /// The object it looks into: a root, a system, an app or store, or a component. For the whole landscape it's the id of that.
    pub scope: Id,
    /// For a deployment diagram, the environment that it shows.
    #[serde(default, skip_serializing_if = "unset")]
    pub environment: Option<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub group: Option<Id>,
    /// The first diagram of a scope is where going into it leads.
    #[serde(default, skip_serializing_if = "unset")]
    pub order: f64,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty", with = "by_id")]
    #[cfg_attr(feature = "schema", schemars(with = "BTreeMap<Id, Placement>"))]
    pub placements: BTreeMap<Id, Placement>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty", with = "by_id")]
    #[cfg_attr(feature = "schema", schemars(with = "BTreeMap<Id, EdgeView>"))]
    pub edges: BTreeMap<Id, EdgeView>,
    /// What's drawn by hand over the objects.
    #[serde(default, skip_serializing_if = "unset", with = "elements")]
    #[cfg_attr(feature = "schema", schemars(with = "Vec<Map<String, Value>>"))]
    pub drawing: Vec<Element>,
    /// What's drawn by hand behind the objects.
    #[serde(default, skip_serializing_if = "unset", with = "elements")]
    #[cfg_attr(feature = "schema", schemars(with = "Vec<Map<String, Value>>"))]
    pub under: Vec<Element>,
    #[serde(default, skip_serializing_if = "unset")]
    pub background: Option<String>,
    /// Where the key is, if it's on the diagram. What it says is made from what's shown.
    #[serde(default, skip_serializing_if = "unset")]
    pub key: Option<KeyPlace>,
    /// What was in view the last time.
    #[serde(default, skip_serializing_if = "unset")]
    pub camera: Option<Camera>,
    /// For objects that don't lead to the first diagram inside them, the one they do lead to.
    #[serde(default, skip_serializing_if = "unset")]
    pub landings: BTreeMap<Id, Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub created: i64,
    #[serde(default, skip_serializing_if = "unset")]
    pub updated: i64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Where the key of a diagram is, by its top left corner.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct KeyPlace {
    pub x: f64,
    pub y: f64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// An object on a diagram. Its name and the like are only in the object.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Placement {
    pub id: Id,
    pub object: Id,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    /// Higher ones are in front. Equal ones go by id.
    #[serde(default, skip_serializing_if = "unset")]
    pub z: f64,
    #[serde(default, skip_serializing_if = "unset")]
    pub style: Option<Style>,
    /// Set once the object was opened on the diagram, to show what's in it.
    #[serde(default, skip_serializing_if = "unset")]
    pub inside: Option<Inside>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// An object that's a frame around what's in it, or was one.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Inside {
    /// Whether it's a frame now.
    #[serde(default, skip_serializing_if = "unset")]
    pub open: bool,
    /// The size it has when it isn't one.
    pub width: f64,
    pub height: f64,
    /// While it's closed, what was in it, to have it in the same places again. Nothing goes by these before that.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty", with = "by_id")]
    #[cfg_attr(feature = "schema", schemars(with = "BTreeMap<Id, Placement>"))]
    pub placements: BTreeMap<Id, Placement>,
    /// The same for connections with an end in there.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty", with = "by_id")]
    #[cfg_attr(feature = "schema", schemars(with = "BTreeMap<Id, EdgeView>"))]
    pub edges: BTreeMap<Id, EdgeView>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// What looks different on one diagram. The values are those of an element.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Style {
    #[serde(default, skip_serializing_if = "unset")]
    pub stroke: Option<String>,
    #[serde(default, skip_serializing_if = "unset")]
    pub background: Option<String>,
    #[serde(default, skip_serializing_if = "unset")]
    pub fill_style: Option<String>,
    #[serde(default, skip_serializing_if = "unset")]
    pub stroke_width: Option<f64>,
    #[serde(default, skip_serializing_if = "unset")]
    pub stroke_style: Option<String>,
    #[serde(default, skip_serializing_if = "unset")]
    pub roughness: Option<f64>,
    #[serde(default, skip_serializing_if = "unset")]
    pub opacity: Option<f64>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum Route {
    #[default]
    Curved,
    Straight,
    Orthogonal,
}

/// A connection on a diagram. Its name and direction are only in the connection.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct EdgeView {
    pub id: Id,
    pub connection: Id,
    /// The placement that shows where the connection comes from.
    pub from: Id,
    /// The placement that shows where it goes to.
    pub to: Id,
    /// Where `points` start from, as in an arrow.
    #[serde(default, skip_serializing_if = "unset")]
    pub x: f64,
    #[serde(default, skip_serializing_if = "unset")]
    pub y: f64,
    /// The whole line, with its ends. Without any it's worked out.
    #[serde(default, skip_serializing_if = "unset")]
    pub points: Vec<Pt>,
    /// Where it aims in the first object, as a fraction of its size.
    #[serde(default, skip_serializing_if = "unset")]
    pub start: Option<Pt>,
    #[serde(default, skip_serializing_if = "unset")]
    pub end: Option<Pt>,
    #[serde(default, skip_serializing_if = "unset")]
    pub route: Route,
    /// Where the label is along the line, from 0 to 1.
    #[serde(default = "half", skip_serializing_if = "is_half")]
    pub label_at: f64,
    /// Whether the connection is between things inside these objects.
    #[serde(default, skip_serializing_if = "unset")]
    pub lower: bool,
    #[serde(default, skip_serializing_if = "unset")]
    pub style: Option<Style>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

fn half() -> f64 {
    0.5
}

fn is_half(v: &f64) -> bool {
    *v == 0.5
}

impl Default for EdgeView {
    fn default() -> Self {
        EdgeView {
            id: Id::new(),
            connection: Id::new(),
            from: Id::new(),
            to: Id::new(),
            x: 0.0,
            y: 0.0,
            points: vec![],
            start: None,
            end: None,
            route: Route::Curved,
            label_at: 0.5,
            lower: false,
            style: None,
            extra: Map::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Camera {
    /// The scene point at the top left.
    pub scroll: Pt,
    pub zoom: f64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Holds diagrams of the same scope together in lists.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct DiagramGroup {
    pub id: Id,
    pub name: String,
    pub scope: Id,
    #[serde(default, skip_serializing_if = "unset")]
    pub order: f64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A story told on a diagram, step by step.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Flow {
    pub id: Id,
    pub name: String,
    pub diagram: Id,
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub order: f64,
    #[serde(default, skip_serializing_if = "unset")]
    pub steps: Vec<Step>,
    #[serde(default, skip_serializing_if = "unset")]
    pub created: i64,
    #[serde(default, skip_serializing_if = "unset")]
    pub updated: i64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(from = "RawStep")]
pub struct Step {
    pub id: Id,
    #[serde(skip_serializing_if = "unset")]
    pub title: String,
    /// Markdown.
    #[serde(skip_serializing_if = "unset")]
    pub detail: String,
    #[serde(flatten)]
    pub kind: StepKind,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A step that has nothing chosen yet has `None` for it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum StepKind {
    Introduction,
    Information,
    Conclusion,
    /// Something happens inside an object.
    Process {
        #[serde(default, skip_serializing_if = "unset")]
        object: Option<Id>,
    },
    /// Something goes along a connection. `from` and `to` are the objects as the step tells it.
    Message {
        #[serde(default, skip_serializing_if = "unset")]
        connection: Option<Id>,
        #[serde(default, skip_serializing_if = "unset")]
        from: Option<Id>,
        #[serde(default, skip_serializing_if = "unset")]
        to: Option<Id>,
        /// Whether it's an answer, which goes against the connection's own direction.
        #[serde(default, skip_serializing_if = "unset")]
        response: bool,
    },
    /// One of the paths is taken.
    Alternate {
        #[serde(default, skip_serializing_if = "unset")]
        paths: Vec<Path>,
    },
    /// All of the paths are taken at once.
    Parallel {
        #[serde(default, skip_serializing_if = "unset")]
        paths: Vec<Path>,
    },
    /// Another flow is told here.
    Subflow {
        #[serde(default, skip_serializing_if = "unset")]
        flow: Option<Id>,
    },
}

impl StepKind {
    /// The names of its own fields.
    fn fields(&self) -> &'static [&'static str] {
        match self {
            StepKind::Introduction | StepKind::Information | StepKind::Conclusion => &[],
            StepKind::Process { .. } => &["object"],
            StepKind::Message { .. } => &["connection", "from", "to", "response"],
            StepKind::Alternate { .. } | StepKind::Parallel { .. } => &["paths"],
            StepKind::Subflow { .. } => &["flow"],
        }
    }
}

#[derive(Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct RawStep {
    id: Id,
    #[serde(default)]
    title: String,
    #[serde(default)]
    detail: String,
    #[serde(flatten)]
    kind: StepKind,
    #[serde(flatten)]
    extra: Map<String, Value>,
}

impl From<RawStep> for Step {
    fn from(r: RawStep) -> Self {
        let RawStep { id, title, detail, kind, mut extra } = r;
        // serde leaves what the kind has read in here too
        extra.remove("kind");
        for f in kind.fields() {
            extra.remove(*f);
        }
        Step { id, title, detail, kind, extra }
    }
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Path {
    pub id: Id,
    #[serde(default, skip_serializing_if = "unset")]
    pub name: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub steps: Vec<Step>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct TagGroup {
    pub id: Id,
    pub name: String,
    /// The name of one of the app's icons.
    #[serde(default, skip_serializing_if = "unset")]
    pub icon: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub order: f64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Tag {
    pub id: Id,
    pub name: String,
    pub group: Id,
    /// A color as in an element.
    #[serde(default, skip_serializing_if = "unset")]
    pub color: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub order: f64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Technology {
    pub id: Id,
    pub name: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub url: String,
    /// Where its documentation is.
    #[serde(default, skip_serializing_if = "unset")]
    pub docs: String,
    /// Where it says what's new in it.
    #[serde(default, skip_serializing_if = "unset")]
    pub news: String,
    /// A file id if it's custom, and else the name of an icon that comes with the app.
    #[serde(default, skip_serializing_if = "unset")]
    pub icon: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub custom: bool,
    /// What it's for, if that isn't what the catalog says. See `radar::area_of`.
    #[serde(default, skip_serializing_if = "unset")]
    pub area: Option<super::radar::Area>,
    /// What was decided about it.
    #[serde(default, skip_serializing_if = "unset")]
    pub verdict: Option<super::radar::Verdict>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Who owns something. Gives no access to anything.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Team {
    pub id: Id,
    pub name: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub color: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A place where things run, such as Live or Staging. Nodes are in it, and it's what `parent` and `domain` of them name.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Environment {
    pub id: Id,
    pub name: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
    /// A color as in an element.
    #[serde(default, skip_serializing_if = "unset")]
    pub color: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub order: f64,
    /// What people said about what runs there, by `namespace/kind/name`.
    #[serde(default, skip_serializing_if = "unset")]
    pub ties: super::runs::Ties,
    #[serde(default, skip_serializing_if = "unset")]
    pub created: i64,
    #[serde(default, skip_serializing_if = "unset")]
    pub updated: i64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum DecisionStatus {
    #[default]
    Draft,
    Accepted,
    Rejected,
    /// A later decision took its place.
    Superseded,
    Deprecated,
}

/// Who gave a decision a status, and when.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Transition {
    pub status: DecisionStatus,
    #[serde(default, skip_serializing_if = "unset")]
    pub author: String,
    pub time: i64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Decision {
    pub id: Id,
    /// What people call it by, counted from 1.
    pub number: u32,
    pub title: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub status: DecisionStatus,
    #[serde(default, skip_serializing_if = "unset")]
    pub summary: String,
    /// Markdown, and so are the next two.
    #[serde(default, skip_serializing_if = "unset")]
    pub context: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub decision: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub notes: String,
    /// The day it was made, as in 2026-12-29.
    #[serde(default, skip_serializing_if = "unset")]
    pub date: Option<String>,
    #[serde(default, skip_serializing_if = "unset")]
    pub author: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub links: Vec<Link>,
    #[serde(default, skip_serializing_if = "unset")]
    pub objects: Vec<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub diagrams: Vec<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub drafts: Vec<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub decisions: Vec<Id>,
    /// Every status it had, the first one first.
    #[serde(default, skip_serializing_if = "unset")]
    pub transitions: Vec<Transition>,
    #[serde(default, skip_serializing_if = "unset")]
    pub created: i64,
    #[serde(default, skip_serializing_if = "unset")]
    pub updated: i64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// The model as it once was. Only the name and the notes can change.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Version {
    pub id: Id,
    pub name: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub notes: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub author: String,
    pub time: i64,
    /// The revision that `model` had.
    pub revision: u64,
    #[serde(with = "arc")]
    pub model: Arc<Model>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum DraftStatus {
    #[default]
    InProgress,
    Merged,
    Archived,
}

/// A proposal, with a model of its own that's changed the same way as the current one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Draft {
    pub id: Id,
    pub name: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub author: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub status: DraftStatus,
    /// The revision of the project it started from.
    pub base_revision: u64,
    /// The model it started from, to tell what it changed.
    #[serde(with = "arc")]
    pub base: Arc<Model>,
    /// Goes up by one with every change of the draft's own model, starting from `base_revision`.
    pub revision: u64,
    pub model: Model,
    /// Everybody who changed it.
    #[serde(default, skip_serializing_if = "unset")]
    pub contributors: Vec<String>,
    #[serde(default, skip_serializing_if = "unset")]
    pub created: i64,
    #[serde(default, skip_serializing_if = "unset")]
    pub updated: i64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Something that was done to the project.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct JournalEntry {
    pub id: Id,
    pub time: i64,
    #[serde(default, skip_serializing_if = "unset")]
    pub author: String,
    /// The revision it made.
    pub revision: u64,
    /// Such as "create", "edit", "delete" or "merge". There can be others.
    pub op: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub subject: Option<Subject>,
    #[serde(default, skip_serializing_if = "unset")]
    pub detail: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub changes: Vec<FieldChange>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// What an entry is about, with the name it had then.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Subject {
    /// That of a `Kind`, or "version" or "draft". There can be others, so that no entry makes a file unreadable.
    pub kind: String,
    pub id: Id,
    #[serde(default, skip_serializing_if = "unset")]
    pub name: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct FieldChange {
    pub subject: Subject,
    /// The field, or none if the whole record came or went.
    #[serde(default, skip_serializing_if = "unset")]
    pub field: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub before: Option<Value>,
    #[serde(default, skip_serializing_if = "unset")]
    pub after: Option<Value>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// The one list of the collections of a model.
macro_rules! records {
    ($($kind:ident $collection:ident,)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum Kind {
            Landscape,
            $($kind,)*
        }

        impl Kind {
            pub const ALL: &[Kind] = &[Kind::Landscape, $(Kind::$kind,)*];
        }

        /// Any record of a model. In JSON it's under the name of its kind: `{"tag": {...}}`.
        #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum Record {
            #[serde(with = "arc")]
            Landscape(Arc<Landscape>),
            $(#[serde(with = "arc")]
            $kind(Arc<$kind>),)*
        }

        impl Record {
            pub fn kind(&self) -> Kind {
                match self {
                    Record::Landscape(_) => Kind::Landscape,
                    $(Record::$kind(_) => Kind::$kind,)*
                }
            }
            pub fn id(&self) -> &str {
                match self {
                    Record::Landscape(r) => &r.id,
                    $(Record::$kind(r) => &r.id,)*
                }
            }
        }

        $(impl Keyed for $kind {
            fn key(&self) -> &str {
                &self.id
            }
        })*

        impl Model {
            pub fn get(&self, kind: Kind, id: &str) -> Option<Record> {
                match kind {
                    Kind::Landscape => (self.landscape.id == id).then(|| Record::Landscape(self.landscape.clone())),
                    $(Kind::$kind => self.$collection.get(id).cloned().map(Record::$kind),)*
                }
            }

            /// The records that aren't the same in another model, as changes from this one to that.
            pub fn changed_in(&self, to: &Model) -> Vec<super::Change> {
                let mut out = vec![];
                if self.landscape != to.landscape {
                    let l = |m: &Model| Some(Record::Landscape(m.landscape.clone()));
                    out.push(super::Change { kind: Kind::Landscape, id: to.landscape.id.clone(), before: l(self), after: l(to) });
                }
                $({
                    let (a, b) = (&self.$collection, &to.$collection);
                    let same = a.same(b);
                    let change = |id: &Id, x: Option<&Arc<$kind>>, y: Option<&Arc<$kind>>| super::Change {
                        kind: Kind::$kind,
                        id: id.clone(),
                        before: x.cloned().map(Record::$kind),
                        after: y.cloned().map(Record::$kind),
                    };
                    for (id, x) in a.iter().filter(|_| !same) {
                        // most are the very same, so they aren't looked into
                        match b.get(id) {
                            Some(y) if Arc::ptr_eq(x, y) || x == y => {}
                            y => out.push(change(id, Some(x), y)),
                        }
                    }
                    out.extend(b.iter().filter(|(id, _)| !same && !a.contains_key(*id)).map(|(id, y)| change(id, None, Some(y))));
                })*
                out
            }

            /// Puts a record in place, or takes it away. Checks nothing else, so only transactions and undo should
            /// use it. Does nothing and says false if the record isn't of that kind and id, or if it's to take the
            /// landscape away.
            #[must_use]
            pub fn set(&mut self, kind: Kind, id: &str, record: Option<Record>) -> bool {
                if record.as_ref().is_some_and(|r| r.kind() != kind || r.id() != id) {
                    return false;
                }
                match (kind, record) {
                    (_, Some(Record::Landscape(r))) => self.landscape = r,
                    (Kind::Landscape, _) => return false,
                    $((_, Some(Record::$kind(r))) => {
                        self.$collection.insert(id.into(), r);
                    })*
                    $((Kind::$kind, None) => {
                        self.$collection.remove(id);
                    })*
                }
                true
            }
        }
    };
}

records! {
    Domain domains,
    Object objects,
    Connection connections,
    Diagram diagrams,
    DiagramGroup diagram_groups,
    Flow flows,
    TagGroup tag_groups,
    Tag tags,
    Technology technologies,
    Team teams,
    Decision decisions,
    Environment environments,
    Contract contracts,
    Channel channels,
    Document documents,
}

/// Something that's stored under its own id.
trait Keyed {
    fn key(&self) -> &str;
}

impl Keyed for Placement {
    fn key(&self) -> &str {
        &self.id
    }
}

impl Keyed for EdgeView {
    fn key(&self) -> &str {
        &self.id
    }
}

/// Maps of things by their id. An id that's there twice, or isn't the thing's own, is an error.
mod by_id {
    use super::{BTreeMap, Id, Keyed};
    use serde::de::{Error, MapAccess, Visitor};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::marker::PhantomData;

    pub fn serialize<T: Serialize, S: Serializer>(map: &BTreeMap<Id, T>, s: S) -> Result<S::Ok, S::Error> {
        s.collect_map(map)
    }

    pub fn deserialize<'de, T: Keyed + Deserialize<'de>, D: Deserializer<'de>>(
        d: D,
    ) -> Result<BTreeMap<Id, T>, D::Error> {
        struct ById<T>(PhantomData<T>);
        impl<'de, T: Keyed + Deserialize<'de>> Visitor<'de> for ById<T> {
            type Value = BTreeMap<Id, T>;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("records by id")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<Self::Value, A::Error> {
                let mut map = BTreeMap::new();
                while let Some((id, v)) = a.next_entry::<Id, T>()? {
                    if v.key() != id {
                        return Err(A::Error::custom(format!("`{}` is stored as `{id}`", v.key())));
                    }
                    if map.contains_key(&id) {
                        return Err(A::Error::custom(format!("`{id}` is there twice")));
                    }
                    map.insert(id, v);
                }
                Ok(map)
            }
        }
        d.deserialize_map(ById(PhantomData))
    }
}

/// The same for records that are shared.
mod shared {
    use super::{Arc, Id, Keyed, Shared, by_id};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<T: Serialize, S: Serializer>(all: &Shared<T>, s: S) -> Result<S::Ok, S::Error> {
        s.collect_map(all.iter().map(|(id, v)| (id, &**v)))
    }

    pub fn deserialize<'de, T: Keyed + Deserialize<'de>, D: Deserializer<'de>>(d: D) -> Result<Shared<T>, D::Error> {
        let all = by_id::deserialize(d)?;
        Ok(all.into_iter().map(|(id, v): (Id, T)| (id, Arc::new(v))).collect::<std::collections::BTreeMap<_, _>>().into())
    }
}

mod arc {
    use super::Arc;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<T: Serialize, S: Serializer>(v: &Arc<T>, s: S) -> Result<S::Ok, S::Error> {
        (**v).serialize(s)
    }

    pub fn deserialize<'de, T: Deserialize<'de>, D: Deserializer<'de>>(d: D) -> Result<Arc<T>, D::Error> {
        T::deserialize(d).map(Arc::new)
    }
}

/// Elements as they are in a drawing's file. One that can't be read is an error, as leaving it out would lose it.
mod elements {
    use super::{Element, Value};
    use serde::de::Error;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(list: &[Element], s: S) -> Result<S::Ok, S::Error> {
        s.collect_seq(list.iter().map(Element::to_json))
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Element>, D::Error> {
        let read = |v: &Value| {
            Element::from_json(v).ok_or_else(|| D::Error::custom(format!("the element {} can't be read", v["id"])))
        };
        Vec::<Value>::deserialize(d)?.iter().map(read).collect()
    }
}

/// Images as they are in a drawing's file. Here too, one that can't be read is an error.
mod images {
    use super::{Arc, BTreeMap, Files};
    use crate::model::{FileData, files_to_json};
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub fn serialize<S: Serializer>(files: &Files, s: S) -> Result<S::Ok, S::Error> {
        files_to_json(files).serialize(s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Files, D::Error> {
        let files = BTreeMap::<String, FileData>::deserialize(d)?;
        Ok(files.into_iter().map(|(id, f)| (id, Arc::new(f))).collect())
    }
}
