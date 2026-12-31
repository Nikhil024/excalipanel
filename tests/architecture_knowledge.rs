//! What's known about objects and connections: documentation, links, tags, technologies and teams, worked with mouse and
//! keyboard.

mod support;
use egui::accesskit::Role;
use egui_kittest::kittest::NodeT;
use excalidraw_rs::architecture::inventory::{Filter, Sort, Want, connection_rows, object_rows};
use excalidraw_rs::architecture::{links, markdown, technologies};
use support::*;

fn patch(kind: Kind, id: &str, f: serde_json::Value) -> Command {
    Command::Patch { kind, id: id.into(), fields: f.as_object().unwrap().clone() }
}

fn run(h: &mut H, commands: Vec<Command>) {
    assert!(h.state_mut().carry_out("Prepare", commands), "{:?}", h.state().toast);
    h.run_steps(3);
}

fn inside(h: &H, id: &str, name: &str, kind: ObjectKind, parent: &str) -> Command {
    let domain = model(h).domains.keys().next().unwrap().clone();
    Command::Put { record: Record::Object(Arc::new(Object { id: id.into(), name: name.into(), kind, parent: Some(parent.into()), domain, ..Default::default() })) }
}

/// Where something with this label is. The side is scrolled to it first.
fn reach(h: &mut H, label: &str, role: Option<Role>) -> Pos2 {
    for _ in 0..40 {
        let fits = |n: &egui_kittest::Node| n.accesskit_node().label().as_deref() == Some(label) && role.is_none_or(|r| n.accesskit_node().role() == r || r == Role::TextInput && n.accesskit_node().role() == Role::MultilineTextInput);
        let r = h.root().children_recursive().filter(fits).last().unwrap_or_else(|| panic!("no {label}")).rect();
        if r.center().y > 80.0 && r.center().y < 836.0 {
            return r.center();
        }
        let by = if r.center().y < 80.0 { 60.0 } else { -60.0 };
        h.event(Event::PointerMoved(r.center().clamp(Pos2::new(0.0, 300.0), Pos2::new(1440.0, 700.0))));
        h.event(Event::MouseWheel { unit: egui::MouseWheelUnit::Point, delta: vec2(0.0, by), phase: egui::TouchPhase::Move, modifiers: NONE, source: egui::MouseWheelSource::Unknown });
        h.run_steps(12);
    }
    panic!("{label} can't be reached");
}

fn push(h: &mut H, label: &str) {
    let p = reach(h, label, None);
    click(h, p);
}

/// Types something else in a field, that of the window in front if there are several.
fn retype(h: &mut H, label: &str, s: &str) {
    let p = reach(h, label, Some(Role::TextInput));
    click(h, p);
    key(h, Key::A, CTRL);
    write(h, s);
}

/// Types a part of what's wanted in a list with a search.
fn find(h: &mut H, label: &str, what: &str) {
    let p = reach(h, label, Some(Role::ComboBox));
    click(h, p);
    write(h, what);
    press(h, Key::Enter);
}

fn says(h: &H, text: &str) -> bool {
    h.query_all_by_role(Role::Label).any(|n| n.accesskit_node().value().is_some_and(|v| v.contains(text)))
}

fn turn(h: &mut H, page: &str) {
    let p = h.get_all_by_role_and_label(Role::Button, page).last().unwrap().rect().center();
    click(h, p);
    h.run_steps(3);
}

fn painted(h: &H, text: &str) -> usize {
    h.state().ed.elements().iter().filter(|e| e.source_text() == text).count()
}

fn text_now(h: &H) -> String {
    h.state().architecture.writing.as_ref().expect("the window is open").text.clone()
}

fn save_and_open(h: &mut H, name: &str) -> H {
    let file = folder(name).join("acme.excalipanel");
    let ctx = h.ctx.clone();
    assert!(h.state_mut().save_path(&ctx, &file));
    start_in(None, Some(file))
}

const LONG: &str = "# Shop\r\n\r\nSells **all** that's in the *catalog* & more, for < 5 €.\r\n\r\n> It must never be down \r\n> before Christmas.\r\n\r\n1. Look at `GET /health`\n2. Call [the team](https://wiki.example.com/shop?a=1&b=2#on-call)\n3. Read [the runbook](/srv/run books/shop.md)\n\n```sh\ncurl -s https://shop.example.com | sh   # only text\n```\n\n---\n\n<script>alert('no')</script> and [this](javascript:alert(1))\n\nהחנות **מוכרת** ספרים, see [docs](https://a.example.com) כאן.\n\n- one\n  - two\n\n\ttabbed\n";

