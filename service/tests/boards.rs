//! Boards on the server (D10): who may do what, several people at once, links, and what becomes of them.

mod support;
use excalidraw_rs::board::join::fields;
use excalidraw_rs::board::mirror::{Mirror, News, Whole, in_order};
use excalidraw_rs::board::reference::{Reference, place};
use excalidraw_rs::editor::Editor;
use excalidraw_rs::model::{Element, Kind, Scene, new_id};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::{Duration, Instant};
use support::company::{company, team};
use support::{Answer, DAY, Events, User, http};

fn shape(x: f64) -> Element {
    let mut e = Element::new(Kind::Rectangle);
    (e.x, e.width, e.height) = (x, 80.0, 50.0);
    e
}

fn text(words: &str) -> Element {
    let mut e = Element::new(Kind::Text);
    (e.text, e.original_text, e.width, e.height) = (Some(words.into()), Some(words.into()), 90.0, 25.0);
    e
}

fn sent(e: &Element) -> Value {
    Value::Object(fields(e))
}

fn change(base: u64, all: &[&Element]) -> Value {
    json!({ "id": new_id(), "base": base, "elements": all.iter().map(|e| sent(e)).collect::<Vec<_>>() })
}

trait Draws {
    fn board(&self, o: &str, more: Value) -> String;
    fn draw(&self, b: &str, c: Value) -> Answer;
    fn drawing(&self, b: &str) -> Whole;
    fn put_picture(&self, b: &str, id: &str, mime: &str, bytes: &[u8]) -> Answer;
    fn hear(&self, b: &str, after: u64) -> Events;
}

impl Draws for User {
    fn board(&self, o: &str, more: Value) -> String {
        let mut v = json!({ "request": new_id(), "name": "Ideas" });
        more.as_object().unwrap().iter().for_each(|(k, x)| v[k] = x.clone());
        self.send("POST", &format!("/organizations/{o}/boards"), Some(v)).ok()["id"].as_str().unwrap().into()
    }
    fn draw(&self, b: &str, c: Value) -> Answer {
        self.send("POST", &format!("/boards/{b}/changes"), Some(c))
    }
    fn drawing(&self, b: &str) -> Whole {
        serde_json::from_value(self.get(&format!("/boards/{b}/drawing")).ok()).unwrap()
    }
    fn put_picture(&self, b: &str, id: &str, mime: &str, bytes: &[u8]) -> Answer {
        let auth = format!("Bearer {}", self.token);
        http("PUT", &format!("{}/api/boards/{b}/images/{id}", self.address), &[("authorization", &auth)], Some((mime, bytes)))
    }
    fn hear(&self, b: &str, after: u64) -> Events {
        support::follow(&format!("{}/api/boards/{b}/events?after={after}&as=w1", self.address), Some(("authorization", format!("Bearer {}", self.token))))
    }
}

fn names(a: Answer) -> Vec<String> {
    let mut all: Vec<String> = a.ok().as_array().unwrap().iter().map(|b| b["name"].as_str().unwrap().into()).collect();
    all.sort();
    all
}

fn picture() -> Vec<u8> {
    let mut png = std::io::Cursor::new(vec![]);
    image::RgbaImage::from_pixel(30, 20, image::Rgba([200, 40, 40, 255])).write_to(&mut png, image::ImageFormat::Png).unwrap();
    png.into_inner()
}

// ------------------------------------------------------------------------------- boards

#[test]
fn who_may_do_what_with_a_board() {
    let c = company("board-rights");
    let b = c.ben.board(&c.o, json!({ "folder": " Workshops /  Spring " }));
    let at = format!("/boards/{b}");
    // an admin, an editor, a viewer, and an admin of another organization
    assert_eq!(c.each("GET", &at, None), [200, 200, 200, 404]);
    assert_eq!(c.each("GET", &format!("{at}/drawing"), None), [200, 200, 200, 404]);
    assert_eq!(c.each("GET", &format!("{at}/file"), None), [200, 200, 200, 404]);
    assert_eq!(c.each("GET", &format!("{at}/picture"), None), [204, 204, 204, 404]);
    assert_eq!(c.each("PATCH", &at, Some(json!({ "folder": "Here" }))), [200, 200, 403, 404]);
    assert_eq!(c.each("GET", &format!("{at}/access"), None), [200, 200, 403, 404]);
    assert_eq!(c.each("GET", &format!("{at}/links"), None), [200, 403, 403, 404]);
    for (who, want) in [(&c.ann, 200), (&c.ben, 200), (&c.cleo, 403), (&c.dan, 404)] {
        assert_eq!(who.draw(&b, change(1, &[&shape(1.0)])).status, want);
    }
    assert_eq!(c.each("POST", &format!("{at}/presence"), Some(json!({ "at": "w", "point": [1.0, 2.0] }))), [204, 204, 204, 404]);
    assert_eq!(c.each("POST", &c.at("/boards"), Some(json!({ "request": new_id(), "name": "X" })))[2..], [403, 404]);
    for (who, want) in [(&c.ann, 204), (&c.ben, 204), (&c.cleo, 403), (&c.dan, 404)] {
        assert_eq!(who.put_picture(&b, &new_id(), "image/png", &picture()).status, want);
    }
    assert_eq!(c.eve.get(&at).status, 404);
    assert_eq!(http("GET", &format!("{}/api{at}", c.s.address), &[], None).status, 401);
    // whoever made it manages it, and another editor doesn't
    let eve = &c.eve;
    c.s.join(&c.o, eve, "editor", "edit");
    assert_eq!(eve.send("DELETE", &at, None).status, 403);
    assert_eq!(eve.get(&format!("{at}/access")).status, 403);
    assert_eq!(eve.send("POST", &format!("{at}/restore"), Some(json!({}))).status, 403);
    let i = c.cleo.get(&at).ok();
    assert_eq!((&i["may"], &i["folder"], &i["madeBy"]), (&json!(["export"]), &json!("Here"), &json!("Ben")));
    assert_eq!(c.ben.get(&at).ok()["may"], json!(["change", "export", "manage"]));
    assert_eq!(names(c.cleo.get(&c.at("/boards"))), ["Ideas", "X"]);
    assert_eq!(c.dan.get(&c.at("/boards")).status, 404);
    // only for those who are named: not even its existence is told to others
    let access = |v: Value| c.ben.send("PUT", &format!("{at}/access"), Some(v));
    access(json!({ "closed": true })).ok();
    assert_eq!(c.each("GET", &at, None), [200, 200, 404, 404]);
    assert_eq!((names(c.cleo.get(&c.at("/boards"))), names(eve.get(&c.at("/boards")))), (vec!["X".to_string()], vec!["X".to_string()]));
    assert_eq!(names(c.ann.get(&c.at("/boards"))), ["Ideas", "X"]);
    access(json!({ "people": { &c.cleo.id: "edit" } })).ok();
    // a viewer stays one
    assert_eq!(c.cleo.draw(&b, change(9, &[])).status, 403);
    assert_eq!(c.cleo.get(&at).ok()["access"], "view");
    let v = access(json!({ "people": { &eve.id: "edit" } })).ok();
    let of = |v: &Value, u: &User| v["people"].as_array().unwrap().iter().find(|p| p["user"] == json!(u.id)).cloned().unwrap_or_default();
    assert_eq!((&of(&v, eve)["access"], &of(&v, eve)["why"][0]["by"]), (&json!("edit"), &json!("own")));
    assert_eq!(of(&v, &c.ann)["why"][0]["by"], "admin");
    // somebody of elsewhere can't be named, and whoever made it can't be shut out
    assert_eq!(access(json!({ "people": { &c.dan.id: "view" } })).status, 404);
    assert_eq!(c.ann.send("PUT", &format!("{at}/access"), Some(json!({ "people": { &c.ben.id: "none" } }))).status, 409);
}

