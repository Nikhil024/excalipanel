//! The pages of contracts, channels and documents, worked with mouse and keyboard.
//!
//! With `EXCALIPANEL_SHOTS`, the pictures 730 to 759 are made again.

mod support;
use egui::accesskit::Role;
use egui_kittest::kittest::NodeT;
use excalidraw_rs::app::Ask;
use excalidraw_rs::architecture_ui::{TEMPLATES, contracts::Tab};
use serde_json::json;
use support::*;

/// The example to explore, saved in a folder of its own.
fn explore(name: &str) -> (H, PathBuf) {
    let dir = folder(name);
    let file = dir.join("store.excalipanel");
    let p = TEMPLATES.iter().find(|t| t.key == "explore").unwrap().project();
    std::fs::write(&file, p.to_file()).unwrap();
    let mut h = start_in(None, Some(file));
    h.run_steps(3);
    (h, dir)
}

fn turn(h: &mut H, page: &str) {
    let p = h.get_all_by_role_and_label(Role::Button, page).last().unwrap_or_else(|| panic!("no {page}")).rect().center();
    click(h, p);
    h.run_steps(3);
}

fn dark(h: &mut H, on: bool) {
    h.state_mut().prefs.dark = on;
    h.run_steps(3);
}

/// The same in light and dark.
fn both(h: &mut H, name: &str) {
    shot(h, name);
    let (n, rest) = name.split_once('-').unwrap();
    let after: u32 = n.parse::<u32>().unwrap() + 1;
    dark(h, true);
    shot(h, &format!("{after}-{rest}-in-the-dark"));
    dark(h, false);
}

/// Where something with this label is, as far as it's there at all.
fn has(h: &H, label: &str) -> bool {
    h.query_all_by_label(label).next().is_some()
}

/// Clicks the first button whose label begins like this.
fn begin(h: &mut H, start: &str) {
    let all: Vec<_> = h.query_all_by_role(Role::Button).filter_map(|n| Some((n.accesskit_node().label()?, n.rect().center()))).collect();
    let p = all.iter().find(|b| b.0.starts_with(start)).unwrap_or_else(|| panic!("no {start} in {:?}", all.iter().map(|b| &b.0).collect::<Vec<_>>())).1;
    click(h, p);
    h.run_steps(3);
}

fn says(h: &H, text: &str) -> bool {
    h.root().children_recursive().any(|n| {
        let n = n.accesskit_node();
        n.value().is_some_and(|v| v.contains(text)) || n.label().is_some_and(|v| v.contains(text))
    })
}

fn act(h: &mut H, commands: Vec<Command>) {
    assert!(h.state_mut().carry_out("Prepare", commands), "{:?}", h.state().toast);
    h.run_steps(3);
}

fn patch(kind: Kind, id: &str, f: serde_json::Value) -> Command {
    Command::Patch { kind, id: id.into(), fields: f.as_object().unwrap().clone() }
}

fn answer(h: &mut H, ask: Ask, path: PathBuf) {
    let ctx = h.ctx.clone();
    h.state_mut().ask = None;
    h.state_mut().answered_for_tests(&ctx, ask, path);
    h.run_steps(4);
}

fn scroll(h: &mut H, at: Pos2, by: f32) {
    h.event(Event::PointerMoved(at));
    h.event(Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, by), phase: egui::TouchPhase::Move, modifiers: NONE, source: egui::MouseWheelSource::Unknown });
    h.run_steps(14);
}

