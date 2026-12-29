//! What was done, how much of it, and searching, over the API (I09).

mod support;
use excalidraw_rs::architecture::shared::Deed;
use excalidraw_rs::architecture::*;
use excalipanel_service::v1::{ALL, openapi};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use support::company::*;
use support::*;

const SECRET: &str = "https://hooks.example.com/x?token=abcdef0123";

fn items(a: Answer) -> Vec<Value> {
    a.ok()["items"].as_array().unwrap().clone()
}

/// All pages of a list, three at a time.
fn all(k: &Program, path: &str) -> Vec<Value> {
    let (mut out, mut next) = (vec![], String::new());
    loop {
        let v = k.get(&format!("{path}{}limit=3{next}", if path.contains('?') { '&' } else { '?' })).ok();
        out.extend(v["items"].as_array().unwrap().clone());
        let Some(n) = v["next"].as_str() else { return out };
        next = format!("&cursor={n}");
    }
}

fn s(v: &Value) -> String {
    v.as_str().unwrap().into()
}

/// The day that something is on where the server is.
fn day(time: i64) -> String {
    chrono::DateTime::from_timestamp_millis(time).unwrap().with_timezone(&chrono::Local).date_naive().to_string()
}

fn at_day(c: &Company, back: i64) -> (User, User) {
    c.s.time.store(START - back * DAY, std::sync::atomic::Ordering::SeqCst);
    let again = |u: &User| User { token: c.s.s.add_session(&u.id, "x").unwrap(), ..u.clone() };
    (again(&c.ann), again(&c.ben))
}

