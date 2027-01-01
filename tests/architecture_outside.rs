//! What runs, dashboards and the web page of a technology in a file of one's own, in the real application, driven with mouse and keyboard, without a window.

mod support;
#[path = "support/scale.rs"]
#[allow(dead_code)]
mod scale;

use egui::accesskit::Role;
use excalidraw_rs::app::Ask;
use excalidraw_rs::architecture::dashboards::{AnySource, Measure, Show, Source};
use excalidraw_rs::architecture::{Environment, ObjectKind, dashboards, runs};
use excalidraw_rs::model::now_ms;
use support::*;

/// The example, on one of its pages.
fn example(page: Page) -> H {
    let mut h = start_in(None, None);
    push(&mut h, "Architecture examples");
    h.run_steps(20);
    push(&mut h, "Online store, to explore");
    h.run_steps(5);
    h.state_mut().turn_to(page);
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

fn choose(h: &mut H, label: &str, search: &str) {
    let r = h.get_by_role_and_label(Role::ComboBox, label).rect();
    click(h, r.center());
    write(h, search);
    press(h, Key::Enter);
    h.run_steps(3);
}

fn row(h: &mut H, begins: &str) {
    let r = h.get_by_label_contains(begins).rect().center();
    click(h, r);
    h.run_steps(3);
}

fn ties(h: &H) -> usize {
    model(h).environments.values().map(|e| e.ties.len()).sum()
}

#[test]
fn what_runs_is_held_against_an_environment() {
    let mut h = example(Page::Environments);
    push(&mut h, "What runs");
    both(&mut h, "900-what-runs");
    let before = ties(&h);
    // what's different is said at the side
    row(&mut h, "Store / Order service: Different");
    assert!(h.query_by_label_contains("2.36.1 runs, and the last release was 2.37.0").is_some());
    shot(&mut h, "901-another-version-runs");
    // by its name, until somebody says so
    row(&mut h, "Store / Storefront: Different");
    assert!(h.query_by_label_contains("by its name").is_some());
    row(&mut h, "Store / Catalogue service: As in the model");
    assert!(h.query_by_label_contains("by its name").is_none(), "somebody said what it is");
    // one that nobody knows: what it is, and back
    row(&mut h, "store/deployment/mail-relay: Only running");
    shot(&mut h, "902-only-running");
    choose(&mut h, "It's", "Order intake");
    assert_eq!(ties(&h), before + 1);
    assert!(h.query_by_label_contains("Warehouse system / Order intake: As in the model").is_some());
    undo(&mut h);
    assert_eq!(ties(&h), before);
    // left out with a reason, which has to be there
    row(&mut h, "store/deployment/mail-relay: Only running");
    h.get_by_role_and_label(Role::TextInput, "Why it isn't in there").focus();
    write(&mut h, "It only passes mail on");
    h.run_steps(2);
    push(&mut h, "Leave out");
    h.run_steps(3);
    assert!(h.query_by_label_contains("mail-relay: Only running").is_none());
    push(&mut h, "Left out: 2");
    row(&mut h, "mail-relay: Left out");
    assert!(h.query_by_label("It only passes mail on").is_some());
    both(&mut h, "903-left-out-with-a-reason");
    push(&mut h, "Look at it again");
    push(&mut h, "Left out: 1");
    assert_eq!(ties(&h), before);
}

#[test]
fn what_was_found_is_taken_over_or_proposed() {
    let mut h = example(Page::Environments);
    push(&mut h, "What runs");
    let n = model(&h).objects.len();
    row(&mut h, "Store / Recommendations: Different");
    assert!(h.query_by_label_contains("no instance of it here").is_some());
    push(&mut h, "Add it");
    h.run_steps(3);
    let m = model(&h);
    let i = m.objects.values().find(|o| o.kind == ObjectKind::Instance && o.name == "Recommendations").unwrap();
    assert_eq!((m.objects.len(), i.count, m.name_of(Kind::Object, i.parent.as_ref().unwrap()).as_str()), (n + 1, Some(2), "Shop cluster"), "where the others of its namespace are");
    undo(&mut h);
    assert_eq!(model(&h).objects.len(), n);
    // something new goes into a proposal, and nothing is changed by that
    row(&mut h, "store/deployment/mail-relay: Only running");
    shot(&mut h, "904-taken-over");
    push(&mut h, "Propose it");
    h.run_steps(4);
    let s = h.state().session().unwrap();
    assert!(matches!(s.showing(), Showing::Draft(_)) && s.current().objects.len() == n);
    assert!(s.model().objects.values().any(|o| o.name == "Mail relay" && o.status == Status::Live));
    shot(&mut h, "905-in-a-proposal");
}

#[test]
fn it_is_looked_at_from_a_file_and_with_kubectl() {
    let mut h = example(Page::Environments);
    push(&mut h, "What runs");
    let looks = |h: &H| h.state().session().unwrap().project().looks.clone();
    let before = looks(&h).len();
    // pasted, with a mistake first
    push(&mut h, "Look…");
    if h.query_by_label("From what kubectl wrote, or manifests").is_some() {
        push(&mut h, "From what kubectl wrote, or manifests");
    }
    h.get_by_role_and_label(Role::MultilineTextInput, "What kubectl wrote").focus();
    write(&mut h, "{\"kind\": ");
    h.run_steps(2);
    push(&mut h, "Look");
    assert!(h.query_by_label_contains("isn't JSON").is_some());
    assert_eq!(looks(&h).len(), before);
    // from a file, whose name is that of the cluster unless somebody says another one
    let dir = folder("runs-file");
    let f = dir.join("munich.json");
    std::fs::write(&f, r#"{"kind":"List","items":[{"kind":"Deployment","metadata":{"name":"storefront","namespace":"store"},"spec":{"replicas":3,"template":{"spec":{"containers":[{"image":"storefront:4.23.0","env":[{"name":"A","value":"hidden"}]}]}}},"status":{"readyReplicas":3}}]}"#).unwrap();
    let ctx = h.ctx.clone();
    h.state_mut().answered_for_tests(&ctx, Ask::Runs, f);
    h.run_steps(3);
    shot(&mut h, "906-looking");
    push(&mut h, "Look");
    h.run_steps(3);
    assert!(h.state().dialog.is_none());
    let l = looks(&h);
    assert_eq!((l.len(), l.last().unwrap().cluster.as_str()), (before + 1, "munich"));
    assert!(!h.state().session().unwrap().project().to_file().contains("hidden"));
    undo(&mut h);
    assert_eq!(looks(&h).len(), before, "it's one step");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let k = dir.join("kubectl");
        let text = "#!/bin/sh\necho \"$@\" >> \"$(dirname \"$0\")/asked\"\ncase \"$1 $2\" in\n'config get-contexts') printf 'home\\nwork\\n' ;;\n'config current-context') echo home ;;\nget*) cat \"$(dirname \"$0\")/munich.json\" ;;\nesac\n";
        std::fs::write(&k, text).unwrap();
        std::fs::set_permissions(&k, std::fs::Permissions::from_mode(0o755)).unwrap();
        h.state_mut().architecture.kubectl = Some(k);
        push(&mut h, "Look…");
        assert!(!dir.join("asked").exists(), "opening it asks nobody");
        push(&mut h, "Which clusters does it know?");
        wait(&mut h, |h| h.query_by_role_and_label(Role::ComboBox, "Cluster (context)").is_some());
        shot(&mut h, "907-with-kubectl");
        push(&mut h, "Look");
        wait(&mut h, |h| h.state().dialog.is_none());
        let asked = std::fs::read_to_string(dir.join("asked")).unwrap();
        assert!(asked.lines().all(|l| l.starts_with("config ") || l.starts_with("get ")) && asked.contains("--context=home --all-namespaces"));
        assert_eq!(looks(&h).last().unwrap().cluster, "home");
    }
}

/// With a `kubectl` that's really there, at `EXCALIPANEL_TEST_KUBECTL`, and its own settings. Its cluster has something running outside of `kube-system`.
#[test]
#[ignore = "needs kubectl and a cluster"]
fn a_real_kubectl_is_asked() {
    let mut h = example(Page::Environments);
    push(&mut h, "What runs");
    h.state_mut().architecture.kubectl = Some(std::env::var_os("EXCALIPANEL_TEST_KUBECTL").unwrap().into());
    push(&mut h, "Look…");
    push(&mut h, "Which clusters does it know?");
    wait(&mut h, |h| h.query_by_role_and_label(Role::ComboBox, "Cluster (context)").is_some());
    push(&mut h, "Look");
    wait(&mut h, |h| h.state().dialog.is_none());
    let l = h.state().session().unwrap().project().looks.last().unwrap().clone();
    assert!(!l.things.is_empty() && l.things.iter().all(|t| !t.namespace.starts_with("kube-")), "{l:?}");
    println!("{}: {}", l.cluster, l.things.iter().map(|t| format!("{} {}", t.key(), t.images.join(" "))).collect::<Vec<_>>().join(", "));
}

fn wait(h: &mut H, f: impl Fn(&H) -> bool) {
    for _ in 0..400 {
        h.run_steps(1);
        if f(h) {
            h.run_steps(3);
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    panic!("it never came");
}

#[test]
fn rings_are_on_deployment_diagrams() {
    let mut h = example(Page::Diagram);
    show(&mut h, "The store, live");
    h.run_steps(5);
    let before = h.state().ed.elements().len();
    push(&mut h, "Show what runs, and how it is");
    h.state_mut().canvas.reset();
    h.run_steps(5);
    assert!(h.query_by_label_contains("Storefront: 4/4 ready").is_some());
    assert!(h.query_by_label_contains("Catalogue service: 1/2 partly ready").is_some());
    assert!(h.query_by_label_contains("Shop cluster: ").is_some(), "and a node says it of all on it");
    both(&mut h, "908-rings-on-a-diagram");
    assert_eq!(h.state().ed.elements().len(), before, "nothing of it is on the diagram");
    push(&mut h, "Show what runs, and how it is");
    assert!(h.query_by_label_contains("4/4 ready").is_none());
}

fn boards(h: &H) -> Vec<excalidraw_rs::architecture::dashboards::Dashboard> {
    h.state().session().unwrap().project().dashboards.clone()
}

#[test]
fn a_dashboard_is_looked_at_and_arranged() {
    let mut h = example(Page::Dashboards);
    both(&mut h, "910-at-a-glance");
    push(&mut h, "How releases go");
    h.run_steps(3);
    both(&mut h, "911-how-releases-go");
    push(&mut h, "As a table");
    h.run_steps(2);
    shot(&mut h, "912-as-a-table");
    push(&mut h, "As a table");
    push(&mut h, "At a glance");
    push(&mut h, "Arrange");
    h.run_steps(2);
    // with the keyboard: to the right, and past the one below it
    let was = boards(&h)[0].clone();
    h.get_by_label("Tile Objects").focus();
    h.run_steps(2);
    press(&mut h, Key::ArrowDown);
    let now = boards(&h)[0].clone();
    assert!(now.tiles[0].y > was.tiles[0].y, "{:?}", now.tiles[0]);
    key(&mut h, Key::ArrowRight, Modifiers::SHIFT);
    assert_eq!(boards(&h)[0].tiles[0].w, was.tiles[0].w + 1);
    shot(&mut h, "913-arranging");
    undo(&mut h);
    undo(&mut h);
    assert_eq!(boards(&h)[0], was);
    // with the mouse: by its middle, and larger by its corner
    let r = h.get_by_label("Tile Broken rules").rect();
    drag(&mut h, r.center(), r.center() + vec2(-r.width() * 2.0, 0.0));
    h.run_steps(3);
    assert_eq!(boards(&h)[0].tiles[2].x, 0);
    let r = h.get_by_label("Tile Broken rules").rect();
    drag(&mut h, r.max - vec2(6.0, 6.0), r.max + vec2(r.width() / 3.0, 0.0));
    h.run_steps(3);
    assert_eq!(boards(&h)[0].tiles[2].w, 4);
    push(&mut h, "Arrange");
    // in a narrow window they're below each other
    h.set_size(vec2(760.0, 900.0));
    h.run_steps(5);
    shot(&mut h, "914-in-a-narrow-window");
}

/// A file that somebody else wrote, with tiles that lie nowhere and far too many of them.
#[test]
fn a_broken_dashboard_can_be_looked_at_and_arranged() {
    let mut p = scale::project(100);
    let tile = |id: String, x: u32, y: u32, w: u32, h: u32| serde_json::json!({ "id": id, "source": { "kind": "own", "measure": "objects" }, "x": x, "y": y, "w": w, "h": h });
    let all: Vec<_> = [tile("far".into(), u32::MAX, u32::MAX, u32::MAX, u32::MAX), tile("edge".into(), 11, 0, 9, 1)].into_iter().chain((0..3000).map(|i| tile(format!("t{i}"), 0, 0, 12, 12))).collect();
    p.dashboards = vec![serde_json::from_value(serde_json::json!({ "id": "d", "name": "Broken", "tiles": all })).unwrap()];
    let f = folder("outside-broken").join("broken.excalipanel");
    std::fs::write(&f, p.to_file()).unwrap();
    let mut h = start_in(None, Some(f));
    h.run_steps(5);
    h.state_mut().turn_to(Page::Dashboards);
    h.run_steps(3);
    push(&mut h, "Arrange");
    h.run_steps(2);
    assert_eq!(h.state_mut().dashboards().unwrap()[0].tiles.len(), dashboards::MOST_TILES);
    let r = h.query_all_by_label("Tile Objects").next().unwrap().rect();
    drag(&mut h, r.center_top() + vec2(0.0, 60.0), r.center_top() + vec2(90.0, 200.0));
    h.query_all_by_label("Tile Objects").next().unwrap().focus();
    h.run_steps(2);
    key(&mut h, Key::ArrowUp, Modifiers::SHIFT);
    h.run_steps(3);
    assert_eq!(h.state().session().unwrap().project().dashboards[0].tiles.len(), dashboards::MOST_TILES, "it's in order once somebody changed it");
}

#[test]
fn tiles_are_added_and_changed() {
    let mut h = example(Page::Dashboards);
    let n = boards(&h)[0].tiles.len();
    push(&mut h, "Add a tile…");
    choose_what(&mut h, "Connections");
    choose_word(&mut h, "Shown as", "A list");
    shot(&mut h, "915-a-new-tile");
    push(&mut h, "Save");
    let t = boards(&h)[0].tiles.last().unwrap().clone();
    assert!(boards(&h)[0].tiles.len() == n + 1 && t.show == Show::List && matches!(t.source, AnySource::Known(Source::Own { measure: Measure::Connections, .. })));
    // one from outside: a mistake is said where it is, and nobody is asked by adding it
    push(&mut h, "Add a tile…");
    choose_what(&mut h, "Prometheus");
    retype(&mut h, "Address, such as https://prometheus.example.com", "prometheus.example.com");
    h.get_by_role_and_label(Role::MultilineTextInput, "Query (PromQL)").focus();
    write(&mut h, "sum(up)");
    push(&mut h, "Save");
    assert!(h.query_by_label_contains("begins with https://").is_some());
    retype(&mut h, "Address, such as https://prometheus.example.com", "https://prometheus.example.com");
    both(&mut h, "916-a-tile-from-prometheus");
    push(&mut h, "Save");
    h.run_steps(3);
    assert!(h.state().dialog.is_none());
    assert!(h.state().architecture.dashboards.answers.is_empty());
    push(&mut h, "Ask other programs…");
    assert!(h.query_by_label("https://prometheus.example.com").is_some(), "it's told who's asked");
    shot(&mut h, "917-who-is-asked");
    press(&mut h, Key::Escape);
    // a new dashboard begins empty, and its name is asked for
    push(&mut h, "New dashboard");
    write(&mut h, " of ours");
    press(&mut h, Key::Enter);
    assert_eq!(boards(&h).last().unwrap().name, "Overview of ours");
    assert!(h.query_by_label_contains("nothing on it yet").is_some());
}

fn choose_what(h: &mut H, word: &str) {
    choose(h, "What it tells about", word);
}

fn choose_word(h: &mut H, label: &str, word: &str) {
    let r = h.get_by_role_and_label(Role::ComboBox, label).rect();
    click(h, r.center());
    h.run_steps(3);
    push(h, word);
    h.run_steps(3);
}

/// Another program that answers as Prometheus does by its documentation, and as any other.
fn programs() -> String {
    use std::io::{Read, Write};
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let at = format!("http://{}", l.local_addr().unwrap());
    std::thread::spawn(move || {
        for s in l.incoming() {
            let (mut s, mut b, mut n) = (s.unwrap(), [0u8; 8192], 0);
            while !b[..n].windows(4).any(|w| w == b"\r\n\r\n") {
                n += s.read(&mut b[n..]).unwrap();
            }
            let text = String::from_utf8_lossy(&b[..n]).into_owned();
            let path = text.split(' ').nth(1).unwrap_or_default();
            let body = if path.starts_with("/api/v1/query_range") {
                let from: i64 = path.split("start=").nth(1).unwrap().split('&').next().unwrap().parse().unwrap();
                let all: Vec<String> = (0..120).map(|i| format!("[{},\"{}\"]", from + i * 720, 40.0 + 18.0 * (i as f64 / 9.0).sin() + (i % 7) as f64)).collect();
                format!(r#"{{"status":"success","data":{{"resultType":"matrix","result":[{{"metric":{{}},"values":[{}]}}]}}}}"#, all.join(","))
            } else if path.starts_with("/api/v1/query") {
                r#"{"status":"success","data":{"resultType":"vector","result":[{"metric":{"job":"storefront"},"value":[1790000000,"0.42"]}]}}"#.into()
            } else if path == "/status" {
                r#"{"checks":[{"name":"Shop","status":"up"},{"name":"Mail","status":"down"}]}"#.into()
            } else {
                "{}".into()
            };
            write!(s, "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len()).unwrap();
        }
    });
    at
}

#[test]
fn other_programs_are_asked_once_somebody_says_so() {
    let mut h = example(Page::Dashboards);
    let at = programs();
    let tile = |id: &str, source: serde_json::Value, show: &str, x: u32, y: u32, w: u32, h: u32, title: &str, unit: &str| serde_json::json!({ "id": id, "title": title, "source": source, "show": show, "x": x, "y": y, "w": w, "h": h, "unit": unit });
    let p = |q: &str| serde_json::json!({ "kind": "prometheus", "address": at, "query": q, "hours": 24 });
    let d = serde_json::json!({ "id": "outside", "name": "From outside", "order": 5.0, "tiles": [
        tile("a", p("sum(rate(http_requests_total[5m]))"), "line", 0, 0, 8, 4, "Requests at the storefront", "per second"), tile("b", p("x"), "number", 8, 0, 4, 2, "Half of all answers take less than", "s"),
        tile("c", serde_json::json!({ "kind": "json", "address": format!("{at}/status"), "path": "checks" }), "list", 0, 4, 6, 3, "What's up", ""),
        tile("d", serde_json::json!({ "kind": "json", "address": format!("{at}/status"), "path": "data.errors" }), "number", 8, 2, 4, 2, "A wrong path", ""),
    ] });
    h.state_mut().session_mut().unwrap().put_dashboard("Add", serde_json::from_value(d).unwrap()).unwrap();
    h.run_steps(3);
    push(&mut h, "From outside");
    h.run_steps(3);
    assert!(h.query_all_by_label_contains("It wasn't asked yet").count() > 0, "nobody was asked by looking at it");
    push(&mut h, "Ask other programs…");
    push(&mut h, "Ask them");
    wait(&mut h, |h| h.query_by_label_contains("0.42 s").is_some());
    assert!(h.query_by_label_contains("nothing at data.errors").is_some());
    both(&mut h, "918-from-outside");
    // none of it is in the file
    assert!(!h.state().session().unwrap().project().to_file().contains("0.42"));
}

/// 10,000 objects, and 5000 things that run. It's worked out once, and then only drawn.
#[test]
fn much_of_it_is_shown_at_once() {
    let mut p = scale::project(10_000);
    let live = Environment { id: "live".into(), name: "Live".into(), ..Default::default() };
    p.model.environments.insert("live".into(), live.into());
    let apps: Vec<String> = p.model.objects.values().filter(|o| o.kind == ObjectKind::App).map(|o| o.name.clone()).collect();
    let things = (0..runs::MOST_THINGS).map(|i| serde_json::json!({ "kind": "deployment", "namespace": format!("n{}", i % 50), "name": runs_name(apps.get(i % (apps.len() + 99)), i), "images": ["a:1"], "wanted": 2, "ready": i % 3 }));
    p.looks = vec![serde_json::from_value(serde_json::json!({ "id": "l", "environment": "live", "cluster": "home", "time": now_ms(), "things": things.collect::<Vec<_>>() })).unwrap()];
    let mut n = 0;
    p.dashboards = vec![dashboards::example(&p.model, "All", false, true, false, &mut || { n += 1; format!("t{n}") })];
    let f = folder("outside-much").join("much.excalipanel");
    std::fs::write(&f, p.to_file()).unwrap();
    let mut h = start_in(None, Some(f));
    h.run_steps(5);
    for (what, page) in [("dashboard", Page::Dashboards), ("what runs", Page::Environments)] {
        h.state_mut().architecture.runs.on = true;
        let t = std::time::Instant::now();
        h.state_mut().turn_to(page);
        h.run_steps(1);
        let first = t.elapsed();
        let t = std::time::Instant::now();
        h.run_steps(60);
        let more = t.elapsed();
        println!("{what}: {first:?}, and 60 frames after that {more:?}");
        assert!(more.as_millis() < 9000, "nothing is worked out in every frame: {more:?}");
    }
}

fn runs_name(app: Option<&String>, i: usize) -> String {
    app.map_or_else(|| format!("other-{i}"), |a| a.to_lowercase().replace(' ', "-"))
}
