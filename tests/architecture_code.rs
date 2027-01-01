//! Where things are in the code, rules, and models in files, in the app with mouse and keyboard. What's worked out for that is in
//! `architecture_code_model.rs`, `architecture_by_hand.rs` and `architecture_from_others.rs`.

mod support;

use excalidraw_rs::app::Ask;
use excalidraw_rs::architecture_ui::code::{Answer, Part};
use excalidraw_rs::architecture_ui::{Format, Giving, TEMPLATES};
use serde_json::json;
use support::*;

/// The example to explore, as anybody has it, with a folder for what the app keeps.
fn explore(name: &str) -> (H, PathBuf) {
    let dir = folder(&format!("code-{name}"));
    let f = dir.join("store.excalipanel");
    std::fs::write(&f, TEMPLATES.iter().find(|t| t.key == "explore").unwrap().instantiate().to_file()).unwrap();
    let mut h = start_in(Some(dir.join("data")), Some(f));
    h.run_steps(5);
    (h, dir)
}

fn files(root: &Path, all: &[(&str, &str)]) {
    for (f, text) in all {
        let p = root.join(f);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
}

/// The two repositories of the store as they are on some computer, with a few things that the model doesn't know, and some that are gone.
fn repositories(dir: &Path) -> (PathBuf, PathBuf) {
    let (shop, warehouse) = (dir.join("shop"), dir.join("warehouse"));
    files(&shop, &[
        (".git/config", "[remote \"origin\"]\n\turl = https://github.com/example/shop.git\n"), (".git/HEAD", "ref: refs/heads/main\n"), (".gitignore", "node_modules\nbuild\n"), ("README.md", "# Shop\n"),
        ("storefront/package.json", "{\"name\":\"storefront\"}"), ("storefront/src/pages/index.tsx", "export {}\n"), ("storefront/src/pages/basket.tsx", "export {}\n"),
        ("catalogue/build.gradle.kts", ""), ("catalogue/src/Goods.kt", "package catalogue\n"), ("catalogue/migrations/001.sql", "create table goods();\n"),
        ("orders/build.gradle.kts", ""), ("orders/src/checkout/Checkout.kt", "package orders.checkout\n"), ("orders/src/payment/PaymentClient.kt", "package orders.payment\n\nval apiKey = \"abcdefgh12345678abcd\"\n"),
        ("orders/src/prices/PriceCheck.kt", "package orders.prices\n"), ("orders/src/prices/PriceList.kt", "package orders.prices\n"), ("orders/src/prices/StoredPrices.kt", "package orders.prices\n"),
        ("orders/src/prices/Basket.kt", "package orders.prices\n"), ("orders/src/prices/Discount.kt", "package orders.prices\n"), ("orders/src/hold/GoodsHold.kt", "package orders.hold\n"),
        ("range-desk/package.json", "{\"name\":\"range-desk\"}"), ("range-desk/src/main.js", ""), ("gift-cards/build.gradle.kts", ""), ("gift-cards/Dockerfile", "FROM scratch\n"), ("gift-cards/src/Cards.kt", ""),
        ("newsletter/package.json", "{\"name\":\"newsletter\"}"), ("newsletter/src/send.ts", ""), ("tools/load-test/package.json", "{}"), ("node_modules/left-pad/package.json", "{}"),
    ]);
    files(&warehouse, &[
        (".git/config", "[remote \"origin\"]\n\turl = git@github.com:example/warehouse.git\n"), ("go.mod", "module example.com/warehouse\n"), ("cmd/intake/main.go", "package main\n"), ("cmd/stock/main.go", "package main\n"),
        ("cmd/labels/main.go", "package main\n"), ("apps/picking/build.gradle.kts", ""), ("apps/picking/src/Main.kt", ""), ("internal/stock/count.go", "package stock\n"),
    ]);
    (shop, warehouse)
}

fn turn(h: &mut H, p: Page) {
    h.state_mut().turn_to(p);
    h.run_steps(4);
}

fn dark(h: &mut H, on: bool) {
    h.state_mut().prefs.dark = on;
    h.run_steps(3);
}

/// Both ways for the docs.
fn shots(h: &mut H, name: &str) {
    shot(h, name);
    dark(h, true);
    shot(h, &format!("{name}-dark"));
    dark(h, false);
}

fn begins(h: &H, start: &str) -> Pos2 {
    let start = start.to_string();
    let l: Vec<_> = h.get_all(egui_kittest::kittest::By::new().label_contains(&start)).filter(|n| egui_kittest::kittest::NodeT::accesskit_node(n).label().is_some_and(|l| l.starts_with(&start))).map(|n| n.rect()).collect();
    l.first().unwrap_or_else(|| panic!("nothing begins with {start}")).center()
}

fn choose_folder(h: &mut H, p: &Path) {
    let ctx = h.ctx.clone();
    h.state_mut().answered_for_tests(&ctx, Ask::CodeFolder, p.into());
    h.state_mut().finish_looking();
    h.run_steps(5);
}

fn number(h: &mut H) -> (usize, usize) {
    let a = h.state_mut().code_against().expect("it was looked through");
    (a.found, a.counted)
}

/// D01: the folders are held against the model, what's missing is proposed, and what isn't to be in there is said.
#[test]
fn the_code_is_held_against_the_model() {
    let (mut h, dir) = explore("against");
    let (shop, warehouse) = repositories(&dir);
    let before = model(&h);
    turn(&mut h, Page::Code);
    assert!(h.query_by_label_contains("Choose the folder of a repository").is_some());
    shot(&mut h, "790-before-a-folder-is-chosen");
    // which repository it is is told by where it comes from
    choose_folder(&mut h, &shop);
    choose_folder(&mut h, &warehouse);
    assert_eq!(h.state().code_folders().len(), 2);
    assert_eq!(model(&h), before, "nothing about the folders is in the project");
    let text = h.state().session().unwrap().text();
    assert!(!text.contains(dir.to_str().unwrap()));
    let (found, counted) = number(&mut h);
    assert!(found > 14 && counted > found, "{found} of {counted}");
    shots(&mut h, "791-the-code-against-the-model");

    // the outbox isn't where it says
    let p = begins(&h, "Store / Order service / Outbox");
    click(&mut h, p);
    assert!(h.query_by_label_contains("shop: orders/src/outbox/Outbox.kt:14, Nothing is there any more").is_some());
    shot(&mut h, "792-something-that-is-gone");
    push(&mut h, "It was removed");
    h.run_steps(3);
    assert_eq!(object(&h, "Outbox").status, Status::Removed);
    assert_eq!(number(&mut h).1, counted - 1, "it isn't counted any more");
    h.state_mut().undo();
    h.run_steps(2);

    // what isn't in the model
    let p = begins(&h, "Not in the model");
    click(&mut h, p);
    h.run_steps(3);
    let new: Vec<String> = h.state_mut().code_against().unwrap().new.iter().map(|n| n.path.clone()).collect();
    assert!(new.contains(&"gift-cards".into()) && new.contains(&"newsletter".into()) && !new.iter().any(|n| n.contains("load-test") || n.contains("node_modules")), "{new:?}");
    let p = begins(&h, "Newsletter");
    click(&mut h, p);
    shot(&mut h, "793-what-the-model-does-not-have");
    push(&mut h, "Propose it");
    h.run_steps(5);
    let s = h.state().session().unwrap();
    let d = s.project().drafts.last().unwrap();
    assert_eq!(d.name, "Newsletter from the code");
    let o = d.model.objects.values().find(|o| o.name == "Newsletter").unwrap();
    assert_eq!((o.kind, o.status, &*o.places[0].path), (ObjectKind::App, Status::Live, "newsletter"));
    assert!(!s.project().model.objects.values().any(|o| o.name == "Newsletter"), "only the proposal has it");
    shot(&mut h, "794-proposed-from-the-code");
    h.state_mut().show_state(Showing::Current);

    // the other one stays out, with a reason
    turn(&mut h, Page::Code);
    let p = begins(&h, "Gift cards");
    click(&mut h, p);
    push(&mut h, "Why it isn't in there");
    write(&mut h, "It's only a trial");
    push(&mut h, "Leave out");
    h.run_steps(3);
    let m = model(&h);
    assert!(m.landscape.code.passed.iter().any(|(k, p)| k.ends_with(":gift-cards") && p.reason == "It's only a trial"));
    assert!(!h.state_mut().code_against().unwrap().new.iter().any(|n| n.path.starts_with("gift-cards")));

    // the number of today
    push(&mut h, "Keep today's number");
    h.run_steps(3);
    assert_eq!(model(&h).landscape.code.days.len(), 6);
    assert!(h.query_by_label("Keep today's number").is_none(), "it's there already");

    // another start knows the folders again
    leave(&mut h);
    let mut h = start_in(Some(dir.join("data")), Some(dir.join("store.excalipanel")));
    h.run_steps(5);
    assert_eq!(h.state().code_folders().len(), 2);
}

/// What was only found by its name keeps the place, and undoing takes that back.
#[test]
fn places_are_kept_and_said() {
    let (mut h, dir) = explore("places");
    let (shop, _) = repositories(&dir);
    turn(&mut h, Page::Code);
    choose_folder(&mut h, &shop);
    h.state_mut().architecture.code.part = Part::Found;
    h.run_steps(3);
    let hold = object(&h, "Goods hold");
    assert!(hold.places.is_empty());
    let p = begins(&h, "Store / Order service / Goods hold");
    click(&mut h, p);
    let p = begins(&h, "Keep where they were found");
    click(&mut h, p);
    h.run_steps(3);
    assert!(object(&h, "Goods hold").places[0].path.starts_with("orders/src/hold"));
    h.state_mut().undo();
    h.run_steps(3);
    assert!(object(&h, "Goods hold").places.is_empty());

    // by hand, at the object itself, with names that go on from what's typed
    turn(&mut h, Page::Objects);
    // one that runs somewhere has the same name, and no place of its own
    let index = |h: &H| model(h).objects.values().find(|o| o.name == "Goods index" && o.of.is_none()).unwrap().clone();
    let id = index(&h).id.clone();
    h.state_mut().show_row(Kind::Object, &id);
    h.run_steps(5);
    // as far down as it has to be, as more can stand below
    let down = |h: &mut H| {
        h.event(Event::PointerMoved(Pos2::new(1010.0, 600.0)));
        for _ in 0..40 {
            if h.query_all_by_label("Say where it is").any(|n| n.rect().bottom() < 800.0) {
                break;
            }
            h.event(Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, -80.0), phase: egui::TouchPhase::Move, modifiers: NONE, source: egui::MouseWheelSource::Unknown });
            h.run_steps(12);
        }
    };
    down(&mut h);
    push(&mut h, "Say where it is");
    h.run_steps(20);
    write(&mut h, "catalogue/");
    h.run_steps(3);
    shot(&mut h, "795-where-something-is");
    push(&mut h, "src");
    h.run_steps(3);
    push(&mut h, "Save");
    h.run_steps(3);
    assert_eq!(index(&h).places[0].path, "catalogue/src");
    down(&mut h);
    // it leads nowhere out of the repository
    push(&mut h, "Say where it is");
    let label = "A folder or a file, from the top of the repository on";
    retype(&mut h, label, "../../etc");
    assert!(h.query_by_label_contains("It begins at the top of the repository").is_some());
    press(&mut h, Key::Escape);
}

