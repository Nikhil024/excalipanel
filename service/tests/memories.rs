//! What's noted beside a landscape, and sessions of agents that work on it (D08, D09): by people in the app, by programs with a key, by assistants over
//! MCP, and by the command line. With who may do what, what nobody else gets to know, and what happens if two ask at the same moment.

mod support;
use base64::Engine;
use excalidraw_rs::architecture::memory::{Memory, MemoryKind};
use excalidraw_rs::architecture::shared::Deed;
use excalidraw_rs::architecture::work::{Work, WorkState};
use excalidraw_rs::architecture::*;
use excalipanel_cli::{Around, Said, run};
use serde_json::{Value, json};
use sha2::Digest;
use support::company::*;
use support::*;

const MINUTE: i64 = 60_000;

fn at(c: &Company, p: &str) -> String {
    format!("/landscapes/{}{p}", c.l)
}

fn note(title: &str) -> Value {
    json!({ "title": title, "text": "Because [[Shop]] needs it.", "kind": "pitfall", "about": ["Shop"] })
}

fn memories(c: &Company, u: &User) -> Vec<Memory> {
    serde_json::from_value(u.get(&at(c, "/memories")).ok()["memories"].clone()).unwrap()
}

fn sessions(c: &Company, u: &User) -> Vec<Work> {
    serde_json::from_value(u.get(&at(c, "/work")).ok()["sessions"].clone()).unwrap()
}

#[test]
fn people_note_what_others_need_to_know() {
    let c = company("memories-people");
    let events = c.cleo.listen(&c.l, 0);
    // who edits notes, who looks reads, and for others there's nothing
    assert_eq!(c.each("POST", &at(&c, "/memories"), Some(json!({ "title": "" }))), [400, 400, 403, 404]);
    assert_eq!(c.each("GET", &at(&c, "/memories"), None), [200, 200, 200, 404]);
    let a = c.ben.send("POST", &at(&c, "/memories"), Some(note("Orders come twice")));
    assert_eq!(a.status, 201);
    let v = a.ok();
    let r: Memory = serde_json::from_value(v["memory"].clone()).unwrap();
    assert_eq!((v["outcome"].as_str().unwrap(), r.author.as_str(), r.program, r.kind, r.about[0].name.as_str(), r.confirmed), ("new", "Ben", false, MemoryKind::Pitfall, "Shop", START));
    // whoever has it open sees it at once
    assert_eq!(serde_json::from_value::<Memory>(events.wait("memory")).unwrap(), r);
    // it's no change of the landscape, and nobody who opens that has to know of it
    let x = c.ben.open(&c.l);
    assert!(x.seq == 0 && x.p.memories.is_empty());
    // the same again confirms it, whoever says it
    c.s.pass(5 * DAY);
    let v = c.ann.send("POST", &at(&c, "/memories"), Some(note("  orders come TWICE "))).ok();
    assert_eq!((v["outcome"].as_str().unwrap(), v["memory"]["id"].as_str().unwrap(), v["memory"]["confirmedBy"].as_str().unwrap(), v["memory"]["times"].as_i64()), ("confirmed", r.id.as_str(), "Ann", Some(1)));
    // what's like it is named, and nothing is kept
    let a = c.ben.send("POST", &at(&c, "/memories"), Some(json!({ "title": "Orders come twice at times", "text": "Because [[Shop]] needs it.", "about": ["Shop"] })));
    let v = a.ok();
    assert!(v["outcome"] == "similar" && v["memory"].is_null() && v["similar"][0]["memory"]["id"] == r.id.as_str() && memories(&c, &c.ben).len() == 1);
    let v = c.ben.send("POST", &at(&c, "/memories"), Some(json!({ "id": "new", "title": "Orders come up to three times", "replaces": r.id }))).ok();
    assert_eq!((v["outcome"].as_str().unwrap(), v["memory"]["about"][0]["name"].as_str(), v["memory"]["kind"].as_str()), ("in-place", Some("Shop"), Some("pitfall")));
    assert_eq!(memories(&c, &c.cleo).iter().find(|x| x.id == r.id).unwrap().replaced_by.as_deref(), Some("new"));
    assert_eq!(c.ben.send("POST", &at(&c, &format!("/memories/{}/confirm", r.id)), Some(json!({}))).status, 409);
    // what the shop is changed, so it's to be looked at, and confirming it takes it as it is now
    let print = |c: &Company| memories(c, &c.ann).iter().find(|x| x.id == "new").unwrap().about[0].print.clone();
    let before = print(&c);
    x.does(vec![patch(Kind::Object, &x.id("Shop"), json!({ "description": "Sells other things now" }))]).ok();
    assert_eq!(print(&c), before);
    assert_eq!(c.each("POST", &at(&c, "/memories/new/confirm"), Some(json!({}))), [200, 200, 403, 404]);
    assert_ne!(print(&c), before);
    // changing how it's written keeps who wrote it, and what's gone stays what it was called
    assert_eq!(c.each("PATCH", &at(&c, "/memories/new"), Some(json!({ "text": "Shorter" }))), [200, 200, 403, 404]);
    let (shop, x) = (c.ben.open(&c.l).id("Shop"), c.ben.open(&c.l));
    x.does(vec![Command::Delete { kind: Kind::Object, id: shop.clone() }]).ok();
    let r2: Memory = serde_json::from_value(c.ann.send("PATCH", &at(&c, "/memories/new"), Some(json!({ "about": [shop] }))).ok()).unwrap();
    assert_eq!((r2.author.as_str(), r2.about[0].name.as_str(), r2.text.as_str()), ("Ben", "Shop", "Shorter"));
    // naming one thing twice is naming it once, and a newer one can be about the same that's gone
    let r2: Memory = serde_json::from_value(c.ann.send("PATCH", &at(&c, "/memories/new"), Some(json!({ "about": [shop, shop] }))).ok()).unwrap();
    assert_eq!(r2.about.len(), 1);
    let v = c.ben.send("POST", &at(&c, "/memories"), Some(json!({ "id": "newest", "title": "Orders come as often as they like", "replaces": "new", "about": [shop, "Bank"] }))).ok();
    assert_eq!(v["memory"]["about"].as_array().unwrap().iter().map(|a| a["name"].as_str().unwrap()).collect::<Vec<_>>(), ["Bank", "Shop"]);
    assert_eq!(c.ben.send("POST", &at(&c, "/memories"), Some(json!({ "title": "Something else", "about": [shop] }))).status, 400);
    assert_eq!(c.ben.send("DELETE", &at(&c, "/memories/newest"), None).status, 204);
    // deleted, the one before counts again
    assert_eq!(c.each("DELETE", &at(&c, "/memories/new"), None), [204, 404, 403, 404]);
    let left = memories(&c, &c.ann);
    assert!(left.len() == 1 && left[0].replaced_by.is_none());
    // what makes no sense, or that nobody should read, isn't kept, and isn't said again
    for (v, why) in [
        (json!({ "title": "x", "about": ["Nothing"] }), "nothing called"), (json!({ "title": "The key is ghp_abcdefghijklmnopqrstuvwxyz0123456789" }), "looks like a key"), (json!({ "title": "x".repeat(200) }), "up to 160"),
        (json!({ "title": "x", "replaces": "nope" }), "no memory"), (json!({ "title": "x", "about": vec!["Bank"; 30] }), "20 things"), (json!({ "title": "x", "session": "nope" }), "no session of yours"),
    ] {
        let a = c.ben.send("POST", &at(&c, "/memories"), Some(v));
        assert!(a.status == 400 && a.text.contains(why) && !a.text.contains("ghp_"), "{} {}", a.status, a.text);
    }
    // the log has who did what, and not what's in them
    let log = c.ann.get(&c.at("/audit?action=memory")).text;
    assert!(log.contains("memory.added") && log.contains("memory.deleted") && !log.contains("Shorter"), "{log}");
}

