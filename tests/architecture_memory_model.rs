//! What holds for memories and for sessions of agents, with small models and with random ones.

mod support;
#[allow(dead_code)]
#[path = "support/scale.rs"]
mod scale;

use excalidraw_rs::architecture::delivery::Named;
use excalidraw_rs::architecture::memory::{self, Alike, Heard, Leads, Look, Meant, Memory, MemoryKind, Names, Now, Since, State, Wanted};
use excalidraw_rs::architecture::memory_asked;
use excalidraw_rs::architecture::work::{self, Around, Begins, Ends, SILENCE, Work, WorkState};
use excalidraw_rs::architecture::{brief, report};
use excalidraw_rs::memory_tools;
use scale::Dice;
use serde_json::json;
use std::collections::BTreeSet;
use support::*;

const DAY: i64 = 86_400_000;
const NOW: i64 = 1_800_000_000_000;

fn sample() -> Project {
    Project::parse(include_str!("../assets/architecture/templates/explore.excalipanel")).unwrap()
}

fn id(m: &Model, name: &str) -> Id {
    m.objects.values().filter(|o| o.name == name && o.kind != ObjectKind::Instance).min_by_key(|o| m.above(&o.id).len()).unwrap_or_else(|| panic!("no {name}")).id.clone()
}

fn says(now: &Now, i: &str, title: &str, text: &str, about: &[Id]) -> Memory {
    Memory { id: i.into(), title: title.into(), text: text.into(), about: about.iter().filter_map(|o| now.seen(o)).collect(), author: "Ann".into(), created: NOW, updated: NOW, confirmed: NOW, ..Default::default() }
}

#[test]
fn the_same_again_confirms_it_and_what_is_alike_is_named() {
    let p = sample();
    let g = Graph::new(&p.model);
    let now = Now::new(&p.model, &g);
    let orders = id(&p.model, "Order service");
    let mut all: Vec<Memory> = vec![];
    let hear = |all: &[Memory], r: Memory, meant: &Meant, t: i64| memory::hear(all, r, meant, t).unwrap();
    let plain = Meant::default();
    let Heard::New(first) = hear(&all, says(&now, "a", "Retries wait for 30 seconds", "Then twice as long each time.", std::slice::from_ref(&orders)), &plain, NOW) else { panic!() };
    all.push(first);
    // the same, however it's written, confirms it, and says who did
    let again = Memory { author: "Ben".into(), ..says(&now, "b", "  retries wait for 30  seconds", "Then twice as long each time.", std::slice::from_ref(&orders)) };
    let Heard::Confirmed(r) = hear(&all, again, &plain, NOW + DAY) else { panic!() };
    assert_eq!((r.id.as_str(), r.times, r.confirmed, r.confirmed_by.as_str(), r.author.as_str(), r.created), ("a", 1, NOW + DAY, "Ben", "Ann", NOW));
    // somebody who asked a moment before others did doesn't make it look older than what they were told already
    let Heard::Confirmed(r) = hear(&[r], says(&now, "b", "Retries wait for 30 seconds", "Then twice as long each time.", std::slice::from_ref(&orders)), &plain, NOW + DAY - 1) else { panic!() };
    assert_eq!((r.times, r.updated), (2, NOW + DAY));
    // another number isn't the same
    let other = says(&now, "c", "Retries wait for 60 seconds", "Then twice as long each time.", std::slice::from_ref(&orders));
    let Heard::Near(l) = hear(&all, other.clone(), &plain, NOW) else { panic!() };
    assert_eq!((l.len(), l[0].how, l[0].at), (1, Alike::Numbers, 0));
    // about something else entirely it has to be closer than that, and what has nothing to do with it isn't named
    let near = says(&now, "d", "Retries of payments wait for some seconds and then longer", "", std::slice::from_ref(&orders));
    assert!(matches!(hear(&all, near, &plain, NOW), Heard::New(_)));
    // both, if somebody wants both
    assert!(matches!(hear(&all, other.clone(), &Meant { anyway: true, ..Default::default() }, NOW), Heard::New(_)));
    // in the place of the older one, which stays and says so
    let Heard::InPlaceOf(new, old) = hear(&all, other, &Meant { replaces: Some("a".into()), anyway: false }, NOW) else { panic!() };
    assert_eq!((new.id.as_str(), old.id.as_str(), old.replaced_by.as_deref()), ("c", "a", Some("c")));
    let all = vec![new, *old];
    assert_eq!(now.look(&all[1], NOW), Look::Replaced);
    // what was replaced can't be replaced again, and saying just that again tells of it
    let e = memory::hear(&all, says(&now, "e", "x", "", &[]), &Meant { replaces: Some("a".into()), anyway: false }, NOW).unwrap_err();
    assert!(e.1.contains("already, with the id c"), "{}", e.1);
    assert!(memory::hear(&all, says(&now, "e", "x", "", &[]), &Meant { replaces: Some("nothing".into()), anyway: false }, NOW).is_err());
    let Heard::Near(l) = hear(&all, says(&now, "f", "Retries wait for 30 seconds", "Then twice as long each time.", std::slice::from_ref(&orders)), &plain, NOW) else { panic!() };
    assert!(l.iter().any(|s| s.how == Alike::Same && all[s.at].id == "a"));
}

