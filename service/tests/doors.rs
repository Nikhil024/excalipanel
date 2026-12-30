//! E06: an organization at a name of its own, and only from where it wants to be opened.

mod support;
use excalipanel_service::config::Config;
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::PathBuf;
use support::company::*;
use support::*;

const HOST: &str = "diagrams.acme.example";

/// Asks as somebody at a name, from an address.
fn at(c: &Company, host: &str, from: &str, method: &str, path: &str, more: &[(&str, &str)], body: Option<Value>) -> Answer {
    let mut h = vec![("host", host)];
    if !from.is_empty() {
        h.push(("x-forwarded-for", from));
    }
    h.extend(more);
    let body = body.map(|b| b.to_string());
    http(method, &format!("{}{path}", c.s.address), &h, body.as_ref().map(|b| ("application/json", b.as_bytes())))
}

fn as_user(c: &Company, u: &User, host: &str, from: &str, method: &str, path: &str, body: Option<Value>) -> Answer {
    let auth = format!("Bearer {}", u.token);
    at(c, host, from, method, &format!("/api{path}"), &[("authorization", &auth)], body)
}

/// Shows that a name is an organization's, and gives its id.
fn proven(c: &Company, by: &User, o: &str, host: &str) -> String {
    let h = by.send("POST", &format!("/organizations/{o}/hosts"), Some(json!({ "host": host }))).ok();
    let id = h["id"].as_str().unwrap().to_string();
    c.dns.all.lock().unwrap().as_mut().unwrap().entry(h["record"].as_str().unwrap().into()).or_default().push(h["value"].as_str().unwrap().into());
    let h = by.send("POST", &format!("/organizations/{o}/hosts/{id}/check"), Some(json!({}))).ok();
    assert!(h["proven"].is_i64(), "{h}");
    id
}

/// Goes from page to page like a browser, with cookies for each name. Gives the last answer, where that is, and the cookies.
struct Browser<'a> {
    c: &'a Company,
    jars: HashMap<String, HashMap<String, String>>,
}

impl Browser<'_> {
    fn go(&mut self, host: &str, path: &str) -> (Answer, String) {
        let main = self.c.s.address.trim_start_matches("http://").to_string();
        let port = main.split(':').nth(1).unwrap().to_string();
        let (mut host, mut path) = (host.to_string(), path.to_string());
        for _ in 0..14 {
            let ours = host == HOST || host == main || host == "other.example";
            let jar = self.jars.entry(host.clone()).or_default();
            let cookies = jar.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("; ");
            let a = if ours { at(self.c, &host, "", "GET", &path, &[("cookie", &cookies)], None) } else { http("GET", &format!("http://{host}{path}"), &[], None) };
            for (_, v) in a.headers.iter().filter(|h| h.0 == "set-cookie") {
                let (k, v) = v.split(';').next().unwrap().split_once('=').unwrap();
                jar.insert(k.into(), v.into());
            }
            let Some(to) = a.header("location").filter(|_| (300..400).contains(&a.status)).map(str::to_string) else { return (a, format!("{host}{path}")) };
            if let Some(rest) = to.strip_prefix("http://") {
                let (h, p) = rest.split_once('/').unwrap();
                (host, path) = (h.trim_end_matches(&format!(":{port}")).to_string(), format!("/{p}"));
                if h == main {
                    host = main.clone();
                }
            } else {
                path = to;
            }
        }
        panic!("it goes round in circles");
    }

    fn api(&self, host: &str, path: &str) -> Answer {
        let cookies = self.jars.get(host).map(|j| j.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("; ")).unwrap_or_default();
        at(self.c, host, "", "GET", &format!("/api{path}"), &[("cookie", &cookies)], None)
    }
}

