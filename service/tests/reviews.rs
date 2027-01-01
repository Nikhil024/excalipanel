//! Reviews of proposals (A09): their states, who can say what, when an approval doesn't count any more, what a landscape asks for before it's changed, and
//! proposals that only their maker sees.

mod support;
use excalidraw_rs::architecture::review::{ProposalState, Rules, Standing};
use excalidraw_rs::architecture::shared::{Choice, Deed};
use excalidraw_rs::architecture::*;
use excalidraw_rs::model::new_id;
use excalipanel_service::keys::{Level, NewKey};
use serde_json::{Value, json};
use std::sync::Arc;
use support::company::*;
use support::*;

/// Ann is an admin, Ben, Fay and Gus edit, Cleo looks.
struct Place {
    c: Company,
    fay: User,
    gus: User,
    shop: Id,
}

fn place(name: &str) -> Place {
    let c = company(name);
    let [fay, gus] = ["Fay", "Gus"].map(|n| c.s.user(n));
    c.s.join(&c.o, &fay, "editor", "edit");
    c.s.join(&c.o, &gus, "editor", "edit");
    let shop = c.ann.open(&c.l).id("Shop");
    Place { c, fay, gus, shop }
}

impl Place {
    fn at(&self, p: &str) -> String {
        format!("/landscapes/{}{p}", self.c.l)
    }
    /// Somebody proposes another name for the shop.
    fn propose(&self, u: &User, id: &str, name: &str) {
        u.open(&self.c.l).ask(Deed::NewDraft { id: Some(id.into()), name: format!("Call it {name}"), description: String::new() }).ok();
        self.edit(u, id, name);
    }
    fn edit(&self, u: &User, id: &str, name: &str) {
        let a = u.open(&self.c.l).ask(Deed::Change { draft: Some(id.into()), label: "Rename".into(), commands: rename(&self.shop, name) });
        assert_eq!(a.status, 200, "{}", a.text);
    }
    fn standing(&self, u: &User, id: &str) -> Standing {
        let v = u.get(&self.at("/proposals")).ok();
        serde_json::from_value(v["proposals"].as_array().unwrap().iter().find(|p| p["draft"] == id).unwrap_or_else(|| panic!("no {id}")).clone()).unwrap()
    }
    fn state(&self, id: &str) -> ProposalState {
        self.standing(&self.c.cleo, id).state
    }
    fn revision(&self, id: &str) -> u64 {
        self.c.ann.open(&self.c.l).p.drafts.iter().find(|d| d.id == id).unwrap().revision
    }
    fn ready(&self, u: &User, id: &str, ready: bool) -> Answer {
        u.send("PATCH", &self.at(&format!("/proposals/{id}")), Some(json!({ "ready": ready })))
    }
    fn say(&self, u: &User, id: &str, verdict: &str, text: &str) -> Answer {
        u.send("POST", &self.at(&format!("/proposals/{id}/reviews")), Some(json!({ "id": new_id(), "verdict": verdict, "text": text, "revision": self.revision(id) })))
    }
    fn rules(&self, u: &User, v: Value) -> Answer {
        u.send("PUT", &self.at("/rules"), Some(v))
    }
    fn merge(&self, u: &User, id: &str, reason: Option<&str>) -> Answer {
        let x = u.open(&self.c.l);
        let d = x.p.drafts.iter().find(|d| d.id == id).unwrap();
        // if both changed the same, it's as proposed
        let choices = excalidraw_rs::architecture::merge::merge(d, &x.p.model, &Default::default()).conflicts.into_iter().map(|c| Choice { kind: c.at.kind, id: c.at.id, field: c.at.field, draft: true }).collect();
        let deed = Deed::Merge { id: None, draft: id.into(), choices, reviewed: (x.p.revision, d.revision) };
        self.does(u, &x, deed, reason)
    }
    fn does(&self, u: &User, x: &Copy, deed: Deed, reason: Option<&str>) -> Answer {
        let more = reason.map(|r| format!("?reason={}", r.replace(' ', "%20"))).unwrap_or_default();
        u.send("POST", &self.at(&format!("/requests{more}")), Some(serde_json::to_value(x.request(deed)).unwrap()))
    }
    fn inbox(&self, u: &User) -> Vec<(String, String)> {
        let v = u.get("/inbox?all=1").ok();
        v.as_array().unwrap().iter().map(|n| (n["kind"].as_str().unwrap().to_string(), n["by"].as_str().unwrap().to_string())).collect()
    }
}

