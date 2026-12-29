//! What has to hold before anybody gets this: a first project from nothing to a merged proposal, and saving that's cut off.

mod support;
use egui_kittest::kittest::NodeT;
use excalidraw_rs::architecture::{DecisionStatus, DraftStatus, Scope, Showing};
use excalidraw_rs::architecture_ui::{Format, Giving};
use std::time::Duration;
use support::*;

/// The field with a label, and not only the label. Windows have some with the same one as what's behind them.
fn fill_in(h: &mut H, label: &str, text: &str) {
    use egui::accesskit::Role::*;
    let r = h.query_all_by_label(label).filter(|n| matches!(n.accesskit_node().role(), TextInput | MultilineTextInput)).next_back().unwrap().rect();
    click(h, r.center());
    key(h, Key::A, CTRL);
    write(h, text);
}

/// Q04: what a new user does with it, with the mouse and the keyboard alone. Nothing of it needs a network; run it without
/// one to see that: `unshare -rn cargo test --offline --test architecture_release`.
#[test]
fn from_nothing_to_a_merged_proposal() {
    let dir = folder("release");
    let file = dir.join("checkout.excalipanel");
    let mut h = start_in(Some(dir.join("settings")), None);
    new_project(&mut h, "Acme", "Commerce", "Business");
    add(&mut h, "Actor", "Shopper", (200.0, 280.0));
    add(&mut h, "System", "Checkout", (640.0, 280.0));
    add(&mut h, "System", "Bank", (640.0, 620.0));
    connect(&mut h, "Shopper", "Checkout", "Buys things");
    connect(&mut h, "Checkout", "Bank", "Authorizes payment");
    press(&mut h, Key::Escape);
    let ctx = h.ctx.clone();
    assert!(h.state_mut().save_path(&ctx, &file));

    // how it is now is kept
    push(&mut h, "History");
    h.run_steps(3);
    fill_in(&mut h, "Your name", "Ann");
    push(&mut h, "Keep a version…");
    h.run_steps(2);
    fill_in(&mut h, "Name", "Paid by the bank");
    push(&mut h, "Keep it");
    h.run_steps(3);
    let old = h.state().session().unwrap().project().versions[0].clone();

    // the payment is done in another way in a proposal
    push(&mut h, "Proposals");
    h.run_steps(3);
    push(&mut h, "New proposal…");
    h.run_steps(2);
    fill_in(&mut h, "Name", "Own payments");
    push(&mut h, "Start");
    h.run_steps(3);
    add(&mut h, "System", "Payments", (250.0, 620.0));
    connect(&mut h, "Checkout", "Payments", "Asks for the money");
    press(&mut h, Key::Escape);
    select_line(&mut h, "Authorizes payment");
    retype(&mut h, "Name", "Pays out at night");
    press(&mut h, Key::Enter);
    press(&mut h, Key::Escape);

    // why is written down, with what it's about
    push(&mut h, "Decisions");
    h.run_steps(3);
    push(&mut h, "New decision");
    h.run_steps(3);
    fill_in(&mut h, "Title", "Take payments ourselves");
    fill_in(&mut h, "Context", "The bank is slow at Christmas.");
    push(&mut h, "Add an object");
    h.run_steps(2);
    write(&mut h, "Payments");
    h.run_steps(2);
    push(&mut h, "Commerce / Payments");
    h.run_steps(3);
    push(&mut h, "Accept");
    h.run_steps(3);
    shot(&mut h, "290-decided-in-a-proposal");

    // merged, which saves it
    push(&mut h, "Proposals");
    h.run_steps(3);
    push(&mut h, "Merge…");
    h.run_steps(3);
    shot(&mut h, "291-about-to-merge");
    push(&mut h, "Merge");
    h.run_steps(3);
    let now = model(&h);
    assert!(h.state().dialog.is_none() && *h.state().session().unwrap().showing() == Showing::Current && !h.state().tab_is_dirty(0));
    assert!(now.objects.values().any(|o| o.name == "Payments") && now.connections.values().any(|c| c.name == "Pays out at night"));
    drop(h);

    // the next day
    let mut h = start_in(Some(dir.join("settings")), Some(file.clone()));
    assert_eq!(model(&h), now);
    let s = h.state().session().unwrap();
    let d = s.model().decisions.values().next().unwrap().clone();
    assert_eq!((s.project().drafts[0].status, d.status, d.author.as_str(), d.drafts.clone()), (DraftStatus::Merged, DecisionStatus::Accepted, "Ann", vec![s.project().drafts[0].id.clone()]));
    assert!(s.project().journal.iter().all(|j| j.author == "Ann" || j.time < old.time));
    // the version and what's exported from it still have the old design
    assert_eq!(*s.version(&old.id).unwrap().model, *old.model);
    let give = |h: &H, from: Showing| String::from_utf8(h.state().given(&Giving { from, ..Giving::new(Scope::Landscape, Format::Markdown) }).unwrap()).unwrap();
    let (before, after) = (give(&h, Showing::Version(old.id.clone())), give(&h, Showing::Current));
    assert!(before.contains("Authorizes payment") && !before.contains("Payments") && before.contains("Paid by the bank"));
    assert!(after.contains("Pays out at night") && after.contains("Take payments ourselves"));

    // and back to it
    push(&mut h, "History");
    h.run_steps(3);
    push(&mut h, "Version “Paid by the bank”");
    h.run_steps(3);
    push(&mut h, "Go back to this…");
    h.run_steps(3);
    fill_in(&mut h, "Why", "The bank got faster");
    push(&mut h, "Go back");
    h.run_steps(3);
    let m = model(&h);
    assert!(m.problems().is_empty(), "{:?}", m.problems());
    assert!(!m.objects.values().any(|o| o.name == "Payments") && m.connections.values().any(|c| c.name == "Authorizes payment"));
    // the decision stays, and says that what it was about is gone
    assert_eq!(m.decisions.len(), 1);
    push(&mut h, "Decisions");
    h.run_steps(3);
    push(&mut h, "1. Take payments ourselves, decision");
    h.run_steps(3);
    assert!(h.query_by_label("Object that isn't there any more").is_some());
    shot(&mut h, "292-after-going-back");
}

