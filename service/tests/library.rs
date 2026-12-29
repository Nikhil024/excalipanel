//! What an organization decides about AI, and technologies of its own (C18).

mod support;
use excalidraw_rs::architecture::shared::Deed;
use excalipanel_service::library::safe_picture;
use serde_json::{Value, json};
use support::company::*;
use support::*;

const LOGO: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><circle cx="5" cy="5" r="4" fill="#1971c2"/></svg>"##;

fn b64(b: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(b)
}

fn add(c: &Company, name: &str) -> String {
    let v = json!({ "name": name, "description": "Built by us", "url": "https://example.com/ledger", "picture": b64(LOGO.as_bytes()) });
    c.ann.send("POST", &c.at("/technologies"), Some(v)).ok()["id"].as_str().unwrap().into()
}

/// C18: AI is off until an admin turns it on, for everybody and at once, and only for the models they say.
#[test]
fn ai_is_as_the_organization_says() {
    let c = company("ai");
    let may = |u: &User, q: &str| u.get(&format!("/landscapes/{}/ai{q}", c.l)).ok();
    for u in [&c.ann, &c.ben, &c.cleo] {
        assert_eq!((may(u, "")["allowed"].as_bool(), may(u, "?model=small")["allowed"].as_bool()), (Some(false), Some(false)));
    }
    let set = |u: &User, v: Value| u.send("PATCH", &c.at(""), Some(json!({ "settings": v }))).status;
    assert_eq!((set(&c.ben, json!({ "ai": true })), set(&c.cleo, json!({ "ai": true })), set(&c.dan, json!({ "ai": true }))), (403, 403, 404));
    assert_eq!(may(&c.ben, "")["allowed"], false);
    let e = c.cleo.listen(&c.l, 0);
    e.wait("ready");
    assert_eq!(set(&c.ann, json!({ "ai": true, "aiModels": [" small-1 ", "large-2"] })), 200);
    e.wait("access");
    assert_eq!(may(&c.cleo, ""), json!({ "allowed": true, "models": ["small-1", "large-2"] }));
    assert_eq!(["small-1", "LARGE-2", "large-3", "small-1x", ""].map(|m| may(&c.ben, &format!("?model={m}"))["allowed"].as_bool().unwrap()), [true, true, false, false, false]);
    // what somebody has set for themselves makes no difference
    c.ben.send("PATCH", "/me", Some(json!({ "preferences": { "ai": true, "aiModels": ["large-3"] } })));
    assert_eq!(may(&c.ben, "?model=large-3")["allowed"], false);
    assert_eq!(set(&c.ann, json!({ "ai": false })), 200);
    e.wait("access");
    let no = may(&c.ben, "?model=small-1");
    assert!(no["allowed"] == false && no["models"] == json!([]) && no["why"].as_str().unwrap().contains("doesn't allow"));
    assert_eq!((c.dan.get(&format!("/landscapes/{}/ai", c.l)).status, http("GET", &format!("{}/api/landscapes/{}/ai", c.s.address, c.l), &[], None).status), (404, 401));
}

