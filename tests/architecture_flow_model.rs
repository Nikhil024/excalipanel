//! Flows without the interface: changing steps, numbering, playing back, and the texts that are copied.
//!
//! With `EXCALIPANEL_GOLDEN` set, the texts in `tests/data/architecture/flows` are written again.

use excalidraw_rs::architecture::flows::*;
use excalidraw_rs::architecture::*;
use excalidraw_rs::mermaid;
use std::path::{Path as File, PathBuf};
use std::sync::Arc;

fn file(name: &str) -> PathBuf {
    File::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/architecture/flows").join(name)
}

fn project() -> Project {
    Project::parse(&std::fs::read_to_string(file("shop.excalipanel")).unwrap()).unwrap()
}

/// The model of the example, which is one that can be changed.
fn shop() -> Model {
    let m = project().model;
    assert_eq!((m.problems(), m.dangling()), (vec![], vec![]));
    m
}

fn buy(m: &Model) -> Arc<Flow> {
    m.flows["buy-flow"].clone()
}

fn ids(steps: &[Step]) -> Vec<String> {
    all(steps).into_iter().map(|s| s.id.clone()).collect()
}

/// The order of the steps and paths, as in "a b(x: c d | y: e)".
fn shape(steps: &[Step]) -> String {
    let one = |s: &Step| {
        let paths: Vec<String> = s.paths().iter().map(|p| format!("{}: {}", p.id, shape(&p.steps)).trim().to_string()).collect();
        if s.has_paths() { format!("{}({})", s.id, paths.join(" | ")) } else { s.id.clone() }
    };
    steps.iter().map(one).collect::<Vec<_>>().join(" ")
}

fn info(id: &str) -> Step {
    Step { id: id.into(), ..Step::new(StepKind::Information) }
}

fn message_step(id: &str, connection: &str, from: &str, to: &str) -> Step {
    let kind = StepKind::Message { connection: Some(connection.into()), from: Some(from.into()), to: Some(to.into()), response: false };
    Step { id: id.into(), ..Step::new(kind) }
}

/// Puts steps in the flow of the example the way the app does.
fn with_steps(m: &Model, steps: &[Step]) -> Result<Model, Error> {
    let mut fields = serde_json::Map::new();
    fields.insert("steps".into(), serde_json::to_value(steps).unwrap());
    let c = Command::Patch { kind: Kind::Flow, id: "buy-flow".into(), fields };
    let t = Transaction { revision: 0, author: String::new(), time: 1, label: String::new(), commands: vec![c] };
    let mut m = m.clone();
    run(&mut m, &mut 0, &t).map(|_| m)
}

// -------------------------------------------------------------- steps

/// W04: steps and paths are called by where they are.
#[test]
fn numbers_go_by_place() {
    let m = shop();
    let n = numbers(&buy(&m).steps);
    let of = |id: &str| n[id].as_str();
    assert_eq!([of("intro"), of("check"), of("pay"), of("yes"), of("auth"), of("sorry"), of("never")], ["1", "3", "4", "4a", "4a.1", "4b.2", "4c"]);
    assert_eq!([of("fan"), of("email"), of("write"), of("count"), of("done")], ["5", "5a", "5a.2", "5b.1", "9"]);
    // more paths than letters
    let mut steps = vec![info("a")];
    let b = split(&mut steps, "a", false).unwrap();
    (0..26).for_each(|_| assert!(add_path(&mut steps, &b).is_some()));
    let last = steps[0].paths().last().unwrap().id.clone();
    assert_eq!((numbers(&steps)[&last].as_str(), numbers(&steps)[&steps[0].paths()[25].id].as_str()), ("1ab", "1z"));
    assert_eq!(numbers(&steps)["a"], "1a.1");
}

/// W04 and W06: steps go anywhere, also onto paths and out of them, but never into themselves.
#[test]
fn steps_go_anywhere() {
    let m = shop();
    let mut s = buy(&m).steps.clone();
    let end = |p: &str| Place::End(Some(p.into()));
    assert!(shift(&mut s, "write", &end("stock")), "from one parallel path to the other");
    assert!(shift(&mut s, "order", &Place::After("check".into())));
    assert!(shift(&mut s, "sorry", &Place::Before("fan".into())), "out of a path");
    assert!(shift(&mut s, "info", &end("never")), "onto an empty one");
    assert_eq!(
        shape(&s),
        "intro check order pay(yes: auth authed keep | no: decline | never: info) sorry fan(email: send | stock: count write) refund lost done"
    );
    assert!(shift(&mut s, "fan", &end("yes")), "with all that's on its paths");
    assert_eq!(shape(&s), "intro check order pay(yes: auth authed keep fan(email: send | stock: count write) | no: decline | never: info) sorry refund lost done");
    let before = s.clone();
    assert!(!shift(&mut s, "pay", &end("stock")), "it's inside itself there");
    assert!(!shift(&mut s, "pay", &Place::After("pay".into())));
    assert!(!shift(&mut s, "pay", &Place::After("nowhere".into())) && !shift(&mut s, "nowhere", &Place::End(None)));
    assert!(!shift(&mut s, "done", &Place::End(None)), "it's there already");
    assert_eq!(s, before);
    // one up or down
    let go = |id: &str, up: bool| beside(&before, id, up);
    assert_eq!(go("check", true), Some(Place::Before("intro".into())));
    assert_eq!((go("intro", true), go("done", false)), (None, None));
    assert_eq!(go("auth", true), Some(Place::Before("pay".into())), "out of the path");
    assert_eq!(go("info", false), Some(Place::After("pay".into())));
    // the model takes it
    assert_eq!(buy(&with_steps(&m, &s).unwrap()).steps, s);
}

