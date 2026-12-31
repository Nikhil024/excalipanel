//! Importing, exporting and drawing, which take a while (I10).

mod support;
use excalidraw_rs::architecture::overlay::{About, Facet, Overlay};
use excalidraw_rs::architecture::picture::{self, Look, Shown};
use excalidraw_rs::architecture::shared::Deed;
use excalidraw_rs::architecture::*;
use excalipanel_service::v1::{jobs, openapi};
use serde_json::{Value, json};
use std::sync::LazyLock;
use std::time::{Duration, Instant};
use support::*;

/// A shop, in domains that the checkout doesn't have.
static YAML: LazyLock<String> = LazyLock::new(|| include_str!("../../tests/data/architecture/exchange/shop.yaml").replace("name: Commerce", "name: Selling"));

struct Place {
    s: Server,
    ann: User,
    o: Id,
    l: Id,
    /// For admins, and only for this landscape: what somebody gives a program that imports.
    k: Program,
}

fn place(name: &str) -> Place {
    let s = Server::with(folder(name), |c| c.limits = excalipanel_service::keys::Limits::parse("import=100,export=100").unwrap());
    let ann = s.user("Ann");
    let o = ann.organization("Acme");
    let l = ann.publish(&o, &Project::parse(include_str!("../../assets/architecture/checkout.excalipanel")).unwrap());
    let k = ann.program(&o, "Sync", "admin", &[&l]);
    Place { s, ann, o, l, k }
}

/// Sends a file as it is.
fn send(k: &Program, path: &str, text: &str, headers: &[(&str, &str)]) -> Answer {
    let auth = format!("Bearer {}", k.key);
    let mut all = vec![("authorization", auth.as_str())];
    all.extend(headers);
    http("POST", &format!("{}/api/v1{path}", k.address), &all, Some(("text/plain", text.as_bytes())))
}

/// A result as it is, and what it's said to be.
fn file(k: &Program, path: &str) -> (Vec<u8>, String, String) {
    let mut a = ureq::get(format!("{}/api/v1{path}", k.address)).header("authorization", format!("Bearer {}", k.key)).call().unwrap();
    let h = |a: &ureq::http::Response<ureq::Body>, n: &str| a.headers()[n].to_str().unwrap().to_string();
    (a.body_mut().read_to_vec().unwrap(), h(&a, "content-type"), h(&a, "content-disposition"))
}

