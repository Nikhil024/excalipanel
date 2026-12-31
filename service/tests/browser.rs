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

/// Landscape, code and deployment diagrams in a link: `browser/c4.cjs` has what's done.
#[test]
#[ignore = "needs node with Playwright and Chromium"]
fn all_of_c4_in_a_link() {
    let s = Server::start("browser-c4");
    let ann = s.user("Ann");
    let o = ann.organization("Acme");
    ann.send("PATCH", &format!("/organizations/{o}"), Some(json!({ "settings": { "links": true } }))).ok();
    let l = ann.publish(&o, &Project::parse(include_str!("../../assets/architecture/templates/explore.excalipanel")).unwrap());
    let link = ann.send("POST", &format!("/landscapes/{l}/links"), Some(json!({ "what": { "kind": "landscape" } }))).ok();
    let mut r = Run::new("node");
    r.arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/browser/c4.cjs")).arg(link["address"].as_str().unwrap_or_else(|| panic!("{link}")));
    if let Some(s) = std::env::var_os("EXCALIPANEL_SHOTS") {
        r.arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(s));
    }
    assert!(r.status().unwrap().success(), "see above");
}

/// What a click in a link lights up: `browser/through.cjs` has what's done.
#[test]
#[ignore = "needs node with Playwright and Chromium"]
fn a_click_in_a_link_lights_up_what_goes_through() {
    let s = Server::start("browser-through");
    let ann = s.user("Ann");
    let o = ann.organization("Acme");
    ann.send("PATCH", &format!("/organizations/{o}"), Some(json!({ "settings": { "links": true } }))).ok();
    let p = Project::parse(include_str!("../../assets/architecture/templates/explore.excalipanel")).unwrap();
    let d = p.model.diagrams.values().find(|d| d.name == "Inside the store").unwrap().id.clone();
    let l = ann.publish(&o, &p);
    let link = ann.send("POST", &format!("/landscapes/{l}/links"), Some(json!({ "what": { "kind": "landscape" }, "view": { "diagram": d } }))).ok();
    let moments = folder("browser-through-moments");
    let shots = std::env::var_os("EXCALIPANEL_SHOTS").map(|s| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(s));
    let mut r = Run::new("node");
    r.arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/browser/through.cjs")).arg(link["address"].as_str().unwrap()).arg(&moments);
    r.args(&shots);
    assert!(r.status().unwrap().success(), "see above");
    let Some(shots) = shots else { return };
    // each moment stays for as long as it did in the browser
    let mut all: Vec<_> = std::fs::read_dir(&moments).unwrap().map(|f| f.unwrap().path()).collect();
    all.sort();
    let at = |f: &std::path::Path| f.file_stem().unwrap().to_str().unwrap().parse::<u64>().unwrap();
    let (w, h) = (825, 540);
    let seen: Vec<Vec<u8>> = all.iter().map(|f| image::imageops::resize(&image::open(f).unwrap().to_rgba8(), w, h, image::imageops::FilterType::CatmullRom).into_raw()).collect();
    let samples: Vec<Vec<u8>> = seen.iter().step_by((seen.len() / 12).max(1)).cloned().collect();
    let mut g = excalidraw_rs::architecture_ui::gif::Gif::new(w as usize, h as usize, &samples).unwrap();
    for (i, p) in seen.iter().enumerate() {
        let long = all.get(i + 1).map_or(100, |n| at(n) - at(&all[i]));
        g.add(p, (long as f64 / 10.0).round() as u16).unwrap();
    }
    std::fs::write(shots.join("829-a-click-in-a-link.gif"), g.finish().unwrap()).unwrap();
}

/// Contracts, channels and documents in a link: `browser/written.cjs` has what's done.
#[test]
#[ignore = "needs node with Playwright and Chromium"]
fn what_is_written_in_a_link() {
    let s = Server::start("browser-written");
    let ann = s.user("Ann");
    let o = ann.organization("Acme");
    ann.send("PATCH", &format!("/organizations/{o}"), Some(json!({ "settings": { "links": true } }))).ok();
    let p = Project::parse(include_str!("../../assets/architecture/templates/explore.excalipanel")).unwrap();
    let l = ann.publish(&o, &p);
    for (id, f) in &p.files {
        let auth = format!("Bearer {}", ann.token);
        http("PUT", &format!("{}/api/landscapes/{l}/files/{id}", s.address), &[("authorization", &auth)], Some(("application/octet-stream", &f.bytes().unwrap())));
    }
    let link = |files: bool| {
        let v = json!({ "what": { "kind": "landscape" }, "written": true, "files": files, "view": { "diagram": "ExploreStoreWarehouse" } });
        ann.send("POST", &format!("/landscapes/{l}/links"), Some(v)).ok()["address"].as_str().unwrap().to_string()
    };
    let mut r = Run::new("node");
    r.arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/browser/written.cjs")).args([link(true), link(false)]);
    if let Some(s) = std::env::var_os("EXCALIPANEL_SHOTS") {
        r.arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(s));
    }
    assert!(r.status().unwrap().success(), "see above");
}

