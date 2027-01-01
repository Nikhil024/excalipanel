//! What the server has to do with editing in a browser (C22): who gets the page, what's in it, and that nobody can do more with it than
//! without. That the app works there is in `editing_in_a_browser.rs`.

mod support;
use excalidraw_rs::architecture::Kind;
use excalidraw_rs::architecture::shared::{Deed, Request};
use excalidraw_rs::model::new_id;
use excalipanel_service::browser::Editor;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use support::company::*;
use support::*;

const PAGE: &str = "<!doctype html><title>x</title><script type=\"module\" src=\"/editor/{edition}/editor.js\"></script>";

/// As `service/editor/build.sh` makes it, but for what's in the files.
fn made(name: &str) -> PathBuf {
    let d = folder(name);
    for (n, text) in [("index.html", PAGE), ("editor.js", "start()"), ("excalipanel_bg.wasm", "\0asm, more or less"), ("excalipanel_bg.wasm.br", "smaller"), ("build.log", "nobody's business")] {
        std::fs::write(d.join(n), text).unwrap();
    }
    d
}

fn with_editor(name: &str) -> Company {
    let e = Editor::open(&made(name)).unwrap();
    company_with(name, |c| c.editor = Some(Arc::new(e)))
}

/// As a browser asks for a page.
fn look(c: &Company, who: Option<&User>, path: &str) -> Answer {
    let jar = who.map(|u| format!("excalipanel-session={}", u.token)).unwrap_or_default();
    http("GET", &format!("{}{path}", c.s.address), &[("cookie", &jar), ("accept", "text/html")], None)
}

/// Whoever may change a landscape gets the page. For everybody else it's as if there was none, but for those who may look at it.
#[test]
fn only_those_who_may_edit_get_the_page() {
    let c = with_editor("edit-who");
    let at = format!("/edit/{}", c.l);
    for u in [&c.ann, &c.ben] {
        let a = look(&c, Some(u), &at);
        assert_eq!((a.status, a.header("content-type"), a.header("cache-control")), (200, Some("text/html; charset=utf-8"), Some("no-store")));
        assert!(a.text.contains("editor.js") && !a.text.contains("{edition}"));
        // nothing of the landscape or of them is in it, nor what they're known by
        assert!(![c.l.as_str(), &u.token, &u.id, "Ann", "Ben"].iter().any(|s| a.text.contains(*s)), "{}", a.text);
    }
    let cleo = look(&c, Some(&c.cleo), &at);
    assert!(cleo.status == 403 && cleo.text.contains("You may only look at this") && !cleo.text.contains("editor.js"));
    // that it's there isn't told to anybody else
    let nowhere = look(&c, Some(&c.dan), "/edit/there-is-none");
    assert!(nowhere.status == 404 && !nowhere.text.contains("editor.js"));
    for (u, p) in [(&c.dan, at.clone()), (&c.eve, at.clone()), (&c.ann, "/edit/there-is-none".into()), (&c.ann, "/edit/..%2F..%2Fme".into()), (&c.ann, format!("/edit/{}", "x".repeat(200)))] {
        let a = look(&c, Some(u), &p);
        assert_eq!((a.status, &a.text), (404, &nowhere.text), "{p}");
    }
    // one that was given to somebody only to look at counts, not what they have elsewhere
    c.ann.send("PATCH", &c.at(&format!("/members/{}", c.ben.id)), Some(json!({ "grants": { &c.l: "view" } })));
    assert_eq!(look(&c, Some(&c.ben), &at).status, 403);
    c.ann.send("PATCH", &c.at(&format!("/members/{}", c.ben.id)), Some(json!({ "grants": { &c.l: "none" } })));
    assert_eq!((look(&c, Some(&c.ben), &at).status, look(&c, Some(&c.ben), &at).text), (404, nowhere.text.clone()));
    c.ann.send("DELETE", &format!("/landscapes/{}", c.l), None);
    assert_eq!(look(&c, Some(&c.ann), &at).status, 404);
}