/// However many say the same of something else, saying one of them again confirms that one.
#[test]
fn the_same_about_many_things_is_found_each_time() {
    let p = sample();
    let g = Graph::new(&p.model);
    let now = Now::new(&p.model, &g);
    let some: Vec<Id> = p.model.objects.values().filter(|o| o.kind == ObjectKind::App).take(7).map(|o| o.id.clone()).collect();
    let all: Vec<Memory> = some.iter().enumerate().map(|(i, o)| says(&now, &format!("m{i}"), "It starts slowly", "", std::slice::from_ref(o))).collect();
    for (i, o) in some.iter().enumerate() {
        for anyway in [false, true] {
            let heard = memory::hear(&all, says(&now, "new", "It starts slowly", "", std::slice::from_ref(o)), &Meant { anyway, ..Default::default() }, NOW).unwrap();
            assert!(matches!(&heard, Heard::Confirmed(r) if r.id == format!("m{i}")), "{i} {heard:?}");
        }
    }
    let Heard::Near(l) = memory::hear(&all, says(&now, "new", "It starts slowly", "", &[]), &Meant::default(), NOW).unwrap() else { panic!() };
    assert_eq!(l.len(), 5);
}

#[test]
fn what_can_not_be_kept_is_refused_without_saying_it() {
    let r = |title: &str, text: &str| memory::trouble(&Memory { id: "a".into(), title: title.into(), text: text.into(), ..Default::default() });
    assert!(r("Fine", "**Yes**\nand `code`").is_none());
    for (title, text, field) in [
        ("", "x", "title"), ("a\nb", "", "title"), (&*"x".repeat(161), "", "title"), ("x", &*"y".repeat(6001), "text"), ("x", "a\u{7}", "text"),
        ("x", "The key is ghp_abcdefghijklmnopqrstuvwxyz0123456789", "text"), ("sk-abcdefghijklmnopqrstuvwxyz012345", "", "title"), ("x", "https://example.com/?token=abcdef0123456789abcdef", "text"),
    ] {
        let (f, why) = r(title, text).unwrap_or_else(|| panic!("{title:.40} {text:.40}"));
        assert!(f == field && !why.contains("ghp_") && !why.contains("sk-") && !why.contains("token="), "{f} {why}");
    }
    // the same for what an agent says of itself
    let w = Work { task: "Use the key ghp_abcdefghijklmnopqrstuvwxyz0123456789".into(), agent: "a".into(), ..Default::default() };
    assert!(work::trouble(&w).is_some_and(|(_, e)| !e.contains("ghp_")));
    assert!(work::trouble(&Work { summary: "AKIAABCDEFGHIJKLMNOP1234 works".into(), task: "x".into(), ..w }).is_some());
    // what nobody sees is taken out, so that nothing can be hidden from whoever reads it
    assert_eq!(memory::tidied(" a\u{202e}b\u{200b} \n c", "x\u{e0041}y\r\nz"), ("ab c".into(), "xy\nz".into()));
}

#[test]
fn a_change_of_what_it_is_about_asks_for_a_look() {
    let p = sample();
    let m = p.model.clone();
    let orders = id(&m, "Order service");
    let r = { let g = Graph::new(&m); says(&Now::new(&m, &g), "a", "x", "", std::slice::from_ref(&orders)) };
    let since = |m: &Model| { let g = Graph::new(m); match Now::new(m, &g).look(&r, NOW) { Look::Changed(l) => l[0].1.clone(), Look::Fine => vec![], l => panic!("{l:?}") } };
    let with = |c: Vec<Command>| tried(&m, &c, NOW).unwrap();
    let patch = |kind, id: &str, v: serde_json::Value| Command::Patch { kind, id: id.into(), fields: v.as_object().unwrap().clone() };
    assert_eq!(since(&m), []);
    // where it's drawn, who owns it and its tags say nothing about it
    assert_eq!(since(&with(vec![patch(Kind::Object, &orders, json!({ "tags": [], "teams": [], "links": [] }))])), []);
    assert_eq!(since(&with(vec![patch(Kind::Object, &orders, json!({ "description": "Something else" }))])), [Since::Itself]);
    let line = m.connections.values().find(|c| c.from == orders).unwrap().id.clone();
    assert_eq!(since(&with(vec![Command::Delete { kind: Kind::Connection, id: line }])), [Since::Connections]);
    let place = m.objects[&orders].places[0].clone();
    assert_eq!(since(&with(vec![patch(Kind::Object, &orders, json!({ "places": [{ "repository": place.repository, "path": "elsewhere" }] }))])), [Since::Code]);
    let gone = with(vec![Command::Delete { kind: Kind::Object, id: orders.clone() }]);
    assert_eq!(since(&gone), [Since::Gone]);
    // confirming it takes it as it is now, and what's gone keeps its name
    let changed = with(vec![patch(Kind::Object, &orders, json!({ "description": "Something else" }))]);
    let g = Graph::new(&changed);
    let new = memory_tools::again(&Now::new(&changed, &g), &r, "Ben", NOW + 1);
    assert_eq!((Now::new(&changed, &g).look(&new, NOW), new.times, new.confirmed_by.as_str()), (Look::Fine, 1, "Ben"));
    let g = Graph::new(&gone);
    let still = memory_tools::again(&Now::new(&gone, &g), &r, "Ben", NOW + 1);
    assert_eq!((still.about.len(), still.about[0].name.as_str()), (1, "Order service"));
    // and one that nobody confirmed for more than a year
    let g = Graph::new(&m);
    assert_eq!(Now::new(&m, &g).look(&r, NOW + 366 * DAY), Look::Old);
    // one from elsewhere that says nothing of how it was is taken as it is
    let bare = Memory { about: vec![memory::Seen { id: orders, ..Default::default() }], ..r.clone() };
    assert_eq!(Now::new(&m, &g).look(&bare, NOW), Look::Fine);
}

