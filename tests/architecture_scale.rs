//! Q03: how fast large projects are, and whether what's made up at random can break one.
//!
//! The measurements only run when they're asked for, and only count when they're optimised:
//!
//!     cargo test --release --test architecture_scale -- --ignored --nocapture measure
//!
//! They're compared with `docs/architecture/measurements.json`. With `EXCALIPANEL_BASELINE` set, that's written again.

mod support;
#[path = "support/scale.rs"]
mod scale;

use scale::Dice;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use support::*;

// ---------------------------------------------------------------- fixtures

/// Memory is that of all tests together, so those that measure it run while no other one does.
static MEMORY: std::sync::RwLock<()> = std::sync::RwLock::new(());

/// They're the same each time, or no two measurements could be compared.
#[test]
fn projects_of_any_size_are_whole_and_always_the_same() {
    let _others = MEMORY.read().unwrap_or_else(|e| e.into_inner());
    for (n, sum) in [(100, 3_098_863_649u32), (1_000, 2_987_322_316), (10_000, 1_702_681_255)] {
        let p = scale::project(n);
        let m = &p.model;
        assert_eq!(m.objects.values().filter(|o| o.kind != ObjectKind::Root).count(), n);
        assert_eq!(m.connections.len(), n * 3 / 2);
        assert!(m.diagrams.len() > n / 25 && !m.flows.is_empty() && !m.tags.is_empty(), "{n}");
        assert!(m.problems().is_empty() && p.dangling().is_empty(), "{n}: {:?}", m.problems().first());
        let text = p.to_file();
        assert_eq!(crc32fast::hash(text.as_bytes()), sum, "{n}: it isn't what was measured before");
    }
}

// -------------------------------------------------------------- made up at random

fn seeds() -> std::ops::Range<u64> {
    // more of them, to look for a while
    0..std::env::var("EXCALIPANEL_SEEDS").ok().and_then(|n| n.parse().ok()).unwrap_or(12)
}

fn patch(kind: Kind, id: &str, v: Value) -> Command {
    let Value::Object(fields) = v else { unreachable!() };
    Command::Patch { kind, id: id.into(), fields }
}

