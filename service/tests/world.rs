//! What a server asks others and tells others: what runs in clusters, messages for Slack, Teams and Discord, dashboards, and web pages of technologies. The
//! other side is always a server of the test's own, as the documentation of each of these has it. Nothing leaves this computer.

mod support;
use axum::Json;
use axum::extract::{Path as At, RawQuery, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use excalidraw_rs::architecture::dashboards::{Dashboard, Measure, Show, Source, Tile};
use excalidraw_rs::architecture::shared::Deed;
use excalidraw_rs::architecture::*;
use excalipanel_service::outside::Outside;
use excalipanel_service::{broken, dashboards, running};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use support::company::*;
use support::receiver::*;
use support::*;

const MINUTE: i64 = 60 * 1000;

/// A server that answers by the path, and remembers what it was asked with.
#[derive(Clone, Default)]
struct Others(Arc<Mutex<(Answers, Vec<Asked>)>>);
/// By the path.
type Answers = HashMap<String, (u16, String)>;
/// A path, and what somebody said of who they are.
type Asked = (String, Option<String>);

impl Others {
    fn start() -> (Others, String) {
        let o = Others::default();
        async fn answer(State(o): State<Others>, At(p): At<String>, RawQuery(q): RawQuery, h: HeaderMap) -> impl IntoResponse {
            let (status, body) = {
                let mut x = o.0.lock().unwrap();
                let auth = h.get("authorization").map(|a| a.to_str().unwrap().to_string());
                x.1.push((format!("/{p}{}", q.map(|q| format!("?{q}")).unwrap_or_default()), auth));
                x.0.get(&format!("/{p}")).cloned().unwrap_or((404, "{}".into()))
            };
            if p.starts_with("slow/") {
                tokio::time::sleep(std::time::Duration::from_secs(12)).await;
            }
            let mut r = axum::response::Response::new(axum::body::Body::from(if (300..400).contains(&status) { String::new() } else { body.clone() }));
            *r.status_mut() = StatusCode::from_u16(status).unwrap();
            let kind = if body.starts_with('{') || body.starts_with('[') { "application/json" } else { "text/html; charset=utf-8" };
            r.headers_mut().insert("content-type", kind.parse().unwrap());
            if (300..400).contains(&status) {
                r.headers_mut().insert("location", body.parse().unwrap());
            }
            r
        }
        let at = listen(axum::Router::new().route("/{*p}", axum::routing::get(answer)).with_state(o.clone()));
        (o, format!("http://127.0.0.1:{}", at.port()))
    }
    fn says(&self, path: &str, status: u16, body: impl ToString) {
        self.0.lock().unwrap().0.insert(path.into(), (status, body.to_string()));
    }
    fn asked(&self) -> Vec<Asked> {
        std::mem::take(&mut self.0.lock().unwrap().1)
    }
}

struct Place {
    c: Company,
    o: Others,
    at: String,
}

/// A landscape with a shop that has an app, which runs twice in Live.
fn place_with(name: &str, change: impl FnOnce(&mut excalipanel_service::config::Config)) -> Place {
    let (o, at) = Others::start();
    let inside = at.clone();
    let c = company_with(name, |c| {
        c.asks = Outside { inside: vec![inside], ..Default::default() };
        change(c);
    });
    let x = c.ann.open(&c.l);
    let shop = x.id("Shop");
    let domain = x.p.model.objects[&shop].domain.clone();
    let put = |v: Value| Command::Put { record: serde_json::from_value(v).unwrap() };
    x.does(vec![
        put(json!({ "object": { "id": "web", "name": "Web", "kind": "app", "parent": shop, "domain": domain } })), put(json!({ "environment": { "id": "live", "name": "Live" } })),
        put(json!({ "object": { "id": "box", "name": "Box", "kind": "node", "parent": "live", "domain": "live" } })), put(json!({ "object": { "id": "web-1", "name": "Web", "kind": "instance", "of": "web", "parent": "box", "domain": "live", "count": 2 } })),
    ]).ok();
    Place { c, o, at }
}

fn place(name: &str) -> Place {
    place_with(name, |_| {})
}

impl Place {
    fn at(&self, p: &str) -> String {
        format!("/landscapes/{}{p}", self.c.l)
    }
    fn ask_clusters(&self) -> usize {
        runtime().block_on(running::ask_due(self.c.s.s.clone())).unwrap()
    }
    fn ask_tiles(&self) -> usize {
        runtime().block_on(dashboards::ask_due(self.c.s.s.clone())).unwrap()
    }
    fn board(&self, u: &User, id: &str, tiles: Vec<Tile>, seen: Option<i64>) -> Answer {
        let d = Dashboard { id: id.into(), name: format!("Board {id}"), tiles, ..Default::default() };
        u.send("PUT", &self.at(&format!("/dashboards/{id}")), Some(json!({ "dashboard": d, "seen": seen })))
    }
}

fn column(c: &Company, q: &str) -> Vec<String> {
    let db = c.s.s.store.db();
    let mut q = db.prepare_cached(q).unwrap();
    q.query_map([], |r| r.get(0)).unwrap().collect::<rusqlite::Result<_>>().unwrap()
}

fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as i64
}

fn deployments(name: &str, ready: u32) -> Value {
    json!({ "kind": "DeploymentList", "metadata": {}, "items": [{
        "metadata": { "name": name, "namespace": "shop", "annotations": { "a": "annotated" } },
        "spec": { "replicas": 2, "template": { "spec": { "containers": [{ "image": format!("{name}:1.0"), "env": [{ "name": "TOKEN", "value": "hunter2" }] }] } } }, "status": { "readyReplicas": ready },
    }] })
}

const TOKEN: &str = "a-token-that-reads";

// ---------------------------------------------------------------------------- what runs

