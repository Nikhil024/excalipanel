//! Landscapes that several people work on, without a network: what's sent, and what becomes of changes that meet.

mod support;
#[path = "support/random.rs"]
mod random;
use excalidraw_rs::architecture::shared::{self, Deed, Delta, Refusal, joined, taking_back};
use excalidraw_rs::architecture_ui::example;
use random::{Dice, anything, drawn};
use serde_json::json;
use support::*;

fn open() -> Session {
    Session::new(example())
}

fn id(m: &Model, name: &str) -> Id {
    let o = m.objects.values().find(|o| o.name == name).map(|o| o.id.clone());
    o.or_else(|| m.diagrams.values().find(|d| d.name == name).map(|d| d.id.clone())).or_else(|| m.tags.values().find(|t| t.name == name).map(|t| t.id.clone())).unwrap_or_else(|| panic!("no {name}"))
}

fn patch(kind: Kind, id: &str, v: serde_json::Value) -> Command {
    Command::Patch { kind, id: id.into(), fields: v.as_object().unwrap().clone() }
}

fn change(draft: Option<&str>, c: Vec<Command>) -> Deed {
    Deed::Change { draft: draft.map(Into::into), label: "Do".into(), commands: c }
}

/// What a copy has of a project, but for the images, which are sent by themselves, and what everybody looks at.
fn told(p: &Project) -> serde_json::Value {
    let mut v = serde_json::to_value(p).unwrap();
    v.as_object_mut().unwrap().remove("files");
    v
}

/// C12: whatever is done to a landscape, whoever is told of it has the same as the server, also after it went over the wire.
#[test]
fn a_copy_stays_the_same_as_the_original() {
    let mut kinds = std::collections::BTreeMap::<&str, usize>::new();
    for seed in 1..=60u64 {
        let mut dice = Dice(seed * 104729);
        let mut s = open();
        s.user = "ann".into();
        let mut copy = s.project().clone();
        // Ben is told of all but what only Ann sees
        let mut bens = s.project().clone();
        for n in 0..40 {
            let p = s.project().clone();
            let v = p.versions.get(dice.roll(p.versions.len())).map(|v| v.id.clone());
            let d = p.drafts.get(dice.roll(p.drafts.len())).cloned();
            let deed = match (dice.roll(18), v, d) {
                (0, ..) => Deed::KeepVersion { id: None, name: format!("V{n}"), notes: String::new() },
                (1, ..) => Deed::NewDraft { id: None, name: format!("D{n}"), description: "Why".into() },
                (2, Some(version), _) => Deed::DescribeVersion { version, name: format!("W{n}"), notes: "x".into() },
                (3, Some(version), _) => Deed::Revert { id: None, version, reason: "So".into() },
                (4, Some(version), _) if n % 3 == 0 => Deed::DeleteVersion { version },
                (5, _, Some(d)) => Deed::Merge { id: None, draft: d.id.clone(), choices: vec![], reviewed: (p.revision, d.revision) },
                (6, _, Some(d)) => Deed::ArchiveDraft { draft: d.id, archived: n % 2 == 0 },
                (7, _, Some(d)) if n % 3 == 0 => Deed::DeleteDraft { draft: d.id },
                (7, _, Some(d)) => Deed::DescribeDraft { draft: d.id, name: format!("E{n}"), description: String::new() },
                (8, ..) => Deed::Plan { schedule: Schedule { on: true, hour: (n % 24) as u32, ..Default::default() } },
                (16, ..) => Deed::NewPrivateDraft { id: None, name: format!("P{n}"), description: String::new() },
                (17, _, Some(d)) => Deed::ShowDraft { draft: d.id },
                (9 | 10, _, Some(d)) => match anything(&d.model, &mut dice, &format!("d{n}")) {
                    Some(c) => change(Some(&d.id), vec![c]),
                    None => continue,
                },
                _ => match anything(&p.model, &mut dice, &format!("n{n}")) {
                    Some(c) => change(None, vec![c]),
                    None => continue,
                },
            };
            // as it's sent
            let deed: Deed = serde_json::from_str(&serde_json::to_string(&deed).unwrap()).unwrap();
            let done = shared::carry_out(&mut s, &deed, "Ann", 5000 + n);
            let delta = Delta { time: 5000 + n, ..Delta::between(&p, s.project()) };
            if done.is_err() {
                assert!(delta.is_empty(), "{seed}/{n}: it said no, and did something: {deed:?}");
                continue;
            }
            *kinds.entry(serde_json::to_value(&deed).unwrap()["do"].as_str().map(|s| Box::leak(s.to_string().into_boxed_str()) as &str).unwrap()).or_default() += 1;
            let text = serde_json::to_string(&delta).unwrap();
            serde_json::from_str::<Delta>(&text).unwrap().apply(&mut copy).unwrap_or_else(|e| panic!("{seed}/{n}: {e:?} after {deed:?}"));
            assert_eq!(told(&copy), told(s.project()), "{seed}/{n}: {deed:?}");
            let for_ben = review::seen_by(s.project(), Some("ben")).unwrap_or_else(|| s.project().clone());
            assert!(for_ben.drafts.iter().all(|d| review::private_to(d).is_none()));
            match review::told_to(&delta, Some("ben")) {
                review::Told::All => delta.apply(&mut bens).unwrap(),
                review::Told::Some(d) => {
                    assert!(!serde_json::to_string(&d).unwrap().contains("\"private\""), "{seed}/{n}: {deed:?}");
                    d.apply(&mut bens).unwrap();
                }
                review::Told::Anew => bens = for_ben.clone(),
            }
            assert_eq!(told(&bens), told(&for_ben), "{seed}/{n}: what Ben has after {deed:?}");
        }
    }
    println!("{kinds:?}");
    assert_eq!(kinds.len(), 13, "each was done at least once: {kinds:?}");
    // a version and a proposal don't send all of the model
    let mut s = open();
    let before = s.project().clone();
    s.keep_version("V", "");
    s.new_draft("D", "");
    let d = Delta::between(&before, s.project());
    assert!(serde_json::to_string(&d).unwrap().len() < 2500, "{}", serde_json::to_string(&d).unwrap().len());
}

