//! What people say about a landscape: anchored, answered, settled, told to whom it's about, and never a part of the landscape
//! (N01, N02, N03, N05).

mod support;
use excalidraw_rs::architecture::shared::Deed;
use excalidraw_rs::architecture::talk::{Category, Thread};
use excalidraw_rs::architecture::*;
use excalidraw_rs::model::new_id;
use excalipanel_service::comments;
use serde_json::{Value, json};
use support::company::company;
use support::{Answer, Server, User, patch, rename};

struct Shop {
    s: Server,
    ann: User,
    ben: User,
    vic: User,
    o: Id,
    l: Id,
    business: Id,
    shop: Id,
}

/// Ann is an admin, Ben edits, and Vic may only look.
fn shop(name: &str) -> Shop {
    let s = Server::start(name);
    let [ann, ben, vic] = ["Ann", "Ben", "Vic"].map(|n| s.user(n));
    let o = ann.organization("Acme");
    let l = ann.landscape(&o);
    s.join(&o, &ben, "editor", "edit");
    s.join(&o, &vic, "viewer", "view");
    let c = ann.open(&l);
    let (business, shop) = (c.id("Business"), c.id("Shop"));
    Shop { s, ann, ben, vic, o, l, business, shop }
}

impl Shop {
    fn on_shop(&self) -> Value {
        json!({ "diagram": self.business, "object": self.shop, "x": 0.5, "y": 0.5 })
    }
    fn ask(&self, u: &User, method: &str, path: &str, v: Value) -> Answer {
        u.send(method, &format!("/landscapes/{}/threads{path}", self.l), Some(v))
    }
    #[track_caller]
    fn says(&self, u: &User, category: &str, text: &str) -> Thread {
        read(self.ask(u, "POST", "", json!({ "id": new_id(), "anchor": self.on_shop(), "category": category, "text": text })))
    }
    #[track_caller]
    fn answers(&self, u: &User, t: &Thread, text: &str) -> Thread {
        read(self.ask(u, "POST", &format!("/{}/messages", t.id), json!({ "id": new_id(), "text": text })))
    }
    fn all(&self, u: &User) -> Vec<Thread> {
        serde_json::from_value(u.get(&format!("/landscapes/{}/threads", self.l)).ok()).unwrap()
    }
}

#[track_caller]
fn read(a: Answer) -> Thread {
    serde_json::from_value(a.ok()).unwrap()
}

/// N01: a viewer comments and moves what's theirs, and changes nothing of the landscape by that.
#[test]
fn a_viewer_comments_but_changes_nothing() {
    let x = shop("comments-viewer");
    let events = x.ben.listen(&x.l, 0);
    let t = x.says(&x.vic, "inaccuracy", "The shop has two names");
    assert_eq!((t.category, t.about.as_str(), t.messages[0].name.as_str()), (Category::Inaccuracy, "Shop", "Vic"));
    // whoever has it open sees it at once
    let seen: Thread = serde_json::from_value(events.wait("thread")).unwrap();
    assert_eq!(seen, t);
    // it's moved to an empty place, and made something else
    let anchor = json!({ "diagram": x.business, "x": 900.0, "y": -20.0 });
    let t2 = read(x.ask(&x.vic, "PATCH", &format!("/{}", t.id), json!({ "anchor": anchor, "category": "question" })));
    assert_eq!((t2.about.as_str(), t2.category, t2.anchor.object.clone(), t2.revision > t.revision), ("Business", Category::Question, None, true));
    // what others began isn't theirs to move, but editors may
    let b = x.says(&x.ben, "idea", "One name is enough");
    for v in [json!({ "anchor": x.on_shop() }), json!({ "category": "todo" }), json!({ "pinned": true })] {
        assert_eq!(x.ask(&x.vic, "PATCH", &format!("/{}", b.id), v).status, 403);
    }
    assert!(read(x.ask(&x.ben, "PATCH", &format!("/{}", t.id), json!({ "pinned": true }))).pinned);
    // the landscape itself is as it was, and stays so for them
    let c = x.vic.open(&x.l);
    assert_eq!((c.seq, c.does(rename(&x.shop, "Vic's")).status), (0, 403));
    // asked twice as the answer got lost, it's there once
    let v = json!({ "id": new_id(), "anchor": x.on_shop(), "text": "Once" });
    let (a, b) = (read(x.ask(&x.vic, "POST", "", v.clone())), read(x.ask(&x.vic, "POST", "", v.clone())));
    assert!(a == b && x.all(&x.vic).len() == 3);
    assert_eq!(x.ask(&x.ben, "POST", "", v).status, 409, "nobody takes the id of somebody else");
}

