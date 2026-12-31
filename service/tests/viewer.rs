//! What a link shows, and what it never does (S01, S03, S08).

mod support;
#[path = "../../tests/support/scale.rs"]
#[allow(dead_code)]
mod scale;
use excalidraw_rs::architecture::flows::{self, Player};
use excalidraw_rs::architecture::overlay::{About, Facet, Overlay, Seen};
use excalidraw_rs::architecture::picture;
use excalidraw_rs::architecture::shared::Deed;
use excalidraw_rs::architecture::*;
use excalidraw_rs::architecture_ui::example;
use excalidraw_rs::export::{self, Settings};
use excalidraw_rs::model::{Crop, FileData, new_id};
use excalipanel_service::shown::{Label, Shown, clean};
use rand::RngExt;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use support::*;

/// The example with the ids that it has in its file, which can be read.
fn fixed() -> Project {
    Project::parse(include_str!("../../assets/architecture/checkout.excalipanel")).unwrap()
}

fn token(v: &Value) -> String {
    v["address"].as_str().unwrap().split("/view/").nth(1).unwrap().split('#').next().unwrap().into()
}

struct Place {
    s: Server,
    ann: User,
    o: Id,
    l: Id,
}

fn place(name: &str, p: &Project) -> Place {
    let s = Server::start(name);
    let ann = s.user("Ann");
    let o = ann.organization("Acme");
    ann.send("PATCH", &format!("/organizations/{o}"), Some(json!({ "settings": { "links": true } }))).ok();
    let l = ann.publish(&o, p);
    Place { s, ann, o, l }
}

impl Place {
    fn make(&self, v: Value) -> Value {
        self.ann.send("POST", &format!("/landscapes/{}/links", self.l), Some(v)).ok()
    }

    fn link(&self, what: Value) -> String {
        token(&self.make(json!({ "what": what })))
    }

    fn visit(&self, t: &str, path: &str) -> Answer {
        http("GET", &format!("{}/view/{t}{path}", self.s.address), &[], None)
    }

    fn model(&self, t: &str) -> Value {
        self.visit(t, "/model").ok()
    }
}

fn names(v: &Value, of: &str) -> Vec<String> {
    let mut l: Vec<String> = v[of].as_array().unwrap().iter().map(|x| x["name"].as_str().unwrap().to_string()).collect();
    l.sort();
    l
}

fn by_name<'a>(v: &'a Value, of: &str, name: &str) -> &'a Value {
    v[of].as_array().unwrap().iter().find(|x| x["name"] == name).unwrap_or_else(|| panic!("no {name} in {of}"))
}

/// A picture without the names that elements have in it, which each link has others for.
fn unmarked(svg: &str) -> String {
    let mut out = String::new();
    let mut rest = svg;
    while let Some(i) = rest.find(" data-") {
        out += &rest[..i];
        let after = &rest[i + 1..];
        let open = after.find('"').unwrap();
        let shut = after[open + 1..].find('"').unwrap();
        rest = &after[open + 1 + shut + 1..];
    }
    out + rest
}

// ---------------------------------------------------------------------- S01

/// S01: a browser gets the page without signing in. All of it is from this server, and nothing in it can be run by a text.
#[test]
fn the_page_is_for_anybody() {
    let a = place("page", &example());
    let t = a.link(json!({ "kind": "landscape" }));
    for p in ["view", "embed"] {
        let r = http("GET", &format!("{}/{p}/{t}", a.s.address), &[], None);
        assert_eq!((r.status, r.header("content-type"), r.header("cache-control"), r.header("referrer-policy")), (200, Some("text/html; charset=utf-8"), Some("no-store"), Some("no-referrer")));
        assert!(r.header("set-cookie").is_none() && r.header("x-robots-tag").unwrap().contains("noindex"));
        let c = r.header("content-security-policy").unwrap();
        assert_eq!(c, "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data:; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'");
        // the page says nothing of the landscape, and is the same for a link that never was
        assert!(!r.text.contains("Checkout") && !r.text.contains("://") && !r.text.contains(" style=") && !r.text.contains("onclick"));
        assert_eq!(r.text, http("GET", &format!("{}/{p}/nothing", a.s.address), &[], None).text);
        // what it loads is there, and that is from here too
        let found: Vec<&str> = r.text.split('"').filter(|w| w.starts_with("../viewer/")).collect();
        assert_eq!(found.len(), 2);
        let edition = found[0].split('/').nth(2).unwrap();
        for f in ["viewer.css", "viewer.js", "canvas.js", "play.js", "filters.js", "through.js", "words.js", "embed.js"] {
            let r = http("GET", &format!("{}/viewer/{edition}/{f}", a.s.address), &[], None);
            assert_eq!(r.status, 200, "{f}");
            assert!(r.header("cache-control").unwrap().contains("immutable"));
            for (i, _) in r.text.match_indices("://") {
                assert!(r.text[..i].ends_with("http") && r.text[i..].starts_with("://www.w3.org/2000/svg"), "{f} knows an address");
            }
            for w in ["innerHTML", "outerHTML =", "eval(", "document.write", "new Function"] {
                assert!(!r.text.contains(w), "{f}: {w}");
            }
        }
        assert_eq!(http("GET", &format!("{}/viewer/{edition}/Cargo.toml", a.s.address), &[], None).status, 404);
        assert_eq!(http("GET", &format!("{}/viewer/{edition}/..%2f..%2findex.html", a.s.address), &[], None).status, 404);
    }
}

/// The first part of an answer as it's on the way, as what the tests ask with unpacks it.
fn raw(address: &str, path: &str, encoding: &str) -> String {
    use std::io::{Read, Write};
    let mut s = std::net::TcpStream::connect(address.trim_start_matches("http://")).unwrap();
    write!(s, "GET {path} HTTP/1.1\r\nhost: x\r\naccept-encoding: {encoding}\r\nconnection: close\r\n\r\n").unwrap();
    let mut all = vec![];
    s.read_to_end(&mut all).unwrap();
    String::from_utf8_lossy(&all).split("\r\n\r\n").next().unwrap().to_lowercase()
}

/// S01: a diagram looks the same as in the app, line by line, in light and dark.
#[test]
fn pictures_are_those_of_the_app() {
    let p = example();
    let a = place("pictures", &p);
    let t = a.link(json!({ "kind": "landscape" }));
    let m = a.model(&t);
    assert_eq!(m["diagrams"].as_array().unwrap().len(), p.model.diagrams.len());
    for d in p.model.diagrams.values() {
        let s = picture::picture(&p.model, d, &p.files, &picture::Shown::default());
        for dark in [false, true] {
            let own = export::svg(&s.elements, &s.files, s.background(), &Settings { scale: 1.0, dark, padding: picture::PADDING, ..Default::default() }, None).unwrap();
            let r = a.visit(&t, &format!("/diagrams/{}{}", by_name(&m, "diagrams", &d.name)["id"].as_str().unwrap(), if dark { "?dark" } else { "" }));
            assert_eq!((r.status, r.header("content-type")), (200, Some("image/svg+xml")));
            assert!(unmarked(&r.text) == own, "{} isn't as in the app", d.name);
            assert!(r.header("content-security-policy").unwrap().starts_with("default-src 'none'"));
            // packed on the way, for those who can read that
            let path = format!("/view/{t}/diagrams/{}", by_name(&m, "diagrams", &d.name)["id"].as_str().unwrap());
            assert!(raw(&a.s.address, &path, "gzip, br").contains("content-encoding: gzip") && !raw(&a.s.address, &path, "br").contains("content-encoding"));
        }
    }
    // and each object and line can be found in it, by a name that says nothing
    let d = by_name(&m, "diagrams", "Inside the shop");
    let svg = a.visit(&t, &format!("/diagrams/{}", d["id"].as_str().unwrap())).text;
    for x in d["placements"].as_array().unwrap() {
        assert!(svg.contains(&format!("data-p=\"{}\" data-r=\"box\"", x["id"].as_str().unwrap())));
    }
    for x in d["edges"].as_array().unwrap() {
        assert!(svg.contains(&format!("data-p=\"{}\" data-r=\"line\"", x["id"].as_str().unwrap())));
    }
}

