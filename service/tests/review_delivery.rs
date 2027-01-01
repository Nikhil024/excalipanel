//! What an independent look at releases, reviews, tasks and digests found (A04, A09, A10), so that it stays mended.

mod support;
use excalidraw_rs::architecture::delivery::{Release, ReleaseStatus};
use excalidraw_rs::architecture::review::{ProposalState, Standing};
use excalidraw_rs::architecture::shared::{Choice, Deed};
use excalidraw_rs::architecture::*;
use excalidraw_rs::model::new_id;
use excalipanel_service::Service;
use excalipanel_service::config::Config;
use hmac::{Hmac, KeyInit, Mac};
use serde_json::{Value, json};
use std::sync::Arc;
use support::company::*;
use support::*;

const HOUR: i64 = 60 * 60 * 1000;

/// Ann is an admin, Ben and Fay edit, Cleo looks.
struct Place {
    c: Company,
    fay: User,
    shop: Id,
}

fn place(name: &str) -> Place {
    let c = company(name);
    let fay = c.s.user("Fay");
    c.s.join(&c.o, &fay, "editor", "edit");
    let shop = c.ann.open(&c.l).id("Shop");
    Place { c, fay, shop }
}

impl Place {
    fn at(&self, p: &str) -> String {
        format!("/landscapes/{}{p}", self.c.l)
    }
    fn does(&self, u: &User, c: Vec<Command>) {
        u.open(&self.c.l).does(c).ok();
    }
    fn begin(&self, u: &User, id: &str, private: bool) {
        let (id, name, description) = (Some(id.into()), "Hush".into(), String::new());
        u.open(&self.c.l).ask(if private { Deed::NewPrivateDraft { id, name, description } } else { Deed::NewDraft { id, name, description } }).ok();
    }
    fn edit(&self, u: &User, id: &str, c: Vec<Command>) {
        u.open(&self.c.l).ask(Deed::Change { draft: Some(id.into()), label: "Work".into(), commands: c }).ok();
    }
    fn say(&self, u: &User, id: &str, verdict: &str) -> Answer {
        let revision = u.open(&self.c.l).p.drafts.iter().find(|d| d.id == id).unwrap().revision;
        u.send("POST", &self.at(&format!("/proposals/{id}/reviews")), Some(json!({ "id": new_id(), "verdict": verdict, "text": "So", "revision": revision })))
    }
    fn ready(&self, u: &User, id: &str) {
        u.send("PATCH", &self.at(&format!("/proposals/{id}")), Some(json!({ "ready": true }))).ok();
    }
    fn merging(&self, u: &User, id: &str) -> shared::Request {
        let x = u.open(&self.c.l);
        let d = x.p.drafts.iter().find(|d| d.id == id).unwrap();
        let choices = merge::merge(d, &x.p.model, &Default::default()).conflicts.into_iter().map(|c| Choice { kind: c.at.kind, id: c.at.id, field: c.at.field, draft: true }).collect();
        x.request(Deed::Merge { id: None, draft: id.into(), choices, reviewed: (x.p.revision, d.revision) })
    }
    fn standing(&self, id: &str) -> Standing {
        let v = self.c.ann.get(&self.at("/proposals")).ok();
        serde_json::from_value(v["proposals"].as_array().unwrap().iter().find(|p| p["draft"] == id).unwrap().clone()).unwrap()
    }
    fn team(&self, name: &str, of: &User) -> Id {
        let id: Id = self.c.ann.send("POST", &self.c.at("/teams"), Some(json!({ "name": name }))).ok()["id"].as_str().unwrap().into();
        self.c.ann.send("PUT", &self.c.at(&format!("/teams/{id}/members/{}", of.id)), Some(json!({}))).ok();
        self.does(&self.c.ann, vec![Command::Put { record: Record::Team(Arc::new(Team { id: id.clone(), name: name.into(), ..Default::default() })) }]);
        id
    }
    fn told(&self, u: &User) -> Vec<(String, String)> {
        self.c.s.s.tell_followers().unwrap();
        let v = u.get("/inbox?all=1").ok();
        v.as_array().unwrap().iter().map(|n| (n["kind"].as_str().unwrap().into(), n["about"].as_str().unwrap().into())).collect()
    }
}