#[test]
fn a_question_finds_what_comes_closest() {
    let p = sample();
    let (m, g) = (&p.model, Graph::new(&p.model));
    let (now, all) = (Now::new(m, &g), &p.memories);
    let t = all.iter().map(|r| r.confirmed).max().unwrap();
    let ask = |q: &str| memory::recall(m, &now, all, q, None, t, 5).iter().map(|r| all[r.at].id.trim_start_matches("ExploreMemory").to_string()).collect::<Vec<_>>();
    assert_eq!(ask("What happens if a payment times out?").first().unwrap(), "TwicePaid");
    assert_eq!(ask("how many parcels can the carrier take").first().unwrap(), "CarrierLimits");
    assert_eq!(ask("dropping columns of a database").first().unwrap(), "MigrationsTwoSteps");
    assert!(!ask("parcels").contains(&"CarrierLimitsOld".to_string()), "what was replaced isn't told as if it were so");
    assert_eq!(ask("zebra crossing"), Vec::<String>::new());
    assert_eq!(ask("what is the and of"), Vec::<String>::new(), "words that say nothing find nothing");
    let only = memory::recall(m, &now, all, "database", Some(&id(m, "Order service")), t, 5);
    assert!(!only.is_empty() && only.iter().all(|r| memory::is_about(m, &all[r.at], &id(m, "Order service"))));
    // the words of all languages, and names as programs write them
    assert_eq!(memory::words("OrderService uses, 注文!"), [&memory::words("order")[..], &memory::words("service"), &["注".into(), "文".into()]].concat());
    for l in [&["cache", "caches", "cached", "caching"][..], &["retry", "retries", "retried"], &["price", "prices", "priced"], &["drop", "drops", "dropped", "dropping"], &["box", "boxes"], &["query", "queries"], &["call", "called", "calls"], &["process", "processes", "processed"]] {
        let all: BTreeSet<Vec<String>> = l.iter().map(|w| memory::words(w)).collect();
        assert_eq!(all.len(), 1, "{l:?}: {all:?}");
    }
    let twice = [says(&now, "a", "注文は二度", "", &[]), says(&now, "b", "Überweisung prüfen", "", &[])];
    assert_eq!(memory::recall(m, &now, &twice, "注文", None, NOW, 5)[0].at, 0);
    assert_eq!(memory::recall(m, &now, &twice, "überweisung", None, NOW, 5)[0].at, 1);
}

#[test]
fn an_answer_is_only_from_what_was_sent() {
    let p = sample();
    let (m, g) = (&p.model, Graph::new(&p.model));
    let now = Now::new(m, &g);
    let found: Vec<usize> = memory::recall(m, &now, &p.memories, "payment timed out", None, NOW, 8).iter().map(|r| r.at).collect();
    let s = memory_asked::sent(m, &now, &p.memories, &found, "What if a payment times out? Write to ann@example.com", &BTreeSet::new(), NOW);
    assert!(s.text.contains("[1] A pitfall: \"A payment that timed out may still have gone through\"") && !s.text.contains("ann@example.com") && !s.text.contains("]("), "{}", s.text);
    // what's about a domain that's left out stays here
    let all: BTreeSet<Id> = m.domains.keys().cloned().collect();
    let none = memory_asked::sent(m, &now, &p.memories, &found, "x", &all, NOW);
    assert!(none.withheld > 0 && !none.text.contains("gone through"));
    let n = s.sources.len() as u64;
    let a = memory_asked::read(&s, &json!({ "statements": [{ "text": "It may have gone through.", "sources": [1, 1, 99] }, { "text": "Made up.", "sources": [] }, { "text": "Also made up.", "sources": [n + 1] }] }).to_string()).unwrap();
    assert_eq!((a.statements, a.without), (vec![("It may have gone through.".to_string(), vec![1])], 2));
    assert_eq!(memory_asked::read(&s, "```json\n{\"nothing\": true}\n```").unwrap(), memory_asked::Answered::default());
    for bad in ["", "no", "{}", "[1]", "{\"statements\": 5}", "{\"statements\": [{\"text\": 5}]}"] {
        assert!(memory_asked::read(&s, bad).is_none(), "{bad}");
    }
}