/// Waits until a job came to an end.
#[track_caller]
fn ended(k: &Program, l: &str, begun: Answer) -> Value {
    assert_eq!(begun.status, 202, "{}", begun.text);
    fits(&begun.json, "Job");
    let at = format!("/landscapes/{l}/jobs/{}", begun.json["id"].as_str().unwrap());
    let start = Instant::now();
    loop {
        let v = k.get(&at).ok();
        if ["done", "failed"].contains(&v["state"].as_str().unwrap()) {
            fits(&v, "Job");
            return v;
        }
        assert!(start.elapsed() < Duration::from_secs(60), "it never ended: {v}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[track_caller]
fn fits(v: &Value, schema: &str) {
    let mut s = json!({ "$ref": format!("#/components/schemas/{schema}") });
    s["components"] = openapi()["components"].clone();
    let j = jsonschema::draft202012::new(&s).unwrap();
    let wrong: Vec<String> = j.iter_errors(v).map(|e| format!("{} at {}", e, e.instance_path())).collect();
    assert!(wrong.is_empty(), "{schema}: {wrong:#?}\n{v:#}");
}

impl Place {
    fn at(&self, rest: &str) -> String {
        format!("/landscapes/{}{rest}", self.l)
    }
    fn import(&self, text: &str) -> Value {
        ended(&self.k, &self.l, send(&self.k, &self.at("/imports"), text, &[]))
    }
    fn begin(&self, rest: &str, body: Value) -> Answer {
        self.k.send("POST", &self.at(rest), Some(body))
    }
    #[track_caller]
    fn made(&self, rest: &str, body: Value) -> (Vec<u8>, String, String) {
        let j = ended(&self.k, &self.l, self.begin(rest, body));
        assert_eq!(j["state"], "done", "{j}");
        let f = self.result(&j);
        assert_eq!((j["result"]["size"].as_u64(), j["result"]["mime"].as_str()), (Some(f.0.len() as u64), Some(f.1.as_str())));
        f
    }
    fn result(&self, j: &Value) -> (Vec<u8>, String, String) {
        file(&self.k, &self.at(&format!("/jobs/{}/result", j["id"].as_str().unwrap())))
    }
    fn model(&self) -> Model {
        self.ann.open(&self.l).p.model
    }
    fn seq(&self) -> u64 {
        self.s.s.store.seq(&self.l).unwrap()
    }
    fn sql(&self, q: &str) {
        assert!(self.s.s.store.db().execute(q, []).unwrap() > 0, "{q}");
    }
    /// The server is started again with the same data, and goes on.
    fn restart(&mut self) {
        let data = self.s.data.clone();
        self.s.go_on_with(data);
        let _in = runtime().enter();
        jobs::go_on(&self.s.s);
    }
    fn draft(&self) {
        self.ann.open(&self.l).ask(Deed::NewDraft { id: Some("try".into()), name: "Try".into(), description: String::new() }).ok();
    }
}

// -------------------------------------------------------------------------- importing

/// The acceptance test of I10, first part.
#[test]
fn the_same_import_changes_the_model_once() {
    let p = place("v1-import");
    let before = p.model();
    // what it would do, field by field, without anything being done
    let c = send(&p.k, &p.at("/imports/check"), &YAML, &[]).ok();
    fits(&c, "ImportCheck");
    assert_eq!((c["fine"].as_bool(), c["nothing"].as_bool(), c["issues"].as_array().unwrap().len()), (Some(true), Some(false), 0));
    let mut new: Vec<&str> = c["changes"].as_array().unwrap().iter().filter(|x| x.get("before").is_none() && x.get("field").is_none()).map(|x| x["subject"]["name"].as_str().unwrap()).collect();
    new.sort();
    assert_eq!((new, c["counts"]["new"].as_u64(), c["counts"]["changed"].as_u64()), (vec!["API", "Bank", "EU", "High", "Money", "No", "Pays", "Selling", "Shop"], Some(9), Some(0)));
    assert_eq!((p.model(), p.seq()), (before.clone(), 0));
    // asked for twice with the same key, at once and later
    let once = [("idempotency-key", "nightly-1")];
    let at = p.at("/imports");
    let both: Vec<_> = (0..2).map(|_| { let (k, at) = (p.k.clone(), at.clone()); std::thread::spawn(move || send(&k, &at, &YAML, &[("idempotency-key", "nightly-1")])) }).collect();
    let both: Vec<Answer> = both.into_iter().map(|t| t.join().unwrap()).collect();
    let a = both.iter().find(|a| a.status == 202).unwrap().clone();
    assert!(both.iter().all(|b| b.status == 409 || b.json["id"] == a.json["id"]));
    let j = ended(&p.k, &p.l, a.clone());
    assert_eq!((j["state"].as_str(), j["progress"].as_u64(), j["revision"].as_u64(), &j["counts"]), (Some("done"), Some(100), Some(1), &c["counts"]), "{j}");
    let after = p.model();
    assert!(after.objects.len() > before.objects.len() && after.objects.values().any(|o| o.external_id.as_deref() == Some("api")));
    p.s.s.store.db().execute("DELETE FROM answers", []).unwrap();
    assert_eq!(ended(&p.k, &p.l, send(&p.k, &at, &YAML, &once))["id"], j["id"]);
    assert_eq!((p.model(), p.seq()), (after.clone(), 1));
    // what it did is fetched by itself
    let r: Value = serde_json::from_slice(&p.result(&j).0).unwrap();
    assert_eq!((&r["counts"], r["nothing"].as_bool()), (&c["counts"], Some(false)));
    // the same content is no change, whoever asks, however many at once
    let many: Vec<_> = (0..4).map(|_| { let (k, at) = (p.k.clone(), at.clone()); std::thread::spawn(move || send(&k, &at, &YAML, &[])) }).collect();
    for a in many {
        let j = ended(&p.k, &p.l, a.join().unwrap());
        assert_eq!((j["state"].as_str(), j["counts"]["new"].as_u64(), j["counts"]["changed"].as_u64(), j["revision"].as_u64()), (Some("done"), Some(0), Some(0), Some(1)), "{j}");
    }
    assert_eq!((p.model(), p.seq()), (after, 1));
    assert_eq!(send(&p.k, &p.at("/imports/check"), &YAML, &[]).ok()["nothing"], true);
    // its name is on it
    assert_eq!(p.ann.open(&p.l).p.journal.last().unwrap().author, "Sync");
    // names with too many spaces are no reason for another change either
    let spaces = "format: excalipanel-model\nversion: 1\ndomains: [{ id: c, name: Commerce }]\nobjects:\n  - { id: x1, name: \"Two   words\", type: system, domain: c, links: [{ name: a, url: \"https://example.com\" }] }\n";
    assert_eq!(p.import(spaces)["counts"]["new"], 1);
    let n = p.seq();
    assert_eq!((p.import(spaces)["counts"]["same"].as_u64(), p.seq()), (Some(2), n));
}

/// What was looked at is what's done, or nothing.
#[test]
fn an_import_can_depend_on_a_revision() {
    let p = place("v1-import-since");
    let at = p.at("/imports");
    let looked = send(&p.k, &p.at("/imports/check"), &YAML, &[]);
    let seen = looked.header("revision").unwrap().to_string();
    p.ann.open(&p.l).does(vec![patch(Kind::Object, "shop", json!({ "caption": "Another" }))]).ok();
    let a = send(&p.k, &at, &YAML, &[("expected-revision", &seen)]);
    assert_eq!((a.status, a.json["error"].as_str()), (409, Some("conflict")), "{}", a.text);
    let j = ended(&p.k, &p.l, send(&p.k, &at, &YAML, &[("expected-revision", &seen), ("idempotency-key", "a")]));
    assert_eq!((j["state"].as_str(), j["problem"]["error"].as_str(), p.seq()), (Some("failed"), Some("conflict"), 1));
    let with = [("expected-revision", "1"), ("idempotency-key", "b")];
    let j = ended(&p.k, &p.l, send(&p.k, &at, &YAML, &with));
    assert_eq!((j["state"].as_str(), p.seq()), (Some("done"), 2));
    // the answer got lost, and it's asked for again
    p.s.s.store.db().execute("DELETE FROM answers", []).unwrap();
    assert_eq!(ended(&p.k, &p.l, send(&p.k, &at, &YAML, &with)), j);
    assert_eq!(send(&p.k, &at, &YAML, &[("expected-revision", "77")]).status, 400);
}

/// Imports that wait at the same time, each with something of its own, all count.
#[test]
fn imports_wait_for_each_other() {
    let p = place("v1-import-many");
    let text = |n: usize| format!("format: excalipanel-model\nversion: 1\ndomains: [{{ id: c, name: Commerce }}]\nobjects:\n  - {{ id: both, name: Both, type: system, domain: c }}\n  - {{ id: own{n}, name: Own {n}, type: system, domain: c }}\n");
    let all: Vec<Answer> = (0..6).map(|n| send(&p.k, &p.at("/imports"), &text(n), &[])).collect();
    // somebody else changes things meanwhile
    for n in 0..6 {
        p.ann.open(&p.l).does(vec![patch(Kind::Object, "shop", json!({ "caption": format!("At {n}") }))]);
    }
    for a in all {
        assert_eq!(ended(&p.k, &p.l, a)["state"], "done");
    }
    let m = p.model();
    let named = |s: &str| m.objects.values().filter(|o| o.name.starts_with(s)).count();
    assert_eq!((named("Own "), named("Both"), m.objects["shop"].caption.as_str()), (6, 1, "At 5"));
}

/// The acceptance test of I10, second part.
#[test]
fn an_import_that_fails_leaves_nothing() {
    let p = place("v1-import-fails");
    let before = p.ann.open(&p.l).p;
    // one of many is wrong
    let wrong = format!("{}  - {{ id: last, name: Lost, from: nowhere, to: shop }}\n", *YAML);
    let c = send(&p.k, &p.at("/imports/check"), &wrong, &[]).ok();
    assert_eq!((c["fine"].as_bool(), c["issues"].as_array().unwrap().len()), (Some(false), 1), "{c:#}");
    let j = p.import(&wrong);
    assert_eq!((j["state"].as_str(), j["problem"]["error"].as_str(), &j["problem"]["issues"]), (Some("failed"), Some("wrong"), &c["issues"]));
    let i = &j["problem"]["issues"][0];
    assert!(i["path"].as_str().unwrap().ends_with(".from") && i["line"].as_u64() == Some(wrong.lines().count() as u64) && i["message"].as_str().unwrap().contains("nowhere"), "{i}");
    assert!(j["result"].is_null() && j["counts"].is_null());
    let a = p.k.get(&p.at(&format!("/jobs/{}/result", j["id"].as_str().unwrap())));
    assert!(a.status == 409 && a.text.contains("nothing was imported"), "{}", a.text);
    // others that can't be
    for (text, why) in [
        ("{", "JSON"), ("format: excalipanel-model\nversion: 9\n", "newer"), ("just words", "no model"), ("format: excalipanel-model\nversion: 1\nobjects:\n  - { id: a, name: A, type: house }\n", "house"),
        ("a: &x 1\nb: *x\n", "aliases"), (&p.ann.open(&p.l).p.to_file(), "Open it instead"),
        // the model itself can't be like that: the same name twice in a domain
        ("format: excalipanel-model\nversion: 1\ndomains: [{ id: c, name: Commerce }]\nobjects:\n  - { id: a, name: Fine, type: system, domain: c }\n  - { id: b, name: Shop, type: system, domain: c }\n", "already"),
    ] {
        let j = p.import(text);
        assert!(j["state"] == "failed" && j["problem"]["issues"].to_string().contains(why), "{why}: {j}");
    }
    assert_eq!((send(&p.k, &p.at("/imports"), " \n", &[]).status, send(&p.k, &p.at("/imports?known=maybe"), &YAML, &[]).status, send(&p.k, &p.at("/imports?colour=red"), &YAML, &[]).status), (400, 400, 400));
    let large = " ".repeat(MOST_BYTES) + &YAML;
    assert_eq!((send(&p.k, &p.at("/imports"), &large, &[]).status, send(&p.k, &p.at("/imports/check"), &large, &[]).status), (400, 400));
    let after = p.ann.open(&p.l).p;
    assert_eq!((after.model, after.revision, after.journal.len(), p.seq()), (before.model, before.revision, before.journal.len(), 0));
}

#[test]
fn what_is_there_can_stay_and_a_proposal_can_be_imported_into() {
    let p = place("v1-import-draft");
    p.draft();
    let writes = p.ann.program(&p.o, "Editor", "write", &[&p.l]);
    let reads = p.ann.program(&p.o, "Report", "read", &[&p.l]);
    let now = p.model();
    // only admins import into a landscape, and whoever changes one into a proposal. Whoever reads finds out what would come of it
    for (k, into, draft) in [(&reads, 403, 403), (&writes, 403, 202)] {
        assert_eq!((send(k, &p.at("/imports/check"), &YAML, &[]).status, send(k, &p.at("/imports/check?draft=try"), &YAML, &[]).status), (200, 200));
        assert_eq!(send(k, &p.at("/imports"), &YAML, &[]).status, into);
        let a = send(k, &p.at("/imports?draft=try"), &YAML, &[]);
        assert_eq!(a.status, draft, "{}", a.text);
        if draft == 202 {
            assert_eq!(ended(k, &p.l, a)["state"], "done");
        }
    }
    assert_eq!(p.model(), now);
    let d = p.ann.open(&p.l).p.drafts[0].model.clone();
    assert!(d.objects.values().any(|o| o.external_id.as_deref() == Some("api")));
    assert_eq!((send(&writes, &p.at("/imports/check?draft=try"), &YAML, &[]).ok()["nothing"].as_bool(), send(&writes, &p.at("/imports?draft=other"), &YAML, &[]).status, send(&writes, &p.at("/imports/check?version=x"), &YAML, &[]).status), (Some(true), 404, 400));
    // what's there already is only changed if that's wanted
    p.import(&YAML);
    let other = YAML.replace("name: API", "name: Interface");
    assert_ne!(other, *YAML);
    let named = |m: &Model| m.objects.values().find(|o| o.external_id.as_deref() == Some("api")).unwrap().name.clone();
    ended(&p.k, &p.l, send(&p.k, &p.at("/imports?known=keep"), &other, &[]));
    assert_eq!(named(&p.model()), "API");
    let c = send(&p.k, &p.at("/imports/check"), &other, &[]).ok();
    let one = &c["changes"].as_array().unwrap()[..];
    assert!(one.len() == 1 && one[0]["field"] == "name" && one[0]["before"] == "API" && one[0]["after"] == "Interface", "{one:?}");
    p.import(&other);
    assert_eq!(named(&p.model()), "Interface");
    // C4 of Mermaid, with its diagram, and once again
    let c4 = "C4Context\n  title Money\n  Person(clerk, \"Clerk\")\n  System(ledger, \"Ledger\")\n  Rel(clerk, ledger, \"Books\")\n";
    assert_eq!(p.import(c4)["state"], "done");
    assert!(p.model().diagrams.values().any(|d| d.name == "Money" && d.placements.len() == 2 && d.edges.len() == 1));
    let n = p.seq();
    assert_eq!((p.import(c4)["state"].as_str(), p.seq()), (Some("done"), n));
}

// ------------------------------------------------------------------- the server is stopped

#[test]
fn jobs_go_on_after_a_restart() {
    let mut p = place("v1-jobs-restart");
    // one that was made, but the server was stopped before that was noted
    let j = p.import(&YAML);
    let (id, m) = (j["id"].as_str().unwrap().to_string(), p.model());
    p.sql(&format!("UPDATE jobs SET state = 'running', tries = 2, ended = NULL, revision = NULL, mime = NULL, name = NULL, size = NULL WHERE id = '{id}'"));
    p.restart();
    let again = ended(&p.k, &p.l, Answer { status: 202, json: p.k.get(&p.at(&format!("/jobs/{id}"))).ok(), text: String::new(), headers: vec![] });
    assert_eq!((again["state"].as_str(), again["revision"].as_u64(), &again["counts"]), (Some("done"), Some(1), &j["counts"]));
    assert_eq!((p.model(), p.seq()), (m, 1));
    assert!(p.result(&again).0.len() > 100);
    // one that was in the middle, and one that only waited. Another one of the organization seems to run, so neither begins yet
    let q = "INSERT INTO jobs (id, organization, landscape, user, kind, asked, state, created, tries) SELECT 'other', organization, id, 'nobody', 'export', '{\"do\":\"export\",\"format\":\"json\"}', 'running', 0, 5 FROM landscapes";
    p.sql(q);
    let (a, b) = (send(&p.k, &p.at("/imports"), &YAML.replace("name: API", "name: Interface"), &[]), p.begin("/exports", json!({ "format": "json" })));
    std::thread::sleep(Duration::from_millis(100));
    let state = |p: &Place, a: &Answer| p.k.get(&p.at(&format!("/jobs/{}", a.json["id"].as_str().unwrap()))).ok()["state"].as_str().unwrap().to_string();
    assert_eq!((state(&p, &a), state(&p, &b)), ("waiting".into(), "waiting".into()));
    p.sql(&format!("UPDATE jobs SET state = 'running', tries = 1 WHERE id = '{}'", a.json["id"].as_str().unwrap()));
    p.restart();
    assert_eq!((ended(&p.k, &p.l, a.clone())["state"].as_str(), ended(&p.k, &p.l, b)["state"].as_str()), (Some("done"), Some("done")));
    assert_eq!(p.seq(), 2);
    // one that was begun again and again is given up, and says so
    let other = p.k.get(&p.at("/jobs/other")).ok();
    assert!(other["state"] == "failed" && other["problem"]["message"].as_str().unwrap().contains("stopped twice"), "{other}");
    p.sql(&format!("UPDATE jobs SET state = 'waiting', id = 'late', result = NULL WHERE id = '{}'", a.json["id"].as_str().unwrap()));
    p.s.pass(0);
    p.sql("UPDATE jobs SET created = created - 90000000 WHERE id = 'late'");
    p.restart();
    let late = p.k.get(&p.at("/jobs/late")).ok();
    assert!(late["state"] == "failed" && late["problem"]["message"].as_str().unwrap().contains("too long"), "{late}");
    assert_eq!(p.seq(), 2);
}

// ----------------------------------------------------------------------------- who may

/// The acceptance test of I10, third part.
#[test]
fn rights_are_looked_at_before_a_result_is_given() {
    use excalipanel_service::keys::{Level, NewKey};
    let p = place("v1-jobs-may");
    let ben = p.s.user("Ben");
    p.s.join(&p.o, &ben, "editor", "none");
    let give = |access: &str| assert_eq!(p.ann.send("PATCH", &format!("/organizations/{}/members/{}", p.o, ben.id), Some(json!({ "grants": { p.l.clone(): access } }))).status, 204);
    give("edit");
    p.ann.send("PATCH", &format!("/organizations/{}", p.o), Some(json!({ "settings": { "assistants": "write" } }))).ok();
    let (id, key) = p.s.s.add_assistant(&p.o, &ben.id, &NewKey { name: "Helper".into(), level: Level::Write, landscapes: None, days: None }).unwrap();
    let k = Program { id, key, address: p.s.address.clone() };
    p.draft();
    let e = ended(&k, &p.l, k.send("POST", &p.at("/exports"), Some(json!({ "format": "json" }))));
    let i = ended(&k, &p.l, send(&k, &p.at("/imports?draft=try"), &YAML, &[]));
    let result = |k: &Program, j: &Value| k.get(&p.at(&format!("/jobs/{}/result", j["id"].as_str().unwrap()))).status;
    let about = |k: &Program, j: &Value| k.get(&p.at(&format!("/jobs/{}", j["id"].as_str().unwrap()))).status;
    assert_eq!((result(&k, &e), result(&k, &i)), (200, 200));
    // others don't know of it, but for admins
    let another = p.ann.program(&p.o, "Another", "write", &[]);
    assert_eq!((result(&another, &e), about(&another, &e), result(&p.k, &e), about(&p.k, &e)), (404, 404, 200, 200));
    assert_eq!((another.get(&p.at("/jobs")).ok()["items"].as_array().unwrap().len(), k.get(&p.at("/jobs?kind=export")).ok()["items"].as_array().unwrap().len(), p.k.get(&p.at("/jobs?state=done")).ok()["items"].as_array().unwrap().len()), (0, 1, 2));
    // whoever only looks can't have what came of a change any more, and whoever can't look nothing
    give("view");
    assert_eq!((result(&k, &e), result(&k, &i)), (200, 403));
    // one that waits is looked at again when it's its turn
    give("edit");
    p.sql("INSERT INTO jobs (id, organization, landscape, user, kind, asked, state, created) SELECT 'busy', organization, id, 'nobody', 'export', '{\"do\":\"export\",\"format\":\"json\"}', 'running', 0 FROM landscapes");
    let waits = send(&k, &p.at("/imports?draft=try"), &YAML.replace("name: API", "name: Interface"), &[]);
    let (exports, seq) = (k.send("POST", &p.at("/exports"), Some(json!({ "format": "json" }))), p.seq());
    give("none");
    assert_eq!((result(&k, &e), about(&k, &e), k.get(&p.at("/jobs")).status, k.get("/landscapes/nothing/jobs").status), (404, 404, 404, 404));
    p.sql("DELETE FROM jobs WHERE id = 'busy'");
    {
        let _in = runtime().enter();
        jobs::go_on(&p.s.s);
    }
    // the admin sees how they ended
    for a in [waits, exports] {
        let j = ended(&p.k, &p.l, a);
        assert!(j["state"] == "failed" && j["problem"]["error"] == "not-found" && j["result"].is_null(), "{j}");
    }
    assert_eq!(p.seq(), seq);
    // the landscape is deleted, and so is all that was made of it
    let mine = ended(&p.k, &p.l, p.begin("/exports", json!({ "format": "json" })));
    p.ann.send("DELETE", &format!("/landscapes/{}", p.l), None);
    assert_eq!((result(&p.k, &mine), about(&p.k, &mine)), (404, 404));
    p.ann.send("DELETE", &format!("/organizations/{}/keys/{}", p.o, p.k.id), None);
    assert_eq!(result(&p.k, &mine), 401);
}

#[test]
fn a_key_for_another_landscape_learns_nothing() {
    let p = place("v1-jobs-scope");
    let other = p.ann.landscape(&p.o);
    let (scoped, theirs) = (p.ann.program(&p.o, "Other", "admin", &[&other]), { let ben = p.s.user("Ben"); let o = ben.organization("Theirs"); ben.program(&o, "Theirs", "admin", &[]) });
    let j = ended(&p.k, &p.l, p.begin("/exports", json!({ "format": "yaml" })));
    let id = j["id"].as_str().unwrap();
    for k in [&scoped, &theirs] {
        for (method, rest, body) in [
            ("GET", format!("/jobs/{id}"), None), ("GET", format!("/jobs/{id}/result"), None), ("GET", "/jobs".into(), None), ("DELETE", format!("/jobs/{id}"), None), ("POST", "/exports".into(), Some(json!({ "format": "json" }))),
            ("POST", "/diagrams/business/pictures".into(), Some(json!({}))),
        ] {
            let (a, b) = (k.send(method, &p.at(&rest), body.clone()), k.send(method, &format!("/landscapes/nothing{rest}"), body));
            assert_eq!((a.status, &a.text), (404, &b.text), "{method} {rest}");
        }
        assert_eq!((send(k, &p.at("/imports"), &YAML, &[]).status, send(k, &p.at("/imports/check"), &YAML, &[]).status), (404, 404));
    }
    // nor does it help to say that it's one of its own landscape
    assert_eq!(scoped.get(&format!("/landscapes/{other}/jobs/{id}/result")).status, 404);
    // whoever only reads exports too, and that changes nothing of the landscape
    let reads = p.ann.program(&p.o, "Report", "read", &[&p.l]);
    let mine = ended(&reads, &p.l, reads.send("POST", &p.at("/exports"), Some(json!({ "format": "markdown" }))));
    assert_eq!((mine["state"].as_str(), reads.send("DELETE", &p.at(&format!("/jobs/{}", mine["id"].as_str().unwrap())), None).status, p.seq()), (Some("done"), 403, 0));
}

// ------------------------------------------------------------------------ limits and days

#[test]
fn jobs_are_limited_and_results_are_deleted() {
    let p = place("v1-jobs-limits");
    let j = ended(&p.k, &p.l, p.begin("/exports", json!({ "format": "json" })));
    let at = p.at(&format!("/jobs/{}", j["id"].as_str().unwrap()));
    // so many at once, and no more. That's for an organization, and others go on
    p.sql(&format!("WITH RECURSIVE n (i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {}) INSERT INTO jobs (id, organization, landscape, user, kind, asked, state, created) \
        SELECT 'fill' || i, organization, l.id, 'nobody', 'export', '{{\"do\":\"export\",\"format\":\"json\"}}', 'running', 0 FROM landscapes l, n", jobs::MOST_JOBS));
    let a = p.begin("/exports", json!({ "format": "json" }));
    assert_eq!((a.status, a.json["error"].as_str()), (429, Some("too-many")), "{}", a.text);
    let ben = p.s.user("Ben");
    let theirs = ben.organization("Theirs");
    let (l, k) = (ben.landscape(&theirs), ben.program(&theirs, "Theirs", "read", &[]));
    assert_eq!(ended(&k, &l, k.send("POST", &format!("/landscapes/{l}/exports"), Some(json!({ "format": "json" }))))["state"], "done");
    p.sql("DELETE FROM jobs WHERE id LIKE 'fill%'");
    // too much is kept
    p.sql(&format!("INSERT INTO jobs (id, organization, landscape, user, kind, asked, state, created, ended, size, result, name, mime) SELECT 'large', organization, id, 'nobody', 'export', '{{\"do\":\"export\",\"format\":\"json\"}}', 'done', 0, {}, {}, x'00', 'x', 'application/json' FROM landscapes WHERE id = '{}'", START, jobs::MOST_KEPT, p.l));
    let full = ended(&p.k, &p.l, p.begin("/exports", json!({ "format": "json" })));
    assert!(full["state"] == "failed" && full["problem"]["message"].as_str().unwrap().contains("Too many results"), "{full}");
    assert_eq!(p.import(&YAML)["state"], "done", "an import isn't undone for that");
    assert_eq!((p.k.send("DELETE", &p.at("/jobs/large"), None).status, p.k.get(&p.at("/jobs/large")).status), (204, 404));
    assert_eq!(ended(&p.k, &p.l, p.begin("/exports", json!({ "format": "json" })))["state"], "done");
    // counted for what they are
    let u = p.ann.get(&format!("/organizations/{}/usage", p.o)).ok();
    let of = |m: &str| u["days"].as_array().unwrap().iter().filter(|d| d["meter"] == m).map(|d| d["count"].as_i64().unwrap()).sum::<i64>();
    assert_eq!((of("import"), of("export")), (1, 4));
    // after a day it isn't given any more, whether or not it was deleted yet
    p.s.pass(DAY - 1000);
    assert_eq!(p.k.get(&format!("{at}/result")).status, 200);
    p.s.pass(1000);
    let a = p.k.get(&format!("{at}/result"));
    assert!(a.status == 409 && a.text.contains("after a day") && p.k.get(&at).ok()["result"].is_null(), "{}", a.text);
    p.s.pass(1000);
    p.s.s.forget_jobs().unwrap();
    let count = |q: &str| p.s.s.store.db().query_row(q, [], |r| r.get::<_, i64>(0)).unwrap();
    assert_eq!((count("SELECT count(*) FROM jobs WHERE result IS NOT NULL OR input IS NOT NULL"), p.k.get(&at).ok()["state"].as_str()), (0, Some("done")));
    p.s.pass(30 * DAY);
    p.s.s.forget_jobs().unwrap();
    assert_eq!((count("SELECT count(*) FROM jobs"), p.k.get(&at).status), (0, 404));
}

// -------------------------------------------------------------------------- what's made

#[test]
fn landscapes_are_exported() {
    let p = place("v1-export");
    let project = p.ann.open(&p.l).p;
    let (json, mime, name) = p.made("/exports", json!({ "format": "json", "schemaVersion": 1 }));
    assert_eq!((mime.as_str(), name.as_str()), ("application/json", "attachment; filename=\"Checkout example.json\""));
    let own = Export { model: &project.model, project: &project.id, revision: project.revision, label: String::new(), scope: Scope::Landscape, redact: true, time: START }.run().unwrap();
    assert_eq!(serde_json::from_slice::<Value>(&json).unwrap(), serde_json::to_value(&own).unwrap());
    // YAML has the same in it, and either one changes nothing where it's from
    let (yaml, mime, _) = p.made("/exports", json!({ "format": "yaml" }));
    assert_eq!(mime, "application/yaml");
    for text in [&json, &yaml] {
        let c = send(&p.k, &p.at("/imports/check"), std::str::from_utf8(text).unwrap(), &[]).ok();
        assert!(c["fine"] == true && c["nothing"] == true && c["counts"]["same"].as_u64().unwrap() > 20, "{c:#}");
    }
    // somewhere else both make the same
    let two: Vec<Vec<String>> = [&json, &yaml].into_iter().map(|text| {
        let l = p.ann.publish(&p.o, &Project::empty("New", "Commerce"));
        let k = p.ann.program(&p.o, "New", "admin", &[&l]);
        let j = ended(&k, &l, send(&k, &format!("/landscapes/{l}/imports"), std::str::from_utf8(text).unwrap(), &[]));
        assert_eq!(j["state"], "done", "{j}");
        let m = p.ann.open(&l).p.model;
        let mut all: Vec<String> = m.objects.values().map(|o| format!("{} {:?} {} {} {}", m.path_of(&o.id), o.kind, o.caption, o.description, o.tags.len())).chain(m.connections.values().map(|c| format!("{} {} {}", m.path_of(&c.from), c.name, m.path_of(&c.to)))).collect();
        all.sort();
        all
    }).collect();
    assert!(two[0] == two[1] && two[0].len() == project.model.objects.len() + project.model.connections.len());
    // all of it, as a project of its own
    let (file, _, name) = p.made("/exports", json!({ "format": "excalipanel" }));
    let q = Project::parse(std::str::from_utf8(&file).unwrap()).unwrap();
    assert!(q.model == project.model && q.id != project.id && name.contains("Checkout example.excalipanel"));
    // parts, proposals and versions
    let part = |body: Value| serde_json::from_slice::<Value>(&p.made("/exports", body).0).unwrap();
    let e = part(json!({ "format": "json", "object": "shop" }));
    assert_eq!((e["scope"]["id"].as_str(), e["objects"].as_array().unwrap().iter().any(|o| o["id"] == "bank")), (Some("shop"), false));
    p.draft();
    p.k.send("PATCH", &p.at("/objects/shop?draft=try"), Some(json!({ "name": "Only here" }))).ok();
    p.ann.open(&p.l).ask(Deed::KeepVersion { id: Some("v1".into()), name: "Then".into(), notes: String::new() }).ok();
    p.k.send("PATCH", &p.at("/objects/shop"), Some(json!({ "name": "Later" }))).ok();
    let named = |v: &Value| v["objects"].as_array().unwrap().iter().find(|o| o["id"] == "shop").unwrap()["name"].as_str().unwrap().to_string();
    let (d, v, now) = (part(json!({ "format": "json", "draft": "try" })), part(json!({ "format": "json", "version": "v1" })), part(json!({ "format": "json" })));
    assert_eq!((named(&d), named(&v), named(&now)), ("Only here".into(), "Shop".into(), "Later".into()));
    assert!(d["source"]["label"].as_str().unwrap().contains("Try") && v["source"]["label"].as_str().unwrap().contains("Then"));
    // documents
    for (format, begins) in [("html", "<!DOCTYPE html>"), ("markdown", "# Checkout"), ("llms", "# Checkout"), ("objects-csv", ""), ("connections-csv", ""), ("dependencies", "{")] {
        let (b, ..) = p.made("/exports", json!({ "format": format }));
        let s = String::from_utf8_lossy(&b).to_string();
        assert!(s.to_lowercase().starts_with(&begins.to_lowercase()) && s.contains("Orders API"), "{format}: {}", s.chars().take(200).collect::<String>());
    }
    let size = |b: &[u8]| { let s = String::from_utf8_lossy(b).to_string(); let at = s.find("/MediaBox").unwrap(); s[at..at + 40].split(['[', ']']).nth(1).unwrap().split_whitespace().skip(2).map(|n| n.parse::<f64>().unwrap()).collect::<Vec<_>>() };
    let (up, side) = (size(&p.made("/exports", json!({ "format": "pdf", "diagram": "business" })).0), size(&p.made("/exports", json!({ "format": "pdf", "diagram": "business", "orientation": "landscape", "paper": "a3" })).0));
    assert!(up[0] < up[1] && side[0] > side[1] && side[1] > up[0], "{up:?} {side:?}");
    p.s.pass(60_000);
    // what makes no sense
    for (body, status) in [
        (json!({}), 400), (json!({ "format": "word" }), 400), (json!({ "format": "json", "schemaVersion": 4 }), 400), (json!({ "format": "json", "schemaVersion": 0 }), 400), (json!({ "format": "pdf", "schemaVersion": 1 }), 400), (json!({ "format": "json", "paper": "a4" }), 400),
        (json!({ "format": "json", "object": "shop", "diagram": "business" }), 400), (json!({ "format": "excalipanel", "draft": "try" }), 400), (json!({ "format": "json", "draft": "try", "version": "v1" }), 400), (json!({ "format": "json", "colour": 1 }), 400),
        (json!({ "format": "json", "schemaVersion": 2 }), 202), (json!({ "format": "json", "object": "nothing" }), 404), (json!({ "format": "json", "draft": "nothing" }), 404), (json!({ "format": "json", "version": "nothing" }), 404),
    ] {
        assert_eq!(p.begin("/exports", body.clone()).status, status, "{body}");
    }
}

#[test]
fn diagrams_are_drawn_as_the_app_draws_them() {
    let p = place("v1-render");
    let m = p.model();
    let d = &m.diagrams["inside"];
    let scene = |what: Shown| picture::picture(&m, d, &Default::default(), &what);
    let tag = |v: &str| Facet::new(About::Tag, v);
    let at = "/diagrams/inside/pictures";
    let plain = picture::svg(&scene(Shown::default()), &Look { width: 900.0, ..Default::default() }).unwrap();
    let as_text = |b: Vec<u8>| String::from_utf8(b).unwrap();
    let (svg, mime, name) = p.made(at, json!({ "format": "svg", "width": 900 }));
    assert_eq!((as_text(svg), mime.as_str(), name.as_str()), (plain.clone(), "image/svg+xml", "attachment; filename=\"Inside the shop.svg\""));
    let dark = Look { width: 700.0, dark: true, background: false, ..Default::default() };
    assert_eq!(p.made(at, json!({ "width": 700, "theme": "dark", "background": false })).0, picture::png(&scene(Shown::default()), &dark).unwrap());
    // a flow, and only one way through it
    let flow = |path: Option<&str>| picture::svg(&scene(Shown { flow: Some("flow-order".into()), path: path.map(Into::into), ..Default::default() }), &Look { width: 900.0, ..Default::default() }).unwrap();
    let whole = as_text(p.made(at, json!({ "format": "svg", "width": 900, "flow": "flow-order" })).0);
    let way = as_text(p.made(at, json!({ "format": "svg", "width": 900, "flow": "flow-order", "path": "o4b" })).0);
    assert!(whole == flow(None) && way == flow(Some("o4b")) && whole != way && whole != plain);
    // a flow by itself, and a key for what's on the diagram
    let f = &m.flows["flow-order"];
    for (how, told) in [("dynamic", dynamic::Told::Dynamic), ("sequence", dynamic::Told::Sequence)] {
        let own = picture::svg(&dynamic::told(&m, f, told, &Default::default()).unwrap(), &Look { width: 900.0, ..Default::default() }).unwrap();
        assert!(as_text(p.made(at, json!({ "format": "svg", "width": 900, "flow": "flow-order", "flowAs": how })).0) == own, "{how}");
    }
    assert_eq!((p.begin(at, json!({ "flowAs": "dynamic" })).status, p.begin(at, json!({ "flow": "flow-order", "flowAs": "dynamic", "key": true })).status), (400, 400));
    let keyed = picture::svg(&scene(Shown { key: true, ..Default::default() }), &Look { width: 900.0, ..Default::default() }).unwrap();
    assert!(as_text(p.made(at, json!({ "format": "svg", "width": 900, "key": true })).0) == keyed && keyed != plain);
    // filters. What's hidden is in no part of the file
    let overlay = Overlay { focus: [tag("t-critical")].into(), hide: [tag("t-personal")].into(), ..Default::default() };
    let own = picture::svg(&scene(Shown { overlay, ..Default::default() }), &Look { width: 900.0, ..Default::default() }).unwrap();
    let seen = as_text(p.made(at, json!({ "format": "svg", "width": 900, "focus": { "tags": ["t-critical"] }, "hide": { "tags": ["t-personal"] } })).0);
    assert!(seen == own && seen != plain);
    let hidden = m.objects.values().find(|o| o.tags.contains(&"t-personal".into())).unwrap().name.clone();
    let drawing = |hide: Value| {
        let png = p.made(at, json!({ "width": 400, "editable": true, "hide": hide })).0;
        excalidraw_rs::embed::drawing(&png).unwrap()
    };
    assert!(drawing(json!({})).contains(&hidden) && !drawing(json!({ "tags": ["t-personal"] })).contains(&hidden), "{hidden}");
    // twice as large by itself
    let size = |b: &[u8]| (u32::from_be_bytes(b[16..20].try_into().unwrap()), u32::from_be_bytes(b[20..24].try_into().unwrap()));
    let (one, two) = (size(&p.made(at, json!({ "scale": 1 })).0), size(&p.made(at, json!({})).0));
    assert!(two.0.abs_diff(2 * one.0) <= 2 && two.1.abs_diff(2 * one.1) <= 2, "{one:?} {two:?}");
    // on paper, and as large as it is
    let media = |b: Vec<u8>| { let s = String::from_utf8_lossy(&b).to_string(); assert!(s.starts_with("%PDF")); let at = s.find("/MediaBox").unwrap(); s[at..at + 40].split(['[', ']']).nth(1).unwrap().split_whitespace().skip(2).map(|n| n.parse::<f64>().unwrap()).collect::<Vec<_>>() };
    let (a4, side) = (media(p.made(at, json!({ "format": "pdf", "paper": "a4" })).0), media(p.made(at, json!({ "format": "pdf", "paper": "a4", "orientation": "landscape" })).0));
    assert!((a4[0] - 595.0).abs() < 1.0 && (side[1] - 595.0).abs() < 1.0, "{a4:?} {side:?}");
    assert!(media(p.made(at, json!({ "format": "pdf", "theme": "dark" })).0)[0] > 700.0);
    // a proposal says which one it is
    p.draft();
    let try_it = as_text(p.made(at, json!({ "format": "svg", "width": 900, "draft": "try" })).0);
    assert_ne!(try_it, plain);
    p.s.pass(60_000);
    // what can't be drawn fails plainly
    p.k.send("POST", &p.at("/diagrams"), Some(json!({ "id": "empty", "name": "Empty", "scope": "shop" }))).ok();
    let j = ended(&p.k, &p.l, p.begin("/diagrams/empty/pictures", json!({})));
    assert!(j["state"] == "failed" && j["problem"]["message"] == "There's nothing on it.", "{j}");
    let j = ended(&p.k, &p.l, p.begin(at, json!({ "width": 16000 })));
    assert!(j["state"] == "failed" && j["problem"]["message"].as_str().unwrap().contains("too large"), "{j}");
    for body in [
        json!({ "width": 5 }), json!({ "width": 20000 }), json!({ "scale": 100 }), json!({ "scale": 1, "width": 100 }), json!({ "format": "pdf", "scale": 2 }), json!({ "paper": "a4" }), json!({ "format": "pdf", "orientation": "landscape" }),
        json!({ "flow": "flow-pay" }), json!({ "path": "o4b" }), json!({ "flow": "flow-order", "path": "nothing" }), json!({ "hide": { "tags": ["nothing"] } }), json!({ "hide": { "colour": 1 } }), json!({ "format": "gif" }),
    ] {
        let a = p.begin(at, body.clone());
        assert_eq!(a.status, 400, "{body}: {}", a.text);
    }
    assert_eq!((p.begin("/diagrams/nothing/pictures", json!({})).status, p.begin(at, json!({ "draft": "nothing" })).status), (404, 404));
}
