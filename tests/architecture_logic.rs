//! What's behind the pages of architecture projects, without the app: tables, texts, links and technologies.

use excalidraw_rs::architecture::inventory::*;
use excalidraw_rs::architecture::inventory::Row;
use excalidraw_rs::architecture::links::{self, Target, target};
use excalidraw_rs::architecture::markdown::{self, Block, Mark, Span, mark, parse, spans};
use excalidraw_rs::architecture::technologies::{self, BadPicture, CATALOG, CATEGORIES, Icon};
use excalidraw_rs::architecture::*;
use serde_json::json;
use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;

fn put(r: Record) -> Command {
    Command::Put { record: r }
}

fn object(id: &str, kind: ObjectKind, parent: &str, domain: &str) -> Object {
    Object { id: id.into(), name: id.into(), kind, parent: Some(parent.into()), domain: domain.into(), ..Default::default() }
}

fn line(id: &str, from: &str, to: &str) -> Connection {
    Connection { id: id.into(), name: id.into(), from: from.into(), to: to.into(), ..Default::default() }
}

/// Two domains, a shop with an API, a site and a queue in it, and a bank. All but Bank and Site are on Business.
fn shop() -> Session {
    use ObjectKind::*;
    let mut s = Session::new(Project::empty("Acme", "Commerce"));
    let d = s.model().domains.values().next().unwrap().clone();
    let (dom, root) = (d.id.clone(), d.root.clone());
    let mut c: Vec<Command> = domain_records("money", "money-root", "Money", 1.0).map(put).into();
    for (id, kind, parent) in [("Shop", System, &*root), ("API", App, "Shop"), ("Site", App, "Shop"), ("Queue", Store, "Shop"), ("Cart", Component, "API"), ("Ann", Actor, &root)] {
        c.push(put(Record::Object(Arc::new(object(id, kind, parent, &dom)))));
    }
    c.push(put(Record::Object(Arc::new(object("Bank", System, "money-root", "money")))));
    c.push(put(Record::Connection(Arc::new(line("Buys", "Ann", "Site")))));
    c.push(put(Record::Connection(Arc::new(Connection { via: Some("Queue".into()), ..line("Pays", "API", "Bank") }))));
    c.push(put(Record::Connection(Arc::new(line("Refunds", "API", "Bank")))));
    let mut view = Diagram { id: "business".into(), name: "Business".into(), level: Level::App, scope: "Shop".into(), ..Default::default() };
    for (i, o) in ["API", "Queue", "Ann"].into_iter().enumerate() {
        view.placements.insert(o.into(), Placement { id: o.into(), object: o.into(), x: i as f64 * 300.0, y: 0.0, width: 200.0, height: 100.0, ..Default::default() });
    }
    c.push(put(Record::Diagram(Arc::new(view))));
    s.run("Start", None, c).unwrap();
    s
}

fn names(m: &Model, rows: &[Row]) -> Vec<String> {
    rows.iter().map(|r| format!("{}{}{}", "  ".repeat(r.depth), m.name_of(Kind::Object, &r.id), if r.fits { "" } else { " (dim)" })).collect()
}

#[test]
fn objects_are_a_tree_with_what_fits() {
    let s = shop();
    let (m, g) = (s.model(), s.graph());
    let all = Filter::default();
    let open = HashSet::new();
    assert_eq!(names(m, &object_rows(m, g, &all, Sort::default(), &open)), ["Commerce", "  Ann", "  Shop", "Money", "  Bank"]);
    let commerce = Filter { domain: m.landscape.default_domain.clone(), ..Default::default() };
    assert!(commerce.is_open());
    let up = Sort { by: Column::Name, down: true };
    assert_eq!(names(m, &object_rows(m, g, &commerce, up, &open)), ["Shop", "Ann"], "one domain needs no line of its own");
    // what's found is shown with what it's in, and that can be opened for the rest
    let f = Filter { text: " api".into(), ..commerce.clone() };
    let rows = object_rows(m, g, &f, Sort::default(), &open);
    assert_eq!(names(m, &rows), ["Shop (dim)", "  API"]);
    assert_eq!((rows[0].folds, rows[1].folds), (Some(false), Some(false)));
    let open = HashSet::from(["Shop".to_string()]);
    assert_eq!(names(m, &object_rows(m, g, &f, Sort::default(), &open)), ["Shop (dim)", "  API", "  Queue (dim)", "  Site (dim)"]);
    let usage = Sort::default().clicked(Column::Usage);
    assert!(usage.down, "the most used come first");
    assert_eq!(names(m, &object_rows(m, g, &commerce, usage, &open)), ["Ann", "Shop", "  API", "  Queue", "  Site"]);
    assert_eq!(names(m, &object_rows(m, g, &commerce, usage.clicked(Column::Usage), &open)), ["Shop", "  Site", "  API", "  Queue", "Ann"]);
}