#[test]
fn a_board_in_a_landscape_is_for_whoever_may_see_that() {
    let c = company("board-in-landscape");
    let hidden = c.ann.landscape(&c.o);
    let set = |u: &User, a: Value| c.ann.send("PATCH", &c.at(&format!("/members/{}", u.id)), Some(json!({ "grants": { &hidden: a } })));
    assert_eq!(set(&c.cleo, json!("none")).status, 204);
    let b = c.ben.board(&c.o, json!({ "landscape": hidden }));
    let at = format!("/boards/{b}");
    assert_eq!(c.each("GET", &at, None), [200, 200, 404, 404]);
    // Ben may only look at the landscape from now on, and then not even that
    set(&c.ben, json!("view"));
    assert_eq!(c.ben.draw(&b, change(1, &[&shape(1.0)])).status, 403);
    assert_eq!(c.ben.send("DELETE", &at, None).status, 403, "whoever made it manages it for as long as they may change it");
    let news = c.ben.hear(&b, 1);
    news.wait("ready");
    set(&c.ben, json!("none"));
    news.wait("no-access");
    assert_eq!(c.ben.get(&at).status, 404);
    // nobody gets a board into a landscape that they may not change, or one of elsewhere
    let own = c.ben.board(&c.o, json!({}));
    assert_eq!(c.ben.send("PATCH", &format!("/boards/{own}"), Some(json!({ "landscape": hidden }))).status, 404);
    let other = c.dan.landscape(&c.other);
    assert_eq!(c.ann.send("PATCH", &format!("/boards/{own}"), Some(json!({ "landscape": other }))).status, 404);
    assert_eq!(c.ann.send("POST", &c.at("/boards"), Some(json!({ "request": new_id(), "name": "X", "landscape": other }))).status, 404);
    assert_eq!(c.ben.send("PATCH", &format!("/boards/{own}"), Some(json!({ "landscape": c.l }))).ok()["landscape"], json!(c.l));
    // in there he has no more of it than others, and has it back if it's taken out
    let in_l = |a: Value| c.ann.send("PATCH", &c.at(&format!("/members/{}", c.ben.id)), Some(json!({ "grants": { &c.l: a } }))).ok();
    in_l(json!("none"));
    assert_eq!(c.ben.get(&format!("/boards/{own}")).status, 404);
    c.ann.send("PATCH", &format!("/boards/{own}"), Some(json!({ "landscape": "" }))).ok();
    assert_eq!(c.ben.get(&format!("/boards/{own}")).ok()["access"], "edit");
    in_l(json!("edit"));
    c.ann.send("PATCH", &format!("/boards/{own}"), Some(json!({ "landscape": c.l }))).ok();
    // it goes with the landscape
    c.ann.send("DELETE", &format!("/landscapes/{}", c.l), None);
    assert_eq!(c.ben.get(&format!("/boards/{own}")).status, 404);
    assert!(!names(c.ann.get(&c.at("/boards"))).iter().any(|n| n == "Nowhere"));
}

/// Of two who change the same at once one is told to look again. Different things never get in each other's way.
#[test]
fn nothing_is_written_over_what_nobody_had_seen() {
    let c = company("board-late");
    let b = c.ann.board(&c.o, json!({}));
    let (one, two) = (shape(0.0), shape(100.0));
    let news = c.cleo.hear(&b, 1);
    news.wait("ready");
    assert_eq!(c.ann.draw(&b, change(1, &[&one])).ok()["seq"], 2);
    assert_eq!(c.ben.draw(&b, change(1, &[&two])).ok()["seq"], 3, "he hadn't seen hers, and didn't touch it");
    let late = c.ben.draw(&b, change(1, &[&one, &shape(300.0)]));
    let v: Value = serde_json::from_str(&late.text).unwrap();
    assert_eq!((late.status, v["error"].as_str(), v["seq"].as_u64()), (409, Some("late"), Some(3)));
    assert_eq!(c.ann.drawing(&b).elements.len(), 2, "all of it or nothing");
    for n in [2, 3] {
        let n_: News = serde_json::from_value(news.wait("news")).unwrap();
        assert_eq!((n_.seq, n_.elements.len()), (n, 1));
    }
    assert!(news.is_quiet());
    // asked for once more, as the answer got lost: it's done once, and only whoever asked is told so
    let mut r = change(3, &[&shape(5.0)]);
    assert_eq!((c.ann.draw(&b, r.clone()).ok()["seq"].as_u64(), c.ann.draw(&b, r.clone()).ok()["seq"].as_u64()), (Some(4), Some(4)));
    assert_ne!(c.ben.draw(&b, r.clone()).status, 200);
    // what's taken away isn't kept
    r = json!({ "id": new_id(), "base": 4, "elements": [], "gone": [one.id] });
    c.ann.draw(&b, r).ok();
    let n: News = serde_json::from_value(c.cleo.hear(&b, 3).wait("news")).unwrap();
    assert_eq!((n.seq, n.elements.len(), n.gone.clone()), (5, 1, vec![one.id.clone()]));
    let kept: Option<String> = c.s.s.store.db().query_row("SELECT element FROM board_elements WHERE board = ? AND id = ?", [&b, &one.id], |r| r.get(0)).unwrap();
    assert_eq!(kept, None);
    // whoever is ahead of the server loads all of it
    assert_eq!(c.ann.hear(&b, 99).wait("behind"), json!({}));
    assert_eq!(c.ann.draw(&b, change(99, &[&one])).status, 410);
}