/// Each address with each kind of asker.
#[test]
fn each_address_with_each_asker() {
    let c = company("memories-rights");
    let l = at(&c, "");
    c.ann.send("POST", &at(&c, "/memories"), Some(json!({ "id": "m", "title": "One" }))).ok();
    let keys: Vec<Program> = ["read", "write", "admin", "report"].iter().map(|k| c.ann.program(&c.o, k, k, &[&c.l])).collect();
    let theirs = c.dan.program(&c.other, "Theirs", "admin", &[]);
    let begins = json!({ "task": "Look at the shop" });
    let all: Vec<(&str, String, Option<Value>, [u16; 5])> = vec![
        ("GET", format!("{l}/memories"), None, [200, 200, 200, 403, 404]),
        ("GET", format!("{l}/memories/m"), None, [200, 200, 200, 403, 404]),
        ("GET", format!("{l}/memory-answers?question=one"), None, [200, 200, 200, 403, 404]),
        ("POST", format!("{l}/memories"), Some(json!({ "title": "Two", "anyway": true })), [403, 201, 201, 403, 404]),
        ("PATCH", format!("{l}/memories/m"), Some(json!({ "text": "x" })), [403, 200, 200, 403, 404]),
        ("POST", format!("{l}/memories/m/confirm"), None, [403, 200, 200, 403, 404]),
        ("GET", format!("{l}/work-sessions"), None, [200, 200, 200, 403, 404]),
        ("POST", format!("{l}/briefing"), Some(begins.clone()), [200, 200, 200, 403, 404]),
        ("GET", format!("{l}/guard?path=src/a.ts"), None, [200, 200, 200, 403, 404]),
        ("POST", format!("{l}/work-sessions"), Some(begins), [403, 201, 201, 403, 404]),
        ("POST", format!("{l}/work-sessions/nope/beat"), None, [403, 404, 404, 403, 404]),
        ("POST", format!("{l}/work-sessions/nope/finish"), Some(json!({ "summary": "x" })), [403, 404, 404, 403, 404]),
        ("DELETE", format!("{l}/memories/m"), None, [403, 204, 404, 403, 404]),
    ];
    for (m, path, body, want) in all {
        for (k, want) in keys.iter().chain([&theirs]).zip(want) {
            let a = k.send(m, &path, body.clone());
            assert_eq!(a.status, want, "{m} {path}: {}", a.text);
        }
    }
    // the ways of the app know no keys, and a guest has none at all
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "links": true } }))).ok();
    let link = c.ann.send("POST", &at(&c, "/links"), Some(json!({ "what": { "kind": "landscape" } }))).ok();
    let token = link["address"].as_str().unwrap().split("/view/").nth(1).unwrap().split('#').next().unwrap().to_string();
    for path in ["/memories", "/work"] {
        assert_eq!(c.each("GET", &at(&c, path), None), [200, 200, 200, 404]);
        for auth in [format!("Bearer {}", keys[2].key), format!("Bearer {token}")] {
            assert_eq!(http("GET", &format!("{}/api{}", c.s.address, at(&c, path)), &[("authorization", &auth)], None).status, 401, "{path}");
        }
        assert!([401, 404].contains(&http("GET", &format!("{}/view/{token}{}", c.s.address, at(&c, path)), &[], None).status));
    }
    // a session is somebody's own: nobody else says that it goes on, and only people end one of somebody else
    let id = keys[1].send("POST", &format!("{l}/work-sessions"), Some(json!({ "task": "Mine" }))).ok()["session"]["id"].as_str().unwrap().to_string();
    assert_eq!(keys[2].send("POST", &format!("{l}/work-sessions/{id}/beat"), None).status, 404);
    assert_eq!(keys[2].send("POST", &format!("{l}/work-sessions/{id}/finish"), Some(json!({ "summary": "x" }))).status, 404);
    assert_eq!(c.each("POST", &at(&c, &format!("/work/{id}/end")), Some(json!({}))), [200, 200, 403, 404]);
    assert_eq!(keys[1].send("POST", &format!("{l}/work-sessions/{id}/beat"), None).status, 409);
}

