//! What a review of the code, the rules and models in files found, so that it stays mended.

use excalidraw_rs::architecture::brief::{codeowners, team_handle, with_block};
use excalidraw_rs::architecture::code::{Glob, MOST_NEW, Tree, against};
use excalidraw_rs::architecture::hand::{Gone, Source as Files, alone, read};
use excalidraw_rs::architecture::rules::{self, Except, Rule, Source, check_code, check_model, told};
use excalidraw_rs::architecture::*;
use excalidraw_rs::model::new_id;
use serde_json::json;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

fn from_others(main: &str, text: &str) -> Import {
    let s = Session::new(Project::empty("Empty", "Main"));
    read_import_from(s.model(), &s.project().id, &Files { main, shelf: &alone(main, text) }, Known::Update, Gone::Keep, &mut new_id, 5)
}

fn looked(s: &Session, text: &str, gone: Gone) -> Import {
    let text = format!("excalipanel: 1\n{text}");
    read(s.model(), &Files { main: "m.yaml", shelf: &alone("m.yaml", &text) }, Known::Update, gone, &mut new_id, 5)
}

fn put(s: &mut Session, text: &str) {
    let i = looked(s, text, Gone::Keep);
    assert!(i.issues.is_empty(), "{:#?}", i.issues);
    s.run("Import", None, i.commands).unwrap();
}

fn model(text: &str) -> Session {
    let mut s = Session::new(Project::empty("Empty", "Main"));
    put(&mut s, text);
    s
}

fn quick(what: &str, most: u64, f: impl FnOnce()) {
    let begun = Instant::now();
    f();
    assert!(begun.elapsed() < Duration::from_secs(most), "{what} took {:?}", begun.elapsed());
}

// ---------------------------------------------------------------------------------- files from others

/// A server reads these with the small stack that its threads have. Where that isn't enough, all of it ends and not only the one who sent it.
#[test]
fn steps_in_each_other_do_not_end_the_program() {
    let n = 100_000;
    let text = format!("model {{ a = system 'A'\n b = system 'B'\n a -> b }}\nviews {{ dynamic view x {{ {} a -> b 'x' {} }} }}", "parallel { ".repeat(n), "} ".repeat(n));
    let i = std::thread::Builder::new().stack_size(2 << 20).spawn(move || from_others("m.c4", &text)).unwrap().join().unwrap();
    assert!(i.issues.iter().any(|i| i.message.contains("too deep")), "{:?}", i.issues);
}

#[test]
fn a_look_that_never_ends_is_an_error() {
    let i = from_others("m.c4", "model { a = system 'A' { style { color red");
    assert!(i.issues.iter().any(|i| i.message.contains("isn't closed")), "{:?}", i.issues);
}

/// A few bytes that would be gigabytes once they're written out.
#[test]
fn constants_do_not_grow_without_end() {
    let text = format!("workspace {{\n!const A \"{}\"\nmodel {{\n{}}}\n}}", "x".repeat(100_000), "p = person \"${A}\"\n".repeat(1000));
    let i = from_others("workspace.dsl", &text);
    assert!(i.issues.iter().any(|i| i.message.contains("larger than")), "{:?}", i.issues.iter().take(3).collect::<Vec<_>>());
}

