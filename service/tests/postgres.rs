//! The data in Postgres instead of a file: getting it there and back, what happens if the connection goes, and that both keep the same. All of it needs
//! `EXCALIPANEL_TEST_DATABASE`, see `support`. Without that these say so and do nothing.

mod support;
use excalidraw_rs::architecture::shared::Deed;
use excalipanel_service::config::Config;
use excalipanel_service::jobs::counts;
use excalipanel_service::sql::{Address, Connection, How, params};
use excalipanel_service::store::{self, Store};
use excalipanel_service::{Error, Service, backups, crypt, moving};
use serde_json::json;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use support::bao::*;
use support::company::*;
use support::*;

/// Texts that something could go wrong with.
const ODD: [&str; 14] = ["", "it's", "''", "?", "$1 ?2 %s", "a\0b", "\0", "\u{1}\u{2}\u{1}", "\\N \\. \\x00", "📐🧭 Zeichnung", "\"quoted\"; DROP TABLE users; --", "two\nlines\t\r", "e\u{301} é İ ß", "{\"a\": \"\\u0000\"}"];

macro_rules! needs_postgres {
    () => {
        if std::env::var("EXCALIPANEL_TEST_DATABASE").is_ok_and(|d| d.is_empty()) || std::env::var("EXCALIPANEL_TEST_DATABASE").is_err() {
            println!("not tried: EXCALIPANEL_TEST_DATABASE isn't set");
            return;
        }
    };
}

fn on(data: &Path, by: Option<Arc<dyn crypt::KeyService>>) -> Config {
    Config { database: database(data), key: by, ..Config::at(data.to_path_buf(), "http://localhost:1") }
}

fn opened(c: &Config) -> Result<Arc<Service>, String> {
    Service::open(c.clone(), Arc::new(|| START)).map_err(|e| e.to_string())
}

/// All tables with all that's in them, in the order it was put there.
fn all_of(db: &Connection) -> Vec<(String, Vec<String>)> {
    let list = |q: &str, p: &[&String]| -> Vec<String> { db.prepare(q).unwrap().query_map(&*p.iter().map(|p| p as &dyn excalipanel_service::sql::ToSql).collect::<Vec<_>>(), |r| r.get(0)).unwrap().map(Result::unwrap).collect() };
    let names = list("SELECT name FROM sqlite_schema WHERE type = 'table' ORDER BY name", &[]);
    names.into_iter().map(|t| {
        let columns = list("SELECT '\"' || name || '\"' FROM pragma_table_info(?) ORDER BY cid", &[&t]).join(", ");
        let mut q = db.prepare(&format!("SELECT {columns} FROM \"{t}\" ORDER BY rowid")).unwrap();
        let n = columns.split(", ").count();
        let rows = q.query_map([], |r| (0..n).map(|i| r.get_ref(i).map(|v| format!("{v:?}"))).collect::<Result<Vec<_>, _>>()).unwrap().map(|r| r.unwrap().join("|")).collect();
        (t, rows)
    }).collect()
}

