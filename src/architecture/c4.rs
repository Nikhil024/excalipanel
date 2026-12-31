//! What there is in the C4 model: which kinds of things are in which others, on which diagrams they are, and what all of
//! these are called. Domains and groups are added to it, and apps and stores are what C4 calls containers.

use super::{Diagram, Id, Level, Model, Object, ObjectKind, Subtype, Words, plain_name};
use std::sync::Arc;

impl ObjectKind {
    /// What it can be in. Nodes can be right in an environment as well, which is no object.
    pub fn fits_in(self, parent: ObjectKind) -> bool {
        use ObjectKind::*;
        match self {
            Root => false,
            Actor | System | Group => parent == Root,
            App | Store => parent == System,
            Component => matches!(parent, App | Store),
            Code => matches!(parent, Component | App | Store),
            Node | Infrastructure | Instance => parent == Node,
        }
    }

    /// Whether it says where something runs, and not what there is.
    pub fn is_deployed(self) -> bool {
        matches!(self, ObjectKind::Node | ObjectKind::Infrastructure | ObjectKind::Instance)
    }

    /// Whether there can be instances of it.
    pub fn runs(self) -> bool {
        matches!(self, ObjectKind::System | ObjectKind::App | ObjectKind::Store)
    }

    /// The levels that diagrams inside of it can have, the usual one first.
    pub fn levels(self) -> &'static [Level] {
        use ObjectKind::*;
        match self {
            Root => &[Level::Context, Level::Deployment],
            System => &[Level::App, Level::Deployment],
            App | Store => &[Level::Component, Level::Code],
            Component => &[Level::Code],
            Actor | Code | Group | Node | Infrastructure | Instance => &[],
        }
    }

    /// The usual level of the diagrams inside it.
    pub fn level_inside(self) -> Option<Level> {
        self.levels().first().copied()
    }

    /// How far down it is: 0 for what's right in a domain.
    pub fn depth(self) -> usize {
        match self {
            ObjectKind::App | ObjectKind::Store => 1,
            ObjectKind::Component => 2,
            ObjectKind::Code => 3,
            _ => 0,
        }
    }

    /// In plain English.
    pub fn word(self) -> &'static str {
        self.word_in(Words::App)
    }

    pub fn word_in(self, w: Words) -> &'static str {
        match (self, w) {
            (ObjectKind::Root, _) => "domain",
            (ObjectKind::Actor, Words::App) => "actor",
            (ObjectKind::Actor, _) => "person",
            (ObjectKind::System, Words::App) => "system",
            (ObjectKind::System, _) => "software system",
            (ObjectKind::App, Words::App) => "app",
            (ObjectKind::App, _) => "container",
            (ObjectKind::Store, Words::App) => "store",
            (ObjectKind::Store, _) => "data container",
            (ObjectKind::Component, _) => "component",
            (ObjectKind::Code, _) => "code element",
            (ObjectKind::Group, _) => "group",
            (ObjectKind::Node, _) => "deployment node",
            (ObjectKind::Infrastructure, _) => "infrastructure node",
            (ObjectKind::Instance, _) => "instance",
        }
    }

    /// What kinds of it there are, in the order they're offered.
    pub fn subtypes(self) -> &'static [Subtype] {
        use Subtype::*;
        match self {
            ObjectKind::App => &[WebApp, MobileApp, DesktopApp, Service, Api, Function, Job, CommandLine],
            ObjectKind::Store => &[Database, Cache, Queue, Topic, FileStorage, Search],
            ObjectKind::Code => &[Class, Interface, Struct, Enum, Function, Table, Type, Other],
            ObjectKind::Node => &[Cloud, Region, Cluster, Server, ContainerRuntime, Other],
            ObjectKind::Infrastructure => &[LoadBalancer, Firewall, Dns, Other],
            _ => &[],
        }
    }
}

