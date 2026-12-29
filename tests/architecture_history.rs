//! What happened to a project: its history, versions, going back, drafts and merging them. Without an interface.

use chrono::{DateTime, Duration, FixedOffset, TimeZone};
use excalidraw_rs::architecture::history::{How, differences, of, part};
use excalidraw_rs::architecture::merge::{Choices, Clash, Side, Spot};
use excalidraw_rs::architecture::*;
use excalidraw_rs::architecture_ui::example;
use serde_json::json;
use std::sync::Arc;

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
        .or_else(|| m.flows.values().find(|c| c.name == name).map(|c| c.id.clone()))
        .unwrap_or_else(|| panic!("no {name}"))
}

fn patch(kind: Kind, id: &str, v: serde_json::Value) -> Command {
    Command::Patch { kind, id: id.into(), fields: v.as_object().unwrap().clone() }
}

fn does(s: &mut Session, label: &str, c: Vec<Command>) -> ChangeSet {
    s.run(label, None, c).unwrap_or_else(|e| panic!("{label}: {e:?}"))
}

fn rename(s: &mut Session, from: &str, to: &str) {
    let i = id(s.model(), from);
    does(s, &format!("Rename {from}"), vec![patch(Kind::Object, &i, json!({ "name": to }))]);
}

/// Saved and opened again.
fn again(s: &Session) -> Session {
    let mut n = Session::read(&s.text()).unwrap();
    n.author = s.author.clone();
    n
}

/// V01: one edit of many things is one entry, with each of them below it. It's still there after a restart, with who it
/// was, and has nothing secret.
#[test]
fn changes_are_noted_with_what_they_touched() {
    let mut s = open();
    let (shop, web, tag) = (id(s.model(), "Shop"), id(s.model(), "Web shop"), id(s.model(), "Card data"));
    does(&mut s, "Tag 2 objects", vec![patch(Kind::Object, &shop, json!({ "tags": [tag] })), patch(Kind::Object, &web, json!({ "tags": [tag] }))]);
    let e = s.project().journal.last().unwrap().clone();
    assert_eq!((e.op.as_str(), e.author.as_str(), e.revision, e.detail.as_str(), e.changes.len()), ("edit", "Ann", s.revision(), "Tag 2 objects", 2));
    let c = e.changes.iter().find(|c| c.subject.name == "Shop").unwrap();
    assert_eq!((c.field.as_str(), &c.before, &c.after), ("tags", &Some(json!(["Critical"])), &Some(json!(["Card data"]))), "names, as ids say nothing later on");
    // keys that were typed somewhere don't stay in here
    for secret in ["https://x.example/?token=S3CRETS3CRET", "ghp_S3CRETS3CRETS3CRET"] {
        does(&mut s, &format!("Describe {secret}"), vec![patch(Kind::Object, &shop, json!({ "description": format!("See {secret}") }))]);
        does(&mut s, "Clear", vec![patch(Kind::Object, &shop, json!({ "description": null }))]);
    }
    assert!(!serde_json::to_string(&s.project().journal).unwrap().contains("S3CRET"));
    // undoing is one more entry, and looking at things is none
    let n = s.project().journal.len();
    s.undo().unwrap();
    assert_eq!((s.project().journal.len(), s.project().journal[n].op.as_str()), (n + 1, "undo"));
    s.redo().unwrap();
    let business = id(s.model(), "Business");
    s.set_camera(&business, Camera { scroll: [1.0, 1.0], zoom: 1.0, extra: Default::default() });
    assert_eq!(s.project().journal.len(), n + 2);
    let r = again(&s);
    assert_eq!((r.project().journal.clone(), r.revision()), (s.project().journal.clone(), s.revision()));
    assert_eq!(r.project().journal.last().unwrap().revision, r.revision(), "the last one made what's in the file");
    assert_eq!(of(&r.project().journal, Kind::Object, &web).len(), 1);
    // moving something on a diagram only tells of that
    let d = s.model().diagrams[&id(s.model(), "Business")].clone();
    let p = d.placements.values().next().unwrap();
    does(&mut s, "Move", vec![patch(Kind::Diagram, &d.id, json!({ "placements": { p.id.clone(): { "x": 777.0 } } }))]);
    let c = &s.project().journal.last().unwrap().changes[0];
    assert_eq!((c.field.clone(), c.after.clone()), (format!("placements.{}", p.id), Some(json!({ "x": 777.0 }))));
    // a whole import has an end
    let many: Vec<Command> = (0..900).map(|i| patch_new(&s, i)).collect();
    does(&mut s, "Import", many);
    let e = s.project().journal.last().unwrap();
    assert_eq!((e.op.as_str(), e.changes.len(), e.extra["more"].clone()), ("create", 400, json!(500)));
}

