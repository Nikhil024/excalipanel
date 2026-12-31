//! What a review of accounts, Postgres and what's new in links and the API looked for. Most of them showed
//! a defect that's gone since. The others held, and two only measure.

mod support;
use base64::Engine;
use excalidraw_rs::architecture::for_a_server;
use excalidraw_rs::architecture_ui::example;
use excalipanel_service::config::Config;
use excalipanel_service::mail::Mailbox;
use excalipanel_service::sql::Address;
use serde_json::{Value, json};
use sha2::Digest;
use std::sync::Arc;
use std::time::{Duration, Instant};
use support::company::company_with;
use support::*;

const GOOD: &str = "four words are fine";
const OTHER: &str = "quite another one here";
const VERIFIER: &str = "a-verifier-that-nobody-else-knows-and-that-is-long-enough";
const MINUTE: i64 = 60 * 1000;

fn server(name: &str, change: impl FnOnce(&mut Config)) -> Server {
    Server::with(folder(name), |c| {
        c.provider = None;
        c.accounts = true;
        c.operators = vec!["olga@example.com".into()];
        change(c);
    })
}

fn post_from(s: &Server, path: &str, body: Value, from: Option<&str>) -> Answer {
    let mut headers = vec![("x-excalipanel", "1")];
    headers.extend(from.map(|f| ("x-forwarded-for", f)));
    http("POST", &format!("{}/api/accounts/{path}", s.address), &headers, Some(("application/json", body.to_string().as_bytes())))
}

fn post(s: &Server, path: &str, body: Value) -> Answer {
    post_from(s, path, body, None)
}

fn token_of(link: &str) -> String {
    link.split('#').nth(1).unwrap_or_else(|| link.rsplit('/').next().unwrap()).trim().to_string()
}

fn session(a: &Answer) -> Option<String> {
    a.headers.iter().filter(|h| h.0 == "set-cookie").find_map(|h| h.1.strip_prefix("excalipanel-session=")).map(|c| c.split(';').next().unwrap().to_string()).filter(|c| !c.is_empty())
}

fn user_with(s: &Server, token: String) -> User {
    let id = http("GET", &format!("{}/api/me", s.address), &[("authorization", &format!("Bearer {token}"))], None).ok()["user"].as_str().unwrap().to_string();
    User { id, token, address: s.address.clone() }
}

fn chooses(s: &Server, link: &str, name: &str, password: &str) -> User {
    let a = post(s, "choose", json!({ "token": token_of(link), "name": name, "password": password }));
    user_with(s, session(&a).unwrap_or_else(|| panic!("{} {}", a.status, a.text)))
}

fn olga(s: &Server) -> User {
    chooses(s, &s.s.first_account().unwrap().expect("nobody was here yet"), "Olga", GOOD)
}

fn account(s: &Server, by: &User, name: &str) -> User {
    let email = format!("{}@example.com", name.to_lowercase());
    let link = by.send("POST", "/accounts", Some(json!({ "email": email, "name": name, "by_hand": true }))).ok()["address"].as_str().unwrap().to_string();
    chooses(s, &link, name, GOOD)
}

fn turn(by: &User, who: &str, off: bool) {
    assert_eq!(by.send("PATCH", &format!("/accounts/{who}"), Some(json!({ "off": off }))).status, 204);
}

fn challenge() -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sha2::Sha256::digest(VERIFIER))
}

/// Signs in for the app that waits, and gives the code that it gets.
fn code_for_app(s: &Server, email: &str) -> String {
    let way = json!({ "app": "40123", "state": "state-of-the-app-0123456789", "challenge": challenge(), "device": "Excalipanel" });
    let to = post(s, "sign-in", json!({ "email": email, "password": GOOD, "way": way })).ok()["to"].as_str().unwrap().to_string();
    to.split("code=").nth(1).unwrap().split('&').next().unwrap().to_string()
}

fn redeems(s: &Server, code: &str) -> Answer {
    http("POST", &format!("{}/api/sessions/app", s.address), &[], Some(("application/json", json!({ "code": code, "verifier": VERIFIER }).to_string().as_bytes())))
}

// ------------------------------------------------------------------ turned off