impl Subtype {
    pub const ALL: [Subtype; 29] = {
        use Subtype::*;
        [
            WebApp, MobileApp, DesktopApp, Service, Api, Function, Job, CommandLine, Database, Cache, Queue, Topic, FileStorage, Search, Class, Interface, Struct,
            Enum, Table, Type, Cloud, Region, Cluster, Server, ContainerRuntime, LoadBalancer, Firewall, Dns, Other,
        ]
    };

    pub fn name(self) -> &'static str {
        match self {
            Subtype::WebApp => "Web app",
            Subtype::MobileApp => "Mobile app",
            Subtype::DesktopApp => "Desktop app",
            Subtype::Service => "Service",
            Subtype::Api => "API",
            Subtype::Function => "Function",
            Subtype::Job => "Job",
            Subtype::CommandLine => "Command line",
            Subtype::Database => "Database",
            Subtype::Cache => "Cache",
            Subtype::Queue => "Queue",
            Subtype::Topic => "Topic",
            Subtype::FileStorage => "File storage",
            Subtype::Search => "Search",
            Subtype::Class => "Class",
            Subtype::Interface => "Interface",
            Subtype::Struct => "Struct",
            Subtype::Enum => "Enum",
            Subtype::Table => "Table",
            Subtype::Type => "Type",
            Subtype::Cloud => "Cloud",
            Subtype::Region => "Region",
            Subtype::Cluster => "Cluster",
            Subtype::Server => "Server",
            Subtype::ContainerRuntime => "Container runtime",
            Subtype::LoadBalancer => "Load balancer",
            Subtype::Firewall => "Firewall",
            Subtype::Dns => "DNS",
            Subtype::Other => "Other",
        }
    }

    /// As it's in files.
    pub fn id(self) -> String {
        serde_json::to_value(self).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default()
    }
}

impl Level {
    /// The kinds of objects that belong to the diagram's scope.
    pub fn kinds(self) -> &'static [ObjectKind] {
        match self {
            Level::Landscape | Level::Context => &[ObjectKind::Actor, ObjectKind::System],
            Level::App => &[ObjectKind::App, ObjectKind::Store],
            Level::Component => &[ObjectKind::Component],
            Level::Code => &[ObjectKind::Code],
            Level::Deployment => &[ObjectKind::Node, ObjectKind::Infrastructure, ObjectKind::Instance],
        }
    }

    /// How far down it goes. A deployment diagram is beside all of these.
    pub fn depth(self) -> usize {
        match self {
            Level::Landscape | Level::Context | Level::Deployment => 0,
            Level::App => 1,
            Level::Component => 2,
            Level::Code => 3,
        }
    }

    /// Whether something of a kind can be on such a diagram.
    pub fn shows(self, k: ObjectKind) -> bool {
        match self {
            _ if k == ObjectKind::Root => false,
            Level::Deployment => k.is_deployed(),
            _ => !k.is_deployed() && k.depth() <= self.depth(),
        }
    }

    pub fn name_in(self, w: Words) -> &'static str {
        match (self, w) {
            (Level::Landscape, Words::App) => "Landscape diagram",
            (Level::Landscape, _) => "System landscape diagram",
            (Level::Context, Words::App) => "Context diagram",
            (Level::Context, _) => "System context diagram",
            (Level::App, Words::App) => "App diagram",
            (Level::App, _) => "Container diagram",
            (Level::Component, _) => "Component diagram",
            (Level::Code, _) => "Code diagram",
            (Level::Deployment, _) => "Deployment diagram",
        }
    }
}

/// "An app", "A system".
pub fn a(kind: ObjectKind) -> String {
    a_in(kind, Words::App)
}

pub fn a_in(kind: ObjectKind, w: Words) -> String {
    let w = kind.word_in(w);
    format!("{} {w}", if w.starts_with(['a', 'i']) { "An" } else { "A" })
}

/// What a kind of thing is called at the start of a line, as in "Software system".
pub fn kind_title(kind: ObjectKind, w: Words) -> String {
    let s = kind.word_in(w);
    s[..1].to_uppercase() + &s[1..]
}

impl Model {
    pub fn words(&self) -> Words {
        self.landscape.words
    }

    /// "An app", or what it's called in this landscape.
    pub fn a(&self, kind: ObjectKind) -> String {
        a_in(kind, self.words())
    }