/// Puts something into each table that has nothing yet, with odd texts wherever they may be.
fn filled(db: &Connection) {
    let names: Vec<String> = db.prepare("SELECT name FROM sqlite_schema WHERE type = 'table' AND name NOT LIKE 'sqlite_%' ORDER BY rowid").unwrap().query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
    for (n, t) in names.iter().enumerate() {
        if db.query_row(&format!("SELECT count(*) FROM \"{t}\""), [], |r| r.get::<_, i64>(0)).unwrap() > 0 {
            continue;
        }
        let columns: Vec<(String, String)> = db.prepare("SELECT name, type FROM pragma_table_info(?)").unwrap().query_map([t], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().map(Result::unwrap).collect();
        let needs: Vec<(String, String, i64)> = db.prepare("SELECT \"from\", \"table\", seq + 1 FROM pragma_foreign_key_list(?)").unwrap().query_map([t], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap().map(Result::unwrap).collect();
        let values: Vec<String> = columns.iter().enumerate().map(|(i, (c, kind))| match needs.iter().find(|x| x.0 == *c) {
            Some((_, other, n)) => {
                // some are told apart by more than one
                let key: String = db.query_row("SELECT name FROM pragma_table_info(?) WHERE pk = ?", excalipanel_service::params![other, n], |r| r.get(0)).unwrap();
                let key = if t == "proofs" && other == "sessions" { "id".into() } else { key };
                // not of Acme, which has to go on with it
                format!("(SELECT \"{key}\" FROM \"{other}\" ORDER BY {} LIMIT 1)", if other == "organizations" { "name DESC" } else { "rowid" })
            }
            None if t == "deliveries" && c == "n" => "7".into(),
            None if kind == "INTEGER" => format!("{}", [1, 0, -5, i64::MAX, 1 << 40][(n + i) % 5]),
            None if kind == "REAL" => "0.1".into(),
            None if kind == "BLOB" => "x'00ff0127005c'".into(),
            None => format!("CAST(x'{}' AS TEXT)", ODD[(n + i) % ODD.len()].bytes().map(|b| format!("{b:02x}")).collect::<String>()),
        }).collect();
        let q = format!("INSERT INTO \"{t}\" ({}) VALUES ({})", columns.iter().map(|c| format!("\"{}\"", c.0)).collect::<Vec<_>>().join(", "), values.join(", "));
        db.execute(&q, []).unwrap_or_else(|e| panic!("{t}: {e}"));
    }
    // whoever is turned off gets in nowhere
    db.execute("UPDATE accounts SET off = NULL", []).unwrap();
}

/// A company in a file, with something in every table.
fn full(name: &str, key: Option<Arc<dyn crypt::KeyService>>) -> Company {
    let c = company_with(name, |c| (c.database, c.key) = (None, key));
    let mut x = c.ben.open(&c.l);
    let v = x.does(rename(&x.id("Shop"), "Zoë's shop 📐 ?")).ok();
    x.take(&v);
    x.ask(Deed::KeepVersion { id: None, name: "First".into(), notes: "It's $1".into() }).ok();
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "links": true } }))).ok();
    c.ann.send("POST", &format!("/landscapes/{}/links", c.l), Some(json!({ "what": { "kind": "landscape" }, "name": "For all" }))).ok();
    c.ann.program(&c.o, "Builder", "write", &[]);
    c.ann.attach(&c.l, "a file that moves 📎");
    filled(&c.s.s.store.db());
    c
}

/// Lets go of the data of a company, as a server that's stopped does.
fn stopped(c: &mut Company, elsewhere: &str) {
    let was = c.s.data.clone();
    let data = folder(elsewhere);
    let config = Config { data: data.clone(), database: None, key: None, ..c.s.s.config.clone() };
    c.s.serve(Service::open(config, Arc::new(|| START)).unwrap());
    let free = |_| crypt::alone(&was).is_ok() || { std::thread::sleep(Duration::from_millis(20)); false };
    assert!((0..200).any(free), "it's let go of");
}