#[test]
fn steps_are_added_copied_and_removed() {
    let m = shop();
    let mut s = buy(&m).steps.clone();
    assert!(insert(&mut s, &Place::After("auth".into()), info("new")));
    assert!(insert(&mut s, &Place::Before("intro".into()), info("first")));
    assert!(!insert(&mut s, &Place::End(Some("nowhere".into())), info("x")));
    assert_eq!(shape(&s[..1]), "first");
    assert_eq!(shape(&path(&s, "yes").unwrap().steps), "auth new authed keep");
    let copied = duplicate(&m, &mut s, "pay").unwrap();
    let (a, b) = (step(&s, "pay").unwrap().clone(), step(&s, &copied).unwrap().clone());
    assert_eq!((a.title.clone(), a.paths().len()), (b.title.clone(), b.paths().len()));
    assert_eq!(all(&a.paths()[0].steps)[0].kind, all(&b.paths()[0].steps)[0].kind, "it's about the same");
    let copies = ids(std::slice::from_ref(&b));
    assert!(ids(&[a]).iter().all(|i| !copies.contains(i)));
    let m2 = with_steps(&m, &s).expect("no id is there twice");
    assert_eq!(remove(&mut s, "pay").unwrap().id, "pay");
    assert!(step(&s, "auth").is_none() && step(&s, &copied).is_some());
    assert!(with_steps(&m2, &s).is_ok());
}

/// W01: a copy has nothing to do with the first one, but for what both are about.
#[test]
fn copies_of_flows_are_their_own() {
    let mut m = shop();
    let f = buy(&m);
    let c = copy(&m, &f, "Buy again");
    assert_eq!((c.name.as_str(), &c.diagram, &c.description), ("Buy again", &f.diagram, &f.description));
    assert!(c.id != f.id && ids(&c.steps).iter().all(|i| !ids(&f.steps).contains(i)));
    let kinds = |f: &Flow| -> Vec<StepKind> { all(&f.steps).into_iter().filter(|s| !s.has_paths()).map(|s| s.kind.clone()).collect() };
    assert_eq!(kinds(&f), kinds(&c));
    m.flows.insert(c.id.clone(), Arc::new(c));
    assert_eq!((m.problems(), m.dangling()), (vec![], vec![]));
    // what's gone isn't copied, as the model takes nothing new that leads nowhere
    m.connections.remove("pays");
    let c = copy(&m, &f, "Again");
    let StepKind::Message { connection, from, .. } = &all(&c.steps).into_iter().find(|s| s.title == "No money").unwrap().kind else { panic!() };
    assert_eq!((connection, from.as_deref()), (&None, Some("bank-db")));
}

/// W05 and W06: a step becomes the first of two paths, and paths are changed one by one.
#[test]
fn paths_are_changed_one_by_one() {
    let m = shop();
    let mut s = vec![info("a"), info("b"), info("c")];
    let id = split(&mut s, "b", false).unwrap();
    assert_eq!(ids(&s), ["a", &id, "b", "c"]);
    let [first, second] = step(&s, &id).unwrap().paths() else { panic!() };
    assert_eq!((first.steps.len(), second.steps.len()), (1, 0));
    let (first, second) = (first.id.clone(), second.id.clone());
    assert!(rename_path(&mut s, &first, "Success") && rename_path(&mut s, &second, "Failure"));
    assert!(insert(&mut s, &Place::End(Some(second.clone())), info("d")));
    let third = duplicate_path(&m, &mut s, &first).unwrap();
    let order = |s: &[Step]| -> Vec<String> { step(s, &id).unwrap().paths().iter().map(|p| p.id.clone()).collect() };
    assert_eq!(order(&s), [&*first, &third, &second]);
    assert!(move_path(&mut s, &second, true) && !move_path(&mut s, &first, true) && !move_path(&mut s, &third, false));
    assert_eq!(order(&s), [&*first, &second, &third]);
    // one goes, and the others are as they were
    let kept = path(&s, &second).unwrap().clone();
    assert_eq!(remove_path(&mut s, &first).unwrap().name, "Success");
    assert_eq!(order(&s), [&*second, &third]);
    assert_eq!((path(&s, &second), ids(&kept.steps)), (Some(&kept), vec!["d".to_string()]));
    // even the last one doesn't take the step along
    assert!(remove_path(&mut s, &second).is_some() && remove_path(&mut s, &third).is_some());
    assert_eq!(ids(&s), ["a", &id, "c"]);
    // all at once in place of one of them, with the same paths
    let mut s = buy(&m).steps.clone();
    let paths = step(&s, "pay").unwrap().paths().to_vec();
    assert!(set_parallel(&mut s, "pay", true) && !set_parallel(&mut s, "pay", true) && !set_parallel(&mut s, "intro", true));
    assert_eq!(step(&s, "pay").unwrap().kind, StepKind::Parallel { paths });
}

