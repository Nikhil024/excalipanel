//! What a review of contracts, channels and documents found: each of these went wrong before.

mod support;
use excalidraw_rs::architecture::contracts::compare::{Weight, compare};
use excalidraw_rs::architecture::contracts::{Outline, read};
use excalidraw_rs::architecture::documents::{self, As, page, type_of};
use excalidraw_rs::architecture::{Address, Contract, ContractKind, Decision, Document, Export, Known, Record, Scope, read_import};
use egui_kittest::kittest::NodeT;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use support::*;

// ------------------------------------------------------------------ hostile files

/// How many bytes of text an outline has in it.
fn weight(o: &Outline) -> usize {
    use excalidraw_rs::architecture::contracts::Field;
    fn of(l: &[Field]) -> usize {
        l.iter().map(|f| f.kind.len() + f.about.len() + f.limits.len() + f.usual.len() + f.values.iter().map(|v| v.len() + 24).sum::<usize>() + of(&f.inside)).sum()
    }
    let parts = o.groups.iter().flat_map(|g| &g.items).flat_map(|i| &i.parts).map(|p| p.about.len() + of(&p.fields)).sum::<usize>();
    parts + o.types.values().map(|t| t.about.len() + of(&t.fields)).sum::<usize>()
}

/// Reads a small text in a short time, and into not much more than it is.
fn stays_small(name: &str, kind: ContractKind, text: &str) {
    assert!(text.len() < 1 << 20, "{name} has {} kB", text.len() >> 10);
    let began = Instant::now();
    let n = read(kind, text).map_or(0, |o| weight(&o));
    println!("{name}: {} kB became {} kB in {:?}", text.len() >> 10, n >> 10, began.elapsed());
    assert!(n < 40 << 20, "{name}: {} kB became {} MB", text.len() >> 10, n >> 20);
    assert!(began.elapsed() < Duration::from_secs(20), "{name} took {:?}", began.elapsed());
}

/// A text that stands for itself many times takes as much memory as all of these together.
#[test]
fn a_long_text_that_is_repeated_is_too_much() {
    let long = "x".repeat(200_000);
    stays_small("one text many times", ContractKind::Openapi, &format!("a: &a {long}\nopenapi: 3.0.0\ncomponents: {{ schemas: {{ A: {{ type: object, properties: {{ {} }} }} }} }}\n", (0..4_000).map(|i| format!("p{i}: {{ default: *a }}")).collect::<Vec<_>>().join(", ")));
}

#[test]
fn what_is_referred_to_often_is_not_copied_without_end() {
    let long = "x".repeat(19_000);
    let answers = |n: usize| (0..n).map(|i| format!("\"/{i}\":{{\"get\":{{\"responses\":{{{}}}}}}}", (0..10).map(|c| format!("\"{c}\":{{\"$ref\":\"#/r\"}}")).collect::<Vec<_>>().join(","))).collect::<Vec<_>>().join(",");
    stays_small("one description at many answers", ContractKind::Openapi, &format!("{{\"openapi\":\"3.0.0\",\"r\":{{\"description\":\"{long}\"}},\"paths\":{{{}}}}}", answers(3_000)));
    let values = (0..5_000).map(|i| i.to_string()).collect::<Vec<_>>().join(",");
    stays_small("one list of values at many answers", ContractKind::Openapi, &format!("{{\"openapi\":\"3.0.0\",\"r\":{{\"content\":{{\"a\":{{\"schema\":{{\"enum\":[{values}]}}}}}}}},\"paths\":{{{}}}}}", answers(1_500)));
}