/// S01: no text gets to do anything, wherever it's typed.
#[test]
fn texts_stay_texts() {
    let evil = "\"><script>alert(1)</script><img src=x onerror=alert(1)>";
    let mut p = serde_json::to_value(fixed()).unwrap();
    let m = &mut p["model"];
    m["objects"]["shop"]["name"] = json!(evil);
    m["objects"]["shop"]["description"] = json!(format!("{evil} [here](javascript:alert(1)) [there](https://example.com/\"onclick=\"x) <javascript:alert(1)>"));
    m["objects"]["shop"]["links"] = json!([{ "id": "a", "name": evil, "url": "javascript:alert(1)" }, { "id": "b", "name": "fine", "url": "https://example.com/a?b=\"><script>" }]);
    m["tags"]["t-cards"]["color"] = json!("red;background:url(https://evil.example.com)");
    m["teams"]["team-payments"]["color"] = json!("\"><script>");
    m["diagrams"]["business"]["background"] = json!("\"/><script>alert(1)</script>");
    m["diagrams"]["business"]["placements"]["business-shop"]["style"] = json!({ "stroke": "\"/><script>alert(1)</script>", "background": evil });
    m["diagrams"]["business"]["drawing"] = json!([
        { "id": "x\"><script>", "type": "rectangle", "x": 0, "y": 0, "width": 50, "height": 50, "link": "javascript:alert(1)", "strokeColor": evil },
        { "id": "y", "type": "text", "x": 0, "y": 0, "width": 50, "height": 50, "text": evil, "originalText": evil, "link": "https://example.com/?a=\"><script>", "customData": { "excalipanel": { "of": "z", "role": "\"><script>" } } },
    ]);
    let a = place("texts", &serde_json::from_value(p).unwrap());
    let t = a.link(json!({ "kind": "landscape" }));
    let r = a.visit(&t, "/model");
    assert_eq!(r.header("content-type"), Some("application/json"));
    let m = r.ok();
    assert!(!m.to_string().contains("javascript:alert(1)\"") && !m.to_string().contains("evil.example.com"));
    let o = by_name(&m, "objects", evil);
    assert_eq!(o["links"].as_array().unwrap().len(), 1);
    for d in m["diagrams"].as_array().unwrap() {
        let svg = a.visit(&t, &format!("/diagrams/{}", d["id"].as_str().unwrap())).text;
        assert!(!svg.contains("<script") && !svg.contains("javascript:") && !svg.contains("onerror") && !svg.contains("<img"));
        assert!(only_drawn(&svg), "something got out of its quotes");
    }
}

/// Whether every element is one of those that the app draws with, and all quotes are closed.
fn only_drawn(svg: &str) -> bool {
    let known = ["svg", "rect", "g", "path", "a", "mask", "clipPath", "image", "/svg", "/g", "/a", "/mask", "/clipPath"];
    svg.split('<').skip(1).all(|t| known.contains(&t.split([' ', '>', '/', '\n']).next().filter(|n| !n.is_empty()).unwrap_or(&t[..t.find('>').unwrap_or(0)])) && t.matches('"').count() % 2 == 0)
}

/// S01: whoever is signed in sees no more with a link than anybody else, and a link shows no more for it.
#[test]
fn being_signed_in_makes_no_difference() {
    let a = place("signed", &example());
    let t = a.link(json!({ "kind": "diagram", "id": id(&a.ann.open(&a.l).p.model, "Support") }));
    let plain = a.visit(&t, "/model");
    for h in [("authorization", format!("Bearer {}", a.ann.token)), ("cookie", format!("excalipanel-session={}", a.ann.token))] {
        let r = http("GET", &format!("{}/view/{t}/model", a.s.address), &[(h.0, &h.1)], None);
        assert_eq!((r.status, r.text), (200, plain.text.clone()));
    }
}

fn node() -> bool {
    let found = std::process::Command::new("node").arg("--version").output().is_ok_and(|o| o.status.success());
    if !found {
        eprintln!("There's no node here, so this wasn't tried.");
    }
    found
}

/// Runs a script with what the viewer has, and gives what it says.
fn script(name: &str, code: &str, input: &Value) -> Value {
    let dir = folder(name);
    for (f, s) in [("play.mjs", include_str!("../web/viewer/play.js")), ("filters.mjs", include_str!("../web/viewer/filters.js")), ("through.mjs", include_str!("../web/viewer/through.js")), ("run.mjs", code)] {
        std::fs::write(dir.join(f), s).unwrap();
    }
    std::fs::write(dir.join("input.json"), input.to_string()).unwrap();
    let out = std::process::Command::new("node").arg(dir.join("run.mjs")).arg(dir.join("input.json")).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    serde_json::from_slice(&out.stdout).unwrap()
}

fn dice(n: usize) -> usize {
    rand::rng().random_range(0..n.max(1))
}

fn random_steps(flows: &[Id], depth: usize) -> Vec<Step> {
    let paths = |n: usize| (0..n).map(|_| Path { id: new_id(), steps: if depth < 3 { random_steps(flows, depth + 1) } else { vec![] }, ..Default::default() }).collect::<Vec<_>>();
    (0..dice(4) + usize::from(depth == 0)).map(|_| {
        Step::new(match dice(9) {
            0 | 1 => StepKind::Alternate { paths: paths(dice(4)) },
            2 | 3 => StepKind::Parallel { paths: paths(dice(4)) },
            4 | 5 => StepKind::Subflow { flow: Some(flows[dice(flows.len())].clone()) },
            _ => StepKind::Information,
        })
    }).collect()
}

/// S01: a flow goes the same way in the browser as in the app, whatever is clicked.
#[test]
fn flows_are_told_as_in_the_app() {
    if !node() {
        return;
    }
    let mut cases = vec![];
    let mut wanted = vec![];
    for _ in 0..60 {
        let mut m = fixed().model;
        let ids: Vec<Id> = (0..3).map(|_| new_id()).collect();
        for i in &ids {
            m.flows.insert(i.clone(), Flow { id: i.clone(), name: "Any".into(), diagram: "business".into(), steps: random_steps(&ids, 0), ..Default::default() }.into());
        }
        let x = Shown::new(&m, &Scope::Landscape, false, None, false, "salt").unwrap();
        let part = |f: &str, i: &str| x.name_in(f, i);
        let name = |f: &str| x.name_for(Kind::Flow, f).unwrap();
        let mut p = Player::new(&m, &ids[0]).unwrap();
        let (mut moves, mut states) = (vec![], vec![]);
        for _ in 0..60 {
            let f = m.flows[p.flow()].clone();
            let all = flows::all(&f.steps);
            let paths: Vec<&Path> = all.iter().flat_map(|s| s.paths()).collect();
            let (what, arg, done) = match dice(10) {
                0 if !paths.is_empty() => {
                    let i = &paths[dice(paths.len())].id;
                    ("take", Some(part(&f.id, i)), p.take(&m, i))
                }
                1 => {
                    let i = &all[dice(all.len())].id;
                    ("jump", Some(part(&f.id, i)), p.jump(&m, i))
                }
                2 => ("rejoin", None, p.rejoin(&m)),
                3 | 4 => ("follow", None, p.follow(&m)),
                5 => ("comeBack", None, p.come_back(&m)),
                6 => ("previous", None, p.previous()),
                _ => ("next", None, p.next(&m)),
            };
            moves.push(json!([what, arg]));
            let f = &m.flows[p.flow()];
            let seen: Vec<bool> = flows::all(&f.steps).iter().flat_map(|s| s.paths()).map(|x| p.has_seen(&x.id)).collect();
            let chosen: Vec<Option<String>> = flows::all(&f.steps).iter().map(|s| p.chosen(&s.id).map(|c| part(&f.id, c))).collect();
            states.push(json!([done, name(p.flow()), part(p.flow(), p.at()), p.has_next(&m), p.has_previous(), p.leads_to(&m).is_ok(), p.from().map(name), p.parallel(&m).map(|s| part(p.flow(), &s.id)), seen, chosen]));
        }
        cases.push(json!({ "flows": serde_json::from_str::<Value>(&x.json).unwrap()["flows"], "first": name(&ids[0]), "moves": moves }));
        wanted.push(states);
    }
    let code = r#"
import { readFileSync } from 'node:fs';
import { Player, all, pathsOf } from './play.mjs';
const out = JSON.parse(readFileSync(process.argv[2])).map((c) => {
  const p = Player.begin(new Map(c.flows.map((f) => [f.id, f])), c.first);
  return c.moves.map(([what, arg]) => {
    const done = p[what](arg);
    const s = all(p.steps);
    return [done, p.flow, p.at, p.hasNext(), p.hasPrevious(), !!p.leadsTo().flow, p.from, p.parallel()?.id ?? null, s.flatMap(pathsOf).map((x) => p.hasSeen(x.id)), s.map((x) => p.chosen(x.id) ?? null)];
  });
});
process.stdout.write(JSON.stringify(out));
"#;
    let got = script("told", code, &json!(cases));
    for (i, (a, b)) in got.as_array().unwrap().iter().zip(&wanted).enumerate() {
        for (j, (a, b)) in a.as_array().unwrap().iter().zip(b).enumerate() {
            assert_eq!(a, b, "flow {i}, move {j}: {}", cases[i]["moves"][j]);
        }
    }
}