/// A copy that isn't the one it was made for is of no use, and says so.
#[test]
fn a_change_for_another_copy_is_refused() {
    let mut s = open();
    let (mut other, before) = (s.project().clone(), s.project().clone());
    let bank = id(&other.model, "Bank");
    shared::carry_out(&mut s, &change(None, vec![patch(Kind::Object, &bank, json!({ "name": "Big bank" }))]), "Ann", 1).unwrap();
    let d = Delta::between(&before, s.project());
    Arc::make_mut(other.model.objects.get_mut(&bank).unwrap()).name = "Other".into();
    assert_eq!(d.apply(&mut other).unwrap_err().code, Code::Stale);
    // what somebody looks at is their own
    let (mut mine, on) = (before.clone(), id(&before.model, "Business"));
    let view = Camera { scroll: [5.0, 5.0], zoom: 2.0, extra: Default::default() };
    Arc::make_mut(mine.model.diagrams.get_mut(&on).unwrap()).camera = Some(view.clone());
    let p = before.model.diagrams[&on].placements.keys().next().unwrap().clone();
    let c = s.project().clone();
    shared::carry_out(&mut s, &change(None, vec![patch(Kind::Diagram, &on, json!({ "placements": { p: { "x": 77.0 } } }))]), "Ann", 2).unwrap();
    d.apply(&mut mine).unwrap();
    Delta::between(&c, s.project()).apply(&mut mine).unwrap();
    assert_eq!(mine.model.diagrams[&on].camera, Some(view));
}

