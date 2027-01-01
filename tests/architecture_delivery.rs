//! Releases in a file of one's own: written down, looked at and counted in the real application, driven with mouse and keyboard, without a window. And
//! that what's counted holds for any of them.

mod support;
#[allow(dead_code)]
#[path = "support/scale.rs"]
mod scale;

use egui::accesskit::Role;
use excalidraw_rs::architecture::delivery::{self, About, Missing, Named, Release, ReleaseStatus, Wanted, Whereabouts, along_with, main_environment, numbers, trouble};
use excalidraw_rs::architecture_ui::delivery::Tab;
use excalidraw_rs::model::now_ms;
use scale::Dice;
use support::*;

const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;

/// The example, on its page about releases.
fn example() -> H {
    let mut h = start_in(None, None);
    push(&mut h, "Architecture examples");
    h.run_steps(20);
    push(&mut h, "Online store, to explore");
    h.run_steps(5);
    h.state_mut().turn_to(Page::Releases);
    h.run_steps(4);
    h
}

fn both(h: &mut H, name: &str) {
    shot(h, name);
    h.state_mut().prefs.dark = true;
    h.run_steps(3);
    shot(h, &format!("{name}-dark"));
    h.state_mut().prefs.dark = false;
    h.run_steps(2);
}

fn releases(h: &H) -> Vec<Release> {
    h.state().session().unwrap().project().releases.clone()
}

fn choose(h: &mut H, label: &str, search: &str) {
    let r = h.get_by_role_and_label(Role::ComboBox, label).rect();
    click(h, r.center());
    write(h, search);
    press(h, Key::Enter);
}

#[test]
fn releases_are_written_down_and_taken_back() {
    let mut h = example();
    let n = releases(&h).len();
    both(&mut h, "760-releases-by-month");
    // a new one: a problem is said where it is, and nothing is lost by it
    push(&mut h, "New release…");
    retype(&mut h, "Version", "5.0.0");
    push(&mut h, "Save");
    assert!(h.query_by_label_contains("Say what").is_some() || h.state().dialog.is_some(), "it says that it needs something");
    assert_eq!(releases(&h).len(), n);
    choose(&mut h, "Add a system, an app or a store", "Storefront");
    retype(&mut h, "When it went live", "yesterday");
    push(&mut h, "Save");
    assert!(h.query_by_label_contains("isn't a time").is_some());
    retype(&mut h, "When it went live", "2026-01-31 14:30");
    retype(&mut h, "Commit", "9f2c1e7");
    retype(&mut h, "When that was made", "2026-01-30 09:00");
    shot(&mut h, "761-a-new-release");
    push(&mut h, "Save");
    assert!(h.state().dialog.is_none());
    let r = releases(&h).into_iter().find(|r| r.version == "5.0.0").unwrap();
    assert_eq!((r.objects[0].name.as_str(), r.environment.name.as_str(), r.status, r.commit.as_str()), ("Storefront", "Live", ReleaseStatus::Live, "9f2c1e7"));
    assert!(r.committed.unwrap() < r.time && trouble(&r, now_ms()).is_none());
    // it's one step
    undo(&mut h);
    assert_eq!(releases(&h).len(), n);
    key(&mut h, Key::Z, Modifiers::COMMAND | Modifiers::SHIFT);
    assert_eq!(releases(&h).len(), n + 1);
    // and taken back with one click
    h.state_mut().architecture.delivery.table.chosen.only(&r.id);
    h.run_steps(2);
    push(&mut h, "Taken back");
    let r = releases(&h).into_iter().find(|r| r.version == "5.0.0").unwrap();
    assert!(r.status == ReleaseStatus::TakenBack && r.back.is_some());
    // with the keyboard: what's chosen is deleted
    h.state_mut().architecture.delivery.wanted.text = "5.0.0".into();
    h.run_steps(2);
    let row = h.get_by_label_contains("5.0.0 Storefront").rect().center();
    click(&mut h, row);
    press(&mut h, Key::Delete);
    assert_eq!(releases(&h).len(), n);
}

