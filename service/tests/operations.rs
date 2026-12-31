//! E04 and E07: where everything is and who gets something of it, getting it back, and updates that people are told of.

mod support;
use excalipanel_service::config::Config;
use excalipanel_service::jobs::counts;
use excalipanel_service::store::{Store, older};
use excalipanel_service::{Service, backups, place};
use serde_json::{Value, json};
use std::sync::Arc;
use support::bao::*;
use support::company::*;
use support::receiver::*;
use support::*;

const HOUR: i64 = 60 * 60 * 1000;

fn run_by_olga(name: &str, change: impl FnOnce(&mut Config)) -> (Company, User) {
    let dir = folder(&format!("{name}-backups"));
    let c = company_with(name, |c| {
        c.backups = Some(dir);
        c.place = Some("At home, in the test region".into());
        change(c);
    });
    let olga = c.s.user("Olga");
    (c, olga)
}

fn record(u: &User) -> Vec<(String, bool, Value)> {
    let all = u.get("/operations").ok()["record"].as_array().unwrap().clone();
    all.into_iter().map(|e| (e["kind"].as_str().unwrap().into(), e["worked"].as_bool().unwrap(), e["details"].clone())).collect()
}

/// The acceptance test of E04: everything is got back in the same place, and that's written down.
#[test]
fn all_of_it_is_got_back_from_a_backup() {
    let (mut c, olga) = run_by_olga("restore", |_| {});
    let was = counts(&c.s.s.store, &c.l, None).unwrap();
    assert_eq!(c.s.s.rehearse_now_and_then().unwrap(), 0, "there's none yet");
    c.s.s.back_up().unwrap();
    assert_eq!(c.s.s.rehearse_now_and_then().unwrap(), 1);
    assert_eq!(c.s.s.rehearse_now_and_then().unwrap(), 0, "once a week will do");
    let (kind, worked, d) = record(&olga)[0].clone();
    assert_eq!((kind.as_str(), worked, &d["landscapes"], &d["people"], &d["encrypted"]), ("restore.rehearsed", true, &json!(1), &json!(6), &json!(false)));
    assert!(std::fs::read_dir(&c.s.data).unwrap().flatten().all(|f| !f.file_name().to_string_lossy().starts_with("rehearsal")), "nothing of it stays");
    // and for real: another computer gets it
    let made = backups::made(c.s.s.config.backups.as_ref().unwrap()).pop().unwrap();
    let new = folder("restore-again");
    backups::go_back(&new, &made, None, c.s.s.now()).unwrap();
    c.s.go_on_with(new);
    assert_eq!(counts(&c.s.s.store, &c.l, None).unwrap(), was);
    assert_eq!(c.cleo.get(&format!("/landscapes/{}/project", c.l)).status, 200);
    assert_eq!(record(&olga).iter().filter(|e| e.0 == "version.went-back").count(), 1, "that it was got back is in the record");
}

/// A backup that can't be used is found out about before it's needed.
#[test]
fn a_backup_that_cant_be_used_is_told_of() {
    let (c, olga) = run_by_olga("damaged", |_| {});
    c.s.s.back_up().unwrap();
    let made = backups::made(c.s.s.config.backups.as_ref().unwrap()).pop().unwrap();
    // one byte of what a landscape was, which SQLite by itself doesn't notice
    let db = rusqlite::Connection::open(&made).unwrap();
    let mut blob: Vec<u8> = db.query_row("SELECT project FROM checkpoints LIMIT 1", [], |r| r.get(0)).unwrap();
    let middle = blob.len() / 2;
    blob[middle] ^= 1;
    db.execute("UPDATE checkpoints SET project = ?", [blob]).unwrap();
    drop(db);
    assert!(c.s.s.rehearse_now_and_then().is_err());
    let (kind, worked, _) = record(&olga)[0].clone();
    assert_eq!((kind.as_str(), worked), ("restore.rehearsed", false));
    let m = c.mail();
    assert_eq!((m.len(), m[0].to.as_str(), m[0].subject.as_str()), (1, "olga@example.com", "A backup can't be used"));
    assert_eq!(c.ann.get("/me").status, 200, "the server goes on");
    assert_eq!(olga.send("POST", "/operations/rehearsal", Some(json!({}))).status, 409);
}