/// A02: a contract is read by its operations and types, compared with a version and a file, and taken over from one.
#[test]
fn contracts_are_read_and_compared() {
    let (mut h, dir) = explore("contracts");
    turn(&mut h, "Contracts");
    assert_eq!(h.state().page(), Some(Page::Contracts));
    assert!(["Orders 1.3", "Stock 1", "Goods", "What happens to orders 2", "Tools for shopping assistants"].iter().all(|n| says(&h, n)));
    begin(&mut h, "Orders 1.3");
    begin(&mut h, "POST /orders");
    assert!(says(&h, "phone") && says(&h, "needed"));
    both(&mut h, "730-a-contract");
    // each kind has something
    for (name, inside, n) in [("Stock 1", "Reserve", 732), ("Goods", "search", 0), ("What happens to orders 2", "sends", 0), ("Tools for shopping assistants", "find_goods", 0)] {
        begin(&mut h, name);
        assert!(says(&h, inside), "{name}");
        if n > 0 {
            let one = h.query_all_by_role(Role::Button).filter_map(|n| n.accesskit_node().label()).find(|l| l.contains("Reserve")).unwrap();
            begin(&mut h, &one);
            shot(&mut h, &format!("{n}-a-contract-of-services"));
        }
    }
    // what changed since the version that had another text
    begin(&mut h, "Orders 1.3");
    push(&mut h, "What changed");
    h.run_steps(4);
    assert!(says(&h, "Breaks others: 2") || says(&h, "Breaks others: 3"), "{:?}", h.root().children_recursive().filter_map(|n| n.accesskit_node().value()).filter(|v| v.contains("Breaks")).collect::<Vec<_>>());
    both(&mut h, "733-what-breaks-others");
    // a file is held against it before anything is taken over
    let file = dir.join("orders.yaml");
    let text = model(&h).contracts["ExploreOrdersContract"].text.replace("version: \"1.3\"", "version: \"1.4\"").replace("required: [amount, currency]", "required: [amount]");
    std::fs::write(&file, &text).unwrap();
    push(&mut h, "A file…");
    answer(&mut h, Ask::ContractAgainst, file.clone());
    assert!(has(&h, "Take it over") && model(&h).contracts["ExploreOrdersContract"].version == "1.3");
    push(&mut h, "Take it over");
    let c = model(&h).contracts["ExploreOrdersContract"].clone();
    assert_eq!((c.text == text, c.version.as_str(), c.file.as_str()), (true, "1.4", "orders.yaml"));
    // it's in the folder of the project, so it can be read again without asking
    std::fs::write(&file, text.replace("1.4", "1.5")).unwrap();
    push(&mut h, "Read it again");
    assert!(has(&h, "Take it over"));
    undo(&mut h);
    assert_eq!(model(&h).contracts["ExploreOrdersContract"].version, "1.3");
    // broken text is shown as it is, with the reason
    act(&mut h, vec![patch(Kind::Contract, "ExploreOrdersContract", json!({ "text": "openapi: 3.0.0\npaths: [\n" }))]);
    push(&mut h, "Contents");
    assert!(says(&h, "So it's shown as it's written."));
    shot(&mut h, "735-a-contract-that-cant-be-read");
    // looked for by who uses it
    retype(&mut h, "Search contracts...", "range desk");
    assert!(says(&h, "Goods") && !says(&h, "Orders 1.3"));
}

/// A02: one comes in from a file and says what it is by itself, and is made and written by hand.
#[test]
fn a_contract_comes_from_a_file() {
    let (mut h, dir) = explore("contract-files");
    turn(&mut h, "Contracts");
    push(&mut h, "From a file…");
    let elsewhere = folder("contract-elsewhere").join("shop.graphql");
    std::fs::write(&elsewhere, "type Query { basket(id: ID!): Int }").unwrap();
    answer(&mut h, Ask::Contract, elsewhere.clone());
    let m = model(&h);
    let c = m.contracts.values().find(|c| c.name == "shop").expect("it's called like the file");
    assert_eq!((c.kind, c.file == elsewhere.to_string_lossy()), (ContractKind::Graphql, true));
    assert!(says(&h, "basket"));
    // what isn't text, or is enormous, isn't taken in
    let binary = dir.join("x.yaml");
    std::fs::write(&binary, [0u8, 159, 146, 150]).unwrap();
    let n = model(&h).contracts.len();
    answer(&mut h, Ask::Contract, binary);
    let large = dir.join("large.yaml");
    std::fs::write(&large, vec![b' '; MOST_WRITTEN + 1]).unwrap();
    answer(&mut h, Ask::Contract, large);
    assert_eq!(model(&h).contracts.len(), n);
    // by hand
    push(&mut h, "New contract");
    push(&mut h, "Contents");
    assert!(says(&h, "There's no text of it yet."));
    push(&mut h, "Write or paste it…");
    h.run_steps(3);
    write(&mut h, "openapi: 3.0.0\ninfo: {title: Mine, version: '1'}\npaths:\n  /mine:\n    get: {responses: {'200': {description: Ok}}}\n");
    press(&mut h, Key::Escape);
    h.run_steps(3);
    assert!(h.state().architecture.writing.is_none() && says(&h, "/mine"));
    // in view mode nothing of this can be done
    h.state_mut().view = true;
    h.run_steps(3);
    assert!(!has(&h, "New contract") && !has(&h, "From a file…"));
    push(&mut h, "About");
    assert!(!has(&h, "Delete contract") && !has(&h, "Add who offers it"));
}

