//! The digest by mail (A10): when it comes, what's in it for whom, and how it's ended.

mod support;
use excalidraw_rs::architecture::*;
use excalidraw_rs::model::new_id;
use excalipanel_service::digests::{Part, Rhythm, Wanted};
use serde_json::{Value, json};
use std::sync::Arc;
use support::company::*;
use support::*;

const HOUR: i64 = 60 * 60 * 1000;

fn all() -> Value {
    json!(["changes", "decisions", "proposals", "tasks", "releases", "findings"])
}

/// Each Monday at eight in Berlin. The tests begin on a Friday at noon.
fn weekly(whole: bool) -> Value {
    json!({ "rhythm": "weekly", "day": 1, "hour": 8, "zone": "Europe/Berlin", "parts": all(), "whole": whole })
}

struct Place {
    c: Company,
    shop: Id,
}

fn place(name: &str) -> Place {
    let c = company(name);
    let shop = c.ann.open(&c.l).id("Shop");
    Place { c, shop }
}

impl Place {
    fn set(&self, u: &User, v: Value) -> Answer {
        u.send("PUT", &self.c.at("/digests"), Some(v))
    }
    fn sent(&self) -> Vec<excalipanel_service::mail::Mail> {
        self.c.s.s.send_digests().unwrap();
        self.c.mail()
    }
    fn preview(&self, u: &User, v: Value) -> Value {
        u.send("POST", &self.c.at("/digests/preview"), Some(v)).ok()
    }
    fn does(&self, u: &User, c: Vec<Command>) {
        u.open(&self.c.l).does(c).ok();
    }
}

fn wanted(rhythm: Rhythm, day: i8, hour: i8, zone: &str) -> Wanted {
    Wanted { team: None, rhythm, day, hour, zone: zone.into(), parts: vec![Part::Changes], whole: true }
}

fn at(s: &str) -> i64 {
    excalipanel_service::delivery::time_of(s).unwrap()
}

#[test]
fn hours_are_those_of_the_time_zone() {
    let berlin = |r, d, h| wanted(r, d, h, "Europe/Berlin");
    // the winter has an hour more to UTC, and the summer two
    let w = berlin(Rhythm::Weekly, 1, 8);
    assert_eq!(w.hours(at("2027-01-01T12:00:00Z"), 0).unwrap(), (at("2026-12-28T07:00:00Z"), at("2027-01-04T07:00:00Z")));
    assert_eq!(w.hours(at("2027-07-01T12:00:00Z"), 0).unwrap(), (at("2027-06-28T06:00:00Z"), at("2027-07-05T06:00:00Z")));
    // right on the hour it's due
    assert_eq!(w.hours(at("2027-01-04T07:00:00Z"), 0).unwrap().0, at("2027-01-04T07:00:00Z"));
    // on 2027-03-28 there's no half past two, so it's an hour later. On 2027-10-31 it's there twice, and the first one counts
    let w = berlin(Rhythm::Weekly, 7, 2);
    assert_eq!(w.hours(at("2027-03-28T12:00:00Z"), 0).unwrap().0, at("2027-03-28T01:00:00Z"));
    assert_eq!(w.hours(at("2027-10-31T12:00:00Z"), 0).unwrap().0, at("2027-10-31T00:00:00Z"));
    // every other week from the one it was made in, also over the end of a year with 53 weeks
    let w = berlin(Rhythm::Fortnightly, 1, 8);
    let first = at("2026-12-22T12:00:00Z");
    let mut now = first;
    let mut days = vec![];
    for _ in 0..4 {
        now = w.hours(now, first).unwrap().1;
        days.push(now);
    }
    assert_eq!(days, ["2027-01-04T07:00:00Z", "2027-01-18T07:00:00Z", "2027-02-01T07:00:00Z", "2027-02-15T07:00:00Z"].map(at));
    // the 31st is the last day where there's none
    let w = wanted(Rhythm::Monthly, 31, 23, "America/New_York");
    let mut now = at("2027-01-15T00:00:00Z");
    let mut days = vec![];
    for _ in 0..4 {
        now = w.hours(now, 0).unwrap().1;
        days.push(now);
    }
    assert_eq!(days, ["2027-02-01T04:00:00Z", "2027-03-01T04:00:00Z", "2027-04-01T03:00:00Z", "2027-05-01T03:00:00Z"].map(at));
}

