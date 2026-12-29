//! The real app, worked with mouse and keyboard, with the real server and people on both sides of it (C03, C13, C14, C15, C20, C21).

#[path = "../../tests/support/mod.rs"]
mod app;
mod support;
use app::{H, start_in, vec2};
use excalidraw_rs::app::Dialog;
use excalidraw_rs::architecture::shared::Deed;
use excalidraw_rs::architecture::*;
use excalidraw_rs::architecture_ui::sharing::{Link, What};
use excalidraw_rs::architecture_ui::{ArchitectureDialog, Page};
use excalidraw_rs::shared::Account;
use serde_json::json;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use support::{DAY, Server, START, User, folder, http, patch, person, rename};

/// Lets the app go on until something is so. What's behind the threads takes real time.
#[track_caller]
fn until(h: &mut H, what: &str, f: impl Fn(&H) -> bool) {
    let begun = Instant::now();
    while !f(h) {
        assert!(begun.elapsed() < Duration::from_secs(20), "{what} never came. It says {:?}", h.state().toast);
        std::thread::sleep(Duration::from_millis(15));
        h.step();
    }
    h.run_steps(2);
}

fn is_quiet(h: &H) -> bool {
    h.state().session().and_then(|s| s.mirror()).is_some_and(|m| m.waiting() == 0) && h.state().shared().is_some_and(|x| x.link == Link::Online)
}

fn model(h: &H) -> Model {
    h.state().session().unwrap().model().clone()
}

/// All of a model, to compare. Where somebody looks at a diagram is their own.
fn all(m: &Model) -> serde_json::Value {
    let mut v = serde_json::to_value(m).unwrap();
    v["diagrams"].as_object_mut().unwrap().values_mut().for_each(|d| drop(d.as_object_mut().unwrap().remove("camera")));
    v
}

fn name_of(h: &H, id: &str) -> Option<String> {
    model(h).objects.get(id).map(|o| o.name.clone())
}

/// Somebody at their computer, signed in with their browser.
fn at_a_computer(s: &Server, who: &str, data: Option<PathBuf>) -> H {
    let mut h = start_in(data, None);
    h.set_size(vec2(1500.0, 900.0));
    sign_in(&mut h, s, who);
    h
}