/// G22: files that are gone are told of, and pages on the web only once somebody asks for them.
#[test]
fn links_that_lead_nowhere() {
    let (mut h, dir) = explore("links");
    let (shop, _) = repositories(&dir);
    let store = model(&h).objects.values().find(|o| o.name == "Storefront" && !o.kind.is_deployed()).unwrap().id.clone();
    let links = json!([{ "id": "l1", "name": "Notes", "url": "/nowhere/notes/storefront.md" }, { "id": "l2", "name": "Handbook", "url": "https://docs.example.com/storefront" }, { "id": "l3", "name": "Old", "url": "https://docs.example.com/gone" }]);
    let add = Command::Patch { kind: Kind::Object, id: store, fields: json!({ "links": links }).as_object().unwrap().clone() };
    assert!(h.state_mut().carry_out("Links", vec![add]));
    turn(&mut h, Page::Code);
    choose_folder(&mut h, &shop);
    h.state_mut().architecture.code.part = Part::Links;
    h.run_steps(3);
    let seen = |h: &H, s: &str| h.query_all_by_label_contains(s).count();
    assert_eq!((seen(&h, "A file on this computer"), seen(&h, "A place in the code")), (1, 1));
    assert!(h.query_by_label_contains("links lead to docs.example.com").is_some());
    assert!(h.state().architecture.code.answers.is_empty(), "nobody asked");
    h.state_mut().web_said(&[("https://docs.example.com/storefront", Answer::There), ("https://docs.example.com/gone", Answer::Gone)]);
    h.run_steps(3);
    assert_eq!(seen(&h, "Nothing there, or only for whoever is signed in"), 1);
    shots(&mut h, "796-links-that-lead-nowhere");
}

