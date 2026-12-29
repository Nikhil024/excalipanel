//! What a review of the API for programs and of assistants found, each with what shows that it's mended.

mod support;
use base64::Engine;
use serde_json::{Value, json};
use sha2::Digest;
use std::io::{Read, Write};
use std::sync::Barrier;
use support::*;

const VERIFIER: &str = "a-verifier-that-nobody-else-knows-and-that-is-long-enough";
const BACK: &str = "http://127.0.0.1:43111/callback";

struct Place {
    s: Server,
    ann: User,
    ben: User,
    o: String,
    l: String,
}

fn place(name: &str) -> Place {
    let s = Server::start(name);
    let (ann, ben) = (s.user("Ann"), s.user("Ben"));
    let o = ann.organization("Acme");
    let l = ann.landscape(&o);
    s.join(&o, &ben, "editor", "edit");
    ann.send("PATCH", &format!("/organizations/{o}"), Some(json!({ "settings": { "assistants": "write" } }))).ok();
    Place { ann, ben, o: o.to_string(), l: l.to_string(), s }
}

impl Place {
    fn shop(&self) -> String {
        support::id(&self.ann.open(&self.l).p.model, "Shop").to_string()
    }
    fn caption(&self) -> String {
        self.ann.open(&self.l).p.model.objects[self.shop().as_str()].caption.clone()
    }
    fn at(&self, p: &str) -> String {
        format!("/landscapes/{}{p}", self.l)
    }
}

fn revision(a: &Answer) -> String {
    a.header("revision").unwrap().to_string()
}

// ------------------------------------------------------------------------------ assistants

struct Assistant {
    address: String,
    client: String,
    token: String,
    next: String,
}

fn form(address: &str, fields: &[(&str, &str)]) -> Answer {
    let body = serde_urlencoded::to_string(fields).unwrap();
    http("POST", &format!("{address}/oauth/token"), &[], Some(("application/x-www-form-urlencoded", body.as_bytes())))
}

fn register(address: &str, from: Option<&str>) -> Answer {
    let b = json!({ "client_name": "Claude", "redirect_uris": [BACK] }).to_string();
    let h: Vec<(&str, &str)> = from.map(|f| ("x-forwarded-for", f)).into_iter().collect();
    http("POST", &format!("{address}/oauth/register"), &h, Some(("application/json", b.as_bytes())))
}

fn yes(u: &User, client: &str, o: &str, write: bool, days: Option<u32>) -> Answer {
    let challenge = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sha2::Sha256::digest(VERIFIER.as_bytes()));
    u.send("POST", "/assistants", Some(json!({ "client": client, "back": BACK, "challenge": challenge, "organization": o, "landscapes": null, "write": write, "days": days })))
}

impl Assistant {
    fn let_in(u: &User, o: &str, write: bool, days: Option<u32>) -> Assistant {
        let client = register(&u.address, None).ok()["client_id"].as_str().unwrap().to_string();
        let code = yes(u, &client, o, write, days).ok()["code"].as_str().unwrap().to_string();
        let t = form(&u.address, &[("grant_type", "authorization_code"), ("client_id", &client), ("code", &code), ("redirect_uri", BACK), ("code_verifier", VERIFIER)]).ok();
        Assistant { address: u.address.clone(), client, token: t["access_token"].as_str().unwrap().into(), next: t["refresh_token"].as_str().unwrap().into() }
    }

    /// The same with a key of the organization.
    fn with_key(k: &Program) -> Assistant {
        Assistant { address: k.address.clone(), client: String::new(), token: k.key.clone(), next: String::new() }
    }

    fn refresh(&mut self) -> Answer {
        let a = form(&self.address, &[("grant_type", "refresh_token"), ("client_id", &self.client), ("refresh_token", &self.next)]);
        if a.status == 200 {
            (self.token, self.next) = (a.json["access_token"].as_str().unwrap().into(), a.json["refresh_token"].as_str().unwrap().into());
        }
        a
    }