/// I09: each deed is there with who, when and what it was, and what was changed by it one by one.
#[test]
fn each_deed_is_told() {
    let c = company("v1l-deeds");
    let k = c.ann.program(&c.o, "Sync", "write", &[]);
    let at = format!("/landscapes/{}/history", c.l);
    assert_eq!(all(&k, &at), Vec::<Value>::new());
    let shop = c.ann.open(&c.l).id("Shop");
    let step = || c.s.pass(1000);
    k.send("POST", &format!("/landscapes/{}/objects", c.l), Some(json!({ "id": "stock", "name": "Stock", "kind": "system" }))).ok();
    step();
    let ask = |d: Deed| {
        c.ben.open(&c.l).ask(d).ok();
        step();
    };
    let change = |draft: Option<&str>, v: Value| Deed::Change { draft: draft.map(Into::into), label: "Say what it does".into(), commands: vec![patch(Kind::Object, &shop, v)] };
    ask(change(None, json!({ "description": format!("Sells things. {SECRET}"), "caption": "All of it" })));
    ask(Deed::KeepVersion { id: Some("v1".into()), name: "Q4".into(), notes: String::new() });
    ask(Deed::DescribeVersion { version: "v1".into(), name: "Q4 again".into(), notes: String::new() });
    ask(Deed::NewDraft { id: Some("d1".into()), name: "Two shops".into(), description: String::new() });
    ask(change(Some("d1"), json!({ "caption": "One of two" })));
    let p = c.ben.open(&c.l).p;
    ask(Deed::Merge { id: None, draft: "d1".into(), choices: vec![], reviewed: (p.revision, p.drafts[0].revision) });
    ask(Deed::DeleteVersion { version: "v1".into() });
    ask(Deed::Change { draft: None, label: "Tidy up".into(), commands: vec![Command::Delete { kind: Kind::Object, id: "stock".into() }] });
    c.s.s.hub.by_itself(&c.l, |s| {
        s.author.clear();
        s.keep_version("Weekly", "");
        Ok(())
    }).unwrap();
    let events = all(&k, &at);
    let told: Vec<_> = events.iter().rev().map(|e| (s(&e["deed"]), s(&e["name"]), e["subject"]["name"].as_str().unwrap_or_default().to_string(), e["records"].as_u64().unwrap())).collect();
    let want = [
        ("create", "Sync", "Stock", 1), ("edit", "Ben", "Shop", 1), ("version", "Ben", "Q4", 0), ("describe", "Ben", "Q4 again", 0), ("draft", "Ben", "Two shops", 0),
        ("propose", "Ben", "Two shops", 1), ("merge", "Ben", "Shop", 1), ("delete", "Ben", "Q4 again", 0), ("delete", "Ben", "Stock", 1), ("version", "", "Weekly", 0),
    ];
    assert_eq!(told, want.map(|w| (w.0.to_string(), w.1.to_string(), w.2.to_string(), w.3)));
    let e = |i: usize| &events[events.len() - 1 - i];
    assert_eq!((e(0)["program"].as_bool(), e(0)["user"].as_str(), e(0)["revision"].as_u64(), e(1)["program"].as_bool(), e(9).get("user")), (Some(true), Some(k.id.as_str()), Some(1), Some(false), None));
    assert_eq!((e(1)["label"].as_str(), e(5)["draft"].as_str(), e(0)["time"].as_i64(), e(2)["time"].as_i64()), (Some("Say what it does"), Some("d1"), Some(START), Some(START + 2000)));
    // asked again nothing is noted twice
    assert_eq!(all(&k, &at), events);
    // one of them, with what's in it
    let one = |i: usize| format!("{at}/{}", s(&e(i)["id"]));
    let v = k.get(&one(1)).ok();
    assert_eq!((&v["id"], &v["kinds"]), (&e(1)["id"], &json!([{ "kind": "object", "created": 0, "changed": 1, "deleted": 0 }])));
    let fields = all(&k, &format!("{}/changes", one(1)));
    assert_eq!(fields.iter().map(|f| (s(&f["field"]), s(&f["how"]))).collect::<Vec<_>>(), [("caption".into(), "changed".into()), ("description".into(), "changed".into())]);
    assert_eq!((fields[0]["after"].as_str(), fields[0]["name"].as_str()), (Some("All of it"), Some("Shop")));
    // what looked like a key isn't told, though the change itself has it
    assert!(fields[1]["after"].as_str().unwrap().starts_with("Sells things.") && !fields[1].to_string().contains("abcdef"), "{}", fields[1]);
    let raw: String = c.s.s.store.db().query_row("SELECT group_concat(delta) FROM changes", [], |r| r.get(0)).unwrap();
    let noted: String = c.s.s.store.db().query_row("SELECT group_concat(name || label || COALESCE(subject, '')) FROM deeds", [], |r| r.get(0)).unwrap();
    assert!(raw.contains("abcdef") && !noted.contains("abcdef"));
    let gone = all(&k, &format!("{}/changes", one(8)));
    assert_eq!((gone.len(), gone[0]["how"].as_str(), gone[0]["before"].as_str(), gone[0].get("field"), gone[0].get("after")), (1, Some("deleted"), Some("Stock"), None, None));
    // in a proposal, for as long as that's there
    let v = all(&k, &format!("{}/changes", one(5)));
    assert_eq!((v.len(), v[0]["before"].as_str(), v[0]["after"].as_str()), (1, Some("All of it"), Some("One of two")));
    c.ben.open(&c.l).ask(Deed::DeleteDraft { draft: "d1".into() }).ok();
    assert_eq!((all(&k, &format!("{}/changes", one(5))), k.get(&one(5)).ok()["records"].as_u64(), k.get(&one(5)).ok()["kinds"].clone()), (vec![], Some(0), json!([])));
    // what fits
    let count = |q: &str| all(&k, &format!("{at}?{q}")).len();
    assert_eq!((count(&format!("by={}", k.id)), count("deed=delete"), count("deed=version"), count("record=stock"), count("kind=object"), count("kind=flow")), (1, 3, 2, 2, 4, 0));
    assert_eq!((count(&format!("by={}&deed=delete", c.ben.id)), count(&format!("from={}", day(START))), count("to=2020-01-01")), (3, 11, 0));
    for q in ["deed=party", "kind=house", "from=yesterday", "from=2027-1-1", "from=2027-02-30", "from=2027-02-02&to=2027-02-01", "cursor=eHg", "since=1"] {
        assert_eq!(k.get(&format!("{at}?{q}")).status, 400, "{q}");
    }
    for id in ["nothing", "1", &format!("{}-0", c.l), &format!("{}-99", c.l), &format!("{}-01", c.l), &format!("{}--1", c.l), &format!("{}-99999999999999999999", c.l)] {
        assert_eq!((k.get(&format!("{at}/{id}")).status, k.get(&format!("{at}/{id}/changes")).status), (404, 404), "{id}");
    }
}

