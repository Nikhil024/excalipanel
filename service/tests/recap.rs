//! E09: a look back at a year, for whoever asked for it.

mod support;
use excalidraw_rs::architecture::Kind;
use serde_json::json;
use support::company::*;
use support::*;

impl Company {
    fn wants(&self, u: &User, on: bool) {
        assert_eq!(u.send("PATCH", "/me", Some(json!({ "preferences": { "recap": on } }))).status, 204);
    }

    fn back_at(&self, u: &User, year: i32) -> Answer {
        u.get(&self.at(&format!("/recap?year={year}")))
    }

    fn again(&mut self) {
        [self.ann, self.ben, self.cleo, self.dan] = ["Ann", "Ben", "Cleo", "Dan"].map(|n| self.s.user(n));
    }
}

fn looks(u: &User, l: &str) {
    let on = u.open(l).id("Business");
    assert_eq!(u.send("POST", &format!("/landscapes/{l}/views"), Some(json!({ "item": on }))).status, 204);
}

fn changes(u: &User, l: &str) {
    let x = u.open(l);
    x.does(vec![patch(Kind::Diagram, &x.id("Business"), json!({ "description": excalidraw_rs::model::new_id() }))]).ok();
}

/// The acceptance test: what's told is what was counted while it was done, without what somebody may not see.
#[test]
fn totals_are_those_of_the_year() {
    let mut c = company("recap");
    let hidden = c.ann.landscape(&c.o);
    c.ann.send("PATCH", &c.at(&format!("/members/{}", c.cleo.id)), Some(json!({ "grants": { &hidden: "none" } })));
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "recap": true } }))).ok();
    c.wants(&c.ben, true);
    c.wants(&c.cleo, true);
    // each month of 2027: Ben changes and looks, Cleo looks, and Ann does the same where Cleo may not look
    let (mut ben, mut all) = ([0, 0], [0, 0]);
    for m in 0..12 {
        for _ in 0..=m % 3 {
            changes(&c.ben, &c.l);
            changes(&c.ann, &hidden);
            ben[1] += 1;
            all[1] += 1;
        }
        looks(&c.ben, &c.l);
        looks(&c.cleo, &c.l);
        looks(&c.ann, &hidden);
        ben[0] += 1;
        all[0] += 2;
        for _ in 0..3 {
            c.s.pass(10 * DAY);
            // what's older than 90 days is put together on the way
            c.s.s.fold_activity().unwrap();
        }
        c.again();
    }
    let two = |n: [i32; 2]| json!({ "views": n[0], "changes": n[1] });
    let v = c.back_at(&c.ben, 2027).ok();
    let hidden_too = [all[0] + 12, all[1] * 2];
    assert_eq!((&v["all"], &v["yours"]), (&two(hidden_too), &two(ben)));
    let v = c.back_at(&c.cleo, 2027).ok();
    assert_eq!((&v["all"], &v["yours"], v["landscapes"].as_array().unwrap().len()), (&two(all), &two([12, 0]), 1), "she can't look at the other one, so it isn't in there");
    // nobody is named
    let s = v.to_string();
    assert!(!s.contains("Ben") && !s.contains(&c.ben.id) && !s.contains(&hidden));
    // another year is another one
    c.s.pass(10 * DAY);
    c.again();
    changes(&c.ben, &c.l);
    assert_eq!(c.back_at(&c.ben, 2028).ok()["yours"], two([0, 1]));
    let v = c.back_at(&c.ben, 2027).ok();
    assert_eq!((&v["yours"], &v["over"]), (&two(ben), &json!(true)));
    assert_eq!(c.back_at(&c.ben, 2031).status, 400);
}

/// It isn't there for whoever didn't ask for it, and what's kept of who did what goes once they don't want it any more.
#[test]
fn only_for_whoever_wants_it() {
    let mut c = company("recap-off");
    looks(&c.ben, &c.l);
    c.wants(&c.ben, true);
    assert_eq!(c.back_at(&c.ben, 2027).status, 404, "the organization didn't");
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "recap": true } }))).ok();
    assert_eq!([&c.ben, &c.ann, &c.cleo, &c.dan].map(|u| c.back_at(u, 2027).status), [200, 404, 404, 404], "Ann and Cleo didn't, and Dan isn't there");
    c.s.pass(100 * DAY);
    c.s.s.fold_activity().unwrap();
    let whose = |c: &Company| -> Vec<String> {
        let db = c.s.s.store.db();
        let mut q = db.prepare("SELECT DISTINCT user FROM years ORDER BY user").unwrap();
        let l = q.query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect();
        l
    };
    assert_eq!(whose(&c), [c.ben.id.clone()]);
    c.again();
    c.wants(&c.ben, false);
    assert_eq!((whose(&c), c.back_at(&c.ben, 2027).status), (vec![String::new()], 404));
}