fn patch_new(s: &Session, i: usize) -> Command {
    let d = s.model().domains.values().next().unwrap();
    Command::Put { record: Record::Object(Arc::new(Object { id: format!("n{i}"), name: format!("N{i}"), kind: ObjectKind::System, parent: Some(d.root.clone()), domain: d.id.clone(), ..Default::default() })) }
}

/// V02: a version stays as it was, whatever is done since, and can't be changed.
#[test]
fn versions_stay_as_they_were() {
    let mut s = open();
    let v = s.keep_version("First", "As planned");
    let was = s.version(&v).unwrap().clone();
    rename(&mut s, "Shop", "Store");
    let (d, flow, tag) = (id(s.model(), "Business"), id(s.model(), "Pay"), id(s.model(), "Critical"));
    let p = s.model().diagrams[&d].placements.keys().next().unwrap().clone();
    does(&mut s, "All sorts", vec![
        patch(Kind::Diagram, &d, json!({ "placements": { p: { "x": 1.0 } } })),
        patch(Kind::Flow, &flow, json!({ "name": "Paying" })),
        Command::Delete { kind: Kind::Tag, id: tag },
    ]);
    let mut s = again(&s);
    assert_eq!(*s.version(&v).unwrap().model, *was.model);
    s.show(Showing::Version(v.clone())).unwrap();
    assert!(s.is_read_only() && s.model().objects.values().any(|o| o.name == "Shop"));
    let state = s.state();
    let shop = id(s.model(), "Shop");
    let no = s.run("Rename", None, vec![patch(Kind::Object, &shop, json!({ "name": "X" }))]).unwrap_err();
    assert_eq!((no.code, s.state(), s.can_undo()), (Code::ReadOnly, state, None));
    s.set_camera(&d, Camera { scroll: [5.0, 5.0], zoom: 3.0, extra: Default::default() });
    assert_eq!(*s.version(&v).unwrap().model, *was.model, "not even what's in view");
    // only what it's called can change
    s.describe_version(&v, "The first", "").unwrap();
    assert_eq!((s.version(&v).unwrap().name.as_str(), s.version(&v).unwrap().revision), ("The first", was.revision));
    s.show(Showing::Current).unwrap();
    assert!(s.model().objects.values().any(|o| o.name == "Store"));
    assert!(s.show(Showing::Version("gone".into())).is_err() && *s.showing() == Showing::Current);
    s.delete_version(&v).unwrap();
    assert!(s.version(&v).is_none());
}

