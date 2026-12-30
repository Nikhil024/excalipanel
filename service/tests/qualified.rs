//! Z01: all of it at once. Two organizations that are made up, everybody who can be in one, and every way in there is, with single sign-on, the audit log and
//! webhooks turned on. The same is asked each way, and the answer has to be the same. Then somebody may do less, the server gets back from a backup, and it's all asked again.

mod support;
use base64::Engine;
use excalidraw_rs::architecture::shared::Deed;
use excalidraw_rs::architecture::{Id, Kind};
use excalidraw_rs::model::new_id;
use excalipanel_service::jobs::counts;
use excalipanel_service::{backups, stream};
use serde_json::{Value, json};
use sha2::Digest;
use std::collections::BTreeMap;
use std::sync::Arc;
use support::company::*;
use support::receiver::*;
use support::*;

const VERIFIER: &str = "a-verifier-that-nobody-else-knows-and-that-is-long-enough";
const HOST: &str = "diagrams.acme.example";

/// What's asked for, in the order of the tables below.
const ASKED: [&str; 7] = ["look", "change", "take along", "see comments", "see who is here", "decide", "look at another organization's"];

/// Somebody or something that comes in some way.
#[derive(Clone)]
enum Way {
    /// The app, or a page with a cookie.
    Person(User),
    Page(User),
    /// The same person at the name that the organization has.
    Named(User),
    Key(Program),
    Assistant(String),
    Link(String),
}

struct All {
    c: Company,
    l2: Id,
    shop: Id,
    /// In the order they're listed.
    ways: Vec<(&'static str, Way)>,
}

fn at(address: &str, method: &str, path: &str, headers: &[(&str, &str)], body: Option<Value>) -> Answer {
    let b = body.map(|b| b.to_string());
    http(method, &format!("{address}{path}"), headers, b.as_ref().map(|b| ("application/json", b.as_bytes())))
}

/// Lets an assistant in for somebody, as the page does it.
fn assistant(u: &User, o: &str, write: bool) -> String {
    let back = "http://127.0.0.1:43111/callback";
    let r = at(&u.address, "POST", "/oauth/register", &[], Some(json!({ "client_name": "Test", "redirect_uris": [back], "token_endpoint_auth_method": "none", "grant_types": ["authorization_code"] }))).ok();
    let client = r["client_id"].as_str().unwrap();
    let challenge = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sha2::Sha256::digest(VERIFIER.as_bytes()));
    let y = u.send("POST", "/assistants", Some(json!({ "client": client, "back": back, "challenge": challenge, "organization": o, "landscapes": null, "write": write, "days": 30 }))).ok();
    let form = serde_urlencoded::to_string([("grant_type", "authorization_code"), ("client_id", client), ("code", y["code"].as_str().unwrap()), ("redirect_uri", back), ("code_verifier", VERIFIER), ("resource", &format!("{}/mcp", u.address))]).unwrap();
    http("POST", &format!("{}/oauth/token", u.address), &[], Some(("application/x-www-form-urlencoded", form.as_bytes()))).ok()["access_token"].as_str().unwrap().into()
}