/// I09: a large change isn't told whole by the history in the app. Here all of it is.
#[test]
fn a_large_change_is_told_whole() {
    let c = company("v1l-large");
    let k = c.ann.program(&c.o, "Sync", "read", &[]);
    let x = c.ann.open(&c.l);
    let domain = x.p.model.domains.values().next().unwrap().clone();
    let put = |i: usize| Command::Put { record: Record::Object(Object { id: format!("o{i}"), name: format!("System {i}"), kind: ObjectKind::System, domain: domain.id.clone(), parent: Some(domain.root.clone()), ..Default::default() }.into()) };
    x.does((0..450).map(put).collect()).ok();
    assert_eq!(c.ann.open(&c.l).p.journal.last().unwrap().changes.len(), 400);
    let at = format!("/landscapes/{}/history", c.l);
    let e = items(k.get(&at))[0].clone();
    let (mut n, mut next) = (0, String::new());
    loop {
        let v = k.get(&format!("{at}/{}/changes?limit=200{next}", s(&e["id"]))).ok();
        n += v["items"].as_array().unwrap().len();
        let Some(x) = v["next"].as_str() else { break };
        next = format!("&cursor={x}");
    }
    assert_eq!((n, e["records"].as_u64()), (450, Some(450)));
}

/// I09: for the same days there are as many changes as the overview shows, of each diagram and flow.
#[test]
fn counts_are_those_of_the_overview() {
    let c = company("v1l-counts");
    let second = c.ann.landscape(&c.o);
    let k = c.ann.program(&c.o, "Report", "read", &[]);
    let (on, flow) = { let x = c.ann.open(&c.l); (x.id("Business"), x.p.model.flows.keys().next().unwrap().clone()) };
    let more = c.ann.open(&second).id("Business");
    let mut x = 0.0;
    for (back, times) in [(100, 1), (40, 1), (20, 2), (6, 1), (1, 3), (0, 1)] {
        let (ann, ben) = at_day(&c, back);
        for (u, l, d) in [(&ben, &c.l, &on), (&ann, &second, &more)] {
            for _ in 0..times {
                x += 1.0;
                let p = u.open(l);
                let place = p.p.model.diagrams[d].placements.keys().next().unwrap().clone();
                p.does(vec![patch(Kind::Diagram, d, json!({ "placements": { &place: { "x": x } } }))]).ok();
            }
        }
        ben.open(&c.l).does(vec![patch(Kind::Flow, &flow, json!({ "name": format!("Buy {back}") }))]).ok();
        // a proposal, what the server does, and something that comes and goes
        if back == 1 {
            ben.open(&c.l).ask(Deed::NewDraft { id: Some("d".into()), name: "Try".into(), description: String::new() }).ok();
            ben.open(&c.l).ask(Deed::Change { draft: Some("d".into()), label: "Try".into(), commands: vec![patch(Kind::Diagram, &on, json!({ "name": "Other" }))] }).ok();
            c.s.s.hub.by_itself(&c.l, |s| s.run("By itself", None, vec![patch(Kind::Diagram, &on, json!({ "description": "x" }))]).map(drop).map_err(Into::into)).unwrap();
            let d = Diagram::clone(&ben.open(&c.l).p.model.diagrams[&on]);
            ben.open(&c.l).does(vec![Command::Put { record: Record::Diagram(Diagram { id: "new".into(), name: "New".into(), ..d }.into()) }]).ok();
            ben.open(&c.l).does(vec![Command::Delete { kind: Kind::Diagram, id: "new".into() }]).ok();
        }
    }
    let (ann, _) = at_day(&c, 0);
    let now = day(START);
    let days = [("today", 0, 0), ("yesterday", 1, 1), ("week", 6, 0), ("month", 29, 0)].map(|(r, a, b)| (r, format!("from={}&to={}", day(START - a * DAY), day(START - b * DAY))));
    for (range, q) in days.into_iter().chain([("all", format!("to={now}"))]) {
        for one in [Some(&c.l), Some(&second), None] {
            let overview = ann.get(&c.at(&format!("/activity?range={range}&most=1000{}", one.map(|l| format!("&landscape={l}")).unwrap_or_default()))).ok();
            let shown: BTreeMap<(String, String), i64> = overview["changed"].as_array().unwrap().iter().map(|u| ((s(&u["landscape"]), s(&u["id"])), u["changes"].as_i64().unwrap())).collect();
            let of = one.map_or(c.at(""), |l| format!("/landscapes/{l}"));
            let entities = all(&k, &format!("{of}/statistics/by-entity?{q}"));
            let ours: BTreeMap<(String, String), i64> = entities.iter().filter(|e| e["exists"] == true && ["diagram", "flow"].contains(&e["kind"].as_str().unwrap()))
                .map(|e| ((s(&e["landscape"]), s(&e["id"])), e["changes"].as_i64().unwrap())).collect();
            assert_eq!(ours, shown, "{range} {one:?}");
            assert!(!shown.is_empty());
            // the kinds add up to the same, with what's gone since
            let v = k.get(&format!("{of}/statistics/by-type?{q}")).ok();
            for kind in ["diagram", "flow"] {
                let sum: i64 = entities.iter().filter(|e| e["kind"] == kind).map(|e| e["changes"].as_i64().unwrap()).sum();
                let n = v["kinds"].as_array().unwrap().iter().find(|x| x["kind"] == kind).map_or(0, |x| x["created"].as_i64().unwrap() + x["changed"].as_i64().unwrap());
                assert_eq!(n, sum, "{range} {kind}");
            }
            // and the deeds to what's listed
            let listed = all(&k, &format!("{of}/history?{q}")).len() as i64;
            let deeds: i64 = v["deeds"].as_array().unwrap().iter().map(|d| d["count"].as_i64().unwrap()).sum();
            assert_eq!((deeds, deeds + v["byItself"].as_i64().unwrap(), v["today"].as_str()), (v["total"].as_i64().unwrap(), listed, Some(now.as_str())), "{range}");
        }
    }
    // once it's only known how much it was, it's still as much
    assert!(c.s.s.fold_activity().unwrap() > 0);
    let of = |v: &Value| v.as_array().unwrap().iter().find(|e| e["id"] == on.as_str()).unwrap()["changes"].as_i64();
    let e = k.get(&format!("/landscapes/{}/statistics/by-entity?kind=diagram", c.l)).ok();
    assert_eq!((of(&e["items"]), of(&ann.get(&c.at(&format!("/activity?landscape={}", c.l))).ok()["changed"])), (Some(9), Some(9)));
    // the most changed first, and what's gone says so
    let e = e["items"].as_array().unwrap();
    assert_eq!((e[0]["id"].as_str(), e[0]["name"].as_str()), (Some(on.as_str()), Some("Business")));
    let new = e.iter().find(|e| e["id"] == "new").unwrap();
    assert_eq!((new["name"].as_str(), new["exists"].as_bool(), new["changes"].as_u64(), new["created"].as_u64(), new["deleted"].as_u64()), (Some("New"), Some(false), Some(1), Some(1), Some(1)));
    assert_eq!(items(k.get(&c.at(&format!("/statistics/by-entity?record={flow}")))).len(), 1);
}