#[test]
fn views_do_not_grow_without_end() {
    let people: String = (0..5000).map(|n| format!("p{n} = person \"P {n}\"\n")).collect();
    let views: String = (0..3000).map(|n| format!("systemLandscape v{n} {{\ninclude *\n}}\n")).collect();
    quick("many views", 60, || {
        let i = from_others("workspace.dsl", &format!("workspace {{\nmodel {{\n{people}}}\nviews {{\n{views}}}\n}}"));
        assert!(i.issues.iter().any(|i| i.message.contains("views")), "{:?}", i.issues.iter().take(3).collect::<Vec<_>>());
    });
    // and the same again and again in one of them
    quick("one view", 60, || {
        let i = from_others("workspace.dsl", &format!("workspace {{\nmodel {{\n{people}}}\nviews {{\nsystemLandscape v {{\ninclude {}\n}}\n}}\n}}", "* ".repeat(5000)));
        assert!(i.issues.is_empty(), "{:?}", i.issues.iter().take(3).collect::<Vec<_>>());
    });
    let people: String = (0..5000).map(|n| format!("p{n} = actor 'P {n}'\n")).collect();
    let views: String = (0..3000).map(|n| format!("view v{n} {{\ninclude *\n}}\n")).collect();
    quick("many views of LikeC4", 60, || {
        let i = from_others("m.c4", &format!("model {{\n{people}}}\nviews {{\n{views}}}\n"));
        assert!(i.issues.iter().any(|i| i.message.contains("views")), "{:?}", i.issues.iter().take(3).collect::<Vec<_>>());
    });
}

#[test]
fn many_providers_and_users_do_not_grow_without_end() {
    let one = |n: usize, what: &str| format!("---\napiVersion: backstage.io/v1alpha1\nkind: Component\nmetadata: {{ name: {what}{n} }}\nspec: {{ type: service, {what}: [x] }}\n");
    let text: String = (0..3000).map(|n| one(n, "providesApis")).chain((0..3000).map(|n| one(n, "consumesApis"))).collect();
    quick("many providers", 60, || {
        let i = from_others("catalog-info.yaml", &text);
        assert!(i.issues.iter().any(|i| i.message.contains("more than 20000")), "{:?}", i.issues.iter().take(3).collect::<Vec<_>>());
    });
}

#[test]
fn large_files_of_others_take_no_hours() {
    let n = 20_000;
    let lines = "containerInstance web\n".repeat(n);
    quick("many instances", 60, || drop(from_others("workspace.dsl", &format!("workspace {{\nmodel {{\ns = softwareSystem \"S\" {{\nweb = container \"Web\"\n}}\ndeploymentEnvironment \"Live\" {{\ndeploymentNode \"N\" {{\n{lines}}}\n}}\n}}\n}}"))));
    let things: String = (0..9000).map(|n| format!("p{n} = person \"P {n}\"\n")).collect();
    let lines: String = (0..18_000).map(|n| format!("p{} -> p{} \"Asks\"\n", n % 9000, (n * 7 + 1) % 9000)).collect();
    quick("many connections", 60, || drop(from_others("workspace.dsl", &format!("workspace {{\n!identifiers hierarchical\nmodel {{\n{things}{lines}}}\n}}"))));
    let things: String = (0..9000).map(|n| format!("s{n} = system 'S {n}' {{ a{n} = app 'A' }}\n")).collect();
    let lines: String = (0..18_000).map(|n| format!("a{} -> a{} 'Asks'\n", n % 9000, (n * 7 + 1) % 9000)).collect();
    quick("many connections of LikeC4", 60, || drop(from_others("m.c4", &format!("model {{\n{things}{lines}}}\n"))));
}

// --------------------------------------------------------------------------------------------- by hand

/// Rules are a list like any other, so a file that was cut off doesn't take them all.
#[test]
fn a_file_that_was_cut_off_takes_no_rules() {
    let one = |n: usize| format!("  Rule {n}: {{ kind: has, needs: owner }}\n");
    let mut s = model(&format!("rules:\n{}", (0..12).map(one).collect::<String>()));
    let i = looked(&s, &format!("rules:\n{}", one(0)), Gone::TakeOut);
    assert!(i.issues.iter().any(|i| i.message.contains("11 of 12")), "{:?}", i.issues);
    let i = looked(&s, &format!("rules:\n{}", one(0)), Gone::Force);
    s.run("Import", None, i.commands).unwrap();
    assert_eq!(s.model().landscape.rules.len(), 1);
    // and the same for domains, with nothing in them
    let s = model(&format!("domains: [{}]", (0..12).map(|n| format!("D{n}")).collect::<Vec<_>>().join(", ")));
    let i = looked(&s, "domains: [D0]", Gone::TakeOut);
    assert!(i.issues.iter().any(|i| i.message.contains("more than a quarter")), "{:?}", i.issues);
}

