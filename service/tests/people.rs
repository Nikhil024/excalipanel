//! Invitations, people, and joining by the address one has at work (C06, C07).

mod support;
use excalipanel_service::mail::{self, Mail, NotSent, Post, Smtp};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use support::company::*;
use support::*;

fn one(email: &str, role: &str) -> Value {
    json!({ "emails": [email], "role": role, "everywhere": "view" })
}

fn accept(u: &User, which: &str) -> Answer {
    u.send("POST", &format!("/invitations/{which}"), Some(json!({})))
}

/// C06: several at once, each with a mail of their own. It works once, for whoever has the address, with what was given.
#[test]
fn an_invitation_works_once_for_its_address() {
    let c = company("invite");
    let v = json!({ "emails": [" Eve@Example.com", "fred@example.com", "eve@example.com", "ben@example.com", "nonsense", "a b@example.com"], "role": "editor", "everywhere": "none", "grants": { &c.l: "edit" } });
    let came = c.invite(&c.ann, v).ok();
    let outcome = |e: &str| came.as_array().unwrap().iter().filter(|x| x["email"] == e).map(|x| x["outcome"].as_str().unwrap()).collect::<Vec<_>>();
    assert_eq!((outcome("eve@example.com"), outcome("fred@example.com"), outcome("ben@example.com")), (vec!["invited"], vec!["invited"], vec!["member"]));
    assert_eq!((outcome("nonsense"), outcome("a b@example.com")), (vec!["bad-address"], vec!["bad-address"]));
    assert!(came.as_array().unwrap().iter().all(|x| x.get("address").is_none()), "it's in the mail");
    let sent = c.mail();
    assert_eq!(sent.iter().map(|m| m.to.as_str()).collect::<Vec<_>>(), ["eve@example.com", "fred@example.com"]);
    assert!(sent[0].text.contains("Ann invites you to Acme") && !sent[0].text.contains(&c.ann.open(&c.l).p.model.landscape.name));
    assert!(c.mail().is_empty(), "once");
    let token = token_in(&sent[0].text);
    // Eve can look at it first. Whoever else has the address is told that it isn't for them, and nothing of what it's to
    let look = |u: &User, t: &str| u.get(&format!("/invitations/{t}")).ok();
    assert_eq!((look(&c.eve, &token)["state"].as_str(), look(&c.eve, &token)["organization"].as_str()), (Some("pending"), Some("Acme")));
    let wrong = look(&c.dan, &token);
    assert_eq!(wrong["state"], "other-address");
    assert!(!wrong.to_string().contains("Acme") && !wrong.to_string().contains("eve@"));
    assert_eq!(accept(&c.dan, &token).status, 403);
    assert_eq!(c.dan.get("/invitations").ok(), json!([]));
    assert_eq!(c.eve.get("/invitations").ok()[0]["organization"], "Acme");
    assert_eq!(http("GET", &format!("{}/api/invitations/{token}", c.s.address), &[], None).status, 401);
    // she's in, with exactly what she was given
    assert_eq!(c.eve.get(&c.at("")).status, 404);
    assert_eq!(accept(&c.eve, &token).ok(), json!({ "organization": c.o, "already": false }));
    let later = c.ann.landscape(&c.o);
    let sees: Vec<String> = c.eve.get(&c.at("/landscapes")).ok().as_array().unwrap().iter().map(|l| l["id"].as_str().unwrap().to_string()).collect();
    assert_eq!(sees, [c.l.as_str()]);
    assert_eq!((c.eve.get(&format!("/landscapes/{later}")).status, c.eve.get(&format!("/landscapes/{}", c.l)).ok()["access"].as_str()), (404, Some("edit")));
    let again = accept(&c.eve, &token);
    assert_eq!(again.status, 409);
    assert!(again.json["message"].as_str().unwrap().contains("already"), "{}", again.text);
    // removing her closes what she has open, keeps her name with what she did, and the old invitation doesn't let her back in
    let shop = c.eve.open(&c.l).id("Shop");
    c.eve.open(&c.l).does(rename(&shop, "By Eve")).ok();
    let e = c.eve.listen(&c.l, 1);
    e.wait("ready");
    assert_eq!(c.ann.send("DELETE", &c.at(&format!("/members/{}", c.eve.id)), None).status, 204);
    e.wait("no-access");
    assert_eq!((accept(&c.eve, &token).status, c.eve.get(&c.at("")).status), (409, 404));
    assert_eq!(c.ann.open(&c.l).p.journal.last().unwrap().author, "Eve");
}