/// D02: a rule is made with what it finds in sight, kept, broken, left as it is, and marked on a diagram.
#[test]
fn rules_are_made_and_seen() {
    let (mut h, dir) = explore("rules");
    turn(&mut h, Page::Rules);
    assert!(h.query_by_label_contains("Kept: 2, broken: 2").is_some());
    let p = begins(&h, "Pages only use services");
    click(&mut h, p);
    assert!(h.query_by_label_contains("“Store / Storefront” uses “Store / Goods index”").is_some());
    shots(&mut h, "797-a-rule-and-what-it-finds");

    // a new one, which isn't there before it's added
    let n = model(&h).landscape.rules.len();
    push(&mut h, "New rule");
    h.run_steps(3);
    write(&mut h, "Everything has a caption");
    assert_eq!(model(&h).landscape.rules.len(), n);
    push(&mut h, "Owner");
    push(&mut h, "Caption");
    h.run_steps(3);
    assert!(h.query_by_label("Nothing. It's kept.").is_some());
    shot(&mut h, "798-a-new-rule");
    // another page doesn't lose it
    turn(&mut h, Page::Objects);
    turn(&mut h, Page::Rules);
    push(&mut h, "Add it");
    h.run_steps(3);
    let m = model(&h);
    let new = m.landscape.rules.values().find(|r| r.name == "Everything has a caption").unwrap();
    assert_eq!(new.order, 7.0);

    // what's typed is kept once something else is chosen
    retype(&mut h, "Name", "Everything of ours has a caption");
    let p = begins(&h, "Nothing new with what is on hold");
    click(&mut h, p);
    h.run_steps(3);
    assert!(model(&h).landscape.rules.values().any(|r| r.name == "Everything of ours has a caption"));

    // from a collection, only what isn't there yet
    push(&mut h, "From a collection…");
    h.run_steps(5);
    shot(&mut h, "799-collections-of-rules");
    press(&mut h, Key::Escape);

    // beside the findings
    turn(&mut h, Page::Findings);
    let p = begins(&h, "Broken rules");
    click(&mut h, p);
    h.run_steps(3);
    let p = begins(&h, "Medium: “Store / Storefront” uses");
    click(&mut h, p);
    h.run_steps(3);
    shots(&mut h, "800-what-breaks-the-rules");
    push(&mut h, "Why it's fine this way");
    write(&mut h, "The index was made for pages");
    push(&mut h, "Leave it");
    h.run_steps(3);
    let m = model(&h);
    let r = m.landscape.rules.values().find(|r| r.name == "Pages only use services").unwrap();
    assert_eq!(r.except.values().next().unwrap().reason, "The index was made for pages");
    assert!(!h.state_mut().breaches_here().iter().any(|b| b.except.is_none() && r.name == m.landscape.rules[&b.rule].name));
    h.state_mut().undo();
    h.run_steps(3);

    // and on a diagram
    let caption = m.landscape.rules.iter().find(|r| r.1.name == "Everything of ours has a caption").unwrap().0.clone();
    let off = Command::Patch { kind: Kind::Landscape, id: m.landscape.id.clone(), fields: json!({ "rules": { caption: { "off": true } } }).as_object().unwrap().clone() };
    assert!(h.state_mut().carry_out("Off", vec![off]));
    show(&mut h, "Inside the store");
    h.state_mut().architecture.rules.marks = true;
    h.state_mut().canvas.reset();
    h.run_steps(8);
    assert_eq!(h.state().architecture.rules.marked.len(), 1);
    shots(&mut h, "801-marked-on-a-diagram");

    // with the code of it
    let (shop, _) = repositories(&dir);
    choose_folder(&mut h, &shop);
    turn(&mut h, Page::Rules);
    let p = begins(&h, "No keys in the code");
    click(&mut h, p);
    h.run_steps(3);
    assert!(h.query_by_label_contains("orders/src/payment/PaymentClient.kt").is_some());
    shots(&mut h, "802-a-rule-about-the-code");
}