#[test]
fn a_server_asks_a_cluster_and_keeps_its_token_to_itself() {
    let p = place("world-cluster");
    p.o.says("/apis/apps/v1/deployments", 200, deployments("web", 1));
    p.o.says("/api/v1/services", 403, "{}");
    let new = json!({ "environment": "Live", "name": "Home", "address": p.at, "token": TOKEN });
    // only an admin, and only if the organization lets programs in
    assert_eq!(p.c.each("POST", &p.at("/clusters"), Some(new.clone())), [409, 403, 403, 404]);
    p.c.ann.send("PATCH", &p.c.at(""), Some(json!({ "settings": { "integrations": true } }))).ok();
    let c = p.c.ann.send("POST", &p.at("/clusters"), Some(new.clone())).ok();
    assert!(!c.to_string().contains(TOKEN));
    assert_eq!(p.c.ann.send("POST", &p.at("/clusters"), Some(new)).status, 409, "there's one with this name");
    let id = c["id"].as_str().unwrap().to_string();
    assert_eq!(p.ask_clusters(), 1);
    assert_eq!(p.ask_clusters(), 0, "it's asked again only later");
    let asked = p.o.asked();
    assert!(asked.iter().all(|a| a.1.as_deref() == Some(&format!("Bearer {TOKEN}"))) && asked.iter().any(|a| a.0 == "/apis/apps/v1/deployments?limit=500"));
    let l = p.c.cleo.get(&p.at("/runs")).ok();
    assert_eq!((l["looks"][0]["things"][0]["name"].as_str(), l["looks"][0]["things"][0]["ready"].as_i64(), l["looks"][0]["by"].as_str()), (Some("web"), Some(1), Some("server")));
    assert!(l["clusters"].is_null(), "where it is isn't everybody's business");
    let all = p.c.ann.get(&p.at("/runs")).ok();
    assert_eq!(all["clusters"][0]["trouble"], json!("The token may not read: CronJob, DaemonSet, Ingress, Service, StatefulSet."));
    // neither the token nor anything secret is anywhere, as far as one can look
    assert!(!all.to_string().contains(TOKEN) && !all.to_string().contains("hunter2") && !all.to_string().contains("annotated"));
    let kept = column(&p.c, "SELECT sealed FROM clusters");
    assert!(kept.iter().all(|k| !k.contains(TOKEN)));
    // another address is another server, and that one doesn't get the token
    let elsewhere = p.c.ann.send("PATCH", &p.at(&format!("/clusters/{id}")), Some(json!({ "address": format!("{}/other", p.at) })));
    assert_eq!(elsewhere.status, 400, "{}", elsewhere.text);
    let second = p.c.ann.send("POST", &p.at("/clusters"), Some(json!({ "environment": "Live", "name": "Second", "address": p.at, "token": TOKEN }))).ok()["id"].as_str().unwrap().to_string();
    assert_eq!(p.c.ann.send("PATCH", &p.at(&format!("/clusters/{second}")), Some(json!({ "name": "Home" }))).status, 409);
    assert_eq!(p.c.ann.send("DELETE", &p.at(&format!("/clusters/{second}")), None).status, 204);
    // it's asked when it's time again, and what went wrong is said
    p.o.says("/apis/apps/v1/deployments", 401, "{}");
    p.c.s.pass(16 * MINUTE);
    assert_eq!(p.ask_clusters(), 1);
    let all = p.c.ann.get(&p.at("/runs")).ok();
    assert_eq!(all["clusters"][0]["trouble"], json!("It doesn't know the token."));
    assert_eq!(all["looks"].as_array().unwrap().len(), 1, "what was found last stays");
    // one that's off isn't asked, and one that's gone isn't either
    p.c.ann.send("PATCH", &p.at(&format!("/clusters/{id}")), Some(json!({ "active": false }))).ok();
    p.c.s.pass(60 * MINUTE);
    assert_eq!(p.ask_clusters(), 0);
    assert_eq!(p.c.each("DELETE", &p.at(&format!("/clusters/{id}")), None), [204, 403, 403, 404]);
}

#[test]
fn only_addresses_outside_are_asked_unless_the_operator_says_so() {
    let p = place_with("world-inside", |c| {
        // webhooks may go there, which doesn't mean that it can be read from there
        c.outside = Outside { inside: vec!["http://127.0.0.1:1".into()], ..Default::default() };
    });
    p.c.ann.send("PATCH", &p.c.at(""), Some(json!({ "settings": { "integrations": true } }))).ok();
    for a in ["http://127.0.0.1:1", "https://127.0.0.1:6443", "https://192.168.1.10:6443", "https://169.254.169.254", "https://[::1]:6443", "ftp://x"] {
        let n = p.c.ann.send("POST", &p.at("/clusters"), Some(json!({ "environment": "Live", "name": a, "address": a, "token": TOKEN })));
        assert_eq!(n.status, 400, "{a}: {}", n.text);
        let t = Tile::new("t".into(), Source::Json { address: format!("{a}/x"), path: "a".into() }, Show::Number);
        // it's only looked at when it's asked, as the name can be another computer's by then
        if p.board(&p.c.ann, "inside", vec![t], None).status < 300 {
            p.ask_tiles();
            let k = p.c.ann.get(&p.at("/dashboards")).ok();
            assert!(k["answers"]["inside/t"]["trouble"].as_str().unwrap().contains("isn't found"), "{a}: {k}");
            p.c.ann.send("DELETE", &p.at("/dashboards/inside"), None).ok();
        }
        assert_eq!(p.c.ben.send("POST", &p.at("/web-page"), Some(json!({ "url": format!("{a}/") }))).status, 400, "{a}");
    }
}

#[test]
fn a_cluster_tells_of_itself_with_a_key_that_reads_nothing() {
    let p = place("world-told");
    p.c.ann.send("PATCH", &p.c.at(""), Some(json!({ "settings": { "integrations": true } }))).ok();
    let k = p.c.ann.program(&p.c.o, "Cluster", "report", &[&p.c.l]);
    let events = p.c.cleo.listen(&p.c.l, 0);
    let l = format!("/landscapes/{}", p.c.l);
    let look = json!({ "environment": "Live", "cluster": "Home", "things": [{ "kind": "deployment", "namespace": "shop", "name": "web", "images": ["web:1.0"], "wanted": 3, "ready": 3, "secret": "x" }], "by": "server" });
    let a = k.send("PUT", &format!("{l}/runs"), Some(look.clone())).ok();
    assert_eq!((a["by"].as_str(), a["cluster"].as_str()), (Some("told"), Some("Home")), "a program can't say that the server found it");
    assert!(a["things"][0].get("secret").is_none(), "what isn't known isn't kept");
    assert_eq!(events.wait("runs")["environment"], json!("live"));
    assert_eq!(k.get(&format!("{l}/runs")).status, 403);
    assert_eq!(k.send("PUT", &format!("{l}/runs"), Some(json!({ "environment": "Nowhere", "cluster": "Home", "things": [] }))).status, 400);
    // the same again is the same one
    k.send("PUT", &format!("{l}/runs"), Some(look)).ok();
    let r = p.c.ann.program(&p.c.o, "Reader", "read", &[&p.c.l]);
    assert_eq!(r.get(&format!("{l}/runs")).ok()["items"].as_array().unwrap().len(), 1);
    let x = r.get(&format!("{l}/runs/against?environment=Live")).ok();
    assert_eq!((x["counts"]["different"].as_i64(), x["rows"][0]["differences"][0]["what"].as_str()), (Some(1), Some("count")));
    assert_eq!(r.send("DELETE", &format!("{l}/runs/{}", a["id"].as_str().unwrap()), None).status, 403);
    // nothing of the landscape was changed by any of it
    assert_eq!(p.c.ann.open(&p.c.l).p.model.objects["web-1"].count, Some(2));
    // what's of an environment that's gone isn't told any more
    p.c.ann.open(&p.c.l).does(vec![Command::Delete { kind: Kind::Environment, id: "live".into() }]).ok();
    assert_eq!(p.c.ann.get(&p.at("/runs")).ok()["looks"], json!([]));
}