    fn tool(&self, name: &str, args: Value) -> Result<Value, String> {
        let auth = format!("Bearer {}", self.token);
        let body = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": name, "arguments": args } }).to_string();
        let a = http("POST", &format!("{}/mcp", self.address), &[("authorization", &auth)], Some(("application/json", body.as_bytes())));
        if a.status != 200 || !a.json["error"].is_null() {
            return Err(a.text);
        }
        let text = a.json["result"]["content"][0]["text"].as_str().unwrap().to_string();
        if a.json["result"]["isError"] == true { Err(text) } else { Ok(serde_json::from_str(&text).unwrap()) }
    }

    fn landscapes(&self) -> usize {
        self.tool("list_projects", json!({})).map_or(0, |v| v["projects"].as_array().unwrap().len())
    }
}

/// What was looked at in a proposal is confirmed for the proposal, and not for how things are now.
#[test]
fn a_preview_of_a_proposal_confirms_nothing_else() {
    let p = place("r4a-confirm");
    let w = Assistant::let_in(&p.ben, &p.o, true, None);
    let shop = p.shop();
    let d = w.tool("start_proposal", json!({ "project": p.l, "name": "Without the shop" })).unwrap()["proposal"].clone();
    let v = w.tool("delete_from_model", json!({ "project": p.l, "proposal": d, "kind": "object", "ids": [shop], "flow_steps": "remove" })).unwrap();
    assert_eq!(v["done"], false);
    // the same words without the proposal, which nobody was told the effects of
    let a = w.tool("delete_from_model", json!({ "project": p.l, "kind": "object", "ids": [shop], "flow_steps": "remove", "confirm": v["confirm"] }));
    assert!(p.ann.open(&p.l).p.model.objects.contains_key(shop.as_str()), "the shop is gone from how things are now: {a:?}");
}

/// A tool says which arguments it has, and of which kind. With another one something else is done than what was meant.
#[test]
fn a_proposal_that_is_not_understood_does_not_change_how_things_are() {
    let p = place("r4a-proposal");
    let w = Assistant::let_in(&p.ben, &p.o, true, None);
    let (shop, before) = (p.shop(), p.caption());
    let d = w.tool("start_proposal", json!({ "project": p.l, "name": "Other words" })).unwrap()["proposal"].clone();
    let mut wrong = vec![];
    for (what, more) in [("a list", json!({ "proposal": [d] })), ("another name", json!({ "proposal_id": d })), ("a preview in quotes", json!({ "preview": "true" }))] {
        let mut args = json!({ "project": p.l, "changes": [{ "action": "update", "kind": "object", "id": shop, "fields": { "caption": what } }] });
        args.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        let a = w.tool("change_model", args);
        if p.caption() != before {
            wrong.push((what, a.is_ok()));
            w.tool("undo_model_change", json!({ "project": p.l })).unwrap();
        }
    }
    assert!(wrong.is_empty(), "how things are now was changed by {wrong:?}");
}

/// Whoever was taken out took their assistants along. They let them in again themselves, if they want to.
#[test]
fn an_assistant_does_not_come_back_with_a_person() {
    let p = place("r4a-back");
    let mut w = Assistant::let_in(&p.ben, &p.o, true, None);
    assert_eq!(w.landscapes(), 1);
    p.ann.send("DELETE", &format!("/organizations/{}/members/{}", p.o, p.ben.id), None).ok();
    assert_eq!(w.landscapes(), 0);
    // it stays alive for as long as it likes
    for _ in 0..4 {
        p.s.pass(50 * DAY);
        let _ = w.refresh();
        p.s.s.forget_assistants().unwrap();
    }
    p.s.join(&p.o, &p.ben, "admin", "edit");
    assert_eq!(w.landscapes(), 0, "200 days after Ben was taken out, what he had let in then works again, with the rights he has now");
}