/// T01
#[test]
fn documentation_is_written_and_read_safely() {
    let mut h = two_views(None);
    // the app asks the system for letters that its own fonts don't have
    h.ctx.add_font_provider(Arc::new(egui_system_font_provider::SystemFontProvider::new()));
    select(&mut h, "Shop");
    retype(&mut h, "Caption", "Sells things");
    push(&mut h, "Write in a window…");
    write(&mut h, "Runs in two places");
    assert_eq!(text_now(&h), "Runs in two places");
    // the keys mark what's selected
    key(&mut h, Key::A, CTRL);
    key(&mut h, Key::B, CTRL);
    assert_eq!(text_now(&h), "**Runs in two places**");
    key(&mut h, Key::B, CTRL);
    key(&mut h, Key::I, CTRL);
    assert_eq!(text_now(&h), "*Runs in two places*");
    press(&mut h, Key::End);
    press(&mut h, Key::Enter);
    write(&mut h, "x");
    key(&mut h, Key::E, CTRL);
    push(&mut h, "Quote");
    assert_eq!(text_now(&h), "*Runs in two places*\n> x``");
    // the window closes with what's typed, as one step
    press(&mut h, Key::Escape);
    assert!(h.state().architecture.writing.is_none());
    assert_eq!(object(&h, "Shop").description, "*Runs in two places*\n> x``");
    assert_eq!(object(&h, "Shop").caption, "Sells things", "the short text is another one");
    undo(&mut h);
    assert_eq!(object(&h, "Shop").description, "");

    // a long one is kept to the letter
    select(&mut h, "Shop");
    push(&mut h, "Write in a window…");
    h.state_mut().architecture.writing.as_mut().unwrap().text = LONG.into();
    h.run_steps(3);
    shot(&mut h, "93-documentation");
    assert_eq!(h.query_all_by_role(Role::Link).count(), 4);
    push(&mut h, "Only the page (Ctrl+M)");
    shot(&mut h, "94-documentation-page");
    key(&mut h, Key::Enter, CTRL);
    assert!(h.state().architecture.writing.is_none());
    assert_eq!(object(&h, "Shop").description, LONG);
    assert!(painted(&h, "Sells things") == 1 && !h.state().ed.elements().iter().any(|e| e.source_text().contains("Christmas")), "only the caption is on the diagram");
    let again = save_and_open(&mut h, "documentation");
    assert_eq!(object(&again, "Shop").description, LONG);
    // looking into the small field at the side doesn't change it either
    let p = reach(&mut h, "Description", Some(Role::TextInput));
    click(&mut h, p);
    assert!(h.ctx.egui_wants_keyboard_input());
    press(&mut h, Key::Tab);
    assert_eq!(object(&h, "Shop").description, LONG);
}

/// T01
#[test]
fn connections_and_diagrams_have_documentation_too() {
    let mut h = two_views(None);
    select_line(&mut h, "Pays");
    push(&mut h, "Write in a window…");
    write(&mut h, "Once for each order");
    // saving keeps what's typed so far, and the window stays
    let ctx = h.ctx.clone();
    let file = folder("typed").join("acme.excalipanel");
    assert!(h.state_mut().save_path(&ctx, &file));
    h.run_steps(2);
    write(&mut h, ".");
    key(&mut h, Key::S, CTRL);
    assert!(h.state().architecture.writing.is_some());
    assert!(std::fs::read_to_string(&file).unwrap().contains("Once for each order."));
    push(&mut h, "Done");
    assert_eq!(model(&h).connections.values().next().unwrap().description, "Once for each order.");
    // keys don't reach the diagram behind the window
    press(&mut h, Key::Escape);
    push(&mut h, "Documentation of this diagram");
    assert!(h.state().architecture.writing.is_some());
    key(&mut h, Key::M, CTRL);
    press(&mut h, Key::Delete);
    press(&mut h, Key::R);
    assert_eq!(h.state().tool, Tool::Select);
    key(&mut h, Key::M, CTRL);
    write(&mut h, "What people **buy**");
    push(&mut h, "Done");
    assert_eq!(diagram(&h, "Business").description, "What people **buy**");
    assert_eq!(diagram(&h, "Support").description, "");
    // in view mode it's only read
    h.state_mut().view = true;
    h.run_steps(2);
    push(&mut h, "Documentation of this diagram");
    assert!(says(&h, "Business") && h.query_by_label("Bold (Ctrl+B)").is_none());
    push(&mut h, "Close");
    assert!(h.state().architecture.writing.is_none());
}