#[test]
fn all_of_it_moves_there_and_back() {
    needs_postgres!();
    for encrypted in [false, true] {
        let bao = Bao::start();
        let key = encrypted.then(|| bao.key());
        let mut c = full("moves", key.clone());
        let secret = c.s.s.hook_key(true).unwrap().unwrap();
        let (data, was) = (c.s.data.clone(), counts(&c.s.s.store, &c.l, None).unwrap());
        let text = database_at(&folder("moves-there")).unwrap();
        let there = Address::read(&text, None).unwrap();
        assert!(moving::to_postgres(&data, &there, key.as_deref(), START).unwrap_err().to_string().contains("Stop it first"));
        stopped(&mut c, "moves-meanwhile");
        let at = data.join("server.db");
        let k = crypt::for_file(&at, key.as_deref()).unwrap();
        let before = all_of(&store::connect(&at, k.as_ref(), true).unwrap());
        assert!(before.iter().all(|t| !t.1.is_empty()), "there's something in each");
        let bytes = std::fs::read(&at).unwrap();
        // it has to be empty
        let does = |q: &str| Connection::to(&there, How::Beside).unwrap().execute_batch(q).unwrap();
        does("CREATE TABLE mine (id TEXT) STRICT;");
        assert!(moving::to_postgres(&data, &there, key.as_deref(), START).unwrap_err().to_string().contains("has to be empty"));
        does("DROP TABLE mine;");
        let done = moving::to_postgres(&data, &there, key.as_deref(), START).unwrap();
        assert_eq!(done.len(), before.iter().filter(|t| !t.0.starts_with("sqlite_")).count());
        assert_eq!(std::fs::read(&at).unwrap(), bytes, "where it came from is only read");
        // what's in the file is old now, and nobody goes on with it by mistake
        let config = Config { data: data.clone(), key: key.clone(), database: None, ..c.s.s.config.clone() };
        assert!(opened(&config).err().unwrap().contains("was moved to Postgres"));
        let config = Config { database: Some(there.clone()), ..config };
        let s = opened(&config).unwrap();
        assert_eq!(counts(&s.store, &c.l, None).unwrap(), was);
        assert_eq!(s.hook_key(true).unwrap().unwrap(), secret, "webhooks are signed as before");
        // that it's only changed by proposals came along too. It's put away for what's next, and back after it
        let rule: (String, i64, i64, String, i64) = s.store.db().query_row("SELECT landscape, approvals, owners, by, changed FROM landscape_rules", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))).unwrap();
        s.store.db().execute("DELETE FROM landscape_rules", []).unwrap();
        c.s.serve(s);
        assert_eq!(c.cleo.get(&format!("/landscapes/{}/project?reads=3", c.l)).status, 200);
        assert_eq!(c.cleo.get(&format!("/landscapes/{}/files/attached-file", c.l)).text, "a file that moves 📎");
        let x = c.ben.open(&c.l);
        x.does(rename(&x.id("Zoë's shop 📐 ?"), "Shop")).ok();
        c.s.s.store.db().execute("INSERT INTO landscape_rules (landscape, approvals, owners, by, changed) VALUES (?, ?, ?, ?, ?)", params![rule.0, rule.1, rule.2, rule.3, rule.4]).unwrap();
        assert!(c.ann.get("/operations").status == 404 && !format!("{config:?}").contains("password"));
        // numbers that were given out aren't again, also if what had them is gone
        let next = |db: &Connection| -> i64 {
            let q = "INSERT INTO deliveries (hook, landscape, event, type, record, name, revision, time, body, due) SELECT hook, landscape, ?, type, record, name, revision, time, body, due FROM deliveries ORDER BY n LIMIT 1 RETURNING n";
            db.query_row(q, [excalipanel_service::new_id()], |r| r.get(0)).unwrap()
        };
        let n = next(&c.s.s.store.db());
        assert_eq!(n, 8);
        c.s.s.store.db().execute("DELETE FROM deliveries WHERE n = ?", [n]).unwrap();
        let now = counts(&c.s.s.store, &c.l, None).unwrap();
        // and back, into a file that isn't there yet
        assert!(moving::to_file(&data, &there, &data.join("copy.db"), key.as_deref(), START).unwrap_err().to_string().contains("Stop it first"));
        stopped(&mut c, "moves-meanwhile");
        assert!(moving::to_file(&data, &there, &at, key.as_deref(), START).unwrap_err().to_string().contains("is there already"));
        for f in [at.clone(), crypt::key_file(&at)] {
            let _ = std::fs::rename(&f, f.with_extension("old"));
        }
        moving::to_file(&data, &there, &at, key.as_deref(), START).unwrap();
        assert_eq!(crypt::is_plain(&at).unwrap(), Some(!encrypted));
        let k = crypt::for_file(&at, key.as_deref()).unwrap();
        let after = all_of(&store::connect(&at, k.as_ref(), true).unwrap());
        // what the server did meanwhile is all that's new
        let own = ["about", "changes", "audit", "operations", "landscapes", "organizations", "members", "sessions", "deeds", "touched", "due", "invitations", "jobs", "sqlite_sequence", "deliveries", "hook_landscapes", "activity", "counted", "keys"];
        for (a, b) in before.iter().zip(&after).filter(|(a, _)| !own.contains(&a.0.as_str())) {
            assert_eq!(a, b);
        }
        let s = opened(&Config { database: None, ..config }).unwrap();
        assert_eq!(counts(&s.store, &c.l, None).unwrap(), now);
        assert_eq!(s.hook_key(true).unwrap().unwrap(), secret);
        assert!(next(&s.store.db()) > n);
    }
}

/// Straight there and straight back it's the same, whatever is in it.
#[test]
fn nothing_changes_on_the_way() {
    needs_postgres!();
    let mut c = full("same", None);
    let data = c.s.data.clone();
    stopped(&mut c, "same-meanwhile");
    let there = Address::read(&database_at(&folder("same-there")).unwrap(), None).unwrap();
    moving::to_postgres(&data, &there, None, START).unwrap();
    let back = data.join("back.db");
    moving::to_file(&data, &there, &back, None, START).unwrap();
    let all = |p: &Path| all_of(&store::connect(p, None, true).unwrap());
    assert_eq!(all(&data.join("server.db")), all(&back));
    // one that isn't whole leaves nothing behind
    let db = rusqlite::Connection::open(data.join("server.db")).unwrap();
    db.execute_batch("PRAGMA foreign_keys = OFF; DELETE FROM organizations;").unwrap();
    drop(db);
    let other = Address::read(&database_at(&folder("same-broken")).unwrap(), None).unwrap();
    assert!(moving::to_postgres(&data, &other, None, START).is_err());
    let db = Connection::to(&other, How::Beside).unwrap();
    assert_eq!(db.query_row("SELECT count(*) FROM pg_class WHERE relnamespace = quote_ident(current_schema())::regnamespace", [], |r| r.get::<_, i64>(0)).unwrap(), 0);
}

