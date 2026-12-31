//! Writes diagrams as C4 diagrams of Mermaid, which `c4_mermaid.rs` reads. A flow becomes a `C4Dynamic`, and what runs where a
//! `C4Deployment`. There's no such diagram for code, so that's a `classDiagram`.
//!
//! What Mermaid has no words for is left out: where things are, colours, tags and statuses.

use super::flows::{self, numbers};
use super::{Connection, Diagram, Direction, Flow, Id, Level, Model, Object, ObjectKind, Step, StepKind, Subtype, view};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

/// A text in quotes. Codes such as `#35;` are put in place before Mermaid looks at it.
fn quoted(s: &str) -> String {
    let mut out = String::from("\"");
    let mut space = false;
    for c in s.chars() {
        match c {
            c if c.is_whitespace() || c.is_control() => space = true,
            c => {
                if std::mem::take(&mut space) && out.len() > 1 {
                    out.push(' ');
                }
                match c {
                    '"' | '#' | ';' | '<' | '>' | '&' | '\\' | '{' | '}' | '`' => drop(write!(out, "#{};", c as u32)),
                    c => out.push(c),
                }
            }
        }
    }
    out + "\""
}

/// Names to refer to things by, made of what they're called. They're the same each time, and none is there twice.
struct Aliases(BTreeMap<Id, String>);

impl Aliases {
    fn of(m: &Model, ids: impl Iterator<Item = Id>) -> Aliases {
        let mut ids: Vec<Id> = ids.collect();
        ids.sort();
        ids.dedup();
        let mut taken: BTreeSet<String> = BTreeSet::new();
        let mut out = BTreeMap::new();
        for id in ids {
            let Some(o) = m.objects.get(&id) else { continue };
            let words: Vec<String> = o.name.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase).collect();
            let mut first = if words.is_empty() { o.kind.word().replace(' ', "_") } else { words.join("_") };
            first.truncate(40);
            // one that begins with a digit, or is a word of the language, could be taken for something else
            if first.starts_with(|c: char| c.is_ascii_digit()) || ["title", "class", "end", "direction", "note", "namespace"].contains(&first.as_str()) {
                first = format!("the_{first}");
            }
            let name = (1..).map(|n| if n == 1 { first.clone() } else { format!("{first}_{n}") }).find(|n| !taken.contains(n)).expect("some number is free");
            taken.insert(name.clone());
            out.insert(id, name);
        }
        Aliases(out)
    }

    fn get(&self, id: &str) -> &str {
        self.0.get(id).map_or("", String::as_str)
    }
}

fn tech(m: &Model, ids: &[Id]) -> String {
    ids.iter().filter_map(|t| m.technologies.get(t)).map(|t| t.name.clone()).collect::<Vec<_>>().join(", ")
}

fn shape_of(s: Option<Subtype>, store: bool) -> &'static str {
    match s {
        Some(Subtype::Queue | Subtype::Topic) => "Queue",
        _ if store => "Db",
        _ => "",
    }
}

/// The line of something that's a box. `alias` is what it's referred to by, and for an instance the rest is that of what it's of.
fn thing(m: &Model, o: &Object, alias: &str) -> String {
    let of = m.meant(o);
    let ext = if of.external { "_Ext" } else { "" };
    let caption = if o.caption.trim().is_empty() { &of.caption } else { &o.caption };
    // what has no word of its own says so first
    let bracketed = matches!(of.kind, ObjectKind::Infrastructure | ObjectKind::Node).then(|| format!("{} {caption}", view::type_line(m, o)));
    let caption = bracketed.as_ref().unwrap_or(caption);
    let count = o.count.filter(|c| *c > 1 && o.kind == ObjectKind::Instance).map_or(String::new(), |c| format!(" (×{c})"));
    let name = quoted(&format!("{}{count}", of.name));
    let mut args = vec![alias.to_string(), name];
    let word = match of.kind {
        ObjectKind::Actor => format!("Person{ext}"),
        ObjectKind::System | ObjectKind::Infrastructure | ObjectKind::Node => format!("System{ext}"),
        ObjectKind::App | ObjectKind::Store => format!("Container{}{ext}", shape_of(of.subtype, of.kind == ObjectKind::Store)),
        _ => format!("Component{ext}"),
    };
    if matches!(of.kind, ObjectKind::App | ObjectKind::Store | ObjectKind::Component | ObjectKind::Code) {
        args.push(quoted(&tech(m, &of.technologies)));
    }
    args.push(quoted(caption));
    while args.len() > 2 && args.last().is_some_and(|a| a == "\"\"") {
        args.pop();
    }
    format!("{word}({})", args.join(", "))
}

fn line(m: &Model, c: &Connection, from: &str, to: &str, name: &str) -> String {
    let word = if c.direction == Direction::Both { "BiRel" } else { "Rel" };
    let t = tech(m, &c.technologies);
    let more = if t.is_empty() { String::new() } else { format!(", {}", quoted(&t)) };
    format!("{word}({from}, {to}, {}{more})", quoted(name))
}

