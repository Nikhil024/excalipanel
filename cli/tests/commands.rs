//! The program as people, builds and agents call it, without any server. With one it's tried in `service/tests/v1_cli.rs`.

use excalipanel_cli::{Around, Said, run};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

const SHOP: &str = "\
excalipanel: 1
teams:
  Orders:
    description: On call day and night. @example/orders
  Pages:
technologies:
  Kotlin:
  jQuery:
    ring: hold
    why: Nobody looks after it any more
repositories:
  shop:
    url: https://github.com/example/shop
systems:
  Shop:
    apps:
      Web:
        caption: What customers see
        owner: Pages
        technologies: [jQuery]
        at: web
        uses:
          API: Asks for goods
      API:
        caption: Knows the prices
        owner: Orders
        technologies: [Kotlin]
        at: api
        components:
          Prices:
            at: api/src/prices
        uses:
          Bank: Has it paid
      Batch:
        at: batch
  Bank:
    external: true
decisions:
  Prices are only worked out in one place:
    status: accepted
    about: [API]
rules:
  Apps have an owner:
    why: Somebody has to be called
    severity: high
    kind: has
    of: { kinds: [app] }
    needs: [owner]
  Prices know nothing of pages:
    why: They're the same for everybody
    kind: imports
    files: api/src/prices/**
    paths: web/**
";

/// A repository with the shop in it. `batch` is gone, and `mailer` isn't in the model.
fn shop(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&d);
    let all = [
        (".git/HEAD", "ref: refs/heads/main\n"), (".git/config", "[remote \"origin\"]\n\turl = git@github.com:example/shop.git\n"), ("excalipanel.yaml", SHOP), ("web/package.json", "{\"dependencies\":{\"jquery\":\"3\"}}\n"),
        ("web/src/index.ts", "export const a = 1;\n"), ("api/package.json", "{}\n"), ("api/src/prices/list.ts", "import { x } from './more';\nimport { a } from '../../../web/src/index';\n"), ("api/src/prices/more.ts", "export const x = 1;\n"),
        ("mailer/package.json", "{}\n"), ("mailer/src/send.ts", "\n"),
    ];
    for (f, t) in all {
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

fn json(s: &Said) -> Value {
    serde_json::from_str(&s.out).unwrap_or_else(|e| panic!("{e}: {}{}", s.out, s.err))
}

/// D06: what's in it, what needs what, and whose a file is. From anywhere in the repository.
#[test]
fn it_tells_of_a_model() {
    let d = shop("cli-tells");
    let s = at(&d, &["search", "prices"]);
    assert_eq!(s.code, 0);
    assert!(s.out.contains("Shop / API") && s.out.contains("Prices are only worked out"), "{}", s.out);
    let s = at(&d, &["show", "Shop/API"]);
    assert!(s.out.contains("Knows the prices") && s.out.contains("Orders") && s.out.contains("shop api"), "{}", s.out);
    assert!(!s.out.contains('\u{1b}'), "colours are only for a terminal");
    let s = at(&d, &["needs", "API"]);
    assert!(s.out.contains(" 1 Bank") && s.out.contains(" 1 Shop / Web  Pages") && s.out.contains("To be told if it changes: Pages"), "{}", s.out);
    let v = json(&at(&d, &["needs", "API", "--json", "--steps", "1"]));
    assert_eq!((v["needs"][0]["path"].as_str(), v["neededBy"][0]["owners"][0].as_str()), (Some("Bank"), Some("Pages")));

    let s = at(&d, &["belongs", "api/src/prices/list.ts", "web", "README.md"]);
    let l: Vec<&str> = s.out.lines().collect();
    assert!(l[0].contains("Shop / API / Prices  Orders") && l[1].contains("Shop / Web  Pages") && l[2].contains("nothing in the model"), "{}", s.out);
    // as it's called from where somebody stands
    let s = at(&d.join("api/src"), &["belongs", "prices/list.ts"]);
    assert!(s.out.starts_with("api/src/prices/list.ts  Shop / API / Prices"), "{}{}", s.out, s.err);
    let s = at(&d.join("api/src"), &["why", "prices/list.ts:2"]);
    for x in ["api/src/prices/list.ts:2", "Shop / API / Prices", "Owned by\n  Orders", "1. Prices are only worked out in one place (accepted)", "Prices know nothing of pages. They're the same for everybody"] {
        assert!(s.out.contains(x), "{x}: {}{}", s.out, s.err);
    }
    let s = at(&d, &["page", "api/src/prices/list.ts"]);
    assert!(s.code == 0 && s.out.starts_with("# ") && s.out.contains("Prices"), "{}{}", s.out, s.err);

    // what nobody knows, and what could be several
    let s = at(&d, &["show", "Prizes"]);
    assert!(s.code == 1 && s.err.contains("nothing called “Prizes”"), "{}", s.err);
    let s = at(&d, &["belongs", "../../../../etc/passwd"]);
    assert_eq!(s.code, 1, "{}", s.out);
}

/// D01, D02: rules, the code against the model, and what's on hold, for everybody who reads them.
#[test]
fn it_checks() {
    let d = shop("cli-checks");
    let s = at(&d, &["check"]);
    assert_eq!(s.code, 5, "{}{}", s.out, s.err);
    for x in ["high   Apps have an owner", "excalipanel.yaml:", "“Shop / Batch” has no owner", "api/src/prices/list.ts:2: ", "Places in the code that lead nowhere", "web/package.json needs jQuery, which is on hold", "In the code: 80 of 100 (4 of 5", "Not in the model: mailer", "Something has to be mended."] {
        assert!(s.out.contains(x), "{x}\n{}", s.out);
    }
    assert_eq!(at(&d, &["check", "--fail-on", "never"]).code, 0);
    assert_eq!(at(&d, &["check", "--fail-on", "never", "--least", "81"]).code, 5);
    assert_eq!(at(&d, &["check", "--code"]).code, 0, "what's gone is of medium severity");
    assert_eq!(at(&d, &["check", "--fail-on", "sometimes"]).code, 1);
    // only what was changed, so that a pull request isn't about all the rest
    let v = json(&at(&d, &["check", "--rules", "--json", "--changed", "api/src/prices/more.ts"]));
    assert!(!v["found"].as_array().unwrap().iter().any(|f| f["file"].as_str().is_some_and(|f| f.contains("list.ts"))), "{v:#}");

    let v = json(&at(&d, &["check", "--as", "sarif"]));
    assert_eq!((v["version"].as_str(), v["runs"][0]["tool"]["driver"]["name"].as_str()), (Some("2.1.0"), Some("excalipanel")));
    let results = v["runs"][0]["results"].as_array().unwrap();
    let rules: Vec<&str> = v["runs"][0]["tool"]["driver"]["rules"].as_array().unwrap().iter().filter_map(|r| r["id"].as_str()).collect();
    for r in results {
        assert!(r["message"]["text"].is_string() && ["error", "warning", "note"].contains(&r["level"].as_str().unwrap()), "{r:#}");
        assert_eq!(rules[r["ruleIndex"].as_u64().unwrap() as usize], r["ruleId"]);
        assert!(r["locations"][0]["physicalLocation"]["artifactLocation"]["uri"].as_str().is_some_and(|u| !u.starts_with('/') && !u.contains("..")), "{r:#}");
    }
    // all of the standard, for whoever has it: github.com/oasis-tcs/sarif-spec has the file
    if let Ok(f) = std::env::var("EXCALIPANEL_SARIF_SCHEMA") {
        let schema: Value = serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap();
        let wrong: Vec<String> = jsonschema::validator_for(&schema).unwrap().iter_errors(&v).map(|e| e.to_string()).collect();
        assert!(wrong.is_empty(), "{wrong:?}");
    }
    let s = at(&d, &["check", "--as", "github"]);
    assert!(s.out.lines().any(|l| l.starts_with("::error file=excalipanel.yaml,line=") && l.contains("Batch")), "{}", s.out);
    assert!(s.out.lines().any(|l| l.contains("file=api/src/prices/list.ts,line=2")), "{}", s.out);
    let v = json(&at(&d, &["check", "--as", "gitlab"]));
    let l = v.as_array().unwrap();
    assert!(l.iter().all(|x| x["fingerprint"].is_string() && x["location"]["path"].is_string() && x["location"]["lines"]["begin"].as_u64() >= Some(1)), "{v:#}");
    // the same every time, so that others know what's new
    assert_eq!(at(&d, &["check", "--as", "gitlab"]).out, at(&d, &["check", "--as", "gitlab"]).out);
    let s = at(&d, &["check", "--as", "sarif", "-o", "out.sarif"]);
    assert!(s.code == 5 && s.out.contains("which is too much") && d.join("out.sarif").is_file(), "{}", s.out);
}

#[test]
fn it_says_who_owns_which_folder() {
    let d = shop("cli-owners");
    let s = at(&d, &["codeowners", "--organization", "example"]);
    assert!(s.out.contains("/api/ @example/orders") && s.out.contains("/web/ @example/pages") && s.out.contains("nobody owns them:\n#   Shop / Batch"), "{}", s.out);
    let f = d.join(".github/CODEOWNERS");
    std::fs::create_dir_all(f.parent().unwrap()).unwrap();
    std::fs::write(&f, "* @example/everybody\n").unwrap();
    let args = |w: &'static str| ["codeowners", "--organization", "example", w];
    assert_eq!(at(&d, &args("--check")).code, 5);
    assert_eq!(at(&d, &args("--write")).code, 0);
    let text = std::fs::read_to_string(&f).unwrap();
    assert!(text.starts_with("* @example/everybody\n") && text.contains("/api/ @example/orders"), "{text}");
    assert_eq!(at(&d, &args("--check")).code, 0);
    at(&d, &args("--write"));
    assert_eq!(std::fs::read_to_string(&f).unwrap(), text, "a second time changes nothing");
}

/// D03: a project is changed by what's written by hand, and gets out again.
#[test]
fn a_project_is_changed_by_files() {
    let d = shop("cli-changes");
    let p = excalidraw_rs::architecture::Project::empty("Shop", "Main");
    std::fs::write(d.join("shop.excalipanel"), p.to_file()).unwrap();
    let m = ["--model", "shop.excalipanel"];
    let s = at(&d, &["diff", "excalipanel.yaml", m[0], m[1]]);
    assert!(s.code == 0 && s.out.contains("+ object “API”") && s.out.contains("+ connection “Has it paid”"), "{}{}", s.out, s.err);
    assert_eq!(std::fs::read_to_string(d.join("shop.excalipanel")).unwrap(), p.to_file(), "looking changes nothing");
    assert_eq!(at(&d, &["diff", "excalipanel.yaml", m[0], m[1], "--exit-code"]).code, 5);
    let s = at(&d, &["apply", "excalipanel.yaml", m[0], m[1]]);
    assert_eq!(s.code, 0, "{}", s.err);
    let s = at(&d, &["apply", "excalipanel.yaml", m[0], m[1]]);
    assert!(s.out.contains("There's nothing to change."), "{}", s.out);
    let s = at(&d, &["show", "Prices", m[0], m[1]]);
    assert!(s.out.contains("shop api/src/prices"), "{}", s.out);

    // what isn't in it any more only goes if that's said
    let fewer = SHOP.replace("      Batch:\n        at: batch\n", "");
    std::fs::write(d.join("fewer.yaml"), &fewer).unwrap();
    let s = at(&d, &["diff", "fewer.yaml", m[0], m[1]]);
    assert!(s.out.contains("There's nothing to change."), "{}", s.out);
    let s = at(&d, &["apply", "fewer.yaml", m[0], m[1], "--remove"]);
    assert!(s.code == 0 && s.out.contains("- object “Batch”"), "{}{}", s.out, s.err);
    // and not nearly all of it, as that's most likely a mistake
    let small = "excalipanel: 1\nsystems:\n  Shop:\n    apps: {}\nteams: {}\n";
    std::fs::write(d.join("small.yaml"), small).unwrap();
    let much = format!("{SHOP}{}", "");
    let many: String = (0..12).map(|i| format!("  S{i}:\n")).collect();
    std::fs::write(d.join("many.yaml"), much.replace("systems:\n", &format!("systems:\n{many}"))).unwrap();
    assert_eq!(at(&d, &["apply", "many.yaml", m[0], m[1]]).code, 0);
    let s = at(&d, &["apply", "small.yaml", m[0], m[1], "--remove"]);
    assert!(s.code == 2 && s.err.contains("more than a quarter"), "{} {}", s.code, s.err);
    assert_eq!(at(&d, &["diff", "small.yaml", m[0], m[1], "--force"]).code, 0);

    // out again, by hand and for others
    let s = at(&d, &["export", m[0], m[1]]);
    std::fs::write(d.join("again.yaml"), &s.out).unwrap();
    let s = at(&d, &["diff", "again.yaml", m[0], m[1], "--remove"]);
    assert!(s.out.contains("There's nothing to change."), "{}{}", s.out, s.err);
    let s = at(&d, &["export", "--as", "structurizr", m[0], m[1]]);
    assert!(s.out.contains("workspace") && s.out.contains("container \"API\""), "{}", s.out);
    for form in ["json", "markdown", "llms", "project"] {
        assert!(at(&d, &["export", "--as", form, m[0], m[1]]).out.len() > 200, "{form}");
    }
    // a model in files has no project to be written to
    let s = at(&d, &["apply", "fewer.yaml"]);
    assert!(s.code == 1 && s.err.contains("Only a project"), "{}", s.err);
}

/// What's wrong is said with the file and the line, as compilers do.
#[test]
fn mistakes_say_where_they_are() {
    let d = shop("cli-mistakes");
    std::fs::write(d.join("excalipanel.yaml"), "excalipanel: 1\ninclude: more/*.yaml\n").unwrap();
    std::fs::create_dir_all(d.join("more")).unwrap();
    std::fs::write(d.join("more/a.yaml"), "systems:\n  Shop:\n    uses:\n      Nowhere: asks\n").unwrap();
    let s = at(&d, &["search", "shop"]);
    assert!(s.code == 2 && s.err.contains("more/a.yaml:4: ") && s.err.contains("“Nowhere”"), "{} {}", s.code, s.err);
    std::fs::write(d.join("excalipanel.yaml"), "excalipanel: 1\ninclude: ../../other.yaml\n").unwrap();
    assert_eq!(at(&d, &["search", "shop"]).code, 2);
    assert_eq!(at(&d, &["check", "--folder", "nowhere"]).code, 2);
    for wrong in [&["dance"][..], &["search"], &["check", "--what"], &["diff"], &["show", "a", "--steps", "x"], &["check", "--draft", "d"]] {
        let s = at(&d, wrong);
        assert!(s.code == 1 && s.err.starts_with("Error: "), "{wrong:?} {} {}", s.code, s.err);
    }
    for what in ["search", "show", "needs", "belongs", "why", "page", "check", "codeowners", "diff", "apply", "export"] {
        let s = at(&d, &["help", what]);
        assert!(s.code == 0 && s.out.starts_with(&format!("excalipanel-cli {what}")), "{what}");
        assert!(at(&d, &["help"]).out.contains(&format!("\n  {what} ")), "{what}");
        assert!(s.out.lines().all(|l| l.chars().count() <= 100), "{what}");
    }
}

/// A key is never an argument and never written, and nobody is asked without `--server`.
#[test]
fn a_key_stays_a_secret() {
    let d = shop("cli-key");
    let key = "exk_abcdefghijklmnopqrstuvwxyz0123456789";
    let s = at(&d, &["search", key]);
    assert!(s.code == 1 && !s.err.contains(key) && s.err.contains("EXCALIPANEL_KEY"));
    let env = |n: &str| match n {
        "EXCALIPANEL_KEY" => Some(key.to_string()),
        // nobody listens there
        "EXCALIPANEL_ADDRESS" => Some("http://127.0.0.1:9".to_string()),
        "EXCALIPANEL_LANDSCAPE" => Some("landscape".to_string()),
        _ => None,
    };
    let asked = |args: &[&str]| run(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>(), &Around { env: &env, here: &d, color: false });
    assert_eq!(asked(&["search", "shop"]).code, 0, "it's all here");
    std::fs::write(d.join("excalipanel.yaml"), SHOP.replace("What customers see", &format!("Uses {key}"))).unwrap();
    let s = asked(&["show", "Web"]);
    assert!(!s.out.contains(key) && s.out.contains("(the key)"), "{}", s.out);
    let s = at(&d, &["search", "shop", "--server"]);
    assert!(s.code == 1 && s.err.contains("aren't set"), "{}", s.err);
}

/// The real program, as somebody starts it.
#[test]
fn the_program_itself_runs() {
    let d = shop("cli-itself");
    let run = |args: &[&str]| Command::new(env!("CARGO_BIN_EXE_excalipanel-cli")).args(args).current_dir(&d).env_remove("EXCALIPANEL_KEY").output().unwrap();
    let o = run(&["--version"]);
    assert_eq!(String::from_utf8(o.stdout).unwrap().trim(), format!("excalipanel-cli {}", env!("CARGO_PKG_VERSION")));
    let o = run(&["check"]);
    assert_eq!(o.status.code(), Some(5));
    assert!(!String::from_utf8(o.stdout).unwrap().contains('\u{1b}'));
    assert_eq!(run(&[]).status.code(), Some(1));
}

// ------------------------------------------------------------------ for agents that write code

/// The same with a folder of its own for sessions, and with what comes in.
fn with(d: &Path, args: &[&str], comes: Option<&str>) -> Said {
    use std::io::Write;
    use std::process::Stdio;
    let mut c = Command::new(env!("CARGO_BIN_EXE_excalipanel-cli"));
    c.args(args).current_dir(d).env("EXCALIPANEL_DATA", d.join("data")).env("EXCALIPANEL_AUTHOR", "Tester").env_remove("EXCALIPANEL_KEY").env_remove("EXCALIPANEL_SESSION").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut p = c.spawn().unwrap();
    // one that doesn't read it may have ended by then
    let _ = p.stdin.take().unwrap().write_all(comes.unwrap_or_default().as_bytes());
    let o = p.wait_with_output().unwrap();
    Said { out: String::from_utf8(o.stdout).unwrap(), err: String::from_utf8(o.stderr).unwrap(), code: o.status.code().unwrap() as u8 }
}

fn fine(d: &Path, args: &[&str]) -> String {
    let s = with(d, args, None);
    assert_eq!(s.code, 0, "{args:?}\n{}\n{}", s.out, s.err);
    s.out
}

/// A shop whose model is a project, as only that keeps memories.
fn shop_as_project(name: &str) -> PathBuf {
    let d = shop(name);
    fine(&d, &["export", "--as", "project", "-o", "shop.excalipanel"]);
    std::fs::remove_file(d.join("excalipanel.yaml")).unwrap();
    d
}

#[test]
fn a_session_goes_from_what_is_planned_to_what_came_of_it() {
    // with a model in files as well, whose objects have other ids each time
    for d in [shop("agents-yaml"), shop_as_project("agents-project")] {
        let s = fine(&d, &["session", "start", "Round prices", "only once", "--in", "api/src/prices"]);
        for part in ["Shop / API / Prices", "Prices are only worked out in one place", "Prices know nothing of pages", "Your session is"] {
            assert!(s.contains(part), "{part}\n{s}");
        }
        // another one there is told of it, and can't be there alone
        let s = with(&d, &["session", "start", "Another price", "--about", "API", "--alone", "--name", "Second"], None);
        assert!(s.code == 3 && s.err.contains("Tester works on that") && s.err.contains("can't be there alone"), "{}", s.err);
        assert!(fine(&d, &["brief", "Look at the API"]).contains("## Others who work there now"));
        let l: Value = serde_json::from_str(&fine(&d, &["session", "list", "--json"])).unwrap();
        assert!(l[0]["state"] == "working" && l[0]["files"][0] == "api/src/prices");
        assert_eq!(fine(&d, &["session", "beat"]), "Still at it.\n");
        fine(&d, &["session", "finish", "It's rounded at the end.", "--left", "The receipt", "--left", "Tell the shops"]);
        assert_eq!(fine(&d, &["session", "list"]), "Nobody is at work.\n");
        let s = fine(&d, &["session", "list", "--all"]);
        assert!(s.contains("It's rounded at the end.") && s.contains("left: The receipt"), "{s}");
        assert_eq!(with(&d, &["session", "beat"], None).code, 1);
        for (args, why) in [(&["session"][..], "session start, beat, finish or list"), (&["session", "start"], "about to do"), (&["session", "start", "x", "--about", "Nothing"], "nothing called"), (&["session", "start", "Key ghp_abcdefghijklmnopqrstuvwxyz0123456789"], "looks like a key"), (&["session", "start", "x", "--in", "../../etc/passwd"], "isn't in")] {
            let s = with(&d, args, None);
            assert!(s.code > 0 && s.err.contains(why) && !s.err.contains("ghp_"), "{args:?} {}", s.err);
        }
    }
}

#[test]
fn what_is_remembered_is_found_again() {
    let d = shop_as_project("agents-memory");
    assert_eq!(fine(&d, &["remember", "Prices are rounded once, at the end", "--text", "Else the receipt has another sum. See [[API]].", "--about", "Shop/API/Prices", "--kind", "pitfall"]), "Noted.\n");
    assert!(fine(&d, &["remember", "prices are rounded once,  at the end", "--text", "Else the receipt has another sum. See [[API]].", "--about", "Shop/API/Prices", "--kind", "pitfall"]).contains("there already"));
    let s = with(&d, &["remember", "Prices are rounded twice, at the end", "--text", "Else the receipt has another sum."], None);
    assert!(s.code == 5 && s.out.contains("Nothing was noted") && s.out.contains("--replaces"), "{}", s.out);
    let s = with(&d, &["remember", "Prices are never rounded", "--text", "-", "--replaces", s.out.lines().nth(1).unwrap().rsplit(' ').next().unwrap()], Some("Since the new\nreceipt."));
    assert_eq!(s.out, "Noted, in place of the older one.\n", "{}", s.err);
    let s = fine(&d, &["recall", "are prices rounded?"]);
    assert!(s.contains("1. Prices are never rounded") && s.contains("Since the new") && !s.contains("rounded once") && s.contains("no rule"), "{s}");
    assert!(fine(&d, &["recall", "zebra crossing"]).contains("Nothing that's remembered"));
    assert!(fine(&d, &["page", "Prices"]).contains("## Remembered"));
    // the file is still one that the app opens, and it says that it has something new
    let text = std::fs::read_to_string(d.join("shop.excalipanel")).unwrap();
    assert!(text.contains("\"schema\": 3") && excalidraw_rs::architecture::Session::read(&text).is_ok());
    let s = with(&d, &["remember", "Key ghp_abcdefghijklmnopqrstuvwxyz0123456789"], None);
    assert!(s.code == 2 && !s.err.contains("ghp_"), "{} {}", s.code, s.err);
    // one that can't be confirmed doesn't end the session that says it was right
    let y = shop("agents-memory-right");
    fine(&y, &["session", "start", "Round prices", "--about", "Prices"]);
    assert_eq!(with(&y, &["session", "finish", "Done", "--right", "some"], None).code, 1);
    assert!(fine(&y, &["session", "list"]).contains("Round prices"));
    // what's only files has no place for it, and says so
    let s = with(&shop("agents-memory-yaml"), &["remember", "x"], None);
    assert!(s.code == 1 && s.err.contains("keeps memories"), "{}", s.err);
}

/// What Claude Code gives a hook before it uses a tool, as its documentation has it.
fn hook(d: &Path, tool: &str, input: Value) -> String {
    serde_json::json!({ "session_id": "abc123", "transcript_path": "/tmp/t.jsonl", "cwd": d, "permission_mode": "default", "hook_event_name": "PreToolUse", "tool_name": tool, "tool_input": input, "tool_use_id": "toolu_1" }).to_string()
}

#[test]
fn a_file_is_guarded_before_it_is_changed() {
    let d = shop_as_project("agents-guard");
    let p = |f: &str| d.join(f).display().to_string();
    fine(&d, &["remember", "Prices are rounded once, at the end", "--about", "Shop/API/Prices"]);
    // told as what an agent reads, and not again and again
    let edit = |f: &str, old: &str, new: &str| hook(&d, "Edit", serde_json::json!({ "file_path": p(f), "old_string": old, "new_string": new }));
    let s = with(&d, &["guard", "--hook"], Some(&edit("api/src/prices/more.ts", "= 1", "= 2")));
    let v: Value = serde_json::from_str(&s.out).unwrap_or_else(|_| panic!("{} {}", s.out, s.err));
    let text = v["hookSpecificOutput"]["additionalContext"].as_str().unwrap();
    assert!(s.code == 0 && v["hookSpecificOutput"]["hookEventName"] == "PreToolUse" && text.contains("Prices know nothing of pages") && text.contains("rounded once"), "{text}");
    assert_eq!((with(&d, &["guard", "--hook"], Some(&edit("api/src/prices/more.ts", "= 1", "= 2"))).out.as_str(), v["hookSpecificOutput"]["permissionDecision"].is_null()), ("", true));
    // a rule that isn't severe is only told of
    let s = with(&d, &["guard", "--hook"], Some(&edit("api/src/prices/more.ts", "export", "import { a } from '../../../web/src/index';\nexport")));
    assert!(s.code == 0 && s.out.contains("It'd break"), "{} {}", s.out, s.err);
    // a severe one stops it, and says why where the agent reads it
    let text = std::fs::read_to_string(d.join("shop.excalipanel")).unwrap();
    let mut m: Value = serde_json::from_str(&text).unwrap();
    for r in m["model"]["landscape"]["rules"].as_object_mut().unwrap().values_mut() { r["severity"] = "high".into(); }
    std::fs::write(d.join("shop.excalipanel"), m.to_string()).unwrap();
    let s = with(&d, &["guard", "--hook"], Some(&edit("api/src/prices/more.ts", "export", "import { a } from '../../../web/src/index';\nexport")));
    assert!(s.code == 2 && s.out.is_empty() && s.err.contains("wasn't changed") && s.err.contains("Prices know nothing of pages"), "{} {} {}", s.code, s.out, s.err);
    // but not if it was broken before, as that's not what this does
    assert_eq!(with(&d, &["guard", "--hook"], Some(&edit("api/src/prices/list.ts", "import { x }", "import { x  }"))).code, 0);
    // the same for a whole file that's new, and for several changes at once
    let s = with(&d, &["guard", "--hook"], Some(&hook(&d, "Write", serde_json::json!({ "file_path": p("api/src/prices/new/one.ts"), "content": "import { a } from '../../../../web/src/index';\n" }))));
    assert_eq!(s.code, 2, "{} {}", s.out, s.err);
    let s = with(&d, &["guard", "--hook"], Some(&hook(&d, "MultiEdit", serde_json::json!({ "file_path": p("api/src/prices/more.ts"), "edits": [{ "old_string": "export", "new_string": "//\nexport" }, { "old_string": "//", "new_string": "import { a } from '../../../web/src/index';" }] }))));
    assert_eq!(s.code, 2, "{} {}", s.out, s.err);
    // what's on hold is only told of
    let s = with(&d, &["guard", "web/package.json", "--text", "{\"dependencies\":{\"jquery\":\"3\"}}"], None);
    assert!(s.code == 0 && !s.out.contains("It'd need"), "it was there before: {}", s.out);
    let s = with(&d, &["guard", "api/package.json", "--text", "{\"dependencies\":{\"jquery\":\"3\"}}"], None);
    assert!(s.code == 0 && s.out.contains("It'd need jQuery, which is on hold: Nobody looks after it any more"), "{} {}", s.out, s.err);
    // somebody who's there alone
    fine(&d, &["session", "start", "Move them", "--about", "Prices", "--alone", "--name", "Other"]);
    assert_eq!(with(&d, &["guard", "api/src/prices/more.ts"], None).code, 0, "that's one's own");
    let s = with(&d, &["guard", "api/src/prices/more.ts", "--session", "mine"], None);
    assert!(s.code == 6 && s.out.contains("Other works on that"), "{} {}", s.code, s.out);
}

/// The rules of a model are for its repositories, and not for what somebody has elsewhere on their computer.
#[test]
fn only_files_of_the_model_are_guarded() {
    let d = shop_as_project("agents-guard-where");
    let mut m: Value = serde_json::from_str(&std::fs::read_to_string(d.join("shop.excalipanel")).unwrap()).unwrap();
    m["model"]["landscape"]["rules"]["keys"] = serde_json::json!({ "name": "No keys", "severity": "high", "check": { "kind": "text", "files": "**", "never": "AKIA[A-Z0-9]{12}" } });
    std::fs::write(d.join("shop.excalipanel"), m.to_string()).unwrap();
    let away = std::env::temp_dir().join(format!("excalipanel-guard-{}", std::process::id()));
    for (f, t) in [("plain/a.md", "x"), ("other/.git/HEAD", "ref: refs/heads/main\n"), ("other/.git/config", "[remote \"origin\"]\n\turl = git@github.com:example/other.git\n"), ("other/a.md", "x"), ("nowhere/.git/HEAD", "x"), ("nowhere/a.md", "x"), ("again/.git/HEAD", "x"), ("again/.git/config", "[remote \"origin\"]\n\turl = git@github.com:example/shop.git\n")] {
        std::fs::create_dir_all(away.join(f).parent().unwrap()).unwrap();
        std::fs::write(away.join(f), t).unwrap();
    }
    let asks = |f: PathBuf| with(&d, &["guard", "--hook"], Some(&hook(&d, "Write", serde_json::json!({ "file_path": f, "content": "const k = 'AKIAABCDEFGHIJKL';" }))));
    assert_eq!(asks(d.join("api/new.ts")).code, 2);
    for f in ["plain/a.md", "plain/new/b.md", "other/a.md", "nowhere/a.md"] {
        let s = asks(away.join(f));
        assert!(s.code == 0 && s.out.is_empty() && s.err.is_empty(), "{f}: {} {} {}", s.code, s.out, s.err);
        assert!(with(&d, &["guard", &away.join(f).to_string_lossy()], None).err.contains("isn't in the repository here"));
    }
    // another copy of the same one is still guarded
    assert_eq!(asks(away.join("again/a.ts")).code, 2);
    // and a folder that's in no repository is known by where it's run, with paths from there on
    std::fs::rename(d.join(".git"), away.join("git")).unwrap();
    std::fs::rename(&d, away.join("bare")).unwrap();
    let bare = away.join("bare");
    let g: Value = serde_json::from_str(&with(&bare, &["guard", "api/src/prices/more.ts", "--json"], None).out).unwrap();
    assert!(g["path"] == "api/src/prices/more.ts" && g["rules"].as_array().unwrap().iter().any(|r| r.as_str().unwrap().contains("Prices know nothing of pages")), "{g}");
    std::fs::remove_dir_all(&away).unwrap();
}

/// Whatever goes wrong with it, and whatever it's given, nobody is kept from working.
#[test]
fn a_guard_that_fails_stops_nobody() {
    let d = shop_as_project("agents-guard-fails");
    let ok = |comes: &str| { let s = with(&d, &["guard", "--hook"], Some(comes)); assert!(s.code == 0 && s.out.is_empty(), "{comes:.80}: {} {} {}", s.code, s.out, s.err); s.err };
    for bad in ["", "{", "[]", "null", "{\"tool_input\": 5}", "{\"tool_name\": \"Bash\", \"tool_input\": {\"command\": \"rm -rf /\"}}"] {
        ok(bad);
    }
    // files that are elsewhere are nobody's business here, and another computer isn't asked for them
    for f in ["/etc/passwd", "\\\\server\\share\\x.ts", "//server/share/x.ts", "../outside.ts", ""] {
        ok(&hook(&d, "Write", serde_json::json!({ "file_path": f, "content": "x" })));
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("/etc", d.join("api/away")).unwrap();
        ok(&hook(&d, "Write", serde_json::json!({ "file_path": d.join("api/away/passwd"), "content": "x" })));
    }
    for args in [&["guard"][..], &["guard", "--nonsense"], &["guard", "a", "b"], &["guard", "api/a.ts", "--server"], &["guard", "api/a.ts", "--draft", "x"], &["guard", "api/a.ts", "--model", "nothing.excalipanel"]] {
        let s = with(&d, args, None);
        assert!(s.code == 0 && !s.err.is_empty(), "{args:?} {} {}", s.code, s.err);
    }
    std::fs::write(d.join("shop.excalipanel"), "{\"type\": \"excalipanel\", \"schema\": 99}").unwrap();
    let e = ok(&hook(&d, "Write", serde_json::json!({ "file_path": d.join("api/a.ts"), "content": "x" })));
    assert!(e.contains("nothing is stopped") && e.contains("newer version"), "{e}");
    std::fs::remove_file(d.join("shop.excalipanel")).unwrap();
    assert!(ok(&hook(&d, "Write", serde_json::json!({ "file_path": d.join("api/a.ts"), "content": "x" }))).contains("no model around here"));
}
