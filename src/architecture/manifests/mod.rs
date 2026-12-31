//! What a project depends on, by the files that say so, and what of that the model knows and was decided about. Files are only read
//! here: nothing in them is run, followed or fetched. Finding them is up to whoever asks, so that a program for the command line
//! can do the same as the app.

mod toml;
mod xml;

use super::radar::{Area, Ring, Verdict};
use super::technologies::{self, CATALOG};
use super::{Command, Id, Kind, Model, ObjectKind, Record, Technology};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

/// How many files are looked at, how large each may be, and how much they may name in all.
pub const MOST_FILES: usize = 60;
pub const MOST_BYTES: usize = 1 << 20;
pub const MOST_NEEDS: usize = 5000;
/// How far down a folder is looked through, and how many entries in all.
pub const MOST_DEEP: usize = 6;
pub const MOST_ENTRIES: usize = 20_000;

/// Folders that have what was fetched or built, and not what somebody wrote.
const PASSED_OVER: [&str; 14] =
    ["node_modules", "target", "vendor", "dist", "build", "out", "bin", "obj", "venv", "env", "__pycache__", "site-packages", "coverage", "testdata"];

/// Whether a folder of this name is worth looking into.
pub fn is_looked_into(folder: &str) -> bool {
    !folder.starts_with('.') && !PASSED_OVER.contains(&folder.to_lowercase().as_str())
}

/// What a file is written for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Ecosystem {
    Npm,
    Cargo,
    Go,
    Python,
    Java,
    DotNet,
    Ruby,
    Php,
}

impl Ecosystem {
    pub fn name(self) -> &'static str {
        match self {
            Ecosystem::Npm => "npm",
            Ecosystem::Cargo => "Cargo",
            Ecosystem::Go => "Go",
            Ecosystem::Python => "Python",
            Ecosystem::Java => "Java",
            Ecosystem::DotNet => ".NET",
            Ecosystem::Ruby => "Ruby",
            Ecosystem::Php => "PHP",
        }
    }

    /// The technology that everything in such a project is made with, by its key in the catalog.
    fn known(self) -> &'static str {
        match self {
            Ecosystem::Npm => "nodejs",
            Ecosystem::Cargo => "rust",
            Ecosystem::Go => "go",
            Ecosystem::Python => "python",
            Ecosystem::Java => "java",
            Ecosystem::DotNet => "dotnet",
            Ecosystem::Ruby => "ruby",
            Ecosystem::Php => "php",
        }
    }
}

fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// Whether a file says what a project depends on, and for what.
pub fn kind_of(path: &str) -> Option<Ecosystem> {
    let name = file_name(path).to_lowercase();
    Some(match name.as_str() {
        "package.json" => Ecosystem::Npm,
        "cargo.toml" => Ecosystem::Cargo,
        "go.mod" => Ecosystem::Go,
        "pyproject.toml" => Ecosystem::Python,
        "pom.xml" | "build.gradle" | "build.gradle.kts" => Ecosystem::Java,
        "gemfile" => Ecosystem::Ruby,
        "composer.json" => Ecosystem::Php,
        n if n.starts_with("requirements") && n.ends_with(".txt") => Ecosystem::Python,
        n if n.ends_with(".csproj") || n.ends_with(".fsproj") => Ecosystem::DotNet,
        _ => return None,
    })
}

/// Something that a project depends on, as its file has it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Need {
    pub name: String,
    /// As it's written. Empty if it isn't said.
    pub version: String,
    /// Whether it's only for building and testing.
    pub dev: bool,
    pub file: String,
    pub ecosystem: Ecosystem,
}

fn clean(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).take(200).collect::<String>().trim().to_string()
}

