//! What another product documents and shared landscapes didn't have (G18, G19 and G39 to G43 in the second backlog), in the real app
//! with the real server.

#[path = "../../tests/support/mod.rs"]
mod app;
mod desk;
mod support;
use app::Queryable;
use egui_kittest::kittest::NodeT;
use desk::{at_a_computer, is_quiet, model, open, team, until};
use excalidraw_rs::architecture::Kind;
use excalidraw_rs::architecture_ui::Page;
use serde_json::{Value, json};
use support::patch;

fn says(h: &app::H, text: &str) -> bool {
    h.query_all_by_label_contains(text).count() > 0
}

/// G39 and G40: how many comments are open is in the bar of a diagram, and one that's pinned is read without a click.
#[test]
fn open_comments_are_counted_and_pinned_ones_are_read() {
    let t = team("gaps-comments");
    let c = t.ben.open(&t.l);
    let (business, shop, bank) = (c.id("Business"), c.id("Shop"), c.id("Bank"));
    let mut made = vec![];
    for (o, k, s) in [(&shop, "inaccuracy", "The shop has moved to another region since, ask Ann for the new address before you change this"), (&bank, "question", "Which bank?")] {
        let v = json!({ "id": excalidraw_rs::model::new_id(), "anchor": { "diagram": business, "object": o, "x": 0.2, "y": 0.3 }, "category": k, "text": s });
        let r = t.ann.send("POST", &format!("/landscapes/{}/threads", t.l), Some(v)).ok();
        made.push(r["id"].as_str().unwrap().to_string());
    }
    let mut ben = at_a_computer(&t.s, "Ben", None);
    open(&mut ben, &t.s, &t.l);
    app::show(&mut ben, "Business");
    until(&mut ben, "what people say", |h| h.state().shared().unwrap().talk.threads.len() == 2);
    assert!(!says(&ben, "Pinned:"));
    t.ann.send("PATCH", &format!("/landscapes/{}/threads/{}", t.l, made[0]), Some(json!({ "pinned": true }))).ok();
    until(&mut ben, "the pin", |h| says(h, "Pinned: The shop has moved"));
    app::push(&mut ben, "2 open comments on this diagram");
    ben.run_steps(3);
    app::shot(&mut ben, "688-open-on-this-diagram");
    app::push(&mut ben, "Which bank?");
    ben.run_steps(3);
    assert_eq!(ben.state().architecture.comments.open.as_ref(), Some(&made[1]));
    app::push(&mut ben, "Resolve");
    until(&mut ben, "being settled", |h| says(h, "1 open comment on this diagram"));
    // two on the same thing don't cover each other
    let v = json!({ "id": excalidraw_rs::model::new_id(), "anchor": { "diagram": business, "object": shop, "x": 0.6, "y": 0.6 }, "category": "idea", "text": "Two shops could share this one" });
    let second = t.ann.send("POST", &format!("/landscapes/{}/threads", t.l), Some(v)).ok()["id"].as_str().unwrap().to_string();
    t.ann.send("PATCH", &format!("/landscapes/{}/threads/{second}", t.l), Some(json!({ "pinned": true }))).ok();
    until(&mut ben, "the second", |h| says(h, "Pinned: Two shops"));
    let rect = |t: &str| ben.query_all_by_label_contains(t).next().unwrap().rect();
    assert!(!rect("Pinned: Two shops").intersects(rect("Pinned: The shop")));
    app::shot(&mut ben, "687-a-pinned-comment");
    t.ann.send("DELETE", &format!("/landscapes/{}/threads/{second}", t.l), None);
    until(&mut ben, "that it's gone", |h| !says(h, "Pinned: Two shops"));
    // the text leads to the whole of it
    let at = ben.get_all_by_label_contains("Pinned: The shop").next().unwrap().rect().center();
    app::click(&mut ben, at);
    ben.run_steps(3);
    assert_eq!(ben.state().architecture.comments.open.as_ref(), Some(&made[0]));
    // on another diagram there are none
    app::show(&mut ben, "Support");
    assert!(!says(&ben, "open comment"));
}