#[test]
fn a_digest_comes_at_its_hour() {
    let p = place("digests");
    // only for whoever is in the organization
    assert_eq!(p.c.each("PUT", &p.c.at("/digests"), Some(weekly(true))), [200, 200, 200, 404]);
    for v in [json!({ "zone": "Mars/Base" }), json!({ "day": 8 }), json!({ "hour": 24 }), json!({ "parts": [] }), json!({ "zone": "../../etc/passwd" }), json!({ "zone": "CET-1CEST" })] {
        let mut w = weekly(true);
        v.as_object().unwrap().iter().for_each(|(k, v)| w[k] = v.clone());
        assert_eq!(p.set(&p.c.ben, w).status, 400, "{v}");
    }
    p.c.s.pass(HOUR);
    p.does(&p.c.ben, rename(&p.shop, "Store"));
    // not before
    assert_eq!(p.sent().len(), 0);
    p.c.s.pass(at("2027-01-04T06:59:00Z") - START - HOUR);
    assert_eq!(p.sent().len(), 0);
    p.c.s.pass(60_000);
    let m = p.sent();
    let mut to: Vec<&str> = m.iter().map(|m| m.to.as_str()).collect();
    to.sort();
    assert_eq!(to, ["ann@example.com", "ben@example.com", "cleo@example.com"]);
    assert!(m[0].subject.contains("What happened in Acme, 1 Jan to 4 Jan") && m[0].text.contains("- Store: name\n") && m[0].text.contains("- By Ben\n"), "{}", m[0].text);
    // once, whoever asks again
    assert_eq!(p.sent().len(), 0);
    // if nothing happened there's none, and the next one is about the time since the last one that was looked at
    p.c.s.pass(7 * DAY);
    assert_eq!(p.sent().len(), 0);
    p.c.s.pass(HOUR);
    p.does(&p.c.ben, rename(&p.shop, "Shop"));
    // the server was off for three weeks: one mail and not three
    p.c.s.pass(21 * DAY);
    let m = p.sent();
    assert!(m.len() == 3 && m[0].subject.contains("11 Jan to 1 Feb"), "{}", m[0].subject);
    assert_eq!(p.sent().len(), 0);
    // whoever is out gets none
    p.c.s.pass(HOUR);
    // they were away for so long that they have to sign in again
    let [ann, ben] = ["Ann", "Ben"].map(|n| p.c.s.user(n));
    p.does(&ben, rename(&p.shop, "Store"));
    ann.send("DELETE", &p.c.at(&format!("/members/{}", p.c.cleo.id)), None).ok();
    p.c.s.pass(7 * DAY);
    assert_eq!(p.sent().len(), 2);
}

/// Only what each reader may see.
#[test]
fn everybody_only_reads_what_is_for_them() {
    let p = place("digests-rights");
    let q = p.c.ann.landscape(&p.c.o);
    p.c.ann.send("PATCH", &p.c.at(&format!("/members/{}", p.c.cleo.id)), Some(json!({ "grants": { q.as_str(): "none" } }))).ok();
    let x = p.c.ann.open(&q);
    x.does(rename(&x.id("Shop"), "Top secret")).ok();
    p.does(&p.c.ben, rename(&p.shop, "Store"));
    let of = |u: &User| p.preview(u, weekly(true))["text"].as_str().unwrap().to_string();
    assert!(of(&p.c.ann).contains("Top secret") && of(&p.c.ben).contains("Top secret"));
    assert!(!of(&p.c.cleo).contains("Top secret") && of(&p.c.cleo).contains("Store"));
    // what's put together already isn't sent if somebody's rights are taken before that
    p.set(&p.c.cleo, weekly(true)).ok();
    p.c.s.pass(4 * DAY);
    p.c.s.s.send_digests().unwrap();
    p.c.ann.send("PATCH", &p.c.at(&format!("/members/{}", p.c.cleo.id)), Some(json!({ "everywhere": "none" }))).ok();
    assert_eq!(p.c.mail().len(), 0);
}