fn pid(db: &Connection) -> i64 {
    db.query_row("SELECT pg_backend_pid()", [], |r| r.get(0)).unwrap()
}

fn kill(by: &Connection, pid: i64) {
    assert!(by.query_row("SELECT pg_terminate_backend(?::int)", [pid], |r| r.get::<_, bool>(0)).unwrap());
    // it takes a moment to go
    while by.query_row("SELECT count(*) FROM pg_stat_activity WHERE pid = ?", [pid], |r| r.get::<_, i64>(0)).unwrap() > 0 {
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_connection_that_goes_takes_nothing_along() {
    needs_postgres!();
    let data = folder("cut");
    let s = Store::open_in(&database(&data).unwrap(), How::Server, &data.join("postgres"), None).unwrap();
    let other = Connection::to(&database(&folder("cut-by")).unwrap(), How::Beside).unwrap();
    let put = |t: &Connection, k: &str| t.execute("INSERT INTO about (key, value) VALUES (?, 'x')", [k]);
    let has = |k: &str| s.db().query_row("SELECT count(*) FROM about WHERE key = ?", [k], |r| r.get::<_, i64>(0)).unwrap();
    put(&s.db(), "before").unwrap();
    // in the middle of something, also if whoever does it doesn't notice
    for noticed in [true, false] {
        let done = s.all(|t| {
            put(t, "first")?;
            kill(&other, pid(t));
            match put(t, "second") {
                Err(e) if noticed => Err(e.into()),
                r => {
                    assert!(r.is_err());
                    Ok(())
                }
            }
        });
        assert!(matches!(&done, Err(Error::Away(_))), "{done:?}");
        assert_eq!((has("before"), has("first"), has("second")), (1, 0, 0));
    }
    // while nothing was done: both what reads and what writes goes on as if nothing had been
    let now = pid(&s.db());
    kill(&other, now);
    assert_eq!(has("before"), 1);
    let now = pid(&s.db());
    kill(&other, now);
    put(&s.db(), "after").unwrap();
    let now = pid(&s.db());
    kill(&other, now);
    s.all(|t| Ok(put(t, "later")?)).unwrap();
    assert_eq!((has("after"), has("later")), (1, 1));
}

/// What goes wrong within something, and isn't told, is still not half kept: Postgres would say nothing of that.
#[test]
fn a_part_that_went_wrong_is_never_said_to_be_kept() {
    needs_postgres!();
    let data = folder("quiet");
    let s = Store::open_in(&database(&data).unwrap(), How::Server, &data.join("postgres"), None).unwrap();
    let done = s.all(|t| {
        t.execute("INSERT INTO about (key, value) VALUES ('a', 'b')", [])?;
        assert!(t.execute("INSERT INTO about (key, value) VALUES ('a', 'c')", []).is_err());
        Ok(())
    });
    assert!(done.is_err());
    assert_eq!(s.db().query_row("SELECT count(*) FROM about WHERE key = 'a'", [], |r| r.get::<_, i64>(0)).unwrap(), 0);
    // what's said about it can be told apart as with a file
    let e = s.db().execute("INSERT INTO sessions (print, id, user, device, created, seen, ends) VALUES ('a', 'a', 'nobody', '', 1, 1, 1)", []).unwrap_err();
    assert_eq!(e.sqlite_error_code(), Some(rusqlite::ErrorCode::ConstraintViolation));
    assert!(s.db().execute("INSERT INTO operations (id, time, kind, worked, details) VALUES ('a', 1, 'x', 1, '{}')", []).is_ok());
    for q in ["UPDATE operations SET time = 2", "DELETE FROM operations"] {
        let e = s.db().execute(q, []).unwrap_err();
        assert!(e.sqlite_error_code() == Some(rusqlite::ErrorCode::ConstraintViolation) && e.to_string().contains("what is in the record stays"), "{e}");
    }
}

/// People go on working while somebody cuts the connection again and again. Whatever they were told is kept is there, once and in order.
#[test]
fn what_was_said_to_be_kept_is_there() {
    needs_postgres!();
    // a name of its own, as others may run the same against the same Postgres
    let name = format!("storm-{}", std::process::id());
    let c = company_with("storm", |c| {
        c.database = Some(Address::read(&format!("{}&application_name={name}", database_at(&c.data).unwrap()), None).unwrap());
    });
    let (stop, cuts) = (AtomicBool::new(false), AtomicUsize::new(0));
    let shop = c.ben.open(&c.l).id("Shop");
    let (mut kept, mut tried) = (vec![], 0);
    std::thread::scope(|t| {
        t.spawn(|| {
            let by = Connection::to(&database(&folder("storm-by")).unwrap(), How::Beside).unwrap();
            while !stop.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(23));
                let n: i64 = by.query_row("SELECT count(pg_terminate_backend(pid)) FROM pg_stat_activity WHERE application_name = ?", [&name], |r| r.get(0)).unwrap();
                cuts.fetch_add(n as usize, Ordering::SeqCst);
            }
        });
        for i in 0..150 {
            // the same request as often as it takes, as the app does
            let x = loop {
                let a = c.ben.get(&format!("/landscapes/{}/project", c.l));
                if a.status == 200 {
                    break a.json["seq"].as_u64().unwrap();
                }
                assert_eq!(a.status, 503, "{}", a.text);
            };
            let r = excalidraw_rs::architecture::shared::Request { id: format!("storm-{i}"), base: x, deed: Deed::Change { draft: None, label: format!("{i}"), commands: rename(&shop, &format!("Shop {i}")) } };
            loop {
                tried += 1;
                let a = c.ben.ask(&c.l, &r);
                match a.status {
                    200 => {
                        kept.push((a.json["seq"].as_u64().unwrap(), format!("storm-{i}")));
                        break;
                    }
                    503 => {}
                    n => panic!("{n}: {}", a.text),
                }
            }
        }
        stop.store(true, Ordering::SeqCst);
    });
    println!("{} connections were cut, and 150 changes took {tried} requests", cuts.load(Ordering::SeqCst));
    assert!(cuts.load(Ordering::SeqCst) > 5);
    let there: Vec<(u64, String)> = c.s.s.store.db().prepare("SELECT seq, request FROM changes WHERE landscape = ? ORDER BY seq").unwrap().query_map([&c.l], |r| Ok((r.get::<_, i64>(0)? as u64, r.get(1)?))).unwrap().map(Result::unwrap).collect();
    assert_eq!(there, kept);
    assert_eq!(c.ben.open(&c.l).p.model.objects[&shop].name, "Shop 149");
}