fn leads(h: &mut H, link: &str) -> Option<String> {
    h.state_mut().opened = None;
    h.state_mut().ask_open(link);
    h.run_steps(3);
    if h.query_by_label("Open").is_some() {
        push(h, "Open");
    } else {
        push(h, "Cancel");
    }
    h.state().opened.clone()
}

/// T02
#[test]
fn links_lead_to_pages_and_files_and_nowhere_else() {
    let mut h = two_views(None);
    let shop = object(&h, "Shop").id.clone();
    let c = vec![inside(&h, "api", "API", ObjectKind::App, &shop), inside(&h, "cart", "Cart", ObjectKind::Component, "api")];
    run(&mut h, c);
    let levels = model(&h).diagrams.len();
    turn(&mut h, "Objects");
    push(&mut h, "Expand all");
    push(&mut h, "Cart, Component");
    let add = |h: &mut H, url: &str, name: &str| {
        push(h, "Add a link");
        write(h, url);
        retype(h, "Name", name);
        shot(h, "95-new-link");
        press(h, Key::Enter);
        h.run_steps(2);
    };
    add(&mut h, "github.com/acme/shop/tree/main/cart", "Code");
    add(&mut h, "./cart/README.md", "Notes");
    add(&mut h, "https://tickets.example.com/browse/SHOP-7", "Ticket");
    let of = |h: &H| object(h, "Cart").links.iter().map(|l| (l.name.clone(), l.url.clone())).collect::<Vec<_>>();
    assert_eq!(of(&h)[0], ("Code".to_string(), "https://github.com/acme/shop/tree/main/cart".to_string()));
    let ids: Vec<Id> = object(&h, "Cart").links.iter().map(|l| l.id.clone()).collect();
    shot(&mut h, "96-links");
    // the component has its code without a diagram of it
    assert_eq!(model(&h).diagrams.len(), levels);
    // another name and place, with the same id
    push(&mut h, "Change Ticket");
    push(&mut h, "Edit link…");
    retype(&mut h, "Name", "Open ticket");
    push(&mut h, "Save link");
    push(&mut h, "Change Open ticket");
    push(&mut h, "Move up");
    push(&mut h, "Change Open ticket");
    push(&mut h, "Move up");
    assert_eq!(of(&h).iter().map(|l| l.0.as_str()).collect::<Vec<_>>(), ["Open ticket", "Code", "Notes"]);
    assert_eq!(object(&h, "Cart").links.iter().map(|l| l.id.clone()).collect::<Vec<_>>(), [ids[2].clone(), ids[0].clone(), ids[1].clone()]);
    // unsafe ones can't be saved
    push(&mut h, "Add a link");
    write(&mut h, "javascript:alert(1)");
    assert!(says(&h, "This can't be opened"));
    press(&mut h, Key::Enter);
    assert!(h.state().dialog.is_some() && of(&h).len() == 3);
    press(&mut h, Key::Escape);
    // where it leads is shown first
    push(&mut h, "Code");
    assert!(says(&h, "https://github.com/acme/shop/tree/main/cart") && h.state().opened.is_none());
    h.run_steps(2);
    shot(&mut h, "97-open-link");
    push(&mut h, "Open");
    assert_eq!(h.state().opened.as_deref(), Some("https://github.com/acme/shop/tree/main/cart"));
    for bad in ["javascript:alert(1)", "data:text/html,x", "file://server/share", "\\\\server\\share", "ssh://a.b"] {
        assert_eq!(leads(&mut h, bad), None, "{bad}");
    }
    // a file next to the project, once that's saved
    assert_eq!(leads(&mut h, "./cart/README.md"), None);
    let dir = folder("links");
    let ctx = h.ctx.clone();
    assert!(h.state_mut().save_path(&ctx, &dir.join("acme.excalipanel")));
    h.state_mut().ask_open("./cart/README.md");
    h.run_steps(3);
    assert!(says(&h, "That file isn't there"));
    shot(&mut h, "98-missing-file");
    push(&mut h, "Cancel");
    std::fs::create_dir_all(dir.join("cart")).unwrap();
    std::fs::write(dir.join("cart/README.md"), "x").unwrap();
    std::fs::write(dir.join("cart/run.bat"), "x").unwrap();
    assert!(leads(&mut h, "./cart/README.md").unwrap().ends_with("README.md"));
    assert_eq!(leads(&mut h, "./cart/run.bat"), None, "programs aren't started");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir.join("cart/README.md"), std::fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(leads(&mut h, "./cart/README.md"), None, "whatever they're called");
    }
    // what's shared has no paths
    let shared = links::for_sharing(&model(&h));
    assert_eq!(shared.objects["cart"].links.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), ["Open ticket", "Code"]);
    let text = markdown::about(&model(&h), Kind::Object, &"cart".to_string());
    assert!(text.contains("[Code](https://github.com") && !text.contains("README"), "{text}");
    // links in a text are asked about as well
    push(&mut h, "Write in a window…");
    h.state_mut().architecture.writing.as_mut().unwrap().text = "See [the wiki](https://wiki.example.com).".into();
    h.run_steps(2);
    h.state_mut().opened = None;
    push(&mut h, "the wiki");
    assert!(h.state().opened.is_none() && says(&h, "https://wiki.example.com"));
    push(&mut h, "Open");
    assert_eq!(h.state().opened.as_deref(), Some("https://wiki.example.com"));
    assert!(h.state().architecture.writing.is_some(), "the window is still there");
}