#[test]
fn what_is_live_where_is_seen() {
    let mut h = example();
    let failed = releases(&h).into_iter().find(|r| r.status == ReleaseStatus::Failed).unwrap();
    h.state_mut().architecture.delivery.wanted.status = Some(ReleaseStatus::Failed);
    h.state_mut().architecture.delivery.table.chosen.only(&failed.id);
    h.run_steps(3);
    shot(&mut h, "762-one-that-failed");
    push(&mut h, "What's live where");
    both(&mut h, "763-what-is-live-where");
    // one of them leads to its release, whatever was filtered
    let live = h.get_all_by_role(Role::Button).map(|n| egui_kittest::kittest::NodeT::accesskit_node(&n).label().unwrap_or_default()).find(|l| l.starts_with("Storefront, Live: ")).unwrap();
    assert!(live.contains("behind"), "what's tried is newer: {live}");
    push(&mut h, &live);
    let p = &h.state().architecture.delivery;
    assert!(p.tab == Tab::List && p.wanted == Wanted::default() && p.table.chosen.ids.len() == 1);
    // at the side of an object, and of what runs it
    h.state_mut().turn_to(Page::Diagram);
    show(&mut h, "The store, live");
    h.run_steps(5);
    push(&mut h, "Show which version is live");
    h.state_mut().canvas.reset();
    h.run_steps(5);
    assert!(h.query_by_label_contains("Storefront: 4.").is_some());
    // what runs there, which is called the same as the app that it is one of
    let (m, d) = (model(&h), diagram(&h, "The store, live"));
    let p = d.placements.values().find(|p| m.objects[&p.object].name == "Storefront").unwrap();
    let p = h.state().canvas.to_screen([p.x + p.width * 0.5, p.y + p.height * 0.8]);
    click(&mut h, p);
    h.run_steps(4);
    both(&mut h, "764-versions-on-a-diagram");
    assert!(h.query_by_label_contains("Live: 4.").is_some(), "its side says so too");
}

#[test]
fn how_it_goes_is_told() {
    let mut h = example();
    push(&mut h, "How it goes");
    both(&mut h, "765-how-it-goes");
    h.state_mut().architecture.delivery.as_table = true;
    h.run_steps(3);
    shot(&mut h, "766-as-a-table");
    // where nothing is known it says so
    let test = model(&h).environments.values().find(|e| e.name == "Staging").unwrap().id.clone();
    h.state_mut().architecture.delivery.as_table = false;
    h.state_mut().architecture.delivery.object = model(&h).objects.values().find(|o| o.name == "Range desk" && o.kind == ObjectKind::App).map(|o| o.id.clone());
    h.run_steps(3);
    assert!(h.query_by_label_contains("No release says when its commit was made").is_some());
    assert!(h.query_by_label_contains("Nothing went wrong").is_some());
    shot(&mut h, "767-what-is-not-known");
    h.state_mut().architecture.delivery.environment = Some(test);
    h.state_mut().architecture.delivery.object = None;
    h.run_steps(3);
}

/// Any releases at all, also such as can't be.
fn any(m: &Model, dice: &mut Dice, now: i64) -> Release {
    let objects: Vec<_> = m.objects.values().filter(|o| o.kind.runs()).collect();
    let places: Vec<_> = m.environments.values().collect();
    let o = objects[dice.next() as usize % objects.len()];
    let e = places[dice.next() as usize % places.len()];
    let time = now - (dice.next() % (200 * DAY as u64)) as i64;
    let status = ReleaseStatus::ALL[dice.next() as usize % 5];
    Release {
        id: excalidraw_rs::model::new_id(), version: format!("{}", dice.next() % 9), objects: vec![Named::of(o.id.clone(), o.name.clone())], environment: Named::of(e.id.clone(), e.name.clone()), status, time,
        back: (status == ReleaseStatus::TakenBack).then(|| time + (dice.next() % (3 * DAY as u64)) as i64), committed: (!dice.next().is_multiple_of(3)).then(|| time - (dice.next() % (9 * DAY as u64)) as i64), created: time, updated: time, ..Default::default()
    }
}

