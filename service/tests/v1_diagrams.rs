//! Diagrams, what's on them, and flows, for other programs (I05).

#[path = "../../tests/support/mod.rs"]
mod app;
mod desk;
mod support;
use excalidraw_rs::architecture::picture::{self, Look, Shown};
use excalidraw_rs::architecture::shared::Deed;
use excalidraw_rs::architecture::*;
use excalipanel_service::v1::openapi;
use serde_json::{Value, json};
use support::*;

struct Place {
    s: Server,
    ann: User,
    o: Id,
    l: Id,
    /// Reads and changes.
    k: Program,
}

/// The checkout, whose ids are words, and a key that changes it.
fn place(name: &str) -> Place {
    let s = Server::start(name);
    let ann = s.user("Ann");
    let o = ann.organization("Acme");
    let l = ann.publish(&o, &Project::parse(include_str!("../../assets/architecture/checkout.excalipanel")).unwrap());
    let k = ann.program(&o, "Sync", "write", &[]);
    Place { s, ann, o, l, k }
}

impl Place {
    fn at(&self, rest: &str) -> String {
        format!("/landscapes/{}{rest}", self.l)
    }
    fn get(&self, rest: &str) -> Value {
        self.k.get(&self.at(rest)).ok()
    }
    fn send(&self, method: &str, rest: &str, body: Value) -> Answer {
        self.k.send(method, &self.at(rest), Some(body))
    }
    /// As somebody who has seen a revision.
    fn since(&self, revision: u64, rest: &str, body: Value) -> Answer {
        self.k.with("PATCH", &self.at(rest), Some(body), &[("expected-revision", &revision.to_string())])
    }
    fn revision(&self) -> u64 {
        self.k.get(&self.at("/diagrams")).header("revision").unwrap().parse().unwrap()
    }
    fn model(&self) -> Model {
        self.ann.open(&self.l).p.model
    }
    fn draft(&self, id: &str) {
        self.ann.open(&self.l).ask(Deed::NewDraft { id: Some(id.into()), name: "Try".into(), description: String::new() }).ok();
    }
}

#[track_caller]
fn fits(v: &Value, schema: &str) {
    let mut s = json!({ "$ref": format!("#/components/schemas/{schema}") });
    s["components"] = openapi()["components"].clone();
    let j = jsonschema::draft202012::new(&s).unwrap();
    let wrong: Vec<String> = j.iter_errors(v).map(|e| format!("{} at {}", e, e.instance_path())).collect();
    assert!(wrong.is_empty(), "{schema}: {wrong:#?}\n{v:#}");
}

fn names(v: &Value) -> Vec<&str> {
    v["items"].as_array().unwrap().iter().map(|i| i["name"].as_str().unwrap()).collect()
}

fn told(f: &Value) -> Vec<String> {
    let steps: Vec<Step> = serde_json::from_value(f["steps"].clone()).unwrap();
    let n = flows::numbers(&steps);
    flows::all(&steps).into_iter().map(|s| format!("{} {}", n[&s.id], s.id)).collect()
}

/// A file as it is, and what it's said to be.
fn file(k: &Program, path: &str) -> (Vec<u8>, String) {
    let mut a = ureq::get(format!("{}/api/v1{path}", k.address)).header("authorization", format!("Bearer {}", k.key)).call().unwrap();
    (a.body_mut().read_to_vec().unwrap(), a.headers()["content-type"].to_str().unwrap().into())
}

// ------------------------------------------------------------------- lists and groups

#[test]
fn diagrams_are_listed_and_grouped() {
    let p = place("v1-diagrams");
    let all = p.get("/diagrams");
    assert_eq!(names(&all), ["Business", "Inside the shop", "Orders API", "Support"]);
    fits(&all["items"][0], "DiagramInfo");
    assert_eq!((all["items"][0]["objects"].as_u64(), all["items"][0]["connections"].as_u64(), all["items"][0]["drawn"].as_u64(), all["items"][0]["flows"].as_u64()), (Some(4), Some(3), Some(1), Some(1)));
    assert!(all["items"][0].get("placements").is_none(), "what's on it is asked for by itself");
    for (q, n) in [
        ("scope=commerce", vec!["Business", "Support"]), ("scope=r-commerce", vec!["Business", "Support"]), ("scope=shop", vec!["Inside the shop"]), ("level=component", vec!["Orders API"]),
        ("domain=commerce&text=orders", vec!["Orders API"]), ("domain=payments", vec![]), ("object=bank", vec!["Business", "Orders API", "Support"]), ("object=bank&level=context", vec!["Business", "Support"]),
    ] {
        assert_eq!(names(&p.get(&format!("/diagrams?{q}"))), n, "{q}");
    }
    // groups, and the order that the app has them in
    let g = p.send("POST", "/diagram-groups", json!({ "id": "g1", "name": "For support", "scope": "commerce" }));
    assert_eq!((g.status, g.json["scope"].as_str()), (201, Some("r-commerce")), "{}", g.text);
    fits(&g.json, "DiagramGroup");
    let g2 = p.send("POST", "/diagram-groups", json!({ "name": "Later", "scope": "r-commerce" })).ok();
    assert_eq!(names(&p.get("/diagram-groups?scope=commerce")), ["For support", "Later"]);
    assert_eq!(names(&p.get("/diagram-groups?scope=shop")), [""; 0]);
    for (name, order) in [("Zoo", 0.0), ("Ant", 1.0)] {
        p.send("POST", "/diagrams", json!({ "name": name, "scope": "commerce", "group": "g1", "order": order })).ok();
    }
    p.send("PATCH", "/diagrams/support", json!({ "group": g2["id"], "order": 9 })).ok();
    assert_eq!(names(&p.get("/diagrams?grouped=true&scope=commerce")), ["Business", "Zoo", "Ant", "Support"]);
    // the pages of it fit together
    let (mut seen, mut next) = (vec![], String::new());
    loop {
        let v = p.get(&format!("/diagrams?grouped=true&limit=2{next}"));
        seen.extend(names(&v).into_iter().map(String::from));
        let Some(n) = v["next"].as_str() else { break };
        next = format!("&cursor={n}");
    }
    assert_eq!(seen, names(&p.get("/diagrams?grouped=true")));
    assert_eq!(names(&p.get("/diagrams?group=g1")), ["Ant", "Zoo"]);
    assert_eq!(p.send("PATCH", "/diagram-groups/g1", json!({ "name": "Help", "order": 5 })).ok()["name"], "Help");
    assert_eq!(p.get("/diagram-groups/g1/exists")["exists"], true);
    // a group is only for diagrams of its own scope
    let a = p.send("PATCH", "/diagrams/inside", json!({ "group": "g1" }));
    assert_eq!((a.status, a.json["wrong"]["field"].as_str()), (422, Some("group")), "{}", a.text);
    // the diagrams in it stay when it goes
    assert_eq!(p.k.send("DELETE", &p.at("/diagram-groups/g1"), None).status, 204);
    assert_eq!((p.get("/diagram-groups/g1/exists")["exists"].as_bool(), p.get("/diagrams?text=zoo")["items"][0]["group"].is_null()), (Some(false), true));
    assert_eq!(p.k.get(&p.at("/diagram-groups/g1")).status, 404);
}