#[test]
fn a_proposal_is_reviewed() {
    use ProposalState::*;
    let p = place("reviews");
    p.propose(&p.c.ben, "d", "Market");
    assert_eq!(p.state("d"), Working);
    // nobody approves what isn't ready
    assert_eq!(p.say(&p.fay, "d", "approve", "").status, 409);
    assert_eq!(p.c.each("PATCH", &p.at("/proposals/d"), Some(json!({ "ready": true }))), [200, 200, 403, 404]);
    assert_eq!(p.state("d"), Ready);
    // Fay is asked. Who only looks, a stranger, or who made it can't be
    let ask = |u: &User, whom: &User, m: &str| u.send(m, &p.at(&format!("/proposals/d/reviewers/{}", whom.id)), None).status;
    assert_eq!((ask(&p.c.ben, &p.fay, "PUT"), ask(&p.c.ben, &p.c.cleo, "PUT"), ask(&p.c.ben, &p.c.dan, "PUT"), ask(&p.c.ben, &p.c.ben, "PUT"), ask(&p.c.cleo, &p.gus, "PUT")), (200, 400, 400, 400, 403));
    assert_eq!(p.inbox(&p.fay), [("review-asked".to_string(), "Ben".to_string())]);
    // she wants something else first
    assert_eq!(p.say(&p.fay, "d", "ask-for-changes", "").status, 400, "she has to say what");
    p.say(&p.fay, "d", "ask-for-changes", "Bazaar is nicer").ok();
    let s = p.standing(&p.c.ben, "d");
    assert_eq!((s.state, s.asked[0].answered, s.reviews[0].text.as_str(), s.reviews[0].counts), (ChangesAsked, true, "Bazaar is nicer", true));
    assert_eq!(p.inbox(&p.c.ben)[0], ("review-changes".to_string(), "Fay".to_string()));
    // what was said is about how it was then
    p.edit(&p.c.ben, "d", "Bazaar");
    let s = p.standing(&p.c.ben, "d");
    assert_eq!((s.state, s.asked[0].answered, s.reviews[0].counts), (Ready, false, false));
    // nobody approves their own, also if they only did a bit of it
    assert_eq!(p.say(&p.c.ben, "d", "approve", "").status, 403);
    p.edit(&p.gus, "d", "Bazaar!");
    assert_eq!(p.say(&p.gus, "d", "approve", "").status, 403);
    // but they can say something
    p.say(&p.gus, "d", "comment", "With a !").ok();
    assert_eq!(p.state("d"), Ready);
    p.say(&p.fay, "d", "approve", "").ok();
    assert_eq!(p.state("d"), Approved);
    // an approval no longer counts once the proposal changes
    p.edit(&p.c.ben, "d", "Bazaar");
    let s = p.standing(&p.c.ben, "d");
    assert_eq!((s.state, s.approvals, s.reviews.last().unwrap().counts), (Ready, 0, false));
    // and nobody approves what they didn't see
    let old = json!({ "id": new_id(), "verdict": "approve", "revision": p.revision("d") - 1 });
    assert_eq!(p.fay.send("POST", &p.at("/proposals/d/reviews"), Some(old)).status, 409);
    p.say(&p.fay, "d", "approve", "Fine now").ok();
    // changing one's mind counts
    p.say(&p.fay, "d", "ask-for-changes", "Wait").ok();
    assert_eq!(p.state("d"), ChangesAsked);
    p.say(&p.fay, "d", "approve", "").ok();
    assert_eq!(p.state("d"), Approved);
    // worked on again, closed, open again, and merged
    p.ready(&p.c.ben, "d", false).ok();
    assert_eq!(p.state("d"), Working);
    p.c.ben.open(&p.c.l).ask(Deed::ArchiveDraft { draft: "d".into(), archived: true }).ok();
    assert_eq!(p.state("d"), Closed);
    assert_eq!((p.ready(&p.c.ben, "d", true).status, p.say(&p.fay, "d", "comment", "Too bad").status), (409, 409));
    p.c.ben.open(&p.c.l).ask(Deed::ArchiveDraft { draft: "d".into(), archived: false }).ok();
    let s = p.standing(&p.c.ben, "d");
    assert_eq!((s.state, s.again), (Working, Some(START)));
    p.merge(&p.fay, "d", None).ok();
    assert_eq!(p.state("d"), Merged);
    assert!(p.inbox(&p.c.ben).contains(&("proposal-merged".into(), "Fay".into())));
    // once it's deleted nothing of it is left
    p.c.ben.open(&p.c.l).ask(Deed::DeleteDraft { draft: "d".into() }).ok();
    for table in ["proposals", "proposal_makers", "reviewers", "reviews"] {
        assert_eq!(p.c.s.s.store.db().query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get::<_, i64>(0)).unwrap(), 0, "{table}");
    }
    // for others there's nothing at all
    for (m, path) in [("GET", "/proposals"), ("PATCH", "/proposals/d"), ("POST", "/proposals/d/reviews"), ("PUT", "/rules")] {
        assert!(matches!(p.c.dan.send(m, &p.at(path), Some(json!({ "ready": true, "id": "x", "revision": 0 }))).status, 404 | 422), "{m} {path}");
    }
}