/// Links for others have none of it, whatever they show.
#[test]
fn links_for_others_say_nothing_of_it() {
    let c = company("memories-links");
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "links": true } }))).ok();
    let k = c.ann.program(&c.o, "Agent", "write", &[&c.l]);
    c.ann.send("POST", &at(&c, "/memories"), Some(json!({ "title": "Zanzibar is down on Sundays", "about": ["Shop"] }))).ok();
    k.send("POST", &at(&c, "/work-sessions"), Some(json!({ "task": "Zanzibar again", "objects": ["Shop"], "agent": "Zanzibar agent" }))).ok();
    for what in [json!({ "kind": "landscape" }), json!({ "kind": "object", "id": c.ann.open(&c.l).id("Shop") })] {
        let link = c.ann.send("POST", &at(&c, "/links"), Some(json!({ "what": what, "inside": true, "documents": true })));
        if link.status >= 400 { continue }
        let token = link.ok()["address"].as_str().unwrap().split("/view/").nth(1).unwrap().split('#').next().unwrap().to_string();
        let mut seen = 0;
        for path in ["", "/about", "/model", "/search?q=zanzibar"] {
            let a = http("GET", &format!("{}/view/{token}{path}", c.s.address), &[], None);
            seen += usize::from(a.status == 200);
            assert!(!a.text.contains("Zanzibar"), "{path}");
        }
        assert!(seen > 0);
    }
}

