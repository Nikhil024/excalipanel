//! What was brought where and when (A04): told by people, by pipelines with a key that can do nothing else, and by GitHub and GitLab. What they send is as
//! their public documentation has it.

mod support;
use excalidraw_rs::architecture::delivery::{Release, ReleaseStatus, ReportedBy};
use excalidraw_rs::architecture::shared::Deed;
use excalidraw_rs::architecture::*;
use excalipanel_service::delivery::{fits, time_of};
use hmac::{Hmac, KeyInit, Mac};
use serde_json::{Value, json};
use std::sync::Arc;
use support::company::*;
use support::*;

const HOUR: i64 = 60 * 60 * 1000;

struct Place {
    c: Company,
    live: Id,
    staging: Id,
    shop: Id,
}

/// A landscape with two environments.
fn place(name: &str) -> Place {
    let c = company(name);
    let env = |id: &str, name: &str, order: f64| Command::Put { record: Record::Environment(Arc::new(Environment { id: id.into(), name: name.into(), order, ..Default::default() })) };
    let x = c.ann.open(&c.l);
    x.does(vec![env("env-live", "Live", 0.0), env("env-staging", "Staging", 1.0)]).ok();
    let shop = x.id("Shop");
    Place { c, live: "env-live".into(), staging: "env-staging".into(), shop }
}

impl Place {
    fn at(&self, p: &str) -> String {
        format!("/landscapes/{}{p}", self.c.l)
    }
    fn all(&self, u: &User) -> Vec<Release> {
        serde_json::from_value(u.get(&self.at("/releases")).ok()["releases"].clone()).unwrap()
    }
    fn hook(&self, v: Value) -> (Id, String, String) {
        let mut all = json!({ "name": "From the forge", "pattern": "v*", "environment": "Live", "objects": ["Shop"] });
        v.as_object().unwrap().iter().for_each(|(k, v)| all[k] = v.clone());
        let h = self.c.ann.send("POST", &self.at("/release-hooks"), Some(all)).ok();
        let text = |k: &str| h[k].as_str().unwrap().to_string();
        // it's told at the name of the server, and tests come over a wire
        assert!(text("address").ends_with(&format!("/incoming/{}", text("id"))));
        (text("id"), format!("{}/incoming/{}", self.c.s.address, text("id")), text("secret"))
    }
}

fn hub_signature(secret: &str, body: &[u8]) -> String {
    let mut m = <Hmac<sha2::Sha256> as KeyInit>::new_from_slice(secret.as_bytes()).unwrap();
    m.update(body);
    format!("sha256={}", excalipanel_service::hex(&m.finalize().into_bytes()))
}

fn from_github(url: &str, secret: &str, event: &str, body: &str) -> Answer {
    http("POST", url, &[("x-github-event", event), ("x-hub-signature-256", &hub_signature(secret, body.as_bytes()))], Some(("application/json", body.as_bytes())))
}

fn from_gitlab(url: &str, secret: &str, body: &str) -> Answer {
    http("POST", url, &[("x-gitlab-event", "Release Hook"), ("x-gitlab-token", secret)], Some(("application/json", body.as_bytes())))
}

