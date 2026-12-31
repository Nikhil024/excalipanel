//! Tasks from comments, following, and what's told of all that (A10), in the list "For you" and by mail.

mod support;
use excalidraw_rs::architecture::shared::Deed;
use excalidraw_rs::architecture::talk::Thread;
use excalidraw_rs::architecture::*;
use excalidraw_rs::model::new_id;
use serde_json::{Value, json};
use std::sync::Arc;
use support::company::*;
use support::*;

const MINUTE: i64 = 60 * 1000;
const HOUR: i64 = 60 * MINUTE;

struct Place {
    c: Company,
    fay: User,
    shop: Id,
    business: Id,
}

/// Ann is an admin, Ben and Fay edit, Cleo looks.
fn place(name: &str) -> Place {
    let c = company(name);
    let fay = c.s.user("Fay");
    c.s.join(&c.o, &fay, "editor", "edit");
    let x = c.ann.open(&c.l);
    let (shop, business) = (x.id("Shop"), x.id("Business"));
    // from here on there's something to be told of
    c.s.s.tell_followers().unwrap();
    Place { c, fay, shop, business }
}

impl Place {
    fn at(&self, p: &str) -> String {
        format!("/landscapes/{}{p}", self.c.l)
    }
    fn follow(&self, u: &User, what: &str, how: &str) -> u16 {
        u.send("PUT", &self.at(&format!("/follows{what}")), Some(json!({ "how": how }))).status
    }
    fn does(&self, u: &User, c: Vec<Command>) {
        let a = u.open(&self.c.l).does(c);
        assert_eq!(a.status, 200, "{}", a.text);
    }
    /// What somebody is told: the kind, by whom, what it's about, and which fields.
    fn told(&self, u: &User) -> Vec<(String, String, String, String)> {
        self.c.s.s.tell_followers().unwrap();
        let v = u.get("/inbox?all=1").ok();
        let t = |n: &Value, k: &str| n[k].as_str().unwrap_or_default().to_string();
        v.as_array().unwrap().iter().map(|n| (t(n, "kind"), t(n, "by"), t(n, "about"), t(n, "text"))).collect()
    }
    fn thread(&self, u: &User, text: &str) -> Thread {
        let v = json!({ "id": new_id(), "anchor": { "diagram": self.business, "object": self.shop, "x": 1.0, "y": 0.0 }, "text": text });
        serde_json::from_value(u.send("POST", &self.at("/threads"), Some(v)).ok()).unwrap()
    }
    fn change(&self, u: &User, t: &Thread, v: Value) -> Answer {
        u.send("PATCH", &self.at(&format!("/threads/{}", t.id)), Some(v))
    }
    /// Which mails somebody wants.
    fn mails(&self, u: &User, v: Value) {
        u.send("PATCH", "/me", Some(json!({ "preferences": { "mails": v } }))).ok();
    }
    fn team(&self, name: &str, of: &[&User]) -> Id {
        let id: Id = self.c.ann.send("POST", &self.c.at("/teams"), Some(json!({ "name": name }))).ok()["id"].as_str().unwrap().into();
        for u in of {
            self.c.ann.send("PUT", &self.c.at(&format!("/teams/{id}/members/{}", u.id)), Some(json!({}))).ok();
        }
        self.does(&self.c.ann, vec![Command::Put { record: Record::Team(Arc::new(Team { id: id.clone(), name: name.into(), ..Default::default() })) }]);
        id
    }
}

fn row(kind: &str, by: &str, about: &str, text: &str) -> (String, String, String, String) {
    (kind.into(), by.into(), about.into(), text.into())
}