#[test]
fn an_agent_says_what_it_does_and_what_came_of_it() {
    let c = company("memories-work");
    let k = c.ann.program(&c.o, "Night agent", "write", &[&c.l]);
    let l = |p: &str| at(&c, p);
    let events = c.cleo.listen(&c.l, 0);
    c.ann.send("POST", &l("/memories"), Some(json!({ "id": "m", "title": "The shop sleeps at night", "about": ["Shop"] }))).ok();
    let v = k.send("POST", &l("/work-sessions"), Some(json!({ "id": "s1", "task": "Make the shop faster", "objects": ["Shop"], "files": ["shop/src"] }))).ok();
    let w: Work = serde_json::from_value(v["session"].clone()).unwrap();
    assert_eq!((w.agent.as_str(), w.by.as_str(), w.state, w.objects[0].name.as_str()), ("Night agent (program)", "Night agent (program)", WorkState::Working, "Shop"));
    assert!(v["briefing"]["page"].as_str().unwrap().contains("The shop sleeps at night") && v["briefing"]["memories"][0]["id"] == "m");
    // others hear that there's something, and ask for what they may see of it
    assert_eq!(events.wait("work"), json!({}));
    // asking once more begins no other one
    assert_eq!(k.send("POST", &l("/work-sessions"), Some(json!({ "id": "s1", "task": "Make the shop faster", "objects": ["Shop"] }))).status, 201);
    assert_eq!(sessions(&c, &c.cleo).len(), 1);
    // another one there is told of it, and can't have the place alone
    let two = k.send("POST", &l("/work-sessions"), Some(json!({ "task": "Something else", "agent": "Two", "objects": ["Shop"] }))).ok();
    assert_eq!(two["briefing"]["others"][0]["session"], "s1");
    let a = k.send("POST", &l("/work-sessions"), Some(json!({ "task": "Alone", "objects": ["Shop"], "alone": true })));
    assert!(a.status == 409 && a.text.contains("so you can't be there alone"), "{}", a.text);
    // the file is known to be somebody's, but not to them
    let g = k.get(&l("/guard?path=shop/src/a.ts&session=s1")).ok();
    assert_eq!((g["others"].as_array().unwrap().len(), g["path"].as_str()), (0, Some("shop/src/a.ts")), "{g}");
    assert_eq!(k.get(&l("/guard?path=shop/src/a.ts")).ok()["others"].as_array().unwrap().len(), 1);
    assert_eq!(k.get(&l("/guard?path=../../etc/passwd")).status, 400);
    // a sign of life, 20 minutes at a time. Looking at a file is one as well
    c.s.pass(20 * MINUTE);
    k.send("POST", &l("/work-sessions/s1/beat"), None).ok();
    c.s.pass(20 * MINUTE);
    k.get(&l("/guard?path=shop/src/a.ts&session=s1")).ok();
    c.s.pass(20 * MINUTE);
    let mut all = sessions(&c, &c.ann);
    all.sort_by(|a, b| b.agent.cmp(&a.agent));
    assert_eq!(all.iter().map(|w| (w.agent.as_str(), w.state)).collect::<Vec<_>>(), [("Two", WorkState::Silent), ("Night agent (program)", WorkState::Working)]);
    // what it notes and decides is kept with it
    let m = k.send("POST", &l("/memories"), Some(json!({ "title": "The cache of the shop is emptied at four", "about": ["Shop"], "session": "s1" }))).ok()["memory"]["id"].as_str().unwrap().to_string();
    let d = c.ben.open(&c.l);
    d.does(vec![Command::Put { record: Record::Decision(Decision { id: "d".into(), number: 1, title: "Cache it".into(), ..Default::default() }.into()) }]).ok();
    for bad in [json!({ "summary": "x", "decisions": ["nope"] }), json!({ "summary": "x", "memories": ["nope"] }), json!({ "summary": "x", "proposal": "nope" }), json!({ "summary": "Key AKIAABCDEFGHIJKLMNOP1234" })] {
        assert_eq!(k.send("POST", &l("/work-sessions/s1/finish"), Some(bad)).status, 400);
    }
    let w: Work = serde_json::from_value(k.send("POST", &l("/work-sessions/s1/finish"), Some(json!({ "summary": "Twice as fast.", "left": ["Measure it live"], "decisions": ["d"], "confirmed": ["m"] }))).ok()).unwrap();
    assert_eq!((w.state, w.left.len(), w.decisions[0].name.as_str(), w.memories[0].id.as_str()), (WorkState::Done, 1, "1. Cache it", m.as_str()));
    let r = memories(&c, &c.ann).into_iter().find(|r| r.id == "m").unwrap();
    assert_eq!((r.times, r.confirmed_by.as_str()), (1, "Night agent (program)"));
    assert!(memories(&c, &c.ann).iter().any(|r| r.id == m && r.session.as_deref() == Some("s1") && r.program));
    assert_eq!(k.send("POST", &l("/work-sessions/s1/beat"), None).status, 409);
    // lists can be narrowed down, and have pages
    let of = |q: &str| k.get(&l(&format!("/work-sessions{q}"))).ok()["items"].as_array().unwrap().len();
    assert_eq!((of(""), of("?state=done"), of("?state=working"), of("?limit=1")), (2, 1, 0, 1));
    let of = |q: &str| k.get(&l(&format!("/memories{q}"))).ok()["items"].as_array().unwrap().len();
    assert_eq!((of(""), of("?kind=pitfall"), of("?text=cache"), of("?state=look"), of("?limit=1")), (2, 0, 1, 0, 1));
    let v = k.get(&l("/memory-answers?question=when%20is%20the%20cache%20emptied")).ok();
    assert_eq!(v["memories"][0]["id"], m.as_str());
    assert_eq!(k.get(&l("/memory-answers?question=zebra")).ok()["memories"], json!([]));
}

/// Two that ask at the same moment: one of them is there alone, and what both say is there once.
#[test]
fn only_one_can_be_alone_whoever_asks_at_the_same_moment() {
    let c = company("memories-at-once");
    let k = c.ann.program(&c.o, "Agents", "write", &[&c.l]);
    for (round, title) in ["Cats sleep at noon", "Boats need water", "Trains wait for nobody", "Salt melts snow"].into_iter().enumerate() {
        let mut all = vec![];
        std::thread::scope(|s| {
            let asked: Vec<_> = (0..8).map(|i| { let (c, k) = (&c, &k); s.spawn(move || {
                let w = k.send("POST", &at(c, "/work-sessions"), Some(json!({ "task": format!("Agent {i}"), "objects": ["Shop"], "alone": true })));
                let m = k.send("POST", &at(c, "/memories"), Some(json!({ "title": title, "text": "", "anyway": round % 2 == 0 })));
                (w.status, m.status)
            }) }).collect();
            all = asked.into_iter().map(|a| a.join().unwrap()).collect();
        });
        assert_eq!(all.iter().filter(|a| a.0 == 201).count(), 1, "{all:?}");
        assert!(all.iter().all(|a| [201, 409].contains(&a.0) && [200, 201].contains(&a.1)), "{all:?}");
        let l = memories(&c, &c.ann);
        let r: Vec<_> = l.iter().filter(|r| r.title == title).collect();
        assert!(r.len() == 1 && r[0].times == 7, "{r:?}");
        c.s.pass(31 * MINUTE);
    }
}