#[test]
fn paths_only_go_so_deep() {
    let m = shop();
    let mut s = vec![info("a")];
    for _ in 0..MAX_PATH_DEPTH {
        assert!(split(&mut s, "a", true).is_some());
    }
    assert_eq!(depth(&s), MAX_PATH_DEPTH);
    let before = s.clone();
    assert!(split(&mut s, "a", true).is_none());
    assert!(!insert(&mut s, &Place::After("a".into()), Step::new(branch(false))));
    assert_eq!(s, before);
    let m = with_steps(&m, &s).expect("the model takes as many");
    // and it can be told to its end
    let mut p = Player::new(&m, "buy-flow").unwrap();
    while p.next(&m) {}
    assert_eq!(p.at(), "a");
}

// ------------------------------------------------- what steps are about

/// W03: what's selected says what the next step is, and only two that fit have to be asked about.
#[test]
fn selections_become_steps() {
    let m = shop();
    let d = m.diagrams["inside"].clone();
    let of = |d: &Diagram, l: &[&str]| suggest(&m, d, &l.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    let message = |c: &str, from: &str, to: &str, response: bool| StepKind::Message {
        connection: Some(c.into()),
        from: Some(from.into()),
        to: Some(to.into()),
        response,
    };
    assert_eq!(of(&d, &["p-api"]), Suggestion::One(StepKind::Process { object: Some("api".into()) }));
    assert_eq!(of(&d, &["e-pays"]), Suggestion::One(message("pays", "api", "bank-db", false)));
    assert_eq!(of(&d, &["p-api", "p-bank-db"]), Suggestion::One(message("pays", "api", "bank-db", false)));
    assert_eq!(of(&d, &["p-bank-db", "p-api"]), Suggestion::One(message("pays", "bank-db", "api", true)), "against the arrow it's a response");
    assert_eq!(of(&d, &["p-bank-db", "p-api", "e-pays"]), Suggestion::One(message("pays", "bank-db", "api", true)), "with the line as well");
    assert_eq!(of(&d, &[]), Suggestion::Nothing);
    assert_eq!(of(&d, &["p-api", "p-mail", "p-bank-db"]), Suggestion::Nothing);
    assert_eq!(of(&d, &["p-api", "a drawn shape"]), Suggestion::Nothing);
    assert!(matches!(of(&d, &["p-shopper", "p-mail"]), Suggestion::Unconnected(StepKind::Message { connection: None, .. })));
    // a second one between the same two
    let mut two = (*d).clone();
    let e = EdgeView { id: "e-more".into(), connection: "saves".into(), ..d.edges["e-pays"].clone() };
    two.edges.insert(e.id.clone(), e);
    let Suggestion::Which(l) = of(&two, &["p-bank-db", "p-api"]) else { panic!("it has to be asked") };
    assert_eq!(l.iter().map(|l| l.0.as_str()).collect::<Vec<_>>(), ["e-more", "e-pays"]);
    // without an arrow, or with two, neither way is a response
    let mut m = m.clone();
    Arc::make_mut(m.connections.get_mut("pays").unwrap()).direction = Direction::Both;
    assert_eq!(flows::message(&m, &d, "e-pays", Some("bank-db")), Some(message("pays", "bank-db", "api", false)));
    let mut k = message("pays", "api", "bank-db", false);
    turn_around(&mut k);
    assert_eq!(k, message("pays", "bank-db", "api", true));
}

/// W02: what's gone is noticed, for each way it can be gone.
#[test]
fn broken_steps_are_noticed() {
    let m = shop();
    let f = buy(&m);
    assert_eq!(troubles(&m, &f), [("lost".to_string(), Trouble::Unset)]);
    let after = |change: &dyn Fn(&mut Model)| {
        let mut m = m.clone();
        change(&mut m);
        let f = m.flows["buy-flow"].clone();
        troubles(&m, &f).into_iter().filter(|t| t.0 != "lost").collect::<Vec<_>>()
    };
    let is = |l: &[&str], t: Trouble| l.iter().map(|i| (i.to_string(), t)).collect::<Vec<_>>();
    let diagram = |m: &mut Model, f: &dyn Fn(&mut Diagram)| f(Arc::make_mut(m.diagrams.get_mut("inside").unwrap()));
    // the real way of deleting
    let t = |c: Command| Transaction { revision: 0, author: String::new(), time: 1, label: String::new(), commands: vec![c] };
    let gone = after(&|m| drop(run(m, &mut 0, &t(Command::Delete { kind: Kind::Object, id: "mail".into() })).unwrap()));
    assert_eq!(gone, is(&["send", "write"], Trouble::Gone));
    let off = after(&|m| drop(run(m, &mut 0, &t(Command::Unplace { diagram: "inside".into(), placement: "p-mail".into() })).unwrap()));
    assert_eq!(off, is(&["send", "write"], Trouble::NotHere));
    assert_eq!(after(&|m| diagram(m, &|d| drop(d.edges.remove("e-saves")))), is(&["keep"], Trouble::NotHere));
    let moved = after(&|m| diagram(m, &|d| d.edges.get_mut("e-saves").unwrap().to = "p-mail".into()));
    assert_eq!(moved, is(&["keep"], Trouble::Moved));
    assert_eq!(after(&|m| drop(m.flows.remove("refund-flow"))), is(&["refund"], Trouble::Gone));
    let own = after(&|m| {
        let f = Arc::make_mut(m.flows.get_mut("buy-flow").unwrap());
        step_mut(&mut f.steps, "refund").unwrap().kind = StepKind::Subflow { flow: Some("buy-flow".into()) };
    });
    assert_eq!(own, is(&["refund"], Trouble::Itself));
}

/// W06 and W08: what's pointed out for each kind of step.
#[test]
fn steps_point_out_what_they_are_about() {
    let m = shop();
    let f = buy(&m);
    let of = |id: &str| lit(&m, &f, step(&f.steps, id).unwrap());
    let places = |l: &Lit| l.placements.iter().cloned().collect::<Vec<_>>();
    assert_eq!((places(&of("check")), of("check").edges.len()), (vec!["p-api".to_string()], 0));
    assert_eq!(places(&of("auth")), ["p-api", "p-bank-db"]);
    assert_eq!((of("auth").edges["e-pays"], of("authed").edges["e-pays"]), (Along::Forward, Along::Backward));
    // all that starts at once
    let fan = of("fan");
    assert_eq!((places(&fan), fan.edges.len()), (vec!["p-api".to_string(), "p-mail".into(), "p-shop-db".into()], 1));
    // the whole journey at its start and end
    let whole = of("intro");
    assert_eq!((whole.placements.len(), whole.edges.len()), (5, 4));
    assert_eq!(whole.edges["e-pays"], Along::Both);
    assert_eq!(whole, of("done"));
    assert!(of("info").is_empty() && of("refund").is_empty() && of("lost").is_empty());
    let marks = on_canvas(&m, &f);
    let at = |id: &str| marks.iter().find(|m| m.0 == id).map(|m| m.1.join(" "));
    assert_eq!(at("e-pays").unwrap(), "auth authed decline", "each time it's gone along");
    assert_eq!((at("p-api").unwrap().as_str(), at("p-shopper")), ("check", None));
}

// ------------------------------------------------------------- playing

/// Goes on to the end, and tells where it was.
fn told(p: &mut Player, m: &Model) -> String {
    let mut out = vec![p.at().to_string()];
    while p.next(m) {
        out.push(p.at().into());
        assert!(out.len() < 100, "it ends");
    }
    out.join(" ")
}

/// W05: either path can be taken, and the same comes after it.
#[test]
fn choices_lead_to_the_same_continuation() {
    let m = shop();
    let mut p = Player::new(&m, "buy-flow").unwrap();
    assert_eq!(told(&mut p.clone(), &m), "intro order check pay auth authed keep fan send write count refund lost info done");
    assert!(p.jump(&m, "pay") && p.take(&m, "no"));
    assert_eq!(told(&mut p.clone(), &m), "decline sorry fan send write count refund lost info done");
    // back at the choice for the other one
    assert!(p.previous());
    assert_eq!(p.at(), "pay");
    assert!(p.take(&m, "yes"));
    assert_eq!(p.at(), "auth");
    assert!(p.jump(&m, "pay") && p.take(&m, "never"), "one with nothing on it");
    assert_eq!(p.at(), "fan");
    // the one that was taken last is taken again
    assert!(p.jump(&m, "sorry") && p.jump(&m, "check") && p.next(&m) && p.next(&m));
    assert_eq!(p.at(), "decline");
    assert!(!p.take(&m, "email"), "that's somewhere else");
}

/// W06: all of the paths come, in any order, and they can be left.
#[test]
fn parallel_paths_are_explored() {
    let m = shop();
    let mut p = Player::new(&m, "buy-flow").unwrap();
    assert!(p.jump(&m, "fan"));
    let mut q = p.clone();
    assert!(q.take(&m, "stock"));
    assert_eq!(told(&mut q.clone(), &m), "count send write refund lost info done", "then the one that's left");
    assert_eq!(q.parallel(&m).unwrap().id, "fan");
    assert!(q.rejoin(&m));
    assert_eq!(q.at(), "refund");
    assert!(q.previous() && q.next(&m) && q.at() == "send" && q.has_seen("stock"));
    assert!(q.take(&m, "stock"), "from one to the other");
    assert_eq!(told(&mut q, &m), "count refund lost info done", "the one that was left counts as seen");
    assert!(p.rejoin(&m), "right away");
    assert_eq!(p.at(), "refund");
    assert!(!p.rejoin(&m));
}

/// W07: into another flow and back after it, also if that leads here again.
#[test]
fn other_flows_are_followed_and_left() {
    let m = shop();
    let mut p = Player::new(&m, "buy-flow").unwrap();
    assert!(!p.follow(&m) && !p.come_back(&m) && p.from().is_none());
    assert!(p.jump(&m, "refund"));
    // passed by
    let mut q = p.clone();
    assert!(q.next(&m));
    assert_eq!((q.flow(), q.at()), ("buy-flow", "lost"));
    // followed to its end
    assert_eq!(p.leads_to(&m).unwrap().name, "Refund");
    assert!(p.follow(&m));
    assert_eq!((p.flow(), p.at(), p.from()), ("refund-flow", "r1", Some("buy-flow")));
    assert!(p.next(&m));
    assert_eq!((p.at(), p.leads_to(&m).err()), ("r2", Some(Closed::Within)), "A to B to A");
    assert!(!p.follow(&m));
    let mut back = p.clone();
    assert_eq!(told(&mut p, &m), "r2 r3 lost info done");
    // left before its end
    assert!(back.come_back(&m));
    assert_eq!((back.flow(), back.at()), ("buy-flow", "lost"));
    // and back into the middle of it, step by step
    assert!(back.previous());
    assert_eq!((back.flow(), back.at()), ("refund-flow", "r2"));
    assert!(back.previous() && back.previous());
    assert_eq!((back.flow(), back.at()), ("buy-flow", "refund"));
    // a jump in the other flow keeps where that was followed from
    let mut j = Player::new(&m, "buy-flow").unwrap();
    assert!(j.jump(&m, "refund") && j.follow(&m) && j.jump(&m, "r3") && j.previous() && j.previous() && j.previous());
    assert_eq!((j.flow(), j.at()), ("buy-flow", "refund"));
}

#[test]
fn missing_and_last_flows() {
    let mut m = shop();
    let at_end = |m: &Model| {
        let mut p = Player::new(m, "buy-flow").unwrap();
        assert!(p.jump(m, "refund"));
        p
    };
    // nothing after it: it comes back to where it was followed from, and that's the end
    let mut s = buy(&m).steps.clone();
    for id in ["lost", "info", "done"] {
        assert!(remove(&mut s, id).is_some());
    }
    let short = with_steps(&m, &s).unwrap();
    let mut p = at_end(&short);
    assert!(p.follow(&short));
    assert_eq!(told(&mut p, &short), "r1 r2 r3 refund");
    assert_eq!(p.flow(), "buy-flow");
    assert!(!p.has_next(&short));
    // without steps
    Arc::make_mut(m.flows.get_mut("refund-flow").unwrap()).steps.clear();
    assert_eq!(at_end(&m).leads_to(&m).err(), Some(Closed::Empty));
    assert!(Player::new(&m, "refund-flow").is_none());
    // gone, while it's told
    let mut p = at_end(&m);
    m.flows.remove("refund-flow");
    assert_eq!(p.leads_to(&m).err(), Some(Closed::Gone));
    assert!(p.is_valid(&m) && !p.follow(&m) && p.next(&m));
    m.flows.remove("buy-flow");
    assert!(!p.is_valid(&m) && !p.next(&m) && !p.jump(&m, "intro") && !p.rejoin(&m));
}

/// W08: any step can be gone to, and going back from it is as if all before had been told.
#[test]
fn any_step_can_be_gone_to() {
    let m = shop();
    let f = buy(&m);
    for id in ids(&f.steps) {
        let mut p = Player::new(&m, "buy-flow").unwrap();
        assert!(p.jump(&m, &id));
        assert_eq!(p.at(), id);
        let mut back = vec![];
        while p.previous() {
            back.push(p.at().to_string());
            assert!(back.len() < 100);
        }
        assert_eq!(back.last().map_or("intro", String::as_str), "intro", "from {id}");
        let mut unique = back.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), back.len(), "no step twice before {id}");
    }
    let mut p = Player::new(&m, "buy-flow").unwrap();
    assert!(p.jump(&m, "done") && p.jump(&m, "order") && p.previous() && !p.has_previous(), "backward as well");
    assert!(!p.jump(&m, "r1") && p.at() == "intro", "that's in another flow");
}