#[test]
fn one_slow_cluster_does_not_keep_others_from_theirs() {
    let p = place("world-slow");
    p.c.ann.send("PATCH", &p.c.at(""), Some(json!({ "settings": { "integrations": true } }))).ok();
    let add = |name: &str, at: &str| p.c.ann.send("POST", &p.at("/clusters"), Some(json!({ "environment": "Live", "name": name, "address": format!("{}{at}", p.at), "token": TOKEN }))).ok();
    let slow = add("Slow", "/slow");
    let going = runtime().spawn(running::run(p.c.s.s.clone()));
    let wait = |what: &str, seconds: u64| {
        let until = std::time::Instant::now() + std::time::Duration::from_secs(seconds);
        while !p.o.0.lock().unwrap().1.iter().any(|a| a.0.starts_with(what)) {
            assert!(std::time::Instant::now() < until, "{what} isn't asked");
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    };
    wait("/slow/", 10);
    add("Quick", "/quick");
    wait("/quick/", 9);
    going.abort();
    assert_eq!(p.c.ann.send("DELETE", &p.at(&format!("/clusters/{}", slow["id"].as_str().unwrap())), None).status, 204);
    // and no organization has all of them for itself: two are asked already
    p.o.asked();
    (0..3).for_each(|i| drop(add(&format!("More {i}"), &format!("/more{i}"))));
    p.c.s.pass(11 * MINUTE);
    assert_eq!(p.ask_clusters(), 2, "two of one organization at once");
}

#[test]
fn what_was_found_is_only_as_much_as_was_asked() {
    let p = place("world-pages-of-it");
    p.c.ann.send("PATCH", &p.c.at(""), Some(json!({ "settings": { "integrations": true } }))).ok();
    let mut l = deployments("web", 2);
    l["metadata"]["continue"] = json!("there is more");
    p.o.says("/apis/apps/v1/deployments", 200, l);
    p.c.ann.send("POST", &p.at("/clusters"), Some(json!({ "environment": "Live", "name": "Home", "address": p.at, "token": TOKEN }))).ok();
    p.ask_clusters();
    let n = p.o.asked().iter().filter(|a| a.0.starts_with("/apis/apps/v1/deployments")).count();
    assert!(n > 1 && n <= 20, "{n}");
    assert_eq!(p.c.cleo.get(&p.at("/runs")).ok()["looks"][0]["more"], json!(true), "it says that there was more");
    // what somebody found before that doesn't take its place, and they're told so
    let t = p.c.s.time.load(std::sync::atomic::Ordering::SeqCst);
    let old = p.c.ben.send("PUT", &p.at("/runs"), Some(json!({ "environment": "Live", "cluster": "Home", "time": t - MINUTE, "things": [] })));
    assert_eq!(old.status, 409, "{}", old.text);
}

// ------------------------------------------------------------------------------ messages

fn chats(name: &str) -> (Company, Receiver) {
    let r = Receiver::start();
    let origin = r.origin.clone();
    let c = company_with(name, |c| c.chats = Outside { inside: vec![origin], ..Default::default() });
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "integrations": true } }))).ok();
    (c, r)
}

fn hook(c: &Company, r: &Receiver, form: &str, events: &[&str], texts: bool) -> String {
    let v = json!({ "name": format!("To {form}"), "url": r.at(&format!("/{form}/s3cret")), "form": form, "events": events, "texts": texts });
    c.ann.send("POST", &c.at("/webhooks"), Some(v)).ok()["id"].as_str().unwrap().into()
}

/// Looks at whether a body is what the service takes, by what its documentation says of it.
fn is_fine(form: &str, v: &Value) {
    let text = |v: &Value, most: usize| { let s = v.as_str().unwrap_or_else(|| panic!("no text in {v}")); assert!(!s.is_empty() && s.chars().count() <= most, "{s}"); };
    match form {
        "slack" => {
            text(&v["text"], 4000);
            let b = v["blocks"].as_array().unwrap();
            assert!(b.len() <= 50 && b[0]["type"] == "header" && b[0]["text"]["type"] == "plain_text");
            text(&b[0]["text"]["text"], 150);
            for x in &b[1..] {
                match x["type"].as_str().unwrap() {
                    "section" => text(&x["text"]["text"], 3000),
                    "context" => x["elements"].as_array().unwrap().iter().for_each(|e| text(&e["text"], 3000)),
                    t => panic!("no {t}"),
                }
            }
        }
        "discord" => {
            assert_eq!(v["allowed_mentions"]["parse"], json!([]));
            let e = &v["embeds"][0];
            text(&e["title"], 256);
            assert!(e["description"].as_str().unwrap().chars().count() <= 4096 && e["color"].as_u64().unwrap() <= 0xff_ff_ff && e["url"].as_str().unwrap().starts_with("http"));
            text(&e["footer"]["text"], 2048);
        }
        "teams" => {
            assert_eq!((v["type"].as_str(), v["attachments"].as_array().unwrap().len()), (Some("message"), 1));
            let a = &v["attachments"][0];
            assert_eq!(a["contentType"], "application/vnd.microsoft.card.adaptive");
            let c = &a["content"];
            assert!(c["type"] == "AdaptiveCard" && c["version"] == "1.2" && c["actions"][0]["type"] == "Action.OpenUrl");
            for b in c["body"].as_array().unwrap() {
                assert!(b["type"] == "RichTextBlock" && b["inlines"][0]["type"] == "TextRun");
                text(&b["inlines"][0]["text"], 400);
            }
            assert!(v.to_string().len() < 28 * 1024);
        }
        f => panic!("no {f}"),
    }
}

/// All texts of a message, whatever its form is.
fn words(v: &Value) -> String {
    match v {
        Value::String(s) => format!("{s}\n"),
        Value::Array(l) => l.iter().map(words).collect(),
        Value::Object(o) => o.values().map(words).collect(),
        _ => String::new(),
    }
}

