//! What the page of the app in a browser may ask besides its own server (G47). How an AI service is asked from there is tried in
//! `editing_in_a_browser.rs`.

mod support;
use serde_json::{Value, json};
use std::sync::Arc;
use support::company::company_with;
use support::http;

/// The page of a landscape may ask its server and nothing else, unless whoever looks chose one service and the organization lets AI be used.
#[test]
fn a_page_may_ask_one_service_at_most() {
    let dir = support::folder("asks-editor");
    for (name, text) in [("index.html", "<html><head><title>{edition}</title></head></html>"), ("excalipanel_bg.wasm", "x"), ("editor.js", "y")] {
        std::fs::write(dir.join(name), text).unwrap();
    }
    let c = company_with("asks", |c| c.editor = Some(Arc::new(excalipanel_service::browser::Editor::open(&dir).unwrap())));
    let auth = format!("Bearer {}", c.ben.token);
    let page = |path: &str| http("GET", &format!("{}{path}", c.s.address), &[("authorization", &auth)], None);
    let asks = |path: &str| page(path).header("content-security-policy").unwrap().split("; ").find(|p| p.starts_with("connect-src")).unwrap().to_string();
    let edit = format!("/edit/{}", c.l);
    assert_eq!(asks(&edit), "connect-src 'self'");
    let set = |v: Value| c.ben.send("PUT", "/me/asks", Some(json!({ "address": v })));
    assert_eq!(set(json!("https://api.anthropic.com/v1")).ok(), json!({ "asks": "https://api.anthropic.com" }));
    // the organization decides first
    assert_eq!(asks(&edit), "connect-src 'self'");
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "ai": true } }))).ok();
    assert_eq!(asks(&edit), "connect-src 'self' https://api.anthropic.com");
    assert!(page(&edit).text.contains("<meta name=\"asks\" content=\"https://api.anthropic.com\">"));
    // for nobody else, and for no board
    let auth = format!("Bearer {}", c.ann.token);
    assert!(http("GET", &format!("{}{edit}", c.s.address), &[("authorization", &auth)], None).header("content-security-policy").unwrap().contains("connect-src 'self';"));
    let b = c.ben.send("POST", &c.at("/boards"), Some(json!({ "request": "r", "name": "Ideas" }))).ok();
    assert_eq!(asks(&format!("/edit/board/{}", b["id"].as_str().unwrap())), "connect-src 'self'");
    for bad in ["https://*", "https://a.example.com; script-src *", "http://example.com", "https://a b", "*", "https://a.example.com\r\nx: y", "data:x", ""] {
        assert_eq!(set(json!(bad)).status, 400, "{bad}");
    }
    assert_eq!(asks(&edit), "connect-src 'self' https://api.anthropic.com");
    // other preferences stay, and what's written there by other means is looked at again
    c.ben.send("PATCH", "/me", Some(json!({ "preferences": { "presence": false, "asks": "https://x.example;script-src *" } })));
    assert_eq!(asks(&edit), "connect-src 'self'");
    set(json!("http://localhost:11434/v1")).ok();
    assert_eq!((asks(&edit).as_str(), c.ben.get("/me").ok()["preferences"]["presence"].clone()), ("connect-src 'self' http://localhost:11434", json!(false)));
    set(Value::Null).ok();
    assert_eq!(asks(&edit), "connect-src 'self'");
}
