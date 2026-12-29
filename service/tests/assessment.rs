//! What's handed over to somebody who assesses security (I18): the files in `examples/assessment` are what the example really gives, they've
//! nothing in them that isn't to be told, and the little program there reads them.

mod support;
use excalidraw_rs::architecture::*;
use serde_json::{Value, json};
use std::path::PathBuf;
use support::*;

fn at(file: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/assessment").join(file)
}

fn read(file: &str) -> Value {
    serde_json::from_str(&std::fs::read_to_string(at(file)).unwrap()).unwrap()
}

/// The example, with something in every place that isn't to be told.
fn landscape(s: &Server) -> (User, Id, Id) {
    let ann = s.user("Ann");
    let o = ann.organization("Acme");
    let p = Project::parse(include_str!("../../assets/architecture/checkout.excalipanel")).unwrap();
    let l = ann.publish(&o, &p);
    let private = json!({
        "description": "Ask zoe@example.com", "links": [{ "id": "private", "name": "Private-board", "url": "https://user:Private-word@board.example.com" }], "externalId": "Private-external", "handles": ["Private-handle"],
        "labels": { "cmdb": "Private-label" },
    });
    let decision = Decision { id: "d1".into(), title: "Private-decision".into(), ..Default::default() };
    ann.open(&l).does(vec![patch(Kind::Object, "shop", private), Command::Put { record: Record::Decision(decision.into()) }]).ok();
    (ann, o, l)
}

fn export(u: &User, l: &str) -> Value {
    let mut v = u.get(&format!("/landscapes/{l}/export")).ok();
    // another one each time
    v["source"]["project"] = json!("project-1");
    v
}

/// `EXCALIPANEL_WRITE=1` writes the export anew. `assessment.py make` makes the context of it.
#[test]
fn the_export_is_what_the_example_gives() {
    let s = Server::start("assessment");
    let (ann, _, l) = landscape(&s);
    let text = serde_json::to_string_pretty(&export(&ann, &l)).unwrap() + "\n";
    if std::env::var_os("EXCALIPANEL_WRITE").is_some() {
        std::fs::write(at("landscape.json"), &text).unwrap();
        panic!("written");
    }
    assert_eq!(std::fs::read_to_string(at("landscape.json")).unwrap(), text);
    // what's private is out of it before the program even sees it
    assert!(!text.contains("zoe@") && !text.contains("Private-word") && !text.contains("Private-decision"));
}

