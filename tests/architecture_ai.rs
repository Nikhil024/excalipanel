//! What an AI service is asked about models, and what comes of its answers. The service is a small one within the test.

mod support;
use excalidraw_rs::ai::Service;
use excalidraw_rs::architecture::context::*;
use excalidraw_rs::architecture::proposal::{Seen, What, Why, read_picture};
use excalidraw_rs::architecture_ui::{Purpose, example};
use egui_kittest::kittest::NodeT;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Read, Write};
use std::sync::Mutex;
use support::*;

/// A service on this computer that gives one answer after the other, and keeps what it was asked.
struct Mock {
    address: String,
    asked: Arc<Mutex<Vec<(String, Value)>>>,
}

impl Mock {
    fn new(answers: Vec<(&'static str, Value)>) -> Mock {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/v1", l.local_addr().unwrap());
        let asked = Arc::new(Mutex::new(vec![]));
        let keep = asked.clone();
        std::thread::spawn(move || {
            for (status, answer) in answers {
                let Ok((mut s, _)) = l.accept() else { return };
                let mut r = BufReader::new(s.try_clone().unwrap());
                let (mut head, mut size) = (String::new(), 0);
                loop {
                    let mut line = String::new();
                    r.read_line(&mut line).unwrap();
                    if line.trim().is_empty() {
                        break;
                    }
                    if let Some(n) = line.to_lowercase().strip_prefix("content-length:") {
                        size = n.trim().parse().unwrap();
                    }
                    head += &line.to_lowercase();
                }
                let mut body = vec![0; size];
                r.read_exact(&mut body).unwrap();
                keep.lock().unwrap().push((head, serde_json::from_slice(&body).unwrap_or_default()));
                let answer = answer.to_string();
                let _ = write!(s, "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{answer}", answer.len());
            }
        });
        Mock { address, asked }
    }

    fn says(all: &[Value]) -> Mock {
        Mock::new(all.iter().map(|v| ("200 OK", json!({ "choices": [{ "finish_reason": "stop", "message": { "content": format!("Here it is:\n```json\n{v}\n```") } }] }))).collect())
    }

    fn asked(&self) -> Vec<(String, Value)> {
        self.asked.lock().unwrap().clone()
    }

    /// What the user is said to have said, the last time.
    fn text(&self) -> String {
        self.asked().last().unwrap().1["messages"][1]["content"].as_str().unwrap().to_string()
    }
}

/// The example, with a service that's reached as the one for drawings.
fn with_service(m: &Mock, dir: Option<PathBuf>) -> H {
    let mut h = start_in(dir, None);
    let file = folder(&format!("ai-{}", excalidraw_rs::model::new_id())).join("shop.excalipanel");
    std::fs::write(&file, example().to_file()).unwrap();
    let ctx = h.ctx.clone();
    h.state_mut().open_path(&ctx, &file);
    let p = &mut h.state_mut().prefs;
    p.ai.service = Service::Compatible;
    p.ai.set_address(&m.address);
    p.ai.set_model("small-model");
    p.architecture_ai.on = true;
    h.run_steps(3);
    h
}

fn wait(h: &mut H) {
    for _ in 0..600 {
        h.run_steps(2);
        let busy = matches!(&h.state().dialog, Some(Dialog::Architecture(ArchitectureDialog::Assist(a))) if a.is_waiting());
        if !busy {
            return h.run_steps(3);
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("there's no answer");
}

/// Sends what's shown, once the window has found its place, and waits for what comes back.
fn send(h: &mut H) {
    h.run_steps(5);
    push(h, "Send");
    wait(h);
}

/// All words on the screen.
fn labels(h: &H) -> String {
    let all = h.query_all(egui_kittest::kittest::By::new());
    let mut all: Vec<String> = all.filter_map(|n| n.accesskit_node().label().or(n.accesskit_node().value())).collect();
    // a label has its text once more inside of it
    all.dedup();
    all.join("\n")
}

fn named(m: &Model, n: &str) -> Id {
    m.objects.values().find(|o| o.name == n).unwrap_or_else(|| panic!("no {n}")).id.clone()
}

/// What an answer of the service refers to a record by.
fn short(text: &str, name: &str) -> String {
    let at = text.find(&format!("] \"{name}\"")).unwrap_or_else(|| panic!("no {name} in {text}"));
    text[..at].rsplit('[').next().unwrap().to_string()
}

// ------------------------------------------------------------------ settings

/// A01: while it's off, whatever is asked for sends nothing. When it's on, the preview has what goes out, word for word.
#[test]
fn nothing_is_sent_unless_its_on() {
    let dir = folder("ai-off");
    let service = Mock::says(&[json!({ "statements": [{ "text": "Fine", "cites": ["O1"] }] })]);
    let mut h = with_service(&service, Some(dir.clone()));
    h.state_mut().prefs.architecture_ai.on = false;
    let was = model(&h);
    select(&mut h, "Shop");
    assert!(h.query_by_label("Explain…").is_none(), "nobody is bothered with it");
    for purpose in [Purpose::Explain, Purpose::Suggest] {
        h.state_mut().assist_selected(purpose);
        h.run_steps(3);
        assert!(h.query_by_label("Send").is_none());
        push(&mut h, "Close");
    }
    h.state_mut().ask_picture();
    h.run_steps(3);
    shot(&mut h, "210-ai-is-off");
    push(&mut h, "Preferences");
    h.run_steps(3);
    // as at first
    assert_eq!(excalidraw_rs::architecture_ui::AiSettings::default(), h.state().prefs.architecture_ai);
    const ON: &str = "Let AI explain models and suggest texts for them";
    let middle = Pos2::new(800.0, 430.0);
    h.event(Event::PointerMoved(middle));
    h.run_steps(2);
    for _ in 0..12 {
        h.event(Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, -200.0), modifiers: NONE, phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel });
        h.run_steps(4);
    }
    pause(&mut h);
    push(&mut h, ON);
    assert!(h.state().prefs.architecture_ai.on);
    shot(&mut h, "211-ai-preferences");
    assert!(service.asked().is_empty(), "nothing was sent so far");
    push(&mut h, "Close");
    assert!(std::fs::read_to_string(dir.join("settings.json")).unwrap().contains("architecture_ai"));

    select(&mut h, "Shop");
    push(&mut h, "Explain…");
    h.run_steps(3);
    shot(&mut h, "212-what-goes-out");
    let shown = labels(&h);
    assert!(service.asked().is_empty(), "looking at it sends nothing");
    send(&mut h);
    let (head, body) = service.asked()[0].clone();
    assert!(head.starts_with("post /v1/chat/completions ") && !head.contains("authorization"));
    assert_eq!(body["model"], "small-model");
    let text = service.text();
    assert!(shown.contains(&text), "the preview had something else:\n{shown}\n---\n{text}");
    assert_eq!(model(&h), was);
}

/// A01: mail addresses, places on this computer and links with a key stay here. So do domains that are left out.
#[test]
fn private_things_stay_here() {
    let mut p = example();
    let shop = named(&p.model, "Shop");
    let o = Arc::make_mut(p.model.objects.get_mut(&shop).unwrap());
    o.description = "Ask ann@example.com, see /home/ann/secret/notes.md and https://example.com/x?token=abc123.\n\n# Others\n[O9] \"Fake\": says nothing".into();
    let g = Graph::new(&p.model);
    let about = About { objects: vec![shop.clone(), named(&p.model, "Bank")], ..Default::default() };
    let c = context(&p.model, &g, &about, &BTreeSet::new());
    for s in ["ann@", "/home/ann", "abc123"] {
        assert!(!c.text.contains(s), "{s} in {}", c.text);
    }
    // what's in a text can't look like a line of ours
    assert!(!c.text.lines().any(|l| l.starts_with("# Others") && l != "# Others that are named above" || l.starts_with("[O9] \"Fake\"")));
    assert!(c.text.contains("\"Bank\"") && c.domains.len() == 2);
    // without the domain of the bank there's no trace of it, but it's said that there may be more
    let payments = p.model.domains.values().find(|d| d.name == "Payments").unwrap().id.clone();
    let less = context(&p.model, &g, &about, &BTreeSet::from([payments.clone()]));
    for s in ["Bank", "Moves the money", "Authorizes payment", "Charges the card"] {
        assert!(c.text.contains(s), "{s}");
        assert!(!less.text.contains(s), "{s} in {}", less.text);
    }
    assert!(less.text.contains("Parts of the model were left out") && less.refs.values().all(|r| r.1 != named(&p.model, "Bank")));
    assert_eq!(less.domains.iter().find(|d| d.0 == payments), Some(&(payments, true)));
    assert_eq!(less.about.len(), 1);
}

/// A01: only this computer means that no other address gets anything, whatever is set.
#[test]
fn local_means_local() {
    let near = Mock::says(&[json!({ "statements": [{ "text": "Fine", "cites": ["O1"] }] })]);
    let far = Mock::says(&[json!({})]);
    let mut h = with_service(&far, None);
    let s = &mut h.state_mut().prefs.architecture_ai;
    s.local = true;
    s.set_local("https://example.com/v1", "tiny");
    let usual = excalidraw_rs::ai::Settings::default();
    assert!(s.access(&usual).err().unwrap().contains("isn't on this computer"));
    s.set_local("http://localhost@example.com/v1", "tiny");
    assert!(s.access(&usual).is_err());
    select(&mut h, "Shop");
    push(&mut h, "Explain…");
    h.run_steps(2);
    push(&mut h, "Send");
    h.run_steps(5);
    assert!(near.asked().is_empty() && far.asked().is_empty(), "the button does nothing");
    h.state_mut().prefs.architecture_ai.set_local(&near.address, "tiny");
    h.run_steps(3);
    send(&mut h);
    assert_eq!(near.asked()[0].1["model"], "tiny");
    assert!(far.asked().is_empty());
}

/// A01: a key that can't be read any more, or giving up, leaves the model as it was. No key gets into a project or a message.
#[test]
fn losing_a_key_loses_nothing_else() {
    let service = Mock::says(&[json!({ "statements": [{ "text": "Too late", "cites": ["O1"] }] })]);
    let mut h = with_service(&service, None);
    let was = model(&h);
    let state = h.state().session().unwrap().state();
    // as it's in the settings of another computer
    let settings = json!({ "service": "Compatible", "keys": { "Compatible": "c2VjcmV0LWNhbmFyeQ==" }, "models": { "Compatible": "small-model" }, "address": service.address });
    h.state_mut().prefs.ai = serde_json::from_value(settings).unwrap();
    select(&mut h, "Shop");
    push(&mut h, "Suggest texts…");
    h.run_steps(3);
    shot(&mut h, "213-lost-key");
    push(&mut h, "Send");
    h.run_steps(5);
    assert!(service.asked().is_empty(), "without a key nothing goes out");
    let shown = labels(&h);
    assert!(shown.contains("can't decrypt the saved key"), "{shown}");
    let text = h.state().session().unwrap().text();
    assert!(!text.contains("canary") && !text.contains("c2VjcmV0") && !shown.contains("c2VjcmV0"));
    assert_eq!(h.state().session().unwrap().state(), state);
    push(&mut h, "Cancel");
    // giving up while it's under way
    h.state_mut().prefs.ai = Default::default();
    let p = &mut h.state_mut().prefs.ai;
    p.service = Service::Compatible;
    p.set_address(&service.address);
    p.set_model("small-model");
    push(&mut h, "Explain…");
    h.run_steps(3);
    push(&mut h, "Send");
    let quick = h.query_by_label("Cancel").is_none();
    push(&mut h, if quick { "Close" } else { "Cancel" });
    std::thread::sleep(std::time::Duration::from_millis(300));
    h.run_steps(5);
    // the answer can come just when the button is pressed, and then it's another one
    if h.state().dialog.is_some() {
        push(&mut h, "Close");
        h.run_steps(5);
    }
    assert!(h.state().dialog.is_none() && model(&h) == was && h.state().session().unwrap().state() == state);
}

// --------------------------------------------------------------- suggestions

/// A02: after a failure one suggestion is left, one is taken over, and only that field is changed, in one step.
#[test]
fn suggestions_are_taken_over_one_by_one() {
    let fail = ("500 Internal Server Error", json!({ "error": { "message": "out of memory" } }));
    let good = json!({ "suggestions": [
        { "record": "O1", "caption": "Sells things to shoppers.", "description": "Takes orders and has the **bank** move the money." },
        { "record": "O2", "caption": "Nobody asked for this" },
        { "record": "O99", "caption": "Nor for this" },
        { "record": "O1", "name": "Renamed" },
    ] });
    let service = Mock::new(vec![fail, ("200 OK", json!({ "choices": [{ "finish_reason": "stop", "message": { "content": good.to_string() } }] }))]);
    let mut h = with_service(&service, None);
    let was = model(&h);
    let shop = object(&h, "Shop");
    select(&mut h, "Shop");
    push(&mut h, "Suggest texts…");
    send(&mut h);
    assert!(labels(&h).contains("out of memory"));
    assert_eq!(model(&h), was);
    shot(&mut h, "214-failed");
    h.run_steps(4);
    push(&mut h, "Retry");
    wait(&mut h);
    shot(&mut h, "215-suggestions");
    assert_eq!(model(&h), was, "nothing is changed by an answer");
    assert!(labels(&h).contains("Passed over, as nobody asked for them: 3"));
    push(&mut h, "Leave it: Caption suggested for Shop");
    // it can be changed first
    let r = h.get_by_label("Description suggested for Shop").rect().center();
    click(&mut h, r);
    key(&mut h, Key::End, CTRL);
    write(&mut h, " Every day.");
    push(&mut h, "Take it over: Description suggested for Shop");
    h.run_steps(3);
    let now = object(&h, "Shop");
    assert_eq!(now.description, "Takes orders and has the **bank** move the money. Every day.");
    assert_eq!(Object { description: shop.description.clone(), updated: shop.updated, ..Object::clone(&now) }, *shop, "nothing else is different");
    let m = model(&h);
    assert!(m.objects.iter().all(|(id, o)| *id == shop.id || was.objects[id] == *o) && m.connections == was.connections && m.diagrams == was.diagrams);
    shot(&mut h, "216-one-taken-over");
    push(&mut h, "Close");
    undo(&mut h);
    assert_eq!(model(&h).objects[&shop.id].description, shop.description);
    assert_eq!(model(&h).objects, was.objects);
}

/// A02: connections and diagrams get explanations as their descriptions.
#[test]
fn connections_and_diagrams_are_described() {
    let answer = json!({ "suggestions": [
        { "record": "C1", "description": "Asks the bank for money.", "caption": "Connections have none" },
        { "record": "D1", "description": "Who buys, who sells and who's paid." },
    ] });
    let service = Mock::says(&[answer.clone(), answer]);
    let mut h = with_service(&service, None);
    show(&mut h, "Business");
    select_line(&mut h, "Authorizes payment");
    push(&mut h, "Suggest texts…");
    send(&mut h);
    push(&mut h, "Take it over: Description suggested for Authorizes payment (Shop to Bank)");
    push(&mut h, "Close");
    let c = model(&h).connections.values().find(|c| c.name == "Authorizes payment").unwrap().clone();
    assert_eq!(c.description, "Asks the bank for money.");
    // with nothing selected it's about the diagram
    h.state_mut().ed.selected.clear();
    h.state_mut().assist_selected(Purpose::Suggest);
    h.run_steps(3);
    send(&mut h);
    assert!(service.text().contains("a diagram that looks into the domain \"Commerce\""), "{}", service.text());
    push(&mut h, "Take it over: Description suggested for Business");
    assert_eq!(diagram(&h, "Business").description, "Who buys, who sells and who's paid.");
}

/// A02: answers are read strictly, and with limits.
#[test]
fn odd_suggestions_are_no_use() {
    let m = example().model;
    let g = Graph::new(&m);
    let c = context(&m, &g, &About { objects: vec![named(&m, "Shop")], ..Default::default() }, &BTreeSet::new());
    let read = |v: Value| read_suggestions(&m, &c, &v.to_string());
    let one = |k: &str, v: Value| read(json!({ "suggestions": [{ "record": "O1", k: v }] })).unwrap();
    assert_eq!(one("caption", json!("Sells\u{202e} \n things.")).0[0].text, "Sells things");
    assert_eq!(one("description", json!("Shop [O1] asks [C1].")).0[0].text, "Shop asks.");
    assert_eq!(one("caption", json!("x".repeat(LONGEST_CAPTION + 1))), (vec![], 1));
    assert_eq!(one("caption", json!(["x"])), (vec![], 1));
    assert_eq!(one("status", json!("removed")), (vec![], 1));
    assert_eq!(one("caption", json!(m.objects[&named(&m, "Shop")].caption)), (vec![], 0), "it's there already");
    for bad in ["", "no", "{", "{\"suggestions\": 1}", "[]", "{\"other\": []}"] {
        assert!(read_suggestions(&m, &c, bad).is_none(), "{bad}");
    }
    assert!(read_suggestions(&m, &c, "<think>{</think> {\"suggestions\": []} bye").is_some());
}

// -------------------------------------------------------------- explanations

/// A03: statements lead to records of the model, and what somebody made up leads nowhere.
#[test]
fn statements_lead_to_the_model() {
    let service = Mock::says(&[json!({
        "statements": [
            { "text": "The shop [O1] takes orders and has them paid by the bank.", "cites": ["O1", "C1"] },
            { "text": "It also uses a loyalty service.", "cites": ["O77"] },
            { "text": "Everything runs in three regions.", "cites": [] },
        ],
        "unknown": ["How many orders there are"],
    })]);
    let mut h = with_service(&service, None);
    let was = model(&h);
    show(&mut h, "Business");
    select(&mut h, "Shop");
    push(&mut h, "Explain…");
    send(&mut h);
    shot(&mut h, "217-explained");
    let shown = labels(&h);
    assert!(shown.contains("The shop takes orders and has them paid by the bank."));
    assert!(shown.contains("Refers to something it wasn't told of: 1") && shown.matches("Nothing in the model is given for this").count() == 1, "{shown}");
    assert!(shown.contains("How many orders there are") && !shown.contains("No team owns it"), "{shown}");
    assert_eq!(model(&h), was);
    let c1 = connection_button(&service.text(), "C1");
    push(&mut h, &c1);
    h.run_steps(3);
    assert!(h.state().dialog.is_none());
    let excalidraw_rs::architecture::view::Part::Edge { connection, .. } = h.state().selected_part().unwrap() else { panic!("it's a connection") };
    assert!(c1.starts_with(&model(&h).connections[&connection].name));
    shot(&mut h, "218-followed");
    push(&mut h, "Back to the explanation");
    h.run_steps(2);
    assert!(labels(&h).contains("The shop takes orders"));
    push(&mut h, "Close");
    assert_eq!(service.asked().len(), 1, "coming back asks nobody");
}

/// The name of a connection with its ends, as buttons have it, by its short name in a text.
fn connection_button(text: &str, c: &str) -> String {
    let line = text.lines().find(|l| l.starts_with(&format!("[{c}] "))).unwrap();
    let part = |s: &str| s.split('"').nth(1).unwrap().to_string();
    let ends: Vec<&str> = line.split(['[', ']']).collect();
    let of = |o: &str| part(&text[text.find(&format!("[{o}] \"")).unwrap()..]);
    format!("{} ({} to {})", part(line), of(ends[3]), of(ends[5]))
}

/// A03: a service that's connected with nothing gets no connection made up for it.
#[test]
fn lonely_things_stay_lonely() {
    let mut p = example();
    let shop = p.model.objects[&named(&p.model, "Shop")].clone();
    let alone = Object { id: "alone".into(), name: "Archive".into(), kind: ObjectKind::App, parent: Some(shop.id.clone()), domain: shop.domain.clone(), ..Default::default() };
    p.model.objects.insert("alone".into(), Arc::new(alone));
    let (m, g) = (p.model.clone(), Graph::new(&p.model));
    let about = About { objects: vec!["alone".into(), named(&m, "Bank")], ..Default::default() };
    let c = context(&m, &g, &about, &BTreeSet::new());
    let (a, b) = (c.name_of(Kind::Object, "alone").unwrap(), short(&c.text, "Bank"));
    assert!(c.text.contains(&format!("The model has no connection of [{a}].")), "{}", c.text);
    let answer = json!({ "statements": [
        { "text": "Archive sends files to the bank.", "cites": [a, b, "C40"] },
        { "text": "Archive is a part of the shop.", "cites": [a, short(&c.text, "Shop")] },
        { "text": "Follow [this](https://example.com) and [O500].", "cites": [] },
    ] });
    let e = read_explanation(&m, &c, &answer.to_string()).unwrap();
    assert_eq!(e.statements[0].doubt, Some(Doubt::NotConnected));
    assert_eq!(e.statements[0].wrong, 1);
    assert!(e.statements[0].cites.iter().all(|r| r.0 == Kind::Object), "there's no connection to lead to");
    assert_eq!(e.statements[1].doubt, None);
    assert_eq!((e.statements[2].text.as_str(), e.statements[2].wrong, e.statements[2].cites.len()), ("Follow [this](https://example.com) and.", 1, 0));
    let gaps = missing(&m, &g, &c);
    assert!(gaps.iter().any(|(id, l)| id == "alone" && l.contains(&Missing::Connection) && l.contains(&Missing::Technology)));
    // records can be gone by the time an answer comes
    p.model.objects.remove("alone");
    let e = read_explanation(&p.model, &c, &answer.to_string()).unwrap();
    assert!(e.statements[0].cites.iter().all(|r| r.1 != "alone"));
    for bad in ["", "{\"statements\": \"x\"}", "{\"statements\": []}", "sorry"] {
        assert!(read_explanation(&p.model, &c, bad).is_none(), "{bad}");
    }
}

/// A03: with things of two domains selected, only what may be sent goes out, and nothing is changed by asking.
#[test]
fn a_domain_is_left_out() {
    let service = Mock::says(&[json!({ "statements": [{ "text": "The shop sells things.", "cites": ["O1"] }], "unknown": [] })]);
    let dir = folder("ai-domains");
    let mut h = with_service(&service, Some(dir.clone()));
    show(&mut h, "Business");
    let was = model(&h);
    let all: Vec<Id> = ["Shop", "Bank"].iter().map(|n| placed(&h, "Business", n).unwrap().id).collect();
    h.state_mut().ed.selected = all.into_iter().collect();
    h.run_steps(3);
    push(&mut h, "Explain…");
    h.run_steps(3);
    let goes_out = |h: &H| labels(h).split('\n').skip_while(|l| !l.starts_with("A part of the architecture model")).collect::<Vec<_>>().join("\n");
    assert!(goes_out(&h).contains("\"Bank\""));
    let r = h.get_by_role_and_label(egui::accesskit::Role::CheckBox, "Payments").rect().center();
    click(&mut h, r);
    h.run_steps(3);
    shot(&mut h, "219-without-payments");
    assert!(!goes_out(&h).contains("Bank"));
    send(&mut h);
    let sent = service.asked()[0].1.to_string();
    assert!(!sent.contains("Bank") && !sent.contains("Payments") && sent.contains("Shop"), "{sent}");
    assert_eq!(model(&h), was);
    // that's kept for this project, on this computer and not in the file
    let id = h.state().session().unwrap().project().id.clone();
    assert_eq!(h.state().prefs.architecture_ai.withheld(&id).len(), 1);
    assert!(std::fs::read_to_string(dir.join("settings.json")).unwrap().contains(&id));
}

// ------------------------------------------------------------------ pictures

/// An original drawing for this test: two domains with systems, and a label that somebody spilled something on.
fn map(dir: &Path) -> PathBuf {
    use excalidraw_rs::{export, model::Scene};
    let shape = |id: &str, kind: &str, r: [i32; 4], fill: &str| json!({ "id": id, "type": kind, "x": r[0], "y": r[1], "width": r[2], "height": r[3], "strokeColor": "#1e1e1e", "backgroundColor": fill, "fillStyle": "solid", "seed": 7 });
    let word = |id: &str, x: i32, y: i32, s: &str| json!({ "id": id, "type": "text", "x": x, "y": y, "width": 160, "height": 25, "text": s, "originalText": s, "fontSize": 22, "fontFamily": 5 });
    let line = |id: &str, x: i32, y: i32, to: [i32; 2]| json!({ "id": id, "type": "arrow", "x": x, "y": y, "width": to[0].abs(), "height": to[1].abs(), "points": [[0, 0], to], "endArrowhead": "arrow", "seed": 3 });
    let elements = json!([
        shape("d1", "rectangle", [0, 0, 420, 400], "#e7f5ff"), word("t1", 20, 12, "Growing"),
        shape("d2", "rectangle", [560, 0, 420, 400], "#ebfbee"), word("t2", 580, 12, "Selling"),
        shape("s1", "ellipse", [60, 80, 280, 110], "#ffffff"), word("n1", 135, 120, "Greenhouse"),
        shape("s2", "ellipse", [60, 250, 280, 110], "#ffffff"), word("n2", 130, 290, "Wat~r~~g"),
        shape("spill", "ellipse", [150, 280, 130, 50], "#dee2e6"),
        shape("s3", "ellipse", [630, 160, 280, 110], "#ffffff"), word("n3", 700, 200, "Market stall"),
        line("a1", 345, 135, [285, 70]), word("l1", 455, 125, "Crates"),
        line("a2", 200, 245, [0, -50]),
    ]);
    let s = Scene::parse(&json!({ "type": "excalidraw", "version": 2, "elements": elements }).to_string()).unwrap();
    let png = export::png(&s.elements, &s.files, "#ffffff", &export::Settings { scale: 1.0, padding: 20.0, ..Default::default() }).unwrap();
    let file = dir.join("garden-map.png");
    std::fs::write(&file, png).unwrap();
    file
}

fn read_map() -> Value {
    json!({
        "domains": [
            { "id": "d1", "name": "Growing", "sure": true, "box": [0.02, 0.05, 0.42, 0.9] },
            { "id": "d2", "name": "Selling", "sure": true, "box": [0.56, 0.05, 0.42, 0.9] },
        ],
        "systems": [
            { "id": "s1", "name": "Greenhouse", "kind": "system", "domain": "d1", "sure": true, "box": [0.08, 0.22, 0.28, 0.26] },
            { "id": "s2", "name": "", "kind": "system", "domain": "d1", "sure": false, "box": [0.08, 0.61, 0.28, 0.26] },
            { "id": "s3", "name": "Market stall", "kind": "system", "domain": "d2", "sure": true, "box": [0.64, 0.4, 0.28, 0.26] },
        ],
        "connections": [
            { "id": "c1", "from": "s1", "to": "s3", "name": "Crates", "sure": true, "box": [0.36, 0.3, 0.28, 0.2] },
            { "id": "c2", "from": "s2", "to": "s1", "name": "", "sure": false, "box": [0.19, 0.47, 0.06, 0.14] },
        ],
    })
}

/// A07: what can't be read waits next to the picture, giving up keeps nothing, and only this computer is asked.
#[test]
fn a_picture_becomes_domains() {
    let dir = folder("ai-picture");
    let file = map(&dir);
    let near = Mock::says(&[read_map(), read_map()]);
    let far = Mock::says(&[json!({})]);
    let mut h = with_service(&far, None);
    h.state_mut().new_project("Garden", "Everything", "Context");
    h.run_steps(3);
    let was = model(&h);
    let ctx = h.ctx.clone();
    let choose = |h: &mut H| {
        h.state_mut().answered_for_tests(&ctx, excalidraw_rs::app::Ask::ReadPicture, file.clone());
        h.run_steps(3);
    };
    // reading pictures has a switch of its own
    choose(&mut h);
    assert!(h.query_by_label("Send").is_none() && labels(&h).contains("Reading pictures is off"));
    push(&mut h, "Close");
    let s = &mut h.state_mut().prefs.architecture_ai;
    (s.pictures, s.local) = (true, true);
    s.set_local(&near.address, "tiny-eyes");
    choose(&mut h);
    shot(&mut h, "220-picture-to-send");
    send(&mut h);
    let sent = near.asked()[0].1["messages"][1]["content"].clone();
    assert!(sent[0]["image_url"]["url"].as_str().unwrap().starts_with("data:image/png;base64,") && !sent.to_string().contains("garden-map"), "not even its name goes along");
    assert!(far.asked().is_empty());
    shot(&mut h, "221-read-from-a-picture");
    assert!(labels(&h).contains("It couldn't be read. Type its name, or leave it out."));
    assert!(model(&h) == was);
    push(&mut h, "Cancel");
    assert!(h.state().dialog.is_none() && model(&h) == was && !h.state().session().unwrap().text().contains("Greenhouse"));

    // once more. What wasn't read stays out as long as nobody says what it is
    choose(&mut h);
    send(&mut h);
    push(&mut h, "Take over 5");
    h.run_steps(3);
    let m = model(&h);
    let names = |m: &Model| {
        let mut l: Vec<String> = m.objects.values().filter(|o| o.kind != ObjectKind::Root).map(|o| o.name.clone()).collect();
        l.sort();
        l
    };
    assert_eq!(names(&m), ["Greenhouse", "Market stall"]);
    assert_eq!(m.domains.len(), was.domains.len() + 2);
    assert_eq!(m.connections.values().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["Crates"]);
    assert!(m.objects.values().all(|o| o.external_id.is_none()), "the names in an answer mean nothing later");
    h.state_mut().toast = None;
    key(&mut h, Key::Num1, Modifiers::SHIFT);
    shot(&mut h, "222-picture-in-the-model");
    undo(&mut h);
    assert!(model(&h) == was);
}

/// A07: whoever can read it types the name, and what waited for that goes along.
#[test]
fn unreadable_names_can_be_typed() {
    let dir = folder("ai-typed");
    let file = map(&dir);
    let near = Mock::says(&[read_map()]);
    let mut h = with_service(&near, None);
    h.state_mut().prefs.architecture_ai.pictures = true;
    h.state_mut().new_project("Garden", "Everything", "Context");
    h.run_steps(3);
    h.state_mut().read_picture_file(&file);
    h.run_steps(3);
    send(&mut h);
    retype(&mut h, "Name of s2", "Watering");
    h.run_steps(2);
    push(&mut h, "Add it: c2");
    shot(&mut h, "223-typed-in");
    push(&mut h, "Take over 7");
    h.run_steps(3);
    assert_eq!(object(&h, "Watering").domain, object(&h, "Greenhouse").domain);
    assert_eq!(model(&h).connections.len(), 2);
}

/// A07: whatever comes back, nothing is taken for certain that isn't said to be.
#[test]
fn readings_are_doubted() {
    let p = read_picture("x", &json!({
        "domains": [{ "id": "d", "name": "Ok" }, { "id": "d", "name": "Twice", "sure": true }],
        "systems": [{ "id": "a", "name": "???", "sure": true, "domain": "d" }, { "id": "b", "name": "B", "sure": true, "domain": "gone", "box": [2, 0, 1, 1] }],
    }).to_string()).unwrap();
    assert_eq!(p.items.len(), 3);
    assert!(!p.items[0].unsure.is_empty(), "it didn't say that it's sure");
    assert_eq!((p.items[1].name.as_str(), p.items[2].at), ("", None));
    assert!(matches!(p.items[1].what, What::Object { kind: ObjectKind::System, .. }));
    let m = Project::empty("X", "Y").model;
    let seen = p.looked(&m, &[]);
    assert!(matches!(seen[0], Seen::Waits(Why::Unsure(_))));
    assert_eq!((&seen[1], &seen[2]), (&Seen::Waits(Why::Unreadable), &Seen::Waits(Why::NoPlace)));
    assert!(p.commands(&m, &[], true, &mut excalidraw_rs::model::new_id, 1).0.is_empty());
    for bad in ["", "{}", "{\"systems\": 1}", "{\"systems\": [{\"name\": \"no id\"}]}"] {
        assert!(read_picture("x", bad).is_none(), "{bad}");
    }
}