// --------------------------------------------------------------- texts

fn golden(name: &str, text: &str) {
    if std::env::var_os("EXCALIPANEL_GOLDEN").is_some() {
        std::fs::write(file(name), text).unwrap();
    }
    let expected = std::fs::read_to_string(file(name)).unwrap_or_default().replace("\r\n", "\n");
    assert_eq!(text, expected, "{name}");
}

/// Who does what, in order, as told by one of the texts: "a > b", "a < b" for a response to a from b, or "(", "|" and ")"
/// around paths. All three texts have to say the same.
#[derive(Debug, PartialEq, Default)]
struct Read {
    title: String,
    people: Vec<String>,
    /// With the number in front.
    steps: Vec<String>,
    texts: Vec<String>,
}

fn expected(m: &Model, f: &Flow) -> Read {
    let n = numbers(&f.steps);
    let mut r = Read { title: f.name.clone(), ..Default::default() };
    let label = |o: &str| match o {
        "shop-db" => "DB (Commerce / Shop)".to_string(),
        "bank-db" => "DB (Commerce / Bank)".to_string(),
        o => m.objects[o].name.clone(),
    };
    fn go(steps: &[Step], n: &std::collections::BTreeMap<Id, String>, label: &dyn Fn(&str) -> String, r: &mut Read) {
        for s in steps {
            let mut person = |o: &Option<Id>| {
                let l = label(o.as_ref().unwrap());
                if !r.people.contains(&l) {
                    r.people.push(l.clone());
                }
                l
            };
            let what = match &s.kind {
                StepKind::Process { object } => {
                    let p = person(object);
                    format!("{p} > {p}")
                }
                StepKind::Message { from: None, .. } => "note".into(),
                StepKind::Message { from, to, response, .. } => {
                    let (a, b) = (person(from), person(to));
                    format!("{a} {} {b}", if *response { "answers" } else { ">" })
                }
                StepKind::Alternate { .. } | StepKind::Parallel { .. } => {
                    if !s.title.is_empty() {
                        r.steps.push(format!("{}. note", n[&s.id]));
                    }
                    let word = if matches!(s.kind, StepKind::Parallel { .. }) { "par" } else { "alt" };
                    for (i, p) in s.paths().iter().enumerate() {
                        r.steps.push(format!("{}. {}", n[&p.id], if i == 0 { word } else { "or" }));
                        go(&p.steps, n, label, r);
                    }
                    r.steps.push("end".into());
                    continue;
                }
                _ => "note".into(),
            };
            r.steps.push(format!("{}. {what}", n[&s.id]));
        }
    }
    go(&f.steps, &n, &label, &mut r);
    r
}