/// The acceptance test, first half: an organization at its own name, and nothing at one that nobody has.
#[test]
fn an_organization_is_at_its_own_name() {
    let c = company("names");
    // from the first name on that somebody has, all others lead nowhere
    proven(&c, &c.dan, &c.other, "other.example");
    // until it's shown to be theirs it leads nowhere
    let h = c.ann.send("POST", &c.at("/hosts"), Some(json!({ "host": "Diagrams.Acme.Example." }))).ok();
    assert_eq!((h["host"].as_str(), h["record"].as_str()), (Some(HOST), Some("_excalipanel.diagrams.acme.example")));
    for path in ["/", "/sign-in", "/api/about", "/api/me", "/view/abc", "/embed/abc", "/admin/app.js", "/api/v1/landscapes", "/saml/x"] {
        let a = at(&c, HOST, "", "GET", path, &[], None);
        assert_eq!((a.status, a.json["error"].as_str()), (421, Some("unknown-host")), "{path}");
    }
    c.ann.send("DELETE", &c.at(&format!("/hosts/{}", h["id"].as_str().unwrap())), None);
    proven(&c, &c.ann, &c.o, HOST);
    assert_eq!(at(&c, HOST, "", "GET", "/", &[], None).status, 200);
    assert_eq!(at(&c, "nobody.example", "", "GET", "/", &[], None).status, 421);
    // Ann signs in from there, and is back there
    *c.s.idp.next.lock().unwrap() = Some(person("Ann"));
    let ann = c.s.browser_user("Ann");
    c.s.join(&c.o, &ann, "admin", "edit");
    c.s.join(&c.other, &ann, "editor", "edit");
    let mut b = Browser { c: &c, jars: HashMap::new() };
    let (a, where_) = b.go(HOST, &format!("/sign-in?next=/o/{}", c.o));
    assert_eq!((a.status, where_), (200, format!("{HOST}/o/{}", c.o)));
    let me = b.api(HOST, "/me").ok();
    let names: Vec<&str> = me["organizations"].as_array().unwrap().iter().map(|o| o["name"].as_str().unwrap()).collect();
    assert_eq!((names, &me["canAddOrganizations"]), (vec!["Acme"], &json!(false)), "at this name there's nothing else, although she's in another one too");
    assert_eq!(b.api(HOST, "/about").ok()["address"].as_str().unwrap().split(':').nth(1), Some("//diagrams.acme.example"));
    assert_eq!(b.api(HOST, &format!("/landscapes/{}/project", c.l)).status, 200);
    for path in [format!("/organizations/{}", c.other), format!("/organizations/{}/members", c.other), format!("/organizations/{}/landscapes", c.other)] {
        assert_eq!(b.api(HOST, &path).status, 404, "{path}");
    }
    // what a session of there is worth elsewhere: nothing, and the other way round
    let there = b.jars[HOST]["excalipanel-session"].clone();
    let there = User { token: there, ..ann.clone() };
    assert_eq!(there.get("/me").status, 401);
    assert_eq!(as_user(&c, &ann, HOST, "", "GET", "/me", None).status, 401);
    let main = c.s.address.trim_start_matches("http://").to_string();
    assert_ne!(b.jars[&main]["excalipanel-session"], there.token);
    // what isn't of one organization isn't there
    for p in ["/mcp", "/oauth/token", "/.well-known/oauth-authorization-server", "/saml/x/metadata", "/sign-in/back", "/operations", "/proposals"] {
        assert_eq!(at(&c, HOST, "", "GET", p, &[], None).status, 404, "{p}");
    }
}

/// Links lead to the name of the organization, and one of another isn't there.
#[test]
fn links_and_keys_at_a_name() {
    let c = company("named-links");
    proven(&c, &c.ann, &c.o, HOST);
    let l2 = c.dan.landscape(&c.other);
    let link = |u: &User, o: &str, l: &str| {
        u.send("PATCH", &format!("/organizations/{o}"), Some(json!({ "settings": { "links": true } }))).ok();
        let v = u.send("POST", &format!("/landscapes/{l}/links"), Some(json!({ "name": "All of it", "what": { "kind": "landscape" } })));
        assert!(v.status < 300, "{}", v.text);
        v.json["address"].as_str().unwrap().to_string()
    };
    let (ours, theirs) = (link(&c.ann, &c.o, &c.l), link(&c.dan, &c.other, &l2));
    assert!(ours.starts_with(&format!("http://{HOST}:")) && theirs.starts_with(&c.s.address), "{ours} {theirs}");
    let token = |a: &str| a.rsplit("/view/").next().unwrap().split('#').next().unwrap().to_string();
    let status = |host: &str, t: &str| at(&c, host, "", "GET", &format!("/view/{t}/model"), &[], None).status;
    let main = c.s.address.trim_start_matches("http://");
    assert_eq!([status(HOST, &token(&ours)), status(HOST, &token(&theirs)), status(main, &token(&ours)), status(main, &token(&theirs))], [200, 404, 200, 200]);
    // the same for programs
    let (p, q) = (c.ann.program(&c.o, "Ours", "read", &[]), c.dan.program(&c.other, "Theirs", "read", &[]));
    let v1 = |key: &str| at(&c, HOST, "", "GET", "/api/v1/landscapes", &[("authorization", &format!("Bearer {key}"))], None).status;
    assert_eq!((v1(&p.key), v1(&q.key), p.get("/landscapes").status), (200, 404, 200));
}