/// Something that could be asked for. Some of it can't be done.
fn command(d: &mut Dice, m: &Model, new: &str) -> Command {
    let objects: Vec<&Id> = m.objects.keys().collect();
    let connections: Vec<&Id> = m.connections.keys().collect();
    let diagrams: Vec<&Id> = m.diagrams.keys().collect();
    let gone = "nowhere".to_string();
    // now and then it's about something that isn't there
    let mut some = |l: &[&Id]| if l.is_empty() || d.below(25) == 0 { gone.clone() } else { (*d.one(l)).clone() };
    let (a, b, c, on) = (some(&objects), some(&objects), some(&connections), some(&diagrams));
    let kinds = [ObjectKind::Actor, ObjectKind::System, ObjectKind::App, ObjectKind::Store, ObjectKind::Component, ObjectKind::Group];
    let name = |d: &mut Dice| format!("Thing {}", d.below(400));
    match d.below(16) {
        0..=2 => {
            let kind = *d.one(&kinds);
            // mostly one that fits
            let fits: Vec<&Id> = m.objects.values().filter(|o| kind.fits_in(o.kind)).map(|o| &o.id).collect();
            let parent = if d.below(8) == 0 || fits.is_empty() { a } else { (*d.one(&fits)).clone() };
            let domain = m.objects.get(&parent).map(|p| p.domain.clone()).unwrap_or_default();
            let o = Object { id: new.into(), name: name(d), kind, parent: Some(parent), domain, ..Default::default() };
            Command::Put { record: Record::Object(Arc::new(o)) }
        }
        3 | 4 => {
            let k = Connection { id: new.into(), name: name(d), from: a, to: b, via: (d.below(6) == 0).then(|| c.clone()), ..Default::default() };
            Command::Put { record: Record::Connection(Arc::new(k)) }
        }
        5 | 6 => patch(Kind::Object, &a, json!({ "name": name(d), "status": d.one(&["live", "future", "broken"]) })),
        7 => patch(Kind::Object, &a, json!({ "groups": [b] })),
        8 => patch(Kind::Connection, &c, json!({ "to": b })),
        9 => Command::Move { object: a, parent: b },
        10 | 11 => {
            let p = Placement { id: new.into(), object: a, x: d.below(2000) as f64, y: d.below(2000) as f64, width: 240.0, height: 150.0, ..Default::default() };
            Command::Place { diagram: on, placement: p }
        }
        12 => {
            let p = m.diagrams.get(&on).and_then(|x| x.placements.keys().next().cloned()).unwrap_or(gone);
            Command::Unplace { diagram: on, placement: p }
        }
        13 => {
            let ends = m.connections.get(&c).zip(m.diagrams.get(&on)).map(|(c, x)| {
                let at = |o: &Id| x.placements.values().find(|p| p.object == *o).map(|p| p.id.clone()).unwrap_or_default();
                (at(&c.from), at(&c.to))
            });
            let (from, to) = ends.unwrap_or_default();
            Command::Show { diagram: on, edge: EdgeView { id: new.into(), connection: c, from, to, ..Default::default() } }
        }
        14 => {
            let e = m.diagrams.get(&on).and_then(|x| x.edges.keys().next().cloned()).unwrap_or(gone);
            Command::Hide { diagram: on, edge: e }
        }
        _ => match d.below(4) {
            0 => Command::Delete { kind: Kind::Object, id: a },
            1 => Command::Delete { kind: Kind::Connection, id: c },
            2 => Command::Delete { kind: Kind::Diagram, id: on },
            _ => Command::Delete { kind: Kind::Tag, id: format!("tag{}", d.below(24)) },
        },
    }
}

/// Whatever is asked for, a project is whole after it or as it was before. The same steps give the same project again, and
/// taking all of them back gives the one it began with.
#[test]
fn transactions_can_be_repeated_and_taken_back() {
    let _others = MEMORY.read().unwrap_or_else(|e| e.into_inner());
    let (mut done, mut refused) = (0, 0);
    for seed in seeds() {
        let mut d = Dice::new(seed + 1000);
        let start = scale::project(60 + d.below(60));
        let mut s = Session::new(start.clone());
        let mut log: Vec<Transaction> = vec![];
        for step in 0..60 {
            let (before, revision) = (s.model().clone(), s.revision());
            let commands: Vec<Command> = (0..1 + d.below(3)).map(|i| command(&mut d, s.model(), &format!("n{step}-{i}"))).collect();
            let t = Transaction { revision, author: String::new(), time: 1_000 + step, label: format!("Step {step}"), commands };
            match s.carry_out(&t, None) {
                Err(e) => {
                    refused += 1;
                    assert!(!e.message.is_empty());
                    assert!(*s.model() == before && s.revision() == revision, "seed {seed}, step {step}: {e} left something");
                }
                Ok(set) => {
                    done += 1;
                    assert_eq!(s.model().problems(), [], "seed {seed}, step {step}: {:?}", t.commands);
                    assert_eq!(s.revision(), revision + u64::from(!set.changes.is_empty()));
                    // sent twice, as when somebody clicks again
                    if !set.changes.is_empty() {
                        let after = s.model().clone();
                        assert_eq!(s.carry_out(&t, None).unwrap_err().code, Code::Stale);
                        let puts = t.commands.iter().any(|c| matches!(c, Command::Put { .. } | Command::Place { .. } | Command::Show { .. }));
                        if puts {
                            // nor can it be done again on top
                            let again = Transaction { revision: s.revision(), ..t.clone() };
                            assert!(s.carry_out(&again, None).is_err(), "seed {seed}, step {step}: done twice");
                        }
                        assert!(*s.model() == after);
                        log.push(t);
                    }
                }
            }
        }
        // all that was done is in the history, with who did it
        assert_eq!(s.project().journal.len(), log.len());
        // the transactions of one are all that another one needs
        let mut other = Session::new(start.clone());
        for t in &log {
            other.carry_out(t, None).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        }
        assert!(other.model() == s.model() && other.revision() == s.revision(), "seed {seed}: doing it again gave something else");
        // what's looked up is never out of step
        assert!(**s.graph() == Graph::new(s.model()), "seed {seed}: what's looked up is another model");
        let end = s.model().clone();
        let steps = std::iter::from_fn(|| s.undo()).count();
        assert!(steps == log.len() && *s.model() == start.model, "seed {seed}: taking all back left something");
        assert_eq!(std::iter::from_fn(|| s.redo()).count(), steps);
        assert!(*s.model() == end);
        // and it comes back from its file
        assert!(*Session::read(&s.text()).unwrap().model() == end);
    }
    println!("{done} transactions done, {refused} refused");
    assert!(done > 100 && refused > 50, "{done} {refused}: they should be of both kinds");
}

