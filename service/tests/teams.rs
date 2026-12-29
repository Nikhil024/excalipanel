//! Teams of an organization, and what they own in its landscapes (C08).

mod support;
use excalidraw_rs::architecture::*;
use serde_json::{Value, json};
use std::sync::Arc;
use support::company::*;
use support::*;

fn team(c: &Company, name: &str, members: &[&User]) -> Id {
    let id: Id = c.ann.send("POST", &c.at("/teams"), Some(json!({ "name": name, "color": "#1971c2" }))).ok()["id"].as_str().unwrap().into();
    for u in members {
        assert_eq!(c.ann.send("PUT", &c.at(&format!("/teams/{id}/members/{}", u.id)), None).status, 204);
    }
    id
}

/// The record of a team, as a landscape has it.
fn record(id: &str, name: &str) -> Command {
    Command::Put { record: Record::Team(Arc::new(Team { id: id.into(), name: name.into(), color: "#1971c2".into(), ..Default::default() })) }
}

/// Has teams own an object, and locks it.
fn own(c: &Company, l: &str, object: &str, teams: &[(&str, &str)]) -> Id {
    let x = c.ann.open(l);
    let id = x.id(object);
    let mut all: Vec<Command> = teams.iter().filter(|t| !x.p.model.teams.contains_key(t.0)).map(|t| record(t.0, t.1)).collect();
    all.push(patch(Kind::Object, &id, json!({ "teams": teams.iter().map(|t| t.0).collect::<Vec<_>>(), "locked": true })));
    x.does(all).ok();
    id
}

/// C08: only admins make, change and fill teams. Everybody can find who owns something, without mail addresses.
#[test]
fn viewers_find_owners_and_change_nothing() {
    let c = company("owners");
    let pay = team(&c, "Payments", &[&c.ben, &c.cleo]);
    let shop = own(&c, &c.l, "Shop", &[(&pay, "Payments")]);
    let one = c.at(&format!("/teams/{pay}"));
    let name = || Some(json!({ "name": "Mine" }));
    for (method, path, body) in [
        ("POST", c.at("/teams"), name()), ("PATCH", one.clone(), name()), ("DELETE", one.clone(), None), ("PUT", format!("{one}/members/{}", c.cleo.id), None),
        ("DELETE", format!("{one}/members/{}", c.ben.id), None), ("GET", c.at(&format!("/removal?team={pay}")), None),
    ] {
        assert_eq!([&c.ben, &c.cleo, &c.dan].map(|u| u.send(method, &path, body.clone()).status), [403, 403, 404], "{method} {path}");
    }
    // by way of another organization neither
    let around = format!("/organizations/{}/teams/{pay}", c.other);
    assert_eq!((c.dan.send("PATCH", &around, name()).status, c.dan.send("DELETE", &around, None).status, c.dan.send("PUT", &format!("{around}/members/{}", c.dan.id), None).status), (404, 404, 404));
    assert_eq!(c.ann.send("PUT", &format!("{one}/members/{}", c.dan.id), None).status, 404, "only people of the organization");
    let found = c.cleo.get(&c.at("/owners?q=shop")).ok();
    let it = found.as_array().unwrap().iter().find(|x| x["id"] == shop.as_str()).unwrap();
    assert_eq!((&it["teams"], &it["locked"]), (&json!([{ "id": pay, "name": "Payments" }]), &json!(true)));
    for path in [c.at("/teams"), c.at("/owners?q=shop"), format!("{one}/owns"), format!("/landscapes/{}/teams", c.l)] {
        let text = c.cleo.get(&path).ok().to_string();
        assert!(!text.contains('@') && (text.contains("Payments") || text.contains("Shop")), "{path}: {text}");
        assert_eq!(c.dan.get(&path).status, 404, "{path}");
    }
    assert!(c.cleo.get(&c.at("/teams")).ok().to_string().contains("Ben"));
    assert_eq!(c.ann.get(&c.at("/teams")).ok()[0]["members"][0]["email"], "ben@example.com");
    // what somebody may not see isn't told of either
    let hidden = c.ann.landscape(&c.o);
    own(&c, &hidden, "Shop", &[(&pay, "Payments")]);
    c.ann.send("PATCH", &c.at(&format!("/members/{}", c.cleo.id)), Some(json!({ "grants": { &hidden: "none" } })));
    let owns = |u: &User| u.get(&format!("{one}/owns")).ok().as_array().unwrap().len();
    assert_eq!((owns(&c.ann), owns(&c.cleo)), (2, 1));
    assert!(!c.cleo.get(&c.at("/owners?q=shop")).ok().to_string().contains(&hidden));
    // names are apart, and colors are colors
    let add = |v: Value| c.ann.send("POST", &c.at("/teams"), Some(v)).status;
    assert_eq!([json!({ "name": " payments " }), json!({ "name": "" }), json!({}), json!({ "name": "X", "color": "red;}" })].map(add), [409, 400, 400, 400]);
}