#[test]
fn people_tell_of_releases() {
    let p = place("releases-people");
    let events = p.c.cleo.listen(&p.c.l, 1);
    let new = json!({ "id": "r1", "version": "1.4.0", "objects": ["Shop"], "environment": "live", "notes": "Gift cards", "commit": "abc", "committed": START - HOUR });
    // who edits tells of them, who looks sees them, and for others there's nothing
    assert_eq!(p.c.each("POST", &p.at("/releases"), Some(json!({ "version": "x" }))), [400, 400, 403, 404]);
    assert_eq!(p.c.each("GET", &p.at("/releases"), None), [200, 200, 200, 404]);
    let r: Release = serde_json::from_value(p.c.ben.send("POST", &p.at("/releases"), Some(new.clone())).ok()).unwrap();
    assert_eq!((r.version.as_str(), r.status, r.time, r.author.as_str(), r.source), ("1.4.0", ReleaseStatus::Live, START, "Ben", ReportedBy::Hand));
    assert_eq!((r.objects[0].name.as_str(), &r.objects[0].id, &r.environment.id, r.committed), ("Shop", &p.shop, &p.live, Some(START - HOUR)));
    // whoever has it open sees it at once
    let told: Release = serde_json::from_value(events.wait("release")).unwrap();
    assert_eq!(told, r);
    // the same once more is the same, and another one can't take its id
    assert_eq!(p.c.ben.send("POST", &p.at("/releases"), Some(new.clone())).status, 201);
    assert_eq!(p.c.ben.send("POST", &p.at("/releases"), Some(json!({ "id": "r1", "version": "2", "objects": ["Shop"], "environment": "Live" }))).status, 409);
    assert_eq!(p.all(&p.c.cleo), std::slice::from_ref(&r));
    // taken back two hours later: it was live since before
    p.c.s.pass(2 * HOUR);
    assert_eq!(p.c.each("PATCH", &p.at("/releases/r1"), Some(json!({ "status": "taken-back" }))), [200, 200, 403, 404]);
    let r = &p.all(&p.c.ann)[0];
    assert_eq!((r.status, r.time, r.back), (ReleaseStatus::TakenBack, START, Some(START + 2 * HOUR)));
    // it's no change of the landscape, so nobody has to join anything
    assert_eq!(p.c.ben.open(&p.c.l).seq, 1);
    assert!(p.c.ben.open(&p.c.l).p.releases.is_empty());
    // what makes no sense isn't kept
    for (v, why) in [
        (json!({ "version": "", "objects": ["Shop"], "environment": "Live" }), "version"), (json!({ "version": "1", "objects": [], "environment": "Live" }), "Say what"),
        (json!({ "version": "1", "objects": ["Nothing"], "environment": "Live" }), "There's no system"), (json!({ "version": "1", "objects": ["Shop"], "environment": "Moon" }), "There's: Live, Staging"),
        (json!({ "version": "1", "objects": ["Shop"], "environment": "Live", "time": START + 100 * DAY }), "future"), (json!({ "version": "1", "objects": ["Shop"], "environment": "Live", "url": "javascript:alert(1)" }), "https://"),
        (json!({ "version": "1", "objects": ["Shop"], "environment": "Live", "time": "yesterday" }), "isn't a time"), (json!({ "version": "1", "objects": ["Shopper"], "environment": "Live" }), "There's no system"),
    ] {
        let a = p.c.ben.send("POST", &p.at("/releases"), Some(v));
        assert!(a.status == 400 && a.text.contains(why), "{}", a.text);
    }
    assert_eq!(p.c.each("DELETE", &p.at("/releases/r1"), None), [204, 404, 403, 404]);
    assert_eq!(events.wait("release")["status"], "taken-back");
    assert_eq!(events.wait("release"), json!({ "id": "r1", "gone": true }));
}

/// A pipeline has a key that can do this and nothing else.
#[test]
fn a_key_for_releases_does_nothing_else() {
    let p = place("releases-key");
    let ci = p.c.ann.program(&p.c.o, "Pipeline", "report", &[&p.c.l]);
    let l = |x: &str| format!("/landscapes/{}{x}", p.c.l);
    let new = json!({ "id": "web-17", "version": "v2.0", "objects": ["Shop"], "environment": "Live", "status": "under-way", "author": "Ben, by the pipeline", "committed": "2026-12-31T12:00:00+01:00" });
    let r = ci.send("POST", &l("/releases"), Some(new)).ok();
    assert_eq!((r["author"].as_str(), r["source"].as_str(), r["committed"].as_i64()), (Some("Ben, by the pipeline"), Some("api"), Some(START - 25 * HOUR)));
    p.c.s.pass(HOUR);
    let r = ci.send("PATCH", &l("/releases/web-17"), Some(json!({ "status": "live" }))).ok();
    assert_eq!((r["status"].as_str().unwrap_or("live"), r["time"].as_i64()), ("live", Some(START + HOUR)));
    // of all else that there is it can't do anything, whatever it's sent
    for o in excalipanel_service::v1::ALL.iter().filter(|o| !o.reports) {
        let path = o.path.replace("{landscape}", &p.c.l).replace("{organization}", &p.c.o).replace("{release}", "web-17");
        let path = path.split('/').map(|s| if s.starts_with('{') { "x" } else { s }).collect::<Vec<_>>().join("/");
        let a = ci.send(o.method.as_str(), &path, (o.method != "GET").then(|| json!({})));
        assert_eq!(a.status, 403, "{} {}: {}", o.method, o.path, a.text);
    }
    // not by the ways of the app or of assistants either
    let auth = format!("Bearer {}", ci.key);
    for path in ["/api/me".to_string(), format!("/api{}", l("/project")), format!("/api{}", l("/releases")), format!("/api/organizations/{}", p.c.o)] {
        assert_eq!(http("GET", &format!("{}{path}", p.c.s.address), &[("authorization", &auth)], None).status, 401, "{path}");
    }
    for how in ["read", "write"] {
        p.c.ann.send("PATCH", &p.c.at(""), Some(json!({ "settings": { "assistants": how } }))).ok();
        let ask = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" }).to_string();
        assert_eq!(http("POST", &format!("{}/mcp", p.c.s.address), &[("authorization", &auth)], Some(("application/json", ask.as_bytes()))).status, 403);
    }
    // it changes what it told of, and nothing of others
    p.c.ben.send("POST", &p.at("/releases"), Some(json!({ "id": "mine", "version": "1", "objects": ["Shop"], "environment": "Live" }))).ok();
    let a = ci.send("PATCH", &l("/releases/mine"), Some(json!({ "status": "failed" })));
    assert!(a.status == 403 && a.text.contains("told of itself"), "{}", a.text);
    // and only where it's for
    let other = p.c.ann.landscape(&p.c.o);
    let there = p.c.dan.landscape(&p.c.other);
    for x in [&other, &there] {
        assert_eq!(ci.send("POST", &format!("/landscapes/{x}/releases"), Some(json!({ "version": "1", "objects": ["Shop"], "environment": "Live" }))).status, 404);
    }
    // one that reads can't tell, and one that writes can
    let [reads, writes] = ["read", "write"].map(|l| p.c.ann.program(&p.c.o, l, l, &[]));
    let new = json!({ "version": "3", "objects": ["Shop"], "environment": "Staging" });
    assert_eq!((reads.send("POST", &l("/releases"), Some(new.clone())).status, writes.send("POST", &l("/releases"), Some(new)).status), (403, 201));
    assert_eq!((reads.get(&l("/releases")).ok()["items"].as_array().unwrap().len(), reads.send("DELETE", &l("/releases/mine"), None).status, writes.send("DELETE", &l("/releases/mine"), None).status), (3, 403, 204));
    // once it's revoked it's over
    p.c.ann.send("DELETE", &p.c.at(&format!("/keys/{}", ci.id)), None).ok();
    assert_eq!(ci.send("PATCH", &l("/releases/web-17"), Some(json!({ "status": "failed" }))).status, 401);
    // an assistant never has such a key
    let a = p.c.ann.send("POST", &p.c.at("/audit"), None);
    assert_ne!(a.status, 200);
    // who told of what is in the log
    let log = p.c.ann.get(&p.c.at("/audit?action=release")).ok();
    assert!(log["entries"].as_array().unwrap().iter().any(|e| e["action"] == "release.reported" && e["actor"]["name"] == "Pipeline" && e["details"]["version"] == "v2.0"), "{log}");
}