/// Only the frames that a change can have to do with are looked at again after it. That has to be enough, whatever it was.
#[test]
fn frames_fit_after_any_change() {
    let _others = MEMORY.read().unwrap_or_else(|e| e.into_inner());
    let mut done = 0;
    for seed in seeds() {
        let mut d = Dice::new(seed + 9000);
        let mut s = Session::new(scale::project(75));
        // some groups in groups, with members that are on diagrams
        for i in 0..6 {
            let up = (i > 2).then(|| format!("group{}", i - 3));
            let g = Object { id: format!("group{i}"), name: format!("Group {i}"), kind: ObjectKind::Group, parent: Some("d0-root".into()), domain: "d0".into(), group_parent: up, ..Default::default() };
            s.run("Add", None, vec![Command::Put { record: Record::Object(Arc::new(g)) }]).unwrap();
        }
        for step in 0..60 {
            let group = format!("group{}", d.below(6));
            let c = match d.below(5) {
                0 => {
                    let on = d.one(&["g-d0", "g-o0", "g-o25"]).to_string();
                    Command::Place { diagram: on, placement: Placement { id: format!("x{step}"), object: group, x: 0.0, y: 0.0, width: 500.0, height: 300.0, ..Default::default() } }
                }
                1 => patch(Kind::Object, &format!("o{}", d.below(75)), json!({ "groups": [group] })),
                2 => patch(Kind::Object, &group, json!({ "name": format!("{} {}", d.one(&["A", "Z"]), d.below(99)) })),
                _ => command(&mut d, s.model(), &format!("n{step}")),
            };
            if s.run("Step", None, vec![c.clone()]).is_ok() {
                done += 1;
                assert_eq!(refit(s.model()), [], "seed {seed}, step {step}: {c:?}");
            }
            if d.below(6) == 0 {
                s.undo();
            }
        }
    }
    assert!(done > 100, "{done}");
}