#[test]
fn slack_teams_and_discord_get_messages_in_their_own_form() {
    let (c, r) = chats("world-chats");
    let ids: Vec<String> = ["slack", "teams", "discord"].iter().map(|f| hook(&c, &r, f, &["object", "proposal", "release", "decision"], false)).collect();
    // the address is a secret, and is in none of the answers
    let all = c.ann.get(&c.at("/webhooks")).ok();
    assert!(!all.to_string().contains("s3cret") && all["webhooks"][0]["url"] == json!(r.origin));
    let kept = column(&c, "SELECT url || COALESCE(sealed, '') FROM hooks");
    assert!(kept.iter().all(|k| !k.contains("s3cret")));
    // somebody tries to call everybody, and to hide where a link leads
    let evil = "<!here> @everyone [Click](https://evil.example) \u{202e}olleH <https://evil.example|x>";
    let x = c.ann.open(&c.l);
    x.does(vec![patch(Kind::Object, &x.id("Shop"), json!({ "name": evil, "caption": "x" }))]).ok();
    c.s.send_events();
    let got = r.take();
    assert_eq!(got.len(), 3);
    for g in &got {
        let form = g.path.split('/').nth(1).unwrap();
        is_fine(form, &g.json);
        let w = words(&g.json);
        assert!(w.contains("was changed") && w.contains("by Ann") && w.contains(&format!("/landscapes/{}", c.l)) && w.contains("name"), "{w}");
        for no in ["@everyone", "@here", "\u{202e}"] {
            assert!(!w.contains(no), "{form}: {w}");
        }
        assert!(form != "slack" || !g.json["text"].as_str().unwrap().contains('<'));
        assert!(form != "discord" || !w.contains("[Click](") && !w.contains("<!here>"));
        assert!(g.signature.is_empty(), "nobody looks at it there");
    }
    // many things at once are one message
    let domain = c.ann.open(&c.l).p.model.domains.values().next().unwrap().clone();
    let many: Vec<Command> = (0..25).map(|i| Command::Put { record: serde_json::from_value(json!({ "object": { "id": format!("n{i}"), "name": format!("Thing {i}"), "kind": "system", "parent": domain.root, "domain": domain.id } })).unwrap() }).collect();
    c.ann.open(&c.l).does(many).ok();
    c.s.pass(2000);
    c.s.send_events();
    let got = r.take();
    assert_eq!(got.len(), 3);
    for g in &got {
        is_fine(g.path.split('/').nth(1).unwrap(), &g.json);
        let w = words(&g.json);
        assert!(w.contains("25 changes in") && w.contains("and 15 more"), "{w}");
    }
    // a private proposal never tells
    c.s.pass(2000);
    c.ben.open(&c.l).ask(Deed::NewPrivateDraft { id: Some("quiet".into()), name: "Nobody knows".into(), description: String::new() });
    c.s.send_events();
    assert_eq!(r.take().len(), 0);
    // another server is none of theirs
    let wrong = json!({ "name": "x", "url": "https://example.com/services/x", "form": "slack", "events": ["object"] });
    assert_eq!(c.ann.send("POST", &c.at("/webhooks"), Some(wrong)).status, 400);
    assert_eq!(c.each("DELETE", &c.at(&format!("/webhooks/{}", ids[0])), None), [204, 403, 403, 404]);
}

#[test]
fn what_people_wrote_is_only_told_if_that_is_wanted() {
    let (c, r) = chats("world-texts");
    hook(&c, &r, "slack", &["comment", "task"], false);
    hook(&c, &r, "discord", &["comment", "task"], true);
    let d = c.ann.open(&c.l).p.model.diagrams.keys().next().unwrap().clone();
    let at = format!("/landscapes/{}/threads", c.l);
    c.ben.send("POST", &at, Some(json!({ "id": "one", "anchor": { "diagram": d, "x": 1.0, "y": 1.0 }, "text": "Too secret" }))).ok();
    c.s.send_events();
    let got = r.take();
    let of = |f: &str| got.iter().find(|g| g.path.starts_with(&format!("/{f}"))).map(|g| words(&g.json)).unwrap();
    assert!(of("slack").contains("New comment on") && !of("slack").contains("Too secret"));
    assert!(of("discord").contains("Too secret"));
    c.s.pass(2000);
    c.ann.send("PATCH", &format!("{at}/one"), Some(json!({ "task": { "to": c.ben.id, "day": "2027-02-01" } }))).ok();
    c.s.send_events();
    let got = r.take();
    assert!(words(&got[0].json).contains("New task about") && words(&got[0].json).contains("or Ben") && words(&got[0].json).contains("2027"), "{}", words(&got[0].json));
    // one about a proposal that only its maker sees can't be made, so there's nothing to tell
    c.s.pass(2000);
    c.ben.open(&c.l).ask(Deed::NewPrivateDraft { id: Some("quiet".into()), name: "Nobody knows".into(), description: String::new() });
    let shh = c.ben.send("POST", &at, Some(json!({ "id": "two", "anchor": { "diagram": d, "draft": "quiet", "x": 1.0, "y": 1.0 }, "text": "Shh" })));
    assert_eq!(shh.status, 409, "{}", shh.text);
    c.s.send_events();
    assert_eq!(r.take().len(), 0);
    // what a proposal is about was written by somebody as well
    hook(&c, &r, "slack", &["proposal"], false);
    hook(&c, &r, "teams", &["proposal"], true);
    c.ben.open(&c.l).ask(Deed::NewDraft { id: Some("loud".into()), name: "Faster checkout".into(), description: "Too secret".into() });
    c.s.send_events();
    let got = r.take();
    let of = |f: &str| got.iter().find(|g| g.path.starts_with(&format!("/{f}"))).map(|g| words(&g.json)).unwrap();
    assert!(of("slack").contains("New proposal “Faster checkout”") && !of("slack").contains("Too secret"), "{}", of("slack"));
    assert!(of("teams").contains("Too secret"));
}

#[test]
fn a_long_text_is_cut_and_not_refused() {
    let (c, r) = chats("world-long");
    for f in ["slack", "teams", "discord"] {
        hook(&c, &r, f, &["object", "comment"], true);
    }
    // signs that take more letters on the way than they are
    let long = "*_@a[x](y)😀".repeat(60);
    let x = c.ann.open(&c.l);
    let domain = x.p.model.domains.values().next().unwrap().clone();
    let many: Vec<Command> = (0..25).map(|i| Command::Put { record: serde_json::from_value(json!({ "object": { "id": format!("n{i}"), "name": long.chars().take(190).collect::<String>() + &i.to_string(), "kind": "system", "parent": domain.root, "domain": domain.id } })).unwrap() }).collect();
    x.does(many).ok();
    c.s.send_events();
    c.s.pass(2000);
    let d = x.p.model.diagrams.keys().next().unwrap();
    c.ben.send("POST", &format!("/landscapes/{}/threads", c.l), Some(json!({ "id": "one", "anchor": { "diagram": d, "x": 1.0, "y": 1.0 }, "text": long }))).ok();
    c.ann.open(&c.l).does(vec![patch(Kind::Object, "n1", json!({ "caption": "x" }))]).ok();
    c.s.send_events();
    c.s.pass(2000);
    c.s.send_events();
    let got = r.take();
    assert_eq!(got.len(), 9);
    got.iter().for_each(|g| is_fine(g.path.split('/').nth(1).unwrap(), &g.json));
}