/// A03: a channel with a picture of who puts in and takes out, and those that the model has already.
#[test]
fn channels_are_shown_and_found() {
    let (mut h, _) = explore("channels");
    turn(&mut h, "Channels");
    begin(&mut h, "Paid orders");
    h.run_steps(3);
    assert!(says(&h, "store.orders.paid.v2"));
    both(&mut h, "736-a-channel");
    // the picture leads to the objects
    let before = h.state().page();
    begin(&mut h, "Puts in: Order service");
    assert!(before == Some(Page::Channels) && h.state().page() != before);
    turn(&mut h, "Channels");
    // the one of the model is there as a channel by now. Without that, it's found
    act(&mut h, vec![Command::Delete { kind: Kind::Channel, id: "ExplorePaidChannel".into() }]);
    let was = model(&h);
    push(&mut h, "From the model…");
    h.run_steps(3);
    assert!(says(&h, "Order events") && model(&h) == was, "looking changes nothing");
    shot(&mut h, "738-channels-of-the-model");
    push(&mut h, "Add 1");
    let m = model(&h);
    let c = m.channels.values().find(|c| c.name == "Order events").unwrap();
    assert!(!c.producers.is_empty() && !c.consumers.is_empty() && c.object.is_some(), "{c:?}");
    assert_eq!(m.objects.len(), was.objects.len());
    push(&mut h, "From the model…");
    assert!(says(&h, "There are none that aren't here yet"));
    push(&mut h, "Close");
    // one nobody takes anything out of is a finding, and can be looked for
    act(&mut h, vec![patch(Kind::Channel, "ExplorePricesChannel", json!({ "consumers": [] }))]);
    turn(&mut h, "Findings");
    begin(&mut h, "Medium: Nobody takes messages out of Changed prices");
    shot(&mut h, "739-nobody-takes-it-out");
}

/// Puts the cursor at the end of the field that's written in.
fn at_the_end(h: &mut H) {
    key(h, Key::End, CTRL);
    h.run_steps(2);
}