/// S01: filters show, dim and hide the same as in the app.
#[test]
fn filters_do_as_in_the_app() {
    if !node() {
        return;
    }
    // the second one has instances, which also have what the thing has that they're of
    let explore = Project::parse(include_str!("../../assets/architecture/templates/explore.excalipanel")).unwrap();
    for (n, m) in [fixed().model, explore.model].into_iter().enumerate() {
        filters_agree(&m, n);
    }
}

fn filters_agree(m: &Model, n: usize) {
    let x = Shown::new(m, &Scope::Landscape, false, None, false, "salt").unwrap();
    let sent: Value = serde_json::from_str(&x.json).unwrap();
    let mut all: Vec<(Facet, String)> = vec![];
    let record = |k: Kind, i: &Id| x.name_for(k, i).unwrap();
    all.extend(m.tags.keys().map(|t| (Facet::new(About::Tag, t), format!("tag:{}", record(Kind::Tag, t)))));
    all.extend(m.technologies.keys().map(|t| (Facet::new(About::Technology, t), format!("technology:{}", record(Kind::Technology, t)))));
    all.extend(m.teams.keys().map(|t| (Facet::new(About::Team, t), format!("team:{}", record(Kind::Team, t)))));
    all.extend(["live", "future", "deprecated", "removed"].map(|s| (Facet::new(About::Status, s), format!("status:{s}"))));
    let (mut cases, mut wanted) = (vec![], vec![]);
    for _ in 0..200 {
        let (mut focus, mut hide) = (vec![], vec![]);
        let mut o = Overlay::default();
        for f in &all {
            match dice(12) {
                0 | 1 => {
                    focus.push(&f.1);
                    o.focus.insert(f.0.clone());
                }
                2 => {
                    hide.push(&f.1);
                    o.hide.insert(f.0.clone());
                }
                _ => {}
            }
        }
        let own: Vec<Value> = m.diagrams.values().map(|d| {
            let seen: BTreeMap<String, &str> = o.on(m, d).into_iter().map(|(i, s)| (x.name_in(&d.id, &i), if s == Seen::Hidden { "gone" } else { "dim" })).collect();
            let mut ways: Vec<String> = o.hidden_ways(m, d).iter().map(|i| x.name_in(&d.id, i)).collect();
            ways.sort();
            json!([record(Kind::Diagram, &d.id), seen, ways])
        }).collect();
        cases.push(json!({ "focus": focus, "hide": hide, "diagrams": own.iter().map(|o| o[0].clone()).collect::<Vec<_>>() }));
        wanted.push(own);
    }
    let code = r#"
import { readFileSync } from 'node:fs';
import { seenOn } from './filters.mjs';
const { model, cases } = JSON.parse(readFileSync(process.argv[2]));
const by = (l) => new Map(l.map((r) => [r.id, r]));
const [o, c, d] = [by(model.objects), by(model.connections), by(model.diagrams)];
const out = cases.map((x) => x.diagrams.map((i) => {
  const { seen, ways } = seenOn(d.get(i), o, c, new Set(x.focus), new Set(x.hide));
  return [i, Object.fromEntries(seen), [...ways].sort()];
}));
process.stdout.write(JSON.stringify(out));
"#;
    let got = script(&format!("filters{n}"), code, &json!({ "model": sent, "cases": cases }));
    for (i, (a, b)) in got.as_array().unwrap().iter().zip(&wanted).enumerate() {
        assert_eq!(a, &json!(b), "{}", cases[i]);
    }
}

/// What a click lights up is the same as in the app, for everything on the examples and with connections that go any way.
#[test]
fn what_goes_through_something_is_as_in_the_app() {
    use excalidraw_rs::architecture::through::{Along, Far, through};
    if !node() {
        return;
    }
    let explore = Project::parse(include_str!("../../assets/architecture/templates/explore.excalipanel")).unwrap().model;
    let mut models = vec![fixed().model, explore.clone()];
    for _ in 0..4 {
        let mut m = explore.clone();
        for c in m.connections.values_mut() {
            std::sync::Arc::make_mut(c).direction = [Direction::Outgoing, Direction::Outgoing, Direction::Both, Direction::None][dice(4)];
        }
        models.push(m);
    }
    let mut lines = 0;
    for (n, m) in models.iter().enumerate() {
        let x = Shown::new(m, &Scope::Landscape, false, None, false, "salt").unwrap();
        let sent: Value = serde_json::from_str(&x.json).unwrap();
        let (mut cases, mut wanted) = (vec![], vec![]);
        for d in m.diagrams.values() {
            for part in d.placements.keys().chain(d.edges.keys()) {
                for far in [Far::All, Far::Next] {
                    let t = through(m, d, part, far);
                    let name = |i: &str| x.name_in(&d.id, i);
                    let way = |a| match a {
                        Along::Onward => "onward",
                        Along::Back => "back",
                        Along::Both => "both",
                        Along::Still => "still",
                    };
                    lines += t.edges.len();
                    cases.push(json!([x.name_for(Kind::Diagram, &d.id), name(part), far == Far::Next]));
                    wanted.push(json!([
                        t.placements.iter().map(|(i, n)| (name(i), *n)).collect::<BTreeMap<_, _>>(),
                        t.edges.iter().map(|(i, h)| (name(i), json!([h.step, way(h.along)]))).collect::<BTreeMap<_, _>>(),
                        t.turns(),
                    ]));
                }
            }
        }
        let code = r#"
import { readFileSync } from 'node:fs';
import { through, turnsOf } from './through.mjs';
const { model, cases } = JSON.parse(readFileSync(process.argv[2]));
const by = (l) => new Map(l.map((r) => [r.id, r]));
const [c, d] = [by(model.connections), by(model.diagrams)];
process.stdout.write(JSON.stringify(cases.map(([i, part, next]) => {
  const t = through(d.get(i), c, part, next);
  return [Object.fromEntries(t.placements), Object.fromEntries([...t.edges].map(([k, h]) => [k, [h.step, h.along]])), turnsOf(t)];
})));
"#;
        let got = script(&format!("through{n}"), code, &json!({ "model": sent, "cases": cases }));
        for (i, (a, b)) in got.as_array().unwrap().iter().zip(&wanted).enumerate() {
            assert_eq!(a, b, "model {n}: {}", cases[i]);
        }
    }
    assert!(lines > 1000, "{lines} is too little to say much");
}