fn page(h: &mut app::H, p: Page) {
    h.state_mut().turn_to(p);
    h.run_steps(4);
}

/// Everything there is of one list with a name, by how far down it is.
fn below(h: &app::H, begins: &str) -> Vec<String> {
    let mut all: Vec<(f32, f32, String)> = h.query_all_by(|n| n.label().is_some_and(|l| l.starts_with(begins))).map(|n| (n.rect().top(), n.rect().left(), n.accesskit_node().label().unwrap())).collect();
    all.sort_by(|a, b| (a.0, a.1).partial_cmp(&(b.0, b.1)).unwrap());
    all.into_iter().map(|a| a.2).collect()
}

/// G18: what's pinned is so for everybody on a shared landscape. Whoever may change it says what, others see it.
#[test]
fn pins_are_for_everybody() {
    let t = team("gaps-pins");
    let vic = t.s.browser_user("Vic");
    t.s.join(&t.o, &vic, "viewer", "view");
    let c = t.ben.open(&t.l);
    let (business, support) = (c.id("Business"), c.id("Support"));
    let at = |rest: &str| format!("/landscapes/{}/pins{rest}", t.l);
    assert_eq!(vic.get(&at("")).ok(), json!([]));
    // over HTTP: who may, what's there, and in which order
    assert_eq!(vic.send("PUT", &at(&format!("/{business}")), Some(json!({}))).status, 403);
    assert_eq!(t.ben.send("PUT", &at("/nothing"), Some(json!({}))).status, 404);
    let stranger = t.s.browser_user("Dan");
    assert_eq!((stranger.get(&at("")).status, stranger.send("PUT", &at(&format!("/{business}")), Some(json!({}))).status), (404, 404));
    let (mut ben, mut vic_at) = (at_a_computer(&t.s, "Ben", None), at_a_computer(&t.s, "Vic", None));
    for h in [&mut ben, &mut vic_at] {
        open(h, &t.s, &t.l);
        until(h, "the pins", |h| h.state().shared().unwrap().pins.is_some());
        page(h, Page::Overview);
        assert!(says(h, "For everybody here"));
    }
    ben.state_mut().toggle_pin(&support);
    assert!(ben.state().is_pinned(&support), "at once");
    until(&mut vic_at, "the pin", |h| h.state().is_pinned(&support));
    ben.state_mut().toggle_pin(&business);
    until(&mut vic_at, "the other pin", |h| h.state().pins() == [support.clone(), business.clone()]);
    vic_at.run_steps(5);
    app::shot(&mut vic_at, "697-pinned-for-everybody");
    // it isn't in the landscape, and is no change of it
    assert!(!vic_at.state().session().unwrap().text().contains("pins"));
    let seq = t.ann.open(&t.l).seq;
    assert_eq!(t.ann.send("PUT", &at(&format!("/{business}")), Some(json!({ "before": support }))).ok(), json!([business, support]));
    assert_eq!(t.ann.open(&t.l).seq, seq);
    until(&mut ben, "the order", |h| h.state().pins() == [business.clone(), support.clone()]);
    // whoever only looks has nothing to pin with
    vic_at.state_mut().toggle_pin(&support);
    vic_at.run_steps(3);
    assert!(vic_at.state().is_pinned(&support) && says(&vic_at, "You aren't allowed"));
    assert!(vic_at.query_all_by_label_contains("Unpin").count() == 0);
    // what's deleted is no longer among them once something else is pinned
    assert!(desk::step(&mut ben, "Delete Support", vec![excalidraw_rs::architecture::Command::Delete { kind: Kind::Diagram, id: support.clone() }]));
    until(&mut ben, "being sent", is_quiet);
    let flow = model(&ben).flows.keys().next().unwrap().clone();
    assert_eq!(t.ann.send("PUT", &at(&format!("/{flow}")), Some(json!({}))).ok(), json!([business, flow]));
    assert_eq!(t.ann.send("DELETE", &at(&format!("/{business}")), None).ok(), json!([flow]));
    // a file keeps its own
    ben.state_mut().new_project("Mine", "Main", "First");
    ben.run_steps(3);
    let first = ben.state().diagram().unwrap().id.clone();
    ben.state_mut().toggle_pin(&first);
    assert_eq!(ben.state().pins(), [first]);
}

