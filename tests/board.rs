//! Boards without a screen or a network: several people who draw at once, go away and come back, and undo what they did.

use excalidraw_rs::board::join::{fields, same};
use excalidraw_rs::board::mirror::{Change, Mirror, News, Whole, Writing, in_order};
use excalidraw_rs::board::reference::{Now, Reference, drawn, place, reference};
use excalidraw_rs::board::{order, steps::Steps};
use excalidraw_rs::editor::{Editor, Ids, Order};
use excalidraw_rs::model::{Element, Kind, Scene};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Arc;

/// What a server does with changes, as `service/src/boards/keeping.rs` has it.
#[derive(Default)]
struct Server {
    seq: u64,
    all: BTreeMap<String, (u64, Option<Value>)>,
    paper: (u64, String),
    done: BTreeMap<String, u64>,
    news: Vec<News>,
    late: usize,
}

impl Server {
    fn new() -> Server {
        Server { paper: (0, "#ffffff".into()), ..Default::default() }
    }

    fn change(&mut self, c: &Change) -> Result<u64, u64> {
        if let Some(n) = self.done.get(&c.id) {
            return Ok(*n);
        }
        let ids: Vec<String> = c.elements.iter().map(|e| e["id"].as_str().unwrap().into()).chain(c.gone.iter().cloned()).collect();
        if ids.iter().any(|i| self.all.get(i).is_some_and(|x| x.0 > c.base)) {
            self.late += 1;
            return Err(self.seq);
        }
        self.seq += 1;
        for e in &c.elements {
            self.all.insert(e["id"].as_str().unwrap().into(), (self.seq, Some(e.clone())));
        }
        for g in &c.gone {
            self.all.insert(g.clone(), (self.seq, None));
        }
        if let Some(p) = &c.paper {
            self.paper = (self.seq, p.clone());
        }
        self.done.insert(c.id.clone(), self.seq);
        self.news.push(News { seq: self.seq, elements: c.elements.clone(), gone: c.gone.clone(), paper: c.paper.clone(), done: vec![c.id.clone()] });
        Ok(self.seq)
    }

    /// What somebody is told who was away since.
    fn since(&self, after: u64, asked: &[String]) -> News {
        let mut n = News { seq: self.seq, done: asked.iter().filter(|a| self.done.contains_key(*a)).cloned().collect(), paper: (self.paper.0 > after).then(|| self.paper.1.clone()), ..Default::default() };
        for (id, (_, e)) in self.all.iter().filter(|x| x.1.0 > after) {
            match e {
                Some(e) => n.elements.push(e.clone()),
                None => n.gone.push(id.clone()),
            }
        }
        n
    }

    fn whole(&self) -> Whole {
        Whole { seq: self.seq, of: "x".into(), elements: self.all.values().filter_map(|x| x.1.clone()).collect(), paper: self.paper.1.clone() }
    }
}

struct Person {
    ed: Editor,
    m: Mirror,
    /// Sent, and not there yet.
    out: Option<Change>,
    /// Told, and not heard yet.
    waits: Vec<News>,
    online: bool,
    typed: Vec<String>,
}

impl Person {
    fn new(s: &Server) -> Person {
        let w = s.whole();
        let mut ed = Editor::new(Scene { elements: in_order(&w.elements), ..Default::default() });
        ed.set_background(&w.paper);
        ed.commit();
        ed.replace(ed.scene.clone());
        ed.together = Some(Box::<Steps>::default());
        Person { m: Mirror::of(w.seq, &ed), ed, out: None, waits: vec![], online: true, typed: vec![] }
    }

    fn hear(&mut self) {
        for n in std::mem::take(&mut self.waits) {
            self.take(&n);
        }
    }

    fn take(&mut self, n: &News) {
        let odd = self.m.take(n, &mut self.ed, None);
        self.size(odd);
    }

    fn size(&mut self, odd: Vec<String>) {
        for id in &odd {
            let text = self.ed.get(id).unwrap().source_text().to_string();
            self.ed.set_text(id, &text);
        }
        if !odd.is_empty() {
            self.ed.leave_as_is();
        }
    }

    fn send(&mut self, s: &mut Server) {
        if let Some(c) = self.m.to_send(&self.ed) {
            self.out = Some(c);
        }
        let _ = s;
    }

    fn all(&self) -> Vec<(String, BTreeMap<String, Value>)> {
        told(self.ed.elements())
    }
}