// ---------------------------------------------------------------------- S03

/// S03: a link has what it's for, and what's written on its diagrams about things from elsewhere.
#[test]
fn each_kind_of_link_has_its_part() {
    let a = place("parts", &fixed());
    let whole = a.model(&a.link(json!({ "kind": "landscape" })));
    assert_eq!((names(&whole, "diagrams").len(), names(&whole, "flows").len(), names(&whole, "domains").len()), (4, 2, 2));
    // roots have no name, and aren't told of
    assert!(names(&whole, "objects").iter().all(|n| !n.is_empty()));

    let m = a.model(&a.link(json!({ "kind": "domain", "id": "payments" })));
    assert_eq!((m["title"].as_str(), names(&m, "objects"), names(&m, "diagrams")), (Some("Payments"), vec!["Bank".into()], vec![]));

    let m = a.model(&a.link(json!({ "kind": "domain", "id": "commerce" })));
    assert_eq!((names(&m, "domains"), names(&m, "diagrams").len()), (vec!["Commerce".to_string()], 4));
    let bank = by_name(&m, "objects", "Bank");
    assert_eq!((&bank["whole"], &bank["caption"], bank["description"].as_array().unwrap().len()), (&json!(false), &json!("Moves the money"), 0));
    assert_eq!(by_name(&m, "objects", "Shop")["whole"], true);

    let m = a.model(&a.link(json!({ "kind": "object", "id": "api" })));
    assert_eq!((m["title"].as_str(), names(&m, "diagrams")), (Some("Orders API"), vec!["Orders API".to_string()]));
    assert_eq!(names(&m, "objects"), ["Bank", "Order validator", "Orders API", "Payment client", "Web shop"]);
    assert_eq!((names(&m, "connections"), names(&m, "flows")), (vec!["Charges the card".to_string(), "Then".into()], vec![]));
    assert!(!m.to_string().contains("\"Shop\"") && !m.to_string().contains("Checkout"), "what it's in isn't told");

    let m = a.model(&a.link(json!({ "kind": "diagram", "id": "business" })));
    assert_eq!((names(&m, "diagrams"), names(&m, "objects")), (vec!["Business".to_string()], vec!["Bank".to_string(), "Mail service".into(), "Shop".into(), "Shopper".into()]));
    assert_eq!((names(&m, "flows"), names(&m, "domains")), (vec!["Pay".to_string()], vec![]));

    let m = a.model(&a.link(json!({ "kind": "flow", "id": "flow-order" })));
    assert_eq!((names(&m, "flows"), names(&m, "diagrams")), (vec!["Place an order".to_string()], vec!["Inside the shop".to_string()]));
    assert_eq!(m["start"]["flow"], by_name(&m, "flows", "Place an order")["id"]);
}

/// S03: with only a diagram, nothing beside it can be got at: no other id, no way in, no flow it leads to, and nothing is found.
#[test]
fn a_diagram_by_itself_leads_nowhere() {
    let a = place("alone", &fixed());
    let t = a.link(json!({ "kind": "diagram", "id": "business" }));
    let whole = a.link(json!({ "kind": "landscape" }));
    let (m, all) = (a.model(&t), a.model(&whole));
    let d = |m: &Value, n: &str| by_name(m, "diagrams", n)["id"].as_str().unwrap().to_string();
    assert_eq!(a.visit(&t, &format!("/diagrams/{}", d(&m, "Business"))).status, 200);
    // neither the real ids, nor those that another link has
    let odd = ["inside".to_string(), "business".into(), d(&all, "Inside the shop"), d(&all, "Business"), "..%2F..%2Fapi".into(), "%00".into(), "x".repeat(5000)];
    for i in &odd {
        let r = a.visit(&t, &format!("/diagrams/{i}"));
        assert_eq!((r.status, &r.json["error"]), (404, &json!("not-found")));
    }
    // the shop has a diagram inside, but this link doesn't say so
    let into = |m: &Value| by_name(m, "diagrams", "Business")["placements"].as_array().unwrap().iter().filter(|p| p.get("into").is_some()).count();
    assert_eq!((into(&m), into(&all)), (0, 1));
    let last = |m: &Value| by_name(m, "flows", "Pay")["steps"].as_array().unwrap().last().unwrap().clone();
    assert_eq!((&last(&m)["kind"], last(&m).get("flow"), &last(&m)["trouble"]), (&json!("subflow"), None, &json!("elsewhere")));
    assert_eq!(last(&all)["flow"], by_name(&all, "flows", "Place an order")["id"]);
    // another flow that's gone looks just the same
    a.ann.open(&a.l).does(vec![Command::Delete { kind: Kind::Flow, id: "flow-order".into() }]).ok();
    assert_eq!(a.model(&t), m);
    for w in ["Place an order", "Web shop", "Orders API", "Orders DB", "Support", "Commerce", "Checkout", "basket"] {
        assert!(!m.to_string().contains(w), "{w}");
    }
    // a connection between two of its objects that somebody left off the diagram
    let c = Connection { id: "quiet".into(), name: "Quietly pays".into(), from: "bank".into(), to: "mail".into(), ..Default::default() };
    a.ann.open(&a.l).does(vec![Command::Put { record: Record::Connection(c.into()) }]).ok();
    assert!(!a.visit(&t, "/model").text.contains("Quietly") && a.visit(&whole, "/model").text.contains("Quietly"));
}

/// S03: with `inside`, a diagram also leads into what's on it, and a flow to those it leads to. That's never by itself.
#[test]
fn going_into_things_has_to_be_wanted() {
    let a = place("inside", &fixed());
    let make = |v: Value| a.model(&token(&a.make(v)));
    let m = make(json!({ "what": { "kind": "diagram", "id": "business" }, "inside": true }));
    assert_eq!(names(&m, "diagrams"), ["Business", "Inside the shop", "Orders API"]);
    assert_eq!(names(&m, "flows"), ["Pay", "Place an order"]);
    assert!(!m.to_string().contains("Support"));
    let m = make(json!({ "what": { "kind": "flow", "id": "flow-pay" } }));
    assert_eq!((names(&m, "flows"), names(&m, "diagrams").len()), (vec!["Pay".to_string()], 1));
    let m = make(json!({ "what": { "kind": "flow", "id": "flow-pay" }, "inside": true }));
    assert_eq!((names(&m, "flows"), names(&m, "diagrams")), (vec!["Pay".to_string(), "Place an order".into()], vec!["Business".to_string(), "Inside the shop".into()]));
}