/// What somebody works on by themselves for now is told to nobody: not that it was them, where they are, or what they put into it.
#[test]
fn private_work_tells_nothing_of_who_does_it() {
    let p = place("review-private");
    let k = p.c.ann.program(&p.c.o, "Reader", "read", &[]);
    let fay = p.fay.listen(&p.c.l, 0);
    p.begin(&p.c.ben, "secret", true);
    let auth = format!("Bearer {}", p.c.ben.token);
    assert_eq!(http("PUT", &format!("{}/api{}", p.c.s.address, p.at("/images/sketch")), &[("authorization", &auth)], Some(("image/png", b"one"))).status, 204);
    let on = p.c.ben.open(&p.c.l).id("Business");
    p.edit(&p.c.ben, "secret", vec![patch(Kind::Diagram, &on, json!({ "drawing": [{ "id": "i", "type": "image", "fileId": "sketch", "x": 0, "y": 0, "width": 9, "height": 9 }] }))]);
    for _ in 0..2 {
        let v = fay.wait("change").to_string();
        assert!(!v.contains("Ben") && !v.contains(&p.c.ben.id), "{v}");
    }
    let log = k.get(&p.at("/history"));
    assert_eq!(log.status, 200);
    assert!(!log.text.contains("Ben") && !log.text.contains(&p.c.ben.id), "{}", log.text);
    // whoever guesses what it's called finds out nothing
    for back in [0, 1] {
        for deed in [|d: &str| Deed::DeleteDraft { draft: d.into() }, |d: &str| Deed::Change { draft: Some(d.into()), label: "x".into(), commands: vec![] }, |d: &str| Deed::Merge { id: None, draft: d.into(), choices: vec![], reviewed: (0, 0) }] {
            let mut x = p.c.ann.open(&p.c.l);
            x.seq -= back;
            let [there, never] = ["secret", "never"].map(|d| x.ask(deed(d)));
            assert_eq!((there.status, there.text), (never.status, never.text));
        }
    }
    // the picture is only for whoever sees what it's in
    let images = |u: &User| u.get(&p.at("/project")).ok()["images"].as_array().unwrap().contains(&json!("sketch"));
    assert_eq!((images(&p.c.ben), images(&p.fay)), (true, false));
    // nobody is told that he looks at something that they don't see
    let place = |shown: Value| p.c.ben.send("POST", &p.at("/presence"), Some(json!({ "at": "window", "diagram": on, "shown": shown, "point": [1.0, 2.0] }))).status;
    assert_eq!(place(json!("secret")), 204);
    let v = fay.wait("presence");
    assert_eq!(v, json!({ "at": "window", "gone": true }));
    assert_eq!(place(Value::Null), 204);
    assert_eq!(fay.wait("presence")["name"], "Ben");
    // a digest says who changed what's in it, and nobody else
    p.does(&p.c.ann, rename(&p.shop, "Store"));
    let w = json!({ "rhythm": "weekly", "day": 1, "hour": 8, "zone": "UTC", "parts": ["changes"], "whole": true });
    p.c.s.pass(HOUR);
    let text = p.c.cleo.send("POST", &p.c.at("/digests/preview"), Some(w)).ok()["text"].as_str().unwrap().to_string();
    assert!(text.contains("By Ann") && !text.contains("Ben"), "{text}");
    // once it's shown, all of it is there
    p.ready(&p.c.ben, "secret");
    assert!(images(&p.fay));
}

/// Changing a digest that's sent every two weeks sends nothing by itself, in whichever of the weeks that is.
#[test]
fn changing_a_digest_sends_none() {
    let p = place("review-fortnight");
    let set = |hour: i64| p.c.ben.send("PUT", &p.c.at("/digests"), Some(json!({ "rhythm": "fortnightly", "day": 5, "hour": hour, "zone": "UTC", "parts": ["changes"], "whole": true }))).ok();
    let sent = || {
        p.c.s.s.send_digests().unwrap();
        p.c.mail().len()
    };
    // it's Friday at noon. The first one is two weeks from now
    set(8);
    p.c.s.pass(HOUR);
    p.does(&p.c.ann, rename(&p.shop, "Store"));
    p.c.s.pass(5 * DAY - HOUR);
    assert_eq!(sent(), 0);
    // on Wednesday, in the week in between
    set(9);
    assert_eq!(sent(), 0, "its hour is still to come");
    p.c.s.pass(9 * DAY);
    assert_eq!(sent(), 1);
}

