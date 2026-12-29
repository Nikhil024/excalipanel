//! What's looked at and changed, and by whom (C17).

mod support;
use excalidraw_rs::architecture::*;
use excalipanel_service::activity::{DAYS, day_of};
use serde_json::{Value, json};
use support::company::*;
use support::*;

fn open(u: &User, l: &str, id: &str) -> u16 {
    u.send("POST", &format!("/landscapes/{l}/views"), Some(json!({ "item": id }))).status
}

fn used(c: &Company, u: &User, q: &str) -> Value {
    u.get(&c.at(&format!("/activity?{q}"))).ok()
}

fn of<'a>(v: &'a Value, list: &str, id: &str) -> &'a Value {
    v[list].as_array().unwrap().iter().find(|x| x["id"] == id).unwrap_or(&Value::Null)
}

fn move_on(u: &User, l: &str, id: &str, x: f64) {
    let p = u.open(l);
    let at = p.p.model.diagrams[id].placements.keys().next().unwrap().clone();
    p.does(vec![patch(Kind::Diagram, id, json!({ "placements": { &at: { "x": x } } }))]).ok();
}

/// C17: looking is a view, changing is a change, and neither is the other. Staying, and other tabs, aren't more.
#[test]
fn a_second_viewer_only_adds_views() {
    let c = company("views");
    let on = c.ann.open(&c.l).id("Business");
    assert_eq!(open(&c.ben, &c.l, &on), 204);
    move_on(&c.ben, &c.l, &on, 3.0);
    let v = used(&c, &c.ann, "");
    let (seen, changed) = (of(&v, "viewed", &on), of(&v, "changed", &on));
    assert_eq!((seen["views"].as_i64(), seen["viewers"].as_i64(), changed["changes"].as_i64()), (Some(1), Some(1), Some(1)));
    assert_eq!((changed["changedBy"][0]["name"].as_str(), changed["name"].as_str(), changed["kind"].as_str()), (Some("Ben"), Some("Business"), Some("diagram")));
    c.s.pass(1000);
    assert_eq!(open(&c.cleo, &c.l, &on), 204);
    let after = used(&c, &c.ann, "");
    let now = of(&after, "viewed", &on);
    assert_eq!((now["views"].as_i64(), now["viewers"].as_i64()), (Some(2), Some(2)));
    assert_eq!((&now["changes"], &now["lastChanged"], &now["changedBy"]), (&seen["changes"], &seen["lastChanged"], &seen["changedBy"]));
    // another tab, and one that stays open the whole day and says so each time it's connected again
    for _ in 0..50 {
        assert_eq!(open(&c.cleo, &c.l, &on), 204);
        c.s.pass(20 * 60_000);
    }
    assert_eq!(of(&used(&c, &c.ann, ""), "viewed", &on)["views"], 2);
    // coming back later is another one
    c.s.pass(60 * 60_000);
    open(&c.cleo, &c.l, &on);
    assert_eq!(of(&used(&c, &c.ann, ""), "viewed", &on)["views"], 3);
    // what isn't there, or isn't for them, counts for nothing. Neither does something that isn't a diagram or a flow
    let shop = c.ann.open(&c.l).id("Shop");
    assert_eq!((open(&c.cleo, &c.l, "nothing"), open(&c.cleo, &c.l, &shop), open(&c.dan, &c.l, &on)), (404, 404, 404));
    // who looked is only for admins
    assert_eq!(of(&used(&c, &c.ann, ""), "viewed", &on)["viewedBy"].as_array().unwrap().len(), 2);
    assert_eq!(of(&used(&c, &c.ben, ""), "viewed", &on).get("viewedBy"), None);
}

