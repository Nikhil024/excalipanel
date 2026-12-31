//! Landscapes on the server: kept whatever happens, for those who may, and changed by several people at once (C02, C04, C05,
//! C09, C10, C12, C16).

mod support;
use excalidraw_rs::architecture::shared::Deed;
use excalidraw_rs::architecture::*;
use excalidraw_rs::model::{FileData, new_id};
use excalipanel_service::policy::{self, Access, RIGHTS, ROLES, Right, Role};
use excalipanel_service::{backups, jobs};
use serde_json::{Value, json};
use std::sync::Arc;
use support::*;

/// Ann runs Acme, with a landscape. Ben edits, Cleo looks, and Dan is somebody else.
struct Acme {
    s: Server,
    o: Id,
    l: Id,
    ann: User,
    ben: User,
    cleo: User,
    dan: User,
}

fn acme(name: &str) -> Acme {
    let s = Server::start(name);
    let [ann, ben, cleo, dan] = ["Ann", "Ben", "Cleo", "Dan"].map(|n| s.user(n));
    let o = ann.organization("Acme");
    let l = ann.landscape(&o);
    s.join(&o, &ben, "editor", "edit");
    s.join(&o, &cleo, "viewer", "view");
    Acme { s, o, l, ann, ben, cleo, dan }
}

fn grant(a: &Acme, u: &User, v: Value) -> u16 {
    a.ann.send("PATCH", &format!("/organizations/{}/members/{}", a.o, u.id), Some(v)).status
}

/// C05: every cell of the table in `sharing.md`, as the rules say it.
#[test]
fn the_table_of_rights() {
    use Access::*;
    use Right::*;
    // browse, change, comment, export, share, replace, manage
    let rows = [
        (Role::Admin, None, [true, true, true, true, true, true, true]),
        (Role::Admin, View, [true, true, true, true, true, true, true]),
        (Role::Admin, Edit, [true, true, true, true, true, true, true]),
        (Role::Editor, None, [false; 7]),
        (Role::Editor, View, [true, false, true, true, false, false, false]),
        (Role::Editor, Edit, [true, true, true, true, true, false, false]),
        (Role::Viewer, None, [false; 7]),
        (Role::Viewer, View, [true, false, true, true, false, false, false]),
        (Role::Viewer, Edit, [true, false, true, true, false, false, false]),
    ];
    assert_eq!((rows.len(), RIGHTS), (ROLES.len() * 3, [Browse, Change, Comment, Export, Share, Replace, Manage]));
    for (role, given, may) in rows {
        for (right, may) in RIGHTS.into_iter().zip(may) {
            assert_eq!(policy::may(role, given, right, true), may, "{role:?} with {given:?}: {right:?}");
            // editors only make links if their organization lets them
            let share = may && !(right == Share && role != Role::Admin);
            assert_eq!(policy::may(role, given, right, false), share);
        }
    }
}

/// C05: and as the server does it, for each way there is in.
#[test]
fn rights_hold_for_every_way_in() {
    let a = acme("ways");
    let shop = a.ann.open(&a.l).id("Shop");
    let l = format!("/landscapes/{}", a.l);
    let image = |u: &User| http("PUT", &format!("{}/api{l}/images/{}", u.address, new_id()), &[("authorization", &format!("Bearer {}", u.token))], Some(("image/png", b"x"))).status;
    let change = |u: &User, name: &str| {
        let c = a.ann.open(&a.l);
        u.ask(&a.l, &c.change(rename(&shop, name))).status
    };
    // look, change, send an image, and what only admins do
    for (u, look, edit, manage) in [(&a.ann, 200, 200, true), (&a.ben, 200, 200, false), (&a.cleo, 200, 403, false), (&a.dan, 404, 404, false)] {
        for p in [&l, &format!("{l}/project"), &format!("{l}/export")] {
            assert_eq!(u.get(p).status, look, "{p}");
        }
        assert_eq!(u.listen(&a.l, 0).status, look);
        assert_eq!(change(u, &format!("Shop {}", new_id())), edit);
        assert_eq!(image(u), if edit == 200 { 204 } else { edit });
        assert_eq!(u.get(&format!("/organizations/{}", a.o)).status, look);
        let settings = u.send("PATCH", &format!("/organizations/{}", a.o), Some(json!({ "settings": { "ai": true } }))).status;
        assert_eq!(settings, if manage { 200 } else if look == 404 { 404 } else { 403 });
        let plan = a.ann.open(&a.l).request(Deed::Plan { schedule: Schedule { on: true, ..Default::default() } });
        assert_eq!(u.ask(&a.l, &plan).status, if manage { 200 } else if look == 404 { 404 } else { 403 });
        let add = u.send("POST", &format!("/organizations/{}/landscapes", a.o), Some(json!({ "request": new_id(), "name": "More" }))).status;
        assert_eq!(add, if manage { 201 } else if look == 404 { 404 } else { 403 });
    }
    // nobody without a session gets anything, or learns what there is
    for p in ["/me", "/organizations", &l, &format!("{l}/project"), &format!("{l}/events?after=0"), "/landscapes/nothing"] {
        assert_eq!(http("GET", &format!("{}/api{p}", a.s.address), &[], None).status, 401, "{p}");
    }
    assert_eq!(a.dan.get("/landscapes/nothing").json, a.dan.get(&l).json, "that it's there isn't told");
    // whether anybody has an address is only for admins
    let mails = |u: &User| u.get(&format!("/organizations/{}/members", a.o)).ok().to_string().matches('@').count();
    assert_eq!((mails(&a.ann), mails(&a.ben), mails(&a.cleo)), (3, 0, 0));
}