/// Whoever ended a digest and begins again isn't told of all that was in between.
#[test]
fn a_digest_begins_anew() {
    let p = place("review-anew");
    let w = json!({ "rhythm": "weekly", "day": 1, "hour": 8, "zone": "UTC", "parts": ["changes"], "whole": true });
    p.c.ben.send("PUT", &p.c.at("/digests"), Some(w.clone())).ok();
    p.c.s.pass(HOUR);
    p.does(&p.c.ann, rename(&p.shop, "Store"));
    p.c.s.pass(3 * DAY);
    p.c.s.s.send_digests().unwrap();
    let text = p.c.mail().pop().unwrap().text;
    let end = text.lines().find(|l| l.contains("/digest/")).unwrap();
    let end = format!("{}{}", p.c.s.address, &end[end.find("/digest/").unwrap()..]);
    assert_eq!(http("POST", &end, &[], Some(("application/x-www-form-urlencoded", b""))).status, 200);
    p.c.s.pass(HOUR);
    p.does(&p.c.ann, rename(&p.shop, "Long ago"));
    p.c.s.pass(20 * DAY);
    // it's so long ago that he signs in anew
    p.c.s.user("Ben").send("PUT", &p.c.at("/digests"), Some(w)).ok();
    p.c.s.pass(7 * DAY);
    p.c.s.s.send_digests().unwrap();
    assert_eq!(p.c.mail().len(), 0, "nothing happened since");
}

/// GitHub tells of a tag and of the release that's made of it at the same moment. Neither gets lost, and they're one.
#[test]
fn a_tag_and_its_release_come_at_once() {
    let p = place("review-at-once");
    p.does(&p.c.ann, vec![Command::Put { record: Record::Environment(Environment { id: "live".into(), name: "Live".into(), ..Default::default() }.into()) }]);
    p.c.ann.send("PATCH", &p.c.at(""), Some(json!({ "settings": { "integrations": true } }))).ok();
    let h = p.c.ann.send("POST", &p.at("/release-hooks"), Some(json!({ "name": "Forge", "kind": "github", "pattern": "*", "environment": "Live", "objects": ["Shop"] }))).ok();
    let (id, secret) = (h["id"].as_str().unwrap(), h["secret"].as_str().unwrap());
    let send = |event: &str, v: Value| {
        let body = v.to_string();
        let mut m = <Hmac<sha2::Sha256> as KeyInit>::new_from_slice(secret.as_bytes()).unwrap();
        m.update(body.as_bytes());
        let sign = format!("sha256={}", excalipanel_service::hex(&m.finalize().into_bytes()));
        http("POST", &format!("{}/incoming/{id}", p.c.s.address), &[("x-github-event", event), ("x-hub-signature-256", &sign)], Some(("application/json", body.as_bytes())))
    };
    for i in 0..40 {
        let (tag, commit) = (format!("v{i}"), "6113728f27ae82c7b1a177c8d03f9e96e0adf246");
        let both = std::sync::Barrier::new(2);
        let done = std::thread::scope(|s| {
            let a = s.spawn(|| { both.wait(); send("push", json!({ "ref": format!("refs/tags/{tag}"), "deleted": false, "head_commit": { "id": commit, "timestamp": "2026-12-31T10:00:00Z" }, "pusher": { "name": "ann" } })) });
            let b = s.spawn(|| { both.wait(); send("release", json!({ "action": "published", "release": { "tag_name": tag, "body": "Notes", "draft": false, "author": { "login": "ann" }, "published_at": "2027-01-01T11:00:00Z" } })) });
            [a.join().unwrap(), b.join().unwrap()]
        });
        assert_eq!((done[0].status, done[1].status), (200, 200), "{i}: {} {}", done[0].text, done[1].text);
    }
    let all: Vec<Release> = serde_json::from_value(p.c.ann.get(&p.at("/releases")).ok()["releases"].clone()).unwrap();
    assert!(all.len() == 40 && all.iter().all(|r| r.notes == "Notes" && r.commit.len() == 40), "{all:?}");
}