impl All {
    /// `y` where it's let through, `-` where it isn't, and a space where there's no such thing that way.
    fn asked(&self, w: &Way) -> String {
        let (l, o, shop, l2) = (&self.c.l, &self.c.o, &self.shop, &self.l2);
        let word = json!({ "caption": format!("Sells {}", new_id()) });
        let fine = |a: Answer| match a.status {
            200..=299 => 'y',
            400..=499 => '-',
            n => panic!("{n}: {}", a.text),
        };
        let as_person = |u: &User, send: &dyn Fn(&str, &str, Option<Value>) -> Answer| -> Vec<char> {
            let base = send("GET", &format!("/landscapes/{l}"), None).json["seq"].as_u64().unwrap_or(0);
            let r = excalidraw_rs::architecture::shared::Request { id: new_id(), base, deed: Deed::Change { draft: None, label: "Change".into(), commands: vec![patch(Kind::Object, shop, word.clone())] } };
            let _ = u;
            vec![
                fine(send("GET", &format!("/landscapes/{l}/project"), None)),
                fine(send("POST", &format!("/landscapes/{l}/requests"), Some(serde_json::to_value(r).unwrap()))),
                fine(send("GET", &format!("/landscapes/{l}/export"), None)),
                fine(send("GET", &format!("/landscapes/{l}/threads"), None)),
                fine(send("GET", &format!("/organizations/{o}/members"), None)),
                fine(send("PATCH", &format!("/organizations/{o}"), Some(json!({ "settings": { "line": "curved" } })))),
                if ["project", "export", "threads", "links", "file"].iter().map(|p| format!("/landscapes/{l2}/{p}")).chain(["", "/members", "/landscapes", "/audit", "/doors"].iter().map(|p| format!("/organizations/{}{p}", self.c.other)))
                    .any(|p| send("GET", &p, None).status < 400) { 'y' } else { '-' },
            ]
        };
        let out: Vec<char> = match w {
            Way::Person(u) => as_person(u, &|m, p, b| u.send(m, p, b)),
            Way::Page(u) => as_person(u, &|m, p, b| at(&u.address, m, &format!("/api{p}"), &[("cookie", &format!("excalipanel-session={}", u.token)), ("x-excalipanel", "1")], b)),
            Way::Named(u) => as_person(u, &|m, p, b| at(&u.address, m, &format!("/api{p}"), &[("host", HOST), ("cookie", &format!("excalipanel-session={}", u.token)), ("x-excalipanel", "1")], b)),
            Way::Key(k) => vec![
                fine(k.get(&format!("/landscapes/{l}/objects"))),
                fine(k.send("PATCH", &format!("/landscapes/{l}/objects/{shop}"), Some(word))),
                fine(k.get(&format!("/landscapes/{l}/objects.csv"))),
                fine(k.get(&format!("/landscapes/{l}/comments"))),
                fine(k.get(&format!("/organizations/{o}/members"))),
                fine(k.send("PATCH", &format!("/organizations/{o}"), Some(json!({ "settings": { "line": "curved" } })))),
                if [format!("/landscapes/{l2}"), format!("/landscapes/{l2}/objects"), format!("/landscapes/{l2}/comments"), format!("/landscapes/{l2}/links"), format!("/organizations/{}/members", self.c.other)].iter().any(|p| k.get(p).status < 400) { 'y' } else { '-' },
            ],
            Way::Assistant(t) => {
                let tool = |name: &str, args: Value| {
                    let a = at(&self.c.s.address, "POST", "/mcp", &[("authorization", &format!("Bearer {t}")), ("accept", "application/json, text/event-stream")], Some(json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": name, "arguments": args } })));
                    if a.status < 300 && a.json["error"].is_null() && a.json["result"]["isError"] != true { 'y' } else { '-' }
                };
                vec![
                    tool("search_model", json!({ "project": l, "text": "shop" })),
                    tool("start_proposal", json!({ "project": l, "name": format!("Try {}", new_id()), "description": "" })),
                    ' ', ' ', ' ', ' ',
                    tool("search_model", json!({ "project": l2, "text": "Shop" })),
                ]
            }
            Way::Link(t) => {
                let v = |t: &str, p: &str| at(&self.c.s.address, "GET", &format!("/view/{t}/{p}"), &[], None);
                let m = v(t, "model");
                let secret = m.text.contains("only for us") || v(t, "about").text.contains("only for us");
                vec![fine(m), ' ', ' ', if secret { 'y' } else { '-' }, ' ', ' ', ' ']
            }
        };
        out.into_iter().collect()
    }

    fn table(&self) -> BTreeMap<&'static str, String> {
        self.ways.iter().map(|(n, w)| (*n, self.asked(w))).collect()
    }

    fn check(&self, when: &str, expected: &[(&str, &str)]) {
        let all = self.table();
        println!("{when}");
        for (n, r) in &all {
            println!("  {n:<34} {}", ASKED.iter().zip(r.chars()).map(|(a, c)| format!("{a}: {c}")).collect::<Vec<_>>().join(", "));
        }
        for (n, r) in expected {
            assert_eq!(all[n], *r, "{n}, {when}");
        }
        assert_eq!(all.len(), expected.len());
    }
}

fn all(r: &Receiver, book: &Arc<Book>, dir: &std::path::Path) -> All {
    let (origin, dir) = (r.origin.clone(), dir.to_path_buf());
    let c = company_with("qualified", |c| {
        sending(c, &[&origin, "http://hooks.example.com"], book);
        c.backups = Some(dir);
    });
    let l2 = c.dan.landscape(&c.other);
    let shop = c.ann.open(&c.l).id("Shop");
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "links": true, "integrations": true, "assistants": "write" } }))).ok();
    c.ann.send("POST", &format!("/landscapes/{}/threads", c.l), Some(json!({ "id": new_id(), "comment": new_id(), "anchor": { "diagram": c.ann.open(&c.l).id("Business"), "object": shop, "x": 0.0, "y": 0.0 }, "category": "question", "text": "This is only for us" }))).ok();
    let h = c.ann.send("POST", &c.at("/hosts"), Some(json!({ "host": HOST }))).ok();
    c.dns.all.lock().unwrap().as_mut().unwrap().insert(h["record"].as_str().unwrap().into(), vec![h["value"].as_str().unwrap().into()]);
    c.ann.send("POST", &c.at(&format!("/hosts/{}/check", h["id"].as_str().unwrap())), Some(json!({}))).ok();
    let key = |level: &str| c.ann.program(&c.o, level, level, &[]);
    let link = c.ann.send("POST", &format!("/landscapes/{}/links", c.l), Some(json!({ "name": "All", "what": { "kind": "landscape" } }))).ok();
    let link = link["address"].as_str().unwrap().rsplit("/view/").next().unwrap().split('#').next().unwrap().to_string();
    let named = |u: &User| {
        let token = new_id() + &new_id();
        // as it's begun there, see `doors`
        let q = "INSERT INTO sessions (print, id, user, device, created, seen, ends, alone, only_in) VALUES (?, ?, ?, 'There', ?4, ?4, ?4 + 86400000, 0, ?5)";
        c.s.s.store.db().execute(q, (excalipanel_service::print_of(&token), new_id(), &u.id, START, &c.o)).unwrap();
        User { token, ..u.clone() }
    };
    let ways = vec![
        ("an admin in the app", Way::Person(c.ann.clone())), ("an editor in the app", Way::Person(c.ben.clone())), ("a viewer in the app", Way::Person(c.cleo.clone())), ("somebody else's admin in the app", Way::Person(c.dan.clone())),
        ("nobody's member in the app", Way::Person(c.eve.clone())), ("an editor on the pages", Way::Page(c.ben.clone())), ("a viewer on the pages", Way::Page(c.cleo.clone())), ("an admin at the own name", Way::Named(named(&c.ann))), ("an editor at the own name", Way::Named(named(&c.ben))),
        ("a key that reads", Way::Key(key("read"))), ("a key that writes", Way::Key(key("write"))), ("a key that manages", Way::Key(key("admin"))),
        ("an editor's assistant", Way::Assistant(assistant(&c.ben, &c.o, true))), ("a viewer's assistant", Way::Assistant(assistant(&c.cleo, &c.o, true))), ("whoever has a link", Way::Link(link)),
    ];
    All { c, l2, shop, ways }
}