/// C05: less access counts at once, also for what's open. Names of what somebody may not see turn up nowhere.
#[test]
fn rights_are_taken_away_at_once() {
    let a = acme("taken");
    let mut p = excalidraw_rs::architecture_ui::example();
    Arc::make_mut(&mut p.model.landscape).name = "Secret merger".into();
    let shop = id(&p.model, "Shop");
    Arc::make_mut(p.model.objects.get_mut(&shop).unwrap()).name = "Takeover vehicle".into();
    let hidden = a.ann.publish(&a.o, &p);
    let e = a.ben.listen(&hidden, 0);
    e.wait("ready");
    assert_eq!(grant(&a, &a.ben, json!({ "grants": { &hidden: "none", &a.l: "view" } })), 204);
    e.wait("no-access");
    assert_eq!(e.next().0, "end");
    let copy = a.ann.open(&a.l);
    let r = copy.change(rename(&copy.id("Shop"), "X"));
    assert_eq!((a.ben.ask(&a.l, &r).status, a.ben.open(&a.l).seq), (403, 0));
    let everywhere = [format!("/organizations/{}/landscapes", a.o), format!("/organizations/{}/search?q=vehicle", a.o), format!("/organizations/{}/search?q=merger", a.o), "/me".into(), format!("/landscapes/{hidden}")];
    for w in &everywhere {
        let t = a.ben.get(w).text;
        assert!(!t.contains("Secret") && !t.contains("Takeover") && !t.contains(&hidden), "{w}: {t}");
    }
    assert!(a.ann.get(&everywhere[1]).text.contains("Takeover vehicle"));
    // back to what's given for all
    assert_eq!(grant(&a, &a.ben, json!({ "grants": { &a.l: null } })), 204);
    assert_eq!(a.ben.ask(&a.l, &r).status, 200);
    // somebody who's taken out is out, and their name stays with what they did
    let e = a.ben.listen(&a.l, 1);
    e.wait("ready");
    assert_eq!(a.ann.send("DELETE", &format!("/organizations/{}/members/{}", a.o, a.ben.id), None).status, 204);
    e.wait("no-access");
    assert_eq!(a.ben.get(&format!("/landscapes/{}", a.l)).status, 404);
    assert_eq!(a.ann.open(&a.l).p.journal.last().unwrap().author, "Ben");
    // the last admin can't go
    let own = format!("/organizations/{}/members/{}", a.o, a.ann.id);
    assert_eq!((a.ann.send("DELETE", &own, None).status, a.ann.send("PATCH", &own, Some(json!({ "role": "editor" }))).status), (409, 409));
}

/// C04: organizations are apart, and one that has something in it can't be deleted.
#[test]
fn organizations_are_apart() {
    let a = acme("apart");
    let other = a.dan.organization("Other");
    let mine = a.ann.send("PATCH", &format!("/organizations/{}", a.o), Some(json!({ "name": "Acme Inc", "settings": { "line": "straight", "aiModels": ["small"] } }))).ok();
    assert_eq!((mine["name"].as_str(), mine["settings"]["line"].as_str()), (Some("Acme Inc"), Some("straight")));
    let theirs = a.dan.get(&format!("/organizations/{other}")).ok();
    assert_eq!((theirs["settings"]["line"].as_str(), &theirs["settings"]["aiModels"]), (Some("curved"), &json!([])));
    for bad in [json!({ "settings": { "line": "wavy" } }), json!({ "settings": { "ai": "yes" } }), json!({ "settings": { "nothing": true } }), json!({ "name": "" })] {
        assert_eq!(a.ann.send("PATCH", &format!("/organizations/{}", a.o), Some(bad)).status, 400);
    }
    let org = format!("/organizations/{}", a.o);
    assert_eq!(a.ann.send("DELETE", &org, None).status, 409);
    assert_eq!((a.ben.send("DELETE", &org, None).status, a.dan.send("DELETE", &org, None).status), (403, 404));
    assert_eq!(a.ann.send("DELETE", &format!("/landscapes/{}", a.l), None).status, 204);
    assert_eq!(a.ann.get(&format!("/landscapes/{}/project", a.l)).status, 404);
    assert_eq!(a.ann.send("DELETE", &org, None).status, 204);
    assert_eq!(a.ann.get("/organizations").ok(), json!([]));
    assert_eq!(a.dan.get("/organizations").ok().as_array().unwrap().len(), 1);
    // whoever runs it can say who makes them
    let s = Server::with(folder("founders"), |c| c.founders = vec!["ann@example.com".into()]);
    s.user("Ann").organization("Fine");
    assert_eq!(s.user("Ben").send("POST", "/organizations", Some(json!({ "name": "No" }))).status, 403);
}