#[test]
fn names_lead_to_what_there_is() {
    let p = sample();
    let m = &p.model;
    let names = Names::new(m, &p.memories);
    assert_eq!(names.find(" order  SERVICE "), Leads::To(Kind::Object, id(m, "Order service")));
    assert_eq!(names.find("Store/Order service"), Leads::To(Kind::Object, id(m, "Order service")));
    assert_eq!(names.find("Goods are held for 15 minutes while somebody pays"), Leads::Memory("ExploreMemoryGoodsHoldTime".into()));
    assert!(matches!(names.find("Tell of orders by events"), Leads::To(Kind::Decision, _)));
    assert_eq!(names.find("What nobody wrote"), Leads::Nowhere);
    assert_eq!(memory::names_in("[[a]] [[ A ]] [[b]] [[]] [[ ]] [[c\nd]] [[e [[f]]"), ["a", "b", "f"]);
    let text = memory::linked("See [[Order service]] and [[Later]].", &names, &|n| format!("*{n}*"));
    assert_eq!(text, format!("See [Order service](record:object/{}) and *Later*.", id(m, "Order service")));
    assert_eq!(memory::as_text(m, "See [[Order service]]."), "See Order service.");
    // what's in the brackets can't become something else than a name
    let odd = memory::linked("[[x](https://evil.example)]]", &names, &|n| n.into());
    assert!(!odd.contains("](record") && markdown::parse(&memory::linked("[[Order service]]", &names, &|n| n.into())).len() == 1);
    let many = "[[a]]".repeat(100_000);
    let began = std::time::Instant::now();
    assert_eq!(memory::names_in(&many).len(), 1);
    assert_eq!(memory::names_in(&"[[".repeat(200_000)).len(), 0);
    assert!(began.elapsed().as_secs() < 5);
}

#[test]
fn a_file_keeps_them_and_takes_them_back() {
    let mut p = sample();
    let old = p.memories.clone();
    assert_eq!(Project::parse(&p.to_file()).unwrap().memories, old);
    // without them, a file is what it was before, letter by letter
    (p.memories, p.releases, p.looks, p.dashboards) = Default::default();
    (p.model.contracts, p.model.channels, p.model.documents) = Default::default();
    p.versions.clear();
    p.drafts.clear();
    assert!(p.schema() < 3 && !p.to_file().contains("\"memories\""));
    let mut s = Session::new(p);
    let g = Graph::new(s.current());
    let r = says(&Now::new(s.current(), &g), "a", "One", "", &[]);
    assert!(matches!(s.remember(r.clone(), &Meant::default()).unwrap(), Heard::New(_)));
    assert_eq!(s.project().schema(), 3, "an older app says that it's from a newer version");
    assert_eq!(s.project().revision, s.revision());
    let new = Memory { id: "b".into(), title: "Two".into(), ..r.clone() };
    s.remember(new, &Meant { replaces: Some("a".into()), anyway: false }).unwrap();
    assert_eq!(s.project().memories.iter().filter(|r| r.replaced_by.is_some()).count(), 1);
    // each is one step
    s.undo();
    assert!(s.project().memories.len() == 1 && s.project().memories[0].replaced_by.is_none());
    s.redo();
    assert_eq!(s.project().memories.len(), 2);
    // if the newer one goes, the older one counts again
    s.change_memories("Delete", vec![], &["b".into()]).unwrap();
    assert!(s.project().memories.len() == 1 && s.project().memories[0].replaced_by.is_none());
    s.undo();
    assert_eq!(s.project().memories.iter().find(|r| r.id == "a").unwrap().replaced_by.as_deref(), Some("b"));
    // what an agent noted after a change doesn't get lost by taking that change back
    assert!(s.change_memories("x", vec![Memory { title: String::new(), ..r.clone() }], &[]).is_err());
    let many: Vec<Memory> = (0..memory::MOST_IN_FILE).map(|i| Memory { id: format!("m{i}"), ..r.clone() }).collect();
    assert!(s.change_memories("x", many, &[]).unwrap_err().message.contains("2000"));
}

/// Made ready for a server, they come along without who wrote them and without paths, and what they're about isn't taken to be changed by that.
#[test]
fn for_a_server_what_is_private_is_taken_out() {
    let mut p = sample();
    let orders = id(&p.model, "Order service");
    Arc::make_mut(p.model.objects.get_mut(&orders).unwrap()).description = "The plan is at /home/ann/plans/orders.md".into();
    let g = Graph::new(&p.model);
    let r = { let now = Now::new(&p.model, &g); Memory { text: "See /home/ann/notes/orders.md".into(), session: Some("s".into()), ..says(&now, "a", "x", "", &[orders]) } };
    // one that a server takes in no way isn't counted either
    p.memories = vec![r.clone(), Memory { id: "b".into(), text: "The password is hunter2".into(), ..r }];
    let (out, told) = for_a_server(&p, &[], true).unwrap();
    let r = &out.memories[0];
    assert!(told.memories == 1 && r.author.is_empty() && r.session.is_none() && !r.text.contains("/home/"), "{r:?}");
    let g = Graph::new(&out.model);
    assert_eq!(Now::new(&out.model, &g).look(r, NOW), Look::Fine);
    assert!(for_a_server(&p, &[], false).unwrap().0.memories.is_empty());
    // a copy has none, as it's about to be something else
    assert!(p.duplicate("x", &mut excalidraw_rs::model::new_id, 0).memories.is_empty());
}