/// What comes in can be under way, as the app offers and the docs say.
#[test]
fn what_comes_in_can_be_under_way() {
    let p = place("review-under-way");
    p.does(&p.c.ann, vec![Command::Put { record: Record::Environment(Environment { id: "live".into(), name: "Live".into(), ..Default::default() }.into()) }]);
    p.c.ann.send("PATCH", &p.c.at(""), Some(json!({ "settings": { "integrations": true } }))).ok();
    let new = |s: &str| p.c.ann.send("POST", &p.at("/release-hooks"), Some(json!({ "name": s, "kind": "gitlab", "pattern": "*", "status": s, "environment": "Live", "objects": ["Shop"] })));
    let h = new("under-way").ok();
    let body = json!({ "object_kind": "release", "action": "create", "tag": "v1", "released_at": "2027-01-01 11:00:00 UTC" }).to_string();
    assert_eq!(http("POST", &format!("{}/incoming/{}", p.c.s.address, h["id"].as_str().unwrap()), &[("x-gitlab-token", h["secret"].as_str().unwrap())], Some(("application/json", body.as_bytes()))).status, 200);
    let r: Release = serde_json::from_value(p.c.ann.get(&p.at("/releases")).ok()["releases"][0].clone()).unwrap();
    assert_eq!(r.status, ReleaseStatus::UnderWay);
    let path = p.at(&format!("/release-hooks/{}", h["id"].as_str().unwrap()));
    assert_eq!(["live", "under-way", "planned", "failed", "taken-back"].map(|s| p.c.ann.send("PATCH", &path, Some(json!({ "status": s }))).status), [200, 200, 200, 400, 400]);
}

/// The time of a commit that was wrong can be taken out again.
#[test]
fn a_time_of_a_commit_can_be_taken_out() {
    let p = place("review-committed");
    p.does(&p.c.ann, vec![Command::Put { record: Record::Environment(Environment { id: "live".into(), name: "Live".into(), ..Default::default() }.into()) }]);
    p.c.ben.send("POST", &p.at("/releases"), Some(json!({ "id": "r", "version": "1", "objects": ["Shop"], "environment": "Live", "committed": START - HOUR }))).ok();
    let r = p.c.ben.send("PATCH", &p.at("/releases/r"), Some(json!({ "notes": "x" }))).ok();
    assert_eq!(r["committed"].as_i64(), Some(START - HOUR), "what isn't said stays");
    let r = p.c.ben.send("PATCH", &p.at("/releases/r"), Some(json!({ "committed": null }))).ok();
    assert_eq!(r["committed"], Value::Null);
}

/// Work on a proposal is no change of the landscape, so whoever follows all of it isn't told that it was changed.
#[test]
fn a_proposal_changes_no_landscape_yet() {
    let p = place("review-followed");
    p.c.s.s.tell_followers().unwrap();
    p.c.cleo.send("PUT", &p.at("/follows"), Some(json!({ "how": "following" }))).ok();
    p.begin(&p.c.ben, "d", false);
    p.edit(&p.c.ben, "d", rename(&p.shop, "Market"));
    assert_eq!(p.told(&p.c.cleo), []);
    p.ready(&p.c.ben, "d");
    assert_eq!(p.told(&p.c.cleo), [("proposal-ready".to_string(), "Hush".to_string())]);
}

