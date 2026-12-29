//! What a review of links found, each with what shows that it's mended.

mod support;
use excalidraw_rs::architecture::*;
use excalidraw_rs::model::{Element, FileData};
use excalipanel_service::shown::{Shown, clean, clean_for};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::{Duration, Instant};
use support::*;

fn example() -> Project {
    Project::parse(include_str!("../../assets/architecture/checkout.excalipanel")).unwrap()
}

fn drawn(v: Value) -> Element {
    let mut all = json!({ "id": "e", "x": 0.0, "y": 0.0, "width": 100.0, "height": 50.0, "strokeColor": "#1e1e1e", "backgroundColor": "transparent", "opacity": 100.0 });
    all.as_object_mut().unwrap().extend(v.as_object().unwrap().clone());
    serde_json::from_value(all).unwrap()
}

/// The example with something drawn on its first diagram, and what a link to all of it makes of that.
fn with(drawing: Vec<Element>) -> (Shown, String) {
    let mut m = example().model;
    let id = support::id(&m, "Business");
    Arc::make_mut(m.diagrams.get_mut(&id).unwrap()).drawing = drawing;
    let x = Shown::new(&m, &Scope::Landscape, false, None, false, "salt").unwrap();
    let name = x.name_for(Kind::Diagram, &id).unwrap();
    (x, name)
}

fn dots(w: u32, h: u32, f: impl Fn(u32, u32) -> [u8; 4]) -> image::RgbaImage {
    image::RgbaImage::from_fn(w, h, |x, y| image::Rgba(f(x, y)))
}

fn png(i: &image::RgbaImage) -> Vec<u8> {
    let mut b = std::io::Cursor::new(vec![]);
    i.write_to(&mut b, image::ImageFormat::Png).unwrap();
    b.into_inner()
}

#[test]
fn secrets_with_line_breaks_in_them_are_found() {
    for (whole, drawn_as, gone) in [
        ("Key ghp_abcdefghijklmnopqrstuvwxyz0123456789", "Key ghp_abcdefgh\nijklmnopqrstuv\nwxyz0123456789", vec!["ghp_", "ijklmnop", "wxyz0123"]),
        ("Ask ann.lee@example.com", "Ask\nann.lee@example\n.com", vec!["ann.lee"]),
        ("https://bob:hunter2secret@files.example.com/x", "https://bob:hunte\nr2secret@files.exam\nple.com/x", vec!["bob", "hunte", "r2secret"]),
        ("https://example.com/a?token=abcdef0123456789", "https://example.com/a?t\noken=abcd\nef0123456789", vec!["abcd", "ef01234"]),
    ] {
        for original in [Some(whole), None] {
            let (x, _) = with(vec![drawn(json!({ "type": "text", "text": drawn_as, "originalText": original, "fontSize": 16.0, "fontFamily": 5 }))]);
            let d = x.model().diagrams.values().find(|d| d.name == "Business").unwrap();
            let e = &d.drawing[0];
            let all = format!("{:?} {:?}", e.text, e.original_text).replace("\\n", "");
            assert!(gone.iter().all(|w| !all.contains(w)) && all.contains("left out"), "{all}");
        }
    }
    // a text without any is drawn just as it was
    let (x, _) = with(vec![drawn(json!({ "type": "text", "text": "Two\nlines", "originalText": "Two lines", "fontSize": 16.0, "fontFamily": 5 }))]);
    assert_eq!(x.model().diagrams.values().find(|d| d.name == "Business").unwrap().drawing[0].text.as_deref(), Some("Two\nlines"));
}

#[test]
fn what_nobody_can_see_isnt_sent() {
    let paths = |l: Vec<Element>| {
        let (x, d) = with(l);
        x.picture(&d, false, &|_| Ok(None)).unwrap().matches("<path").count()
    };
    let none = paths(vec![]);
    let text = |c: &str| drawn(json!({ "type": "text", "text": "Buy Initech", "originalText": "Buy Initech", "fontSize": 16.0, "fontFamily": 5, "strokeColor": c }));
    assert!(paths(vec![text("#1e1e1e")]) > none);
    assert_eq!((paths(vec![text("transparent")]), paths(vec![text("#1e1e1e00")])), (none, none));
}

