//! The real app when an organization comes to need its single sign-on (E01): it asks once more, and what wasn't sent yet isn't lost.

mod desk;
mod support;
#[path = "../../tests/support/mod.rs"]
mod app;
use desk::{at_a_computer, is_quiet, model, name_of, open, step, team, until};
use serde_json::json;
use support::saml::*;
use support::*;

#[test]
fn the_app_asks_to_sign_in_once_more() {
    let t = team("sso-app");
    let q = "INSERT INTO domains (id, organization, domain, word, mode, role, everywhere, created, proven, checked) VALUES ('d', ?1, 'example.com', 'x', 'ask', 'viewer', 'view', 0, ?2, ?2)";
    t.s.s.store.db().execute(q, (&t.o, t.s.s.now())).unwrap();
    let idp = SamlIdp::new("acme");
    let says = |n: &str| idp.says(&t.s, &t.o, &format!("{}@example.com", n.to_lowercase()), n);
    let mut ben = at_a_computer(&t.s, "Ben", Some(folder("sso-ben")));
    open(&mut ben, &t.s, &t.l);
    let shop = support::id(&model(&ben), "Shop");
    // Ben goes on without a connection, and meanwhile Ann has it be needed
    t.s.wire.cut();
    assert!(step(&mut ben, "Rename", rename(&shop, "Corner shop")));
    t.s.wire.mend();
    t.s.use_sso(&t.o, &t.ann, &idp, &says("Ann"));
    t.s.prove(&t.o, &t.ann, &says("Ann"));
    t.ann.send("PATCH", &format!("/organizations/{}/sso", t.o), Some(json!({ "required": true, "recovery": [t.ann.id] }))).ok();
    ben.state_mut().connect_now();
    until(&mut ben, "that he has to sign in", |h| h.state().session().is_none());
    ben.run_steps(3);
    let told = format!("{:?}", ben.state().toast);
    assert!(told.contains("waits until you sign in again"), "{told}");
    app::shot(&mut ben, "438-the-app-asks");
    assert_eq!(t.ann.open(&t.l).p.model.objects[&shop].name, "Shop", "nothing was sent");

    // the browser asks how, and comes back to the app from there
    let ctx = ben.ctx.clone();
    ben.state_mut().ask_sharing(&ctx, excalidraw_rs::architecture_ui::sharing::What::SignIn);
    ben.state_mut().begin_sign_in(&ctx, &t.s.address, false);
    let url = ben.state().sign_in_address().unwrap().to_string();
    let a = http("GET", &url, &[], None);
    let query = a.header("location").unwrap().strip_prefix("/sign-in/choose?").unwrap().to_string();
    let a = t.s.set_out(&format!("/sign-in/saml/{}?{query}", t.o), "").unwrap();
    let (b, _) = t.s.bring(&t.o, &says("Ben").answer(&a.id, t.s.s.now()), &a);
    assert!(http("GET", b.header("location").unwrap(), &[], None).text.contains("You're signed in"));
    until(&mut ben, "being signed in", |h| h.state().sign_in_address().is_none());
    let sessions: i64 = t.s.s.store.db().query_row("SELECT count(*) FROM sessions WHERE user = ? AND device LIKE 'Excalipanel%'", [&t.ben.id], |r| r.get(0)).unwrap();
    assert_eq!(sessions, 1, "it's the same session as before");
    open(&mut ben, &t.s, &t.l);
    until(&mut ben, "all sent", is_quiet);
    assert_eq!((name_of(&ben, &shop).as_deref(), t.ann.open(&t.l).p.model.objects[&shop].name.as_str()), (Some("Corner shop"), "Corner shop"));
}