/// Any reference in a file that's turned to something that isn't there, or that it can't be about, is found.
#[test]
fn broken_references_are_found() {
    let _others = MEMORY.read().unwrap_or_else(|e| e.into_inner());
    /// Where the ids of others are, as in the file: the collection, the field, and whether a list has them.
    const PLACES: [(&str, &str); 13] = [
        ("domains", "root"),
        ("objects", "parent"),
        ("objects", "domain"),
        ("objects", "tags"),
        ("objects", "teams"),
        ("objects", "technologies"),
        ("connections", "from"),
        ("connections", "to"),
        ("connections", "technologies"),
        ("diagrams", "scope"),
        ("diagrams", "placements"),
        ("diagrams", "edges"),
        ("flows", "steps"),
    ];
    let whole = serde_json::to_value(scale::project(100)).unwrap();
    for seed in seeds() {
        let mut d = Dice::new(seed + 5000);
        for (list, field) in PLACES {
            let mut v = whole.clone();
            let records: Vec<String> = v["model"][list].as_object().unwrap().iter().filter(|(_, r)| !r[field].is_null()).map(|r| r.0.clone()).collect();
            let id = d.one(&records).clone();
            // now one that isn't there, then one of the wrong kind
            let wrong = if seed % 2 == 0 { json!("nowhere") } else { json!("tg0") };
            let at = &mut v["model"][list][&id][field];
            match at {
                Value::Array(l) if field == "steps" => {
                    let i = d.below(l.len());
                    l[i][*d.one(&["connection", "from", "to"])] = wrong;
                }
                Value::Array(l) => l[0] = wrong,
                Value::Object(o) => {
                    let keys: Vec<String> = o.keys().cloned().collect();
                    if keys.is_empty() {
                        continue;
                    }
                    let what = if field == "edges" { *d.one(&["connection", "from", "to"]) } else { "object" };
                    o[d.one(&keys)][what] = wrong;
                }
                at => *at = wrong,
            }
            let p: Project = serde_json::from_value(v.clone()).unwrap();
            let read = Session::read(&p.to_file());
            if field == "steps" {
                // the flow is still of use
                assert!(p.dangling().iter().any(|e| e.id == id) && read.is_ok(), "seed {seed}: {list}.{id}.{field}");
            } else {
                let found = p.model.problems();
                assert!(found.iter().any(|e| e.id == id), "seed {seed}: {list}.{id}.{field}: {found:?}");
                assert!(matches!(read, Err(OpenError::Broken(..))));
            }
        }
        // an id that's there twice
        let mut v = whole.clone();
        let from = v["model"]["objects"]["o0"].clone();
        let to = d.one(&["tags", "teams", "technologies"]).to_string();
        v["model"][&to]["o0"] = json!({ "id": "o0", "name": "The same", "group": "tg0" });
        assert!(!from.is_null());
        let p: Project = serde_json::from_value(v).unwrap();
        assert!(p.model.problems().iter().any(|e| e.code == Code::DuplicateId && e.id == "o0"));
    }
}

// ------------------------------------------------------------------ the app

/// What the program takes, in MB: now, and the most it ever took.
fn memory() -> Option<(f64, f64)> {
    let text = std::fs::read_to_string("/proc/self/status").ok()?;
    let of = |k: &str| text.lines().find(|l| l.starts_with(k))?.split_whitespace().nth(1)?.parse::<f64>().ok().map(|kb| kb / 1024.0);
    Some((of("VmRSS:")?, of("VmHWM:")?))
}

/// The app as its window runs it, but for the drawing by the graphics card. Unlike the harness of the other tests, it
/// doesn't tell a screen reader of everything, which would take longer than the app itself.
struct Bare {
    ctx: egui::Context,
    app: App,
    frame: eframe::Frame,
    time: f64,
}

impl Bare {
    fn new() -> Bare {
        let ctx = egui::Context::default();
        let mut app = App::new(&ctx, None, None);
        app.file_dialogs = false;
        let mut b = Bare { ctx, app, frame: eframe::Frame::_new_kittest(), time: 0.0 };
        b.steps(3);
        b
    }

    /// One frame, with all that's to be handed to the graphics card.
    fn step(&mut self, events: Vec<Event>) -> Duration {
        use eframe::App as _;
        self.time += 1.0 / 60.0;
        let screen = egui::Rect::from_min_size(Pos2::ZERO, vec2(1440.0, 860.0));
        let input = egui::RawInput { screen_rect: Some(screen), time: Some(self.time), events, focused: true, ..Default::default() };
        let (app, frame) = (&mut self.app, &mut self.frame);
        let started = Instant::now();
        let mut out = self.ctx.run_ui(input, |ui| {
            app.logic(ui.ctx(), frame);
            app.ui(ui, frame);
        });
        let shapes = self.ctx.tessellate(out.shapes, out.pixels_per_point);
        std::hint::black_box(shapes);
        let took = started.elapsed();
        out.textures_delta.clear();
        took
    }