/// Everybody who gets something is listed, by what's really set, and nobody else.
#[test]
fn who_gets_something_is_listed() {
    let r = Receiver::start();
    let (origin, bao) = (r.origin.clone(), Bao::start());
    let key = bao.key();
    let (c, olga) = run_by_olga("others", move |c| {
        c.outside.inside = vec![origin];
        c.mail_host = Some("mail.test-region.example".into());
        c.key = Some(key);
        c.ai = Some(Arc::new(excalipanel_service::suggest::Assistant::new("https://ai.example.com/v1", "m", "k").unwrap()));
    });
    let who = |u: &User, p: &str| -> Vec<String> {
        let v = u.get(p).ok();
        v["others"].as_array().or(v["place"]["others"].as_array()).unwrap().iter().map(|o| format!("{}: {}", o["who"].as_str().unwrap(), o["why"].as_str().unwrap())).collect()
    };
    let at = c.at("/whereabouts");
    let mut all = who(&c.ann, &at);
    if let Some(a) = &c.s.s.config.database {
        assert_eq!(all.remove(0), format!("{}: The database is there", a.host()));
    }
    assert_eq!(all, ["127.0.0.1: Signing in", "mail.test-region.example: Invitations and news by mail", &format!("127.0.0.1:{}: Encryption", bao.key().host().unwrap().split(':').nth(1).unwrap()), "the DNS that this computer asks: Finding other servers, and seeing whose a domain is"]);
    // an organization that allows AI, and sends its log somewhere
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "ai": true } }))).ok();
    c.ann.send("PUT", &c.at("/audit/stream"), Some(json!({ "url": format!("{}/log", r.origin), "active": true }))).ok();
    let all = who(&c.ann, &at);
    assert!(all.contains(&"ai.example.com: Suggested descriptions".into()) && all.contains(&"127.0.0.1: Sending the log on".into()), "{all:?}");
    // what another organization chose isn't told, but whoever runs the server knows
    let theirs = who(&c.dan, &format!("/organizations/{}/whereabouts", c.other));
    assert!(!theirs.iter().any(|w| w.contains("Sending the log on") || w.contains("ai.example.com")), "{theirs:?}");
    assert!(who(&olga, "/operations").iter().any(|w| w.contains("Sending the log on")));
    // folders of the server are only for whoever runs it, and what's said about the place is told as that
    let v = c.ann.get(&at);
    assert!(!v.text.contains(c.s.data.to_str().unwrap()) && !v.text.contains("/transit"), "{}", v.text);
    assert_eq!(v.json["place"], "At home, in the test region");
    assert!(olga.get("/operations").text.contains(c.s.data.to_str().unwrap()));
    assert_eq!([&c.ben, &c.cleo, &c.dan].map(|u| u.get(&at).status), [403, 403, 404]);
    assert_eq!([&c.ann, &c.dan].map(|u| u.get("/operations").status), [404, 404]);
}

/// A server for one organization has no place for another.
#[test]
fn a_server_for_one_organization() {
    let s = Server::with(folder("dedicated"), |c| c.dedicated = true);
    let (ann, dan) = (s.user("Ann"), s.user("Dan"));
    assert_eq!(dan.get("/me").ok()["canAddOrganizations"], true);
    ann.organization("Acme");
    assert_eq!(dan.get("/me").ok()["canAddOrganizations"], false);
    let a = dan.send("POST", "/organizations", Some(json!({ "name": "Other" })));
    assert_eq!((a.status, a.text.contains("one organization only")), (403, true));
}