/// What makes no sense isn't kept.
#[test]
fn odd_comments_are_refused() {
    let x = shop("comments-odd");
    let at = |v: Value, text: &str| x.ask(&x.vic, "POST", "", json!({ "id": new_id(), "anchor": v, "text": text })).status;
    assert_eq!(at(x.on_shop(), "  \n "), 400);
    assert_eq!(at(x.on_shop(), &"x".repeat(10_001)), 400);
    assert_eq!(at(json!({ "diagram": "nowhere", "x": 1.0, "y": 1.0 }), "a"), 409);
    assert_eq!(at(json!({ "diagram": x.business, "object": "nobody", "x": 0.0, "y": 0.0 }), "a"), 409);
    assert_eq!(at(json!({ "diagram": x.business, "object": x.shop, "x": 99.0, "y": 0.0 }), "a"), 400);
    assert_eq!(at(json!({ "diagram": x.business, "draft": "none", "x": 1.0, "y": 1.0 }), "a"), 409);
    // an outsider isn't even told that there's something
    let eve = x.s.user("Eve");
    x.says(&x.ann, "comment", "Among us");
    let t = &x.all(&x.ann)[0];
    for (m, p) in [("GET", ""), ("POST", "/messages"), ("PATCH", ""), ("DELETE", "")] {
        let p = if m == "GET" { String::new() } else { format!("/{}{p}", t.id) };
        assert_eq!(x.ask(&eve, m, &p, json!({ "id": new_id(), "text": "Hello" })).status, 404, "{m} {p}");
    }
    assert_eq!(eve.get(&format!("/landscapes/{}/people", x.l)).status, 404);
    // one of another landscape can't be reached by way of this one
    let other = x.ann.landscape(&x.o);
    assert_eq!(x.ann.send("DELETE", &format!("/landscapes/{other}/threads/{}", t.id), None).status, 404);
    assert_eq!(x.ann.send("PATCH", &format!("/landscapes/{other}/threads/{}", t.id), Some(json!({ "resolved": true }))).status, 404);
}

/// N02: settling and taking that back, one's own words, and deletion that reaches everybody.
#[test]
fn threads_are_settled_and_deleted() {
    let x = shop("comments-settled");
    let events = x.vic.listen(&x.l, 0);
    let t = x.says(&x.vic, "question", "Why two banks?");
    let t = x.answers(&x.ben, &t, "One is for refunds");
    let t = read(x.ask(&x.ben, "PATCH", &format!("/{}", t.id), json!({ "resolved": true })));
    assert!(t.resolved.is_some() && t.resolved_by.as_deref() == Some("Ben"));
    let t = read(x.ask(&x.vic, "PATCH", &format!("/{}", t.id), json!({ "resolved": false })));
    assert!(t.resolved.is_none() && t.resolved_by.is_none());
    // nobody changes the words of others, not even an admin
    let (first, second) = (t.messages[0].id.clone(), t.messages[1].id.clone());
    let edit = |u: &User, m: &str, s: &str| x.ask(u, "PATCH", &format!("/{}/messages/{m}", t.id), json!({ "text": s }));
    assert_eq!((edit(&x.vic, &second, "Yes").status, edit(&x.ann, &second, "Yes").status, edit(&x.ann, &first, "Yes").status), (403, 403, 403));
    let t = read(edit(&x.ben, &second, "One is only for refunds"));
    assert!(t.messages[1].edited.is_some() && t.messages[1].text == "One is only for refunds" && t.messages[0].edited.is_none());
    // others answered, so it isn't Vic's to delete any more. An admin can
    let gone = |u: &User, p: &str| u.send("DELETE", &format!("/landscapes/{}/threads/{p}", x.l), None).status;
    assert_eq!((gone(&x.vic, &t.id), gone(&x.ben, &t.id), gone(&x.vic, &format!("{}/messages/{second}", t.id))), (403, 403, 403));
    assert_eq!(gone(&x.ben, &format!("{}/messages/{second}", t.id)), 204);
    assert_eq!((x.all(&x.ann)[0].messages.len(), gone(&x.vic, &t.id), x.all(&x.ann).len()), (1, 204, 0));
    loop {
        let v = events.wait("thread");
        if v["gone"] == true {
            assert_eq!(v["id"], t.id.as_str());
            break;
        }
    }
    let t = x.answers(&x.ben, &x.says(&x.vic, "comment", "A"), "B");
    assert_eq!((gone(&x.ann, &t.id), x.all(&x.vic).len()), (204, 0));
}