    fn steps(&mut self, n: usize) {
        for _ in 0..n {
            self.step(vec![]);
        }
    }

    /// Goes on until nothing more is drawn, but not for ever.
    fn settle(&mut self) {
        self.steps(12);
    }

    fn open(p: Project) -> Bare {
        let dir = folder(&format!("scale-{}", excalidraw_rs::model::new_id()));
        let file = dir.join("large.excalipanel");
        std::fs::write(&file, p.to_file()).unwrap();
        let mut b = Bare::new();
        let ctx = b.ctx.clone();
        b.app.open_path(&ctx, &file);
        std::fs::remove_dir_all(&dir).unwrap();
        b.settle();
        b
    }

    fn model(&self) -> &Model {
        self.app.session().unwrap().model()
    }
}

/// Going from diagram to diagram and from tab to tab for long neither changes the project nor takes more and more memory.
#[test]
fn going_around_for_long_changes_nothing() {
    let _alone = MEMORY.write().unwrap_or_else(|e| e.into_inner());
    let p = scale::project(200);
    let mut b = Bare::open(p.clone());
    let all: Vec<Id> = b.model().diagrams.keys().cloned().collect();
    for id in all.iter().take(3) {
        b.app.show_diagram_in_tab(id);
        b.steps(2);
    }
    let round = |b: &mut Bare, n: usize| {
        for i in 0..n {
            b.app.show_tab(i % b.app.tab_count());
            b.steps(1);
            b.app.show_diagram(&all[i % all.len()]);
            b.steps(1);
            if i % 5 == 0 {
                b.app.go_back();
                b.steps(1);
            }
            if i % 40 == 0 {
                b.app.turn_to(*Page::ALL.get(i / 40 % Page::ALL.len()).unwrap());
                b.steps(2);
                b.app.turn_to(Page::Diagram);
            }
        }
        memory().map(|m| m.0).unwrap_or_default()
    };
    round(&mut b, 120);
    let warm = round(&mut b, 80);
    let after = round(&mut b, 400);
    println!("{warm:.0} MB after going to 200 diagrams, {after:.0} MB after 600");
    assert!(after - warm < 60.0, "{warm} MB became {after} MB");
    assert!(*b.model() == p.model, "looking around changed something");
    assert!(b.app.session().unwrap().can_undo().is_none());
}

/// Many steps don't take more and more memory either, as only so many can be taken back.
#[test]
fn changes_for_long_stay_in_bounds() {
    let _alone = MEMORY.write().unwrap_or_else(|e| e.into_inner());
    let mut s = Session::new(scale::project(1000));
    let rename = |s: &mut Session, i: usize| s.run("Rename", None, vec![patch(Kind::Object, &format!("o{}", i % 900), json!({ "name": format!("New {i}") }))]).unwrap();
    for i in 0..700 {
        rename(&mut s, i);
    }
    let before = memory().map(|m| m.0).unwrap_or_default();
    for i in 700..1600 {
        rename(&mut s, i);
    }
    let after = memory().map(|m| m.0).unwrap_or_default();
    assert!(after - before < 60.0, "{before} MB became {after} MB");
    assert_eq!(std::iter::from_fn(|| s.undo()).count(), 500);
    assert_eq!(s.model().problems(), []);
}