/// S03: an address can begin with a flow at a step, something selected, filters and a camera, in the words of this link only.
#[test]
fn an_address_begins_where_its_meant_to() {
    let a = place("begins", &fixed());
    let v = a.make(json!({ "what": { "kind": "landscape" }, "view": {
        "flow": "flow-order", "step": "o6", "select": "api", "camera": [420.5, 300, 1.25], "focus": [{ "about": "tag", "value": "t-critical" }, { "about": "status", "value": "live" }],
        "hide": [{ "about": "team", "value": "team-payments" }], "dark": true
    } }));
    let address = v["address"].as_str().unwrap();
    let m = a.model(&token(&v));
    let parts: BTreeMap<&str, &str> = address.split_once('#').unwrap().1.split('&').map(|p| p.split_once('=').unwrap()).collect();
    let f = by_name(&m, "flows", "Place an order");
    assert_eq!((parts["f"], parts["d"], parts["s"]), (f["id"].as_str().unwrap(), f["diagram"].as_str().unwrap(), by_name(&m, "objects", "Orders API")["id"].as_str().unwrap()));
    assert_eq!(parts["t"], f["steps"][3]["paths"][0]["steps"][1]["id"].as_str().unwrap());
    assert_eq!((parts["v"], parts["c"]), ("420.5,300,1.25", "dark"));
    assert_eq!(parts["focus"], format!("tag:{},status:live", by_name(&m, "tags", "Critical")["id"].as_str().unwrap()));
    assert_eq!(parts["hide"], format!("team:{}", by_name(&m, "teams", "Payments")["id"].as_str().unwrap()));
    for w in ["flow-order", "t-critical", "team-payments"] {
        assert!(!address.split_once('#').unwrap().1.contains(w), "{w}");
    }
    // for a link that's there already, only what comes after the `#`
    let id = v["link"]["id"].as_str().unwrap();
    let r = a.ann.send("POST", &format!("/landscapes/{}/links/{id}/view", a.l), Some(json!({ "diagram": "support" }))).ok();
    assert_eq!(r["fragment"], format!("d={}", by_name(&m, "diagrams", "Support")["id"].as_str().unwrap()));
    // what a link doesn't show can't be in its address
    let only = json!({ "kind": "diagram", "id": "business" });
    for v in [json!({ "diagram": "inside" }), json!({ "select": "api" }), json!({ "flow": "flow-order" }), json!({ "flow": "flow-pay", "step": "o1" }), json!({ "focus": [{ "about": "tag", "value": "t-single" }] }), json!({ "camera": [0, 0, 0] })] {
        let r = a.ann.send("POST", &format!("/landscapes/{}/links", a.l), Some(json!({ "what": only, "view": v })));
        assert_eq!(r.status, 400, "{v}");
    }
}

/// S03: once what a link is for is deleted, it says so.
#[test]
fn a_part_that_is_deleted_is_gone() {
    let a = place("deleted", &fixed());
    let t = a.link(json!({ "kind": "diagram", "id": "support" }));
    let e = a.s.watch(&t, None);
    e.wait("ready");
    a.ann.open(&a.l).does(vec![Command::Delete { kind: Kind::Diagram, id: "support".into() }]).ok();
    e.wait("closed");
    let r = a.visit(&t, "/model");
    assert_eq!((r.status, &r.json["error"]), (410, &json!("gone")));
}

// ---------------------------------------------------------------------- S08

/// Each is somewhere that no link may tell of. They all begin alike, so that one that was forgotten here is found too.
const MARK: &str = "zyxwvuts";

fn png(note: &str) -> Vec<u8> {
    let mut p = tiny_skia::Pixmap::new(40, 20).unwrap();
    p.fill(tiny_skia::Color::from_rgba8(200, 30, 90, 255));
    let whole = p.encode_png().unwrap();
    let part = |name: &[u8; 4], data: &[u8]| {
        let mut out = (data.len() as u32).to_be_bytes().to_vec();
        out.extend(name);
        out.extend(data);
        let mut c = flate2::Crc::new();
        c.update(&out[4..]);
        out.extend(c.sum().to_be_bytes());
        out
    };
    // after the first part, which is always 25 long
    let mut out = whole[..33].to_vec();
    out.extend(part(b"tEXt", format!("Comment\0{note} text").as_bytes()));
    out.extend(part(b"iTXt", format!("XML:com.adobe.xmp\0\0\0\0\0{note} xmp").as_bytes()));
    out.extend(&whole[33..]);
    out.extend(format!("{note} behind the end").as_bytes());
    out
}

fn image(id: &str, mime: &str, bytes: &[u8]) -> Value {
    let f = FileData::from_bytes(mime, bytes);
    json!({ "mimeType": mime, "id": id, "dataURL": f.data_url, "created": 1, "name": format!("{MARK}-file-name.png") })
}

/// Puts a field that this version doesn't know into everything there is.
fn unknown_fields(v: &mut Value) {
    match v {
        Value::Object(o) => {
            o.values_mut().for_each(unknown_fields);
            let record = ["id", "name", "title", "url", "object", "connection"].iter().any(|k| o.get(*k).is_some_and(Value::is_string));
            if record {
                o.insert("internal".into(), json!(format!("{MARK}-unknown")));
            }
        }
        Value::Array(l) => l.iter_mut().for_each(unknown_fields),
        _ => {}
    }
}

/// What both landscapes have: images, and an object that's on no diagram. The ids are words, as some that were imported are.
fn base() -> Value {
    let mut v: Value = serde_json::from_str(&fixed().to_file()).unwrap();
    let m = &mut v["model"];
    m["technologies"]["tech-own"] = json!({ "id": "tech-own", "name": "Our own", "icon": "file-icon", "custom": true });
    m["objects"]["mail"]["technologies"] = json!(["tech-own"]);
    let image = |id: &str, file: &str, x: f64, crop: Value| json!({ "id": id, "type": "image", "x": x, "y": 700, "width": 100, "height": 50, "fileId": file, "status": "saved", "scale": [1, 1], "crop": crop });
    m["diagrams"]["business"]["drawing"].as_array_mut().unwrap().extend([
        image("png", "file-png", 0.0, Value::Null),
        image("cut", "file-png", 150.0, json!({ "x": 10, "y": 5, "width": 10, "height": 5, "naturalWidth": 40, "naturalHeight": 20 })),
        image("vector", "file-svg", 300.0, Value::Null),
        json!({ "id": "words", "type": "text", "x": 0, "y": 800, "width": 100, "height": 25, "text": "Seen by all", "originalText": "Seen by all", "fontSize": 20, "fontFamily": 5 }),
    ]);
    let mut add = |id: &str, mime: &str, b: &[u8]| v["files"][id] = json!({ "mimeType": mime, "id": id, "dataURL": FileData::from_bytes(mime, b).data_url, "created": 1 });
    let bare = clean(&FileData::from_bytes("image/png", &png("x")), None).unwrap().0.bytes().unwrap();
    add("file-png", "image/png", &bare);
    add("file-icon", "image/png", &bare);
    add("file-svg", "image/svg+xml", b"<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"50\"><rect width=\"60\" height=\"30\" fill=\"green\"/></svg>");
    v
}