#[test]
fn what_cant_be_an_element_isnt_taken() {
    let c = company("board-odd");
    let b = c.ann.board(&c.o, json!({}));
    let of = |f: &dyn Fn(&mut Value)| {
        let mut e = sent(&shape(0.0));
        f(&mut e);
        json!({ "id": new_id(), "base": 1, "elements": [e] })
    };
    let bad: Vec<Value> = vec![
        of(&|e| e["id"] = json!("../x")), of(&|e| e["id"] = json!("")), of(&|e| e["id"] = json!(7)), of(&|e| e["x"] = json!("no")), of(&|e| e["x"] = json!(1e300)), of(&|e| *e = json!(5)), of(&|e| *e = json!({})),
        of(&|e| e["isDeleted"] = json!(true)), of(&|e| e["customData"] = json!({ "x": "y".repeat(600 << 10) })), of(&|e| (e["type"], e["points"]) = (json!("line"), json!([]))),
        // nobody could count further, and no copy of the board could be read again
        of(&|e| e["version"] = json!(i64::MAX)), of(&|e| e["version"] = json!(-1)), of(&|e| e["customData"] = (0..60).fold(json!(1), |v, _| json!([v]))),
        json!({ "id": "../x", "base": 1, "elements": [] }), json!({ "id": new_id(), "base": 1, "elements": [], "gone": ["a b"] }), json!({ "id": new_id(), "base": 1, "elements": [], "paper": "url(https://x)" }),
    ];
    for v in bad {
        let a = c.ann.draw(&b, v.clone());
        assert_eq!(a.status, 400, "{} {}", a.text, v.to_string().chars().take(200).collect::<String>());
    }
    let mut e = shape(0.0);
    (e.kind, e.file_id) = (Kind::Image, Some("not-there".into()));
    assert_eq!(c.ann.draw(&b, change(1, &[&e])).status, 400, "an image comes before what shows it");
    assert_eq!(c.ann.drawing(&b).seq, 1);
    // too much of it
    let many: Vec<Element> = (0..6000).map(|i| shape(i as f64)).collect();
    c.ann.draw(&b, change(1, &many.iter().collect::<Vec<_>>())).ok();
    let more: Vec<Element> = (0..6000).map(|i| shape(i as f64)).collect();
    assert_eq!(c.ann.draw(&b, change(2, &more.iter().collect::<Vec<_>>())).status, 409);
    // what shows something other than an image isn't one
    assert_eq!(c.ann.put_picture(&b, &new_id(), "text/html", b"<script>").status, 400);
    assert_eq!(c.ann.put_picture(&b, "../x", "image/png", b"x").status, 404);
    let i = new_id();
    c.ann.put_picture(&b, &i, "image/png", &picture());
    assert_eq!(c.ann.put_picture(&b, &i, "image/png", b"another one").status, 409);
    let a = c.cleo.get(&format!("/boards/{b}/images/{i}"));
    assert_eq!((a.status, a.header("content-disposition"), a.header("content-type")), (200, Some("attachment"), Some("image/png")));
}

// ------------------------------------------------------------------------ together at random

struct Draft {
    who: User,
    ed: Editor,
    m: Mirror,
    news: Option<Events>,
    typed: Vec<String>,
}

impl Draft {
    fn open(who: &User, b: &str) -> Draft {
        let w = who.drawing(b);
        let mut ed = Editor::new(Scene { elements: in_order(&w.elements), ..Default::default() });
        ed.together = Some(Box::default());
        let m = Mirror::of(w.seq, &ed);
        let news = Some(who.hear(b, w.seq));
        Draft { who: who.clone(), ed, m, news, typed: vec![] }
    }
    fn hear(&mut self) {
        while let Some((name, v)) = self.news.as_ref().and_then(|n| n.get.try_recv().ok()) {
            if name == "news" {
                let n: News = serde_json::from_value(v).unwrap();
                let odd = self.m.take(&n, &mut self.ed, None);
                for id in &odd {
                    let text = self.ed.get(id).unwrap().source_text().to_string();
                    self.ed.set_text(id, &text);
                }
                if !odd.is_empty() {
                    self.ed.leave_as_is();
                }
            }
        }
    }
    fn send(&mut self, b: &str) {
        let Some(c) = self.m.to_send(&self.ed) else { return };
        let a = self.who.draw(b, serde_json::to_value(&c).unwrap());
        let v: Value = serde_json::from_str(&a.text).unwrap();
        match a.status {
            200 => self.m.was_done(&c.id, v["seq"].as_u64().unwrap()),
            409 if v["error"] == "late" => self.m.was_late(&c.id, v["seq"].as_u64().unwrap()),
            n => panic!("{n} {}", a.text),
        }
    }
    fn act(&mut self, n: usize) {
        let ed = &mut self.ed;
        let l = ed.elements().to_vec();
        let some = (!l.is_empty()).then(|| l[rand::random_range(0..l.len())].clone());
        match (rand::random_range(0..7), some) {
            (0 | 1, _) | (_, None) => drop(ed.add(shape(rand::random_range(0..500) as f64))),
            (2, Some(e)) => ed.edit(&e.id, |e| e.x += 7.0),
            (3, Some(e)) if !e.is_text() => ed.delete(&[e.id.clone()].into()),
            (4, _) => ed.undo(),
            (_, Some(e)) => {
                let id = if e.is_text() { Some(e.id.clone()) } else { ed.ensure_label(&e.id) };
                if let Some(id) = id {
                    let word = format!("{}{n}", ed.elements().len() * 1000 + rand::random_range(0..1000));
                    let old = ed.get(&id).unwrap().source_text().to_string();
                    ed.type_text(&id, format!("{old} {word}").trim());
                    self.typed.push(word);
                }
            }
        }
        self.ed.commit();
    }
}

