//! What somebody found who tried to break running a server without having written that: keys, going back, plans, names and all else of E04 to E09.

mod support;
use excalipanel_service::config::Config;
use excalipanel_service::crypt::{self, InFile, KeyService};
use excalipanel_service::plans::{Offer, Till};
use excalipanel_service::{Service, backups, jobs, place};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command as Run;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use support::bao::*;
use support::company::*;
use support::*;

fn key() -> (PathBuf, Arc<dyn KeyService>) {
    let f = folder("a-stick").join("k");
    crypt::new_key_file(&f).unwrap();
    (f.clone(), Arc::new(InFile(f)))
}

fn at(data: &Path, by: Option<&Arc<dyn KeyService>>) -> Config {
    Config { key: by.cloned(), ..Config::at(data.to_path_buf(), "http://localhost:1") }
}

fn begun(data: &Path, by: Option<&Arc<dyn KeyService>>) -> Result<Arc<Service>, String> {
    Service::open(at(data, by), Arc::new(|| START)).map_err(|e| e.to_string())
}

fn people(s: &Service) -> i64 {
    s.store.db().query_row("SELECT count(*) FROM users", [], |r| r.get(0)).unwrap()
}

fn names(dir: &Path) -> Vec<String> {
    let mut l: Vec<String> = std::fs::read_dir(dir).unwrap().flatten().map(|f| f.file_name().into_string().unwrap()).collect();
    l.sort();
    l
}

fn copied(from: &Path) -> PathBuf {
    let to = folder("copied");
    for f in std::fs::read_dir(from).unwrap().flatten() {
        std::fs::copy(f.path(), to.join(f.file_name())).unwrap();
    }
    to
}

/// Killed at any time while all of it is encrypted anew, it's still there, and the next start knows which key is the right one. So are backups after that.
#[test]
fn a_new_data_key_survives_being_killed() {
    let (file, by) = key();
    let data = folder("killed");
    {
        let s = begun(&data, Some(&by)).unwrap();
        s.known_user("x", "y", "ann@example.com", None).unwrap();
        assert!(s.hook_key(true).unwrap().is_some());
        let o = s.add_organization(&s.known_user("x", "y", "ann@example.com", None).unwrap(), "Acme").unwrap().id;
        let l = s.store.add_landscape(&o, "x", None, &excalidraw_rs::architecture_ui::example(), 1).unwrap();
        s.store.all(|t| {
            for i in 0..60 {
                let b: Vec<u8> = (0..700_000u32).map(|n| (n.wrapping_mul(2_654_435_761) >> 13) as u8 ^ i).collect();
                t.execute("INSERT INTO images (landscape, id, mime, print, bytes) VALUES (?, ?, 'image/png', ?, ?)", (&l, format!("i{i}"), excalipanel_service::store::digest(&b), b))?;
            }
            Ok(())
        }).unwrap();
    }
    let secret = { begun(&data, Some(&by)).unwrap().hook_key(false).unwrap().unwrap() };
    let mut cut = 0;
    for ms in [20, 60, 120, 200, 300, 400, 550, 700] {
        let d = copied(&data);
        let mut c = Run::new(env!("CARGO_BIN_EXE_excalipanel-server")).arg("new-data-key").env("EXCALIPANEL_ADDRESS", "http://localhost:1").env("EXCALIPANEL_DATA", &d).env("EXCALIPANEL_KEY", format!("file:{}", file.display())).spawn().unwrap();
        std::thread::sleep(Duration::from_millis(ms));
        let _ = c.kill();
        c.wait().unwrap();
        cut += usize::from(names(&d).iter().any(|n| n == "server.db-journal"));
        let s = begun(&d, Some(&by)).unwrap_or_else(|e| panic!("after {ms} ms: {e}"));
        assert_eq!((people(&s), s.hook_key(false).unwrap().as_ref()), (1, Some(&secret)), "after {ms} ms");
        // a backup from now on brings along the key that it has, and nothing in it is damaged
        let b = d.join("backup.db");
        backups::write(&s.store, &b).unwrap();
        assert_eq!(place::rehearse(&b, &d, Some(&*by), &|| 0).unwrap().images, 60);
        drop(s);
        crypt::new_data_key(&d, &*by, 9).unwrap();
        assert_eq!(people(&begun(&d, Some(&by)).unwrap()), 1, "it can be done once more");
    }
    assert!(cut > 0, "it was never killed in the middle, so this shows nothing");
}

