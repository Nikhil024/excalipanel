//! The viewer in a real browser, against a real server. These need node with Playwright and Chromium, so they only run when asked:
//!
//!     cargo test -p excalipanel-service --test browser -- --ignored
//!
//! `EXCALIPANEL_SHOTS=<folder>` has pictures made. `EXCALIPANEL_KEEP=<file>` has a server go on until the file is deleted, with the addresses
//! of links in it.

mod support;
use excalidraw_rs::architecture::picture::{self, Look};
use excalidraw_rs::architecture::shared::Deed;
use excalidraw_rs::architecture::*;
use serde_json::{Value, json};
use std::process::Command as Run;
use support::*;

struct Place {
    s: Server,
    o: Id,
    l: Id,
    ann: User,
}

/// The example, with a flow that has parallel paths, and an organization that has links turned on.
fn place(name: &str) -> Place {
    let s = Server::start(name);
    let ann = s.user("Ann");
    let o = ann.organization("Acme");
    ann.send("PATCH", &format!("/organizations/{o}"), Some(json!({ "settings": { "links": true } }))).ok();
    let p = Project::parse(include_str!("../../assets/architecture/checkout.excalipanel")).unwrap();
    let l = ann.publish(&o, &p);
    let steps = json!([
        { "id": "n1", "kind": "message", "title": "Tells of the order", "connection": "tells", "from": "api", "to": "worker" },
        { "id": "n2", "kind": "parallel", "title": "Meanwhile", "paths": [
            { "id": "n2a", "name": "The shopper", "steps": [{ "id": "n3", "kind": "message", "title": "Shows the number", "connection": "places", "from": "api", "to": "web", "response": true }] },
            { "id": "n2b", "name": "The mail", "steps": [{ "id": "n4", "kind": "message", "title": "Sends the receipt", "connection": "mails", "from": "worker", "to": "mail" }] },
        ] },
        { "id": "n5", "kind": "subflow", "flow": "flow-order" },
        { "id": "n6", "kind": "process", "title": "Is ready for the next one", "object": "api" },
    ]);
    let f = Flow { id: "flow-after".into(), name: "After an order".into(), diagram: "inside".into(), order: 1.0, steps: serde_json::from_value(steps).unwrap(), ..Default::default() };
    ann.open(&l).does(vec![Command::Put { record: Record::Flow(f.into()) }]).ok();
    Place { s, o, l, ann }
}

impl Place {
    fn link(&self, v: Value) -> Value {
        self.ann.send("POST", &format!("/landscapes/{}/links", self.l), Some(v)).ok()
    }

    /// One of each kind, by name.
    fn links(&self, parent: &str) -> Value {
        let c = self.ann.open(&self.l);
        c.ask(Deed::KeepVersion { id: None, name: "Before the move".into(), notes: String::new() }).ok();
        self.ann.open(&self.l).ask(Deed::NewDraft { id: None, name: "Pay by invoice".into(), description: String::new() }).ok();
        let p = self.ann.open(&self.l).p;
        let landscape = json!({ "kind": "landscape" });
        json!({
            "landscape": self.link(json!({ "what": landscape })),
            "flow": self.link(json!({ "what": { "kind": "landscape" }, "view": { "flow": "flow-order", "step": "o5" }, "hosts": [parent] })),
            "diagram": self.link(json!({ "what": { "kind": "diagram", "id": "business" } })),
            "object": self.link(json!({ "what": { "kind": "object", "id": "api" } })),
            "version": self.link(json!({ "what": landscape, "source": { "kind": "version", "id": p.versions[0].id } })),
            "draft": self.link(json!({ "what": landscape, "source": { "kind": "draft", "id": p.drafts[0].id } })),
            "password": self.link(json!({ "what": { "kind": "diagram", "id": "inside" }, "password": "correct horse", "hosts": [parent] })),
            "closed": self.link(json!({ "what": landscape })),
        })
    }
}

/// Serves pages that have a link in a frame, as somebody's documentation does.
fn parent(pages: Vec<(&'static str, String)>) -> impl FnOnce(std::net::TcpListener) {
    move |l| {
        let mut r = axum::Router::new();
        for (p, html) in pages {
            r = r.route(p, axum::routing::get(async move || axum::response::Html(html)));
        }
        l.set_nonblocking(true).unwrap();
        let _in = runtime().enter();
        let l = tokio::net::TcpListener::from_std(l).unwrap();
        runtime().spawn(async move { axum::serve(l, r).await });
    }
}

/// S01, S02, S03, S05 and S06, as somebody does them in a browser: `browser/look.cjs` has what's done and what has to come of it.
#[test]
#[ignore = "needs a browser"]
fn in_a_real_browser() {
    let a = place("browser");
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let at = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    let links = a.links(&at);
    let page = |code: &str| format!("<!doctype html><title>Handbook</title><style>body{{font:16px sans-serif;max-width:860px;margin:30px auto}}</style><h1>How an order is placed</h1><p>From our handbook.</p>{code}<p>More text below it.</p>");
    let code = |k: &str| links[k]["embed"].as_str().unwrap().to_string();
    let open = code("flow").replace("/embed/", "/view/");
    parent(vec![("/flow", page(&code("flow"))), ("/password", page(&code("password"))), ("/open", page(&open)), ("/refused", page(&code("landscape")))])(l);
    // what the app itself draws, to be laid over what the browser shows
    let p = a.ann.open(&a.l).p;
    let own = folder("browser-own");
    for dark in [false, true] {
        let s = picture::picture(&p.model, &p.model.diagrams["inside"], &p.files, &picture::Shown::default());
        std::fs::write(own.join(if dark { "dark.png" } else { "light.png" }), picture::png(&s, &Look { dark, width: 1200.0, ..Default::default() }).unwrap()).unwrap();
    }
    let input = json!({ "address": a.s.address, "parent": at, "links": links, "own": own, "api": format!("{}/api/landscapes/{}", a.s.address, a.l), "organization": format!("{}/api/organizations/{}", a.s.address, a.o), "token": a.ann.token });
    let file = own.join("input.json");
    std::fs::write(&file, input.to_string()).unwrap();
    if let Some(keep) = std::env::var_os("EXCALIPANEL_KEEP") {
        std::fs::write(&keep, input.to_string()).unwrap();
        while std::path::Path::new(&keep).exists() {
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
        return;
    }
    let shots = std::env::var_os("EXCALIPANEL_SHOTS").map(|s| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(s));
    let mut r = Run::new("node");
    r.arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/browser/look.cjs")).arg(&file);
    if let Some(s) = shots {
        r.arg(s);
    }
    assert!(r.status().unwrap().success(), "see above");
}