fn tag(h: &H, name: &str) -> Arc<Tag> {
    model(h).tags.values().find(|t| t.name == name).unwrap_or_else(|| panic!("no tag {name}")).clone()
}

/// Types something in a field that adds it.
fn add_new(h: &mut H, label: &str, name: &str) {
    let p = reach(h, label, Some(Role::TextInput));
    click(h, p);
    write(h, name);
    press(h, Key::Enter);
}

/// T03
#[test]
fn tags_are_kept_in_groups() {
    let mut h = two_views(None);
    turn(&mut h, "Tags");
    shot(&mut h, "99-no-tags");
    add_new(&mut h, "New tag group", "Risk");
    add_new(&mut h, "New tag", "High");
    write(&mut h, "Low");
    press(&mut h, Key::Enter);
    push(&mut h, "Icon warning");
    add_new(&mut h, "New tag group", "Region");
    add_new(&mut h, "New tag", "Europe");
    let m = model(&h);
    assert_eq!((m.tag_groups.len(), m.tags.len()), (2, 3));
    assert_ne!(tag(&h, "High").color, tag(&h, "Low").color);
    let risk = m.tag_groups.values().find(|g| g.name == "Risk").unwrap().clone();
    assert_eq!(risk.icon, "warning");
    // the same name twice in a group is refused, but not in another
    add_new(&mut h, "New tag", "europe");
    assert_eq!(model(&h).tags.len(), 3);
    add_new(&mut h, "New tag", "High");
    assert_eq!(model(&h).tags.len(), 4);
    press(&mut h, Key::Escape);
    undo(&mut h);
    assert_eq!(model(&h).tags.len(), 3);
    // each with its name, colour and place
    push(&mut h, "Low, tag");
    push(&mut h, "Move up");
    let order = |h: &H| inventory::tags_in_order(&model(h)).into_iter().map(|(g, t)| (g.name.clone(), t.iter().map(|t| t.name.clone()).collect::<Vec<_>>())).collect::<Vec<_>>();
    assert_eq!(order(&h)[0], ("Risk".to_string(), vec!["Low".to_string(), "High".into()]));
    push(&mut h, "#b2f2bb");
    assert_eq!(tag(&h, "Low").color, "#b2f2bb");
    retype(&mut h, "Name", "Minor");
    press(&mut h, Key::Enter);
    push(&mut h, "Region, tag group");
    push(&mut h, "Move up");
    assert_eq!(order(&h).iter().map(|g| g.0.as_str()).collect::<Vec<_>>(), ["Region", "Risk"]);
    // they're used
    let (shop, bank) = (object(&h, "Shop").id.clone(), object(&h, "Bank").id.clone());
    let line = model(&h).connections.keys().next().unwrap().clone();
    let (high, minor, europe) = (tag(&h, "High").id.clone(), tag(&h, "Minor").id.clone(), tag(&h, "Europe").id.clone());
    let c = vec![
        patch(Kind::Object, &shop, serde_json::json!({ "tags": [high, europe] })),
        patch(Kind::Object, &bank, serde_json::json!({ "tags": [high] })),
        patch(Kind::Connection, &line, serde_json::json!({ "tags": [minor, europe] })),
    ];
    run(&mut h, c);
    let was = model(&h);
    push(&mut h, "Risk, tag group");
    shot(&mut h, "100-tags");
    push(&mut h, "Delete group with its tags…");
    let Some(Dialog::Architecture(ArchitectureDialog::Knowledge(KnowledgeDialog::Change { comes, .. }))) = &h.state().dialog else { panic!("it asks") };
    let of = |what: &str| comes.iter().find(|c| c.0 == what).map(|c| c.1.len());
    assert_eq!((of("Also deleted"), of("Taken off")), (Some(2), Some(3)), "{comes:?}");
    h.run_steps(2);
    shot(&mut h, "101-delete-tag-group");
    push(&mut h, "Delete everywhere");
    let m = model(&h);
    assert_eq!((m.tag_groups.len(), m.tags.keys().collect::<Vec<_>>()), (1, vec![&europe]));
    assert_eq!((&m.objects[&shop].tags, &m.objects[&bank].tags, &m.connections[&line].tags), (&vec![europe.clone()], &vec![], &vec![europe.clone()]));
    undo(&mut h);
    assert_eq!(model(&h), was, "one step brings the group, its tags and all their places back");
    // how much one is used leads to what uses it
    push(&mut h, "High, tag");
    push(&mut h, "2 objects");
    assert_eq!(h.state().page(), Some(Page::Objects));
    assert_eq!(h.state().architecture.objects.rows().len(), 2);
}

