//! I12 and I13: both clients are built and go through the same tour against a real server.

mod support;
use serde_json::json;
use std::path::PathBuf;
use std::process::Command;
use support::*;

fn clients() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("clients")
}

fn run(what: &str, args: &[&str], dir: &str, env: &[(&str, &str)]) -> String {
    let mut c = Command::new(what);
    c.args(args).current_dir(clients().join(dir)).envs(env.iter().copied());
    let o = c.output().unwrap_or_else(|e| panic!("{what}: {e}"));
    let said = format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    assert!(o.status.success(), "{what} {args:?}\n{said}");
    said
}

/// A server, a key for admins and one that reads, as the tours want them.
fn tour(name: &str, go: impl FnOnce(&[(&str, &str)]) -> String) {
    let s = Server::start(name);
    let ann = s.user("Ann");
    let o = ann.organization("Acme");
    let (k, r) = (ann.program(&o, "Tour", "admin", &[]), ann.program(&o, "Reader", "read", &[]));
    let said = go(&[("EXCALIPANEL_ADDRESS", &s.address), ("EXCALIPANEL_KEY", &k.key), ("EXCALIPANEL_READ_KEY", &r.key), ("NO_PROXY", "127.0.0.1"), ("no_proxy", "127.0.0.1")]);
    assert!(said.contains("Made 4 objects") && !said.contains(&k.key), "{said}");
    // it did something, and nothing of it is left
    assert_eq!(ann.get(&format!("/organizations/{o}/landscapes")).ok(), json!([]));
    let u = ann.get(&format!("/organizations/{o}/usage")).ok();
    assert!(u["days"].as_array().unwrap().iter().any(|d| d["key"] == k.id.as_str() && d["meter"] == "export"));
}

#[test]
#[ignore = "needs node, and packages from npm"]
fn typescript_goes_on_the_tour() {
    run("npm", &["ci", "--no-audit", "--no-fund"], "typescript", &[]);
    run("npx", &["tsc"], "typescript", &[]);
    run("npx", &["tsc", "-p", "examples"], "typescript", &[]);
    tour("clients-ts", |env| run("node", &["examples/tour.ts"], "typescript", env));
}

#[test]
#[ignore = "needs a JDK and Maven, and packages from Maven Central"]
fn java_goes_on_the_tour() {
    run("mvn", &["-q", "-B", "package", "dependency:copy-dependencies"], "java", &[]);
    tour("clients-java", |env| run("java", &["-cp", "target/classes:target/dependency/*", "examples/Tour.java"], "java", env));
}

#[test]
#[ignore = "needs node"]
fn they_go_by_the_description() {
    run("node", &["generate.mjs", "--check"], "", &[]);
}