/// Nothing goes in without a proposal, and nobody gets around that: people, keys, imports, assistants, or going back.
#[test]
fn a_landscape_is_only_changed_by_proposals() {
    let p = place("reviews-only");
    p.c.ann.open(&p.c.l).ask(Deed::KeepVersion { id: Some("v".into()), name: "First".into(), notes: String::new() }).ok();
    p.c.ann.open(&p.c.l).does(rename(&p.shop, "Store")).ok();
    let v = json!({ "onlyProposals": true, "approvals": 2 });
    assert_eq!([&p.c.ben, &p.c.cleo, &p.c.dan, &p.c.ann].map(|u| p.rules(u, v.clone()).status), [403, 403, 404, 200]);
    assert_eq!(p.rules(&p.c.ann, json!({ "onlyProposals": true, "approvals": 6 })).status, 400);
    // as it is it can't be changed any more, by nobody
    let x = p.c.ben.open(&p.c.l);
    let a = x.does(rename(&p.shop, "Ben's"));
    assert!(a.status == 403 && a.text.contains("only changed by proposals"), "{}", a.text);
    let a = p.c.ann.open(&p.c.l).does(rename(&p.shop, "Ann's"));
    assert!(a.status == 403 && a.text.contains("if you say why"), "{}", a.text);
    let k = p.c.ann.program(&p.c.o, "Admin", "admin", &[]);
    let l = |x: &str| format!("/landscapes/{}{x}", p.c.l);
    assert_eq!(k.send("PATCH", &l(&format!("/objects/{}", p.shop)), Some(json!({ "name": "The key's" }))).status, 403);
    assert_eq!(k.send("DELETE", &l(&format!("/objects/{}", p.shop)), None).status, 403);
    assert_eq!(k.send("POST", &l("/objects"), Some(json!({ "name": "New", "kind": "system", "parent": x.p.model.domains.values().next().unwrap().root }))).status, 403);
    assert_eq!(k.send("POST", &l("/reverts"), Some(json!({ "version": "v", "reason": "Because" }))).status, 403);
    assert_eq!(k.with("PATCH", &l(&format!("/objects/{}?reason=because", p.shop)), Some(json!({ "name": "The key's" })), &[]).status, 400);
    // what's no change of the model is still fine
    p.c.ben.open(&p.c.l).ask(Deed::KeepVersion { id: None, name: "Second".into(), notes: String::new() }).ok();
    assert_eq!(k.get(&l("/review-rules")).ok(), json!({ "onlyProposals": true, "approvals": 2, "owners": false }));
    // a proposal needs two others
    p.propose(&p.c.ben, "d", "Market");
    p.merge(&p.c.ben, "d", None);
    let held = |u: &User| {
        let a = p.merge(u, "d", None);
        assert_eq!(a.status, 403, "{}", a.text);
        a.text
    };
    assert!(held(&p.c.ben).contains("isn't ready"));
    p.ready(&p.c.ben, "d", true).ok();
    assert!(held(&p.c.ben).contains("2 more approvals"));
    p.say(&p.fay, "d", "approve", "").ok();
    // the same twice is still one, and what a program says is shown and doesn't count
    p.say(&p.fay, "d", "approve", "Really").ok();
    let r = k.send("POST", &l("/drafts/d/reviews"), Some(json!({ "verdict": "approve", "revision": p.revision("d") }))).ok();
    assert_eq!((r["counts"].as_bool(), r["program"].as_bool()), (Some(false), Some(true)));
    assert!(held(&p.fay).contains("1 more approval."));
    p.say(&p.gus, "d", "ask-for-changes", "No").ok();
    assert!(held(&p.fay).contains("asked for changes"));
    p.say(&p.gus, "d", "approve", "Well").ok();
    p.merge(&p.c.ben, "d", None).ok();
    assert_eq!(p.c.ann.open(&p.c.l).p.model.objects[&p.shop].name, "Market");
    // an admin gets around it with a reason, which is in the log. Others don't, whatever they say
    let x = p.c.ben.open(&p.c.l);
    let deed = |n: &str| Deed::Change { draft: None, label: "Rename".into(), commands: rename(&p.shop, n) };
    assert_eq!(p.does(&p.c.ben, &x, deed("Ben's"), Some("I want to")).status, 403);
    assert_eq!(p.does(&p.c.ann, &p.c.ann.open(&p.c.l), deed("Ann's"), Some("  ")).status, 403);
    p.does(&p.c.ann, &p.c.ann.open(&p.c.l), deed("Ann's"), Some("It has to be right by noon")).ok();
    let log = p.c.ann.get(&p.c.at("/audit?action=landscape.changed-around-rules")).ok();
    let e = &log["entries"][0];
    assert_eq!((&e["actor"]["name"], &e["details"]["reason"], &e["outcome"]), (&json!("Ann"), &json!("It has to be right by noon"), &json!("done")), "{log}");
    assert_eq!(log["entries"].as_array().unwrap().len(), 1);
    assert!(p.c.ann.get(&p.c.at("/audit?action=landscape.rules-changed")).ok()["entries"].as_array().unwrap().iter().any(|e| e["details"]["rules"]["approvals"] == 2));
    // without the rule it's as before
    p.rules(&p.c.ann, json!({ "onlyProposals": false, "approvals": 3 })).ok();
    p.c.ben.open(&p.c.l).does(rename(&p.shop, "Ben's")).ok();
    assert_eq!(k.get(&l("/review-rules")).ok()["approvals"], 0);
}