#[test]
fn diagrams_come_and_go() {
    let p = place("v1-come-and-go");
    // laid out as the app does, with the lines between what's on it
    let d = p.send("POST", "/diagrams", json!({ "id": "all", "name": "  All   of it ", "scope": "shop", "content": { "place": ["web", "api", "db", "shopper"] } }));
    assert_eq!((d.status, d.json["name"].as_str(), d.json["level"].as_str(), d.json["order"].as_f64(), d.json["objects"].as_u64(), d.json["connections"].as_u64()), (201, Some("All of it"), Some("app"), Some(1.0), Some(4), Some(3)), "{}", d.text);
    fits(&d.json, "DiagramInfo");
    let m = p.model();
    let made = &m.diagrams["all"];
    let empty = Diagram { placements: Default::default(), edges: Default::default(), ..(**made).clone() };
    let mut n = 0;
    let own = lay_out(&m, &empty, &["web", "api", "db", "shopper"].map(Id::from), &|_| true, &mut || { n += 1; format!("n{n}") });
    let at = |p: &Placement| (p.object.clone(), p.x, p.y, p.width, p.height);
    let mut own: Vec<_> = own.iter().filter_map(|c| if let Command::Place { placement, .. } = c { Some(at(placement)) } else { None }).collect();
    let mut theirs: Vec<_> = made.placements.values().map(at).collect();
    own.sort_by(|a, b| a.0.cmp(&b.0));
    theirs.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(own, theirs);
    // what can't be
    for (body, status, field) in [
        (json!({ "name": "x", "scope": "shopper" }), 422, Some("scope")), (json!({ "name": "x", "scope": "nothing" }), 422, Some("scope")), (json!({ "name": " ", "scope": "shop" }), 422, Some("name")),
        (json!({ "name": "x", "scope": "shop", "colour": 1 }), 400, None), (json!({ "name": "x", "scope": "shop", "content": { "colour": 1 } }), 400, None), (json!({ "name": "x", "scope": "shop", "id": "a b" }), 400, None),
        (json!({ "name": "x", "scope": "commerce", "content": { "place": ["api"] } }), 422, None), (json!({ "id": "all", "name": "x", "scope": "shop" }), 422, Some("id")),
    ] {
        let a = p.send("POST", "/diagrams", body.clone());
        assert_eq!(a.status, status, "{body}: {}", a.text);
        assert!(field.is_none_or(|f| a.json["wrong"]["field"] == f), "{body}: {}", a.text);
    }
    // it can look into something else if all on it fits there
    let a = p.send("PATCH", "/diagrams/all", json!({ "scope": "commerce", "description": "Moved" }));
    assert_eq!(a.status, 422, "{}", a.text);
    assert_eq!(p.get("/diagrams/all")["description"], "", "nothing of it was done");
    let moved = p.send("PATCH", "/diagrams/orders", json!({ "scope": "worker" })).ok();
    assert_eq!((moved["scope"].as_str(), moved["level"].as_str()), (Some("worker"), Some("component")));
    assert_eq!(p.send("PATCH", "/diagrams/orders", json!({ "scope": null })).status, 400);
    // which one an object leads to
    assert_eq!(p.send("PATCH", "/diagrams/business", json!({ "landings": { "shop": "all" } })).ok()["landings"]["shop"], "all");
    assert_eq!(p.send("PATCH", "/diagrams/business", json!({ "landings": { "shop": null } })).ok()["landings"], json!({}));
    // its flows go with it, and what was on it stays
    assert_eq!(p.k.send("DELETE", &p.at("/diagrams/inside"), None).status, 204);
    assert_eq!((p.get("/diagrams/inside/exists")["exists"].as_bool(), p.get("/flows/flow-order/exists")["exists"].as_bool(), p.k.get(&p.at("/objects/web")).status), (Some(false), Some(false), 200));
    assert_eq!((p.k.get(&p.at("/diagrams/inside")).status, p.k.get(&p.at("/diagrams/inside/content")).status, p.k.send("DELETE", &p.at("/diagrams/inside"), None).status), (404, 404, 404));
    // as it was in a version, and in a proposal
    p.draft("try");
    p.send("POST", "/diagrams?draft=try", json!({ "id": "only-here", "name": "Only here", "scope": "shop" })).ok();
    assert_eq!((p.k.get(&p.at("/diagrams/only-here?draft=try")).status, p.k.get(&p.at("/diagrams/only-here")).status, p.k.get(&p.at("/diagrams/only-here?draft=other")).status), (200, 404, 404));
    assert_eq!(p.send("POST", "/diagrams?draft=other", json!({ "name": "x", "scope": "shop" })).status, 404);
}