#[test]
fn connections_are_found_by_what_they_join() {
    let s = shop();
    let (m, g) = (s.model(), s.graph());
    let rows = |f: Filter| connection_rows(m, g, &f, Sort::default());
    assert_eq!(rows(Filter::default()), ["Buys", "Pays", "Refunds"], "those between the same two are apart");
    assert_eq!(rows(Filter { via: Want::One("Queue".into()), to: Some("Bank".into()), ..Default::default() }), ["Pays"]);
    assert_eq!(rows(Filter { via: Want::None, to: Some("Bank".into()), ..Default::default() }), ["Refunds"]);
    // what's inside counts too
    assert_eq!(rows(Filter { from: Some("Shop".into()), ..Default::default() }), ["Pays", "Refunds"]);
    assert_eq!(rows(Filter { within: Some("Shop".into()), ..Default::default() }).len(), 3);
    assert_eq!(rows(Filter { text: "queue".into(), ..Default::default() }), ["Pays"]);
    assert_eq!(rows(Filter { domain: Some("money".into()), ..Default::default() }), ["Pays", "Refunds"]);
    assert_eq!(rows(Filter { shown: Some(true), ..Default::default() }).len(), 0);
    let by = |by, down| connection_rows(m, g, &Filter::default(), Sort { by, down });
    assert_eq!(by(Column::To, false), ["Pays", "Refunds", "Buys"]);
    assert_eq!(by(Column::To, true), ["Buys", "Pays", "Refunds"]);
    assert_eq!(by(Column::Via, false)[0], "Pays");
}

#[test]
fn gaps_are_what_the_filter_finds() {
    let mut s = shop();
    let commerce = s.model().landscape.default_domain.clone();
    let count = |s: &Session, d: Option<&Id>, gap: Gap| gaps(s.model(), s.graph(), Kind::Object, d).iter().find(|g| g.0 == gap).unwrap().1;
    assert_eq!((count(&s, None, Gap::Description), count(&s, commerce.as_ref(), Gap::Description)), (7, 6));
    assert_eq!(count(&s, commerce.as_ref(), Gap::Diagram), 3, "Shop, Site and Cart");
    assert_eq!(count(&s, commerce.as_ref(), Gap::Inside), 3, "API, Site and Queue");
    let group = Object { name: "Front".into(), ..object("front", ObjectKind::Group, &s.model().domains[commerce.as_ref().unwrap()].root.clone(), commerce.as_ref().unwrap()) };
    s.run("Group", None, vec![put(Record::Object(Arc::new(group)))]).unwrap();
    assert_eq!(count(&s, commerce.as_ref(), Gap::Description), 6, "nothing is missing in a group");
    let mut f = Filter { domain: commerce.clone(), ..Default::default() };
    Gap::Description.set(&mut f, true);
    Gap::Diagram.set(&mut f, true);
    let rows = |s: &Session| object_rows(s.model(), s.graph(), &f, Sort::default(), &HashSet::new()).into_iter().filter(|r| r.fits).map(|r| r.id).collect::<Vec<_>>();
    assert_eq!(rows(&s), ["Shop", "Cart", "Site"]);
    let text = json!({ "description": "What people see." }).as_object().unwrap().clone();
    s.run("Write", None, vec![Command::Patch { kind: Kind::Object, id: "Site".into(), fields: text }]).unwrap();
    assert_eq!(rows(&s), ["Shop", "Cart"]);
    Gap::Diagram.set(&mut f, false);
    assert!(Gap::Description.is_in(&f) && !Gap::Diagram.is_in(&f));
    for kind in [Kind::Object, Kind::Connection] {
        for (gap, n) in gaps(s.model(), s.graph(), kind, commerce.as_ref()) {
            let mut f = Filter { domain: commerce.clone(), ..Default::default() };
            gap.set(&mut f, true);
            let found = match kind {
                Kind::Object => object_rows(s.model(), s.graph(), &f, Sort::default(), &HashSet::new()).iter().filter(|r| r.fits).count(),
                _ => connection_rows(s.model(), s.graph(), &f, Sort::default()).len(),
            };
            assert_eq!(found, n, "{kind:?} {gap:?}");
        }
    }
}