/// Whoever isn't signed in is led to where they do that, and back.
#[test]
fn signing_in_leads_back() {
    let c = with_editor("edit-sign-in");
    let ann = c.s.browser_user("Ann");
    c.s.join(&c.o, &ann, "editor", "edit");
    let at = format!("/edit/{}", c.l);
    let a = look(&c, None, &at);
    assert_eq!((a.status, a.header("location")), (303, Some(format!("/sign-in?next={at}").as_str())));
    assert_eq!(look(&c, None, &format!("{at}?thread=t-1")).header("location"), Some(format!("/sign-in?next={at}%3Fthread%3Dt-1").as_str()));
    let odd = look(&c, None, &format!("{at}?thread=%22%3E%3Cscript%3E&next=//elsewhere"));
    assert_eq!(odd.header("location"), Some(format!("/sign-in?next={at}").as_str()));
    let (back, _) = c.s.browser(person("Ann"), &format!("/sign-in?next={at}%3Fthread%3Dt-1"));
    assert_eq!(back.header("location"), Some(format!("{at}?thread=t-1").as_str()));
    // for one that's open already, it ends with a page that says so
    let done = format!("{at}/signed-in?as={}", ann.id);
    let a = look(&c, Some(&ann), &done);
    assert!(a.status == 200 && a.text.contains("You can close this tab now") && !a.text.contains("editor.js"));
    assert_eq!(look(&c, None, &done).header("location"), Some(format!("/sign-in?next={at}/signed-in%3Fas%3D{}", ann.id).as_str()));
    let other = look(&c, Some(&c.ben), &done);
    assert!(other.text.contains("another account") && !other.text.contains("Ann"));
    assert!(look(&c, Some(&c.ben), &format!("{done}&other=1")).header("location").unwrap().starts_with("/sign-in?other=1&next="));
}