// ----------------------------------------------------------------------------- content

#[test]
fn content_is_changed_piece_by_piece() {
    let p = place("v1-content");
    let c = p.get("/diagrams/business/content");
    assert_eq!((c["placements"].as_object().unwrap().len(), c["edges"].as_object().unwrap().len(), c["drawing"].as_array().unwrap().len()), (4, 3, 1));
    fits(&c, "Content");
    let note = c["drawing"][0]["id"].as_str().unwrap().to_string();
    let a = p.send("PATCH", "/diagrams/business/content", json!({
        "placements": {
            "business-shop": { "x": 500, "style": { "background": "#ffec99" } },
            // with a place of its own, and where there's room
            "here": { "object": "agent", "x": 60, "y": 700 },
        },
        "edges": { "business-buys": { "labelAt": 0.3, "route": "straight" }, "business-sends": null },
        "drawing": { "box": { "type": "rectangle", "x": 10, "y": 900, "width": 80, "height": 40 }, note.clone(): { "strokeColor": "#e03131" } },
        "under": { "back": { "type": "ellipse", "x": 0, "y": 0, "width": 9, "height": 9 } },
        "background": "#f8f9fa",
    }));
    let v = a.clone().ok();
    fits(&v, "Content");
    assert_eq!((v["placements"]["business-shop"]["x"].as_f64(), v["placements"]["business-shop"]["y"].as_f64(), v["placements"]["business-shop"]["style"]["background"].as_str()), (Some(500.0), Some(120.0), Some("#ffec99")));
    assert_eq!((v["placements"]["here"]["width"].as_f64(), v["edges"]["business-buys"]["labelAt"].as_f64()), (Some(240.0), Some(0.3)));
    // the line of what's new is drawn, and what was taken off stays off
    let lines: Vec<&str> = v["edges"].as_object().unwrap().values().map(|e| e["connection"].as_str().unwrap()).collect();
    assert!(lines.contains(&"asks") && !lines.contains(&"sends"), "{lines:?}");
    let drawn: Vec<&str> = v["drawing"].as_array().unwrap().iter().map(|e| e["id"].as_str().unwrap()).collect();
    assert_eq!((drawn, v["under"][0]["id"].as_str(), v["background"].as_str()), (vec![note.as_str(), "box"], Some("back"), Some("#f8f9fa")));
    assert_eq!((v["drawing"][0]["strokeColor"].as_str(), &v["drawing"][0]["text"]), (Some("#e03131"), &c["drawing"][0]["text"]));
    // null brings back what's there by default, an element can go behind, and lines only come if they're wanted
    let v = p.send("PATCH", "/diagrams/business/content", json!({
        "placements": { "business-shop": { "style": null }, "here": null }, "under": { "box": {}, "back": null }, "background": null, "lines": false, "edges": { "again": { "connection": "sends" } },
    })).ok();
    assert!(v["placements"]["business-shop"].get("style").is_none() && v["placements"].get("here").is_none() && v["background"].is_null());
    assert_eq!((v["under"][0]["id"].as_str(), v["under"].as_array().unwrap().len(), v["drawing"].as_array().unwrap().len()), (Some("box"), 1, 1));
    assert_eq!((v["edges"]["again"]["from"].as_str(), v["edges"]["again"]["to"].as_str()), (Some("business-shop"), Some("business-mail")));
    assert_eq!(v["edges"].as_object().unwrap().len(), 3, "a line goes with its end");
    // asking again for the same changes nothing
    let r = p.revision();
    p.send("PATCH", "/diagrams/business/content", json!({ "background": null, "place": ["shop"], "placements": { "business-shop": { "x": 500 } } })).ok();
    assert_eq!(p.revision(), r);
    // a text is as large as it's drawn
    let v = p.send("PATCH", "/diagrams/support/content", json!({ "drawing": { "words": { "type": "text", "text": "Who helps whom", "x": 60, "y": 20 } } })).ok();
    let w = &v["drawing"][0];
    assert!(w["width"].as_f64().unwrap() > 60.0 && w["height"].as_f64().unwrap() > 15.0 && w["originalText"] == "Who helps whom", "{w}");
    let wider = p.send("PATCH", "/diagrams/support/content", json!({ "drawing": { "words": { "text": "Who helps whom, and with what" } } })).ok();
    assert!(wider["drawing"][0]["width"].as_f64() > w["width"].as_f64());
    // through something that's on it to what's inside of it
    let v = p.send("PATCH", "/diagrams/support/content", json!({ "edges": { "lower": { "connection": "charges" } } })).ok();
    assert_eq!((v["edges"]["lower"]["lower"].as_bool(), v["edges"]["lower"]["from"].as_str()), (Some(true), Some("support-shop")));
}