/// N03: each hears of something once, never of what they did themselves, and not after they lost access.
#[test]
fn people_are_told_once() {
    let c = company("comments-mail");
    let [ann, ben] = ["Ann", "Ben"].map(|n| c.s.user(n));
    let eve = c.s.user("Eve");
    let o = ann.organization("Acme");
    let l = ann.landscape(&o);
    c.s.join(&o, &ben, "editor", "edit");
    c.s.join(&o, &eve, "viewer", "view");
    let business = ann.open(&l).id("Business");
    let path = format!("/landscapes/{l}/threads");
    let say = |u: &User, text: &str| read(u.send("POST", &path, Some(json!({ "id": new_id(), "anchor": { "diagram": business, "x": 1.0, "y": 1.0 }, "text": text }))));
    let answer = |u: &User, t: &Thread, text: &str| read(u.send("POST", &format!("{path}/{}/messages", t.id), Some(json!({ "id": new_id(), "text": text }))));
    let sent = || {
        c.s.pass(comments::WAIT + 1);
        c.s.s.mail_notices().unwrap();
        c.s.s.mail_notices().unwrap();
        let mut l: Vec<(String, String)> = c.mail().into_iter().map(|m| (m.to, m.subject)).collect();
        l.sort();
        l
    };
    let to = |n: &str, s: &str| (format!("{n}@example.com"), s.to_string());
    sent();
    // who can be mentioned are those who may look, by name only
    let people = ann.get(&format!("/landscapes/{l}/people")).ok();
    assert_eq!(people.as_array().unwrap().len(), 3);
    assert!(!people.to_string().contains('@'));
    // Ben twice, Ann herself, and somebody who isn't here
    let zoe = c.s.user("Zoe");
    let t = say(&ann, &format!("<@{0}> and <@{0}>, not <@{1}> or <@{2}>", ben.id, ann.id, zoe.id));
    assert!(t.messages[0].text.contains("@somebody") && !t.messages[0].text.contains(&zoe.id));
    assert_eq!(sent(), [to("ben", "Ann mentioned you in a comment on Business in Checkout example")]);
    // the author hears of the answer, and Eve of being mentioned in it
    let t = answer(&ben, &t, &format!("Ask <@{}>", eve.id));
    assert_eq!(sent(), [to("ann", "Ben answered a comment on Business in Checkout example"), to("eve", "Ben mentioned you in a comment on Business in Checkout example")]);
    // Ben and Eve were mentioned before, and Ann wrote this
    answer(&ann, &t, "Thanks");
    assert_eq!(sent().iter().map(|m| m.0.as_str()).collect::<Vec<_>>(), ["ben@example.com", "eve@example.com"]);
    ben.send("PATCH", &format!("{path}/{}", t.id), Some(json!({ "resolved": true }))).ok();
    assert_eq!(sent(), [to("ann", "Ben resolved a comment on Business in Checkout example"), to("eve", "Ben resolved a comment on Business in Checkout example")]);
    // opened again before anybody was told, so there's nothing to tell
    ben.send("PATCH", &format!("{path}/{}", t.id), Some(json!({ "resolved": false }))).ok();
    ben.send("PATCH", &format!("{path}/{}", t.id), Some(json!({ "resolved": true }))).ok();
    ben.send("PATCH", &format!("{path}/{}", t.id), Some(json!({ "resolved": false }))).ok();
    assert_eq!(sent(), []);
    // a change of the words tells only who's new in them
    let m = say(&ann, &format!("<@{}>", ben.id));
    sent();
    ann.send("PATCH", &format!("{path}/{0}/messages/{0}", m.id), Some(json!({ "text": format!("<@{}> <@{}>", ben.id, eve.id) }))).ok();
    assert_eq!(sent().iter().map(|m| m.0.as_str()).collect::<Vec<_>>(), ["eve@example.com"]);
    // the inbox has it all, and what was seen needs no mail
    let inbox = |u: &User| u.get("/inbox").ok().as_array().unwrap().clone();
    assert!(inbox(&eve).iter().any(|n| n["kind"] == "mention" && n["text"].as_str().unwrap().contains("@Ben") && n["seen"] == false));
    let m = say(&ann, &format!("<@{}>", eve.id));
    assert_eq!(eve.send("POST", "/inbox", Some(json!({ "thread": m.id }))).status, 204);
    assert!(inbox(&eve).iter().all(|n| (n["seen"] == true) == (n["thread"] == m.id.as_str())));
    assert_eq!(sent(), []);
    // whoever wants no mail gets none
    ben.send("PATCH", "/me", Some(json!({ "preferences": { "mail": false } }))).ok();
    say(&ann, &format!("<@{}>", ben.id));
    assert_eq!(sent(), []);
    // said while they were here, and they're gone before the mail is
    say(&ann, &format!("<@{}>", eve.id));
    let grants = json!({ "everywhere": "none" });
    ann.send("PATCH", &format!("/organizations/{o}/members/{}", eve.id), Some(grants));
    assert_eq!(sent(), []);
    assert!(inbox(&eve).is_empty(), "nor is there anything left to read");
}

