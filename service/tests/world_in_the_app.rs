//! What runs, dashboards and web pages of technologies on a shared landscape, in the real app with the real server. What's asked is a server of the
//! test's own.

#[path = "../../tests/support/mod.rs"]
mod app;
mod desk;
mod support;
use app::Queryable;
use axum::extract::Path as At;
use axum::response::IntoResponse;
use desk::{at_a_computer, is_quiet, model, open, until};
use egui::accesskit::Role;
use excalidraw_rs::architecture::*;
use excalidraw_rs::architecture_ui::Page;
use excalipanel_service::outside::Outside;
use serde_json::{Value, json};
use support::receiver::Receiver;
use support::{Server, User, folder, listen};

const MARK: &str = "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'><rect width='64' height='64' rx='14' fill='#1864ab'/><path d='M14 44 L32 16 L50 44 Z' fill='#fff'/></svg>";

/// A cluster, a Prometheus and a page of a technology, all of them made up.
fn others() -> String {
    async fn answer(At(p): At<String>) -> impl IntoResponse {
        let it = |kind: &str, ns: &str, name: &str, image: &str, wanted: u32, ready: u32| json!({ "metadata": { "name": name, "namespace": ns }, "spec": { "replicas": wanted, "template": { "spec": { "containers": [{ "image": image }] } } }, "status": { "readyReplicas": ready }, "kind": kind });
        let list = |l: Vec<Value>| json!({ "kind": "List", "metadata": {}, "items": l }).to_string();
        let (kind, body) = match p.as_str() {
            "apis/apps/v1/deployments" => ("application/json", list(vec![it("Deployment", "store", "storefront", "storefront:4.23.0", 3, 3), it("Deployment", "store", "order-service", "orders:2.37.0", 3, 1), it("Deployment", "store", "feature-flags", "flags:1.4.0", 1, 1)])),
            "apis/apps/v1/statefulsets" => ("application/json", list(vec![it("StatefulSet", "store", "order-database", "postgres:17.5", 2, 2)])),
            "api/v1/query" => ("application/json", json!({ "status": "success", "data": { "resultType": "vector", "result": [{ "metric": {}, "value": [1, "42.5"] }] } }).to_string()),
            "ferry" => ("text/html", "<html><head><title>Ferry</title><meta property='og:description' content='Brings what happened from one service to the others, in the order in which it happened.'><link rel='icon' href='/mark.svg' type='image/svg+xml'></head></html>".into()),
            "mark.svg" => ("image/svg+xml", MARK.into()),
            _ => ("application/json", list(vec![])),
        };
        ([("content-type", kind)], body)
    }
    format!("http://127.0.0.1:{}", listen(axum::Router::new().route("/{*p}", axum::routing::get(answer))).port())
}

fn example(name: &str, at: &str, more: impl FnOnce(&mut excalipanel_service::config::Config)) -> (Server, [User; 3], Id, Id) {
    let inside = Outside { inside: vec![at.to_string()], ..Default::default() };
    let s = Server::with(folder(name), |c| {
        (c.asks, c.web) = (inside.clone(), inside);
        more(c);
    });
    let [ann, ben, cleo] = ["Ann", "Ben", "Cleo"].map(|n| s.browser_user(n));
    let o = ann.organization("Acme");
    ann.send("PATCH", &format!("/organizations/{o}"), Some(json!({ "settings": { "integrations": true, "links": true } }))).ok();
    let p = excalidraw_rs::architecture_ui::TEMPLATES.iter().find(|t| t.key == "explore").unwrap().instantiate();
    let l = ann.publish(&o, &p);
    s.join(&o, &ben, "editor", "edit");
    s.join(&o, &cleo, "viewer", "view");
    (s, [ann, ben, cleo], o, l)
}

fn ready(h: &mut app::H, s: &Server, l: &str) {
    open(h, s, l);
    until(h, "what's beside it", |h| h.state().there().is_some());
}

fn has(h: &app::H, text: &str) -> bool {
    h.query_all_by_label_contains(text).next().is_some()
}

fn shot(h: &mut app::H, name: &str) {
    h.state_mut().toast = None;
    h.run_steps(1);
    app::shot(h, name);
}

fn both(h: &mut app::H, name: &str) {
    shot(h, name);
    h.state_mut().prefs.dark = true;
    h.run_steps(3);
    shot(h, &format!("{name}-dark"));
    h.state_mut().prefs.dark = false;
    h.run_steps(2);
}

fn ask(f: impl std::future::Future) {
    support::runtime().block_on(f);
}