/// C12: two people change different things without noticing, and the same thing isn't lost.
#[test]
fn changes_that_meet() {
    let s = open();
    let base = s.model().clone();
    let (shop, bank, on) = (id(&base, "Shop"), id(&base, "Bank"), id(&base, "Business"));
    let after = |c: Vec<Command>| tried(&base, &c, 1).unwrap();
    let ask = |latest: &Model, c: Vec<Command>| joined(&base, None, latest, &c, "Ben", 2);
    let place = |o: &str| base.diagrams[&on].placements.values().find(|p| p.object == *o).unwrap().id.clone();
    // other fields, other objects on a diagram, and other things drawn there
    let latest = after(vec![
        patch(Kind::Object, &shop, json!({ "name": "Store" })),
        patch(Kind::Diagram, &on, json!({ "placements": { place(&shop): { "x": 5.0 } }, "drawing": [drawn("ann", 1.0)] })),
    ]);
    let m = ask(&latest, vec![
        patch(Kind::Object, &shop, json!({ "caption": "Sells" })),
        patch(Kind::Diagram, &on, json!({ "placements": { place(&bank): { "x": 9.0 } }, "drawing": [drawn("ben", 2.0)] })),
    ]).unwrap();
    assert_eq!((m.objects[&shop].name.as_str(), m.objects[&shop].caption.as_str()), ("Store", "Sells"));
    let d = &m.diagrams[&on];
    assert_eq!((d.placements[&place(&shop)].x, d.placements[&place(&bank)].x), (5.0, 9.0));
    assert_eq!(d.drawing.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), ["ann", "ben"]);
    // the same field
    let Err(Refusal::Both(l)) = ask(&latest, vec![patch(Kind::Object, &shop, json!({ "name": "Market" }))]) else { panic!("it's asked about") };
    assert_eq!((l.len(), l[0].field.as_str(), l[0].latest.clone()), (1, "name", Some(json!("Store"))));
    // the same outcome isn't a conflict
    assert!(ask(&latest, vec![patch(Kind::Object, &shop, json!({ "name": "Store" }))]).is_ok());
    // something that's gone can't be moved back to life
    let latest = after(vec![Command::Delete { kind: Kind::Object, id: bank.clone() }]);
    let e = ask(&latest, vec![patch(Kind::Diagram, &on, json!({ "placements": { place(&bank): { "x": 9.0 } } }))]);
    let Err(Refusal::Both(l)) = e else { panic!("{e:?}") };
    assert!(l.iter().any(|o| o.field.starts_with("placements.")), "{l:?}");
}

/// C13: taking back one's own change leaves alone what others did since, even to the same thing.
#[test]
fn only_ones_own_is_taken_back() {
    let mut s = open();
    let (shop, bank, on) = (id(s.model(), "Shop"), id(s.model(), "Bank"), id(s.model(), "Business"));
    let p = s.model().diagrams[&on].placements.values().find(|p| p.object == shop).unwrap().clone();
    let mine = s.run("Move", None, vec![patch(Kind::Diagram, &on, json!({ "placements": { p.id.clone(): { "x": 900.0 } }, "description": "Mine" }))]).unwrap();
    s.run("Others", None, vec![patch(Kind::Diagram, &on, json!({ "name": "For everybody", "description": "Theirs", "placements": { p.id.clone(): { "y": 4.0 } } })), patch(Kind::Object, &shop, json!({ "name": "Store" }))]).unwrap();
    let c = taking_back(s.model(), &mine, false);
    s.run("Undo", None, c).unwrap();
    let d = &s.model().diagrams[&on];
    assert_eq!((d.placements[&p.id].x, d.placements[&p.id].y, d.name.as_str(), d.description.as_str()), (p.x, 4.0, "For everybody", "Theirs"));
    assert_eq!(s.model().objects[&shop].name, "Store");
    s.run("Redo", None, taking_back(s.model(), &mine, true)).unwrap();
    assert_eq!(s.model().diagrams[&on].placements[&p.id].x, 900.0);
    // all that went with something comes back
    let was = s.model().clone();
    let gone = s.run("Delete", None, vec![Command::Delete { kind: Kind::Object, id: shop.clone() }]).unwrap();
    s.run("Others", None, vec![patch(Kind::Object, &bank, json!({ "name": "Big bank" }))]).unwrap();
    s.run("Undo", None, taking_back(s.model(), &gone, false)).unwrap();
    let left = history::differences(&was, s.model());
    assert_eq!(left.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(), ["Big bank"], "{left:#?}");
}