#[test]
fn people_hear_of_what_they_follow() {
    let p = place("following");
    // who may look may follow, and others aren't told that there's something
    let o = format!("/object/{}", p.shop);
    assert_eq!([&p.c.cleo, &p.c.ben, &p.c.dan, &p.c.eve].map(|u| p.follow(u, &o, "following")), [204, 204, 404, 404]);
    assert_eq!((p.follow(&p.c.cleo, "/object/none", "following"), p.follow(&p.c.cleo, "/planet/x", "following"), p.follow(&p.c.cleo, "/landscape/x", "following")), (404, 404, 404));
    // never one's own, and edits by the same person within an hour are one
    p.does(&p.c.ben, rename(&p.shop, "Store"));
    p.c.s.pass(10 * MINUTE);
    p.does(&p.c.ben, vec![patch(Kind::Object, &p.shop, json!({ "description": "It sells" }))]);
    assert_eq!(p.told(&p.c.cleo), [row("item-changed", "Ben", "Store", "name,description")]);
    assert_eq!(p.told(&p.c.ben), []);
    // by somebody else, or later, it's another one
    p.does(&p.fay, vec![patch(Kind::Object, &p.shop, json!({ "description": "It sells more" }))]);
    p.c.s.pass(HOUR);
    p.does(&p.c.ben, rename(&p.shop, "Shop"));
    assert_eq!(p.told(&p.c.cleo), [row("item-changed", "Ben", "Shop", "name"), row("item-changed", "Fay", "Store", "description"), row("item-changed", "Ben", "Store", "name,description")]);
    assert_eq!(p.told(&p.c.ben), [row("item-changed", "Fay", "Store", "description")]);
    // seen is seen, for each and for all
    let ids: Vec<String> = p.c.cleo.get("/inbox?all=1").ok().as_array().unwrap().iter().map(|n| n["id"].as_str().unwrap().into()).collect();
    p.c.cleo.send("POST", "/inbox", Some(json!({ "tiding": ids[0] }))).ok();
    let seen = |u: &User| u.get("/inbox?all=1").ok().as_array().unwrap().iter().filter(|n| n["seen"] == true).count();
    assert_eq!(seen(&p.c.cleo), 1);
    // nobody marks what's somebody else's
    p.c.ben.send("POST", "/inbox", Some(json!({ "tiding": ids[1] }))).ok();
    assert_eq!(seen(&p.c.cleo), 1);
    p.c.cleo.send("POST", "/inbox", Some(json!({ "all": true }))).ok();
    assert_eq!(seen(&p.c.cleo), 3);
    // an older app only gets what it knows
    assert_eq!(p.c.cleo.get("/inbox").ok(), json!([]));
    // whoever loses their rights hears nothing more, and doesn't see what there was
    p.c.ann.send("PATCH", &p.c.at(&format!("/members/{}", p.c.cleo.id)), Some(json!({ "everywhere": "none" }))).ok();
    p.does(&p.fay, rename(&p.shop, "Store"));
    assert_eq!(p.told(&p.c.cleo), []);
    assert_eq!(p.c.s.s.store.db().query_row("SELECT count(*) FROM tidings WHERE user = ?", [&p.c.cleo.id], |r| r.get::<_, i64>(0)).unwrap(), 3);
}

/// Where things are and how they look isn't news, and neither is what programs note for themselves.
#[test]
fn looks_are_no_news() {
    let p = place("following-looks");
    p.follow(&p.c.cleo, &format!("/diagram/{}", p.business), "following");
    p.follow(&p.c.cleo, &format!("/object/{}", p.shop), "following");
    let x = p.c.ben.open(&p.c.l);
    let d = &x.p.model.diagrams[&p.business];
    let at = d.placements.values().find(|q| q.object == p.shop).unwrap().clone();
    p.does(&p.c.ben, vec![patch(Kind::Diagram, &p.business, json!({ "placements": { (at.id.as_str()): { "x": at.x + 50.0, "style": { "stroke": "#e03131" } } } }))]);
    p.does(&p.c.ben, vec![patch(Kind::Object, &p.shop, json!({ "labels": { "ci": "7" } }))]);
    p.does(&p.c.ben, vec![patch(Kind::Diagram, &p.business, json!({ "background": "#fff9db" }))]);
    assert_eq!(p.told(&p.c.cleo), []);
    // that something is on it, or not any more, is
    p.does(&p.c.ben, vec![Command::Unplace { diagram: p.business.clone(), placement: at.id.clone() }]);
    let told = p.told(&p.c.cleo);
    assert_eq!((told.len(), told[0].0.as_str(), told[0].2.as_str()), (1, "item-changed", "Business"));
    assert!(told[0].3.contains("placements"), "{told:?}");
}