/// The number a text starts with, such as "4a.1."
fn number(s: &str) -> Option<&str> {
    let n = s.split(' ').next()?;
    let inner = n.strip_suffix('.')?;
    (inner.starts_with(|c: char| c.is_ascii_digit()) && inner.chars().all(|c| c.is_ascii_alphanumeric() || c == '.')).then_some(inner)
}

/// Reads what [`flow_text::plantuml`] writes, and nothing else: any other line is an error. No PlantUML is at hand here,
/// so this is written from its description of sequence diagrams.
fn read_plantuml(s: &str) -> Result<Read, String> {
    let mut r = Read::default();
    let lines: Vec<&str> = s.lines().collect();
    let ["@startuml", body @ .., "@enduml"] = &lines[..] else { return Err("not whole".into()) };
    let mut aliases: Vec<(String, String)> = vec![];
    let mut open: Vec<bool> = vec![];
    for l in body {
        let bad = |why: &str| Err(format!("{why}: {l}"));
        let l = l.trim_start();
        let text = |s: &str| plain_plantuml(s).ok_or(format!("a sign that means something: {l}"));
        let (word, rest) = l.split_once(' ').unwrap_or((l, ""));
        match word {
            "title" => r.title = text(rest)?,
            "participant" | "actor" | "database" => {
                let Some((name, alias)) = rest.strip_prefix('"').and_then(|r| r.split_once("\" as ")) else { return bad("no name") };
                if !is_alias(alias) || aliases.iter().any(|a| a.0 == alias) {
                    return bad("no alias");
                }
                r.people.push(text(name)?);
                aliases.push((alias.into(), text(name)?));
            }
            "note" | "ref" => {
                let Some((over, t)) = rest.strip_prefix("over ").and_then(|r| r.split_once(" : ")) else { return bad("no note") };
                if !over.split(", ").all(|a| aliases.iter().any(|x| x.0 == a)) {
                    return bad("over nobody");
                }
                let t = text(t)?;
                if let Some(n) = number(&t) {
                    r.steps.push(format!("{n}. note"));
                }
                r.texts.push(t);
            }
            "alt" | "par" | "else" => {
                let t = text(rest)?;
                if word == "else" && open.is_empty() {
                    return bad("nothing is open");
                }
                if word != "else" {
                    open.push(true);
                }
                r.steps.push(format!("{}. {}", number(&t).ok_or("no number")?, if word == "else" { "or" } else { word }));
                r.texts.push(t);
            }
            "end" if rest.is_empty() => {
                if open.pop().is_none() {
                    return bad("nothing is open");
                }
                r.steps.push("end".into());
            }
            a => {
                let who = |a: &str| aliases.iter().find(|x| x.0 == a).map(|x| x.1.clone()).ok_or(format!("nobody: {l}"));
                let Some((arrow, rest)) = rest.split_once(' ') else { return bad("no arrow") };
                let Some((b, t)) = rest.split_once(" : ") else { return bad("no text") };
                let word = match arrow {
                    "->" => ">",
                    "-->" => "answers",
                    _ => return bad("no arrow"),
                };
                let t = text(t)?;
                r.steps.push(format!("{}. {} {word} {}", number(&t).ok_or("no number")?, who(a)?, who(b)?));
                r.texts.push(t);
            }
        }
    }
    if open.is_empty() { Ok(r) } else { Err("not closed".into()) }
}

