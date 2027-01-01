//! The list of pages at the side of an architecture project.

mod support;
use excalidraw_rs::architecture_ui::Page;
use support::*;

/// Whoever wants more room for the tree has only the first pages listed, and the one that's shown.
#[test]
fn the_list_of_pages_can_be_short() {
    let mut h = start_in(None, None);
    h.state_mut().open_example();
    h.run_steps(5);
    let top = |h: &H| h.get_by_value("All domains").rect().top();
    let high = top(&h);
    assert!(h.query_by_label("Health check").is_some());
    push(&mut h, "Fewer pages");
    h.run_steps(3);
    assert!(h.query_by_label("Health check").is_none() && h.query_by_label("Objects").is_some());
    assert!(top(&h) < high - 120.0, "{} {high}", top(&h));
    h.state_mut().turn_to(Page::Health);
    h.run_steps(3);
    assert!(h.query_all_by_label("Health check").count() > 0, "what's shown is in the list");
    shot(&mut h, "830-fewer-pages");
    h.state_mut().turn_to(Page::Diagram);
    h.run_steps(3);
    push(&mut h, "All pages");
    h.run_steps(3);
    assert!(h.query_by_label("Radar").is_some() && top(&h) == high);
}