/// G19 and G15: what everybody opened and changed is on the overview, for a time, and orders the diagrams.
#[test]
fn the_overview_has_what_everybody_did() {
    let t = team("gaps-everybody");
    let c = t.ann.open(&t.l);
    let (business, support) = (c.id("Business"), c.id("Support"));
    let seen = |u: &support::User, d: &str| assert_eq!(u.send("POST", &format!("/landscapes/{}/views", t.l), Some(json!({ "item": d }))).status, 204);
    seen(&t.ann, &support);
    let place = c.p.model.diagrams[&support].placements.keys().next().unwrap().clone();
    for x in 1..4 {
        t.ann.open(&t.l).does(vec![patch(Kind::Diagram, &support, json!({ "placements": { &place: { "x": f64::from(x) } } }))]).ok();
    }
    let mut ben = at_a_computer(&t.s, "Ben", None);
    open(&mut ben, &t.s, &t.l);
    app::show(&mut ben, "Support");
    app::show(&mut ben, "Business");
    // the server has to have heard of both
    let counted = |id: &str| t.ann.get(&format!("/organizations/{}/activity", t.o)).ok()["viewed"].as_array().unwrap().iter().find(|u| u["id"] == *id).map_or(0, |u| u["views"].as_i64().unwrap());
    until(&mut ben, "being counted", |_| counted(&support) == 2 && counted(&business) == 1);
    page(&mut ben, Page::Overview);
    until(&mut ben, "what everybody did", |h| says(h, "By everybody"));
    ben.run_steps(3);
    assert_eq!(below(&ben, "Opened: ")[0], "Opened: Support, Opened: 2, by 2 people");
    assert!(below(&ben, "Changed: ")[0].starts_with("Changed: Support, Changed: 3"), "{:?}", below(&ben, "Changed: "));
    app::shot(&mut ben, "698-what-everybody-did");
}