/// V03: going back needs a reason, keeps what there was, and can be taken back both ways.
#[test]
fn going_back_loses_nothing() {
    let mut s = open();
    let v = s.keep_version("Good", "");
    let good = s.version(&v).unwrap().model.clone();
    rename(&mut s, "Shop", "Broken");
    let decision = Decision { id: "adr".into(), number: 1, title: "Decided since".into(), status: DecisionStatus::Accepted, ..Default::default() };
    does(&mut s, "Decide", vec![Command::Put { record: Record::Decision(Arc::new(decision)) }]);
    let broken = s.current().clone();
    assert_eq!(s.revert(&v, "  ").unwrap_err().field, "reason");
    s.revert(&v, "It didn't work").unwrap();
    assert!(s.model().objects.values().any(|o| o.name == "Shop"));
    assert_eq!(s.model().decisions.len(), 1, "what was decided stays decided");
    let e = s.project().journal.last().unwrap();
    assert_eq!((e.op.as_str(), e.extra["reason"].clone()), ("revert", json!("It didn't work")));
    assert_eq!(*s.version(&v).unwrap().model, *good, "the version itself is untouched");
    // through what was kept
    let head = s.project().versions.last().unwrap().clone();
    assert!(head.name.starts_with("Before going back") && *head.model == broken);
    s.revert(&head.id, "It did after all").unwrap();
    assert_eq!(history::diff(s.model(), &broken).changes, []);
    // or as any other step
    s.undo().unwrap();
    s.undo().unwrap();
    assert_eq!(history::diff(s.model(), &broken).changes, []);
    assert_eq!(s.project().versions.len(), 1, "what they kept goes with them");
    s.redo().unwrap();
    assert_eq!(s.project().versions.len(), 2);
}

fn at(day: u32, hour: u32) -> DateTime<FixedOffset> {
    // Friday the 4th of December 2026 is the first one
    FixedOffset::east_opt(3600).unwrap().with_ymd_and_hms(2026, 12, day, hour, 0, 0).unwrap()
}

/// V04: one for each week that's due, however often the app is started and whatever the clock does.
#[test]
fn versions_are_kept_by_themselves_once_a_week() {
    let mut s = open();
    let name = |d: &str| format!("Week of {d}");
    assert_eq!(s.keep_due(&at(11, 18), name), None, "it's off");
    let mut plan = s.schedule();
    plan.on = true;
    plan.begin(&at(7, 9));
    s.set_schedule(plan);
    assert_eq!(s.keep_due(&at(7, 10), name), None, "not for what was before");
    assert_eq!(s.schedule().next(&at(7, 10)), Some(at(11, 17)));
    assert_eq!(s.keep_due(&at(11, 16), name), None);
    let first = s.keep_due(&at(11, 17), name).unwrap();
    assert_eq!(s.version(&first).unwrap().name, "Week of 2026-12-11");
    let count = |s: &Session| s.project().versions.len();
    // started again, twice
    let mut s = again(&again(&s));
    assert_eq!((s.keep_due(&at(11, 23), name), count(&s)), (None, 1));
    // the clock goes back a few days, or to another zone, and forth again
    assert_eq!(s.keep_due(&at(9, 12), name), None);
    assert_eq!(s.schedule().next(&at(9, 12)), Some(at(18, 17)));
    assert_eq!(s.keep_due(&at(11, 17).with_timezone(&FixedOffset::west_opt(8 * 3600).unwrap()), name), None);
    assert_eq!(s.keep_due(&(at(18, 17) - Duration::minutes(1)), name), None);
    assert!(s.keep_due(&at(18, 17), name).is_some());
    assert_eq!((s.keep_due(&at(19, 1), name), count(&s)), (None, 2));
    // closed for weeks: nothing changed meanwhile, so one is enough
    let late = at(31, 12) + Duration::days(20);
    assert!(s.keep_due(&late, name).is_some());
    assert_eq!((s.keep_due(&late, name), count(&s)), (None, 3));
    assert_eq!(last_of(s.project()), Some(s.project().versions[2].time));
    let mut plan = s.schedule();
    plan.on = false;
    s.set_schedule(plan);
    assert_eq!((s.keep_due(&(late + Duration::days(30)), name), s.schedule().next(&late)), (None, None));
}