/// Who's in a team hears of what's theirs without doing anything, and can stop it.
#[test]
fn owners_follow_what_is_theirs() {
    let p = place("following-owners");
    let t = p.team("Sales", &[&p.fay, &p.c.ben]);
    // something inside that has no team of its own
    let x = p.c.ann.open(&p.c.l);
    let web = x.p.model.objects.values().find(|o| o.parent.as_ref() == Some(&p.shop)).unwrap().clone();
    p.does(&p.c.ann, vec![patch(Kind::Object, &web.id, json!({ "teams": [] }))]);
    assert_eq!(p.told(&p.fay), []);
    p.does(&p.c.ann, vec![patch(Kind::Object, &p.shop, json!({ "teams": [t] }))]);
    assert_eq!(p.told(&p.fay), [row("item-changed", "Ann", "Shop", "teams")]);
    // what's inside of it is theirs too
    p.does(&p.c.ben, vec![patch(Kind::Object, &web.id, json!({ "description": "New words" }))]);
    let told = p.told(&p.fay);
    assert!(told.contains(&row("item-changed", "Ben", &web.name, "description")), "{told:?} {web:?}");
    assert!(!p.told(&p.c.ben).iter().any(|r| r.1 == "Ben"));
    // Fay doesn't want to hear of that one
    assert_eq!(p.follow(&p.fay, &format!("/object/{}", web.id), "stopped"), 204);
    p.c.s.pass(2 * HOUR);
    p.does(&p.c.ann, vec![patch(Kind::Object, &web.id, json!({ "description": "Other words" }))]);
    assert!(!p.told(&p.fay).iter().any(|r| r.1 == "Ann" && r.2 == web.name));
    assert!(p.told(&p.c.ben).iter().any(|r| r.1 == "Ann" && r.2 == web.name));
    assert_eq!(p.fay.get(&p.at("/follows")).ok(), json!([{ "what": "object", "item": web.id, "stopped": true }]));
    p.follow(&p.fay, &format!("/object/{}", web.id), "usual");
    assert_eq!(p.fay.get(&p.at("/follows")).ok(), json!([]));
    // whoever leaves the team doesn't hear of it any more
    p.c.ann.send("DELETE", &p.c.at(&format!("/teams/{t}/members/{}", p.c.ben.id)), None).ok();
    let before = p.told(&p.c.ben).len();
    p.c.s.pass(2 * HOUR);
    p.does(&p.c.ann, rename(&p.shop, "Store"));
    assert_eq!(p.told(&p.c.ben).len(), before);
}

/// A whole landscape is told as one thing, however much of it was changed.
#[test]
fn a_whole_landscape_is_followed() {
    let p = place("following-all");
    assert_eq!([&p.c.cleo, &p.c.dan].map(|u| p.follow(u, "", "following")), [204, 404]);
    let x = p.c.ben.open(&p.c.l);
    let all: Vec<Command> = x.p.model.objects.values().filter(|o| o.parent.is_some()).map(|o| patch(Kind::Object, &o.id, json!({ "description": "Same" }))).collect();
    p.does(&p.c.ben, all);
    p.does(&p.c.ben, rename(&p.shop, "Store"));
    let name = x.p.model.landscape.name.clone();
    assert_eq!(p.told(&p.c.cleo), [row("item-changed", "Ben", &name, "")]);
    let n = &p.c.cleo.get("/inbox?all=1").ok()[0];
    assert_eq!((n["what"].as_str(), n["times"].as_i64()), (Some("landscape"), Some(2)));
    // decisions and proposals
    let d = Decision { id: "dec".into(), number: 1, title: "Use queues".into(), ..Default::default() };
    p.does(&p.c.ben, vec![Command::Put { record: Record::Decision(Arc::new(d)) }]);
    p.c.s.pass(MINUTE);
    // what was before isn't news
    p.follow(&p.fay, "/decision/dec", "following");
    p.does(&p.c.ben, vec![patch(Kind::Decision, "dec", json!({ "status": "accepted" }))]);
    assert_eq!(p.told(&p.fay), [row("item-changed", "Ben", "1. Use queues", "status")]);
    p.c.ben.open(&p.c.l).ask(Deed::NewDraft { id: Some("d".into()), name: "Plan".into(), description: String::new() }).ok();
    assert_eq!(p.follow(&p.fay, "/proposal/d", "following"), 204);
    p.c.ben.open(&p.c.l).ask(Deed::Change { draft: Some("d".into()), label: "x".into(), commands: rename(&p.shop, "Bazaar") }).ok();
    p.c.ben.send("PATCH", &p.at("/proposals/d"), Some(json!({ "ready": true }))).ok();
    let told = p.told(&p.fay);
    assert!(told.contains(&row("item-changed", "Ben", "Plan", "")) && told.contains(&row("proposal-ready", "Ben", "Plan", "")), "{told:?}");
}