/// C02: the same ids in two organizations are two things, and each can be read again after a restart.
#[test]
fn whatever_is_kept_is_there_after_a_restart() {
    let a = acme("restart");
    let other = a.dan.organization("Other");
    // the very same project, with an image
    let mut p = excalidraw_rs::architecture_ui::example();
    let mut f = FileData::from_bytes("image/png", b"not really a picture");
    f.id = "picture".into();
    p.files.insert("picture".into(), Arc::new(f));
    let on = id(&p.model, "Business");
    let e = serde_json::from_value(json!({ "id": "drawn", "type": "image", "fileId": "picture", "x": 0, "y": 0, "width": 10, "height": 10 })).unwrap();
    Arc::make_mut(p.model.diagrams.get_mut(&on).unwrap()).drawing.push(e);
    let (x, y) = (a.ann.publish(&a.o, &p), a.dan.publish(&other, &p));
    let shop = id(&p.model, "Shop");
    let mut c = a.ann.open(&x);
    for i in 0..205 {
        let v = c.does(rename(&shop, &format!("Shop {i}"))).ok();
        c.take(&v);
    }
    a.dan.open(&y).does(rename(&shop, "Theirs")).ok();
    assert_eq!((a.ann.open(&x).p.model.objects[&shop].name.as_str(), a.dan.open(&y).p.model.objects[&shop].name.as_str()), ("Shop 204", "Theirs"));
    let before = [jobs::counts(&a.s.s.store, &x, None).unwrap(), jobs::counts(&a.s.s.store, &y, None).unwrap()];
    assert_eq!((before[0].seq, before[0].images.len(), before[0].images == before[1].images), (205, 1, true));
    let data = a.s.data.clone();
    let again = Server::with(data, |_| {});
    let ann = User { address: again.address.clone(), ..a.ann.clone() };
    let after = [jobs::counts(&again.s.store, &x, None).unwrap(), jobs::counts(&again.s.store, &y, None).unwrap()];
    assert_eq!(before, after);
    assert_eq!(serde_json::to_value(&ann.open(&x).p.model).unwrap(), serde_json::to_value(&c.p.model).unwrap());
    let i = ann.get(&format!("/landscapes/{x}/images/picture"));
    assert_eq!((i.text.as_str(), i.header("content-disposition")), ("not really a picture", Some("attachment")));
}

/// C02: if something can't be kept, it never happened, and whoever asked is told.
#[test]
fn a_change_that_cant_be_kept_never_was() {
    let a = acme("kept");
    let mut c = a.ann.open(&a.l);
    let shop = c.id("Shop");
    let v = c.does(rename(&shop, "First")).ok();
    c.take(&v);
    // the disk is full, say
    a.s.s.store.db().execute_batch("CREATE TRIGGER full BEFORE UPDATE ON landscapes BEGIN SELECT RAISE(ABORT, 'disk is full'); END").unwrap();
    let e = a.ann.listen(&a.l, 1);
    e.wait("ready");
    let r = c.change(rename(&shop, "Second"));
    let no = a.ann.ask(&a.l, &r);
    assert_eq!((no.status, no.json["error"].as_str()), (500, Some("broken")));
    assert!(!no.text.contains("disk"), "what's wrong inside isn't for them");
    assert!(e.is_quiet());
    assert_eq!((a.ann.open(&a.l).p.model.objects[&shop].name.as_str(), a.ann.open(&a.l).seq), ("First", 1));
    end_trigger(&a.s.s.store.db(), "full", "landscapes");
    // the very same request works later
    a.ann.ask(&a.l, &r).ok();
    let n: i64 = a.s.s.store.db().query_row("SELECT count(*) FROM changes", [], |r| r.get(0)).unwrap();
    assert_eq!((a.ann.open(&a.l).p.model.objects[&shop].name.as_str(), n), ("Second", 2));
    // what can't be is refused with why, and one bad command stops all of them
    let bad = c.does([rename(&shop, "Third"), vec![Command::Delete { kind: Kind::Object, id: "nobody".into() }]].concat());
    assert_eq!((bad.status, bad.json["wrong"]["code"].as_str()), (422, Some("not-found")));
    assert_eq!(a.ann.open(&a.l).p.model.objects[&shop].name, "Second");
}

