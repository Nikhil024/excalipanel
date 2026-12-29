//! What programs do, as somebody sees it who has the landscape open in the app. It makes the pictures for the docs too.

#[path = "../../tests/support/mod.rs"]
mod app;
mod desk;
mod support;
use desk::{at_a_computer, model, until};
use excalidraw_rs::architecture::*;
use serde_json::{Value, json};
use support::*;

#[test]
fn a_program_works_along() {
    let s = Server::start("v1-in-the-app");
    let ann = s.browser_user("Ann");
    let o = ann.organization("Acme");
    let l = ann.landscape(&o);
    let mut h = at_a_computer(&s, "Ann", None);
    desk::open(&mut h, &s, &l);
    let m = model(&h);
    let id = |n: &str| support::id(&m, n);
    let (shop, on) = (id("Shop"), m.diagrams.values().find(|d| d.name == "Business").unwrap().id.clone());
    let k = ann.program(&o, "Catalog sync", "admin", &[]);
    let send = |method: &str, path: &str, body: Value| k.send(method, &format!("/landscapes/{l}{path}"), Some(body)).ok();

    // a system with an owner, a tag and a technology of the organization, on the diagram that's open
    let team = ann.send("POST", &format!("/organizations/{o}/teams"), Some(json!({ "name": "Returns" }))).ok()["id"].clone();
    let own = send_o(&k, &format!("/organizations/{o}/technologies"), json!({ "name": "Parcel API", "description": "Built by ourselves" }))["id"].clone();
    send("POST", "/tag-groups", json!({ "id": "sync", "name": "From the catalog", "icon": "shield" }));
    send("POST", "/tags", json!({ "id": "checked", "name": "Checked", "group": "sync", "color": "#b2f2bb" }));
    let new = json!({ "id": "returns", "name": "Returns", "kind": "system", "caption": "Takes parcels back", "description": "Kept in step with the catalog.", "tags": ["checked"], "technologies": [own, "postgresql"], "teams": [team], "labels": { "cmdb": "4711" } });
    send("POST", "/objects", new);
    send("POST", "/connections", json!({ "id": "sends-back", "name": "Hands over returns", "from": shop, "to": "returns", "status": "future" }));
    send("PATCH", &format!("/diagrams/{on}/content"), json!({ "place": ["returns"] }));
    until(&mut h, "what the program made", |h| model(h).diagrams[&on].edges.values().any(|e| e.connection == "sends-back"));
    h.state_mut().show_diagram(&on);
    app::show(&mut h, "Business");
    let at = app::spot(&h, "Returns", 0.5, 0.5);
    app::click(&mut h, at);
    h.run_steps(4);
    app::shot(&mut h, "413-made-by-a-program");

    // it says something about it, and somebody answers
    send("POST", "/comments", json!({ "anchor": { "diagram": on, "object": "returns", "x": 1, "y": 0 }, "text": format!("The catalog says that this is live since Monday, <@{}>. Is that so?", ann.id), "category": "question" }));
    until(&mut h, "the comment", |h| h.state().shared().unwrap().talk.unseen() == 1);
    app::push(&mut h, "New for you: 1");
    h.run_steps(3);
    let new = h.state().shared().unwrap().talk.threads.values().next().unwrap().clone();
    assert_eq!(new.messages[0].name, "Catalog sync (program)");
    app::push(&mut h, "Catalog sync (program) mentioned you, about Returns");
    h.run_steps(4);
    app::shot(&mut h, "414-a-question-from-a-program");

    // a proposal for somebody to look at
    let d = send("POST", "/drafts", json!({ "name": "Retire the mail service", "description": "Nothing was sent by it for 90 days." }))["id"].as_str().unwrap().to_string();
    let mail = id("Mail service");
    send("PATCH", &format!("/objects/{mail}?draft={d}"), json!({ "status": "deprecated", "caption": "Not used any more" }));
    send("PATCH", &format!("/objects/returns?draft={d}"), json!({ "status": "live", "caption": "Takes parcels back, since Monday" }));
    until(&mut h, "the proposal", |h| h.state().session().is_some_and(|s| s.project().drafts.len() == 1 && s.project().drafts[0].model.objects[&mail].status == Status::Deprecated));
    assert_eq!(model(&h).objects[&mail].status, Status::Live);
    app::push(&mut h, "Proposals");
    h.run_steps(3);
    app::push(&mut h, "Compare Retire the mail service");
    h.run_steps(4);
    app::shot(&mut h, "415-a-proposal-from-a-program");
}

fn send_o(k: &Program, path: &str, body: Value) -> Value {
    k.send("POST", path, Some(body)).ok()
}