/// What ends a session confirms what it says was right, along with that. If one of these is deleted at the same moment, it's over all the same.
#[test]
fn a_session_ends_although_a_memory_goes_at_the_same_moment() {
    let c = company("memories-ends");
    let k = c.ann.program(&c.o, "Agent", "write", &[&c.l]);
    for i in 0..12 {
        let all: Vec<String> = (0..40).map(|n| format!("m{i}-{n}")).collect();
        for m in &all {
            c.ann.send("POST", &at(&c, "/memories"), Some(json!({ "id": m, "title": m, "anyway": true }))).ok();
        }
        k.send("POST", &at(&c, "/work-sessions"), Some(json!({ "id": format!("s{i}"), "task": "x", "objects": ["Shop"] }))).ok();
        let wait = std::sync::Barrier::new(2);
        std::thread::scope(|s| {
            // all but the last
            let gone = s.spawn(|| { wait.wait(); all[..39].iter().all(|m| c.ann.send("DELETE", &at(&c, &format!("/memories/{m}")), None).status == 204) });
            wait.wait();
            std::thread::sleep(std::time::Duration::from_millis(3 * i));
            let a = k.send("POST", &at(&c, &format!("/work-sessions/s{i}/finish")), Some(json!({ "summary": "x", "confirmed": all })));
            assert!(a.status == 200 && gone.join().unwrap(), "{}", a.text);
        });
        let l = memories(&c, &c.ann);
        assert!(l.iter().find(|r| r.id == all[39]).unwrap().times == 1 && !l.iter().any(|r| all[..39].contains(&r.id)));
    }
}

/// The log has what was done with them whichever way it came in, and nothing that wasn't done.
#[test]
fn the_log_has_what_was_done_by_each_way() {
    let c = company("memories-log");
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "assistants": "write" } }))).ok();
    let log = || -> Vec<String> {
        let v = c.ann.get(&c.at("/audit?limit=100")).ok();
        let all = v["entries"].as_array().or(v["items"].as_array()).unwrap_or_else(|| panic!("{v}")).clone();
        all.iter().filter(|e| ["memory.", "work."].iter().any(|w| e["action"].as_str().unwrap().starts_with(w))).rev().map(|e| format!("{} {} {}", e["actor"]["kind"].as_str().unwrap(), e["action"].as_str().unwrap(), e["outcome"].as_str().unwrap())).collect()
    };
    let mine = Assistant::let_in(&c.ben, &c.o);
    let s = mine.tool("begin_work", json!({ "project": c.l, "task": "Hush" })).unwrap()["session"].clone();
    let m = mine.tool("remember", json!({ "project": c.l, "title": "Hush one" })).unwrap()["id"].clone();
    mine.tool("remember", json!({ "project": c.l, "title": "Hush two words", "anyway": true })).unwrap();
    mine.tool("confirm_memory", json!({ "project": c.l, "memory": m })).unwrap();
    mine.tool("finish_work", json!({ "project": c.l, "session": s, "summary": "Hush" })).unwrap();
    let of = |w: &str| format!("assistant {w} done");
    assert_eq!(log(), [of("work.begun"), of("memory.added"), of("memory.added"), of("memory.changed"), of("work.ended")]);
    // one that's only told of something like it noted nothing, one that says the same confirmed it, and who may not is refused
    let n = log().len();
    assert_eq!(c.ben.send("POST", &at(&c, "/memories"), Some(json!({ "title": "Hush one more" }))).ok()["outcome"], "similar");
    assert_eq!(log().len(), n);
    assert_eq!(c.ben.send("POST", &at(&c, "/memories"), Some(json!({ "title": "Hush one" }))).ok()["outcome"], "confirmed");
    assert_eq!(c.cleo.send("POST", &at(&c, "/memories"), Some(json!({ "title": "Hush three" }))).status, 403);
    assert_eq!(log()[n..], ["person memory.changed done", "person memory.added denied"]);
    let text = c.ann.get(&c.at("/audit?limit=100")).text;
    assert!(!text.contains("Hush") && text.contains(m.as_str().unwrap()), "which one it was, and not what's in it: {text}");
}