/// Assistants, and what people let them do, have the same rules.
#[test]
fn assistants_have_the_same_rules() {
    let p = place("reviews-assistants");
    p.c.ann.send("PATCH", &p.c.at(""), Some(json!({ "settings": { "assistants": "write" } }))).ok();
    let (id, key) = p.c.s.s.add_assistant(&p.c.o, &p.c.ben.id, &NewKey { name: "Helper".into(), level: Level::Write, landscapes: None, days: None }).unwrap();
    let ai = Program { id, key, address: p.c.s.address.clone() };
    let l = |x: &str| format!("/landscapes/{}{x}", p.c.l);
    p.rules(&p.c.ann, json!({ "onlyProposals": true, "approvals": 1 })).ok();
    assert_eq!(ai.send("PATCH", &l(&format!("/objects/{}", p.shop)), Some(json!({ "name": "The AI's" }))).status, 403);
    // what Ben's assistant makes is Ben's, so he can't approve it, and his assistant can't approve his
    ai.send("POST", &l("/drafts"), Some(json!({ "id": "a", "name": "By the AI" }))).ok();
    ai.send("PATCH", &l(&format!("/objects/{}?draft=a", p.shop)), Some(json!({ "name": "The AI's" }))).ok();
    assert_eq!(p.standing(&p.c.ann, "a").makers, std::slice::from_ref(&p.c.ben.id));
    p.ready(&p.c.ben, "a", true).ok();
    assert_eq!(p.say(&p.c.ben, "a", "approve", "").status, 403);
    p.propose(&p.c.ben, "b", "Market");
    p.ready(&p.c.ben, "b", true).ok();
    assert_eq!(ai.send("POST", &l("/drafts/b/reviews"), Some(json!({ "verdict": "approve", "revision": p.revision("b") }))).status, 403);
    // that of somebody else says something, but only people approve
    p.propose(&p.fay, "c", "Bazaar");
    p.ready(&p.fay, "c", true).ok();
    assert_eq!(ai.send("POST", &l("/drafts/c/reviews"), Some(json!({ "verdict": "approve", "revision": p.revision("c") }))).ok()["counts"], false);
    assert_eq!(p.merge(&p.fay, "c", None).status, 403);
    p.say(&p.c.ben, "c", "approve", "").ok();
    p.merge(&p.fay, "c", None).ok();
}