fn sign_in(h: &mut H, s: &Server, who: &str) {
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

fn open(h: &mut H, s: &Server, landscape: &str) {
    let ctx = h.ctx.clone();
    h.state_mut().open_shared(&ctx, &s.address, landscape);
    until(h, "the landscape", is_quiet);
    h.state_mut().dialog = None;
    h.run_steps(3);
}

struct Team {
    s: Server,
    ann: User,
    ben: User,
    o: Id,
    l: Id,
}

/// Ann is an admin, Ben edits, and there's the example.
fn team(name: &str) -> Team {
    let s = Server::start(name);
    // the same people as the identity provider has
    let [ann, ben] = ["Ann", "Ben"].map(|n| {
        let p = person(n);
        let id = s.s.known_user(&s.idp.address, &p.subject, &p.email, Some(n)).unwrap();
        User { token: s.s.add_session(&id, "Tests").unwrap(), id, address: s.address.clone() }
    });
    let o = ann.organization("Acme");
    let l = ann.landscape(&o);
    s.join(&o, &ben, "editor", "edit");
    Team { s, ann, ben, o, l }
}

fn step(h: &mut H, label: &str, c: Vec<Command>) -> bool {
    let done = h.state_mut().carry_out(label, c);
    h.run_steps(2);
    done
}

/// C03 and C13: signing in with the browser, choosing a landscape, and two people changing one diagram. Undo is one's own.
#[test]
fn two_people_work_on_one_diagram() {
    let t = team("together");
    let mut ann = start_in(None, None);
    ann.set_size(vec2(1500.0, 900.0));
    app::push(&mut ann, "Shared landscapes");
    ann.run_steps(3);
    app::retype(&mut ann, "Address of the server", "http://diagrams.example.com");
    app::push(&mut ann, "Sign in");
    ann.run_steps(2);
    assert!(app::Queryable::query_by_label_contains(&ann, "Without https others could read along").is_some());
    app::retype(&mut ann, "Address of the server", &t.s.address);
    app::shot(&mut ann, "370-sign-in");
    app::push(&mut ann, "Sign in");
    ann.run_steps(2);
    app::shot(&mut ann, "371-in-the-browser");
    let url = ann.state().sign_in_address().unwrap().to_string();
    let back = t.s.browser(person("Ann"), url.strip_prefix(&t.s.address).unwrap()).0.header("location").unwrap().to_string();
    // something else that asks that port gets nothing
    let port = back.split("/signed-in").next().unwrap();
    assert_eq!(http("GET", &format!("{port}/signed-in?code=x&state=y"), &[], None).status, 404);
    http("GET", &back, &[], None);
    until(&mut ann, "the list", |h| app::Queryable::query_by_label(h, "Checkout example").is_some());
    app::shot(&mut ann, "372-shared-landscapes");
    app::push(&mut ann, "Checkout example");
    until(&mut ann, "the landscape", is_quiet);
    assert!(ann.state().dialog.is_none() && !ann.state().tab_is_dirty(ann.state().front_tab()));
    let mut ben = at_a_computer(&t.s, "Ben", None);
    open(&mut ben, &t.s, &t.l);
    let m = model(&ann);
    let (shop, bank, on) = (support::id(&m, "Shop"), support::id(&m, "Bank"), support::id(&m, "Business"));
    let place = m.diagrams[&on].placements.values().find(|p| p.object == bank).unwrap().clone();
    for h in [&mut ann, &mut ben] {
        app::show(h, "Business");
    }
    // Ann moves the bank with the mouse, and Ben renames the shop
    let from = app::spot(&ann, "Bank", 0.5, 0.9);
    app::drag(&mut ann, from, from + vec2(0.0, 120.0));
    app::select(&mut ben, "Shop");
    app::retype(&mut ben, "Name", "Store");
    app::press(&mut ben, egui::Key::Enter);
    until(&mut ann, "Ben's name", |h| is_quiet(h) && name_of(h, &shop).as_deref() == Some("Store"));
    until(&mut ben, "Ann's move", |h| is_quiet(h) && model(h).diagrams[&on].placements[&place.id].y != place.y);
    assert!(app::painted_name(&ann, "Store"), "it's also seen");
    // Ann takes back her move, which leaves the name
    app::undo(&mut ann);
    until(&mut ann, "being sent", is_quiet);
    until(&mut ben, "the move taken back", |h| model(h).diagrams[&on].placements[&place.id].y == place.y);
    assert_eq!((name_of(&ann, &shop), name_of(&ben, &shop)), (Some("Store".into()), Some("Store".into())));
    let head = t.ann.open(&t.l).p;
    assert_eq!(all(&head.model), all(&model(&ann)));
    assert_eq!(all(&head.model), all(&model(&ben)));
    // while Ann holds it, Ben deletes it. It doesn't come back
    app::pause(&mut ann);
    // beside what's known about it, which is open at the right
    let from = app::spot(&ann, "Bank", 0.05, 0.5);
    ann.event(egui::Event::PointerMoved(from));
    ann.step();
    app::button(&mut ann, from, true, app::NONE);
    for i in 1..5 {
        ann.event(egui::Event::PointerMoved(from + vec2(10.0 * i as f32, 0.0)));
        ann.step();
    }
    assert!(ann.state().canvas.busy(), "it's held");
    assert!(step(&mut ben, "Delete Bank", vec![Command::Delete { kind: Kind::Object, id: bank.clone() }]));
    until(&mut ben, "being sent", is_quiet);
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(15));
        ann.step();
    }
    assert!(name_of(&ann, &bank).is_some(), "what's held stays until it's let go");
    app::button(&mut ann, from + vec2(40.0, 0.0), false, app::NONE);
    until(&mut ann, "what Ben did", |h| name_of(h, &bank).is_none() && is_quiet(h));
    assert!(!t.ann.open(&t.l).p.model.objects.contains_key(&bank));
    assert_eq!(ann.state().session().unwrap().mirror().unwrap().aside.len(), 1);
    app::push(&mut ann, "1 change couldn't be joined");
    ann.run_steps(3);
    app::shot(&mut ann, "376-put-aside");
    app::push(&mut ann, "Open mine as a file of its own");
    ann.run_steps(3);
    assert!(ann.state().shared().is_none() && name_of(&ann, &bank).is_some());
}

