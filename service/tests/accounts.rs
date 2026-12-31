//! Accounts that are kept on the server: who gets one, how they get in, and what doesn't work.

mod support;
use excalipanel_service::config::Config;
use excalipanel_service::mail::Mailbox;
use serde_json::{Value, json};
use std::sync::Arc;
use support::*;

const GOOD: &str = "four words are fine";
const OTHER: &str = "quite another one here";

/// A server without an identity provider, run by Olga.
fn server(name: &str, change: impl FnOnce(&mut Config)) -> Server {
    Server::with(folder(name), |c| {
        c.provider = None;
        c.accounts = true;
        c.operators = vec!["olga@example.com".into()];
        change(c);
    })
}

fn post_from(s: &Server, path: &str, body: Value, headers: &[(&str, &str)]) -> Answer {
    http("POST", &format!("{}/api/accounts/{path}", s.address), headers, Some(("application/json", body.to_string().as_bytes())))
}

fn post(s: &Server, path: &str, body: Value) -> Answer {
    post_from(s, path, body, &[("x-excalipanel", "1")])
}

fn token_of(link: &str) -> String {
    link.split(['#']).nth(1).unwrap_or_else(|| link.rsplit('/').next().unwrap()).trim().to_string()
}

fn session(a: &Answer) -> Option<String> {
    a.headers.iter().filter(|h| h.0 == "set-cookie").find_map(|h| h.1.strip_prefix("excalipanel-session=")).map(|c| c.split(';').next().unwrap().to_string()).filter(|c| !c.is_empty())
}

/// Chooses a password with a link, and is signed in by that.
fn chooses(s: &Server, link: &str, name: &str, password: &str) -> User {
    let a = post(s, "choose", json!({ "token": token_of(link), "name": name, "password": password }));
    let token = session(&a).unwrap_or_else(|| panic!("{} {}", a.status, a.text));
    let id = http("GET", &format!("{}/api/me", s.address), &[("authorization", &format!("Bearer {token}"))], None).ok()["user"].as_str().unwrap().to_string();
    User { id, token, address: s.address.clone() }
}

fn olga(s: &Server) -> User {
    chooses(s, &s.s.first_account().unwrap().expect("nobody was here yet"), "Olga", GOOD)
}