/// Mended: a code for the app from before still becomes a session after the account was turned off, and that's good for a month and more.
#[test]
fn a_code_for_the_app_is_no_good_once_the_account_is_off() {
    let s = server("review-off-code", |_| {});
    let olga = olga(&s);
    let ann = account(&s, &olga, "Ann");
    let o = ann.organization("Acme");
    let code = code_for_app(&s, "ann@example.com");
    turn(&olga, &ann.id, true);
    let a = redeems(&s, &code);
    if a.status == 200 {
        let again = User { token: a.json["token"].as_str().unwrap().into(), ..ann };
        let sees = || again.get(&format!("/organizations/{o}")).status;
        let now = sees();
        // it only has to be used now and then
        let later: Vec<u16> = (0..4).map(|_| { s.pass(5 * DAY); sees() }).collect();
        panic!("she's in although she's turned off: {now}, and in the 20 days after it {later:?}");
    }
}

/// Mended: the same with another password. Whoever had the old one gets a session by it that the change should have ended.
#[test]
fn a_code_for_the_app_is_no_good_after_another_password() {
    let s = server("review-password-code", |_| {});
    let olga = olga(&s);
    let ann = account(&s, &olga, "Ann");
    let code = code_for_app(&s, "ann@example.com");
    assert_eq!(ann.send("POST", "/accounts/password", Some(json!({ "old": GOOD, "new": OTHER }))).status, 204);
    assert_eq!(redeems(&s, &code).status, 401, "whoever knew the old password is in with a new session");
}

/// Mended: an assistant goes on reading and writing in the name of somebody who's turned off.
#[test]
fn an_assistant_ends_with_the_account() {
    let s = server("review-off-assistant", |_| {});
    let olga = olga(&s);
    let ann = account(&s, &olga, "Ann");
    let o = ann.organization("Acme");
    let l = ann.landscape(&o);
    let domain = ann.open(&l).p.model.domains.keys().next().unwrap().clone();
    ann.send("PATCH", &format!("/organizations/{o}"), Some(json!({ "settings": { "assistants": "write" } }))).ok();
    let back = "http://127.0.0.1:43111/callback";
    let b = json!({ "client_name": "Helper", "redirect_uris": [back] }).to_string();
    let client = http("POST", &format!("{}/oauth/register", s.address), &[], Some(("application/json", b.as_bytes()))).ok()["client_id"].as_str().unwrap().to_string();
    let yes = json!({ "client": client, "back": back, "challenge": challenge(), "organization": o, "landscapes": null, "write": true, "days": 30 });
    let code = ann.send("POST", "/assistants", Some(yes)).ok()["code"].as_str().unwrap().to_string();
    let form = |f: &[(&str, &str)]| http("POST", &format!("{}/oauth/token", s.address), &[], Some(("application/x-www-form-urlencoded", serde_urlencoded::to_string(f).unwrap().as_bytes())));
    let t = form(&[("grant_type", "authorization_code"), ("client_id", &client), ("code", &code), ("redirect_uri", back), ("code_verifier", VERIFIER)]).ok();
    turn(&olga, &ann.id, true);
    assert_eq!(ann.get("/me").status, 401);
    // also a token that's made only now
    let next = form(&[("grant_type", "refresh_token"), ("client_id", &client), ("refresh_token", t["refresh_token"].as_str().unwrap())]);
    let token = next.json["access_token"].as_str().unwrap_or(t["access_token"].as_str().unwrap()).to_string();
    let change = json!({ "action": "create", "kind": "object", "fields": { "name": "Made after she left", "type": "system", "parent": domain } });
    let ask = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "change_model", "arguments": { "project": l, "changes": [change] } } }).to_string();
    let a = http("POST", &format!("{}/mcp", s.address), &[("authorization", &format!("Bearer {token}")), ("accept", "application/json, text/event-stream")], Some(("application/json", ask.as_bytes())));
    let made = s.s.hub.look(&l, |x| x.project().model.objects.values().any(|o| o.name == "Made after she left")).unwrap();
    assert!(next.status != 200 && a.status == 401 && !made, "refreshing gives {}, changing gives {}, and it was made: {made}", next.status, a.status);
}

/// Mended: by the single sign-on of an organization somebody who's turned off is the same person again.
#[test]
fn single_sign_on_is_no_way_around_being_turned_off() {
    let c = company_with("review-off-sso", |c| c.accounts = true);
    let idp = c.with_sso();
    let link = c.s.s.add_account("gina@example.com", "Gina", true).unwrap().unwrap();
    let gina = chooses(&c.s, &link, "Gina", GOOD);
    c.s.join(&c.o, &gina, "editor", "edit");
    c.s.s.turn_account(&gina.id, true).unwrap();
    assert_eq!(gina.get("/me").status, 401);
    match c.s.by_sso(&c.o, &idp.says(&c.s, &c.o, "gina@example.com", "Gina")) {
        Err(a) => assert!(a.status >= 400),
        Ok(u) => panic!("the same account: {}, and it opens the landscape: {}", u.id == gina.id, u.get(&format!("/landscapes/{}/project", c.l)).status),
    }
}

