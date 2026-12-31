//! What a review found, each with what showed it. It's all mended.

#[path = "../../tests/support/mod.rs"]
mod app;
mod desk;
mod support;
use desk::{at_a_computer, is_quiet, model, sign_in, step, team, until};
use excalidraw_rs::architecture::shared::{Deed, Delta};
use excalidraw_rs::architecture::*;
use excalidraw_rs::architecture_ui::sharing::Link;
use serde_json::json;
use std::io::{Read, Write};
use std::sync::Arc;
use std::time::{Duration, Instant};
use support::company::*;
use support::*;

/// Sent, done, and the app was gone before it heard. Then too much was missed to be told one by one.
#[test]
fn what_was_done_before_a_reload_is_settled() {
    let t = team("r2");
    let data = folder("r2-app");
    let mut ann = at_a_computer(&t.s, "Ann", Some(data.clone()));
    desk::open(&mut ann, &t.s, &t.l);
    let m = model(&ann);
    let (shop, bank) = (support::id(&m, "Shop"), support::id(&m, "Bank"));
    std::thread::sleep(Duration::from_millis(800));
    ann.run_steps(3);
    t.s.wire.cut();
    until(&mut ann, "being offline", |h| matches!(h.state().shared().unwrap().link, Link::Offline(_)));
    assert!(step(&mut ann, "Rename Shop", rename(&shop, "Store")));
    let r = ann.state_mut().session_mut().unwrap().mirror_mut().unwrap().to_send().unwrap();
    std::thread::sleep(Duration::from_millis(800));
    ann.run_steps(3);
    app::leave(&mut ann);
    drop(ann);
    t.s.wire.mend();
    t.ann.ask(&t.l, &r).ok();
    let mut b = t.ben.open(&t.l);
    for i in 0..1001 {
        let v = b.does(rename(&bank, &format!("Bank {i}"))).ok();
        b.take(&v);
    }
    let mut ann = excali_start(data);
    sign_in(&mut ann, &t.s, "Ann");
    let ctx = ann.ctx.clone();
    ann.state_mut().open_shared(&ctx, &t.s.address, &t.l);
    until(&mut ann, "being online", |h| h.state().shared().is_some_and(|x| x.link == Link::Online));
    assert!(step(&mut ann, "Later", rename(&bank, "Sent never")));
    let begun = Instant::now();
    while begun.elapsed() < Duration::from_secs(15) && !is_quiet(&ann) {
        std::thread::sleep(Duration::from_millis(15));
        ann.step();
    }
    let n = ann.state().session().unwrap().mirror().unwrap().waiting();
    println!("waiting {n}, on the server the bank is {:?}", t.ann.open(&t.l).p.model.objects[&bank].name);
    assert_eq!(n, 0);
}

fn excali_start(data: std::path::PathBuf) -> app::H {
    let mut h = app::start_in(Some(data), None);
    h.set_size(app::vec2(1500.0, 900.0));
    h
}

fn object(id: &str, name: &str, kind: ObjectKind, parent: &str, domain: &str) -> Command {
    Command::Put { record: Record::Object(Arc::new(Object { id: id.into(), name: name.into(), kind, parent: Some(parent.into()), domain: domain.into(), ..Default::default() })) }
}

#[test]
fn undo_keeps_what_others_built_on_it() {
    let c = company("r3");
    let mut a = c.ann.open(&c.l);
    let mut s = Session::mirrored(a.p.clone(), a.seq);
    s.mirror_mut().unwrap().can_change = true;
    let shop = a.p.model.objects[&a.id("Shop")].clone();
    s.run("Add Warehouse", None, vec![object("house", "Warehouse", ObjectKind::System, shop.parent.as_ref().unwrap(), &shop.domain)]).unwrap();
    let r = s.mirror_mut().unwrap().to_send().unwrap();
    let v = c.ann.ask(&c.l, &r).ok();
    a.take(&v);
    s.take_delta(&serde_json::from_value::<Delta>(v).unwrap()).unwrap();
    // Ben makes something in it, with a connection
    let b = c.ben.open(&c.l);
    let v = b.does(vec![object("app", "Ben's app", ObjectKind::App, "house", &shop.domain),
        Command::Put { record: Record::Connection(Arc::new(Connection { id: "line".into(), name: "Ben's".into(), from: shop.id.clone(), to: "app".into(), ..Default::default() })) }]).ok();
    s.take_delta(&serde_json::from_value::<Delta>(v).unwrap()).unwrap();
    assert!(s.current().objects.contains_key("app"));
    s.undo();
    println!("{:?}", s.last_problem);
    if let Some(r) = s.mirror_mut().unwrap().to_send() { println!("{r:?}"); c.ann.ask(&c.l, &r).ok(); }
    let p = c.ben.open(&c.l).p;
    assert!(p.model.objects.contains_key("app") && p.model.connections.contains_key("line"), "what Ben made is gone");
}

