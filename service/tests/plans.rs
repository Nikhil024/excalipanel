//! E08: plans and bills, with play money. And that nothing of it is there otherwise.

mod support;
use excalidraw_rs::architecture::Kind;
use excalipanel_service::plans::Offer;
use serde_json::{Value, json};
use std::sync::Arc;
use support::company::*;
use support::*;

const OFFER: &str = r#"{"currency":"EUR","trialDays":14,"plans":[{"key":"small","name":"Small","editor":900,"admin":900,"landscapes":2},{"key":"large","name":"Large","editor":1500,"admin":2000}]}"#;

fn paying(name: &str) -> Company {
    company_with(name, |c| c.plans = Some(Arc::new(Offer::read(OFFER).unwrap())))
}

impl Company {
    fn bills(&self, u: &User) -> Value {
        u.get(&self.at("/bills")).ok()
    }

    /// Everybody again, as sessions end after a while.
    fn again(&mut self) {
        [self.ann, self.ben, self.cleo, self.dan] = ["Ann", "Ben", "Cleo", "Dan"].map(|n| self.s.user(n));
    }

    fn change(&self, u: &User) -> u16 {
        let x = u.open(&self.l);
        x.does(vec![patch(Kind::Object, &x.id("Shop"), json!({ "caption": excalidraw_rs::model::new_id() }))]).status
    }

    fn choose(&self, plan: &str, editors: i64, admins: i64) -> Answer {
        self.ann.send("PUT", &self.at("/bills/plan"), Some(json!({ "plan": plan, "editors": editors, "admins": admins })))
    }

    fn card(&self, c: &str) {
        assert_eq!(self.ann.send("PUT", &self.at("/bills/card"), Some(json!({ "card": c }))).status, 204);
    }
}

/// Somebody who runs a server for themselves never hears of it.
#[test]
fn without_plans_there_is_nothing_of_them() {
    let c = company("free");
    assert_eq!(c.ann.get("/about").ok()["plans"], false);
    assert_eq!(c.each("GET", &c.at("/bills"), None), [404; 4]);
    c.s.pass(12 * DAY);
    for i in 0..5 {
        c.ann.landscape(&c.o);
        let u = c.s.user(&format!("Person {i}"));
        c.s.join(&c.o, &u, "viewer", "view");
        assert_eq!(c.ann.send("PATCH", &c.at(&format!("/members/{}", u.id)), Some(json!({ "role": "editor" }))).status, 204);
    }
    assert_eq!(c.s.s.renew().unwrap(), 0);
    // and that it was there once doesn't matter once it isn't any more
    let mut c = paying("once");
    c.s.pass(20 * DAY);
    c.again();
    assert_eq!(c.change(&c.ben), 403);
    let config = excalipanel_service::config::Config { plans: None, ..c.s.s.config.clone() };
    let t = c.s.time.clone();
    power_cut(&config.data);
    let s = excalipanel_service::Service::open(config, Arc::new(move || t.load(std::sync::atomic::Ordering::SeqCst))).unwrap();
    c.s.serve(s);
    assert_eq!(c.change(&c.ben), 200);
}