/// Nothing is written only by looking at it, and pages that others only look at have no way to change anything.
#[test]
fn looking_changes_nothing() {
    let (mut h, dir) = explore("looking");
    let (shop, _) = repositories(&dir);
    choose_folder(&mut h, &shop);
    let (before, revision) = (model(&h), h.state().session().unwrap().project().revision);
    let rules: Vec<Id> = before.landscape.rules.keys().cloned().collect();
    for p in [Page::Code, Page::Rules, Page::Findings] {
        turn(&mut h, p);
        for part in [Part::Missing, Part::New, Part::Links, Part::Found] {
            h.state_mut().architecture.code.part = part;
            h.state_mut().architecture.findings.rules = part == Part::New;
            h.run_steps(3);
        }
    }
    turn(&mut h, Page::Rules);
    for r in &rules {
        let p = begins(&h, &before.landscape.rules[r].name);
        click(&mut h, p);
        h.run_steps(2);
    }
    assert_eq!(model(&h), before);
    assert_eq!(h.state().session().unwrap().project().revision, revision);
    h.state_mut().view = true;
    for p in [Page::Code, Page::Rules, Page::Findings] {
        turn(&mut h, p);
        for no in ["New rule", "Add a repository…", "Keep today's number", "Add it", "Leave it"] {
            assert!(h.query_by_label(no).is_none(), "{p:?} {no}");
        }
    }
}