/// A08: a page with an image in the text and a file to save, written with names chosen from a list by keyboard.
#[test]
fn a_document_is_written_with_names() {
    let (mut h, dir) = explore("documents");
    turn(&mut h, "Documents");
    assert!(["How an order is packed", "When a label doesn't print", "Moving to orders 1.3"].iter().all(|n| says(&h, n)));
    begin(&mut h, "How an order is packed");
    h.run_steps(6);
    assert!(says(&h, "shelves.csv") && !says(&h, "record:object"));
    both(&mut h, "740-a-document");
    // at the other end
    begin(&mut h, "When a label doesn't print");
    h.run_steps(3);
    let at = Pos2::new(900.0, 600.0);
    begin(&mut h, "How an order is packed");
    h.run_steps(3);
    scroll(&mut h, at, -900.0);
    assert!(says(&h, "Mentioned in"));
    shot(&mut h, "742-mentioned-in");
    // a new one
    push(&mut h, "New document");
    let id = h.state().architecture.documents.chosen.clone().unwrap();
    retype(&mut h, "Title", "Opening hours");
    press(&mut h, Key::Enter);
    push(&mut h, "Write…");
    h.run_steps(3);
    write(&mut h, "Ask the ");
    write(&mut h, "#pick");
    assert!(!h.state().architecture.naming.candidates().is_empty());
    assert_eq!(h.state().architecture.naming.candidates()[0].name, "Picking app");
    shot(&mut h, "743-choosing-a-name");
    // the arrows go through the list, and enter takes it without making a new line
    press(&mut h, Key::ArrowDown);
    press(&mut h, Key::ArrowUp);
    press(&mut h, Key::Enter);
    let picking = object(&h, "Picking app").id.clone();
    let now = |h: &H| h.state().architecture.writing.as_ref().unwrap().text.clone();
    assert_eq!(now(&h), format!("Ask the [Picking app](record:object/{picking}) "));
    // escape closes the list only, and it's just a word then
    write(&mut h, "about #sto");
    assert!(!h.state().architecture.naming.candidates().is_empty());
    press(&mut h, Key::Escape);
    assert!(h.state().architecture.writing.is_some() && h.state().architecture.naming.candidates().is_empty());
    write(&mut h, "re");
    assert!(h.state().architecture.naming.candidates().is_empty() && now(&h).ends_with(" about #store"));
    // a file while it's written goes into the text
    let file = dir.join("hours.txt");
    std::fs::write(&file, "Mon to Fri").unwrap();
    at_the_end(&mut h);
    answer(&mut h, Ask::Attach, file);
    h.run_steps(3);
    assert!(now(&h).contains("#store [hours.txt](attachment:"), "{}", now(&h));
    shot(&mut h, "744-writing-a-document");
    press(&mut h, Key::Escape);
    h.run_steps(3);
    let d = model(&h).documents[&id].clone();
    assert_eq!((d.title.as_str(), d.attachments.len()), ("Opening hours", 1));
    assert!(d.text.contains("#store") && d.text.contains(&format!("record:object/{picking}")));
    // it has the name that the object has now
    act(&mut h, vec![patch(Kind::Object, &picking, json!({ "name": "Handheld app" }))]);
    assert!(says(&h, "Handheld app"));
    // the file comes out as it went in
    let to = dir.join("out.txt");
    begin(&mut h, "Save hours.txt");
    answer(&mut h, Ask::SaveAttachment, to.clone());
    assert_eq!(std::fs::read(&to).unwrap(), b"Mon to Fri");
    // and is in the file of the project, which reads the same again
    let ctx = h.ctx.clone();
    let saved = dir.join("saved.excalipanel");
    assert!(h.state_mut().save_path(&ctx, &saved));
    let p = Project::parse(&std::fs::read_to_string(&saved).unwrap()).unwrap();
    let key = d.attachments.keys().next().unwrap();
    assert_eq!(p.files[key].bytes().unwrap(), b"Mon to Fri");
    // what's gone is said to be gone
    act(&mut h, vec![Command::Delete { kind: Kind::Object, id: picking }]);
    shot(&mut h, "745-a-name-that-is-gone");
    assert!(says(&h, "(gone)"));
}

/// A08: names can be typed in the description of an object at the side too, and what's typed isn't lost when something else is selected.
#[test]
fn names_in_a_description_at_the_side() {
    let (mut h, _) = explore("side-names");
    show(&mut h, "Inside the store");
    select(&mut h, "Recommendations");
    h.run_steps(3);
    assert!(says(&h, "Takes messages from") && says(&h, "Changed prices"));
    scroll(&mut h, Pos2::new(1030.0, 500.0), -500.0);
    shot(&mut h, "746-at-the-side-of-an-object");
    scroll(&mut h, Pos2::new(1030.0, 500.0), 900.0);
    let field = h.root().children_recursive().find(|n| n.accesskit_node().label().as_deref() == Some("Description") && format!("{:?}", n.accesskit_node().role()).contains("TextInput"));
    let p = field.expect("a description at the side").rect().center();
    click(&mut h, p);
    at_the_end(&mut h);
    write(&mut h, " See #paid");
    assert!(!h.state().architecture.naming.candidates().is_empty());
    let c = h.get_all_by_role(Role::Button).find(|n| n.accesskit_node().label().is_some_and(|l| l.starts_with("Paid orders, "))).unwrap().rect().center();
    click(&mut h, c);
    write(&mut h, "first.");
    select(&mut h, "Customer");
    h.run_steps(2);
    let d = object(&h, "Recommendations").description.clone();
    assert!(d.contains("See [Paid orders](record:channel/ExplorePaidChannel) first."), "{d}");
}