/// G42 and G43: a team unfolds to the people in it, admins say who that is, and somebody is invited without leaving.
#[test]
fn teams_have_people_and_others_are_invited() {
    let t = team("gaps-people");
    let made = t.ann.send("POST", &format!("/organizations/{}/teams", t.o), Some(json!({ "name": "Shop team", "color": "#2f9e44", "description": "" }))).ok();
    let id = made["id"].as_str().unwrap().to_string();
    t.ann.send("PUT", &format!("/organizations/{}/teams/{id}/members/{}", t.o, t.ben.id), Some(json!({})));
    let shop = t.ann.open(&t.l).id("Shop");
    let mut ann = at_a_computer(&t.s, "Ann", None);
    open(&mut ann, &t.s, &t.l);
    app::show(&mut ann, "Business");
    until(&mut ann, "the teams", |h| h.state().shared().unwrap().teams.iter().any(|t| t.id == id));
    let record = ann.state().shared().unwrap().teams.iter().find(|t| t.id == id).cloned().unwrap();
    assert!(desk::step(&mut ann, "Give it to them", vec![
        excalidraw_rs::architecture::Command::Put { record: excalidraw_rs::architecture::Record::Team(std::sync::Arc::new(record)) },
        patch(Kind::Object, &shop, json!({ "teams": [id] })),
    ]));
    // all of the side is to be seen
    ann.set_size(app::vec2(1500.0, 1150.0));
    app::select(&mut ann, "Shop");
    app::push(&mut ann, "Shop team");
    until(&mut ann, "who's in it", |h| says(h, "Copy the address of Ben"));
    ann.run_steps(3);
    app::shot(&mut ann, "699-who-is-in-a-team");
    // an admin says who's in it
    page(&mut ann, Page::Teams);
    app::push(&mut ann, "Shop team, team");
    until(&mut ann, "the people", |h| says(h, "Take Ben out of the team"));
    app::push(&mut ann, "Take Ben out of the team");
    until(&mut ann, "nobody", |h| says(h, "Nobody is in it yet"));
    let members = || t.ann.get(&format!("/organizations/{}/teams", t.o)).ok().as_array().unwrap().iter().find(|x| x["id"] == *id).unwrap()["members"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap().to_string()).collect::<Vec<_>>();
    assert!(members().is_empty());
    let r = ann.get_all_by_role_and_label(egui::accesskit::Role::ComboBox, "Add somebody to the team").last().unwrap().rect();
    app::click(&mut ann, r.center());
    app::write(&mut ann, "ann");
    app::press(&mut ann, egui::Key::Enter);
    until(&mut ann, "Ann in it", |h| says(h, "Take Ann out of the team"));
    assert_eq!(members(), ["Ann"]);
    // whoever is no admin sees who's in it, but no addresses
    let mut ben = at_a_computer(&t.s, "Ben", None);
    open(&mut ben, &t.s, &t.l);
    page(&mut ben, Page::Teams);
    until(&mut ben, "the team", |h| h.query_by_label("Shop team, team").is_some());
    app::push(&mut ben, "Shop team, team");
    until(&mut ben, "who's in it", |h| h.query_by_label("Ann").is_some() || says(h, "Ann"));
    assert!(!says(&ben, "Copy the address") && !says(&ben, "out of the team"));
    // inviting: an admin does, and an editor only if the organization lets them
    ben.state_mut().ask_invite();
    ben.run_steps(3);
    assert!(ben.state().dialog.is_none() && says(&ben, "You aren't allowed"));
    ann.state_mut().ask_invite();
    ann.run_steps(3);
    app::write(&mut ann, "eve@example.com");
    app::press(&mut ann, egui::Key::Enter);
    until(&mut ann, "the invitation", |h| says(h, "eve@example.com is invited"));
    let all: Value = t.ann.get(&format!("/organizations/{}/invitations", t.o)).ok();
    let one = &all.as_array().unwrap()[0];
    assert_eq!((one["email"].as_str(), one["role"].as_str(), one["everywhere"].as_str(), one["grants"][&t.l].as_str()), (Some("eve@example.com"), Some("viewer"), Some("none"), Some("view")));
}