/// What's drawn, without how often it was changed.
fn told(all: &[Arc<Element>]) -> Vec<(String, BTreeMap<String, Value>)> {
    all.iter().map(|e| {
        let f = fields(e).into_iter().filter(|(k, v)| !v.is_null() && !["version", "versionNonce", "updated"].contains(&k.as_str())).collect();
        (e.id.clone(), f)
    }).collect()
}

/// Sends and tells until nobody has anything more.
fn settle(s: &mut Server, all: &mut [Person]) {
    for _ in 0..200 {
        let mut quiet = true;
        for i in 0..all.len() {
            all[i].ed.commit();
            all[i].hear();
            all[i].send(s);
            if deliver(s, all, i) {
                quiet = false;
            }
        }
        if quiet && all.iter_mut().all(|p| p.waits.is_empty() && p.m.waiting(&p.ed) == 0) {
            return;
        }
    }
    panic!("it never comes to rest");
}

/// What somebody sent gets there. Gives whether there was anything.
fn deliver(s: &mut Server, all: &mut [Person], i: usize) -> bool {
    let Some(c) = all[i].out.take() else { return false };
    let before = s.news.len();
    match s.change(&c) {
        Ok(n) => all[i].m.was_done(&c.id, n),
        Err(n) => all[i].m.was_late(&c.id, n),
    }
    let new = s.news[before..].to_vec();
    all.iter_mut().filter(|p| p.online).for_each(|p| p.waits.extend(new.iter().cloned()));
    true
}

fn back(s: &Server, p: &mut Person) {
    p.m.got_no_answer();
    p.waits.clear();
    p.online = true;
    // sometimes all of it is told again
    if rand::random_bool(0.3) {
        let asked = p.m.asked();
        let done: Vec<String> = asked.into_iter().filter(|a| s.done.contains_key(a)).collect();
        let odd = p.m.take_whole(&s.whole(), &done, &mut p.ed, None);
        p.size(odd);
    } else {
        let n = s.since(p.m.seq, &p.m.asked());
        p.take(&n);
    }
}

fn shape(ed: &mut Editor, kind: Kind, x: f64) -> String {
    let mut e = ed.new_element(kind, [x, 10.0]);
    (e.width, e.height) = (80.0, 50.0);
    ed.add(e)
}

fn some(ed: &Editor) -> Option<Arc<Element>> {
    let l = ed.elements();
    (!l.is_empty()).then(|| l[rand::random_range(0..l.len())].clone())
}

/// Does something that people do.
fn act(p: &mut Person, who: &str, n: usize, types: bool) {
    let ed = &mut p.ed;
    match rand::random_range(0..12) {
        0 | 1 => drop(shape(ed, [Kind::Rectangle, Kind::Ellipse, Kind::StickyNote][rand::random_range(0..3)].clone(), rand::random_range(0..900) as f64)),
        2 => {
            if let Some(e) = some(ed) {
                ed.selected = Ids::from([e.id.clone()]);
                ed.nudge([rand::random_range(-50..50) as f64, 3.0]);
            }
        }
        3 | 4 if types => {
            // a label or a text, which gets another word
            let id = match some(ed) {
                Some(e) if e.can_hold_text() && e.kind != Kind::Arrow => ed.ensure_label(&e.id),
                Some(e) if e.is_text() => Some(e.id.clone()),
                _ => None,
            };
            if let Some(id) = id {
                let word = format!("{who}{n}");
                let old = ed.get(&id).unwrap().source_text().to_string();
                let mut words: Vec<String> = old.split_whitespace().map(Into::into).collect();
                words.insert(rand::random_range(0..=words.len()), word.clone());
                ed.type_text(&id, &words.join(" "));
                p.typed.push(word);
            }
        }
        5 => {
            if let Some(e) = some(ed) {
                ed.edit(&e.id, |e| e.stroke_color = format!("#0000{:02x}", rand::random_range(0..255)));
            }
        }
        6 => {
            if let Some(e) = some(ed) {
                ed.selected = Ids::from([e.id.clone()]);
                ed.reorder([Order::Front, Order::Back, Order::Forward, Order::Backward][rand::random_range(0..4)]);
            }
        }
        7 if !types => {
            if let Some(e) = some(ed) {
                ed.delete(&Ids::from([e.id.clone()]));
            }
        }
        8 if !types => ed.undo(),
        9 if !types => ed.redo(),
        10 => ed.set_background(["#ffffff", "#fffce8", "#f5faff"][rand::random_range(0..3)]),
        _ => {
            if let Some(e) = some(ed).filter(|e| !e.has_points()) {
                ed.edit(&e.id, |e| (e.width, e.height) = (e.width + 5.0, e.height + 2.0));
            }
        }
    }
    p.ed.commit();
}

