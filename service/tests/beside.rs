//! What's beside a landscape, all of it at once: who may do what with each address, for people of each role, guests with a link, keys of each kind and
//! strangers, and what becomes of it with a backup, a copy, and somebody who leaves (A04, A09, A10).

mod support;
use excalidraw_rs::architecture::shared::Deed;
use excalidraw_rs::architecture::*;
use excalipanel_service::backups;
use serde_json::{Value, json};
use support::company::*;
use support::*;

/// A landscape with something of each: a release and an address for them, a proposal that's ready and was looked at, a task, somebody who follows, and digests.
struct Place {
    c: Company,
    team: Id,
    thread: Id,
    shop: Id,
}

fn place(name: &str) -> Place {
    let at = folder(&format!("{name}-backups"));
    let c = company_with(name, |c| c.backups = Some(at));
    let l = |p: &str| format!("/landscapes/{}{p}", c.l);
    let mut x = c.ann.open(&c.l);
    x.does(vec![Command::Put { record: Record::Environment(Environment { id: "env-live".into(), name: "Live".into(), ..Default::default() }.into()) }]).ok();
    x.refresh();
    let shop = x.id("Shop");
    c.ann.send("POST", &l("/releases"), Some(json!({ "id": "r", "version": "1.0.0", "objects": ["Shop"], "environment": "Live" }))).ok();
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "integrations": true } }))).ok();
    c.ann.send("POST", &l("/release-hooks"), Some(json!({ "name": "Forge", "kind": "github", "pattern": "v*", "environment": "Live", "objects": ["Shop"] }))).ok();
    c.ben.open(&c.l).ask(Deed::NewDraft { id: Some("d".into()), name: "Plan".into(), description: String::new() }).ok();
    c.ben.send("PATCH", &l("/proposals/d"), Some(json!({ "ready": true }))).ok();
    let revision = c.ben.open(&c.l).p.drafts[0].revision;
    c.ann.send("POST", &l("/proposals/d/reviews"), Some(json!({ "id": "v", "verdict": "approve", "text": "Good", "revision": revision }))).ok();
    c.ben.send("PUT", &l(&format!("/proposals/d/reviewers/{}", c.ann.id)), Some(json!({}))).ok();
    let d = x.p.model.diagrams.values().find(|d| d.placements.values().any(|p| p.object == shop)).unwrap().id.clone();
    let t = c.ann.send("POST", &l("/threads"), Some(json!({ "id": "t", "text": "Look at it", "category": "todo", "anchor": { "diagram": d, "object": shop, "x": 0.5, "y": 0.5 } })));
    assert!(t.status < 300, "{}", t.text);
    c.ann.send("PATCH", &l("/threads/t"), Some(json!({ "task": { "to": c.ben.id, "day": "2027-01-09" } }))).ok();
    let team = c.ann.send("POST", &c.at("/teams"), Some(json!({ "name": "Sales", "color": "#1971c2" }))).ok()["id"].as_str().unwrap().to_string();
    c.ann.send("PUT", &c.at(&format!("/teams/{team}/members/{}", c.ben.id)), Some(json!({}))).ok();
    c.ben.send("PUT", &l(&format!("/follows/object/{shop}")), Some(json!({ "how": "following" }))).ok();
    let digest = |team: Option<&str>| json!({ "team": team, "rhythm": "weekly", "day": 1, "hour": 8, "zone": "Europe/Berlin", "parts": ["changes", "releases", "tasks"], "whole": true });
    c.ben.send("PUT", &c.at("/digests"), Some(digest(None))).ok();
    c.ann.send("PUT", &c.at("/digests"), Some(digest(Some(&team)))).ok();
    Place { c, team, thread: "t".into(), shop }
}