/// "An assistant that hasn't come back for 60 days has to ask again", so it has to be able to.
#[test]
fn an_assistant_can_ask_again_after_a_while() {
    let p = place("r4a-again");
    let mut w = Assistant::let_in(&p.ben, &p.o, true, None);
    p.s.pass(62 * DAY);
    p.s.s.forget_assistants().unwrap();
    let a = w.refresh();
    // Ben has signed in again meanwhile
    let ben = p.s.user("Ben");
    assert_eq!(ben.get("/me").status, 200);
    let ask = ben.get(&format!("/assistants/asks?client={}&back={BACK}", w.client));
    // either it's still known, or it's told that it isn't, so that it registers again
    assert!(ask.status == 200 || a.json["error"] == "invalid_client", "the page says {}, and the program hears {}", ask.status, a.text);
}

/// What a stranger can do from one line isn't enough to keep everybody else out.
#[test]
fn a_stranger_does_not_keep_others_from_registering() {
    let p = place("r4a-register");
    // a usual line at home has 256 networks of its own
    let mut n = 0;
    'all: for net in 0..256 {
        for _ in 0..30 {
            if register(&p.s.address, Some(&format!("2001:db8:1:{net:x}::1"))).status != 201 {
                break 'all;
            }
            n += 1;
        }
    }
    let a = register(&p.s.address, Some("203.0.113.9"));
    assert_eq!(a.status, 201, "after {n} from one line nobody else can register: {}", a.text);
}

/// The page of what somebody let in.
#[test]
fn what_has_ended_is_not_said_to_be_let_in() {
    let p = place("r4a-ended");
    let w = Assistant::let_in(&p.ben, &p.o, false, Some(7));
    p.s.pass(8 * DAY);
    p.s.s.forget_assistants().unwrap();
    assert_eq!(w.landscapes(), 0);
    let all = p.ben.get("/assistants").ok();
    assert_eq!(all.as_array().unwrap().len(), 0, "it ended a day ago: {all}");
}

/// A merge isn't one change of a model that can be taken back by itself.
#[test]
fn a_merge_is_not_half_taken_back() {
    let p = place("r4a-undo-merge");
    let k = p.ann.program(&p.o, "Sync", "write", &[]);
    let shop = p.shop();
    k.send("POST", &p.at("/drafts"), Some(json!({ "id": "words", "name": "Words" }))).ok();
    k.send("PATCH", &p.at(&format!("/objects/{shop}?draft=words")), Some(json!({ "caption": "Merged" }))).ok();
    let r = k.get(&p.at("/drafts/words")).ok()["reviewed"].clone();
    k.send("POST", &p.at("/drafts/words/merge"), Some(json!({ "reviewed": r }))).ok();
    let a = Assistant::with_key(&k).tool("undo_model_change", json!({ "project": p.l }));
    let status = k.get(&p.at("/drafts/words")).ok()["status"].clone();
    assert!(p.caption() == "Merged" || status != "merged", "nothing of the proposal is there any more, and it says {status}: {a:?}");
}

// -------------------------------------------------------------------------- asking twice

/// "Ask again with the same one within a day." After that it's forgotten, so the same one does something again, or it's refused.
#[test]
fn the_same_word_a_day_later_is_not_ignored() {
    let p = place("r4a-nightly");
    let k = p.ann.program(&p.o, "Sync", "write", &[]);
    let at = p.at(&format!("/objects/{}", p.shop()));
    let night = [("idempotency-key", "nightly-sync")];
    k.with("PATCH", &at, Some(json!({ "caption": "Monday" })), &night).ok();
    p.s.pass(DAY + 1);
    p.s.s.keep_meters().unwrap();
    let a = k.with("PATCH", &at, Some(json!({ "caption": "Tuesday" })), &night);
    assert!(a.status == 409 || p.caption() == "Tuesday", "it answers {} and the caption is still {}", a.status, p.caption());
}