/// What a file names. An error is in plain English, and says nothing about the other files.
pub fn read(path: &str, text: &str) -> Result<Vec<Need>, String> {
    let Some(e) = kind_of(path) else { return Err("this isn't a file that says what a project depends on".into()) };
    if text.len() > MOST_BYTES {
        return Err(format!("it's larger than {} MB", MOST_BYTES >> 20));
    }
    let text = text.trim_start_matches('\u{feff}');
    let name = file_name(path).to_lowercase();
    let mut all: Vec<(String, String, bool)> = vec![];
    match e {
        Ecosystem::Npm | Ecosystem::Php => {
            let v: Value = serde_json::from_str(text).map_err(|e| format!("it isn't valid JSON: {e}"))?;
            let lists: &[(&str, bool)] = if e == Ecosystem::Npm {
                &[("dependencies", false), ("peerDependencies", false), ("optionalDependencies", false), ("devDependencies", true)]
            } else {
                &[("require", false), ("require-dev", true)]
            };
            for (list, dev) in lists {
                for (k, v) in v.get(list).and_then(Value::as_object).into_iter().flatten() {
                    // what the language itself comes with, and types of what's there anyway
                    let own = e == Ecosystem::Php && (k == "php" || k.starts_with("ext-") || k.starts_with("lib-")) || k.starts_with("@types/");
                    if !own {
                        all.push((k.clone(), v.as_str().unwrap_or_default().into(), *dev));
                    }
                }
            }
        }
        Ecosystem::Cargo => cargo(text, &mut all),
        Ecosystem::Python if name.ends_with(".toml") => pyproject(text, &mut all),
        Ecosystem::Python => {
            let dev = ["dev", "test", "lint", "doc"].iter().any(|w| name.contains(w));
            all.extend(text.lines().filter_map(requirement).map(|(n, v)| (n, v, dev)));
        }
        Ecosystem::Go => go(text, &mut all),
        Ecosystem::Java if name == "pom.xml" => pom(text, &mut all),
        Ecosystem::Java => gradle(text, &mut all),
        Ecosystem::DotNet => {
            let x = xml::read(text);
            let sdk = x.given("Sdk").unwrap_or_default();
            if sdk.ends_with(".Web") {
                all.push(("Microsoft.AspNetCore.App".into(), String::new(), false));
            }
            for i in x.inside.iter().filter(|g| g.name == "ItemGroup").flat_map(|g| &g.inside).filter(|i| matches!(i.name.as_str(), "PackageReference" | "FrameworkReference")) {
                let Some(n) = i.given("Include") else { continue };
                let private = i.given("PrivateAssets").or(i.said("PrivateAssets")).is_some_and(|p| p.eq_ignore_ascii_case("all"));
                all.push((n.into(), i.given("Version").or(i.said("Version")).unwrap_or_default().into(), private));
            }
        }
        Ecosystem::Ruby => gemfile(text, &mut all),
    }
    let mut seen = BTreeSet::new();
    let need = |(name, version, dev): (String, String, bool)| Need { name: clean(&name), version: clean(&version), dev, file: path.into(), ecosystem: e };
    Ok(all.into_iter().map(need).filter(|n| !n.name.is_empty() && seen.insert(n.name.clone())).take(MOST_NEEDS).collect())
}

type Out = Vec<(String, String, bool)>;

fn cargo(text: &str, out: &mut Out) {
    let all = toml::read(text);
    let mut own: BTreeMap<(String, bool), (String, String, bool)> = BTreeMap::new();
    for (way, v) in &all {
        let way: Vec<&str> = way.iter().map(String::as_str).collect();
        // `[target.'…'.dependencies]` and `[workspace.dependencies]` have the same in them
        let list = |w: &str| matches!(w, "dependencies" | "dev-dependencies" | "build-dependencies");
        let Some(at) = way.iter().position(|w| list(w)).filter(|i| *i == 0 || matches!(way[0], "target" | "workspace")) else { continue };
        let dev = way[at] != "dependencies";
        let Some(name) = way.get(at + 1) else { continue };
        let e = own.entry((name.to_string(), dev)).or_insert_with(|| (name.to_string(), String::new(), false));
        let field = |k: &str, v: &toml::Value, e: &mut (String, String, bool)| match k {
            "version" => e.1 = v.text().unwrap_or_default().into(),
            "package" => e.0 = v.text().unwrap_or_default().into(),
            // it's of the same project
            "path" => e.2 = true,
            _ => {}
        };
        match (way.get(at + 2), v) {
            (Some(k), v) => field(k, v, e),
            (None, toml::Value::Text(v)) => e.1 = v.clone(),
            (None, v) => ["version", "package", "path"].iter().for_each(|k| if let Some(x) = v.get(k) { field(k, x, e) }),
        }
    }
    out.extend(own.into_iter().filter(|(_, e)| !e.2).map(|((_, dev), (name, version, _))| (name, version, dev)));
}