/// Whatever the releases are, what's counted agrees with itself.
#[test]
fn numbers_hold_for_any_releases() {
    let p = excalidraw_rs::architecture_ui::TEMPLATES.iter().find(|t| t.key == "explore").unwrap().project();
    let m = p.model;
    let mut dice = Dice::new(4711);
    let now = 1_790_000_000_000;
    for round in 0..150 {
        let all: Vec<Release> = (0..dice.next() % 60).map(|_| any(&m, &mut dice, now)).collect();
        for weeks in [4, 13, 26, 52] {
            let about = About { environment: main_environment(&m).unwrap(), objects: None, until: now, weeks };
            let n = numbers(&m, &all, &about);
            let x = &n.whole;
            assert!(x.live <= x.ended && x.wrong <= x.ended && x.lead_of <= x.live && x.mended_of <= x.wrong, "{round}: {x:?}");
            assert_eq!((n.parts.iter().map(|p| p.live).sum::<usize>(), n.parts.iter().map(|p| p.wrong).sum::<usize>(), n.parts.iter().map(|p| p.ended).sum::<usize>()), (x.live, x.wrong, x.ended));
            assert!(n.wrong().is_err() || (0.0..=1.0).contains(&n.wrong().unwrap()));
            assert!(n.lead().is_err() || n.lead().unwrap() >= 0);
            assert!(n.mended().is_err() || n.mended().unwrap() >= 0);
            assert!(n.days >= 7.0 && n.days <= weeks as f64 * 7.0);
            assert!(n.often().is_err() || (n.often().unwrap() * n.days / 7.0 - x.live as f64).abs() < 1e-6);
            // in another order it's the same
            let other: Vec<Release> = all.iter().rev().cloned().collect();
            assert_eq!(format!("{n:?}"), format!("{:?}", numbers(&m, &other, &about)));
            // of all but nothing there's nothing
            let none = numbers(&m, &all, &About { objects: Some(Default::default()), ..about });
            assert_eq!(none.often(), Err(Missing::NoReleases));
        }
        // what's live where is the last one that's live
        let w = Whereabouts::of(&all);
        for r in &all {
            let t = w.at(&r.objects[0].id, &r.environment.id);
            let last = all.iter().filter(|x| x.objects[0].id == r.objects[0].id && x.environment.id == r.environment.id && x.status == ReleaseStatus::Live).map(|x| x.time).max();
            assert_eq!(t.live.map(|i| all[i].time), last);
        }
    }
}

/// Small ones, worked out by hand.
#[test]
fn the_four_numbers_are_as_they_are_written() {
    let p = excalidraw_rs::architecture_ui::TEMPLATES.iter().find(|t| t.key == "explore").unwrap().project();
    let m = p.model;
    let live = main_environment(&m).unwrap();
    let o = m.objects.values().find(|o| o.name == "Storefront" && o.kind == ObjectKind::App).unwrap();
    let now = 1_790_000_000_000;
    let r = |days: i64, status: ReleaseStatus, lead: Option<i64>| Release {
        id: excalidraw_rs::model::new_id(), version: "1".into(), objects: vec![Named::of(o.id.clone(), o.name.clone())], environment: Named::of(live.clone(), "Live"), status, time: now - days * DAY, committed: lead.map(|h| now - days * DAY - h * HOUR), ..Default::default()
    };
    let about = About { environment: live.clone(), objects: Some(along_with(&m, &o.id)), until: now, weeks: 4 };
    let of = |l: &[Release]| numbers(&m, l, &about);
    assert_eq!(of(&[]).often(), Err(Missing::NoReleases));
    // that there was none in this time is a number, and there's no share of none
    let n = of(&[r(60, ReleaseStatus::Live, None)]);
    assert_eq!((n.often(), n.lead(), n.wrong()), (Ok(0.0), Err(Missing::NoneInTime), Err(Missing::NoneInTime)));
    // four in 28 days, of which the first is known of for longer
    let l = [r(60, ReleaseStatus::Live, None), r(20, ReleaseStatus::Live, Some(10)), r(10, ReleaseStatus::Live, Some(20)), r(5, ReleaseStatus::Live, Some(90)), r(1, ReleaseStatus::Live, None)];
    let n = of(&l);
    assert_eq!((n.often(), n.lead(), n.wrong(), n.mended()), (Ok(1.0), Ok(20 * HOUR), Ok(0.0), Err(Missing::NothingFailed)));
    // one that failed and was right after two days, and one that's planned, which is nothing yet
    let mut l = l.to_vec();
    l.extend([r(3, ReleaseStatus::Failed, Some(1)), r(-3, ReleaseStatus::Planned, None)]);
    let n = of(&l);
    assert_eq!((n.often(), n.wrong(), n.mended()), (Ok(1.0), Ok(0.2), Ok(2 * DAY)));
    // nothing else came after one that failed today
    let n = of(&[r(9, ReleaseStatus::Live, None), r(0, ReleaseStatus::Failed, None)]);
    assert_eq!((n.wrong(), n.mended(), n.lead()), (Ok(0.5), Err(Missing::NotRightYet), Err(Missing::NoCommits)));
}