const HALF: &str = "EXCALIPANEL_TEST_KEEPS_SAVING";

/// Not a test by itself: the one below starts it as another process, and kills that.
#[test]
fn keeps_saving_until_it_is_killed() {
    let Some(file) = std::env::var_os(HALF) else { return };
    let mut h = start_in(None, Some(file.clone().into()));
    let ctx = h.ctx.clone();
    for n in 0.. {
        h.state_mut().session_mut().unwrap().keep_version(&format!("Version {n}"), "");
        assert!(h.state_mut().save_path(&ctx, std::path::Path::new(&file)));
    }
}

/// F06, Q04: whenever the app is killed while it saves, what's there is one whole project: the one before or the one after.
#[test]
fn a_save_that_is_cut_off_leaves_a_whole_file() {
    let dir = folder("cut-off");
    let file = dir.join("acme.excalipanel");
    // one from before there were versions and proposals
    std::fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/architecture/checkout.excalipanel"), &file).unwrap();
    let first = Session::read(&std::fs::read_to_string(&file).unwrap()).unwrap();
    let (mut cut, mut last) = (0, 0);
    for round in 0..24u64 {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "keeps_saving_until_it_is_killed"])
            .env(HALF, &file)
            .env_remove("EXCALIPANEL_SHOTS")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        // once it saves, at some moment while it does
        let started = std::time::Instant::now();
        let was = std::fs::metadata(&file).unwrap().len();
        while std::fs::metadata(&file).unwrap().len() == was && started.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_micros(300));
        }
        if round % 2 == 0 {
            std::thread::sleep(Duration::from_micros(310 * round + 137));
        } else {
            // right while it writes the next one
            while file.with_file_name("acme.excalipanel.tmp").exists() {}
            while !file.with_file_name("acme.excalipanel.tmp").exists() && started.elapsed() < Duration::from_secs(20) {}
        }
        child.kill().unwrap();
        child.wait().unwrap();
        let left = file.with_file_name("acme.excalipanel.tmp");
        cut += usize::from(left.exists());
        let s = Session::read(&std::fs::read_to_string(&file).unwrap()).expect("it opens");
        assert_eq!(s.model().objects, first.model().objects);
        assert!(s.project().versions.len() > last, "nothing that was saved is lost");
        last = s.project().versions.len();
        let _ = std::fs::remove_file(&left);
        assert!(s.project().versions.iter().all(|v| v.model.objects.len() == first.model().objects.len()));
    }
    assert!(cut > 0, "some have to hit it");
    println!("killed 24 times, {cut} of them in the middle of writing, with {last} versions at the end");
    // what was left over is in nobody's way
    std::fs::write(file.with_file_name("acme.excalipanel.tmp"), "{ \"type\": \"excali").unwrap();
    let mut h = start_in(None, Some(file.clone()));
    let ctx = h.ctx.clone();
    h.state_mut().session_mut().unwrap().keep_version("After it", "");
    assert!(h.state_mut().save_path(&ctx, &file) && !file.with_file_name("acme.excalipanel.tmp").exists());
}