/// One line of what Python needs: `name[more]>=1,<2 ; when`.
fn requirement(line: &str) -> Option<(String, String)> {
    let line = line.split(" #").next().unwrap_or_default().trim();
    if line.starts_with(['#', '-', '.', '/']) || line.starts_with("http") || line.starts_with("git+") {
        return None;
    }
    let end = line.find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))).unwrap_or(line.len());
    let (name, rest) = line.split_at(end);
    let rest = rest.trim_start();
    let rest = if let Some(r) = rest.strip_prefix('[') { r.split_once(']').map_or("", |r| r.1) } else { rest };
    let version = rest.split(';').next().unwrap_or_default().trim();
    let version = if version.starts_with('@') { "" } else { version.trim_matches(['(', ')']) };
    (!name.is_empty()).then(|| (name.into(), version.into()))
}

fn pyproject(text: &str, out: &mut Out) {
    for (way, v) in toml::read(text) {
        let way: Vec<&str> = way.iter().map(String::as_str).collect();
        let list = |v: &toml::Value, dev: bool, out: &mut Out| {
            if let toml::Value::List(l) = v {
                out.extend(l.iter().filter_map(|v| requirement(v.text()?)).map(|(n, v)| (n, v, dev)));
            }
        };
        match &way[..] {
            ["project", "dependencies"] => list(&v, false, out),
            ["project", "optional-dependencies", _] => list(&v, false, out),
            ["dependency-groups", _] | ["tool", "uv", "dev-dependencies"] => list(&v, true, out),
            ["tool", "poetry", "dependencies", name, ..] | ["tool", "poetry", "dev-dependencies", name, ..] | ["tool", "poetry", "group", _, "dependencies", name, ..] if *name != "python" => {
                let dev = way[2] != "dependencies";
                let version = v.text().or_else(|| v.get("version")?.text()).unwrap_or_default();
                out.push((name.to_string(), version.into(), dev));
            }
            _ => {}
        }
    }
}

fn go(text: &str, out: &mut Out) {
    let mut inside = false;
    for line in text.lines() {
        // what's only needed by what's needed is of no concern
        let (line, about) = line.split_once("//").unwrap_or((line, ""));
        let line = line.trim();
        let one = match line.strip_prefix("require").filter(|r| r.starts_with([' ', '\t', '('])) {
            Some(r) if r.trim() == "(" => {
                inside = true;
                continue;
            }
            Some(r) => r.trim(),
            None if line == ")" => {
                inside = false;
                continue;
            }
            None if inside => line,
            None => continue,
        };
        let mut w = one.split_whitespace();
        if let Some(name) = w.next().filter(|_| about.trim() != "indirect") {
            out.push((name.into(), w.next().unwrap_or_default().into(), false));
        }
    }
}

fn pom(text: &str, out: &mut Out) {
    let x = xml::read(text);
    let known: HashMap<&str, &str> = x.child("properties").map(|p| p.inside.iter().map(|e| (e.name.as_str(), e.text.trim())).collect()).unwrap_or_default();
    let version = |s: Option<&str>| {
        let s = s.unwrap_or_default();
        s.strip_prefix("${").and_then(|s| s.strip_suffix('}')).map_or(s, |k| known.get(k).copied().unwrap_or(s)).to_string()
    };
    if let Some(p) = x.child("parent") {
        out.push((format!("{}:{}", p.said("groupId").unwrap_or_default(), p.said("artifactId").unwrap_or_default()), version(p.said("version")), false));
    }
    for d in x.child("dependencies").into_iter().flat_map(|d| &d.inside).filter(|d| d.name == "dependency") {
        let Some(a) = d.said("artifactId") else { continue };
        out.push((format!("{}:{a}", d.said("groupId").unwrap_or_default()), version(d.said("version")), d.said("scope") == Some("test")));
    }
}