/// C12: two people change different things and end up with the same. The same field is told of. Asking twice does it once.
#[test]
fn two_people_change_one_landscape() {
    let a = acme("two");
    let (mut x, mut y) = (a.ann.open(&a.l), a.ben.open(&a.l));
    let (ex, ey) = (a.ann.listen(&a.l, 0), a.ben.listen(&a.l, 0));
    assert_eq!((ex.next().0, ey.next().0), ("ready".into(), "ready".into()));
    let (shop, bank, on) = (x.id("Shop"), x.id("Bank"), x.id("Business"));
    let place = |o: &str| x.p.model.diagrams[&on].placements.values().find(|p| p.object == *o).unwrap().id.clone();
    let (at_shop, at_bank) = (place(&shop), place(&bank));
    // both begin from the same
    let one = x.change(vec![patch(Kind::Object, &shop, json!({ "name": "Store" })), patch(Kind::Diagram, &on, json!({ "placements": { &at_shop: { "x": 5.0 } } }))]);
    let two = y.change(vec![patch(Kind::Object, &shop, json!({ "caption": "Sells" })), patch(Kind::Diagram, &on, json!({ "placements": { &at_bank: { "x": 7.0 } } }))]);
    a.ann.ask(&a.l, &one).ok();
    let done = a.ben.ask(&a.l, &two).ok();
    // the answer got lost, so it's asked again
    assert_eq!(a.ben.ask(&a.l, &two).ok(), done);
    for _ in 0..2 {
        x.take(&ex.wait("change"));
        y.take(&ey.wait("change"));
    }
    assert!(ex.is_quiet() && ey.is_quiet());
    let (mx, my) = (&x.p.model, &y.p.model);
    assert_eq!(serde_json::to_value(mx).unwrap(), serde_json::to_value(my).unwrap());
    assert_eq!((mx.objects[&shop].name.as_str(), mx.objects[&shop].caption.as_str()), ("Store", "Sells"));
    assert_eq!((mx.diagrams[&on].placements[&at_shop].x, mx.diagrams[&on].placements[&at_bank].x), (5.0, 7.0));
    assert_eq!(serde_json::to_value(&a.ann.open(&a.l).p).unwrap(), serde_json::to_value(&x.p).unwrap());
    // the same field, from what somebody saw before
    let late = x.change(rename(&bank, "Big bank"));
    let v = y.does(rename(&bank, "Old bank")).ok();
    let no = a.ann.ask(&a.l, &late);
    assert_eq!((no.status, no.json["error"].as_str(), &no.json["both"][0]["latest"]), (409, Some("both"), &json!("Old bank")));
    y.take(&v);
    // something deleted meanwhile doesn't come back
    let late = x.change(vec![patch(Kind::Diagram, &on, json!({ "placements": { &at_bank: { "y": 50.0 } } }))]);
    y.does(vec![Command::Delete { kind: Kind::Object, id: bank.clone() }]).ok();
    assert_eq!(a.ann.ask(&a.l, &late).status, 409);
    assert!(!a.ann.open(&a.l).p.model.objects.contains_key(&bank));
    // a base that never was
    let odd = excalidraw_rs::architecture::shared::Request { base: 999, ..x.change(rename(&shop, "Z")) };
    assert_eq!(a.ann.ask(&a.l, &odd).status, 410);
}

/// C12: whoever was away gets what they missed, once and in order.
#[test]
fn what_was_missed_is_told() {
    let a = acme("missed");
    let mut c = a.ann.open(&a.l);
    let shop = c.id("Shop");
    let mut away = a.ben.open(&a.l);
    for i in 0..30 {
        let v = c.does(rename(&shop, &format!("Shop {i}"))).ok();
        c.take(&v);
        if i == 9 {
            // told of some, and then cut off
            let e = a.ben.listen(&a.l, 0);
            for _ in 0..7 {
                away.take(&e.wait("change"));
            }
        }
    }
    let e = a.ben.listen(&a.l, away.seq);
    // while it catches up, there's more
    let v = c.does(rename(&shop, "Last")).ok();
    c.take(&v);
    while away.seq < c.seq {
        away.take(&e.wait("change"));
    }
    assert!(e.get.recv_timeout(std::time::Duration::from_millis(400)).is_err_and(|_| true) || away.seq == c.seq);
    assert_eq!(serde_json::to_value(&away.p).unwrap(), serde_json::to_value(&c.p).unwrap());
    // too far back is said, and not half told
    a.s.s.store.db().execute("DELETE FROM changes WHERE seq = 3", []).unwrap();
    assert_eq!(a.ben.listen(&a.l, 0).next().0, "behind");
}