/// The same for what makes a landscape: it's given another one.
#[test]
fn a_duplicate_is_of_what_was_asked_for() {
    let p = place("r4a-duplicate");
    let k = p.ann.program(&p.o, "Copier", "admin", &[]);
    let other = k.send("POST", "/landscapes", Some(json!({ "name": "Payroll" }))).ok()["id"].as_str().unwrap().to_string();
    let night = [("idempotency-key", "nightly-copy")];
    let first = k.with("POST", &p.at("/duplicate"), Some(json!({ "name": "Shop, Monday" })), &night).ok();
    p.s.pass(DAY + 1);
    p.s.s.keep_meters().unwrap();
    let a = k.with("POST", &format!("/landscapes/{other}/duplicate"), Some(json!({ "name": "Payroll, Tuesday" })), &night);
    assert!(a.status == 409 || a.json["name"] == "Payroll, Tuesday", "{} with {}, the one of {}", a.status, a.json["name"], first["name"]);
}

// ----------------------------------------------------------------- others at the same time

/// Has eight do something at the same moment. Gives what they were told.
fn at_once(f: impl Fn(usize) -> Answer + Sync) -> Vec<Answer> {
    let (gate, f) = (Barrier::new(8), &f);
    std::thread::scope(|s| {
        let all: Vec<_> = (0..8).map(|i| { let gate = &gate; s.spawn(move || { gate.wait(); f(i) }) }).collect();
        all.into_iter().map(|t| t.join().unwrap()).collect()
    })
}

/// "If they changed something else, both changes are kept."
#[test]
fn both_changes_of_a_version_are_kept() {
    let p = place("r4a-version");
    let k = p.ann.program(&p.o, "Sync", "write", &[]);
    k.send("POST", &p.at("/versions"), Some(json!({ "id": "v", "name": "First" }))).ok();
    let (at, shop) = (p.at("/versions/v"), p.at(&format!("/objects/{}", p.shop())));
    let mut lost = 0;
    for i in 0..20 {
        // one says the name and one the notes, while others keep the landscape busy with something else
        let all = at_once(|n| match n {
            0 => k.send("PATCH", &at, Some(json!({ "name": format!("Name {i}") }))),
            1 => k.send("PATCH", &at, Some(json!({ "notes": format!("Notes {i}") }))),
            n => k.send("PATCH", &shop, Some(json!({ "caption": format!("{n} in round {i}") }))),
        });
        assert_eq!((all[0].status, all[1].status), (200, 200));
        let v = k.get(&at).ok();
        lost += usize::from(v["name"] != format!("Name {i}") || v["notes"] != format!("Notes {i}"));
    }
    assert_eq!(lost, 0, "both were answered with 200, and one of them was lost, so many times of 20");
}

/// "Without it, the last one wins."
#[test]
fn the_last_one_wins_if_nothing_is_expected() {
    let p = place("r4a-last");
    let k = p.ann.program(&p.o, "Sync", "write", &[]);
    let at = p.at(&format!("/objects/{}", p.shop()));
    let mut refused = vec![];
    for i in 0..20 {
        let all = at_once(|n| k.send("PATCH", &at, Some(json!({ "caption": format!("{n} in round {i}") }))));
        refused.extend(all.into_iter().filter(|a| a.status != 200).map(|a| a.text));
    }
    assert!(refused.is_empty(), "refused {} times of 160, such as {}", refused.len(), refused[0]);
}

/// "If somebody changed the same field since, nothing is done and you get `both`", and "lists replace the ones before".
#[test]
fn a_list_that_somebody_changed_is_not_mixed() {
    let p = place("r4a-list");
    let k = p.ann.program(&p.o, "Sync", "write", &[]);
    let at = p.at(&format!("/objects/{}", p.shop()));
    k.send("PATCH", &at, Some(json!({ "handles": ["old"] }))).ok();
    let seen = revision(&k.get(&at));
    k.send("PATCH", &at, Some(json!({ "handles": ["old", "theirs"] }))).ok();
    let a = k.with("PATCH", &at, Some(json!({ "handles": ["mine"] })), &[("expected-revision", &seen)]);
    assert!(a.status == 409 || a.json["handles"] == json!(["mine"]), "{} with {}, which nobody sent", a.status, a.json["handles"]);
}