/// Whoever isn't in an organization isn't made known at its name, however they get there.
#[test]
fn strangers_stay_strangers_at_a_name() {
    let c = company("strangers");
    proven(&c, &c.dan, &c.other, "other.example");
    *c.s.idp.next.lock().unwrap() = Some(person("Ann"));
    c.s.browser_user("Ann");
    let mut b = Browser { c: &c, jars: HashMap::new() };
    // she's signed in, and somebody has her open a page of theirs
    let main = c.s.address.trim_start_matches("http://").to_string();
    b.go(&main, "/sign-in");
    assert_eq!(b.api(&main, "/me").status, 200);
    let (a, _) = b.go("other.example", "/sign-in");
    assert!(a.status == 403 && a.text.contains("aren't in this organization"), "{} {}", a.status, a.text);
    assert_eq!(b.api("other.example", "/me").status, 401);
    // a code that somebody else set out for is no good, and none is good twice
    let code = |b: &mut Browser, cookie: bool| {
        proven(&c, &c.ann, &c.o, HOST);
        let ann = c.s.browser_user("Ann");
        c.s.join(&c.o, &ann, "viewer", "view");
        let first = at(&c, HOST, "", "GET", "/sign-in", &[], None);
        let state = first.header("set-cookie").unwrap().split(';').next().unwrap().to_string();
        let to = first.header("location").unwrap().to_string();
        let jar = b.jars[&main].iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("; ");
        let second = http("GET", &to, &[("cookie", &jar)], None);
        let to = second.header("location").unwrap().split(HOST).nth(1).unwrap().to_string();
        let path = to[to.find('/').unwrap()..].to_string();
        let try_ = |c2: &str| at(&c, HOST, "", "GET", &path, &[("cookie", c2)], None).status;
        if cookie { (try_(&state), try_(&state)) } else { (try_("excalipanel-arrives=other"), try_(&state)) }
    };
    assert_eq!(code(&mut b, false), (409, 409), "and it's gone after that");
}

/// Whoever has the domain has the name. If they don't have it any more, it leads nowhere.
#[test]
fn a_name_goes_with_the_domain() {
    let c = company("moved");
    proven(&c, &c.dan, &c.other, "other.example");
    let kept = c.dns.all.lock().unwrap().clone();
    proven(&c, &c.ann, &c.o, HOST);
    for bad in ["127.0.0.1", "localhost", "gmail.com", "a b.example", ""] {
        assert_eq!(c.ann.send("POST", &c.at("/hosts"), Some(json!({ "host": bad }))).status, 400, "{bad}");
    }
    assert_eq!(c.each("POST", &c.at("/hosts"), Some(json!({ "host": "x.example" })))[1..], [403, 403, 404]);
    // others can say the same, but have nothing of it until they show it
    let id = c.dan.send("POST", &format!("/organizations/{}/hosts", c.other), Some(json!({ "host": HOST }))).ok()["id"].as_str().unwrap().to_string();
    let v = c.dan.send("POST", &format!("/organizations/{}/hosts/{id}/check", c.other), Some(json!({}))).ok();
    assert!(v["proven"].is_null());
    let ask = |d: &str| http("GET", &format!("{}/certificates/allowed?domain={d}", c.s.address), &[], None).status;
    assert_eq!((ask(HOST), ask("nobody.example"), ask("127.0.0.1")), (200, 404, 200), "that's what a proxy asks before it gets a certificate");
    // the record goes, and three days later so does the name
    *c.dns.all.lock().unwrap() = kept;
    c.s.pass(8 * DAY);
    c.s.s.look_at_hosts().unwrap();
    assert_eq!(ask(HOST), 200);
    c.s.pass(2 * DAY);
    c.s.s.look_at_hosts().unwrap();
    c.s.pass(2 * DAY);
    c.s.s.look_at_hosts().unwrap();
    assert_eq!((ask(HOST), at(&c, HOST, "", "GET", "/", &[], None).status), (404, 421));
    // Dan has the domain now, so the name is his
    let dan = c.s.user("Dan");
    let v = dan.get(&format!("/organizations/{}/doors", c.other)).ok()["hosts"].as_array().unwrap().iter().find(|h| h["host"] == HOST).unwrap().clone();
    c.dns.all.lock().unwrap().as_mut().unwrap().insert(v["record"].as_str().unwrap().into(), vec![v["value"].as_str().unwrap().into()]);
    dan.send("POST", &format!("/organizations/{}/hosts/{id}/check", c.other), Some(json!({}))).ok();
    assert_eq!(ask(HOST), 200);
}