/// C12: many at once, from what each of them saw last. All of them end up with the same, and nothing is there twice.
#[test]
fn many_at_once() {
    let a = acme("many");
    let copy = a.ann.open(&a.l);
    let objects: Vec<Id> = ["Shop", "Bank", "Mail service", "Shopper"].iter().map(|n| copy.id(n)).collect();
    let done: usize = std::thread::scope(|t| {
        let all: Vec<_> = (0..4).map(|w| {
            let (u, l, objects) = (if w % 2 == 0 { &a.ann } else { &a.ben }, &a.l, &objects);
            t.spawn(move || {
                let mut n = 0;
                for i in 0..12 {
                    let c = u.open(l);
                    let r = c.change(vec![patch(Kind::Object, &objects[w], json!({ "caption": format!("{w}/{i}") })), patch(Kind::Object, &objects[(w + 1) % 4], json!({ "description": format!("{w}/{i}") }))]);
                    for _ in 0..2 {
                        let a = u.ask(l, &r);
                        assert!(matches!(a.status, 200 | 409), "{}", a.text);
                        n += usize::from(a.status == 200);
                    }
                }
                n / 2
            })
        }).collect();
        all.into_iter().map(|t| t.join().unwrap()).sum()
    });
    let end = a.ann.open(&a.l);
    assert_eq!((end.seq as usize, done), (48, 48), "nobody changed the same field, so all of it went through, and once");
    for (w, o) in objects.iter().enumerate() {
        assert_eq!((end.p.model.objects[o].caption.as_str(), end.p.model.objects[o].description.clone()), (format!("{w}/11").as_str(), format!("{}/11", (w + 3) % 4)));
    }
    let (kept, _) = a.s.s.store.landscape(&a.l).unwrap();
    assert_eq!(serde_json::to_value(&kept.model).unwrap(), serde_json::to_value(&end.p.model).unwrap());
}

/// Images come before what shows them, stay what they are, and belong to one landscape.
#[test]
fn images_are_sent_first() {
    let a = acme("images");
    let c = a.ann.open(&a.l);
    let on = c.id("Business");
    let show = vec![patch(Kind::Diagram, &on, json!({ "drawing": [{ "id": "i", "type": "image", "fileId": "pic", "x": 0, "y": 0, "width": 9, "height": 9 }] }))];
    assert_eq!(c.does(show.clone()).status, 400);
    let put = |l: &str, id: &str, mime: &str, b: &[u8]| http("PUT", &format!("{}/api/landscapes/{l}/images/{id}", a.s.address), &[("authorization", &format!("Bearer {}", a.ann.token))], Some((mime, b))).status;
    assert_eq!((put(&a.l, "pic", "image/png", b"one"), put(&a.l, "pic", "image/png", b"one"), put(&a.l, "pic", "image/png", b"two")), (204, 204, 409));
    assert_eq!((put(&a.l, "page", "text/html", b"<script>"), put(&a.l, "..%2Fx", "image/png", b"x")), (400, 400));
    c.does(show).ok();
    let other = a.ann.landscape(&a.o);
    assert_eq!((a.ann.get(&format!("/landscapes/{}/images/pic", a.l)).text, a.ann.get(&format!("/landscapes/{other}/images/pic")).status), ("one".into(), 404));
}