/// The first half of the acceptance test of E07: 48 hours of notice, and records of it.
#[test]
fn people_are_told_48_hours_before() {
    let (c, olga) = run_by_olga("notice", |_| {});
    c.mail();
    let plan = |starts: i64, urgent: &str| olga.send("POST", "/releases", Some(json!({ "version": "9.9.0", "starts": starts, "minutes": 10, "about": "Faster searching. Nothing else changes.", "urgent": urgent })));
    let now = || c.s.s.now();
    let a = plan(now() + 47 * HOUR, "");
    assert_eq!((a.status, a.text.contains("48 hours before")), (409, true));
    let starts = now() + 49 * HOUR;
    let id = plan(starts, "").ok()["id"].as_str().unwrap().to_string();
    assert_eq!(plan(starts + HOUR, "").status, 409, "one at a time");
    // admins of all organizations hear of it, and nobody else by mail
    let to = |m: Vec<excalipanel_service::mail::Mail>, what: &str| {
        let mut l: Vec<String> = m.iter().filter(|m| m.subject.contains(what)).map(|m| m.to.clone()).collect();
        l.sort();
        l
    };
    let m = c.mail();
    assert!(m[0].text.contains("9.9.0") && m[0].text.contains("Faster searching") && m[0].text.contains("2027-01-03 13:00 UTC"), "{}", m[0].text);
    assert_eq!(to(m, "an update on"), ["ann@example.com", "dan@example.com"]);
    // all others see it on the pages
    assert_eq!(c.cleo.get("/about").ok()["planned"]["starts"], starts);
    assert!(http("GET", &format!("{}/api/about", c.s.address), &[], None).json["planned"].is_null(), "strangers aren't told");
    // once more a day before, and once only
    c.s.pass(24 * HOUR);
    c.s.s.remind_of_release().unwrap();
    assert!(c.mail().is_empty());
    c.s.pass(HOUR + 1000);
    c.s.s.remind_of_release().unwrap();
    c.s.s.remind_of_release().unwrap();
    assert_eq!(to(c.mail(), "the update is on"), ["ann@example.com", "dan@example.com"]);
    assert_eq!(olga.send("POST", &format!("/releases/{id}/done"), Some(json!({}))).status, 409, "it hasn't begun");
    c.s.pass(25 * HOUR);
    assert_eq!(olga.send("POST", &format!("/releases/{id}/done"), Some(json!({}))).status, 204);
    assert!(c.cleo.get("/about").ok()["planned"].is_null());
    // what's urgent says why, and one that's called off is told as well
    let id = plan(now() + HOUR, "A hole that has to be closed").ok()["id"].as_str().unwrap().to_string();
    assert!(c.mail()[0].text.contains("shorter notice than usual: A hole that has to be closed"));
    assert_eq!(olga.send("DELETE", &format!("/releases/{id}"), None).status, 204);
    assert_eq!(to(c.mail(), "called off").len(), 2);
    let all = record(&olga);
    let kinds: Vec<&str> = all.iter().map(|e| e.0.as_str()).collect();
    assert_eq!(kinds, ["release.called-off", "release.announced", "release.done", "release.reminded", "release.announced", "version.started"]);
    assert_eq!((&all[4].2["hoursOfNotice"], &all[1].2["hoursOfNotice"], &all[1].2["urgent"]), (&json!(49), &json!(1), &json!("A hole that has to be closed")));
    // nobody else plans anything
    for u in [&c.ann, &c.dan] {
        assert_eq!(u.send("POST", "/releases", Some(json!({ "version": "1", "starts": starts, "minutes": 1, "about": "x" }))).status, 404);
        assert_eq!(u.send("DELETE", &format!("/releases/{id}"), None).status, 404);
    }
}