/// N03: a mail that already waits for the mail server isn't sent to somebody who was taken out.
#[test]
fn waiting_mail_is_taken_back() {
    let c = company("comments-taken-back");
    let [ann, eve] = ["Ann", "Eve"].map(|n| c.s.user(n));
    let o = ann.organization("Acme");
    let l = ann.landscape(&o);
    c.s.join(&o, &eve, "viewer", "view");
    let business = ann.open(&l).id("Business");
    let v = json!({ "id": new_id(), "anchor": { "diagram": business, "x": 1.0, "y": 1.0 }, "text": format!("<@{}>", eve.id) });
    ann.send("POST", &format!("/landscapes/{l}/threads"), Some(v)).ok();
    c.mail();
    c.s.pass(comments::WAIT + 1);
    assert_eq!(c.s.s.mail_notices().unwrap(), 1);
    // only this landscape is taken from her, and what's said about another one still comes
    let other = ann.landscape(&o);
    let v = json!({ "id": new_id(), "anchor": { "diagram": ann.open(&other).id("Business"), "x": 1.0, "y": 1.0 }, "text": format!("<@{}>", eve.id) });
    ann.send("POST", &format!("/landscapes/{other}/threads"), Some(v)).ok();
    c.s.pass(comments::WAIT + 1);
    assert_eq!(c.s.s.mail_notices().unwrap(), 1);
    assert_eq!(ann.send("PATCH", &format!("/organizations/{o}/members/{}", eve.id), Some(json!({ "grants": { &l: "none" } }))).status, 204);
    assert_eq!(c.mail().iter().filter(|m| m.subject.contains("mentioned")).count(), 1);
    // and now all of it
    let v = json!({ "id": new_id(), "anchor": { "diagram": ann.open(&other).id("Business"), "x": 1.0, "y": 1.0 }, "text": format!("<@{}>", eve.id) });
    ann.send("POST", &format!("/landscapes/{other}/threads"), Some(v)).ok();
    c.s.pass(comments::WAIT + 1);
    assert_eq!(c.s.s.mail_notices().unwrap(), 1);
    assert_eq!(ann.send("DELETE", &format!("/organizations/{o}/members/{}", eve.id), None).status, 204);
    assert!(c.mail().iter().all(|m| !m.subject.contains("mentioned")));
}