/// A08: what's about a diagram is told where its own words are, and leads there. What was typed meanwhile is kept.
#[test]
fn a_diagram_says_what_is_about_it() {
    let (mut h, _) = explore("diagram-about");
    show(&mut h, "Inside the store");
    push(&mut h, "Documentation of this diagram");
    h.run_steps(3);
    assert!(says(&h, "Documents about it") && says(&h, "Decisions about it"));
    at_the_end(&mut h);
    write(&mut h, ". More words.");
    shot(&mut h, "749-what-is-about-a-diagram");
    begin(&mut h, "Moving to orders 1.3");
    h.run_steps(3);
    assert_eq!((h.state().page(), h.state().architecture.documents.chosen.as_deref()), (Some(Page::Documents), Some("ExploreChangeDocument")));
    assert!(h.state().architecture.writing.is_none() && diagram(&h, "Inside the store").description.contains("More words."));
}

/// A08: a decision names a channel by the same list, is read with the name that has now, and says where it's named itself.
#[test]
fn names_in_a_decision() {
    let (mut h, _) = explore("decision-names");
    turn(&mut h, "Decisions");
    let id = model(&h).decisions.values().find(|d| d.number == 1).unwrap().id.clone();
    h.state_mut().show_decision(&id);
    h.run_steps(4);
    assert!(says(&h, "Mentioned in") && says(&h, "How an order is packed"));
    shot(&mut h, "748-a-decision-that-is-named");
    // what was decided stays as it's written, so it's the other one
    let id = model(&h).decisions.values().find(|d| d.number == 2).unwrap().id.clone();
    h.state_mut().show_decision(&id);
    act(&mut h, vec![patch(Kind::Decision, &id, json!({ "notes": "Goes by [old name](record:channel/ExplorePaidChannel)." }))]);
    h.state_mut().view = true;
    h.run_steps(4);
    assert!(says(&h, "Goes by Paid orders."), "it's what it's called now");
}

/// A08: a folder of Markdown is only read, shown first, and taken in with its links and pictures. Nothing outside of it is.
#[test]
fn documents_come_from_a_folder() {
    let (mut h, _) = explore("folder-into");
    let dir = folder("folder-of-pages");
    std::fs::create_dir_all(dir.join("adr")).unwrap();
    let outside = folder("folder-outside");
    std::fs::write(outside.join("secret.md"), "# Secret\n").unwrap();
    std::fs::write(outside.join("secret.png"), b"\x89PNG\r\n\x1a\nsecret").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(outside.join("secret.md"), dir.join("linked.md")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside, dir.join("elsewhere")).unwrap();
    std::fs::write(dir.join("a.md"), "# Returns\n\nSee [the other](b.md), ![plan](plan.png) and ![no](../architecture-folder-outside/secret.png).\n").unwrap();
    std::fs::write(dir.join("b.md"), "# Refunds\n\nWithin **two** weeks. <script>alert(1)</script>\n").unwrap();
    std::fs::write(dir.join("adr/0001-money.md"), "# 1. Keep money in cents\n\n## Status\n\nAccepted\n\n## Context\n\nSums were off.\n\n## Decision\n\nWhole numbers.\n").unwrap();
    std::fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/architecture/explore/shelves.png"), dir.join("plan.png")).unwrap();
    let files = |d: &Path| std::fs::read_dir(d).unwrap().map(|f| f.unwrap()).map(|f| (f.file_name(), f.metadata().unwrap().modified().unwrap())).collect::<std::collections::BTreeMap<_, _>>();
    let (before, was) = (files(&dir), model(&h));
    turn(&mut h, "Documents");
    answer(&mut h, Ask::PagesFolder, dir.clone());
    assert!(says(&h, "Returns") && says(&h, "Refunds") && says(&h, "Keep money in cents") && !says(&h, "Secret"));
    assert_eq!(model(&h), was);
    shot(&mut h, "747-pages-of-a-folder");
    push(&mut h, "Take over 3");
    h.run_steps(4);
    let m = model(&h);
    let one = |t: &str| m.documents.values().find(|d| d.title == t).unwrap_or_else(|| panic!("{t}")).clone();
    let (a, b) = (one("Returns"), one("Refunds"));
    assert!(a.text.contains(&format!("(record:document/{})", b.id)) && a.attachments.len() == 1, "{}", a.text);
    assert!(b.text.contains("<script>"), "it's text, and is shown as that");
    let d = m.decisions.values().find(|d| d.title == "Keep money in cents").unwrap();
    assert_eq!((d.status, d.decision.trim()), (DecisionStatus::Accepted, "Whole numbers."));
    assert_eq!(files(&dir), before, "nothing was written there");
    undo(&mut h);
    assert_eq!(model(&h).documents.len(), was.documents.len());
}