/// V05: what changed in one object, with what goes across its edge. There's no going back for a part alone.
#[test]
fn a_part_can_be_compared() {
    let mut s = open();
    let was = s.model().clone();
    rename(&mut s, "Orders API", "Order service");
    rename(&mut s, "Bank", "Big bank");
    let (pays, tag, business) = (id(s.model(), "Authorizes payment"), id(s.model(), "Critical"), id(s.model(), "Business"));
    does(&mut s, "More", vec![
        patch(Kind::Connection, &pays, json!({ "name": "Asks to pay" })),
        patch(Kind::Tag, &tag, json!({ "name": "Very critical" })),
        patch(Kind::Diagram, &business, json!({ "name": "The business" })),
    ]);
    let p = part(&was, s.model(), &id(&was, "Shop"));
    let names = |l: &[history::Difference]| l.iter().map(|d| d.name.clone()).collect::<Vec<_>>();
    assert_eq!((names(&p.own), names(&p.across), names(&p.shared)), (vec!["Order service".into()], vec!["Asks to pay".into()], vec!["The business".into(), "Very critical".into()]));
}

/// V06 and V07: drafts keep to themselves, have what they add in the future, and leave types and places alone.
#[test]
fn drafts_keep_to_themselves() {
    let mut s = open();
    let shop = id(s.model(), "Shop");
    let (a, b) = (s.new_draft("A", ""), s.new_draft("B", ""));
    let base = s.revision();
    s.show(Showing::Draft(a.clone())).unwrap();
    rename(&mut s, "Shop", "Shop A");
    s.show(Showing::Draft(b.clone())).unwrap();
    s.author = "Ben".into();
    rename(&mut s, "Shop", "Shop B");
    let name = |s: &Session, w: Showing| s.model_of(&w).unwrap().objects[&shop].name.clone();
    let mut s = again(&s);
    assert_eq!((name(&s, Showing::Current), name(&s, Showing::Draft(a.clone())), name(&s, Showing::Draft(b.clone())), name(&s, Showing::Base(b.clone()))), ("Shop".into(), "Shop A".into(), "Shop B".into(), "Shop".into()));
    assert_eq!((s.draft(&a).unwrap().base_revision, s.draft(&a).unwrap().revision, s.revision()), (base, base + 1, base));
    assert_eq!((s.draft(&b).unwrap().author.clone(), s.draft(&b).unwrap().contributors.clone()), ("Ann".into(), vec!["Ann".to_string(), "Ben".into()]));
    // the steps of each are its own
    s.show(Showing::Draft(a.clone())).unwrap();
    rename(&mut s, "Bank", "Bank A");
    s.show(Showing::Current).unwrap();
    assert!(s.can_undo().is_none());
    s.show(Showing::Draft(a.clone())).unwrap();
    s.undo().unwrap();
    assert!(s.model().objects.values().any(|o| o.name == "Bank"));
    // what's new is planned
    let c = patch_new(&s, 1);
    does(&mut s, "Add", vec![c]);
    assert_eq!(s.model().objects["n1"].status, Status::Future);
    does(&mut s, "Live", vec![patch(Kind::Object, "n1", json!({ "status": "live", "kind": "actor" }))]);
    assert_eq!(s.model().objects["n1"].status, Status::Live, "it's only what it starts with");
    let api = id(s.model(), "Orders API");
    let bank = id(s.model(), "Bank");
    for c in [patch(Kind::Object, &api, json!({ "kind": "store" })), Command::Move { object: api.clone(), parent: bank }] {
        assert_eq!(s.run("No", None, vec![c]).unwrap_err().code, Code::ReadOnly);
    }
    // the list of what's in it: something moved, a flow, and a name that's on two diagrams
    let (d, flow) = (id(s.model(), "Support"), id(s.model(), "Pay"));
    let p = s.model().diagrams[&d].placements.keys().next().unwrap().clone();
    let mut steps = serde_json::to_value(&s.model().flows[&flow].steps).unwrap();
    steps[0]["title"] = json!("Buys a lot");
    does(&mut s, "More", vec![patch(Kind::Diagram, &d, json!({ "placements": { p: { "y": 5.0 } } })), patch(Kind::Flow, &flow, json!({ "steps": steps }))]);
    let x = s.draft(&a).unwrap();
    let all: Vec<(Kind, String, How)> = differences(&x.base, &x.model).into_iter().map(|d| (d.kind, d.name, d.how)).collect();
    assert_eq!(all, [(Kind::Object, "N1".into(), How::Added), (Kind::Object, "Shop A".into(), How::Changed), (Kind::Diagram, "Support".into(), How::Changed), (Kind::Flow, "Pay".into(), How::Changed)]);
    assert_eq!(history::changed_steps(&x.base, &x.model, &flow).len(), 1);
    assert_eq!(history::diff(s.current(), &example_like(&s)).changes, [], "what's current is as it was");
}