/// The texts of a line that are in quotes.
fn quoted(line: &str) -> Vec<&str> {
    let mut out = vec![];
    let mut rest = line;
    while let Some(i) = rest.find(['"', '\'']) {
        let q = &rest[i..i + 1];
        let Some((s, more)) = rest[i + 1..].split_once(q) else { break };
        out.push(s);
        rest = more;
    }
    out
}

/// It's a program, so only what's written in the usual way is seen: a call of one of these with texts.
fn gradle(text: &str, out: &mut Out) {
    const LISTS: [(&str, bool); 11] = [
        ("implementation", false), ("api", false), ("compileOnly", false), ("runtimeOnly", false), ("compile", false), ("kapt", false), ("ksp", false), ("annotationProcessor", false),
        ("testImplementation", true), ("testRuntimeOnly", true), ("androidTestImplementation", true),
    ];
    for line in text.lines().map(str::trim).filter(|l| !l.starts_with("//")) {
        let word = line.split(|c: char| !c.is_alphanumeric()).next().unwrap_or_default();
        let q = quoted(line);
        if word == "id" && let Some(id) = q.first() {
            out.push((id.to_string(), q.get(1).map(|v| v.to_string()).unwrap_or_default(), false));
            continue;
        }
        let Some((_, dev)) = LISTS.iter().find(|l| l.0 == word) else { continue };
        if line.contains("group:") || line.contains("group =") {
            if let [g, a, v @ ..] = &q[..] {
                out.push((format!("{g}:{a}"), v.first().map(|v| v.to_string()).unwrap_or_default(), *dev));
            }
            continue;
        }
        // `project(":other")` is of the same one, and `libs.…` is written elsewhere
        let Some(s) = q.first().filter(|s| s.contains(':') && !s.starts_with(':')) else { continue };
        let mut p = s.split(':');
        let (g, a) = (p.next().unwrap_or_default(), p.next().unwrap_or_default());
        out.push((format!("{g}:{a}"), p.next().unwrap_or_default().into(), *dev));
    }
}

fn gemfile(text: &str, out: &mut Out) {
    let is_dev = |s: &str| s.contains(":development") || s.contains(":test");
    // the blocks that are open, and whether they're for building and testing
    let mut open: Vec<bool> = vec![];
    for line in text.lines().map(|l| l.split(" #").next().unwrap_or_default().trim()).filter(|l| !l.starts_with('#')) {
        if line.ends_with(" do") || line.starts_with("if ") {
            open.push(line.starts_with("group") && is_dev(line));
        } else if line == "end" {
            open.pop();
        } else if line.starts_with("gem ") || line.starts_with("gem(") {
            let q = quoted(line);
            let Some(name) = q.first() else { continue };
            let version = q.get(1).filter(|v| v.contains(|c: char| c.is_ascii_digit()) && !v.contains('/')).map(|v| v.to_string()).unwrap_or_default();
            out.push((name.to_string(), version, open.contains(&true) || line.contains("group") && is_dev(line)));
        }
    }
}

// ------------------------------------------------------------------------------ what's known of it

/// Words that say what a package is for, and not of what.
const NOISE: [&str; 24] = [
    "js", "node", "client", "clients", "driver", "sdk", "go", "golang", "python", "py", "rs", "rust", "core", "starter", "ruby", "php", "java", "net", "dotnet", "api", "lib", "official",
    "apache", "app",
];

/// A name without case and signs. What some languages are called with stays told apart.
fn joined(words: &[String]) -> String {
    words.concat()
}