/// The teams that own what's changed have to agree, if that's wanted.
#[test]
fn owners_have_to_agree() {
    let p = place("reviews-owners");
    let team = |name: &str, u: Option<&User>| -> Id {
        let id: Id = p.c.ann.send("POST", &p.c.at("/teams"), Some(json!({ "name": name }))).ok()["id"].as_str().unwrap().into();
        if let Some(u) = u {
            p.c.ann.send("PUT", &p.c.at(&format!("/teams/{id}/members/{}", u.id)), Some(json!({}))).ok();
        }
        let t = Team { id: id.clone(), name: name.into(), ..Default::default() };
        p.c.ann.open(&p.c.l).does(vec![Command::Put { record: Record::Team(Arc::new(t)) }]);
        id
    };
    let (sales, empty) = (team("Sales", Some(&p.gus)), team("Nobody", None));
    p.c.ann.open(&p.c.l).does(vec![patch(Kind::Object, &p.shop, json!({ "teams": [sales, empty] }))]).ok();
    p.rules(&p.c.ann, json!({ "onlyProposals": true, "approvals": 1, "owners": true })).ok();
    p.propose(&p.c.ben, "d", "Market");
    p.ready(&p.c.ben, "d", true).ok();
    p.say(&p.fay, "d", "approve", "").ok();
    // a team with nobody in it can't say anything, so nobody waits for that
    let s = p.standing(&p.c.ben, "d");
    assert_eq!((s.state, s.owners.len(), s.owners[0].fine), (ProposalState::Ready, 1, false));
    let a = p.merge(&p.c.ben, "d", None);
    assert!(a.status == 403 && a.text.contains("Sales"), "{}", a.text);
    p.say(&p.gus, "d", "approve", "").ok();
    assert_eq!(p.state("d"), ProposalState::Approved);
    p.merge(&p.c.ben, "d", None).ok();
    // what one of them proposes they agree to already
    p.propose(&p.gus, "e", "Bazaar");
    p.ready(&p.gus, "e", true).ok();
    p.say(&p.fay, "e", "approve", "").ok();
    p.merge(&p.gus, "e", None).ok();
}

