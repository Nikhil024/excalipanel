//! E05: everything that's written is encrypted, with a key that only somebody else can give out.

mod support;
use excalidraw_rs::architecture::Kind;
use excalipanel_service::config::Config;
use excalipanel_service::crypt::{self, InFile, KeyService};
use excalipanel_service::jobs::counts;
use excalipanel_service::{Service, backups, stream};
use serde_json::json;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use support::bao::*;
use support::company::*;
use support::receiver::*;
use support::*;

const MINUTE: i64 = 60 * 1000;

fn encrypted(name: &str, b: &Bao) -> Company {
    let key = b.key();
    company_with(name, |c| c.key = Some(key))
}

/// The files in a folder that have some words in them which somebody typed.
fn telling(dir: &Path) -> Vec<String> {
    let words = ["ann@example.com", "Acme", "CREATE TABLE", "SQLite format"];
    let mut out: Vec<String> = std::fs::read_dir(dir).unwrap().flatten().filter(|f| {
        let b = std::fs::read(f.path()).unwrap();
        words.iter().any(|w| b.windows(w.len()).any(|x| x == w.as_bytes()))
    }).map(|f| f.file_name().into_string().unwrap()).collect();
    out.sort();
    out
}

fn open(c: &Company, key: Option<Arc<dyn KeyService>>) -> Result<Arc<Service>, String> {
    let t = c.s.time.clone();
    Service::open(Config { key, ..c.s.s.config.clone() }, Arc::new(move || t.load(Ordering::SeqCst))).map_err(|e| e.to_string())
}

