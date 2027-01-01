//! What a review of the pages for the code and the rules found, so that it stays mended.

mod support;

use excalidraw_rs::architecture_ui::TEMPLATES;
use serde_json::json;
use support::*;

fn explore(name: &str) -> H {
    let dir = folder(&format!("review-code-{name}"));
    let f = dir.join("store.excalipanel");
    std::fs::write(&f, TEMPLATES.iter().find(|t| t.key == "explore").unwrap().instantiate().to_file()).unwrap();
    let mut h = start_in(Some(dir.join("data")), Some(f));
    h.run_steps(5);
    h
}

fn begins(h: &H, start: &str) -> Pos2 {
    let start = start.to_string();
    let l: Vec<_> = h.get_all(egui_kittest::kittest::By::new().label_contains(&start)).filter(|n| egui_kittest::kittest::NodeT::accesskit_node(n).label().is_some_and(|l| l.starts_with(&start))).map(|n| n.rect()).collect();
    l.first().unwrap_or_else(|| panic!("nothing begins with {start}")).center()
}

/// Rules that were made elsewhere can say what nobody would type here. Looking at them changes nothing.
#[test]
fn rules_are_not_written_by_being_seen() {
    let mut h = explore("seen");
    let m = model(&h);
    let rules = json!({
        "r1": { "name": "AA databases", "severity": "low", "order": -3.0, "check": { "kind": "shared", "of": { "subtypes": ["database"] }, "most": 50000 } },
        "r2": { "name": "AB modules", "severity": "low", "order": -2.0, "check": { "kind": "imports", "files": "a/**", "modules": [" lodash", "a,b", ""] } },
        "r3": { "name": "AC apps", "severity": "low", "order": -1.0, "check": { "kind": "has", "of": { "kinds": ["system"], "subtypes": ["web-app"] }, "needs": ["owner"] } },
    });
    let add = Command::Patch { kind: Kind::Landscape, id: m.landscape.id.clone(), fields: json!({ "rules": rules }).as_object().unwrap().clone() };
    assert!(h.state_mut().carry_out("Rules", vec![add]));
    h.state_mut().turn_to(Page::Rules);
    h.run_steps(4);
    let before = model(&h);
    for r in ["AA databases", "AB modules", "AC apps", "AA databases"] {
        let p = begins(&h, r);
        click(&mut h, p);
        h.run_steps(3);
        if h.query_by_label("Kinds").is_none() && let Some(n) = h.query_by_label("Only some of them") {
            n.click();
            h.run_steps(20);
        }
    }
    h.state_mut().turn_to(Page::Objects);
    h.run_steps(4);
    assert_eq!(model(&h).landscape.rules, before.landscape.rules);
}

/// Two people change what the same rule checks. The last one wins with all of it, as a mixture of both would be no rule that anybody knows.
#[test]
fn a_rule_that_two_change_stays_one() {
    let mut h = explore("two");
    let m = model(&h);
    let put = |v: serde_json::Value| vec![Command::Patch { kind: Kind::Landscape, id: m.landscape.id.clone(), fields: json!({ "rules": { "r1": v } }).as_object().unwrap().clone() }];
    assert!(h.state_mut().carry_out("Rule", put(json!({ "name": "AA owners", "severity": "low", "order": -3.0, "check": { "kind": "has", "of": { "kinds": ["system"] }, "needs": ["owner"] } }))));
    h.state_mut().turn_to(Page::Rules);
    h.run_steps(4);
    let p = begins(&h, "AA owners");
    click(&mut h, p);
    h.run_steps(3);
    push(&mut h, "Caption");
    h.run_steps(3);
    // as if it came from somebody else
    assert!(h.state_mut().carry_out("Theirs", put(json!({ "check": { "kind": "names", "like": "^[A-Z]", "needs": null } }))));
    h.run_steps(3);
    h.state_mut().turn_to(Page::Objects);
    h.run_steps(4);
    let r = model(&h).landscape.rules["r1"].clone();
    assert!(r.what().is_some_and(|w| w.id() == "has"), "{:?}", r.check);
}