#[test]
fn flows_count_as_taking_part() {
    let mut s = shop();
    let step = |kind| Step { id: "s".into(), title: String::new(), detail: String::new(), kind, extra: Default::default() };
    let inner = step(StepKind::Message { connection: Some("Pays".into()), from: Some("API".into()), to: Some("Bank".into()), response: false });
    let path = Path_ { id: "p".into(), steps: vec![Step { id: "t".into(), ..inner }], ..Default::default() };
    let flow = Flow { id: "f".into(), name: "Buy".into(), diagram: "business".into(), steps: vec![step(StepKind::Alternate { paths: vec![path] })], ..Default::default() };
    s.run("Flow", None, vec![put(Record::Flow(Arc::new(flow)))]).unwrap();
    let f = Filter { told: Some(true), ..Default::default() };
    assert_eq!(connection_rows(s.model(), s.graph(), &f, Sort::default()), ["Pays"]);
    assert_eq!(told_in(s.model(), "API"), ["f"]);
    assert!(told_in(s.model(), "Site").is_empty());
}
use excalidraw_rs::architecture::Path as Path_;

fn known(s: &mut Session, id: &str) {
    s.run("Tech", None, vec![put(Record::Technology(Arc::new(technologies::find(id).unwrap().record(id.into()))))]).unwrap();
}

#[test]
fn uses_are_of_things_and_not_of_places() {
    let mut s = shop();
    known(&mut s, "rust");
    known(&mut s, "kafka");
    let ids = ["API".to_string(), "Site".into(), "Cart".into()];
    let c = assign(s.model(), Kind::Object, &ids, List::Technologies, "rust", true);
    s.run("Rust", None, c).unwrap();
    let c = assign(s.model(), Kind::Connection, &["Pays".into()], List::Technologies, "kafka", true);
    s.run("Kafka", None, c).unwrap();
    // one more diagram with the same one on it
    let mut d = Diagram::clone(&s.model().diagrams["business"]);
    (d.id, d.name) = ("other".into(), "Other".into());
    s.run("Other", None, vec![put(Record::Diagram(Arc::new(d)))]).unwrap();
    assert_eq!(s.graph().shown_in("API").len(), 2);
    assert_eq!(uses(s.model(), None)["rust"], Uses { objects: 3, connections: 0 });
    let list = technologies_by_use(s.model(), Some(&"money".to_string()));
    assert_eq!(list, [("kafka".to_string(), Uses { objects: 0, connections: 1 }), ("rust".to_string(), Uses::default())]);
    // one takes the place of the other
    let c = assign(s.model(), Kind::Object, &["API".into()], List::Technologies, "kafka", true);
    s.run("Both", None, c).unwrap();
    let c = replace_technology(s.model(), "rust", "kafka");
    s.run("Swap", None, c).unwrap();
    assert_eq!(s.model().objects["API"].technologies, ["kafka"]);
    assert_eq!(uses(s.model(), None).get("rust"), None);
}