    /// The thing that an instance is one of. For all else it's that itself.
    pub fn meant<'a>(&'a self, o: &'a Object) -> &'a Object {
        o.of.as_ref().filter(|_| o.kind == ObjectKind::Instance).and_then(|i| self.objects.get(i)).map_or(o, |o| o)
    }

    /// The level that a new diagram inside of something would usually have. An app that only has code in it goes right to that.
    pub fn usual_level(&self, object: &str) -> Option<Level> {
        let o = self.objects.get(object)?;
        let has = |k: ObjectKind| self.objects.values().any(|c| c.kind == k && c.parent.as_deref() == Some(object));
        match o.kind {
            ObjectKind::App | ObjectKind::Store if has(ObjectKind::Code) && !has(ObjectKind::Component) => Some(Level::Code),
            k => k.level_inside(),
        }
    }

    /// The domain that a diagram looks into, or into something of. One of the whole landscape has none.
    pub fn domain_of(&self, d: &Diagram) -> Option<&Id> {
        self.objects.get(&d.scope).map(|o| &o.domain)
    }

    /// The name of what a diagram looks into: a domain, an object or the landscape.
    pub fn scope_name(&self, scope: &str) -> String {
        match self.objects.get(scope) {
            Some(o) if o.kind == ObjectKind::Root => self.domains.get(&o.domain).map_or(String::new(), |d| d.name.clone()),
            Some(o) => o.name.clone(),
            None if self.landscape.id == scope => self.landscape.name.clone(),
            None => String::new(),
        }
    }

    /// Everything that a domain, or an environment, is in the way of its own things.
    pub fn place_name(&self, domain: &str) -> String {
        let environment = || self.environments.get(domain).map(|e| e.name.clone());
        self.domains.get(domain).map(|d| d.name.clone()).or_else(environment).unwrap_or_default()
    }

    /// The things of a kind that can't be where they are with others: code right in an app that has components.
    pub fn code_beside_components(&self) -> Vec<Arc<Object>> {
        let with: std::collections::HashSet<&Id> = self.objects.values().filter(|o| o.kind == ObjectKind::Component).filter_map(|o| o.parent.as_ref()).collect();
        self.objects.values().filter(|o| o.kind == ObjectKind::Code && o.parent.as_ref().is_some_and(|p| with.contains(p))).cloned().collect()
    }
}