/// Gives how often somebody was too late, and had to put theirs together with that of others.
fn run(people: usize, types: bool) -> usize {
    let mut s = Server::new();
    let mut all: Vec<Person> = (0..people).map(|_| Person::new(&s)).collect();
    for n in 0..rand::random_range(20..120) {
        let i = rand::random_range(0..people);
        act(&mut all[i], ["ann", "ben", "cleo"][i], n, types);
        match rand::random_range(0..10) {
            0..=3 => {
                let p = &mut all[i];
                if p.online {
                    p.hear();
                    p.send(&mut s);
                }
            }
            4..=6 if all[i].online => drop(deliver(&mut s, &mut all, i)),
            7 if all[i].online => {
                // the connection is cut, with what's sent lost on the way or not, and no answer either way
                if rand::random_bool(0.5) {
                    deliver(&mut s, &mut all, i);
                    // nobody told them
                    if let Some(c) = s.news.last() {
                        let id = c.done[0].clone();
                        all[i].waits.retain(|w| !w.done.contains(&id));
                    }
                }
                let p = &mut all[i];
                (p.out, p.online) = (None, false);
                p.m.got_no_answer();
                p.waits.clear();
            }
            8 if !all[i].online => back(&s, &mut all[i]),
            _ => {}
        }
    }
    for p in all.iter_mut().filter(|p| !p.online) {
        back(&s, p);
    }
    settle(&mut s, &mut all);
    let truth = in_order(&s.whole().elements);
    for p in &all {
        assert_eq!(p.all(), told(&truth), "everybody has what the server has");
        assert_eq!(p.ed.scene.background(), s.paper.1);
        // nothing leads to what isn't there
        let ids: Vec<&str> = p.ed.elements().iter().map(|e| e.id.as_str()).collect();
        for e in p.ed.elements() {
            assert!(e.container_id.as_deref().is_none_or(|c| ids.contains(&c)), "{e:?}");
        }
    }
    if types {
        let words: Vec<String> = truth.iter().filter(|e| e.is_text()).flat_map(|e| e.source_text().split_whitespace().map(String::from).collect::<Vec<_>>()).collect();
        for w in all.iter().flat_map(|p| &p.typed) {
            assert!(words.contains(w), "{w} was typed, and is gone: {words:?}");
            assert_eq!(words.iter().filter(|x| *x == w).count(), 1, "{w} is there twice");
        }
    }
    s.late
}

#[test]
fn two_and_three_people_at_random() {
    let late: usize = (0..400).map(|_| run(2, false) + run(3, false)).sum();
    assert!(late > 300, "{late}");
}

/// Whoever is cut off and comes back, and whoever writes in the same text: each word is there, once.
#[test]
fn nothing_thats_typed_is_lost() {
    let late: usize = (0..400).map(|_| run(2, true) + run(3, true)).sum();
    assert!(late > 300, "{late}");
}

fn two() -> (Server, Vec<Person>) {
    let s = Server::new();
    let all = vec![Person::new(&s), Person::new(&s)];
    (s, all)
}