/// The second half: after an update the version before can be gone back to, and what's in the record stays there.
#[test]
fn an_update_can_be_gone_back_from() {
    for encrypted in [false, true] {
        let bao = Bao::start();
        let key = encrypted.then(|| bao.key());
        let data = folder("update");
        let at = data.join("server.db");
        // as the version before left it
        let k = key.as_deref().map(|b| excalipanel_service::crypt::new_key(&at, b, 1).unwrap());
        let db = older(&at, k.as_ref(), 14).unwrap();
        db.execute("INSERT INTO users (id, issuer, subject, email, name, created) VALUES ('u', 'test', 'sub-ann', 'ann@example.com', 'Ann', 1)", []).unwrap();
        drop(db);
        let (c, k2) = (Config::at(data.clone(), "http://localhost:1"), key.clone());
        let config = move || Config { key: k2.clone(), ..c.clone() };
        let s = Service::open(config(), Arc::new(|| START)).unwrap();
        let users = |s: &Store| s.db().query_row("SELECT count(*) FROM users", [], |r| r.get::<_, i64>(0)).unwrap();
        assert_eq!(users(&s.store), 1);
        let e = s.evidence().unwrap();
        let d = &e["record"][0]["details"];
        assert_eq!((e["record"][0]["kind"].as_str(), d["backup"].as_str()), (Some("version.started"), Some("before-14.db")));
        // somebody comes after the update, and then it turns out not to be any good
        s.known_user("test", "sub-ben", "ben@example.com", None).unwrap();
        assert!(backups::go_back(&data, &data.join("before-14.db"), key.as_deref(), START + 5).is_err(), "not while it runs");
        drop(s);
        let aside = backups::go_back(&data, &data.join("before-14.db"), key.as_deref(), START + 5).unwrap();
        // the version before can read it, as nothing in it is newer
        let open = |p: &std::path::Path| excalipanel_service::store::connect(p, excalipanel_service::crypt::for_file(p, key.as_deref()).unwrap().as_ref(), true).unwrap();
        let db = open(&at);
        assert_eq!((db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0)).unwrap(), db.query_row("SELECT count(*) FROM users", [], |r| r.get::<_, i64>(0)).unwrap()), (14, 1));
        drop(db);
        // nothing of what came meanwhile is lost
        assert_eq!(open(&data.join(&aside)).query_row("SELECT count(*) FROM users", [], |r| r.get::<_, i64>(0)).unwrap(), 2);
        // later it's updated again, and all of it is in the record, which nobody changes
        let s = Service::open(config(), Arc::new(|| START + 10)).unwrap();
        let kinds: Vec<Value> = s.evidence().unwrap()["record"].as_array().unwrap().iter().map(|r| r["kind"].clone()).collect();
        assert_eq!(kinds, ["version.started", "version.went-back"]);
        assert!(s.store.db().execute("DELETE FROM operations", []).is_err() && s.store.db().execute("UPDATE operations SET time = 1", []).is_err());
        let r = place::rehearse(&data.join(&aside), &data, key.as_deref(), &|| START).unwrap();
        assert_eq!((r.people, r.encrypted), (2, encrypted));
    }
}

/// What's shown to somebody who looks into security says what isn't so, and claims nothing that nobody looked at.
#[test]
fn evidence_says_what_is_missing() {
    let (c, olga) = run_by_olga("evidence", |_| {});
    let state = |v: &Value, what: &str| v["checks"].as_array().unwrap().iter().find(|c| c["what"].as_str().unwrap().contains(what)).unwrap()["state"].as_str().unwrap().to_string();
    let v = olga.get("/operations/evidence").ok();
    let kept = if c.s.s.config.database.is_some() { "not by this server: it's in Postgres, and whoever runs that has to see to it. Backups aren't" } else { "no" };
    for (what, is) in [("reached with encryption", "no"), ("keeps is encrypted", kept), ("backup from the last two days", "no"), ("got back from a backup", "no"), ("version before", "not tried here"), ("announced", "none was yet"), ("single sign-on", "0 of 2")] {
        assert_eq!(state(&v, what), is, "{what}");
    }
    assert!(v["notClaimed"].as_array().unwrap().iter().any(|n| n.as_str().unwrap().contains("ISO 27001")));
    c.s.s.back_up().unwrap();
    c.s.s.rehearse_now_and_then().unwrap();
    assert_eq!(state(&olga.get("/operations/evidence").ok(), "got back from a backup"), "yes");
    c.s.pass(40 * DAY);
    assert_eq!(state(&c.s.s.evidence().unwrap(), "got back from a backup"), "no", "that was too long ago");
    assert_eq!(c.s.user("Ann").get("/operations/evidence").status, 404);
}
