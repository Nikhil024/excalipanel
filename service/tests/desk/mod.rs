//! People at computers of their own, with the real app and the real server between them.
#![allow(dead_code)]

use crate::app::{H, start_in, vec2};
use crate::support::{Server, User, http, person};
use excalidraw_rs::architecture::*;
use excalidraw_rs::architecture_ui::sharing::{Link, What};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Lets the app go on until something is so. What's behind the threads takes real time.
#[track_caller]
pub fn until(h: &mut H, what: &str, f: impl Fn(&H) -> bool) {
    let begun = Instant::now();
    while !f(h) {
        if begun.elapsed() > Duration::from_secs(20) {
            crate::app::shot(h, "zz-failed");
            panic!("{what} never came. It says {:?}", h.state().toast);
        }
        std::thread::sleep(Duration::from_millis(15));
        h.step();
    }
    h.run_steps(2);
}

pub fn is_quiet(h: &H) -> bool {
    h.state().session().and_then(|s| s.mirror()).is_some_and(|m| m.waiting() == 0) && h.state().shared().is_some_and(|x| x.link == Link::Online)
}

pub fn model(h: &H) -> Model {
    h.state().session().unwrap().model().clone()
}

/// All of a model, to compare. Where somebody looks at a diagram is their own.
pub fn all(m: &Model) -> serde_json::Value {
    let mut v = serde_json::to_value(m).unwrap();
    v["diagrams"].as_object_mut().unwrap().values_mut().for_each(|d| drop(d.as_object_mut().unwrap().remove("camera")));
    v
}

pub fn name_of(h: &H, id: &str) -> Option<String> {
    model(h).objects.get(id).map(|o| o.name.clone())
}

/// Somebody at their computer, signed in with their browser.
pub fn at_a_computer(s: &Server, who: &str, data: Option<PathBuf>) -> H {
    let mut h = start_in(data, None);
    h.set_size(vec2(1500.0, 900.0));
    sign_in(&mut h, s, who);
    h
}

pub fn sign_in(h: &mut H, s: &Server, who: &str) {
    let ctx = h.ctx.clone();
    h.state_mut().ask_sharing(&ctx, What::SignIn);
    h.run_steps(2);
    h.state_mut().begin_sign_in(&ctx, &s.address, false);
    let url = h.state().sign_in_address().unwrap().to_string();
    let (a, _) = s.browser(person(who), url.strip_prefix(&s.address).unwrap());
    let back = a.header("location").unwrap().to_string();
    // the browser goes back to the app, which says so
    let page = http("GET", &back, &[], None);
    assert!(page.status == 200 && page.text.contains("You're signed in"), "{}", page.text);
    until(h, "being signed in", |h| h.state().sign_in_address().is_none());
}

pub fn open(h: &mut H, s: &Server, landscape: &str) {
    let ctx = h.ctx.clone();
    h.state_mut().open_shared(&ctx, &s.address, landscape);
    until(h, "the landscape", is_quiet);
    h.state_mut().dialog = None;
    h.run_steps(3);
}

pub struct Team {
    pub s: Server,
    pub ann: User,
    pub ben: User,
    pub o: Id,
    pub l: Id,
}

/// Ann is an admin, Ben edits, and there's the example.
pub fn team(name: &str) -> Team {
    let s = Server::start(name);
    let [ann, ben] = ["Ann", "Ben"].map(|n| {
        s.browser_user(n)
    });
    let o = ann.organization("Acme");
    let l = ann.landscape(&o);
    s.join(&o, &ben, "editor", "edit");
    Team { s, ann, ben, o, l }
}

pub fn step(h: &mut H, label: &str, c: Vec<Command>) -> bool {
    let done = h.state_mut().carry_out(label, c);
    h.run_steps(2);
    done
}