/// The same with a secret in every place that no link shows, without a trace where it's shown.
fn with_secrets() -> Value {
    let mut v = base();
    let s = |w: &str| json!(format!("{MARK}-{w}"));
    let f = |id: &str, mime: &str, b: &[u8]| image(id, mime, b);
    v["files"]["file-png"] = f("file-png", "image/png", &png(&format!("{MARK}-in-png")));
    v["files"]["file-icon"] = f("file-icon", "image/png", &png(&format!("{MARK}-in-icon")));
    let svg = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"50\"><!-- {MARK}-comment --><title>{MARK}-title</title><metadata>{MARK}-metadata</metadata><rect id=\"{MARK}-layer\" width=\"60\" height=\"30\" fill=\"green\"/></svg>");
    v["files"]["file-svg"] = f("file-svg", "image/svg+xml", svg.as_bytes());
    v["files"]["file-other"] = f("file-other", "image/png", &png(&format!("{MARK}-unused")));
    let m = &mut v["model"];
    for (k, l) in [("objects", "handles"), ("connections", "handles"), ("domains", "handles")] {
        for r in m[k].as_object_mut().unwrap().values_mut() {
            r[l] = json!([s("handle"), "/home/zyxwvuts-somebody/code"]);
            if k != "domains" {
                r["externalId"] = s("external");
            }
        }
    }
    let links = json!([
        { "id": "a", "name": s("file"), "url": format!("file:///home/{MARK}-ann/plan.md") },
        { "id": "b", "name": s("path"), "url": format!("C:\\Users\\{MARK}-ann\\plan.docx") },
        { "id": "c", "name": s("token"), "url": format!("https://example.com/a?token={MARK}") },
        { "id": "d", "name": s("mail"), "url": format!("mailto:{MARK}@example.com") },
        { "id": "e", "name": s("user"), "url": format!("https://ann:{MARK}@example.com/") },
    ]);
    let mut own = m["objects"]["shop"].get("links").and_then(|l| l.as_array().cloned()).unwrap_or_default();
    own.extend(links.as_array().unwrap().clone());
    m["objects"]["shop"]["links"] = json!(own);
    m["connections"]["pays"]["links"] = links;
    for r in ["r-commerce", "r-payments"] {
        m["objects"][r]["name"] = s("root");
        m["objects"][r]["description"] = s("root-description");
    }
    for t in m["technologies"].as_object_mut().unwrap().values_mut() {
        (t["description"], t["url"]) = (s("technology"), json!(format!("https://{MARK}.example.com")));
    }
    for t in m["teams"].as_object_mut().unwrap().values_mut() {
        t["description"] = s("team");
    }
    m["teams"]["unused"] = json!({ "id": "unused", "name": s("unused-team") });
    m["tags"]["unused-tag"] = json!({ "id": "unused-tag", "name": s("unused-tag"), "group": "g-risk" });
    m["tagGroups"]["unused-group"] = json!({ "id": "unused-group", "name": s("unused-group") });
    m["technologies"]["unused-technology"] = json!({ "id": "unused-technology", "name": s("unused-technology") });
    m["decisions"] = json!({ "adr": { "id": "adr", "number": 1, "title": s("decision"), "status": "accepted", "summary": s("summary"), "context": s("context"), "decision": s("decided"), "notes": s("notes"), "author": s("author"), "objects": ["shop"], "transitions": [{ "status": "accepted", "author": s("author"), "time": 5 }] } });
    // what a closed frame had in it
    m["diagrams"]["business"]["placements"]["business-shop"]["inside"] = json!({ "width": 300.0, "height": 200.0, "placements": { "zyxwvuts-closed": { "id": "zyxwvuts-closed", "object": "api", "x": 0.0, "y": 0.0, "width": 10.0, "height": 10.0 } } });
    let hidden = |id: &str, more: Value| {
        let mut e = json!({ "id": id, "type": "text", "x": 0, "y": 0, "width": 100, "height": 25, "text": s("drawn"), "originalText": s("drawn"), "fontSize": 20, "fontFamily": 5 });
        e.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        e
    };
    m["diagrams"]["business"]["under"] = json!([hidden("zyxwvuts-deleted", json!({ "isDeleted": true })), hidden("zyxwvuts-clear", json!({ "opacity": 0 }))]);
    for e in m["diagrams"]["business"]["drawing"].as_array_mut().unwrap() {
        (e["customData"], e["link"]) = (json!({ "note": s("custom"), "excalipanel": { "of": "shop", "role": s("role") } }), json!(format!("/home/{MARK}/secret.txt")));
    }
    unknown_fields(&mut v);
    let (mut old, mut drawn) = (v["model"].clone(), v["model"].clone());
    old["objects"]["shop"]["name"] = s("old-name");
    drawn["objects"]["shop"]["name"] = s("draft-name");
    drawn["objects"]["zyxwvuts-new"] = json!({ "id": "zyxwvuts-new", "name": s("draft-only"), "kind": "system", "parent": "r-commerce", "domain": "commerce" });
    v["versions"] = json!([{ "id": "v1", "name": s("version"), "notes": s("version-notes"), "author": s("author"), "time": 7, "revision": 1, "model": old }]);
    v["drafts"] = json!([{ "id": "d1", "name": s("proposal"), "description": s("proposal-description"), "author": s("author"), "contributors": [s("contributor")], "baseRevision": 0, "base": v["model"], "revision": 1, "model": drawn }]);
    v["journal"] = json!([{ "id": "j", "time": 1, "author": s("author"), "revision": 1, "op": "edit", "subject": { "kind": "object", "id": "shop", "name": s("journal") }, "detail": s("detail"), "changes": [{ "subject": { "kind": "object", "id": "shop", "name": s("journal") }, "field": "name", "before": s("before"), "after": "Shop" }] }]);
    v
}

fn scopes() -> Vec<(Scope, bool)> {
    let s = |s: &str| s.to_string();
    vec![
        (Scope::Landscape, false),
        (Scope::Domain(s("commerce")), false),
        (Scope::Domain(s("payments")), false),
        (Scope::Object(s("shop")), false),
        (Scope::Object(s("api")), false),
        (Scope::Diagram(s("business")), false),
        (Scope::Diagram(s("business")), true),
        (Scope::Diagram(s("inside")), false),
        (Scope::Flow(s("flow-pay")), false),
        (Scope::Flow(s("flow-pay")), true),
        (Scope::Flow(s("flow-order")), false),
    ]
}

/// S08: with a secret in every other place, a link sends the very same as without any: each text, and each line of each picture.
#[test]
fn secrets_make_no_difference() {
    let read = |v: Value| Project::parse(&v.to_string()).unwrap();
    let (plain, secret) = (read(base()), read(with_secrets()));
    assert!(secret.model.problems().is_empty(), "{:?}", secret.model.problems());
    for (what, inside) in scopes() {
        let [a, b] = [&plain, &secret].map(|p| Shown::new(&p.model, &what, inside, None, false, "the same").unwrap());
        assert!(!b.json.contains(MARK), "{what:?}");
        assert_eq!(a.json, b.json, "{what:?}");
        assert_eq!(a.about, b.about);
        let sent: Value = serde_json::from_str(&a.json).unwrap();
        for d in sent["diagrams"].as_array().unwrap() {
            for dark in [false, true] {
                let [x, y] = [(&a, &plain), (&b, &secret)].map(|(s, p)| s.picture(d["id"].as_str().unwrap(), dark, &|i| Ok(p.files.get(i).map(|f| (**f).clone()))).unwrap());
                assert!(x == y && !y.contains(MARK), "{what:?}: {}", d["name"]);
            }
        }
        // what's held together without a name doesn't have one
        let bones: Vec<&str> = b.model().objects.values().filter(|o| o.kind == ObjectKind::Root).map(|o| o.name.as_str()).collect();
        assert!(bones.iter().all(|n| n.is_empty()));
    }
}

/// Every answer that anybody gets with a link: the pages, what they load, and all there is to ask for.
fn everything(a: &Place, t: &str, headers: &[(&str, &str)], more: &[String]) -> Vec<(String, Answer)> {
    let get = |p: &str| (p.to_string(), http("GET", &format!("{}{p}", a.s.address), headers, None));
    let mut out = vec![get(&format!("/view/{t}")), get(&format!("/embed/{t}")), get(&format!("/view/{t}/about")), get(&format!("/view/{t}/model"))];
    let mut ids: Vec<String> = more.to_vec();
    ids.extend(out[3].1.json["diagrams"].as_array().into_iter().flatten().map(|d| d["id"].as_str().unwrap().to_string()));
    for i in ids {
        out.extend([get(&format!("/view/{t}/diagrams/{i}")), get(&format!("/view/{t}/diagrams/{i}?dark"))]);
    }
    for p in ["model/", "images/file-png", "images/file-other", "project", "export", "search?q=zyxwvuts", "links", "comments", "threads", "people", "inbox", "presence", "file", "diagrams", "password", "journal"] {
        out.push(get(&format!("/view/{t}/{p}")));
    }
    for (m, b) in [("POST", "{}"), ("PUT", "{}"), ("DELETE", "{}"), ("POST", "{\"password\":\"zyxwvuts\"}")] {
        for p in ["", "/model", "/password", "/events"] {
            out.push((format!("{m} {p}"), http(m, &format!("{}/view/{t}{p}", a.s.address), headers, Some(("application/json", if b.contains("zyxwvuts") { "{\"password\":\"guess it\"}".as_bytes() } else { b.as_bytes() })))));
        }
    }
    out
}

fn nothing_private(what: &str, all: &[(String, Answer)], words: &[&str]) {
    for (p, r) in all {
        let headers = format!("{:?}", r.headers);
        for w in words {
            let found = r.text.find(w).map(|i| r.text[i.saturating_sub(60)..(i + 60).min(r.text.len())].to_string());
            assert!(found.is_none() && !headers.contains(w), "{what}: {p} tells {w}: {found:?}");
        }
    }
}