/// The second half: whoever comes from elsewhere is kept out of everything, by whatever way.
#[test]
fn from_elsewhere_there_is_nothing() {
    let c = company("rules");
    let main = c.s.address.trim_start_matches("http://").to_string();
    c.ann.send("PATCH", &c.at(""), Some(json!({ "settings": { "links": true } }))).ok();
    let link = c.ann.send("POST", &format!("/landscapes/{}/links", c.l), Some(json!({ "name": "All", "what": { "kind": "landscape" } }))).ok();
    let token = link["address"].as_str().unwrap().rsplit('/').next().unwrap().split('#').next().unwrap().to_string();
    let p = c.ann.program(&c.o, "Reports", "read", &[]);
    let (home, away) = ("203.0.113.5", "198.51.100.5");
    let r = c.a_change();
    // nobody keeps themselves out, or decides this with a key
    let rules = json!({ "allow": ["203.0.113.0/24"] });
    let a = as_user(&c, &c.ann, &main, away, "PUT", &c.at("/doors"), Some(rules.clone()));
    assert!(a.status == 409 && a.text.contains("198.51.100.5"), "{}", a.text);
    assert_eq!(c.each("PUT", &c.at("/doors"), Some(rules.clone()))[1..], [403, 403, 404]);
    // somebody listens from elsewhere
    let news = {
        let auth = format!("Bearer {}", c.cleo.token);
        assert_eq!(at(&c, &main, away, "GET", &format!("/api/landscapes/{}/project", c.l), &[("authorization", &auth)], None).status, 200);
        c.cleo.listen(&c.l, 0)
    };
    news.wait("ready");
    as_user(&c, &c.ann, &main, home, "PUT", &c.at("/doors"), Some(rules)).ok();
    assert_eq!(news.wait("no-access"), json!({}), "they're cut off, as where they come from isn't known");
    let project = format!("/landscapes/{}/project", c.l);
    let paths = [c.at(""), c.at("/landscapes"), c.at("/members"), project.clone(), format!("/landscapes/{}/file", c.l), format!("/landscapes/{}/export", c.l), format!("/landscapes/{}/links", c.l), c.at("/audit")];
    for path in &paths {
        let (h, a) = (as_user(&c, &c.ann, &main, home, "GET", path, None).status, as_user(&c, &c.ann, &main, away, "GET", path, None));
        assert_eq!((h, a.status, a.json["error"].as_str()), (200, 403, Some("place")), "{path}");
    }
    assert_eq!(as_user(&c, &c.ann, &main, "", "GET", &project, None).status, 403, "what isn't known isn't let in");
    // changes, pictures, programs and links as well
    assert_eq!(as_user(&c, &c.ben, &main, away, "POST", &format!("/landscapes/{}/requests", c.l), Some(r.clone())).status, 403);
    assert_eq!(as_user(&c, &c.ben, &main, home, "POST", &format!("/landscapes/{}/requests", c.l), Some(r)).status, 200);
    assert_eq!(as_user(&c, &c.ben, &main, away, "PUT", &format!("/landscapes/{}/images/abc", c.l), None).status, 403);
    let v1 = |from: &str| at(&c, &main, from, "GET", "/api/v1/landscapes", &[("authorization", &format!("Bearer {}", p.key))], None).status;
    assert_eq!((v1(home), v1(away)), (200, 403));
    for p in ["model", "about", "events"] {
        assert_eq!(at(&c, &main, away, "GET", &format!("/view/{token}/{p}"), &[], None).status, 403, "{p}");
    }
    assert_eq!(at(&c, &main, home, "GET", &format!("/view/{token}/model"), &[], None).status, 200);
    // somebody who makes up where they come from
    for made_up in [format!("{home}, {away}"), format!("{home},{away}"), format!("rubbish, {home}, {away}"), format!("{home}, rubbish")] {
        assert_eq!(as_user(&c, &c.ann, &main, &made_up, "GET", &project, None).status, 403, "{made_up}");
    }
    // other organizations have nothing to do with it, and neither does being told who one is
    assert_eq!((as_user(&c, &c.dan, &main, away, "GET", &format!("/organizations/{}", c.other), None).status, as_user(&c, &c.ann, &main, away, "GET", "/me", None).status), (200, 200));
    // it's in the log, and whoever runs the server can lift it
    let log = as_user(&c, &c.ann, &main, home, "GET", &c.at("/audit?outcome=denied"), None).ok();
    assert!(log["entries"].as_array().unwrap().iter().any(|e| e["actor"]["address"] == away && e["actor"]["name"] == "Ann"), "{log}");
    c.s.s.lift_rules(&c.o).unwrap();
    assert_eq!(as_user(&c, &c.ann, &main, away, "GET", &project, None).status, 200);
}

