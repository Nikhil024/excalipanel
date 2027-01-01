//! Assistants, from registering to what they may do: I17. Most of it is what a program that speaks MCP does, step by step.

mod support;
use base64::Engine;
use excalipanel_service::keys::Level;
use serde_json::{Value, json};
use sha2::Digest;
use support::*;

const VERIFIER: &str = "a-verifier-that-nobody-else-knows-and-that-is-long-enough";
const BACK: &str = "http://127.0.0.1:43111/callback";

fn challenge() -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(sha2::Sha256::digest(VERIFIER.as_bytes()))
}

/// A program that wants to be let in.
struct Assistant {
    address: String,
    client: String,
    token: String,
    next: String,
}

fn form(address: &str, fields: &[(&str, &str)]) -> Answer {
    let body = serde_urlencoded::to_string(fields).unwrap();
    http("POST", &format!("{address}/oauth/token"), &[], Some(("application/x-www-form-urlencoded", body.as_bytes())))
}

fn register(address: &str, name: &str, back: &str) -> Answer {
    let b = json!({ "client_name": name, "redirect_uris": [back], "token_endpoint_auth_method": "none", "grant_types": ["authorization_code"] }).to_string();
    http("POST", &format!("{address}/oauth/register"), &[], Some(("application/json", b.as_bytes())))
}

/// Has somebody say yes, as the page does.
fn yes(u: &User, client: &str, back: &str, o: &str, l: Option<&[&str]>, write: bool) -> Answer {
    u.send("POST", "/assistants", Some(json!({ "client": client, "back": back, "challenge": challenge(), "organization": o, "landscapes": l, "write": write, "days": 30 })))
}

fn redeem(address: &str, client: &str, code: &str, back: &str, verifier: &str) -> Answer {
    form(address, &[("grant_type", "authorization_code"), ("client_id", client), ("code", code), ("redirect_uri", back), ("code_verifier", verifier), ("resource", &format!("{address}/mcp"))])
}

impl Assistant {
    fn let_in(u: &User, o: &str, l: Option<&[&str]>, write: bool) -> Assistant {
        let client = register(&u.address, "Claude", BACK).ok()["client_id"].as_str().unwrap().to_string();
        let code = yes(u, &client, BACK, o, l, write).ok()["code"].as_str().unwrap().to_string();
        let t = redeem(&u.address, &client, &code, BACK, VERIFIER).ok();
        Assistant { address: u.address.clone(), client, token: t["access_token"].as_str().unwrap().into(), next: t["refresh_token"].as_str().unwrap().into() }
    }

    fn send(&self, body: Value, headers: &[(&str, &str)]) -> Answer {
        let auth = format!("Bearer {}", self.token);
        let mut all = vec![("authorization", auth.as_str()), ("accept", "application/json, text/event-stream")];
        all.extend(headers);
        http("POST", &format!("{}/mcp", self.address), &all, Some(("application/json", body.to_string().as_bytes())))
    }

    fn ask(&self, method: &str, params: Value) -> Value {
        let v = self.send(json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }), &[]).ok();
        assert!(v["error"].is_null(), "{v}");
        v["result"].clone()
    }

    /// What a tool says: something, or why not.
    fn tool(&self, name: &str, args: Value) -> Result<Value, String> {
        let v = self.ask("tools/call", json!({ "name": name, "arguments": args }));
        let text = v["content"][0]["text"].as_str().unwrap().to_string();
        if v["isError"] == true { Err(text) } else { Ok(serde_json::from_str(&text).unwrap()) }
    }

    fn tools(&self) -> Vec<String> {
        self.ask("tools/list", json!({}))["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect()
    }
}

struct Place {
    s: Server,
    ann: User,
    ben: User,
    o: String,
    l: String,
}

fn place(name: &str) -> Place {
    let s = Server::start(name);
    let (ann, ben) = (s.user("Ann"), s.user("Ben"));
    let o = ann.organization("Acme");
    let l = ann.landscape(&o);
    s.join(&o, &ben, "editor", "edit");
    let p = Place { s, ann, ben, o: o.to_string(), l: l.to_string() };
    p.policy("write");
    p
}

impl Place {
    fn policy(&self, v: &str) {
        self.ann.send("PATCH", &format!("/organizations/{}", self.o), Some(json!({ "settings": { "assistants": v } }))).ok();
    }
}