/// Each address with each kind of asker. A body that can't be is refused later than somebody who may not, so nothing is done by trying.
#[test]
fn each_address_with_each_asker() {
    let p = place("beside-rights");
    let (c, l) = (&p.c, format!("/landscapes/{}", p.c.l));
    let o = c.at("");
    let (follow, digest) = (json!({ "how": "usual" }), json!({ "team": p.team, "rhythm": "weekly", "day": 1, "hour": 8, "zone": "UTC", "parts": ["tasks"] }));
    let hook = c.ann.get(&format!("{l}/release-hooks")).ok()[0]["id"].as_str().unwrap().to_string();
    let team = c.ann.get(&format!("{o}/digests")).ok()["digests"].as_array().unwrap().iter().find(|d| d["team"].is_string()).unwrap()["id"].as_str().unwrap().to_string();
    // for people: an admin, an editor who's in the team, a viewer, an admin of another organization
    let all: Vec<(&str, String, Option<Value>, [u16; 4])> = vec![
        ("GET", format!("{l}/releases"), None, [200, 200, 200, 404]),
        ("PATCH", format!("{l}/releases/r"), Some(json!({ "notes": "Fine" })), [200, 200, 403, 404]),
        ("GET", format!("{l}/release-hooks"), None, [200, 403, 403, 404]),
        ("PATCH", format!("{l}/release-hooks/{hook}"), Some(json!({ "active": true })), [200, 403, 403, 404]),
        ("GET", format!("{l}/proposals"), None, [200, 200, 200, 404]),
        ("PATCH", format!("{l}/proposals/d"), Some(json!({ "ready": true })), [200, 200, 403, 404]),
        ("PUT", format!("{l}/proposals/d/reviewers/{}", c.ann.id), Some(json!({})), [200, 200, 403, 404]),
        ("PUT", format!("{l}/rules"), Some(json!({ "onlyProposals": false, "approvals": 0, "owners": false })), [200, 403, 403, 404]),
        ("PATCH", format!("{l}/threads/t"), Some(json!({ "task": { "to": null } })), [200, 200, 403, 404]),
        // whoever may say something can do a task, as it may be theirs
        ("PATCH", format!("{l}/threads/t"), Some(json!({ "resolved": true })), [200, 200, 200, 404]),
        ("GET", format!("{l}/follows"), None, [200, 200, 200, 404]),
        ("PUT", format!("{l}/follows/object/{}", p.shop), Some(follow), [204, 204, 204, 404]),
        ("GET", format!("{o}/digests"), None, [200, 200, 200, 404]),
        ("PUT", format!("{o}/digests"), Some(digest.clone()), [200, 200, 403, 404]),
        ("POST", format!("{o}/digests/preview"), Some(digest.clone()), [200, 200, 403, 404]),
        ("PATCH", format!("{o}/digests/{team}"), Some(json!({ "reading": true })), [404, 204, 404, 404]),
        ("DELETE", format!("{l}/release-hooks/{hook}"), None, [204, 403, 403, 404]),
        ("DELETE", format!("{l}/proposals/d/reviewers/{}", c.ann.id), None, [200, 200, 403, 404]),
    ];
    // a guest has a link and maybe an address for it, but no session that these know
    c.ann.send("PATCH", &o, Some(json!({ "settings": { "links": true } }))).ok();
    let link = c.ann.send("POST", &format!("{l}/links"), Some(json!({ "what": { "kind": "landscape" } }))).ok();
    let token = link["address"].as_str().unwrap().split("/view/").nth(1).unwrap().split('#').next().unwrap().to_string();
    let guest = |m: &str, path: &str, body: &Option<Value>| {
        let auth = format!("Bearer {token}");
        let text = body.as_ref().map(|b| b.to_string());
        let ask = |h: &[(&str, &str)], at: String| http(m, &at, h, text.as_ref().map(|t| ("application/json", t.as_bytes()))).status;
        [ask(&[], format!("{}/api{path}", c.s.address)), ask(&[("authorization", &auth)], format!("{}/api{path}", c.s.address)), ask(&[("x-excalipanel-link", &token)], format!("{}/view/{token}{path}", c.s.address))]
    };
    let keys: Vec<Program> = ["read", "write", "admin", "report"].iter().map(|k| c.ann.program(&c.o, k, k, &[&c.l])).collect();
    for (m, path, body, fine) in &all {
        for s in guest(m, path, body) {
            assert!([401, 404, 405].contains(&s), "a guest: {m} {path}: {s}");
        }
        // keys have addresses of their own, and nothing to do with these
        for k in &keys {
            let text = body.as_ref().map(|b| b.to_string());
            let a = http(m, &format!("{}/api{path}", c.s.address), &[("authorization", &format!("Bearer {}", k.key))], text.as_ref().map(|t| ("application/json", t.as_bytes())));
            assert_eq!(a.status, 401, "a key: {m} {path}");
        }
        // strangers and those who may less go first, so that what's deleted is still there for them
        for (u, want) in [&c.dan, &c.cleo, &c.ben, &c.ann].into_iter().zip(fine.iter().rev()) {
            let a = u.send(m, path, body.clone());
            assert_eq!(a.status, *want, "{m} {path}: {}", a.text);
        }
    }
    // the addresses for keys: one that reads, writes, looks after things, and one that only tells of releases, and one of another organization
    let theirs = c.dan.program(&c.other, "Theirs", "admin", &[]);
    let revision = c.ben.open(&c.l).p.drafts[0].revision;
    let review = json!({ "verdict": "comment", "text": "Built fine", "revision": revision });
    let all: Vec<(&str, String, Option<Value>, [u16; 5])> = vec![
        ("GET", format!("{l}/releases"), None, [200, 200, 200, 403, 404]),
        ("GET", format!("{l}/releases/r"), None, [200, 200, 200, 403, 404]),
        ("GET", format!("{l}/live-releases"), None, [200, 200, 200, 403, 404]),
        ("GET", format!("{l}/delivery"), None, [200, 200, 200, 403, 404]),
        ("POST", format!("{l}/releases"), Some(json!({ "version": "2", "objects": ["Shop"], "environment": "Live" })), [403, 201, 201, 201, 404]),
        ("PATCH", format!("{l}/releases/r"), Some(json!({ "notes": "By a program" })), [403, 200, 200, 403, 404]),
        ("GET", format!("{l}/drafts/d/review"), None, [200, 200, 200, 403, 404]),
        ("PATCH", format!("{l}/drafts/d/review"), Some(json!({ "ready": true })), [403, 200, 200, 403, 404]),
        ("GET", format!("{l}/drafts/d/reviews"), None, [200, 200, 200, 403, 404]),
        ("POST", format!("{l}/drafts/d/reviews"), Some(review), [403, 201, 201, 403, 404]),
        ("GET", format!("{l}/review-rules"), None, [200, 200, 200, 403, 404]),
        ("GET", format!("{l}/tasks"), None, [200, 200, 200, 403, 404]),
        ("DELETE", format!("{l}/releases/r"), None, [403, 204, 404, 403, 404]),
    ];
    for (m, path, body, want) in all {
        for (k, want) in keys.iter().chain([&theirs]).zip(want) {
            let a = k.send(m, &path, body.clone());
            assert_eq!(a.status, want, "{m} {path}: {}", a.text);
        }
    }
    // there's no way for a key to change the rules, whatever it may do besides
    for k in &keys {
        assert!([404, 405].contains(&k.send("PUT", &format!("{l}/review-rules"), Some(json!({ "onlyProposals": false }))).status));
    }
}