/// A message in Avro is read again for each that refers to it.
#[test]
fn one_message_of_avro_is_not_read_without_end() {
    let fields = (0..3_000).map(|i| format!("{{\"name\":\"f{i}\",\"type\":\"string\"}}")).collect::<Vec<_>>().join(",");
    let refs = vec!["{\"$ref\":\"#/m\"}"; 200].join(",");
    let channels = (0..60).map(|i| format!("\"c{i}\":{{\"publish\":{{\"message\":{{\"oneOf\":[{refs}]}}}}}}")).collect::<Vec<_>>().join(",");
    stays_small("one message of avro", ContractKind::Asyncapi, &format!("{{\"asyncapi\":\"2.6.0\",\"m\":{{\"schemaFormat\":\"application/vnd.apache.avro\",\"payload\":{{\"type\":\"record\",\"name\":\"A\",\"fields\":[{fields}]}}}},\"channels\":{{{channels}}}}}"));
}

#[test]
fn many_fields_with_other_numbers_are_compared_in_time() {
    let of = |by: usize| format!("message A {{{}}}", (0..40_000).map(|i| format!("a b{i:05}={};", i + by)).collect::<String>());
    let (a, b) = (read(ContractKind::Grpc, &of(1)).unwrap(), read(ContractKind::Grpc, &of(100_001)).unwrap());
    let began = Instant::now();
    compare(ContractKind::Grpc, &a, &b);
    println!("compared in {:?}", began.elapsed());
    assert!(began.elapsed() < Duration::from_secs(10), "{:?}", began.elapsed());
}

#[test]
fn many_parameters_are_read_in_time() {
    let all = (0..30_000).map(|i| format!("{{\"name\":\"p{i}\",\"in\":\"query\"}}")).collect::<Vec<_>>().join(",");
    stays_small("many parameters", ContractKind::Openapi, &format!("{{\"openapi\":\"3.0.0\",\"paths\":{{\"/a\":{{\"get\":{{\"parameters\":[{all}]}}}}}}}}"));
}

#[test]
fn numbers_at_the_very_end_are_refused_or_read() {
    for n in ["--9223372036854775808", "-9223372036854775808", "0x-8000000000000000", "-0x-8000000000000000", "9223372036854775807"] {
        let _ = read(ContractKind::Grpc, &format!("message A {{ int32 a = {n}; }} enum B {{ C = {n}; }}"));
    }
}

// ------------------------------------------------------------------ pages of a folder

/// The template that most use: what's first called something with a decision isn't what was decided.
#[test]
fn a_decision_with_drivers_keeps_what_was_decided() {
    let m = Project::empty("Shop", "Sales").model;
    let text = "---\nstatus: accepted\ndate: 2024-05-06\n---\n# Use PostgreSQL\n\n## Context and Problem Statement\n\nWe need a store.\n\n## Decision Drivers\n\n* It has to be free\n\n## Considered Options\n\n* PostgreSQL\n* Files\n\n## Decision Outcome\n\nWe take PostgreSQL.\n\n### Consequences\n\n* Good\n\n## More Information\n\nAsk Ann.\n";
    let p = page(&m, "adr/0003-use-postgresql.md", text);
    assert_eq!(p.kind, As::Decision);
    assert!(p.decision.decision.starts_with("We take PostgreSQL."), "{:?}", p.decision);
    for what in ["We need a store.", "It has to be free", "* Files", "We take PostgreSQL.", "* Good", "Ask Ann."] {
        assert_eq!([&p.decision.context, &p.decision.decision, &p.decision.notes].iter().filter(|t| t.contains(what)).count(), 1, "{what} in {:?}", p.decision);
    }
}

/// Whatever a page says is somewhere in what comes of it.
#[test]
fn nothing_of_a_page_is_lost() {
    let m = Project::empty("Shop", "Sales").model;
    let p = page(&m, "a.md", "---\ntitle: The shop\n---\n# How it works\n\nWell.\n");
    assert!(p.title == "The shop" && p.text.contains("How it works"), "{p:?}");
    let p = page(&m, "adr/0001-a.md", "# 1. A\n\nDate: 2020-01-02\n\nDeciders: Ann and Ben\n\n## Status\n\nAccepted\n\nSupersedes [2. B](0002-b.md)\n\n## Context\n\nThis.\n\n## Decision\n\nThat.\n\n## Consequences\n\nThose.\n");
    let all = format!("{}\n{}\n{}", p.decision.context, p.decision.decision, p.decision.notes);
    for what in ["Ann and Ben", "This.", "That.", "Those.", "Supersedes [2. B](0002-b.md)"] {
        assert!(all.contains(what), "{what} in {:?}", p.decision);
    }
}