/// D07: an admin gives the server a cluster, and all see what's found. Others don't even see that there are clusters.
#[test]
fn a_cluster_is_given_to_the_server_in_the_app() {
    let at = others();
    let (s, _, _, l) = example("app-clusters", &at, |_| {});
    let (mut a, mut c) = (at_a_computer(&s, "Ann", None), at_a_computer(&s, "Cleo", None));
    for h in [&mut a, &mut c] {
        ready(h, &s, &l);
        h.state_mut().turn_to(Page::Environments);
        h.run_steps(3);
        app::push(h, "What runs");
        h.run_steps(3);
    }
    assert!(c.query_by_label("Clusters that the server asks…").is_none() && c.query_by_label("Look…").is_none(), "whoever only looks doesn't look at clusters");
    until(&mut a, "the clusters", |h| h.query_by_label("Clusters that the server asks…").is_some());
    app::push(&mut a, "Clusters that the server asks…");
    a.run_steps(10);
    app::push(&mut a, "New cluster…");
    a.run_steps(15);
    app::retype(&mut a, "Name", "munich");
    app::retype(&mut a, "Address, such as https://192.168.1.10:6443", &at);
    a.get_by_role_and_label(Role::PasswordInput, "Token").focus();
    a.run_steps(2);
    app::write(&mut a, "it-only-reads");
    shot(&mut a, "923-a-new-cluster");
    app::push(&mut a, "Save");
    until(&mut a, "the cluster", |h| has(h, "munich is on"));
    ask(excalipanel_service::running::ask_due(s.s.clone()));
    until(&mut a, "that it answered", |h| has(h, "It answered"));
    both(&mut a, "909-clusters-of-the-server");
    app::push(&mut a, "Close");
    for h in [&mut a, &mut c] {
        until(h, "what was found", |h| has(h, "feature-flags"));
        assert!(has(h, "munich") && h.state().toast.is_none());
    }
    shot(&mut c, "924-what-the-server-found");
    // what's said about it is a change like any other, and everybody has it
    let r = a.get_by_label_contains("store/deployment/feature-flags").rect().center();
    app::click(&mut a, r);
    a.run_steps(3);
    a.get_by_role_and_label(Role::TextInput, "Why it isn't in there").focus();
    a.run_steps(2);
    app::write(&mut a, "It comes with the cluster");
    app::push(&mut a, "Leave out");
    until(&mut c, "that it's left out", |h| model(h).environments.values().any(|e| e.ties.contains_key("store/deployment/feature-flags")));
    until(&mut a, "being done", is_quiet);
}