fn beside(c: &Company) -> Vec<(String, Value)> {
    let l = format!("/landscapes/{}", c.l);
    let mut out: Vec<(String, Value)> = ["/releases", "/release-hooks", "/proposals", "/follows", "/threads"].iter().map(|p| (p.to_string(), c.ann.get(&format!("{l}{p}")).ok())).collect();
    out.push(("/follows of Ben".into(), c.ben.get(&format!("{l}/follows")).ok()));
    out.push(("/digests".into(), c.ben.get(&c.at("/digests")).ok()["digests"].clone()));
    out.push(("/inbox".into(), c.ben.get("/inbox?all=1").ok()));
    out
}

/// A backup has all of it, and what's got back goes on: GitHub's secret is still known, and what ends a digest still does.
#[test]
fn a_backup_has_all_of_it() {
    let mut p = place("beside-backup");
    p.c.ann.send("PUT", &format!("/landscapes/{}/rules", p.c.l), Some(json!({ "onlyProposals": true, "approvals": 2, "owners": true }))).ok();
    let was = beside(&p.c);
    assert!(was.iter().all(|x| x.0 == "/follows" || !x.1.as_array().is_some_and(|l| l.is_empty())), "there's something in each: {was:?}");
    p.c.s.s.back_up().unwrap();
    let made = backups::made(p.c.s.s.config.backups.as_ref().unwrap()).pop().unwrap();
    let new = folder("beside-got-back");
    backups::go_back(&new, &made, None, p.c.s.s.now()).unwrap();
    p.c.s.go_on_with(new);
    for ((what, a), (_, b)) in was.into_iter().zip(beside(&p.c)) {
        assert_eq!(a, b, "{what}");
    }
    let shop = p.shop.clone();
    assert_eq!(p.c.ben.ask(&p.c.l, &p.c.ben.open(&p.c.l).request(Deed::Change { draft: None, label: "x".into(), commands: rename(&shop, "x") })).status, 403, "it's still only changed by proposals");
}