/// All of its parts, and those that have nothing in them left out.
#[test]
fn a_digest_has_what_happened() {
    let p = place("digests-parts");
    let empty = p.preview(&p.c.ben, weekly(true));
    assert_eq!(empty["empty"], true);
    p.c.s.pass(HOUR);
    let env = Environment { id: "live".into(), name: "Live".into(), ..Default::default() };
    p.does(&p.c.ben, vec![Command::Put { record: Record::Environment(Arc::new(env)) }]);
    let d = Decision { id: "dec".into(), number: 3, title: "Use queues".into(), status: DecisionStatus::Accepted, ..Default::default() };
    p.does(&p.c.ben, vec![Command::Put { record: Record::Decision(Arc::new(d)) }]);
    // something that nothing leads to is a finding, and there was none like it before
    let root = p.c.ann.open(&p.c.l).p.model.domains.values().next().unwrap().root.clone();
    let domain = p.c.ann.open(&p.c.l).p.model.domains.keys().next().unwrap().clone();
    let lonely = Object { id: "lonely".into(), name: "Lonely island".into(), kind: ObjectKind::System, parent: Some(root), domain, description: "x".into(), ..Default::default() };
    p.does(&p.c.ben, vec![Command::Put { record: Record::Object(Arc::new(lonely)) }]);
    p.c.ben.send("POST", &format!("/landscapes/{}/releases", p.c.l), Some(json!({ "version": "v2.1", "objects": ["Shop"], "environment": "Live" }))).ok();
    p.c.s.pass(HOUR);
    p.c.ben.send("POST", &format!("/landscapes/{}/releases", p.c.l), Some(json!({ "version": "evil.com", "objects": ["Shop"], "environment": "Live", "status": "failed" }))).ok();
    p.c.ben.open(&p.c.l).ask(shared::Deed::NewDraft { id: Some("d".into()), name: "Gift cards".into(), description: String::new() }).ok();
    p.c.ben.open(&p.c.l).ask(shared::Deed::Change { draft: Some("d".into()), label: "x".into(), commands: rename(&p.shop, "Bazaar") }).ok();
    p.c.ben.send("PATCH", &format!("/landscapes/{}/proposals/d", p.c.l), Some(json!({ "ready": true }))).ok();
    let diagram = p.c.ann.open(&p.c.l).id("Business");
    let t = json!({ "id": new_id(), "anchor": { "diagram": diagram, "object": p.shop, "x": 1.0, "y": 0.0 }, "text": "Check the <@x> name http://evil.example.com/" });
    let t = p.c.ben.send("POST", &format!("/landscapes/{}/threads", p.c.l), Some(t)).ok();
    p.c.ben.send("PATCH", &format!("/landscapes/{}/threads/{}", p.c.l, t["id"].as_str().unwrap()), Some(json!({ "task": { "to": p.c.cleo.id, "day": "2027-01-05" } }))).ok();
    let text = p.preview(&p.c.cleo, weekly(true))["text"].as_str().unwrap().to_string();
    for part in [
        "What changed\n", "- Lonely island: new\n", "Decisions\n- 3· Use queues: accepted\n", "Proposals that wait for a review\n- Gift cards, by Ben, since 1 Jan\n", "Tasks that are due\n- 5 Jan: Check the ",
        "Releases\n- evil·com of Shop failed in Live, 1 Jan\n- v2.1 of Shop went live in Live, 1 Jan\n", "New findings\n",
    ] {
        assert!(text.contains(part) || part.contains("3· ") && text.contains(&part.replace("3· ", "3. ")), "{part}\n---\n{text}");
    }
    // nobody gets the server to send an address of theirs
    assert!(!text.contains("evil.example.com") && !text.contains("http://evil"), "{text}");
    // only some parts
    let mut some = weekly(true);
    some["parts"] = json!(["releases"]);
    let text = p.preview(&p.c.cleo, some)["text"].as_str().unwrap().to_string();
    assert!(text.contains("Releases") && !text.contains("What changed"));
    // with only what's one's own, Cleo has her task and what's about nothing in particular
    let text = p.preview(&p.c.cleo, weekly(false))["text"].as_str().unwrap().to_string();
    assert!(text.contains("Check the") && !text.contains("Lonely") && !text.contains("v2.1"), "{text}");
    p.c.cleo.send("PUT", &format!("/landscapes/{}/follows/object/{}", p.c.l, p.shop), Some(json!({ "how": "following" }))).ok();
    assert!(p.preview(&p.c.cleo, weekly(false))["text"].as_str().unwrap().contains("v2.1"));
}