/// C17: the days are those that the app has, changes are counted once, and what the server does by itself isn't anybody's.
#[test]
fn days_are_as_in_the_app() {
    let c = company("days");
    let on = c.ann.open(&c.l).id("Business");
    // the example has a flow, which counts by itself
    let x = c.ann.open(&c.l);
    let flow = x.p.model.flows.keys().next().unwrap().clone();
    for (back, times) in [(100, 1), (40, 1), (20, 2), (5, 1), (1, 3), (0, 1)] {
        c.s.time.store(START - back * DAY, std::sync::atomic::Ordering::SeqCst);
        for i in 0..times {
            let user = c.s.s.add_session(&c.ben.id, "x").unwrap();
            let ben = User { token: user, ..c.ben.clone() };
            move_on(&ben, &c.l, &on, (back * 10 + i) as f64);
            assert_eq!(open(&ben, &c.l, &on), 204);
        }
    }
    let ann = User { token: c.s.s.add_session(&c.ann.id, "x").unwrap(), ..c.ann.clone() };
    let counts = || ["today", "yesterday", "week", "month", "all"].map(|r| of(&used(&c, &ann, &format!("range={r}")), "changed", &on)["changes"].as_i64().unwrap_or(0));
    assert_eq!(counts(), [1, 3, 5, 7, 9]);
    assert_eq!(counts(), [1, 3, 5, 7, 9], "looking doesn't count them again");
    let views = |r: &str| of(&used(&c, &ann, &format!("range={r}")), "viewed", &on)["views"].as_i64().unwrap_or(0);
    assert_eq!((views("today"), views("yesterday"), views("month"), views("all")), (1, 1, 4, 6));
    // after 90 days it isn't known any more who it was, but how much
    assert!(c.s.s.fold_activity().unwrap() > 0);
    let old: String = c.s.s.store.db().query_row("SELECT group_concat(user || day) FROM activity WHERE day < ?", [day_of(START) - DAYS], |r| r.get(0)).unwrap();
    assert_eq!(old.replace(',', ""), "00");
    assert_eq!((counts(), views("all"), c.s.s.fold_activity().unwrap()), ([1, 3, 5, 7, 9], 6, 0));
    // the flow by itself
    open(&ann, &c.l, &flow);
    let v = used(&c, &ann, "range=today");
    assert_eq!((of(&v, "viewed", &flow)["kind"].as_str(), of(&v, "changed", &flow)), (Some("flow"), &Value::Null));
    c.s.s.hub.by_itself(&c.l, |s| {
        let place = s.model().diagrams[&on].placements.keys().next().unwrap().clone();
        s.run("By itself", None, vec![patch(Kind::Diagram, &on, json!({ "placements": { &place: { "x": 1234.0 } } }))]).map(drop).map_err(Into::into)
    }).unwrap();
    assert_eq!(counts(), [1, 3, 5, 7, 9]);
    assert_eq!(ann.get(&c.at("/activity?range=century")).status, 400);
}

/// C17: what somebody may not see is in no list, no ranking and no recents, and filters leave out the rest.
#[test]
fn restricted_things_are_in_no_ranking() {
    let c = company("restricted");
    let mut p = excalidraw_rs::architecture_ui::example();
    std::sync::Arc::make_mut(&mut p.model.landscape).name = "Secret merger".into();
    let hidden = c.ann.publish(&c.o, &p);
    let on = c.ann.open(&c.l).id("Business");
    let secret = c.ann.open(&hidden).id("Business");
    for u in [&c.ann, &c.ben, &c.cleo] {
        assert_eq!(open(u, &hidden, &secret), 204);
    }
    move_on(&c.ann, &hidden, &secret, 1.0);
    c.s.pass(1000);
    open(&c.cleo, &c.l, &on);
    let recents = |u: &User| u.get("/recents").ok();
    assert_eq!(recents(&c.cleo).as_array().unwrap().len(), 2);
    assert_eq!((recents(&c.cleo)[0]["landscape"].as_str(), recents(&c.ben).as_array().unwrap().len()), (Some(c.l.as_str()), 1));
    assert_eq!(c.ann.send("PATCH", &c.at(&format!("/members/{}", c.cleo.id)), Some(json!({ "grants": { &hidden: "none" } }))).status, 204);
    for path in [c.at("/activity?"), c.at("/activity?range=today&most=1000"), c.at("/news"), "/recents".into(), format!("/recents?organization={}", c.o)] {
        let text = c.cleo.get(&path).ok().to_string();
        assert!(!text.contains("Secret") && !text.contains(&hidden), "{path}: {text}");
    }
    assert_eq!((c.cleo.get(&c.at(&format!("/activity?landscape={hidden}"))).status, open(&c.cleo, &hidden, &secret)), (404, 404));
    assert_eq!(["/activity", "/news"].map(|p| c.dan.get(&c.at(p)).status), [404; 2]);
    // the numbers of others don't show what they did elsewhere either
    assert_eq!(used(&c, &c.cleo, "")["viewed"].as_array().unwrap().len(), 1);
    // by landscape and by domain
    let one = used(&c, &c.ann, &format!("landscape={hidden}"));
    assert_eq!((one["viewed"].as_array().unwrap().len(), of(&one, "viewed", &secret)["views"].as_i64()), (1, Some(3)));
    let m = c.ann.open(&c.l).p.model;
    let (here, other) = (m.objects[&m.diagrams[&on].scope].domain.clone(), "nothing");
    assert_eq!((used(&c, &c.ann, &format!("domain={here}"))["viewed"].as_array().unwrap().len(), used(&c, &c.ann, &format!("domain={other}"))["viewed"].as_array().unwrap().len()), (1, 0));
    assert!(c.ann.get(&c.at("/news")).ok().to_string().contains("Secret merger"));
    // something that was deleted since isn't listed
    let x = c.ann.open(&c.l);
    x.does(vec![Command::Delete { kind: Kind::Diagram, id: on.clone() }]).ok();
    assert_eq!((used(&c, &c.cleo, "")["viewed"].clone(), recents(&c.cleo)), (json!([]), json!([])));
}
