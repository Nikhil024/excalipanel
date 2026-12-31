//! What C4 has besides systems, apps and components, for other programs and in links: environments, instances, code, landscape and
//! deployment diagrams, kinds of apps, and flows by themselves.

mod support;
use excalidraw_rs::architecture::*;
use excalipanel_service::shown::Shown;
use excalipanel_service::v1::openapi;
use serde_json::{Value, json};
use support::*;

const EXPLORE: &str = include_str!("../../assets/architecture/templates/explore.excalipanel");

fn items(v: &Value) -> &Vec<Value> {
    v["items"].as_array().unwrap()
}

#[track_caller]
fn fits(v: &Value, schema: &str) {
    let mut s = json!({ "$ref": format!("#/components/schemas/{schema}") });
    s["components"] = openapi()["components"].clone();
    let j = jsonschema::draft202012::new(&s).unwrap();
    let wrong: Vec<String> = j.iter_errors(v).map(|e| format!("{} at {}", e, e.instance_path())).collect();
    assert!(wrong.is_empty(), "{schema}: {wrong:#?}\n{v:#}");
}

#[test]
fn programs_say_what_runs_where() {
    let s = Server::start("v1-c4");
    let ann = s.user("Ann");
    let o = ann.organization("Acme");
    let l = ann.landscape(&o);
    let k = ann.program(&o, "Sync", "write", &[]);
    let at = |rest: &str| format!("/landscapes/{l}{rest}");
    let post = |rest: &str, v: Value| k.send("POST", &at(rest), Some(v));
    fits(&post("/environments", json!({ "id": "live", "name": "Live", "color": "#2f9e44" })).ok(), "Environment");
    post("/environments", json!({ "id": "test", "name": "Test" })).ok();
    for v in [
        json!({ "id": "sys", "name": "Till system", "kind": "system" }), json!({ "id": "web", "name": "Web", "kind": "app", "subtype": "web-app", "parent": "sys" }), json!({ "id": "data", "name": "Data", "kind": "store", "subtype": "database", "parent": "sys" }),
        json!({ "id": "part", "name": "Part", "kind": "component", "parent": "web" }), json!({ "id": "class", "name": "Total", "kind": "code", "subtype": "class", "parent": "part" }),
        json!({ "id": "cluster", "name": "Cluster", "kind": "node", "subtype": "cluster", "parent": "live", "count": 2 }),
        json!({ "id": "web-1", "name": "", "kind": "instance", "of": "web", "parent": "cluster", "count": 3 }), json!({ "id": "data-1", "name": "", "kind": "instance", "of": "data", "parent": "cluster" }),
    ] {
        let a = post("/objects", v.clone());
        assert_eq!(a.status, 201, "{v}: {}", a.text);
        fits(&a.json, "Object");
    }
    post("/connections", json!({ "id": "reads", "name": "Reads", "from": "web", "to": "data" })).ok();
    assert_eq!(k.get(&at("/objects/web-1")).ok()["name"], "Web");
    k.send("PATCH", &at("/objects/web"), Some(json!({ "name": "Shop front" }))).ok();
    assert_eq!(k.get(&at("/objects/web-1")).ok()["name"], "Shop front", "it follows");
    // found by what's new
    for (q, n) in [("environment=live", 3), ("environment=live&type=instance", 2), ("of=web", 1), ("subtype=database", 2), ("type=code", 1)] {
        assert_eq!(items(&k.get(&at(&format!("/objects?{q}"))).ok()).len(), n, "{q}");
    }
    let wrong = |a: Answer| (a.status, a.json["wrong"]["field"].as_str().unwrap_or_default().to_string());
    assert_eq!(wrong(k.send("PATCH", &at("/objects/web-1"), Some(json!({ "name": "Other" })))), (422, "name".into()));
    assert_eq!(wrong(post("/objects", json!({ "name": "x", "kind": "instance", "of": "web", "parent": "live" }))), (422, "parent".into()));
    assert_eq!(wrong(k.send("PATCH", &at("/objects/data"), Some(json!({ "subtype": "web-app" })))), (422, "subtype".into()));
    // compared
    let d = k.get(&at("/deployments")).ok();
    items(&d).iter().for_each(|d| fits(d, "Deployment"));
    let of = |id: &str| items(&d).iter().find(|x| x["object"] == id).unwrap()["environments"].clone();
    assert_eq!((&of("web")[0]["state"], &of("web")[0]["instances"], &of("web")[1]["state"]), (&json!("runs"), &json!(["web-1"]), &json!("missing")));
    assert_eq!(items(&k.get(&at("/deployments?missing=true")).ok()).len(), 2);
    // who can only read the first version of our schema is told, in place of getting something that can't be read
    for (version, state) in [(1, "failed"), (2, "done")] {
        let j = k.send("POST", &at("/exports"), Some(json!({ "format": "json", "schemaVersion": version }))).json;
        let begun = std::time::Instant::now();
        let j = loop {
            let j = k.get(&at(&format!("/jobs/{}", j["id"].as_str().unwrap()))).ok();
            if ["done", "failed"].contains(&j["state"].as_str().unwrap()) || begun.elapsed().as_secs() > 60 {
                break j;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        };
        assert_eq!(j["state"], state, "{j}");
    }
    // diagrams
    let a = post("/diagrams", json!({ "id": "where", "name": "Where", "scope": "sys", "level": "deployment", "environment": "live", "key": { "x": 0, "y": 900 }, "fill": true })).ok();
    fits(&a, "DiagramInfo");
    assert_eq!((a["objects"].as_u64(), a["connections"].as_u64(), a["environment"].as_str()), (Some(3), Some(1), Some("live")));
    let a = post("/diagrams", json!({ "id": "all", "name": "All", "scope": l })).ok();
    assert_eq!((a["objects"].as_u64(), a["level"].as_str(), a["domain"].as_str()), (Some(0), Some("landscape"), Some("")));
    fits(&post("/diagram-groups", json!({ "id": "maps", "name": "Maps", "scope": l })).ok(), "DiagramGroup");
    assert_eq!(k.send("PATCH", &at("/diagrams/all"), Some(json!({ "group": "maps" }))).ok()["group"], "maps");
    let c = post("/diagrams/all/fill", json!({})).ok();
    assert!(c["placements"].as_object().unwrap().values().any(|p| p["object"] == "sys"));
    assert_eq!(wrong(post("/diagrams", json!({ "name": "No", "scope": "sys", "level": "deployment" }))), (422, "environment".into()));
    assert_eq!(items(&k.get(&at("/diagrams?environment=live")).ok()).len(), 1);
    let t = k.get(&at("/diagrams/where/mermaid"));
    assert!(t.status == 200 && t.text.starts_with("C4Deployment"), "{}", t.text);
    k.send("PATCH", &at("/diagrams/where"), Some(json!({ "key": null }))).ok();
    assert!(k.get(&at("/diagrams/where")).ok()["key"].is_null());
    // with the app its instances go, and with the environment all that's in it
    k.send("DELETE", &at("/objects/data"), None);
    assert_eq!(k.get(&at("/objects/data-1")).status, 404);
    assert_eq!(k.send("DELETE", &at("/environments/live"), None).status, 204);
    assert_eq!([k.get(&at("/objects/cluster")).status, k.get(&at("/diagrams/where")).status, k.get(&at("/objects/web")).status], [404, 404, 200]);
}

/// A landscape on a server has all of it for somebody else who opens it, and links show what's theirs.
#[test]
fn all_of_it_is_shared_and_shown() {
    let p = Project::parse(EXPLORE).unwrap();
    let s = Server::start("v1-c4-shared");
    let ann = s.user("Ann");
    let o = ann.organization("Acme");
    let l = ann.publish(&o, &p);
    let m = ann.open(&l).p.model;
    assert_eq!((m.environments.len(), m.objects.len(), m.diagrams.len()), (p.model.environments.len(), p.model.objects.len(), p.model.diagrams.len()));
    let k = ann.program(&o, "Report", "read", &[&l]);
    let f = m.flows.keys().next().unwrap().clone();
    let t = k.get(&format!("/landscapes/{l}/flows/{f}/dynamic"));
    assert!(t.status == 200 && t.text.starts_with("C4Dynamic"), "{}", t.text);

    let shown = |what: Scope| Shown::new(&m, &what, false, None, false, "salt").unwrap();
    let read = |x: &Shown| serde_json::from_str::<Value>(&x.json).unwrap();
    let all = read(&shown(Scope::Landscape));
    assert_eq!((all["environments"].as_array().unwrap().len(), all["diagrams"].as_array().unwrap().len()), (2, m.diagrams.len()));
    let live = m.diagrams.values().find(|d| d.name == "The store, live").unwrap();
    // a link to one deployment diagram has what's on it, and nothing of the other environment
    let x = shown(Scope::Diagram(live.id.clone()));
    let one = read(&x);
    assert_eq!(one["environments"].as_array().unwrap().iter().map(|e| e["name"].as_str().unwrap()).collect::<Vec<_>>(), ["Live"]);
    assert!(!x.json.contains("Test server") && !x.json.contains("Staging") && !x.json.contains("PriceCheck"), "{}", x.json);
    let web = one["objects"].as_array().unwrap().iter().find(|o| o["kind"] == "instance" && o["name"] == "Storefront").unwrap();
    assert_eq!((web["word"].as_str(), web["count"].as_u64()), (Some("Web app instance"), Some(3)));
    let of = one["objects"].as_array().unwrap().iter().find(|o| o["id"] == web["of"]).unwrap();
    assert_eq!((&of["name"], &of["whole"]), (&json!("Storefront"), &json!(false)), "only what the diagram says");
    // its picture is the one that the app draws
    let name = x.name_for(Kind::Diagram, &live.id).unwrap();
    let svg = x.picture(&name, false, &|_| Ok(None)).unwrap();
    assert!(svg.starts_with("<svg") && svg.len() > 5000);
    // the landscape diagram is there for the whole landscape, and for nobody with less
    let everything = m.diagrams.values().find(|d| d.level == Level::Landscape).unwrap();
    assert!(shown(Scope::Landscape).name_for(Kind::Diagram, &everything.id).is_some());
    let domain = shown(Scope::Domain(m.domains.keys().next().unwrap().clone()));
    assert!(domain.name_for(Kind::Diagram, &everything.id).is_none());
    assert!(shown(Scope::Diagram(everything.id.clone())).picture(&shown(Scope::Diagram(everything.id.clone())).name_for(Kind::Diagram, &everything.id).unwrap(), true, &|_| Ok(None)).unwrap().len() > 3000);
}