/// C14: where others are is seen by whoever looks at the same, also at another zoom, and goes away with them.
#[test]
fn cursors_of_others() {
    let t = team("cursors");
    let (mut ann, mut ben) = (at_a_computer(&t.s, "Ann", None), at_a_computer(&t.s, "Ben", None));
    for h in [&mut ann, &mut ben] {
        open(h, &t.s, &t.l);
        app::show(h, "Business");
    }
    ben.state_mut().canvas.zoom_to(0.6);
    ben.run_steps(3);
    let at = app::spot(&ben, "Shop", 0.5, 0.5);
    ben.event(egui::Event::PointerMoved(at));
    let point = |h: &H| h.state().shared().unwrap().here.values().find(|p| p.name == "Ben").and_then(|p| p.point);
    for _ in 0..30 {
        std::thread::sleep(Duration::from_millis(15));
        ben.step();
    }
    until(&mut ann, "Ben's cursor", |h| point(h).is_some());
    // it's the same place on the diagram, whatever the zoom
    let (p, shop) = (point(&ann).unwrap(), app::spot(&ann, "Shop", 0.5, 0.5));
    let seen = ann.state().canvas.to_screen(p);
    assert!((seen - shop).length() < 3.0, "{seen:?} {shop:?}");
    app::shot(&mut ann, "373-somebody-else");
    // on another diagram there's no cursor, but it's told where they are, and it can be gone to
    app::show(&mut ben, "Support");
    let on = support::id(&model(&ann), "Support");
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(15));
        ben.step();
    }
    until(&mut ann, "Ben elsewhere", |h| h.state().shared().unwrap().here.values().any(|p| p.diagram.as_ref() == Some(&on)));
    app::push(&mut ann, "Ben is here");
    ann.run_steps(3);
    assert_eq!(ann.state().diagram().unwrap().name, "Support");
    // whoever doesn't want to be seen isn't
    ben.state_mut().prefs.hide_presence = true;
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(15));
        ben.step();
    }
    until(&mut ann, "Ben hidden", |h| h.state().shared().unwrap().here.is_empty());
    ben.state_mut().prefs.hide_presence = false;
    for _ in 0..20 {
        std::thread::sleep(Duration::from_millis(15));
        ben.step();
    }
    until(&mut ann, "Ben again", |h| !h.state().shared().unwrap().here.is_empty());
    // the app is closed without a word
    drop(ben);
    until(&mut ann, "Ben gone", |h| h.state().shared().unwrap().here.is_empty());
}

/// C15: what's done without a connection waits, also over a restart, and is sent once. Files don't care.
#[test]
fn work_goes_on_without_a_connection() {
    let t = team("offline");
    let data = folder("offline-app");
    let mut ann = at_a_computer(&t.s, "Ann", Some(data.clone()));
    open(&mut ann, &t.s, &t.l);
    let m = model(&ann);
    let (shop, bank, mail) = (support::id(&m, "Shop"), support::id(&m, "Bank"), support::id(&m, "Mail service"));
    // so that it's sure what's written down
    std::thread::sleep(Duration::from_millis(800));
    ann.run_steps(3);
    t.s.wire.cut();
    until(&mut ann, "being offline", |h| matches!(h.state().shared().unwrap().link, Link::Offline(_)));
    assert!(step(&mut ann, "Rename Shop", rename(&shop, "Store")));
    assert!(step(&mut ann, "Rename Bank", rename(&bank, "My bank")));
    assert!(step(&mut ann, "Describe Mail", vec![patch(Kind::Object, &mail, json!({ "caption": "Sends" }))]));
    ann.run_steps(3);
    assert!(app::Queryable::query_by_label(&ann, "Not connected, unsent: 3").is_some());
    app::shot(&mut ann, "374-not-connected");
    // drawings and files are as ever
    ann.state_mut().new_tab();
    ann.run_steps(2);
    let (ctx, file) = (ann.ctx.clone(), data.join("own.excalidraw"));
    assert!(ann.state_mut().save_path(&ctx, &file) && file.exists());
    std::thread::sleep(Duration::from_millis(800));
    ann.run_steps(3);
    app::leave(&mut ann);
    drop(ann);
    // meanwhile Ben works on: another thing, and one that's the same
    t.s.wire.mend();
    let c = t.ben.open(&t.l);
    c.does(vec![patch(Kind::Object, &shop, json!({ "caption": "Ben's words" })), patch(Kind::Object, &bank, json!({ "name": "Ben's bank" }))]).ok();
    t.s.wire.cut();
    // the app starts again without a connection, and all of it is there
    let mut ann = start_in(Some(data.clone()), None);
    ann.set_size(vec2(1500.0, 900.0));
    t.s.wire.mend();
    // there's no keyring here, so the session wasn't kept
    sign_in(&mut ann, &t.s, "Ann");
    t.s.wire.cut();
    let ctx = ann.ctx.clone();
    ann.state_mut().open_shared(&ctx, &t.s.address, &t.l);
    ann.run_steps(3);
    assert_eq!((name_of(&ann, &shop).as_deref(), name_of(&ann, &bank).as_deref()), (Some("Store"), Some("My bank")), "it's there at once, from the copy");
    assert_eq!(ann.state().session().unwrap().mirror().unwrap().waiting(), 3);
    t.s.wire.mend();
    ann.state_mut().connect_now();
    until(&mut ann, "all sent", is_quiet);
    let head = t.ann.open(&t.l);
    let o = |i: &str| head.p.model.objects[i].clone();
    assert_eq!((o(&shop).name.as_str(), o(&shop).caption.as_str(), o(&bank).name.as_str(), o(&mail).caption.as_str()), ("Store", "Ben's words", "Ben's bank", "Sends"));
    assert_eq!(head.seq, 3, "Ben's, and two of Ann's, each once");
    let m = ann.state().session().unwrap().mirror().unwrap();
    assert_eq!((m.aside.len(), m.aside[0].label.as_str()), (1, "Rename Bank"));
    assert_eq!(m.aside[0].mine.objects[&bank].name, "My bank");
}