#[test]
fn undo_takes_back_only_ones_own() {
    let (mut s, mut all) = two();
    let a = shape(&mut all[0].ed, Kind::Rectangle, 0.0);
    all[0].ed.commit();
    settle(&mut s, &mut all);
    // Ann moves it, Ben colours it and draws another one
    all[0].ed.edit(&a, |e| e.x = 300.0);
    all[0].ed.commit();
    settle(&mut s, &mut all);
    all[1].ed.edit(&a, |e| e.stroke_color = "#ff0000".into());
    let b = shape(&mut all[1].ed, Kind::Ellipse, 500.0);
    all[1].ed.commit();
    settle(&mut s, &mut all);
    all[0].ed.undo();
    settle(&mut s, &mut all);
    for p in &all {
        let e = p.ed.get(&a).unwrap();
        assert_eq!((e.x, e.stroke_color.as_str()), (0.0, "#ff0000"));
        assert!(p.ed.get(&b).is_some());
    }
    all[0].ed.redo();
    settle(&mut s, &mut all);
    assert_eq!(all[1].ed.get(&a).unwrap().x, 300.0);
    // Ben takes back his, and there's nothing more of his to take back
    all[1].ed.undo();
    settle(&mut s, &mut all);
    assert!(all[0].ed.get(&b).is_none() && all[0].ed.get(&a).unwrap().stroke_color != "#ff0000" && !all[1].ed.can_undo());
    // what Ben wrote stays, although Ann takes back the shape that it's in
    let t = all[1].ed.ensure_label(&a).unwrap();
    all[1].ed.type_text(&t, "Ben's words");
    all[1].ed.commit();
    settle(&mut s, &mut all);
    all[0].ed.undo();
    all[0].ed.undo();
    settle(&mut s, &mut all);
    for p in &all {
        assert!(p.ed.get(&a).is_none());
        let t = p.ed.get(&t).unwrap();
        assert_eq!((t.source_text(), t.container_id.as_deref()), ("Ben's words", None));
    }
}

/// What somebody else took away meanwhile doesn't come back because one takes back what one did with it before.
#[test]
fn undo_doesnt_bring_back_what_others_deleted() {
    let (mut s, mut all) = two();
    let mut e = all[0].ed.new_element(Kind::Text, [0.0, 0.0]);
    (e.text, e.original_text) = (Some("Plan".into()), Some("Plan".into()));
    let id = all[1].ed.add(e);
    all[1].ed.commit();
    settle(&mut s, &mut all);
    all[0].ed.type_text(&id, "Plan B");
    all[0].ed.commit();
    settle(&mut s, &mut all);
    all[1].ed.delete(&Ids::from([id.clone()]));
    all[1].ed.commit();
    settle(&mut s, &mut all);
    for back in [true, false] {
        if back { all[0].ed.undo() } else { all[0].ed.redo() }
        settle(&mut s, &mut all);
        assert!(all.iter().all(|p| p.ed.get(&id).is_none()), "{back}");
    }
    // what one deleted oneself does
    all[1].ed.undo();
    settle(&mut s, &mut all);
    assert_eq!(all[0].ed.get(&id).unwrap().source_text(), "Plan B");
}

/// Two who begin to write in the same empty shape at once don't write on top of each other.
#[test]
fn two_texts_in_one_shape() {
    let (mut s, mut all) = two();
    let a = shape(&mut all[0].ed, Kind::Rectangle, 0.0);
    all[0].ed.commit();
    settle(&mut s, &mut all);
    for (p, text) in all.iter_mut().zip(["Ann's", "Ben's"]) {
        let t = p.ed.ensure_label(&a).unwrap();
        p.ed.type_text(&t, text);
        p.ed.commit();
    }
    settle(&mut s, &mut all);
    for p in &all {
        let texts: Vec<_> = p.ed.elements().iter().filter(|e| e.is_text()).collect();
        let mut words: Vec<&str> = texts.iter().map(|t| t.source_text()).collect();
        words.sort();
        assert_eq!(words, ["Ann's", "Ben's"]);
        let within: Vec<_> = texts.iter().filter(|t| t.container_id.as_deref() == Some(a.as_str())).collect();
        assert_eq!(within.len(), 1);
        let (one, two) = (excalidraw_rs::shape::scene_bounds(texts[0]), excalidraw_rs::shape::scene_bounds(texts[1]));
        assert!(one.y2 <= two.y1 || two.y2 <= one.y1, "{one:?} {two:?}");
        assert_eq!(p.ed.get(&a).unwrap().bound_elements.iter().flatten().filter(|b| b.kind == "text").count(), 1);
    }
}

