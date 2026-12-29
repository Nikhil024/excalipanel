//! The program for builds, as builds run it, against a real server (I11).

mod support;
use excalidraw_rs::architecture::*;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::Command as Run;
use support::*;

const SYNC: &str = env!("CARGO_BIN_EXE_excalipanel-sync");
const EXAMPLES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/ci");

struct Place {
    s: Server,
    ann: User,
    o: Id,
    /// A landscape that's only there for this.
    l: Id,
    admin: Program,
    reads: Program,
    dir: PathBuf,
}

fn place(name: &str) -> Place {
    // the time stands still here, so there's never a new minute
    let s = Server::with(folder(name), |c| c.limits = excalipanel_service::keys::Limits::parse("import=100").unwrap());
    let ann = s.user("Ann");
    let o = ann.organization("Acme");
    let l = ann.publish(&o, &Project::empty("Disposable", "Main"));
    let (admin, reads) = (ann.program(&o, "Build", "admin", &[&l]), ann.program(&o, "Review", "read", &[&l]));
    let dir = folder(&format!("{name}-files"));
    std::fs::create_dir_all(dir.join("architecture")).unwrap();
    std::fs::copy(format!("{EXAMPLES}/landscape.yaml"), dir.join("architecture/landscape.yaml")).unwrap();
    Place { s, ann, o, l, admin, reads, dir }
}

struct Said {
    code: i32,
    out: String,
    err: String,
}

const FILE: &str = "architecture/landscape.yaml";

impl Place {
    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.dir.join(name), text).unwrap();
    }

    fn run(&self, mut r: Run, env: &[(&str, &str)], key: &str) -> Said {
        r.current_dir(&self.dir).env_remove("EXCALIPANEL_KEY").env_remove("EXCALIPANEL_LANDSCAPE").env_remove("EXCALIPANEL_ADDRESS").envs(env.iter().copied());
        let o = r.output().unwrap();
        let s = Said { code: o.status.code().unwrap(), out: String::from_utf8(o.stdout).unwrap(), err: String::from_utf8(o.stderr).unwrap() };
        // whatever happens, this never has the key, nor what's left of it without its beginning
        for secret in [key, &key[key.len().min(8)..]] {
            assert!(secret.len() < 8 || !s.out.contains(secret) && !s.err.contains(secret), "{}{}", s.out, s.err);
        }
        s
    }

    fn sync(&self, k: &Program, args: &[&str]) -> Said {
        let mut r = Run::new(SYNC);
        r.args(args);
        self.run(r, &[("EXCALIPANEL_ADDRESS", &self.s.address), ("EXCALIPANEL_LANDSCAPE", &self.l), ("EXCALIPANEL_KEY", &k.key)], &k.key)
    }

    fn seq(&self) -> u64 {
        self.s.s.store.seq(&self.l).unwrap()
    }
}