fn is_alias(s: &str) -> bool {
    s.starts_with('p') && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// A text without its codes. Nothing if it has a sign, or two of them, that means something to PlantUML.
fn plain_plantuml(s: &str) -> Option<String> {
    let mut lines = vec![];
    for l in s.split("\\n") {
        let mut out = String::new();
        let mut rest = l;
        if rest.starts_with(['.', '-', '_', '\'', ' ', '+', ':', '/', '[']) {
            return None;
        }
        while let Some(c) = rest.chars().next() {
            if let Some(code) = rest.strip_prefix("<U+") {
                let (code, more) = code.split_once('>')?;
                out.push(char::from_u32(u32::from_str_radix(code, 16).ok()?)?);
                rest = more;
                continue;
            }
            let twice = ["--", "__", "[[", "]]", "//", "/'", "'/"].iter().any(|t| rest.starts_with(t));
            if "\"#%<>&\\$*`{}|=~!@^\u{2028}\u{2029}".contains(c) || c.is_control() || twice {
                return None;
            }
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
        lines.push(out);
    }
    Some(lines.join("\n"))
}

/// A line of Mermaid may only have the codes of what could mean something to it. Its own signs are those of the app.
fn check_mermaid_line(l: &str) {
    let l = l.trim_start();
    let text = match l.split_once(' ') {
        Some(("title" | "alt" | "else" | "par" | "and", t)) => t,
        Some(("participant" | "actor", rest)) => {
            let (alias, t) = rest.split_once(" as ").unwrap();
            assert!(is_alias(alias), "{l}");
            t
        }
        Some(("Note", rest)) => {
            let (over, t) = rest.strip_prefix("over ").unwrap().split_once(": ").unwrap();
            assert!(over.split(',').all(is_alias), "{l}");
            t
        }
        _ if l == "end" || l == "sequenceDiagram" => return,
        _ => {
            let (who, t) = l.split_once(": ").unwrap();
            let (a, b) = who.split_once("-->>").or(who.split_once("->>")).unwrap();
            assert!(is_alias(a) && is_alias(b), "{l}");
            t
        }
    };
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if let Some(r) = rest.strip_prefix("<br/>") {
            rest = r;
        } else if let Some(r) = rest.strip_prefix('#') {
            let (n, r) = r.split_once(';').expect("a code");
            assert!(n.parse::<u32>().is_ok(), "{l}");
            rest = r;
        } else {
            assert!(!";%<>&\"\\$*`{}".contains(c) && !c.is_control(), "{c:?} in {l}");
            rest = &rest[c.len_utf8()..];
        }
    }
    assert!(!text.to_lowercase().contains("wrap:"), "{l}");
}

/// Reads Mermaid with the app's own reader.
fn read_mermaid(s: &str) -> Read {
    s.lines().for_each(check_mermaid_line);
    let mermaid::Diagram::Sequence(q) = mermaid::parse(s).expect("it can be read") else { panic!("a sequence") };
    let mut r = Read { title: q.title, people: q.people.iter().map(|p| p.label.clone()).collect(), ..Default::default() };
    let mut word = vec![];
    for s in &q.steps {
        match s {
            mermaid::Step::Message { from, to, text, dashed, heads } => {
                assert_eq!(*heads, [None, Some("arrow")]);
                let (a, b) = (&q.people[*from].label, &q.people[*to].label);
                r.steps.push(format!("{}. {a} {} {b}", number(text).unwrap(), if *dashed { "answers" } else { ">" }));
                r.texts.push(text.clone());
            }
            mermaid::Step::Note { text, .. } => {
                r.steps.extend(number(text).map(|n| format!("{n}. note")));
                r.texts.push(text.clone());
            }
            mermaid::Step::Open { kind, text } => {
                word.push(kind.clone());
                r.steps.push(format!("{}. {kind}", number(text).unwrap()));
                r.texts.push(text.clone());
            }
            mermaid::Step::Else(text) => {
                r.steps.push(format!("{}. or", number(text).unwrap()));
                r.texts.push(text.clone());
            }
            mermaid::Step::Close => {
                word.pop().expect("open");
                r.steps.push("end".into());
            }
            other => panic!("{other:?}"),
        }
    }
    r
}

/// W12: an outline with everything in it. The other flow is named, not told.
#[test]
fn the_outline_has_it_all() {
    let m = shop();
    let text = flow_text::outline(&m, &buy(&m));
    golden("shop.txt", &text);
    // the numbers that lines start with are those of the steps and paths, whatever the user wrote
    let read: Vec<&str> = text.lines().filter_map(|l| number(l.trim_start())).collect();
    let n = numbers(&buy(&m).steps);
    let mut all: Vec<&str> = vec![];
    fn go<'a>(steps: &[Step], n: &'a std::collections::BTreeMap<Id, String>, all: &mut Vec<&'a str>) {
        for s in steps {
            all.push(&n[&s.id]);
            for p in s.paths() {
                all.push(&n[&p.id]);
                go(&p.steps, n, all);
            }
        }
    }
    go(&buy(&m).steps, &n, &mut all);
    assert_eq!(read, all);
    assert!(!text.contains("Wants money back"), "flows that lead to each other don't go on forever");
    // a deleted object
    let mut m = m.clone();
    m.objects.remove("mail");
    assert!(flow_text::outline(&m, &buy(&m)).contains("5a.2. Process in something that was deleted: Writes ~~the~~ mail"));
}