/// Three people on one board over HTTP, each of whom is sometimes away for a while. In the end all have the same as the server.
#[test]
fn three_people_at_once() {
    let c = company("board-three");
    c.s.join(&c.o, &c.eve, "editor", "edit");
    for _ in 0..3 {
        let b = c.ann.board(&c.o, json!({}));
        let (address, people) = (b.clone(), [&c.ann, &c.ben, &c.eve]);
        let done: Vec<Draft> = std::thread::scope(|s| {
            let all: Vec<_> = people.into_iter().map(|u| {
                let b = address.clone();
                s.spawn(move || {
                    let mut d = Draft::open(u, &b);
                    for n in 0..40 {
                        d.act(n);
                        if rand::random_bool(0.1) {
                            d.news = None;
                        }
                        if d.news.is_none() && rand::random_bool(0.3) {
                            d.news = Some(d.who.hear(&b, d.m.seq));
                        }
                        d.hear();
                        if d.news.is_some() {
                            d.send(&b);
                        }
                        std::thread::sleep(Duration::from_millis(rand::random_range(0..6)));
                    }
                    d
                })
            }).collect();
            all.into_iter().map(|t| t.join().unwrap()).collect()
        });
        let mut all = done;
        for d in &mut all {
            d.news = Some(d.who.hear(&b, d.m.seq));
        }
        let until = Instant::now() + Duration::from_secs(30);
        loop {
            for d in &mut all {
                d.hear();
                d.send(&b);
            }
            let seq = c.ann.get(&format!("/boards/{b}")).ok()["revision"].as_u64().unwrap();
            if all.iter_mut().all(|d| d.m.seq == seq && d.m.waiting(&d.ed) == 0) {
                break;
            }
            assert!(Instant::now() < until, "it comes to rest");
            std::thread::sleep(Duration::from_millis(5));
        }
        let plain = |l: &[Arc<Element>]| l.iter().map(|e| (e.id.clone(), e.x, e.source_text().to_string(), e.container_id.clone())).collect::<Vec<_>>();
        let truth = plain(&in_order(&c.ann.drawing(&b).elements));
        assert!(all.iter().all(|d| plain(d.ed.elements()) == truth));
    }
}

// --------------------------------------------------------------------------- what's around it

#[test]
fn files_copies_and_what_was_deleted() {
    let c = company("board-files");
    // with an image, and ids that no server would take
    let mut i = shape(0.0);
    (i.id, i.kind, i.file_id) = ("a/b c".into(), Kind::Image, Some("https://files/1".into()));
    let mut words = text("Hello");
    words.id = "a/b c".into();
    let f = excalidraw_rs::model::FileData { id: "https://files/1".into(), ..excalidraw_rs::model::FileData::from_bytes("image/png", &picture()) };
    let s = Scene { elements: vec![Arc::new(i), Arc::new(words)], files: [(f.id.clone(), Arc::new(f))].into_iter().collect(), app_state: [("viewBackgroundColor".to_string(), json!("#fffce8"))].into_iter().collect() };
    let file: Value = serde_json::from_str(&s.to_file()).unwrap();
    let b = c.ben.board(&c.o, json!({ "drawing": file }));
    let w = c.cleo.drawing(&b);
    assert_eq!((w.elements.len(), w.paper.as_str()), (2, "#fffce8"));
    let id = w.elements.iter().find_map(|e| e["fileId"].as_str()).unwrap().to_string();
    assert_eq!(c.cleo.get(&format!("/boards/{b}/images/{id}")).status, 200);
    let a = c.cleo.get(&format!("/boards/{b}/file"));
    assert!(a.header("content-disposition").unwrap().contains("Ideas.excalidraw"));
    let back = Scene::parse(&a.text).unwrap();
    assert_eq!((back.elements.len(), back.files.len(), back.background()), (2, 1, "#fffce8"));
    let p = c.cleo.get(&format!("/boards/{b}/picture?dark=1"));
    assert_eq!((p.status, p.header("content-type")), (200, Some("image/png")));
    // the same request gives the same board, and another person's is another
    let r = json!({ "request": "r-1", "name": "Once" });
    let once = c.ben.send("POST", &c.at("/boards"), Some(r.clone())).ok();
    assert_eq!(c.ben.send("POST", &c.at("/boards"), Some(r.clone())).ok()["id"], once["id"]);
    assert_eq!(c.ann.send("POST", &c.at("/boards"), Some(r)).status, 400);
    // a copy has the images too, and goes on by itself
    let copy = c.ben.board(&c.o, json!({ "from": b, "name": "" }));
    assert_eq!(c.ben.get(&format!("/boards/{copy}")).ok()["name"], "Ideas copy");
    c.ben.draw(&copy, change(1, &[&shape(4.0)])).ok();
    assert_eq!((c.ben.drawing(&copy).elements.len(), c.ben.drawing(&b).elements.len()), (3, 2));
    assert_eq!(c.ben.get(&format!("/boards/{copy}/images/{id}")).status, 200);
    assert_eq!(c.dan.send("POST", &format!("/organizations/{}/boards", c.other), Some(json!({ "request": new_id(), "name": "x", "from": b }))).status, 404, "nobody copies what they can't see");
    for bad in [json!("no"), json!({ "type": "excalidraw" }), json!({ "elements": [] })] {
        assert_eq!(c.ben.send("POST", &c.at("/boards"), Some(json!({ "request": new_id(), "name": "x", "drawing": bad }))).status, 400);
    }
    // deleted, and had back
    let news = c.cleo.hear(&b, 1);
    news.wait("ready");
    assert_eq!(c.ben.send("DELETE", &format!("/boards/{b}"), None).status, 204);
    news.wait("no-access");
    assert_eq!(c.each("GET", &format!("/boards/{b}"), None), [404; 4]);
    assert_eq!(c.ben.draw(&b, change(1, &[&shape(1.0)])).status, 404);
    assert_eq!(names(c.ben.get(&c.at("/boards?deleted"))), ["Ideas"]);
    assert!(names(c.cleo.get(&c.at("/boards?deleted"))).is_empty());
    c.ben.send("POST", &format!("/boards/{b}/restore"), Some(json!({}))).ok();
    assert_eq!(c.cleo.drawing(&b).elements.len(), 2);
    c.ben.send("DELETE", &format!("/boards/{b}"), None);
    c.s.pass(29 * DAY);
    c.s.s.forget_boards().unwrap();
    assert_eq!(names(c.s.user("Ben").get(&c.at("/boards?deleted"))), ["Ideas"]);
    c.s.pass(2 * DAY);
    let (ann, ben) = (c.s.user("Ann"), c.s.user("Ben"));
    assert_eq!(ben.send("POST", &format!("/boards/{b}/restore"), Some(json!({}))).status, 404);
    c.s.s.forget_boards().unwrap();
    let left: i64 = c.s.s.store.db().query_row("SELECT count(*) FROM board_images WHERE board = ?", [&b], |r| r.get(0)).unwrap();
    assert_eq!(left, 0);
    // an organization isn't deleted with boards in it that somebody may need
    ann.send("DELETE", &format!("/landscapes/{}", c.l), None);
    assert_eq!(ann.send("DELETE", &c.at(""), None).status, 409);
    for x in ann.get(&c.at("/boards")).ok().as_array().unwrap() {
        ann.send("DELETE", &format!("/boards/{}", x["id"].as_str().unwrap()), None);
    }
    assert_eq!(ann.send("DELETE", &c.at(""), None).status, 204);
}