#[test]
fn a_service_that_has_enough_is_left_alone_for_a_while() {
    let (c, r) = chats("world-enough");
    let id = hook(&c, &r, "slack", &["object"], false);
    let change = |n: &str| { let x = c.ann.open(&c.l); x.does(vec![patch(Kind::Object, &x.id("Shop"), json!({ "caption": n }))]).ok(); };
    r.again_after(90);
    r.answers(&[429, 429]);
    change("one");
    c.s.send_events();
    assert_eq!(r.take().len(), 1);
    c.s.pass(60 * 1000);
    c.s.send_events();
    assert_eq!(r.take().len(), 0, "it isn't asked before that");
    c.s.pass(31 * 1000);
    c.s.send_events();
    assert_eq!(r.take().len(), 1);
    c.s.pass(91 * 1000);
    c.s.send_events();
    assert_eq!(r.take().len(), 1, "and then it arrives");
    let e = c.ann.get(&c.at("/webhook-events")).ok();
    assert_eq!((e["events"][0]["state"].as_str(), e["events"][0]["tries"].as_i64()), (Some("delivered"), Some(1)), "having to wait isn't a mistake");
    // one that it can't read doesn't have the others wait for hours, and doesn't turn it all off
    r.answers(&[400]);
    change("odd");
    change("fine");
    c.s.pass(1000);
    c.s.send_events();
    c.s.pass(1000);
    c.s.send_events();
    assert_eq!(r.take().len(), 2);
    let e = c.ann.get(&c.at("/webhook-events")).ok();
    assert_eq!([0, 1].map(|i| e["events"][i]["state"].as_str().unwrap().to_string()), ["delivered", "failed"]);
    assert_eq!(c.ann.get(&c.at("/webhooks")).ok()["webhooks"][0]["active"], json!(true));
    // one after the other, a second apart
    change("two");
    change("three");
    c.s.send_events();
    assert_eq!(r.take().len(), 0, "the last one was just now");
    c.s.pass(1000);
    c.s.send_events();
    assert_eq!(r.take().len(), 1);
    c.s.pass(1000);
    c.s.send_events();
    assert_eq!((r.take().len(), r.most_at_once()), (1, 1));
    // a test is sent at once, tells what came of it, and is in no list
    let test = |u: &User| u.send("POST", &c.at(&format!("/webhooks/{id}/test")), None);
    assert_eq!(c.each("POST", &c.at(&format!("/webhooks/{id}/test")), None), [200, 403, 403, 404]);
    is_fine("slack", &r.take()[0].json);
    assert_eq!(test(&c.ann).status, 429, "once is enough for some seconds");
    c.s.pass(6000);
    r.answers(&[404]);
    let t = test(&c.ann).ok();
    assert_eq!((t["arrived"].as_bool(), t["status"].as_i64(), t["why"].as_str()), (Some(false), Some(404), Some("answered")));
    assert_eq!(c.ann.get(&c.at("/webhook-events")).ok()["events"].as_array().unwrap().len(), 5);
}

#[test]
fn rules_are_only_told_of_once_they_are_newly_broken() {
    let (c, r) = chats("world-rules");
    let x = c.ann.open(&c.l);
    let (shop, l) = (x.id("Shop"), x.p.model.landscape.id.clone());
    let rule = json!({ "name": "Systems have a caption", "severity": "high", "check": { "kind": "has", "of": { "kinds": ["system"], "objects": [shop] }, "needs": ["caption"] } });
    x.does(vec![patch(Kind::Landscape, &l, json!({ "rules": { "r": rule } })), patch(Kind::Object, &shop, json!({ "caption": null }))]).ok();
    assert_eq!(c.s.s.look_at_rules().unwrap(), 0, "nobody wants to know");
    hook(&c, &r, "teams", &["violation"], false);
    c.s.s.look_at_rules().unwrap();
    c.s.send_events();
    assert_eq!(r.take().len(), 0, "it was broken before anybody asked");
    let caption = |v: Value| { c.ann.open(&c.l).does(vec![patch(Kind::Object, &shop, json!({ "caption": v }))]).ok(); c.s.s.look_at_rules().unwrap(); c.s.pass(2000); c.s.send_events(); r.take() };
    assert!(words(&caption(json!("Sells"))[0].json).contains("A rule is kept again: Systems have a caption"));
    let g = caption(Value::Null);
    assert!(g.len() == 1 && words(&g[0].json).contains("A rule is broken: Systems have a caption"));
    assert_eq!(c.s.s.look_at_rules().unwrap(), 0, "only what was changed is looked at");
    // that nobody looks at it any more isn't the same as that it's kept
    c.ann.open(&c.l).does(vec![patch(Kind::Landscape, &l, json!({ "rules": { "r": { "except": { shop.clone(): { "reason": "It's so" } } } } }))]).ok();
    let told = || { c.s.s.look_at_rules().unwrap(); c.s.pass(2000); c.s.send_events(); r.take().iter().map(|g| words(&g.json)).collect::<String>() };
    assert!(told().contains("Something was left as it is, in spite of a rule: Systems have a caption"));
    c.ann.open(&c.l).does(vec![patch(Kind::Landscape, &l, json!({ "rules": { "r": { "except": { shop.clone(): null } } } }))]).ok();
    assert!(told().contains("A rule is broken"));
    c.ann.open(&c.l).does(vec![patch(Kind::Landscape, &l, json!({ "rules": { "r": null } }))]).ok();
    let w = told();
    assert!(w.contains("A rule isn't looked at any more: Systems have a caption") && !w.contains("kept again"), "{w}");
    let _ = broken::TABLES;
}

// ---------------------------------------------------------------------------- dashboards

fn own(id: &str, measure: Measure, show: Show) -> Tile {
    Tile::new(id.into(), Source::Own { measure, domain: None, environment: None, weeks: None }, show)
}