/// N05: going back to before a comment leaves it, what it was on may be gone, and no copy has any of it.
#[test]
fn talk_is_apart_from_the_landscape() {
    let x = shop("comments-apart");
    const WORDS: &str = "Zebra crossing";
    let mut c = x.ann.open(&x.l);
    c.ask(Deed::KeepVersion { id: None, name: "Before".into(), notes: String::new() }).ok();
    c.refresh();
    let version = c.p.versions[0].id.clone();
    c.does(vec![Command::Put { record: Record::Object(std::sync::Arc::new(Object { id: "late".into(), name: "Late".into(), kind: ObjectKind::System, parent: Some(c.p.model.objects[&x.shop].parent.clone().unwrap()), domain: c.p.model.objects[&x.shop].domain.clone(), ..Default::default() })) }]).ok();
    c.refresh();
    c.does(vec![patch(Kind::Diagram, &x.business, json!({ "placements": { "late-here": { "id": "late-here", "object": "late", "x": 0.0, "y": 900.0, "width": 160.0, "height": 100.0 } } }))]).ok();
    let v = json!({ "id": new_id(), "anchor": { "diagram": x.business, "object": "late", "x": 0.5, "y": 0.5 }, "text": WORDS });
    let t = read(x.ask(&x.vic, "POST", "", v));
    c.refresh();
    c.ask(Deed::Revert { id: None, version: version.clone(), reason: "Try".into() }).ok();
    let all = x.all(&x.vic);
    assert_eq!((all.len(), all[0].messages[0].text.as_str(), all[0].about.as_str()), (1, WORDS, "Late"));
    let now = x.ann.open(&x.l);
    assert!(all[0].anchor.place(&now.p.model).is_none(), "what it was on is gone");
    // it can still be answered and settled, and moved to something that's there
    x.answers(&x.ben, &t, "It was a good one");
    let t = read(x.ask(&x.vic, "PATCH", &format!("/{}", t.id), json!({ "anchor": x.on_shop() })));
    assert!(t.anchor.place(&now.p.model).is_some());
    // nothing that leaves the server by way of the landscape has it
    let paths = ["project", "export", "file"];
    for p in paths {
        assert!(!x.ann.get(&format!("/landscapes/{}/{p}", x.l)).text.contains("Zebra"), "{p}");
    }
    let kept = serde_json::to_string(&(x.s.s.store.landscape(&x.l).unwrap().0, x.s.s.store.changes_after(&x.l, 0, 100).unwrap())).unwrap();
    assert!(!kept.contains("Zebra") && kept.contains("Late"));
    let copy = x.ann.publish(&x.o, &serde_json::from_value(x.ann.get(&format!("/landscapes/{}/file", x.l)).ok()).unwrap());
    assert_eq!(x.ann.get(&format!("/landscapes/{copy}/threads")).ok(), json!([]));
    assert!(!x.ann.get(&format!("/organizations/{}/search?q=zebra", x.o)).text.contains("Zebra"));
    // it goes with its landscape
    x.ann.send("DELETE", &format!("/landscapes/{}", x.l), None);
    assert_eq!(x.ann.get(&format!("/landscapes/{}/threads", x.l)).status, 404);
}

/// They're there after a restart, and with a backup.
#[test]
fn comments_are_kept() {
    let x = shop("comments-kept");
    let t = x.says(&x.vic, "todo", "Later");
    let data = x.s.data.clone();
    let (l, vic) = (x.l.clone(), x.vic.clone());
    drop(x);
    let s = Server::with(data, |_| {});
    let vic = User { address: s.address.clone(), ..vic };
    let all: Vec<Thread> = serde_json::from_value(vic.get(&format!("/landscapes/{l}/threads")).ok()).unwrap();
    assert_eq!(all, [t]);
}