/// An image takes room for as long as something shows it, and a while after it was sent.
#[test]
fn images_that_nothing_shows_are_gone() {
    let c = company("board-images");
    let b = c.ben.board(&c.o, json!({}));
    let there = |b: &str, i: &str| c.s.user("Ben").get(&format!("/boards/{b}/images/{i}")).status;
    let show = |id: &str| {
        let mut e = shape(0.0);
        (e.kind, e.file_id) = (Kind::Image, Some(id.into()));
        e
    };
    let (kept, gone, waits) = (new_id(), new_id(), new_id());
    for i in [&kept, &gone] {
        assert_eq!(c.ben.put_picture(&b, i, "image/png", &picture()).status, 204);
    }
    let (one, two) = (show(&kept), show(&gone));
    c.ben.draw(&b, change(1, &[&one, &two])).ok();
    let copy = c.ben.board(&c.o, json!({ "from": b, "name": "Copy" }));
    c.ben.draw(&b, json!({ "id": new_id(), "base": 2, "elements": [], "gone": [two.id] })).ok();
    c.s.pass(2 * 3_600_000);
    c.s.user("Ben").put_picture(&b, &waits, "image/png", &picture());
    c.s.s.forget_boards().unwrap();
    assert_eq!([&kept, &gone, &waits].map(|i| there(&b, i)), [200, 404, 200]);
    assert_eq!([&kept, &gone].map(|i| there(&copy, i)), [200, 200]);
    // a board that's full has room again as soon as some were taken away
    c.s.s.store.db().execute("INSERT INTO board_images (board, id, mime, print, sent, bytes) WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 298) SELECT ?, 'x' || i, 'image/png', 'x', 0, ? FROM n", excalipanel_service::sql::params![b, picture()]).unwrap();
    assert_eq!(c.s.user("Ben").put_picture(&b, &new_id(), "image/png", &picture()).status, 204);
    assert_eq!((there(&b, "x1"), there(&b, &kept)), (404, 200));
}

/// What's drawn for others takes only so long, whatever somebody put onto a board.
#[test]
fn pictures_have_an_end() {
    let c = company("board-huge");
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "links": true } }))).ok();
    let huge = |i: usize| {
        let mut e = shape(i as f64);
        (e.width, e.height, e.background_color, e.fill_style) = (9e6, 9e6, "#ff0000".into(), "cross-hatch".into());
        e
    };
    let mut frame = shape(0.0);
    (frame.kind, frame.name) = (Kind::Frame, Some("word ".repeat(40_000)));
    for all in [(0..1000).map(huge).collect::<Vec<_>>(), vec![frame], vec![text(&"word ".repeat(40_000))]] {
        let b = c.ann.board(&c.o, json!({}));
        c.ann.draw(&b, change(1, &all.iter().collect::<Vec<_>>())).ok();
        let began = Instant::now();
        assert_eq!(c.ann.get(&format!("/boards/{b}/picture")).status, 200);
        let address = c.ann.send("POST", &format!("/boards/{b}/links"), Some(json!({}))).ok()["address"].as_str().unwrap().to_string();
        let p = http("GET", &format!("{address}/picture"), &[], None);
        assert!(p.status == 409 && p.text.contains("too much"), "{}", p.status);
        assert!(began.elapsed() < Duration::from_secs(20), "{:?}", began.elapsed());
    }
    // the same image again and again is one
    let b = c.ann.board(&c.o, json!({}));
    let id = new_id();
    c.ann.put_picture(&b, &id, "image/png", &picture());
    let all: Vec<Element> = (0..50).map(|i| { let mut e = shape(i as f64 * 90.0); (e.kind, e.file_id) = (Kind::Image, Some(id.clone())); e }).collect();
    c.ann.draw(&b, change(1, &all.iter().collect::<Vec<_>>())).ok();
    let address = c.ann.send("POST", &format!("/boards/{b}/links"), Some(json!({}))).ok()["address"].as_str().unwrap().to_string();
    let p = http("GET", &format!("{address}/picture"), &[], None).text;
    assert_eq!(p.matches("<image").count().max(p.matches("<use").count()), 50);
}

#[test]
fn objects_of_landscapes_on_a_board() {
    let c = company("board-objects");
    let hidden = c.ann.landscape(&c.o);
    c.ann.send("PATCH", &c.at(&format!("/members/{}", c.cleo.id)), Some(json!({ "grants": { &hidden: "none" } })));
    let copy = c.ann.open(&hidden);
    let shop = copy.id("Shop");
    let b = c.ben.board(&c.o, json!({}));
    let (mut one, mut two, mut three) = (shape(0.0), shape(300.0), shape(600.0));
    place(&mut one, &Reference { landscape: hidden.clone(), object: shop.clone() });
    place(&mut two, &Reference { landscape: hidden.clone(), object: "never".into() });
    place(&mut three, &Reference { landscape: c.dan.landscape(&c.other), object: shop.clone() });
    c.ben.draw(&b, change(1, &[&one, &two, &three])).ok();
    let drawn = c.cleo.get(&format!("/boards/{b}/drawing")).text;
    assert!(!drawn.contains("Shop"), "nothing of what it's called is on the board");
    let all = [&one, &two, &three].map(|e| excalidraw_rs::board::reference::reference(e).unwrap());
    let ask = |u: &User| u.send("POST", &c.at("/references"), Some(json!({ "objects": all }))).ok();
    let v = ask(&c.ben);
    let within = copy.p.model.landscape.name.clone();
    assert_eq!(v, json!([{ "state": "there", "name": "Shop", "kind": "system", "within": within }, { "state": "gone", "within": within }, { "state": "hidden" }]));
    // whoever may not see the landscape doesn't even learn whether it's there
    assert_eq!(ask(&c.cleo), json!([{ "state": "hidden" }, { "state": "hidden" }, { "state": "hidden" }]));
    assert_eq!(c.dan.send("POST", &c.at("/references"), Some(json!({ "objects": [] }))).status, 404);
    // it's as it is now
    copy.does(support::rename(&shop, "Store")).ok();
    assert_eq!(ask(&c.ben)[0]["name"], "Store");
    let file = |u: &User| u.get(&format!("/boards/{b}/file")).text;
    assert!(file(&c.ben).contains("Store") && !file(&c.cleo).contains("Store") && !file(&c.ben).contains(&hidden));
}