#[test]
fn only_one_server_at_a_time() {
    needs_postgres!();
    let (one, two) = (folder("one"), folder("two"));
    let c = Config { ..on(&one, None) };
    let s = opened(&c).unwrap();
    let other = Config { data: two.clone(), ..c.clone() };
    let e = opened(&other).err().unwrap();
    assert!(e.contains("Another server uses Postgres at") && !e.contains("@"), "{e}");
    // a command next to it, and a backup, are fine. Something that changes all of it isn't
    assert!(Service::beside(c.clone(), Arc::new(|| START)).is_ok());
    let at = c.database.clone().unwrap();
    let copy = one.join("copy.db");
    backups::write(&s.store, &copy).unwrap();
    assert!(moving::go_back(&two, &at, &copy, None, START).unwrap_err().to_string().contains("Stop it first"));
    // if its connection is lost and another one takes over meanwhile, the first one doesn't go on with what it knew
    let by = Connection::to(&database(&folder("one-by")).unwrap(), How::Beside).unwrap();
    let now = pid(&s.store.db());
    kill(&by, now);
    let s2 = opened(&other).unwrap();
    s2.known_user("test", "sub-ann", "ann@example.com", None).unwrap();
    assert!(s.known_user("test", "sub-ben", "ben@example.com", None).is_err());
    drop(s2);
    let e = s.known_user("test", "sub-ben", "ben@example.com", None).unwrap_err().to_string();
    assert!(e.contains("another server has used"), "{e}");
}

#[test]
fn who_cant_get_in_is_told_without_the_password() {
    needs_postgres!();
    let text = database_at(&folder("wrong")).unwrap();
    let (user, rest) = text.split_once("://").unwrap().1.split_once('@').unwrap();
    let begun = Instant::now();
    for (t, says) in [
        (format!("postgres://{}:n0t-it@{rest}", user.split(':').next().unwrap()), "password authentication failed"),
        (format!("postgres://{user}@{}/nowhere", rest.split('/').next().unwrap()), "does not exist"),
        (format!("postgres://{user}@{}&sslmode=verify-full", rest), "TLS"),
    ] {
        let Ok(a) = Address::read(&t, None) else { continue };
        let e = Connection::to(&a, How::Server).err().unwrap().to_string();
        assert!(e.contains(says) && !e.contains("n0t-it") && !e.contains(user.split(':').nth(1).unwrap_or("n0t-it")), "{e}");
    }
    assert!(begun.elapsed() < Duration::from_secs(5), "none of that gets better by waiting");
}