#[test]
fn a_frame_hides_what_sticks_out() {
    let frame = drawn(json!({ "id": "f", "type": "frame", "x": 0.0, "y": 0.0, "width": 100.0, "height": 40.0 }));
    // red where the frame is, and blue everywhere else
    let i = FileData::from_bytes("image/png", &png(&dots(400, 400, |x, y| if x < 100 && y < 40 { [255, 0, 0, 255] } else { [0, 0, 255, 255] })));
    let image = drawn(json!({ "id": "i", "type": "image", "x": 0.0, "y": 0.0, "width": 400.0, "height": 400.0, "fileId": "pic", "frameId": "f" }));
    let away = drawn(json!({ "id": "t", "type": "text", "x": 500.0, "y": 500.0, "text": "Outside", "originalText": "Outside", "fontSize": 16.0, "fontFamily": 5, "frameId": "f" }));
    let paths = |l: Vec<Element>| {
        let (x, d) = with(l);
        x.picture(&d, false, &|_| Ok(Some(i.clone()))).unwrap()
    };
    assert_eq!(paths(vec![frame.clone(), away]).matches("<path").count(), paths(vec![frame.clone()]).matches("<path").count());
    for scale in [json!([1.0, 1.0]), json!([-1.0, 1.0])] {
        let flipped = scale[0] == -1.0;
        let mut e = image.clone();
        e.scale = serde_json::from_value(scale).unwrap();
        let s = paths(vec![frame.clone(), e]);
        let data = s.split("href=\"data:image/").nth(1).unwrap().split('"').next().unwrap();
        let p = FileData { data_url: format!("data:image/{data}"), ..i.clone() };
        let p = excalidraw_rs::raster::decode(&p.bytes().unwrap()).unwrap();
        assert_eq!((p.width(), p.height()), (100, 40), "only the part in the frame");
        // turned over it's the other side of the image that's in the frame, and that's all blue
        assert!(p.pixels().iter().all(|c| (c.red() > 200) != flipped));
    }
}

#[test]
fn images_keep_no_small_copies_and_nothing_rubbed_out() {
    let j = include_bytes!("data/small.jpg");
    let mut b = j[..2].to_vec();
    for t in [&b"JFXX\0\x10secret small copy"[..], b"JFIF\0\x01\x01\0\0\x01\0\x01\x02\x02secret small"] {
        b.extend([0xff, 0xe0]);
        b.extend((t.len() as u16 + 2).to_be_bytes());
        b.extend(t);
    }
    b.extend(&j[2..]);
    let (c, _) = clean(&FileData::from_bytes("image/jpeg", &b), None).unwrap();
    let out = c.bytes().unwrap();
    assert!(!out.windows(6).any(|w| w == b"secret") && excalidraw_rs::raster::decode(&out).is_some());
    let rubbed = dots(8, 8, |x, _| if x < 4 { [200, 30, 90, 0] } else { [10, 20, 30, 255] });
    let (c, _) = clean(&FileData::from_bytes("image/png", &png(&rubbed)), None).unwrap();
    let i = image::load_from_memory(&c.bytes().unwrap()).unwrap().to_rgba8();
    assert!(i.pixels().all(|p| p[3] != 0 || p.0 == [0; 4]) && i.get_pixel(5, 0).0 == [10, 20, 30, 255]);
    // a packed vector image can be of any size once it's unpacked
    use std::io::Write;
    let mut z = flate2::write::GzEncoder::new(vec![], flate2::Compression::fast());
    z.write_all(b"<svg xmlns='http://www.w3.org/2000/svg' width='10' height='10'><rect width='5' height='5'/></svg>").unwrap();
    let z = z.finish().unwrap();
    assert!(clean(&FileData::from_bytes("image/svg+xml", &z), None).is_none() && excalipanel_service::library::safe_picture(&z).is_err());
}