/// Whoever reads slowly gets what was done after they were taken out.
#[test]
fn nothing_is_told_after_being_taken_out() {
    let c = company("r4");
    let a = c.ann.open(&c.l);
    let shop = a.id("Shop");
    let at = c.s.address.strip_prefix("http://").unwrap();
    let mut t = std::net::TcpStream::connect(at).unwrap();
    write!(t, "GET /api/landscapes/{}/events?after=0 HTTP/1.1\r\nHost: x\r\nAuthorization: Bearer {}\r\n\r\n", c.l, c.ben.token).unwrap();
    std::thread::sleep(Duration::from_millis(500));
    let big = "x".repeat(300_000);
    let most: usize = std::env::var("MOST").ok().and_then(|n| n.parse().ok()).unwrap_or(110);
    for i in 0..most {
        c.ann.open(&c.l).does(vec![patch(Kind::Object, &shop, json!({ "description": format!("{i} {big}") }))]).ok();
    }
    assert_eq!(c.ann.send("DELETE", &c.at(&format!("/members/{}", c.ben.id)), None).status, 204);
    assert_eq!(c.ben.get(&format!("/landscapes/{}", c.l)).status, 404);
    for i in 0..20 {
        c.ann.open(&c.l).does(vec![patch(Kind::Object, &shop, json!({ "description": "", "name": format!("SECRET-{i}") }))]).ok();
    }
    t.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
    let mut all = vec![];
    let _ = t.read_to_end(&mut all);
    let all = String::from_utf8_lossy(&all);
    let seen = (0..20).filter(|i| all.contains(&format!("SECRET-{i}\""))).count();
    println!("{} bytes, no-access: {}, changes from after that: {seen}", all.len(), all.contains("event: no-access"));
    assert_eq!(seen, 0);
}

#[test]
fn a_copy_from_before_a_restore() {
    let c = company("r5");
    let mut a = c.ann.open(&c.l);
    let shop = a.id("Shop");
    let backup = c.s.data.join("backup.db");
    for i in 0..3 { let v = a.does(rename(&shop, &format!("Shop {i}"))).ok(); a.take(&v); }
    excalipanel_service::backups::write(&c.s.s.store, &backup).unwrap();
    for i in 3..6 { let v = a.does(rename(&shop, &format!("Shop {i}"))).ok(); a.take(&v); }
    // as in the README
    let data = folder("r5b");
    std::fs::copy(&backup, data.join("server.db")).unwrap();
    let s = Server::with(data, |_| {});
    let ann = User { address: s.address.clone(), ..c.ann.clone() };
    let e = ann.listen(&c.l, a.seq);
    println!("copy at {}, server at {}: {:?}", a.seq, ann.open(&c.l).seq, e.next());
    ann.open(&c.l).does(rename(&shop, "After it")).ok();
    let quiet = e.is_quiet();
    println!("told of the next change: {}", !quiet);
    assert!(!quiet, "the copy says Shop 5 and that all is well, and the server After it");
}

#[test]
fn only_admins_see_when_people_were_there() {
    let c = company("r6");
    let all = c.cleo.get(&c.at("/members")).ok();
    println!("{all}");
    assert!(all[0].get("seen").is_none() && all[0].get("everywhere").is_none());
}

#[test]
fn invitations_of_somebody_who_may_do_less() {
    let c = company("r7");
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "editorsInvite": true } }))).ok();
    let v = json!({ "emails": ["eve@example.com"], "role": "editor", "everywhere": "edit" });
    assert_eq!(c.invite(&c.ben, v).ok()[0]["outcome"], "invited");
    let token = token_in(&c.mail()[0].text);
    assert_eq!(c.ann.send("PATCH", &c.at(&format!("/members/{}", c.ben.id)), Some(json!({ "everywhere": "none" }))).status, 204);
    assert_eq!(c.ben.get(&format!("/landscapes/{}", c.l)).status, 404);
    let a = c.eve.send("POST", &format!("/invitations/{token}"), Some(json!({})));
    println!("{} {}, and then {:?}", a.status, a.text, c.eve.get(&format!("/landscapes/{}", c.l)).json["access"]);
    assert_eq!(a.status, 409);
}