/// The mapping is complete, and there's nothing else.
#[test]
fn the_context_tells_this_and_no_more() {
    let (from, to) = (read("landscape.json"), read("context.json"));
    let j = jsonschema::draft202012::new(&read("context.schema.json")).unwrap();
    let wrong: Vec<String> = j.iter_errors(&to).map(|e| format!("{e} at {}", e.instance_path())).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
    let ids = |v: &Value| v.as_array().unwrap().iter().map(|x| x["id"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert_eq!((ids(&from["objects"]), ids(&from["connections"]), ids(&from["domains"])), (ids(&to["parts"]), ids(&to["connections"]), ids(&to["domains"])));
    for (a, b) in [("objects", "parts"), ("connections", "connections")] {
        for (x, y) in from[a].as_array().unwrap().iter().zip(to[b].as_array().unwrap()) {
            for (k, l) in [("name", "name"), ("type", "type"), ("domain", "domain"), ("parent", "within"), ("from", "from"), ("to", "to"), ("via", "via")] {
                assert_eq!(x.get(k), y.get(l).filter(|v| x.get(k).is_some() || **v != json!("")), "{k} of {}", x["id"]);
            }
            let len = |v: &Value, k: &str| v[k].as_array().map_or(0, Vec::len);
            assert_eq!((len(x, "tags"), len(x, "technologies"), x["external"].as_bool().unwrap_or(false)), (len(y, "tags"), len(y, "technologies"), y["external"].as_bool().unwrap_or(false)));
        }
    }
    let text = to.to_string();
    for private in ["Private-", "zoe", "description", "caption", "Storefront", "team", "http", "flow", "diagram", "project-1", "\"x\"", "created"] {
        assert!(!text.contains(private), "{private}");
    }
}

/// Whoever is given a key that reads one landscape gets the same from the API, and nothing beyond that.
#[test]
fn a_key_for_one_landscape_is_the_boundary() {
    let s = Server::start("assessment-key");
    let (ann, o, l) = landscape(&s);
    let other = ann.landscape(&o);
    let k = ann.program(&o, "Assessment", "read", &[&l]);
    let context = read("context.json");
    let got = k.get(&format!("/landscapes/{l}/objects?limit=200")).ok();
    let names = |v: &Value| v.as_array().unwrap().iter().map(|x| (x["id"].to_string(), x["name"].to_string())).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(names(&got["items"]), names(&context["parts"]));
    for p in context["parts"].as_array().unwrap() {
        let x = k.get(&format!("/landscapes/{l}/objects/{}", p["id"].as_str().unwrap())).ok();
        assert_eq!((&x["name"], &x["kind"], &x["domain"]), (&p["name"], &p["type"], &p["domain"]));
    }
    let before = ann.open(&l).seq;
    let new = json!({ "name": "x", "kind": "system" });
    assert_eq!(k.send("POST", &format!("/landscapes/{l}/objects"), Some(new)).status, 403);
    assert_eq!((k.send("DELETE", &format!("/landscapes/{l}/objects/shop"), None).status, ann.open(&l).seq), (403, before));
    let (x, y) = (k.get(&format!("/landscapes/{other}/objects")), k.get("/landscapes/nothing/objects"));
    assert_eq!((x.status, x.text), (404, y.text));
    // taken back, it ends at once
    ann.send("DELETE", &format!("/organizations/{o}/keys/{}", k.id), None);
    assert_eq!(k.get(&format!("/landscapes/{l}/objects")).status, 401);
}

/// The program of the example, as somebody uses it.
///
///     cargo test -p excalipanel-service --test assessment -- --ignored
#[test]
#[ignore = "needs python3"]
fn the_little_program_reads_it() {
    let own = folder("assessment");
    let run = |args: &[&str]| {
        let o = std::process::Command::new("python3").arg(at("assessment.py")).args(args).output().unwrap();
        (o.status.code(), String::from_utf8(o.stdout).unwrap(), String::from_utf8(o.stderr).unwrap())
    };
    let path = |f: &str| at(f).to_str().unwrap().to_string();
    let (code, made, e) = run(&["make", &path("landscape.json")]);
    assert_eq!(code, Some(0), "{e}");
    if std::env::var_os("EXCALIPANEL_WRITE").is_some() {
        std::fs::write(at("context.json"), &made).unwrap();
    }
    assert_eq!(std::fs::read_to_string(at("context.json")).unwrap(), made);
    let (code, told, _) = run(&["read", &path("context.json")]);
    let told: Value = serde_json::from_str(&told).unwrap();
    println!("{told:#}");
    assert_eq!((code, told["parts"].as_u64(), told["connections"].as_u64()), (Some(0), Some(12), Some(11)));
    assert!(told["tagged"].as_object().unwrap().contains_key("Data: Card data") && !told["stores"].as_array().unwrap().is_empty() && !told["crossing"].as_array().unwrap().is_empty());
    // with texts, if somebody says so
    let (_, texts, _) = run(&["make", "--with-texts", &path("landscape.json")]);
    assert!(texts.contains("\"caption\"") && !texts.contains("Private-label") && serde_json::from_str::<Value>(&texts).unwrap()["about"]["texts"] == true);
    // what isn't whole, or has more in it than it's to have, is refused
    let good = read("context.json");
    type Change = fn(&mut Value);
    let changes: [(&str, Change); 8] = [
        ("owner", |v| v["parts"][0]["owner"] = json!("Zoe")), ("version 2", |v| v["version"] = json!(2)), ("mail", |v| v["parts"][0]["name"] = json!("zoe@example.com")),
        ("password", |v| v["parts"][0]["name"] = json!("https://a:b@example.com")), ("to of", |v| v["connections"][0]["to"] = json!("nothing")), ("twice", |v| v["parts"][1]["id"] = v["parts"][0]["id"].clone()),
        ("in itself", |v| { v["parts"][0]["within"] = v["parts"][0]["id"].clone(); }), ("texts", |v| v["parts"][0]["description"] = json!("Words")),
    ];
    for (why, f) in changes {
        let mut v = good.clone();
        f(&mut v);
        let file = own.join("bad.json");
        std::fs::write(&file, v.to_string()).unwrap();
        let (code, out, e) = run(&["read", file.to_str().unwrap()]);
        assert!(code == Some(1) && out.is_empty() && e.contains(why) && !e.contains("Traceback"), "{why}: {e}");
    }
}