/// Large projects are slow in a build for tests, but nothing takes so long that it looks like it will never end. The limits
/// are many times what they need, so they only tell of something that has become a lot worse.
#[test]
fn large_projects_dont_freeze() {
    let _others = MEMORY.read().unwrap_or_else(|e| e.into_inner());
    let limit = |what: &str, seconds: f64, f: &mut dyn FnMut()| {
        let started = Instant::now();
        f();
        let took = started.elapsed().as_secs_f64();
        println!("{what}: {took:.2} s");
        assert!(took < seconds, "{what} took {took:.1} s, and may take {seconds}");
    };
    let p = scale::project(10_000);
    let text = p.to_file();
    let mut s = None;
    limit("open", 60.0, &mut || s = Some(Session::read(&text).unwrap()));
    let mut s = s.unwrap();
    limit("rename", 20.0, &mut || drop(s.run("Rename", None, vec![patch(Kind::Object, "o0", json!({ "name": "Another name" }))]).unwrap()));
    limit("search", 10.0, &mut || assert!(!search::search(s.project(), s.model(), s.graph(), "orders inside", None).is_empty()));
    limit("save", 20.0, &mut || assert!(s.text().len() > 1_000_000));
    let mut b = Bare::open(p);
    b.app.show_diagram("wall");
    limit("the first frames of 1,000 objects", 60.0, &mut || b.steps(3));
    limit("20 frames", 60.0, &mut || b.steps(20));
    for page in Page::ALL {
        b.app.turn_to(*page);
        limit(page.name(), 60.0, &mut || b.steps(3));
    }
    assert_eq!(b.model().problems(), []);
}

// ------------------------------------------------------------- measurements

#[derive(Default)]
struct Times(Vec<f64>);

impl Times {
    fn add(&mut self, d: Duration) {
        self.0.push(d.as_secs_f64() * 1000.0);
    }

    fn of(n: usize, mut f: impl FnMut(usize) -> Duration) -> Times {
        let mut t = Times::default();
        (0..n).for_each(|i| t.add(f(i)));
        t
    }

    /// The value that this part of them isn't above.
    fn at(&self, part: f64) -> f64 {
        let mut l = self.0.clone();
        l.sort_by(f64::total_cmp);
        l[((l.len() as f64 * part).ceil() as usize).clamp(1, l.len()) - 1]
    }
}

fn timed(f: impl FnOnce()) -> Duration {
    let started = Instant::now();
    f();
    started.elapsed()
}

fn hardware() -> Value {
    let read = |f: &str| std::fs::read_to_string(f).unwrap_or_default();
    let field = |text: &str, k: &str| text.lines().find(|l| l.starts_with(k)).and_then(|l| l.split_once(':')).map(|l| l.1.trim().to_string()).unwrap_or("unknown".into());
    let cpu = field(&read("/proc/cpuinfo"), "model name");
    let memory = field(&read("/proc/meminfo"), "MemTotal").split(' ').next().and_then(|k| k.parse::<f64>().ok()).map(|k| (k / 1024.0 / 1024.0).round());
    let load = read("/proc/loadavg").split(' ').next().and_then(|l| l.parse::<f64>().ok());
    json!({
        "processor": cpu,
        "threads": std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0),
        "memoryGb": memory,
        "system": std::env::consts::OS,
        "loadBefore": load,
    })
}

/// How many entries a history has in measurements.
const ENTRIES: usize = 2000;