/// W13: Mermaid reads as what was told, with names that are there twice, quotes and other letters.
#[test]
fn mermaid_can_be_read_again() {
    let m = shop();
    let f = buy(&m);
    let text = flow_text::mermaid(&m, &f);
    golden("shop.mmd", &text);
    let r = read_mermaid(&text);
    let e = expected(&m, &f);
    assert_eq!((&r.title, &r.people, &r.steps), (&e.title, &e.people, &e.steps));
    let has = |s: &str| assert!(r.texts.iter().any(|t| t.contains(s)), "{s}: {:#?}", r.texts);
    has("2. Orders; what's in the \"basket\" [Places orders]");
    has("3. 100% checked %%{init: {}}%%");
    has("4a.2. Approved end and more [Authorizes payment]");
    has("4b. Declined # or <late>");
    has("5a.1. Tells via Events #1");
    has("<img:secret.png> and $user");
    has("6. Go to the flow “Refund” on the diagram “Business”: If it comes back");
}

/// W14: the same people and the same steps as in the other texts, and nothing of the user's means anything.
#[test]
fn plantuml_says_the_same() {
    let m = shop();
    let f = buy(&m);
    let text = flow_text::plantuml(&m, &f);
    golden("shop.puml", &text);
    let r = read_plantuml(&text).unwrap();
    let e = expected(&m, &f);
    assert_eq!((&r.title, &r.people, &r.steps), (&e.title, &e.people, &e.steps));
    assert_eq!(r.texts, read_mermaid(&flow_text::mermaid(&m, &f)).texts, "both have the same texts");
    let starts = |w: &str| text.lines().filter(|l| l.trim_start().starts_with(w)).count();
    assert_eq!((starts("@"), starts("!"), starts("'"), starts("ref over")), (2, 0, 0, 1));
    // the reader does notice what isn't text
    for l in ["!include x", "note over p_a : <b>x", "p_a -> p_a : 1. **x**", "p_b -> p_a : 1. x", "' x", "@enduml", "end"] {
        assert!(read_plantuml(&format!("@startuml\nparticipant \"A\" as p_a\n{l}\n@enduml")).is_err(), "{l}");
    }
}