#[test]
fn content_that_cannot_be_is_refused() {
    let p = place("v1-refused");
    let before = p.model();
    for (body, status, field) in [
        (json!({ "placements": { "business-shop": { "colour": "red" } } }), 400, ""),
        (json!({ "placements": { "business-shop": { "style": { "colour": "red" } } } }), 400, ""),
        (json!({ "placements": { "business-shop": { "inside": { "width": 1, "height": 1, "colour": 1 } } } }), 422, "placements.business-shop"),
        (json!({ "placements": { "business-shop": { "width": -1 } } }), 422, "placements.business-shop"),
        (json!({ "placements": { "business-shop": { "x": null } } }), 422, "placements.business-shop"),
        (json!({ "placements": { "new": { "x": 1, "y": 1 } } }), 422, "placements.new.object"),
        (json!({ "placements": { "new": { "object": "agent", "x": 1 } } }), 422, "placements.new"),
        (json!({ "placements": { "new": { "object": "shop", "x": 1, "y": 1 } } }), 422, ""),
        (json!({ "placements": { "new": { "object": "web" } } }), 422, ""),
        (json!({ "placements": { "new": { "object": "r-commerce" } } }), 422, ""),
        (json!({ "placements": { "new thing": { "object": "agent" } } }), 400, ""),
        (json!({ "placements": { "nothing": null } }), 422, "placements.nothing"),
        (json!({ "place": ["nothing"] }), 422, "place[0]"),
        (json!({ "edges": { "new": { "connection": "nothing" } } }), 422, "edges.new.connection"),
        (json!({ "edges": { "new": { "connection": "asks" } } }), 422, "edges.new"),
        (json!({ "edges": { "business-buys": { "to": "business-bank" } } }), 422, "edges.business-buys.to"),
        (json!({ "edges": { "nothing": null } }), 422, "edges.nothing"),
        (json!({ "drawing": { "nothing": null } }), 422, "drawing.nothing"),
        (json!({ "drawing": { "new": { "x": 1 } } }), 422, "drawing.new"),
        (json!({ "drawing": { "new": { "type": "spaceship" } } }), 422, "drawing.new"),
        (json!({ "drawing": { "new": { "type": "line", "points": [] } } }), 422, "drawing.new"),
        (json!({ "drawing": { "new": { "type": "rectangle", "id": "other" } } }), 422, "drawing.new"),
        (json!({ "drawing": { "business-shop": { "type": "rectangle" } } }), 422, "drawing.business-shop"),
        (json!({ "drawing": { "new": { "type": "rectangle", "customData": { "excalipanel": { "object": "shop", "placement": "x" } } } } }), 422, "drawing.new"),
        // an image has to be there first
        (json!({ "drawing": { "new": { "type": "image", "fileId": "nothing", "width": 9, "height": 9 } } }), 400, ""),
        (json!([]), 400, ""),
    ] {
        let a = p.send("PATCH", "/diagrams/business/content", body.clone());
        assert_eq!(a.status, status, "{body}: {}", a.text);
        assert!(field.is_empty() || a.json["wrong"]["field"] == field, "{body}: {}", a.text);
    }
    assert_eq!(p.model(), before);
}