/// Cut off after any step, going back is brought to an end by the next start, and what was put aside can still be opened.
#[test]
fn going_back_survives_being_cut_off() {
    let (_, by) = key();
    let data = folder("cut-back");
    let copy = folder("cut-back-copy").join("copy.db");
    {
        let s = begun(&data, Some(&by)).unwrap();
        s.known_user("x", "y", "ann@example.com", None).unwrap();
        s.hook_key(true).unwrap();
        backups::write(&s.store, &copy).unwrap();
        s.known_user("x", "z", "ben@example.com", None).unwrap();
    }
    crypt::new_data_key(&data, &*by, 2).unwrap();
    // as it's written down before anything is moved
    let coming = data.join("server.coming");
    std::fs::copy(&copy, &coming).unwrap();
    std::fs::copy(crypt::key_file(&copy), crypt::key_file(&coming)).unwrap();
    std::fs::write(data.join("went-back.json"), json!({ "time": START, "to": "copy.db", "putAside": "replaced-1.db", "going": true }).to_string()).unwrap();
    let steps = [("server.db.key", "replaced-1.db.key"), ("server.db", "replaced-1.db"), ("server.coming.key", "server.db.key"), ("server.coming", "server.db")];
    for done in 0..=steps.len() {
        let d = copied(&data);
        for (a, b) in &steps[..done] {
            std::fs::rename(d.join(a), d.join(b)).unwrap();
        }
        let s = begun(&d, Some(&by)).unwrap_or_else(|e| panic!("after {done} steps: {e}"));
        assert_eq!(people(&s), 1, "after {done} steps");
        assert!(s.hook_key(false).unwrap().is_some());
        drop(s);
        let aside = d.join("replaced-1.db");
        backups::check(&aside, Some(&*by)).unwrap();
        assert_eq!(place::rehearse(&aside, &d, Some(&*by), &|| 0).unwrap().people, 2, "nothing of what was there is lost");
    }
    // a key that lies around is never written over
    let d = folder("alone");
    std::fs::write(d.join("server.db.key"), "something").unwrap();
    begun(&d, Some(&by)).unwrap();
    assert_eq!(names(&d).iter().filter(|n| n.starts_with("server.db.key.unused-")).count(), 1);
}

/// Getting back a backup from before it was encrypted, and all the ways on from there, with secrets of webhooks that still fit.
#[test]
fn secrets_of_webhooks_come_along() {
    let (_, by) = key();
    let data = folder("hooks");
    let plain = folder("hooks-copy").join("copy.db");
    let secret = {
        let s = begun(&data, None).unwrap();
        backups::write(&s.store, &plain).unwrap();
        s.hook_key(true).unwrap().unwrap()
    };
    crypt::encrypt(&data, &*by, 1).unwrap();
    backups::go_back(&data, &plain, Some(&*by), START).unwrap();
    assert_eq!(begun(&data, None).unwrap().hook_key(false).unwrap(), Some(secret.clone()));
    crypt::encrypt(&data, &*by, 2).unwrap();
    assert_eq!(begun(&data, Some(&by)).unwrap().hook_key(false).unwrap(), Some(secret));
    // one that nobody can open doesn't hold up anything
    std::fs::write(data.join("webhooks.key"), format!("sealed:{}", crypt::DataKey::new().seal("webhooks.key", &[1; 40]))).unwrap();
    crypt::new_data_key(&data, &*by, 3).unwrap();
    crypt::decrypt(&data, &*by, 4).unwrap();
    let s = begun(&data, None).unwrap();
    assert!(s.hook_key(true).unwrap().is_some() && names(&data).iter().any(|n| n.starts_with("webhooks-unusable-")));
}

/// Nothing plain is left lying around, and what was left by something that was killed goes.
#[test]
fn copies_are_encrypted_as_well_and_tidied_up() {
    let (_, by) = key();
    let data = folder("copies");
    let db = excalipanel_service::store::older(&data.join("server.db"), None, 14).unwrap();
    db.execute("INSERT INTO users (id, issuer, subject, email, name, created) VALUES ('u', 'x', 'y', 'ann@example.com', 'Ann', 1)", []).unwrap();
    drop(db);
    std::fs::write(data.join("before-9.db"), "an older one").unwrap();
    drop(begun(&data, None).unwrap());
    assert_eq!(names(&data).iter().filter(|n| n.starts_with("before-")).collect::<Vec<_>>(), ["before-14.db"], "one is enough");
    crypt::encrypt(&data, &*by, 1).unwrap();
    for n in names(&data) {
        let b = std::fs::read(data.join(&n)).unwrap();
        assert!(!b.windows(15).any(|w| w == b"ann@example.com"), "{n}");
    }
    // it can still be gone back to it, also after the key has a new version and the old one is gone
    crypt::wrap_again(&crypt::with_keys([data.as_path()]), &*by, None, 2).unwrap();
    assert_eq!(crypt::with_keys([data.as_path()]).len(), 2);
    backups::check(&data.join("before-14.db"), Some(&*by)).unwrap();
    std::fs::create_dir(data.join("rehearsal-1")).unwrap();
    std::fs::write(data.join("rehearsal-1/server.db"), "x").unwrap();
    std::fs::write(data.join("server.new"), "x").unwrap();
    drop(begun(&data, Some(&by)).unwrap());
    assert!(!names(&data).iter().any(|n| n.starts_with("rehearsal") || n == "server.new"));
}

