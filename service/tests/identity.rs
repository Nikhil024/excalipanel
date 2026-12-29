//! Signing in, in browsers and in the app, and sessions (C03).

mod support;
use serde_json::json;
use support::*;

fn cookie(c: &[(String, String)]) -> String {
    c.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("; ")
}

/// A browser goes to the provider and comes back signed in, to the page it wanted.
#[test]
fn a_browser_signs_in_and_out() {
    let s = Server::start("browser");
    let (a, c) = s.browser(person("Ann"), "/sign-in?next=/l/abc");
    assert_eq!((a.status, a.header("location")), (303, Some("/l/abc")));
    let session = a.headers.iter().find(|h| h.1.starts_with("excalipanel-session=")).unwrap();
    assert!(session.1.contains("HttpOnly") && session.1.contains("SameSite=Lax"));
    let jar = cookie(&c);
    let me = |jar: &str| http("GET", &format!("{}/api/me", s.address), &[("cookie", jar)], None);
    assert_eq!((me(&jar).json["name"].as_str(), me(&jar).json["email"].as_str()), (Some("Ann"), Some("ann@example.com")));
    // a page of somebody else can have the browser send the cookie, but not the header
    let add = |h: &[(&str, &str)]| http("POST", &format!("{}/api/organizations", s.address), h, Some(("application/json", br#"{"name":"Acme"}"#)));
    assert_eq!(add(&[("cookie", &jar)]).status, 403);
    assert_eq!(add(&[("cookie", &jar), ("x-excalipanel", "1")]).status, 201);
    assert_eq!(http("POST", &format!("{}/api/sign-out", s.address), &[("cookie", &jar), ("x-excalipanel", "1")], None).status, 204);
    assert_eq!((me(&jar).status, me(&jar).json["error"].as_str()), (401, Some("sign-in")));
    // it only goes on to pages of this server
    for bad in ["https://evil.example", "//evil.example", "/\\evil.example"] {
        let (a, _) = s.browser(person("Ann"), &format!("/sign-in?next={bad}"));
        assert_eq!(a.header("location"), Some("/"), "{bad}");
    }
}

/// Only confirmed addresses get in, and an account is what the provider calls it, not its address.
#[test]
fn addresses_have_to_be_confirmed() {
    let s = Server::start("confirmed");
    let (a, c) = s.browser(Person { verified: false, ..person("Eve") }, "/sign-in");
    assert_eq!(a.status, 403);
    assert!(a.json["message"].as_str().unwrap().contains("isn't confirmed") && !cookie(&c).contains("session"));
    let ann = s.browser(person("Ann"), "/sign-in").1;
    let me = |c: &[(String, String)]| http("GET", &format!("{}/api/me", s.address), &[("cookie", &cookie(c))], None).ok()["user"].as_str().unwrap().to_string();
    let id = me(&ann);
    // she has another address now, and somebody else got her old one
    let moved = s.browser(Person { email: "ann@new.example".into(), ..person("Ann") }, "/sign-in").1;
    assert_eq!(me(&moved), id);
    let other = s.browser(Person { subject: "sub-other".into(), ..person("Ann") }, "/sign-in").1;
    assert_ne!(me(&other), id);
}

/// Nobody can be signed in by somebody else, and a code is good once.
#[test]
fn signing_in_is_ones_own() {
    let s = Server::start("own");
    *s.idp.next.lock().unwrap() = Some(person("Eve"));
    let a = http("GET", &format!("{}/sign-in", s.address), &[], None);
    let to = a.header("location").unwrap().to_string();
    let state = a.header("set-cookie").unwrap().split(';').next().unwrap().to_string();
    let back = http("GET", &to, &[], None).header("location").unwrap().to_string();
    // Eve sends the last step to Ann, whose browser began nothing
    let a = http("GET", &back, &[], None);
    assert_eq!(a.status, 409);
    assert!(a.header("set-cookie").is_none());
    // and it's used up, also for herself
    assert_eq!(http("GET", &back, &[("cookie", &state)], None).status, 409);
    // it also ends by itself
    let a = http("GET", &format!("{}/sign-in", s.address), &[], None);
    let (to, state) = (a.header("location").unwrap().to_string(), a.header("set-cookie").unwrap().split(';').next().unwrap().to_string());
    let back = http("GET", &to, &[], None).header("location").unwrap().to_string();
    s.pass(11 * 60 * 1000);
    assert_eq!(http("GET", &back, &[("cookie", &state)], None).status, 409);
}

/// The app has its session handed over by the browser, which is only of use to the app that asked.
#[test]
fn the_app_is_signed_in_by_the_browser() {
    use base64::Engine;
    use sha2::Digest;
    let s = Server::start("app");
    let verifier = "a-secret-that-only-the-app-knows-0123456789";
    let challenge = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sha2::Sha256::digest(verifier));
    let ask = format!("/sign-in?app=49321&state=a-state-of-the-app-01&challenge={challenge}&device=Laptop");
    let (a, c) = s.browser(person("Ann"), &ask);
    let to = a.header("location").unwrap().to_string();
    assert!(to.starts_with("http://127.0.0.1:49321/signed-in?") && to.ends_with("&state=a-state-of-the-app-01"), "{to}");
    assert!(!cookie(&c).contains("excalipanel-session"), "the browser itself isn't signed in by that");
    let code = to.split("code=").nth(1).unwrap().split('&').next().unwrap().to_string();
    let get = |code: &str, verifier: &str| http("POST", &format!("{}/api/sessions/app", s.address), &[], Some(("application/json", json!({ "code": code, "verifier": verifier }).to_string().as_bytes())));
    let token = get(&code, verifier).ok()["token"].as_str().unwrap().to_string();
    let ann = User { id: String::new(), token, address: s.address.clone() };
    assert_eq!(ann.get("/me").ok()["name"], "Ann");
    assert_eq!(ann.get("/sessions").ok()[0]["device"], "Laptop");
    assert_eq!(get(&code, verifier).status, 401, "only once");
    // whoever sees the code go by can't use it, and it's gone after a minute
    let code = |s: &Server| s.browser(person("Ann"), &ask).0.header("location").unwrap().split("code=").nth(1).unwrap().split('&').next().unwrap().to_string();
    assert_eq!(get(&code(&s), "another-verifier-0123456789").status, 401);
    let late = code(&s);
    s.pass(61_000);
    assert_eq!(get(&late, verifier).status, 401);
    // it's never handed to another computer
    assert_eq!(http("GET", &format!("{}/sign-in?app=evil.example&state=a-state-of-the-app-01&challenge={challenge}", s.address), &[], None).status, 400);
}

/// Sessions end: by being revoked, by age, and without use. Whoever listens is told.
#[test]
fn sessions_end() {
    let s = Server::start("sessions");
    let ann = s.user("Ann");
    let phone = User { token: s.s.add_session(&ann.id, "Phone").unwrap(), ..ann.clone() };
    let l = ann.landscape(&ann.organization("Acme"));
    let e = phone.listen(&l, 0);
    e.wait("ready");
    let all = ann.get("/sessions").ok();
    let other = all.as_array().unwrap().iter().find(|s| s["device"] == "Phone").unwrap()["id"].as_str().unwrap().to_string();
    assert_eq!(ann.send("DELETE", &format!("/sessions/{other}"), None).status, 204);
    e.wait("no-access");
    assert_eq!(phone.get("/me").status, 401);
    assert_eq!(phone.listen(&l, 0).status, 401);
    // nobody ends those of others
    let ben = s.user("Ben");
    let mine = ann.get("/me").ok()["session"].as_str().unwrap().to_string();
    assert_eq!(ben.send("DELETE", &format!("/sessions/{mine}"), None).status, 404);
    // unused, and too old
    s.pass(10 * DAY);
    assert_eq!(ann.get("/me").status, 200);
    s.pass(13 * DAY);
    assert_eq!(ann.get("/me").status, 200, "it was used in between");
    assert_eq!(ben.get("/me").status, 401);
    s.pass(8 * DAY);
    assert_eq!(ann.get("/me").status, 401);
    // what's in the database is of no use to sign in with
    let kept: String = s.s.store.db().query_row("SELECT group_concat(print || id) FROM sessions", [], |r| r.get(0)).unwrap();
    assert!(!kept.contains(&ann.token) && !kept.contains(&ben.token));
}

#[test]
fn preferences_are_ones_own() {
    let s = Server::start("preferences");
    let (ann, ben) = (s.user("Ann"), s.user("Ben"));
    assert_eq!(ann.send("PATCH", "/me", Some(json!({ "name": " Ann  Smith ", "preferences": { "cursor": false } }))).status, 204);
    let me = ann.get("/me").ok();
    assert_eq!((me["name"].as_str(), &me["preferences"]), (Some("Ann Smith"), &json!({ "cursor": false })));
    assert_eq!(ben.get("/me").ok()["preferences"], json!({}));
    for bad in [json!({ "name": "  " }), json!({ "preferences": [1] }), json!({ "name": "x".repeat(200) })] {
        assert_eq!(ann.send("PATCH", "/me", Some(bad)).status, 400);
    }
}