/// The base of the first draft, which is what was current.
fn example_like(s: &Session) -> Model {
    (*s.project().drafts[0].base).clone()
}

/// V08: what's archived can be read and not changed, and nothing of a draft that's deleted is missed anywhere else.
#[test]
fn drafts_are_archived_and_deleted() {
    let mut s = open();
    let a = s.new_draft("A", "Why not");
    s.show(Showing::Draft(a.clone())).unwrap();
    let business = id(s.model(), "Business");
    does(&mut s, "Delete", vec![Command::Delete { kind: Kind::Diagram, id: business.clone() }]);
    s.archive_draft(&a, true).unwrap();
    assert!(s.is_read_only() && s.can_undo().is_none());
    let shop = id(s.model(), "Shop");
    assert_eq!(s.run("No", None, vec![patch(Kind::Object, &shop, json!({ "name": "X" }))]).unwrap_err().code, Code::ReadOnly);
    assert_eq!(s.merge_draft(&a, &Choices::new(), (s.project().revision, s.draft(&a).unwrap().revision)).unwrap_err().code, Code::ReadOnly);
    s.archive_draft(&a, false).unwrap();
    assert!(!s.is_read_only());
    s.delete_draft(&a).unwrap();
    assert!(*s.showing() == Showing::Current && s.draft(&a).is_none() && s.model().diagrams.contains_key(&business));
    let ops: Vec<&str> = s.project().journal.iter().map(|e| e.op.as_str()).collect();
    assert_eq!(ops, ["draft", "archive", "reopen", "delete"]);
}

/// Both sides change things, some of them the same.
fn apart() -> (Session, Id) {
    let mut s = open();
    let a = s.new_draft("Plan", "");
    let (shop, api, db, business) = (id(s.model(), "Shop"), id(s.model(), "Orders API"), id(s.model(), "Orders DB"), id(s.model(), "Business"));
    let (critical, personal, cards) = (id(s.model(), "Critical"), id(s.model(), "Personal data"), id(s.model(), "Card data"));
    let p: Vec<Id> = s.model().diagrams[&business].placements.keys().cloned().collect();
    s.show(Showing::Draft(a.clone())).unwrap();
    does(&mut s, "Draft", vec![
        patch(Kind::Object, &shop, json!({ "name": "Shop D", "caption": "New caption", "tags": [personal] })),
        patch(Kind::Object, &api, json!({ "description": "From the draft" })),
        patch(Kind::Diagram, &business, json!({ "placements": { p[0].clone(): { "x": 11.0 }, p[1].clone(): { "x": 11.0, "y": 11.0 } } })),
    ]);
    s.show(Showing::Current).unwrap();
    does(&mut s, "Now", vec![
        patch(Kind::Object, &shop, json!({ "name": "Shop L", "tags": [critical, cards] })),
        patch(Kind::Object, &db, json!({ "name": "Database" })),
        patch(Kind::Diagram, &business, json!({ "placements": { p[0].clone(): { "y": 22.0 }, p[1].clone(): { "x": 22.0 } } })),
    ]);
    (s, a)
}