fn taken(m: &Model, pages: &[&documents::Page]) -> documents::Taken {
    let mut n = 0;
    documents::taken(m, pages, &BTreeMap::new(), "Ann", 1, &mut || { n += 1; format!("new{n}") })
}

/// Code can look like a link.
#[test]
fn code_in_a_page_stays_as_it_is() {
    let m = Project::empty("Shop", "Sales").model;
    let text = "# A\n\nCall `handlers[name](event)`, and see [B](b.md) and [C](c.md).\n\n```js\nhandlers[name](event);\n```\n\n    list[0](x);\n";
    let p = page(&m, "a.md", text);
    let t = taken(&m, &[&p]);
    let Command::Put { record: Record::Document(d) } = &t.commands[0] else { panic!() };
    assert!(d.text.contains("`handlers[name](event)`") && d.text.contains("\nhandlers[name](event);\n") && d.text.contains("list[0](x);") && d.text.contains("see B and C."), "{}", d.text);
}

#[test]
fn the_highest_number_of_all_is_no_trouble() {
    let mut m = Project::empty("Shop", "Sales").model;
    let _ = m.set(Kind::Decision, "d", Some(Record::Decision(Decision { id: "d".into(), number: u32::MAX, title: "Last".into(), ..Default::default() }.into())));
    let text = "# 4294967295. A\n\n## Status\n\nAccepted\n\n## Decision\n\nYes.\n";
    let p = page(&m, "adr/a.md", text);
    assert_eq!(taken(&m, &[&p, &page(&m, "adr/b.md", &text.replace("A\n", "B\n"))]).commands.len(), 2);
}

#[test]
fn a_text_is_no_picture_by_its_first_letters() {
    assert_eq!(type_of("prices.txt", b"BMW, from 30,000"), "text/plain");
    let mut b = b"BM".to_vec();
    b.extend([0x46, 0, 0, 0, 0, 0, 0, 0, 0x36, 0, 0, 0, 40, 0, 0, 0]);
    assert_eq!(type_of("a.bmp", &b), "image/bmp");
}

// ------------------------------------------------------------------ files for other programs

/// What an export leaves out as it's private isn't taken away by reading that export again.
#[test]
fn what_was_left_out_of_an_export_stays() {
    let mut p = Project::empty("Shop", "Sales");
    let at = |u: &str| Address { url: u.into(), description: "Of ann@example.com".into(), extra: Default::default() };
    let c = Contract { id: "c".into(), name: "Orders".into(), servers: vec![at("https://api.example.com"), at("https://ann:secret@db.example.com")], description: "See [it](C:\\plans\\a.md) of [me](file:///home/ann/x.md)".into(), ..Default::default() };
    let d = Document { id: "d".into(), title: "How".into(), text: "See [it](C:\\plans\\a.md)".into(), ..Default::default() };
    let _ = p.model.set(Kind::Contract, "c", Some(Record::Contract(c.into())));
    let _ = p.model.set(Kind::Document, "d", Some(Record::Document(d.into())));
    let e = Export { model: &p.model, project: &p.id, revision: 1, label: String::new(), scope: Scope::Landscape, redact: true, time: 1 }.run().unwrap();
    assert_eq!(e.contracts[0].servers.len(), 1);
    let i = read_import(&p.model, &p.id, &serde_json::to_string(&e).unwrap(), Known::Update, &mut excalidraw_rs::model::new_id, 1);
    assert!(i.issues.is_empty() && i.commands.is_empty(), "{:?} {:?}", i.issues, i.commands);
}

// ------------------------------------------------------------------ what breaks others