#[test]
fn only_what_changes_is_written() {
    let mut s = shop();
    known(&mut s, "rust");
    let ids = ["API".to_string(), "Site".into()];
    let c = assign(s.model(), Kind::Object, &ids[..1], List::Technologies, "rust", true);
    s.run("Rust", None, c).unwrap();
    assert_eq!(assign(s.model(), Kind::Object, &ids, List::Technologies, "rust", true).len(), 1);
    assert_eq!(shared(s.model(), Kind::Object, &ids, List::Technologies), [("rust".to_string(), 1)]);
    assert!(assign(s.model(), Kind::Connection, &["Pays".into()], List::Teams, "x", true).is_empty(), "connections have no teams");
    let icon = json!({ "icon": "rust" }).as_object().unwrap().clone();
    s.run("Icon", None, vec![Command::Patch { kind: Kind::Object, id: "API".into(), fields: icon }]).unwrap();
    let c = assign(s.model(), Kind::Object, &ids, List::Technologies, "rust", false);
    s.run("No Rust", None, c).unwrap();
    assert_eq!(s.model().objects["API"].icon, None);
    let l = [("a".to_string(), 0.0), ("b".into(), 0.0), ("c".into(), 0.0)];
    assert_eq!(reorder(Kind::Tag, &l, "c", -1).len(), 2, "a is the first already");
    assert!(reorder(Kind::Tag, &l, "a", -1).is_empty() && reorder(Kind::Tag, &l, "c", 1).is_empty());
}

#[test]
fn copies_have_all_thats_inside() {
    let mut s = shop();
    let mut n = 0;
    let mut id = || {
        n += 1;
        format!("new{n}")
    };
    // the API is in the Shop already
    let (c, new) = duplicate(s.model(), s.graph(), &["Shop".into(), "API".into(), "Bank".into()], &mut id).unwrap();
    s.run("Duplicate", None, c).unwrap();
    let m = s.model();
    assert_eq!(new.len(), 2);
    assert_eq!(new.iter().map(|i| m.objects[i].name.as_str()).collect::<Vec<_>>(), ["Shop copy", "Bank copy"]);
    assert_eq!(s.graph().with_inside(&new[0]).len(), 5);
    assert_eq!(m.connections.len(), 3, "only those among what's copied would be");
    let (c, _) = duplicate(m, s.graph(), &["Shop".into()], &mut id).unwrap();
    s.run("Again", None, c).unwrap();
    assert!(s.model().objects.values().any(|o| o.name == "Shop copy 2"));
    // what's in something that's deleted isn't deleted once more
    let c = delete_all(s.model(), Kind::Object, &["Cart".into(), "Shop".into()]);
    assert_eq!(c.len(), 1);
    s.run("Delete", None, c).unwrap();
}

#[test]
fn thousands_of_rows_are_quick() {
    let mut s = shop();
    let d = s.model().landscape.default_domain.clone().unwrap();
    let root = s.model().domains[&d].root.clone();
    let mut c = vec![];
    for i in 0..5000 {
        c.push(put(Record::Object(Arc::new(object(&format!("System {i}"), ObjectKind::System, &root, &d)))));
        if i > 0 {
            c.push(put(Record::Connection(Arc::new(line(&format!("Line {i}"), &format!("System {}", i - 1), &format!("System {i}"))))));
        }
    }
    s.run("Many", None, c).unwrap();
    let t = std::time::Instant::now();
    let f = Filter { text: "9".into(), ..Default::default() };
    assert!(object_rows(s.model(), s.graph(), &f, Sort::default(), &HashSet::new()).len() > 1000);
    assert!(connection_rows(s.model(), s.graph(), &f, Sort::default()).len() > 1000);
    assert!(t.elapsed().as_secs_f64() < 2.0, "{:?}", t.elapsed());
}

// ------------------------------------------------------------------ texts

fn text(b: &Block) -> String {
    match b {
        Block::Paragraph(s) | Block::Heading(_, s) => s.iter().map(|s| s.text.as_str()).collect(),
        b => panic!("{b:?}"),
    }
}