// ------------------------------------------------------------------ who has an account

/// Mended: whoever may invite finds out who has an account on this server, in whatever organization.
#[test]
fn an_invitation_does_not_tell_who_has_an_account() {
    let s = server("review-who", |_| {});
    let olga = olga(&s);
    account(&s, &olga, "Ann");
    let eve = account(&s, &olga, "Eve");
    let o = eve.organization("Evil");
    let all = eve.send("POST", &format!("/organizations/{o}/invitations"), Some(json!({ "emails": ["ann@example.com", "nobody@example.com"], "role": "viewer", "everywhere": "view" }))).ok();
    let told: Vec<(u16, String)> = (0..2).map(|i| {
        let a = post(&s, "look", json!({ "token": token_of(all[i]["address"].as_str().unwrap()) }));
        (a.status, a.json["message"].as_str().unwrap_or_default().replace("ann@example.com", "X").replace("nobody@example.com", "X"))
    }).collect();
    assert_eq!(told[0], told[1], "she has never met Ann, and knows now that there's an account for her address");
}

/// Shows how long it takes to ask for another password, with and without an account. It says, and doesn't judge: run it with `--nocapture`.
#[test]
#[ignore = "it measures"]
fn how_long_asking_for_a_password_takes() {
    let mails = Arc::new(Mailbox::default());
    let s = server("review-time", move |c| c.mail = Some(mails));
    olga(&s);
    let mut took: [Vec<Duration>; 2] = Default::default();
    for n in 0..60 {
        if n % 6 == 0 {
            s.pass(16 * MINUTE);
        }
        for (i, who) in ["olga", "nobody"].iter().enumerate() {
            let t = Instant::now();
            assert_eq!(post(&s, "forgot", json!({ "email": format!("{who}@example.com") })).status, 204);
            took[i].push(t.elapsed());
        }
    }
    took.iter_mut().for_each(|t| t.sort());
    println!("with an account {:?} to {:?}, without {:?} to {:?} (the middle half)", took[0][15], took[0][45], took[1][15], took[1][45]);
}

// ------------------------------------------------------------------ guessing

/// Mended: whoever has many addresses keeps somebody out for as long as they like, also from where that one always is.
#[test]
fn others_cannot_keep_somebody_out() {
    let s = server("review-kept-out", |_| {});
    olga(&s);
    // 25 lines of one network that anybody can have for nothing, each with 8 tries
    std::thread::scope(|x| {
        for t in 0..5 {
            let s = &s;
            x.spawn(move || (0..40).for_each(|n| drop(post_from(s, "sign-in", json!({ "email": "olga@example.com", "password": "not the one, no" }), Some(&format!("2001:db8:0:{:x}::1", t * 5 + n / 8))))));
        }
    });
    let a = post_from(&s, "sign-in", json!({ "email": "olga@example.com", "password": GOOD }), Some("203.0.113.7"));
    assert_eq!(a.status, 200, "the right password from her own place: {}", a.text);
}

/// Many at once don't get more tries than one after the other.
#[test]
fn many_guesses_at_once_are_counted() {
    let s = server("review-at-once", |_| {});
    olga(&s);
    let all: Vec<u16> = std::thread::scope(|x| {
        let l: Vec<_> = (0..30).map(|_| x.spawn(|| post_from(&s, "sign-in", json!({ "email": "olga@example.com", "password": "not the one, no" }), Some("203.0.113.9")).status)).collect();
        l.into_iter().map(|t| t.join().unwrap()).collect()
    });
    assert_eq!((all.iter().filter(|s| **s == 403).count(), all.iter().filter(|s| **s == 429).count()), (8, 22));
    // other addresses of the same line are the same place
    assert_eq!(post_from(&s, "sign-in", json!({ "email": "a@example.com", "password": GOOD }), Some("2001:db8:1:1::1")).status, 403);
    for n in 0..7 {
        post_from(&s, "sign-in", json!({ "email": "a@example.com", "password": GOOD }), Some(&format!("2001:db8:1:1::{n}")));
    }
    assert_eq!(post_from(&s, "sign-in", json!({ "email": "a@example.com", "password": GOOD }), Some("2001:db8:1:1:ffff::1")).status, 429);
}