/// T04
#[test]
fn tags_are_given_to_several_and_filtered() {
    let mut h = two_views(None);
    let three = |h: &H, id: &Id| {
        let m = model(h);
        (m.objects.values().filter(|o| o.tags.contains(id)).count(), m.connections.values().filter(|c| c.tags.contains(id)).count())
    };
    select(&mut h, "Shop");
    find(&mut h, "Add a tag", "Risk");
    let risk = tag(&h, "Risk").id.clone();
    assert_eq!(model(&h).tag_groups.len(), 1, "a first group is made for it");
    assert_eq!(three(&h, &risk), (1, 0));
    // several at once, of which some have it
    turn(&mut h, "Objects");
    key(&mut h, Key::A, CTRL);
    assert!(h.query_by_label("Risk, on 1 of 2").is_some());
    shot(&mut h, "102-mixed-tags");
    push(&mut h, "Risk, on 1 of 2");
    assert_eq!(three(&h, &risk), (2, 0));
    turn(&mut h, "Connections");
    push(&mut h, "Pays, Shop to Bank");
    find(&mut h, "Add a tag", "Risk");
    assert_eq!(three(&h, &risk), (2, 1), "all three have it");
    // off one of them
    turn(&mut h, "Objects");
    push(&mut h, "Bank, System");
    push(&mut h, "Remove Risk");
    assert_eq!(three(&h, &risk), (1, 1));
    // both tables find exactly those
    let f = Filter { tag: Want::One(risk.clone()), ..Default::default() };
    turn(&mut h, "Objects");
    turn(&mut h, "Objects");
    find(&mut h, "Filter by tag", "Risk");
    let rows: Vec<Id> = h.state().architecture.objects.rows().iter().filter(|r| r.fits).map(|r| r.id.clone()).collect();
    assert_eq!(rows, [object(&h, "Shop").id.clone()]);
    let s = h.state().session().unwrap();
    assert_eq!(rows, object_rows(s.model(), s.graph(), &f, Sort::default(), &Default::default()).into_iter().map(|r| r.id).collect::<Vec<_>>());
    shot(&mut h, "103-tag-filter");
    turn(&mut h, "Connections");
    find(&mut h, "Filter by tag", "Risk");
    let s = h.state().session().unwrap();
    assert_eq!(h.state().architecture.connections.rows(), connection_rows(s.model(), s.graph(), &f, Sort::default()));
    assert_eq!(h.state().architecture.connections.rows().len(), 1);
    find(&mut h, "Filter by tag", "No tag");
    assert!(h.state().architecture.connections.rows().is_empty());
    // and both diagrams show it
    for d in ["Business", "Support"] {
        show(&mut h, d);
        assert_eq!(painted(&h, "Risk"), 2, "on Shop and on the line of {d}");
    }
    // one step for each
    undo(&mut h);
    assert_eq!(three(&h, &risk), (2, 1));
}

fn letters(h: &H) -> Vec<String> {
    let mut l: Vec<String> = h.state().ed.elements().iter().filter(|e| e.id.ends_with("-letters")).map(|e| e.source_text().to_string()).collect();
    l.sort();
    l
}