#[test]
fn links_show_one_board_and_nothing_else() {
    let c = company("board-links");
    let b = c.ann.board(&c.o, json!({ "name": "Plan & <b>" }));
    let at = format!("/boards/{b}/links");
    assert_eq!(c.ann.send("POST", &at, Some(json!({}))).status, 403, "links are off at first");
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "links": true } }))).ok();
    assert_eq!(c.each("POST", &at, Some(json!({}))), [201, 403, 403, 404]);
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "editorsShare": true } }))).ok();
    let r = c.ben.send("POST", &at, Some(json!({ "name": "For the workshop" }))).ok();
    let (id, address) = (r["link"]["id"].as_str().unwrap().to_string(), r["address"].as_str().unwrap().to_string());
    let token = address.rsplit('/').next().unwrap().to_string();
    assert!(address.contains("/board/"));
    let (landscape, hidden) = (c.l.clone(), c.ann.open(&c.l).id("Shop"));
    let mut o = shape(0.0);
    place(&mut o, &Reference { landscape, object: hidden });
    let mut words = text("<script>alert(1)</script>");
    words.y = 200.0;
    c.ann.draw(&b, change(1, &[&o, &words])).ok();
    let guest = |path: &str, session: Option<&str>| http("GET", &format!("{address}{path}"), &session.map(|s| vec![("x-excalipanel-link", s)]).unwrap_or_default(), None);
    let page = guest("", None);
    assert!(page.text.contains("board.js") && page.header("content-security-policy").unwrap().contains("script-src 'self'") && !page.text.contains("Plan"));
    let v: Value = serde_json::from_str(&guest("/about", None).text).unwrap();
    assert_eq!(v, json!({ "name": "Plan & <b>", "revision": 2 }));
    let p = guest("/picture", None);
    assert!(p.status == 200 && p.text.contains("<svg") && !p.text.contains("Shop") && !p.text.contains("<script") && !p.text.contains(&c.l));
    assert!(p.header("content-security-policy").unwrap().contains("sandbox") && p.header("x-robots-tag").is_some());
    // it's good for nothing else, and nothing else is good for it
    for other in ["/view", "/embed"] {
        assert_eq!(http("GET", &format!("{}{other}/{token}/about", c.s.address), &[], None).status, 404);
    }
    let l = c.ann.send("POST", &format!("/landscapes/{}/links", c.l), Some(json!({ "what": { "kind": "landscape" } }))).ok();
    let theirs = l["address"].as_str().unwrap().rsplit('/').next().unwrap().to_string();
    assert_eq!(http("GET", &format!("{}/board/{theirs}/about", c.s.address), &[], None).status, 404);
    // whoever has it open hears that something was changed, and not what
    let news = support::follow(&format!("{address}/events"), None);
    assert_eq!(news.wait("ready"), json!({ "revision": 2 }));
    c.ben.draw(&b, change(2, &[&shape(900.0)])).ok();
    assert_eq!(news.wait("changed"), json!({ "revision": 3 }));
    // with a password from now on
    let set = |v: Value| c.ben.send("PATCH", &format!("{at}/{id}"), Some(v));
    assert_eq!(set(json!({ "password": "short" })).status, 400);
    assert_eq!(set(json!({ "password": "correct horse" })).ok()["password"], true);
    news.wait("closed");
    assert_eq!(guest("/picture", None).status, 401);
    let try_it = |p: &str| http("POST", &format!("{address}/password"), &[], Some(("application/json", json!({ "password": p }).to_string().as_bytes())));
    let session: Value = serde_json::from_str(&try_it("correct horse").text).unwrap();
    let session = session["session"].as_str().unwrap();
    assert_eq!(guest("/picture", Some(session)).status, 200);
    for n in 0..6 {
        assert_eq!(try_it("wrong").status, if n < 5 { 401 } else { 429 });
    }
    // another password closes the sessions of the old one
    set(json!({ "password": "another one" })).ok();
    assert_eq!(guest("/picture", Some(session)).status, 401);
    set(json!({ "password": null, "ends": support::START + 3_600_000 })).ok();
    assert_eq!(guest("/about", None).status, 200);
    c.s.pass(3_700_000);
    assert_eq!(guest("/about", None).status, 410);
    set(json!({ "ends": null })).ok();
    // gone with the board, back with it, and off with the setting
    c.ann.send("DELETE", &format!("/boards/{b}"), None);
    assert_eq!(guest("/about", None).status, 404);
    c.ann.send("POST", &format!("/boards/{b}/restore"), Some(json!({}))).ok();
    assert_eq!(guest("/about", None).status, 200);
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "links": false } }))).ok();
    assert_eq!(guest("/about", None).status, 404);
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "links": true } }))).ok();
    assert_eq!(c.ben.send("DELETE", &format!("{at}/{id}"), None).status, 204);
    assert_eq!(guest("/about", None).status, 404);
    // nothing that lets somebody in is in the log
    let log = c.ann.get(&c.at("/audit?most=500")).text;
    assert!(log.contains("link.created") && log.contains("link.opened") && !log.contains(&token) && !log.contains("correct horse"));
}