/// Writes frames with what's in them, each thing in the innermost frame that it's in.
struct Writer<'a> {
    m: &'a Model,
    names: Aliases,
    out: String,
}

impl Writer<'_> {
    fn put(&mut self, depth: usize, s: &str) {
        let _ = writeln!(self.out, "{}{s}", "    ".repeat(depth));
    }

    /// Boxes in the boundaries of what they're part of, as far as that isn't a box itself.
    fn tree(&mut self, all: &[Id], frames: &BTreeSet<Id>) {
        let up = |m: &Model, id: &str| m.above(id).iter().map(|o| o.id.clone()).find(|a| frames.contains(a));
        let mut inside: BTreeMap<Option<Id>, Vec<Id>> = BTreeMap::new();
        for id in all.iter().chain(frames) {
            inside.entry(up(self.m, id)).or_default().push(id.clone());
        }
        for l in inside.values_mut() {
            l.sort_by_cached_key(|i| (self.m.objects.get(i).map(|o| (o.kind, super::plain_name(&o.name))), i.clone()));
            l.dedup();
        }
        self.branch(&None, &inside, frames, 1);
    }

    fn branch(&mut self, of: &Option<Id>, inside: &BTreeMap<Option<Id>, Vec<Id>>, frames: &BTreeSet<Id>, depth: usize) {
        for id in inside.get(of).into_iter().flatten() {
            let Some(o) = self.m.objects.get(id) else { continue };
            let alias = self.names.get(id).to_string();
            if !frames.contains(id) {
                let s = thing(self.m, o, &alias);
                self.put(depth, &s);
                continue;
            }
            let word = match o.kind {
                ObjectKind::Node => "Deployment_Node",
                ObjectKind::App | ObjectKind::Store => "Container_Boundary",
                ObjectKind::System => "System_Boundary",
                _ => "Boundary",
            };
            let mut args = vec![alias, quoted(&o.name)];
            if o.kind == ObjectKind::Node {
                let what = view::type_line(self.m, o);
                args.push(quoted(what.replace(['[', ']'], "").trim()));
                args.extend((!o.caption.trim().is_empty()).then(|| quoted(&o.caption)));
            }
            self.put(depth, &format!("{word}({}) {{", args.join(", ")));
            self.branch(&Some(id.clone()), inside, frames, depth + 1);
            self.put(depth, "}");
        }
    }
}

/// A diagram as Mermaid.
pub fn mermaid_of(m: &Model, d: &Diagram) -> String {
    if d.level == Level::Code {
        return classes(m, d);
    }
    let word = match d.level {
        Level::Landscape | Level::Context => "C4Context",
        Level::App => "C4Container",
        Level::Component | Level::Code => "C4Component",
        Level::Deployment => "C4Deployment",
    };
    let on: Vec<Id> = d.placements.values().filter(|p| m.objects.get(&p.object).is_some_and(|o| o.kind != ObjectKind::Group)).map(|p| p.object.clone()).collect();
    // what's opened, nodes, and what others are part of go around them
    let is_open = |o: &str| d.placements.values().any(|p| p.object == o && p.inside.as_ref().is_some_and(|i| i.open));
    // a node with nothing on it isn't one, as Mermaid has no empty ones
    let holds = |n: &str| on.iter().any(|o| m.above(o).iter().any(|a| a.id == n));
    let mut frames: BTreeSet<Id> = on.iter().filter(|o| m.objects[*o].kind == ObjectKind::Node && holds(o) || is_open(o)).cloned().collect();
    for o in on.iter().filter(|_| d.level != Level::Deployment) {
        frames.extend(m.above(o).iter().filter(|a| a.kind != ObjectKind::Root && !on.contains(&a.id)).map(|a| a.id.clone()));
    }
    let boxes: Vec<Id> = on.iter().filter(|o| !frames.contains(*o)).cloned().collect();
    let names = Aliases::of(m, boxes.iter().chain(&frames).cloned());
    let title = if d.environment.is_some() || d.name.trim().is_empty() { with_environment(m, d) } else { d.name.clone() };
    let mut w = Writer { m, names, out: format!("{word}\n    title {}\n", bare(&title)) };
    // a title can't have all that a name can, so then it's said once more where only we read it
    if let Some(e) = d.environment.as_ref().map(|e| m.place_name(e)).filter(|e| !e.is_empty() && super::environment_in(&bare(&title)) != *e) {
        w.put(1, &format!("{} {}", super::ENVIRONMENT, serde_json::Value::from(e)));
    }
    w.tree(&boxes, &frames);
    let mut lines: Vec<String> = vec![];
    for e in d.edges.values() {
        let (Some(c), Some(a), Some(b)) = (m.connections.get(&e.connection), d.placements.get(&e.from), d.placements.get(&e.to)) else { continue };
        lines.push(line(m, c, w.names.get(&a.object), w.names.get(&b.object), &c.name));
    }
    lines.sort();
    if !lines.is_empty() {
        w.out.push('\n');
    }
    for l in lines {
        w.put(1, &l);
    }
    w.out
}