/// The pages about access, data, bills, a year, and the server itself.
#[test]
#[ignore = "needs node with Playwright and Chromium"]
fn pages_of_the_server() {
    use excalipanel_service::plans::Offer;
    use std::sync::Arc;
    use support::company::*;
    let host = "diagrams.acme.example";
    let backups = folder("pages-backups");
    let c = company_with("pages-of-the-server", |c| {
        c.place = Some("At home, in a cupboard".into());
        c.proxies = vec!["127.0.0.1/32".parse().unwrap()];
        c.backups = Some(backups);
        c.plans = Some(Arc::new(Offer::read(r#"{"currency":"EUR","trialDays":14,"plans":[{"key":"small","name":"Small","editor":900,"admin":900,"landscapes":5},{"key":"large","name":"Large","editor":1500,"admin":2000}]}"#).unwrap()));
    });
    // the same time as in the browser, or a trial would be over before it began
    c.s.time.store(excalidraw_rs::model::now_ms(), std::sync::atomic::Ordering::SeqCst);
    let [ann, ben, cleo, olga] = ["Ann", "Ben", "Cleo", "Olga"].map(|n| c.s.user(n));
    c.s.s.store.db().execute("UPDATE subscriptions SET trial_ends = ?", [c.s.s.now() + 14 * DAY]).unwrap();
    // whoever comes by the identity provider is in both organizations
    let gina = c.s.browser_user("Gina");
    c.s.join(&c.o, &gina, "editor", "edit");
    c.s.join(&c.other, &gina, "viewer", "view");
    *c.s.idp.next.lock().unwrap() = Some(person("Gina"));
    let x = ben.open(&c.l);
    for i in 0..3 {
        ben.open(&c.l).does(vec![patch(Kind::Diagram, &x.id("Business"), json!({ "description": format!("As of {i}") }))]).ok();
    }
    c.s.s.back_up().unwrap();
    // the DNS says whatever was asked for, a moment later
    let (s, dns) = (c.s.s.clone(), c.dns.clone());
    std::thread::spawn(move || loop {
        let all: Vec<(String, String)> = {
            let db = s.store.db();
            let mut q = db.prepare("SELECT host, word FROM hosts").unwrap();
            q.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect()
        };
        *dns.all.lock().unwrap() = Some(all.into_iter().map(|(h, w)| (format!("_excalipanel.{h}"), vec![format!("excalipanel={w}")])).collect());
        std::thread::sleep(std::time::Duration::from_millis(100));
    });
    let file = c.s.data.join("input.json");
    let tokens = json!({ "Ann": ann.token, "Ben": ben.token, "Cleo": cleo.token, "Olga": olga.token });
    std::fs::write(&file, json!({ "address": c.s.address, "o": c.o, "host": host, "tokens": tokens }).to_string()).unwrap();
    let mut r = Run::new("node");
    r.arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/browser/server.cjs")).arg(&file);
    if let Some(s) = std::env::var_os("EXCALIPANEL_SHOTS") {
        r.arg(s);
    }
    assert!(r.status().unwrap().success(), "see above");
}

/// The pages about accounts that are kept here.
#[test]
#[ignore = "needs node and playwright"]
fn accounts_in_a_browser() {
    let s = Server::with(folder("accounts-in-a-browser"), |c| {
        c.provider = None;
        c.accounts = true;
        c.operators = vec!["olga@example.com".into()];
    });
    s.time.store(excalidraw_rs::model::now_ms(), std::sync::atomic::Ordering::SeqCst);
    let file = s.data.join("input.json");
    std::fs::write(&file, json!({ "address": s.address, "first": s.s.first_account().unwrap() }).to_string()).unwrap();
    let mut r = Run::new("node");
    r.arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/browser/accounts.cjs")).arg(&file);
    if let Some(s) = std::env::var_os("EXCALIPANEL_SHOTS") {
        r.arg(s);
    }
    assert!(r.status().unwrap().success(), "see above");
}
