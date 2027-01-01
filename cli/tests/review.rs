//! What a review of the program for the command line found, so that it stays mended.

use excalipanel_cli::{Around, Said, run};
use excalidraw_rs::architecture::{Project, Session};
use std::path::{Path, PathBuf};

fn folder(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("review-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    for (f, t) in files {
        let p = d.join(f);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, t).unwrap();
    }
    d
}

fn at(here: &Path, args: &[&str]) -> Said {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    run(&args, &Around { env: &|_| None, here, color: false })
}

const GIT: (&str, &str) = (".git/HEAD", "ref: refs/heads/main\n");
const MODEL: &str = "excalipanel: 1\nteams: [Orders]\nrepositories: { shop: }\nsystems: { Shop: { owner: Orders, at: src } }\nrules:\n  No TODO: { kind: text, never: TODO, severity: high }\n";

/// Git writes names with anything but plain letters in quotes. A build that's told so mustn't look past these files.
#[test]
fn names_as_git_writes_them_are_known() {
    let d = folder("quoted", &[GIT, ("excalipanel.yaml", MODEL), ("src/prüfung.ts", "TODO\n"), ("src/a\"b.ts", "TODO\n")]);
    for (name, file) in [(r#""src/pr\303\274fung.ts""#, "prüfung"), (r#""src/a\"b.ts""#, "a\"b")] {
        let s = at(&d, &["check", "--rules", "--changed", name]);
        assert!(s.code == 5 && s.out.contains(file), "{name}: {} {}{}", s.code, s.out, s.err);
    }
}

/// So much of the model in the code can't be said if nobody could look.
#[test]
fn a_number_that_is_wanted_and_not_known_is_too_low() {
    let d = folder("least", &[GIT, ("excalipanel.yaml", "excalipanel: 1\nrepositories: { shop: , bank: }\nsystems: { Shop: { at: { repository: shop, path: src } } }\n"), ("src/a.ts", "")]);
    let s = at(&d, &["check", "--least", "80"]);
    assert_eq!(s.code, 5, "{}{}", s.out, s.err);
    assert_eq!(at(&d, &["check"]).code, 0);
    assert_eq!(at(&d, &["check", "--least", "80", "--repository", "shop"]).code, 0);
    assert_eq!(at(&d, &["check", "--rules", "--least", "80"]).code, 1, "the two don't go together");
}

/// A rule that nobody can look at isn't kept, so a build doesn't pass by it.
#[test]
fn a_rule_that_cannot_be_told_does_not_pass() {
    use excalidraw_rs::architecture::findings::Severity;
    use excalidraw_rs::architecture::rules::{Rule, What};
    let mut p = Project::empty("Shop", "Main");
    std::sync::Arc::make_mut(&mut p.model.landscape).rules.insert("r".into(), Rule::new("Names", Severity::High, What::Names { of: Default::default(), like: "[".into(), not: false }));
    let d = folder("unclear", &[GIT, ("shop.excalipanel", &p.to_file()), ("src/a.ts", "")]);
    let s = at(&d, &["check", "--rules"]);
    assert!(s.code == 5 && s.out.contains("can't be told"), "{} {}{}", s.code, s.out, s.err);
    assert_eq!(at(&d, &["check", "--rules", "--fail-on", "never"]).code, 0);
}

/// A link in a repository of somebody else mustn't have something written elsewhere.
#[cfg(unix)]
#[test]
fn nothing_is_written_through_a_link() {
    let out = folder("outside", &[("theirs", "mine\n")]);
    let d = folder("links", &[GIT, ("excalipanel.yaml", MODEL), ("src/a.ts", "")]);
    std::os::unix::fs::symlink(out.join("theirs"), d.join("CODEOWNERS")).unwrap();
    let s = at(&d, &["codeowners", "--write"]);
    assert_eq!(std::fs::read_to_string(out.join("theirs")).unwrap(), "mine\n");
    assert_eq!(s.code, 2, "{}{}", s.out, s.err);
    // and neither in a folder that's a link
    std::fs::remove_file(d.join("CODEOWNERS")).unwrap();
    std::os::unix::fs::symlink(&out, d.join(".github")).unwrap();
    let s = at(&d, &["codeowners", "--write"]);
    assert!(s.code == 2 && !out.join("CODEOWNERS").exists(), "{}{}", s.out, s.err);
}

/// A project from elsewhere can have anything in it. What a terminal or a build would obey isn't written as it is.
#[test]
fn nothing_in_a_project_speaks_to_the_terminal() {
    let mut p = Project::empty("Shop", "Main");
    let i = excalidraw_rs::architecture::read_import(&p.model, &p.id, "excalipanel: 1\nteams: [Orders]\nrepositories: { shop: }\nsystems: { Shop: { owner: Orders, at: src, description: Sells } }\n", excalidraw_rs::architecture::Known::Update, &mut excalidraw_rs::model::new_id, 5);
    let mut s = Session::new(p.clone());
    s.run("Import", None, i.commands).unwrap();
    p.model = s.model().clone();
    let id = p.model.objects.values().find(|o| o.name == "Shop").unwrap().id.clone();
    let bad = "\\u001b]0;owned\\u0007";
    let text = p.to_file().replace(&id, "x\u{1}y").replace("x\u{1}y", &format!("{id}{bad}")).replace("\"src\"", &format!("\"src{bad}\"")).replace("\"Sells\"", &format!("\"{bad}::error::no\\n::error::owned\""));
    let d = folder("terminal", &[GIT, ("shop.excalipanel", &text), ("src/a.ts", "")]);
    for args in [&["show", "Shop"][..], &["page", "Shop"], &["codeowners"], &["check"], &["check", "--as", "github"], &["needs", "Shop"], &["belongs", "src"], &["search", "Shop"], &["why", "src/a.ts"], &["codeowners", "--check"]] {
        let s = at(&d, args);
        assert!(!s.out.contains('\u{1b}') && !s.err.contains('\u{1b}'), "{args:?}: {:?}{:?}", s.out, s.err);
        let told = |t: &str| t.lines().any(|l| l.trim_start().starts_with("::error::") || l.trim_start().starts_with("::add-mask"));
        assert!(!told(&s.out) && !told(&s.err), "{args:?}: {}", s.out);
    }
}

/// Names of files are at the beginning of lines, where builds look for what they're to do.
#[cfg(unix)]
#[test]
fn names_of_files_tell_a_build_nothing() {
    let d = folder("commands", &[GIT, ("excalipanel.yaml", MODEL), ("::add-mask::x", "TODO\n"), ("##[group]a/##vso[task.setvariable variable=a]b.ts", "TODO\n")]);
    for args in [&["check"][..], &["belongs", "::add-mask::x"], &["why", "::add-mask::x"]] {
        let s = at(&d, args);
        let all = format!("{}{}", s.out, s.err);
        assert!(!all.lines().any(|l| l.trim_start().starts_with("::")) && !all.contains("##[") && !all.contains("##vso["), "{args:?}: {all}");
    }
}