/// What somebody writes isn't on the board yet. What others do with the same text meanwhile is put together with it.
#[test]
fn while_a_text_is_written() {
    let (mut s, mut all) = two();
    let mut e = all[0].ed.new_element(Kind::Text, [0.0, 0.0]);
    (e.text, e.original_text) = (Some("Plan".into()), Some("Plan".into()));
    let id = all[0].ed.add(e);
    all[0].ed.commit();
    settle(&mut s, &mut all);
    let mut writes = String::from("Plan of Ann");
    all[1].ed.type_text(&id, "The Plan");
    all[1].ed.commit();
    all[1].send(&mut s);
    deliver(&mut s, &mut all, 1);
    for n in std::mem::take(&mut all[0].waits) {
        let p = &mut all[0];
        p.m.take(&n, &mut p.ed, Some(Writing { id: &id, text: &mut writes }));
    }
    assert_eq!(writes, "The Plan of Ann");
    // it's deleted by the other one, and stays for as long as it's written in
    all[1].hear();
    all[1].ed.delete(&Ids::from([id.clone()]));
    all[1].ed.commit();
    all[1].send(&mut s);
    deliver(&mut s, &mut all, 1);
    for n in std::mem::take(&mut all[0].waits) {
        let p = &mut all[0];
        p.m.take(&n, &mut p.ed, Some(Writing { id: &id, text: &mut writes }));
    }
    assert!(all[0].ed.get(&id).is_some());
    all[0].ed.type_text(&id, &writes);
    all[0].ed.commit();
    settle(&mut s, &mut all);
    assert_eq!(all[1].ed.get(&id).unwrap().source_text(), "The Plan of Ann");
}

/// A copy that's kept on the computer has what wasn't sent, and what nobody knows about whether it was.
#[test]
fn a_copy_goes_on_after_a_restart() {
    let (mut s, mut all) = two();
    let a = shape(&mut all[0].ed, Kind::Rectangle, 0.0);
    let t = all[0].ed.ensure_label(&a).unwrap();
    all[0].ed.type_text(&t, "one");
    all[0].ed.commit();
    // it gets there, and the answer doesn't come back
    all[0].send(&mut s);
    deliver(&mut s, &mut all, 0);
    all[0].ed.type_text(&t, "one two");
    all[0].ed.commit();
    let mut m = Mirror::of(0, &Editor::default());
    std::mem::swap(&mut m, &mut all[0].m);
    // as if `was_done` and the news had never come
    let mut kept = m.kept(&all[0].ed);
    kept.seq = 0;
    kept.sent = vec![Change { id: s.news[0].done[0].clone(), base: 0, elements: s.news[0].elements.clone(), ..Default::default() }];
    kept.known.clear();
    let kept = serde_json::from_str(&serde_json::to_string(&kept).unwrap()).unwrap();
    // meanwhile Ben writes in it as well
    all[1].hear();
    all[1].ed.type_text(&t, "one three");
    all[1].ed.commit();
    all[1].send(&mut s);
    deliver(&mut s, &mut all, 1);
    let k: excalidraw_rs::board::mirror::Kept = kept;
    let mut ed = Editor::new(Scene { elements: in_order(&k.now), ..Default::default() });
    ed.together = Some(Box::default());
    let p = Person { m: Mirror::again(&k), ed, out: None, waits: vec![], online: false, typed: vec![] };
    all[0] = p;
    let n = s.since(0, &all[0].m.asked());
    all[0].take(&n);
    all[0].online = true;
    all[1].waits.clear();
    let n = s.since(all[1].m.seq, &all[1].m.asked());
    all[1].take(&n);
    settle(&mut s, &mut all);
    for p in &all {
        let text = p.ed.get(&t).unwrap().source_text().to_string();
        let mut words: Vec<&str> = text.split_whitespace().collect();
        words.sort();
        assert_eq!(words, ["one", "three", "two"]);
    }
}

/// Whoever may not change it any more has theirs as a drawing, and sees the board as it is.
#[test]
fn what_cant_be_sent_is_given_back() {
    let (mut s, mut all) = two();
    shape(&mut all[1].ed, Kind::Rectangle, 0.0);
    settle(&mut s, &mut all);
    let mine = shape(&mut all[0].ed, Kind::Ellipse, 100.0);
    all[0].ed.commit();
    let p = &mut all[0];
    p.m.can_change = false;
    assert!(p.m.to_send(&p.ed).is_none());
    let theirs = p.m.give_up(&mut p.ed);
    assert!(theirs.iter().any(|e| e.id == mine) && theirs.len() == 2);
    assert!(p.ed.get(&mine).is_none() && p.ed.elements().len() == 1 && p.m.waiting(&p.ed) == 0 && !p.ed.can_undo());
}