fn words(s: &str) -> Vec<String> {
    let s = s.to_lowercase().replace('#', "sharp").replace("++", "plusplus");
    s.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(Into::into).collect()
}

/// All that a name could be meant by, the whole of it first.
fn meant(s: &str) -> Vec<String> {
    let w = words(s);
    let less: Vec<String> = w.iter().filter(|w| !NOISE.contains(&w.as_str())).cloned().collect();
    let mut out = vec![joined(&w)];
    if !less.is_empty() && less.len() < w.len() {
        out.push(joined(&less));
    }
    out.retain(|s| s.len() > 1);
    out
}

impl Need {
    /// The names it could be known by, the best first: without the scope of npm, the last part of a path in Go, and so on.
    fn names(&self) -> Vec<String> {
        let n = self.name.as_str();
        let is_version = |s: &str| s.len() > 1 && s.starts_with('v') && s[1..].bytes().all(|c| c.is_ascii_digit());
        let mut out: Vec<&str> = match self.ecosystem {
            Ecosystem::Npm => match n.strip_prefix('@').and_then(|n| n.split_once('/')) {
                Some((scope, name)) => vec![name, scope],
                None => vec![n],
            },
            Ecosystem::Php => n.split_once('/').map_or(vec![n], |(whose, name)| vec![name, whose]),
            Ecosystem::Go => n.rsplit('/').find(|p| !is_version(p)).into_iter().collect(),
            Ecosystem::Java => match n.split_once(':') {
                Some((group, name)) => vec![name, group.rsplit('.').next().unwrap_or_default()],
                None => vec![n],
            },
            Ecosystem::DotNet => vec![n, n.rsplit('.').next().unwrap_or_default(), n.split('.').next().unwrap_or_default()],
            Ecosystem::Cargo | Ecosystem::Python | Ecosystem::Ruby => vec![n],
        };
        out.retain(|s| !s.is_empty());
        let mut all: Vec<String> = vec![];
        for s in out.into_iter().flat_map(meant) {
            if !all.contains(&s) {
                all.push(s);
            }
        }
        all
    }
}