/// The acceptance test of I11.
#[test]
fn the_second_time_there_is_nothing_to_do() {
    let p = place("v1-sync");
    // somebody who reviews sees what would come of it, and nothing does
    let d = p.sync(&p.reads, &["diff", FILE]);
    assert_eq!((d.code, p.seq()), (0, 0), "{}{}", d.out, d.err);
    for l in ["+ domain “Sales”", "+ object “Shop API”", "+ connection “Orders”", "9 new, 0 changed, 0 as they were."] {
        assert!(d.out.lines().any(|x| x == l), "{l}: {}", d.out);
    }
    let i = p.sync(&p.admin, &["import", FILE]);
    assert_eq!((i.code, p.seq()), (0, 1), "{}{}", i.out, i.err);
    assert!(i.out.starts_with(&d.out) && i.out.ends_with("Imported. The landscape is at revision 1 now.\n"), "{}", i.out);
    let m = p.ann.open(&p.l).p.model;
    // again: nothing is asked for that could change anything
    let jobs = || p.s.s.store.db().query_row("SELECT count(*) FROM jobs", [], |r| r.get::<_, i64>(0)).unwrap();
    assert_eq!(jobs(), 1);
    let again = p.sync(&p.admin, &["import", FILE]);
    assert_eq!((again.code, again.out.as_str(), p.seq(), jobs()), (0, "There's nothing to change.\n", 1, 1), "{}", again.err);
    assert_eq!(p.ann.open(&p.l).p.model, m);
    // one thing is changed in the file
    let text = std::fs::read_to_string(p.dir.join(FILE)).unwrap();
    p.write(FILE, &text.replace("caption: Sells things", "caption: Sells all sorts of things"));
    let d = p.sync(&p.reads, &["diff", FILE]);
    assert_eq!(d.out, "~ object “Shop”, caption: “Sells things” -> “Sells all sorts of things”\n0 new, 1 changed, 8 as they were.\n");
    assert_eq!(p.sync(&p.reads, &["diff", "--keep", FILE]).out, "There's nothing to change.\n");
    // for programs
    let v: Value = serde_json::from_str(&p.sync(&p.reads, &["diff", "--json", FILE]).out).unwrap();
    assert_eq!((v["nothing"].as_bool(), v["changes"][0]["field"].as_str()), (Some(false), Some("caption")));
    assert_eq!(p.sync(&p.admin, &["import", FILE]).code, 0);
    assert_eq!((p.seq(), p.sync(&p.admin, &["import", FILE]).out.as_str()), (2, "There's nothing to change.\n"));
    // if it was changed back by hand, it's brought in again, also on the same day
    let shop = p.ann.open(&p.l).id("Shop");
    p.ann.open(&p.l).does(vec![patch(Kind::Object, &shop, json!({ "caption": "Sells things" }))]).ok();
    assert_eq!((p.sync(&p.admin, &["import", FILE]).code, p.ann.open(&p.l).p.model.objects[&shop].caption.as_str()), (0, "Sells all sorts of things"));
    // into a proposal, with a key that only changes
    let writes = p.ann.program(&p.o, "Editor", "write", &[&p.l]);
    p.ann.open(&p.l).ask(shared::Deed::NewDraft { id: Some("try".into()), name: "Try".into(), description: String::new() }).ok();
    p.write(FILE, &text.replace("name: Shop database", "name: Shop store"));
    let n = p.sync(&writes, &["import", FILE]);
    assert!(n.code == 3 && n.err.contains("needs a key for admins"), "{}", n.err);
    assert_eq!(p.sync(&writes, &["import", FILE, "--draft", "try"]).code, 0);
    let now = p.ann.open(&p.l).p;
    let has = |m: &Model| m.objects.values().any(|o| o.name == "Shop store");
    assert_eq!((has(&now.model), has(&now.drafts[0].model)), (false, true));
}