/// A proposal that only its maker sees isn't there for anybody else, wherever they look.
#[test]
fn nobody_sees_a_private_proposal() {
    let p = place("reviews-private");
    let (fay, before) = (p.fay.listen(&p.c.l, 0), p.fay.open(&p.c.l));
    assert_eq!(before.seq, 0);
    assert_eq!(p.c.cleo.open(&p.c.l).ask(Deed::NewPrivateDraft { id: None, name: "x".into(), description: String::new() }).status, 403);
    p.c.ben.open(&p.c.l).ask(Deed::NewPrivateDraft { id: Some("secret".into()), name: "Hush hush".into(), description: "Quiet".into() }).ok();
    p.edit(&p.c.ben, "secret", "Classified");
    let mine = p.c.ben.open(&p.c.l);
    assert_eq!(mine.p.drafts[0].model.objects[&p.shop].name, "Classified");
    assert!(p.standing(&p.c.ben, "secret").private);
    let k = p.c.ann.program(&p.c.o, "Admin", "admin", &[]);
    let quiet = |s: &str, at: &str| assert!(!["Hush", "Classified", "Quiet"].iter().any(|w| s.contains(w)), "{at}: {s}");
    let everywhere = || {
        for u in [&p.c.ann, &p.fay, &p.c.cleo] {
            for path in ["/project", "/proposals", "/export", "/file", "/threads", "/follows"] {
                quiet(&u.get(&p.at(path)).text, path);
            }
            quiet(&u.get("/inbox?all=1").text, "inbox");
            quiet(&u.get(&p.c.at("/search?q=hush")).text, "search");
            quiet(&u.get(&p.c.at("/history")).text, "history");
        }
        for path in ["/drafts", "/changes", "/objects", "/versions"] {
            quiet(&k.get(&format!("/landscapes/{}{path}", p.c.l)).text, path);
        }
        quiet(&p.c.ann.get(&p.c.at("/audit")).text, "audit");
    };
    everywhere();
    // it can't be reached by its id either
    for u in [&p.c.ann, &p.fay] {
        let x = u.open(&p.c.l);
        for d in [
            Deed::Change { draft: Some("secret".into()), label: "x".into(), commands: rename(&p.shop, "Mine") }, Deed::DescribeDraft { draft: "secret".into(), name: "x".into(), description: String::new() }, Deed::ShowDraft { draft: "secret".into() },
            Deed::DeleteDraft { draft: "secret".into() }, Deed::ArchiveDraft { draft: "secret".into(), archived: true }, Deed::Merge { id: None, draft: "secret".into(), choices: vec![], reviewed: (0, 1) },
        ] {
            assert_eq!(x.ask(d).status, 422, "as if it wasn't there");
        }
        assert_eq!((p.ready(u, "secret", true).status, u.get(&p.at("/export?draft=secret")).status), (404, 404));
        let d = x.p.model.diagrams.keys().next().unwrap();
        assert_eq!(u.send("POST", &p.at("/threads"), Some(json!({ "id": new_id(), "text": "?", "anchor": { "diagram": d, "draft": "secret", "x": 0.0, "y": 0.0 } }))).status, 409);
    }
    assert_eq!((k.get(&format!("/landscapes/{}/drafts/secret", p.c.l)).status, k.get(&format!("/landscapes/{}/objects?draft=secret", p.c.l)).status, k.get(&format!("/landscapes/{}/drafts/secret/review", p.c.l)).status), (404, 404, 404));
    // whoever listens is told that there was a change, and nothing of what it was
    let mut theirs = before;
    for _ in 0..2 {
        let v = fay.wait("change");
        quiet(&v.to_string(), "event");
        theirs.take(&v);
    }
    // the same if they come back later
    let again = p.gus.listen(&p.c.l, 0);
    for _ in 0..2 {
        quiet(&again.wait("change").to_string(), "missed");
    }
    // with others beside it their own work goes on
    let v = theirs.does(rename(&p.shop, "Shop 2")).ok();
    theirs.take(&v);
    assert_eq!(theirs.seq, 3);
    fay.wait("change");
    // once it's shown they get all of it, as they never heard of it
    p.ready(&p.c.ben, "secret", true).ok();
    fay.wait("behind");
    let x = p.fay.open(&p.c.l);
    assert_eq!((x.p.drafts[0].name.as_str(), x.p.drafts[0].model.objects[&p.shop].name.as_str()), ("Hush hush", "Classified"));
    assert_eq!(p.state("secret"), ProposalState::Ready);
    // and so does whoever has a copy from before
    let missed = p.gus.listen(&p.c.l, 2);
    missed.wait("behind");
    // from then on it's a proposal like any other
    let from = x.seq;
    let on = p.fay.listen(&p.c.l, from);
    p.edit(&p.c.ben, "secret", "Not any more");
    let mut x = x;
    x.take(&on.wait("change"));
    assert_eq!(x.p.drafts[0].model.objects[&p.shop].name, "Not any more");
    // what's private when it's merged is shown by that
    p.c.ben.open(&p.c.l).ask(Deed::NewPrivateDraft { id: Some("two".into()), name: "Another".into(), description: String::new() }).ok();
    p.merge(&p.c.ben, "two", None).ok();
    assert_eq!(p.state("two"), ProposalState::Merged);
    // a private one that's deleted leaves nothing
    p.c.ben.open(&p.c.l).ask(Deed::NewPrivateDraft { id: Some("three".into()), name: "Classified three".into(), description: String::new() }).ok();
    p.c.ben.open(&p.c.l).ask(Deed::DeleteDraft { draft: "three".into() }).ok();
    quiet(&p.fay.get(&p.at("/project")).text.replace("Classified", "").replace("Hush hush", "").replace("Quiet", ""), "after");
    assert!(!p.fay.get(&p.at("/project")).text.contains("Classified three"));
}