/// C08: whoever is put into a team can change what it owns at once, and not any more once they're out.
#[test]
fn members_open_locks() {
    let c = company("members");
    let pay = team(&c, "Payments", &[]);
    let shop = own(&c, &c.l, "Shop", &[(&pay, "Payments")]);
    let change = |to: &str| c.ben.open(&c.l).does(rename(&shop, to)).status;
    let e = c.ben.listen(&c.l, 1);
    e.wait("ready");
    assert_eq!(change("A"), 422);
    let member = c.at(&format!("/teams/{pay}/members/{}", c.ben.id));
    assert_eq!(c.ann.send("PUT", &member, None).status, 204);
    e.wait("access");
    assert_eq!(change("B"), 200);
    assert_eq!((c.ann.send("DELETE", &member, None).status, change("C")), (204, 422));
    // out of the organization is out of its teams
    c.ann.send("PUT", &member, None);
    c.ann.send("DELETE", &c.at(&format!("/members/{}", c.ben.id)), None);
    c.s.join(&c.o, &c.ben, "editor", "edit");
    assert_eq!(change("D"), 422);
}

/// C08: a new name reaches each landscape, noted under who gave it, and nobody but admins changes it there.
#[test]
fn a_team_has_one_name() {
    let c = company("rename");
    let pay = team(&c, "Payments", &[&c.ben]);
    let second = c.ann.landscape(&c.o);
    let without = c.ann.landscape(&c.o);
    for l in [&c.l, &second] {
        own(&c, l, "Shop", &[(&pay, "Payments")]);
    }
    let e = c.cleo.listen(&second, 1);
    e.wait("ready");
    assert_eq!(c.ann.send("PATCH", &c.at(&format!("/teams/{pay}")), Some(json!({ "name": "Money" }))).status, 204);
    e.wait("change");
    for l in [&c.l, &second] {
        let p = c.ann.open(l).p;
        let last = p.journal.last().unwrap();
        assert_eq!((p.model.teams[&pay].name.as_str(), last.author.as_str(), last.detail.as_str()), ("Money", "Ann", "Rename team Payments to Money"));
    }
    assert_eq!(c.ann.open(&without).seq, 0, "those that don't know it are left alone");
    // an editor, though in the team, can't have it be called something else or be gone in one landscape
    let mine = c.ben.open(&c.l);
    for bad in [vec![patch(Kind::Team, &pay, json!({ "name": "Ben's" }))], vec![Command::Delete { kind: Kind::Team, id: pay.clone() }]] {
        let no = mine.does(bad);
        assert_eq!((no.status, no.json["wrong"]["id"].as_str()), (422, Some(pay.as_str())));
    }
    // nor in a proposal that's merged
    mine.ask(shared::Deed::NewDraft { id: None, name: "Sly".into(), description: String::new() }).ok();
    let mut x = c.ben.open(&c.l);
    let d = x.p.drafts[0].id.clone();
    x.ask(shared::Deed::Change { draft: Some(d.clone()), label: "x".into(), commands: vec![patch(Kind::Team, &pay, json!({ "name": "Ben's" }))] }).ok();
    x.refresh();
    assert_eq!(x.ask(shared::Deed::Merge { id: None, draft: d, choices: vec![], reviewed: (x.p.revision, x.p.drafts[0].revision) }).status, 422);
    // but he can have a landscape know one, exactly as it is, and has teams of the landscape alone
    let x = c.ben.open(&without);
    assert_eq!(x.does(vec![record(&pay, "Mine")]).status, 422);
    assert_eq!(x.does(vec![record(&pay, "Money")]).status, 200);
    assert_eq!(c.ben.open(&without).does(vec![record("local", "Only here")]).status, 200);
    assert_eq!(c.ben.open(&without).does(vec![patch(Kind::Team, "local", json!({ "name": "Still here" }))]).status, 200);
    assert_eq!(c.ann.open(&c.l).p.model.teams[&pay].name, "Money");
    // what was missed, say as the server stopped in the middle, is made up for
    c.s.s.store.db().execute("UPDATE teams SET name = 'Finance' WHERE id = ?", [&pay]).unwrap();
    assert_eq!((c.s.s.mend_teams().unwrap(), c.s.s.mend_teams().unwrap()), (3, 0));
    assert_eq!(c.ann.open(&second).p.model.teams[&pay].name, "Finance");
}