/// The same with changes that are made up: without others it's as it was before, and with others nothing of theirs is lost.
#[test]
fn anything_can_be_taken_back() {
    let (mut all, mut refused) = (0, 0);
    for seed in 1..=400u64 {
        let mut dice = Dice(seed * 6151);
        let mut s = open();
        let mut mine = vec![];
        for _ in 0..1 + dice.roll(4) {
            if let Some(c) = anything(s.model(), &mut dice, "mine") {
                mine.push(c);
            }
        }
        let was = s.model().clone();
        let Ok(set) = s.run("Mine", None, mine) else { continue };
        if set.changes.is_empty() {
            continue;
        }
        let done = s.model().clone();
        all += 1;
        let alone = tried(&done, &taking_back(&done, &set, false), 9).unwrap();
        assert!(alone.problems().is_empty(), "{seed}: {:?}", alone.problems());
        assert_eq!(history::differences(&was, &alone), [], "{seed}");
        let again = tried(&alone, &taking_back(&alone, &set, true), 9).unwrap();
        assert_eq!(history::differences(&done, &again), [], "{seed}, again");
        // and with somebody else in between
        let mut theirs = vec![];
        for _ in 0..1 + dice.roll(3) {
            if let Some(c) = anything(s.model(), &mut dice, "theirs")
                && let Ok(x) = s.run("Theirs", None, vec![c])
            {
                theirs.extend(x.changes);
            }
        }
        let now = s.model().clone();
        if s.run("Undo", None, taking_back(&now, &set, false)).is_err() {
            // it doesn't fit any more, so it's said and nothing happens
            assert!(*s.model() == now);
            refused += 1;
            continue;
        }
        for c in theirs.iter().filter(|c| c.before.is_none() && !set.changes.iter().any(|m| m.id == c.id)) {
            let kept = s.model().get(c.kind, &c.id).is_some();
            assert!(kept || now.get(c.kind, &c.id).is_none(), "{seed}: something of theirs is gone");
        }
    }
    println!("{all} changes, {refused} that couldn't be taken back after others");
    assert!(all > 200 && refused * 5 < all);
}

// ------------------------------------------------------------- copies that are worked on

/// What a server does with a request, without one.
struct Hub {
    s: Session,
    seq: u64,
    log: Vec<Delta>,
    past: Vec<Project>,
    done: std::collections::HashMap<Id, usize>,
}

enum Said {
    Done,
    Nothing,
    No(String, Vec<shared::Overlap>),
}

impl Hub {
    fn new() -> Hub {
        let s = open();
        Hub { seq: 0, log: vec![], past: vec![s.project().clone()], done: Default::default(), s }
    }

    fn ask(&mut self, who: &str, r: &shared::Request) -> Said {
        if self.done.contains_key(&r.id) {
            return Said::Done;
        }
        let before = self.s.project().clone();
        let time = 10_000 + self.seq as i64;
        let done: Result<(), Refusal> = match &r.deed {
            Deed::Change { draft, label, commands } if r.base != self.seq => {
                let of = |p: &Project| match draft {
                    None => Some(p.model.clone()),
                    Some(d) => p.drafts.iter().find(|x| x.id == *d).map(|x| x.model.clone()),
                };
                match (of(&self.past[r.base as usize]), of(&before)) {
                    (Some(base), Some(now)) => {
                        let d = draft.as_ref().and_then(|d| before.drafts.iter().find(|x| x.id == *d).cloned());
                        joined(&base, d.as_ref(), &now, commands, who, time).and_then(|m| {
                            if let Some(d) = draft {
                                self.s.show(Showing::Draft(d.clone()))?;
                            }
                            let done = self.s.become_model(m, label, who, time).map(drop);
                            self.s.show(Showing::Current)?;
                            Ok(done?)
                        })
                    }
                    _ => Err(Error { code: Code::NotFound, message: "gone".into(), id: String::new(), field: String::new() }.into()),
                }
            }
            d => shared::carry_out(&mut self.s, d, who, time).map_err(Refusal::Wrong),
        };
        if let Err(e) = done {
            self.s = Session::new(before);
            return match e {
                Refusal::Wrong(e) => Said::No(e.message, vec![]),
                Refusal::Both(l) => Said::No("both".into(), l),
            };
        }
        let mut d = Delta::between(&before, self.s.project());
        if d.is_empty() {
            return Said::Nothing;
        }
        self.seq += 1;
        (d.seq, d.request, d.author) = (self.seq, r.id.clone(), who.into());
        self.done.insert(r.id.clone(), self.log.len());
        self.log.push(serde_json::from_str(&serde_json::to_string(&d).unwrap()).unwrap());
        self.past.push(self.s.project().clone());
        Said::Done
    }
}

fn copy_of(h: &Hub) -> Session {
    let mut s = Session::mirrored(h.s.project().clone(), h.seq);
    s.mirror_mut().unwrap().can_change = true;
    s
}