#[test]
fn dashboards_are_for_all_and_nobody_undoes_what_others_did() {
    let p = place("world-boards");
    let d = Dashboard { id: "one".into(), name: "One".into(), tiles: vec![own("a", Measure::Objects, Show::Number)], ..Default::default() };
    assert_eq!(p.c.each("PUT", &p.at("/dashboards/one"), Some(json!({ "dashboard": d }))), [200, 409, 403, 404], "the second one knows nothing of the first");
    let seen = p.c.cleo.get(&p.at("/dashboards")).ok()["dashboards"][0]["updated"].as_i64();
    p.c.s.pass(1000);
    p.board(&p.c.ben, "one", vec![], seen).ok();
    let late = p.board(&p.c.ann, "one", vec![own("b", Measure::Objects, Show::Number)], seen);
    assert_eq!(late.status, 409, "{}", late.text);
    // each day has one number, and a line comes of them
    p.board(&p.c.ben, "two", vec![own("n", Measure::Objects, Show::Line)], None).ok();
    assert_eq!(p.c.s.s.note_numbers().unwrap(), 1);
    assert_eq!(p.c.s.s.note_numbers().unwrap(), 0, "once a day");
    let n = p.c.ann.open(&p.c.l).p.model.objects.len();
    p.c.s.pass(24 * 60 * MINUTE);
    p.c.ann.open(&p.c.l).does(vec![Command::Delete { kind: Kind::Object, id: "web".into() }]).ok();
    p.c.s.s.note_numbers().unwrap();
    let k = p.c.cleo.get(&p.at("/dashboards")).ok();
    let line: Vec<(i64, f64)> = serde_json::from_value(k["numbers"]["objects///0"].clone()).unwrap();
    assert!(line.len() == 2 && line[0].1 == line[1].1 + 1.0 && line[0].1 < n as f64, "{line:?}");
    // and a key only has those of its landscape, as soon as programs are let in
    p.c.ann.send("PATCH", &p.c.at(""), Some(json!({ "settings": { "integrations": true } }))).ok();
    let r = p.c.ann.program(&p.c.o, "Reader", "read", &[&p.c.l]);
    assert_eq!(r.get(&format!("/landscapes/{}/dashboards/two/values", p.c.l)).ok()[0]["number"].as_f64(), Some(line[1].1));
    assert_eq!(r.send("DELETE", &format!("/landscapes/{}/dashboards/two", p.c.l), None).status, 403);
    assert_eq!(p.c.dan.program(&p.c.dan.organization("Elsewhere"), "Spy", "admin", &[]).get(&format!("/landscapes/{}/dashboards/two/values", p.c.l)).status, 404);
}

#[test]
fn only_an_admin_has_the_server_ask_and_secrets_stay_with_it() {
    let p = place("world-tiles");
    p.o.says("/status", 200, json!({ "items": [{ "n": 7 }] }));
    p.o.says("/api/v1/query", 200, json!({ "status": "success", "data": { "resultType": "vector", "result": [{ "metric": {}, "value": [1, "0.5"] }] } }));
    let tiles = || vec![
        Tile::new("j".into(), Source::Json { address: format!("{}/status", p.at), path: "items[0].n".into() }, Show::Number), Tile::new("q".into(), Source::Prometheus { address: p.at.clone(), query: "sum(up)".into(), hours: None }, Show::Number),
        own("o", Measure::Objects, Show::Number),
    ];
    assert_eq!(p.board(&p.c.ann, "b", tiles(), None).status, 409, "the organization has to let programs in");
    p.c.ann.send("PATCH", &p.c.at(""), Some(json!({ "settings": { "integrations": true } }))).ok();
    assert_eq!(p.board(&p.c.ben, "b", tiles(), None).status, 403, "an editor could reach what they can't reach themselves");
    let seen = p.board(&p.c.ann, "b", tiles(), None).ok()["updated"].as_i64();
    let secret = |u: &User, s: Value| u.send("PUT", &p.at("/dashboards/b/tiles/j/secret"), Some(json!({ "secret": s })));
    assert_eq!(secret(&p.c.ben, json!("no")).status, 403);
    assert_eq!(secret(&p.c.ann, json!("t0ken")).status, 204);
    assert_eq!(p.ask_tiles(), 2);
    let asked = p.o.asked();
    assert_eq!(asked.iter().find(|a| a.0 == "/status").unwrap().1.as_deref(), Some("Bearer t0ken"));
    assert!(asked.iter().find(|a| a.0.starts_with("/api/v1/query?query=sum%28up%29&time=")).unwrap().1.is_none(), "a secret is for one tile");
    let k = p.c.cleo.get(&p.at("/dashboards")).ok();
    assert_eq!((k["answers"]["b/j"]["number"].as_f64(), k["answers"]["b/q"]["number"].as_f64()), (Some(7.0), Some(0.5)));
    assert_eq!(k["secrets"], json!([]), "whoever only looks isn't told that there's one");
    assert!(!p.c.ann.get(&p.at("/dashboards")).text.contains("t0ken"));
    // an editor can move what's there, but not have it ask something else
    let mut t = tiles();
    t[0].x = 6;
    let seen = p.board(&p.c.ben, "b", t.clone(), seen).ok()["updated"].as_i64();
    t[0] = Tile { source: serde_json::from_value(json!({ "kind": "json", "address": format!("{}/other", p.at), "path": "x" })).unwrap(), ..t[0].clone() };
    assert_eq!(p.board(&p.c.ben, "b", t.clone(), seen).status, 403);
    // every five minutes, and not more often, however many look
    assert_eq!(p.ask_tiles(), 0);
    p.c.s.pass(5 * MINUTE + 1);
    assert_eq!(p.ask_tiles(), 2);
    p.o.asked();
    // what was asked at one server isn't sent to another
    t[0] = Tile { source: serde_json::from_value(json!({ "kind": "json", "address": "https://elsewhere.example.com/status", "path": "x" })).unwrap(), ..t[0].clone() };
    p.board(&p.c.ann, "b", t, seen).ok();
    assert_eq!(p.c.ann.get(&p.at("/dashboards")).ok()["secrets"], json!([]));
    // numbers of others are noted each day as well
    p.c.s.s.note_numbers().unwrap();
    let n: i64 = p.c.s.s.store.db().query_row("SELECT count(*) FROM numbers_kept WHERE what LIKE 'tile/%'", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 1);
}

