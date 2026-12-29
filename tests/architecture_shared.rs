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
        let mut copy = s.project().clone();
        for n in 0..40 {
            let p = s.project().clone();
            let v = p.versions.get(dice.roll(p.versions.len())).map(|v| v.id.clone());
            let d = p.drafts.get(dice.roll(p.drafts.len())).cloned();
            let deed = match (dice.roll(16), v, d) {
                (0, ..) => Deed::KeepVersion { name: format!("V{n}"), notes: String::new() },
                (1, ..) => Deed::NewDraft { name: format!("D{n}"), description: "Why".into() },
                (2, Some(version), _) => Deed::DescribeVersion { version, name: format!("W{n}"), notes: "x".into() },
                (3, Some(version), _) => Deed::Revert { version, reason: "So".into() },
                (4, Some(version), _) if n % 3 == 0 => Deed::DeleteVersion { version },
                (5, _, Some(d)) => Deed::Merge { draft: d.id.clone(), choices: vec![], reviewed: (p.revision, d.revision) },
                (6, _, Some(d)) => Deed::ArchiveDraft { draft: d.id, archived: n % 2 == 0 },
                (7, _, Some(d)) if n % 3 == 0 => Deed::DeleteDraft { draft: d.id },
                (7, _, Some(d)) => Deed::DescribeDraft { draft: d.id, name: format!("E{n}"), description: String::new() },
                (8, ..) => Deed::Plan { schedule: Schedule { on: true, hour: (n % 24) as u32, ..Default::default() } },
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
            let delta = Delta::between(&p, s.project());
            if done.is_err() {
                assert!(delta.is_empty(), "{seed}/{n}: it said no, and did something: {deed:?}");
                continue;
            }
            *kinds.entry(serde_json::to_value(&deed).unwrap()["do"].as_str().map(|s| Box::leak(s.to_string().into_boxed_str()) as &str).unwrap()).or_default() += 1;
            let text = serde_json::to_string(&delta).unwrap();
            serde_json::from_str::<Delta>(&text).unwrap().apply(&mut copy).unwrap_or_else(|e| panic!("{seed}/{n}: {e:?} after {deed:?}"));
            assert_eq!(told(&copy), told(s.project()), "{seed}/{n}: {deed:?}");
        }
    }
    println!("{kinds:?}");
    assert_eq!(kinds.len(), 11, "each was done at least once: {kinds:?}");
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
            // unless it was within what's one's own, and went with it
            assert!(kept || now.get(c.kind, &c.id).is_none() || set.changes.iter().any(|m| m.before.is_none()), "{seed}: something of theirs is gone");
        }
    }
    println!("{all} changes, {refused} that couldn't be taken back after others");
    assert!(all > 200 && refused * 5 < all);
}