/// I09: what a key can't see is in no list, no number, no search and no answer about something that isn't there.
#[test]
fn nothing_is_told_of_elsewhere() {
    let c = company("v1l-elsewhere");
    let mut p = excalidraw_rs::architecture_ui::example();
    std::sync::Arc::make_mut(&mut p.model.landscape).name = "Secret merger".into();
    let hidden = c.ann.publish(&c.o, &p);
    let some = c.ann.program(&c.o, "Some", "read", &[&c.l]);
    let whole = c.ann.program(&c.o, "Whole", "read", &[]);
    let paths = [
        c.at("/history"), c.at("/history?from=2020-01-01"), c.at("/statistics/by-type"), c.at("/statistics/by-entity"), "/search?text=shop".into(), "/search?text=secret".into(), "/landscapes".into(), "/organizations".into(),
    ];
    c.ann.open(&c.l).does(rename(&c.ann.open(&c.l).id("Shop"), "Store and shop")).ok();
    let before: Vec<String> = paths.iter().map(|p| some.get(p)).map(|a| { assert_eq!(a.status, 200); a.text }).collect();
    c.s.pass(5000);
    c.ann.open(&hidden).does(rename(&c.ann.open(&hidden).id("Shop"), "Secret shop")).ok();
    let after: Vec<String> = paths.iter().map(|p| some.get(p).text).collect();
    assert_eq!(before, after, "what's done elsewhere changes nothing for it");
    assert!(after.iter().all(|t| !t.contains("Secret") && !t.contains(&hidden)));
    assert!(whole.get(&c.at("/history")).text.contains("Secret") && whole.get("/search?text=secret").text.contains("Secret shop"));
    // asked for by its id it's as one that never was
    let theirs = items(whole.get(&c.at("/history"))).into_iter().find(|e| e["landscape"] == hidden.as_str()).unwrap();
    let id = s(&theirs["id"]);
    let nothing = some.get(&c.at("/history/nothing-1"));
    for p in [
        c.at(&format!("/history/{id}")), c.at(&format!("/history?landscape={hidden}")), format!("/landscapes/{hidden}/history"), format!("/landscapes/{hidden}/history/{id}"), format!("/landscapes/{hidden}/history/{id}/changes"),
        format!("/landscapes/{hidden}/statistics/by-type"), format!("/landscapes/{hidden}/statistics/by-entity"), format!("/landscapes/{hidden}/search?text=shop"),
        // nor by way of one that it can see
        format!("/landscapes/{}/history/{id}", c.l), format!("/landscapes/{}/history/{id}/changes", c.l),
    ] {
        let a = some.get(&p);
        assert_eq!((a.status, &a.text), (404, &nothing.text), "{p}");
    }
    assert_eq!(whole.get(&format!("/landscapes/{}/history/{id}/changes", c.l)).status, 404);
    assert_eq!(whole.get(&c.at(&format!("/history/{id}"))).ok()["within"], "Secret merger");
    // another organization
    let other = c.dan.program(&c.other, "Other", "admin", &[]);
    for p in ["/history", "/statistics/by-type", "/statistics/by-entity", &format!("/history/{id}")] {
        assert_eq!(other.get(&c.at(p)).status, 404, "{p}");
    }
    assert_eq!((other.get(&format!("/organizations/{}/history", c.other)).ok()["items"].clone(), other.get("/search?text=shop").ok()["items"].clone()), (json!([]), json!([])));
    assert_eq!(other.get(&format!("/organizations/{}/history/{id}", c.other)).status, 404);
    // a landscape that's deleted takes all of it along
    c.ann.send("DELETE", &format!("/landscapes/{hidden}"), None);
    assert!(!whole.get(&c.at("/history")).text.contains("Secret") && whole.get(&c.at(&format!("/history/{id}"))).status == 404);
}

