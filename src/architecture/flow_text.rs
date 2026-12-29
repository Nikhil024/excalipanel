//! Flows as text: an outline to read, and sequence diagrams for Mermaid and PlantUML. All three have the same people and
//! systems, and the same steps in the same order.
//!
//! What the user wrote is never taken for anything else than text. In the outline it stays on lines of its own kind, and
//! in the other two whatever could mean something is written as the code of the character.
//!
//! What a sequence diagram has no words for is told as close as can be:
//! - A process is a message to itself
//! - An introduction, information, a conclusion and what a choice is about are notes over all of them
//! - Another flow is a note in Mermaid, and a `ref` in PlantUML. It's only named, so flows that lead to each other end
//! - A step about something that's gone, or not chosen yet, is a note that says so

use super::flows::{all, numbers};
use super::{Flow, Id, Kind, Model, Object, ObjectKind, Path, Step, StepKind};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Notes are broken into lines of about this many letters.
const WIDTH: usize = 72;

/// Something that takes part in a flow.
struct Person {
    object: Arc<Object>,
    /// Its name, with what it's in if another one is called the same.
    label: String,
    /// What it's called in the code. It's made of the name, so it stays the same when steps are moved.
    alias: String,
}

struct Teller<'a> {
    m: &'a Model,
    numbers: BTreeMap<Id, String>,
    /// In the order they first have something to do.
    people: Vec<Person>,
}

