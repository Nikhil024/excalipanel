//! What teams were given (D13): everybody in one has it for as long as they're in it.

mod support;
use excalidraw_rs::model::new_id;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use support::User;
use support::company::{company, team};

/// D13: what a team was given everybody in it has, for as long as they're in it. The most of it and of what they have by themselves counts.
#[test]
fn what_a_team_was_given() {
    let c = company("team-access");
    c.s.join(&c.o, &c.eve, "editor", "none");
    let at = format!("/landscapes/{}", c.l);
    assert_eq!(c.eve.get(&at).status, 404);
    let orders = team(&c, "Orders", &[&c.eve, &c.cleo]);
    let give = |u: &User, a: Value| u.send("PUT", &format!("{at}/access/teams/{orders}"), Some(json!({ "access": a }))).status;
    assert_eq!([&c.ben, &c.cleo, &c.eve, &c.dan].map(|u| give(u, json!("edit"))), [403, 403, 404, 404]);
    assert_eq!([&c.ben, &c.cleo, &c.dan].map(|u| u.get(&format!("{at}/access")).status), [403, 403, 404]);
    assert_eq!(give(&c.ann, json!("edit")), 204);
    assert_eq!(c.eve.get(&at).ok()["access"], "edit");
    let shop = c.ann.open(&c.l).id("Shop");
    c.eve.open(&c.l).does(support::rename(&shop, "Store")).ok();
    // a viewer stays one, whatever their team has
    assert_eq!((c.cleo.get(&at).ok()["access"].clone(), c.cleo.open(&c.l).does(support::rename(&shop, "X")).status), (json!("view"), 403));
    // what she has by herself counts if it's more, and her team's if that is
    let own = |a: Value| c.ann.send("PATCH", &c.at(&format!("/members/{}", c.eve.id)), Some(json!({ "grants": { &c.l: a } }))).status;
    assert_eq!(own(json!("none")), 204);
    assert_eq!(c.eve.get(&at).ok()["access"], "edit");
    own(json!("edit"));
    give(&c.ann, json!("view"));
    assert_eq!(c.eve.get(&at).ok()["access"], "edit");
    own(Value::Null);
    assert_eq!(c.eve.get(&at).ok()["access"], "view");
    // it's told where it's given, and at each person, by what they have it
    let v = c.ann.get(&format!("{at}/access")).ok();
    let eve = v["people"].as_array().unwrap().iter().find(|p| p["name"] == "Eve").unwrap();
    assert_eq!((&eve["access"], &eve["why"]), (&json!("view"), &json!([{ "by": "team", "team": orders, "name": "Orders", "access": "view" }])));
    assert_eq!((&v["teams"][0]["name"], &v["teams"][0]["people"]), (&json!("Orders"), &json!(2)));
    let p = c.ann.get(&c.at("/people?q=Eve")).ok();
    assert_eq!(p[0]["byTeams"][&c.l], json!([{ "team": orders, "access": "view" }]));
    assert!(c.ben.get(&c.at("/people?q=Eve")).ok()[0]["byTeams"].is_null() && c.ben.get(&c.at("/teams")).ok()[0]["grants"].is_null(), "only admins are told");
    // by the team itself as well, and only for landscapes that are here
    let other = c.dan.landscape(&c.other);
    let patch = |v: Value| c.ann.send("PATCH", &c.at(&format!("/teams/{orders}")), Some(json!({ "grants": v })));
    assert_eq!(patch(json!({ &other: "edit" })).status, 404);
    assert_eq!(patch(json!({ &c.l: "edit" })).status, 204);
    assert_eq!(c.ann.get(&c.at("/teams")).ok()[0]["grants"], json!({ &c.l: "edit" }));
    // the log says what was given
    let log = c.ann.get(&c.at("/audit?most=300")).text;
    assert!(log.contains("landscape.access-changed") && log.contains("Orders"), "{log}");
}

/// Another landscape with the same in it is for the same teams, and one in another organization for none.
#[test]
fn copies_are_for_the_same_teams() {
    let c = company("team-copies");
    c.s.join(&c.o, &c.eve, "editor", "none");
    let orders = team(&c, "Orders", &[&c.eve]);
    c.ann.send("PUT", &format!("/landscapes/{}/access/teams/{orders}", c.l), Some(json!({ "access": "view" })));
    let copy = c.ann.send("POST", &format!("/landscapes/{}/duplicate", c.l), Some(json!({ "request": new_id() }))).ok()["id"].as_str().unwrap().to_string();
    assert_eq!(c.eve.get(&format!("/landscapes/{copy}")).ok()["access"], "view");
    let v1 = c.ann.program(&c.o, "P", "admin", &[]);
    let all: BTreeMap<String, String> = serde_json::from_value(v1.get(&format!("/organizations/{}/teams/{orders}", c.o)).ok()["grants"].clone()).unwrap();
    assert_eq!(all, [(c.l.clone(), "view".to_string()), (copy.clone(), "view".to_string())].into_iter().collect());
    let changed = v1.send("PATCH", &format!("/organizations/{}/teams/{orders}", c.o), Some(json!({ "grants": { &copy: null } }))).ok();
    assert_eq!(changed["grants"], json!({ &c.l: "view" }));
    assert_eq!(c.eve.get(&format!("/landscapes/{copy}")).status, 404);
}