/// Proposals that there were before the server knew who made them are found out about once.
#[test]
fn makers_of_older_proposals_are_found() {
    let p = place("reviews-older");
    p.propose(&p.c.ben, "d", "Market");
    p.edit(&p.gus, "d", "Bazaar");
    {
        let db = p.c.s.s.store.db();
        for t in ["proposals", "proposal_makers"] {
            db.execute(&format!("DELETE FROM {t}"), []).unwrap();
        }
        db.execute("DELETE FROM about WHERE key = 'proposal-makers'", []).unwrap();
    }
    let mut p = p;
    let data = p.c.s.data.clone();
    if p.c.s.s.config.database.is_some() {
        // the same one can't be opened twice, and with a file it's the same code
        return;
    }
    p.c.s.go_on_with(data);
    let s = p.standing(&p.c.ann, "d");
    let mut is = s.makers.clone();
    is.sort();
    let mut wanted = [p.c.ben.id.clone(), p.gus.id.clone()];
    wanted.sort();
    assert_eq!(is, wanted);
    // where not even that's known, it's by their names
    p.c.s.s.store.db().execute("DELETE FROM proposal_makers", []).unwrap();
    assert!(p.standing(&p.c.ann, "d").makers.contains(&p.c.ben.id));
    let _ = Rules::default();
}

/// Programs read all of this, and webhooks tell of it.
#[test]
fn programs_follow_reviews() {
    let p = place("reviews-programs");
    let k = p.c.ann.program(&p.c.o, "Bot", "write", &[]);
    let q = "INSERT INTO hooks (id, organization, name, url, events, everywhere, active, salt, print, made_by, created) VALUES ('h', ?, 'H', 'https://hooks.example.com/', '[\"proposal\",\"review.created\"]', 1, 1, '', '', ?, ?)";
    p.c.s.s.store.db().execute(q, (&p.c.o, &p.c.ann.id, START)).unwrap();
    let l = |x: &str| format!("/landscapes/{}{x}", p.c.l);
    p.propose(&p.c.ben, "d", "Market");
    let s = k.send("PATCH", &l("/drafts/d/review"), Some(json!({ "ready": true, "ask": [p.fay.id] }))).ok();
    assert_eq!((s["state"].as_str(), s["asked"][0]["name"].as_str()), (Some("ready"), Some("Fay")));
    p.say(&p.fay, "d", "approve", "Good").ok();
    assert_eq!(k.get(&l("/drafts/d/review")).ok()["state"], "approved");
    let all = k.get(&l("/drafts/d/reviews")).ok();
    assert_eq!((all["items"][0]["text"].as_str(), all["items"][0]["verdict"].as_str()), (Some("Good"), Some("approve")));
    p.merge(&p.c.ben, "d", None).ok();
    p.c.ben.open(&p.c.l).ask(Deed::DeleteDraft { draft: "d".into() }).ok();
    let told: Vec<(String, Value)> = p.c.s.s.store.db().prepare("SELECT type, body FROM deliveries ORDER BY n").unwrap().query_map([], |r| Ok((r.get(0)?, serde_json::from_str(&r.get::<_, String>(1)?).unwrap()))).unwrap().map(Result::unwrap).collect();
    let told: Vec<(&str, Option<&str>)> = told.iter().map(|x| (x.0.as_str(), x.1["data"]["record"]["state"].as_str())).collect();
    assert_eq!(told, [
        ("proposal.created", Some("working")), ("proposal.changed", Some("ready")), ("review.created", None), ("proposal.changed", Some("approved")), ("proposal.changed", Some("merged")), ("proposal.deleted", Some("merged")),
    ]);
    let r = p.c.ann.program(&p.c.o, "Reader", "read", &[]);
    assert_eq!((r.get(&l("/review-rules")).status, r.send("PATCH", &l("/drafts/d/review"), Some(json!({}))).status, r.send("POST", &l("/drafts/d/reviews"), Some(json!({}))).status), (200, 403, 403));
}
