//! What a review of the interfaces for other programs found: webhooks, imports, exports, pictures, the program for builds and the clients.
//! Each test says what should be, and fails for as long as it isn't so.

mod support;
use excalidraw_rs::architecture::*;
use excalipanel_service::v1::jobs;
use image::ImageEncoder;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::process::Command as Run;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use support::receiver::*;
use support::*;

const SYNC: &str = env!("CARGO_BIN_EXE_excalipanel-sync");

struct Place {
    s: Server,
    ann: User,
    o: Id,
    l: Id,
    /// For admins.
    k: Program,
    r: Receiver,
}

fn checkout(u: &User, o: &str) -> Id {
    u.publish(o, &Project::parse(include_str!("../../assets/architecture/checkout.excalipanel")).unwrap())
}

fn place(name: &str) -> Place {
    let (r, book) = (Receiver::start(), Arc::new(Book::default()));
    let s = Server::with(folder(name), |c| {
        sending(c, &[&r.origin], &book);
        c.limits = excalipanel_service::keys::Limits::parse("read=100000,write=100000,import=1000,export=1000").unwrap();
    });
    let ann = s.user("Ann");
    let o = ann.organization("Acme");
    let l = checkout(&ann, &o);
    let k = ann.program(&o, "Sync", "admin", &[]);
    Place { s, ann, o, l, k, r }
}

fn send(k: &Program, path: &str, text: &str) -> Answer {
    http("POST", &format!("{}/api/v1{path}", k.address), &[("authorization", &format!("Bearer {}", k.key))], Some(("text/plain", text.as_bytes())))
}

/// A file as it is, if it comes in time.
fn file(k: &Program, path: &str, patience: Duration) -> Result<Vec<u8>, String> {
    let r = ureq::get(format!("{}/api/v1{path}", k.address)).config().timeout_global(Some(patience)).build().header("authorization", format!("Bearer {}", k.key)).call();
    r.and_then(|mut a| a.body_mut().read_to_vec()).map_err(|e| e.to_string())
}

const LONG: Duration = Duration::from_secs(60);