/// One for a team goes to all in it, each of whom can end it for themselves with the address in the mail.
#[test]
fn a_team_has_one_and_each_can_end_it() {
    let p = place("digests-team");
    let team: Id = p.c.ann.send("POST", &p.c.at("/teams"), Some(json!({ "name": "Sales" }))).ok()["id"].as_str().unwrap().into();
    for u in [&p.c.ben, &p.c.cleo] {
        p.c.ann.send("PUT", &p.c.at(&format!("/teams/{team}/members/{}", u.id)), Some(json!({}))).ok();
    }
    p.does(&p.c.ann, vec![Command::Put { record: Record::Team(Arc::new(Team { id: team.clone(), name: "Sales".into(), ..Default::default() })) }]);
    p.does(&p.c.ann, vec![patch(Kind::Object, &p.shop, json!({ "teams": [team] }))]);
    let mut w = weekly(false);
    w["team"] = json!(team);
    // admins, and editors in the team. Who only looks reads it
    assert_eq!(p.c.each("PUT", &p.c.at("/digests"), Some(w.clone())), [200, 200, 403, 404]);
    assert_eq!(p.c.each("POST", &p.c.at("/digests/preview"), Some(w.clone())), [200, 200, 403, 404]);
    let list = p.c.cleo.get(&p.c.at("/digests")).ok();
    let d = &list["digests"][0];
    assert_eq!((list["digests"].as_array().unwrap().len(), d["name"].as_str(), d["reading"].as_bool(), d["mayChange"].as_bool()), (1, Some("Sales"), Some(true), Some(false)));
    assert!(list["zones"].as_array().unwrap().contains(&json!("Europe/Berlin")));
    p.c.s.pass(HOUR);
    p.does(&p.c.ann, rename(&p.shop, "Store"));
    p.c.s.pass(3 * DAY);
    let m = p.sent();
    assert_eq!(m.len(), 2, "Ann isn't in it");
    let mail = m.iter().find(|m| m.to == "cleo@example.com").unwrap();
    let end = mail.text.lines().find(|l| l.contains("/digest/")).unwrap().to_string();
    let end = format!("{}{}", p.c.s.address, &end[end.find("/digest/").unwrap()..]);
    // opening it ends nothing, however often a program does that
    for _ in 0..3 {
        let a = http("GET", &end, &[], None);
        assert!(a.status == 200 && a.text.contains("<form method=\"post\">") && a.header("cache-control") == Some("no-store"), "{}", a.text);
    }
    assert_eq!(p.c.cleo.get(&p.c.at("/digests")).ok()["digests"][0]["reading"], true);
    // of somebody else, or changed by a letter, it's nothing
    let other = end.replace(&p.c.cleo.id, &p.c.ben.id);
    let odd = format!("{}{}", &end[..end.len() - 1], if end.ends_with('0') { '1' } else { '0' });
    for a in [&other, &odd] {
        assert_eq!((http("GET", a, &[], None).status, http("POST", a, &[], Some(("application/x-www-form-urlencoded", b""))).status), (404, 404));
    }
    assert!(http("POST", &end, &[], Some(("application/x-www-form-urlencoded", b""))).text.contains("ended"));
    assert_eq!(http("POST", &end, &[], Some(("application/x-www-form-urlencoded", b""))).status, 200, "twice does no harm");
    p.c.s.pass(HOUR);
    p.does(&p.c.ann, rename(&p.shop, "Shop"));
    p.c.s.pass(7 * DAY);
    assert_eq!(p.sent().iter().map(|m| m.to.as_str()).collect::<Vec<_>>(), ["ben@example.com"]);
    // she can have it again
    let id = d["id"].as_str().unwrap();
    assert_eq!(p.c.each("PATCH", &p.c.at(&format!("/digests/{id}")), Some(json!({ "reading": true }))), [404, 204, 204, 404]);
    p.c.s.pass(HOUR);
    p.does(&p.c.ann, rename(&p.shop, "Store"));
    p.c.s.pass(7 * DAY);
    assert_eq!(p.sent().len(), 2);
    // with the team it's gone
    p.c.ann.send("DELETE", &p.c.at(&format!("/teams/{team}")), None);
    assert_eq!(p.c.s.s.store.db().query_row("SELECT count(*) FROM digests", [], |r| r.get::<_, i64>(0)).unwrap(), 0);
}