#[test]
fn markdown_is_read() {
    let all = parse("# Title #\n\nOne\ntwo  \nthree\n\n- a\n- b\n  1. c\n  2. d\n\n> quoted\n> - in it\n\n```rust\nfn a() {}\n\n  <b>\n```\n---\nend");
    let kinds: Vec<&str> = all
        .iter()
        .map(|b| match b {
            Block::Heading(..) => "heading",
            Block::Paragraph(_) => "text",
            Block::Quote(_) => "quote",
            Block::List(..) => "list",
            Block::Code(_) => "code",
            Block::Rule => "rule",
        })
        .collect();
    assert_eq!(kinds, ["heading", "text", "list", "quote", "code", "rule", "text"]);
    assert_eq!((text(&all[0]).as_str(), text(&all[1]).as_str()), ("Title", "One two\nthree"));
    let Block::List(None, items) = &all[2] else { panic!() };
    assert_eq!(items.len(), 2);
    assert!(matches!(&items[1][..], [Block::Paragraph(_), Block::List(Some(1), l)] if l.len() == 2));
    assert!(matches!(&all[3], Block::Quote(q) if matches!(&q[..], [Block::Paragraph(_), Block::List(None, _)])));
    assert_eq!(all[4], Block::Code("fn a() {}\n\n  <b>".into()));
}

fn look(s: &str) -> Vec<(String, String)> {
    let how = |s: &Span| {
        let mut h = String::new();
        for (c, on) in [('b', s.strong), ('i', s.emphasis), ('s', s.struck), ('c', s.code)] {
            h.extend(on.then_some(c));
        }
        h + &s.link.as_ref().map(|l| format!("@{l}")).unwrap_or_default()
    };
    spans(s).iter().map(|s| (s.text.clone(), how(s))).collect()
}

#[test]
fn lines_have_emphasis_and_links() {
    let is = |s: &str, want: &[(&str, &str)]| {
        let want: Vec<(String, String)> = want.iter().map(|w| (w.0.into(), w.1.into())).collect();
        assert_eq!(look(s), want, "{s}");
    };
    is("a **b** *c* ***d*** ~~e~~ `f*g*`", &[("a ", ""), ("b", "b"), (" ", ""), ("c", "i"), (" ", ""), ("d", "bi"), (" ", ""), ("e", "s"), (" ", ""), ("f*g*", "c")]);
    is("**a *b***", &[("a ", "b"), ("b", "bi")]);
    is("snake_case_name 2 * 3 * 4 \\*not\\*", &[("snake_case_name 2 * 3 * 4 *not*", "")]);
    is("[the **docs**](https://a.b/c_(d) \"x\").", &[("the ", "@https://a.b/c_(d)"), ("docs", "b@https://a.b/c_(d)"), (".", "")]);
    is("see https://a.b/c, ok", &[("see ", ""), ("https://a.b/c", "@https://a.b/c"), (", ok", "")]);
    is("<https://a.b> <ann@a.b>", &[("https://a.b", "@https://a.b"), (" ", ""), ("ann@a.b", "@ann@a.b")]);
    // nothing is loaded, and tags are only letters
    is("![a picture](https://a.b/x.png)", &[("a picture", "@https://a.b/x.png")]);
    is("<script>alert(1)</script> <img src=x onerror=y>", &[("<script>alert(1)</script> <img src=x onerror=y>", "")]);
    is("**never ends", &[("**never ends", "")]);
    is("[a](", &[("[a](", "")]);
}

#[test]
fn odd_texts_are_no_trouble() {
    let t = std::time::Instant::now();
    for s in ["*", "**a ", "[", "[a](", "`", "<", "> ", "- ", "![", "_a", "\\", "שלום ", "#", "~~~", "1. "] {
        for n in [1, 3, 5000] {
            parse(&s.repeat(n));
            markdown::without_local_links(&s.repeat(n));
        }
    }
    let deep: String = (0..500).map(|i| format!("{}- x\n", "  ".repeat(i))).collect();
    parse(&deep);
    assert!(t.elapsed().as_secs() < 20, "{:?}", t.elapsed());
    assert_eq!(parse(""), []);
    assert_eq!(markdown::plain("# שלום *עולם*\n\n`a < b && c`"), "שלום עולם\na < b && c");
}