#[test]
fn a_page_and_a_report_have_them() {
    let p = sample();
    let (m, g) = (&p.model, Graph::new(&p.model));
    let orders = id(m, "Order service");
    let page = memory::page_of(m, &g, &p.memories, &orders, NOW).unwrap();
    assert!(page.contains("None of it is a rule") && page.contains("Tests use a real database in a container") && !page.contains("PriceRounding"), "{page}");
    assert!(memory::page_of(m, &g, &p.memories, &id(m, "Customer"), NOW).is_none());
    assert!(brief::page(&p, &g, &orders, &Default::default()).is_some());
    let all = memory::chapter(m, &g, &p.memories, None, false, NOW);
    assert_eq!(all.len(), 1 + p.memories.iter().filter(|r| r.replaced_by.is_none()).count());
    let mut r = report::report(m, &g, &Scope::Landscape, true).unwrap();
    r.sections.extend(memory::chapter(m, &g, &p.memories, None, true, NOW));
    let text = r.markdown();
    assert!(text.contains("Memories") && text.contains("A payment that timed out may still have gone through") && !text.contains("Coding agent"), "who wrote it stays out");
    // of a part only what's about it, and without the names of what isn't in there
    let part = excalidraw_rs::architecture::select(m, &Scope::Object(orders)).unwrap().objects;
    let l = memory::chapter(m, &g, &p.memories, Some(&part), true, NOW);
    assert!(l.len() > 1 && l.len() < all.len());
    assert!(format!("{l:?}").contains("something that isn't in here"));
}

// ------------------------------------------------------------------------------- sessions

fn start(m: &Model, all: &[Work], b: Begins, i: &str, t: i64) -> Result<Work, String> {
    work::begin(m, all, &b, i.into(), "An agent", "", t)
}

#[test]
fn a_task_finds_what_it_is_about() {
    let m = sample().model;
    let names = |t: &str| work::found_in(&m, t).iter().map(|o| m.name_of(Kind::Object, o)).collect::<Vec<_>>();
    assert_eq!(names("Add retries to the payment client").first().unwrap(), "Payment client");
    assert_eq!(names("Make the order service faster").first().unwrap(), "Order service");
    assert!(names("The OrderService and the StockService disagree").starts_with(&["Order service".into(), "Stock service".into()]) || names("The OrderService and the StockService disagree").contains(&"Stock service".to_string()));
    assert_eq!(names("Mend orders/src/prices/PriceList.kt").first().unwrap(), "PriceList");
    assert_eq!(names("Write a poem"), Vec::<String>::new());
    assert_eq!(work::find_object(&m, "store / order service").unwrap(), id(&m, "Order service"));
    assert!(work::find_object(&m, "Nothing at all").unwrap_err().contains("nothing called"));
}