/// W13 and W14: what people are called in the code doesn't depend on the order of the steps.
#[test]
fn names_in_the_code_stay() {
    let m = shop();
    let aliases = |s: &str| {
        let l = s.lines().map(str::trim_start).filter(|l| ["participant", "actor", "database"].iter().any(|w| l.starts_with(w)));
        let mut l: Vec<String> = l.map(String::from).collect();
        l.sort();
        l
    };
    let f = buy(&m);
    let mut other = (*f).clone();
    other.steps.reverse();
    for write in [flow_text::mermaid, flow_text::plantuml] {
        let (a, b) = (aliases(&write(&m, &f)), aliases(&write(&m, &other)));
        assert_eq!((a.len(), &a), (5, &b));
    }
    let text = flow_text::mermaid(&m, &f);
    assert!(text.contains("p_db as DB (Commerce / Bank)") && text.contains("p_db_2 as DB (Commerce / Shop)"), "{text}");
}

/// Whatever is typed anywhere stays text.
#[test]
fn hostile_texts_stay_texts() {
    let nasty = [
        "end", "@enduml", "@startuml\n!include http://x/y.puml", "a\u{2028}@enduml", "x\r\n!define A B", "' comment", "/' a '/", "%%{init: {\"theme\": \"x\"}}%%", "%date()", "$x = 1",
        "\"; end", "A->>B: hi", "p_api -> p_api : hi", "note over p_api : x", "wrap: x", ":nowrap: y", "#quot; #35;", "&lt;b&gt;", "<b>bold</b><br>", "<img:/etc/passwd>", "[[http://x y]]", "<&star>",
        "**b** //i// __u__ --s-- \"\"m\"\" ~~w~~", "= h", "* a\n** b", "| a | b |", "----", "....", "$$x^2$$", "`js`", "\\n \\t \\", "<U+0041> &#65;", "ends with \\", "\u{202e}back", "ż ق 漢 🙂",
    ];
    let m = shop();
    for (i, s) in nasty.into_iter().enumerate() {
        let mut m = m.clone();
        for o in ["api", "shopper"] {
            Arc::make_mut(m.objects.get_mut(o).unwrap()).name = format!("{s} {o}");
        }
        Arc::make_mut(m.connections.get_mut("orders").unwrap()).name = s.into();
        Arc::make_mut(m.diagrams.get_mut("business").unwrap()).name = s.into();
        let f = Arc::make_mut(m.flows.get_mut("buy-flow").unwrap());
        (f.name, f.description) = (s.into(), s.into());
        fn fill(steps: &mut [Step], s: &str) {
            for x in steps {
                (x.title, x.detail) = (s.into(), s.into());
                for p in x.paths_mut().into_iter().flatten() {
                    p.name = s.into();
                    fill(&mut p.steps, s);
                }
            }
        }
        fill(&mut f.steps, s);
        let f = f.clone();
        let puml = read_plantuml(&flow_text::plantuml(&m, &f)).unwrap_or_else(|e| panic!("{s:?}: {e}"));
        let mmd = flow_text::mermaid(&m, &f);
        mmd.lines().for_each(check_mermaid_line);
        // to try them with the real programs
        if let Some(d) = std::env::var_os("EXCALIPANEL_CODE") {
            std::fs::write(std::path::Path::new(&d).join(format!("nasty-{i:02}.mmd")), &mmd).unwrap();
            std::fs::write(std::path::Path::new(&d).join(format!("nasty-{i:02}.puml")), flow_text::plantuml(&m, &f)).unwrap();
        }
        let mmd = read_mermaid(&mmd);
        assert_eq!(puml.steps, mmd.steps, "{s:?}");
        assert_eq!((puml.steps.len(), puml.people.len()), (24, 5), "{s:?}");
        let out = flow_text::outline(&m, &f);
        assert_eq!(out.lines().filter(|l| number(l.trim_start()).is_some()).count(), 22, "{s:?}: {out}");
    }
}

#[test]
fn flows_with_little_in_them() {
    let m = shop();
    let mut f = (*buy(&m)).clone();
    f.steps = vec![Step { title: "Hello".into(), ..info("a") }, message_step("b", "gone", "gone", "gone"), Step::new(branch(true))];
    let (a, b) = (flow_text::mermaid(&m, &f), flow_text::plantuml(&m, &f));
    assert_eq!(read_mermaid(&a).people, ["Inside Shop"]);
    assert_eq!(read_plantuml(&b).unwrap().people, ["Inside Shop"]);
    assert!(b.contains("2. Message along something that was deleted"));
    f.steps.clear();
    assert!(flow_text::outline(&m, &f).contains("(No steps yet)"));
    assert!(read_plantuml(&flow_text::plantuml(&m, &f)).unwrap().steps.is_empty());
    assert!(read_mermaid(&flow_text::mermaid(&m, &f)).steps.is_empty());
}

/// W01: what a flow has is still there after saving and opening.
#[test]
fn flows_are_saved_whole() {
    let p = project();
    let again = Project::parse(&p.to_file()).unwrap();
    assert_eq!(again.model, p.model);
    let m = &again.model;
    assert_eq!(troubles(m, &buy(m)).len(), 1);
}