/// Something new is new, or it's refused as one whose id is taken.
#[test]
fn something_new_is_not_put_into_what_is_there() {
    let p = place("r4a-new");
    let k = p.ann.program(&p.o, "Sync", "write", &[]);
    let seen = revision(&k.get(&p.at("/objects")));
    let new = |more: Value| {
        let mut v = json!({ "id": "stock", "name": "Stock", "kind": "system" });
        v.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        Some(v)
    };
    k.send("POST", &p.at("/objects"), new(json!({ "caption": "Theirs", "handles": ["theirs"] }))).ok();
    assert_eq!(k.send("POST", &p.at("/objects"), new(json!({ "handles": ["mine"] }))).status, 422, "without an expected revision it's refused");
    let a = k.with("POST", &p.at("/objects"), new(json!({ "handles": ["mine"] })), &[("expected-revision", &seen)]);
    assert!(a.status >= 400, "{} with {}", a.status, a.text);
}

/// One change of something else isn't too much.
#[test]
fn a_restart_does_not_make_a_revision_too_old() {
    let mut p = place("r4a-restart");
    let k = p.ann.program(&p.o, "Sync", "write", &[]);
    let at = p.at(&format!("/objects/{}", p.shop()));
    let seen = revision(&k.get(&at));
    p.ann.open(&p.l).does(rename(&p.shop(), "Store")).ok();
    // the same happens if nobody has it open for ten minutes
    let data = p.s.data.clone();
    p.s.go_on_with(data);
    let a = k.with("PATCH", &at, Some(json!({ "caption": "Sells" })), &[("expected-revision", &seen)]);
    assert_eq!(a.status, 200, "{}", a.text);
}

/// What can't be heeded is said, as for comments and links.
#[test]
fn an_expected_revision_is_heeded_or_refused() {
    let p = place("r4a-expected");
    let k = p.ann.program(&p.o, "Sync", "admin", &[]);
    let team = k.send("POST", &format!("/organizations/{}/teams", p.o), Some(json!({ "name": "Payments" }))).ok()["id"].as_str().unwrap().to_string();
    let old = [("expected-revision", "0")];
    let all = [
        ("the organization", format!("/organizations/{}", p.o), json!({ "name": "Acme 2" })),
        ("a team", format!("/organizations/{}/teams/{team}", p.o), json!({ "name": "Billing" })),
        ("a member", format!("/organizations/{}/members/{}", p.o, p.ben.id), json!({ "everywhere": "view" })),
    ];
    let ignored: Vec<_> = all.into_iter().filter(|(_, at, v)| k.with("PATCH", at, Some(v.clone()), &old).status == 200).map(|x| x.0).collect();
    assert!(ignored.is_empty(), "changed as if nothing had been expected: {ignored:?}");
}

// --------------------------------------------------------------------- what's documented

/// "If a later one takes its place, accept that with `supersedes`. The later one is linked to the one before."
#[test]
fn what_takes_the_place_of_something_is_linked_to_it() {
    let p = place("r4a-supersedes");
    let k = p.ann.program(&p.o, "Sync", "write", &[]);
    k.send("POST", &p.at("/decisions"), Some(json!({ "id": "one", "title": "One" }))).ok();
    k.send("PATCH", &p.at("/decisions/one"), Some(json!({ "status": "accepted" }))).ok();
    k.send("POST", &p.at("/decisions"), Some(json!({ "id": "two", "title": "Two", "decisions": ["one"] }))).ok();
    let a = k.send("PATCH", &p.at("/decisions/two"), Some(json!({ "status": "accepted", "decisions": [], "supersedes": ["one"] }))).ok();
    assert!(a["decisions"].as_array().is_some_and(|d| d.contains(&json!("one"))), "it took the place of one, and for good says nothing of it: {a}");
}