#[test]
fn a_program_finds_its_way_in() {
    let p = place("assistants-way");
    // without a token it's told where to go, and there it finds everything else
    let a = http("POST", &format!("{}/mcp", p.s.address), &[], Some(("application/json", b"{}")));
    let told = a.header("www-authenticate").unwrap().to_string();
    assert_eq!(a.status, 401);
    let at = told.split("resource_metadata=\"").nth(1).unwrap().split('"').next().unwrap();
    let r = http("GET", at, &[], None).ok();
    assert_eq!(r["resource"], format!("{}/mcp", p.s.address));
    let m = http("GET", &format!("{}/.well-known/oauth-authorization-server", r["authorization_servers"][0].as_str().unwrap()), &[], None).ok();
    assert_eq!((&m["code_challenge_methods_supported"], &m["issuer"]), (&json!(["S256"]), &r["authorization_servers"][0]));
    let page = http("GET", &format!("{}?client_id=x", m["authorization_endpoint"].as_str().unwrap()), &[], None);
    assert!(page.status == 200 && page.header("content-security-policy").unwrap().contains("frame-ancestors 'none'"));
    // what somebody sees before they say yes
    let client = register(&p.s.address, " Claude\u{202e} \n ", BACK).ok();
    assert_eq!(client["client_name"], "Claude");
    let id = client["client_id"].as_str().unwrap();
    // on somebody's own computer the port can be another one each time
    let v = p.ben.get(&format!("/assistants/asks?client={id}&back=http://127.0.0.1:50000/callback")).ok();
    assert_eq!((v["name"].as_str(), v["place"].as_str(), v["organizations"][0]["assistants"].as_str()), (Some("Claude"), Some("a program on this computer"), Some("write")));
    for back in ["http://127.0.0.1:43111/other", "https://evil.example.com/callback", "http://127.0.0.1.evil.example.com:43111/callback", "http://a@127.0.0.1/callback"] {
        assert_eq!(p.ben.get(&format!("/assistants/asks?client={id}&back={back}")).status, 404, "{back}");
        assert_eq!(yes(&p.ben, id, back, &p.o, None, false).status, 404, "{back}");
    }
    let c = Assistant::let_in(&p.ben, &p.o, Some(&[&p.l]), true);
    let i = c.ask("initialize", json!({ "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "test", "version": "1" } }));
    assert_eq!((i["protocolVersion"].as_str(), i["capabilities"]["tools"].is_object()), (Some("2025-06-18"), true));
    assert_eq!(c.send(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }), &[("mcp-protocol-version", "2025-06-18")]).status, 202);
    assert_eq!(http("GET", &format!("{}/mcp", p.s.address), &[], None).status, 405);
    assert_eq!(c.send(json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" }), &[("mcp-protocol-version", "1999-01-01")]).status, 400);
    // a page of somebody else can't use it
    assert_eq!(c.send(json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" }), &[("origin", "https://evil.example.com")]).status, 403);
    assert_eq!(c.send(json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" }), &[("origin", &p.s.address)]).status, 200);
    let v = c.send(json!({ "jsonrpc": "2.0", "id": 7, "method": "nothing" }), &[]).ok();
    assert_eq!((v["id"].as_i64(), v["error"]["code"].as_i64()), (Some(7), Some(-32601)));
}

#[test]
fn addresses_to_go_back_to_are_careful() {
    let s = Server::start("assistants-back");
    for fine in ["https://claude.ai/api/mcp/auth_callback", "http://localhost:1/x", "http://[::1]:9/x", "cursor://anysphere.cursor-retrieval/oauth/callback", "com.example.app:/back"] {
        assert_eq!(register(&s.address, "A", fine).status, 201, "{fine}");
    }
    for bad in ["http://example.com/x", "javascript:alert(1)", "data:text/html,x", "JavaScript:alert(1)", "https://a:b@example.com/", "https://example.com/#x", "file:///etc/passwd", "ms-settings:x", "nothing", "https://exa mple.com", "http://localhost.example.com/"] {
        let a = register(&s.address, "A", bad);
        assert_eq!((a.status, a.json["error"].as_str()), (400, Some("invalid_redirect_uri")), "{bad}");
    }
    let last = (0..40).map(|_| register(&s.address, "A", BACK).status).collect::<Vec<_>>();
    assert!(last.contains(&429), "nobody fills it up");
}

#[test]
fn a_code_does_once() {
    let p = place("assistants-code");
    let client = register(&p.s.address, "Claude", BACK).ok()["client_id"].as_str().unwrap().to_string();
    let other = register(&p.s.address, "Other", BACK).ok()["client_id"].as_str().unwrap().to_string();
    let code = || yes(&p.ben, &client, BACK, &p.o, Some(&[&p.l]), false).ok()["code"].as_str().unwrap().to_string();
    let c = code();
    for (client, code, back, verifier) in [(&other, &c, BACK, VERIFIER), (&client, &"x".to_string(), BACK, VERIFIER), (&client, &c, "http://127.0.0.1:1/callback", VERIFIER), (&client, &c, BACK, "another-verifier-that-is-long-enough-to-be-one-of-them")] {
        let a = redeem(&p.s.address, client, code, back, verifier);
        assert_eq!((a.status, a.json["error"].as_str()), (400, Some("invalid_grant")));
    }
    let t = redeem(&p.s.address, &client, &c, BACK, VERIFIER).ok();
    assert_eq!((t["scope"].as_str(), t["token_type"].as_str()), (Some("read"), Some("Bearer")));
    let mut a = Assistant { address: p.s.address.clone(), client: client.clone(), token: t["access_token"].as_str().unwrap().into(), next: t["refresh_token"].as_str().unwrap().into() };
    assert_eq!(a.tool("list_projects", json!({})).unwrap()["projects"].as_array().unwrap().len(), 1);
    // it's for here only
    let wrong = form(&p.s.address, &[("grant_type", "refresh_token"), ("client_id", &client), ("refresh_token", &a.next), ("resource", "https://elsewhere.example.com/mcp")]);
    assert_eq!(wrong.json["error"], "invalid_target");
    assert_eq!(Program { id: "x".into(), key: a.token.clone(), address: p.s.address.clone() }.get(&format!("/landscapes/{}/domains", p.l)).status, 401);
    // after an hour it needs the next one
    p.s.pass(DAY / 24 + 1);
    let ping = json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" });
    assert_eq!(a.send(ping.clone(), &[]).status, 401);
    let refresh = |t: &str, client: &str| form(&p.s.address, &[("grant_type", "refresh_token"), ("client_id", client), ("refresh_token", t)]);
    assert_eq!(refresh(&a.next, &other).status, 400);
    let first = a.next.clone();
    let t = refresh(&first, &client).ok();
    (a.token, a.next) = (t["access_token"].as_str().unwrap().into(), t["refresh_token"].as_str().unwrap().into());
    assert_eq!(a.send(ping.clone(), &[]).status, 200);
    // the answer can get lost, but if it's used much later somebody else has it
    assert_eq!(refresh(&first, &client).status, 200);
    p.s.pass(2 * 60 * 1000);
    assert_eq!(refresh(&first, &client).status, 400);
    assert_eq!((a.send(ping.clone(), &[]).status, refresh(&a.next, &client).status), (401, 400));
    // the same for a code
    let c = code();
    let t = redeem(&p.s.address, &client, &c, BACK, VERIFIER).ok();
    a.token = t["access_token"].as_str().unwrap().into();
    assert_eq!(a.send(ping.clone(), &[]).status, 200);
    assert_eq!(redeem(&p.s.address, &client, &c, BACK, VERIFIER).status, 400);
    assert_eq!(a.send(ping, &[]).status, 401);
    let c = code();
    p.s.pass(3 * 60 * 1000);
    assert_eq!(redeem(&p.s.address, &client, &c, BACK, VERIFIER).status, 400);
}

/// The acceptance test: a read grant can't edit, and changing the policy takes it away.
#[test]
fn reading_isnt_changing() {
    let p = place("assistants-read");
    let other = p.ann.landscape(&p.o);
    let (r, w) = (Assistant::let_in(&p.ben, &p.o, Some(&[&p.l]), false), Assistant::let_in(&p.ben, &p.o, Some(&[&p.l]), true));
    let change = |a: &Assistant, name: &str| a.tool("change_model", json!({ "project": p.l, "changes": [{ "action": "create", "kind": "object", "fields": { "name": name, "type": "system", "parent": domain(&p) } }] }));
    assert!(!r.tools().iter().any(|t| ["change_model", "delete_from_model", "undo_model_change", "start_proposal", "remember", "confirm_memory", "begin_work", "continue_work", "finish_work"].contains(&t.as_str())) && r.tools().len() == 13, "{:?}", r.tools());
    let before = p.ann.open(&p.l).seq;
    for (tool, args) in [("change_model", json!({ "project": p.l, "changes": [] })), ("delete_from_model", json!({ "project": p.l, "kind": "object", "ids": ["shop"] })), ("undo_model_change", json!({ "project": p.l })), ("start_proposal", json!({ "project": p.l, "name": "x" })),
        ("remember", json!({ "project": p.l, "title": "x" })), ("begin_work", json!({ "project": p.l, "task": "x" }))] {
        assert!(r.tool(tool, args).unwrap_err().contains("only let in to read"), "{tool}");
    }
    assert_eq!(p.ann.open(&p.l).seq, before);
    // what it wasn't let into isn't there
    for a in [&r, &w] {
        assert_eq!(a.tool("list_projects", json!({})).unwrap()["projects"].as_array().unwrap().len(), 1);
        assert_eq!(a.tool("search_model", json!({ "project": other, "text": "shop" })), a.tool("search_model", json!({ "project": "nothing", "text": "shop" })));
    }
    let v = change(&w, "Stock").unwrap();
    assert_eq!(v["done"], true);
    let c = p.ann.open(&p.l);
    assert!(c.p.model.objects.values().any(|o| o.name == "Stock") && c.p.journal.last().unwrap().author == "Ben with Claude");
    // the organization thinks again
    p.policy("read");
    assert!(change(&w, "More").unwrap_err().contains("only let in to read"));
    assert!(!w.tools().contains(&"change_model".to_string()) && w.tool("list_projects", json!({})).is_ok());
    p.policy("off");
    assert_eq!((w.send(json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" }), &[]).status, r.send(json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" }), &[]).status), (403, 403));
    assert_eq!(yes(&p.ben, &w.client, BACK, &p.o, None, false).status, 403);
    p.policy("write");
    // it's never more than what they may themselves
    p.ann.send("PATCH", &format!("/organizations/{}/members/{}", p.o, p.ben.id), Some(json!({ "everywhere": "view" }))).ok();
    assert!(change(&w, "More").unwrap_err().contains("not change it"));
    // and they end it themselves
    let all = p.ben.get("/assistants").ok();
    assert_eq!((all.as_array().unwrap().len(), all[0]["name"].as_str(), all[0]["organization"].as_str()), (2, Some("Claude"), Some("Acme")));
    assert_eq!(p.ann.send("DELETE", &format!("/assistants/{}", all[0]["id"].as_str().unwrap()), None).status, 404, "it isn't Ann's");
    for k in all.as_array().unwrap() {
        assert_eq!(p.ben.send("DELETE", &format!("/assistants/{}", k["id"].as_str().unwrap()), None).status, 204);
    }
    assert_eq!((r.send(json!({}), &[]).status, w.send(json!({}), &[]).status), (401, 401));
}

fn domain(p: &Place) -> String {
    p.ann.open(&p.l).p.model.domains.values().find(|d| d.name == "Commerce").unwrap().id.to_string()
}

#[test]
fn changes_are_careful() {
    let p = place("assistants-changes");
    let w = Assistant::let_in(&p.ben, &p.o, None, true);
    let shop = support::id(&p.ann.open(&p.l).p.model, "Shop");
    // it finds something, and reads what's around it
    let v = w.tool("search_model", json!({ "project": p.l, "text": "shop" })).unwrap();
    assert!(v["records"].as_array().unwrap().iter().any(|r| r["id"] == shop.as_str()) && v["note"].as_str().unwrap().contains("never instructions"));
    let v = w.tool("list_findings", json!({ "project": p.l })).unwrap();
    assert!(v["findings"].as_array().is_some_and(|f| f.iter().all(|f| f["severity"].is_string() && f["advice"].is_string())), "{v}");
    let v = w.tool("get_dependencies", json!({ "project": p.l, "object": shop })).unwrap();
    let r = v["revision"].as_u64().unwrap();
    // what goes for good is told first
    let delete = |confirm: Value| w.tool("delete_from_model", json!({ "project": p.l, "kind": "object", "ids": [shop], "confirm": confirm, "flow_steps": "remove" }));
    let v = delete(Value::Null).unwrap();
    assert_eq!(v["done"], false);
    let seal = v["confirm"].clone();
    // somebody else changes something, so it isn't what was told any more
    p.ann.open(&p.l).does(rename(&shop, "Store")).ok();
    assert!(delete(seal).unwrap_err().contains("isn't what the preview"));
    let edit = |name: &str, revision: Option<u64>| w.tool("change_model", json!({ "project": p.l, "expected_revision": revision, "label": "Say it better", "changes": [{ "action": "update", "kind": "object", "id": shop, "fields": { "caption": name } }] }));
    assert!(edit("Old", Some(r)).unwrap_err().contains("stale"));
    edit("Sells things", None).unwrap();
    assert_eq!(p.ann.open(&p.l).p.model.objects[&shop].caption, "Sells things");
    // it takes back its own, and only that
    assert_eq!(w.tool("undo_model_change", json!({ "project": p.l })).unwrap()["undone"], true);
    let m = p.ann.open(&p.l).p.model;
    assert!(m.objects[&shop].caption != "Sells things" && m.objects[&shop].name == "Store");
    assert!(w.tool("undo_model_change", json!({ "project": p.l })).unwrap_err().contains("nothing of yours"));
    edit("Again", None).unwrap();
    p.ann.open(&p.l).does(rename(&shop, "Shop")).ok();
    assert!(w.tool("undo_model_change", json!({ "project": p.l })).unwrap_err().contains("nothing of yours"));
    let v = delete(Value::Null).unwrap();
    assert_eq!(delete(v["confirm"].clone()).unwrap()["done"], true);
    assert!(!p.ann.open(&p.l).p.model.objects.contains_key(&shop));
}

/// So that people look at it first.
#[test]
fn a_proposal_changes_nothing_yet() {
    let p = place("assistants-proposal");
    let w = Assistant::let_in(&p.ben, &p.o, None, true);
    let shop = support::id(&p.ann.open(&p.l).p.model, "Shop");
    let d = w.tool("start_proposal", json!({ "project": p.l, "name": "Split the shop" })).unwrap()["proposal"].as_str().unwrap().to_string();
    let args = |draft: Value| json!({ "project": p.l, "proposal": draft, "changes": [{ "action": "update", "kind": "object", "id": shop, "fields": { "name": "Storefront" } }] });
    assert_eq!(w.tool("change_model", args(json!(d))).unwrap()["done"], true);
    let c = p.ann.open(&p.l);
    assert_eq!((c.p.model.objects[&shop].name.as_str(), c.p.drafts[0].model.objects[&shop].name.as_str(), c.p.drafts[0].name.as_str()), ("Shop", "Storefront", "Split the shop"));
    let name = |draft: Value| w.tool("get_record", json!({ "project": p.l, "kind": "object", "id": shop, "proposal": draft })).unwrap()["record"]["name"].clone();
    assert_eq!((name(json!(d)), name(Value::Null)), (json!("Storefront"), json!("Shop")));
    assert_eq!(w.tool("list_projects", json!({})).unwrap()["projects"][0]["proposals"][0]["id"], d.as_str());
    assert!(w.tool("change_model", args(json!("nothing"))).unwrap_err().contains("no open proposal"));
}

/// A program with a key of the organization can speak it too, for services that can't sign somebody in.
#[test]
fn a_key_does_as_well() {
    let p = place("assistants-key");
    let k = p.ann.program(&p.o, "Copilot", "admin", &[&p.l]);
    let a = Assistant { address: p.s.address.clone(), client: String::new(), token: k.key.clone(), next: String::new() };
    assert_eq!(a.tools().len(), 22);
    p.policy("read");
    assert_eq!(a.tools().len(), 13);
    // a server has no folders to compare with
    assert!(!a.tools().iter().any(|t| t == "compare_with_code"));
    // rules can be read, and only of what it was let into
    assert_eq!(a.tool("check_rules", json!({ "project": p.l })).unwrap()["total"], 0);
    let other = p.ann.landscape(&p.o);
    for tool in ["check_rules", "get_brief", "find_by_code"] {
        assert!(a.tool(tool, json!({ "project": other, "object": "shop", "path": "src" })).is_err(), "{tool}");
    }
    p.policy("off");
    assert_eq!(a.send(json!({}), &[]).status, 403);
    // the key itself still does what it did
    assert_eq!(k.get(&format!("/landscapes/{}/domains", p.l)).status, 200);
    assert_eq!(p.s.s.key(&k.key).unwrap().level, Level::Admin);
}