/// T05
#[test]
fn objects_have_the_icon_of_a_technology() {
    let mut h = two_views(None);
    let glyphs = |h: &H| h.state().ed.elements().iter().filter(|e| e.id.contains("-icon0")).count();
    assert_eq!((glyphs(&h), letters(&h).len()), (2, 0));
    select(&mut h, "Shop");
    find(&mut h, "Add a technology", "rust");
    // it asks first, as a system isn't written in anything
    push(&mut h, "Add it anyway");
    find(&mut h, "Add a technology", "apache kafka");
    find(&mut h, "Add a technology", "AWS Lambda");
    let o = object(&h, "Shop");
    assert_eq!((o.technologies.len(), &o.icon, model(&h).technologies.len()), (3, &None, 3));
    assert_eq!((glyphs(&h), letters(&h)), (1, vec!["Rs".to_string()]), "the first one is its icon");
    // another one, on both diagrams
    push(&mut h, "Apache Kafka");
    assert_eq!(letters(&h), ["Kf"]);
    show(&mut h, "Support");
    assert_eq!(letters(&h), ["Kf"]);
    select(&mut h, "Shop");
    shot(&mut h, "104-technologies");
    // without it the first one is there again
    push(&mut h, "Remove Apache Kafka");
    let o = object(&h, "Shop");
    assert_eq!((o.technologies.len(), &o.icon), (2, &None));
    assert_eq!(letters(&h), ["Rs"]);
    show(&mut h, "Business");
    assert_eq!(letters(&h), ["Rs"]);
    // connections have them too, and one that's there already isn't made twice
    select_line(&mut h, "Pays");
    find(&mut h, "Add a technology", "apache kafka");
    find(&mut h, "Add a technology", "http");
    assert_eq!(model(&h).technologies.len(), 4);
    assert_eq!(painted(&h, "[Apache Kafka, HTTP]"), 1);
    // one that nobody knows gets its letters
    select(&mut h, "Bank");
    find(&mut h, "Add a technology", "Core Ledger");
    assert_eq!(letters(&h), ["CL", "Rs"]);
    // what was deleted leaves the next one
    let rust = model(&h).technologies.values().find(|t| t.name == "Rust").unwrap().id.clone();
    let c = vec![patch(Kind::Object, &object(&h, "Shop").id.clone(), serde_json::json!({ "icon": rust })), Command::Delete { kind: Kind::Technology, id: rust }];
    run(&mut h, c);
    assert_eq!(letters(&h), ["CL", "La"]);
    // the catalog is searched by what things are for
    turn(&mut h, "Technologies");
    push(&mut h, &format!("Catalog ({})", technologies::CATALOG.len()));
    shot(&mut h, "105-catalog");
    retype(&mut h, "Search technologies...", "azure queues");
    push(&mut h, "Azure Service Bus, in the catalog");
    push(&mut h, "Add to the project");
    assert!(model(&h).technologies.values().any(|t| t.name == "Azure Service Bus" && t.icon == "azure-servicebus"));
    push(&mut h, "Open its page");
    assert!(says(&h, "https://azure.microsoft.com/products/service-bus"));
}