fn spot(kind: Kind, id: &str, field: &str) -> Spot {
    Spot { kind, id: id.into(), field: field.into() }
}

/// V09: what only one side changed is kept, and what both did is asked about, with both values.
#[test]
fn only_what_both_changed_is_asked_about() {
    let (s, a) = apart();
    let m = s.merged(&a, &Choices::new()).unwrap();
    let shop = id(s.current(), "Shop L");
    let business = id(s.current(), "Business");
    let p: Vec<Id> = s.current().diagrams[&business].placements.keys().cloned().collect();
    let asked: Vec<&Spot> = m.conflicts.iter().map(|c| &c.at).collect();
    assert_eq!(asked, [&spot(Kind::Object, &shop, "name"), &spot(Kind::Diagram, &business, &format!("placements.{}.x", p[1]))]);
    assert_eq!(m.conflicts[0].clash, Clash::Both { base: Some(json!("Shop")), draft: Some(json!("Shop D")), latest: Some(json!("Shop L")) });
    assert!(!m.is_ready());
    let o = &m.model.objects[&shop];
    assert_eq!((o.name.as_str(), o.caption.as_str()), ("Shop L", "New caption"), "as it is now until that's decided");
    // the draft took Critical away and added another, and Card data came meanwhile
    let mut tags: Vec<String> = o.tags.iter().map(|t| m.model.name_of(Kind::Tag, t)).collect();
    tags.sort();
    assert_eq!(tags, ["Card data", "Personal data"]);
    assert_eq!(m.model.objects[&id(s.current(), "Database")].name, "Database");
    let places = &m.model.diagrams[&business].placements;
    assert_eq!(((places[&p[0]].x, places[&p[0]].y), (places[&p[1]].x, places[&p[1]].y)), ((11.0, 22.0), (22.0, 11.0)));
    let choices: Choices = [(m.conflicts[0].at.clone(), Side::Draft), (m.conflicts[1].at.clone(), Side::Latest)].into();
    let m = s.merged(&a, &choices).unwrap();
    assert!(m.is_ready() && m.model.objects[&shop].name == "Shop D");
}

/// V09: something that one side deleted, and something that can't be there any more.
#[test]
fn what_was_deleted_is_asked_about_too() {
    let mut s = open();
    let a = s.new_draft("Plan", "");
    let (shop, web, mail) = (id(s.model(), "Shop"), id(s.model(), "Web shop"), id(s.model(), "Mail service"));
    let domain = s.model().objects[&shop].domain.clone();
    s.show(Showing::Draft(a.clone())).unwrap();
    let new = Object { id: "cache".into(), name: "Cache".into(), kind: ObjectKind::Store, parent: Some(shop.clone()), domain, ..Default::default() };
    does(&mut s, "Draft", vec![
        Command::Put { record: Record::Object(Arc::new(new)) },
        patch(Kind::Object, &web, json!({ "caption": "Better" })),
        Command::Delete { kind: Kind::Object, id: mail.clone() },
    ]);
    s.show(Showing::Current).unwrap();
    does(&mut s, "Now", vec![Command::Delete { kind: Kind::Object, id: shop.clone() }, patch(Kind::Object, &mail, json!({ "caption": "Changed since" }))]);
    let m = s.merged(&a, &Choices::new()).unwrap();
    let clash = |m: &merge::Merged, i: &str| m.conflicts.iter().find(|c| c.at.id == i).map(|c| c.clash.clone());
    assert_eq!((clash(&m, &web), clash(&m, &mail)), (Some(Clash::Gone), Some(Clash::Deletes)));
    assert!(matches!(clash(&m, "cache"), Some(Clash::Invalid(_))), "{:?}", m.conflicts);
    let now = (s.project().revision, s.draft(&a).unwrap().revision);
    assert!(s.merge_draft(&a, &Choices::new(), now).is_err());
    // bringing one back brings back what it was in, and then something new fits in there too
    let mut choices: Choices = m.conflicts.iter().map(|c| (c.at.clone(), Side::Latest)).collect();
    choices.insert(spot(Kind::Object, &web, ""), Side::Draft);
    let back = s.merged(&a, &choices).unwrap();
    assert!(back.is_ready() && ["cache", &web, &shop].iter().all(|i| back.model.objects.contains_key(*i)), "{:?}", back.conflicts);
    choices.insert(spot(Kind::Object, &web, ""), Side::Latest);
    let m = s.merged(&a, &choices).unwrap();
    assert!(m.is_ready(), "{:?}", m.conflicts);
    s.merge_draft(&a, &choices, now).unwrap();
    assert!(s.model().problems().is_empty() && !s.model().objects.contains_key("cache") && s.model().objects.contains_key(&mail));
}