#[test]
fn claims_only_advise_unless_somebody_asked_to_be_alone() {
    let m = sample().model;
    let on = |o: &str, alone: bool| Begins { task: "Do it".into(), objects: vec![o.into()], alone, ..Default::default() };
    let a = start(&m, &[], on("Order service", false), "a", NOW).unwrap();
    // somebody else on the same is told of, and can begin
    let b = start(&m, std::slice::from_ref(&a), on("Price check", false), "b", NOW).unwrap();
    assert_eq!(work::others(&m, std::slice::from_ref(&a), &b, NOW), [0], "what's in it is the same place");
    // but not alone, and nobody can begin where somebody is alone
    let e = start(&m, std::slice::from_ref(&a), on("Store", true), "c", NOW).unwrap_err();
    assert!(e.contains("so you can't be there alone"), "{e}");
    let alone = start(&m, &[], on("Order service", true), "d", NOW).unwrap();
    let e = start(&m, std::slice::from_ref(&alone), on("Price check", false), "e", NOW).unwrap_err();
    assert!(e.contains("asked that nobody else does"), "{e}");
    assert!(start(&m, std::slice::from_ref(&alone), on("Picking app", true), "f", NOW).is_ok(), "elsewhere anybody can");
    // after half an hour of silence it's over
    assert!(alone.is_on(NOW + SILENCE) && !alone.is_on(NOW + SILENCE + 1));
    assert!(start(&m, std::slice::from_ref(&alone), on("Price check", false), "e", NOW + SILENCE + 1).is_ok());
    let gone = alone.clone().by_now(NOW + 2 * SILENCE);
    assert_eq!((gone.state, gone.ended), (WorkState::Silent, Some(NOW + SILENCE)));
    // being alone needs a place, and one that's only guessed isn't enough
    assert!(start(&m, &[], Begins { task: "Change the order service".into(), alone: true, ..Default::default() }, "g", NOW).unwrap_err().contains("say where"));
    // the same by files, also such as belong to nothing
    let f = |p: &str, alone: bool| Begins { task: "Do it".into(), files: vec![p.into()], alone, ..Default::default() };
    let a = start(&m, &[], f("docs", true), "a", NOW).unwrap();
    assert!(start(&m, std::slice::from_ref(&a), f("docs/readme.md", false), "b", NOW).is_err());
    assert!(start(&m, std::slice::from_ref(&a), f("docsify/readme.md", false), "b", NOW).is_ok());
    assert!(start(&m, &[], f("../../etc/passwd", false), "b", NOW).is_err());
    // a file says more than what it belongs to, which here is all of the store
    let a = start(&m, &[], f("readme.md", true), "a", NOW).unwrap();
    assert_eq!(a.objects[0].name, "Store");
    for (b, fine) in [(f("orders/src/prices/a.kt", false), true), (f("readme.md", false), false), (on("Price check", false), true), (on("Store", false), false)] {
        assert_eq!(start(&m, std::slice::from_ref(&a), b.clone(), "b", NOW).is_ok(), fine, "{b:?}");
    }
    let a = start(&m, &[], f("orders/src", true), "a", NOW).unwrap();
    for (b, fine) in [(f("orders/src/prices/a.kt", false), false), (f("catalogue/a.kt", false), true), (on("Price check", false), false), (on("Catalogue service", false), true), (on("Order service", false), false)] {
        assert_eq!(start(&m, std::slice::from_ref(&a), b.clone(), "b", NOW).is_ok(), fine, "{b:?}");
    }
    // two files of one component are the same place, as they belong together
    let a = start(&m, &[], f("orders/src/prices/a.kt", true), "a", NOW).unwrap();
    assert!(start(&m, std::slice::from_ref(&a), f("orders/src/prices/b.kt", false), "b", NOW).is_err());
}

#[test]
fn an_end_is_kept_at_what_it_was_about() {
    let p = sample();
    let m = &p.model;
    let w = start(m, &[], Begins { task: "Hold goods for longer".into(), objects: vec!["Goods hold".into()], ..Default::default() }, "a", NOW).unwrap();
    let decision = m.decisions.keys().next().unwrap().clone();
    let e = Ends { summary: "It's **20 minutes** now.".into(), left: vec!["Tell the shops".into(), " ".into()], decisions: vec![decision], memories: vec!["ExploreMemoryGoodsHoldTime".into()], ..Default::default() };
    let done = work::end(m, &w, &e, &p.memories, None, NOW + 5).unwrap();
    assert_eq!((done.state, done.left.len(), done.memories[0].name.as_str()), (WorkState::Done, 1, "Goods are held for 15 minutes while somebody pays"));
    assert!(work::end(m, &w, &Ends { decisions: vec!["nope".into()], ..e.clone() }, &p.memories, None, NOW).is_err());
    assert!(work::end(m, &w, &Ends { memories: vec!["nope".into()], ..e.clone() }, &p.memories, None, NOW).is_err());
    let all = [done];
    assert_eq!(work::came_of(m, &all, &id(m, "Order service"), 3), [0], "also at what it's in");
    assert!(work::came_of(m, &all, &id(m, "Picking app"), 3).is_empty() && work::at_object(m, &all, &id(m, "Goods hold"), NOW).is_empty());
    let given = work::end(m, &w, &Ends { given_up: true, ..Default::default() }, &p.memories, None, NOW + 5).unwrap();
    assert_eq!(given.state, WorkState::GivenUp);
}

#[test]
fn a_briefing_has_what_one_has_to_know() {
    let p = sample();
    let (m, g) = (&p.model, Graph::new(&p.model));
    let other = start(m, &[], Begins { task: "Sort the outbox".into(), objects: vec!["Outbox".into()], ..Default::default() }, "x", NOW).unwrap();
    let w = start(m, std::slice::from_ref(&other), Begins { task: "Retry payments that timed out".into(), files: vec!["orders/src/payment/Client.kt".into(), "orders/src/outbox/Outbox.kt".into()], ..Default::default() }, "y", NOW).unwrap();
    let work = [other, w.clone()];
    let around = Around { memories: &p.memories, work: &work };
    let b = work::briefing(m, &g, around, &w, false, NOW);
    let page = b.page(m, &g, around, NOW);
    for part in ["Payment client", "## Others who work there now", "Sort the outbox", "## Decided", "Tell of orders by events", "## Rules to keep", "No keys in the code", "## Remembered", "may still have gone through", "None of it is a rule"] {
        assert!(page.contains(part), "{part}\n{page}");
    }
    let v = b.told(m, &g, around, NOW);
    assert!(v["others"].as_array().unwrap().len() == 1 && v["objects"][0]["owners"].is_array() && !v["memories"].as_array().unwrap().is_empty());
}