/// D12: an editor makes one, somebody else sees it at once, and only an admin has the server ask others.
#[test]
fn dashboards_are_shared_in_the_app() {
    let at = others();
    let (s, [ann, ..], _, l) = example("app-dashboards", &at, |_| {});
    let (mut b, mut c) = (at_a_computer(&s, "Ben", None), at_a_computer(&s, "Cleo", None));
    for h in [&mut b, &mut c] {
        ready(h, &s, &l);
        h.state_mut().turn_to(Page::Dashboards);
        h.run_steps(3);
        until(h, "the dashboards", |h| has(h, "At a glance"));
    }
    assert!(c.query_by_label("Add a tile…").is_none() && c.query_by_label("Arrange").is_none());
    app::push(&mut b, "Add a tile…");
    b.run_steps(15);
    app::push(&mut b, "Save");
    until(&mut b, "the dialog to close", |h| h.state().dialog.is_none());
    let n = b.state_mut().dashboards().unwrap()[0].tiles.len();
    for _ in 0..400 {
        b.run_steps(1);
        c.run_steps(1);
        if c.state_mut().dashboards().unwrap()[0].tiles.len() == n {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_eq!(c.state_mut().dashboards().unwrap()[0].tiles.len(), n, "somebody else has the new tile");
    // an admin adds one that asks, and the editor sees what it says and where that's from
    let t = json!({ "id": "ready", "title": "Answers in time", "source": { "kind": "prometheus", "address": at, "query": "avg(up)" }, "show": "number", "x": 0, "y": 0, "w": 4, "h": 2 });
    ann.send("PUT", &format!("/landscapes/{l}/dashboards/outside"), Some(json!({ "dashboard": { "id": "outside", "name": "From outside", "order": 9.0, "tiles": [t] } }))).ok();
    until(&mut b, "the dashboard of the admin", |h| h.query_by_label("From outside").is_some());
    ask(excalipanel_service::dashboards::ask_due(s.s.clone()));
    for h in [&mut b, &mut c] {
        until(h, "the dashboard of the admin", |h| h.query_by_label("From outside").is_some());
        app::push(h, "From outside");
        until(h, "what it says", |h| has(h, "Answers in time") && has(h, "42.5"));
    }
}

/// A token is for the address that the tile has by then, so the server has to have that first. Each landscape has its own changes on their way.
#[test]
fn a_token_goes_after_its_tile() {
    let at = others();
    let (s, [ann, ..], o, l) = example("app-tokens", &at, |_| {});
    let other = ann.publish(&o, &excalidraw_rs::architecture_ui::TEMPLATES.iter().find(|t| t.key == "explore").unwrap().instantiate());
    let t = json!({ "id": "t", "title": "Answers", "source": { "kind": "json", "address": format!("{at}/one"), "path": "a" }, "x": 0, "y": 0, "w": 4, "h": 2 });
    ann.send("PUT", &format!("/landscapes/{l}/dashboards/ours"), Some(json!({ "dashboard": { "id": "ours", "name": "Ours", "order": -9.0, "tiles": [t] } }))).ok();
    let mut a = at_a_computer(&s, "Ann", None);
    ready(&mut a, &s, &l);
    a.state_mut().turn_to(Page::Dashboards);
    until(&mut a, "the dashboard", |h| h.query_by_label("Ours").is_some());
    app::push(&mut a, "Ours");
    app::push(&mut a, "Arrange");
    a.run_steps(3);
    for (i, server) in [at.clone(), "https://elsewhere.example.com".into(), at].into_iter().enumerate() {
        app::push(&mut a, "Change Answers");
        a.run_steps(10);
        app::retype(&mut a, "Address", &format!("{server}/{i}"));
        let field = a.query_all_by_role(Role::PasswordInput).next().unwrap().rect().center();
        app::click(&mut a, field);
        app::write(&mut a, "t0ken");
        app::push(&mut a, "Save");
        // somebody goes on to another page at once
        a.state_mut().turn_to(Page::Objects);
        until(&mut a, "the address and its token", |_| {
            let k = ann.get(&format!("/landscapes/{l}/dashboards")).ok();
            let b = k["dashboards"].as_array().unwrap().iter().find(|d| d["id"] == "ours").unwrap();
            b["tiles"][0]["source"]["address"] == json!(format!("{server}/{i}")) && k["secrets"] == json!(["ours/t"])
        });
        a.state_mut().turn_to(Page::Dashboards);
        a.run_steps(5);
    }
    // what's on its way for one landscape isn't shown in another, or sent there
    app::push(&mut a, "Delete Answers");
    ready(&mut a, &s, &other);
    until(&mut a, "the other landscape", |h| h.state().shared().is_some_and(|x| x.landscape == other && x.link == excalidraw_rs::architecture_ui::sharing::Link::Online));
    a.state_mut().turn_to(Page::Dashboards);
    until(&mut a, "the dashboards there", |h| has(h, "At a glance"));
    assert!(a.query_by_label("Ours").is_none());
}

/// G30: the server asks for the page, and what it says is only taken over once somebody says so.
#[test]
fn what_a_page_says_is_taken_over() {
    let at = others();
    let (s, _, _, l) = example("app-pages", &at, |_| {});
    let mut b = at_a_computer(&s, "Ben", None);
    ready(&mut b, &s, &l);
    let t = Technology { id: "ferry".into(), name: "ferry".into(), url: format!("{at}/ferry"), ..Default::default() };
    assert!(desk::step(&mut b, "Add a technology", vec![Command::Put { record: Record::Technology(t.into()) }]));
    until(&mut b, "being saved", is_quiet);
    b.state_mut().turn_to(Page::Technologies);
    b.run_steps(3);
    let r = b.get_all_by_label_contains("ferry").next().unwrap().rect().center();
    app::click(&mut b, r);
    b.run_steps(5);
    let button = format!("Fill in from {}…", at.trim_start_matches("http://"));
    app::push(&mut b, &button);
    until(&mut b, "what the page says", |h| has(h, "Brings what happened"));
    until(&mut b, "the picture", |h| h.query_by_role_and_label(Role::Image, "Picture").is_some());
    assert!(model(&b).technologies["ferry"].description.is_empty(), "nothing is taken over before");
    both(&mut b, "921-what-a-page-says");
    app::push(&mut b, "Take it over");
    until(&mut b, "being saved", is_quiet);
    let t = model(&b).technologies["ferry"].clone();
    assert!(t.description.starts_with("Brings what happened") && t.name == "ferry", "what somebody wrote stays unless it's ticked: {t:?}");
    assert!(t.custom && !t.icon.is_empty(), "{t:?}");
}

/// D11 and D12 in a browser: `browser/outside.cjs` has what's done. It needs node with Playwright and Chromium, so it only runs when asked.
/// `EXCALIPANEL_SHOTS=<folder>` has pictures made.
#[test]
#[ignore = "needs a browser"]
fn channels_and_links_in_a_browser() {
    let (at, r) = (others(), Receiver::start());
    let origin = r.origin.clone();
    let (s, [ann, ..], o, l) = example("outside-browser", &at, |c| c.chats = Outside { inside: vec![origin], ..Default::default() });
    let m = ann.open(&l).p.model;
    let link = |what: Value| ann.send("POST", &format!("/landscapes/{l}/links"), Some(json!({ "what": what }))).ok()["address"].as_str().unwrap().to_string();
    let diagram = m.diagrams.keys().next().unwrap();
    let input = json!({ "address": s.address, "organization": o, "token": ann.token, "hook": r.at("/services/s3cret"), "whole": link(json!({ "kind": "landscape" })), "part": link(json!({ "kind": "diagram", "id": diagram })) });
    let file = folder("outside-browser-own").join("input.json");
    std::fs::write(&file, input.to_string()).unwrap();
    let mut run = std::process::Command::new("node");
    run.arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/browser/outside.cjs")).arg(&file);
    if let Some(s) = std::env::var_os("EXCALIPANEL_SHOTS") {
        run.arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(s));
    }
    assert!(run.status().unwrap().success(), "see above");
    assert_eq!(r.take().len(), 1, "the test, and nothing else");
}