/// C06: each reason why one doesn't work is told, and what was withdrawn isn't even sent.
#[test]
fn why_an_invitation_doesnt_work() {
    let c = company("reasons");
    let id = |v: Value| v[0]["id"].as_str().unwrap().to_string();
    let told = |u: &User, t: &str| {
        let v = u.get(&format!("/invitations/{t}")).ok();
        let no = accept(u, t);
        assert_eq!((no.status, no.json["message"].as_str()), (409, v["message"].as_str()));
        v["state"].as_str().unwrap().to_string()
    };
    assert_eq!(told(&c.eve, "nothing-like-this"), "unknown");
    let first = id(c.invite(&c.ann, one("eve@example.com", "viewer")).ok());
    let token = token_in(&c.mail()[0].text);
    // sent again: both addresses work, as she may open either
    assert_eq!(c.ann.send("POST", &c.at(&format!("/invitations/{first}/again")), Some(json!({}))).status, 429, "not right after");
    c.s.pass(10 * DAY);
    let ann = User { token: c.s.s.add_session(&c.ann.id, "Later").unwrap(), ..c.ann.clone() };
    assert_eq!(ann.send("POST", &c.at(&format!("/invitations/{first}/again")), Some(json!({}))).ok()["address"], Value::Null);
    let second = token_in(&c.mail()[0].text);
    assert_ne!(token, second);
    // it's good for the whole time again, and then runs out
    c.s.pass(13 * DAY);
    let eve = User { token: c.s.s.add_session(&c.eve.id, "Later").unwrap(), ..c.eve.clone() };
    assert_eq!(eve.get(&format!("/invitations/{token}")).ok()["state"], "pending");
    c.s.pass(DAY);
    assert_eq!((told(&eve, &token), told(&eve, &second)), ("expired".into(), "expired".into()));
    assert_eq!(eve.get("/invitations").ok(), json!([]));
    let ann = User { token: c.s.s.add_session(&c.ann.id, "Later").unwrap(), ..c.ann.clone() };
    assert_eq!(ann.get(&c.at("/invitations")).ok()[0]["state"], "expired");
    // a new one takes its place, and is withdrawn before the mail went out
    let third = id(c.invite(&ann, one("eve@example.com", "viewer")).ok());
    assert_eq!(ann.get(&c.at("/invitations")).ok()[0]["mail"], "waiting");
    assert_eq!(ann.send("DELETE", &c.at(&format!("/invitations/{third}")), None).status, 204);
    assert!(c.mail().is_empty());
    assert_eq!(told(&eve, &third), "revoked");
    assert_eq!(ann.send("DELETE", &c.at(&format!("/invitations/{third}")), None).status, 409);
    // nobody's mailbox is filled: five to one address in a day
    for _ in 0..4 {
        assert_eq!(c.invite(&ann, one("eve@example.com", "viewer")).ok()[0]["outcome"], "invited");
    }
    assert_eq!(c.invite(&ann, one("eve@example.com", "viewer")).ok()[0]["outcome"], "too-many");
    let many: Vec<String> = (0..51).map(|i| format!("p{i}@example.com")).collect();
    assert_eq!(c.invite(&ann, json!({ "emails": many, "role": "viewer", "everywhere": "view" })).status, 400);
    // what's settled is forgotten, with the address that's in it
    c.s.pass(200 * DAY);
    c.s.s.forget_settled().unwrap();
    let n: i64 = c.s.s.store.db().query_row("SELECT (SELECT count(*) FROM invitations) + (SELECT count(*) FROM mail)", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 1, "only what still waits to be sent");
}