/// Packages that are of a technology under another name, by its key in the catalog. A `*` stands for whatever follows.
const OTHER_NAMES: &[(Ecosystem, &str, &str)] = &[
    (Ecosystem::Npm, "pg", "postgresql"),
    (Ecosystem::Npm, "postgres", "postgresql"),
    (Ecosystem::Npm, "mysql2", "mysql"),
    (Ecosystem::Npm, "mongoose", "mongodb"),
    (Ecosystem::Npm, "ioredis", "redis"),
    (Ecosystem::Npm, "better-sqlite3", "sqlite"),
    (Ecosystem::Npm, "sqlite3", "sqlite"),
    (Ecosystem::Npm, "kafkajs", "kafka"),
    (Ecosystem::Npm, "amqplib", "rabbitmq"),
    (Ecosystem::Npm, "react-dom", "react"),
    (Ecosystem::Npm, "@angular/*", "angular"),
    (Ecosystem::Npm, "@nestjs/*", "nestjs"),
    (Ecosystem::Npm, "@sveltejs/*", "svelte"),
    (Ecosystem::Npm, "@grpc/*", "grpc"),
    (Ecosystem::Npm, "@sentry/*", "sentry"),
    (Ecosystem::Npm, "@opentelemetry/*", "opentelemetry"),
    (Ecosystem::Npm, "@elastic/*", "elasticsearch"),
    (Ecosystem::Npm, "ws", "websocket"),
    (Ecosystem::Cargo, "tokio-postgres", "postgresql"),
    (Ecosystem::Cargo, "postgres", "postgresql"),
    (Ecosystem::Cargo, "rusqlite", "sqlite"),
    (Ecosystem::Cargo, "rdkafka", "kafka"),
    (Ecosystem::Cargo, "lapin", "rabbitmq"),
    (Ecosystem::Cargo, "tonic", "grpc"),
    (Ecosystem::Cargo, "async-graphql", "graphql"),
    (Ecosystem::Cargo, "wasm-bindgen", "wasm"),
    (Ecosystem::Go, "github.com/lib/pq", "postgresql"),
    (Ecosystem::Go, "github.com/jackc/pgx*", "postgresql"),
    (Ecosystem::Go, "github.com/go-sql-driver/mysql", "mysql"),
    (Ecosystem::Go, "github.com/mattn/go-sqlite3", "sqlite"),
    (Ecosystem::Go, "go.mongodb.org/*", "mongodb"),
    (Ecosystem::Go, "github.com/segmentio/kafka-go", "kafka"),
    (Ecosystem::Go, "github.com/ibm/sarama", "kafka"),
    (Ecosystem::Go, "github.com/rabbitmq/*", "rabbitmq"),
    (Ecosystem::Go, "github.com/nats-io/*", "nats"),
    (Ecosystem::Go, "k8s.io/*", "kubernetes"),
    (Ecosystem::Go, "github.com/prometheus/*", "prometheus"),
    (Ecosystem::Go, "go.opentelemetry.io/*", "opentelemetry"),
    (Ecosystem::Go, "github.com/99designs/gqlgen", "graphql"),
    (Ecosystem::Python, "psycopg*", "postgresql"),
    (Ecosystem::Python, "asyncpg", "postgresql"),
    (Ecosystem::Python, "pymysql", "mysql"),
    (Ecosystem::Python, "mysqlclient", "mysql"),
    (Ecosystem::Python, "pymongo", "mongodb"),
    (Ecosystem::Python, "kafka-python", "kafka"),
    (Ecosystem::Python, "confluent-kafka", "kafka"),
    (Ecosystem::Python, "pika", "rabbitmq"),
    (Ecosystem::Python, "pyspark", "spark"),
    (Ecosystem::Python, "grpcio*", "grpc"),
    (Ecosystem::Python, "dbt-*", "dbt"),
    (Ecosystem::Java, "org.springframework*", "spring"),
    (Ecosystem::Java, "io.spring*", "spring"),
    (Ecosystem::Java, "io.quarkus*", "quarkus"),
    (Ecosystem::Java, "org.apache.kafka:*", "kafka"),
    (Ecosystem::Java, "org.mongodb*", "mongodb"),
    (Ecosystem::Java, "com.rabbitmq*", "rabbitmq"),
    (Ecosystem::Java, "io.lettuce:*", "redis"),
    (Ecosystem::Java, "redis.clients:*", "redis"),
    (Ecosystem::Java, "com.mysql:*", "mysql"),
    (Ecosystem::Java, "mysql:*", "mysql"),
    (Ecosystem::Java, "com.microsoft.sqlserver:*", "sqlserver"),
    (Ecosystem::Java, "com.oracle.database*", "oracle"),
    (Ecosystem::Java, "io.grpc:*", "grpc"),
    (Ecosystem::Java, "org.elasticsearch*", "elasticsearch"),
    (Ecosystem::Java, "org.opensearch*", "opensearch"),
    (Ecosystem::Java, "org.jetbrains.kotlin*", "kotlin"),
    (Ecosystem::Java, "org.scala-lang*", "scala"),
    (Ecosystem::Java, "io.opentelemetry*", "opentelemetry"),
    (Ecosystem::DotNet, "Microsoft.AspNetCore*", "aspnet"),
    (Ecosystem::DotNet, "Npgsql*", "postgresql"),
    (Ecosystem::DotNet, "Microsoft.Data.SqlClient", "sqlserver"),
    (Ecosystem::DotNet, "System.Data.SqlClient", "sqlserver"),
    (Ecosystem::DotNet, "MySql*", "mysql"),
    (Ecosystem::DotNet, "MongoDB.*", "mongodb"),
    (Ecosystem::DotNet, "StackExchange.Redis", "redis"),
    (Ecosystem::DotNet, "Confluent.Kafka", "kafka"),
    (Ecosystem::DotNet, "RabbitMQ.*", "rabbitmq"),
    (Ecosystem::DotNet, "Grpc.*", "grpc"),
    (Ecosystem::Ruby, "pg", "postgresql"),
    (Ecosystem::Ruby, "mysql2", "mysql"),
    (Ecosystem::Ruby, "sqlite3", "sqlite"),
    (Ecosystem::Ruby, "bunny", "rabbitmq"),
    (Ecosystem::Ruby, "ruby-kafka", "kafka"),
    (Ecosystem::Php, "laravel/*", "laravel"),
    (Ecosystem::Php, "mongodb/*", "mongodb"),
    (Ecosystem::Php, "predis/predis", "redis"),
    (Ecosystem::Php, "php-amqplib/*", "rabbitmq"),
];

