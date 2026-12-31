//! `excalipanel-cli` with a real server: what it reads and changes there, and with whose rights (D06).

mod support;
use excalidraw_rs::architecture::*;
use excalipanel_cli::{Around, Said, run};
use std::path::PathBuf;
use support::*;

const SHOP: &str = "excalipanel: 1\nteams:\n  Orders:\nsystems:\n  Shop:\n    owner: Orders\n    apps:\n      API: { caption: Knows the prices }\n      Web: { uses: { API: Asks for goods } }\nrules:\n  Apps say what they are:\n    why: So that others can find them\n    kind: has\n    of: { kinds: [app] }\n    needs: [caption]\n";

struct Place {
    s: Server,
    l: Id,
    admin: Program,
    reads: Program,
    /// For another landscape of the same organization, and for one of another.
    others: [Program; 2],
    dir: PathBuf,
}

fn place(name: &str) -> Place {
    let s = Server::with(folder(name), |c| c.limits = excalipanel_service::keys::Limits::parse("import=100").unwrap());
    let (ann, bob) = (s.user("Ann"), s.user("Bob"));
    let (o, p) = (ann.organization("Acme"), bob.organization("Other"));
    let l = ann.publish(&o, &Project::empty("Shop", "Main"));
    let (l2, l3) = (ann.publish(&o, &Project::empty("Second", "Main")), bob.publish(&p, &Project::empty("Third", "Main")));
    let (admin, reads) = (ann.program(&o, "Build", "admin", &[&l]), ann.program(&o, "Review", "read", &[&l]));
    let others = [ann.program(&o, "Second", "admin", &[&l2]), bob.program(&p, "Third", "admin", &[&l3])];
    let dir = folder(&format!("{name}-files"));
    std::fs::write(dir.join("excalipanel.yaml"), "excalipanel: 1\ninclude: parts/*.yaml\n").unwrap();
    std::fs::create_dir_all(dir.join("parts")).unwrap();
    std::fs::write(dir.join("parts/shop.yaml"), SHOP.replace("excalipanel: 1\n", "")).unwrap();
    std::fs::write(dir.join("private.txt"), "nobody asked for this").unwrap();
    Place { s, l, admin, reads, others, dir }
}

impl Place {
    fn run(&self, k: &Program, args: &[&str]) -> Said {
        let env = |n: &str| match n {
            "EXCALIPANEL_ADDRESS" => Some(self.s.address.clone()),
            "EXCALIPANEL_LANDSCAPE" => Some(self.l.clone()),
            "EXCALIPANEL_KEY" => Some(k.key.clone()),
            _ => None,
        };
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        let s = run(&args, &Around { env: &env, here: &self.dir, color: false });
        assert!(!s.out.contains(&k.key) && !s.err.contains(&k.key), "{}{}", s.out, s.err);
        s
    }

    fn seq(&self) -> u64 {
        self.s.s.store.seq(&self.l).unwrap()
    }
}

#[test]
fn a_landscape_is_looked_at_and_changed() {
    let p = place("v1-cli");
    // several files go there as one, by whoever may
    let d = p.run(&p.reads, &["diff", "excalipanel.yaml", "--server"]);
    assert!(d.code == 0 && d.out.contains("+ object “API”"), "{}{}", d.out, d.err);
    assert_eq!(p.seq(), 0);
    assert_eq!(p.run(&p.reads, &["apply", "excalipanel.yaml", "--server"]).code, 3);
    let d = p.run(&p.admin, &["apply", "excalipanel.yaml", "--server"]);
    assert!(d.code == 0 && d.out.contains("Imported."), "{}{}", d.out, d.err);
    let after = p.seq();
    assert!(after > 0);
    let d = p.run(&p.admin, &["apply", "excalipanel.yaml", "--server"]);
    assert!(d.code == 0 && d.out.contains("There's nothing to change."), "{}{}", d.out, d.err);
    assert_eq!(p.seq(), after);

    // all else is done with what's there
    let d = p.run(&p.reads, &["needs", "Web", "--server"]);
    assert!(d.code == 0 && d.out.contains(" 1 Shop / API  Orders"), "{}{}", d.out, d.err);
    let d = p.run(&p.reads, &["check", "--rules", "--server", "--fail-on", "medium"]);
    assert!(d.code == 5 && d.out.contains("“Shop / Web” has no caption"), "{}{}", d.out, d.err);
    let d = p.run(&p.reads, &["export", "--server"]);
    assert!(d.out.contains("Knows the prices"), "{}{}", d.out, d.err);

    // what's gone in the files goes there too, if that's said
    std::fs::write(p.dir.join("parts/shop.yaml"), SHOP.replace("excalipanel: 1\n", "").replace("      Web: { uses: { API: Asks for goods } }\n", "")).unwrap();
    let d = p.run(&p.reads, &["diff", "excalipanel.yaml", "--server", "--remove"]);
    assert!(d.code == 0 && d.out.contains("- object “Web”") && d.out.contains("1 gone"), "{}{}", d.out, d.err);
    let d = p.run(&p.admin, &["apply", "excalipanel.yaml", "--server", "--remove"]);
    assert!(d.code == 0, "{}{}", d.out, d.err);
    assert_eq!(p.run(&p.reads, &["show", "Web", "--server"]).code, 1);

    // a mistake says in which of the files it is
    std::fs::write(p.dir.join("parts/shop.yaml"), "systems:\n  Shop:\n    uses:\n      Nowhere: asks\n").unwrap();
    let d = p.run(&p.admin, &["apply", "excalipanel.yaml", "--server"]);
    assert!(d.code == 2 && d.err.contains("parts/shop.yaml:4: "), "{} {}", d.code, d.err);
}

#[test]
fn nobody_else_gets_there() {
    let p = place("v1-cli-others");
    for k in &p.others {
        for a in [&["search", "shop", "--server"][..], &["diff", "excalipanel.yaml", "--server"], &["apply", "excalipanel.yaml", "--server"], &["export", "--server"]] {
            let d = p.run(k, a);
            assert_eq!((d.code, d.out.as_str()), (3, ""), "{a:?} {}", d.err);
        }
    }
    assert_eq!(p.seq(), 0);
    let d = p.run(&p.reads, &["search", "shop", "--server", "--draft", "nothing"]);
    assert_eq!(d.code, 1, "{}", d.err);
}