fn measured(n: usize) -> BTreeMap<String, Value> {
    let mut out: BTreeMap<String, Value> = BTreeMap::new();
    let mut note = |what: &str, t: Times| {
        let (a, b) = (t.at(0.5), t.at(0.95));
        println!("{n:>6} {what:<32} {a:>9.2} {b:>9.2} ms   of {}", t.0.len());
        out.insert(what.into(), json!({ "p50": (a * 1000.0).round() / 1000.0, "p95": (b * 1000.0).round() / 1000.0, "times": t.0.len() }));
    };
    let p = scale::project(n);
    let text = p.to_file();
    let some = if n > 5000 { 15 } else { 40 };
    note("open, read and check", Times::of(some, |_| timed(|| drop(Session::read(&text).unwrap()))));
    let mut s = Session::read(&text).unwrap();
    let dir = folder(&format!("measure-{n}"));
    let file = dir.join("large.excalipanel");
    note("save to disk", Times::of(some, |_| timed(|| excalidraw_rs::app::write_file(&file, s.text().as_bytes()).unwrap())));
    let words = ["o", "orders", "billing 12", "asks for mail", "inside search", "nothing like it", "step 3"];
    note("search the model", Times::of(some * 3, |i| timed(|| drop(search::search(s.project(), s.model(), s.graph(), words[i % words.len()], None)))));
    let mut d = Dice::new(7);
    note(
        "rename in the model",
        Times::of(some * 2, |i| {
            let id = format!("o{}", d.below(n));
            let c = vec![patch(Kind::Object, &id, json!({ "name": format!("Renamed {i}") }))];
            timed(|| drop(s.run("Rename", None, c).unwrap()))
        }),
    );
    note("undo", Times::of(some, |_| timed(|| drop(s.undo().unwrap()))));
    note("write a report of it all", Times::of(3, |_| timed(|| assert!(!report::report(s.model(), s.graph(), &Scope::Landscape, true).unwrap().markdown().is_empty()))));
    drop(s);
    // the same after people have worked on it for some years
    let old = scale::with_history(scale::project(n), ENTRIES).to_file();
    println!("{n:>6} {:<32} {:>9.1} {:>9.1} MB", "file, and with a history", text.len() as f64 / 1e6, old.len() as f64 / 1e6);
    note("open, with a history", Times::of(some.min(10), |_| timed(|| drop(Session::read(&old).unwrap()))));
    let mut s = Session::read(&old).unwrap();
    s.author = "Ann".into();
    note("save to disk, with a history", Times::of(some.min(10), |_| timed(|| excalidraw_rs::app::write_file(&file, s.text().as_bytes()).unwrap())));
    note(
        "commit, with a history",
        Times::of(some * 2, |i| {
            let id = format!("o{}", d.below(n));
            let c = vec![patch(Kind::Object, &id, json!({ "name": format!("Renamed {i}") }))];
            timed(|| drop(s.run("Rename", None, c).unwrap()))
        }),
    );
    note("undo, with a history", Times::of(some, |_| timed(|| drop(s.undo().unwrap()))));
    drop((s, old));

    // the app itself, with a file of its own
    std::fs::write(&file, &text).unwrap();
    note(
        "open in the app, to the picture",
        Times::of(some / 3, |_| {
            let mut b = Bare::new();
            let ctx = b.ctx.clone();
            timed(|| {
                b.app.open_path(&ctx, &file);
                b.steps(1);
            })
        }),
    );
    let mut b = Bare::open(p);
    let small = b.model().diagrams.values().find(|d| d.level == Level::App && d.id != "wall").unwrap().id.clone();
    for (name, id) in [("a small diagram", small), ("the wall", "wall".into())] {
        if !b.model().diagrams.contains_key(&id) {
            continue;
        }
        b.app.show_diagram(&id);
        b.settle();
        note(&format!("still, {name}"), Times::of(some * 2, |_| b.step(vec![])));
        // as with two fingers
        let at = Event::PointerMoved(Pos2::new(600.0, 450.0));
        b.step(vec![at]);
        let pan = |b: &mut Bare, i: usize| {
            let far = if (i / 30).is_multiple_of(2) { -24.0 } else { 24.0 };
            b.step(vec![Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(far, far / 2.0), phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Unknown, modifiers: NONE }])
        };
        note(&format!("pan, {name}"), Times::of(some * 4, |i| pan(&mut b, i)));
        b.settle();
        // one of its objects gets another name, and it's drawn
        let on: Vec<Id> = b.model().diagrams[&id].placements.values().map(|p| p.object.clone()).collect();
        note(
            &format!("rename, {name}"),
            Times::of(some, |i| {
                timed(|| {
                    b.app.rename_record(Kind::Object, &on[i % on.len()], &format!("Again {i}"));
                    b.steps(1);
                })
            }),
        );
        let f = b.model().flows.values().find(|f| f.diagram == id).or(b.model().flows.values().next()).unwrap().clone();
        b.app.show_diagram(&f.diagram);
        b.app.play_flow(&f.id, None);
        b.settle();
        let mut t = Times::default();
        for _ in 0..3 {
            for s in flows::all(&f.steps) {
                t.add(timed(|| {
                    b.app.play_flow(&f.id, Some(&s.id));
                    b.steps(1);
                }));
                b.steps(2);
            }
        }
        note(&format!("a step of a flow, {name}"), t);
        b.app.stop_flow(true);
        b.settle();
        // two tags in focus and a status hidden, which is worked out again for each frame
        let facet = |a, v: &str| overlay::Facet::new(a, v);
        b.app.architecture.filters.overlay.focus = [facet(overlay::About::Tag, "tag1"), facet(overlay::About::Tag, "tag2")].into();
        b.app.architecture.filters.overlay.hide = [overlay::Facet::status(Status::Deprecated)].into();
        b.settle();
        note(&format!("still with filters, {name}"), Times::of(some * 2, |_| b.step(vec![])));
        b.app.architecture.filters.overlay.clear();
        b.settle();
    }
    let all: Vec<Id> = b.model().diagrams.keys().cloned().collect();
    note(
        "go to another diagram",
        Times::of(some * 2, |i| {
            timed(|| {
                b.app.show_diagram(&all[i * 7 % all.len()]);
                b.steps(1);
            })
        }),
    );
    for page in Page::ALL {
        b.app.turn_to(*page);
        // what's worked out first, and then a frame of it
        b.steps(4);
        note(&format!("page {}", page.name()), Times::of(some, |_| b.step(vec![])));
    }
    drop(b);
    let mut b = Bare::open(scale::with_history(scale::project(n), ENTRIES));
    b.app.turn_to(Page::History);
    b.steps(4);
    note("page History, with a history", Times::of(some, |_| b.step(vec![])));
    if let Some((now, most)) = memory() {
        println!("{n:>6} {:<32} {now:>9.0} {most:>9.0} MB", "memory");
        out.insert("memory, MB".into(), json!({ "now": now.round(), "most": most.round() }));
    }
    std::fs::remove_dir_all(&dir).unwrap();
    out
}