#[test]
fn keys_reach_boards_as_they_reach_landscapes() {
    let c = company("board-keys");
    let hidden = c.ann.landscape(&c.o);
    let (beside, within, other) = (c.ann.board(&c.o, json!({ "name": "Beside" })), c.ann.board(&c.o, json!({ "name": "Within", "landscape": c.l })), c.ann.board(&c.o, json!({ "name": "Other", "landscape": hidden })));
    let closed = c.ann.board(&c.o, json!({ "name": "Closed", "closed": true }));
    let (all, some) = (c.ann.program(&c.o, "All", "write", &[]), c.ann.program(&c.o, "Some", "write", &[&c.l]));
    let (read, admin) = (c.ann.program(&c.o, "Read", "read", &[]), c.ann.program(&c.o, "Admin", "admin", &[]));
    let list = |p: &support::Program| p.get("/boards").ok()["items"].as_array().unwrap().iter().map(|b| b["name"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert_eq!(list(&all), ["Beside", "Other", "Within"]);
    assert_eq!(list(&some), ["Within"]);
    assert_eq!(list(&admin), ["Beside", "Closed", "Other", "Within"]);
    for (b, want) in [(&beside, 404), (&other, 404), (&closed, 404), (&within, 200)] {
        assert_eq!(some.get(&format!("/boards/{b}")).status, want);
        assert_eq!(some.get(&format!("/boards/{b}/drawing")).status, want);
    }
    assert_eq!(read.send("POST", "/boards", Some(json!({ "name": "X" }))).status, 403);
    assert_eq!(some.send("POST", "/boards", Some(json!({ "name": "X" }))).status, 403);
    assert_eq!(some.send("POST", "/boards", Some(json!({ "name": "X", "landscape": hidden }))).status, 404);
    let file: Value = serde_json::from_str(&Scene { elements: vec![Arc::new(shape(1.0))], ..Default::default() }.to_file()).unwrap();
    let made = some.send("POST", "/boards", Some(json!({ "name": "Mine", "landscape": c.l, "drawing": file })));
    assert_eq!((made.status, made.header("revision")), (201, Some("1")));
    let mine = made.ok()["id"].as_str().unwrap().to_string();
    assert_eq!(c.ben.drawing(&mine).elements.len(), 1);
    let d: Value = some.get(&format!("/boards/{mine}/drawing")).ok();
    assert_eq!((d["type"].as_str(), d["elements"].as_array().unwrap().len()), (Some("excalidraw"), 1));
    // what it made it can delete, and what others made only a key for admins
    assert_eq!(some.send("DELETE", &format!("/boards/{within}"), None).status, 403);
    assert_eq!(some.send("DELETE", &format!("/boards/{mine}"), None).status, 204);
    assert_eq!(read.send("DELETE", &format!("/boards/{within}"), None).status, 403);
    assert_eq!(admin.send("DELETE", &format!("/boards/{within}"), None).status, 204);
    assert_eq!(all.get("/boards?folder=x&limit=1").ok()["items"], json!([]));
    assert_eq!(c.dan.program(&c.other, "Theirs", "admin", &[]).get(&format!("/boards/{beside}")).status, 404);
    // one for some landscapes isn't for what only some people get to there, whatever its level
    let shut = c.ann.board(&c.o, json!({ "name": "Shut", "landscape": c.l, "closed": true }));
    let near = c.ann.program(&c.o, "Near", "admin", &[&c.l]);
    assert_eq!((near.get(&format!("/boards/{shut}")).status, near.get(&format!("/landscapes/{}", c.l)).status, admin.get(&format!("/boards/{shut}")).status), (404, 200, 200));
    // what nobody but admins could see after that isn't made by another key
    let n = admin.get("/boards").ok()["items"].as_array().unwrap().len();
    for p in [&all, &near] {
        assert_eq!(p.send("POST", "/boards", Some(json!({ "name": "Mine", "closed": true, "landscape": c.l }))).status, 403);
    }
    assert_eq!(admin.get("/boards").ok()["items"].as_array().unwrap().len(), n);
    assert_eq!(admin.send("POST", "/boards", Some(json!({ "name": "Theirs", "closed": true }))).status, 201);
}

/// What an assistant makes is of whoever let it in: they can see it, and decide about it.
#[test]
fn a_board_by_an_assistant() {
    let c = company("board-assistant");
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "assistants": "write" } }))).ok();
    c.s.join(&c.o, &c.eve, "editor", "none");
    let (_, key) = c.s.s.add_assistant(&c.o, &c.eve.id, &serde_json::from_value(json!({ "name": "Helper", "level": "write" })).unwrap()).unwrap();
    let helper = support::Program { id: String::new(), key, address: c.s.address.clone() };
    for closed in [false, true] {
        let made = helper.send("POST", "/boards", Some(json!({ "name": "Notes", "closed": closed })));
        assert_eq!(made.status, 201, "{}", made.text);
        let b = made.ok()["id"].as_str().unwrap().to_string();
        let i = c.eve.get(&format!("/boards/{b}")).ok();
        assert_eq!((&i["access"], &i["manages"]), (&json!("edit"), &json!(true)));
        assert_eq!(c.ben.get(&format!("/boards/{b}")).status, if closed { 404 } else { 200 });
        assert_eq!(c.eve.send("DELETE", &format!("/boards/{b}"), None).status, 204);
    }
}

/// A board that went with its landscape keeps nobody from deleting the organization.
#[test]
fn boards_go_with_their_landscape() {
    let c = company("board-gone-with-it");
    c.ann.board(&c.o, json!({ "landscape": c.l }));
    c.ann.send("DELETE", &format!("/landscapes/{}", c.l), None);
    let a = c.ann.send("DELETE", &c.at(""), None);
    assert_eq!(a.status, 204, "{}", a.text);
    let left: i64 = c.s.s.store.db().query_row("SELECT count(*) FROM boards", [], |r| r.get(0)).unwrap();
    assert_eq!(left, 0);
}

/// Whoever leaves has nothing on boards any more, what they drew and made stays under their name, and a change is in the log with who did it.
#[test]
fn who_left_and_what_was_written_down() {
    let c = company("board-left");
    let b = c.ben.board(&c.o, json!({}));
    c.ben.draw(&b, change(1, &[&shape(1.0)])).ok();
    c.ben.draw(&b, change(2, &[&shape(2.0)])).ok();
    c.ben.send("PUT", &format!("/boards/{b}/access"), Some(json!({ "closed": true, "people": { &c.cleo.id: "view" } }))).ok();
    c.dan.get(&format!("/boards/{b}"));
    let news = c.ben.hear(&b, 3);
    news.wait("ready");
    assert_eq!(c.ann.send("DELETE", &c.at(&format!("/members/{}", c.ben.id)), None).status, 204);
    news.wait("no-access");
    assert_eq!(c.ben.get(&format!("/boards/{b}")).status, 404);
    let i = c.ann.get(&format!("/boards/{b}")).ok();
    assert_eq!((&i["madeBy"], &i["changedBy"]), (&json!("Ben"), &json!("Ben")));
    // back in, he has nothing left of it
    c.s.join(&c.o, &c.ben, "editor", "edit");
    assert_eq!(c.ben.get(&format!("/boards/{b}")).status, 404);
    let v = c.ann.get(&c.at("/audit?most=500")).ok();
    let all: Vec<&Value> = v["entries"].as_array().or(v.as_array()).unwrap().iter().collect();
    let count = |a: &str| all.iter().filter(|e| e["action"] == a && e["target"]["name"] == "Ideas").count();
    assert_eq!((count("board.created"), count("board.changed"), count("board.access-changed")), (1, 1, 1), "{v:#}");
    let e = all.iter().find(|e| e["action"] == "board.access-changed").unwrap();
    assert_eq!((&e["details"]["closed"], &e["details"]["grants"][&c.cleo.id], &e["actor"]["name"]), (&json!(true), &json!("view"), &json!("Ben")));
}