/// A comment that's deleted isn't there any more for whoever was given it as a task either.
#[test]
fn a_deleted_task_is_gone() {
    let p = place("review-deleted-task");
    let on = p.c.ann.open(&p.c.l).id("Business");
    let t = p.c.ben.send("POST", &p.at("/threads"), Some(json!({ "id": "t", "text": "The password is swordfish", "anchor": { "diagram": on, "object": p.shop, "x": 1.0, "y": 0.0 } })));
    assert!(t.status < 300);
    p.fay.send("PATCH", "/me", Some(json!({ "preferences": { "mails": { "tasks": true } } }))).ok();
    p.c.ben.send("PATCH", &p.at("/threads/t"), Some(json!({ "task": { "to": p.fay.id } }))).ok();
    assert_eq!(p.told(&p.fay).len(), 1);
    p.c.ben.send("DELETE", &p.at("/threads/t"), None).ok();
    assert!(!p.fay.get("/inbox?all=1").text.contains("swordfish"));
    p.c.s.pass(10 * 60 * 1000);
    p.c.s.s.mail_tidings().unwrap();
    assert_eq!(p.c.mail().len(), 0);
}

/// Whoever owns something now has to agree, also if it was somebody else's when the proposal was begun.
#[test]
fn owners_are_those_of_now() {
    let p = place("review-owners");
    let (sales, payments) = (p.team("Sales", &p.c.ben), p.team("Payments", &p.fay));
    p.does(&p.c.ann, vec![patch(Kind::Object, &p.shop, json!({ "teams": [sales] }))]);
    p.begin(&p.c.ben, "d", false);
    p.edit(&p.c.ben, "d", rename(&p.shop, "Market"));
    p.does(&p.c.ann, vec![patch(Kind::Object, &p.shop, json!({ "teams": [payments] }))]);
    p.c.ann.send("PUT", &p.at("/rules"), Some(json!({ "onlyProposals": true, "approvals": 0, "owners": true }))).ok();
    p.ready(&p.c.ben, "d");
    let a = p.c.ben.ask(&p.c.l, &p.merging(&p.c.ben, "d"));
    assert!(a.status == 403 && a.text.contains("Payments"), "{} {}", a.status, a.text);
    p.say(&p.fay, "d", "approve").ok();
    p.c.ben.ask(&p.c.l, &p.merging(&p.c.ben, "d")).ok();
}

/// Nobody who left decides, for it or against it.
#[test]
fn who_left_has_no_say() {
    let p = place("review-left");
    p.c.ann.send("PUT", &p.at("/rules"), Some(json!({ "onlyProposals": true, "approvals": 1 }))).ok();
    for (id, verdict) in [("yes", "approve"), ("no", "ask-for-changes")] {
        p.begin(&p.c.ben, id, false);
        p.edit(&p.c.ben, id, rename(&p.shop, id));
        p.ready(&p.c.ben, id);
        p.say(&p.fay, id, verdict).ok();
    }
    assert_eq!((p.standing("yes").state, p.standing("no").state), (ProposalState::Approved, ProposalState::ChangesAsked));
    p.c.ann.send("DELETE", &p.c.at(&format!("/members/{}", p.fay.id)), None).ok();
    assert_eq!((p.standing("yes").state, p.standing("no").state), (ProposalState::Ready, ProposalState::Ready));
    assert!(p.standing("yes").reviews[0].gone && !p.standing("yes").reviews[0].counts);
    assert_eq!(p.c.ben.ask(&p.c.l, &p.merging(&p.c.ben, "yes")).status, 403);
}

/// What somebody's key proposed isn't for them to approve.
#[test]
fn a_key_proposes_for_whoever_made_it() {
    let p = place("review-key");
    p.c.ann.send("PUT", &p.at("/rules"), Some(json!({ "onlyProposals": true, "approvals": 1 }))).ok();
    let k = p.c.ann.program(&p.c.o, "Build", "write", &[&p.c.l]);
    let d = k.send("POST", &format!("/landscapes/{}/drafts", p.c.l), Some(json!({ "name": "From the build" }))).ok()["id"].as_str().unwrap().to_string();
    k.send("PATCH", &format!("/landscapes/{}/objects/{}?draft={d}", p.c.l, p.shop), Some(json!({ "name": "Market" }))).ok();
    k.send("PATCH", &format!("/landscapes/{}/drafts/{d}/review", p.c.l), Some(json!({ "ready": true }))).ok();
    assert!(p.say(&p.c.ann, &d, "approve").status != 200 || p.standing(&d).approvals == 0);
    p.say(&p.fay, &d, "approve").ok();
    assert_eq!(p.standing(&d).state, ProposalState::Approved);
}