#[test]
fn marks_go_on_and_off() {
    let twice = |s: &str, at: std::ops::Range<usize>, m: Mark, want: &str| {
        let (one, r) = mark(s, at.clone(), m);
        assert_eq!(one, want);
        let (two, back) = mark(&one, r, m);
        assert_eq!((two.as_str(), back), (s, at), "{m:?}");
    };
    twice("a word", 2..6, Mark::Strong, "a **word**");
    twice("é word", 2..6, Mark::Emphasis, "é *word*");
    twice("a word", 2..6, Mark::Code, "a `word`");
    twice("a\nb\nc", 0..3, Mark::List, "- a\n- b\nc");
    twice("a\nb", 0..3, Mark::Numbers, "1. a\n2. b");
    assert_eq!(mark("a **b**", 4..5, Mark::Emphasis).0, "a ***b***");
    let (s, at) = mark("see docs", 4..8, Mark::Link);
    assert_eq!((s.as_str(), &s[at]), ("see [docs](https://)", "https://"));
    assert_eq!(mark("ab", 1..1, Mark::Heading), ("## ab".to_string(), 5..5));
}

// ------------------------------------------------------------------ links

#[test]
fn only_known_kinds_of_links_lead_anywhere() {
    let web = |s: &str| Target::Web(s.into());
    let file = |s: &str| Target::File(s.into());
    for (s, want) in [
        ("https://a.b/c?d#e", web("https://a.b/c?d#e")),
        ("HTTP://a.b", web("http://a.b")),
        ("a.b/c", web("https://a.b/c")),
        ("localhost:3000/x", web("https://localhost:3000/x")),
        ("ann@a.b", Target::Mail("mailto:ann@a.b".into())),
        ("mailto:ann@a.b", Target::Mail("mailto:ann@a.b".into())),
        ("/srv/a b.md", file("/srv/a b.md")),
        ("./src/main.rs", file("./src/main.rs")),
        ("src/main.rs", file("src/main.rs")),
        ("README.md", file("README.md")),
        ("C:\\docs\\a.pdf", file("C:\\docs\\a.pdf")),
        ("file:///srv/a%20b.md", file("/srv/a b.md")),
        ("file:///C:/a.txt", file("C:/a.txt")),
    ] {
        assert_eq!(target(s), want, "{s}");
    }
    let bad = [
        "", "javascript:alert(1)", "JavaScript:alert(1)", " javascript:x", "data:text/html,x", "vbscript:x", "ms-msdt:/id", "ssh://a.b", "ftp://a.b/c", "file://server/share/x",
        "\\\\server\\share", "//server/x", "https:a", "http://", "java\nscript:x", "mailto:a b@c", "just words", "file:///a%0ab",
    ];
    for s in bad {
        assert_eq!(target(s), Target::Refused, "{s}");
    }
    for p in ["a.exe", "a.SH", "x/setup.bat. ", "a.desktop", "a.txt:b.exe"] {
        assert!(links::is_program(Path::new(p)), "{p}");
    }
    assert!(!links::is_program(Path::new("a.exe/readme.md")) && !links::is_program(Path::new("Makefile")));
    assert_eq!(links::full_path("docs/a.md", Some(Path::new("/p/x.excalipanel"))).unwrap(), Path::new("/p/docs/a.md"));
    assert_eq!(links::full_path("docs/a.md", None), None);
}

#[test]
fn local_paths_arent_shared() {
    let mut s = shop();
    let l = json!([{ "id": "1", "name": "Code", "url": "/home/ann/api" }, { "id": "2", "name": "Wiki", "url": "https://a.b" }]);
    let text = "See [notes](/home/ann/n.md), [wiki](https://a.b), ![p](./p.png) and <file:///home/ann/x>.";
    let f = json!({ "links": l, "description": text }).as_object().unwrap().clone();
    s.run("Links", None, vec![Command::Patch { kind: Kind::Object, id: "Cart".into(), fields: f }]).unwrap();
    let m = links::for_sharing(s.model());
    let o = &m.objects["Cart"];
    assert_eq!(o.links.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), ["Wiki"]);
    assert_eq!(o.description, "See notes, [wiki](https://a.b), p and .");
    assert!(!serde_json::to_string(&m).unwrap().contains("/home/ann"));
    assert!(m.problems().is_empty());
    let about = markdown::about(s.model(), Kind::Object, &"Cart".into());
    assert!(about.starts_with("# Cart\n\nSee notes") && about.ends_with("- [Wiki](https://a.b)\n") && !about.contains("ann"), "{about}");
    assert_eq!(s.model().objects["Cart"].links.len(), 2, "the project keeps them");
}