/// C15: an answer that gets lost doesn't make it happen twice.
#[test]
fn lost_answers_do_nothing_twice() {
    let t = team("lost");
    let mut ann = at_a_computer(&t.s, "Ann", None);
    open(&mut ann, &t.s, &t.l);
    let shop = support::id(&model(&ann), "Shop");
    for i in 0..12 {
        assert!(step(&mut ann, "Rename", rename(&shop, &format!("Shop {i}"))));
        std::thread::sleep(Duration::from_millis([0, 3, 9, 20][i % 4]));
        t.s.wire.cut();
        ann.step();
        t.s.wire.mend();
        ann.state_mut().connect_now();
        ann.step();
    }
    until(&mut ann, "all sent", |h| {
        is_quiet(h)
    });
    let head = t.ann.open(&t.l);
    assert_eq!((head.seq, head.p.model.objects[&shop].name.as_str()), (12, "Shop 11"));
    assert_eq!(ann.state().session().unwrap().mirror().unwrap().aside.len(), 0);
}

/// C13 and C15: a picture gets there before what shows it, also if the connection breaks in between, and others see it.
#[test]
fn pictures_go_along() {
    let t = team("pictures");
    let (mut ann, mut ben) = (at_a_computer(&t.s, "Ann", None), at_a_computer(&t.s, "Ben", None));
    for h in [&mut ann, &mut ben] {
        open(h, &t.s, &t.l);
    }
    for i in 0..4u8 {
        let picture = image::RgbaImage::from_pixel(300, 300, image::Rgba([i * 60, 100, 20, 255]));
        let mut png = std::io::Cursor::new(vec![]);
        picture.write_to(&mut png, image::ImageFormat::Png).unwrap();
        let f = Arc::new(excalidraw_rs::model::FileData::from_bytes("image/png", png.get_ref()));
        t.s.wire.cut();
        ann.state_mut().session_mut().unwrap().add_files(&[(f.id.clone(), f.clone())].into_iter().collect());
        let own = Technology { id: format!("own{i}"), name: format!("Own {i}"), icon: f.id.clone(), custom: true, ..Default::default() };
        assert!(step(&mut ann, "Add a technology", vec![Command::Put { record: Record::Technology(Arc::new(own)) }]));
        std::thread::sleep(Duration::from_millis(10 * i as u64));
        t.s.wire.mend();
        ann.state_mut().connect_now();
        std::thread::sleep(Duration::from_millis([0, 2, 5, 9][i as usize]));
        t.s.wire.cut();
        t.s.wire.mend();
        ann.state_mut().connect_now();
        until(&mut ann, "all sent", is_quiet);
        assert_eq!(ann.state().session().unwrap().mirror().unwrap().aside.len(), 0, "round {i}");
        ben.state_mut().connect_now();
        until(&mut ben, "the picture", |h| h.state().session().unwrap().project().files.get(&f.id).is_some_and(|x| x.bytes() == f.bytes()));
    }
}