/// C18: what's private is, until it's proposed, looked at and taken. Rejecting leaves it as it is.
#[test]
fn technologies_are_private_until_they_are_taken() {
    let c = company("private");
    let olga = c.s.user("Olga");
    let id = add(&c, "Ledger");
    let one = c.at(&format!("/technologies/{id}"));
    let pic = format!("{one}/picture");
    let common = |u: &User, o: &str| u.get(&format!("/organizations/{o}/technologies")).ok()["common"].clone();
    // everybody in it sees it, and only admins change it
    assert_eq!(c.each("GET", &pic, None), [200, 200, 200, 404]);
    assert_eq!(c.each("GET", &c.at("/technologies"), None), [200, 200, 200, 404]);
    for (method, path) in [("POST", c.at("/technologies")), ("PATCH", one.clone()), ("DELETE", one.clone()), ("POST", format!("{one}/proposal")), ("DELETE", format!("{one}/proposal"))] {
        assert_eq!([&c.ben, &c.cleo, &c.dan].map(|u| u.send(method, &path, (method != "DELETE").then(|| json!({ "name": "X", "consent": true }))).status), [403, 403, 404], "{method} {path}");
    }
    assert_eq!(c.dan.get(&format!("/organizations/{}/technologies/{id}/picture", c.other)).status, 404);
    // without saying yes nothing is given away
    let propose = |v: Value| c.ann.send("POST", &format!("{one}/proposal"), Some(v)).status;
    assert_eq!((propose(json!({})), propose(json!({ "consent": false })), olga.get("/proposals").ok()), (400, 400, json!([])));
    assert_eq!((propose(json!({ "consent": true })), propose(json!({ "consent": true }))), (204, 409));
    // only whoever runs it looks at it. Until then it's nobody else's
    let waiting = olga.get("/proposals").ok();
    let p = waiting[0]["id"].as_str().unwrap().to_string();
    assert_eq!((waiting[0]["organization"].as_str(), olga.get(&format!("/proposals/{p}/picture")).status), (Some("Acme"), 200));
    for u in [&c.ann, &c.dan] {
        assert_eq!((u.get("/proposals").status, u.get(&format!("/proposals/{p}/picture")).status, u.send("POST", &format!("/proposals/{p}"), Some(json!({ "accept": true }))).status), (404, 404, 404));
    }
    assert_eq!((common(&c.dan, &c.other), c.dan.get(&format!("/technologies/{id}/picture")).status), (json!([]), 404));
    let settle = |p: &str, v: Value| olga.send("POST", &format!("/proposals/{p}"), Some(v)).status;
    assert_eq!((settle(&p, json!({ "accept": false })), settle(&p, json!({ "accept": false, "reason": "This is somebody's logo" }))), (400, 204));
    assert_eq!(settle(&p, json!({ "accept": true })), 409, "it's settled");
    let own = c.cleo.get(&c.at("/technologies")).ok()["own"][0].clone();
    assert_eq!((own["state"].as_str(), own["reason"].as_str(), c.cleo.get(&pic).status, common(&c.dan, &c.other)), (Some("rejected"), Some("This is somebody's logo"), 200, json!([])));
    // changed while it's looked at, it isn't what was looked at any more
    propose(json!({ "consent": true }));
    let p = olga.get("/proposals").ok()[0]["id"].as_str().unwrap().to_string();
    assert_eq!(c.ann.send("PATCH", &one, Some(json!({ "name": "Ledger 2" }))).status, 204);
    assert_eq!((settle(&p, json!({ "accept": true })), olga.get("/proposals").ok()), (409, json!([])));
}