/// G41: a new link opens where whoever made it was looking, and as a whole if that isn't wanted or can't be.
#[test]
fn a_new_link_opens_where_its_maker_is() {
    let t = team("gaps-link");
    assert_eq!(t.ann.send("PATCH", &format!("/organizations/{}", t.o), Some(json!({ "settings": { "links": true } }))).status, 200);
    let mut ann = at_a_computer(&t.s, "Ann", None);
    open(&mut ann, &t.s, &t.l);
    app::show(&mut ann, "Business");
    app::select(&mut ann, "Shop");
    ann.state_mut().architecture.filters.overlay.focus.insert(excalidraw_rs::architecture::overlay::Facet::status(excalidraw_rs::architecture::Status::Live));
    let made = |ann: &mut app::H, here: bool| {
        let ctx = ann.ctx.clone();
        ann.state_mut().ask_links(&ctx);
        until(ann, "the list", |h| h.query_by_label("New link…").is_some() && h.query_by_label_contains("turned off").is_none());
        ann.run_steps(5);
        app::push(ann, "New link…");
        ann.run_steps(2);
        if !here {
            app::push(ann, "Opens where I am now");
        }
        app::push(ann, "Make the link");
        until(ann, "its address", |h| h.state().architecture.links.address().is_some());
        let a = ann.state().architecture.links.address().unwrap().to_string();
        ann.state_mut().dialog = None;
        ann.run_steps(2);
        a
    };
    let a = made(&mut ann, true);
    let (page, view) = a.split_once('#').expect("it has a view");
    let c = ann.state().canvas.view_center();
    let zoom = ann.state().canvas.view().1;
    let get = |k: &str| view.split('&').find_map(|p| p.strip_prefix(&format!("{k}="))).map(String::from);
    assert!(get("d").is_some() && get("s").is_some() && get("focus").as_deref() == Some("status:live"), "{view}");
    let v: Vec<f64> = get("v").unwrap().split(',').map(|x| x.parse().unwrap()).collect();
    assert!((v[0] - c[0]).abs() < 1.0 && (v[1] - c[1]).abs() < 1.0 && (v[2] - zoom).abs() < 0.01, "{v:?} {c:?} {zoom}");
    assert_eq!(support::http("GET", page, &[], None).status, 200);
    assert!(!made(&mut ann, false).contains('#'));
}

/// G37: a link to an object leads to it in the app, whether it's on a diagram or not, and the table of a server has such links.
#[test]
fn links_to_objects_lead_there() {
    let t = team("gaps-object");
    let shop = t.ann.open(&t.l).id("Shop");
    let link = |id: &str| format!("excalipanel://open?server={}&landscape={}&object={id}", t.s.address.replace(':', "%3A").replace('/', "%2F"), t.l);
    let mut ann = at_a_computer(&t.s, "Ann", None);
    let ctx = ann.ctx.clone();
    ann.state_mut().open_shared_link(&ctx, &link(&shop));
    until(&mut ann, "the shop", |h| h.state().selected_object().is_some_and(|o| o.id == shop));
    // one that's nowhere is in its table, and one that's gone is told
    let m = model(&ann);
    let at = m.diagrams.values().flat_map(|d| d.placements.values().filter(|p| p.object == shop).map(|p| (d.id.clone(), p.id.clone())));
    let off: Vec<_> = at.map(|(diagram, placement)| excalidraw_rs::architecture::Command::Unplace { diagram, placement }).collect();
    assert!(desk::step(&mut ann, "Take it off", off));
    ann.state_mut().open_shared_link(&ctx, &link(&shop));
    until(&mut ann, "its row", |h| h.state().page() == Some(Page::Objects) && h.state().architecture.objects.table.chosen.has(&shop));
    ann.state_mut().open_shared_link(&ctx, &link("nobody"));
    until(&mut ann, "that it's gone", |h| says(h, "What this link is about isn't there any more"));
}

/// G28 over the API: programs read and write all three addresses of a technology, and older ones needn't know of two.
#[test]
fn programs_know_the_addresses_of_a_technology() {
    let c = support::company::company("gaps-technology");
    let k = c.ann.program(&c.o, "Sync", "write", &[]);
    let at = format!("/landscapes/{}/technologies", c.l);
    let t = k.send("POST", &at, Some(json!({ "name": "Ledger core", "url": "https://example.com", "docs": "https://example.com/docs" }))).ok();
    assert_eq!((t["docs"].as_str(), t.get("news")), (Some("https://example.com/docs"), None));
    let one = format!("{at}/{}", t["id"].as_str().unwrap());
    let t = k.send("PATCH", &one, Some(json!({ "news": "https://example.com/news", "docs": null }))).ok();
    assert_eq!((t["news"].as_str(), t.get("docs"), t["url"].as_str()), (Some("https://example.com/news"), None, Some("https://example.com")));
    assert_eq!(k.send("POST", &at, Some(json!({ "name": "Other" }))).ok().get("docs"), None);
}