/// C09 and C10: what a lock is about, for owners, other editors, viewers and admins, whatever way it's changed.
#[test]
fn only_owners_change_what_is_locked() {
    let a = acme("locks");
    let eve = a.s.user("Eve");
    a.s.join(&a.o, &eve, "editor", "edit");
    a.s.s.store.db().execute("INSERT INTO teams (id, organization, name) VALUES ('owners', ?, 'Owners')", [&a.o]).unwrap();
    a.s.s.store.db().execute("INSERT INTO team_members (team, user) VALUES ('owners', ?)", [&a.ben.id]).unwrap();
    let mut c = a.ann.open(&a.l);
    let [shop, bank, api, business, inside] = ["Shop", "Bank", "Orders API", "Business", "Inside the shop"].map(|n| c.id(n));
    let team = Record::Team(Arc::new(Team { id: "owners".into(), name: "Owners".into(), ..Default::default() }));
    // one that's on no diagram, so that nothing else is in the way of changing it
    let loose = Connection { id: "loose".into(), name: "Loose".into(), from: bank.clone(), to: c.id("Mail service"), ..Default::default() };
    c.does(vec![Command::Put { record: Record::Connection(Arc::new(loose)) }, Command::Put { record: team }, patch(Kind::Object, &shop, json!({ "teams": ["owners"], "locked": true }))]).ok();
    c.refresh();
    let m = c.p.model.clone();
    let out = m.connections.values().find(|k| k.from == shop).unwrap().clone();
    let into = m.connections.values().find(|k| k.to == shop && k.from != shop).unwrap().clone();
    let place = m.diagrams[&business].placements.values().find(|p| p.object == shop).unwrap().clone();
    let in_place = m.diagrams[&inside].placements.values().next().unwrap().clone();
    let domain = m.objects[&shop].domain.clone();
    let connection = |id: &str, from: &str, to: &str| Command::Put { record: Record::Connection(Arc::new(Connection { id: id.into(), name: id.into(), from: from.into(), to: to.into(), ..Default::default() })) };
    let tag = m.objects[&shop].tags[0].clone();
    // what's asked for, and whether an editor who isn't an owner may
    let cases: Vec<(&str, bool, Vec<Command>)> = vec![
        ("its name", false, rename(&shop, "Taken")),
        ("the lock", false, vec![patch(Kind::Object, &shop, json!({ "locked": false }))]),
        ("its owners", false, vec![patch(Kind::Object, &shop, json!({ "teams": [] }))]),
        ("many at once, with it", false, [rename(&bank, "Big bank"), rename(&shop, "Taken")].concat()),
        ("deleting it", false, vec![Command::Delete { kind: Kind::Object, id: shop.clone() }]),
        ("deleting its domain", false, vec![Command::Delete { kind: Kind::Domain, id: domain }]),
        ("deleting a tag that it has", false, vec![Command::Delete { kind: Kind::Tag, id: tag }]),
        ("what goes out of it", false, vec![patch(Kind::Connection, &out.id, json!({ "name": "Other" }))]),
        ("something new that goes out of it", false, vec![connection("new-out", &shop, &bank)]),
        ("having another one go out of it", false, vec![patch(Kind::Connection, "loose", json!({ "from": shop }))]),
        ("its diagram", false, vec![patch(Kind::Diagram, &inside, json!({ "placements": { &in_place.id: { "x": 1.0 } } }))]),
        ("a flow of its diagram", false, vec![Command::Put { record: Record::Flow(Arc::new(Flow { id: "nf".into(), name: "New".into(), diagram: inside.clone(), ..Default::default() })) }]),
        ("taking it off another diagram", true, vec![Command::Unplace { diagram: business.clone(), placement: place.id.clone() }]),
        ("what comes in", true, vec![patch(Kind::Connection, &into.id, json!({ "name": "Other" }))]),
        ("something new that comes in", true, vec![connection("new-in", &bank, &shop)]),
        ("what's inside of it", true, rename(&api, "Order service")),
        ("something else", true, rename(&bank, "Big bank")),
    ];
    for (what, fine, commands) in &cases {
        for (u, may) in [(&eve, *fine), (&a.cleo, false), (&a.ben, true), (&a.ann, true)] {
            let x = a.ann.open(&a.l);
            let r = u.ask(&a.l, &x.change(commands.clone()));
            assert_eq!(r.status, if may { 200 } else if u.id == a.cleo.id { 403 } else { 422 }, "{what}: {}", r.text);
            if !may && u.id == eve.id {
                assert_eq!(r.json["wrong"]["field"], "locked", "{what}, and not for another reason");
            }
            if may {
                // back to how it was, by an admin
                let d: excalidraw_rs::architecture::shared::Delta = serde_json::from_value(r.json).unwrap();
                let now = a.ann.open(&a.l);
                let undo = excalidraw_rs::architecture::shared::taking_back(&now.p.model, &ChangeSet { revision: 0, changes: d.changes }, false);
                now.does(undo).ok();
            }
        }
    }
    // in a proposal anybody can try something, and merging it is a change like any other
    let mut e = eve.open(&a.l);
    e.ask(Deed::NewDraft { id: None, name: "Try".into(), description: String::new() }).ok();
    e.refresh();
    let d = e.p.drafts[0].id.clone();
    e.ask(Deed::Change { draft: Some(d.clone()), label: "Try".into(), commands: rename(&shop, "Taken") }).ok();
    e.refresh();
    let merge = Deed::Merge { id: None, draft: d.clone(), choices: vec![], reviewed: (e.p.revision, e.p.drafts[0].revision) };
    let no = e.ask(merge.clone());
    assert_eq!((no.status, no.json["wrong"]["field"].as_str()), (422, Some("locked")));
    assert_eq!(eve.open(&a.l).p.drafts[0].status, DraftStatus::InProgress);
    a.ben.open(&a.l).ask(merge).ok();
    assert_eq!(a.ann.open(&a.l).p.model.objects[&shop].name, "Taken");
    // versions: anybody who edits keeps one, and only an admin goes back with all of it
    let mut e = eve.open(&a.l);
    e.ask(Deed::KeepVersion { id: None, name: "Mine".into(), notes: String::new() }).ok();
    e.refresh();
    let v = e.p.versions.last().unwrap().id.clone();
    a.ben.open(&a.l).does(rename(&shop, "After")).ok();
    let back = Deed::Revert { id: None, version: v, reason: "Why not".into() };
    assert_eq!((eve.open(&a.l).ask(back.clone()).status, a.ben.open(&a.l).ask(back.clone()).status), (403, 403));
    a.ann.open(&a.l).ask(back).ok();
    // without a team a lock is nobody's, so it's none
    let c = a.ann.open(&a.l);
    c.does(vec![patch(Kind::Object, &bank, json!({ "locked": true, "teams": [] }))]).ok();
    eve.open(&a.l).does(rename(&bank, "Still open")).ok();
}