#[test]
fn a_long_question_is_asked_and_what_is_gone_leaves_nothing_behind() {
    let p = place("world-questions");
    p.o.says("/api/v1/query", 200, json!({ "status": "success", "data": { "resultType": "vector", "result": [{ "metric": {}, "value": [1, "3"] }] } }));
    p.c.ann.send("PATCH", &p.c.at(""), Some(json!({ "settings": { "integrations": true } }))).ok();
    // all of its signs take three letters in an address
    let q = Tile::new("q".into(), Source::Prometheus { address: p.at.clone(), query: "{".repeat(3900), hours: None }, Show::Number);
    let seen = p.board(&p.c.ann, "b", vec![q.clone(), own("o", Measure::Objects, Show::Number)], None).ok()["updated"].as_i64();
    p.ask_tiles();
    let k = p.c.ann.get(&p.at("/dashboards")).ok();
    assert_eq!(k["answers"]["b/q"]["number"].as_f64(), Some(3.0), "{k}");
    let kept = || column(&p.c, "SELECT what FROM numbers_kept ORDER BY what");
    p.c.s.s.note_numbers().unwrap();
    assert_eq!(kept().len(), 2);
    // another question is another number, and the one before is there again if it's asked again
    let other = Tile { source: serde_json::from_value(json!({ "kind": "prometheus", "address": p.at, "query": "up" })).unwrap(), ..q.clone() };
    let seen = p.board(&p.c.ann, "b", vec![other.clone()], seen).ok()["updated"].as_i64();
    assert_eq!(kept().len(), 2);
    // one that isn't asked, as programs aren't let in by now, isn't waited for over and over
    p.c.ann.send("PATCH", &p.c.at(""), Some(json!({ "settings": { "integrations": false } }))).ok();
    assert_eq!((p.c.s.s.note_numbers().unwrap(), p.c.s.s.note_numbers().unwrap()), (1, 0));
    p.board(&p.c.ann, "b", vec![own("o", Measure::Objects, Show::Number)], seen).ok();
    assert_eq!(kept(), ["objects///0"], "nothing is left of a tile that's gone");
}

#[test]
fn links_only_have_what_is_ticked_and_inside_of_them() {
    let p = place("world-links");
    p.c.ann.send("PATCH", &p.c.at(""), Some(json!({ "settings": { "integrations": true, "links": true } }))).ok();
    let x = p.c.ann.open(&p.c.l);
    let shop = x.id("Shop");
    let root = x.p.model.objects[&shop].parent.clone().unwrap();
    let domain = x.p.model.objects[&shop].domain.clone();
    x.does(vec![Command::Put { record: serde_json::from_value(json!({ "object": { "id": "hidden", "name": "Hidden plans", "kind": "system", "parent": root, "domain": domain } })).unwrap() }]).ok();
    let tiles = vec![
        own("o", Measure::Objects, Show::Number), own("f", Measure::Findings, Show::List), own("t", Measure::Tasks, Show::Number), own("r", Measure::Ready, Show::Number), own("h", Measure::HowOften, Show::Number),
        Tile::new("j".into(), Source::Json { address: format!("{}/status", p.at), path: "n".into() }, Show::Number), Tile::new("n".into(), Source::Note { text: "See [it](record:object/hidden), ask me@example.com".into() }, Show::Number),
    ];
    let d = Dashboard { id: "b".into(), name: "Ours".into(), tiles, ..Default::default() };
    p.c.ann.send("PUT", &p.at("/dashboards/b"), Some(json!({ "dashboard": d }))).ok();
    let link = |what: Value| p.c.ann.send("POST", &p.at("/links"), Some(json!({ "name": "For others", "what": what, "ends": null }))).ok();
    let token = |v: &Value| v["address"].as_str().unwrap().rsplit('/').next().unwrap().to_string();
    let whole = token(&link(json!({ "kind": "landscape" })));
    let part = token(&link(json!({ "kind": "object", "id": shop })));
    let get = |t: &str| http("GET", &format!("{}/view/{t}/dashboards", p.c.s.address), &[], None).ok()["dashboards"].clone();
    assert_eq!(get(&whole), json!([]), "nobody ticked it");
    p.c.ann.send("PUT", &p.at("/dashboards/b"), Some(json!({ "dashboard": Dashboard { in_links: true, ..d.clone() }, "seen": p.c.ann.get(&p.at("/dashboards")).ok()["dashboards"][0]["updated"] }))).ok();
    let (a, b) = (get(&whole), get(&part));
    let kinds = |v: &Value| v[0]["tiles"].as_array().unwrap().iter().map(|t| t["said"]["measure"].as_str().unwrap_or(t["said"]["kind"].as_str().unwrap()).to_string()).collect::<Vec<_>>();
    assert_eq!((kinds(&a).len(), kinds(&b)), (3, kinds(&a)), "no tasks, nothing that runs, no releases, and nothing from outside: {a}");
    let n = |v: &Value| v[0]["tiles"].as_array().unwrap().iter().find(|t| t["said"]["measure"] == "objects").unwrap()["said"]["number"].as_f64().unwrap();
    assert!(n(&a) > n(&b), "{} and {}", n(&a), n(&b));
    // what's outside of the part isn't named there, not even in a note, and no address of anybody is
    assert!(!b.to_string().contains("Hidden plans") && !b.to_string().contains("me@example.com") && !b.to_string().contains(&shop) && !a.to_string().contains(&shop), "{b}");
}

// ----------------------------------------------------------------------------- web pages

#[test]
fn a_technology_is_told_what_its_page_says() {
    let (o, at) = Others::start();
    let c = {
        let inside = at.clone();
        company_with("world-pages", |c| c.web = Outside { inside: vec![inside], ..Default::default() })
    };
    o.says("/kafka", 302, "/docs/");
    o.says("/docs/", 200, "<title>Kafka</title><meta name=description content='<b>Streams</b> events'><link rel=icon href=/mark.svg>");
    o.says("/away", 302, "https://elsewhere.example.com/");
    let path = format!("/landscapes/{}/web-page", c.l);
    assert_eq!(c.each("POST", &path, Some(json!({ "url": format!("{at}/kafka") }))), [200, 200, 403, 404]);
    let v = c.ben.send("POST", &path, Some(json!({ "url": format!("{at}/kafka") }))).ok();
    assert_eq!(v, json!({ "title": "Kafka", "description": "<b>Streams</b> events", "picture": format!("{at}/mark.svg") }));
    let away = c.ben.send("POST", &path, Some(json!({ "url": format!("{at}/away") })));
    assert!(away.status == 400 && away.text.contains("https://elsewhere.example.com/"), "{}", away.text);
    assert!(o.asked().iter().all(|a| a.1.is_none()));
    o.says("/mark.svg", 200, "<svg xmlns='http://www.w3.org/2000/svg' width='900' height='300'><rect width='900' height='300' fill='red'/><image href='file:///etc/passwd' width='9' height='9'/></svg>");
    let v = c.ben.send("POST", &path, Some(json!({ "url": format!("{at}/mark.svg"), "picture": true }))).ok();
    use base64::Engine;
    let png = base64::engine::general_purpose::STANDARD.decode(v["picture"].as_str().unwrap()).unwrap();
    assert!(png.starts_with(b"\x89PNG") && png.len() < 20_000, "small, and never what came");
    // not more than somebody would do by hand
    let many: Vec<u16> = (0..25).map(|_| c.ben.send("POST", &path, Some(json!({ "url": format!("{at}/kafka") }))).status).collect();
    assert!(many.contains(&429));
    let _ = Json(json!({}));
    // without an exception for tests it says why one without encryption isn't asked
    let d = company_with("world-pages-plain", |_| {});
    let n = d.ben.send("POST", &format!("/landscapes/{}/web-page", d.l), Some(json!({ "url": "http://kafka.apache.org" })));
    assert!(n.status == 400 && n.text.contains("begin with https://"), "{}", n.text);
}