#[test]
fn what_is_wrong_is_said_plainly() {
    let p = place("v1-sync-wrong");
    let text = std::fs::read_to_string(p.dir.join(FILE)).unwrap();
    // by itself, without a server or a key
    let alone = |args: &[&str]| { let mut r = Run::new(SYNC); r.args(args); p.run(r, &[], "") };
    let c = alone(&["check", FILE]);
    assert!(c.code == 0 && c.out.contains("is right by itself: 9 records"), "{}{}", c.out, c.err);
    p.write("wrong.yaml", &format!("{text}  - {{ id: lost, name: Lost, from: nowhere, to: shop }}\n"));
    let line = text.lines().count() + 1;
    for (code, s) in [(2, alone(&["check", "wrong.yaml"])), (2, p.sync(&p.reads, &["diff", "wrong.yaml"])), (2, p.sync(&p.admin, &["import", "wrong.yaml"]))] {
        assert!(s.code == code && s.err.contains(&format!("wrong.yaml:{line}: connections[2].from: There's nothing with the id `nowhere`.")), "{}: {}", s.code, s.err);
    }
    for (name, text, says) in [("cut.json", "{ \"format\": ", "isn't valid JSON"), ("other.yaml", "a: 1\n", "format"), ("empty.yaml", "\n", "nothing in empty.yaml")] {
        p.write(name, text);
        for s in [alone(&["check", name]), p.sync(&p.admin, &["import", name])] {
            assert!(s.code == 2 && s.err.contains(says), "{name}: {} {}", s.code, s.err);
        }
    }
    std::fs::write(p.dir.join("picture.png"), [0xff, 0xfe, 0]).unwrap();
    std::fs::write(p.dir.join("large.yaml"), vec![b' '; MOST_BYTES + 1]).unwrap();
    assert!(alone(&["check", "nothing.yaml"]).code == 2 && alone(&["check", "picture.png"]).err.contains("isn't text") && alone(&["check", "large.yaml"]).err.contains("larger than 8 MB"));
    // what's missing in the environment, all at once
    let n = alone(&["import", FILE]);
    assert!(n.code == 1 && n.err.contains("EXCALIPANEL_ADDRESS and EXCALIPANEL_LANDSCAPE and EXCALIPANEL_KEY aren't set"), "{}", n.err);
    let with = |address: &str, landscape: &str, key: &str, args: &[&str]| { let mut r = Run::new(SYNC); r.args(args); p.run(r, &[("EXCALIPANEL_ADDRESS", address), ("EXCALIPANEL_LANDSCAPE", landscape), ("EXCALIPANEL_KEY", key)], key) };
    let (a, l, k) = (p.s.address.as_str(), p.l.as_str(), p.admin.key.as_str());
    let other = p.ann.landscape(&p.o);
    // where nobody is
    let gone = { let s = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); format!("http://127.0.0.1:{}", s.local_addr().unwrap().port()) };
    for (address, landscape, key, code, says) in [
        (a, l, "", 1, "EXCALIPANEL_KEY isn't set"), (a, l, "  ", 1, "EXCALIPANEL_KEY isn't set"), (a, l, "hunter2-is-no-key", 1, "isn't a key of Excalipanel"), (a, "../../me", k, 1, "isn't the id of a landscape"),
        ("http://diagrams.example.com", l, k, 1, "Without https"), (a, l, "exk_0123456789012345678901234567890123456789012", 3, "doesn't know this key"),
        (a, &other, k, 3, "no such landscape"), (a, "nothing", k, 3, "no such landscape"), (&gone, l, k, 4, "can't be asked"),
    ] {
        let s = with(address, landscape, key, &["import", FILE]);
        assert!(s.code == code && s.err.starts_with("Error: ") && s.err.contains(says) && s.out.is_empty(), "{address} {landscape}: {} {}{}", s.code, s.out, s.err);
    }
    let r = p.sync(&p.reads, &["import", FILE]);
    assert!(r.code == 3 && r.err.contains("only read"), "{}", r.err);
    // called wrongly
    for args in [&["import"][..], &["import", FILE, FILE], &["import", FILE, "--force"], &["remove", FILE], &["diff", FILE, "--draft"], &["check", FILE, "--draft", "x"], &[]] {
        assert_eq!(p.sync(&p.admin, args).code, 1, "{args:?}");
    }
    let s = with(a, l, k, &["import", FILE, k]);
    assert!(s.code == 1 && s.err.contains("key among the arguments"), "{}", s.err);
    assert!(alone(&["--help"]).code == 0 && alone(&["--help"]).out.contains("EXCALIPANEL_KEY"));
    // revoked: it says so, and that's all
    p.ann.send("DELETE", &format!("/organizations/{}/keys/{}", p.o, p.admin.id), None);
    let s = p.sync(&p.admin, &["import", FILE]);
    assert!(s.code == 3 && s.err.contains("was revoked"), "{}", s.err);
    assert_eq!((p.seq(), p.ann.open(&p.l).p.model.objects.len()), (0, 1));
}

