//! Writes the model as Structurizr's DSL. What there's no word for in it is left out, and counted.

use super::super::view::in_order;
use super::super::{Connection, Direction, Graph, Id, Kind, Level, Model, Object, ObjectKind, Status};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

fn text(s: &str) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    format!("\"{}\"", s.replace('\\', "/").replace('"', "\\\""))
}

/// A word for something that nothing else has: its name with nothing but letters.
fn word(name: &str, taken: &mut HashSet<String>) -> String {
    let own: String = super::super::code::name_from(name).split(' ').enumerate().map(|(i, w)| {
        let w: String = w.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_lowercase();
        if i == 0 { w } else { w.chars().take(1).flat_map(char::to_uppercase).chain(w.chars().skip(1)).collect() }
    }).collect();
    let words = ["this", "model", "views", "group", "person", "softwaresystem", "container", "component", "workspace", "element", "url", "tags", "description", "technology", "name", "properties", "instances"];
    let own = if own.is_empty() || own.starts_with(|c: char| c.is_ascii_digit()) || words.contains(&own.to_lowercase().as_str()) { format!("x{own}") } else { own };
    let free = (1..).map(|n| if n == 1 { own.clone() } else { format!("{own}{n}") }).find(|n| !taken.contains(&n.to_lowercase())).unwrap_or(own);
    taken.insert(free.to_lowercase());
    free
}

struct Writer<'a> {
    m: &'a Model,
    g: &'a Graph,
    words: HashMap<Id, String>,
    out: String,
    redact: bool,
    left: BTreeMap<&'static str, usize>,
}

