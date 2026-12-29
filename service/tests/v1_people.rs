//! Organizations, landscapes, members and invitations over the API (I03).

mod support;
use excalidraw_rs::architecture::shared::Deed;
use excalidraw_rs::architecture::*;
use serde_json::{Value, json};
use std::sync::Arc;
use support::company::*;
use support::*;

const TO_KEY: &str = "x-excalipanel-to-key";

fn items(a: Answer) -> Vec<Value> {
    a.ok()["items"].as_array().unwrap().clone()
}

fn names(a: Answer) -> Vec<String> {
    items(a).iter().map(|v| v["name"].as_str().unwrap().to_string()).collect()
}

fn s(v: &Value) -> String {
    v.as_str().unwrap().into()
}

/// I03: a key lists what it's for, and nothing else is there for it, whatever it asks.
#[test]
fn a_key_lists_what_it_is_for() {
    let c = company("v1p-list");
    let admin = c.ann.program(&c.o, "Admin", "admin", &[]);
    let second = admin.send("POST", "/landscapes", Some(json!({ "name": "Archive" }))).ok();
    let hidden = s(&second["id"]);
    let theirs = c.dan.landscape(&c.other);
    let reads = c.ann.program(&c.o, "Report", "read", &[&c.l]);
    let all = items(admin.get("/landscapes"));
    assert_eq!((all.len(), all[0]["name"].as_str(), all[0]["revision"].as_u64()), (2, Some("Archive"), Some(0)));
    let mine = items(reads.get("/landscapes"));
    assert_eq!((mine.len(), &mine[0]["id"]), (1, &json!(c.l)));
    assert_eq!(names(admin.get("/landscapes?text=arch")), ["Archive"]);
    // one that isn't for it, one of another organization and one that never was look the same
    let same: Vec<String> = [&hidden, &theirs, &"nothing".to_string()].iter().map(|l| reads.get(&format!("/landscapes/{l}"))).map(|a| format!("{} {}", a.status, a.text)).collect();
    assert!(same[0].starts_with("404") && same.iter().all(|x| *x == same[0]), "{same:?}");
    for l in [&hidden, &theirs] {
        for (m, p, b) in [("PATCH", "", json!({ "name": "x" })), ("DELETE", "", Value::Null), ("POST", "/duplicate", json!({}))] {
            let k = c.ann.program(&c.o, "One", "admin", &[&c.l]);
            assert_eq!(k.send(m, &format!("/landscapes/{l}{p}"), Some(b)).status, 404, "{m} {p}");
        }
    }
    // the organization
    let o = items(reads.get("/organizations"));
    assert_eq!((o.len(), &o[0]["id"], o[0]["name"].as_str(), o[0]["role"].as_str()), (1, &json!(c.o), Some("Acme"), Some("viewer")));
    assert_eq!((reads.get(&format!("/organizations/{}", c.other)).status, reads.get(&format!("/organizations/{}/members", c.other)).status), (404, 404));
    // people without what's only for admins
    let people = items(reads.get(&c.at("/members")));
    assert_eq!(people.iter().map(|p| s(&p["name"])).collect::<Vec<_>>(), ["Ann", "Ben", "Cleo"]);
    assert!(people.iter().all(|p| ["email", "everywhere", "grants", "seen"].iter().all(|f| p.get(*f).is_none())), "{people:?}");
    assert_eq!(items(admin.get(&c.at("/members?role=viewer")))[0]["email"], "cleo@example.com");
    // a key that reads changes nothing, and one that writes has nothing to do with people
    let writes = c.ann.program(&c.o, "Sync", "write", &[]);
    c.ann.send("PATCH", &format!("/organizations/{}", c.o), Some(json!({ "settings": { "editorsInvite": true } }))).ok();
    let one = c.ann.program(&c.o, "One", "admin", &[&c.l]);
    let member = c.at(&format!("/members/{}", c.cleo.id));
    let invite = json!({ "emails": ["new@example.com"], "role": "viewer" });
    for k in [&reads, &writes, &one] {
        let asked = [
            k.send("PATCH", &format!("/organizations/{}", c.o), Some(json!({ "name": "x" }))),
            k.send("POST", "/landscapes", Some(json!({ "name": "x" }))),
            k.send("POST", &format!("/landscapes/{}/duplicate", c.l), Some(json!({}))),
            k.send("DELETE", &format!("/landscapes/{}", c.l), None),
            k.send("PATCH", &member, Some(json!({ "role": "editor" }))),
            k.send("DELETE", &member, None),
            k.send("POST", &c.at("/invitations"), Some(invite.clone())),
            k.get(&c.at("/invitations")),
        ];
        for (i, a) in asked.iter().enumerate() {
            assert_eq!((a.status, a.json["error"].as_str()), (403, Some("not-allowed")), "{i}: {}", a.text);
        }
    }
    assert_eq!(reads.send("PATCH", &format!("/landscapes/{}", c.l), Some(json!({ "name": "x" }))).status, 403);
    assert_eq!(c.ann.get(&c.at("/invitations")).ok(), json!([]));
}