/// A proposal that only one person sees is told of by nothing of this.
#[test]
fn a_private_proposal_is_not_told_of() {
    let c = company("memories-private");
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "assistants": "write" } }))).ok();
    c.ben.open(&c.l).ask(Deed::NewPrivateDraft { id: Some("secret".into()), name: "Hush hush".into(), description: String::new() }).ok();
    let x = c.ben.open(&c.l);
    x.ask(Deed::Change { draft: Some("secret".into()), label: "x".into(), commands: rename(&x.id("Shop"), "Classified") }).ok();
    let (mine, key) = (Assistant::let_in(&c.ben, &c.o), c.ann.program(&c.o, "Agent", "admin", &[]));
    // Ben's own assistant works for him, and can say what it worked on
    let v = mine.tool("list_projects", json!({})).unwrap();
    assert_eq!(v["projects"][0]["proposals"][0]["name"], "Hush hush");
    let id = mine.tool("begin_work", json!({ "project": c.l, "task": "Look at the shop", "proposal": "secret" })).unwrap()["session"].as_str().unwrap().to_string();
    assert_eq!(sessions(&c, &c.ben)[0].proposal.as_ref().unwrap().name, "Hush hush");
    for u in [&c.ann, &c.cleo] {
        let t = u.get(&at(&c, "/work")).text;
        assert!(!t.contains("Hush") && !t.contains("secret") && t.contains("Look at the shop"), "{t}");
    }
    // those of others don't get to know it, by no way that they have
    let other = Assistant::let_in(&c.ann, &c.o);
    let all = |t: String| assert!(!t.contains("Hush") && !t.contains("Classified") && !t.contains("\"secret\""), "{t}");
    all(other.tool("list_projects", json!({})).unwrap().to_string());
    all(other.tool("list_work", json!({ "project": c.l, "over": true })).unwrap().to_string());
    all(key.get(&at(&c, "/work-sessions")).text);
    assert!(other.tool("list_records", json!({ "project": c.l, "kind": "object", "proposal": "secret" })).unwrap_err().contains("no open proposal"));
    // naming it is the same as naming one that there isn't
    let no = |p: &str| (key.send("POST", &at(&c, "/work-sessions"), Some(json!({ "task": "x", "proposal": p }))).text, other.tool("begin_work", json!({ "project": c.l, "task": "x", "proposal": p })).unwrap_err());
    assert_eq!(no("secret"), no("nothing"));
    // what's only in there isn't found by the words of a task or by its name
    let v = key.send("POST", &at(&c, "/briefing"), Some(json!({ "task": "Classified" }))).ok();
    assert_eq!(v["objects"], json!([]));
    assert_eq!(key.send("POST", &at(&c, "/memories"), Some(json!({ "title": "x", "about": ["Classified"] }))).status, 400);
    // once it's shown to all, everybody is told
    c.ben.open(&c.l).ask(Deed::ShowDraft { draft: "secret".into() }).ok();
    assert_eq!(sessions(&c, &c.cleo)[0].proposal.as_ref().unwrap().name, "Hush hush");
    mine.tool("finish_work", json!({ "project": c.l, "session": id, "summary": "Fine" })).unwrap();
    // and if it's deleted, nobody is
    c.ben.open(&c.l).ask(Deed::DeleteDraft { draft: "secret".into() }).ok();
    assert!(sessions(&c, &c.ben)[0].proposal.is_none());
}

/// An assistant that somebody let in, from registering to asking.
struct Assistant {
    address: String,
    token: String,
}

impl Assistant {
    fn let_in(u: &User, o: &str) -> Assistant {
        const BACK: &str = "http://127.0.0.1:43111/callback";
        const VERIFIER: &str = "a-verifier-that-nobody-else-knows-and-that-is-long-enough";
        let b = json!({ "client_name": "Claude", "redirect_uris": [BACK], "token_endpoint_auth_method": "none" }).to_string();
        let client = http("POST", &format!("{}/oauth/register", u.address), &[], Some(("application/json", b.as_bytes()))).ok()["client_id"].as_str().unwrap().to_string();
        let challenge = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sha2::Sha256::digest(VERIFIER.as_bytes()));
        let code = u.send("POST", "/assistants", Some(json!({ "client": client, "back": BACK, "challenge": challenge, "organization": o, "write": true, "days": 30 }))).ok()["code"].as_str().unwrap().to_string();
        let resource = format!("{}/mcp", u.address);
        let fields = [("grant_type", "authorization_code"), ("client_id", &client), ("code", &code), ("redirect_uri", BACK), ("code_verifier", VERIFIER), ("resource", &resource)];
        let t = http("POST", &format!("{}/oauth/token", u.address), &[], Some(("application/x-www-form-urlencoded", serde_urlencoded::to_string(fields).unwrap().as_bytes()))).ok();
        Assistant { address: u.address.clone(), token: t["access_token"].as_str().unwrap().into() }
    }

    fn ask(&self, method: &str, params: Value) -> Value {
        let b = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }).to_string();
        let v = http("POST", &format!("{}/mcp", self.address), &[("authorization", &format!("Bearer {}", self.token))], Some(("application/json", b.as_bytes()))).ok();
        assert!(v["error"].is_null(), "{v}");
        v["result"].clone()
    }

    fn tool(&self, name: &str, args: Value) -> Result<Value, String> {
        let v = self.ask("tools/call", json!({ "name": name, "arguments": args }));
        let text = v["content"][0]["text"].as_str().unwrap().to_string();
        if v["isError"] == true { Err(text) } else { Ok(serde_json::from_str(&text).unwrap()) }
    }

    fn tools(&self) -> Vec<String> {
        self.ask("tools/list", json!({}))["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect()
    }
}