#[test]
fn mail_to_admins_has_an_end() {
    let c = company("r8");
    let d = c.ann.send("POST", &c.at("/domains"), Some(json!({ "domain": "acme.com" }))).ok();
    c.dns.all.lock().unwrap().as_mut().unwrap().insert(d["record"].as_str().unwrap().into(), vec![d["value"].as_str().unwrap().into()]);
    c.ann.send("POST", &c.at(&format!("/domains/{}/check", d["id"].as_str().unwrap())), Some(json!({}))).ok();
    let gus = c.user_at("Gus", "gus@acme.com");
    let path = format!("/joinable/{}", c.o);
    let mut n = 0;
    for _ in 0..5 {
        gus.send("POST", &path, Some(json!({}))).ok();
        c.s.s.remind().unwrap();
        n += c.mail().len();
        assert_eq!(gus.send("DELETE", &path, None).status, 204);
        c.s.pass(60_000);
    }
    assert_eq!(n, 1, "mails in five minutes");
}

#[test]
fn nobody_is_sent_elsewhere_after_signing_in() {
    let s = Server::start("r9");
    let (a, _) = s.browser(person("Ann"), "/sign-in?next=/%09/evil.example/x");
    println!("{} {:?}", a.status, a.header("location"));
    assert_eq!(a.header("location"), Some("/"));
}

#[test]
fn a_damaged_landscape_holds_up_nothing() {
    let c = company("r10");
    c.s.s.store.db().execute("UPDATE checkpoints SET print = 'x' WHERE landscape = ?", [&c.l]).unwrap();
    let to = folder("r10-backups");
    let t = to.clone();
    let again = Server::with(c.s.data.clone(), |k| k.backups = Some(t));
    runtime().spawn(excalipanel_service::jobs::run(again.s.clone()));
    std::thread::sleep(Duration::from_secs(4));
    let n = std::fs::read_dir(&to).unwrap().count();
    assert_eq!(n, 1, "backups");
}

#[test]
fn a_crash_between_claiming_and_keeping() {
    let c = company("r11");
    c.ann.open(&c.l).ask(Deed::Plan { schedule: Schedule { on: true, ..Default::default() } }).ok();
    c.s.pass(8 * DAY);
    let time = chrono::DateTime::from_timestamp_millis(c.s.s.now()).unwrap().with_timezone(&chrono::Local);
    let day = c.ann.open(&c.l).p.schedule.unwrap().due(&time).unwrap();
    // the server stopped right after this
    assert!(c.s.s.claim(&c.l, &day).unwrap());
    let again = Server::with(c.s.data.clone(), |_| {});
    again.pass(8 * DAY);
    assert_eq!(again.s.keep_due().unwrap(), 1);
}

/// A team that the server has already takes the place of the one with its name, along with its locks.
#[test]
fn teams_are_found_again_when_publishing() {
    let mut p = excalidraw_rs::architecture_ui::example();
    let owned = p.model.objects.values().find(|o| !o.teams.is_empty()).unwrap().id.clone();
    let mine = p.model.teams[&p.model.objects[&owned].teams[0]].clone();
    Arc::make_mut(p.model.objects.get_mut(&owned).unwrap()).locked = true;
    let theirs = excalidraw_rs::architecture::Team { id: "theirs".into(), name: mine.name.to_uppercase(), color: "#123456".into(), ..Default::default() };
    let (q, told) = for_a_server(&p, std::slice::from_ref(&theirs), true).unwrap();
    assert_eq!((told.teams, told.unlocked, q.model.objects[&owned].locked, q.model.objects[&owned].teams[0].as_str()), (1, 0, true, "theirs"));
    assert!(*q.model.teams["theirs"] == theirs && !q.model.teams.contains_key(&mine.id) && q.model.problems().is_empty());
    let (q, told) = for_a_server(&p, &[], true).unwrap();
    assert_eq!((told.teams, told.unlocked, q.model.objects[&owned].locked), (0, 1, false));
}