/// Reports what each thing takes, half of the times and nearly always, and compares it with the last time.
#[test]
#[ignore]
fn measure() {
    if cfg!(debug_assertions) {
        println!("These numbers don't count: add --release");
    }
    let hardware = hardware();
    println!("{hardware}");
    println!("{:>6} {:<32} {:>9} {:>9}", "size", "", "p50", "p95");
    let sizes = std::env::var("EXCALIPANEL_SIZES").unwrap_or("100,1000,10000".into());
    let sizes: Vec<usize> = sizes.split(',').filter_map(|n| n.trim().parse().ok()).collect();
    let now: BTreeMap<String, BTreeMap<String, Value>> = sizes.iter().map(|n| (n.to_string(), measured(*n))).collect();
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/architecture/measurements.json");
    if std::env::var_os("EXCALIPANEL_BASELINE").is_some() {
        let v = json!({ "hardware": hardware, "optimised": !cfg!(debug_assertions), "milliseconds": now });
        std::fs::write(&file, serde_json::to_string_pretty(&v).unwrap() + "\n").unwrap();
        return;
    }
    let Some(old) = std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { return };
    let same = old["hardware"]["processor"] == hardware["processor"] && old["optimised"] == json!(!cfg!(debug_assertions));
    let mut slower = vec![];
    for (n, all) in &now {
        for (what, v) in all {
            let (was, is) = (old["milliseconds"][n][what]["p50"].as_f64(), v["p50"].as_f64());
            // what takes next to nothing varies the most
            if let (Some(was), Some(is)) = (was, is)
                && is > 2.0 * was + 1.0
            {
                slower.push(format!("{n} {what}: {was} ms became {is} ms"));
            }
        }
    }
    println!("\n{}", if slower.is_empty() { "Nothing takes twice as long as before".into() } else { slower.join("\n") });
    assert!(!same || slower.is_empty(), "slower than the baseline, on the same kind of computer");
}