/// What's mailed within a moment, as some of it is done after the answer.
fn mailed(s: &Server, b: &Mailbox, subject: &str) -> String {
    for _ in 0..200 {
        s.s.send_mail().unwrap();
        if let Some(m) = b.all.lock().unwrap().iter().rev().find(|m| m.subject == subject) {
            return m.text.clone();
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("no mail: {subject}");
}

fn signs_in(s: &Server, email: &str, password: &str) -> Answer {
    post(s, "sign-in", json!({ "email": email, "password": password, "way": { "next": "/account" } }))
}

/// Whoever runs it is the first, makes an account for somebody else, and they get in with it.
#[test]
fn the_first_one_and_the_next() {
    let s = server("accounts-first", |_| {});
    let link = s.s.first_account().unwrap().unwrap();
    // it says another one each time it's started, and only the last counts
    let again = s.s.first_account().unwrap().unwrap();
    assert_ne!(link, again);
    assert_eq!(post(&s, "look", json!({ "token": token_of(&link) })).status, 409);
    assert_eq!(post(&s, "look", json!({ "token": token_of(&again) })).ok(), json!({ "email": "olga@example.com", "name": "olga", "new": true }));
    let olga = chooses(&s, &again, "Olga", GOOD);
    assert_eq!(s.s.first_account().unwrap(), None);
    assert_eq!(post(&s, "look", json!({ "token": token_of(&again) })).status, 409, "it works once");

    let made = olga.send("POST", "/accounts", Some(json!({ "email": " Ann@Example.com ", "name": "Ann" })));
    let link = made.ok()["address"].as_str().unwrap().to_string();
    assert!(link.contains("/sign-in/password#"), "what lets somebody in is in no log of a proxy: {link}");
    assert_eq!(olga.send("POST", "/accounts", Some(json!({ "email": "ann@example.com", "name": "Ann" }))).status, 409);
    assert_eq!(signs_in(&s, "ann@example.com", "").status, 403, "there's no password yet");
    let ann = chooses(&s, &link, "Ann Miller", OTHER);
    let a = signs_in(&s, "ANN@example.com", OTHER);
    assert_eq!((a.status, a.json["to"].as_str()), (200, Some("/account")));
    assert_eq!(ann.get("/me").ok()["name"], "Ann Miller");
    let o = ann.organization("Acme");
    assert_eq!(ann.get(&format!("/organizations/{o}")).status, 200);
    // what's kept isn't what was typed
    let kept: String = s.s.store.db().query_row("SELECT password FROM accounts WHERE email = 'ann@example.com'", [], |r| r.get(0)).unwrap();
    assert!(kept.starts_with("$argon2id$") && !kept.contains(OTHER));
    // others aren't told that there's a list
    assert_eq!((ann.get("/accounts").status, ann.send("POST", "/accounts", Some(json!({ "email": "x@example.com", "name": "X" }))).status), (404, 404));
    assert_eq!(olga.get("/accounts").ok().as_array().unwrap().len(), 2);
}

/// An address is what invitations and more go by, so nobody gets an account for one that they only say is theirs.
#[test]
fn an_address_has_to_be_known_as_theirs() {
    let post_ = Arc::new(Mailbox::default());
    let p = post_.clone();
    let s = server("accounts-addresses", move |c| c.mail = Some(p));
    let olga = olga(&s);
    let eve = chooses(&s, olga.send("POST", "/accounts", Some(json!({ "email": "eve@example.com", "name": "Eve", "by_hand": true }))).ok()["address"].as_str().unwrap(), "Eve", GOOD);
    let o = eve.organization("Evil");
    // she invites somebody else, and takes the address of the invitation for herself
    let i = eve.send("POST", &format!("/organizations/{o}/invitations"), Some(json!({ "emails": ["boss@bigcorp.example"], "role": "viewer", "everywhere": "view" }))).ok();
    assert_eq!(i[0]["address"], Value::Null, "it was mailed");
    let by_hand = eve.send("POST", &format!("/organizations/{o}/invitations/{}/again", i[0]["id"].as_str().unwrap()), Some(json!({ "byHand": true })));
    let link = by_hand.ok()["address"].as_str().expect("one to pass on").to_string();
    let a = post(&s, "look", json!({ "token": token_of(&link) }));
    assert_eq!(a.status, 403, "{}", a.text);
    assert_eq!(post(&s, "choose", json!({ "token": token_of(&link), "name": "Boss", "password": OTHER })).status, 403);
    assert_eq!(s.s.accounts().unwrap().len(), 2);

    // what came by mail is theirs
    s.pass(DAY);
    eve.send("POST", &format!("/organizations/{o}/invitations"), Some(json!({ "emails": ["ben@example.com"], "role": "editor", "everywhere": "edit" }))).ok();
    s.s.send_mail().unwrap();
    let mail = post_.take().into_iter().find(|m| m.to == "ben@example.com").unwrap();
    let link = mail.text.lines().find(|l| l.contains("/invitations/")).unwrap().to_string();
    let ben = chooses(&s, &link, "Ben", OTHER);
    assert_eq!(ben.get("/me").ok()["email"], "ben@example.com");
    ben.send("POST", &format!("/invitations/{}", token_of(&link)), Some(json!({}))).ok();
    assert_eq!(ben.get(&format!("/organizations/{o}")).status, 200);
    // and it doesn't make a second one, or another password for the first
    assert_eq!(post(&s, "choose", json!({ "token": token_of(&link), "name": "Eve", "password": GOOD })).status, 409);
    assert_eq!(signs_in(&s, "ben@example.com", OTHER).status, 200);
}

/// Whoever runs the server is believed, so what they pass on by hand is good for an account. What others get for the same invitation isn't.
#[test]
fn whoever_runs_it_can_pass_on_by_hand() {
    let s = server("accounts-by-hand", |_| {});
    let olga = olga(&s);
    let o = olga.organization("Home");
    let i = olga.send("POST", &format!("/organizations/{o}/invitations"), Some(json!({ "emails": ["ann@example.com"], "role": "admin", "everywhere": "edit" }))).ok();
    let first = i[0]["address"].as_str().unwrap().to_string();
    let ann = chooses(&s, &first, "Ann", GOOD);
    ann.send("POST", &format!("/invitations/{}", token_of(&first)), Some(json!({}))).ok();
    // she's an admin of the organization, and not of the server
    let i = olga.send("POST", &format!("/organizations/{o}/invitations"), Some(json!({ "emails": ["cleo@example.com"], "role": "viewer", "everywhere": "view" }))).ok();
    let hers = ann.send("POST", &format!("/organizations/{o}/invitations/{}/again", i[0]["id"].as_str().unwrap()), Some(json!({ "byHand": true }))).ok();
    assert_eq!(post(&s, "look", json!({ "token": token_of(hers["address"].as_str().unwrap()) })).status, 403);
    assert_eq!(post(&s, "look", json!({ "token": token_of(i[0]["address"].as_str().unwrap()) })).status, 200);
}

/// Nobody finds out by what's answered who has an account, or tries for long.
#[test]
fn guessing_leads_nowhere() {
    let s = server("accounts-guessing", |_| {});
    let olga = olga(&s);
    let (wrong, nobody) = (signs_in(&s, "olga@example.com", "not the one, no"), signs_in(&s, "nobody@example.com", GOOD));
    assert_eq!((wrong.status, &wrong.json), (nobody.status, &nobody.json));
    assert_eq!(wrong.status, 403);
    for _ in 0..7 {
        signs_in(&s, "olga@example.com", "not the one, no");
    }
    assert_eq!(signs_in(&s, "olga@example.com", GOOD).status, 429, "not even with the right one, or it would tell");
    assert_eq!(olga.get("/me").status, 200, "what's open stays open");
    s.pass(16 * 60 * 1000);
    assert_eq!(signs_in(&s, "olga@example.com", GOOD).status, 200);
    // a page of somebody else can't sign anybody in
    let body = json!({ "email": "olga@example.com", "password": GOOD });
    assert_eq!(post_from(&s, "sign-in", body.clone(), &[]).status, 403);
    assert!(post_from(&s, "sign-in", body, &[]).header("set-cookie").is_none());
    // and it only goes on to pages of this server
    for next in ["https://evil.example", "//evil.example", "/\\evil.example"] {
        assert_eq!(post(&s, "sign-in", json!({ "email": "olga@example.com", "password": GOOD, "way": { "next": next } })).ok()["to"], "/", "{next}");
    }
    let long = "x".repeat(50_000);
    assert_eq!(signs_in(&s, "olga@example.com", &long).status, 403);
    assert_eq!(signs_in(&s, "olga@example.com' OR 1=1 --", GOOD).status, 403);
}

/// Changing it ends what's open elsewhere, and so does choosing another by mail.
#[test]
fn another_password() {
    let mails = Arc::new(Mailbox::default());
    let p = mails.clone();
    let s = server("accounts-another", move |c| c.mail = Some(p));
    let olga = olga(&s);
    let elsewhere = session(&signs_in(&s, "olga@example.com", GOOD)).unwrap();
    let is_in = |t: &str| http("GET", &format!("{}/api/me", s.address), &[("authorization", &format!("Bearer {t}"))], None).status == 200;
    assert!(is_in(&elsewhere));
    assert_eq!(olga.send("POST", "/accounts/password", Some(json!({ "old": "wrong", "new": OTHER }))).status, 403);
    assert_eq!(olga.send("POST", "/accounts/password", Some(json!({ "old": GOOD, "new": "olga123456" }))).status, 400);
    assert_eq!(olga.send("POST", "/accounts/password", Some(json!({ "old": GOOD, "new": OTHER }))).status, 204);
    assert!(!is_in(&elsewhere) && is_in(&olga.token), "only this one stays");
    assert_eq!((signs_in(&s, "olga@example.com", GOOD).status, signs_in(&s, "olga@example.com", OTHER).status), (403, 200));

    // forgotten: the answer is the same for whoever isn't there
    assert_eq!((post(&s, "forgot", json!({ "email": "olga@example.com" })).status, post(&s, "forgot", json!({ "email": "nobody@example.com" })).status), (204, 204));
    let text = mailed(&s, &mails, "A new password");
    let all = mails.take();
    assert_eq!(all.iter().map(|m| (m.to.as_str(), m.subject.as_str())).collect::<Vec<_>>(), [("olga@example.com", "Your password was changed"), ("olga@example.com", "A new password")]);
    let link = text.lines().find(|l| l.contains('#')).unwrap().to_string();
    assert_eq!(signs_in(&s, "olga@example.com", OTHER).status, 200, "until then the old one is good");
    let again = chooses(&s, &link, "Olga", GOOD);
    assert!(!is_in(&olga.token) && is_in(&again.token));
    // one that wasn't used runs out
    post(&s, "forgot", json!({ "email": "olga@example.com" }));
    mails.take();
    let link = mailed(&s, &mails, "A new password").lines().find(|l| l.contains('#')).unwrap().to_string();
    s.pass(61 * 60 * 1000);
    assert_eq!(post(&s, "choose", json!({ "token": token_of(&link), "password": OTHER })).status, 409);
}

/// One that's turned off ends everything that's open with it.
#[test]
fn turned_off() {
    let s = server("accounts-off", |_| {});
    let olga = olga(&s);
    let link = olga.send("POST", "/accounts", Some(json!({ "email": "ann@example.com", "name": "Ann" }))).ok()["address"].as_str().unwrap().to_string();
    let ann = chooses(&s, &link, "Ann", OTHER);
    let o = ann.organization("Acme");
    let l = ann.landscape(&o);
    let hears = ann.listen(&l, 1);
    let spare = olga.send("POST", &format!("/accounts/{}/link", ann.id), Some(json!({}))).ok()["address"].as_str().unwrap().to_string();
    assert_eq!(olga.send("PATCH", &format!("/accounts/{}", olga.id), Some(json!({ "off": true }))).status, 409, "nobody shuts themselves out");
    assert_eq!(olga.send("PATCH", &format!("/accounts/{}", ann.id), Some(json!({ "off": true }))).status, 204);
    assert!(hears.closes());
    assert_eq!((ann.get("/me").status, signs_in(&s, "ann@example.com", OTHER).status), (401, 403));
    assert_eq!(post(&s, "choose", json!({ "token": token_of(&spare), "password": GOOD })).status, 409, "a link from before is no way around it");
    assert_eq!(olga.send("PATCH", &format!("/accounts/{}", ann.id), Some(json!({ "off": false }))).status, 204);
    assert_eq!(signs_in(&s, "ann@example.com", OTHER).status, 200);
    let kinds: Vec<String> = olga.get("/operations").ok()["record"].as_array().unwrap().iter().map(|e| e["kind"].as_str().unwrap().to_string()).collect();
    for k in ["account.made", "account.password-reset", "account.turned-off", "account.turned-on"] {
        assert!(kinds.iter().any(|x| x == k), "{k} is in the record: {kinds:?}");
    }
}

/// The app waits while somebody signs in with their browser, as with a provider.
#[test]
fn the_app_gets_its_session() {
    use base64::Engine;
    use sha2::Digest;
    let s = server("accounts-app", |_| {});
    olga(&s);
    let verifier = "a-verifier-that-nobody-else-has-0123456789";
    let challenge = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sha2::Sha256::digest(verifier));
    let way = format!("app=40123&state=state-of-the-app-0123456789&challenge={challenge}&device=Excalipanel+on+Linux");
    let a = http("GET", &format!("{}/sign-in?{way}", s.address), &[], None);
    assert_eq!(a.header("location"), Some(format!("/sign-in/choose?{way}").as_str()));
    let way = json!({ "app": "40123", "state": "state-of-the-app-0123456789", "challenge": challenge, "device": "Excalipanel on Linux" });
    let a = post(&s, "sign-in", json!({ "email": "olga@example.com", "password": GOOD, "way": way }));
    assert!(session(&a).is_none(), "the browser itself isn't signed in by that");
    let to = a.ok()["to"].as_str().unwrap().to_string();
    assert!(to.starts_with("http://127.0.0.1:40123/signed-in?code="), "{to}");
    let code = to.split("code=").nth(1).unwrap().split('&').next().unwrap();
    let hand = |v: &str| http("POST", &format!("{}/api/sessions/app", s.address), &[], Some(("application/json", json!({ "code": code, "verifier": v }).to_string().as_bytes())));
    let token = hand(verifier).ok()["token"].as_str().unwrap().to_string();
    assert_eq!(http("GET", &format!("{}/api/me", s.address), &[("authorization", &format!("Bearer {token}"))], None).ok()["name"], "Olga");
    assert_eq!(hand(verifier).status, 401, "once");
    let bad = json!({ "email": "olga@example.com", "password": GOOD, "way": { "app": "22", "state": "x", "challenge": "y" } });
    assert_eq!(post(&s, "sign-in", bad).status, 400);
}

/// With a provider there are none unless they're wanted, and then the two don't get mixed up.
#[test]
fn next_to_a_provider() {
    let s = Server::start("accounts-none");
    assert_eq!(signs_in(&s, "ann@example.com", GOOD).status, 404);
    assert!(http("GET", &format!("{}/sign-in", s.address), &[], None).header("location").unwrap().starts_with(&s.idp.address));

    let s = Server::with(folder("accounts-both"), |c| {
        c.accounts = true;
        c.operators = vec!["olga@example.com".into()];
    });
    let olga = s.user("Olga");
    let link = olga.send("POST", "/accounts", Some(json!({ "email": "ann@example.com", "name": "Ann" }))).ok()["address"].as_str().unwrap().to_string();
    chooses(&s, &link, "Ann", GOOD);
    let a = http("GET", &format!("{}/sign-in?next=/x", s.address), &[], None);
    assert_eq!(a.header("location"), Some("/sign-in/choose?next=/x"), "it's asked which way");
    // by the provider she'd be somebody else with the same address
    *s.idp.next.lock().unwrap() = Some(person("Ann"));
    let a = s.browser(person("Ann"), "/sign-in?with=provider").0;
    assert_eq!(a.status, 403);
    assert!(a.json["message"].as_str().unwrap().contains("has an account with a password here"));
    let (a, _) = s.browser(person("Ben"), "/sign-in?with=provider&next=/y");
    assert_eq!(a.header("location"), Some("/y"));
}

/// Somebody who does without their provider from now on keeps everything.
#[test]
fn from_a_provider_to_accounts() {
    let mut s = Server::start("accounts-move");
    let (ann, ben) = (s.user("Ann"), s.user("Ben"));
    let o = ann.organization("Acme");
    let l = ann.landscape(&o);
    s.join(&o, &ben, "editor", "edit");
    let mut c = s.s.config.clone();
    (c.provider, c.accounts) = (None, true);
    let next = excalipanel_service::Service::beside(c, s.s.clock.clone()).unwrap();
    let all = next.accounts_from_provider().unwrap();
    assert_eq!(all.iter().map(|a| a.0.as_str()).collect::<Vec<_>>(), ["ann@example.com", "ben@example.com"]);
    assert!(next.accounts_from_provider().unwrap().is_empty(), "again does nothing");
    s.serve(next);
    let again = chooses(&s, &all[0].1, "Ann", GOOD);
    assert_eq!(again.id, ann.id);
    assert_eq!(again.get(&format!("/landscapes/{l}")).status, 200);
    chooses(&s, &all[1].1, "Ben", OTHER).get(&format!("/landscapes/{l}")).ok();
}