/// Nothing that's on the page can come from elsewhere, and no script is in the page itself.
#[test]
fn the_page_is_only_from_here() {
    let c = with_editor("edit-csp");
    for p in [format!("/edit/{}", c.l), "/edit/nothing".into()] {
        let a = look(&c, Some(&c.ann), &p);
        let csp = a.header("content-security-policy").unwrap();
        let part = |n: &str| csp.split("; ").find_map(|p| p.strip_prefix(n)).unwrap_or_else(|| panic!("{n} in {csp}"));
        assert_eq!((part("default-src "), part("script-src "), part("style-src "), part("connect-src ")), ("'none'", "'self' 'wasm-unsafe-eval'", "'self'", "'self'"));
        assert_eq!((part("frame-ancestors "), part("base-uri "), part("form-action ")), ("'none'", "'none'", "'none'"));
        assert!(!csp.contains("unsafe-inline") && !csp.contains("'unsafe-eval'") && !csp.contains("http") && !csp.contains('*'), "{csp}");
        assert_eq!((a.header("x-content-type-options"), a.header("referrer-policy")), (Some("nosniff"), Some("no-referrer")));
    }
    // what's really on it, and the scripts next to it
    let real = |f: &str| std::fs::read_to_string(format!("{}/editor/{f}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let (page, script, more) = (real("index.html"), real("editor.js"), real("page.js"));
    assert!(!page.contains("style=") && !page.contains(" onclick") && !page.contains("<style") && !page.contains("http") && page.matches("<script").count() == 1 && page.contains("{edition}"));
    for s in [&script, &more] {
        assert!(!["innerHTML", "outerHTML", "insertAdjacentHTML", "document.write", "eval(", "new Function", "http://", "https://", "sessionStorage", "document.cookie", "indexedDB"].iter().any(|b| s.contains(b)));
    }
    // only how it looks is remembered, and the key of an AI service if somebody wants that
    assert!(!script.contains("localStorage") && more.matches("localStorage").count() == 5 && more.matches("Item(SETTINGS").count() == 2 && more.matches("Item(KEY + whose").count() == 3);
}

/// The files are packed for whoever can read that, kept for good, and gone once there are newer ones.
#[test]
fn files_are_handed_out() {
    let c = with_editor("edit-files");
    let page = look(&c, Some(&c.ann), &format!("/edit/{}", c.l)).text;
    let edition = page.split("/editor/").nth(1).unwrap().split('/').next().unwrap().to_string();
    let get = |name: &str, reads: &str| http("GET", &format!("{}/editor/{edition}/{name}", c.s.address), &[("accept-encoding", reads)], None);
    let js = get("editor.js", "identity");
    assert_eq!((js.status, js.header("content-type"), js.text.as_str(), js.header("content-encoding")), (200, Some("text/javascript; charset=utf-8"), "start()", None));
    assert_eq!((js.header("cache-control"), js.header("vary")), (Some("public, max-age=31536000, immutable"), Some("accept-encoding")));
    let wasm = get("excalipanel_bg.wasm", "gzip, deflate, br, zstd");
    assert_eq!((wasm.header("content-type"), wasm.header("content-encoding"), wasm.text.as_str()), (Some("application/wasm"), Some("br"), "smaller"));
    assert_eq!(get("excalipanel_bg.wasm", "gzip").text, "\0asm, more or less", "it's unpacked by whoever asks");
    assert_eq!(get("editor.js", "br").header("content-encoding"), None, "that isn't there");
    for no in ["index.html", "build.log", "..%2Findex.html", "excalipanel_bg.wasm.br", "nothing.js"] {
        assert_eq!(get(no, "gzip").status, 404, "{no}");
    }
    assert_eq!(http("GET", &format!("{}/editor/another/editor.js", c.s.address), &[], None).status, 404);
    // another version has another name
    let d = made("edit-files-2");
    std::fs::write(d.join("editor.js"), "start(2)").unwrap();
    assert!(!format!("{:?}", Editor::open(&d).unwrap()).contains(&edition));
}

/// Without the folder there's none of it, and one that isn't right is said at the start.
#[test]
fn without_the_files_it_isnt_offered() {
    let c = company("edit-none");
    assert_eq!(c.ann.get("/about").ok()["editor"], false);
    let a = look(&c, Some(&c.ann), &format!("/edit/{}", c.l));
    assert_eq!((a.status, a.text), (404, look(&c, Some(&c.ann), "/edit/nothing").text));
    assert_eq!(look(&c, Some(&c.ann), &format!("/edit/{}/signed-in?as={}", c.l, c.ann.id)).status, 404);
    assert_eq!(look(&c, None, &format!("/edit/{}", c.l)).status, 404);
    let on = with_editor("edit-some");
    assert_eq!(on.ann.get("/about").ok()["editor"], true);
    // before anybody is signed in, nothing is told of it
    assert_eq!(http("GET", &format!("{}/api/about", on.s.address), &[], None).ok().get("editor"), None);

    let read = |v: &[(&str, String)]| {
        let v: Vec<(String, String)> = v.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
        excalipanel_service::config::Config::from_env(move |n| v.iter().find(|x| x.0 == n).map(|x| x.1.clone()))
    };
    let address = ("EXCALIPANEL_ADDRESS", "https://a.example.com".to_string());
    assert!(read(std::slice::from_ref(&address)).unwrap().editor.is_none());
    let d = made("edit-env");
    assert!(read(&[address.clone(), ("EXCALIPANEL_EDITOR", d.display().to_string())]).unwrap().editor.is_some());
    std::fs::remove_file(d.join("excalipanel_bg.wasm")).unwrap();
    std::fs::remove_file(d.join("excalipanel_bg.wasm.br")).unwrap();
    let e = read(&[address.clone(), ("EXCALIPANEL_EDITOR", d.display().to_string())]).unwrap_err();
    assert!(e.contains("EXCALIPANEL_EDITOR") && e.contains("the app is missing"), "{e}");
    assert!(read(&[address, ("EXCALIPANEL_EDITOR", "/nowhere".into())]).unwrap_err().contains("index.html"));
}

/// The page has no rights of its own. Whoever may only look can change nothing with it, whatever they send, and nobody can for somebody
/// else who has signed in with the same browser since.
#[test]
fn nobody_can_do_more_with_it() {
    let c = with_editor("edit-rights");
    let shop = support::id(&c.ann.open(&c.l).p.model, "Shop");
    let ask = |u: &User, headers: &[(&str, &str)], name: &str| {
        let jar = format!("excalipanel-session={}", u.token);
        let deed = Deed::Change { draft: None, label: "Rename".into(), commands: vec![patch(Kind::Object, &shop, json!({ "name": name }))] };
        let r: Value = serde_json::to_value(Request { id: new_id(), base: c.ann.open(&c.l).seq, deed }).unwrap();
        let mut all = vec![("cookie", jar.as_str())];
        all.extend(headers);
        http("POST", &format!("{}/api/landscapes/{}/requests", c.s.address, c.l), &all, Some(("application/json", r.to_string().as_bytes())))
    };
    let page = [("x-excalipanel", "browser")];
    assert_eq!((ask(&c.cleo, &page, "Cleo's").status, ask(&c.dan, &page, "Dan's").status), (403, 404));
    // a page of somebody else can't send the header
    assert_eq!(ask(&c.ben, &[], "Nobody's").status, 403);
    // what Ann did on her page isn't sent as Ben's
    let as_ann = [("x-excalipanel", "browser"), ("x-excalipanel-as", c.ann.id.as_str())];
    let a = ask(&c.ben, &as_ann, "Ann's");
    assert_eq!((a.status, a.json["error"].as_str()), (401, Some("sign-in")));
    assert_eq!(c.ann.open(&c.l).p.model.objects[&shop].name, "Shop");
    let jar = format!("excalipanel-session={}", c.ben.token);
    for p in [format!("/landscapes/{}/events", c.l), format!("/landscapes/{}/project", c.l), "/me".into()] {
        assert_eq!(http("GET", &format!("{}/api{p}", c.s.address), &[("cookie", &jar), as_ann[1]], None).status, 401, "{p}");
    }
    // and with the right one it's as from the app
    let as_ben = [("x-excalipanel", "browser"), ("x-excalipanel-as", c.ben.id.as_str())];
    assert_eq!(ask(&c.ben, &as_ben, "Ben's").status, 200);
    let p = c.ann.open(&c.l).p;
    assert_eq!(p.model.objects[&shop].name, "Ben's");
}