fn says(kind: ContractKind, a: &str, b: &str) -> Vec<String> {
    let c = compare(kind, &read(kind, a).unwrap(), &read(kind, b).unwrap());
    c.all.iter().map(|d| format!("{} {}: {}", d.weight.id(), d.at.join(" > "), d.what.plain())).collect()
}

fn breaks(l: &[String]) -> bool {
    l.iter().any(|s| s.starts_with(Weight::Breaks.id()))
}

fn api(parts: &str, schemas: &str) -> String {
    format!("openapi: 3.0.0\npaths:\n  /a:\n    post: {{ {parts} }}\ncomponents: {{ schemas: {{ {schemas} }} }}\n")
}

fn answer(schema: &str) -> String {
    format!("responses: {{ '200': {{ content: {{ application/json: {{ schema: {schema} }} }} }} }}")
}

fn body(schema: &str) -> String {
    format!("requestBody: {{ required: true, content: {{ application/json: {{ schema: {schema} }} }} }}")
}

/// In OpenAPI 3.0 that's how one says that something with a type of its own can be nothing.
#[test]
fn a_reference_that_can_be_nothing_says_so() {
    let of = |more: &str| api(&answer(&format!("{{ type: object, properties: {{ by: {{ allOf: [ {{ $ref: '#/components/schemas/B' }} ]{more} }} }} }}")), "B: { type: object, properties: { x: { type: string } } }");
    let s = says(ContractKind::Openapi, &of(""), &of(", nullable: true"));
    assert!(breaks(&s), "{s:?}");
    assert!(!breaks(&says(ContractKind::Openapi, &of(", nullable: true"), &of(""))));
}

#[test]
fn another_kind_of_content_is_no_description() {
    let of = |mime: &str| api("responses: { '200': { content: { MIME: { schema: { type: object, properties: { a: { type: string } } } } } } }", "").replace("MIME", mime);
    let s = says(ContractKind::Openapi, &of("application/json"), &of("application/xml"));
    assert!(breaks(&s), "{s:?}");
    // one more does no harm, and one of two that goes does
    let two = of("application/json").replace("content: { application/json: { schema: { type: object, properties: { a: { type: string } } } } }", "content: { application/json: { schema: { type: object, properties: { a: { type: string } } } }, text/csv: { schema: { type: string } } }");
    let s = says(ContractKind::Openapi, &of("application/json"), &two);
    assert!(!breaks(&s) && !s.is_empty(), "{s:?}");
    let s = says(ContractKind::Openapi, &two, &of("application/json"));
    assert_eq!(s.iter().filter(|x| x.starts_with("breaks")).count(), 1, "{s:?}");
}

#[test]
fn limits_of_a_named_type_are_worth_a_look() {
    let of = |n: u32| api(&body("{ $ref: '#/components/schemas/Name' }"), &format!("Name: {{ type: string, maxLength: {n} }}"));
    let s = says(ContractKind::Openapi, &of(10), &of(20));
    assert!(!breaks(&s) && s[0].starts_with("look Name"), "{s:?}");
    assert!(breaks(&says(ContractKind::Openapi, &of(10), &of(10).replace("Name: { type: string", "Name: { type: integer"))));
}

#[test]
fn values_with_another_name_are_the_same() {
    let named = |n: &str, v: &str| api(&answer(&format!("{{ type: object, properties: {{ s: {{ $ref: '#/components/schemas/{n}' }} }} }}")), &format!("{n}: {{ type: string, enum: [{v}] }}"));
    let plain = |v: &str| api(&answer(&format!("{{ type: object, properties: {{ s: {{ type: string, enum: [{v}] }} }} }}")), "");
    for (a, b) in [(named("S", "a, b"), named("T", "a, b")), (plain("a, b"), named("S", "a, b")), (named("S", "a, b"), plain("a, b"))] {
        let s = says(ContractKind::Openapi, &a, &b);
        assert!(!breaks(&s) && s.iter().all(|x| x.starts_with("fine")), "{s:?}");
    }
    let s = says(ContractKind::Openapi, &named("S", "a, b"), &named("T", "a, b, c"));
    assert!(!breaks(&s) && s.iter().any(|x| x.starts_with("look") && x.contains("new: c")), "{s:?}");
    // and in messages
    let of = |n: &str, v: &str| format!("message A {{ {n} s = 1; }} enum {n} {{ X = 0; {v} }} service S {{ rpc G(A) returns (A); }}");
    let s = says(ContractKind::Grpc, &of("E", "Y = 1;"), &of("F", "Y = 1;"));
    assert!(!breaks(&s), "{s:?}");
    assert!(breaks(&says(ContractKind::Grpc, &of("E", "Y = 1;"), &of("F", ""))));
}