/// The acceptance test of I05: what somebody saw is out of date, and nothing of what others did gets lost.
#[test]
fn a_stale_patch_loses_nothing() {
    let p = place("v1-stale");
    let seen = p.revision();
    let on = "/diagrams/business/content";
    p.send("PATCH", on, json!({ "drawing": { "a": { "type": "rectangle", "x": 0, "y": 600 }, "b": { "type": "rectangle", "x": 200, "y": 600 } } })).ok();
    let drawn = p.revision();
    // somebody in the app moves the shop and changes one of the boxes
    let copy = p.ann.open(&p.l);
    let mut boxes = copy.p.model.diagrams["business"].drawing.clone();
    boxes.iter_mut().find(|e| e.id == "a").unwrap().x = 50.0;
    copy.does(vec![patch(Kind::Diagram, "business", json!({ "placements": { "business-shop": { "x": 640 } }, "drawing": boxes.iter().map(|e| e.to_json()).collect::<Vec<_>>() }))]).ok();
    let now = p.model();
    // the same place, the same box
    for (since, body, field) in [
        (seen, json!({ "placements": { "business-shop": { "x": 10 } } }), "placements.business-shop.x"),
        (drawn, json!({ "drawing": { "a": { "x": 10 } } }), "drawing.a"),
        (drawn, json!({ "drawing": { "a": null } }), "drawing.a"),
        (drawn, json!({ "placements": { "business-shop": null } }), "placements.business-shop"),
        // half of it could be done, but isn't
        (drawn, json!({ "drawing": { "a": { "x": 10 }, "b": { "x": 10 } }, "placements": { "business-bank": { "x": 10 } } }), "drawing.a"),
    ] {
        let a = p.since(since, on, body.clone());
        assert_eq!((a.status, a.json["error"].as_str()), (409, Some("both")), "{body}: {}", a.text);
        let fields: Vec<&str> = a.json["both"].as_array().unwrap().iter().map(|b| b["field"].as_str().unwrap()).collect();
        assert!(fields.contains(&field), "{body}: {fields:?}");
        assert_eq!(p.model(), now, "{body}");
    }
    // elsewhere on the same diagram, and even on the same object, both stay
    let v = p.since(drawn, on, json!({ "placements": { "business-shop": { "y": 77 }, "business-bank": { "x": 1000 } }, "drawing": { "b": { "x": 210 }, "c": { "type": "ellipse", "x": 1, "y": 1 } } })).ok();
    let of = |id: &str| v["drawing"].as_array().unwrap().iter().find(|e| e["id"] == id).unwrap()["x"].as_f64();
    assert_eq!((v["placements"]["business-shop"]["x"].as_f64(), v["placements"]["business-shop"]["y"].as_f64(), v["placements"]["business-bank"]["x"].as_f64()), (Some(640.0), Some(77.0), Some(1000.0)));
    assert_eq!((of("a"), of("b"), of("c")), (Some(50.0), Some(210.0), Some(1.0)));
    // what somebody added since is no reason to refuse something new, even if there's a line between the two
    let seen = p.revision();
    p.send("PATCH", on, json!({ "placements": { "business-shop": null } })).ok();
    p.send("PATCH", on, json!({ "placements": { "back": { "object": "shop", "x": 480, "y": 120 } } })).ok();
    let v = p.since(seen, on, json!({ "placements": { "someone": { "object": "agent", "x": 60, "y": 800 } }, "lines": false })).ok();
    assert!(v["placements"].get("someone").is_some() && v["placements"].get("back").is_some());
    // what was deleted since isn't there again
    let seen = p.revision();
    p.k.send("DELETE", &p.at("/diagrams/support"), None);
    let a = p.since(seen, "/diagrams/support/content", json!({ "placements": { "support-shop": { "x": 1 } } }));
    assert_eq!(a.status, 409, "{}", a.text);
    assert_eq!(p.get("/diagrams/support/exists")["exists"], false);
    assert_eq!(p.since(999, on, json!({ "background": null })).status, 400);
    // the steps of a flow are one thing
    let seen = p.revision();
    p.send("PATCH", "/flows/flow-pay/steps/p1", json!({ "title": "Buys a lot" })).ok();
    assert_eq!(p.since(seen, "/flows/flow-pay/steps/p2", json!({ "title": "Mine" })).status, 409);
    assert_eq!(p.since(seen, "/flows/flow-pay", json!({ "description": "Mine" })).ok()["steps"][0]["title"], "Buys a lot");
}

#[test]
fn an_answer_that_got_lost_is_asked_for_again() {
    let p = place("v1-lost");
    let ask = |method: &str, rest: &str, body: Value, key: &str| p.k.with(method, &p.at(rest), Some(body), &[("idempotency-key", key)]);
    let new = json!({ "name": "Twice", "scope": "shop", "content": { "place": ["web", "api"] } });
    let edit = json!({ "place": ["db", "worker"], "drawing": { "box": { "type": "rectangle" } } });
    let step = json!({ "step": { "kind": "information", "title": "Once" } });
    let a = ask("POST", "/diagrams", new.clone(), "one");
    let on = format!("/diagrams/{}/content", a.json["id"].as_str().unwrap());
    let (b, c) = (ask("PATCH", &on, edit.clone(), "two"), ask("POST", "/flows/flow-pay/steps", step.clone(), "three"));
    let r = p.revision();
    // also if the server went down after it was done, and before the answer was kept
    p.s.s.store.db().execute("DELETE FROM answers", []).unwrap();
    assert_eq!(ask("POST", "/diagrams", new, "one").ok()["id"], a.ok()["id"]);
    assert_eq!(ask("PATCH", &on, edit, "two").ok(), b.ok());
    assert_eq!(ask("POST", "/flows/flow-pay/steps", step, "three").ok(), c.ok());
    assert_eq!(p.revision(), r);
}

// ------------------------------------------------------------------------------- flows