/// Sends one, and takes what comes of it. The answer can get lost on the way.
fn send(h: &mut Hub, s: &mut Session, who: &str, lost: bool) {
    let Some(r) = s.mirror_mut().unwrap().to_send() else { return };
    let said = h.ask(who, &serde_json::from_str(&serde_json::to_string(&r).unwrap()).unwrap());
    if lost {
        return;
    }
    match said {
        // what it did comes with the other changes, in order, unless that was before all of it was loaded again
        Said::Done if h.done[&r.id] < s.mirror().unwrap().seq as usize => s.was_done(&r.id),
        Said::Done => {}
        Said::Nothing => s.was_done(&r.id),
        Said::No(why, both) => s.was_refused(&r.id, &why, both, 1),
    }
}

fn hear(h: &Hub, s: &mut Session, most: usize) {
    let from = s.mirror().unwrap().seq as usize;
    for d in h.log[from..].iter().take(most) {
        s.take_delta(d).unwrap();
    }
}

/// C13, C15: three people work at once, with answers that are late or lost, breaks and restarts. In the end all have the same,
/// and whatever isn't in there was put aside.
#[test]
fn copies_end_up_the_same() {
    let (mut sent, mut aside, mut undone) = (0, 0, 0);
    // another start tries others
    let from: u64 = std::env::var("EXCALIPANEL_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    for seed in from..from + 25 {
        let mut dice = Dice(seed * 15_485_863);
        let mut h = Hub::new();
        let mut all: Vec<(String, Session)> = (0..3).map(|i| (format!("P{i}"), copy_of(&h))).collect();
        for n in 0..60 {
            let who = dice.roll(3);
            let away = dice.roll(4) == 0;
            let (name, s) = &mut all[who];
            match dice.roll(13) {
                // too much was missed, or the server was put back
                12 if !away => s.take_whole(h.s.project().clone(), h.seq),
                0..=4 => {
                    let draft = s.project().drafts.iter().find(|d| d.status == DraftStatus::InProgress).map(|d| d.id.clone());
                    if let Some(d) = draft.filter(|_| dice.roll(4) == 0) {
                        s.show(Showing::Draft(d)).unwrap();
                    }
                    if let Some(c) = anything(s.model(), &mut dice, &format!("{name}{n}")) {
                        let _ = s.run(&format!("{name} {n}"), None, vec![c]);
                    }
                    s.show(Showing::Current).unwrap();
                }
                5 => {
                    if s.undo().is_some() {
                        undone += 1;
                    }
                }
                6 => drop(s.redo()),
                7 if n % 5 == 0 => drop(s.new_draft(&format!("Try {n}"), "")),
                7 => drop(s.keep_version(&format!("V {n}"), "")),
                8 | 9 if !away => {
                    let lost = dice.roll(4) == 0;
                    send(&mut h, s, name, lost);
                }
                10 if n % 7 == 0 => {
                    // closed and opened again
                    let kept = serde_json::to_string(&s.mirror().unwrap().kept()).unwrap();
                    let showing_same = serde_json::to_value(s.model()).unwrap();
                    let mut again = Session::mirrored_again(serde_json::from_str(&kept).unwrap());
                    again.mirror_mut().unwrap().can_change = true;
                    let same = history::differences(&serde_json::from_value(showing_same).unwrap(), again.model());
                    assert_eq!(same, [], "{seed}/{n}: something is another after a restart");
                    *s = again;
                }
                _ if !away => {
                    let most = dice.roll(4);
                    hear(&h, s, most);
                }
                _ => {}
            }
            assert!(all[who].1.model().problems().is_empty(), "{seed}/{n}");
        }
        for _ in 0..200 {
            for (name, s) in &mut all {
                hear(&h, s, 1000);
                send(&mut h, s, name, false);
            }
            if all.iter().all(|a| a.1.mirror().unwrap().waiting() == 0 && a.1.mirror().unwrap().seq == h.seq) {
                break;
            }
        }
        for (name, s) in &all {
            let m = s.mirror().unwrap();
            assert_eq!((m.waiting(), m.seq), (0, h.seq), "{seed}: {name} is done");
            assert_eq!(told(s.project()), told(h.s.project()), "{seed}: {name} has something else");
            aside += m.aside.len();
            // each of them says what it was, and has it
            assert!(m.aside.iter().all(|a| !a.label.is_empty() && !a.why.is_empty() && !a.mine.objects.is_empty()));
        }
        sent += h.seq;
    }
    println!("{sent} changes, {aside} put aside, {undone} taken back");
    assert!(sent > 250 && (aside as u64) < sent / 4, "{sent} changes, {aside} put aside");
}