/// Merging and asking for changes at the same moment: one of them is first, and the other one is told so.
#[test]
fn a_merge_and_a_review_never_both_work() {
    let p = place("review-race");
    p.c.ann.send("PUT", &p.at("/rules"), Some(json!({ "onlyProposals": true, "approvals": 1 }))).ok();
    for i in 0..30 {
        let id = format!("d{i}");
        p.begin(&p.c.ben, &id, false);
        p.edit(&p.c.ben, &id, rename(&p.shop, &format!("Market {i}")));
        p.ready(&p.c.ben, &id);
        p.say(&p.fay, &id, "approve").ok();
        let (r, revision) = (p.merging(&p.c.ben, &id), p.c.ben.open(&p.c.l).p.drafts.iter().find(|d| d.id == id).unwrap().revision);
        let both = std::sync::Barrier::new(2);
        let (merged, asked) = std::thread::scope(|s| {
            let a = s.spawn(|| { both.wait(); p.c.ben.ask(&p.c.l, &r).status });
            let b = s.spawn(|| { both.wait(); p.fay.send("POST", &p.at(&format!("/proposals/{id}/reviews")), Some(json!({ "id": new_id(), "verdict": "ask-for-changes", "text": "Wait", "revision": revision }))).status });
            (a.join().unwrap(), b.join().unwrap())
        });
        assert!(merged == 200 && asked == 409 || merged == 403 && asked == 200, "{i}: {merged} {asked}");
        assert_eq!(p.standing(&id).state, if merged == 200 { ProposalState::Merged } else { ProposalState::ChangesAsked });
        let kept: String = p.c.s.s.store.db().query_row("SELECT state FROM proposals WHERE draft = ?", [&id], |r| r.get(0)).unwrap();
        assert_eq!(kept, if merged == 200 { "merged" } else { "changes-asked" });
    }
}

/// A server that's brought up to date finds out who made its proposals, with either kind of database.
#[test]
fn makers_are_found_wherever_the_data_is() {
    let mut c = company("review-makers");
    let shop = c.ann.open(&c.l).id("Shop");
    c.ben.open(&c.l).ask(Deed::NewDraft { id: Some("d".into()), name: "Plan".into(), description: String::new() }).ok();
    c.ann.open(&c.l).ask(Deed::Change { draft: Some("d".into()), label: "x".into(), commands: rename(&shop, "Market") }).ok();
    {
        let db = c.s.s.store.db();
        for t in ["proposals", "proposal_makers"] {
            db.execute(&format!("DELETE FROM {t}"), []).unwrap();
        }
        db.execute("DELETE FROM about WHERE key = 'proposal-makers'", []).unwrap();
    }
    let was = c.s.data.clone();
    // it lets go of its data by serving something else
    c.s.serve(Service::open(Config { data: folder("review-makers-else"), database: None, ..c.s.s.config.clone() }, Arc::new(|| START)).unwrap());
    let free = |_| excalipanel_service::crypt::alone(&was).is_ok() || { std::thread::sleep(std::time::Duration::from_millis(20)); false };
    assert!((0..200).any(free), "it's let go of");
    let s = Service::open(Config { database: database(&was), ..Config::at(was.clone(), "http://localhost:1") }, Arc::new(|| START)).unwrap();
    let (_, all) = s.standings(&c.l, &c.ann.id).unwrap();
    let mut makers = all[0].makers.clone();
    makers.sort();
    let mut wanted = vec![c.ann.id.clone(), c.ben.id.clone()];
    wanted.sort();
    assert_eq!(makers, wanted);
}

/// A version in a mail leads nowhere, and is read as it's written.
#[test]
fn a_version_in_a_mail_is_what_it_looks_like() {
    use excalipanel_service::mail::version;
    assert_eq!((version("v2.1.0-rc.1"), version("evil.com/x"), version("evil.\u{200b}com"), version("1.0\u{202e}moc")), ("v2.1.0-rc.1".into(), "evil·com x".into(), "evil·com".into(), "1.0moc".into()));
}
