//! What a review of history, versions, proposals and decisions found, and what was mended since.

mod support;
use excalidraw_rs::architecture::merge::{Choices, Clash, Merged, Side, Spot};
use excalidraw_rs::architecture::{DecisionStatus, DraftStatus, Showing};
use excalidraw_rs::architecture_ui::example;
use serde_json::json;
use std::collections::BTreeMap;
use support::*;

fn open() -> Session {
    let mut s = Session::new(example());
    s.author = "Ann".into();
    s
}

fn id(m: &Model, name: &str) -> Id {
    let o = m.objects.values().find(|o| o.name == name).map(|o| o.id.clone());
    o.or_else(|| m.diagrams.values().find(|d| d.name == name).map(|d| d.id.clone()))
        .or_else(|| m.connections.values().find(|c| c.name == name).map(|c| c.id.clone()))
        .or_else(|| m.tags.values().find(|c| c.name == name).map(|c| c.id.clone()))
        .unwrap_or_else(|| panic!("no {name}"))
}

fn patch(kind: Kind, id: &str, v: serde_json::Value) -> Command {
    Command::Patch { kind, id: id.into(), fields: v.as_object().unwrap().clone() }
}

fn delete(kind: Kind, id: &str) -> Command {
    Command::Delete { kind, id: id.into() }
}

fn does(s: &mut Session, label: &str, c: Vec<Command>) {
    s.run(label, None, c).unwrap_or_else(|e| panic!("{label}: {e:?}"));
}

fn spot(kind: Kind, id: &str, field: &str) -> Spot {
    Spot { kind, id: id.into(), field: field.into() }
}

fn new_object(m: &Model, id: &str, name: &str, kind: ObjectKind, parent: &str) -> Command {
    let domain = m.objects[parent].domain.clone();
    Command::Put { record: Record::Object(Arc::new(Object { id: id.into(), name: name.into(), kind, parent: Some(parent.into()), domain, ..Default::default() })) }
}

fn decision(id: &str, number: u32) -> Decision {
    Decision { id: id.into(), number, title: format!("Decision {id}"), ..Default::default() }
}

fn put(d: Decision) -> Command {
    Command::Put { record: Record::Decision(Arc::new(d)) }
}

/// Starts a proposal, does one thing in it and another to how things are now. Leaves the current state shown.
fn apart(s: &mut Session, draft: impl FnOnce(&Model) -> Vec<Command>, now: impl FnOnce(&Model) -> Vec<Command>) -> Id {
    let a = s.new_draft("Plan", "");
    s.show(Showing::Draft(a.clone())).unwrap();
    let c = draft(s.model());
    does(s, "Draft", c);
    s.show(Showing::Current).unwrap();
    let c = now(s.model());
    does(s, "Now", c);
    a
}

/// Decides all there is for one side, as often as something new comes up. What can only be left out is.
fn decide(s: &Session, a: &str, side: Side) -> (Merged, Choices) {
    let mut choices = Choices::new();
    for _ in 0..12 {
        let m = s.merged(a, &choices).unwrap();
        if m.is_ready() {
            return (m, choices);
        }
        for c in m.conflicts.iter().filter(|c| c.choice.is_none()) {
            choices.insert(c.at.clone(), if matches!(c.clash, Clash::Invalid(_)) { Side::Latest } else { side });
        }
    }
    (s.merged(a, &choices).unwrap(), choices)
}

fn can_be_decided(s: &Session, a: &str) {
    for side in [Side::Latest, Side::Draft] {
        let (m, _) = decide(s, a, side);
        let open: Vec<_> = m.conflicts.iter().filter(|c| c.choice.is_none()).map(|c| (&c.name, &c.clash)).collect();
        assert!(m.is_ready(), "with all chosen for {side:?}, this can still not be decided: {open:#?}");
        assert!(m.model.problems().is_empty());
    }
}

fn reviewed(s: &Session, a: &str) -> (u64, u64) {
    (s.project().revision, s.draft(a).unwrap().revision)
}

// ------------------------------------------------------- merges that never end

/// Something of its own that no flow or diagram has yet, with something in it.
fn with_archive() -> Session {
    let mut s = open();
    let root = s.model().domains.values().next().unwrap().root.clone();
    let c = vec![new_object(s.model(), "archive", "Archive", ObjectKind::System, &root)];
    does(&mut s, "Add", c);
    let c = vec![new_object(s.model(), "reader", "Reader", ObjectKind::App, "archive")];
    does(&mut s, "Add", c);
    s
}

#[test]
fn merge_of_a_deleted_object_that_a_decision_is_about() {
    let mut s = with_archive();
    does(&mut s, "Decide", vec![put(Decision { objects: vec!["archive".into()], status: DecisionStatus::Accepted, ..decision("adr", 1) })]);
    // nothing at all is done meanwhile
    let a = s.new_draft("Without it", "");
    s.show(Showing::Draft(a.clone())).unwrap();
    does(&mut s, "Delete", vec![delete(Kind::Object, "archive")]);
    can_be_decided(&s, &a);
}

