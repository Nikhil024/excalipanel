//! Kinds of connections, the radar, what a project depends on, who owns what and what's worth a look, by small models for each rule, and
//! by many that are made up.

#[path = "support/random.rs"]
mod random;
#[path = "support/scale.rs"]
#[allow(dead_code)]
mod scale;

use excalidraw_rs::architecture::findings::{Finding, Rule, Severity, best_diagram, findings};
use excalidraw_rs::architecture::manifests::{self, Found, check, taken};
use excalidraw_rs::architecture::overlay::{About, Facet, Overlay, Seen};
use excalidraw_rs::architecture::ownership::{self, Tier};
use excalidraw_rs::architecture::radar::{Area, By, Ring, Verdict, Verdicts, radar, together};
use excalidraw_rs::architecture::report::report;
use excalidraw_rs::architecture::*;
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;
use std::time::Instant;

fn put(kind: &str, v: Value) -> Command {
    Command::Put { record: serde_json::from_value(json!({ kind: v })).unwrap() }
}

fn patch(kind: Kind, id: &str, v: Value) -> Command {
    Command::Patch { kind, id: id.into(), fields: v.as_object().unwrap().clone() }
}

fn does(s: &mut Session, c: Vec<Command>) {
    s.run("Change", None, c).unwrap_or_else(|e| panic!("{e:?}"));
}

/// Objects as `kind name in parent`, and connections as `a > b`, with a name after a colon. Everything has a caption, so that only what's
/// looked for is found.
fn small(objects: &[&str], lines: &[&str]) -> Session {
    let mut s = Session::new(Project::empty("Acme", "Main"));
    let d = s.model().domains.values().next().unwrap().clone();
    let mut all = vec![];
    for o in objects {
        let (kind, rest) = o.split_once(' ').unwrap();
        let (name, parent) = rest.split_once(" in ").unwrap_or((rest, d.root.as_str()));
        all.push(put("object", json!({ "id": name.replace(' ', "_"), "name": name, "kind": kind, "parent": parent.replace(' ', "_"), "domain": d.id, "caption": "Is there" })));
    }
    for (i, l) in lines.iter().enumerate() {
        let (ends, name) = l.split_once(": ").unwrap_or((l, ""));
        let two = ends.contains(" <> ");
        let (a, b) = ends.split_once(if two { " <> " } else { " > " }).unwrap();
        all.push(put("connection", json!({ "id": format!("c{i}"), "name": name, "from": a.replace(' ', "_"), "to": b.replace(' ', "_"), "direction": if two { "both" } else { "outgoing" } })));
    }
    does(&mut s, all);
    s
}

fn found(s: &Session) -> Vec<Finding> {
    findings(s.model(), s.graph(), None)
}

fn of(s: &Session, r: Rule) -> Vec<Finding> {
    found(s).into_iter().filter(|f| f.rule == r).collect()
}

fn titles(s: &Session) -> Vec<String> {
    found(s).iter().map(|f| f.title(s.model()).plain()).collect()
}

// ------------------------------------------------------------------------------ kinds of connections

#[test]
fn what_a_connection_is_can_be_told_from_its_ends_but_is_never_set() {
    let mut s = small(
        &["actor Ann", "system Shop", "system Bank", "app Site in Shop", "app Api in Shop", "store Db in Shop", "store Jobs queue in Shop", "store News topic in Shop"],
        &["Ann > Site", "Site > Api", "Api > Db", "Api > Db: Reads prices", "Api > Db: Stores orders", "Api > Jobs queue: Asks for mails", "Api > News topic", "Site > News topic: Listens to news", "Shop > Bank"],
    );
    let is = |s: &Session, id: &str| likely(s.model(), &s.model().connections[id]).map(|r| r.id());
    let all: Vec<_> = (0..9).map(|i| is(&s, &format!("c{i}"))).collect();
    let want = ["uses", "calls", "reads-and-writes", "reads-from", "writes-to", "sends-to", "publishes-to", "consumes-from", "uses"].map(Some);
    assert_eq!(all, want);
    assert!(s.model().connections.values().all(|c| c.relation.is_none()), "it's only offered");
    // once somebody said it, nothing is offered any more
    does(&mut s, vec![patch(Kind::Connection, "c1", json!({ "relation": "depends-on" }))]);
    assert_eq!((is(&s, "c1"), s.model().connections["c1"].relation), (None, Some(Relation::DependsOn)));
    let before = s.model().clone();
    s.undo().unwrap();
    assert_eq!(s.model().connections["c1"].relation, None);
    s.redo().unwrap();
    assert_eq!(s.model(), &before);
    // a word that isn't one is refused
    assert!(s.run("Change", None, vec![patch(Kind::Connection, "c1", json!({ "relation": "likes" }))]).is_err());
}

/// Two systems side by side on a diagram, with a connection.
fn drawn() -> (Session, Arc<Diagram>) {
    let mut s = small(&["system Shop", "system Bank", "system Post"], &["Shop > Bank: Takes money", "Shop > Post"]);
    let root = s.model().domains.values().next().unwrap().root.clone();
    let place = |id: &str, x: f64| json!({ "id": format!("p-{id}"), "object": id, "x": x, "y": 0.0, "width": 240.0, "height": 150.0 });
    let edge = |id: &str, a: &str, b: &str| json!({ "id": format!("e-{id}"), "connection": id, "from": format!("p-{a}"), "to": format!("p-{b}") });
    let d = json!({ "id": "d", "name": "All", "level": "context", "scope": root,
        "placements": { "p-Shop": place("Shop", 0.0), "p-Bank": place("Bank", 600.0), "p-Post": place("Post", 1200.0) }, "edges": { "e-c0": edge("c0", "Shop", "Bank"), "e-c1": edge("c1", "Shop", "Post") } });
    does(&mut s, vec![put("diagram", d)]);
    let d = s.model().diagrams["d"].clone();
    (s, d)
}