#[test]
fn publishing_gives_nothing_private_away() {
    let mut s = Session::new(excalidraw_rs::architecture_ui::example());
    s.author = "Ann Private".into();
    s.keep_version("Before", "See /home/ann/secret/plan.txt, ask ann@example.com, key sk-abcdefghijklmnopqrstuvwxyz123456");
    s.new_draft("New", "In C:\\Users\\ann\\secret.docx, password at ann@example.com");
    let d = Decision { id: "dec".into(), number: 99, title: "T".into(), author: "Ann Private".into(), ..Default::default() };
    s.run("Decide", None, vec![Command::Put { record: Record::Decision(Arc::new(d)) }]).unwrap();
    let (p, told) = for_a_server(s.project(), &[], true).unwrap();
    let text = p.to_file();
    assert!(told.cleaned > 0);
    for w in ["/home/ann", "ann@example.com", "sk-abcdef", "Users\\\\ann", "Ann Private"] {
        assert!(!text.contains(w), "{w}");
    }
}

/// The server went back to a backup, and is further on by now. A copy of what came after that backup is loaded again, and what waited is sent.
#[test]
fn the_app_after_a_restore() {
    let mut t = team("restore");
    let mut ann = at_a_computer(&t.s, "Ann", None);
    desk::open(&mut ann, &t.s, &t.l);
    let (shop, bank) = (support::id(&model(&ann), "Shop"), support::id(&model(&ann), "Bank"));
    let backup = t.s.data.join("backup.db");
    excalipanel_service::backups::write(&t.s.s.store, &backup).unwrap();
    assert!(step(&mut ann, "Rename Shop", rename(&shop, "After the backup")));
    until(&mut ann, "being sent", is_quiet);
    t.s.wire.cut();
    until(&mut ann, "being offline", |h| matches!(h.state().shared().unwrap().link, Link::Offline(_)));
    assert!(step(&mut ann, "Rename Bank", rename(&bank, "Ann's bank")));
    // as in the README
    let data = folder("restored");
    std::fs::copy(&backup, data.join("server.db")).unwrap();
    t.s.go_on_with(data);
    t.s.wire.mend();
    for i in 0..4 {
        t.ben.open(&t.l).does(rename(&shop, &format!("Shop {i}"))).ok();
    }
    ann.state_mut().connect_now();
    until(&mut ann, "all of it", |h| is_quiet(h) && desk::name_of(h, &shop).as_deref() == Some("Shop 3"));
    let p = t.ben.open(&t.l).p;
    assert_eq!((p.model.objects[&bank].name.as_str(), desk::all(&p.model)), ("Ann's bank", desk::all(&model(&ann))));
}

#[test]
fn signing_out_with_something_unsent() {
    let t = team("r14");
    let data = folder("r14-app");
    let mut ann = at_a_computer(&t.s, "Ann", Some(data.clone()));
    desk::open(&mut ann, &t.s, &t.l);
    let shop = support::id(&model(&ann), "Shop");
    t.s.wire.cut();
    until(&mut ann, "being offline", |h| matches!(h.state().shared().unwrap().link, Link::Offline(_)));
    assert!(step(&mut ann, "Rename Shop", rename(&shop, "Store")));
    let ctx = ann.ctx.clone();
    ann.state_mut().sign_out(&ctx, &t.s.address);
    println!("it says {:?}", ann.state().toast);
    let left = std::fs::read_dir(data.join("shared")).unwrap().flatten().map(|f| f.file_name()).collect::<Vec<_>>();
    println!("{left:?}");
    assert!(!format!("{:?}", ann.state().toast).contains("is kept here"));
}