/// Q04: in the dark, in a small window with larger texts, and with only the keyboard.
#[test]
fn it_can_be_read_and_worked_without_a_mouse() {
    let mut h = start_in(None, None);
    h.state_mut().prefs.dark = true;
    h.state_mut().open_example();
    h.set_size(vec2(1280.0, 800.0));
    h.run_steps(3);
    let s = h.state_mut().session_mut().unwrap();
    let v = s.keep_version("Spring", "");
    let id = s.new_draft("Autumn", "Try something else");
    h.state_mut().show_state(Showing::Draft(id.clone()));
    let shop = object(&h, "Shop").id.clone();
    h.state_mut().rename_record(Kind::Object, &shop, "Store");
    h.state_mut().new_decision(None);
    h.run_steps(3);
    shot(&mut h, "293-dark-decision");
    h.state_mut().show_state(Showing::Current);
    h.state_mut().rename_record(Kind::Object, &shop, "Market");
    h.ctx.set_zoom_factor(1.5);
    for (p, name) in [(Page::History, "294-large-history"), (Page::Drafts, "295-large-proposals"), (Page::Decisions, "296-large-decisions")] {
        h.state_mut().turn_to(p);
        h.run_steps(4);
        shot(&mut h, name);
    }
    h.state_mut().show_state(Showing::Draft(id.clone()));
    h.state_mut().turn_to(Page::Diagram);
    h.run_steps(4);
    shot(&mut h, "297-large-diagram");
    h.state_mut().ask_merge(&id);
    h.run_steps(4);
    shot(&mut h, "298-large-merge");
    // both sides are chosen from with the keyboard
    let choose = |h: &mut H, label: &str| {
        for _ in 0..200 {
            press(h, Key::Tab);
            if h.query_all_by_label(label).any(|n| n.is_focused()) {
                press(h, Key::Space);
                return;
            }
        }
        panic!("{label} can't be reached");
    };
    choose(&mut h, "Store: Now: Market");
    choose(&mut h, "Merge");
    h.run_steps(3);
    assert!(h.state().dialog.is_none() && object(&h, "Market").id == shop);
    h.state_mut().turn_to(Page::History);
    h.run_steps(3);
    choose(&mut h, "Version “Spring”");
    choose(&mut h, "Look at it");
    h.run_steps(3);
    assert_eq!(*h.state().session().unwrap().showing(), Showing::Version(v));
}

/// Q04: texts of the pages stand out by 4.5 to 1 at least, as WCAG asks for, in the light and in the dark.
#[test]
fn texts_stand_out() {
    use egui::Color32;
    let light = |c: Color32| {
        let part = |v: u8| {
            let v = v as f64 / 255.0;
            if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * part(c.r()) + 0.7152 * part(c.g()) + 0.0722 * part(c.b())
    };
    let mut h = start_in(None, None);
    for dark in [false, true] {
        h.state_mut().prefs.dark = dark;
        h.run_steps(3);
        let v = h.ctx.global_style().visuals.clone();
        assert_eq!(v.dark_mode, dark);
        let red = if dark { excalidraw_rs::ui::BAD_IN_DARK } else { excalidraw_rs::ui::BAD };
        for (what, ink) in [("text", v.text_color()), ("weak text", v.weak_text_color()), ("red", red)] {
            for (on, ground) in [("page", v.panel_fill), ("chosen line", v.widgets.active.bg_fill), ("field", v.widgets.inactive.bg_fill)] {
                // red is only on pages and windows
                if what == "red" && on != "page" {
                    continue;
                }
                let seen = ground.blend(ink);
                let (a, b) = (light(seen), light(ground));
                let by = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                println!("{what} on a {on}, {}: {by:.1}", if dark { "dark" } else { "light" });
                assert!(by >= 4.5, "{what} on a {on} stands out by {by:.2} only, with dark {dark}");
            }
        }
    }
}