/// As in GitHub's documentation of webhooks, shortened to what's about the release and what's around it.
const GITHUB_RELEASE: &str = r#"{"action":"published","release":{"url":"https://api.github.com/repos/Codertocat/Hello-World/releases/17372790","html_url":"https://github.com/Codertocat/Hello-World/releases/tag/v0.0.1","id":17372790,"tag_name":"v0.0.1","target_commitish":"master","name":null,"draft":false,"author":{"login":"Codertocat","id":21031067},"prerelease":false,"created_at":"2026-12-31T10:00:00Z","published_at":"2027-01-01T11:30:00Z","assets":[],"body":"The first one"},"repository":{"id":186853002,"name":"Hello-World","full_name":"Codertocat/Hello-World","html_url":"https://github.com/Codertocat/Hello-World","default_branch":"master"},"sender":{"login":"Codertocat"}}"#;
const GITHUB_TAG: &str = r#"{"ref":"refs/tags/v0.0.2","before":"0000000000000000000000000000000000000000","after":"6113728f27ae82c7b1a177c8d03f9e96e0adf246","created":true,"deleted":false,"forced":false,"base_ref":"refs/heads/master","compare":"https://github.com/Codertocat/Hello-World/compare/v0.0.2","commits":[],"head_commit":{"id":"6113728f27ae82c7b1a177c8d03f9e96e0adf246","message":"Adding a .gitignore file","timestamp":"2027-01-01T10:20:41+01:00","author":{"name":"Codertocat"}},"repository":{"html_url":"https://github.com/Codertocat/Hello-World"},"pusher":{"name":"Codertocat"}}"#;
/// As in GitLab's.
const GITLAB_RELEASE: &str = r#"{"id":1,"created_at":"2026-12-31 12:55:12 UTC","description":"v1.1 has been released","name":"v1.1","released_at":"2027-01-01 08:55:12 UTC","tag":"v1.1","object_kind":"release","project":{"id":2,"name":"release-webhook-example","web_url":"https://example.com/gitlab-org/release-webhook-example","default_branch":"master"},"url":"https://example.com/gitlab-org/release-webhook-example/-/releases/v1.1","action":"create","assets":{"count":5},"commit":{"id":"ee0a3fb31ac16e11b9dbb596ad16d4af654d08f8","message":"Release v1.1","title":"Release v1.1","timestamp":"2026-12-31T14:58:32+11:00","url":"https://example.com/commit","author":{"name":"Example User"}}}"#;
const GITLAB_TAG: &str = r#"{"object_kind":"tag_push","event_name":"tag_push","before":"0000000000000000000000000000000000000000","after":"82b3d5ae55f7080f1e6022629cdb57bfae7cccc7","ref":"refs/tags/v1.0.0","ref_protected":true,"checkout_sha":"82b3d5ae55f7080f1e6022629cdb57bfae7cccc7","message":"Tag message","user_id":1,"user_name":"John Smith","project_id":1,"project":{"id":1,"name":"Example","web_url":"http://example.com/jsmith/example"},"commits":[{"id":"82b3d5ae55f7080f1e6022629cdb57bfae7cccc7","message":"Fix","timestamp":"2026-12-30T10:00:00+00:00"}],"total_commits_count":1}"#;