#[test]
fn a_list_of_whole_numbers_fits_a_list_of_numbers() {
    let of = |t: &str| api(&body(&format!("{{ type: object, properties: {{ n: {{ type: array, items: {{ type: {t} }} }} }} }}")), "");
    let s = says(ContractKind::Openapi, &of("integer"), &of("number"));
    assert!(!breaks(&s), "{s:?}");
    assert!(breaks(&says(ContractKind::Openapi, &of("number"), &of("integer"))));
}

/// What a field of a type takes is sent, wherever that type comes out.
#[test]
fn what_a_field_takes_is_sent() {
    let a = "type Query { me: User } type User { posts(first: Int): Int } input F { a: Int }";
    for b in [a.replace("first: Int", "first: Int!"), a.replace("first: Int", "first: Int, by: String!"), a.replace("first: Int", "")
        .replace("posts()", "posts")] {
        let s = says(ContractKind::Graphql, a, &b);
        assert!(breaks(&s), "{b}: {s:?}");
    }
    let s = says(ContractKind::Graphql, a, &a.replace("first: Int", "first: Int, by: String"));
    assert!(!breaks(&s) && s.len() == 1, "{s:?}");
    // the first one that it takes, and what's in a type that's only taken there
    assert!(breaks(&says(ContractKind::Graphql, &a.replace("posts(first: Int)", "posts"), &a.replace("Int):", "Int!):"))));
    let a = a.replace("first: Int", "f: F");
    let s = says(ContractKind::Graphql, &a, &a.replace("a: Int }", "a: Int, b: Int! }"));
    assert!(breaks(&s), "{s:?}");
}

#[test]
fn messages_go_by_what_is_sent() {
    let a = "syntax = \"proto3\"; package shop.v1; service S { rpc G(Q) returns (stream A); } message Q { string a = 1; string b = 2; } message A { string x = 1; repeated int32 n = 2; }";
    let one = |from: &str, to: &str| { assert!(a.contains(from)); says(ContractKind::Grpc, a, &a.replace(from, to)) };
    // methods are called by the name of the package as well
    assert!(breaks(&one("shop.v1", "shop.v2")));
    // what isn't known is passed over by whoever gets it
    let s = one("string b = 2; ", "");
    assert!(!breaks(&s) && s[0].starts_with("look"), "{s:?}");
    // whether it was sent can be told by now, and it's sent the same way
    let s = one("string x = 1;", "optional string x = 1;");
    assert!(!breaks(&s) && s.len() == 1, "{s:?}");
    let s = one("repeated int32", "repeated int64");
    assert!(!breaks(&s) && s.len() == 1, "{s:?}");
    // another name, also for what comes one after the other
    let s = says(ContractKind::Grpc, a, &a.replace("stream A)", "stream B)").replace("message A", "message B"));
    assert!(!breaks(&s), "{s:?}");
    // what's in another message was in this one before
    let a = "message A { message L { int32 n = 1; } L l = 1; } service S { rpc G(A) returns (A); }";
    let b = "message A { L l = 1; } message L { string n = 1; } service S { rpc G(A) returns (A); }";
    assert!(breaks(&says(ContractKind::Grpc, a, b)), "{:?}", says(ContractKind::Grpc, a, b));
}