/// D03 and D04: files are chosen, what they'd do is shown, and they go back out.
#[test]
fn models_come_from_files_and_go_there() {
    let (mut h, dir) = explore("files");
    // all of it by hand, changed in an editor
    let given = h.state().given(&Giving::new(Scope::Landscape, Format::ByHand)).unwrap();
    let text = String::from_utf8(given).unwrap();
    assert!(text.starts_with("excalipanel: 1") || text.contains("\nexcalipanel: 1"));
    let f = dir.join("architecture.yaml");
    std::fs::write(&f, text.replace("Turns baskets into orders", "Makes orders of baskets")).unwrap();
    let ctx = h.ctx.clone();
    h.state_mut().import_file(&ctx, &f);
    h.run_steps(5);
    let found = h.state().architecture.importing.found().unwrap();
    assert!(found.issues.is_empty(), "{:?}", found.issues);
    let changed: Vec<_> = found.rows.iter().filter(|r| r.action != Action::Keep).map(|r| r.name.clone()).collect();
    assert_eq!(changed, ["Order service"]);
    shot(&mut h, "803-by-hand-and-back");
    push(&mut h, "Import");
    h.run_steps(5);
    assert!(model(&h).objects.values().any(|o| o.name == "Order service" && o.caption == "Makes orders of baskets"));

    // of another tool, in several files
    let other = dir.join("other");
    files(&other, &[
        ("workspace.dsl", "workspace \"Parcels\" {\n  model {\n    driver = person \"Driver\"\n    parcels = softwareSystem \"Parcels\" {\n      !include parts/apps.dsl\n    }\n    driver -> app \"Scans with\"\n    !script groovy {\n      println 1\n    }\n  }\n  views {\n    container parcels {\n      include *\n      autolayout lr\n    }\n  }\n}\n"),
        ("parts/apps.dsl", "app = container \"Driver app\" \"Scans parcels\" \"Kotlin\"\nroutes = container \"Routes\" \"Plans the day\" \"Go\"\napp -> routes \"Asks for the next stop\"\n"),
    ]);
    h.state_mut().import_file(&ctx, &other.join("workspace.dsl"));
    h.run_steps(5);
    assert!(h.query_by_label("Read as a file of Structurizr").is_some());
    assert!(h.query_by_label("The file that's seen").is_some(), "both can be looked at");
    let found = h.state().architecture.importing.found().unwrap();
    assert!(found.issues.is_empty() && found.notes.iter().any(|n| n.message.contains("script")), "{:?} {:?}", found.issues, found.notes);
    shot(&mut h, "804-from-another-tool");
    push(&mut h, "Import");
    h.run_steps(5);
    assert_eq!(object(&h, "Driver app").kind, ObjectKind::App);
    // again, it's all there already
    h.state_mut().import_file(&ctx, &other.join("workspace.dsl"));
    h.run_steps(5);
    assert!(h.query_by_label("All of it is here already.").is_some());

    // what's wrong says where
    let bad = dir.join("bad.yaml");
    std::fs::write(&bad, "excalipanel: 1\nsystems:\n  Shop:\n    uses:\n      Nowhere: asks\n").unwrap();
    h.state_mut().import_file(&ctx, &bad);
    h.run_steps(5);
    let wrong = &h.state().architecture.importing.found().unwrap().issues;
    assert_eq!((wrong.len(), &*wrong[0].file, wrong[0].line), (1, "bad.yaml", Some(5)), "{wrong:?}");
    shot(&mut h, "806-what-is-wrong-and-where");

    // out again
    h.state_mut().ask_give(Some(Scope::Landscape), Some(Format::Structurizr));
    h.run_steps(4);
    shot(&mut h, "805-export-for-others");
}