#[test]
fn merge_of_an_object_put_on_a_diagram_and_deleted_meanwhile() {
    let mut s = open();
    let (mail, support) = (id(s.model(), "Mail service"), id(s.model(), "Support"));
    let on = s.model().diagrams[&support].placements.values().find(|p| p.object == mail).map(|p| p.id.clone());
    if let Some(p) = on {
        does(&mut s, "Take off", vec![Command::Unplace { diagram: support.clone(), placement: p }]);
    }
    let place = Placement { id: "pm".into(), object: mail.clone(), x: 900.0, y: 900.0, width: 200.0, height: 100.0, ..Default::default() };
    let a = apart(&mut s, |_| vec![Command::Place { diagram: support.clone(), placement: place }], |_| vec![delete(Kind::Object, &mail)]);
    can_be_decided(&s, &a);
}

#[test]
fn merge_of_a_deleted_object_that_was_connected_meanwhile() {
    let mut s = with_archive();
    let bank = id(s.model(), "Bank");
    let c = Connection { id: "cnew".into(), name: "Asks".into(), from: bank, to: "archive".into(), ..Default::default() };
    let a = apart(&mut s, |_| vec![delete(Kind::Object, "archive")], |_| vec![Command::Put { record: Record::Connection(Arc::new(c)) }]);
    can_be_decided(&s, &a);
}

#[test]
fn merge_of_a_deleted_object_with_something_in_it_that_is_to_be_kept() {
    let mut s = with_archive();
    let a = apart(&mut s, |_| vec![delete(Kind::Object, "archive")], |_| vec![patch(Kind::Object, "reader", json!({ "caption": "Changed since" }))]);
    // "keep it" is offered for the reader, but it can't be had
    can_be_decided(&s, &a);
}

#[test]
fn merge_of_an_object_that_both_put_on_the_same_diagram() {
    let mut s = open();
    let (mail, support) = (id(s.model(), "Mail service"), id(s.model(), "Support"));
    let on = s.model().diagrams[&support].placements.values().find(|p| p.object == mail).map(|p| p.id.clone());
    if let Some(p) = on {
        does(&mut s, "Take off", vec![Command::Unplace { diagram: support.clone(), placement: p }]);
    }
    let place = |id: &str| vec![Command::Place { diagram: support.clone(), placement: Placement { id: id.into(), object: mail.clone(), x: 900.0, y: 900.0, width: 200.0, height: 100.0, ..Default::default() } }];
    let a = apart(&mut s, |_| place("pa"), |_| place("pb"));
    can_be_decided(&s, &a);
}

#[test]
fn merge_of_a_tag_deleted_meanwhile() {
    let mut s = open();
    let (bank, tag) = (id(s.model(), "Bank"), id(s.model(), "Personal data"));
    let a = apart(&mut s, |_| vec![patch(Kind::Object, &bank, json!({ "tags": [tag], "caption": "In the draft" }))], |_| vec![delete(Kind::Tag, &tag)]);
    can_be_decided(&s, &a);
}

#[test]
fn merge_of_a_name_that_both_gave() {
    let mut s = open();
    let shop = id(s.model(), "Shop");
    // the ids say who comes last, and with that who's told to be left out
    let a = apart(&mut s, |m| vec![new_object(m, "a-draft", "Cache", ObjectKind::Store, &shop)], |m| vec![new_object(m, "b-now", "Cache", ObjectKind::Store, &shop)]);
    can_be_decided(&s, &a);
}

/// Numbers that are the same each time.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }
    fn any<'a, T>(&mut self, all: &'a BTreeMap<Id, T>) -> Option<&'a T> {
        let n = self.roll(all.len());
        all.values().nth(n)
    }
}