/// V10: one step with one version, that isn't done on something nobody looked at, and not twice.
#[test]
fn a_draft_is_merged_once() {
    let (mut s, a) = apart();
    let reviewed = (s.project().revision, s.draft(&a).unwrap().revision);
    let m = s.merged(&a, &Choices::new()).unwrap();
    let choices: Choices = m.conflicts.iter().map(|c| (c.at.clone(), Side::Draft)).collect();
    // somebody else is quicker
    rename(&mut s, "Bank", "Big bank");
    let before = s.current().clone();
    assert_eq!(s.merge_draft(&a, &choices, reviewed).unwrap_err().code, Code::Stale);
    assert!(*s.current() == before && s.draft(&a).unwrap().status == DraftStatus::InProgress && s.project().versions.is_empty());
    let kept = s.kept();
    let reviewed = (s.project().revision, reviewed.1);
    s.merge_draft(&a, &choices, reviewed).unwrap();
    assert_eq!((s.project().revision, s.project().versions.len()), (reviewed.0 + 1, 1));
    let v = s.project().versions[0].clone();
    assert!(*v.model == *s.current() && v.revision == s.project().revision && v.name == "Plan");
    assert!(s.current().objects.values().any(|o| o.name == "Big bank") && s.current().objects.values().any(|o| o.name == "Shop D"));
    assert_eq!((s.project().journal.last().unwrap().op.as_str(), s.draft(&a).unwrap().status), ("merge", DraftStatus::Merged));
    // trying again does nothing
    let now = (s.project().revision, s.draft(&a).unwrap().revision);
    assert_eq!(s.merge_draft(&a, &choices, now).unwrap_err().code, Code::ReadOnly);
    assert_eq!(s.project().versions.len(), 1);
    // all of it is one step
    s.undo().unwrap();
    assert!(*s.current() == before && s.draft(&a).unwrap().status == DraftStatus::InProgress && s.project().versions.is_empty());
    s.redo().unwrap();
    assert_eq!((s.draft(&a).unwrap().status, s.project().versions.len()), (DraftStatus::Merged, 1));
    // and if it can't be saved, it never was
    s.bring_back(kept);
    assert!(*s.current() == before && s.draft(&a).unwrap().status == DraftStatus::InProgress && s.project().versions.is_empty() && s.project().journal.last().unwrap().op != "merge");
    assert_eq!(s.can_redo(), None);
}

