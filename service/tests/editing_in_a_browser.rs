//! The app in a real browser, with a real server, and somebody who works on the same with the app on a computer (C22). It needs node with
//! Playwright and Chromium, and the app as it's built for tests, so it only runs when asked:
//!
//!     FEATURES=browser-tests service/editor/build.sh target/editor-tests
//!     EXCALIPANEL_EDITOR=target/editor-tests cargo test -p excalipanel-service --test editing_in_a_browser -- --ignored
//!
//! `EXCALIPANEL_SHOTS=<folder>` has pictures made, and `ONLY=<words>` leaves out what isn't called like that. What's done and what has to
//! come of it is in `browser/editing.cjs`. What only this side can do is asked for by it: cutting the connection, say, or working the
//! app on the computer.

#[path = "../../tests/support/mod.rs"]
mod app;
mod desk;
mod support;
use axum::Json;
use axum::routing::post;
use desk::{at_a_computer, is_quiet, model, open, until};
use excalidraw_rs::architecture::*;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command as Run;
use std::sync::Arc;
use std::sync::mpsc::{Sender, channel};
use std::time::Duration;
use support::*;

fn from_root(p: impl AsRef<Path>) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(p)
}

#[test]
#[ignore = "needs a browser"]
fn all_of_it() {
    let dir = from_root(std::env::var_os("EXCALIPANEL_EDITOR").expect("EXCALIPANEL_EDITOR has to be where the app for browsers is"));
    let editor = Arc::new(excalipanel_service::browser::Editor::open(&dir).unwrap());
    let s = Server::with(folder("editing"), |c| c.editor = Some(editor));
    let [ann, ben, cleo] = ["Ann", "Ben", "Cleo"].map(|n| s.browser_user(n));
    let o = ann.organization("Acme");
    ann.send("PATCH", &format!("/organizations/{o}"), Some(json!({ "settings": { "links": true, "ai": true } }))).ok();
    s.join(&o, &ben, "editor", "edit");
    s.join(&o, &cleo, "viewer", "view");

    // what the script asks for is done here, one after the other, as an app can't be handed to another thread
    let (send, asked) = channel::<(Value, Sender<Value>)>();
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let control = format!("http://{}", l.local_addr().unwrap());
    l.set_nonblocking(true).unwrap();
    let r = axum::Router::new().route("/", post(async move |Json(v): Json<Value>| {
        let (tx, rx) = channel();
        send.send((v, tx)).unwrap();
        Json(tokio::task::spawn_blocking(move || rx.recv().unwrap_or_else(|_| json!({ "failed": true }))).await.unwrap())
    }));
    runtime().spawn(async move { axum::serve(tokio::net::TcpListener::from_std(l).unwrap(), r).await });

    let token = |u: &User| json!({ "token": u.token, "id": u.id });
    let input = json!({ "address": s.address, "control": control, "organization": o, "ann": token(&ann), "ben": token(&ben), "cleo": token(&cleo) });
    let file = folder("editing-input").join("input.json");
    std::fs::write(&file, input.to_string()).unwrap();
    let mut r = Run::new("node");
    r.arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/browser/editing.cjs")).arg(&file);
    if let Some(d) = std::env::var_os("EXCALIPANEL_SHOTS") {
        r.arg(from_root(d));
    }
    let mut script = r.spawn().unwrap();
    let mut desk = None;
    let status = loop {
        if let Some(status) = script.try_wait().unwrap() {
            break status;
        }
        let Ok((v, answer)) = asked.recv_timeout(Duration::from_millis(15)) else {
            if let Some(h) = &mut desk {
                app::H::step(h);
            }
            continue;
        };
        let text = |k: &str| v[k].as_str().unwrap_or_default().to_string();
        let said = match text("do").as_str() {
            "landscape" => {
                let mut p = Project::parse(include_str!("../../assets/architecture/checkout.excalipanel")).unwrap();
                Arc::make_mut(&mut p.model.landscape).name = text("name");
                json!(ann.publish(&o, &p))
            }
            "cut" => {
                s.wire.cut();
                Value::Null
            }
            "mend" => {
                s.wire.mend();
                Value::Null
            }
            // the provider says that it's them, whoever comes next
            "signs in" => {
                *s.idp.next.lock().unwrap() = Some(person(&text("who")));
                Value::Null
            }
            // Ben works on the same with the app on a computer
            "desk" => {
                let mut h = at_a_computer(&s, "Ben", None);
                open(&mut h, &s, &text("landscape"));
                app::show(&mut h, &text("diagram"));
                desk = Some(h);
                Value::Null
            }
            "desk renames" => {
                let h = desk.as_mut().unwrap();
                app::select(h, &text("from"));
                app::retype(h, "Name", &text("to"));
                app::press(h, egui::Key::Enter);
                until(h, "being sent", is_quiet);
                Value::Null
            }
            "desk moves" => {
                let h = desk.as_mut().unwrap();
                let from = app::spot(h, &text("what"), 0.5, 0.9);
                app::drag(h, from, from + app::vec2(0.0, v["down"].as_f64().unwrap() as f32));
                until(h, "being sent", is_quiet);
                Value::Null
            }
            "desk undoes" => {
                let h = desk.as_mut().unwrap();
                app::undo(h);
                until(h, "being sent", is_quiet);
                Value::Null
            }
            "desk has" => serde_json::to_value(model(desk.as_ref().unwrap())).unwrap(),
            "desk closes" => {
                desk = None;
                Value::Null
            }
            what => panic!("nobody knows how to do {what:?}"),
        };
        let _ = answer.send(said);
    };
    assert!(status.success(), "see above");
}