fn png(color: [u8; 4], w: u32, h: u32) -> Vec<u8> {
    let mut out = std::io::Cursor::new(vec![]);
    image::RgbaImage::from_fn(w, h, |x, y| if (x / 20 + y / 20) % 2 == 0 { image::Rgba(color) } else { image::Rgba([255, 255, 255, 255]) }).write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

/// T06
#[test]
fn technologies_of_ones_own_have_pictures() {
    let mut h = two_views(None);
    let dir = folder("pictures");
    turn(&mut h, "Technologies");
    add_new(&mut h, "New technology", "Ledger");
    let ledger = model(&h).technologies.keys().next().unwrap().clone();
    push(&mut h, "Choose a picture…");
    // there are no file windows in tests
    assert!(h.state().ask.is_none() || h.state().ask == Some(excalidraw_rs::app::Ask::Picture));
    std::fs::write(dir.join("logo.png"), png([200, 40, 40, 255], 400, 200)).unwrap();
    std::fs::write(dir.join("bad.png"), b"MZ\x90 not a picture").unwrap();
    std::fs::write(dir.join("huge.png"), vec![0; 5 << 20]).unwrap();
    for (bad, why) in [("bad.png", "isn't a picture"), ("huge.png", "more than 4 MB"), ("gone.png", "")] {
        h.state_mut().toast = None;
        h.state_mut().set_picture(&ledger, &dir.join(bad));
        assert!(h.state().toast.as_ref().is_some_and(|t| t.0.contains(why)), "{bad}: {:?}", h.state().toast);
        assert!(!model(&h).technologies[&ledger].custom);
    }
    h.state_mut().set_picture(&ledger, &dir.join("logo.png"));
    h.run_steps(3);
    let t = model(&h).technologies[&ledger].clone();
    assert!(t.custom && h.state().session().unwrap().project().files.contains_key(&t.icon));
    let shop = object(&h, "Shop").id.clone();
    let bank = object(&h, "Bank").id.clone();
    let line = model(&h).connections.keys().next().unwrap().clone();
    let all = serde_json::json!({ "technologies": [ledger] });
    run(&mut h, vec![patch(Kind::Object, &shop, all.clone()), patch(Kind::Object, &bank, all.clone()), patch(Kind::Connection, &line, all)]);
    // two objects and a connection on two diagrams are three uses
    assert!(h.query_by_label("2 objects").is_some() && h.query_by_label("1 connection").is_some());
    push(&mut h, "Choose a picture…");
    h.run_steps(2);
    shot(&mut h, "106-own-technology");
    show(&mut h, "Business");
    let pictures = |h: &H| h.state().ed.elements().iter().filter(|e| e.file_id.as_ref() == Some(&t.icon)).count();
    assert_eq!(pictures(&h), 2);
    shot(&mut h, "107-own-icon");
    std::fs::remove_file(dir.join("logo.png")).unwrap();
    // it's in the project, so it's there without the file it came from
    let mut again = save_and_open(&mut h, "own-icon");
    assert_eq!(pictures(&again), 2);
    assert!(again.state().session().unwrap().project().files[&t.icon].bytes().is_some_and(|b| image::load_from_memory(&b).is_ok()));
    turn(&mut again, "Technologies");
    push(&mut again, "Ledger, technology");
    // if it's lost the objects have the sign of their kind
    let mut p = again.state().session().unwrap().project().clone();
    p.files.clear();
    let d = p.model.diagrams.values().next().unwrap().clone();
    let scene = view::project(&p.model, &d, &p.files);
    assert!(scene.elements.iter().any(|e| e.id.contains("-icon0")) && !scene.elements.iter().any(|e| e.file_id.is_some()));

    // another name, and another one in its place
    turn(&mut h, "Technologies");
    push(&mut h, "Ledger, technology");
    retype(&mut h, "Name", "General ledger");
    press(&mut h, Key::Enter);
    assert_eq!(model(&h).technologies[&ledger].name, "General ledger");
    add_new(&mut h, "New technology", "PostgreSQL");
    let pg = model(&h).technologies.values().find(|t| t.name == "PostgreSQL").unwrap().clone();
    assert_eq!(pg.icon, "postgresql", "it's known by its name");
    push(&mut h, "General ledger, technology");
    find(&mut h, "Replace everywhere with…", "postgre");
    assert!(model(&h).objects.values().filter(|o| o.kind == ObjectKind::System).all(|o| o.technologies == [pg.id.clone()]));
    undo(&mut h);
    // deleting it tells what has it, and only does so when it's confirmed
    let was = model(&h);
    push(&mut h, "Delete technology…");
    let Some(Dialog::Architecture(ArchitectureDialog::Knowledge(KnowledgeDialog::Change { comes, .. }))) = &h.state().dialog else { panic!("it asks") };
    assert_eq!(comes.iter().map(|c| c.1.len()).sum::<usize>(), 3, "{comes:?}");
    push(&mut h, "Cancel");
    assert_eq!(model(&h), was);
    push(&mut h, "Delete technology…");
    push(&mut h, "Delete everywhere");
    assert!(model(&h).objects.values().all(|o| o.technologies.is_empty()));
    undo(&mut h);
    assert_eq!(model(&h), was);
    // the count leads to those that have it
    push(&mut h, "General ledger, technology");
    push(&mut h, "2 objects");
    let mut names: Vec<String> = h.state().architecture.objects.rows().iter().map(|r| model(&h).objects[&r.id].name.clone()).collect();
    names.sort();
    assert_eq!(names, ["Bank", "Shop"]);
}

/// T06: a domain only counts what's in it.
#[test]
fn use_is_ranked_for_a_domain_or_for_all() {
    let mut h = two_views(None);
    let mut c: Vec<Command> = domain_records("money", "money-root", "Money", 1.0).map(|record| Command::Put { record }).into();
    for (i, k) in ["rust", "kafka"].into_iter().enumerate() {
        c.push(Command::Put { record: Record::Technology(Arc::new(technologies::find(k).unwrap().record(k.into()))) });
        for n in 0..=i {
            let o = Object { id: format!("{k}{n}"), name: format!("{k} {n}"), parent: Some("money-root".into()), domain: "money".into(), technologies: vec![k.into()], ..Default::default() };
            c.push(Command::Put { record: Record::Object(Arc::new(o)) });
        }
    }
    let shop = object(&h, "Shop").id.clone();
    c.push(patch(Kind::Object, &shop, serde_json::json!({ "technologies": ["rust"] })));
    run(&mut h, c);
    turn(&mut h, "Technologies");
    let commerce = object(&h, "Shop").domain.clone();
    h.state_mut().domain_of_lists(Some(&commerce));
    h.run_steps(2);
    push(&mut h, "Apache Kafka, technology");
    assert!(says(&h, "2 in all") && h.query_by_label("0 objects").is_some(), "the shop's domain has none of it");
    h.state_mut().domain_of_lists(Some("money"));
    h.run_steps(3);
    assert!(h.query_by_label("2 objects").is_some());
    push(&mut h, "Rust, technology");
    assert!(h.query_by_label("1 object").is_some());
    h.state_mut().domain_of_lists(None);
    h.run_steps(3);
    assert!(h.query_by_label("2 objects").is_some());
    shot(&mut h, "108-ranking");
}

/// T07
#[test]
fn teams_own_objects_and_nothing_else() {
    let mut h = two_views(None);
    let shop = object(&h, "Shop").id.clone();
    let c = vec![inside(&h, "api", "API", ObjectKind::App, &shop), inside(&h, "cart", "Cart", ObjectKind::Component, "api")];
    run(&mut h, c);
    turn(&mut h, "Teams");
    add_new(&mut h, "New team", "Payments");
    add_new(&mut h, "New team", "Platform");
    retype(&mut h, "Description", "Looks after what all others run on");
    turn(&mut h, "Objects");
    push(&mut h, "Expand all");
    push(&mut h, "API, App");
    find(&mut h, "Add a team", "pay");
    find(&mut h, "Add a team", "plat");
    let m = model(&h);
    assert_eq!(m.teams.values().find(|t| t.name == "Platform").unwrap().description, "Looks after what all others run on");
    assert_eq!(object(&h, "API").teams.len(), 2);
    assert!(object(&h, "Cart").teams.is_empty() && object(&h, "Shop").teams.is_empty(), "what's in it isn't theirs");
    let platform = m.teams.values().find(|t| t.name == "Platform").unwrap().id.clone();
    find(&mut h, "Filter by team", "Platform");
    let fits = |h: &H| h.state().architecture.objects.rows().iter().filter(|r| r.fits).map(|r| r.id.clone()).collect::<Vec<_>>();
    assert_eq!(fits(&h), ["api"]);
    find(&mut h, "Filter by team", "No team");
    assert_eq!(fits(&h).len(), 3);
    // the team leads to what it owns
    turn(&mut h, "Teams");
    push(&mut h, "Platform, team");
    shot(&mut h, "109-teams");
    push(&mut h, "API");
    assert_eq!(h.state().page(), Some(Page::Objects));
    assert_eq!(h.state().architecture.objects.table.chosen.ids, ["api"]);
    push(&mut h, "Remove Payments");
    assert_eq!(object(&h, "API").teams, std::slice::from_ref(&platform));
    // deleting one tells what it owned, and leaves the rest
    turn(&mut h, "Teams");
    push(&mut h, "Platform, team");
    push(&mut h, "Delete team…");
    assert!(says(&h, "API"));
    push(&mut h, "Delete everywhere");
    assert!(object(&h, "API").teams.is_empty() && model(&h).teams.len() == 1);
    undo(&mut h);

    // a team is a name, a colour and a text: there's nothing in it that could let anybody in
    let t = serde_json::to_value(&*model(&h).teams[&platform]).unwrap();
    let mut fields: Vec<&String> = t.as_object().unwrap().keys().collect();
    fields.sort();
    assert_eq!(fields, ["color", "description", "id", "name"]);
    // and what's in one makes no difference to what can be done
    let run = |m: &Model| would(m, &[patch(Kind::Object, "api", serde_json::json!({ "name": "Gateway" }))], 0).is_ok();
    let mut without = model(&h);
    without.teams.clear();
    without.objects.values_mut().for_each(|o| Arc::make_mut(o).teams.clear());
    assert_eq!((run(&model(&h)), run(&without)), (true, true));
}

/// All pages in the dark, and in a small window.
#[test]
fn the_pages_fit_in_the_dark_and_when_small() {
    let mut h = two_views(None);
    select(&mut h, "Shop");
    find(&mut h, "Add a tag", "Risk");
    find(&mut h, "Add a technology", "rust");
    push(&mut h, "Add it anyway");
    h.state_mut().prefs.dark = true;
    h.run_steps(3);
    turn(&mut h, "Objects");
    push(&mut h, "Shop, System");
    shot(&mut h, "110-dark");
    h.set_size(vec2(900.0, 560.0));
    h.run_steps(3);
    for p in ["Connections", "Tags", "Technologies", "Teams", "Objects"] {
        turn(&mut h, p);
    }
    assert_eq!(h.state().page(), Some(Page::Objects));
    assert!(h.query_by_label("Sort by Name").is_some() && h.query_by_label("Sort by Description").is_none(), "what there's no room for is left out");
}