/// The acceptance test: somebody who sees bills can't change models by that.
#[test]
fn whoever_sees_bills_sees_nothing_else_by_that() {
    let c = paying("bills");
    assert_eq!(c.each("GET", &c.at("/bills"), None), [200, 403, 403, 404]);
    c.card("works");
    c.choose("small", 1, 1).ok();
    assert_eq!(c.ann.send("PUT", &c.at("/bills/people"), Some(json!({ "people": [c.dan.id] }))).status, 400, "only somebody who's in there");
    assert_eq!(c.ann.send("PUT", &c.at("/bills/people"), Some(json!({ "people": [c.cleo.id] }))).status, 204);
    let v = c.bills(&c.cleo);
    assert_eq!((v["invoices"].as_array().unwrap().len(), &v["invoices"][0]["total"], &v["mayChange"]), (1, &json!(1800), &json!(false)));
    // a viewer as before, for models and for bills
    assert_eq!(c.change(&c.cleo), 403);
    for (m, p, b) in [("PUT", "/bills/plan", json!({ "plan": "small", "editors": 1, "admins": 1 })), ("DELETE", "/bills/plan", json!({})), ("PUT", "/bills/card", json!({ "card": "x" })), ("PUT", "/bills/people", json!({ "people": [] })), ("POST", "/bills/plan/keep", json!({}))] {
        assert_eq!(c.each(m, &c.at(p), Some(b))[1..], [403, 403, 404], "{m} {p}");
    }
    assert_eq!(c.cleo.get(&c.at("/audit")).status, 403);
    // looking after them is one more thing, and still nothing else: neither models, nor naming others
    c.ann.send("PUT", &c.at("/bills/people"), Some(json!({ "people": [c.cleo.id], "managers": [c.cleo.id] })));
    let v = c.bills(&c.cleo);
    assert_eq!((&v["mayChange"], &v["mayName"], &v["managers"]), (&json!(true), &json!(false), &json!([c.cleo.id])));
    // the one that was tried above is declined
    c.card("works");
    let a = c.cleo.send("PUT", &c.at("/bills/plan"), Some(json!({ "plan": "small", "editors": 2, "admins": 1 })));
    assert_eq!(a.status, 200, "{}", a.text);
    assert_eq!(c.cleo.send("PUT", &c.at("/bills/people"), Some(json!({ "people": [c.cleo.id, c.ben.id] }))).status, 403);
    assert_eq!((c.change(&c.cleo), c.cleo.get(&c.at("/audit")).status), (403, 403));
    // whoever leaves doesn't see them any more
    c.ann.send("DELETE", &c.at(&format!("/members/{}", c.cleo.id)), None);
    assert_eq!(c.cleo.get(&c.at("/bills")).status, 404);
    // a key doesn't spend money
    let p = c.ann.program(&c.o, "All", "admin", &[]);
    assert_eq!(http("PUT", &format!("{}/api{}", c.s.address, c.at("/bills/plan")), &[("authorization", &format!("Bearer {}", p.key))], Some(("application/json", br#"{"plan":"large","editors":9,"admins":9}"#))).status, 401);
}

#[test]
fn seats_are_counted() {
    let c = paying("seats");
    // in a trial everybody has one
    let eve = |role: &str| c.ann.send("PATCH", &c.at(&format!("/members/{}", c.eve.id)), Some(json!({ "role": role })));
    c.s.join(&c.o, &c.eve, "viewer", "view");
    assert_eq!((eve("editor").status, eve("viewer").status), (204, 204));
    assert_eq!(c.choose("small", 1, 1).status, 409, "there's no card yet");
    c.card("works");
    assert_eq!(c.choose("small", 0, 1).status, 409, "Ben would have none");
    assert_eq!((c.choose("small", 1, 0).status, c.choose("tiny", 1, 1).status), (400, 400));
    c.choose("small", 1, 1).ok();
    let a = eve("editor");
    assert!(a.status == 409 && a.text.contains("no seat for another editor"), "{}", a.text);
    assert_eq!(eve("admin").status, 409);
    // one more is there at once, and costs what's left of the time
    c.s.pass(10 * DAY);
    let v = c.choose("small", 2, 1).ok();
    assert_eq!((&v["invoices"][0]["total"], &v["seats"]["editors"], v["invoices"].as_array().unwrap().len()), (&json!(600), &json!(2), 2));
    assert_eq!(eve("editor").status, 204);
    // two landscapes are what there's room for
    c.ann.landscape(&c.o);
    let v: Value = serde_json::from_str(&excalidraw_rs::architecture_ui::example().to_file()).unwrap();
    let a = c.ann.send("POST", &c.at("/landscapes"), Some(json!({ "request": "x", "project": v })));
    assert!(a.status == 409 && a.text.contains("room for 2 landscapes"), "{}", a.text);
    // a dearer plan is there at once as well: 2 × 1500 + 2000 instead of 3 × 900, for 20 of 30 days
    let v = c.choose("large", 2, 1).ok();
    assert_eq!((&v["invoices"][0]["total"], &v["plan"]), (&json!(1533), &json!("large")));
    c.ann.landscape(&c.o);
    assert_eq!(c.choose("small", 2, 1).status, 409, "there are too many landscapes for it now");
    // fewer seats begin with the next period
    assert_eq!(c.choose("large", 1, 1).status, 409);
    eve("viewer").ok();
    let v = c.choose("large", 1, 1).ok();
    assert_eq!((&v["seats"]["editors"], &v["next"]["editors"]), (&json!(2), &json!(1)));
    c.s.pass(20 * DAY);
    assert_eq!((c.s.s.renew().unwrap(), c.s.s.renew().unwrap()), (1, 0), "each is paid once");
    let ann = c.s.user("Ann");
    let v = c.bills(&ann);
    assert_eq!((&v["seats"]["editors"], &v["invoices"][0]["total"], &v["next"]), (&json!(1), &json!(3500), &Value::Null));
    let numbers: Vec<i64> = v["invoices"].as_array().unwrap().iter().map(|i| i["number"].as_i64().unwrap()).collect();
    assert_eq!(numbers, [4, 3, 2, 1], "none is missing");
}

/// The other half of the acceptance test: when a trial ends, nothing is lost.
#[test]
fn a_trial_ends_without_a_loss() {
    let mut c = paying("trial");
    let r = c.ben.open(&c.l);
    let before = excalipanel_service::jobs::counts(&c.s.s.store, &c.l, None).unwrap();
    let p = c.ann.program(&c.o, "Writes", "write", &[]);
    assert_eq!(c.bills(&c.ann)["state"], "trial");
    let news = c.cleo.listen(&c.l, r.seq);
    news.wait("ready");
    c.s.pass(14 * DAY + 1);
    c.again();
    assert_eq!(c.bills(&c.ann)["state"], "over");
    // nothing can be changed, by nobody and nothing
    let a = r.user.clone();
    let a = User { token: c.ben.token.clone(), ..a };
    let x = a.open(&c.l).does(vec![patch(Kind::Object, &r.id("Shop"), json!({ "caption": "No" }))]);
    assert!(x.status == 403 && x.text.contains("Nothing is lost"), "{}", x.text);
    assert_eq!(c.change(&c.ann), 403, "nor by an admin");
    let shop = r.id("Shop");
    assert_eq!(p.send("PATCH", &format!("/landscapes/{}/objects/{shop}", c.l), Some(json!({ "caption": "No" }))).status, 403);
    let v: Value = serde_json::from_str(&excalidraw_rs::architecture_ui::example().to_file()).unwrap();
    assert_eq!(c.ann.send("POST", &c.at("/landscapes"), Some(json!({ "request": "x", "project": v }))).status, 403);
    // but all of it can be looked at and taken along
    assert_eq!(c.ann.get(&c.at("/landscapes")).ok()[0]["access"], "view", "the app shows it as one to look at");
    for path in ["project", "file", "export"] {
        assert_eq!(c.ben.get(&format!("/landscapes/{}/{path}", c.l)).status, 200, "{path}");
    }
    c.s.pass(100 * DAY);
    c.again();
    assert_eq!(excalipanel_service::jobs::counts(&c.s.s.store, &c.l, None).unwrap(), before);
    // and once there's a plan it goes on
    c.card("works");
    c.choose("small", 1, 1).ok();
    assert_eq!((c.change(&c.ben), c.change(&c.ann)), (200, 200));
}

/// A card that doesn't work any more isn't the end at once, and is tried again.
#[test]
fn paying_can_fail() {
    let mut c = paying("failing");
    c.card("declined");
    let a = c.choose("small", 1, 1);
    assert!(a.status == 409 && a.text.contains("declined"), "{}", a.text);
    assert_eq!((c.bills(&c.ann)["invoices"].as_array().unwrap().len(), c.bills(&c.ann)["state"].as_str()), (0, Some("trial")), "nothing was changed");
    c.card("works");
    c.choose("small", 1, 1).ok();
    c.card("declined");
    c.s.pass(30 * DAY + 1);
    c.s.s.renew().unwrap();
    c.again();
    assert_eq!((c.bills(&c.ann)["state"].as_str(), c.change(&c.ben)), (Some("failing"), 200));
    c.s.pass(13 * DAY);
    c.s.s.renew().unwrap();
    assert_eq!(c.change(&c.ben), 200);
    c.s.pass(DAY);
    c.again();
    assert_eq!((c.bills(&c.ann)["state"].as_str(), c.change(&c.ben)), (Some("over"), 403));
    c.card("works");
    c.choose("small", 1, 1).ok();
    assert_eq!(c.change(&c.ben), 200);
    // whoever ends it has it until what's paid for is over
    c.ann.send("DELETE", &c.at("/bills/plan"), None);
    assert_eq!((c.bills(&c.ann)["state"].as_str(), c.change(&c.ben)), (Some("ending"), 200));
    c.s.pass(31 * DAY + 1);
    c.s.s.renew().unwrap();
    c.again();
    assert_eq!((c.bills(&c.ann)["state"].as_str(), c.change(&c.ben), c.bills(&c.ann)["invoices"].as_array().unwrap().len()), (Some("over"), 403, 2));
}

/// Whom an identity provider sends gets in without a seat, only to look.
#[test]
fn nobody_is_kept_from_signing_in() {
    let c = paying("sent");
    let idp = c.with_sso();
    c.ann.send("PATCH", &c.at("/sso"), Some(json!({ "rules": { "days": 7, "join": true, "role": "editor", "everywhere": "edit", "groups": [] } }))).ok();
    c.card("works");
    c.choose("small", 1, 1).ok();
    let finn = c.s.by_sso(&c.o, &idp.says(&c.s, &c.o, "finn@example.com", "Finn")).unwrap();
    let role = |u: &User| c.ann.get(&c.at("/members")).ok().as_array().unwrap().iter().find(|m| m["user"] == u.id.as_str()).unwrap()["role"].clone();
    assert_eq!((role(&finn), role(&c.ben)), (json!("viewer"), json!("editor")));
}