#[test]
fn a_comment_becomes_a_task() {
    let p = place("tasks");
    let events = p.c.cleo.listen(&p.c.l, p.c.ann.open(&p.c.l).seq);
    let t = p.thread(&p.c.ben, "Check the name");
    // who began it or edits makes a task of it. Who only looks doesn't, but can be given one
    assert_eq!(p.change(&p.c.cleo, &t, json!({ "task": { "to": p.c.cleo.id } })).status, 403);
    let t: Thread = serde_json::from_value(p.change(&p.c.ben, &t, json!({ "task": { "to": p.c.cleo.id, "day": "2027-01-03" } })).ok()).unwrap();
    let k = t.task.clone().unwrap();
    assert_eq!((k.to.as_deref(), k.name.as_str(), k.day.as_deref(), &k.by), (Some(p.c.cleo.id.as_str()), "Cleo", Some("2027-01-03"), &p.c.ben.id));
    events.wait("notice");
    assert_eq!(p.told(&p.c.cleo), [row("task-given", "Ben", "Shop", "Check the name")]);
    for (v, why) in [(json!({ "to": p.c.dan.id }), "may look"), (json!({ "to": "nobody" }), "may look"), (json!({ "day": "tomorrow" }), "2027-01-31"), (json!({ "day": "2027-02-30" }), "2027-01-31")] {
        let a = p.change(&p.c.ben, &t, json!({ "task": v }));
        assert!(a.status == 400 && a.text.contains(why), "{}", a.text);
    }
    // on its day whoever has it is reminded, once
    assert_eq!(p.c.s.s.remind_of_tasks().unwrap(), 0);
    p.c.s.pass(2 * DAY);
    assert_eq!((p.c.s.s.remind_of_tasks().unwrap(), p.c.s.s.remind_of_tasks().unwrap()), (1, 0));
    assert_eq!(p.told(&p.c.cleo)[0], row("task-due", "", "Shop", "Check the name"));
    // another day is another time
    p.change(&p.c.ben, &t, json!({ "task": { "to": p.c.cleo.id, "day": "2027-01-02" } })).ok();
    assert_eq!(p.c.s.s.remind_of_tasks().unwrap(), 1);
    // doing it is resolving it, which whoever has it can. Whoever gave it hears of that
    let u = p.thread(&p.c.cleo, "Two names?");
    p.change(&p.c.ben, &u, json!({ "task": { "to": p.fay.id } })).ok();
    assert_eq!(p.told(&p.fay).len(), 1);
    p.change(&p.fay, &u, json!({ "resolved": true })).ok();
    assert_eq!(p.told(&p.c.ben)[0], row("task-done", "Fay", "Shop", "Two names?"));
    // it's done, so nobody asks her any more
    assert_eq!(p.told(&p.fay), []);
    // given to somebody else, and no task any more
    p.change(&p.fay, &t, json!({ "task": { "to": p.fay.id } })).ok();
    let t: Thread = serde_json::from_value(p.change(&p.c.ben, &t, json!({ "task": null })).ok()).unwrap();
    assert!(t.task.is_none() && p.told(&p.fay).is_empty());
    // changing something else leaves a task alone
    let t: Thread = serde_json::from_value(p.change(&p.c.ben, &t, json!({ "task": {} })).ok()).unwrap();
    let t: Thread = serde_json::from_value(p.change(&p.c.ben, &t, json!({ "category": "todo" })).ok()).unwrap();
    assert_eq!(t.task.unwrap().to, None);
}

