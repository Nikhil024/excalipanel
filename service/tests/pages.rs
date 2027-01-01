//! The pages for people who are signed in, and for signing in.

mod support;
use serde_json::json;
use support::company::*;
use std::sync::Arc;
use support::*;

const PAGES: [&str; 10] = ["/", "/account", "/proposals", "/o/abc", "/o/abc/people", "/landscapes/abc", "/invitations/abc", "/o/abc/settings", "/assistants/new", "/reference"];

/// Pages are the same for everybody, and tell nothing. Nothing in them comes from elsewhere, and no script is in the page itself.
#[test]
fn pages_are_only_from_here() {
    let s = Server::start("pages");
    let get = |p: &str| http("GET", &format!("{}{p}", s.address), &[], None);
    let first = get("/").text;
    for p in PAGES {
        let a = get(p);
        assert_eq!((a.status, a.header("content-type"), &a.text), (200, Some("text/html; charset=utf-8"), &first), "{p}");
        let csp = a.header("content-security-policy").unwrap();
        assert!(csp.contains("default-src 'none'") && csp.contains("script-src 'self';") && csp.contains("style-src 'self';") && csp.contains("frame-ancestors 'none'") && !csp.contains("unsafe"), "{csp}");
        assert_eq!((a.header("x-content-type-options"), a.header("referrer-policy")), (Some("nosniff"), Some("no-referrer")));
    }
    assert!(!first.contains("style=") && !first.contains("onclick") && !first.contains("<style") && first.matches("<script").count() == 9);
    let (js, css) = (get("/admin/app.js"), get("/admin/app.css"));
    let programs = get("/admin/programs.js").text + &get("/admin/assistants.js").text + &get("/admin/reference.js").text + &get("/admin/boards.js").text;
    assert_eq!((js.header("content-type"), css.header("content-type"), get("/admin/icon.svg").status), (Some("text/javascript; charset=utf-8"), Some("text/css; charset=utf-8"), 200));
    for bad in ["innerHTML", "outerHTML", "insertAdjacentHTML", "document.write", "eval(", "new Function"] {
        assert!(!js.text.contains(bad) && !programs.contains(bad), "{bad}");
    }
    for t in [&first, &js.text, &programs, &css.text] {
        // the page of the app is linked to, and that's all
        let outside: Vec<&str> = t.match_indices("https://").map(|(i, _)| &t[i..(i + 45).min(t.len())]).filter(|u| !u.starts_with("https://github.com/Nikhil024/excalipanel") && !u.starts_with("https://'")).collect();
        assert!(outside.is_empty() && !t.contains("@import"), "{outside:?}");
    }
    assert!(js.text.contains("'X-Excalipanel'"));
    assert_eq!(get("/nothing").status, 404);
}

/// Editors get what a file for an import looks like, without anybody being signed in.
#[test]
fn the_schema_for_imports_is_there() {
    let s = Server::start("schema");
    let a = http("GET", &format!("{}/schemas/landscape.json", s.address), &[], None);
    assert_eq!((a.status, a.header("content-type"), a.header("access-control-allow-origin")), (200, Some("application/schema+json"), Some("*")));
    let checks = jsonschema::validator_for(&a.json).unwrap();
    assert!(checks.is_valid(&json!({ "format": "excalipanel-model", "version": 1 })));
    assert!(!checks.is_valid(&json!({ "format": "excalipanel-model", "version": 1, "objects": 3 })));
}

/// What a page is told of the server before anybody is signed in is who to sign in with.
#[test]
fn a_page_knows_little_before_signing_in() {
    let c = company("about");
    let a = http("GET", &format!("{}/api/about", c.s.address), &[], None).ok();
    assert_eq!(a, json!({ "accounts": false, "mail": false, "provider": "Test", "signedIn": false, "sso": false }));
    let olga = c.s.user("Olga");
    let of = |u: &User| u.get("/about").ok();
    assert_eq!((of(&c.ann)["operator"].as_bool(), of(&olga)["operator"].as_bool(), of(&c.ann)["mail"].as_bool()), (Some(false), Some(true), Some(true)));
    assert_eq!(of(&c.ann)["address"], c.s.address);
}

/// Whoever signs in with a browser and fails gets a page with why, and programs get what they always do.
#[test]
fn signing_in_fails_with_a_page() {
    let s = Server::start("failed");
    let back = format!("{}/sign-in/back?error=%3Cscript%3E&state=x", s.address);
    let page = http("GET", &back, &[("accept", "text/html,application/xhtml+xml")], None);
    assert_eq!((page.status, page.header("content-type")), (409, Some("text/html; charset=utf-8")));
    assert!(page.text.contains("didn't sign you in") && !page.text.contains("<script") && page.header("content-security-policy").unwrap().contains("script-src 'self'"));
    assert_eq!(http("GET", &back, &[], None).json["error"], "conflict");
    // what the provider told of somebody is only text
    *s.idp.next.lock().unwrap() = Some(Person { verified: false, email: "<b>@example.com".into(), ..person("Eve") });
    let (a, _) = s.browser(Person { verified: false, email: "<b>@example.com".into(), ..person("Eve") }, "/sign-in");
    assert_eq!(a.status, 403);
}