#[test]
fn it_shows_on_the_diagram_in_the_key_and_in_filters() {
    let (mut s, d) = drawn();
    let marks = |s: &Session| view::project(s.model(), &d, &Default::default()).elements.iter().filter(|e| e.id.contains("-relation")).map(|e| e.id.clone()).collect::<Vec<_>>();
    assert!(marks(&s).is_empty());
    let bare = view::project(s.model(), &d, &Default::default());
    does(&mut s, vec![patch(Kind::Connection, "c0", json!({ "relation": "sends-to" })), patch(Kind::Connection, "c1", json!({ "relation": "calls" }))]);
    assert!(marks(&s).iter().any(|m| m == "e-c0-relation") && marks(&s).iter().any(|m| m == "e-c1-relation"));
    // nothing else on it is another
    let now = view::project(s.model(), &d, &Default::default());
    let rest: Vec<_> = now.elements.iter().filter(|e| !e.id.contains("-relation")).cloned().collect();
    assert_eq!(rest, bare.elements);
    // moving things about doesn't take the marks for something that was drawn
    assert!(view::absorb(s.model(), &d, &now, &now).commands.is_empty());
    let words: Vec<String> = view::entries(s.model(), &d, &Overlay::default()).into_iter().map(|e| e.words).collect();
    assert!(words.contains(&"Sends to".to_string()) && words.contains(&"Calls".to_string()), "{words:?}");
    let look = Overlay { focus: [Facet::new(About::Relation, "calls")].into(), ..Default::default() };
    let seen = look.on(s.model(), &d);
    assert_eq!(seen.get("p-Bank"), Some(&Seen::Dimmed));
    assert_eq!(seen.get("e-c0"), Some(&Seen::Dimmed));
    assert!(!seen.contains_key("p-Shop") && !seen.contains_key("p-Post") && !seen.contains_key("e-c1"));
    let hide = Overlay { hide: [Facet::new(About::Relation, "calls")].into(), ..Default::default() };
    assert_eq!(hide.on(s.model(), &d), [("e-c1".to_string(), Seen::Hidden)].into());
}

#[test]
fn a_diagram_and_its_pictures_can_have_the_colours_of_owners() {
    let (mut s, d) = drawn();
    let team = |id: &str, color: &str| put("team", json!({ "id": id, "name": id, "color": color }));
    does(&mut s, vec![team("a", "#e8590c"), team("b", ""), patch(Kind::Object, "Shop", json!({ "teams": ["a"] })), patch(Kind::Object, "Bank", json!({ "teams": ["a", "b"] }))]);
    let look = Overlay { by_owner: true, ..Default::default() };
    assert!(look.is_empty(), "it hides nothing");
    let shown = view::project_as(s.model(), &d, &Default::default(), &look);
    let picture = picture::picture(s.model(), &d, &Default::default(), &picture::Shown { overlay: look.clone(), ..Default::default() });
    for all in [&shown.elements, &picture.elements] {
        let color = |id: &str| all.iter().find(|e| e.id == id).map(|e| (e.stroke_color.clone(), e.background_color.clone())).unwrap();
        assert_eq!(color("p-Shop").0, "#e8590c");
        assert_eq!(color("p-Bank"), (ownership::color_of(&s.model().teams["b"]), color("p-Shop").1), "the ground is that of the first, and the line that of the second");
        assert_eq!(color("p-Post"), ("#868e96".into(), "#f1f3f5".into()));
    }
    assert!(view::absorb(s.model(), &d, &shown, &shown).commands.is_empty());
    let words = view::entries(s.model(), &d, &look);
    assert_eq!(words.iter().filter(|e| matches!(&e.swatch, view::Swatch::Chip { text, .. } if text == "a" || text == "b")).count(), 2);
}

#[test]
fn others_read_and_write_it_and_files_without_it_stay_the_same() {
    let (mut s, _) = drawn();
    let bare = s.text();
    let export = |s: &Session| Export { model: s.model(), project: "p", revision: 1, label: String::new(), scope: Scope::Landscape, redact: true, time: 0 }.run().unwrap();
    assert!(!bare.contains("relation") && !bare.contains("checks") && !bare.contains("verdict") && !bare.contains("\"area\""));
    assert_eq!(export(&s).version, 1);
    does(&mut s, vec![patch(Kind::Connection, "c0", json!({ "relation": "writes-to" }))]);
    assert!(s.text().contains("\"relation\": \"writes-to\"") && s.text().contains("\"schema\": 1"));
    let e = export(&s);
    assert_eq!(e.version, 2);
    let text = serde_json::to_string(&e).unwrap();
    // into another project, and once more without a change
    let mut n = 0;
    let mut id = || { n += 1; format!("n{n}") };
    let mut t = Session::new(Project::empty("Other", "Main"));
    let i = read_import(t.model(), "other", &text, Known::Update, &mut id, 0);
    assert!(i.issues.is_empty(), "{:?}", i.issues);
    does(&mut t, i.commands);
    assert!(t.model().connections.values().any(|c| c.relation == Some(Relation::WritesTo)));
    assert!(read_import(t.model(), "other", &text, Known::Update, &mut id, 0).is_empty());
    // as people write it by hand
    let yaml = "format: excalipanel-model\nversion: 2\nobjects:\n  - { id: a, name: A, type: system }\n  - { id: b, name: B, type: system }\nconnections:\n  - { id: x, from: a, to: b, relation: reads_from }\n";
    let i = read_import(t.model(), "other", yaml, Known::Update, &mut id, 0);
    assert!(i.issues.is_empty(), "{:?}", i.issues);
    let i = read_import(t.model(), "other", &yaml.replace("reads_from", "likes"), Known::Update, &mut id, 0);
    assert!(i.issues.iter().any(|i| i.path.starts_with("connections[0]")), "{:?}", i.issues);
    // tables, texts and what's found
    let csv = connections_csv(s.model(), s.graph(), &Scope::Landscape, true).unwrap();
    assert!(csv.lines().next().unwrap().ends_with(",relation") && csv.lines().any(|l| l.ends_with(",writes-to")));
    assert!(report(s.model(), s.graph(), &Scope::Landscape, true).unwrap().markdown().contains("Writes to"));
    let hits = search::search(s.project(), s.model(), s.graph(), "writes to", None);
    assert_eq!(hits.iter().map(|h| h.record().1.as_str()).collect::<Vec<_>>(), ["c0"]);
    let f = inventory::Filter { relation: inventory::Want::One("writes-to".into()), ..Default::default() };
    assert_eq!(inventory::count(s.model(), s.graph(), Kind::Connection, &f), 1);
    let f = inventory::Filter { relation: inventory::Want::None, ..Default::default() };
    assert_eq!(inventory::count(s.model(), s.graph(), Kind::Connection, &f), 1);
}

// ------------------------------------------------------------------------------------- the radar

fn verdict(ring: Ring, reason: &str) -> Verdict {
    Verdict { ring, reason: reason.into(), author: "Ann".into(), time: 5, extra: Default::default() }
}