#[test]
fn github_tells_of_releases() {
    let p = place("releases-github");
    // only an admin lets another program in, and only once the organization does
    let new = json!({ "name": "A", "kind": "github", "pattern": "v*", "environment": "Live", "objects": ["Shop"] });
    assert_eq!(p.c.each("POST", &p.at("/release-hooks"), Some(new.clone())), [409, 403, 403, 404]);
    p.c.ann.send("PATCH", &p.c.at(""), Some(json!({ "settings": { "integrations": true } }))).ok();
    let (id, url, secret) = p.hook(json!({ "kind": "github" }));
    assert_eq!(p.c.each("GET", &p.at("/release-hooks"), None), [200, 403, 403, 404]);
    assert!(!p.c.ann.get(&p.at("/release-hooks")).text.contains(&secret), "it's shown once");
    assert_eq!(from_github(&url, &secret, "ping", r#"{"zen":"Keep it logically awesome.","hook_id":1}"#).status, 200);
    assert_eq!(from_github(&url, &secret, "release", GITHUB_RELEASE).ok()["message"], "Noted.");
    let r = p.all(&p.c.cleo).pop().unwrap();
    assert_eq!((r.version.as_str(), r.notes.as_str(), r.author.as_str(), r.source), ("v0.0.1", "The first one", "Codertocat", ReportedBy::Github));
    // the commit is a day older than what's made of it
    assert_eq!((r.time, r.committed), (START - HOUR / 2, Some(START - 26 * HOUR)));
    assert_eq!((r.objects[0].name.as_str(), &r.environment.id, r.url.as_str()), ("Shop", &p.live, "https://github.com/Codertocat/Hello-World/releases/tag/v0.0.1"));
    // sent again, as it does if there was no answer, it's there once
    from_github(&url, &secret, "release", GITHUB_RELEASE).ok();
    // a tag has its commit, and the release that's made of it later is the same one
    from_github(&url, &secret, "push", GITHUB_TAG).ok();
    let later = GITHUB_RELEASE.replace("v0.0.1", "v0.0.2").replace("The first one", "The second");
    from_github(&url, &secret, "release", &later).ok();
    let all = p.all(&p.c.cleo);
    assert_eq!(all.len(), 2);
    let r = all.iter().find(|r| r.version == "v0.0.2").unwrap();
    assert_eq!((r.commit.as_str(), r.notes.as_str(), r.time), ("6113728f27ae82c7b1a177c8d03f9e96e0adf246", "The second", START));
    // whoever doesn't have the secret gets the same answer as where there's nothing
    let body = GITHUB_RELEASE.replace("v0.0.1", "v9");
    let forged = |sign: &str| http("POST", &url, &[("x-github-event", "release"), ("x-hub-signature-256", sign)], Some(("application/json", body.as_bytes())));
    let right = hub_signature(&secret, body.as_bytes());
    for s in [hub_signature("guess", body.as_bytes()), right.replace("sha256=", ""), right[..70].into(), String::new(), "sha256=".into()] {
        assert_eq!(forged(&s).status, 403);
    }
    assert_eq!(http("POST", &url, &[("x-github-event", "release")], Some(("application/json", body.as_bytes()))).status, 403);
    // it's what was sent that's signed, to the letter
    let spaced = body.replacen(":", ": ", 1);
    assert_eq!(http("POST", &url, &[("x-github-event", "release"), ("x-hub-signature-256", &right)], Some(("application/json", spaced.as_bytes()))).status, 403);
    let nothing = format!("{}/incoming/nothing", p.c.s.address);
    assert_eq!(from_github(&nothing, &secret, "release", &body).text, forged("").text);
    // what isn't meant isn't noted, and says so
    for (event, body) in [
        ("release", GITHUB_RELEASE.replace("published", "created")), ("release", GITHUB_RELEASE.replace("v0.0.1", "nightly-1")), ("push", GITHUB_TAG.replace("refs/tags/v0.0.2", "refs/heads/main")),
        ("push", GITHUB_TAG.replace("\"deleted\":false", "\"deleted\":true")), ("issues", "{}".into()), ("create", r#"{"ref":"v1","ref_type":"tag"}"#.into()),
    ] {
        assert_ne!(from_github(&url, &secret, event, &body).ok()["message"], "Noted.", "{event}");
    }
    assert_eq!(p.all(&p.c.cleo).len(), 2);
    assert_eq!(from_github(&url, &secret, "release", "not json").status, 400);
    // if what it's for is gone, whoever looks after it sees why
    p.c.ann.open(&p.c.l).does(vec![Command::Delete { kind: Kind::Environment, id: p.live.clone() }]).ok();
    assert_eq!(from_github(&url, &secret, "release", &body).status, 400);
    let h = &p.c.ann.get(&p.at("/release-hooks")).ok()[0];
    assert!(h["trouble"].as_str().unwrap().contains("no environment") && h["worked"].is_i64(), "{h}");
    let h = p.c.ann.send("PATCH", &p.at(&format!("/release-hooks/{id}")), Some(json!({ "environment": "Staging", "status": "planned" }))).ok();
    assert_eq!((&h["environment"], &h["trouble"]), (&json!(p.staging), &Value::Null));
    from_github(&url, &secret, "release", &body).ok();
    assert_eq!(p.all(&p.c.cleo).iter().find(|r| r.version == "v9").map(|r| (r.status, r.environment.name.clone())), Some((ReleaseStatus::Planned, "Staging".into())));
    // what was there before still says where it was
    assert_eq!(p.all(&p.c.cleo).iter().find(|r| r.version == "v0.0.1").unwrap().environment.name, "Live");
    // turned off, deleted, or the organization lets nobody in any more
    p.c.ann.send("PATCH", &p.at(&format!("/release-hooks/{id}")), Some(json!({ "active": false }))).ok();
    assert_eq!(from_github(&url, &secret, "ping", "{}").status, 403);
    p.c.ann.send("PATCH", &p.at(&format!("/release-hooks/{id}")), Some(json!({ "active": true }))).ok();
    p.c.ann.send("PATCH", &p.c.at(""), Some(json!({ "settings": { "integrations": false } }))).ok();
    assert_eq!(from_github(&url, &secret, "ping", "{}").status, 403);
    assert_eq!(p.c.each("DELETE", &p.at(&format!("/release-hooks/{id}")), None), [204, 403, 403, 404]);
}

#[test]
fn gitlab_tells_of_releases() {
    let p = place("releases-gitlab");
    p.c.ann.send("PATCH", &p.c.at(""), Some(json!({ "settings": { "integrations": true } }))).ok();
    let (_, url, secret) = p.hook(json!({ "kind": "gitlab", "objects": [p.shop] }));
    from_gitlab(&url, &secret, GITLAB_RELEASE).ok();
    from_gitlab(&url, &secret, GITLAB_TAG).ok();
    let all = p.all(&p.c.cleo);
    let r = all.iter().find(|r| r.version == "v1.1").unwrap();
    assert_eq!((r.notes.as_str(), r.commit.as_str(), r.source, r.author.as_str()), ("v1.1 has been released", "ee0a3fb31ac16e11b9dbb596ad16d4af654d08f8", ReportedBy::Gitlab, "From the forge"));
    assert_eq!((r.time, r.committed), (time_of("2027-01-01T08:55:12Z").unwrap(), time_of("2026-12-31T03:58:32Z")));
    let r = all.iter().find(|r| r.version == "v1.0.0").unwrap();
    // an address without https isn't kept
    assert_eq!((r.author.as_str(), r.time, r.committed, r.url.as_str()), ("John Smith", START, time_of("2026-12-30T10:00:00Z"), ""));
    for (token, body) in [("", GITLAB_RELEASE), ("exr_guess", GITLAB_RELEASE), (&secret[..secret.len() - 1], GITLAB_RELEASE)] {
        assert_eq!(from_gitlab(&url, token, body).status, 403);
    }
    let gone = GITLAB_TAG.replace("\"after\":\"82b3d5ae55f7080f1e6022629cdb57bfae7cccc7\"", "\"after\":\"0000000000000000000000000000000000000000\"").replace("v1.0.0", "v7").replace("\"checkout_sha\":\"82b3d5ae55f7080f1e6022629cdb57bfae7cccc7\"", "\"checkout_sha\":null");
    assert_ne!(from_gitlab(&url, &secret, &gone).ok()["message"], "Noted.");
    assert_ne!(from_gitlab(&url, &secret, &GITLAB_RELEASE.replace("\"action\":\"create\"", "\"action\":\"delete\"").replace("v1.1", "v7")).ok()["message"], "Noted.");
    assert_eq!(p.all(&p.c.cleo).len(), 2);
    // releases only: tags are left out then
    let (_, url, secret) = p.hook(json!({ "kind": "gitlab", "tells": "releases", "pattern": "*" }));
    assert_ne!(from_gitlab(&url, &secret, GITLAB_TAG).ok()["message"], "Noted.");
}

#[test]
fn patterns_and_times() {
    for (p, s, is) in [
        ("*", "", true), ("v*", "v1.2", true), ("v*", "web-v1", false), ("*-v*", "web-v1.2", true), ("v*.0", "v1.2.0", true), ("v*.0", "v1.2.1", false), ("v1", "v1", true), ("v1", "v12", false), ("a*b*c", "aXbYbZc", true), ("**", "x", true), ("é*", "é1", true),
    ] {
        assert_eq!(fits(p, s), is, "{p} {s}");
    }
    // one that's made to take long doesn't
    let began = std::time::Instant::now();
    assert!(!fits(&"a*".repeat(50), &"a".repeat(5000).replacen('a', "b", 1)));
    assert!(began.elapsed().as_millis() < 500);
    let ms = START;
    for s in ["2027-01-01T12:00:00Z", "2027-01-01T13:00:00+01:00", "2027-01-01 12:00:00 UTC", "2027-01-01 13:00:00 +0100", "2027-01-01T12:00:00.000Z", &ms.to_string()] {
        assert_eq!(time_of(s), Some(ms), "{s}");
    }
    assert_eq!((time_of(""), time_of("soon"), time_of("2027-13-01T12:00:00Z")), (None, None, None));
}

/// The numbers that programs ask for, and what's live where.
#[test]
fn programs_ask_how_it_goes() {
    let p = place("releases-numbers");
    let k = p.c.ann.program(&p.c.o, "Reader", "read", &[]);
    let l = |x: &str| format!("/landscapes/{}{x}", p.c.l);
    let empty = k.get(&l("/delivery")).ok();
    assert_eq!((&empty["environment"]["name"], &empty["perWeek"]["missing"], &empty["perWeek"]["value"]), (&json!("Live"), &json!("no-releases"), &Value::Null));
    let tell = |v: Value| p.c.ben.send("POST", &p.at("/releases"), Some(v)).ok();
    let one = |version: &str, days: i64, more: Value| {
        let mut v = json!({ "version": version, "objects": ["Shop"], "environment": "Live", "time": START - days * DAY });
        more.as_object().unwrap().iter().for_each(|(k, x)| v[k] = x.clone());
        tell(v)
    };
    one("1", 28, json!({ "committed": START - 30 * DAY }));
    one("2", 21, json!({ "committed": START - 25 * DAY }));
    one("3", 14, json!({ "status": "failed" }));
    one("4", 13, json!({}));
    one("5", 7, json!({ "status": "taken-back", "back": START - 7 * DAY + 2 * HOUR }));
    tell(json!({ "version": "2", "objects": ["Shop"], "environment": "Staging" }));
    let n = k.get(&l("/delivery?weeks=13")).ok();
    // five came to an end, four of these went live, in four weeks
    assert_eq!((n["perWeek"]["value"].as_f64(), n["perWeek"]["of"].as_i64(), n["days"].as_f64()), (Some(1.0), Some(4), Some(28.0)));
    assert_eq!((n["leadTime"]["value"].as_f64(), n["leadTime"]["of"].as_i64()), (Some(3.0 * DAY as f64), Some(2)));
    assert_eq!(n["changeFailureRate"]["value"], 0.4);
    assert_eq!(n["timeToRight"]["value"].as_f64(), Some((13 * HOUR) as f64));
    assert_eq!(n["parts"].as_array().unwrap().len(), 13);
    let live = k.get(&l("/live-releases")).ok();
    let live: Vec<(&str, &str, i64)> = live["items"].as_array().unwrap().iter().map(|x| (x["environment"]["name"].as_str().unwrap(), x["release"]["version"].as_str().unwrap(), x["behind"].as_i64().unwrap())).collect();
    assert_eq!(live, [("Live", "4", 0), ("Staging", "2", 1)]);
    // pages of them, by what's asked for
    let first = k.get(&l("/releases?limit=2&environment=env-live")).ok();
    let versions = |v: &Value| v["items"].as_array().unwrap().iter().map(|r| r["version"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert_eq!(versions(&first), ["5", "4"]);
    let second = k.get(&l(&format!("/releases?limit=2&environment=env-live&cursor={}", first["next"].as_str().unwrap()))).ok();
    assert_eq!(versions(&second), ["3", "2"]);
    assert_eq!(versions(&k.get(&l(&format!("/releases?object={}&status=failed", p.shop))).ok()), ["3"]);
    assert_eq!(k.get(&l("/releases?cursor=eA")).status, 400);
    assert_eq!((k.get(&l("/delivery?weeks=5")).status, k.get(&l("/delivery?environment=none")).status, k.get(&l("/delivery?team=none")).status), (400, 404, 404));
}

/// Files that become landscapes, copies, and backups.
#[test]
fn releases_go_along_where_they_should() {
    let p = place("releases-moves");
    p.c.ben.send("POST", &p.at("/releases"), Some(json!({ "id": "r1", "version": "1", "objects": ["Shop"], "environment": "Live" }))).ok();
    // a file of one's own has them, and says that it needs an app that knows of them
    let file = p.c.cleo.get(&p.at("/file"));
    assert_eq!((file.json["schema"].as_u64(), file.json["releases"][0]["version"].as_str()), (Some(3), Some("1")));
    // and a landscape that's made of one
    let q = Project::parse(&file.text).unwrap();
    let there = p.c.dan.publish(&p.c.other, &q);
    let got = p.c.dan.get(&format!("/landscapes/{there}/releases")).ok();
    assert_eq!((got["releases"][0]["version"].as_str(), got["releases"][0]["environment"]["id"].as_str()), (Some("1"), Some("env-live")));
    assert!(p.c.dan.open(&there).p.releases.is_empty());
    // a duplicate is another landscape, which nothing was brought to
    let d = p.c.ann.send("POST", &p.at("/duplicate"), Some(json!({ "request": "again" }))).ok()["id"].as_str().unwrap().to_string();
    assert_eq!(p.c.ann.get(&format!("/landscapes/{d}/releases")).ok()["releases"], json!([]));
    // older apps, which know of no releases, go on: a landscape is what it was before
    assert_eq!(p.c.ben.get(&p.at("/project")).json["project"]["releases"], Value::Null);
}

/// However many there are, neither opening a landscape nor changing it is slower by them.
#[test]
fn many_releases_slow_nothing_down() {
    let p = place("releases-many");
    let s = &p.c.s.s;
    s.store.all(|t| {
        let q = "INSERT INTO landscape_releases (landscape, id, version, objects, environment, environment_name, status, time, notes, author, source, made_from, url, made_by, created, updated) VALUES (?, ?, ?, ?, 'env-live', 'Live', 'live', ?, '', 'CI', 'api', '', '', 'x', 1, 1)";
        let objects = json!([{ "id": p.shop, "name": "Shop" }]).to_string();
        let mut q = t.prepare_cached(q)?;
        for i in 0..20_000i64 {
            q.execute((&p.c.l, format!("m{i}"), format!("1.{i}"), &objects, START - (20_000 - i) * 60_000))?;
        }
        Ok(())
    }).unwrap();
    let took = |f: &dyn Fn()| {
        let t = std::time::Instant::now();
        f();
        t.elapsed()
    };
    let open = took(&|| drop(p.c.ben.open(&p.c.l)));
    let x = p.c.ben.open(&p.c.l);
    let change = took(&|| drop(x.does(rename(&p.shop, "Shop 2")).ok()));
    let list = took(&|| assert_eq!(p.all(&p.c.ben).len(), 5000));
    // one more, and the oldest goes
    let add = took(&|| drop(p.c.ben.send("POST", &p.at("/releases"), Some(json!({ "version": "new", "objects": [p.shop], "environment": "Live" }))).ok()));
    let n: i64 = s.store.db().query_row("SELECT count(*) FROM landscape_releases", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 20_000);
    let k = p.c.ann.program(&p.c.o, "R", "read", &[]);
    let four = took(&|| drop(k.get(&format!("/landscapes/{}/delivery?weeks=52", p.c.l)).ok()));
    println!("with 20,000 releases: opening {open:?}, a change {change:?}, the last 5,000 {list:?}, one more {add:?}, the numbers {four:?}");
    assert!(open.as_millis() < 1500 && change.as_millis() < 1500, "{open:?} {change:?}");
}

/// Webhooks tell of releases, as of everything else.
#[test]
fn others_are_told_of_releases() {
    let p = place("releases-told");
    p.c.ann.send("PATCH", &p.c.at(""), Some(json!({ "settings": { "integrations": true } }))).ok();
    let now = p.c.s.s.now();
    // where they're sent to is tried in v1_hooks. Here it's what's in them
    let q = "INSERT INTO hooks (id, organization, name, url, events, everywhere, active, salt, print, made_by, created) VALUES ('h', ?, 'H', 'https://hooks.example.com/', '[\"release\"]', 1, 1, '', '', ?, ?)";
    p.c.s.s.store.db().execute(q, (&p.c.o, &p.c.ann.id, now)).unwrap();
    p.c.ben.send("POST", &p.at("/releases"), Some(json!({ "id": "r1", "version": "1", "objects": ["Shop"], "environment": "Live" }))).ok();
    p.c.ben.send("PATCH", &p.at("/releases/r1"), Some(json!({ "status": "failed" }))).ok();
    p.c.ben.send("DELETE", &p.at("/releases/r1"), None).ok();
    let all: Vec<(String, Value)> = p.c.s.s.store.db().prepare("SELECT type, body FROM deliveries ORDER BY n").unwrap().query_map([], |r| Ok((r.get(0)?, serde_json::from_str(&r.get::<_, String>(1)?).unwrap()))).unwrap().map(Result::unwrap).collect();
    assert_eq!(all.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["release.created", "release.changed", "release.deleted"]);
    assert_eq!((&all[1].1["data"]["record"]["status"], &all[1].1["data"]["before"]["status"], &all[1].1["data"]["by"]), (&json!("failed"), &json!("live"), &json!(p.c.ben.id)));
    // and a change of the model isn't one of them
    p.c.ben.open(&p.c.l).ask(Deed::KeepVersion { id: None, name: "V".into(), notes: String::new() }).ok();
    assert_eq!(all.len(), 3);
}

/// The examples for builds, as builds run them: what's in their last step, with the variables that GitHub and GitLab give.
#[test]
fn the_examples_tell_of_a_release() {
    let p = place("delivery-examples");
    let k = p.c.ann.program(&p.c.o, "Pipeline", "report", &[&p.c.l]);
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/ci");
    // what's below `mark` and further in than it
    let script = |file: &str, mark: &str| -> String {
        let text = std::fs::read_to_string(dir.join(file)).unwrap();
        let l: Vec<&str> = text.lines().collect();
        let at = l.iter().rposition(|l| l.trim() == mark).unwrap();
        let deep = |l: &str| l.len() - l.trim_start().len();
        let of = deep(l[at + 1]);
        l[at + 1..].iter().take_while(|l| l.is_empty() || deep(l) >= of).map(|l| format!("{}\n", l.get(of..).unwrap_or_default())).collect()
    };
    let head = std::process::Command::new("git").args(["-C", env!("CARGO_MANIFEST_DIR"), "rev-parse", "HEAD"]).output().unwrap();
    let head = String::from_utf8(head.stdout).unwrap().trim().to_string();
    let run = |script: &str, env: &[(&str, &str)]| {
        let o = std::process::Command::new("bash").args(["-eo", "pipefail", "-c", script]).current_dir(env!("CARGO_MANIFEST_DIR")).envs(env.iter().copied()).env("no_proxy", "*").output().unwrap();
        (o.status.success(), String::from_utf8_lossy(&o.stdout).to_string() + &String::from_utf8_lossy(&o.stderr))
    };
    let github = |result: &'static str, attempt: &'static str| {
        run(&script("releases-github-actions.yml", "run: |"), &[
            ("ADDRESS", &p.c.s.address), ("LANDSCAPE", &p.c.l), ("KEY", &k.key), ("RESULT", result), ("OBJECTS", "[\"Shop\"]"), ("PLACE", "Live"), ("GITHUB_RUN_ID", "77"), ("GITHUB_RUN_ATTEMPT", attempt), ("GITHUB_REF_NAME", "v4.2.0"),
            ("GITHUB_SHA", &head), ("GITHUB_ACTOR", "ann"), ("GITHUB_SERVER_URL", "https://git.example.com"), ("GITHUB_REPOSITORY", "acme/shop"),
        ])
    };
    let (ok, said) = github("failure", "1");
    assert!(ok, "{said}");
    let (ok, said) = github("success", "2");
    assert!(ok, "{said}");
    assert!(github("success", "2").0, "the same request once more is fine");
    let (ok, said) = run(&script("releases-gitlab-ci.yml", "- |"), &[
        ("EXCALIPANEL_ADDRESS", &p.c.s.address), ("EXCALIPANEL_LANDSCAPE", &p.c.l), ("EXCALIPANEL_RELEASE_KEY", &k.key), ("CI_JOB_STATUS", "success"), ("OBJECTS", "[\"Shop\"]"), ("PLACE", "Live"), ("CI_JOB_ID", "9"), ("CI_COMMIT_TAG", "v4.3.0"),
        ("CI_COMMIT_SHA", &head), ("CI_COMMIT_TIMESTAMP", "2026-12-31T09:00:00+01:00"), ("GITLAB_USER_NAME", "Ben \"B\" O'Hara"), ("CI_PIPELINE_URL", "https://git.example.com/acme/shop/-/pipelines/5"),
    ]);
    assert!(ok, "{said}");
    let all = p.c.ann.get(&format!("/landscapes/{}/releases", p.c.l)).ok();
    let mut l: Vec<String> = all["releases"].as_array().unwrap().iter().map(|r| format!("{} {} {}", r["version"].as_str().unwrap(), r["status"].as_str().unwrap(), r["author"].as_str().unwrap())).collect();
    l.sort();
    assert_eq!(l, ["v4.2.0 failed ann", "v4.2.0 live ann", "v4.3.0 live Ben \"B\" O'Hara"]);
    // a key that may not is told so, and the step fails
    let reads = p.c.ann.program(&p.c.o, "Reader", "read", &[&p.c.l]);
    let (ok, said) = run(&script("releases-github-actions.yml", "run: |"), &[("ADDRESS", &p.c.s.address), ("LANDSCAPE", &p.c.l), ("KEY", &reads.key), ("RESULT", "success"), ("OBJECTS", "[\"Shop\"]"), ("PLACE", "Live"), ("GITHUB_SHA", &head), ("GITHUB_RUN_ID", "1"), ("GITHUB_RUN_ATTEMPT", "1"), ("GITHUB_REF_NAME", "v1"), ("GITHUB_ACTOR", "a"), ("GITHUB_SERVER_URL", "https://x.example.com"), ("GITHUB_REPOSITORY", "a/b")]);
    assert!(!ok && said.contains("403"), "{said}");
}