/// A copy is of the model. Who said, follows or was told what isn't of that, and neither is what was brought where.
#[test]
fn a_duplicate_has_none_of_it() {
    let p = place("beside-duplicate");
    p.c.ann.send("PUT", &format!("/landscapes/{}/rules", p.c.l), Some(json!({ "onlyProposals": true, "approvals": 2, "owners": true }))).ok();
    let id = p.c.ann.send("POST", &format!("/landscapes/{}/duplicate", p.c.l), Some(json!({ "request": "one", "name": "Next year" }))).ok()["id"].as_str().unwrap().to_string();
    let get = |q: &str| p.c.ann.get(&format!("/landscapes/{id}{q}")).ok();
    assert_eq!((get("/releases")["releases"].clone(), get("/release-hooks"), get("/follows"), get("/threads")), (json!([]), json!([]), json!([]), json!([])));
    let x = get("/proposals");
    assert_eq!((&x["rules"]["onlyProposals"], &x["proposals"]), (&json!(false), &json!([])));
    // it can be changed right away, and what it was made of is as it was
    let y = p.c.ann.open(&id);
    y.does(rename(&y.id("Shop"), "Store")).ok();
    assert_eq!(p.c.ann.get(&format!("/landscapes/{}/releases", p.c.l)).ok()["releases"].as_array().unwrap().len(), 1);
}

/// Whoever leaves is told nothing any more and gets no digest, and what they did stays with their name. The same if their account is turned off.
#[test]
fn whoever_leaves_hears_nothing_more() {
    let p = place("beside-leaving");
    p.c.s.s.tell_followers().unwrap();
    p.c.mail();
    let seen = |u: &User| -> i64 { p.c.s.s.store.db().query_row("SELECT count(*) FROM tidings WHERE user = ?", [&u.id], |r| r.get(0)).unwrap() };
    let was = seen(&p.c.ben);
    p.c.ann.send("DELETE", &p.c.at(&format!("/members/{}", p.c.ben.id)), None).ok();
    p.c.s.pass(3_600_000);
    p.c.ann.open(&p.c.l).does(rename(&p.shop, "Market")).ok();
    p.c.s.s.tell_followers().unwrap();
    // the task is due on that day, and the digest on the Monday after
    p.c.s.pass(12 * 24 * 3_600_000);
    p.c.s.s.remind_of_tasks().unwrap();
    p.c.s.s.send_digests().unwrap();
    assert_eq!(seen(&p.c.ben), was);
    let mail = p.c.mail();
    assert!(mail.iter().all(|m| !m.to.starts_with("ben")), "{mail:?}");
    let l = format!("/landscapes/{}", p.c.l);
    let t = p.c.ann.get(&format!("{l}/threads")).ok();
    let t = t.as_array().unwrap().iter().find(|t| t["id"] == p.thread.as_str()).unwrap().clone();
    assert_eq!(t["task"]["name"], "Ben", "it's still seen whose it was, so that somebody else can take it: {t}");
    assert_eq!(p.c.ben.get(&format!("{l}/follows")).status, 404);
    // somebody whose account is off is one that no mail goes to either
    p.c.s.join(&p.c.o, &p.c.ben, "editor", "edit");
    p.c.s.s.store.db().execute("INSERT INTO accounts (user, email, off, created) VALUES (?, 'ben@example.com', 1, 1)", [&p.c.ben.id]).unwrap();
    p.c.s.pass(7 * 24 * 3_600_000);
    p.c.s.s.send_digests().unwrap();
    assert!(p.c.mail().iter().all(|m| !m.to.starts_with("ben")));
}