/// S08: a landscape with secrets in every place, and each kind of link to it, over HTTP. Every address is asked for and looked through
/// for them: fresh, signed in, with ids of another landscape, while others work on it, and after it's over.
#[test]
fn nothing_private_gets_out() {
    let s = Server::start("private");
    let ann = {
        let p = Person { subject: "x".into(), email: format!("{MARK}-mail@example.com"), verified: true, name: format!("{MARK}-ann") };
        let id = s.s.known_user("test", &p.subject, &p.email, Some(&p.name)).unwrap();
        User { token: s.s.add_session(&id, &format!("{MARK}-device")).unwrap(), id, address: s.address.clone() }
    };
    let o = ann.organization(&format!("{MARK}-organization"));
    ann.send("PATCH", &format!("/organizations/{o}"), Some(json!({ "settings": { "links": true } }))).ok();
    let l = ann.publish(&o, &Project::parse(&with_secrets().to_string()).unwrap());
    let mut other = with_secrets();
    other["model"]["landscape"]["name"] = json!(format!("{MARK}-other-landscape"));
    let a = Place { s, ann, o: o.clone(), l };
    let b = a.ann.publish(&o, &Project::parse(&other.to_string()).unwrap());
    let theirs = a.ann.send("POST", &format!("/landscapes/{b}/links"), Some(json!({ "what": { "kind": "landscape" } }))).ok();
    let theirs = token(&theirs);
    // texts that are shown, with parts that aren't for others
    let c = a.ann.open(&a.l);
    let long = format!("Ask {MARK}@example.com, see /home/{MARK}/notes.md and [this](file:///home/{MARK}/x.md) or https://example.com/?key={MARK} and ghp_{MARK}0123456789012345678901234567890123");
    let cs = |k: Kind, i: &str, v: Value| patch(k, i, v);
    c.does(vec![
        cs(Kind::Object, "shop", json!({ "description": long, "caption": format!("By {MARK}@example.com") })),
        cs(Kind::Connection, "pays", json!({ "description": long })),
        cs(Kind::Diagram, "business", json!({ "description": long })),
        cs(Kind::Landscape, "landscape", json!({ "description": long })),
        cs(Kind::Domain, "commerce", json!({ "description": long })),
        cs(Kind::Flow, "flow-pay", json!({ "description": long })),
    ]).ok();
    let mut steps = serde_json::to_value(&a.ann.open(&a.l).p.model.flows["flow-pay"].steps).unwrap();
    (steps[0]["title"], steps[0]["detail"]) = (json!(format!("Ask {MARK}@example.com")), json!(long));
    a.ann.open(&a.l).does(vec![cs(Kind::Flow, "flow-pay", json!({ "steps": steps }))]).ok();
    // a version and a proposal that are shared, next to those that aren't
    a.ann.open(&a.l).ask(Deed::KeepVersion { id: None, name: "Shared version".into(), notes: format!("{MARK}-notes") }).ok();
    a.ann.open(&a.l).ask(Deed::NewDraft { id: None, name: "Shared proposal".into(), description: format!("{MARK}-about") }).ok();
    let p = a.ann.open(&a.l).p;
    let (v, d) = (p.versions.iter().find(|v| v.name == "Shared version").unwrap().id.clone(), p.drafts.iter().find(|d| d.name == "Shared proposal").unwrap().id.clone());

    // what people said, on an object that all of these links show
    let said = |text: &str| {
        let v = json!({ "id": excalidraw_rs::model::new_id(), "category": "inaccuracy", "text": format!("{MARK}-{text}"), "anchor": { "diagram": "business", "object": "shop", "x": 0.5, "y": 0.5 } });
        a.ann.send("POST", &format!("/landscapes/{}/threads", a.l), Some(v)).ok()["id"].as_str().unwrap().to_string()
    };
    let thread = said("before");

    let real: Vec<String> = ["business", "inside", "file-png", "v1", "d1"].map(String::from).into_iter().chain([a.l.clone(), b.clone(), v.clone(), d.clone()]).collect();
    let foreign: Vec<String> = a.visit(&theirs, "/model").json["diagrams"].as_array().unwrap().iter().map(|d| d["id"].as_str().unwrap().to_string()).collect();
    let more: Vec<String> = real.iter().chain(&foreign).cloned().collect();
    let session = format!("excalipanel-session={}", a.ann.token);
    let mut kinds: Vec<Value> = scopes().into_iter().map(|(w, i)| json!({ "what": w, "inside": i })).collect();
    kinds.push(json!({ "what": { "kind": "landscape" }, "source": { "kind": "version", "id": v } }));
    kinds.push(json!({ "what": { "kind": "landscape" }, "source": { "kind": "draft", "id": d } }));
    kinds.push(json!({ "what": { "kind": "landscape" }, "hosts": ["https://wiki.example.com"], "name": format!("{MARK}-link-name"), "ends": START + DAY }));
    // the ids of records can have words too, so they're looked for as well
    let mut words = vec![MARK, "business-shop", "flow-pay", "t-cards", "r-commerce", "file-png", "tech-own", a.l.as_str(), a.o.as_str(), a.ann.id.as_str(), "ghp_"];
    words.extend([v.as_str(), d.as_str(), thread.as_str()]);
    let mut links = vec![];
    for k in kinds {
        let made = a.make(k.clone());
        let t = token(&made);
        let e = a.s.watch(&t, None);
        assert_eq!(e.next().0, "ready");
        for headers in [&[][..], &[("cookie", session.as_str())], &[("authorization", "Bearer x"), ("x-excalipanel-link", "x")]] {
            let all = everything(&a, &t, headers, &more);
            assert_eq!(all[3].1.status, 200);
            nothing_private(&k.to_string(), &all, &words);
            // of all these ids, only its own are of use
            let fine = all.iter().filter(|(p, r)| p.contains("/diagrams/") && r.status == 200).count();
            assert_eq!(fine, 2 * all[3].1.json["diagrams"].as_array().unwrap().len(), "{k}");
        }
        links.push((k, t, e, made["link"]["id"].as_str().unwrap().to_string()));
    }
    // others work on it meanwhile
    let c = a.ann.open(&a.l);
    c.does(vec![cs(Kind::Object, "shop", json!({ "externalId": format!("{MARK}-new"), "name": "Corner shop" }))]).ok();
    let new = said("meanwhile");
    let path = format!("/landscapes/{}/threads/{new}", a.l);
    a.ann.send("POST", &format!("{path}/messages"), Some(json!({ "id": excalidraw_rs::model::new_id(), "text": format!("{MARK}-answer") }))).ok();
    a.ann.send("PATCH", &path, Some(json!({ "resolved": true }))).ok();
    assert_eq!(a.ann.send("POST", &format!("/landscapes/{}/presence", a.l), Some(json!({ "at": "window", "diagram": "business", "point": [1.0, 2.0] }))).status, 204);
    // where somebody is, what's said and who's told of it are for members only
    for (n, only) in [("presence", None), ("thread", None), ("notice", None), ("notice", Some(a.ann.id.clone())), ("comment", None), ("anything", None)] {
        a.s.s.hub.tell(&a.l, n, json!({ "name": format!("{MARK}-ann"), "text": format!("{MARK}-comment"), "at": [1, 2] }), only);
    }
    a.ann.open(&a.l).ask(Deed::KeepVersion { id: None, name: format!("{MARK}-kept"), notes: String::new() }).ok();
    for (k, _, e, _) in &links {
        while let Ok((n, v)) = e.get.recv_timeout(std::time::Duration::from_millis(300)) {
            assert!(["ready", "changed"].contains(&n.as_str()), "{k}: {n}");
            assert!(!v.to_string().contains(MARK) && v.as_object().unwrap().len() == 1);
        }
    }
    // and once it's over nothing is left of any of it, with whatever somebody still has
    let mut others = words.clone();
    others.extend(["Checkout", "shop", "Shop", "Bank", "Commerce", "Shared"]);
    for (k, t, e, id) in links {
        let diagrams: Vec<String> = a.visit(&t, "/model").json["diagrams"].as_array().unwrap().iter().map(|d| d["id"].as_str().unwrap().to_string()).chain(more.clone()).collect();
        assert_eq!(a.ann.send("DELETE", &format!("/landscapes/{}/links/{id}", a.l), None).status, 204);
        assert_eq!(e.next().0, "closed", "{k}");
        let all = everything(&a, &t, &[("cookie", &session)], &diagrams);
        assert!(all.iter().filter(|(p, _)| p.starts_with("/view/") && (p.contains("/diagrams/") || p.ends_with("/model") || p.ends_with("/about"))).all(|(_, r)| r.status == 404));
        nothing_private(&k.to_string(), &all, &others);
    }
    assert_eq!(a.visit(&theirs, "/model").status, 200, "that of the other landscape has nothing to do with it");
}