/// What a package is of.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Found {
    /// A technology of the model.
    Here(Id),
    /// One that the app knows of, by its key, which the model doesn't have yet.
    Known(&'static str),
    Unknown,
}

/// The technologies of a model and of the catalog by what they can be meant by.
pub struct Names {
    here: HashMap<String, Id>,
    known: HashMap<String, &'static str>,
    /// Those of the model that are from the catalog.
    of: HashMap<&'static str, Id>,
}

impl Names {
    pub fn new(m: &Model) -> Names {
        let mut n = Names { here: HashMap::new(), known: HashMap::new(), of: HashMap::new() };
        for (i, name) in m.technologies.values().flat_map(|t| meant(&t.name).into_iter().enumerate().map(|(i, s)| (i, (s, t.id.clone())))).collect::<Vec<_>>() {
            // a whole name goes before what's left of another
            if i == 0 {
                n.here.insert(name.0, name.1);
            } else {
                n.here.entry(name.0).or_insert(name.1);
            }
        }
        for k in &CATALOG {
            for s in meant(k.name).into_iter().chain([joined(&words(k.key))]) {
                n.known.entry(s).or_insert(k.key);
            }
            if let Some(t) = technologies::in_model(m, k) {
                n.of.insert(k.key, t.id.clone());
            }
        }
        n
    }

    fn known(&self, key: &'static str) -> Found {
        self.of.get(key).map_or(Found::Known(key), |t| Found::Here(t.clone()))
    }

    pub fn find(&self, n: &Need) -> Found {
        // a protocol or a kind of page isn't what a package of that name is
        let fits = |key: &str| technologies::find(key).is_some_and(|k| !matches!(k.category, "Platform")) && !matches!(key, "http" | "rest" | "browser" | "c");
        let name = n.name.to_lowercase();
        if let Some(t) = self.here.get(&joined(&words(&n.name))) {
            return Found::Here(t.clone());
        }
        let other = OTHER_NAMES.iter().find(|(e, p, _)| {
            let p = p.to_lowercase();
            *e == n.ecosystem && p.strip_suffix('*').map_or(name == p, |p| name.starts_with(p))
        });
        if let Some((_, _, key)) = other {
            return self.known(key);
        }
        for s in n.names() {
            if let Some(t) = self.here.get(&s) {
                return Found::Here(t.clone());
            }
            if let Some(key) = self.known.get(&s).filter(|k| fits(k)) {
                return self.known(key);
            }
        }
        Found::Unknown
    }
}

/// What a file came to.
#[derive(Clone, Debug, PartialEq)]
pub struct Looked {
    pub file: String,
    pub ecosystem: Option<Ecosystem>,
    pub needs: usize,
    /// Why it couldn't be read, in plain English.
    pub problem: Option<String>,
}

/// A technology that a project uses, with the packages it's known by. Those that nothing is known of stand for themselves.
#[derive(Clone, Debug, PartialEq)]
pub struct Checked {
    pub found: Found,
    pub name: String,
    pub needs: Vec<Need>,
    pub verdict: Option<Verdict>,
}

impl Checked {
    /// Whether it's only used for building and testing.
    pub fn is_dev(&self) -> bool {
        self.needs.iter().all(|n| n.dev)
    }