/// C16: weekly versions are made without anybody there, each once, however many try.
#[test]
fn weekly_versions_are_made_once() {
    let a = acme("weekly");
    let c = a.ann.open(&a.l);
    let now = chrono::DateTime::from_timestamp_millis(START).unwrap();
    let mut plan = Schedule { on: true, hour: 0, ..Default::default() };
    plan.begin(&now);
    c.ask(Deed::Plan { schedule: plan }).ok();
    let kept = || a.ann.open(&a.l).p.versions.len();
    assert_eq!((a.s.s.keep_due().unwrap(), kept()), (0, 0));
    a.s.pass(8 * DAY);
    // two servers with one database, and each of them twice
    let two = Server::with(a.s.data.clone(), |_| {});
    two.time.store(START + 8 * DAY, std::sync::atomic::Ordering::SeqCst);
    // with Postgres there's only ever one, and the second has taken its place
    let one = if two.s.config.database.is_some() { &two } else { &a.s };
    let made: usize = std::thread::scope(|t| {
        let all: Vec<_> = [one, &two, one, &two].map(|s| t.spawn(|| s.s.keep_due().unwrap())).into_iter().collect();
        all.into_iter().map(|h| h.join().unwrap()).sum()
    });
    let (p, _) = two.s.store.landscape(&a.l).unwrap();
    assert_eq!((made, p.versions.len()), (1, 1));
    assert!(p.versions[0].name.starts_with("Weekly, 2027-01-0") && p.versions[0].author.is_empty());
}

/// C16: going back that fails leaves everything as it is, and a version can be exported by whoever may look.
#[test]
fn going_back_is_all_or_nothing() {
    let a = acme("back");
    let mut c = a.ann.open(&a.l);
    let shop = c.id("Shop");
    c.ask(Deed::KeepVersion { id: None, name: "First".into(), notes: String::new() }).ok();
    c.refresh();
    c.does(rename(&shop, "Later")).ok();
    c.refresh();
    let v = c.p.versions[0].id.clone();
    let was = serde_json::to_value(&c.p).unwrap();
    a.s.s.store.db().execute_batch("CREATE TRIGGER full BEFORE INSERT ON changes BEGIN SELECT RAISE(ABORT, 'no'); END").unwrap();
    assert_eq!(c.ask(Deed::Revert { id: None, version: v.clone(), reason: "So".into() }).status, 500);
    end_trigger(&a.s.s.store.db(), "full", "changes");
    assert_eq!(serde_json::to_value(&a.ann.open(&a.l).p).unwrap(), was);
    assert_eq!(c.ask(Deed::Revert { id: None, version: v.clone(), reason: " ".into() }).status, 422);
    let given = |q: &str| a.cleo.get(&format!("/landscapes/{}/export?{q}", a.l));
    assert!(given("").text.contains("Later") && !given(&format!("version={v}")).text.contains("Later"));
    assert!(given(&format!("version={v}")).json["source"]["label"].as_str().unwrap().contains("First"));
    assert_eq!((given("version=gone").status, given("object=gone").status), (404, 404));
}