#[test]
fn landscapes_come_and_go() {
    let c = company("v1p-landscapes");
    let k = c.ann.program(&c.o, "Admin", "admin", &[]);
    // asked twice there's one
    let once = [("idempotency-key", "first")];
    let a = k.with("POST", "/landscapes", Some(json!({ "name": "  New   one " })), &once);
    assert_eq!((a.status, a.json["name"].as_str(), a.header("revision")), (201, Some("New one"), Some("0")), "{}", a.text);
    c.s.s.store.db().execute("DELETE FROM answers", []).unwrap();
    assert_eq!(k.with("POST", "/landscapes", Some(json!({ "name": "  New   one " })), &once).ok()["id"], a.json["id"]);
    // with what's in a file
    let file: Value = serde_json::from_str(&excalidraw_rs::architecture_ui::example().to_file()).unwrap();
    let made = k.send("POST", "/landscapes", Some(json!({ "name": "From a file", "project": file }))).ok();
    let l = s(&made["id"]);
    assert_eq!((made["name"].as_str(), c.ann.open(&l).p.model.objects.len()), (Some("From a file"), excalidraw_rs::architecture_ui::example().model.objects.len()));
    for bad in [json!({}), json!({ "name": " " }), json!({ "project": { "no": 1 } }), json!({ "name": "x", "nome": "y" })] {
        assert_eq!(k.send("POST", "/landscapes", Some(bad.clone())).status, 400, "{bad}");
    }
    // another name, which is a change like any other and has who did it
    let a = k.send("PATCH", &format!("/landscapes/{l}"), Some(json!({ "name": "Better", "description": "All of it" })));
    assert_eq!((a.json["name"].as_str(), a.json["description"].as_str(), a.header("revision")), (Some("Better"), Some("All of it"), Some("1")), "{}", a.text);
    assert_eq!((names(k.get("/landscapes?text=better")).len(), c.ann.open(&l).p.journal.last().unwrap().author.clone()), (1, "Admin".into()));
    assert_eq!(k.with("PATCH", &format!("/landscapes/{l}"), Some(json!({ "name": "Late" })), &[("expected-revision", "0")]).status, 409);
    // gone, and what it's gone for
    assert_eq!(k.with("DELETE", &format!("/landscapes/{l}"), None, &[("expected-revision", "0")]).status, 409);
    assert_eq!((k.send("DELETE", &format!("/landscapes/{l}"), None).status, k.get(&format!("/landscapes/{l}")).status, c.ann.get(&format!("/landscapes/{l}")).status), (204, 404, 404));
    assert_eq!(k.send("DELETE", &format!("/landscapes/{l}"), None).status, 404);
}