/// With proxies that are named, only these are believed.
#[test]
fn only_named_proxies_are_believed() {
    let c = company_with("proxies", |c: &mut Config| c.proxies = vec!["10.9.0.0/16".parse().unwrap()]);
    let main = c.s.address.trim_start_matches("http://").to_string();
    let you = |from: &str| as_user(&c, &c.ann, &main, from, "GET", &c.at("/doors"), None).ok()["you"]["address"].clone();
    // the tests come from this computer, which isn't one of them
    assert_eq!((you(""), you("8.8.8.8")), (json!("127.0.0.1"), json!("127.0.0.1")));
    let c = company_with("proxies-2", |c: &mut Config| c.proxies = vec!["127.0.0.1/32".parse().unwrap(), "10.9.0.0/16".parse().unwrap()]);
    let main = c.s.address.trim_start_matches("http://").to_string();
    let you = |from: &str| as_user(&c, &c.ann, &main, from, "GET", &c.at("/doors"), None).ok()["you"]["address"].clone();
    // the one before another one says who it was, and what's before that is made up
    assert_eq!((you("8.8.8.8, 10.9.1.1"), you("1.1.1.1, 8.8.8.8, 10.9.1.1, 10.9.1.2"), you("1.1.1.1, 192.168.1.4")), (json!("8.8.8.8"), json!("8.8.8.8"), json!("192.168.1.4")));
}

// ---------------------------------------------------------------------------- countries

/// A small file as MaxMind's are: each network with its country.
fn countries(all: &[(&str, u8, &str)]) -> Vec<u8> {
    fn text(s: &str) -> Vec<u8> {
        [&[0x40 | s.len() as u8][..], s.as_bytes()].concat()
    }
    fn map(l: Vec<(&str, Vec<u8>)>) -> Vec<u8> {
        let mut out = vec![0xe0 | l.len() as u8];
        l.into_iter().for_each(|(k, v)| out.extend([text(k), v].concat()));
        out
    }
    let mut data: Vec<u8> = vec![];
    let mut nodes: Vec<[Option<Result<usize, usize>>; 2]> = vec![[None, None]];
    for (net, bits, land) in all {
        let at = data.len();
        data.extend(map(vec![("country", map(vec![("iso_code", text(land))]))]));
        let ip = u32::from(net.parse::<std::net::Ipv4Addr>().unwrap());
        let mut n = 0;
        for i in 0..*bits {
            let b = (ip >> (31 - i) & 1) as usize;
            if i + 1 == *bits {
                nodes[n][b] = Some(Err(at));
            } else {
                n = match nodes[n][b] {
                    Some(Ok(x)) => x,
                    _ => {
                        nodes.push([None, None]);
                        let x = nodes.len() - 1;
                        nodes[n][b] = Some(Ok(x));
                        x
                    }
                };
            }
        }
    }
    let count = nodes.len();
    let mut out = vec![];
    for n in &nodes {
        for r in n {
            let v = match r {
                None => count,
                Some(Ok(x)) => *x,
                Some(Err(at)) => count + 16 + at,
            };
            out.extend(&(v as u32).to_be_bytes()[1..]);
        }
    }
    out.extend([0; 16]);
    out.extend(data);
    out.extend(b"\xab\xcd\xefMaxMind.com");
    let u16_ = |n: u16| [&[0xa2][..], &n.to_be_bytes()].concat();
    let u32_ = |n: u32| [&[0xc4][..], &n.to_be_bytes()].concat();
    // a list of texts, and a number of eight bytes
    let list = [vec![0x01, 0x04], text("en")].concat();
    let time = [vec![0x04, 0x02], 1_700_000_000u32.to_be_bytes().to_vec()].concat();
    out.extend(map(vec![
        ("binary_format_major_version", u16_(2)), ("binary_format_minor_version", u16_(0)), ("build_epoch", time), ("database_type", text("Test-Country")),
        ("description", map(vec![("en", text("made up"))])), ("ip_version", u16_(4)), ("languages", list), ("node_count", u32_(count as u32)), ("record_size", u16_(24)),
    ]));
    out
}