fn with_technologies() -> Session {
    let mut s = small(&["system Shop", "app A in Shop", "app B in Shop", "app C in Shop", "store Db in Shop"], &["A > Db", "B > Db"]);
    let tech = |id: &str, name: &str, icon: &str| put("technology", json!({ "id": id, "name": name, "icon": icon }));
    does(&mut s, vec![
        tech("kt", "Kotlin", "kotlin"), tech("sp", "Spring Boot", "spring"), tech("pg", "PostgreSQL", "postgresql"), tech("s3", "Amazon S3", "aws-s3"), tech("own", "Our own thing", ""),
        patch(Kind::Object, "A", json!({ "technologies": ["kt", "sp"] })), patch(Kind::Object, "B", json!({ "technologies": ["kt", "sp"] })), patch(Kind::Object, "C", json!({ "technologies": ["kt"] })),
        patch(Kind::Object, "Db", json!({ "technologies": ["pg"] })), patch(Kind::Connection, "c0", json!({ "technologies": ["pg", "kt"] })), patch(Kind::Connection, "c1", json!({ "technologies": ["kt"] })),
    ]);
    s
}

#[test]
fn the_radar_goes_by_use_and_by_decision() {
    let mut s = with_technologies();
    let all = radar(s.model(), None, By::Use, &Verdicts::new());
    let at = |all: &[radar::Blip], id: &str| all.iter().find(|b| b.technology == id).map(|b| (b.area, b.ring)).unwrap();
    assert_eq!(at(&all, "kt"), (Area::Languages, Some(0)));
    assert_eq!(at(&all, "sp"), (Area::Frameworks, Some(1)));
    assert_eq!(at(&all, "pg"), (Area::Data, Some(1)));
    assert_eq!(at(&all, "s3"), (Area::Data, Some(3)));
    assert_eq!(at(&all, "own"), (Area::Infrastructure, Some(3)));
    let numbers: Vec<usize> = all.iter().map(|b| b.number).collect();
    assert_eq!(numbers, (1..=5).collect::<Vec<_>>());
    assert_eq!(together(s.model(), "kt"), [("sp".to_string(), 2), ("pg".to_string(), 1)]);
    // what was decided here goes before what the organization says
    does(&mut s, vec![patch(Kind::Technology, "sp", json!({ "verdict": verdict(Ring::Hold, "Too slow to start") })), patch(Kind::Technology, "own", json!({ "area": "frameworks" }))]);
    let shared: Verdicts = [("spring boot".to_string(), verdict(Ring::Adopt, "")), ("kotlin".to_string(), verdict(Ring::Adopt, "Everybody knows it"))].into();
    let all = radar(s.model(), None, By::Verdict, &shared);
    assert_eq!(at(&all, "sp"), (Area::Frameworks, Some(3)));
    assert_eq!(at(&all, "kt"), (Area::Languages, Some(0)));
    assert_eq!(at(&all, "own"), (Area::Frameworks, None));
    assert_eq!(all.iter().filter(|b| b.shared).count(), 1);
    // it's all in the file, and goes back
    let again = Session::read(&s.text()).unwrap();
    assert_eq!(again.model(), s.model());
    assert_eq!(s.model().technologies["sp"].verdict.as_ref().unwrap().reason, "Too slow to start");
    s.undo().unwrap();
    assert_eq!((s.model().technologies["sp"].verdict.is_none(), s.model().technologies["own"].area), (true, None));
}

// ----------------------------------------------------------------------- what a project depends on