/// The title of a deployment diagram has the environment in brackets at its end, which is where it's read from. A name that says it
/// already stays as it is, if it's read as that.
fn with_environment(m: &Model, d: &Diagram) -> String {
    let e = d.environment.as_ref().map(|e| m.place_name(e)).unwrap_or_default();
    let name = bare(&d.name);
    let said = super::environment_in(&name) == e && super::plain_name(&name).contains(&super::plain_name(&e)) || name.ends_with(&bare(&format!("({e})")));
    if e.is_empty() || said { d.name.clone() } else { format!("{} ({e})", d.name) }
}

/// On one line, and nothing in it that would end it.
fn bare(s: &str) -> String {
    s.replace(['#', ';', '"'], " ").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Code has a kind of diagram of its own in Mermaid.
fn classes(m: &Model, d: &Diagram) -> String {
    let on: Vec<&Id> = d.placements.values().map(|p| &p.object).filter(|o| m.objects.get(*o).is_some_and(|o| o.kind != ObjectKind::Group)).collect();
    let names = Aliases::of(m, on.iter().map(|o| (*o).clone()));
    let mut out = format!("---\ntitle: {}\n---\nclassDiagram\n", bare(&d.name).replace(':', " "));
    let mut all: Vec<&Id> = on;
    all.sort_by_cached_key(|o| (m.objects[*o].kind, super::plain_name(&m.objects[*o].name), (*o).clone()));
    for o in all.iter().map(|o| &m.objects[*o]) {
        let alias = names.get(&o.id);
        let what = view::type_name(m, o).to_lowercase();
        let _ = writeln!(out, "    class {alias}[{}]", quoted(&o.name).replace('[', "(").replace(']', ")"));
        let _ = writeln!(out, "    <<{}>> {alias}", what.replace(['<', '>', '~'], ""));
    }
    for e in d.edges.values() {
        let (Some(c), Some(a), Some(b)) = (m.connections.get(&e.connection), d.placements.get(&e.from), d.placements.get(&e.to)) else { continue };
        let way = match c.direction {
            Direction::Outgoing => "-->",
            Direction::Both => "<-->",
            Direction::None => "--",
        };
        let name = bare(&c.name).replace(':', " ");
        let name = if name.is_empty() { name } else { format!(" : {name}") };
        let _ = writeln!(out, "    {} {way} {}{name}", names.get(&a.object), names.get(&b.object));
    }
    out
}

/// What a message says: its title, and else the name of its connection.
pub(super) fn said_by(m: &Model, s: &Step) -> String {
    let along = match &s.kind {
        StepKind::Message { connection: Some(c), .. } => m.connections.get(c).map(|c| c.name.clone()).unwrap_or_default(),
        _ => String::new(),
    };
    if s.title.trim().is_empty() { along } else { s.title.clone() }
}

/// A flow as a C4 dynamic diagram of Mermaid. It has the lines in the order they're told, with their numbers.
pub fn mermaid_dynamic(m: &Model, f: &Flow) -> String {
    let steps = flows::all(&f.steps);
    let numbers = numbers(&f.steps);
    let mut on: Vec<Id> = vec![];
    let there = |o: &Option<Id>| o.clone().filter(|o| m.objects.contains_key(o));
    for s in &steps {
        match &s.kind {
            StepKind::Process { object } => on.extend(there(object)),
            StepKind::Message { from, to, .. } => on.extend(there(from).zip(there(to)).into_iter().flat_map(|(a, b)| [a, b])),
            _ => {}
        }
    }
    on.sort();
    on.dedup();
    let mut frames: BTreeSet<Id> = BTreeSet::new();
    for o in &on {
        frames.extend(m.above(o).iter().filter(|a| a.kind != ObjectKind::Root && !on.contains(&a.id)).map(|a| a.id.clone()));
    }
    let names = Aliases::of(m, on.iter().chain(&frames).cloned());
    let mut w = Writer { m, names, out: format!("C4Dynamic\n    title {}\n", bare(&f.name)) };
    w.tree(&on, &frames);
    w.out.push('\n');
    let mut count = 0;
    for s in steps {
        let StepKind::Message { connection, from, to, response } = &s.kind else { continue };
        let (Some(a), Some(b)) = (there(from), there(to)) else { continue };
        count += 1;
        let t = connection.as_ref().and_then(|c| m.connections.get(c)).map(|c| tech(m, &c.technologies)).unwrap_or_default();
        let more = if t.is_empty() { String::new() } else { format!(", {}", quoted(&t)) };
        let answer = if *response { " (response)" } else { "" };
        // Mermaid counts by itself, which isn't always how steps are counted here
        let n = &numbers[&s.id];
        let own = if *n == count.to_string() { String::new() } else { format!("{n}. ") };
        let text = format!("{own}{}{answer}", said_by(m, s));
        let l = format!("Rel({}, {}, {}{more})", w.names.get(&a), w.names.get(&b), quoted(text.trim()));
        w.put(1, &l);
    }
    w.out
}