/// I03: a duplicate has all that's there now, its own ids, and the same teams. Whoever couldn't see the one doesn't see the other.
#[test]
fn a_duplicate_is_for_the_same_people() {
    let c = company("v1p-duplicate");
    let k = c.ann.program(&c.o, "Admin", "admin", &[]);
    let team = s(&c.ann.send("POST", &c.at("/teams"), Some(json!({ "name": "Payments" }))).ok()["id"]);
    let x = c.ann.open(&c.l);
    let shop = x.id("Shop");
    x.does(vec![
        Command::Put { record: Record::Team(Arc::new(Team { id: team.clone(), name: "Payments".into(), ..Default::default() })) },
        patch(Kind::Object, &shop, json!({ "teams": [team], "locked": true })),
    ]).ok();
    c.ann.open(&c.l).ask(Deed::KeepVersion { id: None, name: "Kept".into(), notes: String::new() }).ok();
    c.ann.send("PATCH", &c.at(&format!("/members/{}", c.cleo.id)), Some(json!({ "grants": { c.l.clone(): "none" } })));
    let grants = json!({ c.l.clone(): "none" });
    k.send("POST", &c.at("/invitations"), Some(json!({ "emails": ["eve@example.com"], "role": "viewer", "everywhere": "view", "grants": grants }))).ok();
    let once = [("idempotency-key", "d")];
    let a = k.with("POST", &format!("/landscapes/{}/duplicate", c.l), Some(json!({})), &once);
    let l = s(&a.json["id"]);
    assert_eq!((a.status, a.json["name"].as_str().unwrap().ends_with(" copy")), (201, true), "{}", a.text);
    c.s.s.store.db().execute("DELETE FROM answers", []).unwrap();
    assert_eq!(k.with("POST", &format!("/landscapes/{}/duplicate", c.l), Some(json!({})), &once).ok()["id"], a.json["id"]);
    let (old, new) = (c.ann.open(&c.l).p, c.ann.open(&l).p);
    assert_eq!((new.model.objects.len(), new.model.diagrams.len(), new.versions.len(), new.journal.len()), (old.model.objects.len(), old.model.diagrams.len(), 0, 0));
    assert!(new.model.problems().is_empty() && !new.model.objects.contains_key(&shop));
    let theirs = &new.model.objects[&support::id(&new.model, "Shop")];
    assert_eq!((theirs.teams.clone(), theirs.locked, new.model.teams.clone()), (vec![team.clone()], true, old.model.teams.clone()));
    // the lock holds for who isn't in the team
    assert_eq!(c.ben.open(&l).does(rename(&theirs.id, "Ben's")).status, 422);
    assert_eq!((c.cleo.get(&format!("/landscapes/{l}")).status, c.ben.get(&format!("/landscapes/{l}")).status), (404, 200));
    let mine = c.eve.get("/invitations").ok();
    c.eve.send("POST", &format!("/invitations/{}", s(&mine[0]["id"])), None).ok();
    assert_eq!(c.eve.get(&c.at("/landscapes")).ok(), json!([]), "neither does who accepts later");
    assert_eq!(k.with("POST", &format!("/landscapes/{}/duplicate", c.l), Some(json!({ "name": "x" })), &[("expected-revision", "0")]).status, 409);
}