/// An address with somebody's sign-in in it, or as SSH has it, comes out as one that can be read again.
#[test]
fn repositories_come_back_whoever_signs_in_there() {
    use excalidraw_rs::architecture::hand::{Ways, write};
    let s = model("repositories:\n  a: { url: \"https://ann:hunter2@example.com/x/a.git\" }\n  b: { url: \"git@git.example.com:x/b.git\" }\nsystems: { Shop: { at: { repository: a } } }\n");
    let text = write(s.model(), Ways { ids: false, without_places: false, redact: true }).text;
    assert!(!text.contains("hunter2") && text.contains("https://example.com/x/a") && text.contains("https://git.example.com/x/b"), "{text}");
    let text = text.split_once('\n').unwrap().1;
    assert_eq!(looked(&s, text, Gone::Keep).issues, []);
    assert!(looked(&s, text, Gone::Keep).commands.is_empty(), "{:?}", looked(&s, text, Gone::Keep).commands);
    assert_eq!(model(text).model().landscape.code.repositories.len(), 2);
}

/// A list without something that's still referred to: it stays, and that's told.
#[test]
fn what_is_still_needed_is_not_taken_out() {
    let mut s = model("teams: [A, B]\nsystems: { Shop: { owner: A }, Bank: , Post: }\n");
    let i = looked(&s, "teams: [A]\nsystems: { Shop: { owner: B, uses: { Bank: Pays } } }\n", Gone::TakeOut);
    assert!(i.issues.is_empty() && i.notes.iter().filter(|n| n.message.contains("refers to it")).count() == 2, "{:?} {:?}", i.issues, i.notes);
    s.run("Import", None, i.commands).unwrap();
    let m = s.model();
    let shop = m.objects.values().find(|o| o.name == "Shop").unwrap();
    assert_eq!((m.name_of(Kind::Team, &shop.teams[0]), m.connections.len()), ("B".into(), 1));
    assert!(!m.objects.values().any(|o| o.name == "Post"));
}

#[test]
fn large_models_by_hand_take_no_minutes() {
    let tags = format!("tags:\n  T:\n{}", (0..9000).map(|n| format!("    t{n}:\n")).collect::<String>());
    let s = model(&tags);
    quick("the same tags again", 15, || assert!(looked(&s, &tags, Gone::Keep).commands.is_empty()));
    let all = |c: &str| (0..9000).map(|n| format!("{c}{n}")).collect::<Vec<_>>().join(", ");
    let text = format!("teams: [{}]\nsystems:\n  A: {{ owner: [{}], technologies: [{}] }}\n", all("T"), all("X"), all("Y"));
    quick("names that nobody knows", 15, || assert!(looked(&s, &text, Gone::Keep).issues.len() > 900));
}

#[test]
fn exceptions_that_cannot_be_read_are_told() {
    let rule = |e: &str| format!("rules:\n  R:\n    kind: file-names\n    like: x\n    except: {e}\n");
    let s = model(&rule("[{ what: legacy/**, because: Old }]"));
    let i = looked(&s, &rule("legacy/**"), Gone::Keep);
    assert!(!i.issues.is_empty(), "{:?}", i.commands);
}

// ---------------------------------------------------------------------------------------------- rules

fn checked(s: &Session, files: &[(&str, &str)]) -> rules::Outcome {
    let tree = Arc::new(Tree::new(files.iter().map(|f| f.0.to_string()).collect()));
    let of: BTreeMap<String, String> = files.iter().map(|f| (f.0.to_string(), f.1.to_string())).collect();
    check_code(s.model(), &[Source { repository: "r".into(), tree, only: None }], &|_, f| of.get(f).cloned().ok_or("can't be read"), &AtomicBool::new(false))
}