/// Both sort texts by their bytes, or by small letters where that's asked for, whatever the database goes by. And they give back what they got.
#[test]
fn texts_are_the_same_in_both() {
    needs_postgres!();
    let data = folder("texts");
    let there = Store::open_in(&database(&data).unwrap(), How::Server, &data.join("postgres"), None).unwrap();
    let here = Store::open(&folder("texts-file").join("server.db"), None).unwrap();
    let words: Vec<&str> = ODD.into_iter().chain(["Zebra", "apple", "Äpfel", "äpfel", "_x", "a b", "ab", "A B", "a-b", "Ab", "10", "9", "é", "É", "z", "İ", "i", "I", "ı"]).collect();
    let seen = |s: &Store| -> Vec<Vec<String>> {
        let db = s.db();
        for (i, w) in words.iter().enumerate() {
            db.execute("INSERT INTO common_technologies (id, name, description, url, picture, created) VALUES (?, ?, ?, '', ?, ?)", params![format!("{i}"), w, w, w.as_bytes(), i as i64]).unwrap();
        }
        let list = |q: &str, p: &str| -> Vec<String> { db.prepare_cached(q).unwrap().query_map(params![p], |r| r.get(0)).unwrap().map(Result::unwrap).collect() };
        let mut out = vec![
            list("SELECT name FROM common_technologies WHERE ?1 = ?1 ORDER BY name, id", ""),
            list("SELECT name FROM common_technologies WHERE ?1 = ?1 ORDER BY name COLLATE NOCASE, id", ""),
            list("SELECT description || max(name) FROM common_technologies WHERE ?1 = ?1 GROUP BY description ORDER BY description", ""),
            list("SELECT id FROM common_technologies WHERE ?1 = ?1 ORDER BY id", ""),
        ];
        for w in &words {
            out.push(list("SELECT id FROM common_technologies WHERE name = ? ORDER BY id", w));
            out.push(list("SELECT id FROM common_technologies WHERE name = ? COLLATE NOCASE ORDER BY id", w));
            out.push(list("SELECT id FROM common_technologies WHERE name < ? ORDER BY id", w));
            out.push(list("SELECT id FROM common_technologies WHERE substr(name, 1, length(?1)) = ?1 ORDER BY id", if w.contains(['\0', '\u{1}']) { "a" } else { w }));
        }
        let bytes: Vec<Vec<u8>> = db.prepare_cached("SELECT picture FROM common_technologies ORDER BY created").unwrap().query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
        assert_eq!(bytes, words.iter().map(|w| w.as_bytes().to_vec()).collect::<Vec<_>>());
        out
    };
    let (a, b) = (seen(&here), seen(&there));
    for (i, (a, b)) in a.iter().zip(&b).enumerate() {
        assert_eq!(a, b, "{i}");
    }
}

#[test]
fn a_backup_is_a_file_that_can_be_gone_back_to() {
    needs_postgres!();
    for encrypted in [false, true] {
        let bao = Bao::start();
        let (key, dir) = (encrypted.then(|| bao.key()), folder("pg-backups"));
        let (k, d) = (key.clone(), dir.clone());
        let mut c = company_with("pg-back", |c| (c.key, c.backups) = (k, Some(d)));
        let mut x = c.ben.open(&c.l);
        let secret = c.s.s.hook_key(true).unwrap().unwrap();
        c.s.s.back_up().unwrap();
        let made = backups::made(&dir).pop().unwrap();
        backups::check(&made, key.as_deref()).unwrap();
        assert_eq!(crypt::is_plain(&made).unwrap(), Some(!encrypted));
        assert_eq!(c.s.s.rehearse_now_and_then().unwrap(), 1);
        // it's told where the data is, and nothing that isn't so
        let v = c.ann.get(&c.at("/whereabouts")).ok();
        assert_eq!(v["encryption"], json!(null));
        let told = v["database"]["encryption"].as_str().unwrap();
        assert!(told.contains("This server doesn't encrypt it there") && told.contains(if encrypted { "Backups are" } else { "Backups aren't" }), "{told}");
        assert!(!v.to_string().contains("5432/") && v["others"][0]["why"] == "The database is there");
        let e = c.s.s.evidence().unwrap();
        assert!(e["checks"][1]["state"].as_str().unwrap().contains("Postgres"), "{}", e["checks"][1]);
        let was = counts(&c.s.s.store, &c.l, None).unwrap();
        for i in 0..3 {
            let v = x.does(rename(&x.id(if i == 0 { "Shop" } else { ["", "Shop 0", "Shop 1"][i] }), &format!("Shop {i}"))).ok();
            x.take(&v);
        }
        let later = counts(&c.s.s.store, &c.l, None).unwrap();
        let (config, data) = (c.s.s.config.clone(), c.s.data.clone());
        let there = config.database.clone().unwrap();
        stopped(&mut c, "pg-back-meanwhile");
        let aside = moving::go_back(&data, &there, &made, key.as_deref(), START + 9).unwrap();
        c.s.serve(opened(&config).unwrap());
        assert_eq!(counts(&c.s.s.store, &c.l, None).unwrap(), was);
        assert_eq!(c.s.s.hook_key(true).unwrap().unwrap(), secret);
        let e = c.s.s.evidence().unwrap();
        assert!(e["record"].as_array().unwrap().iter().any(|r| r["kind"] == "version.went-back" && r["details"]["putAside"] == json!(aside)));
        c.ben.open(&c.l).does(rename(&x.id("Shop 2"), "After it")).ok();
        // and back to what was put aside
        stopped(&mut c, "pg-back-meanwhile");
        moving::go_back(&data, &there, &data.join(&aside), key.as_deref(), START + 10).unwrap();
        c.s.serve(opened(&config).unwrap());
        assert_eq!(counts(&c.s.s.store, &c.l, None).unwrap(), later);
        // one that's no backup changes nothing
        std::fs::write(data.join("rubbish.db"), "SQLite format 3\0 and no more").unwrap();
        stopped(&mut c, "pg-back-meanwhile");
        assert!(moving::go_back(&data, &there, &data.join("rubbish.db"), key.as_deref(), START + 11).is_err());
        assert_eq!(counts(&opened(&config).unwrap().store, &c.l, None).unwrap(), later);
    }
}