/// I03: it takes a right in both organizations, each shown by a key of its own.
#[test]
fn a_copy_takes_keys_of_both() {
    let c = company_with("v1p-copy", |c| c.limits.import = 1000);
    let here = c.ann.program(&c.o, "Here", "admin", &[]);
    let there = c.dan.program(&c.other, "There", "admin", &[]);
    let theirs = c.dan.landscape(&c.other);
    let weak = [c.dan.program(&c.other, "Reads", "read", &[]), c.dan.program(&c.other, "Writes", "write", &[]), c.dan.program(&c.other, "One", "admin", &[&theirs])];
    let gone = c.dan.program(&c.other, "Gone", "admin", &[]);
    c.dan.send("DELETE", &format!("/organizations/{}/keys/{}", c.other, gone.id), None);
    let to = json!({ "organization": c.other, "name": "Shop for Other" });
    let before = c.dan.get(&format!("/organizations/{}/landscapes", c.other)).ok();
    for path in ["copy", "copy/preview"] {
        let at = format!("/landscapes/{}/{path}", c.l);
        let copy = |k: &Program, body: &Value, second: Option<&str>| k.with("POST", &at, Some(body.clone()), &second.map(|s| vec![(TO_KEY, s)]).unwrap_or_default());
        // without the second one, or with one that isn't enough
        assert_eq!((copy(&here, &to, None).status, copy(&here, &to, Some("exk_nonsense")).status, copy(&here, &to, Some(&c.dan.token)).status), (400, 403, 403));
        for k in weak.iter().chain([&gone, &here]) {
            let a = copy(&here, &to, Some(&k.key));
            assert_eq!(a.status, 403, "{}", a.text);
            assert!(!a.text.contains(&k.key));
        }
        // the second one alone isn't enough either, and it's not told that there's something
        assert_eq!((copy(&there, &to, Some(&here.key)).status, copy(&there, &to, Some(&there.key)).status), (404, 404));
        for level in ["read", "write"] {
            assert_eq!(copy(&c.ann.program(&c.o, "Weak", level, &[]), &to, Some(&there.key)).status, 403);
        }
        assert_eq!(copy(&c.ann.program(&c.o, "One", "admin", &[&c.l]), &to, Some(&there.key)).status, 403);
        // it's said where to, so that nobody mixes up two keys. Within the organization there's another way
        assert_eq!((copy(&here, &json!({ "organization": "elsewhere" }), Some(&there.key)).status, copy(&here, &json!({ "organization": c.o }), Some(&here.key)).status), (403, 400));
    }
    assert_eq!(c.dan.get(&format!("/organizations/{}/landscapes", c.other)).ok(), before, "nothing came of any of these");
    let second = [(TO_KEY, there.key.as_str())];
    let p = here.with("POST", &format!("/landscapes/{}/copy/preview", c.l), Some(to.clone()), &second).ok();
    assert_eq!((p["organization"].as_str(), p["name"].as_str(), p["seenBy"].as_i64()), (Some("Other"), Some("Shop for Other"), Some(1)));
    // somebody changes it, so what was looked at isn't what would be copied
    c.ben.open(&c.l).does(rename(&c.ann.open(&c.l).id("Shop"), "Store")).ok();
    let seen = p["revision"].to_string();
    let at = format!("/landscapes/{}/copy", c.l);
    assert_eq!(here.with("POST", &at, Some(to.clone()), &[second[0], ("expected-revision", &seen)]).status, 409);
    let once = [second[0], ("idempotency-key", "copy")];
    let a = here.with("POST", &at, Some(to.clone()), &once);
    assert_eq!((a.status, a.json["organization"].as_str()), (201, Some(c.other.as_str())), "{}", a.text);
    c.s.s.store.db().execute("DELETE FROM answers", []).unwrap();
    assert_eq!(here.with("POST", &at, Some(to), &once).ok()["id"], a.json["id"]);
    let l = s(&a.json["id"]);
    assert_eq!((here.get(&format!("/landscapes/{l}")).status, there.get(&format!("/landscapes/{l}")).status), (404, 200));
    assert_eq!(c.dan.open(&l).p.journal.len(), 0);
    // neither key is anywhere on the disk
    c.s.s.store.db().execute_batch("PRAGMA wal_checkpoint(TRUNCATE)").unwrap();
    let whole = std::fs::read(c.s.data.join("server.db")).unwrap();
    for k in [&here, &there] {
        assert!(!whole.windows(k.key.len()).any(|w| w == k.key.as_bytes()));
    }
    // it counts for the other organization too
    let used = c.dan.get(&format!("/organizations/{}/usage?days=2", c.other)).ok();
    assert!(used["days"].as_array().unwrap().iter().any(|d| d["key"] == there.id.as_str() && d["meter"] == "import"), "{used}");
}