#[test]
fn assistants_have_the_same_tools_by_oauth_and_by_key() {
    let c = company("memories-mcp");
    let policy = |p: &str| c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "assistants": p } }))).ok();
    policy("write");
    let k = c.ann.program(&c.o, "Agent", "write", &[&c.l]);
    for a in [Assistant::let_in(&c.ben, &c.o), Assistant { address: k.address.clone(), token: k.key.clone() }] {
        let l = a.tools();
        for t in ["recall", "remember", "confirm_memory", "get_task_brief", "list_work", "begin_work", "continue_work", "finish_work"] {
            assert!(l.iter().any(|x| x == t), "{t}");
        }
        let v = a.tool("begin_work", json!({ "project": c.l, "task": "Look at the shop", "agent": "Tester" })).unwrap();
        let s = v["session"].as_str().unwrap().to_string();
        assert!(v["found_by_words"] == true && v["page"].as_str().unwrap().contains("Shop") && v["context"].is_string() && v["note"].is_string());
        let title = format!("Seen by {}", &s[..6]);
        let r = a.tool("remember", json!({ "project": c.l, "title": title, "about": ["Shop"], "session": s, "anyway": true })).unwrap();
        assert_eq!(r["remembered"], true);
        let v = a.tool("recall", json!({ "project": c.l, "question": title })).unwrap();
        assert_eq!(v["memories"][0]["id"], r["id"]);
        assert!(a.tool("remember", json!({ "project": c.l, "title": format!("{title} once more") })).unwrap()["similar"].is_array());
        assert!(a.tool("confirm_memory", json!({ "project": c.l, "memory": r["id"] })).is_ok());
        assert!(a.tool("confirm_memory", json!({ "project": c.l, "memory": "nope" })).unwrap_err().contains("recall finds them"));
        assert!(a.tool("get_brief", json!({ "project": c.l, "object": c.ann.open(&c.l).id("Shop") })).unwrap()["page"].as_str().unwrap().contains("## Remembered"));
        assert!(a.tool("continue_work", json!({ "project": c.l, "session": "nope" })).unwrap_err().contains("no such session of yours"));
        a.tool("continue_work", json!({ "project": c.l, "session": s })).unwrap();
        let p = a.tool("start_proposal", json!({ "project": c.l, "name": "Faster" })).unwrap()["proposal"].as_str().unwrap().to_string();
        a.tool("finish_work", json!({ "project": c.l, "session": s, "summary": "Done", "proposal": p, "left": ["Merge it"] })).unwrap();
        let w = sessions(&c, &c.cleo).into_iter().find(|w| w.id == s).unwrap();
        assert_eq!((w.state, w.proposal.unwrap().name.as_str(), w.memories.len(), w.agent.as_str()), (WorkState::Done, "Faster", 1, "Tester"));
        assert!(a.tool("remember", json!({ "project": c.l, "title": "Key ghp_abcdefghijklmnopqrstuvwxyz0123456789" })).unwrap_err().contains("looks like a key"));
        c.s.pass(MINUTE);
    }
    assert!(sessions(&c, &c.ann).iter().any(|w| w.by == "Ben with Claude"), "{:?}", sessions(&c, &c.ann).iter().map(|w| w.by.clone()).collect::<Vec<_>>());
    // one that only reads isn't offered what writes, and can't do it either
    policy("read");
    let a = Assistant { address: k.address.clone(), token: k.key.clone() };
    let l = a.tools();
    assert!(l.contains(&"recall".into()) && l.contains(&"list_work".into()) && !l.contains(&"remember".into()) && !l.contains(&"begin_work".into()));
    assert!(a.tool("begin_work", json!({ "project": c.l, "task": "x" })).unwrap_err().contains("only let in to read"));
}

/// It comes along with a file in both directions, and not with a copy.
#[test]
fn files_take_them_along() {
    let c = company("memories-files");
    let mut p = excalidraw_rs::architecture_ui::example();
    p.memories = vec![Memory { id: "one".into(), title: "From a file".into(), created: START, updated: START, confirmed: START, ..Default::default() }, Memory { id: "../x".into(), title: "An id that can't be".into(), ..Default::default() }, Memory { id: "two".into(), ..Default::default() }];
    // one whose newer one can't be taken in counts again, or nobody would be told of it any more
    p.memories[0].replaced_by = Some("../x".into());
    let l = c.ann.publish(&c.o, &p);
    let of = |u: &User, l: &str| -> Vec<Memory> { serde_json::from_value(u.get(&format!("/landscapes/{l}/memories")).ok()["memories"].clone()).unwrap() };
    assert_eq!(of(&c.ann, &l).iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["one"], "what can't be isn't taken in");
    assert!(of(&c.ann, &l)[0].replaced_by.is_none());
    let file = Project::parse(&c.ann.get(&format!("/landscapes/{l}/file")).text).unwrap();
    assert_eq!(file.memories.iter().map(|r| r.title.as_str()).collect::<Vec<_>>(), ["From a file"]);
    // what an app opens is the same as without, so an older one goes on
    assert!(!c.ann.get(&format!("/landscapes/{l}/project")).text.contains("From a file"));
    // gone with the landscape
    assert!(c.ann.send("DELETE", &format!("/landscapes/{l}"), None).status < 300);
    assert_eq!(c.ann.get(&format!("/landscapes/{l}/memories")).status, 404);
}

// ------------------------------------------------------------------------- the command line