#[test]
fn an_svg_with_other_names() {
    use excalipanel_service::library::safe_picture;
    let d = folder("r15");
    let mut png = std::io::Cursor::new(vec![]);
    image::RgbaImage::from_pixel(8, 8, image::Rgba([250, 0, 0, 255])).write_to(&mut png, image::ImageFormat::Png).unwrap();
    std::fs::write(d.join("a.png"), png.into_inner()).unwrap();
    let svg = |x: &str, tag: &str| format!("<svg xmlns='http://www.w3.org/2000/svg' xmlns:s='http://www.w3.org/2000/svg' xmlns:xlink='http://www.w3.org/1999/xlink' width='64' height='64'><{tag} width='64' height='64' xlink:href='{x}'/></svg>");
    let file = d.join("a.png");
    println!("plain: {:?}", safe_picture(svg(file.to_str().unwrap(), "image").as_bytes()).err());
    let red = |b: &[u8]| image::load_from_memory(b).unwrap().to_rgba8().pixels().any(|p| p[0] > 200 && p[3] > 200);
    let r = safe_picture(svg(file.to_str().unwrap(), "s:image").as_bytes());
    println!("with a prefix: {:?}", r.as_ref().map(|b| red(b)).map_err(|e| e.to_string()));
    // many of many
    let mut s = String::from("<svg xmlns='http://www.w3.org/2000/svg' xmlns:s='http://www.w3.org/2000/svg' xmlns:xlink='http://www.w3.org/1999/xlink' width='4096' height='4096'><s:filter id='f' x='-1' y='-1' width='3' height='3'><feGaussianBlur stdDeviation='900'/><feTurbulence numOctaves='9000' baseFrequency='0.9'/></s:filter>");
    for _ in 0..3 { s += "<rect width='4096' height='4096' s:x='1' filter='url(#f)'/>"; }
    s += "</svg>";
    let t = Instant::now();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || tx.send(safe_picture(s.as_bytes()).map(|b| b.len()).map_err(|e| e.to_string())));
    println!("filters: {:?} after {:?}", rx.recv_timeout(Duration::from_secs(60)), t.elapsed());
    assert!(r.map(|b| !red(&b)).unwrap_or(true) && t.elapsed() < Duration::from_secs(20));
}

#[test]
fn a_session_that_ended_hears_nothing() {
    let c = company_with("r16", |c| c.look = Duration::from_secs(1));
    let e = c.ben.listen(&c.l, 0);
    e.wait("ready");
    c.s.pass(31 * DAY);
    assert_eq!(c.ben.get(&format!("/landscapes/{}", c.l)).status, 401);
    let ann = c.s.user("Ann");
    let begun = Instant::now();
    while begun.elapsed() < Duration::from_secs(4) {
        ann.send("POST", &format!("/landscapes/{}/presence", c.l), Some(json!({ "at": "w" })));
        std::thread::sleep(Duration::from_millis(300));
    }
    let shop = ann.open(&c.l).id("Shop");
    ann.open(&c.l).does(rename(&shop, "Secret")).ok();
    let mut told = false;
    while let Ok((n, v)) = e.get.recv_timeout(Duration::from_secs(2)) { told |= n == "change" && v.to_string().contains("Secret"); }
    assert!(!told, "told of a change after the session was over");
}

/// One person alone. What they drag is where it was again after Ctrl+Z.
#[test]
fn undo_of_ones_own_drag() {
    let t = team("r18");
    let mut ann = at_a_computer(&t.s, "Ann", None);
    desk::open(&mut ann, &t.s, &t.l);
    app::show(&mut ann, "Business");
    let (bank, on) = (support::id(&model(&ann), "Bank"), support::id(&model(&ann), "Business"));
    let at = |h: &app::H| model(h).diagrams[&on].placements.values().find(|p| p.object == bank).map(|p| (p.x, p.y)).unwrap();
    let mut bad = 0;
    for i in 0..45 {
        ann.state_mut().canvas.zoom_to(0.55 + 0.003 * i as f64);
        ann.run_steps(3);
        app::pause(&mut ann);
        let was = at(&ann);
        let from = app::spot(&ann, "Bank", 0.5, 0.9);
        app::drag(&mut ann, from, from + app::vec2(31.0 + 3.0 * i as f32, 37.0 + 5.0 * i as f32));
        until(&mut ann, "sent", is_quiet);
        let (moved, there) = (at(&ann), was); if i < 6 { println!("{i} {moved:?}"); }
        app::undo(&mut ann);
        until(&mut ann, "sent", is_quiet);
        let now = at(&ann);
        if (now.0 - there.0).abs() + (now.1 - there.1).abs() > 0.01 {
            bad += 1;
            println!("{i}: was {there:?}, dragged to {moved:?}, after undo {now:?}, it says {:?}", ann.state().toast);
        }
    }
    println!("{bad} of 45 weren't taken back");
    assert_eq!(bad, 0);
}

#[test]
fn a_deleted_landscape_is_got_back() {
    let c = company("r17");
    c.s.pass(1000);
    assert_eq!(c.ann.send("DELETE", &format!("/landscapes/{}", c.l), None).status, 204);
    let at = c.s.data.join("copy.db");
    std::fs::write(&at, c.s.kept()).unwrap();
    let r = excalipanel_service::backups::as_it_was(&at, None, &c.l, START + 500);
    assert!(r.is_ok(), "{:?}", r.err());
}