/// The list for programs, in the order of days.
#[test]
fn programs_list_tasks() {
    let p = place("tasks-programs");
    let k = p.c.ann.program(&p.c.o, "Bot", "write", &[]);
    let l = |x: &str| format!("/landscapes/{}{x}", p.c.l);
    for (text, day, to) in [("Later", Some("2027-02-01"), &p.fay), ("Soon", Some("2027-01-02"), &p.c.ben), ("Whenever", None, &p.fay)] {
        let t = p.thread(&p.c.ben, text);
        let c = k.send("PATCH", &l(&format!("/comments/{}", t.id)), Some(json!({ "task": { "to": to.id, "day": day } }))).ok();
        assert_eq!(c["task"]["name"].as_str(), Some(if to.id == p.fay.id { "Fay" } else { "Ben" }));
    }
    let texts = |q: &str| k.get(&l(&format!("/tasks{q}"))).ok()["items"].as_array().unwrap().iter().map(|t| t["text"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert_eq!(texts(""), ["Soon", "Later", "Whenever"]);
    assert_eq!(texts(&format!("?to={}", p.fay.id)), ["Later", "Whenever"]);
    assert_eq!(texts("?until=2027-01-31"), ["Soon"]);
    assert_eq!((texts("?done=true").len(), texts(&format!("?object={}", p.shop)).len(), k.get(&l("/tasks?until=soon")).status), (0, 3, 400));
    let first = k.get(&l("/tasks?limit=1")).ok();
    assert_eq!(texts(&format!("?limit=1&cursor={}", first["next"].as_str().unwrap())), ["Later"]);
    let r = p.c.ann.program(&p.c.o, "Reader", "read", &[]);
    let t = p.thread(&p.c.ben, "x");
    assert_eq!((r.get(&l("/tasks")).status, r.send("PATCH", &l(&format!("/comments/{}", t.id)), Some(json!({ "task": {} }))).status), (200, 403));
}

/// By mail only what somebody wants, by kind, and only if they didn't see it by then.
#[test]
fn mail_only_comes_if_it_is_wanted() {
    let p = place("following-mail");
    p.follow(&p.c.cleo, &format!("/object/{}", p.shop), "following");
    p.follow(&p.fay, &format!("/object/{}", p.shop), "following");
    p.mails(&p.c.cleo, json!({ "following": true, "tasks": true }));
    let send = || {
        p.c.s.s.tell_followers().unwrap();
        p.c.s.s.mail_tidings().unwrap();
        p.c.mail()
    };
    p.does(&p.c.ben, rename(&p.shop, "evil.example.com/login"));
    p.c.s.pass(5 * MINUTE);
    // more could come within the hour
    assert_eq!(send().len(), 0);
    p.does(&p.c.ben, vec![patch(Kind::Object, &p.shop, json!({ "description": "x" }))]);
    p.c.s.pass(HOUR);
    let m = send();
    assert_eq!((m.len(), m[0].to.as_str()), (1, "cleo@example.com"));
    // a name leads nowhere, and what was written isn't in it
    assert!(m[0].text.starts_with("Ben changed evil·example·com login in ") && !m[0].text.contains("evil.example.com"), "{}", m[0].text);
    assert!(m[0].text.contains(&format!("/landscapes/{}", p.c.l)));
    assert_eq!(send().len(), 0, "once");
    // a task at once, but not if it's seen by then
    let t = p.thread(&p.c.ben, "Do it");
    p.change(&p.c.ben, &t, json!({ "task": { "to": p.c.cleo.id } })).ok();
    p.c.s.pass(2 * MINUTE);
    let m = send();
    assert!(m.len() == 1 && m[0].subject.starts_with("Ben gave you a task"), "{m:?}");
    let t = p.thread(&p.c.ben, "And this");
    p.change(&p.c.ben, &t, json!({ "task": { "to": p.c.cleo.id } })).ok();
    p.c.cleo.send("POST", "/inbox", Some(json!({ "all": true }))).ok();
    p.c.s.pass(2 * MINUTE);
    assert_eq!(send().len(), 0);
    // what waits isn't sent to somebody who lost their rights
    let t = p.thread(&p.c.ben, "Secret");
    p.change(&p.c.ben, &t, json!({ "task": { "to": p.c.cleo.id } })).ok();
    p.c.s.pass(2 * MINUTE);
    p.c.s.s.mail_tidings().unwrap();
    p.c.ann.send("PATCH", &p.c.at(&format!("/members/{}", p.c.cleo.id)), Some(json!({ "everywhere": "none" }))).ok();
    assert_eq!(p.c.mail().len(), 0);
}