impl Place {
    fn at(&self, rest: &str) -> String {
        format!("/landscapes/{}{rest}", self.l)
    }
    #[track_caller]
    fn ended(&self, begun: Answer) -> Value {
        assert_eq!(begun.status, 202, "{}", begun.text);
        let start = Instant::now();
        loop {
            let v = self.k.get(&self.at(&format!("/jobs/{}", begun.json["id"].as_str().unwrap()))).ok();
            if ["done", "failed"].contains(&v["state"].as_str().unwrap()) {
                return v;
            }
            assert!(start.elapsed() < LONG, "it never ended: {v}");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    fn import(&self, text: &str) -> Value {
        self.ended(send(&self.k, &self.at("/imports"), text))
    }
    /// Asks as a program does that may have to ask again.
    fn once(&self, path: &str, body: &Value, key: &str) -> Answer {
        self.k.with("POST", path, Some(body.clone()), &[("idempotency-key", key)])
    }
    /// As if the server had gone down after something was done, and before its answer was kept.
    fn forget_answers(&self) {
        assert!(self.s.s.store.db().execute("DELETE FROM answers", []).unwrap() > 0);
    }
    fn hook(&self, events: &[&str]) -> Value {
        json!({ "name": "Catalog", "url": self.r.at("/"), "events": events })
    }
    /// A diagram with something drawn on it.
    fn drawn(&self, k: &Program, l: &str, id: &str, element: Value) {
        k.send("POST", &format!("/landscapes/{l}/diagrams"), Some(json!({ "id": id, "name": id, "scope": "shop", "content": { "drawing": { "it": element } } }))).ok();
    }
}

fn model(objects: &str) -> String {
    format!("format: excalipanel-model\nversion: 1\ndomains: [{{ id: c, name: Commerce }}]\nobjects:\n{objects}")
}

/// Only one at a time looks at how much memory this process takes.
fn alone() -> MutexGuard<'static, ()> {
    static M: Mutex<()> = Mutex::new(());
    M.lock().unwrap_or_else(|e| e.into_inner())
}

/// How many MB more than before this process had at most while something was done. Others that run at the same time count too, but take
/// far less than what's looked for here.
fn most_memory(f: impl FnOnce()) -> u64 {
    let mb = |k: &str| {
        let all = std::fs::read_to_string("/proc/self/status").unwrap();
        all.lines().find(|l| l.starts_with(k)).unwrap().split_whitespace().nth(1).unwrap().parse::<u64>().unwrap() / 1024
    };
    std::fs::write("/proc/self/clear_refs", "5").unwrap();
    let before = mb("VmRSS");
    f();
    mb("VmHWM").saturating_sub(before)
}

fn put_image(u: &User, l: &str, id: &str, b: &[u8]) {
    let a = http("PUT", &format!("{}/api/landscapes/{l}/images/{id}", u.address), &[("authorization", &format!("Bearer {}", u.token))], Some(("image/png", b)));
    assert!(a.status < 300, "{}", a.text);
}

fn image(id: &str) -> Value {
    json!({ "type": "image", "fileId": id, "status": "saved", "x": 0, "y": 0, "width": 100, "height": 100, "seed": 1, "version": 1, "versionNonce": 1, "updated": 1 })
}

// ------------------------------------------------------------------- memory and time

/// The path of each value is kept with all that it's below, so a long name is there once for each thing in it: 300 KB take 600 MB, and
/// 8 MB would take terabytes. A key that only reads is enough.
#[test]
#[cfg(target_os = "linux")]
fn a_small_file_takes_no_large_memory() {
    let _one = alone();
    let p = place("r4b-yaml");
    let reads = p.ann.program(&p.o, "Reads", "read", &[&p.l]);
    let text = format!("? {}\n: [{}]\n", "k".repeat(300_000), vec!["a"; 2000].join(","));
    let mb = most_memory(|| assert_eq!(send(&reads, &p.at("/imports/check"), &text).json["fine"], false));
    assert!(mb < 200, "a file of {} KB took {mb} MB", text.len() >> 10);
}

/// Each thing in a chain is looked for from the beginning, and each technology is compared with all others. Four times as many take 11 times as
/// long or more, and with the 20,000 that a file can have it's minutes. A key that only reads is enough, and only 12 requests are
/// done at once for all organizations.
#[test]
fn a_file_takes_as_long_as_its_size_says() {
    let _one = alone();
    let empty = Project::empty("Empty", "Main").model;
    let chain = |n: usize| model(&(0..n).map(|i| format!("  - {{ id: o{i}, name: O{i}, type: component, domain: c{} }}\n", if i > 0 { format!(", parent: o{}", i - 1) } else { String::new() })).collect::<String>());
    let names = |n: usize| format!("format: excalipanel-model\nversion: 1\ntechnologies:\n{}", (0..n).map(|i| format!("  - {{ id: t{i}, name: Technology {i} }}\n")).collect::<String>());
    let took = |m: &Model, text: &str| {
        let start = Instant::now();
        jobs::look(m, "", text, false, 0);
        start.elapsed().as_secs_f64()
    };
    let known = |n: usize| {
        let commands = jobs::look(&empty, "", &names(n), false, 0).1;
        took(&tried(&empty, &commands, 0).unwrap(), &names(n))
    };
    let more = [took(&empty, &chain(3200)) / took(&empty, &chain(800)), known(3200) / known(800)];
    assert!(more.iter().all(|m| *m < 8.0), "four times as large takes so many times as long: {more:.1?}");
}

/// A sketched area gets a line every few dots, however large it is. Two of these, and nobody on the server gets a picture any more, or an
/// export of a flow: also not in other organizations.
#[test]
fn one_huge_shape_does_not_stop_everybody() {
    let p = place("r4b-huge");
    let bob = p.s.user("Bob");
    let other = bob.organization("Other");
    let (theirs, k) = (checkout(&bob, &other), bob.program(&other, "Theirs", "read", &[]));
    p.drawn(&p.k, &p.l, "huge", json!({ "type": "rectangle", "fillStyle": "hachure", "backgroundColor": "#ff0000", "x": 0, "y": 0, "width": 2e6, "height": 2e6 }));
    for dark in ["true", "false"] {
        let (k, at) = (p.k.clone(), p.at(&format!("/diagrams/huge/thumbnail?dark={dark}")));
        std::thread::spawn(move || file(&k, &at, LONG));
    }
    std::thread::sleep(Duration::from_millis(500));
    let start = Instant::now();
    let a = file(&k, &format!("/landscapes/{theirs}/diagrams/business/thumbnail"), Duration::from_secs(10));
    assert!(a.is_ok(), "somebody else waited for {:?}: {a:?}", start.elapsed());
}

/// 136 KB that become 144 million dots, each with 4 bytes. With 20 MB, the most that an image can have, it's a hundred times as much.
#[test]
#[cfg(target_os = "linux")]
fn a_small_image_takes_no_large_memory() {
    let _one = alone();
    let p = place("r4b-bomb");
    let mut b = vec![];
    let made = image::codecs::png::PngEncoder::new_with_quality(&mut b, image::codecs::png::CompressionType::Best, image::codecs::png::FilterType::NoFilter);
    made.write_image(&vec![0u8; 12_000 * 12_000], 12_000, 12_000, image::ExtendedColorType::L8).unwrap();
    put_image(&p.ann, &p.l, "large", &b);
    p.drawn(&p.k, &p.l, "pic", image("large"));
    let mb = most_memory(|| drop(file(&p.k, &p.at("/diagrams/pic/thumbnail"), LONG)));
    assert!(mb < 200, "an image of {} KB took {mb} MB", b.len() >> 10);
}

// ------------------------------------------------------------------------- pictures

/// Whoever sends an image says what its id is, so the same id can be another image elsewhere. Small pictures are kept for all
/// organizations together, and only told apart by the id.
#[test]
fn nobody_gets_a_picture_of_another_organization() {
    let p = place("r4b-image");
    let bob = p.s.user("Bob");
    let other = bob.organization("Other");
    let (theirs, k) = (checkout(&bob, &other), bob.program(&other, "Theirs", "write", &[]));
    let png = |r: u8, b: u8| {
        let mut p = tiny_skia::Pixmap::new(100, 100).unwrap();
        p.fill(tiny_skia::Color::from_rgba8(r, 0, b, 255));
        p.encode_png().unwrap()
    };
    put_image(&p.ann, &p.l, "logo", &png(255, 0));
    put_image(&bob, &theirs, "logo", &png(0, 255));
    p.drawn(&p.k, &p.l, "pic", image("logo"));
    p.drawn(&k, &theirs, "pic", image("logo"));
    let color = |k: &Program, l: &str| {
        let p = tiny_skia::Pixmap::decode_png(&file(k, &format!("/landscapes/{l}/diagrams/pic/thumbnail"), LONG).unwrap()).unwrap();
        let c = p.pixel(p.width() / 2, p.height() / 2).unwrap();
        (c.red(), c.blue())
    };
    assert_eq!(color(&p.k, &p.l), (255, 0));
    assert_eq!(color(&k, &theirs), (0, 255), "Bob got the image of Ann");
}

// -------------------------------------------------------------------------- content

/// "If any part of it can't be done, nothing is", and "nothing of others is lost".
#[test]
fn a_stale_patch_says_which_lines_it_loses() {
    let p = place("r4b-lines");
    let on = p.at("/diagrams/business/content");
    let since = |body: Value, seen: &str| p.k.with("PATCH", &on, Some(body), &[("expected-revision", seen)]);
    let now = || p.k.get(&on).header("revision").unwrap().to_string();
    // somebody draws a line to the bank, and whoever hasn't seen it takes the bank off
    p.k.send("PATCH", &on, Some(json!({ "edges": { "business-pays": null } }))).ok();
    let seen = now();
    p.k.send("PATCH", &on, Some(json!({ "edges": { "theirs": { "connection": "pays", "route": "straight" } } }))).ok();
    let a = since(json!({ "placements": { "business-bank": null } }), &seen);
    let first = (a.status, p.k.get(&on).ok()["edges"]["theirs"].is_object());
    // the other way around: the bank is off, and whoever hasn't seen that draws the line
    let p2 = place("r4b-lines-2");
    let on = p2.at("/diagrams/business/content");
    p2.k.send("PATCH", &on, Some(json!({ "edges": { "business-pays": null } }))).ok();
    let seen = p2.k.get(&on).header("revision").unwrap().to_string();
    p2.k.send("PATCH", &on, Some(json!({ "placements": { "business-bank": null } }))).ok();
    let b = p2.k.with("PATCH", &on, Some(json!({ "edges": { "mine": { "connection": "pays" } } })), &[("expected-revision", &seen)]);
    let second = (b.status, b.json["edges"]["mine"].is_object());
    assert_eq!((first, second), ((409, true), (409, false)), "the first lost the line of somebody else, and the second says that all went well");
}

/// Two move different things in the same group. "Both stay", and the frame "fits what's in it afterwards": it's worked out by what each of them had
/// seen, so the two frames are taken for a change of the same, or make one that fits nothing.
#[test]
fn two_can_move_different_things_in_a_group() {
    let p = place("r4b-frames");
    p.k.send("POST", &p.at("/objects"), Some(json!({ "id": "grp", "name": "Group", "kind": "group", "parent": "r-commerce" }))).ok();
    for o in ["shop", "mail"] {
        p.k.send("PATCH", &p.at(&format!("/objects/{o}")), Some(json!({ "groups": ["grp"] }))).ok();
    }
    let mut wrong = vec![];
    for (n, by) in [300.0, 500.0].into_iter().enumerate() {
        let on = p.at(&format!("/diagrams/d{n}/content"));
        p.k.send("POST", &p.at("/diagrams"), Some(json!({ "id": format!("d{n}"), "name": format!("D{n}"), "scope": "commerce", "content": { "place": ["grp", "shop", "mail"] } }))).ok();
        let seen = p.k.get(&on);
        let of = |v: &Value, o: &str| v["placements"].as_object().unwrap().values().find(|x| x["object"] == o).cloned().unwrap();
        let moved = |o: &str, by: f64| {
            let q = of(&seen.json, o);
            json!({ "placements": { q["id"].as_str().unwrap(): { "x": q["x"].as_f64().unwrap() + by } } })
        };
        p.k.send("PATCH", &on, Some(moved("shop", -500.0))).ok();
        let a = p.k.with("PATCH", &on, Some(moved("mail", by)), &[("expected-revision", seen.header("revision").unwrap())]);
        if a.status != 200 {
            wrong.push(format!("the shop goes by -500 and the mail by {by}: {}", a.json["both"][0]["field"]));
            continue;
        }
        let end = |o: &str| of(&a.json, o)["x"].as_f64().unwrap() + of(&a.json, o)["width"].as_f64().unwrap();
        if end("mail") > end("grp") {
            wrong.push(format!("the shop goes by -500 and the mail by {by}: the frame ends at {}, and the mail in it at {}", end("grp"), end("mail")));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// An object can be on a diagram once. Two places without `x` and `y` for the same one are taken for one, and nobody hears of it.
#[test]
fn two_places_for_one_object_are_refused() {
    let p = place("r4b-twice");
    let two = |x: Value| json!({ "id": format!("n{}", x["x"].is_null()), "name": format!("N {}", x["x"].is_null()), "scope": "shop", "content": { "placements": { "a": x, "b": x } } });
    assert_eq!(p.k.send("POST", &p.at("/diagrams"), Some(two(json!({ "object": "web", "x": 0, "y": 0 })))).status, 422);
    let a = p.k.send("POST", &p.at("/diagrams"), Some(two(json!({ "object": "web" }))));
    assert_eq!(a.status, 422, "{}", a.text);
}

// ------------------------------------------------------------------------- importing

/// Private things are left out of an export if nothing is said, and it "can be imported again". Then what stands in their place is
/// taken for what somebody wrote.
#[test]
fn an_export_that_comes_back_changes_nothing() {
    let p = place("r4b-back");
    let text = "Ask ann@example.com, or look into /srv/shop/README.md";
    p.k.send("PATCH", &p.at("/objects/shop"), Some(json!({ "description": text }))).ok();
    let j = p.ended(p.k.send("POST", &p.at("/exports"), Some(json!({ "format": "yaml" }))));
    let b = String::from_utf8(file(&p.k, &p.at(&format!("/jobs/{}/result", j["id"].as_str().unwrap())), LONG).unwrap()).unwrap();
    p.import(&b);
    assert_eq!(p.ann.open(&p.l).p.model.objects["shop"].description, text);
}

/// The first time both are new. The second time both are taken for the first one.
#[test]
fn the_same_file_is_fine_twice_or_not_at_all() {
    let p = place("r4b-handles");
    let t = model("  - { id: x, name: First, type: system, domain: c }\n  - { id: y, name: Second, type: system, domain: c, externalId: x }\n");
    let a = p.import(&t);
    let b = send(&p.k, &p.at("/imports/check"), &t).ok();
    assert!(a["state"] == "failed" || b["nothing"] == true, "{b}");
}

/// The server goes down between an import and noting that it's done, and the key is revoked before it's back.
#[test]
fn an_import_that_was_made_is_not_said_to_have_failed() {
    let mut p = place("r4b-ended");
    let short = p.ann.program(&p.o, "Short", "admin", &[]);
    let j = p.ended(send(&short, &p.at("/imports"), &model("  - { id: x, name: First, type: system, domain: c }\n")));
    assert_eq!((j["state"].as_str(), p.s.s.store.seq(&p.l).unwrap()), (Some("done"), 1));
    p.s.s.store.db().execute("UPDATE jobs SET state = 'running', ended = NULL, tries = 1", []).unwrap();
    assert_eq!(p.ann.send("DELETE", &format!("/organizations/{}/keys/{}", p.o, short.id), None).status, 204);
    let data = p.s.data.clone();
    p.s.go_on_with(data);
    {
        let _in = runtime().enter();
        jobs::go_on(&p.s.s);
    }
    let j = p.ended(Answer { status: 202, json: j, text: String::new(), headers: vec![] });
    // "Nothing was changed" is what `failed` means
    assert_eq!(j["state"], "done", "{j}");
}

// -------------------------------------------------------------------------- webhooks

/// With 1,000 events waiting the rest waits as changes, and these are told by what the webhook is set to by then: what it was to be told of is
/// lost, without a trace in the history, and it's told what was changed before it was to know.
#[test]
fn what_waits_is_told_the_way_it_was_set_then() {
    let p = place("r4b-behind");
    let h = p.k.send("POST", "/webhooks", Some(p.hook(&["object"]))).ok();
    let put = |from: usize, to: usize| {
        let all = (from..to).map(|n| Command::Put { record: Record::Object(Object { id: format!("o{n}"), name: format!("O{n}"), kind: ObjectKind::System, parent: Some("r-commerce".into()), domain: "commerce".into(), ..Default::default() }.into()) });
        p.ann.open(&p.l).does(all.collect()).ok();
    };
    put(0, 1100);
    p.s.s.gather_events().unwrap();
    p.ann.open(&p.l).does(rename("shop", "Shop 2")).ok();
    p.ann.open(&p.l).does(vec![patch(Kind::Connection, "buys", json!({ "name": "Before" }))]).ok();
    // from now on also of connections, and of nothing else that's new about objects
    p.k.send("PATCH", &format!("/webhooks/{}", h["id"].as_str().unwrap()), Some(json!({ "events": ["object.created", "connection"] }))).ok();
    while p.s.send_events() > 0 {}
    let got = p.r.take();
    let told = |id: &str| got.iter().any(|g| g.json["data"]["id"] == id);
    let kept = p.k.get("/webhook-events?type=object.changed").ok()["items"].as_array().unwrap().len();
    assert!(!told("buys") && (told("shop") || kept == 1), "told of the connection from before: {}, of the shop: {}, and in the history: {kept}", told("buys"), told("shop"));
}

/// "Asking twice": it's done once, and the answer is the same but for the secret.
#[test]
fn a_webhook_can_be_asked_for_again() {
    let p = place("r4b-again");
    let a = p.once("/webhooks", &p.hook(&["object"]), "one").ok();
    p.forget_answers();
    let b = p.once("/webhooks", &p.hook(&["object"]), "one");
    assert_eq!((b.status, &b.json["id"]), (201, &a["id"]), "{}", b.text);
}

/// The first time nobody heard of the new secret, or the second time. The one that's in use has to go on for as long as it was said.
#[test]
fn a_secret_that_is_changed_again_goes_on() {
    let p = place("r4b-secret");
    let h = p.once("/webhooks", &p.hook(&["object"]), "one").ok();
    let at = format!("/webhooks/{}/secret", h["id"].as_str().unwrap());
    p.once(&at, &json!({ "hours": 24 }), "two").ok();
    p.forget_answers();
    p.once(&at, &json!({ "hours": 24 }), "two").ok();
    p.ann.open(&p.l).does(rename("shop", "Shop 2")).ok();
    p.s.send_events();
    assert!(p.r.take()[0].is_signed_with(h["secret"].as_str().unwrap()), "whoever has the secret from before can't check it");
}

// ------------------------------------------------------------------ the program for builds

/// "In nothing that's written, even if a file or the server has it."
#[test]
fn half_a_key_is_not_written_either() {
    let p = place("r4b-cut");
    let f = p.s.data.join("a.yaml");
    std::fs::write(&f, model(&format!("  - {{ id: x, name: X, type: system, domain: c, tags: [\"{}{}\"] }}\n", "x".repeat(88), p.k.key))).unwrap();
    let o = Run::new(SYNC).arg("check").arg(&f).env("EXCALIPANEL_KEY", &p.k.key).output().unwrap();
    let said = String::from_utf8(o.stderr).unwrap();
    let most = (0..=p.k.key.len()).rev().find(|n| said.contains(&p.k.key[..*n])).unwrap();
    assert!(most < 12, "{most} of the {} letters of the key are in it", p.k.key.len());
}

// --------------------------------------------------------------- clients and examples

fn run(what: &str, args: &[&str], dir: &str, env: &[(&str, &str)]) -> (bool, String) {
    let o = Run::new(what).args(args).current_dir(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(dir)).envs(env.iter().copied()).env("NO_PROXY", "127.0.0.1").output().unwrap();
    (o.status.success(), format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
}

/// The server is still at it when the client runs out of patience and asks again. It's told "conflict", which it takes for a no, though it's
/// done a moment later. Whoever then tries again by themselves has it twice.
#[test]
#[ignore = "needs node, and packages from npm"]
fn a_client_that_asks_again_waits_for_what_is_being_done() {
    let dir = "clients/typescript";
    assert!(run("npm", &["ci", "--no-audit", "--no-fund"], dir, &[]).0 && run("npx", &["tsc"], dir, &[]).0);
    let p = place("r4b-client");
    let (s, l) = (p.s.s.clone(), p.l.clone());
    // somebody else does something with the landscape that takes a while
    let busy = std::thread::spawn(move || s.hub.look(&l, |_| std::thread::sleep(Duration::from_secs(4))).unwrap());
    std::thread::sleep(Duration::from_millis(200));
    let script = "import { Excalipanel } from './dist/index.js';
        const api = new Excalipanel({ address: process.env.AT, key: process.env.KEY, patience: 1000, tries: 5 });
        await api.objects.create({ landscape: process.env.OF }, { name: 'Stock', kind: 'system' }).then(o => console.log('made', o.name), e => console.log(e.name, e.message));";
    let said = run("node", &["--input-type=module", "-e", script], dir, &[("AT", &p.s.address), ("KEY", &p.k.key), ("OF", &p.l)]).1;
    busy.join().unwrap();
    std::thread::sleep(Duration::from_millis(500));
    let there = p.ann.open(&p.l).p.model.objects.values().any(|o| o.name == "Stock");
    assert!(there && said.contains("made Stock"), "it's there: {there}, and the client says: {said}");
}

/// The patience of the Java client ends with the head of an answer. If the rest doesn't come, it waits for good.
#[test]
#[ignore = "needs a JDK and Maven, and packages from Maven Central"]
fn the_java_client_gives_up_on_half_an_answer() {
    let (dir, at) = ("clients/java", folder("r4b-java"));
    let (fine, said) = run("mvn", &["-q", "-B", "package", "dependency:copy-dependencies"], dir, &[]);
    assert!(fine, "{said}");
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port().to_string();
    std::thread::spawn(move || {
        use std::io::{Read, Write};
        let mut open = vec![];
        for mut c in l.incoming().map_while(Result::ok) {
            let _ = c.read(&mut [0; 4096]);
            let _ = c.write_all(b"HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 100\r\n\r\n{\"items\":");
            open.push(c);
        }
    });
    let main = at.join("Half.java");
    std::fs::write(&main, r#"
        import io.github.nikhil024.excalipanel.Excalipanel;
        public class Half {
            public static void main(String[] a) throws Exception {
                var api = new Excalipanel("http://127.0.0.1:" + a[0], "exk_x", java.net.http.HttpClient.newHttpClient(), 1, java.time.Duration.ofSeconds(1));
                var t = new Thread(() -> { try { api.landscapes.list(); } catch (RuntimeException e) { System.out.println("gave up"); } });
                t.start();
                t.join(10_000);
                System.out.println(t.isAlive() ? "still waiting" : "ended");
                System.exit(0);
            }
        }"#).unwrap();
    let said = run("java", &["-cp", "target/classes:target/dependency/*", main.to_str().unwrap(), &port], dir, &[]).1;
    assert!(said.contains("gave up") && said.contains("ended"), "{said}");
}

/// "`make` and `read` refuse a file that still has a password in an address." Redis has passwords without a name before them.
#[test]
#[ignore = "needs Python"]
fn an_assessment_has_no_passwords() {
    let mut v: Value = serde_json::from_str(include_str!("../examples/assessment/landscape.json")).unwrap();
    v["objects"][1]["name"] = json!("redis://:hunter2@cache:6379");
    let f = folder("r4b-assessment").join("in.json");
    std::fs::write(&f, v.to_string()).unwrap();
    let (fine, said) = run("python3", &["-B", "assessment.py", "make", f.to_str().unwrap()], "examples/assessment", &[]);
    assert!(!fine && !said.contains("hunter2"), "{}", said.lines().filter(|l| l.contains("hunter2")).collect::<String>());
}