/// Shows how many passwords are looked at together if those who guess hang up at once. It's to be 4, as each takes 19 MB. Run it by itself, with
/// `--nocapture` and `MALLOC_MMAP_THRESHOLD_=1000000`, so that what's given back is seen at once.
#[test]
#[ignore = "it measures"]
fn hanging_up_does_not_get_around_how_many_are_looked_at_together() {
    use std::io::Write;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    let s = server("review-hang-up", |_| {});
    olga(&s);
    let at = s.address.strip_prefix("http://").unwrap().to_string();
    let guess = |n: usize| {
        let body = json!({ "email": format!("p{n}@example.com"), "password": GOOD }).to_string();
        format!("POST /api/accounts/sign-in HTTP/1.1\r\nhost: {at}\r\nx-excalipanel: 1\r\nx-forwarded-for: 203.0.113.{n}\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{body}", body.len())
    };
    let has = || std::fs::read_to_string("/proc/self/statm").unwrap().split(' ').nth(1).unwrap().parse::<u64>().unwrap() * 4 / 1024;
    let round = |hangs_up: bool| {
        let (done, most) = (AtomicBool::new(false), AtomicU64::new(0));
        let before = has();
        std::thread::scope(|x| {
            x.spawn(|| while !done.load(Ordering::SeqCst) {
                most.fetch_max(has(), Ordering::SeqCst);
            });
            let all: Vec<_> = (0..200).map(|n| {
                let mut c = std::net::TcpStream::connect(&at).unwrap();
                c.write_all(guess(n).as_bytes()).unwrap();
                std::thread::sleep(Duration::from_millis(2));
                if hangs_up {
                    let _ = c.shutdown(std::net::Shutdown::Both);
                }
                c
            }).collect();
            std::thread::sleep(Duration::from_secs(6));
            drop(all);
            done.store(true, Ordering::SeqCst);
        });
        (most.into_inner() - before) / 19
    };
    let gone = round(true);
    s.pass(16 * MINUTE);
    println!("passwords looked at together: about {gone} if 200 hang up, {} if they wait for the answer", round(false));
}

/// A link that's used by several at once makes one password.
#[test]
fn a_link_that_is_raced_works_once() {
    let s = server("review-race", |_| {});
    let olga = olga(&s);
    let link = olga.send("POST", "/accounts", Some(json!({ "email": "ann@example.com", "name": "Ann" }))).ok()["address"].as_str().unwrap().to_string();
    let all: Vec<u16> = std::thread::scope(|x| {
        let l: Vec<_> = (0..4).map(|n| { let (s, link) = (&s, &link); x.spawn(move || post(s, "choose", json!({ "token": token_of(link), "name": "Ann", "password": format!("{GOOD} {n}") })).status) }).collect();
        l.into_iter().map(|t| t.join().unwrap()).collect()
    });
    assert_eq!(all.iter().filter(|s| **s == 200).count(), 1, "{all:?}");
    assert!(all.iter().all(|s| [200, 409].contains(s)), "{all:?}");
}

// ------------------------------------------------------------------ next to a provider

/// Mended: an account is made for an address that somebody uses with the provider. From then on there are two of them, and it can't be undone.
#[test]
fn an_account_does_not_make_a_second_person() {
    let s = Server::with(folder("review-two"), |c| {
        c.accounts = true;
        c.operators = vec!["olga@example.com".into()];
    });
    let (olga, ann) = (s.user("Olga"), s.browser_user("Ann"));
    let o = ann.organization("Acme");
    let a = olga.send("POST", "/accounts", Some(json!({ "email": "ann@example.com", "name": "Ann" })));
    if a.status == 201 {
        let twin = chooses(&s, a.json["address"].as_str().unwrap(), "Ann", GOOD);
        let sees = twin.get(&format!("/organizations/{o}")).status;
        // by the provider she's who she was, whatever becomes of the account
        s.s.turn_account(&twin.id, true).unwrap();
        let (_, cookies) = s.browser(person("Ann"), "/sign-in?with=provider");
        let still = cookies.iter().any(|c| c.0 == "excalipanel-session" && !c.1.is_empty());
        let moves = s.s.accounts_from_provider().map(|l| l.len()).map_err(|e| e.to_string());
        panic!("somebody else: {}, who sees her organization: {sees}. In by the provider after the account was turned off: {still}. Moving to accounts later: {moves:?}", twin.id != ann.id);
    }
}

