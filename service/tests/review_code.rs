//! What a review of the rules and of files from others found, as it is at a server.

mod support;
use excalidraw_rs::architecture::*;
use serde_json::json;
use support::*;

/// What one sends for an import is read by threads that are for everybody. None of these files may end the server or keep it busy.
#[test]
fn files_of_others_do_not_end_the_server() {
    let s = Server::with(folder("review-hostile"), |c| c.limits = excalipanel_service::keys::Limits::parse("import=100").unwrap());
    let ann = s.user("Ann");
    let o = ann.organization("Acme");
    let l = ann.publish(&o, &Project::empty("Shop", "Main"));
    let k = ann.program(&o, "Build", "admin", &[&l]);
    let auth = format!("Bearer {}", k.key);
    let n = 200_000;
    let files = [
        ("steps", format!("model {{ a = system 'A'\n b = system 'B' }}\nviews {{ dynamic view x {{ {} }} }}", "parallel { ".repeat(n))),
        ("a block that never ends", "model { a = system 'A' { style { color red".into()),
        ("constants", format!("workspace {{\n!const A \"{}\"\nmodel {{\n{}}}\n}}", "x".repeat(100_000), "p = person \"${A}\"\n".repeat(20_000))),
        ("nodes", format!("workspace {{\nmodel {{\ndeploymentEnvironment \"E\" {{\n{}}}\n}}\n}}", "deploymentNode \"N\" {\n".repeat(60_000))),
        ("yaml", format!("excalipanel: 1\nsystems:{}\n", " {a:".repeat(50_000))),
    ];
    for (what, text) in files {
        let a = http("POST", &format!("{}/api/v1/landscapes/{l}/imports/check", s.address), &[("authorization", &auth)], Some(("text/plain", text.as_bytes())));
        assert_eq!((a.status, a.json["fine"].as_bool()), (200, Some(false)), "{what}: {}", a.text.chars().take(300).collect::<String>());
    }
    assert_eq!(k.get(&format!("/landscapes/{l}/rules")).status, 200);
}

/// A name with signs in it that mean something in patterns can be left as it is through the API as well, and nothing wrong is kept.
#[test]
fn rules_that_take_too_much_are_refused() {
    let s = Server::start("review-rules");
    let ann = s.user("Ann");
    let o = ann.organization("Acme");
    let l = ann.publish(&o, &Project::empty("Shop", "Main"));
    let k = ann.program(&o, "Sync", "write", &[&l]);
    let at = |rest: &str| format!("/landscapes/{l}{rest}");
    let rule = |like: String| json!({ "name": "R", "severity": "low", "check": { "kind": "names", "like": like } });
    for like in [r"(\w{500}){500}".to_string(), "(".repeat(900), "a".repeat(5000)] {
        let a = k.send("POST", &at("/rules"), Some(rule(like)));
        assert_eq!(a.status, 400, "{}", a.text);
    }
    assert_eq!(k.send("POST", &at("/rules"), Some(rule("^[A-Z]".into()))).status, 201);
}