/// What AI apps ask is answered from the last look.
#[test]
fn ai_apps_can_compare() {
    let (mut h, dir) = explore("ai");
    let (shop, _) = repositories(&dir);
    let ctx = h.ctx.clone();
    let project = h.state().session().unwrap().project().id.clone();
    let ask = |h: &mut H| h.state_mut().do_for(&ctx, "compare_with_code", &json!({ "project": project }), "Test").unwrap();
    assert_eq!(ask(&mut h)["state"], "no-folders");
    choose_folder(&mut h, &shop);
    let v = ask(&mut h);
    assert_eq!(v["state"], "done", "{v}");
    assert!(v["not_in_the_model"].as_array().unwrap().iter().any(|n| n["path"] == "gift-cards"));
    assert!(!v.to_string().contains(dir.to_str().unwrap()), "where it is on this computer is nobody's business");
    let r = h.state_mut().do_for(&ctx, "check_rules", &json!({ "project": project }), "Test").unwrap();
    assert_eq!(r["total"], 3);
    let r = h.state_mut().do_for(&ctx, "find_by_code", &json!({ "project": project, "repository": "shop", "path": "orders/src/checkout/Checkout.kt" }), "Test").unwrap();
    assert_eq!(r["objects"][0]["name"], "Checkout");
    let id = object(&h, "Order service").id.clone();
    let r = h.state_mut().do_for(&ctx, "get_brief", &json!({ "project": project, "object": id }), "Test").unwrap();
    assert!(r["page"].as_str().unwrap().contains("Order service"));
}