/// One's own is one's own: nobody else sees or changes it, and it can be tried out.
#[test]
fn it_can_be_tried_out() {
    let p = place("digests-try");
    p.does(&p.c.ben, rename(&p.shop, "Store"));
    p.set(&p.c.ben, weekly(true)).ok();
    assert_eq!(p.c.ann.get(&p.c.at("/digests")).ok()["digests"], json!([]));
    let id = p.c.ben.get(&p.c.at("/digests")).ok()["digests"][0]["id"].as_str().unwrap().to_string();
    assert_eq!([&p.c.ann, &p.c.cleo, &p.c.dan].map(|u| u.send("DELETE", &p.c.at(&format!("/digests/{id}")), None).status), [404, 404, 404]);
    // to oneself only, and not again and again
    let test = || p.c.ben.send("POST", &p.c.at("/digests/test"), Some(weekly(true))).status;
    assert_eq!((test(), test()), (204, 429));
    let m = p.c.mail();
    assert!(m.len() == 1 && m[0].to == "ben@example.com" && m[0].subject.starts_with("Trying out: ") && m[0].text.contains("Store"), "{m:?}");
    // setting it again changes the one there is
    let mut w = weekly(true);
    w["hour"] = json!(17);
    p.set(&p.c.ben, w).ok();
    let l = p.c.ben.get(&p.c.at("/digests")).ok();
    assert_eq!((l["digests"].as_array().unwrap().len(), &l["digests"][0]["hour"], l["digests"][0]["next"].as_i64()), (1, &json!(17), Some(at("2027-01-04T16:00:00Z"))));
    assert_eq!(p.c.ben.send("DELETE", &p.c.at(&format!("/digests/{id}")), None).status, 204);
    // where the server sends no mail there's none
    let mut c = p.c;
    let data = c.s.data.clone();
    if c.s.s.config.database.is_none() {
        c.s.s = excalipanel_service::Service::open(excalipanel_service::config::Config { mail: None, ..c.s.s.config.clone() }, Arc::new(|| START)).unwrap();
        let ben = c.ben.id.clone();
        let w: Wanted = serde_json::from_value(weekly(true)).unwrap();
        assert!(c.s.s.set_digest(&c.o, &ben, w).unwrap_err().to_string().contains("no mail"));
    }
    drop(data);
}

/// A real mail server gets a digest whole, with an address in it that still ends it.
#[test]
fn a_mail_server_gets_a_digest() {
    use excalipanel_service::mail::{Post, Smtp};
    use std::io::{BufRead, BufReader, Write};
    let p = place("digests-smtp");
    p.set(&p.c.cleo, weekly(true)).ok();
    p.c.s.pass(HOUR);
    p.does(&p.c.ben, rename(&p.shop, "Zoë's store. 📐"));
    p.c.s.pass(3 * DAY);
    let m = p.sent().pop().unwrap();
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let at = l.local_addr().unwrap();
    let got = std::thread::spawn(move || {
        let (s, _) = l.accept().unwrap();
        let mut out = s.try_clone().unwrap();
        let mut say = move |t: &str| out.write_all(format!("{t}\r\n").as_bytes()).unwrap();
        say("220 here");
        let (mut text, mut data) = (String::new(), false);
        for line in BufReader::new(s).lines().map_while(Result::ok) {
            match line.as_str() {
                "." if data => { data = false; say("250 taken") }
                _ if data => text += &(line + "\n"),
                "DATA" => { data = true; say("354 go on") }
                "QUIT" => { say("221 bye"); break }
                _ => say("250 fine"),
            }
        }
        text
    });
    let s = Smtp::new(&at.to_string(), None, "Excalipanel <diagrams@example.com>").unwrap();
    s.send("digest-1", &m).unwrap();
    drop(s);
    // put together again as a program for mail does
    let text = got.join().unwrap();
    let (head, body) = text.split_once("\n\n").unwrap();
    let body = if head.contains("base64") {
        use base64::Engine;
        String::from_utf8(base64::engine::general_purpose::STANDARD.decode(body.replace(['\r', '\n'], "")).unwrap()).unwrap()
    } else {
        let bytes = body.replace("=\n", "").into_bytes();
        let (mut out, mut i) = (vec![], 0);
        while i < bytes.len() {
            let hex = (bytes[i] == b'=' && head.contains("quoted-printable")).then(|| std::str::from_utf8(&bytes[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok())).flatten();
            out.push(hex.unwrap_or(bytes[i]));
            i += if hex.is_some() { 3 } else { 1 };
        }
        String::from_utf8(out).unwrap()
    };
    assert_eq!(body.replace("\r\n", "\n").trim(), m.text.trim());
    let end = body.lines().find(|l| l.contains("/digest/")).unwrap();
    let end = format!("{}{}", p.c.s.address, end[end.find("/digest/").unwrap()..].trim());
    assert_eq!(http("GET", &end, &[], None).status, 200);
}