#[test]
fn flows_and_their_steps() {
    let p = place("v1-flows");
    assert_eq!(names(&p.get("/flows")), ["Pay", "Place an order"]);
    for (q, n) in [("diagram=inside", vec!["Place an order"]), ("object=bank", vec!["Pay"]), ("connection=mails", vec!["Place an order"]), ("text=basket", vec!["Place an order"]), ("object=validator", vec![])] {
        assert_eq!(names(&p.get(&format!("/flows?{q}"))), n, "{q}");
    }
    // nested, with ids where there were none, and the ends of the connection
    let f = p.send("POST", "/flows", json!({ "id": "f", "name": "Nested", "diagram": "inside", "steps": [
        { "id": "s1", "kind": "introduction", "title": "Begins" },
        { "id": "s2", "kind": "parallel", "paths": [
            { "id": "pa", "name": "One", "steps": [{ "id": "s3", "kind": "message", "connection": "places" }, { "id": "s4", "kind": "alternate", "paths": [{ "id": "pc", "steps": [{ "id": "s5", "kind": "process", "object": "api" }] }] }] },
            { "id": "pb", "name": "Two", "steps": [{ "kind": "message", "connection": "stores", "response": true }] },
        ] },
        { "id": "s6", "kind": "subflow", "flow": "flow-pay" },
    ] }));
    assert_eq!(f.status, 201, "{}", f.text);
    fits(&f.json, "Flow");
    let s = &f.json["steps"][1]["paths"];
    assert_eq!((s[0]["steps"][0]["from"].as_str(), s[0]["steps"][0]["to"].as_str(), s[1]["steps"][0]["from"].as_str(), s[1]["steps"][0]["to"].as_str()), (Some("web"), Some("api"), Some("db"), Some("api")));
    let last = s[1]["steps"][0]["id"].as_str().unwrap().to_string();
    // out of its path, onto another one, before and after
    let go = |step: &str, at: Value| p.send("POST", &format!("/flows/f/steps/{step}/move"), at);
    assert_eq!(told(&go("s5", json!({ "before": "s3" })).ok()), ["1 s1", "2 s2", "2a.1 s5", "2a.2 s3", "2a.3 s4", &format!("2b.1 {last}"), "3 s6"]);
    assert_eq!(told(&go("s3", json!({ "path": "pc" })).ok()), ["1 s1", "2 s2", "2a.1 s5", "2a.2 s4", "2a.2a.1 s3", &format!("2b.1 {last}"), "3 s6"]);
    assert_eq!(told(&go("s4", json!({ "after": "s6" })).ok()), ["1 s1", "2 s2", "2a.1 s5", &format!("2b.1 {last}"), "3 s6", "4 s4", "4a.1 s3"]);
    let same = p.revision();
    go("s1", json!({ "before": "s2" })).ok();
    go("s1", json!({ "after": "s1" })).ok();
    go("s3", json!({ "path": "pc" })).ok();
    assert_eq!(p.revision(), same, "it's there already");
    // not inside of itself, nowhere, or two places
    for (step, at, status) in [("s4", json!({ "path": "pc" }), 422), ("s4", json!({ "before": "s3" }), 422), ("s1", json!({ "after": "nothing" }), 422), ("nothing", json!({}), 404), ("s1", json!({ "after": "s2", "path": "pa" }), 400)] {
        let a = go(step, at.clone());
        assert_eq!(a.status, status, "{step} {at}: {}", a.text);
    }
    assert_eq!(told(&go("s1", json!({})).ok()).last().unwrap(), "4 s1");
    // one step by itself, also deep inside
    let v = p.send("PATCH", "/flows/f/steps/s3", json!({ "title": "Orders", "connection": "tells" })).ok();
    let s3 = &v["steps"][2]["paths"][0]["steps"][0];
    assert_eq!((s3["title"].as_str(), s3["from"].as_str(), s3["to"].as_str()), (Some("Orders"), Some("api"), Some("worker")));
    let v = p.send("PATCH", "/flows/f/steps/s3", json!({ "kind": "process", "object": "db" })).ok();
    let s3 = &v["steps"][2]["paths"][0]["steps"][0];
    assert!(s3.get("connection").is_none() && s3["object"] == "db" && s3["title"] == "Orders", "{s3}");
    for body in [json!({ "kind": "information", "object": "db" }), json!({ "object": "nothing" }), json!({ "id": "other" }), json!({ "colour": 1 }), json!({ "connection": "tells" }), json!({ "kind": "dance" })] {
        let a = p.send("PATCH", "/flows/f/steps/s3", body.clone());
        assert!([400, 422].contains(&a.status), "{body}: {}", a.text);
    }
    // paths
    let v = p.send("POST", "/flows/f/steps/s4/paths", json!({ "id": "pd", "name": "Else", "steps": [{ "id": "s7", "kind": "information" }] })).ok();
    assert_eq!(told(&v)[4..7], ["3 s4", "3a.1 s3", "3b.1 s7"]);
    let v = p.send("PATCH", "/flows/f/paths/pd", json!({ "name": "First", "position": 0 })).ok();
    assert_eq!((told(&v)[5].as_str(), v["steps"][2]["paths"][0]["name"].as_str()), ("3a.1 s7", Some("First")));
    assert_eq!(p.send("POST", "/flows/f/steps/s6/paths", json!({})).status, 422);
    assert_eq!(told(&p.k.send("DELETE", &p.at("/flows/f/paths/pc"), None).ok()).len(), 7);
    assert_eq!(told(&p.k.send("DELETE", &p.at("/flows/f/steps/s2"), None).ok()), ["1 s6", "2 s4", "2a.1 s7", "3 s1"]);
    // too deep
    let mut deep = json!({ "kind": "information" });
    for _ in 0..20 {
        deep = json!({ "kind": "alternate", "paths": [{ "steps": [deep] }] });
    }
    assert_eq!(p.send("POST", "/flows/f/steps", json!({ "step": deep })).status, 422);
    // all of it at once, and none
    assert_eq!(told(&p.send("PATCH", "/flows/f", json!({ "name": "Short", "steps": [{ "id": "z", "kind": "conclusion" }] })).ok()), ["1 z"]);
    assert_eq!(p.send("PATCH", "/flows/f", json!({ "steps": null })).ok().get("steps"), None);
    assert_eq!(p.send("PATCH", "/flows/f", json!({ "diagram": "nothing" })).status, 422);
    assert_eq!((p.k.send("DELETE", &p.at("/flows/f"), None).status, p.get("/flows/f/exists")["exists"].as_bool()), (204, Some(false)));
}