/// A file that nobody meant well with isn't trusted: no endless texts, no times that can't be, and nothing that breaks the page.
#[test]
fn odd_releases_break_nothing() {
    let mut h = example();
    let mut p = h.state().session().unwrap().project().clone();
    let odd = |id: &str, time: i64| Release { id: id.into(), version: "<b>1</b>\u{202e}\n".into(), environment: Named::of("gone", ""), objects: vec![Named::of("gone", "x".repeat(9000)); 40], time, back: Some(i64::MIN), committed: Some(i64::MAX), notes: "# a\n".repeat(3000), ..Default::default() };
    p.releases.extend([odd("a", i64::MAX), odd("b", i64::MIN), odd("c", 0), Release::default()]);
    let text = p.to_file();
    let again = Project::parse(&text).unwrap();
    assert_eq!(again.to_file(), text);
    let (m, w) = (again.model.clone(), Whereabouts::of(&again.releases));
    w.objects(&m);
    for weeks in [0, 4, 52, i64::MAX] {
        let _ = numbers(&m, &again.releases, &About { environment: "gone".into(), objects: None, until: i64::MAX, weeks });
    }
    let dir = folder("odd-releases");
    std::fs::write(dir.join("odd.excalipanel"), text).unwrap();
    h = start_in(None, Some(dir.join("odd.excalipanel")));
    h.run_steps(5);
    h.state_mut().turn_to(Page::Releases);
    h.run_steps(5);
    h.state_mut().architecture.delivery.table.chosen.only("a");
    h.run_steps(3);
    for t in [Tab::Where, Tab::Numbers] {
        h.state_mut().architecture.delivery.tab = t;
        h.run_steps(3);
    }
}

/// Many of them slow nothing down that has nothing to do with them.
#[test]
fn many_releases_are_no_burden() {
    let p = excalidraw_rs::architecture_ui::TEMPLATES.iter().find(|t| t.key == "explore").unwrap().project();
    let mut dice = Dice::new(12);
    let now = now_ms();
    let mut p2 = p.clone();
    p2.releases = (0..delivery::MOST_IN_FILE).map(|_| any(&p.model, &mut dice, now)).collect();
    let mut s = Session::new(p2);
    let mut few = Session::new(p);
    let time = |s: &mut Session| {
        let id = s.model().objects.values().find(|o| o.name == "Storefront" && o.kind == ObjectKind::App).unwrap().id.clone();
        let t = std::time::Instant::now();
        for i in 0..200 {
            s.run("Rename", None, vec![Command::Patch { kind: Kind::Object, id: id.clone(), fields: serde_json::json!({ "name": format!("S{i}") }).as_object().unwrap().clone() }]).unwrap();
        }
        t.elapsed().as_secs_f64() * 1000.0 / 200.0
    };
    let (a, b) = (time(&mut few), time(&mut s));
    let t = std::time::Instant::now();
    let m = s.model().clone();
    let n = numbers(&m, &s.project().releases, &About { environment: main_environment(&m).unwrap(), objects: None, until: now, weeks: 52 });
    let counted = t.elapsed();
    let size = s.project().to_file().len();
    eprintln!("a change: {a:.3} ms with few, {b:.3} ms with {}. Counting: {counted:?}. The file: {} KB. {:?}", delivery::MOST_IN_FILE, size / 1024, n.often());
    assert!(b < a * 4.0 + 3.0, "{a} {b}");
}