/// C15 and C21: whoever may only look now has nothing sent any more, whatever waited. Whoever may not even look has it closed.
#[test]
fn rights_are_asked_for_again() {
    let t = team("downgrade");
    let data = folder("downgrade-app");
    let mut ben = at_a_computer(&t.s, "Ben", Some(data.clone()));
    open(&mut ben, &t.s, &t.l);
    let shop = support::id(&model(&ben), "Shop");
    t.s.wire.cut();
    until(&mut ben, "being offline", |h| matches!(h.state().shared().unwrap().link, Link::Offline(_)));
    assert!(step(&mut ben, "Rename Shop", rename(&shop, "Ben's shop")));
    t.s.wire.mend();
    let give = |v: serde_json::Value| assert_eq!(t.ann.send("PATCH", &format!("/organizations/{}/members/{}", t.o, t.ben.id), Some(v)).status, 204);
    give(json!({ "everywhere": "view" }));
    ben.state_mut().connect_now();
    until(&mut ben, "the new rights", |h| h.state().shared().is_some_and(|x| !x.info.may("change")) && is_quiet(h));
    assert_eq!((name_of(&ben, &shop).as_deref(), t.ann.open(&t.l).seq), (Some("Shop"), 0));
    let m = ben.state().session().unwrap().mirror().unwrap();
    assert!(m.aside.len() == 1 && m.aside[0].why.contains("only look"));
    assert!(!step(&mut ben, "Rename", rename(&shop, "X")) && name_of(&ben, &shop).as_deref() == Some("Shop"));
    assert!(ben.state().view, "it's shown as something to look at");
    ben.run_steps(3);
    app::shot(&mut ben, "375-only-to-look");
    // a tool of an AI app is no way around it, also where AI may be used
    assert_eq!(t.ann.send("PATCH", &format!("/organizations/{}", t.o), Some(json!({ "settings": { "ai": true } }))).status, 200);
    until(&mut ben, "the setting", |h| h.state().shared().is_some_and(|x| x.info.settings["ai"] == true));
    let ctx = ben.ctx.clone();
    ben.state_mut().prefs.architecture_ai.changes = true;
    let args = json!({ "project": ben.state().session().unwrap().project().id, "changes": [{ "action": "update", "kind": "object", "id": shop, "fields": { "name": "By a robot" } }] });
    let answer = ben.state_mut().do_for(&ctx, "change_model", &args, "Robot");
    assert!(answer.as_ref().is_err_and(|e| e.contains("only look")), "{answer:?}");
    ben.run_steps(5);
    assert_eq!((name_of(&ben, &shop).as_deref(), t.ann.open(&t.l).seq), (Some("Shop"), 0));
    let copies = || std::fs::read_dir(data.join("shared")).unwrap().flatten().filter(|f| f.file_name() != "accounts.json").count();
    std::thread::sleep(Duration::from_millis(800));
    ben.run_steps(3);
    assert_eq!(copies(), 1);
    give(json!({ "everywhere": "none" }));
    until(&mut ben, "being closed", |h| h.state().session().is_none());
    assert_eq!(copies(), 0, "nothing of it is left on his computer");
}