/// Lets go of the data, as a server that's stopped does. Gives where it is, with what can still be asked of the company.
fn stopped(mut c: Company) -> Company {
    let was = c.s.s.config.clone();
    let t = c.s.time.clone();
    // the server that takes its place has other data
    let s = Service::open(Config { data: folder("nowhere"), key: None, ..was.clone() }, Arc::new(move || t.load(Ordering::SeqCst))).unwrap();
    c.s.serve(s);
    // the last request may still be on its way out
    for _ in 0..100 {
        if crypt::alone(&was.data).is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    c.s.data = was.data;
    c
}

/// Starts it again with what's there.
fn started(c: &mut Company, key: Option<Arc<dyn KeyService>>) {
    let data = c.s.data.clone();
    let t = c.s.time.clone();
    let config = Config { data: data.clone(), key, ..c.s.s.config.clone() };
    let s = Service::open(config, Arc::new(move || t.load(Ordering::SeqCst))).unwrap();
    c.s.serve(s);
}

#[test]
fn nothing_is_written_in_plain_text() {
    only_files();
    let plain = company("plain");
    assert_eq!(telling(&plain.s.data).first().map(String::as_str), Some("server.db"), "what's looked for is there otherwise");
    let b = Bao::start();
    let c = encrypted("encrypted", &b);
    c.ann.attach(&c.l, "an attached file of Acme");
    let x = c.ann.open(&c.l);
    x.does(vec![patch(Kind::Object, &x.id("Shop"), json!({ "name": "Acme shop" }))]).ok();
    assert!(c.s.s.hook_key(true).unwrap().is_some());
    let dir = folder("encrypted-backups");
    let made = backups::keep(&c.s.s.store, &dir, c.s.s.now(), 2).unwrap();
    assert_eq!((telling(&c.s.data), telling(&dir)), (vec![], vec![]));
    assert!(std::fs::read_to_string(c.s.data.join("webhooks.key")).unwrap().starts_with("sealed:"));
    // the key is there as well, but only as the service can open it
    let k = std::fs::read_to_string(crypt::key_file(&made)).unwrap();
    assert!(k.contains("vault:v1:") && k.contains("excalipanel at http://127.0.0.1"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(crypt::key_file(&made)).unwrap().permissions().mode() & 0o777, 0o600);
    }
    // SQLite by itself makes nothing of it
    assert!(rusqlite::Connection::open(&made).unwrap().query_row("SELECT count(*) FROM users", [], |r| r.get::<_, i64>(0)).is_err());
    assert!(backups::check(&made, None).unwrap_err().to_string().contains("EXCALIPANEL_KEY"));
    backups::check(&made, Some(&*b.key())).unwrap();
}

/// The acceptance test, first half: a key that's rotated still reads what there is, and gets it back from a backup.
#[test]
fn a_new_version_of_the_key_still_reads_and_restores() {
    only_files();
    let b = Bao::start();
    let mut c = encrypted("rotated", &b);
    let file = c.ann.attach(&c.l, "in every backup");
    let dir = folder("rotated-backups");
    let first = backups::keep(&c.s.s.store, &dir, c.s.s.now(), 9).unwrap();
    let was = counts(&c.s.s.store, &c.l, None).unwrap();
    let away = folder("rotated-elsewhere").join("copy.db");
    for (a, z) in [(first.clone(), away.clone()), (crypt::key_file(&first), crypt::key_file(&away))] {
        std::fs::copy(a, z).unwrap();
    }
    b.rotate();
    c.s.s.look_at_key().unwrap();
    assert_eq!(c.cleo.get(&format!("/landscapes/{}/project?reads=3", c.l)).status, 200);
    // it's all made to need the new version only, without the data being written again or the server being stopped
    let before = std::fs::read(&first).unwrap();
    assert_eq!(crypt::wrap_again(&[c.s.data.join("server.db"), first.clone()], &*b.key(), None, 1).unwrap(), 2);
    assert_eq!(std::fs::read(&first).unwrap(), before);
    b.retire();
    c.s.s.look_at_key().unwrap();
    assert_eq!((c.s.s.locked(), c.ann.get("/me").status), (None, 200));
    // a copy that somebody took before can't be opened any more
    assert!(backups::check(&away, Some(&*b.key())).unwrap_err().to_string().contains("says no"));
    // the disk is gone. The backup takes its place, on another computer
    let key = c.s.s.config.key.clone();
    let new = folder("rotated-restored");
    std::fs::copy(&first, new.join("server.db")).unwrap();
    std::fs::copy(crypt::key_file(&first), crypt::key_file(&new.join("server.db"))).unwrap();
    c.s.data = new;
    started(&mut c, key);
    assert_eq!(counts(&c.s.s.store, &c.l, None).unwrap(), was);
    assert_eq!(c.cleo.get(&format!("/landscapes/{}/project?reads=3", c.l)).status, 200);
    assert_eq!(c.cleo.get(&file).text, "in every backup");
}

/// The second half: once the key is turned off nothing is read or written, and nothing is done in plain text instead.
#[test]
fn a_key_that_was_turned_off_stops_everything() {
    only_files();
    let b = Bao::start();
    let c = encrypted("off", &b);
    let link = c.ann.send("POST", &format!("/landscapes/{}/links", c.l), Some(json!({ "name": "For all", "source": { "kind": "live" } })));
    let token = link.json["address"].as_str().and_then(|a| a.rsplit('/').next()).unwrap_or("none").to_string();
    let x = c.ben.open(&c.l);
    let news = c.cleo.listen(&c.l, x.seq);
    news.wait("ready");
    let files = || {
        let mut l: Vec<_> = std::fs::read_dir(&c.s.data).unwrap().flatten().map(|f| (f.file_name(), std::fs::read(f.path()).unwrap())).filter(|f| f.0 != "server.lock").collect();
        l.sort();
        l
    };
    b.says(Some(403));
    c.s.s.look_at_key().unwrap();
    assert!(c.s.s.locked().unwrap().contains("permission denied"));
    let still = files();
    // whoever listened is cut off
    assert!(news.closes());
    for (u, m, p) in [(&c.ann, "GET", "/me".to_string()), (&c.ann, "GET", format!("/landscapes/{}/project", c.l)), (&c.ben, "GET", c.at("")), (&c.ann, "POST", "/organizations".into())] {
        let a = u.send(m, &p, (m == "POST").then(|| json!({ "name": "New" })));
        assert_eq!((a.status, a.json["error"].as_str()), (503, Some("locked")), "{m} {p}");
        assert!(!a.text.contains("permission denied") && !a.text.contains("vault"), "why that is isn't for everybody: {}", a.text);
    }
    assert_eq!(x.does(vec![patch(Kind::Object, &x.id("Shop"), json!({ "name": "Kiosk" }))]).status, 503);
    for p in [format!("/view/{token}/model"), "/".into(), "/health".into(), "/mcp".into(), "/sign-in".into()] {
        assert_eq!(http("GET", &format!("{}{p}", c.s.address), &[], None).status, 503, "{p}");
    }
    assert!(backups::keep(&c.s.s.store, &folder("off-backups"), 5, 2).is_err());
    assert_eq!(files(), still, "nothing was written meanwhile");
    // started again it waits, and doesn't begin with something new in plain text
    let now = open(&c, Some(b.key())).unwrap();
    assert!(now.locked().is_some() && now.look_at_key().is_ok() && now.locked().is_some());
    assert_eq!(files(), still);
    assert!(open(&c, None).err().unwrap().contains("is encrypted"));
    // and once it's allowed again, all of it is there, and the change that couldn't be made can be
    b.says(None);
    now.look_at_key().unwrap();
    assert_eq!(now.locked(), None);
    drop(now);
    c.s.s.look_at_key().unwrap();
    assert_eq!(x.does(vec![patch(Kind::Object, &x.id("Shop"), json!({ "name": "Kiosk" }))]).status, 200);
    assert_eq!(c.cleo.open(&c.l).p.model.objects.values().filter(|o| o.name == "Kiosk").count(), 1);
}

/// Somebody who has the key can be away for a while, which isn't the same as saying no.
#[test]
fn it_goes_on_for_a_while_if_nobody_answers() {
    only_files();
    let b = Bao::start();
    let c = encrypted("away", &b);
    b.says(Some(503));
    c.s.pass(14 * MINUTE);
    c.s.s.look_at_key().unwrap();
    assert_eq!((c.s.s.locked(), c.ann.get("/me").status), (None, 200));
    c.s.pass(2 * MINUTE);
    c.s.s.look_at_key().unwrap();
    assert!(c.s.s.locked().unwrap().contains("sealed"));
    assert_eq!(c.ann.get("/me").status, 503);
    b.says(None);
    c.s.s.look_at_key().unwrap();
    assert_eq!((c.s.s.locked(), c.ann.get("/me").status), (None, 200));
}

/// A server that's there already gets encrypted, and what came before works on.
#[test]
fn what_is_there_gets_encrypted_and_back() {
    only_files();
    let r = Receiver::start();
    let origin = r.origin.clone();
    let mut c = company_with("turned", |c| c.outside.inside = vec![origin]);
    let secret = c.ann.send("PUT", &c.at("/audit/stream"), Some(json!({ "url": format!("{}/log", r.origin), "active": true, "all": true }))).ok()["secret"].as_str().unwrap().to_string();
    let was = counts(&c.s.s.store, &c.l, None).unwrap();
    let b = Bao::start();
    assert!(open(&c, Some(b.key())).err().unwrap().contains("excalipanel-server encrypt"), "it's never left as it is without a word");
    assert!(crypt::encrypt(&c.s.data, &*b.key(), 1).unwrap_err().to_string().contains("Stop it first"));
    c = stopped(c);
    crypt::encrypt(&c.s.data, &*b.key(), 1).unwrap();
    assert_eq!(telling(&c.s.data), Vec::<String>::new());
    assert!(crypt::encrypt(&c.s.data, &*b.key(), 1).is_err());
    started(&mut c, Some(b.key()));
    assert_eq!(counts(&c.s.s.store, &c.l, None).unwrap(), was);
    // what's signed is still signed with the same secret
    runtime().block_on(stream::send(c.s.s.clone(), false)).unwrap();
    assert!(r.take().iter().any(|g| g.is_signed_with(&secret)), "it came, and fits");
    // everybody is still signed in
    assert_eq!(c.cleo.get("/me").status, 200);
    c = stopped(c);
    let before = std::fs::read(c.s.data.join("server.db")).unwrap();
    crypt::new_data_key(&c.s.data, &*b.key(), 2).unwrap();
    assert_ne!(std::fs::read(c.s.data.join("server.db")).unwrap()[..4096], before[..4096]);
    started(&mut c, Some(b.key()));
    assert_eq!(counts(&c.s.s.store, &c.l, None).unwrap(), was);
    assert!(c.s.s.hook_key(true).unwrap().is_some());
    c = stopped(c);
    crypt::decrypt(&c.s.data, &*b.key(), 3).unwrap();
    assert!(!crypt::key_file(&c.s.data.join("server.db")).exists());
    started(&mut c, None);
    assert_eq!((counts(&c.s.s.store, &c.l, None).unwrap(), c.ann.get("/me").status), (was, 200));
    assert!(c.s.s.hook_key(true).unwrap().is_some());
}

/// Cut off at any point, a database has one of the two keys that are next to it.
#[test]
fn a_new_data_key_can_be_cut_off() {
    only_files();
    let b = Bao::start();
    let mut c = encrypted("cut", &b);
    c = stopped(c);
    let at = c.s.data.join("server.db");
    let old = crypt::for_file(&at, Some(&*b.key())).unwrap().unwrap();
    let before = std::fs::read(&at).unwrap();
    let kept = std::fs::read_to_string(crypt::key_file(&at)).unwrap();
    crypt::new_data_key(&c.s.data, &*b.key(), 2).unwrap();
    let after = std::fs::read(&at).unwrap();
    let new = std::fs::read_to_string(crypt::key_file(&at)).unwrap();
    // as it's written down before the database is touched
    let one = |s: &str| serde_json::from_str::<serde_json::Value>(s).unwrap()["keys"][0].clone();
    let mut both: serde_json::Value = serde_json::from_str(&kept).unwrap();
    both["keys"] = json!([one(&kept), one(&new)]);
    for db in [&before, &after] {
        std::fs::write(&at, db).unwrap();
        std::fs::write(crypt::key_file(&at), both.to_string()).unwrap();
        let k = crypt::for_file(&at, Some(&*b.key())).unwrap().unwrap();
        assert_eq!(k == old, std::ptr::eq(db, &before));
        started(&mut c, Some(b.key()));
        assert_eq!(c.ann.get("/me").status, 200);
        c = stopped(c);
    }
}

/// On a computer at home the key can be in a file on a stick.
#[test]
fn a_key_in_a_file() {
    only_files();
    let stick = folder("stick").join("excalipanel.key");
    crypt::new_key_file(&stick).unwrap();
    let by: Arc<dyn KeyService> = Arc::new(InFile(stick.clone()));
    let k = by.clone();
    let c = company_with("stick-data", |c| c.key = Some(k));
    assert_eq!(telling(&c.s.data), Vec::<String>::new());
    // it's pulled out
    let there = std::fs::read(&stick).unwrap();
    std::fs::remove_file(&stick).unwrap();
    c.s.s.look_at_key().unwrap();
    assert_eq!(c.ann.get("/me").status, 503);
    std::fs::write(&stick, &there).unwrap();
    c.s.s.look_at_key().unwrap();
    assert_eq!(c.ann.get("/me").status, 200);
    // a new one, and then without the one before
    crypt::new_key_file(&stick).unwrap();
    let text = std::fs::read_to_string(&stick).unwrap();
    assert_eq!(text.lines().count(), 2);
    assert_eq!(crypt::wrap_again(&[c.s.data.join("server.db")], &*by, None, 1).unwrap(), 1);
    std::fs::write(&stick, text.lines().next().unwrap()).unwrap();
    c.s.s.look_at_key().unwrap();
    assert_eq!(c.ann.get("/me").status, 200);
    // over to a key service
    let b = Bao::start();
    assert_eq!(crypt::wrap_again(&[c.s.data.join("server.db")], &*by, Some(&*b.key()), 1).unwrap(), 1);
    assert!(crypt::for_file(&c.s.data.join("server.db"), Some(&*by)).is_err() && crypt::for_file(&c.s.data.join("server.db"), Some(&*b.key())).is_ok());
    // somebody else's stick opens nothing
    let other = folder("other-stick").join("k");
    crypt::new_key_file(&other).unwrap();
    assert!(InFile(other).unwrap("file:abc:def").is_err());
}