const FILES: [(&str, &str); 11] = [
    ("web/package.json", r#"{ "dependencies": { "react": "^19", "@nestjs/core": "10.0", "pg": "8", "left-pad": "1", "vue": "3" }, "devDependencies": { "@types/react": "19", "typescript": "5" } }"#),
    ("core/Cargo.toml", "[package]\nname = 'core'\n[dependencies]\nserde = \"1\"\nkafka = { package = \"rdkafka\", version = \"0.36\" }\nown = { path = \"../own\" }\n[dependencies.rusqlite]\nversion = \"0.31\"\n[dev-dependencies]\nproptest = \"1\"\n[target.'cfg(unix)'.dependencies]\nredis = \"0.25\"\n"),
    ("go.mod", "module x\n\ngo 1.22\n\nrequire github.com/redis/go-redis/v9 v9.5.1\nrequire (\n\tgithub.com/jackc/pgx/v5 v5.5.0\n\tgolang.org/x/text v0.14.0 // indirect\n)\n"),
    ("requirements.txt", "# ours\nDjango>=4.2,<5 ; python_version > '3.8'\npsycopg2-binary==2.9\n-r other.txt\nrequests[socks]\n"),
    ("pyproject.toml", "[project]\ndependencies = [\n  \"fastapi>=0.110\",\n  'celery[redis]',\n]\n[dependency-groups]\ndev = [\"pytest\"]\n[tool.poetry.dependencies]\npython = \"^3.12\"\nflask = { version = \"3\" }\n"),
    ("pom.xml", "<project><parent><groupId>org.springframework.boot</groupId><artifactId>spring-boot-starter-parent</artifactId><version>3.2</version></parent><properties><pg>42</pg></properties><dependencies><dependency><groupId>org.postgresql</groupId><artifactId>postgresql</artifactId><version>${pg}</version></dependency><dependency><groupId>org.junit</groupId><artifactId>junit</artifactId><scope>test</scope></dependency></dependencies></project>"),
    ("app/build.gradle.kts", "plugins {\n  id(\"io.quarkus\") version \"3.8\"\n}\ndependencies {\n  implementation(\"org.apache.kafka:kafka-clients:3.7\")\n  implementation(project(\":other\"))\n  testImplementation(\"io.mockk:mockk:1.13\")\n}\n"),
    ("build.gradle", "dependencies {\n  // implementation 'a:b:1'\n  api group: 'redis.clients', name: 'jedis', version: '5'\n}\n"),
    ("Shop.csproj", "<Project Sdk=\"Microsoft.NET.Sdk.Web\"><ItemGroup><PackageReference Include=\"Npgsql.EntityFrameworkCore.PostgreSQL\" Version=\"8\"/><PackageReference Include=\"Serilog\"><Version>3</Version></PackageReference></ItemGroup></Project>"),
    ("Gemfile", "source 'https://rubygems.org'\ngem 'rails', '~> 7.1'\ngroup :development, :test do\n  gem \"rspec-rails\"\nend\ngem 'pg'\n"),
    ("composer.json", r#"{ "require": { "php": ">=8.1", "laravel/framework": "^11", "ext-json": "*", "guzzlehttp/guzzle": "^7" } }"#),
];

fn given() -> Vec<(String, Result<String, String>)> {
    FILES.iter().map(|(p, t)| (p.to_string(), Ok(t.to_string()))).collect()
}

#[test]
fn each_kind_of_file_is_read() {
    let all: HashMap<&str, Vec<String>> = FILES.iter().map(|(p, t)| {
        let l = manifests::read(p, t).unwrap_or_else(|e| panic!("{p}: {e}"));
        (*p, l.into_iter().map(|n| format!("{} {}{}", n.name, n.version, if n.dev { " dev" } else { "" }).trim().to_string()).collect())
    }).collect();
    let is = |p: &str, want: &[&str]| assert_eq!(all[p], want, "{p}");
    is("web/package.json", &["@nestjs/core 10.0", "left-pad 1", "pg 8", "react ^19", "vue 3", "typescript 5 dev"]);
    is("core/Cargo.toml", &["rdkafka 0.36", "proptest 1 dev", "redis 0.25", "rusqlite 0.31", "serde 1"]);
    is("go.mod", &["github.com/redis/go-redis/v9 v9.5.1", "github.com/jackc/pgx/v5 v5.5.0"]);
    is("requirements.txt", &["Django >=4.2,<5", "psycopg2-binary ==2.9", "requests"]);
    is("pyproject.toml", &["fastapi >=0.110", "celery", "pytest  dev", "flask 3"]);
    is("pom.xml", &["org.springframework.boot:spring-boot-starter-parent 3.2", "org.postgresql:postgresql 42", "org.junit:junit  dev"]);
    is("app/build.gradle.kts", &["io.quarkus 3.8", "org.apache.kafka:kafka-clients 3.7", "io.mockk:mockk 1.13 dev"]);
    is("build.gradle", &["redis.clients:jedis 5"]);
    is("Shop.csproj", &["Microsoft.AspNetCore.App", "Npgsql.EntityFrameworkCore.PostgreSQL 8", "Serilog 3"]);
    is("Gemfile", &["rails ~> 7.1", "rspec-rails  dev", "pg"]);
    is("composer.json", &["guzzlehttp/guzzle ^7", "laravel/framework ^11"]);
    assert!(manifests::read("README.md", "x").is_err());
    assert!(manifests::read("package.json", "{").unwrap_err().contains("JSON"));
    assert!(manifests::read("package.json", &" ".repeat(manifests::MOST_BYTES + 1)).unwrap_err().contains("larger"));
    // whatever is cut off or mixed up, nothing breaks
    for (p, t) in FILES {
        for i in (0..=t.len()).filter(|i| t.is_char_boundary(*i)) {
            let _ = manifests::read(p, &t[..i]);
            let _ = manifests::read(p, &t[i..]);
        }
        FILES.iter().for_each(|(_, other)| drop(manifests::read(p, other)));
    }
}

#[test]
fn what_a_project_depends_on_is_held_against_the_model() {
    let mut s = with_technologies();
    does(&mut s, vec![put("technology", json!({ "id": "react", "name": "React", "icon": "react" })), put("technology", json!({ "id": "pad", "name": "Left Pad" }))]);
    let on_hold = |name: &str| (name == "React").then(|| verdict(Ring::Hold, "We go on with another one"));
    let c = check(s.model(), &given(), &on_hold);
    assert!(!c.cut && c.files.len() == 11 && c.files.iter().all(|f| f.problem.is_none()), "{:?}", c.files);
    let name = |n: &str| c.all.iter().find(|x| x.name == n).unwrap_or_else(|| panic!("no {n} in {:?}", c.all.iter().map(|x| &x.name).collect::<Vec<_>>()));
    assert_eq!((c.all[0].name.as_str(), c.all[0].is_on_hold()), ("React", true), "what's on hold is first");
    assert_eq!(name("Left Pad").found, Found::Here("pad".into()));
    // drivers of six languages are all for the same database
    let pg = name("PostgreSQL");
    assert_eq!(pg.found, Found::Here("pg".into()));
    let from: BTreeSet<&str> = pg.needs.iter().map(|n| n.file.as_str()).collect();
    assert_eq!(from, ["web/package.json", "go.mod", "requirements.txt", "pom.xml", "Shop.csproj", "Gemfile"].into());
    for (n, key) in [("Apache Kafka", "kafka"), ("Redis", "redis"), ("Django", "django"), ("FastAPI", "fastapi"), ("Laravel", "laravel"), ("Ruby on Rails", "rails"), ("Quarkus", "quarkus"), ("NestJS", "nestjs"), ("SQLite", "sqlite"), ("ASP.NET Core", "aspnet"), ("Vue.js", "vue"), ("Rust", "rust"), ("Go", "go")] {
        assert_eq!(name(n).found, Found::Known(key));
    }
    assert_eq!(name("Spring Boot").found, Found::Here("sp".into()));
    assert_eq!(name("serde").found, Found::Unknown);
    assert!(name("proptest").is_dev() && !name("serde").is_dev());
    // what isn't there yet is added along with it
    let pick: Vec<_> = ["Apache Kafka", "PostgreSQL", "serde"].map(name).into();
    let mut n = 0;
    let commands = taken(s.model(), "C", &pick, &mut || { n += 1; format!("new{n}") });
    does(&mut s, commands);
    let names: Vec<String> = s.model().objects["C"].technologies.iter().map(|t| s.model().name_of(Kind::Technology, t)).collect();
    assert_eq!(names, ["Kotlin", "Apache Kafka", "PostgreSQL", "serde"]);
    assert!(taken(s.model(), "C", &[name("PostgreSQL")], &mut Id::new).is_empty(), "it has it already");
    s.undo().unwrap();
    assert_eq!(s.model().technologies.len(), 7, "one step for all of it");
    // files that can't be read are told of, and too many are left out
    let mut many: Vec<_> = (0..manifests::MOST_FILES + 5).map(|i| (format!("{i}/package.json"), Ok("{}".to_string()))).collect();
    many[0].1 = Err("nobody may read it".into());
    let c = check(s.model(), &many, &|_| None);
    assert!(c.cut && c.files.len() == manifests::MOST_FILES && c.files[0].problem.as_deref() == Some("nobody may read it"));
    let own = check(&Model::default(), &[], &|_| None);
    assert!(own.all.is_empty() && own.files.is_empty());
}

// ----------------------------------------------------------------------------------- who owns what

fn owned() -> Session {
    let mut s = small(
        &["actor Ann", "system Shop", "system Stock", "system Bank", "app Site in Shop", "app Api in Shop", "store Db in Shop", "component Cart in Api", "app Scanner in Stock", "app Till in Bank"],
        &["Ann > Site", "Site > Api", "Api > Db", "Api > Scanner", "Site > Scanner", "Api > Till", "Scanner <> Db"],
    );
    let team = |id: &str| put("team", json!({ "id": id, "name": format!("Team {id}"), "color": "#1971c2" }));
    does(&mut s, vec![
        team("web"), team("core"), team("idle"), patch(Kind::Object, "Bank", json!({ "external": true })), patch(Kind::Object, "Shop", json!({ "teams": ["web"] })),
        patch(Kind::Object, "Api", json!({ "teams": ["core"] })), patch(Kind::Object, "Db", json!({ "teams": ["core", "web"] })),
    ]);
    s
}

#[test]
fn the_map_says_who_owns_what_and_what_lies_between() {
    let mut s = owned();
    let m = ownership::map(s.model(), None, false);
    let share = |t: Tier| { let x = m.shares[&t]; (x.own, x.within, x.all) };
    // the bank is others', and people aren't counted
    assert_eq!((share(Tier::Systems), share(Tier::Apps), share(Tier::Components)), ((1, 0, 2), (2, 1, 4), (0, 1, 1)));
    assert_eq!((m.share().of_hundred(false), m.share().of_hundred(true)), (3 * 100 / 7, 5 * 100 / 7));
    let names: Vec<(&str, usize, usize)> = m.teams.iter().map(|t| (t.name.as_str(), t.own.len(), t.within.len())).collect();
    assert_eq!(names, [("Team core", 2, 1), ("Team web", 2, 1), ("Team idle", 0, 0), ("", 2, 0)]);
    // from the website to the API, and from what nobody owns to both. What both own lies between nobody, and what's outside isn't counted
    let between: Vec<([usize; 2], Vec<&str>)> = m.between.iter().map(|b| (b.ends, b.connections.iter().map(|c| c.as_str()).collect())).collect();
    assert_eq!(between, [([0, 1], vec!["c1"]), ([0, 3], vec!["c3", "c6"]), ([1, 3], vec!["c4", "c6"])]);
    assert_eq!(ownership::teams_of(s.model(), "c1").len(), 2);
    let whole = ownership::map(s.model(), None, true);
    assert!(whole.teams.iter().zip(&m.teams).all(|(a, b)| a.count(true) == b.own.len() + b.within.len()));
    // once somebody owns the rest, nothing is left over
    does(&mut s, vec![patch(Kind::Object, "Stock", json!({ "teams": ["idle"] }))]);
    let m = ownership::map(s.model(), None, false);
    assert!(m.teams.iter().all(|t| t.team.is_some()) && m.share().of_hundred(true) == 100);
    let none = ownership::map(&Model::default(), None, false);
    assert!(none.teams.is_empty() && none.between.is_empty() && none.share().of_hundred(false) == 100);
}

// ---------------------------------------------------------------------------------------- findings

#[test]
fn nothing_is_found_where_nothing_is() {
    assert!(findings(&Model::default(), &Graph::new(&Model::default()), None).is_empty());
    assert!(found(&small(&[], &[])).is_empty());
    let s = small(&["actor Ann", "system Shop", "app Site in Shop", "store Db in Shop"], &["Ann > Site", "Site > Db"]);
    assert_eq!(titles(&s), Vec::<String>::new());
}

#[test]
fn rings_are_found_and_shown_the_shortest_way() {
    let s = small(&["system S", "app A in S", "app B in S", "app C in S", "app D in S"], &["A > B", "B > C", "C > D", "D > A", "C > A"]);
    let l = of(&s, Rule::Ring);
    assert_eq!(l.len(), 1);
    assert_eq!((l[0].objects.clone(), l[0].severity), (vec!["A".to_string(), "B".into(), "C".into()], Severity::High));
    assert_eq!(l[0].connections, ["c0", "c1", "c4"]);
    assert!(l[0].why.plain().ends_with("here: 4."), "all four need each other: {}", l[0].why.plain());
    assert_eq!(l[0].title(s.model()).plain(), "In a ring: A > B > C > A");
    // one connection that goes both ways is no ring, and neither are several in a row. Three of them around are one
    assert!(of(&small(&["system S", "app A in S", "app B in S", "app C in S"], &["A <> B", "B <> C"]), Rule::Ring).is_empty());
    assert_eq!(of(&small(&["system S", "app A in S", "app B in S", "app C in S"], &["A <> B", "B <> C", "C <> A"]), Rule::Ring)[0].count, 3);
    assert_eq!(of(&small(&["system S", "app A in S", "app B in S"], &["A <> B", "A > B"]), Rule::Ring)[0].count, 2);
    // two rings that have nothing to do with each other
    assert_eq!(of(&small(&["system S", "app A in S", "app B in S", "app C in S", "app D in S"], &["A > B", "B > A", "C > D", "D > C", "A > C"]), Rule::Ring).len(), 2);
}

#[test]
fn a_ring_is_less_severe_where_it_hangs_less() {
    // two systems need each other, but by different parts
    let s = small(&["system X", "system Y", "app A in X", "app B in X", "app C in Y", "app D in Y"], &["A > C", "D > B"]);
    let l = of(&s, Rule::Ring);
    assert_eq!((l[0].objects.clone(), l[0].severity), (vec!["X".to_string(), "Y".into()], Severity::Medium));
    // the same part asks and is asked
    let s = small(&["system X", "system Y", "app A in X", "app C in Y"], &["A > C", "C > A"]);
    assert_eq!(of(&s, Rule::Ring)[0].severity, Severity::High);
    // one of them doesn't wait
    let mut s = small(&["system X", "system Y"], &["X > Y", "Y > X"]);
    does(&mut s, vec![patch(Kind::Connection, "c1", json!({ "relation": "sends-to" }))]);
    assert_eq!(of(&s, Rule::Ring)[0].severity, Severity::Medium);
    let s = small(&["system S", "app A in S", "component P in A", "component Q in A"], &["P > Q", "Q > P"]);
    assert_eq!(of(&s, Rule::Ring)[0].severity, Severity::Medium);
    // people don't count, and neither does what's gone
    assert!(of(&small(&["actor Ann", "system X"], &["Ann > X", "X > Ann"]), Rule::Ring).is_empty());
    let mut s = small(&["system X", "system Y"], &["X > Y", "Y > X"]);
    does(&mut s, vec![patch(Kind::Connection, "c1", json!({ "status": "removed" }))]);
    assert!(of(&s, Rule::Ring).is_empty());
}

#[test]
fn single_points_and_too_many_connections_are_counted() {
    let names: Vec<String> = (0..10).map(|i| format!("system S{i}")).collect();
    let mut all: Vec<&str> = names.iter().map(String::as_str).collect();
    all.extend(["system Hub", "store Db in Hub"]);
    let lines: Vec<String> = (0..10).map(|i| format!("S{i} > Db")).collect();
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    // four aren't enough, five are, and ten are twice as many
    assert!(of(&small(&all, &lines[..4]), Rule::SinglePoint).is_empty());
    let s = small(&all, &lines[..5]);
    let l = of(&s, Rule::SinglePoint);
    assert_eq!((l.len(), l[0].objects[0].as_str(), l[0].count, l[0].severity, l[0].connections.len()), (1, "Db", 5, Severity::Medium, 5), "only what's meant, and not the system it's in as well");
    let mut s = small(&all, &lines);
    assert_eq!(of(&s, Rule::SinglePoint)[0].severity, Severity::High);
    assert!(of(&s, Rule::ManyIn).is_empty(), "the same isn't told of twice");
    // it runs twice, so one can fail
    does(&mut s, vec![
        put("environment", json!({ "id": "live", "name": "Live" })), put("object", json!({ "id": "n", "name": "Node", "kind": "node", "parent": "live", "domain": "live", "count": 2 })),
        put("object", json!({ "id": "i", "name": "Db", "kind": "instance", "of": "Db", "parent": "n", "domain": "live" })),
    ]);
    let l = of(&s, Rule::SinglePoint);
    assert_eq!((l[0].severity, l[0].why.plain()), (Severity::Low, "It runs 2 times in Live, so one of them can fail.".into()));
    // another limit, and none at all
    let here = s.model().landscape.id.clone();
    does(&mut s, vec![patch(Kind::Landscape, &here, json!({ "checks": { "limits": { "single-point": 11 } } }))]);
    assert_eq!((of(&s, Rule::SinglePoint).len(), of(&s, Rule::ManyIn)[0].count), (0, 10));
    does(&mut s, vec![patch(Kind::Landscape, &here, json!({ "checks": { "limits": { "single-point": 0, "many-in": 0 } } }))]);
    assert_eq!((of(&s, Rule::SinglePoint).len(), of(&s, Rule::ManyIn).len()), (0, 0));
    does(&mut s, vec![patch(Kind::Landscape, &here, json!({ "checks": { "limits": { "single-point": null, "many-in": null } } }))]);
    assert!(!serde_json::to_string(s.model()).unwrap().contains("checks"), "nothing is left of it");
    // out, and in all
    let out: Vec<String> = (0..8).map(|i| format!("Hub > S{i}")).collect();
    let l = of(&small(&all, &out.iter().map(String::as_str).collect::<Vec<_>>()), Rule::ManyOut);
    assert_eq!((l[0].count, l[0].severity), (8, Severity::Medium));
    let mixed: Vec<String> = (0..10).map(|i| format!("Hub > S{i}")).take(7).chain((0..5).map(|i| format!("S{} > Hub: b", i % 4))).collect();
    let l = of(&small(&all, &mixed.iter().map(String::as_str).collect::<Vec<_>>()), Rule::ManyInAll);
    assert_eq!((l.len(), l[0].count), (1, 12));
}

#[test]
fn stores_are_looked_at_from_outside_and_by_who_writes() {
    let mut s = small(&["system Shop", "system Bank", "system Stock", "store Db in Shop", "app Api in Shop", "store Files in Shop"], &["Bank > Db", "Bank > Files", "Api > Db", "Stock > Db"]);
    assert!(of(&s, Rule::OutsideAtData).is_empty());
    does(&mut s, vec![patch(Kind::Object, "Bank", json!({ "external": true })), patch(Kind::Object, "Files", json!({ "subtype": "file-storage" }))]);
    let l = of(&s, Rule::OutsideAtData);
    assert_eq!((l.len(), l[0].objects.clone(), l[0].severity), (1, vec!["Db".to_string(), "Bank".into()], Severity::High), "files are there to be shared");
    // nobody said who writes, so it's only maybe
    let l = of(&s, Rule::SharedStore);
    assert_eq!((l.len(), l[0].count, l[0].severity), (1, 3, Severity::Low));
    does(&mut s, vec![patch(Kind::Connection, "c0", json!({ "relation": "reads-from" })), patch(Kind::Connection, "c2", json!({ "relation": "writes-to" })), patch(Kind::Connection, "c3", json!({ "relation": "reads-and-writes" }))]);
    let l = of(&s, Rule::SharedStore);
    assert_eq!((l[0].objects.clone(), l[0].severity), (vec!["Db".to_string(), "Shop".into(), "Stock".into()], Severity::Medium));
    does(&mut s, vec![patch(Kind::Connection, "c3", json!({ "relation": "reads-from" }))]);
    assert!(of(&s, Rule::SharedStore).is_empty());
}

#[test]
fn what_goes_and_is_needed_what_is_alone_and_what_nobody_describes() {
    let mut s = small(&["system Shop", "app Old in Shop", "app New in Shop", "app Odd in Shop", "system Quiet", "app In in Quiet"], &["New > Old", "Shop > Quiet"]);
    assert_eq!(titles(&s), ["Odd isn't connected with anything"], "what's by itself in something isn't told of, as that stands for it");
    does(&mut s, vec![patch(Kind::Object, "Old", json!({ "status": "deprecated" }))]);
    let l = of(&s, Rule::StillNeeded);
    assert_eq!((l[0].objects.clone(), l[0].severity), (vec!["Old".to_string(), "New".into()], Severity::Medium));
    does(&mut s, vec![patch(Kind::Object, "Old", json!({ "status": "removed" }))]);
    let l = of(&s, Rule::StillNeeded);
    assert_eq!((l[0].severity, l[0].title(s.model()).plain()), (Severity::High, "Old is removed, but still needed by “New”".into()));
    does(&mut s, vec![patch(Kind::Object, "New", json!({ "status": "deprecated" }))]);
    assert!(of(&s, Rule::StillNeeded).is_empty(), "both go");
    // how far down it's looked for descriptions
    does(&mut s, vec![patch(Kind::Object, "Odd", json!({ "caption": "" })), patch(Kind::Object, "Quiet", json!({ "caption": " " }))]);
    assert_eq!(of(&s, Rule::NoDescription).len(), 2);
    let l = s.model().landscape.id.clone();
    does(&mut s, vec![patch(Kind::Landscape, &l, json!({ "checks": { "limits": { "no-description": 1 } } }))]);
    assert_eq!(of(&s, Rule::NoDescription).len(), 1);
}

#[test]
fn names_that_are_almost_the_same_are_told_from_those_that_are_meant_to_be() {
    let alike = |names: &[&str]| {
        let l: Vec<String> = std::iter::once("system S".to_string()).chain(names.iter().map(|n| format!("app {n} in S"))).collect();
        let s = small(&l.iter().map(String::as_str).collect::<Vec<_>>(), &[]);
        of(&s, Rule::AlmostTheSame).iter().map(|f| f.objects.len()).collect::<Vec<_>>()
    };
    assert_eq!(alike(&["Order-Service", "Order Service"]), [2]);
    assert_eq!(alike(&["Payments", "Paymnets"]), [2]);
    assert_eq!(alike(&["Payments", "Paymets"]), [2]);
    assert_eq!(alike(&["Catalogue", "Catalogus"]), [2]);
    // numbers, plurals, single letters at the end, first letters and short names are on purpose
    for l in [["Worker 1", "Worker 2"], ["Order list", "Order lists"], ["Zone east A", "Zone east B"], ["Billing", "Filling"], ["Cart", "Card"], ["Orders", "Reports"]] {
        assert_eq!(alike(&l), [0; 0], "{l:?}");
    }
    // the same name in two systems, and something in what has nearly its name
    let mut s = small(&["system Shopping", "system Stocks", "store Database in Shopping", "app Shoping in Shopping"], &["Shopping > Stocks"]);
    let domain = s.model().objects["Stocks"].domain.clone();
    does(&mut s, vec![put("object", json!({ "id": "other", "name": "Database", "kind": "store", "parent": "Stocks", "domain": domain }))]);
    assert!(of(&s, Rule::AlmostTheSame).is_empty());
}

#[test]
fn one_can_be_left_as_it_is_until_it_is_another() {
    let mut s = small(&["system X", "system Y", "system Z"], &["X > Y", "Y > X"]);
    let f = of(&s, Rule::Ring).remove(0);
    let l = s.model().landscape.id.clone();
    let note = json!({ "left": { "reason": "They're one thing in all but name", "author": "Ann", "time": 7 }, "about": f.about });
    does(&mut s, vec![put("team", json!({ "id": "t", "name": "Core" })), patch(Kind::Landscape, &l, json!({ "checks": { "notes": { f.key.clone(): note } } }))]);
    let left = |s: &Session| of(s, Rule::Ring)[0].left.clone().map(|l| l.reason);
    assert_eq!(left(&s).as_deref(), Some("They're one thing in all but name"));
    // a team looks after it
    does(&mut s, vec![patch(Kind::Landscape, &l, json!({ "checks": { "notes": { f.key.clone(): { "team": "t" } } } }))]);
    assert_eq!(of(&s, Rule::Ring)[0].team.as_deref(), Some("t"));
    // it's in the file, and in a copy with other ids
    let again = Session::read(&s.text()).unwrap();
    assert!(left(&again).is_some());
    let mut n = 0;
    let mut id = || { n += 1; format!("{:x}", 0xabcdefu64.wrapping_mul(n * 7919)) };
    let copy = Session::new(s.project().duplicate("Copy", &mut id, 9));
    let l2 = of(&copy, Rule::Ring);
    assert!(l2[0].left.is_some() && l2[0].team.is_some(), "{:?}", copy.model().landscape.checks);
    // told in a report, apart from the others
    let mut r = report(s.model(), s.graph(), &Scope::Landscape, true).unwrap();
    assert!(!r.markdown().contains("Findings"));
    r.add_findings(s.model(), s.graph(), &Scope::Landscape);
    let text = r.markdown();
    assert!(text.contains("# Findings") && text.contains("Left as they are") && text.contains("one thing in all but name") && text.contains("Z isn't connected with anything"), "{text}");
    assert!(r.html(s.model(), &Default::default()).contains("Left as they are"));
    // with one more in it, it's to be looked at again
    does(&mut s, vec![put("connection", json!({ "id": "more", "from": "Y", "to": "X", "name": "Asks too" }))]);
    assert_eq!(left(&s), None);
    assert_eq!(of(&s, Rule::Ring)[0].team.as_deref(), Some("t"), "whose it is stays");
    s.undo().unwrap();
    assert!(left(&s).is_some());
    s.undo().unwrap();
    s.undo().unwrap();
    assert!(left(&s).is_none());
}

#[test]
fn notes_and_limits_of_two_people_go_together() {
    let mut s = small(&["system X", "system Y"], &["X > Y"]);
    let l = s.model().landscape.id.clone();
    does(&mut s, vec![patch(Kind::Landscape, &l, json!({ "checks": { "limits": { "many-in": 6 } } }))]);
    let base = s.model().clone();
    let with = |v: Value| {
        let c = [patch(Kind::Landscape, &l, json!({ "checks": v }))];
        tried(&base, &c, 1).unwrap()
    };
    let a = with(json!({ "limits": { "single-point": 7 }, "notes": { "alone:X": { "left": { "reason": "New" } } } }));
    let b = with(json!({ "limits": { "many-out": 9 }, "notes": { "alone:X": { "team": "t" }, "alone:Y": { "left": { "reason": "Old" } } } }));
    let merged = |a: &Model, b: &Model| {
        let d = Draft { id: "d".into(), name: "D".into(), description: String::new(), author: String::new(), status: DraftStatus::InProgress, base_revision: 1, base: Arc::new(base.clone()), revision: 2, model: a.clone(), contributors: vec![], created: 0, updated: 0, extra: Default::default() };
        merge::merge(&d, b, &Default::default())
    };
    let m = merged(&a, &b);
    assert!(m.is_ready(), "{:?}", m.conflicts);
    let c = &m.model.landscape.checks;
    assert_eq!(c.limits.len(), 3);
    assert_eq!((c.notes.len(), c.notes["alone:X"].team.is_some(), c.notes["alone:X"].left.is_some()), (2, true, true));
    // the same limit by both is for somebody to decide
    let m = merged(&with(json!({ "limits": { "many-in": 7 } })), &with(json!({ "limits": { "many-in": 8 } })));
    assert_eq!(m.conflicts.iter().map(|c| c.at.field.as_str()).collect::<Vec<_>>(), ["checks.limits.many-in"]);
    // and what was done is told one by one
    let told = history::told(&base, &a, &history::diff(&base, &a));
    let fields: Vec<&str> = told.iter().map(|t| t.field.as_str()).collect();
    assert_eq!(fields, ["checks.limits.single-point", "checks.notes.alone:X"]);
}

#[test]
fn the_diagram_that_shows_most_is_the_one_to_go_to() {
    let (mut s, _) = drawn();
    does(&mut s, vec![put("connection", json!({ "id": "back", "from": "Bank", "to": "Shop" }))]);
    let f = of(&s, Rule::Ring).remove(0);
    assert_eq!(best_diagram(s.model(), s.graph(), &f).as_deref(), Some("d"));
    let s = small(&["system X", "system Y"], &["X > Y", "Y > X"]);
    assert_eq!(best_diagram(s.model(), s.graph(), &of(&s, Rule::Ring)[0]), None);
}

/// Whether a finding says what's so in the model, looked at in another way than the rule does it.
fn is_true(m: &Model, g: &Graph, f: &Finding) {
    let exists = |id: &Id| m.objects.contains_key(id);
    assert!(f.objects.iter().all(exists) && f.connections.iter().all(|c| m.connections.contains_key(c)), "{f:?}");
    assert!(!f.title(m).plain().contains('{') && !f.why.plain().contains('{') && !f.advice().plain().contains('{'), "{f:?}");
    match f.rule {
        Rule::Ring => {
            assert!(f.objects.len() > 1 && f.objects.iter().collect::<BTreeSet<_>>().len() == f.objects.len());
            let mut used = BTreeSet::new();
            for (i, a) in f.objects.iter().enumerate() {
                let b = &f.objects[(i + 1) % f.objects.len()];
                let leads = |c: &&Id| {
                    let c = &m.connections[*c];
                    let along = m.is_within(&c.from, a) && m.is_within(&c.to, b) && c.direction != Direction::None;
                    along || c.direction == Direction::Both && m.is_within(&c.to, a) && m.is_within(&c.from, b)
                };
                let c = f.connections.iter().filter(leads).cloned().collect::<Vec<_>>();
                assert!(!c.is_empty(), "nothing leads from {a} to {b}: {f:?}");
                used.extend(c);
            }
            assert!(used.len() >= f.objects.len().min(2), "there and back by the same: {f:?}");
        }
        Rule::SinglePoint => {
            assert!(f.count >= f.limit as usize && f.objects.len() == f.count + 1);
            let inside: BTreeSet<Id> = g.with_inside(&f.objects[0]).into_iter().collect();
            let needs = |who: &Id| reach(m, g, who, true).keys().any(|o| inside.contains(o));
            assert!(f.objects[1..].iter().all(needs), "{f:?}");
        }
        Rule::ManyIn | Rule::ManyOut | Rule::ManyInAll => assert!(f.count >= f.limit as usize && f.connections.len() == f.count),
        Rule::Alone => {
            let inside: BTreeSet<Id> = g.with_inside(&f.objects[0]).into_iter().collect();
            assert!(m.connections.values().filter(|c| c.status != Status::Removed).all(|c| inside.contains(&c.from) == inside.contains(&c.to) || [&c.from, &c.to].iter().any(|e| m.above(e).iter().chain(m.objects.get(*e)).any(|o| o.status == Status::Removed || o.kind == ObjectKind::Group))), "{f:?}");
        }
        _ => {}
    }
}

#[test]
fn whatever_is_done_to_a_model_what_is_found_is_so() {
    for seed in 1..=12u64 {
        let mut dice = random::Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
        let mut s = small(&["system S", "app A in S", "app B in S", "store D in S", "system T", "app C in T"], &["A > B", "B > D", "C > A"]);
        for i in 0..250 {
            if let Some(c) = random::anything(s.model(), &mut dice, &format!("r{i}")) {
                let _ = s.run("Something", None, vec![c]);
            }
            // more of what makes rings
            if i % 2 == 0 {
                let ids: Vec<Id> = s.model().objects.values().filter(|o| !matches!(o.kind, ObjectKind::Root | ObjectKind::Group)).map(|o| o.id.clone()).collect();
                if ids.is_empty() {
                    break;
                }
                let (a, b) = (dice.roll(ids.len()), dice.roll(ids.len()));
                let way = ["outgoing", "both", "none"][dice.roll(8).min(2)];
                let _ = s.run("Connect", None, vec![put("connection", json!({ "id": format!("k{i}"), "from": ids[a], "to": ids[b], "direction": way }))]);
            }
            if i % 25 == 0 {
                let l = found(&s);
                let keys: BTreeSet<&String> = l.iter().map(|f| &f.key).collect();
                assert_eq!(keys.len(), l.len(), "each has a key of its own");
                l.iter().for_each(|f| is_true(s.model(), s.graph(), f));
                assert_eq!(l, found(&s), "it's the same each time");
                let o = ownership::map(s.model(), None, false);
                assert!(o.shares.values().all(|x| x.own + x.within <= x.all));
            }
        }
    }
}

/// How long it takes with 5,000 objects. The numbers in the documentation are from a run of this.
#[test]
fn it_is_quick_for_large_models() {
    let p = scale::project(5000);
    println!("{} objects and {} connections", p.model.objects.len(), p.model.connections.len());
    let (m, g) = (&p.model, Graph::new(&p.model));
    let time = |what: &str, most: u128, f: &mut dyn FnMut() -> usize| {
        let mut all: Vec<_> = (0..5).map(|_| { let t = Instant::now(); let n = f(); (t.elapsed(), n) }).collect();
        all.sort();
        println!("{what}: {:.1} ms for {}", all[2].0.as_secs_f64() * 1000.0, all[2].1);
        assert!(all[0].0.as_millis() < most, "{what} took {:?}", all[0].0);
    };
    time("findings", 4000, &mut || findings(m, &g, None).len());
    time("map of owners", 2000, &mut || ownership::map(m, None, false).between.len());
    time("radar", 2000, &mut || radar(m, None, By::Use, &Verdicts::new()).len());
    // all of them in one ring, and all of them connected both ways in a row: the worst for looking for the shortest
    let ring = |both: bool| {
        let mut m = Session::new(Project::empty("A", "B")).model().clone();
        let d = m.domains.values().next().unwrap().clone();
        for i in 0..5000 {
            let o = Object { id: format!("o{i}"), name: format!("Number {i}"), kind: ObjectKind::System, parent: Some(d.root.clone()), domain: d.id.clone(), caption: "x".into(), ..Default::default() };
            m.objects.insert(o.id.clone(), Arc::new(o));
        }
        for i in 0..if both { 4999 } else { 5000 } {
            let c = Connection { id: format!("c{i}"), from: format!("o{i}"), to: format!("o{}", (i + 1) % 5000), direction: if both { Direction::Both } else { Direction::Outgoing }, ..Default::default() };
            m.connections.insert(c.id.clone(), Arc::new(c));
        }
        m
    };
    let (one, row) = (ring(false), ring(true));
    let graph = Graph::new(&one);
    time("one ring of 5,000", 4000, &mut || findings(&one, &graph, None).iter().filter(|f| f.rule == Rule::Ring).map(|f| f.count).sum());
    let graph = Graph::new(&row);
    time("5,000 in a row, both ways", 4000, &mut || findings(&row, &graph, None).iter().filter(|f| f.rule == Rule::Ring).count());
}