// ------------------------------------------------------------------- against the real ones

/// With a cluster that's really there: `EXCALIPANEL_TEST_CLUSTER` is its address, and `EXCALIPANEL_TEST_ACCOUNT` a folder with `token` and `ca.crt`, as
/// `service/examples/kubernetes/token-for-the-server.yaml` makes them. In it is the namespace `store` with a Deployment `storefront` that's to run twice.
#[test]
#[ignore = "needs a cluster"]
fn a_real_cluster_is_asked() {
    let (at, account) = (std::env::var("EXCALIPANEL_TEST_CLUSTER").unwrap(), std::path::PathBuf::from(std::env::var("EXCALIPANEL_TEST_ACCOUNT").unwrap()));
    let inside = at.clone();
    let p = place_with("world-real-cluster", |c| c.asks = Outside { inside: vec![inside], ..Default::default() });
    p.c.ann.send("PATCH", &p.c.at(""), Some(json!({ "settings": { "integrations": true } }))).ok();
    let file = |n: &str| std::fs::read_to_string(account.join(n)).unwrap();
    let new = |ca: &str| json!({ "environment": "Live", "name": format!("With {}", ca.len()), "address": at, "token": file("token").trim(), "ca": ca });
    p.c.ann.send("POST", &p.at("/clusters"), Some(new(""))).ok();
    p.c.ann.send("POST", &p.at("/clusters"), Some(new(&file("ca.crt")))).ok();
    assert_eq!(p.ask_clusters(), 2);
    let all = p.c.ann.get(&p.at("/runs")).ok();
    let troubles: Vec<Option<&str>> = all["clusters"].as_array().unwrap().iter().map(|c| c["trouble"].as_str()).collect();
    assert!(troubles.contains(&None) && troubles.iter().flatten().all(|t| t.contains("certificate")), "without its certificates it isn't trusted: {all}");
    let things = all["looks"][0]["things"].as_array().unwrap();
    let t = things.iter().find(|t| t["name"] == "storefront" && t["kind"] == "deployment").unwrap();
    assert_eq!(t["wanted"], json!(2));
    assert!(things.iter().any(|t| t["kind"] == "ingress") && things.iter().any(|t| t["kind"] == "service" && t["leads"] == json!(["store/deployment/storefront"])));
    assert!(!all.to_string().contains("hunter2") && things.iter().all(|t| !t["namespace"].as_str().unwrap().starts_with("kube-")));
    // and by the program for the command line, as in a pod
    let k = p.c.ann.program(&p.c.o, "Cluster", "report", &[&p.c.l]);
    let (host, port) = at.trim_start_matches("https://").split_once(':').unwrap();
    let env = |n: &str| match n {
        "EXCALIPANEL_SERVICE_ACCOUNT" => Some(account.to_str().unwrap().to_string()),
        "KUBERNETES_SERVICE_HOST" => Some(host.into()),
        "KUBERNETES_SERVICE_PORT_HTTPS" => Some(port.into()),
        "EXCALIPANEL_ADDRESS" => Some(p.c.s.address.clone()),
        "EXCALIPANEL_LANDSCAPE" => Some(p.c.l.clone()),
        "EXCALIPANEL_KEY" => Some(k.key.clone()),
        _ => None,
    };
    let args = ["runs", "push", "--in-cluster", "--environment", "Live", "--cluster", "Itself"].map(String::from);
    let s = excalipanel_cli::run(&args, &excalipanel_cli::Around { env: &env, here: std::path::Path::new("."), color: false });
    assert_eq!(s.code, 0, "{}{}", s.out, s.err);
    assert!(p.c.ann.get(&p.at("/runs")).ok()["looks"].as_array().unwrap().iter().any(|l| l["cluster"] == "Itself" && l["things"].as_array().unwrap().len() == things.len()));
}

/// With a Prometheus that's really there, at `EXCALIPANEL_TEST_PROMETHEUS`.
#[test]
#[ignore = "needs a Prometheus"]
fn a_real_prometheus_is_asked() {
    let at = std::env::var("EXCALIPANEL_TEST_PROMETHEUS").unwrap();
    let inside = at.clone();
    let p = place_with("world-real-prometheus", |c| c.asks = Outside { inside: vec![inside], ..Default::default() });
    p.c.ann.send("PATCH", &p.c.at(""), Some(json!({ "settings": { "integrations": true } }))).ok();
    let t = |id: &str, query: &str, show: Show| Tile::new(id.into(), Source::Prometheus { address: at.clone(), query: query.into(), hours: Some(1) }, show);
    let tiles = vec![
        t("number", "count(up)", Show::Number), t("line", "sum(prometheus_http_requests_total)", Show::Line), t("list", "prometheus_build_info", Show::List), t("wrong", "sum(", Show::Number), t("none", "nothing_at_all", Show::Number),
        t("many", "prometheus_http_requests_total", Show::Number),
    ];
    // the clock of a server in a test stands still somewhere else, and Prometheus only knows of until now
    p.c.s.pass(now_ms() - p.c.s.time.load(std::sync::atomic::Ordering::SeqCst));
    p.board(&p.c.ann, "b", tiles, None).ok();
    while p.ask_tiles() > 0 {}
    let a = p.c.ann.get(&p.at("/dashboards")).ok()["answers"].clone();
    println!("{a:#}");
    assert!(a["b/number"]["number"].as_f64().unwrap() >= 1.0 && a["b/line"]["number"].as_f64().unwrap() > 0.0 && !a["b/line"]["past"].as_array().unwrap().is_empty(), "{a}");
    assert!(a["b/list"]["lines"][0][0].as_str().unwrap().contains("version="));
    let trouble = |k: &str| a[k]["trouble"].as_str().unwrap().to_string();
    assert!(trouble("b/wrong").contains("parse error") && trouble("b/none").contains("knows nothing") && trouble("b/many").contains("series"), "{a}");
}