/// C08: before something is taken away it's told what becomes of locks, and it does just that.
#[test]
fn removal_is_shown_first() {
    let c = company("removal");
    let gus = c.s.user("Gus");
    c.s.join(&c.o, &gus, "editor", "edit");
    let pay = team(&c, "Payments", &[&c.ben]);
    let web = team(&c, "Web", &[&gus]);
    own(&c, &c.l, "Shop", &[(&pay, "Payments")]);
    own(&c, &c.l, "Bank", &[(&pay, "Payments"), (&web, "Web")]);
    let x = c.ann.open(&c.l);
    x.does(vec![patch(Kind::Object, &x.id("Mail service"), json!({ "teams": [pay] }))]).ok();
    let shows = |q: &str| -> Vec<(String, String)> {
        let v = c.ann.get(&c.at(&format!("/removal?{q}"))).ok();
        v.as_array().unwrap().iter().flat_map(|l| l["objects"].as_array().unwrap().clone()).map(|o| (o["name"].as_str().unwrap().into(), o["then"].as_str().unwrap().into())).collect()
    };
    let s = |l: &[(&str, &str)]| l.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<Vec<_>>();
    assert_eq!(shows(&format!("team={pay}")), s(&[("Bank", "other-teams"), ("Shop", "open")]));
    assert_eq!(shows(&format!("team={pay}&user={}", c.ben.id)), s(&[("Bank", "other-teams"), ("Shop", "admins-only")]));
    assert_eq!(shows(&format!("user={}", c.ben.id)), s(&[("Bank", "other-teams"), ("Shop", "admins-only")]));
    assert_eq!((shows(&format!("user={}", c.cleo.id)), c.ann.get(&c.at("/removal?team=nothing")).status), (vec![], 404));
    assert!(c.ann.open(&c.l).p.model.teams.contains_key(&pay), "looking at it did nothing");
    let may = |u: &User, o: &str| {
        let x = u.open(&c.l);
        let id = x.id(o);
        let caption = json!({ "caption": excalidraw_rs::model::new_id() });
        x.does(vec![patch(Kind::Object, &id, caption)]).status == 200
    };
    c.ann.send("DELETE", &c.at(&format!("/teams/{pay}/members/{}", c.ben.id)), None);
    assert_eq!([may(&c.ben, "Shop"), may(&gus, "Shop"), may(&c.ben, "Bank"), may(&gus, "Bank"), may(&c.ann, "Shop")], [false, false, false, true, true]);
    // what it owns can go to another team, with its locks
    assert_eq!(c.ann.send("DELETE", &c.at(&format!("/teams/{pay}?heir={pay}")), None).status, 400);
    assert_eq!(c.ann.send("DELETE", &c.at(&format!("/teams/{pay}?heir={web}")), None).status, 204);
    let p = c.ann.open(&c.l).p;
    let of = |n: &str| p.model.objects[&id(&p.model, n)].teams.clone();
    assert_eq!((of("Shop"), of("Bank"), of("Mail service"), p.model.teams.contains_key(&pay)), (vec![web.clone()], vec![web.clone()], vec![web.clone()], false));
    assert!(p.model.problems().is_empty());
    assert_eq!((may(&c.ben, "Shop"), may(&gus, "Shop")), (false, true));
    assert_eq!(p.journal.last().unwrap().author, "Ann");
    // and without one the locks are nobody's, as it was told
    assert_eq!(shows(&format!("team={web}")), s(&[("Bank", "open"), ("Shop", "open")]));
    c.ann.send("DELETE", &c.at(&format!("/teams/{web}")), None);
    assert!(may(&c.ben, "Shop"));
    assert_eq!(c.ann.get(&c.at("/teams")).ok(), json!([]));
}
