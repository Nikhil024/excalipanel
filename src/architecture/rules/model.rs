//! Rules about the model.
//!
//! Something in a system stands for it towards all that's outside. So a rule that systems don't use each other is broken by a connection
//! between two of their apps, and one between two apps of the same system isn't one of that system.

use super::{Breach, Counted, Except, LineNeed, MOST_RULES, Need, Outcome, Rule, State, What, Which, in_order};
use crate::architecture::code::{pattern, places_of};
use crate::architecture::findings::{Text, chain, shortest_ring, sides, strong_parts};
use crate::architecture::ownership::owners;
use crate::architecture::radar::{Verdicts, verdict_of};
use crate::architecture::{Connection, Direction, Graph, Id, Kind, Model, Object, ObjectKind, Status};
use regex::Regex;
use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

type Chain<'a> = Vec<&'a Arc<Object>>;

struct Line<'a> {
    c: &'a Arc<Connection>,
    /// The ends with all that they're in, and the same only up to what's right next to each other.
    whole: (Chain<'a>, Chain<'a>),
    from: Chain<'a>,
    to: Chain<'a>,
}

impl<'a> Line<'a> {
    fn ways(&self) -> Vec<(&Chain<'a>, &Chain<'a>)> {
        match self.c.direction {
            Direction::Outgoing => vec![(&self.from, &self.to)],
            Direction::Both => vec![(&self.from, &self.to), (&self.to, &self.from)],
            Direction::None => vec![],
        }
    }
}

pub(super) struct Looker<'a> {
    m: &'a Model,
    g: &'a Graph,
    shared: &'a Verdicts,
    objects: Vec<&'a Arc<Object>>,
    lines: Vec<Line<'a>>,
    facing: OnceCell<HashSet<&'a str>>,
}

/// Some objects, ready to be asked for.
struct Picker<'a, 'b> {
    w: &'b Which,
    name: Option<Regex>,
    /// Whether it's about everything if nothing is said, and not only about what's usual.
    any: bool,
    l: &'b Looker<'a>,
}

impl Picker<'_, '_> {
    fn fits(&self, o: &Object) -> bool {
        let (w, m) = (self.w, self.l.m);
        if self.any && *w == Which::default() {
            return true;
        }
        let kind = match &w.kinds[..] {
            [] => matches!(o.kind, ObjectKind::System | ObjectKind::App | ObjectKind::Store | ObjectKind::Component),
            l => l.contains(&o.kind),
        };
        if !kind || !(w.subtypes.is_empty() || o.subtype.is_some_and(|s| w.subtypes.contains(&s))) || !(w.domains.is_empty() || w.domains.contains(&o.domain)) {
            return false;
        }
        let status = if w.status.is_empty() { matches!(o.status, Status::Live | Status::Deprecated) } else { w.status.contains(&o.status) };
        if !status || self.name.as_ref().is_some_and(|r| !r.is_match(&o.name)) {
            return false;
        }
        if !(w.technologies.is_empty() || o.technologies.iter().any(|t| w.technologies.contains(t))) {
            return false;
        }
        if w.external.is_some() || !w.tags.is_empty() || !w.groups.is_empty() || !w.objects.is_empty() {
            let up = chain(m, &o.id);
            let some = |l: &[Id], f: &dyn Fn(&Object) -> bool| l.is_empty() || up.iter().any(|o| f(o));
            let fits = some(&w.tags, &|o| o.tags.iter().any(|t| w.tags.contains(t))) && some(&w.groups, &|o| self.is_grouped(o)) && some(&w.objects, &|o| w.objects.contains(&o.id));
            if !fits || w.external.is_some_and(|x| up.iter().any(|o| o.external) != x) {
                return false;
            }
        }
        if !w.teams.is_empty() && !owners(m, o).0.iter().any(|t| w.teams.contains(t)) {
            return false;
        }
        !w.used_from_outside || self.l.facing().contains(o.id.as_str())
    }