/// A page of somebody else can have a browser send the cookie, but it can't change anything, whatever it asks for.
#[test]
fn changes_need_the_header() {
    let c = company("header");
    let jar = format!("excalipanel-session={}", c.ann.token);
    let paths = [
        ("POST", c.at("/invitations")), ("POST", c.at("/domains")), ("POST", c.at("/teams")), ("POST", c.at("/webhooks/x/secret")), ("POST", c.at("/technologies")), ("DELETE", c.at("/first-steps")),
        ("POST", format!("/landscapes/{}/copy", c.l)), ("POST", format!("/landscapes/{}/views", c.l)), ("POST", "/invitations/x".into()), ("POST", format!("/joinable/{}", c.o)), ("POST", "/proposals/x".into()),
    ];
    for (method, p) in paths {
        let a = http(method, &format!("{}/api{p}", c.s.address), &[("cookie", &jar)], Some(("application/json", b"{}")));
        assert_eq!(a.status, 403, "{method} {p}: {}", a.text);
        assert!(a.text.contains("X-Excalipanel"));
    }
    // and without a session nothing is answered at all
    for p in [c.at("/people"), c.at("/teams"), c.at("/activity"), c.at("/news"), c.at("/technologies"), c.at("/invitations"), "/joinable".into(), "/recents".into(), "/proposals".into(), "/invitations".into()] {
        assert_eq!(http("GET", &format!("{}/api{p}", c.s.address), &[], None).status, 401, "{p}");
    }
}

/// Not a test: keeps a server running with an organization in it, for looking at the pages. It writes where it is, and how to be
/// signed in, into the file that `EXCALIPANEL_LOOK` says, and runs until that's deleted.
#[test]
#[ignore = "runs until it's stopped"]
fn a_server_to_look_at() {
    let Ok(file) = std::env::var("EXCALIPANEL_LOOK") else { return };
    let c = company("look");
    let olga = c.s.user("Olga");
    let v = json!({
        "address": c.s.address, "organization": c.o, "landscape": c.l, "other": c.other,
        "people": { "ann": c.ann.token, "ben": c.ben.token, "cleo": c.cleo.token, "dan": c.dan.token, "eve": c.eve.token, "olga": olga.token },
        "ids": { "ann": c.ann.id, "ben": c.ben.id, "cleo": c.cleo.id },
    });
    std::fs::write(&file, v.to_string()).unwrap();
    while std::path::Path::new(&file).exists() {
        for m in c.mail() {
            println!("To {}: {}\n{}", m.to, m.subject, m.text);
        }
        // the domain says what it should once somebody asked for it
        let word: Option<String> = c.s.s.store.db().query_row("SELECT word FROM domains WHERE domain = 'example.com'", [], |r| r.get(0)).ok();
        if let Some(w) = word {
            c.dns.all.lock().unwrap().as_mut().unwrap().insert("_excalipanel.example.com".into(), vec![format!("excalipanel={w}")]);
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
        c.s.pass(500);
    }
}

/// Webhooks as an admin sees them: `browser/webhooks.cjs` has what's done and what has to come of it. It needs node with Playwright and
/// Chromium, so it only runs when asked. `EXCALIPANEL_SHOTS=<folder>` has pictures made:
///
///     EXCALIPANEL_SHOTS=docs/architecture/screenshots cargo test -p excalipanel-service --test pages -- --ignored webhooks
#[test]
#[ignore = "needs a browser"]
fn webhooks_in_a_real_browser() {
    use support::receiver::*;
    let (r, book) = (Receiver::start(), Arc::new(Book::default()));
    let hook = format!("http://hooks.example.com:{}", r.port);
    book.says("hooks.example.com", &[&["127.0.0.1"]]);
    // it's there when it's looked at the first time, and then no more
    book.says("wiki.example.com", &[&["8.8.8.8"], &[]]);
    let c = company_with("hooks-browser", |c| sending(c, &[&hook], &book));
    let tick = || c.s.time.store(excalidraw_rs::model::now_ms(), std::sync::atomic::Ordering::SeqCst);
    tick();
    c.ann.program(&c.o, "Nightly sync", "write", &[]);
    let own = folder("hooks-browser-own");
    let (file, go) = (own.join("input.json"), own.join("go"));
    let input = json!({ "address": c.s.address, "organization": c.o, "landscape": c.l, "token": c.ann.token, "hook": format!("{hook}/changes"), "go": go });
    std::fs::write(&file, input.to_string()).unwrap();
    let mut run = std::process::Command::new("node");
    run.arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/browser/webhooks.cjs")).arg(&file);
    if let Some(s) = std::env::var_os("EXCALIPANEL_SHOTS") {
        run.arg(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(s));
    }
    let (mut child, mut changed) = (run.spawn().unwrap(), false);
    let status = loop {
        if let Some(s) = child.try_wait().unwrap() {
            break s;
        }
        tick();
        if go.exists() && !changed {
            let open = || c.ann.open(&c.l);
            let shop = open().id("Shop");
            r.answers(&[204, 204, 500]);
            open().does(rename(&shop, "Online shop")).ok();
            open().does(vec![patch(excalidraw_rs::architecture::Kind::Object, &shop, json!({ "caption": "Sells things" }))]).ok();
            c.s.send_events();
            let wire = open().p.model.connections.values().next().unwrap().id.clone();
            open().does(vec![patch(excalidraw_rs::architecture::Kind::Connection, &wire, json!({ "name": "Orders" }))]).ok();
            let new = excalidraw_rs::architecture::Object { name: "Stock".into(), kind: excalidraw_rs::architecture::ObjectKind::System, id: "stock".into(), ..(*open().p.model.objects[&shop]).clone() };
            open().does(vec![excalidraw_rs::architecture::Command::Put { record: excalidraw_rs::architecture::Record::Object(new.into()) }]).ok();
            changed = true;
        }
        c.s.send_events();
        std::thread::sleep(std::time::Duration::from_millis(100));
    };
    assert!(status.success(), "see above");
}