/// S08: a link with a password gives away nothing before it, by any way.
#[test]
fn nothing_gets_out_before_a_password() {
    let a = place("locked", &Project::parse(&with_secrets().to_string()).unwrap());
    let open = a.model(&a.link(json!({ "kind": "landscape" })));
    let ids: Vec<String> = open["diagrams"].as_array().unwrap().iter().map(|d| d["id"].as_str().unwrap().to_string()).chain(["business".to_string()]).collect();
    let t = token(&a.make(json!({ "what": { "kind": "landscape" }, "password": "correct horse", "hosts": ["https://wiki.example.com"] })));
    let session = format!("excalipanel-session={}", a.ann.token);
    let words = [MARK, "Checkout", "Shop", "Commerce", "Acme", "Business", "horse"];
    for headers in [&[][..], &[("cookie", session.as_str())], &[("x-excalipanel-link", "guess")]] {
        let all = everything(&a, &t, headers, &ids);
        nothing_private("before the password", &all, &words);
        assert!(all.iter().all(|(p, r)| r.status != 200 || p == &format!("/view/{t}") || p == &format!("/embed/{t}")));
    }
    assert_eq!(a.s.watch(&t, None).status, 401);
}

/// S08: images have nothing in them but what's seen, and one that's cropped only that part.
#[test]
fn images_are_only_what_is_seen() {
    let has = |f: &FileData, w: &str| f.bytes().unwrap().windows(w.len()).any(|x| x == w.as_bytes());
    let f = FileData::from_bytes("image/png", &png("secret"));
    assert!(has(&f, "secret"));
    let (c, crop) = clean(&f, None).unwrap();
    assert!(!has(&c, "secret") && crop.is_none());
    let decoded = |f: &FileData| excalidraw_rs::raster::decode(&f.bytes().unwrap()).unwrap();
    assert!(decoded(&c).data() == decoded(&f).data(), "it looks the same");
    // half red, half blue, and only the blue one is shown
    let mut p = tiny_skia::Pixmap::new(100, 50).unwrap();
    p.fill(tiny_skia::Color::from_rgba8(0, 0, 255, 255));
    p.fill_rect(tiny_skia::Rect::from_xywh(0.0, 0.0, 50.0, 50.0).unwrap(), &tiny_skia::Paint { shader: tiny_skia::Shader::SolidColor(tiny_skia::Color::from_rgba8(255, 0, 0, 255)), ..Default::default() }, tiny_skia::Transform::identity(), None);
    let f = FileData::from_bytes("image/png", &p.encode_png().unwrap());
    let (c, crop) = clean(&f, Some(&Crop { x: 120.0, y: 20.0, width: 60.0, height: 40.0, natural_width: 200.0, natural_height: 100.0 })).unwrap();
    let (d, crop) = (decoded(&c), crop.unwrap());
    assert_eq!((d.width(), d.height(), crop.x, crop.y, crop.natural_width), (30, 20, 0.0, 0.0, 60.0));
    assert!(d.pixels().iter().all(|p| (p.red(), p.blue()) == (0, 255)));
    // a JPEG with notes in all the places for them
    let img = {
        let mut b = vec![];
        let j = jpeg();
        b.extend(&j[..2]);
        for (k, t) in [(0xe1u8, "Exif\0\0secret"), (0xed, "Photoshop secret"), (0xfe, "secret")] {
            b.extend([0xff, k]);
            b.extend((t.len() as u16 + 2).to_be_bytes());
            b.extend(t.as_bytes());
        }
        b.extend(&j[2..]);
        b.extend(b"secret behind the end");
        FileData::from_bytes("image/jpeg", &b)
    };
    let (c, _) = clean(&img, None).unwrap();
    assert!(!has(&c, "secret") && decoded(&c).data() == decoded(&img).data());
    // whatever can't be read isn't passed on
    assert!(clean(&FileData::from_bytes("image/png", b"secret"), None).is_none() && clean(&FileData::from_bytes("image/svg+xml", b"<svg secret"), None).is_none());
}

fn jpeg() -> Vec<u8> {
    include_bytes!("data/small.jpg").to_vec()
}

/// S08: names that a link has for records are its own, and the same each time.
#[test]
fn ids_are_of_one_link_only() {
    let m = fixed().model;
    let of = |salt: &str| Shown::new(&m, &Scope::Landscape, false, Some(Label::Proposal { name: "x".into() }), false, salt).unwrap();
    let (a, b, c) = (of("a"), of("a"), of("b"));
    assert_eq!((a.json.as_str(), &a.print), (b.json.as_str(), &b.print));
    assert_ne!(a.print, c.print);
    assert_ne!(a.name_for(Kind::Diagram, "business"), c.name_for(Kind::Diagram, "business"));
    let v: Value = serde_json::from_str(&a.json).unwrap();
    let mut keys = Map::new();
    fn walk(v: &Value, out: &mut Map<String, Value>) {
        match v {
            Value::Object(o) => o.iter().for_each(|(k, v)| {
                out.insert(k.clone(), Value::Null);
                walk(v, out);
            }),
            Value::Array(l) => l.iter().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    let marks = v["flows"][0]["steps"][0]["edges"].as_object().unwrap().keys().cloned().collect::<Vec<_>>();
    walk(&v, &mut keys);
    // all fields that are sent. Whoever adds one has to add it here, and think about who sees it
    let known = "about along alternate block blocks caption code color connection connections description detail diagram diagrams direction domain domains edges embeds emphasis first flow flows frame from fromName group groups height id inside into items kind label level link links marks name number object objects parent paths placements print response start status steps strong struck tags teams technologies text title to toName trouble url via viaName what who whole width word x y";
    let known: Vec<&str> = known.split(' ').collect();
    for k in keys.keys().filter(|k| k.len() != 16 && !marks.contains(k)) {
        assert!(known.contains(&k.as_str()), "{k} is new");
    }
}

/// How long it takes with a large landscape: `cargo test --release -p excalipanel-service --test viewer -- --ignored --nocapture`.
#[test]
#[ignore = "only measures"]
fn how_long_it_takes() {
    for n in [1000, 10_000] {
        let p = scale::project(n);
        let t = std::time::Instant::now();
        let x = Shown::new(&p.model, &Scope::Landscape, false, None, false, "salt").unwrap();
        let made = t.elapsed();
        let v: Value = serde_json::from_str(&x.json).unwrap();
        let d = v["diagrams"].as_array().unwrap().iter().max_by_key(|d| d["placements"].as_array().unwrap().len()).unwrap();
        let t = std::time::Instant::now();
        let svg = x.picture(d["id"].as_str().unwrap(), false, &|_| Ok(None)).unwrap();
        println!("{} objects, {} diagrams: {made:?} for {} kB of JSON, {:?} for a diagram with {} objects, {} kB", p.model.objects.len(), p.model.diagrams.len(), x.json.len() / 1024, t.elapsed(), d["placements"].as_array().unwrap().len(), svg.len() / 1024);
    }
}