#[test]
fn names_in_the_address_of_a_channel_are_not_sent() {
    let of = |n: &str| format!("asyncapi: 2.6.0\nchannels:\n  'users/{{{n}}}/orders':\n    parameters: {{ {n}: {{ schema: {{ type: string }} }} }}\n    publish: {{ message: {{ payload: {{ type: string }} }} }}\n");
    let s = says(ContractKind::Asyncapi, &of("user"), &of("id"));
    assert!(s.is_empty(), "{s:?}");
}

/// What's sent as a whole had nothing said about what's in it.
#[test]
fn what_is_in_an_object_can_be_said_later() {
    let of = |more: &str| api(&body(&format!("{{ type: object, properties: {{ o: {{ type: object{more} }} }} }}")), "");
    let s = says(ContractKind::Openapi, &of(""), &of(", required: [a], properties: { a: { type: string } }"));
    assert!(breaks(&s), "{s:?}");
}

// ------------------------------------------------------------------ the pages

fn patch(id: &str, text: &str) -> Vec<Command> {
    vec![Command::Patch { kind: Kind::Document, id: id.into(), fields: serde_json::json!({ "text": text }).as_object().unwrap().clone() }]
}

/// The example with a new document that's being written.
fn writing(name: &str) -> (H, Id) {
    let file = folder(name).join("store.excalipanel");
    std::fs::write(&file, excalidraw_rs::architecture_ui::example().to_file()).unwrap();
    let mut h = start_in(None, Some(file));
    h.run_steps(3);
    h.state_mut().new_document(None);
    h.run_steps(3);
    let id = h.state().architecture.documents.chosen.clone().unwrap();
    assert!(h.state_mut().carry_out("Prepare", patch(&id, "First")));
    h.state_mut().write_about(Kind::Document, &id);
    h.run_steps(4);
    (h, id)
}

fn text(h: &H, id: &Id) -> String {
    model(h).documents[id].text.clone()
}

/// What somebody else changed while a window is only looked at isn't taken back by closing that.
#[test]
fn a_window_that_nothing_is_typed_in_takes_nothing_back() {
    let (mut h, id) = writing("review-window");
    assert!(h.state_mut().carry_out("By somebody else", patch(&id, "Theirs")));
    h.run_steps(3);
    assert_eq!(h.state().architecture.writing.as_ref().unwrap().text, "Theirs");
    press(&mut h, Key::Escape);
    h.run_steps(3);
    assert!(h.state().architecture.writing.is_none());
    assert_eq!(text(&h, &id), "Theirs");
}

/// More than there's room for isn't kept, and isn't thrown away either.
#[test]
fn what_is_too_long_stays_in_the_window() {
    let (mut h, id) = writing("review-long");
    h.state_mut().architecture.writing.as_mut().unwrap().text = "word ".repeat(60_000);
    h.run_steps(2);
    press(&mut h, Key::Escape);
    h.run_steps(3);
    assert_eq!(text(&h, &id), "First");
    let w = h.state_mut().architecture.writing.as_mut().expect("it's still there");
    assert_eq!(w.text.len(), 300_000);
    w.text.truncate(10);
    press(&mut h, Key::Escape);
    h.run_steps(3);
    assert!(h.state().architecture.writing.is_none() && text(&h, &id) == "word word ");
}

/// A picture that can't be shown is found out about once, and not for each frame.
#[test]
fn a_damaged_picture_is_unpacked_once() {
    let (mut h, id) = writing("review-picture");
    press(&mut h, Key::Escape);
    h.run_steps(3);
    let mut b = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/architecture/explore/shelves.png")).unwrap()[..60].to_vec();
    b.resize(9 << 20, 7);
    let file = folder("review-damaged").join("a.png");
    std::fs::write(&file, b).unwrap();
    let ctx = h.ctx.clone();
    h.state_mut().answered_for_tests(&ctx, excalidraw_rs::app::Ask::Attach, file);
    h.run_steps(3);
    let own = model(&h).documents[&id].attachments.keys().next().unwrap().clone();
    assert!(h.state_mut().carry_out("Prepare", patch(&id, &format!("![it](attachment:{own})"))));
    h.run_steps(3);
    // each frame unpacked all of it again, which took some 10 ms
    assert!(h.state().architecture.no_pictures.borrow().contains(&own));
}