/// What a step does, with its people as places in the list.
enum Does {
    /// It only says something.
    Says(&'static str),
    Works(usize),
    Sends { from: usize, to: usize, response: bool, connection: String, via: String },
    /// What it was about isn't there.
    Lacks(&'static str),
    Leads(String),
    Paths { parallel: bool },
}

/// On one line, as names are.
fn line(s: &str) -> String {
    s.split(|c: char| c.is_whitespace() || is_break(c)).filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")
}

/// Whatever some program may take for the end of a line, or doesn't show at all.
fn is_break(c: char) -> bool {
    c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{feff}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// The lines of a longer text, without empty ones at its ends.
fn lines(s: &str) -> Vec<String> {
    let mut l: Vec<String> = s.replace("\r\n", "\n").split(is_line_end).map(line).collect();
    while l.last().is_some_and(String::is_empty) {
        l.pop();
    }
    l.into_iter().skip_while(String::is_empty).collect()
}

fn is_line_end(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

/// The same with the long ones broken.
fn narrow(l: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for s in l {
        let mut now = String::new();
        for w in s.split(' ') {
            if !now.is_empty() && now.chars().count() + w.chars().count() >= WIDTH {
                out.push(std::mem::take(&mut now));
            }
            if !now.is_empty() {
                now.push(' ');
            }
            now.push_str(w);
        }
        out.push(now);
    }
    out
}

impl<'a> Teller<'a> {
    fn new(m: &'a Model, f: &Flow) -> Teller<'a> {
        let mut found: Vec<Arc<Object>> = vec![];
        let mut add = |id: &Option<Id>| {
            if let Some(o) = id.as_ref().and_then(|i| m.objects.get(i)).filter(|o| !found.iter().any(|f| f.id == o.id)) {
                found.push(o.clone());
            }
        };
        for s in all(&f.steps) {
            match &s.kind {
                StepKind::Process { object } => add(object),
                StepKind::Message { from: Some(from), to: Some(to), .. } if m.objects.contains_key(from) && m.objects.contains_key(to) => {
                    add(&Some(from.clone()));
                    add(&Some(to.clone()));
                }
                _ => {}
            }
        }
        let label = |o: &Arc<Object>| {
            let name = line(&o.name);
            if found.iter().filter(|f| line(&f.name) == name).count() < 2 {
                return name;
            }
            let domain = m.domains.get(&o.domain).map(|d| line(&d.name)).unwrap_or_default();
            let above = m.above(&o.id);
            let inside = above.iter().rev().filter(|a| a.kind != ObjectKind::Root).map(|a| line(&a.name));
            format!("{name} ({})", std::iter::once(domain).chain(inside).collect::<Vec<_>>().join(" / "))
        };
        // by id, so that those with the same name keep theirs whatever the order of the steps
        let mut by_id: Vec<&Arc<Object>> = found.iter().collect();
        by_id.sort_by(|a, b| a.id.cmp(&b.id));
        let mut taken: BTreeSet<String> = BTreeSet::new();
        let mut aliases: BTreeMap<Id, String> = BTreeMap::new();
        for o in by_id {
            let first = alias(&o.name);
            let alias = (1..).map(|n| if n == 1 { first.clone() } else { format!("{first}_{n}") }).find(|a| !taken.contains(a));
            let alias = alias.expect("some number is free");
            taken.insert(alias.clone());
            aliases.insert(o.id.clone(), alias);
        }
        let people = found.iter().map(|o| Person { label: label(o), alias: aliases[&o.id].clone(), object: o.clone() });
        Teller { m, numbers: numbers(&f.steps), people: people.collect() }
    }

    fn person(&self, id: &Option<Id>) -> Option<usize> {
        self.people.iter().position(|p| Some(&p.object.id) == id.as_ref())
    }

    fn does(&self, s: &Step) -> Does {
        match &s.kind {
            StepKind::Introduction => Does::Says("Introduction"),
            StepKind::Information => Does::Says("Information"),
            StepKind::Conclusion => Does::Says("Conclusion"),
            StepKind::Process { object } => match self.person(object) {
                Some(p) => Does::Works(p),
                None if object.is_none() => Does::Lacks("Process, with nothing chosen yet"),
                None => Does::Lacks("Process in something that was deleted"),
            },
            StepKind::Message { connection, from, to, response } => {
                let c = connection.as_ref().and_then(|c| self.m.connections.get(c));
                match (self.person(from), self.person(to)) {
                    (Some(from), Some(to)) => Does::Sends {
                        from,
                        to,
                        response: *response,
                        connection: c.map(|c| line(&c.name)).unwrap_or_default(),
                        via: c.and_then(|c| self.m.objects.get(c.via.as_ref()?)).map(|o| line(&o.name)).unwrap_or_default(),
                    },
                    _ if connection.is_none() && from.is_none() && to.is_none() => Does::Lacks("Message, with nothing chosen yet"),
                    _ => Does::Lacks("Message along something that was deleted"),
                }
            }
            StepKind::Alternate { .. } => Does::Paths { parallel: false },
            StepKind::Parallel { .. } => Does::Paths { parallel: true },
            StepKind::Subflow { flow } => match flow.as_ref().map(|f| self.m.flows.get(f)) {
                Some(Some(f)) => {
                    let d = line(&self.m.name_of(Kind::Diagram, &f.diagram));
                    Does::Leads(format!("“{}” on the diagram “{d}”", line(&f.name)))
                }
                Some(None) => Does::Lacks("Another flow, which was deleted"),
                None => Does::Lacks("Another flow, with nothing chosen yet"),
            },
        }
    }

    fn number(&self, id: &str) -> &str {
        self.numbers.get(id).map_or("", String::as_str)
    }

    fn path_title(&self, p: &Path) -> String {
        join(&format!("{}.", self.number(&p.id)), &line(&p.name))
    }

    /// What's written on the arrow of a message, or that of a process to itself.
    fn arrow_text(&self, s: &Step, about: &str) -> String {
        let title = line(&s.title);
        let text = match (title.is_empty(), about.is_empty()) {
            (true, _) => about.to_string(),
            (false, true) => title,
            (false, false) if title == about => title,
            _ => format!("{title} [{about}]"),
        };
        join(&format!("{}.", self.number(&s.id)), &text)
    }

    /// The text of a note: what the step is, and all that's known of it.
    fn note(&self, s: &Step, what: &str) -> Vec<String> {
        let title = line(&s.title);
        let head = if title.is_empty() { what.to_string() } else { format!("{what}: {title}") };
        let mut l = vec![format!("{}. {head}", self.number(&s.id))];
        l.extend(lines(&s.detail));
        narrow(l)
    }
}

fn join(a: &str, b: &str) -> String {
    if b.is_empty() { a.into() } else { format!("{a} {b}") }
}

/// Only small letters, numbers and lines, and never one of the words that mean something.
fn alias(name: &str) -> String {
    let mut s = String::from("p");
    for w in name.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()) {
        s.push('_');
        s.push_str(&w.to_ascii_lowercase());
    }
    s.truncate(32);
    s
}

// ------------------------------------------------------------- outline

/// The steps in order, to be read or sent to somebody. Details have a line in front, so that they can't be taken for steps.
pub fn outline(m: &Model, f: &Flow) -> String {
    let t = Teller::new(m, f);
    let mut out = vec![line(&f.name), format!("Diagram: {}", line(&m.name_of(Kind::Diagram, &f.diagram)))];
    out.extend(lines(&f.description).iter().map(|l| bar(l)));
    out.push(String::new());
    outline_steps(&t, &f.steps, "", &mut out);
    if f.steps.is_empty() {
        out.push("(No steps yet)".into());
    }
    out.join("\n") + "\n"
}

fn bar(l: &str) -> String {
    format!("| {l}").trim_end().into()
}

fn outline_steps(t: &Teller, steps: &[Step], indent: &str, out: &mut Vec<String>) {
    for s in steps {
        let name = |i: usize| t.people[i].label.as_str();
        let (what, mut more) = match t.does(s) {
            Does::Says(w) | Does::Lacks(w) => (w.to_string(), vec![]),
            Does::Works(p) => (format!("Process in {}", name(p)), vec![]),
            Does::Sends { from, to, response, connection, via } => {
                let word = if response { "Response" } else { "Message" };
                let along = if connection.is_empty() { vec![] } else { vec![format!("Connection: {connection}")] };
                let through = if via.is_empty() { vec![] } else { vec![format!("Through: {via}")] };
                (format!("{word} from {} to {}", name(from), name(to)), [along, through].concat())
            }
            Does::Leads(to) => (format!("Go to the flow {to}"), vec![]),
            Does::Paths { parallel: false } => ("One of these paths".into(), vec![]),
            Does::Paths { parallel: true } => ("All of these paths at once".into(), vec![]),
        };
        let title = line(&s.title);
        out.push(format!("{indent}{}. {what}{}", t.number(&s.id), if title.is_empty() { String::new() } else { format!(": {title}") }));
        more.extend(lines(&s.detail).iter().map(|l| bar(l)));
        out.extend(more.into_iter().map(|l| format!("{indent}    {l}")));
        for p in s.paths() {
            out.push(format!("{indent}    {}", t.path_title(p)));
            if p.steps.is_empty() {
                out.push(format!("{indent}        (Nothing happens)"));
            }
            outline_steps(t, &p.steps, &format!("{indent}        "), out);
        }
    }
}

// ----------------------------------------------------------- sequences

/// How a language writes what a flow has.
trait Language {
    fn text(s: &str) -> String;
    fn lines(l: &[String]) -> String;
    fn send(from: &str, to: &str, response: bool, text: &str) -> String;
    fn note(over: &str, text: &str) -> String;
    fn lead(over: &str, text: &str) -> String {
        Self::note(over, text)
    }
    const PARALLEL: [&str; 2];
}

struct Mermaid;
struct PlantUml;

/// For [Mermaid](https://mermaid.js.org/syntax/sequenceDiagram.html).
pub fn mermaid(m: &Model, f: &Flow) -> String {
    let t = Teller::new(m, f);
    let mut out = vec!["sequenceDiagram".to_string(), format!("    title {}", Mermaid::text(&line(&f.name)))];
    for p in &t.people {
        let word = if p.object.kind == ObjectKind::Actor { "actor" } else { "participant" };
        out.push(format!("    {word} {} as {}", p.alias, Mermaid::text(&p.label)));
    }
    if t.people.is_empty() {
        out.push(format!("    participant p as {}", Mermaid::text(&line(&m.name_of(Kind::Diagram, &f.diagram)))));
    }
    sequence::<Mermaid>(&t, &f.steps, "    ", &mut out);
    out.join("\n") + "\n"
}

/// For [PlantUML](https://plantuml.com/sequence-diagram).
pub fn plantuml(m: &Model, f: &Flow) -> String {
    let t = Teller::new(m, f);
    let mut out = vec!["@startuml".to_string(), format!("title {}", PlantUml::text(&line(&f.name)))];
    for p in &t.people {
        let word = match p.object.kind {
            ObjectKind::Actor => "actor",
            ObjectKind::Store => "database",
            _ => "participant",
        };
        out.push(format!("{word} \"{}\" as {}", PlantUml::text(&p.label), p.alias));
    }
    if t.people.is_empty() {
        out.push(format!("participant \"{}\" as p", PlantUml::text(&line(&m.name_of(Kind::Diagram, &f.diagram)))));
    }
    sequence::<PlantUml>(&t, &f.steps, "", &mut out);
    out.push("@enduml".into());
    out.join("\n") + "\n"
}

fn sequence<L: Language>(t: &Teller, steps: &[Step], indent: &str, out: &mut Vec<String>) {
    let aliases: Vec<&str> = t.people.iter().map(|p| p.alias.as_str()).collect();
    let everyone = match aliases[..] {
        [] => "p".to_string(),
        [one] => one.into(),
        [first, .., last] => format!("{first},{last}"),
    };
    let over = |a: &str, b: &str| if a == b { a.to_string() } else { format!("{a},{b}") };
    for s in steps {
        let detail = narrow(lines(&s.detail));
        let mut tell = |l: String| out.push(format!("{indent}{l}"));
        match t.does(s) {
            Does::Says(w) | Does::Lacks(w) => tell(L::note(&everyone, &L::lines(&t.note(s, w)))),
            Does::Leads(to) => tell(L::lead(&everyone, &L::lines(&t.note(s, &format!("Go to the flow {to}"))))),
            Does::Works(p) => {
                let a = aliases[p];
                tell(L::send(a, a, false, &L::text(&t.arrow_text(s, ""))));
                if !detail.is_empty() {
                    tell(L::note(a, &L::lines(&detail)));
                }
            }
            Does::Sends { from, to, response, connection, via } => {
                let (a, b) = (aliases[from], aliases[to]);
                let about = if via.is_empty() { connection } else { join(&connection, &format!("via {via}")) };
                tell(L::send(a, b, response, &L::text(&t.arrow_text(s, &about))));
                if !detail.is_empty() {
                    tell(L::note(&over(a, b), &L::lines(&detail)));
                }
            }
            Does::Paths { parallel } => {
                if !line(&s.title).is_empty() || !detail.is_empty() {
                    let what = if parallel { "All of these paths at once" } else { "One of these paths" };
                    tell(L::note(&everyone, &L::lines(&t.note(s, what))));
                }
                let words = if parallel { L::PARALLEL } else { ["alt", "else"] };
                for (i, p) in s.paths().iter().enumerate() {
                    out.push(format!("{indent}{} {}", words[usize::from(i > 0)], L::text(&t.path_title(p))));
                    sequence::<L>(t, &p.steps, &format!("{indent}    "), out);
                }
                if !s.paths().is_empty() {
                    out.push(format!("{indent}end"));
                }
            }
        }
    }
}

impl Language for Mermaid {
    /// Codes such as `#35;` are put in place before Mermaid looks at the text.
    fn text(s: &str) -> String {
        let mut out = String::new();
        for c in s.chars() {
            match c {
                '#' | ';' | '%' | '<' | '>' | '&' | '"' | '\\' | '$' | '*' | '`' | '{' | '}' => out.push_str(&format!("#{};", c as u32)),
                // the start of an arrow
                '-' if out.is_empty() => out.push_str("#45;"),
                // before a word it says how to break lines
                ':' if out.to_ascii_lowercase().ends_with("wrap") => out.push_str("#58;"),
                c => out.push(c),
            }
        }
        out
    }
    fn lines(l: &[String]) -> String {
        l.iter().map(|l| Self::text(l)).collect::<Vec<_>>().join("<br/>")
    }
    fn send(from: &str, to: &str, response: bool, text: &str) -> String {
        format!("{from}{}{to}: {text}", if response { "-->>" } else { "->>" })
    }
    fn note(over: &str, text: &str) -> String {
        format!("Note over {over}: {text}")
    }
    const PARALLEL: [&str; 2] = ["par", "and"];
}

impl Language for PlantUml {
    /// Codes such as `<U+0023>` are only read once a text is drawn. A few signs mean something when there are two of them
    /// or they're at the start of a line.
    fn text(s: &str) -> String {
        let all: Vec<char> = s.chars().collect();
        let mut out = String::new();
        for (i, c) in all.iter().copied().enumerate() {
            let twice = i > 0 && all[i - 1] == c || all.get(i + 1) == Some(&c);
            let plain = match c {
                ' ' | ',' | '?' | '(' | ')' | '\'' | ':' | ';' | '+' => i > 0 || c == '(',
                '.' => i > 0,
                '-' | '_' | '[' | ']' => i > 0 && !twice,
                // with an apostrophe it starts a comment
                '/' => i > 0 && !twice && all[i - 1] != '\'' && all.get(i + 1) != Some(&'\''),
                '“' | '”' | '…' | '’' | '‘' | '–' | '—' => true,
                c => c.is_alphanumeric() || !c.is_ascii(),
            };
            match plain {
                true => out.push(c),
                false => out.push_str(&format!("<U+{:04X}>", c as u32)),
            }
        }
        out
    }
    fn lines(l: &[String]) -> String {
        l.iter().map(|l| Self::text(l)).collect::<Vec<_>>().join("\\n")
    }
    fn send(from: &str, to: &str, response: bool, text: &str) -> String {
        format!("{from} {} {to} : {text}", if response { "-->" } else { "->" })
    }
    fn note(over: &str, text: &str) -> String {
        format!("note over {} : {text}", over.replace(',', ", "))
    }
    fn lead(over: &str, text: &str) -> String {
        format!("ref over {} : {text}", over.replace(',', ", "))
    }
    /// It has `else` here as well.
    const PARALLEL: [&str; 2] = ["par", "else"];
}