/// Words in the names of technologies that tell what something is, the longer ones first where one is in the other.
const TELLING: &[(&str, ObjectKind, Subtype)] = {
    use ObjectKind::{App, Infrastructure, Node, Store};
    use Subtype::*;
    &[
        ("react native", App, MobileApp),
        ("flutter", App, MobileApp),
        ("swiftui", App, MobileApp),
        ("android", App, MobileApp),
        ("ios", App, MobileApp),
        ("expo", App, MobileApp),
        ("electron", App, DesktopApp),
        ("tauri", App, DesktopApp),
        ("wpf", App, DesktopApp),
        ("qt", App, DesktopApp),
        ("react", App, WebApp),
        ("angular", App, WebApp),
        ("vue.js", App, WebApp),
        ("vue", App, WebApp),
        ("svelte", App, WebApp),
        ("next.js", App, WebApp),
        ("nuxt", App, WebApp),
        ("wordpress", App, WebApp),
        ("blazor", App, WebApp),
        ("graphql", App, Api),
        ("openapi", App, Api),
        ("kong", App, Api),
        ("api gateway", App, Api),
        ("lambda", App, Function),
        ("azure functions", App, Function),
        ("cloud functions", App, Function),
        ("cloudflare workers", App, Function),
        ("airflow", App, Job),
        ("cron", App, Job),
        ("spark", App, Job),
        ("bash", App, CommandLine),
        ("powershell", App, CommandLine),
        ("spring boot", App, Service),
        ("asp.net", App, Service),
        ("django", App, Service),
        ("fastapi", App, Service),
        ("express", App, Service),
        ("grpc", App, Service),
        ("elasticsearch", Store, Search),
        ("opensearch", Store, Search),
        ("solr", Store, Search),
        ("meilisearch", Store, Search),
        ("algolia", Store, Search),
        ("redis", Store, Cache),
        ("memcached", Store, Cache),
        ("valkey", Store, Cache),
        ("kafka", Store, Topic),
        ("pub/sub", Store, Topic),
        ("kinesis", Store, Topic),
        ("sns", Store, Topic),
        ("event hubs", Store, Topic),
        ("rabbitmq", Store, Queue),
        ("sqs", Store, Queue),
        ("activemq", Store, Queue),
        ("service bus", Store, Queue),
        ("nats", Store, Queue),
        ("amazon s3", Store, FileStorage),
        ("s3", Store, FileStorage),
        ("blob storage", Store, FileStorage),
        ("cloud storage", Store, FileStorage),
        ("minio", Store, FileStorage),
        ("sql server", Store, Database),
        ("postgresql", Store, Database),
        ("postgres", Store, Database),
        ("mysql", Store, Database),
        ("mariadb", Store, Database),
        ("sqlite", Store, Database),
        ("oracle", Store, Database),
        ("mongodb", Store, Database),
        ("cassandra", Store, Database),
        ("dynamodb", Store, Database),
        ("cockroachdb", Store, Database),
        ("neo4j", Store, Database),
        ("snowflake", Store, Database),
        ("clickhouse", Store, Database),
        ("bigquery", Store, Database),
        ("kubernetes", Node, Cluster),
        ("openshift", Node, Cluster),
        ("docker", Node, ContainerRuntime),
        ("containerd", Node, ContainerRuntime),
        ("podman", Node, ContainerRuntime),
        ("aws", Node, Cloud),
        ("amazon web services", Node, Cloud),
        ("azure", Node, Cloud),
        ("google cloud", Node, Cloud),
        ("ubuntu", Node, Server),
        ("linux", Node, Server),
        ("windows server", Node, Server),
        ("nginx", Infrastructure, LoadBalancer),
        ("haproxy", Infrastructure, LoadBalancer),
        ("traefik", Infrastructure, LoadBalancer),
        ("route 53", Infrastructure, Dns),
    ]
};

/// Whether a word or several are in a name as whole words.
fn has_word(name: &str, w: &str) -> bool {
    name.match_indices(w).any(|(i, _)| {
        let own = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
        !own(name[..i].chars().next_back()) && !own(name[i + w.len()..].chars().next())
    })
}

/// What kind of an app, a store or a node something seems to be, going by its technologies and else by its name. That's only to
/// be offered: nobody but the user says so.
pub fn suggested(m: &Model, o: &Object) -> Option<Subtype> {
    if o.subtype.is_some() || o.kind.subtypes().is_empty() {
        return None;
    }
    let tech = o.technologies.iter().filter_map(|t| m.technologies.get(t)).map(|t| plain_name(&t.name));
    let by_technology = tech.into_iter().find_map(|n| TELLING.iter().find(|t| t.1 == o.kind && has_word(&n, t.0)).map(|t| t.2));
    by_technology.or_else(|| {
        let name = plain_name(&o.name);
        let said = |s: &Subtype| {
            let word = s.name().to_lowercase();
            *s != Subtype::Other && has_word(&name, &word)
        };
        o.kind.subtypes().iter().copied().find(said).or_else(|| {
            let more: &[(&str, ObjectKind, Subtype)] = &[
                ("website", ObjectKind::App, Subtype::WebApp),
                ("cli", ObjectKind::App, Subtype::CommandLine),
                ("worker", ObjectKind::App, Subtype::Job),
                ("db", ObjectKind::Store, Subtype::Database),
                ("bucket", ObjectKind::Store, Subtype::FileStorage),
                ("files", ObjectKind::Store, Subtype::FileStorage),
                ("events", ObjectKind::Store, Subtype::Topic),
            ];
            more.iter().find(|x| x.1 == o.kind && has_word(&name, x.0)).map(|x| x.2)
        })
    })
}