/// A model that has the key in it, as somebody once put it there, and names that a log could take for something else.
#[test]
fn nothing_odd_gets_into_the_log() {
    let p = place("v1-sync-log");
    let text = std::fs::read_to_string(p.dir.join(FILE)).unwrap();
    p.write(FILE, &text.replace("caption: Sells things", &format!("caption: \"Uses {}\"", p.admin.key)).replace("name: Customer", "name: \"Customer\\n::set-env name=A::b\\e[31m\""));
    for args in [&["diff", FILE][..], &["import", FILE], &["diff", "--json", FILE]] {
        let s = p.sync(&p.admin, args);
        assert_eq!(s.code, 0, "{}", s.err);
        assert!(!s.out.lines().any(|l| l.starts_with("::")) && !s.out.contains('\u{1b}'), "{}", s.out);
    }
    // a name that's wrong comes back in what's said about it
    p.write("wrong.yaml", &format!("{text}  - {{ id: lost, name: Lost, from: \"{}\", to: shop }}\n", p.admin.key));
    let s = p.sync(&p.admin, &["import", "wrong.yaml"]);
    assert!(s.code == 2 && s.err.contains("(the key)"), "{}", s.err);
    // another server at this address that sends it elsewhere doesn't get the key sent there
    let r = axum::Router::new().fallback(async || axum::response::Redirect::temporary("https://example.com/"));
    let l = runtime().block_on(tokio::net::TcpListener::bind("127.0.0.1:0")).unwrap();
    let elsewhere = format!("http://{}", l.local_addr().unwrap());
    runtime().spawn(async move { axum::serve(l, r).await });
    let mut c = Run::new(SYNC);
    c.args(["diff", FILE]);
    let s = p.run(c, &[("EXCALIPANEL_ADDRESS", &elsewhere), ("EXCALIPANEL_LANDSCAPE", &p.l), ("EXCALIPANEL_KEY", &p.admin.key)], &p.admin.key);
    assert!(s.code == 3 && s.err.contains("sends this elsewhere"), "{}", s.err);
}

/// The commands of both examples, taken out of the files, do what they should.
#[cfg(unix)]
#[test]
fn the_examples_work() {
    use std::os::unix::fs::PermissionsExt;
    let p = place("v1-sync-examples");
    let bin = p.dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    // in place of the real one, it runs what would be run in the image
    std::fs::write(bin.join("docker"), "#!/bin/sh\nwhile [ \"$1\" != excalipanel-sync ]; do shift; done\nexec \"$@\"\n").unwrap();
    std::fs::set_permissions(bin.join("docker"), std::fs::Permissions::from_mode(0o755)).unwrap();
    std::os::unix::fs::symlink(SYNC, bin.join("excalipanel-sync")).unwrap();
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    let summary = p.dir.join("summary.md");
    for name in ["github-actions.yml", "gitlab-ci.yml"] {
        let text = std::fs::read_to_string(format!("{EXAMPLES}/{name}")).unwrap();
        // keys only come from what keeps secrets there
        for l in text.lines().filter(|l| l.trim_start().starts_with("EXCALIPANEL_KEY:")) {
            assert!(l.contains("${{ secrets.") || l.contains("$EXCALIPANEL_"), "{l}");
        }
        let commands: Vec<&str> = text.lines().map(|l| l.trim().trim_start_matches("- ")).filter(|l| !l.starts_with('#') && (l.contains("excalipanel-sync ") || l.starts_with("sed "))).collect();
        assert_eq!(commands.iter().filter(|c| c.contains("excalipanel-sync ")).count(), 3, "{name}: {commands:?}");
        for round in 0..2 {
            for c in &commands {
                let key = if c.contains(" import ") { &p.admin } else { &p.reads };
                let mut r = Run::new("bash");
                r.args(["--noprofile", "--norc", "-eo", "pipefail", "-c", c]);
                let env = [("PATH", path.as_str()), ("IMAGE", "image"), ("GITHUB_STEP_SUMMARY", summary.to_str().unwrap()), ("EXCALIPANEL_ADDRESS", &p.s.address), ("EXCALIPANEL_LANDSCAPE", &p.l), ("EXCALIPANEL_KEY", &key.key)];
                let s = p.run(r, if c.contains(" check ") { &env[..3] } else { &env }, &key.key);
                assert_eq!(s.code, 0, "{name}: {c}\n{}{}", s.out, s.err);
                // the first round of the first one is the only one that changes something
                assert!(!c.contains(" import ") || s.out.contains("Imported.") == (round == 0 && name.starts_with("github")), "{name} {round}: {}", s.out);
            }
        }
    }
    assert_eq!(p.seq(), 1);
    assert!(std::fs::read_to_string(summary).unwrap().contains("    + object “Shop”"));
}