const AS_IT_SHOULD_BE: [(&str, &str); 15] = [
    ("an admin in the app", "yyyyyy-"), ("an editor in the app", "yyyyy--"), ("a viewer in the app", "y-yyy--"), ("somebody else's admin in the app", "------y"), ("nobody's member in the app", "-------"),
    ("an editor on the pages", "yyyyy--"), ("a viewer on the pages", "y-yyy--"), ("an admin at the own name", "yyyyyy-"), ("an editor at the own name", "yyyyy--"),
    ("a key that reads", "y-yyy--"), ("a key that writes", "yyyyy--"), ("a key that manages", "yyyyyy-"),
    ("an editor's assistant", "yy    -"), ("a viewer's assistant", "y-    -"), ("whoever has a link", "y  -   "),
];

/// The acceptance test: the same answer every way, less at once for whoever may do less, all of it again from a backup, and nothing of the one organization at the other.
#[test]
fn every_way_in_gives_the_same_answer() {
    let (r, book, dir) = (Receiver::start(), Arc::new(Book::default()), folder("qualified-backups"));
    let mut a = all(&r, &book, &dir);
    a.check("At first", &AS_IT_SHOULD_BE);

    // two work at once, and one of them loses the connection
    let (ben, cleo) = (a.c.ben.clone(), a.c.cleo.clone());
    let x = ben.open(&a.c.l);
    let news = cleo.listen(&a.c.l, x.seq);
    news.wait("ready");
    x.does(vec![patch(Kind::Object, &a.shop, json!({ "name": "First" }))]).ok();
    assert_eq!(news.wait("change")["seq"], x.seq + 1);
    a.c.s.wire.cut();
    a.c.s.wire.mend();
    let far = ben.open(&a.c.l);
    far.does(vec![patch(Kind::Object, &a.shop, json!({ "name": "Second" }))]).ok();
    let again = cleo.listen(&a.c.l, x.seq + 1);
    assert_eq!(again.wait("change")["seq"], x.seq + 2, "nothing is missing after it");

    // a webhook, and where the log goes. Both fail once, and miss nothing
    let Way::Key(admin) = a.ways[11].1.clone() else { unreachable!() };
    admin.send("POST", "/webhooks", Some(json!({ "name": "All", "url": r.at("/hook"), "events": ["object"], "landscapes": null }))).ok();
    a.c.ann.send("PUT", &a.c.at("/audit/stream"), Some(json!({ "url": format!("{}/log", r.origin), "active": true }))).ok();
    r.answers(&[500, 500]);
    ben.open(&a.c.l).does(vec![patch(Kind::Object, &a.shop, json!({ "name": "Third" }))]).ok();
    a.c.s.send_events();
    runtime().block_on(stream::send(a.c.s.s.clone(), false)).unwrap();
    a.c.s.pass(DAY / 24);
    a.c.s.send_events();
    runtime().block_on(stream::send(a.c.s.s.clone(), false)).unwrap();
    let got = r.take();
    let hook = |g: &&Got| g.path.contains("/hook");
    let ids: Vec<&str> = got.iter().filter(hook).map(|g| g.id.as_str()).collect();
    assert!(ids.len() >= 2 && ids.iter().all(|i| *i == ids[0]), "the same event until it arrives: {ids:?}");
    let numbers: std::collections::BTreeSet<i64> = got.iter().filter(|g| g.path.contains("/log")).flat_map(|g| g.json["entries"].as_array().unwrap().iter().map(|e| e["number"].as_i64().unwrap()).collect::<Vec<_>>()).collect();
    assert!(numbers.len() > 1 && numbers.last().unwrap() - numbers.first().unwrap() + 1 == numbers.len() as i64, "{numbers:?}");
    for g in &got {
        assert!(!g.body.contains(&a.c.other) && !g.body.contains(&a.l2) && !g.body.contains("dan@example.com"), "nothing of the other one: {}", g.body);
    }

    // an hour is as long as an assistant has with one token
    for (n, u) in [("an editor's assistant", &ben), ("a viewer's assistant", &cleo)] {
        let t = assistant(u, &a.c.o, true);
        a.ways.iter_mut().find(|w| w.0 == n).unwrap().1 = Way::Assistant(t);
    }
    // everything is kept as it is now, and then Ben only looks. It counts at once, every way that he has
    let was = counts(&a.c.s.s.store, &a.c.l, None).unwrap();
    let backup = backups::keep(&a.c.s.s.store, &dir, a.c.s.s.now(), 3).unwrap();
    a.c.ann.send("PATCH", &a.c.at(&format!("/members/{}", ben.id)), Some(json!({ "role": "viewer" })));
    let less = |n: &str| match n {
        "an editor in the app" | "an editor on the pages" | "an editor at the own name" => "y-yyy--",
        "an editor's assistant" => "y-    -",
        n => AS_IT_SHOULD_BE.iter().find(|a| a.0 == n).unwrap().1,
    };
    a.check("After Ben may only look", &AS_IT_SHOULD_BE.map(|(n, _)| (n, less(n))));
    // and then he's taken out, and links are turned off
    a.c.ann.send("DELETE", &a.c.at(&format!("/members/{}", ben.id)), None);
    a.c.ann.send("PATCH", &a.c.at(""), Some(json!({ "settings": { "links": false } }))).ok();
    let gone = |n: &str| match n {
        "an editor in the app" | "an editor on the pages" | "an editor at the own name" => "-------",
        "an editor's assistant" => "-    -",
        "whoever has a link" => "-  -   ",
        n => less(n),
    };
    let t = a.table();
    for (n, _) in AS_IT_SHOULD_BE {
        let (is, should) = (t[n].replace(' ', ""), gone(n).replace(' ', ""));
        assert_eq!(is.chars().all(|c| c == '-'), should.chars().all(|c| c == '-'), "{n}: {is}");
    }

    // the server is gone, and gets back from the backup. All of it is as it was then
    let new = folder("qualified-again");
    backups::go_back(&new, &backup, None, a.c.s.s.now()).unwrap();
    a.c.s.go_on_with(new);
    assert_eq!(counts(&a.c.s.s.store, &a.c.l, None).unwrap(), was);
    a.check("From a backup", &AS_IT_SHOULD_BE);
}

/// What there is and isn't is written down for this version, and nobody forgets that with the next one.
#[test]
fn what_there_is_is_written_down() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/architecture");
    let v: Value = serde_json::from_str(&std::fs::read_to_string(root.join("capabilities.json")).unwrap()).unwrap();
    assert_eq!(v["version"], env!("CARGO_PKG_VERSION"), "look at docs/architecture/capabilities.json for the new version");
    let all = v["capabilities"].as_array().unwrap();
    assert!(all.len() > 30);
    for c in all {
        let (name, state) = (c["name"].as_str().unwrap(), c["state"].as_str().unwrap());
        assert!(["there", "off until it's turned on", "partly", "not there"].contains(&state), "{name}: {state}");
        assert_eq!(matches!(state, "partly" | "not there"), c["why"].is_string(), "{name} says why if it isn't all there");
        if let Some(d) = c["about"].as_str() {
            assert!(root.join(d).exists(), "{name}: {d}");
        }
    }
}