#[test]
fn large_photos_get_smaller() {
    let i = dots(3000, 2000, |x, y| [(x % 251) as u8, (y % 241) as u8, ((x * y) % 239) as u8, 255]);
    let f = FileData::from_bytes("image/png", &png(&i));
    let (c, _) = clean_for(&f, None, Some([300.0, 200.0])).unwrap();
    let p = excalidraw_rs::raster::decode(&c.bytes().unwrap()).unwrap();
    assert_eq!((p.width(), p.height(), c.mime_type.as_str()), (900, 600, "image/jpeg"));
    assert!(c.bytes().unwrap().len() * 8 < f.bytes().unwrap().len());
    // one that's hardly larger than it's shown stays what it is
    let f = FileData::from_bytes("image/png", &png(&dots(320, 200, |x, _| [x as u8, 0, 0, 255])));
    assert_eq!(clean_for(&f, None, Some([300.0, 200.0])).unwrap().0.bytes().unwrap().len(), clean(&f, None).unwrap().0.bytes().unwrap().len());
}

#[test]
fn nothing_is_told_of_things_from_elsewhere() {
    let mut p = example();
    let (bank, shop) = (support::id(&p.model, "Bank"), support::id(&p.model, "Shop"));
    let payments = p.model.objects[&bank].domain.clone();
    let commerce = p.model.objects[&shop].domain.clone();
    // Ledger is in Bank, and by itself on another diagram of the shop's domain
    let ledger = Object { id: "ledger".into(), name: "Ledger".into(), kind: ObjectKind::App, parent: Some(bank.clone()), domain: payments, ..Default::default() };
    p.model.objects.insert("ledger".into(), Arc::new(ledger));
    let on = p.model.diagrams.values().find(|d| d.name == "Inside the shop").unwrap().id.clone();
    let place = |id: &str, o: &str| (id.to_string(), Placement { id: id.into(), object: o.into(), width: 100.0, height: 80.0, ..Default::default() });
    let d = Arc::make_mut(p.model.diagrams.get_mut(&on).unwrap());
    d.placements.retain(|_, p| p.object != bank);
    d.placements.extend([place("ledger-here", "ledger")]);
    let of = |m: &Model| {
        let x = Shown::new(m, &Scope::Domain(commerce.clone()), false, None, false, "s").unwrap();
        let v: Value = serde_json::from_str(&x.json).unwrap();
        v["objects"].as_array().unwrap().iter().find(|o| o["name"] == "Ledger").unwrap().clone()
    };
    let o = of(&p.model);
    assert!(o["whole"] == false && o.get("parent").is_none_or(Value::is_null), "{o}");
    // where a diagram shows both, it can be seen anyway
    let d = Arc::make_mut(p.model.diagrams.get_mut(&on).unwrap());
    d.placements.extend([place("bank-here", &bank)]);
    assert!(of(&p.model)["parent"].is_string());
}

#[test]
fn a_change_that_isnt_shown_isnt_told() {
    let p = example();
    let (api, shop) = (support::id(&p.model, "Orders API"), support::id(&p.model, "Shop"));
    let print = |m: &Model| Shown::new(m, &Scope::Object(api.clone()), false, None, false, "s").unwrap().print;
    let mut m = p.model.clone();
    let other = m.domains.values().find(|d| d.id != m.objects[&shop].domain).unwrap().clone();
    let o = Arc::make_mut(m.objects.get_mut(&shop).unwrap());
    (o.parent, o.name) = (Some(other.root.clone()), "Renamed".into());
    let inside: Vec<Id> = m.objects.values().filter(|o| m.above(&o.id).iter().any(|a| a.id == shop) || o.id == shop).map(|o| o.id.clone()).collect();
    for i in inside {
        Arc::make_mut(m.objects.get_mut(&i).unwrap()).domain = other.id.clone();
    }
    assert_eq!(print(&p.model), print(&m), "what the API is in isn't shown");
    Arc::make_mut(m.objects.get_mut(&api).unwrap()).name = "Orders".into();
    assert_ne!(print(&p.model), print(&m));
}

