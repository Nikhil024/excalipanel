//! Projects of any size, always the same for the same numbers. For measurements and for tests that make things up.

use excalidraw_rs::architecture::*;
use excalidraw_rs::model::Files;
use serde_json::Map;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Numbers that look random and are the same each time. It's xorshift, which is plenty for this.
pub struct Dice(u64);

impl Dice {
    pub fn new(seed: u64) -> Dice {
        Dice(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }

    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 1
    }

    /// Less than `n`, which can't be 0.
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    pub fn one<'a, T>(&mut self, of: &'a [T]) -> &'a T {
        &of[self.below(of.len())]
    }
}

const WORDS: [&str; 24] = [
    "Orders", "Billing", "Search", "Stock", "Customer", "Mail", "Reports", "Prices", "Routes", "Claims", "Tickets", "Payments", "Menu", "Loans",
    "Archive", "Import", "Export", "Rating", "Audit", "Planning", "Returns", "Labels", "Voucher", "Calendar",
];

fn place(id: String, object: &str, i: usize, columns: usize) -> Placement {
    let (c, r) = ((i % columns) as f64, (i / columns) as f64);
    Placement { id, object: object.into(), x: c * 420.0, y: r * 290.0, width: 240.0, height: 150.0, z: i as f64, ..Default::default() }
}

/// A diagram with these objects in rows, and up to `most` of the connections between them.
fn diagram(m: &Model, id: &str, name: String, level: Level, scope: &str, objects: &[Id], most: usize) -> Diagram {
    let columns = (objects.len() as f64).sqrt().ceil().max(4.0) as usize;
    let at: BTreeMap<&str, String> = objects.iter().enumerate().map(|(i, o)| (o.as_str(), format!("{id}-p{i}"))).collect();
    let places = objects.iter().enumerate().map(|(i, o)| place(format!("{id}-p{i}"), o, i, columns));
    let lines = m.connections.values().filter_map(|c| Some((c, at.get(c.from.as_str())?, at.get(c.to.as_str())?))).take(most);
    let lines = lines.enumerate().map(|(i, (c, from, to))| EdgeView { id: format!("{id}-e{i}"), connection: c.id.clone(), from: from.clone(), to: to.clone(), ..Default::default() });
    Diagram {
        id: id.into(),
        name,
        level,
        scope: scope.into(),
        placements: places.map(|p| (p.id.clone(), p)).collect(),
        edges: lines.map(|e| (e.id.clone(), e)).collect(),
        ..Default::default()
    }
}