/// A backup, and another server with Postgres or a file, have the boards with their images.
#[test]
fn boards_are_in_backups() {
    let mut c = company("board-backup");
    let b = c.ann.board(&c.o, json!({}));
    let id = new_id();
    c.ann.put_picture(&b, &id, "image/png", &picture());
    let mut e = shape(0.0);
    (e.kind, e.file_id) = (Kind::Image, Some(id.clone()));
    c.ann.draw(&b, change(1, &[&e])).ok();
    let to = support::folder("board-backup-to");
    excalipanel_service::backups::write(&c.s.s.store, &to.join("server.db")).unwrap();
    // what comes after it isn't there any more, and whoever had it is told to load it again
    c.ann.draw(&b, change(2, &[&shape(5.0)])).ok();
    c.s.go_on_with(to);
    assert_eq!(c.ann.drawing(&b).seq, 2);
    assert_eq!(c.ann.get(&format!("/boards/{b}/images/{id}")).status, 200);
    c.ann.hear(&b, 3).wait("behind");
}

// ------------------------------------------------------------------------------- teams

/// Whoever is taken out of a team loses it at once: also whoever has it open, what they let assistants do, and whom they invited.
#[test]
fn out_of_a_team_out_of_its_landscapes() {
    let c = company("team-out");
    c.s.join(&c.o, &c.eve, "editor", "none");
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "assistants": "write", "editorsInvite": true } }))).ok();
    let orders = team(&c, "Orders", &[&c.eve]);
    let at = format!("/landscapes/{}", c.l);
    let board = c.ann.board(&c.o, json!({ "closed": true }));
    c.ann.send("PUT", &format!("/boards/{board}/access"), Some(json!({ "teams": { &orders: "edit" } }))).ok();
    let give = |a: Value| c.ann.send("PUT", &format!("{at}/access/teams/{orders}"), Some(json!({ "access": a }))).status;
    let into = |is_in: bool| c.ann.send(if is_in { "PUT" } else { "DELETE" }, &c.at(&format!("/teams/{orders}/members/{}", c.eve.id)), None).status;
    give(json!("edit"));
    let (_, key) = c.s.s.add_assistant(&c.o, &c.eve.id, &serde_json::from_value(json!({ "name": "Helper", "level": "write" })).unwrap()).unwrap();
    let helper = support::Program { id: String::new(), key, address: c.s.address.clone() };
    for way in 0..3 {
        assert_eq!(helper.get(&at).status, 200);
        assert_eq!(c.eve.draw(&board, change(c.eve.drawing(&board).seq, &[&shape(way as f64)])).status, 200);
        let invited = c.invite(&c.eve, json!({ "emails": [format!("new{way}@example.com")], "role": "viewer", "everywhere": "none", "grants": { &c.l: "view" } }));
        assert_eq!(invited.status, 201, "{}", invited.text);
        let (news, on_board) = (c.eve.listen(&c.l, c.ann.open(&c.l).seq), c.eve.hear(&board, 1));
        news.wait("ready");
        on_board.wait("ready");
        match way {
            0 => assert_eq!(into(false), 204),
            1 => {
                assert_eq!(give(Value::Null), 204);
                c.ann.send("PUT", &format!("/boards/{board}/access"), Some(json!({ "teams": { &orders: null } }))).ok();
            }
            _ => assert_eq!(c.ann.send("DELETE", &c.at(&format!("/teams/{orders}")), None).status, 204),
        }
        news.wait("no-access");
        on_board.wait("no-access");
        assert_eq!((c.eve.get(&at).status, c.eve.get(&format!("/boards/{board}")).status, helper.get(&at).status), (404, 404, 404), "way {way}");
        let waiting = c.ann.get(&c.at("/invitations")).ok();
        assert!(waiting.as_array().unwrap().iter().all(|i| i["state"] != "pending"), "{waiting}");
        if way < 2 {
            into(true);
            give(json!("edit"));
            c.ann.send("PUT", &format!("/boards/{board}/access"), Some(json!({ "teams": { &orders: "edit" } }))).ok();
        }
    }
}

/// Run it with `-- --ignored --nocapture`, and with `--release` for what people have.
#[test]
#[ignore = "only measures"]
fn how_long_it_takes() {
    let c = company("boards-measured");
    let ms = |t: Instant| t.elapsed().as_secs_f64() * 1000.0;
    for many in [1_000, 4_000, 10_000] {
        let b = c.ben.board(&c.o, json!({}));
        let all: Vec<Element> = (0..many).map(|i| if i % 2 == 0 { shape(i as f64 * 20.0 % 9000.0) } else { text("What could go wrong here") }).map(|mut e| { e.y = (e.x * 7.0) % 5000.0; e }).collect();
        let t = Instant::now();
        for some in all.chunks(1000) {
            let base = c.ben.drawing(&b).seq;
            c.ben.draw(&b, change(base, &some.iter().collect::<Vec<_>>())).ok();
        }
        let put = ms(t);
        let t = Instant::now();
        let w = c.ann.drawing(&b);
        let got = ms(t);
        let events = c.ann.hear(&b, w.seq);
        events.wait("ready");
        let t = Instant::now();
        let mut e = all[0].clone();
        (e.x, e.version) = (5.0, 2);
        c.ben.draw(&b, change(w.seq, &[&e])).ok();
        let answered = ms(t);
        events.wait("news");
        let seen = ms(t);
        let t = Instant::now();
        let p = c.ann.get(&format!("/boards/{b}/picture"));
        println!("{many} elements: put there in {put:.0} ms, got in {got:.0} ms, a change is answered in {answered:.1} ms and seen in {seen:.1} ms, picture {} in {:.0} ms", p.status, ms(t));
    }
}