/// The acceptance test of I05: a nested step is moved by a program, and the app shows it there.
#[test]
fn a_nested_step_that_was_moved_is_so_in_the_app() {
    use app::Queryable;
    use egui_kittest::kittest::NodeT;
    let p = place("v1-app");
    let ann = p.s.browser_user("Cat");
    p.s.join(&p.o, &ann, "editor", "edit");
    let mut h = desk::at_a_computer(&p.s, "Cat", None);
    desk::open(&mut h, &p.s, &p.l);
    app::show(&mut h, "Inside the shop");
    h.state_mut().open_flows(true);
    h.state_mut().edit_flow("flow-order");
    h.run_steps(3);
    let list = |h: &app::H| -> Vec<String> {
        let mut l: Vec<_> = h.get_all_by_role(egui::accesskit::Role::Button).filter_map(|n| Some((n.accesskit_node().label().filter(|l| l.starts_with("Step "))?, n.rect().top()))).collect();
        l.sort_by(|a, b| a.1.total_cmp(&b.1));
        l.into_iter().map(|l| l.0).collect()
    };
    let before = list(&h);
    let nth = |l: &[String], s: &str| l.iter().position(|x| x.contains(s)).unwrap_or_else(|| panic!("no {s} in {l:?}"));
    assert!(nth(&before, "Stores the order") < nth(&before, "Sends the receipt"), "{before:?}");
    // the last on its path becomes the first, while it's open
    let v = p.send("POST", "/flows/flow-order/steps/o7/move", json!({ "before": "o5" })).ok();
    assert_eq!(told(&v)[3..7], ["4 o4", "4a.1 o7", "4a.2 o5", "4a.3 o6"]);
    desk::until(&mut h, "the moved step", |h| desk::model(h).flows["flow-order"].steps[3].paths()[0].steps[0].id == "o7");
    h.run_steps(3);
    let after = list(&h);
    assert!(nth(&after, "Sends the receipt") < nth(&after, "Stores the order"), "{after:?}");
    assert!(after[nth(&after, "Sends the receipt")].starts_with("Step 4a.1:"), "{after:?}");
    app::shot(&mut h, "416-a-step-that-was-moved");
    // and it's told in that order
    h.state_mut().play_flow("flow-order", None);
    h.run_steps(2);
    let mut heard = vec![];
    for _ in 0..5 {
        heard.push(h.state().told_step().unwrap().id.clone());
        app::press(&mut h, egui::Key::ArrowRight);
        h.run_steps(2);
    }
    assert_eq!(heard, ["o1", "o2", "o3", "o4", "o7"]);
}

// ------------------------------------------------------------------- pictures and text

#[test]
fn thumbnails_are_what_the_app_draws() {
    let p = place("v1-thumbnails");
    let m = p.model();
    let d = &m.diagrams["business"];
    let own = |flow: Option<&str>, d: &Diagram, look: Look| {
        let s = picture::picture(&p.model(), d, &Default::default(), &Shown { flow: flow.map(Into::into), ..Default::default() });
        (picture::png(&s, &look).unwrap(), picture::svg(&s, &look).unwrap())
    };
    let small = Look { width: 320.0, ..Default::default() };
    let (png, svg) = own(None, d, small);
    assert_eq!(file(&p.k, &p.at("/diagrams/business/thumbnail")), (png, "image/png".into()));
    assert_eq!(file(&p.k, &p.at("/diagrams/business/thumbnail?format=svg")), (svg.clone().into_bytes(), "image/svg+xml".into()));
    assert_eq!(file(&p.k, &p.at("/diagrams/business/thumbnail?dark=true&width=100")).0, own(None, d, Look { dark: true, width: 100.0, ..Default::default() }).0);
    let (png, with_flow) = own(Some("flow-pay"), d, small);
    assert_eq!(file(&p.k, &p.at("/flows/flow-pay/thumbnail")).0, png);
    assert_ne!(with_flow, svg, "it has the numbers of the steps");
    // it fits into what was asked for
    let i = file(&p.k, &p.at("/diagrams/business/thumbnail?width=300&height=50")).0;
    let size = |b: &[u8]| (u32::from_be_bytes(b[16..20].try_into().unwrap()), u32::from_be_bytes(b[20..24].try_into().unwrap()));
    assert!(size(&i).0 < 300 && size(&i).1 <= 50, "{:?}", size(&i));
    for q in ["width=5000", "width=3", "width=x", "format=gif", "colour=red"] {
        assert_eq!(p.k.get(&p.at(&format!("/diagrams/business/thumbnail?{q}"))).status, 400, "{q}");
    }
    // one with nothing on it
    p.send("POST", "/diagrams", json!({ "id": "empty", "name": "Empty", "scope": "shop" })).ok();
    assert_eq!(size(&file(&p.k, &p.at("/diagrams/empty/thumbnail?width=64")).0), (64, 64));
    // the list says which ones look different now, and only these do
    let list = |q: &str| p.get(q)["items"].as_array().unwrap().iter().map(|t| (t["id"].as_str().unwrap().to_string(), t["print"].as_str().unwrap().to_string())).collect::<std::collections::BTreeMap<_, _>>();
    let (a, fa) = (list("/diagram-thumbnails"), list("/flow-thumbnails"));
    fits(&p.get("/diagram-thumbnails?limit=1")["items"][0], "Thumbnail");
    assert_eq!((a.len(), fa.len(), &a), (5, 2, &list("/diagram-thumbnails")));
    p.send("PATCH", "/objects/bank", json!({ "description": "Nobody sees this on a diagram" })).ok();
    assert_eq!(a, list("/diagram-thumbnails"));
    p.send("PATCH", "/objects/web", json!({ "name": "Web store" })).ok();
    let b = list("/diagram-thumbnails");
    let changed: Vec<&String> = a.keys().filter(|k| a[*k] != b[*k]).collect();
    assert_eq!(changed, ["inside", "orders"]);
    let path = p.get("/diagram-thumbnails?text=inside")["items"][0]["path"].as_str().unwrap().to_string();
    assert_eq!(p.k.get(path.strip_prefix("/api/v1").unwrap()).status, 200);
    // of a proposal as well
    p.draft("try");
    p.send("PATCH", "/objects/web?draft=try", json!({ "name": "Elsewhere" })).ok();
    let path = p.get("/diagram-thumbnails?draft=try&text=inside")["items"][0]["path"].as_str().unwrap().to_string();
    let there = file(&p.k, &(path.strip_prefix("/api/v1").unwrap().to_string() + "&format=svg")).0;
    assert_ne!(there, file(&p.k, &p.at("/diagrams/inside/thumbnail?format=svg")).0);
    // each counts as an export
    let u = p.ann.get(&format!("/organizations/{}/usage", p.o)).ok();
    assert!(u["days"].as_array().unwrap().iter().any(|d| d["meter"] == "export" && d["count"].as_i64().unwrap() > 8), "{u}");
}