#[test]
fn going_inside_doesnt_tell_what_was_left_off() {
    let mut p = example();
    let (bank, mail, on) = (support::id(&p.model, "Bank"), support::id(&p.model, "Mail service"), support::id(&p.model, "Business"));
    p.model.connections.insert("left-off".into(), Arc::new(Connection { id: "left-off".into(), name: "Left off".into(), from: bank, to: mail, ..Default::default() }));
    for inside in [false, true] {
        let x = Shown::new(&p.model, &Scope::Diagram(on.clone()), inside, None, false, "s").unwrap();
        assert!(!x.json.contains("Left off"), "{inside}");
    }
    assert!(Shown::new(&p.model, &Scope::Landscape, false, None, false, "s").unwrap().json.contains("Left off"));
}

fn shared(name: &str, p: &Project) -> (Server, User, Id, String) {
    let s = Server::start(name);
    let ann = s.user("Ann");
    let o = ann.organization("Acme");
    ann.send("PATCH", &format!("/organizations/{o}"), Some(json!({ "settings": { "links": true } }))).ok();
    let l = ann.publish(&o, p);
    let v = ann.send("POST", &format!("/landscapes/{l}/links"), Some(json!({ "what": { "kind": "landscape" } }))).ok();
    let t = v["address"].as_str().unwrap().rsplit('/').next().unwrap().to_string();
    (s, ann, l, t)
}

/// Many who look at once don't keep the server from answering the people who work with it, and it's worked out once for all.
#[test]
fn many_visitors_leave_room_for_others() {
    let mut p = example();
    let shop = support::id(&p.model, "Shop");
    let of = p.model.objects[&shop].clone();
    for i in 0..3000 {
        let o = Object { id: format!("o{i}"), name: format!("System {i}"), kind: ObjectKind::System, parent: of.parent.clone(), domain: of.domain.clone(), description: "Words about it. ".repeat(20), ..Default::default() };
        p.model.objects.insert(o.id.clone(), Arc::new(o));
    }
    let (s, ann, l, t) = shared("many-visitors", &p);
    let one = {
        let e = s.watch(&t, None);
        e.wait("ready");
        let begun = Instant::now();
        ann.open(&l).does(rename(&shop, "Once")).ok();
        e.wait("changed");
        begun.elapsed()
    };
    let all: Vec<Events> = (0..150).map(|_| s.watch(&t, None)).collect();
    all.iter().for_each(|e| drop(e.wait("ready")));
    let begun = Instant::now();
    ann.open(&l).does(rename(&shop, "Everybody")).ok();
    let health = Instant::now();
    assert_eq!(http("GET", &format!("{}/health", s.address), &[], None).status, 200);
    let health = health.elapsed();
    all.iter().for_each(|e| drop(e.wait("changed")));
    let many = begun.elapsed();
    println!("one was told after {one:?}, 150 after {many:?}, and the server answered after {health:?}");
    assert!(many < one * 6 + Duration::from_secs(2) && health < Duration::from_secs(2), "{one:?} {many:?} {health:?}");
}

/// One picture is drawn once, however many ask for it at the same moment, and one visitor doesn't get all the places to listen.
#[test]
fn one_visitor_cant_take_it_all() {
    let (s, _, _, t) = shared("one-visitor", &example());
    let d = http("GET", &format!("{}/view/{t}/about", s.address), &[], None).ok()["start"]["diagram"].as_str().unwrap().to_string();
    let url = format!("{}/view/{t}/diagrams/{d}", s.address);
    let all: Vec<_> = (0..40).map(|_| { let u = url.clone(); std::thread::spawn(move || http("GET", &u, &[], None)) }).collect();
    let all: Vec<Answer> = all.into_iter().map(|h| h.join().unwrap()).collect();
    assert!(all.iter().all(|a| a.status == 200 && a.text == all[0].text));
    let listen = |from: &str| {
        let agent: ureq::Agent = ureq::Agent::config_builder().http_status_as_error(false).build().into();
        agent.get(format!("{}/view/{t}/events", s.address)).header("x-forwarded-for", from).call().unwrap()
    };
    let open: Vec<_> = (0..60).map(|_| listen("203.0.113.7")).collect();
    assert_eq!(open.iter().filter(|a| a.status() == 200).count(), 40);
    assert_eq!(listen("203.0.113.8").status(), 200, "somebody else still can");
}