/// I03: somebody is invited, comes in, may do less and is taken out, all by a key. The mail says who it's from.
#[test]
fn people_are_invited_and_let_go() {
    let c = company("v1p-invite");
    let k = c.ann.program(&c.o, "HR sync", "admin", &[]);
    let at = c.at("/invitations");
    let n = json!({ "emails": ["Eve@example.com", "ben@example.com", "nonsense"], "role": "editor", "grants": { c.l.clone(): "edit" } });
    let once = [("idempotency-key", "invite")];
    let a = k.with("POST", &at, Some(n.clone()), &once);
    let all = items(a.clone());
    assert_eq!(all.iter().map(|i| s(&i["outcome"])).collect::<Vec<_>>(), ["invited", "member", "bad-address"]);
    assert_eq!(k.with("POST", &at, Some(n), &once).text, a.text, "the server has mail, so there's no address to leave out");
    let mail = c.mail();
    assert_eq!(mail.len(), 1);
    assert_eq!(mail[0].subject, "You're invited to Acme");
    assert!(mail[0].text.starts_with("You're invited to Acme on Excalipanel, to work on its landscapes. This was sent by HR sync, a program of Acme."), "{}", mail[0].text);
    let i = &items(k.get(&format!("{at}?state=pending")))[0];
    assert_eq!((i["email"].as_str(), i["by"].as_str(), i["everywhere"].as_str(), i["mail"].as_str()), (Some("eve@example.com"), Some("HR sync (program)"), Some("none"), Some("sent")));
    assert_eq!(c.eve.get("/invitations").ok()[0]["by"], "HR sync (program)");
    c.eve.send("POST", &format!("/invitations/{}", token_in(&mail[0].text)), None).ok();
    let eve = c.at(&format!("/members/{}", c.eve.id));
    let v = k.get(&eve).ok();
    assert_eq!((v["role"].as_str(), v["grants"][&c.l].as_str()), (Some("editor"), Some("edit")));
    let v = k.send("PATCH", &eve, Some(json!({ "role": "viewer", "everywhere": "view", "grants": { c.l.clone(): null } }))).ok();
    assert_eq!((v["role"].as_str(), v["everywhere"].as_str(), v["grants"].as_object().map(|g| g.len())), (Some("viewer"), Some("view"), Some(0)));
    assert_eq!(k.send("PATCH", &eve, Some(json!({ "grants": { "nowhere": "edit" } }))).status, 404);
    assert_eq!((k.send("DELETE", &eve, None).status, k.send("DELETE", &eve, None).status, c.eve.get(&format!("/landscapes/{}", c.l)).status), (204, 404, 404));
    // one that's withdrawn can't be taken
    let i = items(k.send("POST", &at, Some(json!({ "emails": ["fay@example.com"], "role": "viewer", "everywhere": "view" }))))[0].clone();
    let token = token_in(&c.mail()[0].text);
    let one = format!("{at}/{}", s(&i["id"]));
    assert_eq!((k.send("DELETE", &one, None).status, k.send("DELETE", &one, None).status, k.send("DELETE", &format!("{at}/nothing"), None).status), (204, 409, 404));
    assert_eq!(c.s.user("Fay").send("POST", &format!("/invitations/{token}"), None).status, 409);
    // if a key is revoked, what it invited to is off too
    k.send("POST", &at, Some(json!({ "emails": ["gus@example.com"], "role": "viewer", "everywhere": "view" }))).ok();
    let token = token_in(&c.mail()[0].text);
    c.ann.send("DELETE", &c.at(&format!("/keys/{}", k.id)), None);
    assert_eq!(c.s.user("Gus").send("POST", &format!("/invitations/{token}"), None).status, 409);
    assert_eq!(k.get(&at).status, 401);
}

/// Without mail the address is in the answer, and nowhere else.
#[test]
fn an_address_to_pass_on_is_told_once() {
    let c = company_with("v1p-by-hand", |c| c.mail = None);
    let k = c.ann.program(&c.o, "HR sync", "admin", &[]);
    let once = [("idempotency-key", "invite")];
    let n = json!({ "emails": ["eve@example.com"], "role": "viewer", "everywhere": "view" });
    let a = k.with("POST", &c.at("/invitations"), Some(n.clone()), &once);
    let token = token_in(a.json["items"][0]["address"].as_str().unwrap());
    let b = k.with("POST", &c.at("/invitations"), Some(n), &once);
    assert_eq!((b.status, &b.json["items"][0]["id"], b.json["items"][0].get("address")), (201, &a.json["items"][0]["id"], None));
    c.s.s.store.db().execute_batch("PRAGMA wal_checkpoint(TRUNCATE)").unwrap();
    assert!(!std::fs::read(c.s.data.join("server.db")).unwrap().windows(token.len()).any(|w| w == token.as_bytes()));
    assert_eq!(c.eve.send("POST", &format!("/invitations/{token}"), None).status, 200);
}