#[test]
fn flows_as_text() {
    let p = place("v1-text");
    let m = p.model();
    let f = &m.flows["flow-order"];
    for (word, own) in [("text", flow_text::outline(&m, f)), ("mermaid", flow_text::mermaid(&m, f)), ("code", flow_text::plantuml(&m, f))] {
        let a = p.k.get(&p.at(&format!("/flows/flow-order/{word}")));
        assert_eq!((a.status, &a.text, a.header("content-type")), (200, &own, Some("text/plain; charset=utf-8")), "{word}");
        assert_eq!(p.k.get(&p.at(&format!("/flows/nothing/{word}"))).status, 404);
    }
    assert!(p.k.get(&p.at("/flows/flow-order/mermaid")).text.starts_with("sequenceDiagram"));
}

// ---------------------------------------------------------------------------- who may

#[test]
fn only_who_may_gets_at_diagrams() {
    let p = place("v1-may");
    let ben = p.s.user("Ben");
    let theirs = ben.organization("Other");
    let other = ann_other(&p);
    let (reads, stranger, scoped) = (p.ann.program(&p.o, "Report", "read", &[]), ben.program(&theirs, "Theirs", "admin", &[]), p.ann.program(&p.o, "One", "admin", &[&other]));
    let before = p.model();
    let looks = ["/diagrams", "/diagrams/business", "/diagrams/business/exists", "/diagrams/business/content", "/diagrams/business/thumbnail", "/diagram-thumbnails", "/diagram-groups", "/flows", "/flows/flow-pay", "/flows/flow-pay/exists", "/flows/flow-pay/thumbnail", "/flow-thumbnails", "/flows/flow-pay/text", "/flows/flow-pay/mermaid", "/flows/flow-pay/code"];
    let changes = [
        ("POST", "/diagrams", json!({ "name": "x", "scope": "shop" })), ("PATCH", "/diagrams/business", json!({ "name": "x" })), ("DELETE", "/diagrams/business", Value::Null), ("PATCH", "/diagrams/business/content", json!({ "place": ["agent"] })),
        ("POST", "/diagram-groups", json!({ "name": "x", "scope": "shop" })), ("POST", "/flows", json!({ "name": "x", "diagram": "business" })), ("PATCH", "/flows/flow-pay", json!({ "name": "x" })), ("DELETE", "/flows/flow-pay", Value::Null),
        ("POST", "/flows/flow-pay/steps", json!({ "step": { "kind": "information" } })), ("PATCH", "/flows/flow-pay/steps/p1", json!({ "title": "x" })), ("DELETE", "/flows/flow-pay/steps/p1", Value::Null), ("POST", "/flows/flow-pay/steps/p1/move", json!({})),
        ("PATCH", "/flows/flow-order/paths/o4a", json!({ "name": "x" })), ("DELETE", "/flows/flow-order/paths/o4a", Value::Null),
    ];
    // where it isn't, whoever asks can't tell it from one that isn't there at all
    let nowhere = |k: &Program, method: &str, rest: &str, body: &Value| {
        let body = Some(body.clone()).filter(|b| !b.is_null());
        let (a, b) = (k.send(method, &p.at(rest), body.clone()), k.send(method, &format!("/landscapes/nothing-like-this{rest}"), body));
        assert_eq!((a.status, &a.text), (404, &b.text), "{method} {rest}");
    };
    for l in looks {
        assert_eq!(reads.get(&p.at(l)).status, 200, "{l}");
        nowhere(&stranger, "GET", l, &Value::Null);
        nowhere(&scoped, "GET", l, &Value::Null);
    }
    p.s.pass(60_000);
    for (method, rest, body) in &changes {
        let a = reads.send(method, &p.at(rest), Some(body.clone()).filter(|b| !b.is_null()));
        assert_eq!((a.status, a.json["error"].as_str()), (403, Some("not-allowed")), "{method} {rest}");
        nowhere(&stranger, method, rest, body);
        nowhere(&scoped, method, rest, body);
    }
    // from the next request on
    p.ann.send("DELETE", &format!("/organizations/{}/keys/{}", p.o, p.k.id), None);
    assert_eq!((p.k.get(&p.at("/diagrams")).status, p.send("PATCH", "/diagrams/business/content", json!({ "place": ["agent"] })).status), (401, 401));
    assert_eq!(p.model(), before);
}

/// Another landscape of the same organization.
fn ann_other(p: &Place) -> Id {
    p.ann.landscape(&p.o)
}