/// C13: undo takes back one's own move, and not what somebody else renamed.
#[test]
fn undo_leaves_others_alone() {
    let mut h = Hub::new();
    let (mut ann, mut ben) = (copy_of(&h), copy_of(&h));
    let (shop, on) = (id(ann.model(), "Shop"), id(ann.model(), "Business"));
    let p = ann.model().diagrams[&on].placements.values().find(|p| p.object == shop).unwrap().clone();
    ann.run("Move", Some(&on), vec![patch(Kind::Diagram, &on, json!({ "placements": { p.id.clone(): { "x": 900.0 } } }))]).unwrap();
    send(&mut h, &mut ann, "Ann", false);
    hear(&h, &mut ben, 9);
    ben.run("Rename", None, vec![patch(Kind::Object, &shop, json!({ "name": "Store" })), patch(Kind::Diagram, &on, json!({ "name": "All of it" }))]).unwrap();
    send(&mut h, &mut ben, "Ben", false);
    hear(&h, &mut ann, 9);
    assert_eq!(ann.can_undo(), Some("Move"));
    ann.undo().unwrap();
    assert_eq!((ann.model().objects[&shop].name.as_str(), ann.model().diagrams[&on].name.as_str(), ann.model().diagrams[&on].placements[&p.id].x), ("Store", "All of it", p.x));
    send(&mut h, &mut ann, "Ann", false);
    hear(&h, &mut ben, 9);
    assert_eq!(ben.model().diagrams[&on].placements[&p.id].x, p.x);
    assert_eq!(h.s.project().journal.last().unwrap().detail, "Undo: Move");
    // what somebody else changed since isn't one's own any more
    ann.redo().unwrap();
    send(&mut h, &mut ann, "Ann", false);
    hear(&h, &mut ben, 9);
    ben.run("Move", None, vec![patch(Kind::Diagram, &on, json!({ "placements": { p.id.clone(): { "x": 1.0 } } }))]).unwrap();
    send(&mut h, &mut ben, "Ben", false);
    hear(&h, &mut ann, 9);
    ann.undo();
    assert!(ann.last_problem.as_ref().is_some_and(|p| p.contains("Others changed this")));
    assert_eq!((ann.model().diagrams[&on].placements[&p.id].x, ann.mirror().unwrap().waiting()), (1.0, 0));
}

/// C13: something that others deleted while it was moved stays deleted, and what was done is told of.
#[test]
fn what_is_gone_stays_gone() {
    let mut h = Hub::new();
    let (mut ann, mut ben) = (copy_of(&h), copy_of(&h));
    let (bank, on) = (id(ann.model(), "Bank"), id(ann.model(), "Business"));
    let p = ann.model().diagrams[&on].placements.values().find(|p| p.object == bank).unwrap().id.clone();
    ben.run("Delete Bank", None, vec![Command::Delete { kind: Kind::Object, id: bank.clone() }]).unwrap();
    send(&mut h, &mut ben, "Ben", false);
    // she was just moving it
    ann.run("Move Bank", None, vec![patch(Kind::Diagram, &on, json!({ "placements": { p.clone(): { "x": 5.0 } } }))]).unwrap();
    ann.run("Rename Shop", None, vec![patch(Kind::Object, &id(&open_model(), "Shop"), json!({ "name": "Store" }))]).unwrap_err();
    let shop = id(ann.model(), "Shop");
    ann.run("Rename Shop", None, vec![patch(Kind::Object, &shop, json!({ "name": "Store" }))]).unwrap();
    hear(&h, &mut ann, 9);
    assert!(!ann.model().objects.contains_key(&bank) && ann.model().objects[&shop].name == "Store");
    let m = ann.mirror().unwrap();
    assert_eq!((m.aside.len(), m.aside[0].label.as_str(), m.waiting()), (1, "Move Bank", 1));
    assert!(m.aside[0].mine.objects.contains_key(&bank), "what it was is still there to be looked at");
    send(&mut h, &mut ann, "Ann", false);
    hear(&h, &mut ann, 9);
    assert!(h.s.model().objects[&shop].name == "Store" && !h.s.model().objects.contains_key(&bank));
}

fn open_model() -> Model {
    // another one than anybody has open, with other ids
    open().model().clone()
}