#[test]
fn things_are_found_by_name() {
    let c = company("v1l-search");
    let k = c.ann.program(&c.o, "Report", "read", &[]);
    let second = c.ann.landscape(&c.o);
    let found = all(&k, "/search?text=shop");
    assert_eq!((found[0]["name"].as_str(), found[0]["kind"].as_str(), found[1]["name"].as_str()), (Some("Shop"), Some("object"), Some("Shop")), "the best come first, wherever they are");
    let (mut a, b): (Vec<_>, Vec<_>) = found.iter().cloned().partition(|h| h["landscape"] == c.l.as_str());
    let mut one = all(&k, &format!("/landscapes/{}/search?text=shop", c.l));
    let key = |v: &Value| v.to_string();
    a.sort_by_key(key);
    one.sort_by_key(key);
    assert_eq!((a.len(), &a), (b.len(), &one));
    assert!(b.iter().all(|h| h["landscape"] == second.as_str()));
    // the same as on the page of landscapes
    let page = c.ann.get(&c.at("/search?q=shop")).ok();
    assert!(page.as_array().unwrap().iter().all(|h| found.iter().any(|f| f["name"] == h["name"] && f["place"] == h["place"])) && !page.as_array().unwrap().is_empty());
    for q in ["", "?text=", "?text=%20", "?words=x"] {
        assert_eq!(k.get(&format!("/search{q}")).status, 400, "{q}");
    }
}