    pub fn is_on_hold(&self) -> bool {
        self.verdict.as_ref().is_some_and(|v| v.ring == Ring::Hold)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Check {
    pub files: Vec<Looked>,
    /// What's on hold first, then what's decided, what's known, and what isn't.
    pub all: Vec<Checked>,
    /// Whether there was more than what's looked at.
    pub cut: bool,
}

/// Looks at files, each with its path and its text or why there's none, against the technologies of a model. `verdict` says what
/// was decided about one, by its name.
pub fn check(m: &Model, files: &[(String, Result<String, String>)], verdict: &dyn Fn(&str) -> Option<Verdict>) -> Check {
    let names = Names::new(m);
    let mut out = Check { cut: files.len() > MOST_FILES, ..Default::default() };
    let mut all: BTreeMap<(Found, String), Vec<Need>> = BTreeMap::new();
    let mut count = 0;
    for (path, text) in files.iter().take(MOST_FILES) {
        let kind = kind_of(path);
        match text.clone().and_then(|t| read(path, &t)) {
            Ok(needs) => {
                out.files.push(Looked { file: path.clone(), ecosystem: kind, needs: needs.len(), problem: None });
                // what it's written in is used as well
                let own = kind.map(|e| (names.known(e.known()), Need { name: e.name().into(), version: String::new(), dev: false, file: path.clone(), ecosystem: e }));
                for (f, n) in own.into_iter().chain(needs.into_iter().map(|n| (names.find(&n), n))) {
                    count += 1;
                    if count > MOST_NEEDS {
                        out.cut = true;
                        break;
                    }
                    let name = if f == Found::Unknown { n.name.clone() } else { String::new() };
                    all.entry((f, name)).or_default().push(n);
                }
            }
            Err(e) => out.files.push(Looked { file: path.clone(), ecosystem: kind, needs: 0, problem: Some(e) }),
        }
    }
    out.all = all.into_iter().map(|((found, name), needs)| {
        let name = match &found {
            Found::Here(t) => m.name_of(Kind::Technology, t),
            Found::Known(k) => technologies::find(k).map(|k| k.name.to_string()).unwrap_or_default(),
            Found::Unknown => name,
        };
        Checked { verdict: verdict(&name), found, name, needs }
    }).collect();
    let rank = |c: &Checked| match (&c.verdict, &c.found) {
        (Some(v), _) if v.ring == Ring::Hold => 0,
        (Some(_), _) => 1,
        (None, Found::Here(_)) => 2,
        (None, Found::Known(_)) => 3,
        _ => 4,
    };
    out.all.sort_by_cached_key(|c| (rank(c), super::plain_name(&c.name)));
    out
}

/// The commands that give an object these technologies. Those that the model doesn't have are added to it.
pub fn taken(m: &Model, object: &str, all: &[&Checked], new_id: &mut dyn FnMut() -> Id) -> Vec<Command> {
    let Some(o) = m.objects.get(object).filter(|o| !matches!(o.kind, ObjectKind::Root | ObjectKind::Group)) else { return vec![] };
    let mut has = o.technologies.clone();
    let mut out = vec![];
    for c in all {
        let id = match &c.found {
            Found::Here(t) => t.clone(),
            f => {
                let id = new_id();
                let t = match f {
                    Found::Known(k) => technologies::find(k).map(|k| k.record(id.clone())),
                    _ => None,
                };
                // a package that nobody knows is most often something to build with
                let t = t.unwrap_or_else(|| Technology { id: id.clone(), name: c.name.clone(), area: Some(Area::Frameworks), ..Default::default() });
                out.push(Command::Put { record: Record::Technology(Arc::new(t)) });
                id
            }
        };
        if !has.contains(&id) {
            has.push(id);
        }
    }
    if has != o.technologies {
        let fields = json!({ "technologies": has }).as_object().cloned().unwrap_or_default();
        out.push(Command::Patch { kind: Kind::Object, id: object.into(), fields });
    }
    out
}