/// Something that could be done to a model, or not.
fn anything(m: &Model, dice: &mut Dice, mark: &str) -> Option<Command> {
    let n = dice.roll(1000);
    let object = |d: &mut Dice| d.any(&m.objects).filter(|o| o.kind != ObjectKind::Root).cloned();
    Some(match dice.roll(15) {
        0 => patch(Kind::Object, &object(dice)?.id, json!({ "name": format!("Name {}", n % 7) })),
        1 => patch(Kind::Object, &object(dice)?.id, json!({ "caption": format!("{mark}{n}") })),
        2 | 3 => delete(Kind::Object, &object(dice)?.id),
        4 => {
            let p = object(dice)?;
            let kind = [ObjectKind::App, ObjectKind::Store, ObjectKind::Component, ObjectKind::System][n % 4];
            let parent = if kind == ObjectKind::System { m.domains.values().next()?.root.clone() } else { p.id.clone() };
            // names meet now and then
            new_object(m, &format!("{mark}-{n}"), &format!("New {}", n % 5), kind, &parent)
        }
        5 => {
            let c = Connection { id: format!("{mark}-c{n}"), name: format!("Asks {n}"), from: object(dice)?.id.clone(), to: object(dice)?.id.clone(), ..Default::default() };
            Command::Put { record: Record::Connection(Arc::new(c)) }
        }
        6 => delete(Kind::Connection, &dice.any(&m.connections)?.id),
        7 => {
            let (d, o) = (dice.any(&m.diagrams)?, object(dice)?);
            let p = Placement { id: format!("{mark}-p{n}"), object: o.id.clone(), x: n as f64, y: 5.0, width: 200.0, height: 100.0, ..Default::default() };
            Command::Place { diagram: d.id.clone(), placement: p }
        }
        8 => {
            let d = dice.any(&m.diagrams)?;
            Command::Unplace { diagram: d.id.clone(), placement: dice.any(&d.placements)?.id.clone() }
        }
        9 => {
            let d = dice.any(&m.diagrams)?;
            patch(Kind::Diagram, &d.id, json!({ "placements": { dice.any(&d.placements)?.id.clone(): { "x": n } } }))
        }
        10 => patch(Kind::Object, &object(dice)?.id, json!({ "tags": [dice.any(&m.tags)?.id] })),
        11 => delete(Kind::Tag, &dice.any(&m.tags)?.id),
        12 => delete(Kind::Diagram, &dice.any(&m.diagrams)?.id),
        13 => {
            let c = dice.any(&m.connections)?;
            patch(Kind::Connection, &c.id, json!({ "to": object(dice)?.id }))
        }
        _ => {
            let e: Vec<_> = (0..3).map(|i| drawn(&format!("r{}", (i + n) % 4), (n % 3) as f64)).collect();
            patch(Kind::Diagram, &dice.any(&m.diagrams)?.id, json!({ "drawing": e[..n % 4 % 3], "under": e[n % 4 % 3..] }))
        }
    })
}