// ----------------------------------------------------------- technologies

#[test]
fn the_catalog_has_no_missing_or_double_icons() {
    let (mut keys, mut names, mut icons) = (HashSet::new(), HashSet::new(), HashSet::new());
    for k in &CATALOG {
        assert!(keys.insert(k.key) && names.insert(plain_name(k.name)), "{} is there twice", k.key);
        assert!((1..=3).contains(&k.letters.chars().count()), "{}", k.key);
        assert!(icons.insert((k.letters, k.color())), "{} looks like another one", k.key);
        assert!(CATEGORIES.iter().any(|c| c.0 == k.category), "{}", k.key);
        assert!(matches!(target(k.url), Target::Web(_)) && k.url.starts_with("https://") && !k.about.is_empty(), "{}", k.key);
    }
    for vendor in ["AWS", "Azure", "Google Cloud"] {
        assert!(CATALOG.iter().filter(|k| k.category == vendor).count() >= 15, "{vendor}");
    }
    assert!(technologies::search("kubernetes").len() >= 6);
    assert_eq!(technologies::search("queues aws")[0].key, "aws-sqs");
    assert_eq!(technologies::search("rust")[0].key, "rust");
    assert_eq!(technologies::search("").len(), CATALOG.len());
}

#[test]
fn an_object_has_the_icon_that_was_chosen_or_its_first() {
    let mut s = shop();
    let files = Default::default();
    let mut o = object("x", ObjectKind::App, "Shop", "d");
    known(&mut s, "rust");
    known(&mut s, "kafka");
    let name = |s: &Session, o: &Object| technologies::shown_on(s.model(), o).map(|t| t.id.clone());
    assert_eq!(name(&s, &o), None);
    o.technologies = vec!["rust".into(), "kafka".into()];
    assert_eq!(name(&s, &o).as_deref(), Some("rust"));
    o.icon = Some("kafka".into());
    assert_eq!(name(&s, &o).as_deref(), Some("kafka"));
    o.icon = Some("gone".into());
    assert_eq!(name(&s, &o).as_deref(), Some("rust"));
    let t = |icon: &str, custom| Technology { id: "t".into(), name: "Ledger service".into(), icon: icon.into(), custom, ..Default::default() };
    assert_eq!(technologies::icon(&t("rust", false), &files), Some(Icon::Badge("Rs".into(), technologies::find("rust").unwrap().color())));
    assert!(matches!(technologies::icon(&t("", false), &files), Some(Icon::Badge(l, _)) if l == "LS"), "others get letters of their name");
    assert_eq!(technologies::icon(&t("no-file", true), &files), None);
}

#[test]
fn pictures_are_checked_and_made_small() {
    let png = |w, h| {
        let mut out = std::io::Cursor::new(vec![]);
        image::RgbaImage::from_pixel(w, h, image::Rgba([200, 10, 10, 255])).write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    };
    let f = technologies::picture(&png(1000, 500)).unwrap();
    let i = image::load_from_memory(&f.bytes().unwrap()).unwrap();
    assert_eq!((f.mime_type.as_str(), i.width(), i.height()), ("image/png", 256, 256));
    let i = technologies::picture(&png(20, 30)).unwrap();
    assert_eq!(image::load_from_memory(&i.bytes().unwrap()).unwrap().width(), 30, "small ones aren't made larger, but all are square");
    let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><script>alert(1)</script><rect width="40" height="40" fill="#0a0"/></svg>"##;
    let f = technologies::picture(svg).unwrap();
    assert_eq!(f.mime_type, "image/png", "nothing of it is left but what it looks like");
    assert!(matches!(technologies::picture(b"MZ not a picture"), Err(BadPicture::Unreadable)));
    assert!(matches!(technologies::picture(&png(20, 30)[..40]), Err(BadPicture::Unreadable)));
    assert!(matches!(technologies::picture(&png(4100, 2)), Err(BadPicture::TooLarge)));
    assert!(matches!(technologies::picture(&vec![0; 5 << 20]), Err(BadPicture::TooHeavy)));
}