/// A database of an older server is brought up to date, with a copy from before that, and it can be gone back to that.
#[test]
fn an_older_one_is_brought_up_to_date() {
    needs_postgres!();
    let data = folder("pg-update");
    let old = store::older(&data.join("server.db"), None, 14).unwrap();
    old.execute("INSERT INTO users (id, issuer, subject, email, name, created) VALUES ('u', 'test', 'sub-ann', 'ann@example.com', 'Ann', 1)", []).unwrap();
    drop(old);
    let there = Address::read(&database_at(&folder("pg-update-there")).unwrap(), None).unwrap();
    let c = Config { database: Some(there.clone()), ..Config::at(data.clone(), "http://localhost:1") };
    assert!(opened(&c).err().unwrap().contains("Move it there first"), "an empty one isn't begun with next to data that's meant");
    moving::to_postgres(&data, &there, None, START).unwrap();
    assert!(Service::beside(c.clone(), Arc::new(|| START)).err().unwrap().to_string().contains("older version"));
    let s = opened(&c).unwrap();
    let e = s.evidence().unwrap();
    assert_eq!((e["record"][0]["kind"].as_str(), e["record"][0]["details"]["backup"].as_str()), (Some("version.started"), Some("before-14.db")));
    s.known_user("test", "sub-ben", "ben@example.com", None).unwrap();
    drop(s);
    let aside = moving::go_back(&data, &there, &data.join("before-14.db"), None, START + 5).unwrap();
    let db = Connection::to(&there, How::Beside).unwrap();
    assert_eq!(db.query_row("SELECT step FROM excalipanel", [], |r| r.get::<_, i64>(0)).unwrap(), 14);
    assert_eq!(db.query_row("SELECT count(*) FROM users", [], |r| r.get::<_, i64>(0)).unwrap(), 1);
    let people = |p: &Path| store::connect(p, None, true).unwrap().query_row("SELECT count(*) FROM users", [], |r| r.get::<_, i64>(0)).unwrap();
    assert_eq!((people(&data.join(aside)), people(&data.join("server.db"))), (2, 1));
    drop(db);
    let kinds: Vec<_> = Service::open(c, Arc::new(|| START + 10)).unwrap().evidence().unwrap()["record"].as_array().unwrap().iter().map(|r| r["kind"].clone()).collect();
    assert_eq!(kinds, ["version.started", "version.went-back"]);
}