/// C18: what all have is theirs. Changing or deleting the first one, or its whole organization, takes nothing away.
#[test]
fn deleting_takes_nothing_from_others() {
    let c = company("taken");
    let olga = c.s.user("Olga");
    let id = add(&c, "Ledger");
    let one = c.at(&format!("/technologies/{id}"));
    c.ann.send("POST", &format!("{one}/proposal"), Some(json!({ "consent": true })));
    let p = olga.get("/proposals").ok()[0]["id"].as_str().unwrap().to_string();
    // two people at once
    let done: Vec<u16> = std::thread::scope(|t| {
        let all: Vec<_> = (0..4).map(|_| t.spawn(|| olga.send("POST", &format!("/proposals/{p}"), Some(json!({ "accept": true }))).status)).collect();
        all.into_iter().map(|h| h.join().unwrap()).collect()
    });
    assert_eq!(done.iter().filter(|s| **s == 204).count(), 1, "{done:?}");
    let theirs = || c.dan.get(&format!("/organizations/{}/technologies", c.other)).ok()["common"].clone();
    let all = theirs();
    let t = all[0]["id"].as_str().unwrap().to_string();
    assert_eq!((all.as_array().unwrap().len(), all[0]["name"].as_str()), (1, Some("Ledger")));
    assert!(t != id && !all.to_string().contains("Acme"), "who it's from isn't told to others");
    let png = c.dan.get(&format!("/technologies/{t}/picture"));
    assert_eq!((png.status, png.header("content-type")), (200, Some("image/png")));
    c.ann.send("PATCH", &one, Some(json!({ "name": "Other name", "picture": "" })));
    assert_eq!(c.ann.send("DELETE", &one, None).status, 204);
    c.ann.send("DELETE", &format!("/landscapes/{}", c.l), None);
    assert_eq!(c.ann.send("DELETE", &c.at(""), None).status, 204);
    assert_eq!((theirs(), c.dan.get(&format!("/technologies/{t}/picture")).text), (all, png.text));
    // whoever runs it can stop offering one, and nobody else
    assert_eq!((c.dan.send("DELETE", &format!("/technologies/{t}"), None).status, olga.send("DELETE", &format!("/technologies/{t}"), None).status, theirs()), (404, 204, json!([])));
    // without anybody who looks at them, nothing can be proposed
    let c = company_with("nobody", |c| c.operators = vec![]);
    let id = add(&c, "Ledger");
    assert_eq!(c.ann.send("POST", &c.at(&format!("/technologies/{id}/proposal")), Some(json!({ "consent": true }))).status, 409);
}

/// C18: whatever is sent as a picture, what comes back is a small PNG that was drawn here.
#[test]
fn pictures_are_made_safe() {
    let png = safe_picture(LOGO.as_bytes()).unwrap();
    assert!(png.starts_with(b"\x89PNG") && png.len() < 100_000);
    assert_eq!(safe_picture(&png).unwrap()[..4], *b"\x89PNG");
    let svg = |inside: &str| safe_picture(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 9 9">{inside}</svg>"#).as_bytes()).is_ok();
    assert!(svg("<rect width='5' height='5'/>") && svg("<defs><g id='a'><rect width='1' height='1'/></g></defs><use href='#a'/>"));
    for bad in [
        "<script>alert(1)</script>", "<SCRIPT/>", "<image href='https://evil.example/x.png'/>", "<image href='/etc/passwd'/>", "<foreignObject/>",
        "<filter id='f'><feGaussianBlur stdDeviation='999'/></filter>", "<a href='javascript:x'><rect/></a>", &"<rect/>".repeat(6000), &"<use href='#a'/>".repeat(17),
    ] {
        assert!(!svg(bad), "{}", &bad[..bad.len().min(60)]);
    }
    assert!(safe_picture(br#"<?xml version="1.0"?><!DOCTYPE s [<!ENTITY a "aaa">]><svg xmlns="http://www.w3.org/2000/svg">&a;</svg>"#).is_err());
    assert!(safe_picture(b"<html><body>no").is_err() && safe_picture(b"").is_err() && safe_picture(&vec![0; 5 << 20]).is_err());
    let c = company("pictures");
    let send = |v: Value| c.ann.send("POST", &c.at("/technologies"), Some(v)).status;
    let with = |k: &str, v: Value| {
        let mut x = json!({ "name": "Fine" });
        x[k] = v;
        x
    };
    assert_eq!(send(with("picture", json!("not base64 !"))), 400);
    assert_eq!(send(with("picture", json!(b64(b"text")))), 400);
    assert_eq!(["javascript:alert(1)", "file:///etc/passwd", "example", "mailto:a@example.com"].map(|u| send(with("url", json!(u)))), [400; 4]);
    assert_eq!((send(json!({ "name": "" })), send(json!({ "name": "Fine" })), send(json!({ "name": " fine " }))), (400, 201, 409));
    // it has nothing to do with what a landscape is changed by
    let x = c.ann.open(&c.l);
    assert_eq!((x.seq, x.ask(Deed::KeepVersion { id: None, name: "V".into(), notes: String::new() }).status), (0, 200));
}