/// What comes back is what the description says, for all operations of these pages that only look.
#[test]
fn answers_are_as_described() {
    let c = company("v1l-described");
    let k = c.ann.program(&c.o, "Admin", "admin", &[]);
    c.ann.send("PATCH", &format!("/organizations/{}", c.o), Some(json!({ "settings": { "links": true } }))).ok();
    let x = c.ann.open(&c.l);
    x.does(rename(&x.id("Shop"), "Store")).ok();
    let l = format!("/landscapes/{}", c.l);
    let comment = s(&k.send("POST", &format!("{l}/comments"), Some(json!({ "anchor": { "diagram": x.id("Business"), "x": 1, "y": 1 }, "text": format!("Hello <@{}>", c.ben.id) }))).ok()["id"]);
    k.send("PATCH", &format!("{l}/comments/{comment}"), Some(json!({ "resolved": true, "text": "Hi" }))).ok();
    let reply = s(&k.send("POST", &format!("{l}/comments/{comment}/replies"), Some(json!({ "text": "And" }))).ok()["id"]);
    let link = s(&k.send("POST", &format!("{l}/links"), Some(json!({ "what": { "kind": "landscape" } }))).ok()["link"]["id"]);
    k.send("POST", &c.at("/invitations"), Some(json!({ "emails": ["eve@example.com"], "role": "viewer", "everywhere": "view" }))).ok();
    let d = openapi();
    let mut n = 0;
    for o in ALL.iter().filter(|o| o.method == "GET" && ["organizations.", "landscapes.", "members.", "invitations.", "comments.", "replies.", "links.", "history.", "statistics.", "organizationHistory.", "organizationStatistics.", "search."].iter().any(|p| o.id.starts_with(p))) {
        let mut path = o.path.to_string();
        for (what, id) in [("landscape", &c.l), ("organization", &c.o), ("member", &c.ben.id), ("comment", &comment), ("reply", &reply), ("link", &link), ("event", &format!("{}-1", c.l))] {
            path = path.replace(&format!("{{{what}}}"), id);
        }
        if path.ends_with("/search") {
            path += "?text=store";
        }
        let v = k.get(&path).ok();
        let mut schema = d["paths"][o.path]["get"]["responses"]["200"]["content"]["application/json"]["schema"].clone();
        schema["components"] = d["components"].clone();
        let j = jsonschema::draft202012::new(&schema).unwrap();
        let wrong: Vec<String> = j.iter_errors(&v).map(|e| format!("{} at {}", e, e.instance_path())).collect();
        assert!(wrong.is_empty(), "{}: {wrong:#?}\n{v:#}", o.id);
        assert!(!o.paged || !v["items"].as_array().unwrap().is_empty(), "{}", o.id);
        // all that's in it is described
        let of = if o.paged { &v["items"][0] } else { &v };
        let mut s = &schema;
        if let Some(r) = s["$ref"].as_str() {
            s = d.pointer(&r[1..]).unwrap();
        }
        if o.paged {
            s = &s["properties"]["items"]["items"];
            s = d.pointer(&s["$ref"].as_str().unwrap()[1..]).unwrap();
        }
        for f in of.as_object().unwrap().keys() {
            assert!(!s["properties"][f].is_null(), "{}: {f} isn't described", o.id);
        }
        n += 1;
    }
    assert_eq!(n, 25);
}