/// The whole of a model. The second says what isn't in it, and how much of that.
pub fn structurizr(m: &Model, g: &Graph, redact: bool) -> (String, Vec<(&'static str, usize)>) {
    let mut w = Writer { m, g, words: HashMap::new(), out: String::new(), redact, left: BTreeMap::new() };
    let mut taken = HashSet::new();
    let mut all: Vec<&Arc<Object>> = m.objects.values().filter(|o| !matches!(o.kind, ObjectKind::Root | ObjectKind::Group | ObjectKind::Code)).collect();
    all.sort_by_cached_key(|o| (o.kind, m.path_of(&o.id).to_lowercase(), o.id.clone()));
    for o in all {
        w.words.insert(o.id.clone(), word(&o.name, &mut taken));
    }
    w.all();
    let left = w.left.into_iter().collect();
    (w.out, left)
}

impl Writer<'_> {
    fn say(&self, s: &str) -> String {
        text(&if self.redact { super::super::redacted(s) } else { s.into() })
    }

    fn line(&mut self, deep: usize, s: &str) {
        self.out += &format!("{}{s}\n", "    ".repeat(deep));
    }

    fn omit(&mut self, what: &'static str, n: usize) {
        if n > 0 {
            *self.left.entry(what).or_default() += n;
        }
    }

    fn technologies(&self, l: &[Id]) -> String {
        text(&l.iter().map(|t| self.m.name_of(Kind::Technology, t)).collect::<Vec<_>>().join(", "))
    }

    fn all(&mut self) {
        let m = self.m;
        let (name, about) = (self.say(&m.landscape.name), self.say(&m.landscape.description));
        self.line(0, &format!("workspace {name} {about} {{"));
        self.line(1, "!identifiers flat");
        self.line(1, "model {");
        let mut done = HashSet::new();
        let several = m.domains.len() > 1;
        let mut domains: Vec<_> = m.domains.values().collect();
        domains.sort_by(|a, b| a.order.total_cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
        for d in domains {
            // a domain is a group around all that's in it
            let deep = if several { 3 } else { 2 };
            if several {
                let n = self.say(&d.name);
                self.line(2, &format!("group {n} {{"));
            }
            self.groups(&d.id, None, deep, &mut done, 0);
            let rest: Vec<Id> = self.g.children(&d.root).iter().filter(|o| !done.contains(*o)).cloned().collect();
            rest.iter().for_each(|o| self.object(o, deep));
            if several {
                self.line(2, "}");
            }
        }
        let mut all: Vec<&Arc<Connection>> = m.connections.values().collect();
        all.sort_by_cached_key(|c| (self.words.get(&c.from).cloned(), self.words.get(&c.to).cloned(), c.name.clone(), c.id.clone()));
        let mut seen = HashSet::new();
        for c in all {
            let deployed = m.objects.get(&c.from).is_some_and(|o| o.kind.is_deployed()) || m.objects.get(&c.to).is_some_and(|o| o.kind.is_deployed());
            let (Some(a), Some(b)) = (self.words.get(&c.from).cloned(), self.words.get(&c.to).cloned()) else {
                self.omit("connections of code", 1);
                continue;
            };
            if c.status == Status::Removed {
                self.omit("things that were removed", 1);
                continue;
            }
            // it only knows one between two things that says the same
            let name = self.say(&c.name);
            if deployed || !seen.insert((a.clone(), b.clone(), name.clone())) {
                self.omit(if deployed { "connections of nodes" } else { "connections that say the same" }, 1);
                continue;
            }
            let t = self.technologies(&c.technologies);
            self.line(2, format!("{a} -> {b} {name} {t}").trim_end_matches(" \"\""));
            if c.direction == Direction::Both {
                self.line(2, format!("{b} -> {a} {name} {t}").trim_end_matches(" \"\""));
            }
        }
        self.environments();
        self.line(1, "}");
        self.views();
        self.line(0, "}");
        let n = |k: ObjectKind| m.objects.values().filter(|o| o.kind == k).count();
        self.omit("pieces of code", n(ObjectKind::Code));
        self.omit("decisions", m.decisions.len());
        self.omit("owners of things", m.objects.values().filter(|o| !o.teams.is_empty()).count());
        self.omit("rules", m.landscape.rules.len());
    }

    fn groups(&mut self, domain: &str, up: Option<&Id>, deep: usize, done: &mut HashSet<Id>, n: usize) {
        let mut all: Vec<Arc<Object>> = self.m.objects.values().filter(|o| o.kind == ObjectKind::Group && o.domain == domain && o.group_parent.as_ref() == up).cloned().collect();
        all.sort_by_cached_key(|o| (o.name.to_lowercase(), o.id.clone()));
        for o in all.into_iter().filter(|_| n < 60) {
            // something can only be in one group there, and only people and systems stand right in a domain
            let own: Vec<Id> = self.g.members(&o.id).iter().filter(|x| self.m.objects.get(*x).is_some_and(|x| matches!(x.kind, ObjectKind::Actor | ObjectKind::System)) && !done.contains(*x)).cloned().collect();
            let name = self.say(&o.name);
            self.line(deep, &format!("group {name} {{"));
            self.groups(domain, Some(&o.id), deep + 1, done, n + 1);
            for x in own {
                if done.insert(x.clone()) {
                    self.object(&x, deep + 1);
                }
            }
            self.line(deep, "}");
        }
    }

    fn object(&mut self, id: &str, deep: usize) {
        let Some(o) = self.m.objects.get(id).cloned() else { return };
        let what = match o.kind {
            ObjectKind::Actor => "person",
            ObjectKind::System => "softwareSystem",
            ObjectKind::App | ObjectKind::Store => "container",
            ObjectKind::Component => "component",
            _ => return,
        };
        let about = if o.caption.is_empty() { &o.description } else { &o.caption };
        let mut tags: Vec<String> = o.tags.iter().map(|t| self.m.name_of(Kind::Tag, t)).collect();
        tags.extend(o.external.then(|| "External".to_string()));
        if o.kind == ObjectKind::Store {
            tags.push(o.subtype.map_or("Database", |s| s.name()).into());
        }
        match o.status {
            Status::Future => tags.push("Planned".into()),
            Status::Deprecated => tags.push("Deprecated".into()),
            Status::Removed => return self.omit("things that were removed", 1),
            Status::Live => {}
        }
        let (name, about) = (self.say(&o.name), self.say(about));
        let mut head = format!("{} = {what} {name} {about}", self.words[&o.id]);
        if o.kind.depth() > 0 {
            head += &format!(" {}", self.technologies(&o.technologies));
        }
        if !tags.is_empty() {
            head += &format!(" {}", text(&tags.join(",")));
        }
        let inside: Vec<Id> = self.g.children(&o.id).iter().filter(|c| self.words.contains_key(*c)).cloned().collect();
        let url = o.links.iter().find(|l| l.url.starts_with("https://") && (!self.redact || super::super::redacted(&l.url) == l.url)).map(|l| l.url.clone());
        self.omit("more links than one", o.links.len().saturating_sub(1));
        if inside.is_empty() && url.is_none() {
            return self.line(deep, &head);
        }
        self.line(deep, &format!("{head} {{"));
        if let Some(u) = url {
            self.line(deep + 1, &format!("url {}", u.split_whitespace().next().unwrap_or_default()));
        }
        inside.iter().for_each(|c| self.object(c, deep + 1));
        self.line(deep, "}");
    }

    fn environments(&mut self) {
        for e in self.m.environments_in_order() {
            let n = self.say(&e.name);
            self.line(2, &format!("deploymentEnvironment {n} {{"));
            let mut top: Vec<Id> = self.m.objects.values().filter(|o| o.parent.as_ref() == Some(&e.id)).map(|o| o.id.clone()).collect();
            top.sort_by_cached_key(|o| self.m.name_of(Kind::Object, o).to_lowercase());
            top.iter().for_each(|o| self.node(o, 3));
            self.line(2, "}");
        }
    }

    fn node(&mut self, id: &str, deep: usize) {
        let Some(o) = self.m.objects.get(id).cloned().filter(|_| deep < 60) else { return };
        let own = self.words.get(id).cloned().unwrap_or_default();
        if o.kind == ObjectKind::Instance {
            let Some(of) = o.of.as_ref().and_then(|x| self.m.objects.get(x)) else { return };
            let what = if of.kind == ObjectKind::System { "softwareSystemInstance" } else { "containerInstance" };
            for _ in 0..o.count.unwrap_or(1).min(50) {
                if let Some(w) = self.words.get(&of.id).cloned() {
                    self.line(deep, &format!("{what} {w}"));
                }
            }
            return;
        }
        let (name, about, t) = (self.say(&o.name), self.say(&o.caption), self.technologies(&o.technologies));
        if o.kind == ObjectKind::Infrastructure {
            return self.line(deep, &format!("{own} = infrastructureNode {name} {about} {t}"));
        }
        let n = o.count.filter(|n| *n > 1).map(|n| format!(" \"\" {n}")).unwrap_or_default();
        self.line(deep, &format!("{own} = deploymentNode {name} {about} {t}{n} {{"));
        self.g.children(id).to_vec().iter().for_each(|c| self.node(c, deep + 1));
        self.line(deep, "}");
    }

    fn views(&mut self) {
        self.line(1, "views {");
        let mut keys = HashSet::new();
        let mut all: Vec<_> = self.m.diagrams.values().cloned().collect();
        all.sort_by_cached_key(|d| (d.level, d.name.to_lowercase(), d.id.clone()));
        for d in all {
            let scope = self.words.get(&d.scope).cloned();
            let key = word(&d.name, &mut keys);
            let title = self.say(&d.name);
            let head = match (d.level, scope, d.environment.as_ref()) {
                (Level::Landscape | Level::Context, _, _) => format!("systemLandscape {key}"),
                (Level::App, Some(s), _) => format!("container {s} {key}"),
                (Level::Component, Some(s), _) => format!("component {s} {key}"),
                (Level::Deployment, s, Some(e)) => format!("deployment {} {} {key}", s.unwrap_or("*".into()), self.say(&self.m.name_of(Kind::Environment, e))),
                _ => {
                    self.omit("diagrams of code", 1);
                    continue;
                }
            };
            self.line(2, &format!("{head} {{"));
            self.line(3, &format!("title {title}"));
            if d.level == Level::Deployment {
                self.line(3, "include *");
            } else {
                let on: Vec<String> = in_order(&d).into_iter().filter_map(|p| self.words.get(&p.object).cloned()).collect();
                on.chunks(12).for_each(|c| self.line(3, &format!("include {}", c.join(" "))));
            }
            self.line(3, "autolayout lr");
            self.line(2, "}");
        }
        self.omit("flows", self.m.flows.len());
        self.line(2, "styles {");
        for (t, s) in [("Database", "Cylinder"), ("Cache", "Cylinder"), ("Queue", "Pipe"), ("Topic", "Pipe"), ("File storage", "Folder"), ("Person", "Person")] {
            self.line(3, &format!("element \"{t}\" {{"));
            self.line(4, &format!("shape {s}"));
            self.line(3, "}");
        }
        self.line(2, "}");
        self.line(1, "}");
    }
}