#[derive(Debug)]
struct Dropped(PathBuf);

impl egui::DroppedFile for Dropped {
    fn path(&self) -> &Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

/// What's dropped on the pages goes where it belongs.
#[test]
fn what_is_dropped_goes_where_it_belongs() {
    let (mut h, dir) = explore("dropped");
    let file = dir.join("notes.html");
    std::fs::write(&file, "<b>x</b>").unwrap();
    let drop = |h: &mut H, p: &Path| {
        h.input_mut().dropped_files.push(Arc::new(Dropped(p.into())));
        h.run_steps(4);
    };
    turn(&mut h, "Documents");
    begin(&mut h, "When a label doesn't print");
    drop(&mut h, &file);
    let d = model(&h).documents["ExploreLabelDocument"].clone();
    assert_eq!(d.attachments.values().map(|a| a.name.as_str()).collect::<Vec<_>>(), ["notes.html"]);
    assert_eq!(h.state().session().unwrap().project().files[d.attachments.keys().next().unwrap()].mime_type, "application/octet-stream");
    // the same is removed again, and undone
    push(&mut h, "Remove notes.html");
    assert!(model(&h).documents["ExploreLabelDocument"].attachments.is_empty());
    undo(&mut h);
    assert_eq!(model(&h).documents["ExploreLabelDocument"].attachments.len(), 1);
    // nothing is taken in view mode
    h.state_mut().view = true;
    drop(&mut h, &file);
    assert_eq!(model(&h).documents["ExploreLabelDocument"].attachments.len(), 1);
}

/// All of these are found by the search over everything, and lead to their pages.
#[test]
fn all_of_them_are_found() {
    let (mut h, _) = explore("found");
    for (word, name, page, tab) in [("shopping assist", "Tools for shopping assistants", Page::Contracts, true), ("changed prices", "Changed prices", Page::Channels, false), ("label doesn", "When a label doesn't print", Page::Documents, false)] {
        key(&mut h, Key::F, Modifiers::COMMAND | Modifiers::SHIFT);
        h.run_steps(3);
        write(&mut h, word);
        assert!(says(&h, name), "{word}");
        press(&mut h, Key::Enter);
        h.run_steps(4);
        assert_eq!(h.state().page(), Some(page), "{word}");
        assert!(!tab || h.state().architecture.contracts.tab == Tab::Contents);
    }
}

fn ms(f: impl FnOnce()) -> f64 {
    let t = std::time::Instant::now();
    f();
    t.elapsed().as_secs_f64() * 1000.0
}

/// How long the largest ones take: `cargo test --test architecture_written_ui -- --ignored --nocapture`.
#[test]
#[ignore = "only measures"]
fn how_long_large_ones_take() {
    use std::fmt::Write;
    let mut text = String::from("openapi: 3.0.0\ninfo: {title: Large, version: '1'}\npaths:\n");
    for i in 0..2_000 {
        writeln!(text, "  /things/{i}/{{id}}:\n    parameters: [{{name: id, in: path, required: true, schema: {{type: string}}}}]\n    get:\n      summary: Gives thing {i}\n      responses: {{'200': {{description: It, content: {{application/json: {{schema: {{$ref: '#/components/schemas/T{i}'}}}}}}}}}}").unwrap();
    }
    text += "components:\n  schemas:\n";
    for i in 0..2_000 {
        writeln!(text, "    T{i}: {{type: object, required: [a], properties: {{a: {{type: string}}, b: {{type: integer}}, next: {{$ref: '#/components/schemas/T{}'}}}}}}", (i + 1) % 2_000).unwrap();
    }
    let c = Contract { kind: ContractKind::Openapi, text: text.clone(), ..Default::default() };
    let other = Contract { text: text.replace("b: {type: integer}", "b: {type: string}"), ..c.clone() };
    println!("a contract of {} kB with 2,000 operations is read in {:.0} ms", text.len() / 1000, ms(|| drop(c.outline().unwrap())));
    println!("compared with another one in {:.0} ms", ms(|| drop(excalidraw_rs::architecture::written_told::compared(&c, &other).unwrap())));
    let mut p = TEMPLATES.iter().find(|t| t.key == "explore").unwrap().project();
    let some: Vec<Id> = p.model.objects.values().filter(|o| o.of.is_none() && !o.kind.is_deployed() && o.kind != ObjectKind::Root).map(|o| o.id.clone()).collect();
    let of = |i: usize| some[i % some.len()].clone();
    for i in 0..1_000 {
        let (name, about) = (format!("Number {i}"), "Some words about it. ".repeat(10));
        let small = Contract { id: format!("c{i}"), name: name.clone(), kind: ContractKind::Openapi, description: about.clone(), text: "openapi: 3.0.0\npaths: {}\n".into(), providers: vec![of(i)], ..Default::default() };
        let channel = Channel { id: format!("h{i}"), name: name.clone(), producers: vec![of(i)], consumers: vec![of(i + 1)], ..Default::default() };
        let names: String = (0..10).map(|k| mentions::written("x", Kind::Object, &of(i + k)) + " ").collect();
        let d = Document { id: format!("d{i}"), title: name, text: names + &about, objects: vec![of(i)], ..Default::default() };
        for r in [Record::Contract(small.into()), Record::Channel(channel.into()), Record::Document(d.into())] {
            let id = r.id().to_string();
            let _ = p.model.set(r.kind(), &id, Some(r));
        }
    }
    let _ = p.model.set(Kind::Contract, "large", Some(Record::Contract(Contract { id: "large".into(), name: "Large".into(), ..c }.into())));
    println!("names in 1,000 documents are looked up in {:.0} ms", ms(|| drop(mentions::Named::new(&p.model))));
    println!("and those that are gone in {:.0} ms", ms(|| drop(mentions::lost(&p.model))));
    let file = folder("large-written").join("a.excalipanel");
    std::fs::write(&file, p.to_file()).unwrap();
    let mut h = start_in(None, Some(file));
    h.run_steps(4);
    for (what, kind, id) in [("a contract of 2,000 operations beside 1,000 others", Kind::Contract, "large"), ("a channel of 1,000", Kind::Channel, "h1"), ("a document of 1,000", Kind::Document, "d1")] {
        h.state_mut().show_written(kind, id);
        let first = ms(|| h.step());
        h.run_steps(10);
        let mut all: Vec<f64> = (0..30).map(|_| ms(|| h.step())).collect();
        all.sort_by(f64::total_cmp);
        println!("{what}: {first:.0} ms for the first picture, then {:.1} ms", all[15]);
    }
    show(&mut h, "Inside the store");
    select(&mut h, "Recommendations");
    h.run_steps(10);
    let mut all: Vec<f64> = (0..30).map(|_| ms(|| h.step())).collect();
    all.sort_by(f64::total_cmp);
    println!("a diagram with an object selected that they're about: {:.1} ms", all[15]);
}