#[test]
fn a_file_is_guarded_by_what_it_breaks() {
    let p = sample();
    let (m, g) = (&p.model, Graph::new(&p.model));
    let repository = m.objects[&id(m, "Order service")].places[0].repository.clone();
    let claim = start(m, &[], Begins { task: "Prices".into(), objects: vec!["Price check".into()], ..Default::default() }, "x", NOW).unwrap();
    let around = Around { memories: &p.memories, work: std::slice::from_ref(&claim) };
    let x = work::guarded(&p, &g, around, &repository, "orders/src/prices/New.kt", &[], NOW);
    assert_eq!((x.claims.len(), x.memories.is_empty(), x.objects), (1, false, vec![id(m, "Price check")]));
    assert!(x.rules.iter().any(|r| m.landscape.rules[r].name == "No keys in the code"));
    assert!(work::guarded(&p, &g, around, &repository, "orders/src/prices/New.kt", &["x".into()], NOW).claims.is_empty(), "one's own isn't told");
    // a key that's new in the file is broken by the change, and one that was there before isn't
    let key = "val apiKey = \"abcdefghijklmnop1234\"\n";
    let judged = |before: Option<&str>, after: &str| { let (a, b) = work::judged(m, &repository, &[], "orders/src/prices/New.kt", before, Some(after)); (a.len(), b.len()) };
    assert_eq!(judged(None, &format!("fun a() {{}}\n{key}")), (1, 0));
    assert_eq!(judged(Some(key), &format!("// moved down\n\n{key}")), (0, 1));
    assert_eq!(judged(Some(key), &format!("{key}{key}")), (1, 1));
    assert_eq!(judged(Some(key), "fun a() {}\n"), (0, 0));
}

// -------------------------------------------------------------------------------- at random

fn any_text(d: &mut Dice) -> String {
    const PARTS: [&str; 22] = ["order", "Orders", "[[", "]]", "[[Order service]]", "[x](record:object/y)", "\n", "```", "**", "12", "13.5", "注文", "ß", "\u{202e}", "\u{0}", "https://example.com/?a=b", "price", "the", "|", "[", "](", "😀"];
    (0..d.below(30)).map(|_| PARTS[d.below(PARTS.len())].to_string() + if d.below(3) == 0 { "" } else { " " }).collect()
}

fn any_memory(m: &Model, d: &mut Dice, i: usize) -> Memory {
    let objects: Vec<&Id> = m.objects.keys().collect();
    let about = (0..d.below(4)).map(|_| memory::Seen { id: if d.below(8) == 0 { "gone".into() } else { objects[d.below(objects.len())].clone() }, name: any_text(d), print: if d.below(2) == 0 { any_text(d) } else { String::new() }, ..Default::default() }).collect();
    let t = [0, i64::MIN, i64::MAX, NOW, NOW - DAY * d.below(900) as i64][d.below(5)];
    Memory {
        id: format!("m{i}"), kind: MemoryKind::ALL[d.below(3)], title: any_text(d), text: any_text(d), about, author: any_text(d), program: d.below(2) == 0, created: t, updated: t, confirmed: t, times: if d.below(9) == 0 { u32::MAX } else { 1 },
        // also rings of them
        replaced_by: (d.below(4) == 0).then(|| format!("m{}", d.below(40))), ..Default::default()
    }
}