/// A project with exactly `n` objects, not counting the domains' own. For each 25 there's a system with 8 apps and stores,
/// each of these with 2 components. There are 3 connections for 2 objects, a diagram of each system and domain, one of
/// every fourth app, a wall with up to 1,000 objects, tags, teams, technologies, and flows with 12 steps.
pub fn project(n: usize) -> Project {
    let mut dice = Dice::new(n as u64);
    let mut m = Model { landscape: Arc::new(Landscape { id: "landscape".into(), name: format!("{n} objects"), ..Default::default() }), ..Default::default() };
    for g in 0..4 {
        let id = format!("tg{g}");
        m.tag_groups.insert(id.clone(), Arc::new(TagGroup { id, name: format!("Tags {g}"), order: g as f64, ..Default::default() }));
    }
    let tags: Vec<Id> = (0..24).map(|i| format!("tag{i}")).collect();
    for (i, id) in tags.iter().enumerate() {
        let t = Tag { id: id.clone(), name: format!("{} tag", WORDS[i]), group: format!("tg{}", i % 4), color: "#ffec99".into(), order: i as f64, ..Default::default() };
        m.tags.insert(id.clone(), Arc::new(t));
    }
    let teams: Vec<Id> = (0..12).map(|i| format!("team{i}")).collect();
    for (i, id) in teams.iter().enumerate() {
        m.teams.insert(id.clone(), Arc::new(Team { id: id.clone(), name: format!("Team {}", WORDS[i]), color: "#1971c2".into(), ..Default::default() }));
    }
    let tech: Vec<Id> = (0..20).map(|i| format!("tech{i}")).collect();
    for (id, k) in tech.iter().zip(technologies::CATALOG.iter().step_by(9)) {
        m.technologies.insert(id.clone(), Arc::new(k.record(id.clone())));
    }
    let domains = n.div_ceil(2500);
    for d in 0..domains {
        let (id, root) = (format!("d{d}"), format!("d{d}-root"));
        for r in domain_records(&id, &root, &format!("Domain {d}"), d as f64) {
            let id = r.id().to_string();
            assert!(m.set(r.kind(), &id, Some(r)));
        }
    }
    let mut objects: Vec<Id> = vec![];
    let mut of_system: Vec<(Id, Vec<Id>)> = vec![];
    let mut above = [String::new(), String::new()];
    for i in 0..n {
        let (at, word) = (i % 25, WORDS[dice.below(24)]);
        let d = (i / 25) % domains;
        let (kind, parent) = match at {
            0 => (if (i / 25) % 7 == 6 { ObjectKind::Actor } else { ObjectKind::System }, format!("d{d}-root")),
            // an actor has nothing inside, so these are beside it
            _ if m.objects[&above[0]].kind == ObjectKind::Actor => (ObjectKind::Actor, format!("d{d}-root")),
            a if a % 3 == 1 => (if a % 4 == 1 { ObjectKind::Store } else { ObjectKind::App }, above[0].clone()),
            _ => (ObjectKind::Component, above[1].clone()),
        };
        let id = format!("o{i}");
        let mut o = Object { id: id.clone(), name: format!("{word} {i}"), kind, parent: Some(parent), domain: format!("d{d}"), ..Default::default() };
        o.caption = format!("Looks after {} and {}", dice.one(&WORDS).to_lowercase(), dice.one(&WORDS).to_lowercase());
        if i % 5 == 0 {
            o.description = format!("**{}** is here to be read.\n\n- It has a list\n- And two lines", o.name);
        }
        o.tags = if i % 3 == 0 { vec![dice.one(&tags).clone()] } else { vec![] };
        o.teams = if i % 4 == 0 { vec![dice.one(&teams).clone()] } else { vec![] };
        o.technologies = if matches!(kind, ObjectKind::App | ObjectKind::Store) { vec![dice.one(&tech).clone()] } else { vec![] };
        o.status = [Status::Live, Status::Live, Status::Live, Status::Future, Status::Deprecated][dice.below(5)];
        match kind {
            _ if at == 0 => {
                above[0] = id.clone();
                of_system.push((id.clone(), vec![]));
            }
            ObjectKind::App | ObjectKind::Store => {
                above[1] = id.clone();
                of_system.last_mut().expect("begun").1.push(id.clone());
            }
            _ => {}
        }
        m.objects.insert(id.clone(), Arc::new(o));
        objects.push(id);
    }
    // mostly between neighbours, as it is in life
    let mut made = 0;
    while made < n * 3 / 2 && n > 3 {
        let a = dice.below(n);
        let b = if made % 4 == 0 { dice.below(n) } else { (a + 1 + dice.below(60)) % n };
        let (from, to) = (&objects[a], &objects[b]);
        if m.is_within(from, to) || m.is_within(to, from) {
            continue;
        }
        let id = format!("c{made}");
        let mut c = Connection { id: id.clone(), name: format!("Asks for {}", dice.one(&WORDS).to_lowercase()), from: from.clone(), to: to.clone(), ..Default::default() };
        c.technologies = if made % 5 == 0 { vec![dice.one(&tech).clone()] } else { vec![] };
        c.tags = if made % 7 == 0 { vec![dice.one(&tags).clone()] } else { vec![] };
        m.connections.insert(id, Arc::new(c));
        made += 1;
    }
    let add = |m: &mut Model, d: Diagram| m.diagrams.insert(d.id.clone(), Arc::new(d));
    for d in 0..domains {
        let own: Vec<Id> = objects.iter().filter(|o| m.objects[*o].domain == format!("d{d}") && m.objects[*o].kind.depth() == 0).take(40).cloned().collect();
        let x = diagram(&m, &format!("g-d{d}"), format!("Domain {d}"), Level::Context, &format!("d{d}-root"), &own, 80);
        add(&mut m, x);
    }
    for (s, apps) in of_system.iter().filter(|s| !s.1.is_empty()) {
        // with some others that they've to do with
        let mut on = apps.clone();
        on.extend(m.connections.values().filter(|c| apps.contains(&c.from) && m.objects[&c.to].kind.depth() < 2 && c.to != *s).map(|c| c.to.clone()).take(6));
        on.sort();
        on.dedup();
        let x = diagram(&m, &format!("g-{s}"), format!("Inside {}", m.objects[s].name), Level::App, s, &on, 40);
        add(&mut m, x);
        let app = &apps[0];
        let parts: Vec<Id> = m.objects.values().filter(|o| o.parent.as_ref() == Some(app)).map(|o| o.id.clone()).collect();
        let x = diagram(&m, &format!("g-{app}"), format!("Inside {}", m.objects[app].name), Level::Component, app, &parts, 10);
        add(&mut m, x);
    }
    if let Some((s, _)) = of_system.iter().find(|s| !s.1.is_empty()) {
        // not what the system itself is or is in
        let on: Vec<Id> = objects.iter().filter(|o| m.objects[*o].kind.depth() < 2 && *o != s).take((n / 2).min(1000)).cloned().collect();
        let mut x = diagram(&m, "wall", "The wall".into(), Level::App, s, &on, 1500);
        x.order = 1.0;
        add(&mut m, x);
    }
    let with_lines: Vec<Arc<Diagram>> = m.diagrams.values().filter(|d| d.edges.len() > 2).cloned().collect();
    for (i, d) in with_lines.iter().enumerate().filter(|(i, d)| i % 5 == 0 || d.id == "wall") {
        let lines: Vec<&EdgeView> = d.edges.values().collect();
        let steps = (0..12).map(|s| {
            let c = &m.connections[&lines[s % lines.len()].connection];
            let kind = StepKind::Message { connection: Some(c.id.clone()), from: Some(c.from.clone()), to: Some(c.to.clone()), response: false };
            Step { id: format!("s{s}"), title: format!("Step {s} of {}", d.name), detail: String::new(), kind, extra: Map::new() }
        });
        let f = Flow { id: format!("flow{i}"), name: format!("Flow {i}"), diagram: d.id.clone(), steps: steps.collect(), ..Default::default() };
        m.flows.insert(f.id.clone(), Arc::new(f));
    }
    Project { id: format!("scale-{n}"), revision: 0, model: m, files: Files::new(), versions: vec![], drafts: vec![], journal: vec![], schedule: None, releases: vec![], memories: vec![], looks: vec![], dashboards: vec![], extra: Map::new() }
}