/// C19: a landscape as it was between two versions, out of a backup, with the server left alone.
#[test]
fn any_moment_can_be_made_again() {
    let a = acme("moment");
    let mut c = a.ann.open(&a.l);
    let shop = c.id("Shop");
    c.ask(Deed::KeepVersion { id: None, name: "Before".into(), notes: String::new() }).ok();
    let put = http("PUT", &format!("{}/api/landscapes/{}/images/pic", a.s.address, a.l), &[("authorization", &format!("Bearer {}", a.ann.token))], Some(("image/png", b"pixels")));
    assert_eq!(put.status, 204);
    a.s.pass(60_000);
    c.refresh();
    let on = c.id("Business");
    c.does(vec![patch(Kind::Object, &shop, json!({ "name": "What was lost" })), patch(Kind::Diagram, &on, json!({ "drawing": [{ "id": "i", "type": "image", "fileId": "pic", "x": 0, "y": 0, "width": 9, "height": 9 }] }))]).ok();
    let wanted = jobs::counts(&a.s.s.store, &a.l, None).unwrap();
    let moment = a.s.s.now() + 1000;
    a.s.pass(60_000);
    c.refresh();
    c.does(vec![Command::Delete { kind: Kind::Object, id: shop.clone() }]).ok();
    c.refresh();
    c.ask(Deed::KeepVersion { id: None, name: "After".into(), notes: String::new() }).ok();
    let head = jobs::counts(&a.s.s.store, &a.l, None).unwrap();
    let dir = folder("moment-backups");
    let file = backups::keep(&a.s.s.store, &dir, a.s.s.now(), 2).unwrap();
    backups::check(&file, None).unwrap();
    let bytes = std::fs::read(&file).unwrap();
    let from = if a.s.s.config.database.is_some() { vec![&file] } else { vec![&file, &a.s.s.store.path] };
    for from in from {
        let (p, seq) = backups::as_it_was(from, None, &a.l, moment).unwrap();
        assert_eq!((p.model.objects[&shop].name.as_str(), p.versions.len(), seq), ("What was lost", 1, wanted.seq));
        assert_eq!(p.files["pic"].bytes().unwrap(), b"pixels");
        // the same as it was then, and it opens as a file
        let again = Project::parse(&p.to_file()).unwrap();
        assert!(again.model.problems().is_empty());
        assert_eq!(excalipanel_service::store::digest(&excalipanel_service::store::to_json(&p).unwrap()), wanted.print);
        // tried out next to it, before anything is replaced
        let rehearsal = a.ann.publish(&a.o, &again);
        assert_ne!(rehearsal, a.l);
        assert_eq!(a.ann.open(&rehearsal).p.model.objects[&shop].name, "What was lost");
    }
    assert_eq!(jobs::counts(&a.s.s.store, &a.l, None).unwrap(), head, "what's in use is as it was");
    assert_eq!(std::fs::read(&file).unwrap(), bytes);
    assert_eq!(backups::as_it_was(&file, None, &a.l, START - DAY).unwrap_err(), excalipanel_service::Error::NotFound);
    // only so many are kept, and a damaged one is noticed
    for _ in 0..3 {
        a.s.pass(1000);
        backups::keep(&a.s.s.store, &dir, a.s.s.now(), 2).unwrap();
    }
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
    let broken = dir.join("broken.db");
    let mut b = bytes.clone();
    b[4096..8192].fill(7);
    std::fs::write(&broken, b).unwrap();
    assert!(backups::check(&broken, None).is_err());
}

/// C20's first half: what's published is there once, however often it's sent.
#[test]
fn publishing_again_gives_the_same() {
    let a = acme("publish");
    let p: Value = serde_json::from_str(&excalidraw_rs::architecture_ui::example().to_file()).unwrap();
    let send = |r: &str, u: &User| u.send("POST", &format!("/organizations/{}/landscapes", a.o), Some(json!({ "request": r, "project": p })));
    let first = send("publish-1", &a.ann).ok();
    assert_eq!(send("publish-1", &a.ann).ok()["id"], first["id"]);
    assert_ne!(send("publish-2", &a.ann).ok()["id"], first["id"]);
    assert_eq!((send("publish-3", &a.ben).status, send("publish-3", &a.dan).status), (403, 404));
    let mut broken = p.clone();
    broken["model"]["objects"] = json!({});
    let no = a.ann.send("POST", &format!("/organizations/{}/landscapes", a.o), Some(json!({ "request": "publish-4", "project": broken })));
    assert_eq!(no.status, 422);
    let drawing = json!({ "type": "excalidraw", "elements": [] });
    assert_eq!(a.ann.send("POST", &format!("/organizations/{}/landscapes", a.o), Some(json!({ "request": "publish-5", "project": drawing }))).status, 400);
}