/// The key has nothing to do with what's in Postgres, but still with backups, and with whether the server goes on.
#[test]
fn a_key_is_for_backups_and_can_still_stop_it() {
    needs_postgres!();
    let bao = Bao::start();
    let key = bao.key();
    let k = key.clone();
    let mut c = company_with("pg-key", |c| c.key = Some(k));
    let secret = c.s.s.hook_key(true).unwrap().unwrap();
    let (config, data) = (c.s.s.config.clone(), c.s.data.clone());
    assert!(std::fs::read_to_string(data.join("webhooks.key")).unwrap().starts_with("sealed:"));
    bao.says(Some(403));
    c.s.s.look_at_key().unwrap();
    assert_eq!((c.ann.get("/me").status, c.s.s.locked().is_some()), (503, true));
    bao.says(None);
    c.s.s.look_at_key().unwrap();
    assert_eq!((c.ann.get("/me").status, c.s.s.locked()), (200, None));
    let copy = |c: &Company, n: &str| {
        let at = data.join(n);
        backups::write(&c.s.s.store, &at).unwrap();
        crypt::for_file(&at, Some(&*bao.key())).unwrap()
    };
    let first = copy(&c, "first.db").unwrap();
    // a new version of the key of the service, then another key for the data, then none
    bao.rotate();
    assert!(crypt::with_keys([data.as_path()]).contains(&data.join("postgres")));
    crypt::wrap_again(&crypt::with_keys([data.as_path()]), &*key, None, 1).unwrap();
    bao.retire();
    c.s.s.look_at_key().unwrap();
    assert_eq!(c.ann.get("/me").status, 200);
    stopped(&mut c, "pg-key-meanwhile");
    crypt::new_key_with_postgres(&data, &*key, 2).unwrap();
    c.s.serve(opened(&config).unwrap());
    assert!(copy(&c, "second.db").unwrap() != first && c.s.s.hook_key(true).unwrap().unwrap() == secret);
    stopped(&mut c, "pg-key-meanwhile");
    let plain = Config { key: None, ..config.clone() };
    assert!(opened(&plain).err().unwrap().contains("Set EXCALIPANEL_KEY"));
    crypt::no_key_with_postgres(&data, &*key, 3).unwrap();
    c.s.serve(opened(&plain).unwrap());
    assert!(copy(&c, "third.db").is_none() && c.s.s.hook_key(true).unwrap().unwrap() == secret);
    assert_eq!(c.cleo.get(&format!("/landscapes/{}/project", c.l)).status, 200);
}

/// Not a test of anything but of how long it takes: `cargo test -p excalipanel-service --test postgres -- --ignored --nocapture`.
#[test]
#[ignore]
fn how_long_it_takes() {
    needs_postgres!();
    let p = excalidraw_rs::architecture_ui::example();
    let mut big = p.clone();
    let shop = id(&p.model, "Shop");
    for i in 0..5000 {
        let mut o = (*p.model.objects[&shop]).clone();
        (o.id, o.name) = (format!("more-{i}"), format!("Service {i}"));
        o.extra.insert("notes".into(), json!("What it does, in a few words. ".repeat(8)));
        big.model.objects.insert(o.id.clone(), o.into());
    }
    for postgres in [false, true] {
        let c = company_with("long", |c| if !postgres { c.database = None });
        let l = c.ann.publish(&c.o, &big);
        let time = |f: &mut dyn FnMut()| {
            let t = Instant::now();
            f();
            t.elapsed().as_secs_f64() * 1000.0
        };
        let (store, own) = (&c.s.s.store, c.ben.open(&c.l).id("Shop"));
        let mut opens: Vec<f64> = (0..9).map(|_| time(&mut || drop(store.landscape(&l).unwrap()))).collect();
        opens.sort_by(f64::total_cmp);
        let small = time(&mut || {
            for i in 0..200 {
                let r = excalidraw_rs::architecture::shared::Request { id: format!("s{i}"), base: i, deed: Deed::Change { draft: None, label: "Change".into(), commands: rename(&own, &format!("Shop {i}")) } };
                c.s.s.hub.ask(&c.l, &c.ben.id, &r).unwrap();
            }
        });
        let mut after: Vec<f64> = (0..9).map(|_| time(&mut || drop(store.landscape(&c.l).unwrap()))).collect();
        after.sort_by(f64::total_cmp);
        let one = time(&mut || {
            for _ in 0..1000 {
                store.db().query_row("SELECT seq FROM landscapes WHERE id = ?", [&l], |r| r.get::<_, i64>(0)).unwrap();
            }
        });
        let wrote = time(&mut || {
            for i in 0..200 {
                store.all(|t| Ok(t.execute("INSERT INTO about (key, value) VALUES (?, '')", [format!("k{i}")])?)).unwrap();
            }
        });
        println!("{}: a landscape with {} objects opens in {:.1} ms, 200 changes take {small:.0} ms, one with 200 changes opens in {:.1} ms, a row by its key is read in {:.0} µs, and one is kept in {:.0} µs",
            if postgres { "Postgres" } else { "SQLite" }, big.model.objects.len(), opens[4], after[4], one, wrote * 5.0);
    }
}