/// What has happened to a project that people have worked on for some years: so many entries, 6 versions and an open proposal.
pub fn with_history(mut p: Project, entries: usize) -> Project {
    let mut dice = Dice::new(77);
    let objects: Vec<Arc<Object>> = p.model.objects.values().filter(|o| o.kind != ObjectKind::Root).cloned().collect();
    p.revision = entries as u64;
    for i in 0..entries {
        let o = dice.one(&objects).clone();
        let subject = Subject { kind: "object".into(), id: o.id.clone(), name: o.name.clone(), ..Default::default() };
        let change = |field: &str, a: &str, b: &str| FieldChange {
            subject: subject.clone(),
            field: field.into(),
            before: Some(a.into()),
            after: Some(b.into()),
            extra: Map::new(),
        };
        let mut changes = vec![change("name", "What it was before", &o.name)];
        if i % 3 == 0 {
            changes.push(change("caption", "Did something else", &o.caption));
        }
        let author = ["Ann", "Ben", "Cleo"][i % 3];
        let time = 1_700_000_000_000 + i as i64 * 3_600_000;
        p.journal.push(JournalEntry { id: format!("j{i}"), time, author: author.into(), revision: i as u64 + 1, op: "edit".into(), subject: Some(subject), detail: format!("Rename {}", o.name), changes, extra: Map::new() });
    }
    for i in 0..6 {
        // each with something of its own
        let mut m = p.model.clone();
        for o in objects.iter().skip(i).step_by(97) {
            let mut o = Object::clone(o);
            o.caption = format!("As it was in version {i}");
            m.objects.insert(o.id.clone(), Arc::new(o));
        }
        let time = 1_700_000_000_000 + i as i64 * 600_000_000;
        p.versions.push(Version { id: format!("v{i}"), name: format!("Version {i}"), notes: String::new(), author: "Ann".into(), time, revision: i as u64, model: Arc::new(m), extra: Map::new() });
    }
    let mut s = Session::new(p);
    s.author = "Ben".into();
    s.new_draft("A proposal", "To look at");
    s.project().clone()
}