/// "`null` brings back what's there by default."
#[test]
fn null_brings_back_what_is_usual() {
    let p = place("r4a-null");
    let k = p.ann.program(&p.o, "Sync", "admin", &[]);
    let m = p.ann.open(&p.l).p.model;
    let diagram = m.diagrams.keys().next().unwrap();
    k.send("POST", &p.at("/comments"), Some(json!({ "id": "c", "anchor": { "diagram": diagram }, "text": "Look" }))).ok();
    k.send("PATCH", &p.at("/comments/c"), Some(json!({ "pinned": true }))).ok();
    let a = k.send("PATCH", &p.at("/comments/c"), Some(json!({ "pinned": null })));
    let b = k.send("PATCH", &format!("/organizations/{}", p.o), Some(json!({ "settings": { "line": null } })));
    assert!((a.status >= 400 || a.json["pinned"] == false) && b.status == 200, "pinned is {} after {}, and the line: {}", a.json["pinned"], a.status, b.text);
}

/// "Ids are never used again." A link goes by the id of a version, and who may not share anything doesn't have it show something else.
#[test]
fn a_link_to_a_deleted_version_stays_gone() {
    let p = place("r4a-link");
    p.ann.send("PATCH", &format!("/organizations/{}", p.o), Some(json!({ "settings": { "links": true } }))).ok();
    let (admin, k) = (p.ann.program(&p.o, "Admin", "admin", &[]), p.ann.program(&p.o, "Sync", "write", &[]));
    let diagram = p.ann.open(&p.l).p.model.diagrams.keys().next().unwrap().clone();
    let what = json!({ "kind": "diagram", "id": diagram });
    admin.send("POST", &p.at("/versions"), Some(json!({ "id": "latest", "name": "For the partner" }))).ok();
    let v = admin.send("POST", &p.at("/links"), Some(json!({ "what": what, "source": { "kind": "version", "id": "latest" } }))).ok();
    let token = v["address"].as_str().unwrap().rsplit('/').next().unwrap().to_string();
    let about = || http("GET", &format!("{}/view/{token}/about", p.s.address), &[], None).status;
    assert_eq!(about(), 200);
    assert_eq!(admin.send("DELETE", &p.at("/versions/latest"), None).status, 204);
    assert_eq!((about(), k.send("POST", &p.at("/links"), Some(json!({ "what": what }))).status), (410, 403));
    let a = k.send("POST", &p.at("/versions"), Some(json!({ "id": "latest", "name": "Internal, 2028" })));
    assert_eq!(about(), 410, "a key that can't make links was answered {}, and strangers see how things are now", a.status);
}

// ------------------------------------------------------------------------------ strangers

/// Who has no key is told so before 64 MB of theirs are kept in memory.
#[test]
fn a_stranger_sends_nothing_large() {
    let p = place("r4a-large");
    let mut c = std::net::TcpStream::connect(p.s.address.strip_prefix("http://").unwrap()).unwrap();
    let head = format!("POST /api/v1/landscapes/{}/objects HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: 60000000\r\n\r\n", p.l);
    c.write_all(head.as_bytes()).unwrap();
    // it's told while it still sends, which it can't if nobody takes it
    let mut more = c.try_clone().unwrap();
    std::thread::spawn(move || more.write_all(&vec![b' '; 40 << 20]));
    c.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
    let mut b = [0; 12];
    let n = c.read(&mut b).unwrap_or(0);
    assert_eq!(std::str::from_utf8(&b[..n]).unwrap(), "HTTP/1.1 401", "it took 40 MB and waits for more");
}