/// I03: a key never decides who decides, and doesn't open the door for other keys.
#[test]
fn admins_are_for_people() {
    let c = company("v1p-admins");
    let k = c.ann.program(&c.o, "HR sync", "admin", &[]);
    let member = |u: &User| c.at(&format!("/members/{}", u.id));
    let refused = |a: Answer| assert_eq!((a.status, a.json["error"].as_str()), (403, Some("not-allowed")), "{}", a.text);
    // there are two admins, so neither is the last one
    c.ann.send("PATCH", &member(&c.ben), Some(json!({ "role": "admin" })));
    refused(k.send("PATCH", &member(&c.cleo), Some(json!({ "role": "admin" }))));
    for u in [&c.ann, &c.ben] {
        refused(k.send("PATCH", &member(u), Some(json!({ "role": "viewer" }))));
        refused(k.send("PATCH", &member(u), Some(json!({ "everywhere": "none" }))));
        refused(k.send("PATCH", &member(u), Some(json!({ "grants": { c.l.clone(): "none" } }))));
        refused(k.send("DELETE", &member(u), None));
    }
    refused(k.send("POST", &c.at("/invitations"), Some(json!({ "emails": ["eve@example.com"], "role": "admin" }))));
    // nor is one that a person invited as an admin made something less, or withdrawn
    let i = c.invite(&c.ann, json!({ "emails": ["eve@example.com"], "role": "admin", "everywhere": "edit" })).ok()[0]["id"].clone();
    refused(k.send("DELETE", &c.at(&format!("/invitations/{}", s(&i))), None));
    let a = items(k.send("POST", &c.at("/invitations"), Some(json!({ "emails": ["eve@example.com"], "role": "viewer" }))));
    assert_eq!((a[0]["outcome"].as_str(), a[0].get("id")), (Some("invited-as-admin"), None));
    let open = items(k.get(&c.at("/invitations?state=pending")));
    assert_eq!((open.len(), open[0]["role"].as_str(), &open[0]["id"]), (1, Some("admin"), &i));
    // a key isn't a member, so it can't be made one, taken out, or given anything
    let own = c.at(&format!("/members/{}", k.id));
    assert_eq!((k.send("DELETE", &own, None).status, k.send("PATCH", &own, Some(json!({ "everywhere": "view" }))).status, c.ann.send("DELETE", &own, None).status), (404, 404, 404));
    assert_eq!(k.get(&c.at("/members")).ok()["items"].as_array().unwrap().len(), 3);
    // settings, but for those that say who's let in
    let at = format!("/organizations/{}", c.o);
    let v = k.send("PATCH", &at, Some(json!({ "name": "Acme Inc", "settings": { "editorsInvite": true, "line": "straight" } }))).ok();
    assert_eq!((v["name"].as_str(), v["settings"]["editorsInvite"].as_bool(), v["settings"]["line"].as_str(), v["settings"]["integrations"].as_bool()), (Some("Acme Inc"), Some(true), Some("straight"), Some(true)));
    refused(k.send("PATCH", &at, Some(json!({ "settings": { "assistants": "write" } }))));
    refused(k.send("PATCH", &at, Some(json!({ "name": "Other", "settings": { "integrations": false } }))));
    assert_eq!(k.get(&at).ok()["name"], "Acme Inc", "all of it or nothing");
    assert_eq!(k.send("PATCH", &at, Some(json!({ "settings": { "integrations": true } }))).status, 200, "that's as it is");
    for bad in [json!({ "settings": { "colour": "red" } }), json!({ "settings": { "line": "wavy" } }), json!({ "role": "admin" })] {
        assert_eq!(k.send("PATCH", &at, Some(bad)).status, 400);
    }
    assert_eq!(k.send("PATCH", &format!("/organizations/{}", c.other), Some(json!({ "name": "x" }))).status, 404);
    // once a person made whoever made the key something else, they're one of the members
    c.ben.send("PATCH", &member(&c.ann), Some(json!({ "role": "editor" })));
    assert_eq!((k.send("DELETE", &member(&c.ann), None).status, k.get(&at).status), (204, 200));
}