/// R01: what was decided stays as it was written, and who decided it when is kept.
#[test]
fn what_was_decided_stays() {
    let mut s = open();
    let d = Decision { id: "adr".into(), number: 1, title: "Use a queue".into(), ..Default::default() };
    does(&mut s, "Write", vec![Command::Put { record: Record::Decision(Arc::new(d)) }]);
    let set = |v: serde_json::Value| vec![patch(Kind::Decision, "adr", v)];
    does(&mut s, "Reject", set(json!({ "status": "rejected", "context": "Too early" })));
    does(&mut s, "Edit", set(json!({ "context": "Much too early" })));
    s.author = "Ben".into();
    does(&mut s, "Again", set(json!({ "status": "draft" })));
    does(&mut s, "Accept", set(json!({ "status": "accepted", "decision": "We do" })));
    for v in [json!({ "context": "Other" }), json!({ "title": "Other" }), json!({ "status": "draft" }), json!({ "status": "superseded", "decision": "x" }), json!({ "transitions": [] }), json!({ "links": [{ "id": "l", "url": "https://example.com" }] })] {
        assert!(s.run("No", None, set(v.clone())).is_err(), "{v}");
    }
    assert_eq!(s.run("No", None, vec![Command::Delete { kind: Kind::Decision, id: "adr".into() }]).unwrap_err().code, Code::ReadOnly);
    does(&mut s, "Supersede", set(json!({ "status": "superseded" })));
    let s = again(&s);
    let d = &s.model().decisions["adr"];
    let all: Vec<(DecisionStatus, &str)> = d.transitions.iter().map(|t| (t.status, t.author.as_str())).collect();
    use DecisionStatus::*;
    assert_eq!(all, [(Draft, "Ann"), (Rejected, "Ann"), (Draft, "Ben"), (Accepted, "Ben"), (Superseded, "Ben")]);
    assert!(d.transitions.iter().all(|t| t.time > 0) && d.context == "Much too early");
}

/// What two people wrote about decisions meets: numbers stay unique, and what was decided meanwhile isn't rewritten.
#[test]
fn decisions_meet_in_a_merge() {
    let mut s = open();
    let write = |s: &mut Session, id: &str, n: u32, earlier: &[&str]| {
        let d = Decision { id: id.into(), number: n, title: id.into(), decisions: earlier.iter().map(|i| i.to_string()).collect(), ..Default::default() };
        does(s, "Write", vec![Command::Put { record: Record::Decision(Arc::new(d)) }]);
    };
    for (id, n) in [("one", 1), ("two", 2), ("three", 3)] {
        write(&mut s, id, n, &[]);
    }
    let a = s.new_draft("Plan", "");
    s.show(Showing::Draft(a.clone())).unwrap();
    write(&mut s, "d4", 4, &[]);
    write(&mut s, "d5", 5, &["d4"]);
    does(&mut s, "Edit", vec![patch(Kind::Decision, "one", json!({ "context": "Rewritten" })), patch(Kind::Decision, "three", json!({ "status": "accepted" }))]);
    does(&mut s, "Delete", vec![Command::Delete { kind: Kind::Decision, id: "two".into() }]);
    s.show(Showing::Current).unwrap();
    does(&mut s, "Accept", vec![patch(Kind::Decision, "one", json!({ "status": "accepted" })), patch(Kind::Decision, "two", json!({ "status": "accepted" }))]);
    write(&mut s, "c4", 4, &[]);
    let m = s.merged(&a, &Choices::new()).unwrap();
    let ids: Vec<(&str, bool)> = m.conflicts.iter().map(|c| (c.at.id.as_str(), matches!(&c.clash, Clash::Invalid(e) if e.code == Code::ReadOnly))).collect();
    assert_eq!(ids, [("one", true), ("two", true)]);
    // these can only be left out
    let choices: Choices = m.conflicts.iter().map(|c| (c.at.clone(), Side::Latest)).collect();
    let reviewed = (s.project().revision, s.draft(&a).unwrap().revision);
    s.merge_draft(&a, &choices, reviewed).unwrap();
    let m = s.current();
    assert!(m.decisions["one"].context.is_empty() && m.decisions["two"].status == DecisionStatus::Accepted && m.decisions["three"].status == DecisionStatus::Accepted);
    assert_eq!(["one", "two", "three", "c4", "d4", "d5"].map(|i| m.decisions[i].number), [1, 2, 3, 4, 5, 6]);
    assert_eq!(m.decisions["d5"].decisions, ["d4"]);
}