/// While somebody looks at what the model has, another one can add to the same channel.
#[test]
fn channels_from_the_model_keep_who_came_since() {
    let (mut h, _) = writing("review-channels");
    press(&mut h, Key::Escape);
    h.run_steps(3);
    let m = model(&h);
    let apps: Vec<Id> = m.objects.values().filter(|o| o.kind == ObjectKind::App).map(|o| o.id.clone()).collect();
    let (one, two) = (&apps[0], &apps[1]);
    let o = m.objects[one].clone();
    let store = Object { id: "topic".into(), name: "Placed".into(), kind: ObjectKind::Store, subtype: Some(excalidraw_rs::architecture::Subtype::Topic), parent: o.parent.clone(), domain: o.domain.clone(), ..Default::default() };
    let put = |record| Command::Put { record };
    let c = Connection { id: "puts".into(), from: one.clone(), to: "topic".into(), ..Default::default() };
    let ch = excalidraw_rs::architecture::Channel { id: "ch".into(), name: "Placed".into(), object: Some("topic".into()), ..Default::default() };
    assert!(h.state_mut().carry_out("Prepare", vec![put(Record::Object(store.into())), put(Record::Connection(c.into())), put(Record::Channel(ch.into()))]), "{:?}", h.state().toast);
    h.state_mut().find_channels();
    h.run_steps(3);
    let by_another = Command::Patch { kind: Kind::Channel, id: "ch".into(), fields: serde_json::json!({ "producers": [two] }).as_object().unwrap().clone() };
    assert!(h.state_mut().carry_out("By somebody else", vec![by_another]));
    h.run_steps(3);
    let n = h.query_all_by_role(egui::accesskit::Role::Button).filter_map(|n| n.accesskit_node().label()).find(|l| l.starts_with("Add ") && l[4..].parse::<u32>().is_ok()).expect("a button");
    push(&mut h, &n);
    h.run_steps(3);
    assert_eq!(model(&h).channels["ch"].producers, [two.clone(), one.clone()]);
}

#[derive(Debug)]
struct Dropped(PathBuf);

impl egui::DroppedFile for Dropped {
    fn path(&self) -> &std::path::Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

/// A project that's dropped on the page of contracts is opened, and doesn't become a contract.
#[test]
fn a_project_does_not_become_a_contract() {
    let (mut h, _) = writing("review-drop-contract");
    press(&mut h, Key::Escape);
    h.state_mut().turn_to(excalidraw_rs::architecture_ui::Page::Contracts);
    h.run_steps(3);
    let before = model(&h).contracts.len();
    let other = folder("review-dropped-contract").join("other.excalipanel");
    std::fs::write(&other, Project::empty("Quite another", "Sales").to_file()).unwrap();
    h.input_mut().dropped_files.push(Arc::new(Dropped(other)));
    h.run_steps(5);
    assert_eq!((model(&h).landscape.name.as_str(), before), ("Quite another", 0));
}

/// Whoever only looks can still drop another project on any page to open it.
#[test]
fn a_project_is_opened_by_dropping_it_while_only_looking() {
    let (mut h, _) = writing("review-drop");
    press(&mut h, Key::Escape);
    h.state_mut().turn_to(excalidraw_rs::architecture_ui::Page::Objects);
    h.state_mut().view = true;
    h.run_steps(3);
    let other = folder("review-dropped").join("other.excalipanel");
    std::fs::write(&other, Project::empty("Quite another", "Sales").to_file()).unwrap();
    h.input_mut().dropped_files.push(Arc::new(Dropped(other)));
    h.run_steps(5);
    assert_eq!(model(&h).landscape.name, "Quite another");
}