#[test]
fn countries_are_kept_out() {
    let file: PathBuf = folder("countries").join("countries.mmdb");
    std::fs::write(&file, countries(&[("203.0.113.0", 24, "DE"), ("198.51.100.0", 24, "US"), ("192.0.2.0", 24, "AT")])).unwrap();
    let f = file.clone();
    let c = company_with("lands", move |c| c.countries = Some(f));
    let main = c.s.address.trim_start_matches("http://").to_string();
    let v = as_user(&c, &c.ann, &main, "203.0.113.9", "GET", &c.at("/doors"), None).ok();
    assert_eq!((&v["you"]["country"], &v["knowsCountries"]), (&json!("DE"), &json!(true)));
    let set = |r: Value| as_user(&c, &c.ann, &main, "203.0.113.9", "PUT", &c.at("/doors"), Some(r));
    let from = |ip: &str| as_user(&c, &c.cleo, &main, ip, "GET", &c.at("/landscapes"), None).status;
    let all = ["203.0.113.1", "198.51.100.1", "192.0.2.1", "9.9.9.9", "192.168.1.2"];
    set(json!({ "denyCountries": ["us"] })).ok();
    assert_eq!(all.map(from), [200, 403, 200, 403, 200], "one that's in no country could be in that one, but not one at home");
    set(json!({ "allowCountries": ["DE", "AT"], "allow": ["198.51.100.1"], "deny": ["192.0.2.0/28"] })).ok();
    assert_eq!(all.map(from), [200, 200, 403, 403, 403]);
    assert_eq!(set(json!({ "allowCountries": ["US"] })).status, 409);
    assert_eq!(set(json!({ "allowCountries": ["Germany"] })).status, 400);
    // without such a file there are no countries to choose
    let c = company("no-lands");
    let main = c.s.address.trim_start_matches("http://").to_string();
    let a = as_user(&c, &c.ann, &main, "203.0.113.9", "PUT", &c.at("/doors"), Some(json!({ "denyCountries": ["US"] })));
    assert!(a.status == 409 && a.text.contains("doesn't know which address"), "{}", a.text);
}

/// An organization that needs its single sign-on has people come by that to its name as well.
#[test]
fn single_sign_on_at_a_name() {
    let c = company("named-sso");
    let idp = c.with_sso();
    proven(&c, &c.ann, &c.o, HOST);
    c.s.prove(&c.o, &c.ann, &idp.says(&c.s, &c.o, "ann@example.com", "Ann"));
    c.ann.send("PATCH", &c.at("/sso"), Some(json!({ "required": true, "recovery": [c.ann.id] }))).ok();
    let first = at(&c, HOST, "", "GET", "/sign-in?next=/o/x", &[], None);
    let second = http("GET", first.header("location").unwrap(), &[], None);
    assert!(second.header("location").unwrap().starts_with(&format!("/sign-in/saml/{}?next=%2Fsign-in%2Ffor", c.o)), "{second:?}");
}

impl Company {
    /// A change that Ben could make.
    fn a_change(&self) -> Value {
        let x = self.ben.open(&self.l);
        serde_json::to_value(x.change(vec![patch(excalidraw_rs::architecture::Kind::Object, &x.id("Shop"), json!({ "caption": "Sells" }))])).unwrap()
    }
}