fn prints(s: &Session, o: &rules::Outcome) -> Vec<String> {
    let mut l: Vec<String> = told::items(s.model(), o, &|_| None).iter().map(|i| format!("{} {}", i.message, i.print())).collect();
    l.sort();
    l
}

/// A model that's read from files has other ids each time, and what was found is still the same.
#[test]
fn what_was_found_is_known_again() {
    let text = "\
technologies: { COBOL: { ring: hold, why: Old } }
systems:
  A: { technologies: [COBOL], uses: { B: Asks } }
  B: { uses: { C: Asks, A: Asks } }
  C: { uses: { D: Asks } }
  D: { uses: { B: Asks } }
rules:
  Nothing on hold: { kind: made-with, rings: hold }
  No rings: { kind: no-rings }
  Not like this: { kind: names, like: \"^[AB]$\", not: true }
  Never: { kind: uses, from: { name: A }, to: { name: B } }
  Owners: { kind: has, needs: owner }
";
    let once = || {
        let s = model(text);
        let o = check_model(s.model(), &Graph::new(s.model()), &Default::default());
        prints(&s, &o)
    };
    let first = once();
    assert!(first.len() > 8, "{first:#?}");
    for _ in 0..5 {
        assert_eq!(once(), first);
    }
}

/// A line more at the top of a file makes nothing new of what was found below.
#[test]
fn what_was_found_in_a_file_only_moves() {
    let s = model("rules:\n  No TODO: { kind: text, never: TODO }\n");
    let a = prints(&s, &checked(&s, &[("a.ts", "x\nTODO one\ny\nTODO two\n")]));
    let b = prints(&s, &checked(&s, &[("a.ts", "// new\nx\nTODO one\ny\nTODO two\n")]));
    assert_eq!((a.len(), &a), (2, &b));
}

/// Names of files with signs that mean something in a pattern, as some frameworks want them.
#[test]
fn a_file_is_left_as_it_is_whatever_it_is_called() {
    let mut s = model("rules:\n  No TODO: { kind: text, never: TODO }\n");
    let id = s.model().landscape.rules.keys().next().unwrap().clone();
    for f in ["pages/[id].ts", "pages/{a,b}.ts", "a,b.ts", "README.md", "a*b.ts", "back\\slash.ts", "[...all].ts"] {
        let mut r: Rule = s.model().landscape.rules[&id].clone();
        r.except = BTreeMap::from([(Glob::only(f), Except { reason: "Fine".into(), ..Default::default() })]);
        let land = s.model().landscape.id.clone();
        let v = json!({ "rules": { id.clone(): { "except": null } } });
        s.run("Clear", None, vec![Command::Patch { kind: Kind::Landscape, id: land.clone(), fields: v.as_object().unwrap().clone() }]).unwrap();
        let v = json!({ "rules": { id.clone(): { "except": r.except } } });
        s.run("Leave", None, vec![Command::Patch { kind: Kind::Landscape, id: land, fields: v.as_object().unwrap().clone() }]).unwrap();
        let other = format!("deep/{}", f.rsplit('/').next().unwrap());
        let o = checked(&s, &[(f, "TODO"), (&other, "TODO")]);
        let open: Vec<&str> = o.open().filter_map(|b| b.file.as_ref()).map(|f| f.1.as_str()).collect();
        assert_eq!(open, [other.as_str()], "{f}");
    }
}

#[test]
fn a_slash_in_front_is_the_top() {
    let g = Glob::new("/README.md").unwrap();
    assert!(g.fits("README.md") && !g.fits("docs/README.md"));
}

/// A pattern that takes long for each file holds nobody up: once it's stopped, no other file is looked at.
#[test]
fn a_look_that_takes_long_is_stopped() {
    let s = model("rules:\n  No TODO: { kind: text, never: TODO }\n");
    let (stop, read) = (AtomicBool::new(false), std::sync::atomic::AtomicUsize::new(0));
    let tree = Arc::new(Tree::new((0..50).map(|n| format!("{n}.ts")).collect()));
    check_code(s.model(), &[Source { repository: "r".into(), tree, only: None }], &|_, _| {
        read.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        Ok("x".into())
    }, &stop);
    assert_eq!(read.into_inner(), 1);
}

// ----------------------------------------------------------------------------------------- the code

/// Many folders in one app, as a program that writes files may leave them.
#[test]
fn many_folders_take_no_minutes() {
    let s = model("repositories: { shop: }\nsystems:\n  Shop: { apps: { Web: { at: web } } }\n");
    let r = s.model().landscape.code.repositories.keys().next().unwrap().clone();
    let t = Tree::new((0..40_000).flat_map(|n| [format!("web/src/part{n}/a.ts"), format!("web/src/part{n}/b.ts")]).collect());
    quick("40,000 folders", 20, || {
        let a = against(s.model(), &BTreeMap::from([(r, Arc::new(t))]));
        assert_eq!(a.new.len(), MOST_NEW);
    });
}

// ------------------------------------------------------------------------------------------ CODEOWNERS

/// What somebody wrote below a block whose last line is gone is still theirs.
#[test]
fn nothing_in_codeowners_is_lost() {
    let s = model("teams: [Orders]\nrepositories: { shop: }\nsystems: { Shop: { owner: Orders, at: src } }\n");
    let r = s.model().landscape.code.repositories.keys().next().unwrap().clone();
    let block = codeowners(s.model(), &r, "org").block;
    let begins = block.lines().next().unwrap();
    let t = with_block(&format!("/a @a\n{begins}\n/old @old\n/mine @me\n"), &block);
    assert!(t.contains("/a @a\n") && t.contains(&block) && t.contains("/mine @me\n"), "{t}");
    assert_eq!(with_block(&t, &block), t);
    // the ends of lines are left as well
    let t = with_block("/a @a\r\n/b @b\r\n", &block);
    assert!(t.starts_with("/a @a\r\n/b @b\r\n"), "{t:?}");
    assert_eq!(with_block(&t, &block), t);
}

/// Neither a path nor the name of a team makes a line of its own, and nobody is called nothing.
#[test]
fn codeowners_has_only_lines_of_its_own() {
    let mut s = model("teams: [Orders, Команда]\nrepositories: { shop: }\nsystems: { Shop: { owner: Orders, at: src }, Other: { owner: Команда, at: other } }\n");
    let m = s.model();
    let team = m.teams.values().find(|t| t.name != "Orders").unwrap().id.clone();
    let r = m.landscape.code.repositories.keys().next().unwrap().clone();
    assert_eq!(team_handle(m, &team, "org"), "", "there's no such name");
    let made = codeowners(m, &r, "org");
    assert!(!made.block.contains("/other/") && made.without_owner.len() == 1, "{}", made.block);
    let id = m.objects.values().find(|o| o.name == "Shop").unwrap().id.clone();
    // a file without an ending isn't a folder
    for (path, line) in [("deploy/Dockerfile", "/deploy/Dockerfile "), ("deploy/files", "/deploy/files/ ")] {
        let mut s = Session::new(s.project().clone());
        let v = json!({ "places": [{ "repository": r, "path": path }] });
        s.run("Place", None, vec![Command::Patch { kind: Kind::Object, id: id.clone(), fields: v.as_object().unwrap().clone() }]).unwrap();
        let b = codeowners(s.model(), &r, "org").block;
        assert!(b.contains(line), "{b}");
    }
    let v = json!({ "places": [{ "repository": r, "path": "src\n* @evil\n#" }] });
    if s.run("Place", None, vec![Command::Patch { kind: Kind::Object, id, fields: v.as_object().unwrap().clone() }]).is_ok() {
        let b = codeowners(s.model(), &r, "org").block;
        assert!(!b.contains("\n* @evil"), "{b}");
    }
}