    /// Whether it's in one of the groups, or in one that's in there.
    fn is_grouped(&self, o: &Object) -> bool {
        o.groups.iter().any(|g| {
            let mut now = Some(g);
            for _ in 0..100 {
                match now {
                    Some(g) if self.w.groups.contains(g) => return true,
                    Some(g) => now = self.l.m.objects.get(g).and_then(|g| g.group_parent.as_ref()),
                    None => return false,
                }
            }
            false
        })
    }

    fn first<'c>(&self, up: &[&'c Arc<Object>]) -> Option<&'c Arc<Object>> {
        up.iter().copied().find(|o| self.fits(o))
    }

    fn outermost<'c>(&self, up: &[&'c Arc<Object>]) -> Option<&'c Arc<Object>> {
        up.iter().rev().copied().find(|o| self.fits(o))
    }
}

/// What's broken, before it's known whether it's left as it is.
struct Broken {
    key: String,
    text: Text,
    objects: Vec<Id>,
    connections: Vec<Id>,
}

pub(super) fn text(key: &'static str, english: &'static str, values: &[(&'static str, String)]) -> Text {
    Text::new(key, english, values)
}

impl<'a> Looker<'a> {
    fn new(m: &'a Model, g: &'a Graph, shared: &'a Verdicts) -> Looker<'a> {
        let gone = |l: &[&Arc<Object>]| l.is_empty() || l.iter().any(|o| o.status == Status::Removed);
        let mut objects: Vec<&Arc<Object>> = m.objects.values().filter(|o| o.kind != ObjectKind::Root && !gone(&chain(m, &o.id))).collect();
        objects.sort_by(|a, b| a.id.cmp(&b.id));
        let lines = m.connections.values().filter(|c| c.status != Status::Removed).filter_map(|c| {
            let (a, b) = (chain(m, &c.from), chain(m, &c.to));
            if gone(&a) || gone(&b) || a[0].kind.is_deployed() || b[0].kind.is_deployed() {
                return None;
            }
            let (from, to) = sides(a.clone(), b.clone())?;
            Some(Line { c, whole: (a, b), from, to })
        });
        Looker { m, g, shared, objects, lines: lines.collect(), facing: OnceCell::new() }
    }

    /// What people and external things use, and all that this is in.
    fn facing(&self) -> &HashSet<&'a str> {
        self.facing.get_or_init(|| {
            let mut out = HashSet::new();
            for (from, to) in self.lines.iter().flat_map(Line::ways) {
                if from.iter().any(|o| o.external || o.kind == ObjectKind::Actor) && !to.iter().any(|o| o.external) {
                    out.extend(to.iter().map(|o| o.id.as_str()));
                }
            }
            out
        })
    }

    fn picker<'b>(&'b self, w: &'b Which, any: bool) -> Picker<'a, 'b> {
        // what can't be understood was told before
        Picker { w, name: (!w.name.is_empty()).then(|| pattern(&w.name).ok()).flatten(), any, l: self }
    }

    fn name(&self, id: &str) -> String {
        self.m.path_of(id)
    }

    fn about(&self, o: &Object, key: &str, t: Text) -> Broken {
        Broken { key: format!("{}{key}", o.id), text: t, objects: vec![o.id.clone()], connections: vec![] }
    }

    fn look(&self, what: &What) -> Vec<Broken> {
        let m = self.m;
        let mut out = vec![];
        // all objects that fit
        let those = |w: &Which| -> Vec<&'a Arc<Object>> { let p = self.picker(w, false); self.objects.iter().copied().filter(|o| p.fits(o)).collect() };
        match what {
            What::Names { of, like, not } => {
                let Ok(r) = pattern(like) else { return out };
                for o in those(of).into_iter().filter(|o| r.is_match(&o.name) == *not) {
                    let v = [("name", self.name(&o.id)), ("like", like.clone())];
                    let t = if *not { text("arch.breach_name_not", "The name “{name}” looks like {like}", &v) } else { text("arch.breach_name", "The name “{name}” doesn't look like {like}", &v) };
                    out.push(self.about(o, "", t));
                }
            }
            What::Uses { from, to, only, relations } => {
                let (a, b) = (self.picker(from, true), self.picker(to, true));
                for l in self.lines.iter().filter(|l| relations.is_empty() || l.c.relation.is_some_and(|r| relations.contains(&r))) {
                    for (i, (x, y)) in l.ways().into_iter().enumerate() {
                        let Some(f) = a.first(x) else { continue };
                        let hit = b.first(y);
                        // what's inside of it isn't something else that it uses
                        if *only && l.whole.0.iter().any(|o| l.whole.1.iter().any(|p| p.id == o.id) && a.fits(o)) {
                            continue;
                        }
                        if hit.is_some() == *only {
                            continue;
                        }
                        let t = hit.unwrap_or(y[0]);
                        let v = [("from", self.name(&f.id)), ("to", self.name(&t.id))];
                        let said = if *only { text("arch.breach_uses_only", "“{from}” uses “{to}”, which isn't one of those that it may use", &v) } else { text("arch.breach_uses", "“{from}” uses “{to}”", &v) };
                        out.push(Broken { key: format!("{}{}", l.c.id, if i > 0 { ":back" } else { "" }), text: said, objects: vec![f.id.clone(), t.id.clone()], connections: vec![l.c.id.clone()] });
                    }
                }
            }
            What::Shared { of, most } => {
                let p = self.picker(of, false);
                let mut by: BTreeMap<&str, (BTreeSet<&str>, Vec<Id>)> = BTreeMap::new();
                for l in &self.lines {
                    for (a, b) in [(&l.whole.0, &l.whole.1), (&l.whole.1, &l.whole.0)] {
                        let Some(system) = a.last().filter(|o| o.kind == ObjectKind::System) else { continue };
                        if let Some(o) = p.first(b).filter(|o| !a.iter().any(|x| x.id == o.id)) {
                            let e = by.entry(&o.id).or_default();
                            e.0.insert(&system.id);
                            e.1.push(l.c.id.clone());
                        }
                    }
                }
                for (id, (mut who, connections)) in by {
                    who.extend(chain(m, id).last().filter(|o| o.kind == ObjectKind::System && o.id != id).map(|o| o.id.as_str()));
                    if who.len() > *most as usize {
                        let mut names: Vec<String> = who.iter().map(|w| self.name(w)).collect();
                        names.sort();
                        names.truncate(5);
                        let v = [("name", self.name(id)), ("n", who.len().to_string()), ("most", most.to_string()), ("who", names.join(", "))];
                        let objects = std::iter::once(id).chain(who.iter().copied()).map(Id::from).collect();
                        out.push(Broken { key: id.into(), text: text("arch.breach_shared", "“{name}” is used by {n} systems, and {most} may: {who}", &v), objects, connections });
                    }
                }
            }
            What::Has { of, needs } => {
                let needs: BTreeSet<Need> = needs.iter().copied().collect();
                for o in those(of) {
                    for n in needs.iter().filter(|n| !self.has(o, **n)) {
                        let v = [("name", self.name(&o.id))];
                        let t = match n {
                            Need::Owner => text("arch.breach_owner", "“{name}” has no owner", &v),
                            Need::Description => text("arch.breach_description", "“{name}” has no description", &v),
                            Need::Caption => text("arch.breach_caption", "“{name}” has no caption", &v),
                            Need::Technology => text("arch.breach_technology", "“{name}” doesn't say what it's made with", &v),
                            Need::Tag => text("arch.breach_tag", "“{name}” has no tag", &v),
                            Need::Link => text("arch.breach_link", "“{name}” has no link", &v),
                            Need::Place => text("arch.breach_place", "“{name}” doesn't say where it is in the code", &v),
                            Need::Diagram => text("arch.breach_diagram", "“{name}” is on no diagram", &v),
                        };
                        out.push(self.about(o, &format!(":{}", *n as u8), t));
                    }
                }
            }
            What::LinesHave { from, to, needs } => {
                let (a, b) = (self.picker(from, true), self.picker(to, true));
                let needs: BTreeSet<LineNeed> = needs.iter().copied().collect();
                for l in self.lines.iter().filter(|l| a.first(&l.whole.0).is_some() && b.first(&l.whole.1).is_some()) {
                    for n in &needs {
                        let there = match n {
                            LineNeed::Name => !l.c.name.trim().is_empty(),
                            LineNeed::Relation => l.c.relation.is_some(),
                            LineNeed::Technology => !l.c.technologies.is_empty(),
                            LineNeed::Description => !l.c.description.trim().is_empty(),
                        };
                        if there {
                            continue;
                        }
                        let v = [("from", self.name(&l.c.from)), ("to", self.name(&l.c.to))];
                        let t = match n {
                            LineNeed::Name => text("arch.breach_line_name", "The connection from “{from}” to “{to}” has no name", &v),
                            LineNeed::Relation => text("arch.breach_line_relation", "The connection from “{from}” to “{to}” doesn't say what kind it is", &v),
                            LineNeed::Technology => text("arch.breach_line_technology", "The connection from “{from}” to “{to}” has no technology", &v),
                            LineNeed::Description => text("arch.breach_line_description", "The connection from “{from}” to “{to}” has no description", &v),
                        };
                        out.push(Broken { key: format!("{}:{}", l.c.id, *n as u8), text: t, objects: vec![l.c.from.clone(), l.c.to.clone()], connections: vec![l.c.id.clone()] });
                    }
                }
            }
            What::Tagged { of, tags, group } => {
                let fits = |t: &Id| tags.contains(t) || group.is_some() && m.tags.get(t).is_some_and(|t| Some(&t.group) == group.as_ref());
                let mut names: Vec<String> = tags.iter().map(|t| m.name_of(Kind::Tag, t)).collect();
                names.extend(group.iter().map(|g| m.name_of(Kind::TagGroup, g)));
                for o in those(of).into_iter().filter(|o| !o.tags.iter().any(fits)) {
                    let v = [("name", self.name(&o.id)), ("tags", names.join(", "))];
                    out.push(self.about(o, "", text("arch.breach_tagged", "“{name}” has no tag of these: {tags}", &v)));
                }
            }
            What::MadeWith { of, rings, technologies, only } => {
                for o in those(of) {
                    for t in o.technologies.iter().filter_map(|t| m.technologies.get(t)) {
                        let ring = verdict_of(t, self.shared).map(|v| v.0).filter(|v| rings.contains(&v.ring));
                        if (ring.is_some() || technologies.contains(&t.id)) == *only {
                            continue;
                        }
                        let v = [("name", self.name(&o.id)), ("technology", t.name.clone()), ("ring", ring.as_ref().map_or(String::new(), |r| r.ring.name().to_lowercase()))];
                        let said = match ring {
                            Some(_) => text("arch.breach_ring", "“{name}” is made with {technology}, which is on {ring}", &v),
                            None if *only => text("arch.breach_made_only", "“{name}” is made with {technology}, which isn't one of those that it may be", &v),
                            None => text("arch.breach_made", "“{name}” is made with {technology}", &v),
                        };
                        out.push(self.about(o, &format!(":{}", t.id), said));
                    }
                }
            }
            What::NoRings { of } => self.rings(&self.picker(of, false), &mut out),
            What::Levels { of, most } => {
                let p = self.picker(of, false);
                let mut deep: BTreeMap<&str, (usize, &str)> = BTreeMap::new();
                for o in self.objects.iter().filter(|o| !o.kind.is_deployed()) {
                    for (i, x) in chain(m, &o.id).into_iter().enumerate() {
                        let e = deep.entry(&x.id).or_insert((0, ""));
                        if (i + 1, o.id.as_str()) > *e {
                            *e = (i + 1, &o.id);
                        }
                    }
                }
                for (id, (n, last)) in deep.into_iter().filter(|(_, (n, _))| *n > *most as usize) {
                    if let Some(o) = m.objects.get(id).filter(|o| p.fits(o)) {
                        let v = [("name", self.name(id)), ("n", n.to_string()), ("most", most.to_string()), ("last", self.name(last))];
                        out.push(self.about(o, "", text("arch.breach_levels", "“{name}” goes {n} levels down, and {most} are wanted. The last one is “{last}”", &v)));
                    }
                }
            }
            What::AtMost { of, what, most } => {
                let mut by: HashMap<&str, HashSet<&str>> = HashMap::new();
                if *what != Counted::Parts {
                    for (from, to) in self.lines.iter().flat_map(Line::ways) {
                        let (own, other) = if *what == Counted::Uses { (from, to) } else { (to, from) };
                        for o in own {
                            by.entry(&o.id).or_default().insert(&other[other.len() - 1].id);
                        }
                    }
                }
                for o in those(of) {
                    let n = match what {
                        Counted::Parts => self.g.children(&o.id).iter().filter(|c| m.objects.get(*c).is_some_and(|c| c.status != Status::Removed)).count(),
                        _ => by.get(o.id.as_str()).map_or(0, HashSet::len),
                    };
                    if n > *most as usize {
                        let v = [("name", self.name(&o.id)), ("n", n.to_string()), ("most", most.to_string())];
                        let t = match what {
                            Counted::Parts => text("arch.breach_parts", "“{name}” has {n} parts, and {most} are wanted at most", &v),
                            Counted::Uses => text("arch.breach_uses_many", "“{name}” uses {n} others, and {most} are wanted at most", &v),
                            Counted::UsedBy => text("arch.breach_used_many", "“{name}” is used by {n} others, and {most} are wanted at most", &v),
                        };
                        out.push(self.about(o, "", t));
                    }
                }
            }
            What::Text { .. } | What::FileNames { .. } | What::Imports { .. } => {}
        }
        out
    }

    fn has(&self, o: &Object, n: Need) -> bool {
        match n {
            Need::Owner => !owners(self.m, o).0.is_empty(),
            Need::Description => !o.description.trim().is_empty(),
            Need::Caption => !o.caption.trim().is_empty(),
            Need::Technology => !o.technologies.is_empty(),
            Need::Tag => !o.tags.is_empty(),
            Need::Link => !o.links.is_empty(),
            Need::Place => !places_of(self.m, o).is_empty(),
            Need::Diagram => !self.g.shown_in(&o.id).is_empty(),
        }
    }

    fn rings(&self, p: &Picker, out: &mut Vec<Broken>) {
        let all: Vec<(usize, &Arc<Object>, &Arc<Object>)> = self.lines.iter().enumerate().flat_map(|(i, l)| l.ways().into_iter().filter_map(|(from, to)| Some((i, p.outermost(from)?, p.outermost(to)?))).collect::<Vec<_>>()).collect();
        // by their names, so that of several rings that are as short it's the same one each time, whatever ids there are
        let mut names: Vec<&Arc<Object>> = all.iter().flat_map(|l| [l.1, l.2]).collect();
        names.sort_by_cached_key(|o| (self.name(&o.id), o.id.clone()));
        names.dedup_by(|a, b| a.id == b.id);
        let number: HashMap<&str, usize> = names.iter().enumerate().map(|(i, o)| (o.id.as_str(), i)).collect();
        let mut lines: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
        for (i, a, b) in all {
            lines.entry((number[a.id.as_str()], number[b.id.as_str()])).or_default().push(i);
        }
        let mut next: Vec<Vec<usize>> = vec![vec![]; names.len()];
        let mut keys: Vec<&(usize, usize)> = lines.keys().collect();
        keys.sort();
        keys.into_iter().for_each(|(a, b)| next[*a].push(*b));
        for part in strong_parts(&next) {
            let Some(ring) = shortest_ring(&next, &part, &lines) else { continue };
            let first = (0..ring.len()).min_by_key(|i| (names[ring[*i]].name.to_lowercase(), &names[ring[*i]].id)).unwrap_or(0);
            let ring: Vec<usize> = ring.iter().cycle().skip(first).take(ring.len()).copied().collect();
            let connections: BTreeSet<Id> = (0..ring.len()).flat_map(|i| &lines[&(ring[i], ring[(i + 1) % ring.len()])]).map(|l| self.lines[*l].c.id.clone()).collect();
            let objects: Vec<Id> = ring.iter().map(|i| names[*i].id.clone()).collect();
            let mut way: Vec<String> = objects.iter().take(6).map(|o| self.name(o)).collect();
            way.push(if objects.len() > 6 { "…".into() } else { way[0].clone() });
            let key = part.iter().min().map(|i| names[*i].id.clone()).unwrap_or_default();
            out.push(Broken { key, text: text("arch.breach_ring_of", "These need each other in a ring: {way}", &[("way", way.join(" → "))]), objects, connections: connections.into_iter().collect() });
        }
    }

    /// What was said about leaving this as it is: about one of its ends, what these are in, or the connection.
    fn except(&self, rule: &Rule, b: &Broken) -> Option<Except> {
        if rule.except.is_empty() {
            return None;
        }
        // only what comes first is what it's about, but for a ring and a connection it's all of them
        let own = b.objects.iter().take(if b.connections.is_empty() { 1 } else { usize::MAX });
        own.flat_map(|o| chain(self.m, o)).map(|o| &o.id).chain(&b.connections).find_map(|id| rule.except.get(id)).cloned()
    }
}

/// Looks at all rules about the model. `shared` is what the organization decided about technologies.
pub fn check_model(m: &Model, g: &Graph, shared: &Verdicts) -> Outcome {
    let mut out = Outcome::default();
    if m.landscape.rules.is_empty() {
        return out;
    }
    let l = Looker::new(m, g, shared);
    (out.objects, out.connections) = (l.objects.len(), l.lines.len());
    for (id, r) in in_order(m).into_iter().take(MOST_RULES) {
        let state = match (r.off, r.trouble(m), r.what()) {
            (true, ..) => State::Off,
            (_, Some(t), _) => State::Unclear(t),
            (_, _, Some(w)) if !w.is_of_code() => {
                let all = l.look(w).into_iter().map(|b| Breach { rule: id.clone(), severity: r.severity, key: format!("{id}:{}", b.key), except: l.except(r, &b), text: b.text, objects: b.objects, connections: b.connections, file: None });
                out.put(id, r, all.collect());
                continue;
            }
            _ => State::NoCode,
        };
        out.states.insert(id.clone(), state);
    }
    out.sort(m);
    out
}

/// The rules that say something about an object, or about what it's in. Those that are off aren't among them.
pub fn about(m: &Model, g: &Graph, object: &str) -> Vec<Id> {
    let none = Verdicts::new();
    let l = Looker::new(m, g, &none);
    let up = chain(m, object);
    let fits = |r: &Rule| {
        let Some(w) = r.what().filter(|w| !r.off && !w.is_of_code()) else { return false };
        let mut w = w.clone();
        // connections that something has nothing to say about can be of anything
        let any = matches!(w, What::Uses { .. } | What::LinesHave { .. });
        // an end that can be anything says nothing about what the rule is about, unless both can
        let mut ends = w.which_mut();
        if any && ends.iter().any(|w| **w != Which::default()) {
            ends.retain(|w| **w != Which::default());
        }
        r.trouble(m).is_none() && ends.iter().any(|w| l.picker(w, any).first(&up).is_some())
    };
    in_order(m).into_iter().filter(|(_, r)| fits(r)).map(|(id, _)| id.clone()).collect()
}

/// How many objects something in a rule is about, for whoever is writing one.
pub fn count(m: &Model, g: &Graph, w: &Which) -> usize {
    let none = Verdicts::new();
    let l = Looker::new(m, g, &none);
    let p = l.picker(w, false);
    l.objects.iter().filter(|o| p.fits(o)).count()
}