/// The order of drawings is kept in files, and nothing that's only for boards gets into them.
#[test]
fn files_are_as_ever() {
    let (_, mut all) = two();
    let ed = &mut all[0].ed;
    shape(ed, Kind::Rectangle, 0.0);
    shape(ed, Kind::Ellipse, 50.0);
    ed.commit();
    assert!(ed.elements().iter().all(|e| order::index(e).is_some()));
    let v: Value = serde_json::from_str(&ed.scene.to_file()).unwrap();
    assert!(v["elements"].as_array().unwrap().iter().all(|e| e["index"].is_null()));
    let back = Scene::parse(&ed.scene.to_file()).unwrap();
    assert!(back.elements.iter().zip(ed.elements()).all(|(a, b)| a.id == b.id));
    // a drawing of one's own has no words for its order
    let mut own = Editor::default();
    shape(&mut own, Kind::Rectangle, 0.0);
    own.commit();
    assert!(own.elements()[0].extra.get("index").is_none() && own.can_undo());
}

#[test]
fn objects_say_only_what_somebody_may_know() {
    let mut e = Element::new(Kind::Rectangle);
    let r = Reference { landscape: "l-1".into(), object: "o-1".into() };
    place(&mut e, &r);
    assert_eq!(reference(&e), Some(r.clone()));
    let mut odd = e.clone();
    odd.set_custom("excalipanelObject", serde_json::json!({ "landscape": "../x", "object": "o" }));
    assert_eq!(reference(&odd), None);
    let s = Scene { elements: vec![Arc::new(e.clone())], ..Default::default() };
    let words = |now: Option<Now>| drawn(&s, |_| now.clone()).elements.iter().filter(|e| e.is_text()).map(|e| e.source_text().to_string()).collect::<Vec<_>>();
    let there = words(Some(Now::There { name: "Checkout".into(), kind: excalidraw_rs::architecture::ObjectKind::System, within: "Shop".into() }));
    assert_eq!(there, ["Checkout", "System · Shop"]);
    assert!(words(Some(Now::Hidden)).concat() == "An objecthidden from you" && words(Some(Now::Gone { within: "Shop".into() }))[0].starts_with("Not there"));
    // nothing leads back from a copy
    assert!(!drawn(&s, |_| None).to_file().contains("l-1"));
    assert!(same(&e, &e.clone()));
}

/// Run it with `-- --ignored --nocapture`. It's what the app does between two pictures on the screen, and that has to stay short.
#[test]
#[ignore = "only measures"]
fn how_long_it_takes() {
    let ms = |t: std::time::Instant| t.elapsed().as_secs_f64() * 1000.0;
    for many in [1_000, 10_000] {
        let mut s = Server::new();
        let mut words: Vec<String> = vec![];
        (0..many).for_each(|_| words.push(order::between(words.last().map(String::as_str), None).unwrap()));
        let all = words.into_iter().enumerate().map(|(i, w)| {
            let mut e = Element::new(Kind::Rectangle);
            (e.x, e.width, e.height) = (i as f64, 90.0, 50.0);
            e.extra.insert("index".into(), w.into());
            Value::Object(fields(&e))
        });
        for (i, e) in all.enumerate() {
            s.all.insert(e["id"].as_str().unwrap().into(), (i as u64 + 1, Some(e)));
        }
        s.seq = many as u64;
        let t = std::time::Instant::now();
        let mut p = Person::new(&s);
        let opened = ms(t);
        let mut e = p.ed.elements()[5].as_ref().clone();
        e.x += 7.0;
        let t = std::time::Instant::now();
        p.ed.scene.elements[5] = Arc::new(e);
        p.ed.commit();
        p.m.waiting(&p.ed);
        let waiting = ms(t);
        let t = std::time::Instant::now();
        let c = p.m.to_send(&p.ed).unwrap();
        let sent = ms(t);
        s.change(&c).unwrap();
        let t = std::time::Instant::now();
        p.take(&s.news.pop().unwrap());
        let taken = ms(t);
        let t = std::time::Instant::now();
        assert_eq!((0..1000).map(|_| p.m.waiting(&p.ed)).sum::<usize>(), 0);
        let idle = ms(t) / 1000.0;
        let t = std::time::Instant::now();
        p.m.kept(&p.ed);
        println!("{many} elements: opened in {opened:.0} ms, a change is seen in {waiting:.1} ms and made ready in {sent:.1} ms, one is taken in {taken:.1} ms, nothing to do {idle:.4} ms, kept in {:.0} ms", ms(t));
    }
}