/// A key service that says no is heard, whatever else is being done and however long that takes.
#[test]
fn a_no_is_heard_while_something_else_takes_long() {
    #[derive(Debug)]
    struct Slow;
    impl excalipanel_service::joining::Dns for Slow {
        fn txt(&self, _: &str) -> Result<Vec<String>, String> {
            std::thread::sleep(Duration::from_secs(8));
            Err("nobody answers".into())
        }
    }
    let b = Bao::start();
    let k = b.key();
    let c = company_with("slow", move |c| {
        c.key = Some(k);
        c.dns = Arc::new(Slow);
    });
    c.s.s.store.db().execute("INSERT INTO domains (id, organization, domain, word, mode, role, everywhere, created, proven, checked) VALUES ('d', ?, 'example.com', 'w', 'ask', 'viewer', 'view', 1, 1, 1)", [&c.o]).unwrap();
    b.says(Some(403));
    runtime().spawn(jobs::run(c.s.s.clone()));
    let begun = std::time::Instant::now();
    while c.s.s.locked().is_none() {
        assert!(begun.elapsed() < Duration::from_secs(5), "it waited for the rest");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// A command next to a server that runs changes nothing of what that does.
#[test]
fn commands_leave_the_server_alone() {
    let c = company_with("beside", |c| c.plans = Some(offer()));
    let on = || c.s.s.store.db().query_row("SELECT value FROM about WHERE key = 'plans'", [], |r| r.get::<_, String>(0)).unwrap();
    assert_eq!(on(), "on");
    c.s.s.store.db().execute("INSERT INTO due (landscape, day, done) VALUES (?, 'x', 0)", [&c.l]).unwrap();
    let s = Service::beside(Config { plans: None, ..c.s.s.config.clone() }, Arc::new(|| START)).unwrap();
    s.evidence().unwrap();
    assert_eq!((on().as_str(), c.s.s.store.db().query_row("SELECT count(*) FROM due WHERE day = 'x'", [], |r| r.get::<_, i64>(0)).unwrap()), ("on", 1));
    assert!(Service::beside(Config::at(folder("empty"), "http://localhost:1"), Arc::new(|| 1)).is_err(), "and it doesn't make a server where there's none");
}

/// A server that's there already is reached by whatever name it was, until somebody has one of their own. Others can be set.
#[test]
fn other_names_go_on_working() {
    let c = company_with("aliases", |c| c.names = vec!["nas.local".into()]);
    let get = |h: &str| http("GET", &format!("{}/api/about", c.s.address), &[("host", h)], None).status;
    assert_eq!((get("excalipanel.internal"), get("nas.local")), (200, 200));
    let h = c.ann.send("POST", &c.at("/hosts"), Some(json!({ "host": "diagrams.acme.example" }))).ok();
    c.dns.all.lock().unwrap().as_mut().unwrap().insert(h["record"].as_str().unwrap().into(), vec![h["value"].as_str().unwrap().into()]);
    c.ann.send("POST", &c.at(&format!("/hosts/{}/check", h["id"].as_str().unwrap())), Some(json!({}))).ok();
    assert_eq!((get("excalipanel.internal"), get("nas.local"), get("diagrams.acme.example")), (421, 200, 200));
}

fn offer() -> Arc<Offer> {
    Arc::new(Offer::read(r#"{"currency":"EUR","trialDays":14,"plans":[{"key":"small","name":"Small","editor":900,"admin":900,"landscapes":2},{"key":"large","name":"Large","editor":1500,"admin":2000}]}"#).unwrap())
}

fn choose(c: &Company, plan: &str, editors: i64, admins: i64) -> Answer {
    c.s.user("Ann").send("PUT", &c.at("/bills/plan"), Some(json!({ "plan": plan, "editors": editors, "admins": admins })))
}

fn card(c: &Company, card: &str) {
    assert_eq!(c.s.user("Ann").send("PUT", &c.at("/bills/card"), Some(json!({ "card": card }))).status, 204);
}

fn bills(c: &Company) -> Value {
    c.s.user("Ann").get(&c.at("/bills")).ok()
}

#[test]
fn nobody_works_for_free() {
    let c = company_with("free-riders", |c| c.plans = Some(offer()));
    card(&c, "works");
    choose(&c, "large", 2, 1).ok();
    let role = |r: &str| c.s.user("Ann").send("PATCH", &c.at(&format!("/members/{}", c.ben.id)), Some(json!({ "role": r }))).status;
    // everybody only looks for a moment, and fewer seats are chosen from the next time on
    assert_eq!(role("viewer"), 204);
    choose(&c, "small", 0, 1).ok();
    assert_eq!(role("editor"), 409, "those that go soon can't be taken any more");
    c.ann.landscape(&c.o);
    let v: Value = serde_json::from_str(&excalidraw_rs::architecture_ui::example().to_file()).unwrap();
    assert_eq!(c.ann.send("POST", &c.at("/landscapes"), Some(json!({ "request": "x", "project": v }))).status, 409);
    // what's there in some other way is paid for
    c.s.s.store.db().execute("UPDATE members SET role = 'editor' WHERE user = ?", [&c.ben.id]).unwrap();
    c.s.pass(30 * DAY + 1);
    c.s.s.renew().unwrap();
    assert_eq!((&bills(&c)["invoices"][0]["total"], &bills(&c)["seats"]["editors"]), (&json!(1800), &json!(1)));
    // whoever goes on for a while without paying pays for that while
    card(&c, "declined");
    c.s.pass(30 * DAY);
    c.s.s.renew().unwrap();
    assert_eq!(bills(&c)["state"], "failing");
    let until = bills(&c)["paidUntil"].as_i64().unwrap();
    c.s.pass(13 * DAY);
    card(&c, "works");
    assert_eq!(bills(&c)["paidUntil"].as_i64().unwrap(), until + 30 * DAY);
    // and whoever ended it has nothing after that
    c.s.user("Ann").send("DELETE", &c.at("/bills/plan"), None);
    c.s.pass(until + 30 * DAY - c.s.s.now());
    assert_eq!(bills(&c)["state"], "over");
}

/// Money is asked for once, whatever goes wrong after that, and nobody waits for it.
#[test]
fn money_is_taken_once() {
    #[derive(Debug, Default)]
    struct Counts {
        keys: Mutex<Vec<String>>,
        breaks: AtomicBool,
        busy: AtomicUsize,
    }
    impl Till for Counts {
        fn about(&self) -> &'static str {
            "counts"
        }
        fn take(&self, _: &str, invoice: &str, _: i64, _: &str) -> Result<(), String> {
            self.busy.fetch_add(1, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(500));
            let mut k = self.keys.lock().unwrap();
            if !k.contains(&invoice.to_string()) {
                k.push(invoice.into());
            }
            drop(k);
            // as if the server ended right after it
            assert!(!self.breaks.swap(false, Ordering::SeqCst), "cut off");
            Ok(())
        }
    }
    let till = Arc::new(Counts::default());
    let t = till.clone();
    let c = company_with("money", move |c| {
        c.plans = Some(offer());
        c.till = t;
    });
    card(&c, "works");
    till.breaks.store(true, Ordering::SeqCst);
    let asked = {
        let (ann, at) = (c.ann.clone(), c.at("/bills/plan"));
        std::thread::spawn(move || ann.send("PUT", &at, Some(json!({ "plan": "small", "editors": 1, "admins": 1 }))).status)
    };
    while till.busy.load(Ordering::SeqCst) == 0 {
        std::thread::sleep(Duration::from_millis(5));
    }
    let begun = std::time::Instant::now();
    assert_eq!(c.ben.get("/me").status, 200);
    assert!(begun.elapsed() < Duration::from_millis(300), "others don't wait for the money");
    assert_eq!(choose(&c, "small", 1, 1).status, 409, "one at a time");
    assert_eq!(asked.join().unwrap(), 500);
    assert_eq!(bills(&c)["invoices"], json!([]));
    // it's gone on with by itself, under the same name
    c.s.pass(6 * 60 * 1000);
    c.s.s.renew().unwrap();
    let v = bills(&c);
    assert_eq!((till.keys.lock().unwrap().len(), v["invoices"].as_array().unwrap().len(), &v["invoices"][0]["number"], v["state"].as_str()), (1, 1, &json!(1), Some("paid")));
}

/// A plan that somebody has can't be taken out of the file by mistake.
#[test]
fn a_plan_that_somebody_has_stays() {
    let c = company_with("renamed", |c| c.plans = Some(offer()));
    card(&c, "works");
    choose(&c, "small", 1, 1).ok();
    let less = Arc::new(Offer::read(r#"{"currency":"EUR","trialDays":14,"plans":[{"key":"tiny","name":"Small","editor":900,"admin":900}]}"#).unwrap());
    power_cut(&c.s.data);
    let e = Service::open(Config { plans: Some(less), ..c.s.s.config.clone() }, Arc::new(|| START)).err().unwrap().to_string();
    assert!(e.contains("the plan small"), "{e}");
}

/// The same who asked for it before, only the answer got lost.
#[test]
fn publishing_twice_at_the_limit_is_once() {
    let c = company_with("twice", |c| c.plans = Some(offer()));
    card(&c, "works");
    choose(&c, "small", 1, 1).ok();
    let v: Value = serde_json::from_str(&excalidraw_rs::architecture_ui::example().to_file()).unwrap();
    let send = |r: &str| c.ann.send("POST", &c.at("/landscapes"), Some(json!({ "request": r, "project": v })));
    let a = send("one").ok()["id"].clone();
    assert_eq!(send("one").ok()["id"], a);
    assert_eq!(send("two").status, 409);
}

/// Whoever sees bills and goes, and is back one day, doesn't see them again just like that.
#[test]
fn being_named_for_bills_ends() {
    let c = company_with("named-bills", |c| c.plans = Some(offer()));
    c.ann.send("PUT", &c.at("/bills/people"), Some(json!({ "people": [c.cleo.id] })));
    assert_eq!(c.cleo.get(&c.at("/bills")).status, 200);
    c.ann.send("DELETE", &c.at(&format!("/members/{}", c.cleo.id)), None);
    c.s.join(&c.o, &c.cleo, "viewer", "view");
    assert_eq!(c.cleo.get(&c.at("/bills")).status, 403);
}

/// An editor whom the provider calls an admin stays an editor if there's no seat for another admin.
#[test]
fn a_missing_seat_takes_nothing_away() {
    let c = company_with("no-seat", |c| c.plans = Some(offer()));
    let idp = c.with_sso();
    c.ann.send("PATCH", &c.at("/sso"), Some(json!({ "rules": { "days": 7, "join": true, "role": "viewer", "everywhere": "view", "groups": [{ "group": "leads", "role": "admin", "everywhere": "edit" }, { "group": "lookers", "role": "viewer", "everywhere": "view" }] } }))).ok();
    card(&c, "works");
    choose(&c, "small", 1, 1).ok();
    let role = |u: &User| c.ann.get(&c.at("/members")).ok().as_array().unwrap().iter().find(|m| m["user"] == u.id.as_str()).unwrap()["role"].clone();
    let comes = |g: &str| {
        let mut x = idp.says(&c.s, &c.o, "ben@example.com", "Ben");
        x.attributes.push(("groups".into(), vec![g.into()]));
        c.s.by_sso(&c.o, &x).unwrap()
    };
    comes("leads");
    assert_eq!(role(&c.ben), "editor");
    comes("lookers");
    assert_eq!(role(&c.ben), "viewer");
}

/// A year that began before it was counted says so.
#[test]
fn a_year_says_since_when_it_is_counted() {
    let c = company("since");
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "recap": true } }))).ok();
    c.ben.send("PATCH", "/me", Some(json!({ "preferences": { "recap": true } })));
    assert_eq!(c.ben.get(&c.at("/recap?year=2027")).ok()["since"], Value::Null);
    // a server that was there before, which put older days together already
    c.s.s.store.db().execute_batch(&format!("DELETE FROM about WHERE key = 'years-since'; INSERT INTO activity (landscape, item, what, day, user, count, last) VALUES ('{}', 'x', 'view', 0, '', 9, 1)", c.l)).unwrap();
    let (config, t) = (c.s.s.config.clone(), c.s.time.clone());
    power_cut(&c.s.data);
    let s = Service::open(config, Arc::new(move || t.load(Ordering::SeqCst))).unwrap();
    let u = s.known_user("test", "sub-ben", "ben@example.com", None).unwrap();
    assert_eq!(s.recap(&c.o, &u, 2026).unwrap()["since"], "2026-10-04");
    assert_eq!(s.recap(&c.o, &u, 2027).unwrap()["since"], Value::Null, "this one is whole");
}