/// Whatever somebody puts into a file, nothing breaks by it, and what's said of it agrees with itself.
#[test]
fn nothing_breaks_whatever_they_are() {
    let p = sample();
    let (m, g) = (&p.model, Graph::new(&p.model));
    let names_of = |all: &[Memory]| Names::new(m, all);
    for seed in 0..60 {
        let mut d = Dice::new(seed);
        let all: Vec<Memory> = (0..d.below(40)).map(|i| any_memory(m, &mut d, i)).collect();
        let now = Now::new(m, &g);
        let p = Project { memories: all.clone(), ..p.clone() };
        assert_eq!(Project::parse(&p.to_file()).unwrap().memories, all);
        let q = any_text(&mut d);
        for t in [0, NOW, i64::MAX, i64::MIN] {
            let found = memory::recall(m, &now, &all, &q, None, t, 10);
            assert!(found.len() <= 10 && found.iter().all(|f| f.score.is_finite() && f.score > 0.0 && all[f.at].replaced_by.is_none()) && found.windows(2).all(|w| w[0].score >= w[1].score));
            for r in &all {
                let _ = (now.look(r, t).told(r), memory::told(m, &now, r, t), memory::line(m, &now, r, t, 50));
            }
        }
        // the parts of the list are all of it
        let count = |s: State| Wanted { state: s, ..Default::default() }.of(m, &now, &all, NOW).len();
        assert_eq!(count(State::Current) + count(State::Replaced), all.len());
        assert!(count(State::Look) <= count(State::Current) && count(State::All) == all.len());
        // on the map each is at all it's about, or at the landscape, and nowhere else
        let map = memory::map(m, &all, &(0..all.len()).collect::<Vec<_>>(), &names_of(&all));
        for (i, r) in all.iter().enumerate() {
            let at: usize = map.circles.iter().filter(|c| c.memories.contains(&i)).count();
            let wanted: BTreeSet<&Id> = r.about.iter().map(|s| &s.id).collect();
            assert!(at == wanted.len().max(1) || map.more > 0);
        }
        let _ = (memory::chapter(m, &g, &all, None, seed % 2 == 0, NOW), memory::search(m, &all, &q), memory::page_of(m, &g, &all, &id(m, "Order service"), NOW));
        // what's heard is either kept as one more, or changes what's there, or nothing
        let new = { let mut r = any_memory(m, &mut d, 99); (r.title, r.text) = memory::tidied(&r.title, &r.text); r };
        let meant = Meant { replaces: (d.below(3) == 0).then(|| format!("m{}", d.below(40))), anyway: d.below(2) == 0 };
        match memory::hear(&all, new.clone(), &meant, NOW) {
            Ok(Heard::New(r)) => assert!(r.id == "m99" && r.replaced_by.is_none() && r.times == 0 && meant.replaces.is_none()),
            Ok(Heard::Confirmed(r)) => assert!(all.iter().any(|x| x.id == r.id && x.kind == new.kind)),
            Ok(Heard::InPlaceOf(r, old)) => assert!(r.id == "m99" && old.replaced_by.as_deref() == Some("m99") && Some(old.id) == meant.replaces),
            Ok(Heard::Near(l)) => assert!(!meant.anyway && !l.is_empty() && l.iter().all(|s| (0.0..=1.0).contains(&s.much))),
            Err((_, why)) => assert!(!why.is_empty()),
        }
        // sessions at random
        let mut work: Vec<Work> = vec![];
        for i in 0..d.below(12) {
            let b = Begins { task: any_text(&mut d), objects: (0..d.below(3)).map(|_| if d.below(5) == 0 { any_text(&mut d) } else { m.objects.keys().nth(d.below(m.objects.len())).unwrap().clone() }).collect(), files: (0..d.below(2)).map(|_| any_text(&mut d)).collect(), alone: d.below(4) == 0, ..Default::default() };
            let t = NOW + d.below(40) as i64 * 60_000;
            if let Ok(w) = start(m, &work, b, &format!("w{i}"), t) {
                // nobody is where somebody is alone
                assert!(work::others(m, &work, &w, t).iter().all(|o| !work[*o].alone && !w.alone));
                work.push(w);
            }
        }
        let w = Work { task: q, objects: vec![Named::of("gone", ""), Named::of(id(m, "Store"), "")], ..Default::default() };
        let around = Around { memories: &all, work: &work };
        let b = work::briefing(m, &g, around, &w, false, NOW);
        let page = b.page(m, &g, around, NOW);
        assert!(page.len() < 200_000 && !page.contains('\u{202e}'));
        let _ = b.told(m, &g, around, NOW);
    }
}

/// How long it takes with as many as there can be.
#[test]
fn many_of_them_are_no_burden() {
    let m = scale::project(1000).model;
    let g = Graph::new(&m);
    let mut d = Dice::new(3);
    let words: Vec<String> = (0..600).map(|i| format!("word{i}")).collect();
    let objects: Vec<&Id> = m.objects.values().filter(|o| o.kind != ObjectKind::Root).map(|o| &o.id).collect();
    let all: Vec<Memory> = {
        let now = Now::new(&m, &g);
        (0..memory::MOST_IN_FILE).map(|i| {
            let mut text = |n: usize| (0..n).map(|_| words[d.below(words.len())].as_str()).collect::<Vec<_>>().join(" ");
            let (title, body) = (text(8), text(60));
            says(&now, &format!("m{i}"), &title, &body, &[objects[d.below(objects.len())].clone()])
        }).collect()
    };
    let took = |what: &str, f: &mut dyn FnMut()| { let t = std::time::Instant::now(); f(); let t = t.elapsed(); eprintln!("{what}: {t:?}"); assert!(t.as_secs() < 20, "{what}"); };
    took("whether each is to be looked at", &mut || { let now = Now::new(&m, &g); assert!(all.iter().all(|r| now.look(r, NOW) == Look::Fine)); });
    let now = Now::new(&m, &g);
    took("a question", &mut || assert!(!memory::recall(&m, &now, &all, "word1 word2 word3 and what of word4?", None, NOW, 10).is_empty()));
    took("what's like a new one", &mut || drop(memory::similar(&all, &says(&now, "x", "word1 word2 word3", "word4 word5", &[]), 5)));
    let names = Names::new(&m, &all);
    took("a map", &mut || assert!(memory::map(&m, &all, &(0..all.len()).collect::<Vec<_>>(), &names).more > 0));
    let p = Project { model: m.clone(), memories: all, ..sample() };
    let text = p.to_file();
    took("reading the file", &mut || drop(Project::parse(&text).unwrap()));
    eprintln!("the file: {} KB", text.len() / 1024);
    let mut s = Session::new(p);
    took("a change of the model with them", &mut || { let o = s.current().objects.values().find(|o| o.kind == ObjectKind::App).unwrap().id.clone(); s.run("x", None, vec![Command::Patch { kind: Kind::Object, id: o, fields: json!({ "caption": "x" }).as_object().unwrap().clone() }]).unwrap(); });
}