#[test]
fn the_command_line_does_it_for_any_agent() {
    let c = company("memories-cli");
    let x = c.ann.open(&c.l);
    let rules = json!({ "keys": { "name": "No keys in the code", "severity": "high", "why": "Others could use them", "check": { "kind": "text", "files": "**", "never": "AKIA[A-Z0-9]{12}" } } });
    x.does(vec![patch(Kind::Landscape, &x.p.model.landscape.id, json!({ "code": { "repositories": { "r": { "name": "shop", "url": "https://github.com/example/shop" } } }, "rules": rules })), patch(Kind::Object, &x.id("Shop"), json!({ "places": [{ "repository": "r", "path": "shop" }] }))]).ok();
    let k = c.ann.program(&c.o, "Agent", "write", &[&c.l]);
    let dir = folder("memories-cli-files");
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    std::fs::create_dir_all(dir.join("shop")).unwrap();
    std::fs::write(dir.join("shop/a.ts"), "export const a = 1;\n").unwrap();
    let data = dir.join("data").to_string_lossy().into_owned();
    let run_at = |address: &str, args: &[&str]| -> Said {
        let env = |n: &str| match n {
            "EXCALIPANEL_ADDRESS" => Some(address.to_string()),
            "EXCALIPANEL_LANDSCAPE" => Some(c.l.clone()),
            "EXCALIPANEL_KEY" => Some(k.key.clone()),
            "EXCALIPANEL_DATA" => Some(data.clone()),
            "EXCALIPANEL_AUTHOR" => Some("Tester".into()),
            _ => None,
        };
        let args: Vec<String> = args.iter().map(|a| a.to_string()).chain(["--server".into()]).collect();
        let s = run(&args, &Around { env: &env, here: &dir, color: false });
        assert!(!s.out.contains(&k.key) && !s.err.contains(&k.key));
        s
    };
    let does = |args: &[&str]| run_at(&c.s.address, args);
    let fine = |args: &[&str]| { let s = does(args); assert_eq!(s.code, 0, "{args:?} {} {}", s.out, s.err); s.out };
    assert!(fine(&["brief", "Make the shop faster"]).contains("Shop"));
    assert!(fine(&["session", "start", "Make the shop faster", "--in", "shop/a.ts"]).contains("Your session is"));
    assert!(fine(&["session", "list"]).contains("Tester: at work"));
    assert_eq!(fine(&["remember", "The shop sleeps at night", "--about", "Shop", "--kind", "pitfall"]), "Noted.\n");
    assert!(does(&["remember", "The shop sleeps at night or so", "--about", "Shop"]).code == 5);
    assert!(fine(&["recall", "when does the shop sleep"]).contains("1. The shop sleeps at night"));
    assert!(fine(&["recall", "when does the shop sleep", "--about", "Shop"]).contains("pitfall about Shop, by Agent (program)"));
    let v: Value = serde_json::from_str(&fine(&["recall", "when does the shop sleep", "--json"])).unwrap();
    assert!(v["memories"][0]["title"] == "The shop sleeps at night" && v["memories"][0]["look"].is_null() && v["context"].is_string());
    // one's own session isn't in the way, and what the change breaks is
    let g = fine(&["guard", "shop/a.ts"]);
    assert!(g.contains("No keys in the code") && g.contains("The shop sleeps at night") && !g.contains("works on that"), "{g}");
    let g = does(&["guard", "shop/a.ts", "--text", "const k = 'AKIAABCDEFGHIJKL';"]);
    assert!(g.code == 6 && g.out.contains("Don't change it like that") && g.out.contains("line 1") && !g.out.contains("AKIAABC"), "{}", g.out);
    let g = fine(&["guard", "shop/a.ts", "--session", "another"]);
    assert!(g.contains("Tester works on that (Agent (program))"), "{g}");
    assert_eq!(fine(&["session", "beat"]), "Still at it.\n");
    fine(&["session", "finish", "It's faster", "--left", "Measure it"]);
    assert!(fine(&["session", "list", "--all"]).contains("left: Measure it"));
    assert_eq!(does(&["session", "beat"]).code, 1, "there's none any more");
    // somebody who's there alone stops it
    c.s.pass(MINUTE);
    k.send("POST", &at(&c, "/work-sessions"), Some(json!({ "task": "Move it all", "agent": "Other", "objects": ["Shop"], "alone": true }))).ok();
    let g = does(&["guard", "shop/a.ts"]);
    assert!(g.code == 6 && g.out.contains("asked that nobody else does"), "{}", g.out);
    // a server has more of them than a file, and all of these are looked through
    let many: Vec<Memory> = (0..excalidraw_rs::architecture::memory::MOST_IN_FILE as i64 + 5).map(|i| Memory { id: format!("m{i}"), title: if i == 0 { "Zebras cross at noon".into() } else { format!("Number {i}") }, confirmed: START + i, ..Default::default() }).collect();
    let l = c.ann.publish(&c.o, &Project { memories: many, ..excalidraw_rs::architecture_ui::example() });
    let k = c.ann.program(&c.o, "Reader", "read", &[&l]);
    let env = |n: &str| Some(match n { "EXCALIPANEL_ADDRESS" => c.s.address.clone(), "EXCALIPANEL_LANDSCAPE" => l.clone(), "EXCALIPANEL_KEY" => k.key.clone(), _ => return None });
    let s = run(&["recall", "when do zebras cross", "--server"].map(String::from), &Around { env: &env, here: &dir, color: false });
    assert!(s.code == 0 && s.out.contains("1. Zebras cross at noon"), "{} {}", s.out, s.err);
    // whatever is wrong with the server, nobody is stopped by that
    for address in ["http://127.0.0.1:9", &format!("{}/nowhere", c.s.address)] {
        let g = run_at(address, &["guard", "shop/a.ts"]);
        assert!(g.code == 0 && g.err.contains("nothing is stopped"), "{} {}", g.code, g.err);
    }
}