/// Mended: somebody whom the provider calls something else by now is there twice, which ends moving to accounts for all, without a way on.
#[test]
fn moving_to_accounts_gets_past_somebody_who_is_there_twice() {
    let s = Server::with(folder("review-twice"), |c| c.accounts = true);
    // as with Dex on a NAS, after `remove` and `person` for the same address
    s.s.known_user("https://nas/dex", "first", "ann@example.com", Some("Ann")).unwrap();
    s.s.known_user("https://nas/dex", "second", "ann@example.com", Some("Ann")).unwrap();
    s.s.known_user("https://nas/dex", "ben", "ben@example.com", Some("Ben")).unwrap();
    let done = s.s.accounts_from_provider();
    assert!(done.is_ok(), "{}", done.unwrap_err());
}

/// A password is no way around the single sign-on that an organization needs.
#[test]
fn a_password_does_not_get_around_required_single_sign_on() {
    let c = company_with("review-required", |c| c.accounts = true);
    let idp = c.with_sso();
    let link = c.s.s.add_account("gina@example.com", "Gina", true).unwrap().unwrap();
    let gina = chooses(&c.s, &link, "Gina", GOOD);
    c.s.join(&c.o, &gina, "editor", "edit");
    assert_eq!(gina.get(&format!("/landscapes/{}", c.l)).status, 200);
    assert!(c.s.prove(&c.o, &c.ann, &idp.says(&c.s, &c.o, "ann@example.com", "Ann")).0.header("location").is_some());
    c.ann.send("PATCH", &c.at("/sso"), Some(json!({ "required": true, "recovery": [c.ann.id] }))).ok();
    assert_eq!(gina.get(&format!("/landscapes/{}", c.l)).json["error"], "sso");
    let again = user_with(&c.s, session(&post(&c.s, "sign-in", json!({ "email": "gina@example.com", "password": GOOD }))).unwrap());
    assert_eq!(again.get(&format!("/landscapes/{}", c.l)).json["error"], "sso");
}

// ------------------------------------------------------------------ Postgres

/// Mended: what's after an @ in the password is said, as if it were of the name of the computer.
#[test]
fn a_wrong_address_of_a_database_never_tells_the_password() {
    let mut told = vec![];
    for at in ["postgres://ann:abc?s3cret@db.example.com/x", "postgres://ann:abc?s3cret=1@db.example.com/x", "postgres://ann:abc/s3cret@db.example.com/x", "postgres://ann:abc#s3cret@db.example.com/x", "postgres://ann:abc@s3cret@db.example.com/x", "postgres://ann:abc&s3cret@db.example.com/x", "postgres://ann:abc%s3cret@db.example.com/x", "postgres://ann:abc:s3cret@db.example.com/x"] {
        let said = Address::read(at, None).map_or_else(|e| e, |a| format!("{a} {a:?}"));
        if said.contains("s3cret") {
            told.push((at, said));
        }
    }
    assert!(told.is_empty(), "{told:#?}");
}

/// Mended: a database at an address of IPv6 is taken for one right next to the server, so nobody is told that it isn't looked at who answers.
#[test]
fn a_database_far_away_by_ipv6_is_not_trusted_silently() {
    for at in ["postgres://ann:x@198.51.100.7/x?sslmode=require", "postgres://ann:x@[2001:db8::7]/x?sslmode=require", "postgres://ann:x@[2001:db8::7]/x?sslmode=disable"] {
        assert!(Address::read(at, None).unwrap().is_trusting(), "{at}");
    }
}

// ------------------------------------------------------------------ what goes to a server

/// Mended: a key goes along if it's written into something that's called `id`, such as a label with that name, and then everywhere else too.
#[test]
fn a_key_in_a_label_called_id_does_not_go_along() {
    let mut p = example();
    let key = "sk_4fGh7Kq2Lm9Np3Rs5T";
    let id = p.model.objects.values().find(|o| o.name == "Shop").unwrap().id.clone();
    let mut o = (*p.model.objects[&id]).clone();
    o.caption = key.into();
    o.labels.insert("other".into(), key.into());
    p.model.objects.insert(id.clone(), o.clone().into());
    assert!(!serde_json::to_string(&for_a_server(&p, &[], false).unwrap().0.model).unwrap().contains(key), "it's taken out as such");
    o.labels.insert("id".into(), key.into());
    p.model.objects.insert(id.clone(), o.into());
    let sent = for_a_server(&p, &[], false).unwrap().0.model;
    let o = &sent.objects[&id];
    assert!(!serde_json::to_string(&sent).unwrap().contains(key), "caption {:?}, labels {:?}", o.caption, o.labels);
}