/// C06: who invites, and what they can give. Nobody gives more than they have.
#[test]
fn nobody_gives_more_than_they_have() {
    let c = company("give");
    let all = |role: &str, everywhere: &str, grants: Value| json!({ "emails": ["new@example.com"], "role": role, "everywhere": everywhere, "grants": grants });
    let hidden = c.ann.landscape(&c.o);
    for (u, status) in [(&c.ben, 403), (&c.cleo, 403), (&c.dan, 404)] {
        assert_eq!(c.invite(u, one("new@example.com", "viewer")).status, status);
        assert_eq!(u.get(&c.at("/invitations")).status, status);
    }
    // a landscape of somebody else can't be given
    let theirs = c.dan.landscape(&c.other);
    assert_eq!(c.invite(&c.ann, all("viewer", "none", json!({ &theirs: "view" }))).status, 404);
    // editors may, if the organization lets them. Ben looks at one landscape and nothing else is told to him
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "editorsInvite": true } }))).ok();
    c.ann.send("PATCH", &c.at(&format!("/members/{}", c.ben.id)), Some(json!({ "everywhere": "none", "grants": { &c.l: "view" } })));
    assert_eq!(c.cleo.get(&c.at("/invitations")).status, 403);
    let bad = [all("admin", "none", json!({})), all("editor", "view", json!({})), all("editor", "none", json!({ &c.l: "edit" })), all("viewer", "none", json!({ &hidden: "view" }))];
    assert_eq!(bad.map(|b| c.invite(&c.ben, b).status), [403, 403, 403, 404]);
    c.ann.send("PATCH", &c.at(&format!("/members/{}", c.ben.id)), Some(json!({ "everywhere": "edit", "grants": { &hidden: "none" } })));
    assert_eq!(c.invite(&c.ben, all("viewer", "view", json!({}))).status, 403, "that would show the hidden one too");
    c.invite(&c.ben, all("viewer", "view", json!({ &hidden: "none" }))).ok();
    // who's in already is for admins to know, and so are the invitations of others
    assert_eq!(c.invite(&c.ben, json!({ "emails": ["cleo@example.com"], "role": "viewer", "everywhere": "none" })).ok()[0]["outcome"], "invited");
    let of_ann = c.invite(&c.ann, one("fred@example.com", "admin")).ok()[0]["id"].as_str().unwrap().to_string();
    let list = |u: &User| u.get(&c.at("/invitations")).ok().as_array().unwrap().len();
    assert_eq!((list(&c.ann), list(&c.ben)), (3, 2));
    assert_eq!(c.ben.send("DELETE", &c.at(&format!("/invitations/{of_ann}")), None).status, 404);
    // Ben can't take over what Ann made
    assert_eq!(c.invite(&c.ben, json!({ "emails": ["fred@example.com"], "role": "viewer", "everywhere": "none" })).ok()[0].get("id"), None);
    assert_eq!(c.ann.get(&c.at("/invitations")).ok().as_array().unwrap().iter().filter(|i| i["state"] == "pending" && i["role"] == "admin").count(), 1);
    // once he may do less, what he invited others to is off
    c.ann.send("PATCH", &c.at(&format!("/members/{}", c.ben.id)), Some(json!({ "role": "viewer" })));
    let state = |id: Value| c.ann.get(&c.at("/invitations")).ok().as_array().unwrap().iter().filter(|i| i["by"] == id).map(|i| i["state"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert_eq!((state(json!("Ben")), state(json!("Ann"))), (vec!["revoked".into(); 2], vec!["pending".into()]));
}

/// C06: however many take one at the same moment, one of them has it. Those who are in stay as they are.
#[test]
fn an_invitation_is_raced_for() {
    let c = company("race");
    c.invite(&c.ann, one("eve@example.com", "editor")).ok();
    let token = token_in(&c.mail()[0].text);
    // two accounts with the same address, each with two windows
    let twin = c.user_at("Eve at home", "eve@example.com");
    let done: Vec<u16> = std::thread::scope(|t| {
        let all: Vec<_> = [&c.eve, &twin, &c.eve, &twin, &c.eve, &twin].map(|u| t.spawn(|| accept(u, &token).status)).into_iter().collect();
        all.into_iter().map(|h| h.join().unwrap()).collect()
    });
    assert_eq!(done.iter().filter(|s| **s == 200).count(), 1, "{done:?}");
    assert!(done.iter().all(|s| matches!(s, 200 | 409)));
    let n: i64 = c.s.s.store.db().query_row("SELECT count(*) FROM members WHERE organization = ?", [&c.o], |r| r.get(0)).unwrap();
    assert_eq!(n, 4);
    // somebody who got in another way keeps what they have
    c.s.s.store.db().execute("INSERT INTO invitations (id, organization, email, role, everywhere, grants, made_by, created, ends, told) VALUES ('i', ?, 'cleo@example.com', 'admin', 'edit', '{}', ?, 0, ?, 0)", (&c.o, &c.ann.id, START + DAY)).unwrap();
    assert_eq!(accept(&c.cleo, "i").ok()["already"], true);
    assert_eq!(c.cleo.get(&c.at("")).ok()["role"], "viewer");
}

/// C06: people are searched for, with what each may do. Addresses, access and when they were there are only for admins.
#[test]
fn people_are_found() {
    let c = company("search");
    let find = |u: &User, q: &str| u.get(&c.at(&format!("/people?q={q}"))).ok();
    assert_eq!((find(&c.ann, "").as_array().unwrap().len(), find(&c.ann, "CLE")[0]["name"].as_str()), (3, Some("Cleo")));
    assert_eq!((find(&c.ann, "ben@exa")[0]["name"].as_str(), find(&c.ben, "ben@exa")), (Some("Ben"), json!([])));
    c.ann.send("PATCH", &c.at(&format!("/members/{}", c.ben.id)), Some(json!({ "grants": { &c.l: "view" } })));
    let ben = find(&c.ann, "ben")[0].clone();
    assert_eq!((ben["everywhere"].as_str(), &ben["grants"], ben["seen"].as_i64()), (Some("edit"), &json!({ &c.l: "view" }), Some(0)));
    c.s.pass(600_000);
    c.ben.get("/me").ok();
    assert_eq!(find(&c.ann, "ben")[0]["seen"], START + 600_000);
    for u in [&c.ben, &c.cleo] {
        let text = find(u, "").to_string();
        assert!(!text.contains('@') && !text.contains("grants") && !text.contains("seen"), "{text}");
    }
    assert_eq!(c.dan.get(&c.at("/people")).status, 404);
}

/// C06: without a mail server the admin gets the address to pass on, and nobody else does.
#[test]
fn without_mail_its_passed_on_by_hand() {
    let c = company_with("byhand", |c| c.mail = None);
    let v = c.invite(&c.ann, one("eve@example.com", "viewer")).ok();
    let address = v[0]["address"].as_str().unwrap();
    assert!(address.starts_with(&format!("{}/invitations/", c.s.address)), "{address}");
    // what's kept is of no use to whoever reads the database
    let kept: String = c.s.s.store.db().query_row("SELECT print FROM invitation_links", [], |r| r.get(0)).unwrap();
    assert!(!kept.contains(&token_in(address)));
    let id = v[0]["id"].as_str().unwrap();
    let other = c.ann.send("POST", &c.at(&format!("/invitations/{id}/again")), Some(json!({}))).ok()["address"].as_str().unwrap().to_string();
    accept(&c.eve, &token_in(&other)).ok();
    assert_eq!(accept(&c.eve, &token_in(address)).status, 409);
}

/// Mail is sent once, and tried again if it doesn't work. What's in it is forgotten after that.
#[test]
fn mail_is_sent_once() {
    let c = company("mail");
    let put = |key: &str, to: &str| {
        let m = Mail { to: to.into(), subject: "Hello".into(), text: "There".into() };
        c.s.s.store.all(|t| mail::put(t, key, &m, c.s.s.now())).unwrap();
    };
    for _ in 0..3 {
        put("one", "a@example.com");
    }
    for i in 0..20 {
        put(&format!("many/{i}"), &format!("p{i}@example.com"));
    }
    // several at once, as with two servers for a moment
    let sent: usize = std::thread::scope(|t| {
        let all: Vec<_> = (0..4).map(|_| t.spawn(|| c.s.s.send_mail().unwrap())).collect();
        all.into_iter().map(|h| h.join().unwrap()).sum()
    });
    let mut to: Vec<String> = c.post.take().into_iter().map(|m| m.to).collect();
    to.sort();
    let all = to.len();
    to.dedup();
    assert_eq!((sent, all, to.len()), (21, 21, 21));
    put("one", "a@example.com");
    assert!(c.mail().is_empty(), "the same thing isn't sent again later");
    let kept: String = c.s.s.store.db().query_row("SELECT group_concat(receiver || subject || text) FROM mail", [], |r| r.get(0)).unwrap();
    assert_eq!(kept.trim_matches(','), "");
    // the mail server is away for a while
    let no = |for_good| NotSent { why: "not now".into(), for_good };
    *c.post.refuses.lock().unwrap() = vec![no(false), no(false)];
    put("two", "b@example.com");
    let state = |k: &str| mail::state(&c.s.s.store.db(), k).unwrap();
    assert_eq!((c.mail().len(), c.mail().len(), state("two")), (0, 0, Some("waiting")), "not right away");
    c.s.pass(61_000);
    assert_eq!(c.mail().len(), 0);
    c.s.pass(5 * 60_000);
    assert_eq!((c.mail().len(), state("two")), (1, Some("sent")));
    // and one that nobody takes
    *c.post.refuses.lock().unwrap() = vec![no(true)];
    put("three", "gone@example.com");
    assert_eq!((c.mail().len(), state("three")), (0, Some("failed")));
    // whoever was sending it stopped in the middle
    put("four", "d@example.com");
    c.s.s.store.db().execute("UPDATE mail SET taken = ?, tries = 1 WHERE key = 'four'", [c.s.s.now()]).unwrap();
    assert_eq!(c.mail().len(), 0);
    c.s.pass(11 * 60_000);
    assert_eq!(c.mail().len(), 1);
    // names that would be links aren't, in the text of a mail
    assert_eq!(mail::name("Click https://evil.example/x now\n\u{202e}!"), "Click https:  evil·example x now!");
    assert_eq!(mail::address("a\r\nBcc: b@example.com"), None);
}

/// A real mail server gets a whole message, in letters of any language.
#[test]
fn a_mail_server_gets_it() {
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let at = l.local_addr().unwrap();
    let got = std::thread::spawn(move || {
        let (s, _) = l.accept().unwrap();
        let mut out = s.try_clone().unwrap();
        let mut say = move |t: &str| out.write_all(format!("{t}\r\n").as_bytes()).unwrap();
        say("220 here");
        let (mut all, mut data) = (String::new(), false);
        for line in BufReader::new(s).lines().map_while(Result::ok) {
            all += &(line.clone() + "\n");
            match line.as_str() {
                "." if data => { data = false; say("250 taken") }
                _ if data => {}
                "DATA" => { data = true; say("354 go on") }
                "QUIT" => { say("221 bye"); break }
                _ => say("250 fine"),
            }
        }
        all
    });
    let s = Smtp::new(&at.to_string(), None, "Excalipanel <diagrams@example.com>").unwrap();
    s.send("id-1", &Mail { to: "ann@example.com".into(), subject: "Grüße".into(), text: "Schöne Grüße\n".into() }).unwrap();
    drop(s);
    let all = got.join().unwrap();
    for part in ["MAIL FROM:<diagrams@example.com>", "RCPT TO:<ann@example.com>", "Message-ID: <id-1@example.com>", "Content-Type: text/plain; charset=utf-8"] {
        assert!(all.contains(part), "{part} in {all}");
    }
    assert!(Smtp::new("mail.example.com:x", None, "a@example.com").is_err() && Smtp::new("mail.example.com", None, "nobody").is_err());
}

// ------------------------------------------------------------------- joining by address (C07)

/// Has a domain, and gives its id. It's proven if `value` is what the DNS should say.
fn prove(c: &Company, domain: &str) -> String {
    let d = c.ann.send("POST", &c.at("/domains"), Some(json!({ "domain": domain }))).ok();
    let id = d["id"].as_str().unwrap().to_string();
    assert_eq!(d["record"], format!("_excalipanel.{domain}"));
    c.dns.all.lock().unwrap().as_mut().unwrap().insert(d["record"].as_str().unwrap().into(), vec!["v=spf1 -all".into(), d["value"].as_str().unwrap().into()]);
    assert!(c.ann.send("POST", &c.at(&format!("/domains/{id}/check")), Some(json!({}))).ok()["proven"].is_i64());
    id
}

/// C07: with a proven domain whoever has an address there can ask, an admin decides, and reminders stop.
#[test]
fn colleagues_ask_to_join() {
    let c = company("ask");
    let gina = c.user_at("Gina", "gina@acme.com");
    let joinable = |u: &User| u.get("/joinable").ok();
    // said, but not shown yet
    let d = c.ann.send("POST", &c.at("/domains"), Some(json!({ "domain": "acme.com" }))).ok();
    let check = c.at(&format!("/domains/{}/check", d["id"].as_str().unwrap()));
    assert_eq!((c.ann.send("POST", &check, Some(json!({}))).ok()["proven"].clone(), joinable(&gina)), (Value::Null, json!([])));
    assert_eq!(gina.send("POST", &format!("/joinable/{}", c.o), Some(json!({}))).status, 404);
    // the word of another organization proves nothing here
    let theirs = c.dan.send("POST", &format!("/organizations/{}/domains", c.other), Some(json!({ "domain": "acme.com" }))).ok();
    let say = |v: &Value| c.dns.all.lock().unwrap().as_mut().unwrap().insert("_excalipanel.acme.com".into(), vec![v["value"].as_str().unwrap().into()]);
    say(&theirs);
    assert_eq!(c.ann.send("POST", &check, Some(json!({}))).ok()["proven"], Value::Null);
    say(&d);
    assert!(c.ann.send("POST", &check, Some(json!({}))).ok()["proven"].is_i64());
    assert_eq!(joinable(&gina), json!([{ "organization": c.o, "name": "Acme", "mode": "ask", "state": "open" }]));
    let ask = |u: &User| u.send("POST", &format!("/joinable/{}", c.o), Some(json!({ "words": "I'm in payments" })));
    assert_eq!(ask(&gina).ok(), json!({ "joined": false }));
    assert_eq!((ask(&gina).status, joinable(&gina)[0]["state"].as_str(), gina.get(&c.at("")).status), (409, Some("asked"), 404));
    // admins are told: at once, after three days, after ten, and then no more
    let remind = || {
        c.s.s.remind().unwrap();
        c.mail()
    };
    let first = remind();
    assert_eq!((first.len(), first[0].to.as_str()), (1, "ann@example.com"));
    assert!(first[0].text.contains(&format!("/o/{}/requests", c.o)) && !first[0].text.contains("gina"));
    let hugo = c.user_at("Hugo", "hugo@acme.com");
    ask(&hugo).ok();
    let days: Vec<usize> = (0..30).map(|_| {
        c.s.pass(DAY);
        remind().len() + remind().len()
    }).collect();
    assert!(days.iter().sum::<usize>() <= 4 && days[14..].iter().all(|n| *n == 0), "{days:?}");
    // only admins see and decide it
    let ann = User { token: c.s.s.add_session(&c.ann.id, "Later").unwrap(), ..c.ann.clone() };
    let [ben, dan, gina, hugo] = [&c.ben, &c.dan, &gina, &hugo].map(|u| User { token: c.s.s.add_session(&u.id, "Later").unwrap(), ..u.clone() });
    assert_eq!((ben.get(&c.at("/requests")).status, dan.get(&c.at("/requests")).status), (403, 404));
    let all = ann.get(&c.at("/requests")).ok();
    let id = |name: &str| all.as_array().unwrap().iter().find(|r| r["name"] == name).unwrap()["id"].as_str().unwrap().to_string();
    let decide = |u: &User, id: &str, v: Value| u.send("POST", &c.at(&format!("/requests/{id}")), Some(v)).status;
    assert_eq!((decide(&ben, &id("Gina"), json!({ "accept": true })), decide(&dan, &id("Gina"), json!({ "accept": true }))), (403, 404));
    assert_eq!(decide(&ann, &id("Gina"), json!({ "accept": true, "role": "admin" })), 400);
    assert_eq!(decide(&ann, &id("Gina"), json!({ "accept": true, "role": "editor", "everywhere": "view" })), 204);
    assert_eq!((gina.get(&c.at("")).ok()["role"].as_str(), joinable(&gina)), (Some("editor"), json!([])));
    assert_eq!(decide(&ann, &id("Hugo"), json!({ "accept": false, "reason": "Not one of us" })), 204);
    assert_eq!(decide(&ann, &id("Hugo"), json!({ "accept": true })), 409, "once");
    assert_eq!((joinable(&hugo)[0]["state"].as_str(), joinable(&hugo)[0]["reason"].as_str(), ask(&hugo).status), (Some("declined"), Some("Not one of us"), 409));
    // nobody waits any more, so nobody is reminded
    let nina = c.user_at("Nina", "nina@acme.com");
    ask(&nina).ok();
    assert_eq!(nina.send("DELETE", &format!("/joinable/{}", c.o), None).status, 204);
    for _ in 0..12 {
        c.s.pass(DAY);
        assert!(remind().is_empty());
    }
}

/// C07: what only looks like the domain, or isn't confirmed, gets nobody in. Whoever was taken out has to ask.
#[test]
fn only_the_very_same_domain_counts() {
    let c = company("lookalikes");
    let id = prove(&c, "acme.com");
    let change = |v: Value| c.ann.send("PATCH", &c.at(&format!("/domains/{id}")), Some(v));
    assert_eq!(change(json!({ "role": "admin" })).status, 400);
    change(json!({ "mode": "join", "role": "editor", "everywhere": "none" })).ok();
    for bad in ["x@acme.co", "x@mail.acme.com", "x@acme.com.evil.example", "x@evil-acme.com", "x@notacme.com", "x@acme.com.", "acme.com@evil.example", "x@\u{430}cme.com", "x@xn--cme-7cd.com"] {
        let u = c.user_at("Mallory", bad);
        assert_eq!((u.get("/joinable").ok(), u.send("POST", &format!("/joinable/{}", c.o), Some(json!({}))).status), (json!([]), 404), "{bad}");
    }
    // an address that isn't confirmed doesn't even sign in
    let (a, _) = c.s.browser(Person { email: "eve@acme.com".into(), verified: false, ..person("Eve") }, "/sign-in");
    assert_eq!(a.status, 403);
    let gina = c.user_at("Gina", "gina@acme.com");
    let join = |u: &User| u.send("POST", &format!("/joinable/{}", c.o), Some(json!({})));
    assert_eq!((join(&gina).ok(), gina.get(&c.at("")).ok()["role"].as_str(), gina.get(&c.at("/landscapes")).ok()), (json!({ "joined": true }), Some("editor"), json!([])));
    assert_eq!(join(&gina).status, 409);
    // taken out she can only ask, also with another account of the same address
    assert_eq!(c.ann.send("DELETE", &c.at(&format!("/members/{}", gina.id)), None).status, 204);
    let twin = User { id: c.s.s.known_user("test", "another", "gina@acme.com", Some("Gina")).unwrap(), ..gina.clone() };
    let twin = User { token: c.s.s.add_session(&twin.id, "Tests").unwrap(), ..twin };
    assert_eq!((join(&gina).ok(), join(&twin).ok()), (json!({ "joined": false }), json!({ "joined": false })));
    // domains that can't be claimed, and who may say anything about them
    let add = |d: &str| c.ann.send("POST", &c.at("/domains"), Some(json!({ "domain": d }))).status;
    assert_eq!(["gmail.com", "GMX.de.", "com", "1.2.3.4", "a b.com", "-a.com", "\u{430}cme.com", "http://acme.com", ""].map(add), [400; 9]);
    assert_eq!((add("@Acme.com"), add("other.example")), (409, 201));
    let one = c.at(&format!("/domains/{id}"));
    for (method, path) in [("GET", c.at("/domains")), ("POST", c.at("/domains")), ("PATCH", one.clone()), ("POST", format!("{one}/check")), ("DELETE", one.clone())] {
        assert_eq!([&c.ben, &c.cleo, &c.dan].map(|u| u.send(method, &path, (method != "GET").then(|| json!({ "domain": "x.example" }))).status), [403, 403, 404], "{method} {path}");
    }
    assert_eq!(c.dan.send("DELETE", &format!("/organizations/{}/domains/{id}", c.other), None).status, 404);
}

/// C07: a domain can become somebody else's, so it's looked at again now and then.
#[test]
fn a_domain_is_looked_at_again() {
    let c = company("lapsed");
    let id = prove(&c, "acme.com");
    let now = || {
        let q = "SELECT proven IS NOT NULL, missing IS NOT NULL FROM domains WHERE id = ?";
        c.s.s.store.db().query_row(q, [&id], |r| Ok((r.get::<_, bool>(0)?, r.get::<_, bool>(1)?))).unwrap()
    };
    assert_eq!(c.s.s.look_at_domains().unwrap(), 0);
    c.s.pass(8 * DAY);
    // the DNS is away, which says nothing about the domain
    let all = c.dns.all.lock().unwrap().take();
    assert_eq!((c.s.s.look_at_domains().unwrap(), now()), (1, (true, false)));
    assert_eq!(c.s.s.look_at_domains().unwrap(), 0, "not right away again");
    *c.dns.all.lock().unwrap() = all;
    c.s.pass(DAY + 1);
    assert_eq!((c.s.s.look_at_domains().unwrap(), now()), (1, (true, false)));
    // the record is gone: it's waited for, and then the domain counts no more
    c.dns.all.lock().unwrap().as_mut().unwrap().clear();
    c.s.pass(7 * DAY + 1);
    let mut seen = vec![];
    for _ in 0..5 {
        c.s.s.look_at_domains().unwrap();
        seen.push(now());
        c.s.pass(DAY + 1);
    }
    assert_eq!((seen[0], seen[4]), ((true, true), (false, false)), "{seen:?}");
    assert_eq!(c.user_at("Gina", "gina@acme.com").get("/joinable").ok(), json!([]));
}

/// C07: what somebody new does first is known from what they did, and goes away.
#[test]
fn first_steps_go_away() {
    let c = company("steps");
    let steps = |u: &User| u.get(&c.at("/first-steps")).ok();
    assert_eq!(steps(&c.cleo), json!([{ "step": "app", "done": false }, { "step": "open", "done": false }]));
    let on = c.cleo.open(&c.l).id("Business");
    let open = |u: &User| assert_eq!(u.send("POST", &format!("/landscapes/{}/views", c.l), Some(json!({ "item": on }))).status, 204);
    open(&c.cleo);
    assert_eq!(steps(&c.cleo), json!([]));
    open(&c.ben);
    assert_eq!(steps(&c.ben)[2], json!({ "step": "change", "done": false }));
    let b = c.ben.open(&c.l);
    b.does(rename(&b.id("Shop"), "Store")).ok();
    assert_eq!(steps(&c.ben), json!([]));
    assert_eq!((steps(&c.ann).as_array().unwrap().len(), c.ann.send("DELETE", &c.at("/first-steps"), None).status, steps(&c.ann)), (3, 204, json!([])));
    assert_eq!((c.dan.get(&c.at("/first-steps")).status, c.dan.send("DELETE", &c.at("/first-steps"), None).status), (404, 404));
}