/// Whatever two people do, there's a way to decide it, what comes of it is whole, and nothing is lost that wasn't asked about.
#[test]
fn any_two_changes_can_be_merged() {
    // another start tries others
    let from: u64 = std::env::var("EXCALIPANEL_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let (mut asked, mut runs) = (0, 0);
    for seed in from..from + 400 {
        let mut dice = Dice(seed * 7919);
        let mut s = open();
        for _ in 0..dice.roll(4) {
            if let Some(c) = anything(s.model(), &mut dice, "before") {
                let _ = s.run("Before", None, vec![c]);
            }
        }
        let a = s.new_draft("Plan", "");
        for (state, mark) in [(Showing::Draft(a.clone()), "draft"), (Showing::Current, "now")] {
            s.show(state).unwrap();
            for _ in 0..1 + dice.roll(7) {
                if let Some(c) = anything(s.model(), &mut dice, mark) {
                    let _ = s.run("Do", None, vec![c]);
                }
            }
        }
        let first = s.merged(&a, &Choices::new()).unwrap();
        assert!(first.model.problems().is_empty(), "{seed}: {:?}", first.model.problems());
        asked += first.conflicts.len();
        // every way of deciding: for one side, for the other, and mixed
        for way in 0..5 {
            let mut choices = Choices::new();
            let mut ready = None;
            for _ in 0..25 {
                let m = s.merged(&a, &choices).unwrap();
                assert!(m.model.problems().is_empty(), "{seed}/{way}: {:?}", m.model.problems());
                if m.is_ready() {
                    ready = Some(m);
                    break;
                }
                for c in m.conflicts.iter().filter(|c| c.choice.is_none()) {
                    let side = match way {
                        0 => Side::Latest,
                        1 => Side::Draft,
                        _ => [Side::Latest, Side::Draft][dice.roll(2)],
                    };
                    choices.insert(c.at.clone(), if matches!(c.clash, Clash::Invalid(_)) { Side::Latest } else { side });
                }
            }
            let m = ready.unwrap_or_else(|| panic!("{seed}/{way} can't be decided: {:#?}", s.merged(&a, &choices).unwrap().conflicts.iter().filter(|c| c.choice.is_none()).collect::<Vec<_>>()));
            // the same again gives the same
            let again = s.merged(&a, &choices).unwrap();
            assert!(history::differences(&m.model, &again.model).is_empty());
            // what only one side made is there, if it wasn't said that it's left out or deleted
            let (base, draft) = (s.draft(&a).unwrap().base.clone(), s.draft(&a).unwrap().model.clone());
            if m.conflicts.is_empty() {
                for (new, other) in [(&draft, s.current()), (s.current(), &draft)] {
                    for o in new.objects.values().filter(|o| !base.objects.contains_key(&o.id)) {
                        assert!(m.model.objects.contains_key(&o.id), "{seed}: {} is lost", o.name);
                    }
                    for o in base.objects.keys().filter(|o| !new.objects.contains_key(*o)) {
                        assert!(!m.model.objects.contains_key(o), "{seed}: something deleted is back, {}", other.objects.contains_key(o));
                    }
                }
            }
            let r = reviewed(&s, &a);
            let before = s.current().clone();
            s.merge_draft(&a, &choices, r).unwrap_or_else(|e| panic!("{seed}/{way}: {e:?}"));
            s.undo().unwrap();
            assert!(*s.current() == before);
            runs += 1;
        }
    }
    println!("{runs} merges, {asked} conflicts");
    assert!(asked > 200);
}

// ---------------------------------------------------- what's lost or untold

#[test]
fn what_is_left_out_can_be_taken_in_again() {
    let mut s = open();
    let shop = id(s.model(), "Shop");
    let a = apart(
        &mut s,
        |m| vec![patch(Kind::Object, &shop, json!({ "caption": "Better" })), new_object(m, "cache", "Cache", ObjectKind::Store, &shop)],
        |_| vec![delete(Kind::Object, &shop)],
    );
    let (_, mut choices) = decide(&s, &a, Side::Latest);
    // then it's thought better of, and the shop is brought back
    choices.insert(spot(Kind::Object, &shop, ""), Side::Draft);
    let m = s.merged(&a, &choices).unwrap();
    assert!(m.model.objects.contains_key(&shop));
    let c = m.conflicts.iter().find(|c| c.at.id == "cache");
    assert!(m.model.objects.contains_key("cache") || c.is_some_and(|c| c.choice.is_none()), "it could be there now, and nobody can say so: {c:?}");
}

#[test]
fn all_as_proposed_is_all_that_was_proposed() {
    let mut h = start_in(None, None);
    h.state_mut().open_example();
    h.set_size(vec2(1500.0, 900.0));
    h.run_steps(4);
    let s = h.state_mut().session_mut().unwrap();
    let shop = id(s.model(), "Shop");
    let a = apart(
        s,
        |m| vec![patch(Kind::Object, &shop, json!({ "caption": "Better" })), new_object(m, "cache", "Cache", ObjectKind::Store, &shop)],
        |_| vec![delete(Kind::Object, &shop)],
    );
    h.state_mut().ask_merge(&a);
    h.run_steps(3);
    push(&mut h, "All as proposed");
    h.run_steps(2);
    push(&mut h, "Merge");
    h.run_steps(3);
    let m = model(&h);
    assert!(m.objects.contains_key(&shop), "{:?}", h.state().toast);
    assert!(m.objects.contains_key("cache"), "what was new in the shop is lost, though the shop is back");
}

#[test]
fn a_choice_is_asked_again_if_what_it_was_about_changed() {
    let mut h = start_in(None, None);
    h.state_mut().open_example();
    h.set_size(vec2(1500.0, 900.0));
    h.run_steps(4);
    let s = h.state_mut().session_mut().unwrap();
    let bank = id(s.model(), "Bank");
    let a = apart(s, |_| vec![patch(Kind::Object, &bank, json!({ "name": "Bank D" }))], |_| vec![patch(Kind::Object, &bank, json!({ "name": "Bank L" }))]);
    h.state_mut().ask_merge(&a);
    h.run_steps(3);
    push(&mut h, "Bank D: Now: Bank L");
    h.run_steps(2);
    does(h.state_mut().session_mut().unwrap(), "Rename", vec![patch(Kind::Object, &bank, json!({ "name": "Something else" }))]);
    h.run_steps(2);
    push(&mut h, "Look again");
    h.run_steps(2);
    assert!(h.query_by_label("Still to decide: 1").is_some(), "“Bank L” was chosen, and “Something else” counts as chosen now");
}

#[test]
fn what_a_draft_accepts_is_what_was_accepted() {
    let mut s = open();
    does(&mut s, "Write", vec![put(Decision { decision: "We buy it".into(), ..decision("adr", 1) })]);
    let a = apart(&mut s, |_| vec![patch(Kind::Decision, "adr", json!({ "status": "accepted" }))], |_| vec![patch(Kind::Decision, "adr", json!({ "decision": "We build it" }))]);
    let m = s.merged(&a, &Choices::new()).unwrap();
    let d = &m.model.decisions["adr"];
    assert!(!m.is_ready() || d.status != DecisionStatus::Accepted || d.decision == "We buy it", "“{}” is accepted, and nobody ever accepted that", d.decision);
}

#[test]
fn the_last_transition_is_the_status() {
    let mut s = open();
    does(&mut s, "Write", vec![put(Decision { status: DecisionStatus::Accepted, ..decision("adr", 1) })]);
    let a = apart(&mut s, |_| vec![patch(Kind::Decision, "adr", json!({ "status": "superseded" }))], |_| vec![patch(Kind::Decision, "adr", json!({ "status": "deprecated" }))]);
    let (m, _) = decide(&s, &a, Side::Latest);
    let d = &m.model.decisions["adr"];
    assert_eq!(d.transitions.last().map(|t| t.status), Some(d.status), "{:?}", d.transitions);
}

#[test]
fn a_decision_that_comes_back_has_a_number_of_its_own() {
    let mut s = open();
    does(&mut s, "Write", vec![put(decision("one", 1)), put(decision("two", 2))]);
    let a = apart(&mut s, |_| vec![patch(Kind::Decision, "two", json!({ "context": "More" }))], |_| vec![delete(Kind::Decision, "two"), put(decision("other", 2))]);
    let (m, _) = decide(&s, &a, Side::Draft);
    assert!(m.is_ready());
    assert_ne!(m.model.decisions["two"].number, m.model.decisions["other"].number);
}

fn drawn(id: &str, x: f64) -> serde_json::Value {
    json!({ "id": id, "type": "rectangle", "x": x, "y": 0, "width": 50, "height": 50 })
}

#[test]
fn a_new_order_of_what_is_drawn_is_kept_or_asked_about() {
    let mut s = open();
    let d = id(s.model(), "Business");
    does(&mut s, "Draw", vec![patch(Kind::Diagram, &d, json!({ "drawing": [drawn("r1", 0.0), drawn("r2", 10.0), drawn("r3", 500.0)] }))]);
    // the draft brings the first one to the front, and meanwhile another one was moved
    let a = apart(
        &mut s,
        |_| vec![patch(Kind::Diagram, &d, json!({ "drawing": [drawn("r2", 10.0), drawn("r3", 500.0), drawn("r1", 0.0)] }))],
        |_| vec![patch(Kind::Diagram, &d, json!({ "drawing": [drawn("r1", 0.0), drawn("r2", 10.0), drawn("r3", 600.0)] }))],
    );
    let m = s.merged(&a, &Choices::new()).unwrap();
    let order: Vec<&str> = m.model.diagrams[&d].drawing.iter().map(|e| e.id.as_str()).collect();
    assert!(!m.conflicts.is_empty() || order == ["r2", "r3", "r1"], "nothing is said, and it's {order:?}");
}

#[test]
fn what_is_drawn_is_there_once() {
    let mut s = open();
    let d = id(s.model(), "Business");
    does(&mut s, "Draw", vec![patch(Kind::Diagram, &d, json!({ "drawing": [drawn("r1", 0.0)] }))]);
    // the draft puts it behind the objects, and meanwhile it was moved
    let a = apart(&mut s, |_| vec![patch(Kind::Diagram, &d, json!({ "drawing": [], "under": [drawn("r1", 0.0)] }))], |_| vec![patch(Kind::Diagram, &d, json!({ "drawing": [drawn("r1", 70.0)] }))]);
    for side in [Side::Latest, Side::Draft] {
        let (m, _) = decide(&s, &a, side);
        let x = &m.model.diagrams[&d];
        let n = x.drawing.iter().chain(&x.under).filter(|e| e.id == "r1").count();
        assert_eq!((m.is_ready(), n), (true, 1), "with {side:?}");
    }
}

// ------------------------------------------------------------- undo and redo

#[test]
fn doing_a_merge_again_does_not_close_a_draft_that_was_changed() {
    let mut s = open();
    let (bank, shop) = (id(s.model(), "Bank"), id(s.model(), "Shop"));
    let a = s.new_draft("Plan", "");
    s.show(Showing::Draft(a.clone())).unwrap();
    does(&mut s, "One", vec![patch(Kind::Object, &bank, json!({ "caption": "One" }))]);
    let r = reviewed(&s, &a);
    s.merge_draft(&a, &Choices::new(), r).unwrap();
    // it wasn't done yet, so it's taken back and worked on
    s.undo().unwrap();
    s.show(Showing::Draft(a.clone())).unwrap();
    does(&mut s, "Two", vec![patch(Kind::Object, &shop, json!({ "caption": "Two" }))]);
    s.show(Showing::Current).unwrap();
    s.redo();
    let merged = s.draft(&a).unwrap().status == DraftStatus::Merged;
    assert!(!merged || s.current().objects[&shop].caption == "Two", "the draft says it was merged, but what was done in it since is in nothing");
}

/// Taking back all there was since is as good as never having done it. Two entries that undo each other are no reason to ask.
#[test]
fn what_was_taken_back_needs_no_saving() {
    let mut s = open();
    s.saved_to(Path::new("p.excalipanel"));
    let bank = id(s.model(), "Bank");
    does(&mut s, "One", vec![patch(Kind::Object, &bank, json!({ "caption": "One" }))]);
    s.undo().unwrap();
    assert!(!s.is_dirty() && s.project().journal.len() == 2);
    // once it's saved for another reason, both are in there
    assert!(s.text().contains("\"undo\""));
}

#[test]
fn undo_and_redo_keep_what_a_version_was_called() {
    let mut s = open();
    let bank = id(s.model(), "Bank");
    let v = s.keep_version("Good", "");
    does(&mut s, "One", vec![patch(Kind::Object, &bank, json!({ "caption": "One" }))]);
    s.revert(&v, "Why not").unwrap();
    let head = s.project().versions.last().unwrap().id.clone();
    s.describe_version(&head, "What the board saw", "Notes").unwrap();
    s.undo().unwrap();
    s.redo().unwrap();
    assert_eq!(s.version(&head).unwrap().name, "What the board saw");
}

#[test]
fn a_merge_that_was_not_saved_is_no_step_even_after_500() {
    let mut s = open();
    let bank = id(s.model(), "Bank");
    let a = s.new_draft("Plan", "");
    s.show(Showing::Draft(a.clone())).unwrap();
    does(&mut s, "Draft", vec![patch(Kind::Object, &bank, json!({ "name": "Big bank" }))]);
    s.show(Showing::Current).unwrap();
    for i in 0..500 {
        does(&mut s, "Step", vec![patch(Kind::Object, &bank, json!({ "caption": format!("{i}") }))]);
    }
    let kept = s.kept();
    let r = reviewed(&s, &a);
    s.merge_draft(&a, &Choices::new(), r).unwrap();
    s.bring_back(kept);
    assert_eq!(s.can_undo(), Some("Step"));
}

// ------------------------------------------------------------------- secrets

#[test]
fn notes_of_versions_and_proposals_are_noted_without_secrets() {
    let mut s = open();
    let v = s.keep_version("First", "Log in with https://x.example/?token=S3CRETS3CRET");
    let a = s.new_draft("Buy the competitor ghp_S3CRETS3CRETS3CRET", "The key is ghp_S3CRETS3CRETS3CRET");
    s.delete_version(&v).unwrap();
    s.delete_draft(&a).unwrap();
    let j = serde_json::to_string(&s.project().journal).unwrap();
    assert!(!j.contains("S3CRET"), "both are gone for good, and this is still in the file: {j}");
}

#[test]
fn a_deleted_proposal_leaves_nothing_of_what_it_was_about() {
    let mut s = open();
    let a = s.new_draft("Plan B", "We'll drop the contract with Bank in March");
    s.delete_draft(&a).unwrap();
    assert!(!s.text().contains("We'll drop the contract"), "it's “gone for good”, but the file still has its description");
}

#[test]
fn names_with_a_key_are_not_noted_either() {
    let mut s = open();
    let (bank, mail, web) = (id(s.model(), "Bank"), id(s.model(), "Mail service"), id(s.model(), "Web shop"));
    let c = Connection { id: "cnew".into(), name: "Asks".into(), from: web, to: bank.clone(), ..Default::default() };
    does(&mut s, "Connect", vec![Command::Put { record: Record::Connection(Arc::new(c)) }]);
    does(&mut s, "Rename", vec![patch(Kind::Object, &bank, json!({ "name": "ghp_S3CRETS3CRETS3CRET" }))]);
    does(&mut s, "Retarget", vec![patch(Kind::Connection, "cnew", json!({ "to": mail }))]);
    let j = serde_json::to_string(&s.project().journal).unwrap();
    assert!(!j.contains("S3CRET"), "{j}");
}

#[test]
fn a_key_after_an_equals_sign_is_a_key() {
    let mut s = open();
    let bank = id(s.model(), "Bank");
    does(&mut s, "Describe", vec![patch(Kind::Object, &bank, json!({ "description": "TOKEN=ghp_S3CRETS3CRETS3CRET" }))]);
    does(&mut s, "Clear", vec![patch(Kind::Object, &bank, json!({ "description": null }))]);
    let j = serde_json::to_string(&s.project().journal).unwrap();
    assert!(!j.contains("S3CRET"), "{j}");
}

// ------------------------------------------------------------- in the real app

fn app() -> H {
    let mut h = start_in(None, None);
    h.state_mut().prefs.author = "Ann".into();
    h.state_mut().open_example();
    h.set_size(vec2(1500.0, 900.0));
    h.run_steps(4);
    h
}

#[test]
fn the_weekly_version_does_not_write_over_what_others_saved() {
    let file = folder("review-weekly").join("p.excalipanel");
    let mut h = app();
    let ctx = h.ctx.clone();
    let mut plan = h.state().session().unwrap().schedule();
    (plan.on, plan.last) = (true, None);
    h.state_mut().session_mut().unwrap().set_schedule(plan);
    // so that nothing is due before the other one saved
    let mut p = h.state().session().unwrap().schedule();
    p.last = Some("2999-01-01".into());
    h.state_mut().session_mut().unwrap().set_schedule(p.clone());
    assert!(h.state_mut().save_path(&ctx, &file));
    // somebody else has it too, in a shared folder
    let mut other = Session::read(&std::fs::read_to_string(&file).unwrap()).unwrap();
    let bank = id(other.model(), "Bank");
    does(&mut other, "Rename", vec![patch(Kind::Object, &bank, json!({ "name": "Changed by Ben" }))]);
    std::fs::write(&file, other.text()).unwrap();
    // a week goes by here, and nobody touches anything
    p.last = Some("2020-01-03".into());
    let s = h.state_mut().session_mut().unwrap();
    s.set_schedule(p);
    s.saved_to(&file);
    h.state_mut().architecture_look_again();
    h.run_steps(3);
    assert_eq!(h.state().session().unwrap().project().versions.len(), 1, "it was due");
    let now = std::fs::read_to_string(&file).unwrap();
    assert!(now.contains("Changed by Ben"), "what Ben saved is gone, and nobody saved anything here");
}

#[test]
fn another_drawing_can_be_changed_while_a_version_is_shown() {
    let mut h = app();
    let project = h.state().front_tab();
    h.state_mut().new_tab();
    h.run_steps(2);
    let drawing = h.state().front_tab();
    assert!(!h.state().view);
    h.state_mut().show_tab(project);
    let v = h.state_mut().session_mut().unwrap().keep_version("Good", "");
    h.state_mut().show_state(Showing::Version(v));
    h.run_steps(3);
    h.state_mut().show_tab(drawing);
    h.run_steps(3);
    assert!(h.state().arch.is_none() && !h.state().view, "a plain drawing can only be looked at now");
}

#[test]
fn a_copy_of_a_version_is_of_that_version() {
    let mut h = app();
    let v = h.state_mut().session_mut().unwrap().keep_version("Good", "");
    let bank = object(&h, "Bank").id.clone();
    h.state_mut().rename_record(Kind::Object, &bank, "Big bank");
    h.run_steps(2);
    h.state_mut().show_state(Showing::Version(v));
    h.run_steps(2);
    assert!(model(&h).objects.values().any(|o| o.name == "Bank"));
    h.state_mut().duplicate_landscape();
    h.run_steps(2);
    let names: Vec<String> = model(&h).objects.values().map(|o| o.name.clone()).collect();
    assert!(names.contains(&"Bank".into()), "the copy has how it is now, and not what's looked at");
}

#[test]
fn what_a_decision_says_keeps_its_lines() {
    use egui_kittest::kittest::NodeT;
    let mut h = app();
    h.set_size(vec2(1500.0, 1500.0));
    h.state_mut().new_decision(None);
    h.run_steps(3);
    let r = h.query_all_by_label("Context").find(|n| matches!(n.accesskit_node().role(), egui::accesskit::Role::TextInput | egui::accesskit::Role::MultilineTextInput)).unwrap().rect();
    click(&mut h, r.center());
    let text = "We looked at:\n\n- a queue\n- a table";
    h.event(Event::Paste(text.into()));
    h.run_steps(3);
    h.state_mut().settle();
    h.run_steps(2);
    let m = model(&h);
    assert_eq!(m.decisions.values().next().unwrap().context, text, "it's Markdown, where lines mean something");
}

#[test]
fn an_ai_app_is_told_that_a_version_stays() {
    let mut h = app();
    let v = h.state_mut().session_mut().unwrap().keep_version("Good", "");
    h.state_mut().show_state(Showing::Version(v));
    h.run_steps(3);
    let ctx = h.ctx.clone();
    let before = h.state().ed.elements().len();
    let args = json!({ "elements": [{ "type": "rectangle", "x": 900, "y": 900, "width": 80, "height": 60 }] });
    let done = h.state_mut().do_for(&ctx, "add_elements", &args, "Robot");
    h.run_steps(2);
    assert_eq!(h.state().ed.elements().len(), before, "nothing was added");
    assert!(done.is_err(), "it's told that it was: {done:?}");
}

/// Tools for drawings are about the tab in front, so they draw on the proposal that's there. How things are now stays.
#[test]
fn an_ai_app_draws_on_what_is_in_front() {
    let mut h = app();
    let a = h.state_mut().session_mut().unwrap().new_draft("Plan", "");
    h.state_mut().open_draft(&a);
    h.run_steps(3);
    let ctx = h.ctx.clone();
    let s = h.state().session().unwrap();
    let (was, now) = (s.draft(&a).unwrap().model.clone(), s.current().clone());
    let args = json!({ "elements": [{ "type": "rectangle", "x": 900, "y": 900, "width": 80, "height": 60 }] });
    h.state_mut().do_for(&ctx, "add_elements", &args, "Robot").unwrap();
    h.run_steps(2);
    let s = h.state().session().unwrap();
    let d = s.draft(&a).unwrap();
    assert_eq!(history::diff(&was, &d.model).changes.len(), 1);
    assert!(*s.current() == now && d.contributors.contains(&"Robot".to_string()), "{:?}", d.contributors);
}

#[test]
fn differences_are_those_of_the_file_that_is_open() {
    let file = folder("review-differences").join("p.excalipanel");
    let mut h = app();
    let ctx = h.ctx.clone();
    let v = h.state_mut().session_mut().unwrap().keep_version("Good", "");
    assert!(h.state_mut().save_path(&ctx, &file));
    let look = |h: &mut H, v: &str| {
        h.state_mut().turn_to(Page::History);
        h.run_steps(2);
        h.state_mut().architecture.history.chosen = Some(v.into());
        h.run_steps(3);
    };
    let bank = object(&h, "Bank").id.clone();
    h.state_mut().rename_record(Kind::Object, &bank, "Wrong");
    look(&mut h, &v);
    assert!(h.query_by_label("Changed: Wrong, Object").is_some());
    // it's closed without saving, opened again and changed in another way
    h.state_mut().proceed(&ctx, Next::Close);
    h.run_steps(2);
    assert!(h.state().session().is_none());
    h.state_mut().open_path(&ctx, &file);
    h.run_steps(3);
    h.state_mut().rename_record(Kind::Object, &bank, "Right");
    look(&mut h, &v);
    assert!(h.query_by_label("Changed: Right, Object").is_some(), "it still says Wrong: {}", h.query_by_label("Changed: Wrong, Object").is_some());
}

// --------------------------------------------------------------- how long it takes

/// The time of one frame, in milliseconds: the best of some, so that others on this computer don't count.
fn frame(h: &mut H) -> f64 {
    h.run_steps(3);
    (0..12).map(|_| {
        let t = std::time::Instant::now();
        h.step();
        t.elapsed().as_secs_f64() * 1000.0
    }).fold(f64::MAX, f64::min)
}

/// A landscape with 1000 more objects, and a version from before something was done to all of them.
fn large() -> (H, Id) {
    let mut h = app();
    let s = h.state_mut().session_mut().unwrap();
    let root = s.model().domains.values().next().unwrap().root.clone();
    let many = (0..1000).map(|i| new_object(s.model(), &format!("n{i}"), &format!("N{i}"), ObjectKind::System, &root)).collect();
    does(s, "Import", many);
    let v = s.keep_version("Good", "");
    (h, v)
}

#[test]
fn a_long_history_is_no_slower() {
    let (mut h, _) = large();
    h.state_mut().turn_to(Page::History);
    let before = frame(&mut h);
    let s = h.state_mut().session_mut().unwrap();
    // a few hundred edits of many things at once, such as tags, and thousands of single ones
    let mut p = s.project().clone();
    let one = p.journal[0].clone();
    for i in 0..4000 {
        let mut e = JournalEntry { id: format!("e{i}"), time: 1_700_000_000_000 + i, ..one.clone() };
        e.changes.truncate(if i % 10 == 0 { 400 } else { 3 });
        p.journal.push(e);
    }
    *s = Session::new(p);
    let after = frame(&mut h);
    h.state_mut().turn_to(Page::Diagram);
    h.run_steps(3);
    let plain = frame(&mut h);
    select(&mut h, "Bank");
    let chosen = frame(&mut h);
    println!("history page: {before:.1} ms with an entry, {after:.1} ms with 4000; diagram {plain:.1} ms, with something selected {chosen:.1} ms");
    assert!(after < before * 4.0 + 25.0, "a frame of the history page takes {after:.1} ms instead of {before:.1}");
}

#[test]
fn comparing_a_part_is_done_once() {
    let (mut h, v) = large();
    let s = h.state_mut().session_mut().unwrap();
    let all = (0..1000).map(|i| patch(Kind::Object, &format!("n{i}"), json!({ "caption": "Other" }))).collect();
    does(s, "Describe", all);
    h.state_mut().turn_to(Page::History);
    h.state_mut().architecture.history.chosen = Some(v);
    let whole = frame(&mut h);
    push(&mut h, "For what");
    h.run_steps(2);
    write(&mut h, "Commerce / Shop");
    h.run_steps(2);
    push(&mut h, "Commerce / Shop");
    h.run_steps(3);
    assert!(h.query_by_label_contains("What others use as well").is_some());
    let part = frame(&mut h);
    println!("compared: whole {whole:.1} ms, a part {part:.1} ms");
    assert!(part < whole * 2.0, "a frame takes {part:.1} ms with a part and {whole:.1} ms without");
}