/// C03: another account, or none, leaves nothing of the landscapes on the computer.
#[test]
fn nothing_is_left_of_another_account() {
    let t = team("accounts");
    let data = folder("accounts-app");
    let mut h = at_a_computer(&t.s, "Ann", Some(data.clone()));
    open(&mut h, &t.s, &t.l);
    std::thread::sleep(Duration::from_millis(900));
    h.run_steps(5);
    let has = |what: &str| std::fs::read_dir(data.join("shared")).unwrap().flatten().any(|f| std::fs::read_to_string(f.path()).unwrap().contains(what));
    assert!(has("Mail service"));
    // Ben signs in at the same computer
    sign_in(&mut h, &t.s, "Ben");
    assert!(h.state().session().is_none() && !has("Mail service"));
    open(&mut h, &t.s, &t.l);
    std::thread::sleep(Duration::from_millis(900));
    h.run_steps(5);
    assert!(has("Mail service"));
    let ctx = h.ctx.clone();
    h.state_mut().sign_out(&ctx, &t.s.address);
    until(&mut h, "being closed", |h| h.state().session().is_none());
    assert!(!has("Mail service") && !has("ben@example.com"));
    // the session is over on the server too
    let begun = Instant::now();
    while t.ben.get("/sessions").ok().as_array().unwrap().iter().any(|s| s["device"] != "Tests") {
        assert!(begun.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// C18 in the app: AI is used on a landscape only if its organization lets it be, whatever the user's own choice is.
#[test]
fn ai_only_where_the_organization_lets_it() {
    let t = team("ai-app");
    let mut ben = at_a_computer(&t.s, "Ben", None);
    open(&mut ben, &t.s, &t.l);
    let (ctx, project) = (ben.ctx.clone(), ben.state().session().unwrap().project().id.clone());
    ben.state_mut().prefs.architecture_ai.changes = true;
    let ask = |h: &mut H, tool: &str, args: serde_json::Value| h.state_mut().do_for(&ctx, tool, &args, "Robot");
    let named = json!({ "project": project });
    let calls = [("list_records", json!({ "project": project, "kind": "object" })), ("get_drawing", json!({})), ("view_drawing", json!({}))];
    for (tool, args) in &calls {
        assert!(ask(&mut ben, tool, args.clone()).is_err_and(|e| e.contains("doesn't let AI")), "{tool}");
    }
    let l = ask(&mut ben, "list_projects", json!({})).unwrap().to_string();
    assert!(l.contains("not_for_ai") && !l.contains("Commerce"), "{l}");
    assert_eq!(t.ann.send("PATCH", &format!("/organizations/{}", t.o), Some(json!({ "settings": { "ai": true, "aiModels": ["small"] } }))).status, 200);
    until(&mut ben, "the setting", |h| h.state().shared().is_some_and(|x| x.info.settings["ai"] == true));
    for (tool, args) in &calls {
        assert!(ask(&mut ben, tool, args.clone()).is_ok(), "{tool}");
    }
    // what an app does there goes the same way as what people do
    let shop = support::id(&model(&ben), "Shop");
    let mut args = named;
    args["changes"] = json!([{ "action": "update", "kind": "object", "id": shop, "fields": { "name": "By a robot" } }]);
    ask(&mut ben, "change_model", args).unwrap();
    until(&mut ben, "being sent", |h| is_quiet(h) && name_of(h, &shop).as_deref() == Some("By a robot"));
    assert_eq!(t.ann.open(&t.l).p.model.objects[&shop].name, "By a robot");
}

/// C20: a file is published on purpose only, once, without what's private, and goes on by itself. A copy back is asked for.
#[test]
fn a_file_is_published() {
    let t = team("publish-app");
    let mut ann = at_a_computer(&t.s, "Ann", None);
    ann.state_mut().dialog = None;
    let mut p = excalidraw_rs::architecture_ui::example();
    let (shop, bank) = (support::id(&p.model, "Shop"), support::id(&p.model, "Bank"));
    let o = Arc::make_mut(p.model.objects.get_mut(&shop).unwrap());
    o.description = "Notes are in /home/ann/plans/shop.md, ask ann@example.com, with ghp_S3CRETS3CRETS3CRET".into();
    o.links = vec![excalidraw_rs::architecture::Link { id: "l".into(), name: "Mine".into(), url: "file:///home/ann/secret.txt".into(), ..Default::default() }];
    let b = Arc::make_mut(p.model.objects.get_mut(&bank).unwrap());
    b.locked = true;
    let file = folder("publish-file").join("own.excalipanel");
    std::fs::write(&file, p.to_file()).unwrap();
    let ctx = ann.ctx.clone();
    ann.state_mut().open_path(&ctx, &file);
    ann.run_steps(3);
    step(&mut ann, "Rename", rename(&shop, "Published shop"));
    ann.state_mut().session_mut().unwrap().keep_version("Before", "");
    ann.state_mut().ask_publish(&ctx);
    until(&mut ann, "what goes along", |h| app::Queryable::query_by_label(h, "Publish").is_some() && app::Queryable::query_by_label_contains(h, "There's already a landscape called").is_some());
    app::shot(&mut ann, "377-publish");
    let count = || t.ann.get(&format!("/organizations/{}/landscapes", t.o)).ok().as_array().unwrap().len();
    // the connection breaks, and it's tried again
    t.s.wire.cut();
    app::push(&mut ann, "Publish");
    until(&mut ann, "that it didn't work", |h| matches!(&h.state().dialog, Some(Dialog::Architecture(ArchitectureDialog::Sharing(d))) if d.problem.is_some()));
    t.s.wire.mend();
    app::push(&mut ann, "Publish");
    until(&mut ann, "being published", is_quiet);
    assert_eq!(count(), 2);
    let x = ann.state().shared().unwrap().landscape.clone();
    let there = t.ben.open(&x).p;
    let text = serde_json::to_string(&there).unwrap();
    for private in ["/home/ann", "ann@example.com", "S3CRET", "secret.txt"] {
        assert!(!text.contains(private), "{private}");
    }
    assert_eq!((there.model.objects[&shop].name.as_str(), there.versions.len(), there.journal.len(), there.model.objects[&bank].locked), ("Published shop", 1, 0, false));
    // the file goes on by itself
    step(&mut ann, "Rename", rename(&shop, "On the server"));
    until(&mut ann, "being sent", is_quiet);
    let own = (0..ann.state().tab_count()).find(|i| ann.state().tab_path(*i).is_some()).unwrap();
    ann.state_mut().show_tab(own);
    ann.run_steps(2);
    assert!(name_of(&ann, &shop).as_deref() == Some("Published shop") && ann.state().shared().is_none());
    step(&mut ann, "Rename", rename(&shop, "Only here"));
    ann.run_steps(10);
    assert_eq!(t.ann.open(&x).p.model.objects[&shop].name, "On the server");
    // a copy back is one's own as well
    let shared = (0..ann.state().tab_count()).find(|i| ann.state().tab_path(*i).is_none() && ann.state().tab_name(*i) != "Untitled").unwrap();
    ann.state_mut().show_tab(shared);
    ann.run_steps(2);
    ann.state_mut().copy_shared(&ctx);
    until(&mut ann, "the copy", |h| h.state().shared().is_none() && name_of(h, &shop).as_deref() == Some("On the server"));
    step(&mut ann, "Rename", rename(&shop, "In the copy"));
    ann.run_steps(10);
    assert_eq!(t.ann.open(&x).p.model.objects[&shop].name, "On the server");
    assert!(ann.state().tab_is_dirty(ann.state().front_tab()), "it has to be saved like any file");
    // whoever may not have it gets no file
    let eve = t.s.user("Eve");
    assert_eq!(eve.get(&format!("/landscapes/{x}/file")).status, 404);
}

/// C09 in the app: what's locked is shown with whose it is, can't be changed, and its owners can.
#[test]
fn locked_things_are_shown_as_such() {
    let t = team("locked-app");
    t.s.s.store.db().execute("INSERT INTO teams (id, organization, name) VALUES ('owners', ?, 'Owners')", [&t.o]).unwrap();
    let c = t.ann.open(&t.l);
    let shop = c.id("Shop");
    let team = Record::Team(Arc::new(excalidraw_rs::architecture::Team { id: "owners".into(), name: "Owners".into(), ..Default::default() }));
    c.does(vec![Command::Put { record: team }, patch(Kind::Object, &shop, json!({ "teams": ["owners"], "locked": true }))]).ok();
    let mut ben = at_a_computer(&t.s, "Ben", None);
    open(&mut ben, &t.s, &t.l);
    app::show(&mut ben, "Business");
    app::select(&mut ben, "Shop");
    ben.run_steps(2);
    assert!(app::Queryable::query_by_label(&ben, "Locked by its owners: Owners").is_some());
    app::shot(&mut ben, "378-locked");
    assert!(!step(&mut ben, "Rename", rename(&shop, "X")));
    assert!(name_of(&ben, &shop).as_deref() == Some("Shop") && is_quiet(&ben), "it isn't even asked for");
    // now he's one of them, which counts at once
    t.s.s.store.db().execute("INSERT INTO team_members (team, user) VALUES ('owners', ?)", [&t.ben.id]).unwrap();
    t.s.s.hub.rights_changed(&t.o, Some(&t.ben.id));
    until(&mut ben, "being an owner", |h| h.state().shared().unwrap().info.teams.contains("owners"));
    ben.run_steps(3);
    assert!(app::Queryable::query_by_label(&ben, "Only its owners change it").is_some());
    assert!(step(&mut ben, "Rename", rename(&shop, "Ours")));
    until(&mut ben, "being sent", is_quiet);
    assert_eq!(t.ann.open(&t.l).p.model.objects[&shop].name, "Ours");
}

/// C21: the Checkout scenario of the backlog with two people, over most of what the app can do.
#[test]
fn checkout_together() {
    let t = team("checkout");
    let empty = t.ann.publish(&t.o, &Project::empty("Acme shop", "Commerce"));
    let (mut ann, mut ben) = (at_a_computer(&t.s, "Ann", None), at_a_computer(&t.s, "Ben", None));
    open(&mut ann, &t.s, &empty);
    let root = model(&ann).domains.values().next().unwrap().root.clone();
    let scope = model(&ann).objects[&root].clone();
    let d = |id: &str, name: &str| Command::Put { record: Record::Diagram(Arc::new(Diagram { id: id.into(), name: name.into(), scope: scope.id.clone(), ..Default::default() })) };
    assert!(step(&mut ann, "Diagrams", vec![d("business", "Business"), d("support", "Support")]));
    app::show(&mut ann, "Business");
    ann.set_size(vec2(1440.0, 860.0));
    ann.run_steps(3);
    app::add(&mut ann, "System", "Shop", (500.0, 300.0));
    app::add(&mut ann, "System", "Bank", (500.0, 600.0));
    app::connect(&mut ann, "Shop", "Bank", "Authorizes payment");
    app::press(&mut ann, egui::Key::Escape);
    until(&mut ann, "being sent", is_quiet);
    open(&mut ben, &t.s, &empty);
    ben.set_size(vec2(1440.0, 860.0));
    app::show(&mut ben, "Business");
    let m = model(&ben);
    let (shop, bank) = (support::id(&m, "Shop"), support::id(&m, "Bank"));
    // Ben renames on his side, and it's another domain, a flow, and a version from Ann
    app::select(&mut ben, "Shop");
    app::retype(&mut ben, "Name", "Checkout");
    app::press(&mut ben, egui::Key::Enter);
    let [domain, money] = domain_records("money", "money-root", "Payments", 2.0);
    assert!(step(&mut ann, "Domain", vec![Command::Put { record: domain }, Command::Put { record: money }]));
    assert!(step(&mut ann, "Move", vec![Command::Move { object: bank.clone(), parent: "money-root".into() }]));
    let c = m.connections.values().next().unwrap().clone();
    let flow = Flow { id: "pay".into(), name: "Pay".into(), diagram: "business".into(), steps: vec![Step { id: "s".into(), title: "Pays".into(), detail: String::new(), kind: StepKind::Message { connection: Some(c.id.clone()), from: Some(shop.clone()), to: Some(bank.clone()), response: false }, extra: Default::default() }], ..Default::default() };
    assert!(step(&mut ann, "Flow", vec![Command::Put { record: Record::Flow(Arc::new(flow)) }]));
    let version = ann.state_mut().session_mut().unwrap().keep_version("Paid by the bank", "");
    until(&mut ann, "Ben's name", |h| is_quiet(h) && name_of(h, &shop).as_deref() == Some("Checkout"));
    until(&mut ben, "Ann's version", |h| is_quiet(h) && h.state().session().unwrap().project().versions.len() == 1);
    assert_eq!(model(&ben).objects[&bank].domain, "money");
    // a proposal that both work on, with a decision, which Ann merges
    let draft = ben.state_mut().session_mut().unwrap().new_draft("Own payments", "");
    ben.state_mut().open_draft(&draft);
    ben.run_steps(2);
    assert!(step(&mut ben, "Describe", vec![patch(Kind::Object, &bank, json!({ "caption": "Only pays out" }))]));
    ben.state_mut().new_decision(None);
    ben.run_steps(2);
    until(&mut ben, "being sent", is_quiet);
    until(&mut ann, "the proposal", |h| h.state().session().unwrap().draft(&draft).is_some_and(|d| d.model.decisions.len() == 1));
    ann.state_mut().open_draft(&draft);
    ann.run_steps(2);
    assert!(step(&mut ann, "Describe", vec![patch(Kind::Object, &shop, json!({ "caption": "Takes money" }))]));
    until(&mut ann, "being sent", is_quiet);
    until(&mut ben, "Ann's part", |h| h.state().session().unwrap().draft(&draft).unwrap().model.objects[&shop].caption == "Takes money");
    ann.state_mut().ask_merge(&draft);
    ann.run_steps(3);
    app::push(&mut ann, "Merge");
    ann.run_steps(3);
    until(&mut ann, "being merged", is_quiet);
    until(&mut ben, "the outcome", |h| h.state().session().unwrap().current().objects[&bank].caption == "Only pays out" && is_quiet(h));
    // the version is as it was, for both
    for h in [&ann, &ben] {
        let s = h.state().session().unwrap();
        assert!(s.version(&version).unwrap().model.objects[&bank].caption.is_empty() && s.project().versions.len() == 2);
        assert!(s.current().problems().is_empty() && s.current().decisions.len() == 1);
    }
assert_eq!(all(ann.state().session().unwrap().current()), all(ben.state().session().unwrap().current()));
    // pages work as they do for a file
    for p in [Page::Overview, Page::Objects, Page::Connections, Page::Dependencies, Page::Viewer, Page::Tags, Page::Flows, Page::History, Page::Decisions, Page::Drafts] {
        ben.state_mut().show_state(Showing::Current);
        ben.state_mut().turn_to(p);
        ben.run_steps(3);
    }
    app::shot(&mut ben, "379-a-landscape-of-two");
    // an editor doesn't go back with all of it
    let was = t.ann.open(&empty).seq;
    let _ = ben.state_mut().session_mut().unwrap().revert(&version, "Why not");
    until(&mut ben, "that it's refused", |h| h.state().session().unwrap().mirror().unwrap().aside.len() == 1 && is_quiet(h));
    assert_eq!((t.ann.open(&empty).seq, ben.state().session().unwrap().current().objects[&bank].caption.as_str()), (was, "Only pays out"));
    let _ = (START, DAY, Deed::DeleteDraft { draft: String::new() }, Account::default());
}
