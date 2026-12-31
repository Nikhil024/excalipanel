//! What differs between two texts of a contract, and what of that breaks whoever uses it. The rules are fixed ones, and are listed in
//! `docs/architecture/contracts-and-documents.md`.
//!
//! What goes in is what others send, and what goes out is what they get. So the same change can be harmless in one direction and break
//! something in the other. A type is looked at once, in each direction that it's used in.

use super::super::findings::Text;
use super::super::history::How;
use super::{ContractKind, Field, Item, Outline, Part, Type, Way};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// How many differences are told of.
pub const MOST: usize = 2_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Weight {
    /// Somebody who did all right before no longer does.
    Breaks,
    /// It depends on how they do it.
    Look,
    Fine,
}

impl Weight {
    pub const ALL: [Weight; 3] = [Weight::Breaks, Weight::Look, Weight::Fine];

    pub fn id(self) -> &'static str {
        match self {
            Weight::Breaks => "breaks",
            Weight::Look => "look",
            Weight::Fine => "fine",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Weight::Breaks => "Breaks others",
            Weight::Look => "Worth a look",
            Weight::Fine => "Does no harm",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Difference {
    pub weight: Weight,
    pub how: How,
    /// Where it is, from the outside in: the operation or the type, the part, and the field.
    pub at: Vec<String>,
    pub what: Text,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Comparison {
    /// What matters most first.
    pub all: Vec<Difference>,
    /// How many descriptions are others.
    pub texts: usize,
    /// Whether there are more than are told of.
    pub cut: bool,
}

impl Comparison {
    pub fn count(&self, w: Weight) -> usize {
        self.all.iter().filter(|d| d.weight == w).count()
    }

    pub fn is_empty(&self) -> bool {
        self.all.is_empty() && self.texts == 0
    }
}

/// In which directions a type is used.
#[derive(Clone, Copy, Default, PartialEq)]
struct Used {
    comes: bool,
    goes: bool,
}

struct Compares<'a> {
    kind: ContractKind,
    before: &'a Outline,
    after: &'a Outline,
    /// Types with different names that were looked at side by side already.
    pairs: HashSet<(String, String, bool, bool)>,
    out: Comparison,
}

fn text(key: &'static str, english: &'static str, values: &[(&'static str, &str)]) -> Text {
    Text { key, english, values: values.iter().map(|(k, v)| (*k, v.to_string())).collect() }
}

/// What everybody who uses a contract meets if `after` takes the place of `before`.
pub fn compare(kind: ContractKind, before: &Outline, after: &Outline) -> Comparison {
    let mut c = Compares { kind, before, after, pairs: HashSet::new(), out: Comparison::default() };
    let (a, b) = (items(before), items(after));
    for (key, (_, x)) in &a {
        match b.get(key) {
            Some((_, y)) => c.item(x, y),
            None => c.say(Weight::Breaks, How::Removed, &[title(x)], text("arch.diff_item_gone", "It's gone", &[])),
        }
    }
    for (_, (_, y)) in b.iter().filter(|(k, _)| !a.contains_key(*k)) {
        c.say(Weight::Fine, How::Added, &[title(y)], text("arch.diff_item_new", "It's new", &[]));
    }
    let used = used(before, after);
    for (name, x) in &before.types {
        let u = used.get(name.as_str()).copied().unwrap_or_default();
        match after.types.get(name) {
            Some(y) => c.typed(name, x, y, u),
            // where it was used something else is said to be there now
            None => c.say(Weight::Fine, How::Removed, std::slice::from_ref(name), text("arch.diff_type_gone", "This type isn't there any more", &[])),
        }
    }
    for name in after.types.keys().filter(|n| !before.types.contains_key(*n)) {
        c.say(Weight::Fine, How::Added, std::slice::from_ref(name), text("arch.diff_type_new", "This type is new", &[]));
    }
    let urls = |o: &Outline| o.servers.iter().map(|s| s.0.clone()).collect::<BTreeSet<_>>();
    let (a, b) = (urls(before), urls(after));
    for s in a.difference(&b) {
        c.say(Weight::Look, How::Removed, std::slice::from_ref(s), text("arch.diff_server_gone", "This address isn't named any more", &[]));
    }
    for s in b.difference(&a) {
        c.say(Weight::Fine, How::Added, std::slice::from_ref(s), text("arch.diff_server_new", "This address is new", &[]));
    }
    c.out.texts += usize::from(before.about != after.about);
    c.out.all.sort_by_key(|d| d.weight);
    c.out
}

fn title(x: &Item) -> String {
    format!("{} {}", x.verb, x.name)
}

/// The names of what's in the address don't matter, only where they are.
fn without_names(path: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for c in path.chars() {
        match c {
            '{' => {
                inside = true;
                out.push_str("{}");
            }
            '}' => inside = false,
            c if !inside => out.push(c),
            _ => {}
        }
    }
    out
}

/// Operations by what they're known by, with where they are in the text. One that's there several times is known by its number as well.
fn items(o: &Outline) -> BTreeMap<String, (usize, &Item)> {
    let mut out = BTreeMap::new();
    let mut times: HashMap<String, usize> = HashMap::new();
    for (i, (g, x)) in o.groups.iter().flat_map(|g| g.items.iter().map(move |x| (g, x))).enumerate() {
        // a method is one of its service, and the same path can have another tag
        let within = if x.verb == "rpc" { g.name.as_str() } else { "" };
        let key = format!("{within}\n{}\n{}", x.verb, without_names(&x.name));
        let n = times.entry(key.clone()).or_default();
        *n += 1;
        out.insert(if *n > 1 { format!("{key}\n{n}") } else { key }, (i, x));
    }
    out
}

/// In which directions each type is used, in either of the two. If there are no operations nobody can tell, so it's both.
fn used<'a>(a: &'a Outline, b: &'a Outline) -> HashMap<&'a str, Used> {
    fn names<'a>(l: &'a [Field], out: &mut Vec<&'a str>) {
        for f in l {
            out.extend(f.of.iter().map(String::as_str));
            names(&f.inside, out);
        }
    }
    let mut out: HashMap<&str, Used> = HashMap::new();
    for o in [a, b] {
        if o.items() == 0 {
            out.extend(o.types.keys().map(|k| (k.as_str(), Used { comes: true, goes: true })));
            continue;
        }
        for way in [Way::In, Way::Out] {
            let mut todo = vec![];
            o.groups.iter().flat_map(|g| &g.items).flat_map(|i| &i.parts).filter(|p| p.way == way).for_each(|p| names(&p.fields, &mut todo));
            let mut seen: BTreeSet<&str> = BTreeSet::new();
            while let Some(n) = todo.pop() {
                if !seen.insert(n) {
                    continue;
                }
                let u = out.entry(n).or_default();
                if way == Way::In { u.comes = true } else { u.goes = true };
                if let Some(t) = o.types.get(n) {
                    names(&t.fields, &mut todo);
                    todo.extend(t.of.iter().map(String::as_str));
                }
            }
        }
    }
    out
}

impl Used {
    fn of(w: Way) -> Used {
        Used { comes: w == Way::In, goes: w == Way::Out }
    }

    /// The weightier of what it is in the directions it's used in. It does no harm where it isn't used.
    fn weight(self, comes: Weight, goes: Weight) -> Weight {
        match (self.comes, self.goes) {
            (true, true) => comes.min(goes),
            (true, false) => comes,
            (false, true) => goes,
            (false, false) => Weight::Fine,
        }
    }
}

/// The parts of `a or b or null`. Whole numbers are numbers as well.
fn choices(kind: &str) -> BTreeSet<&str> {
    kind.split(" or ").map(str::trim).collect()
}

fn fits(small: &str, large: &str) -> bool {
    let (s, l) = (choices(small), choices(large));
    s.iter().all(|k| l.contains(k) || l.contains("anything") || k.split(" (").next() == Some("integer") && l.iter().any(|x| x.split(" (").next() == Some("number")))
}

/// Without what's said about how a text or a number is written.
fn bare(kind: &str) -> String {
    let mut out = String::new();
    let mut depth = 0;
    for c in kind.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            c if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Types of messages that are read all the same if one stands where the other was.
fn same_on_the_wire(a: &str, b: &str) -> bool {
    [&["int32", "int64", "uint32", "uint64", "bool"][..], &["sint32", "sint64"], &["string", "bytes"], &["fixed32", "sfixed32"], &["fixed64", "sfixed64"]].iter().any(|l| l.contains(&a) && l.contains(&b))
}

/// What a kind is a list or a map of, with how it's said.
fn core(kind: &str) -> (&str, &str) {
    let mut rest = kind;
    while let Some(r) = rest.strip_prefix("list of ").or(rest.strip_prefix("map of ")) {
        rest = r;
    }
    (&kind[..kind.len() - rest.len()], rest)
}

/// The fields of what a kind stands for in the end, and the name of that if it has one.
fn laid_open<'a>(o: &'a Outline, f: &'a Field) -> Option<(&'a [Field], &'a str)> {
    let rest = core(&f.kind).1;
    match o.types.get(rest) {
        Some(t) => (matches!(t.sort.as_str(), "object" | "message") && f.of.iter().any(|n| n == rest)).then_some((&t.fields[..], rest)),
        None => (rest == "object" && !f.inside.is_empty()).then_some((&f.inside[..], "")),
    }
}

impl Compares<'_> {
    fn say(&mut self, weight: Weight, how: How, at: &[String], what: Text) {
        if self.out.all.len() >= MOST {
            // what breaks others is told of before anything else is
            match self.out.all.iter().rposition(|d| d.weight > weight) {
                Some(i) => drop(self.out.all.swap_remove(i)),
                None => {
                    self.out.cut = true;
                    return;
                }
            }
            self.out.cut = true;
        }
        self.out.all.push(Difference { weight, how, at: at.to_vec(), what });
    }

    /// Whether what isn't known is an error, rather than passed over.
    fn is_strict(&self) -> bool {
        matches!(self.kind, ContractKind::Grpc | ContractKind::Graphql)
    }

    fn item(&mut self, x: &Item, y: &Item) {
        let at = [title(y)];
        self.out.texts += usize::from((&x.about, &x.summary) != (&y.about, &y.summary));
        self.old(x.old, y.old, &at);
        let name = |p: &Part| (p.way, p.name.clone());
        for p in &x.parts {
            match y.parts.iter().find(|q| name(q) == name(p)) {
                Some(q) if p.name == "Path" => {
                    // by where they are, as only that matters
                    let by_place = |p: &Part, path: &str| -> Vec<Field> {
                        let order: Vec<&str> = path.split('{').skip(1).filter_map(|s| s.split('}').next()).collect();
                        p.fields.iter().map(|f| Field { name: order.iter().position(|o| *o == f.name).map_or(f.name.clone(), |i| format!("{{{}}}", i + 1)), ..f.clone() }).collect()
                    };
                    self.fields(&by_place(p, &x.name), &by_place(q, &y.name), Used::of(p.way), &[&at[..], std::slice::from_ref(&p.name)].concat());
                }
                Some(q) => {
                    self.out.texts += usize::from(p.about != q.about);
                    self.fields(&p.fields, &q.fields, Used::of(p.way), &[&at[..], std::slice::from_ref(&p.name)].concat());
                }
                None => {
                    let at = [&at[..], std::slice::from_ref(&p.name)].concat();
                    if self.is_whole(p) {
                        let w = if p.way == Way::Out && !is_success(&p.name) && self.kind == ContractKind::Openapi { Weight::Fine } else { Weight::Breaks };
                        self.say(w, How::Removed, &at, text("arch.diff_part_gone", "It's gone", &[]));
                    } else {
                        self.fields(&p.fields, &[], Used::of(p.way), &at);
                    }
                }
            }
        }
        for q in y.parts.iter().filter(|q| !x.parts.iter().any(|p| name(p) == name(q))) {
            let at = [&at[..], std::slice::from_ref(&q.name)].concat();
            match () {
                _ if !self.is_whole(q) => self.fields(&[], &q.fields, Used::of(q.way), &at),
                _ if q.way == Way::Out && (self.kind != ContractKind::Openapi || is_success(&q.name)) => {
                    self.say(Weight::Look, How::Added, &at, text("arch.diff_answer_new", "It's new, and not everybody may know what to do with it", &[]));
                }
                _ => self.say(Weight::Fine, How::Added, &at, text("arch.diff_part_new", "It's new", &[])),
            }
        }
    }

    /// Whether a part is one thing by itself, such as an answer or a message, and not only a list of what can be sent along.
    fn is_whole(&self, p: &Part) -> bool {
        match self.kind {
            ContractKind::Openapi => p.name.chars().next().is_some_and(|c| c.is_ascii_digit()) || p.name == "default",
            ContractKind::Asyncapi => p.name != "In the address",
            _ => p.way == Way::Out,
        }
    }

    fn old(&mut self, before: bool, after: bool, at: &[String]) {
        match (before, after) {
            (false, true) => self.say(Weight::Look, How::Changed, at, text("arch.diff_old", "It's on its way out now", &[])),
            (true, false) => self.say(Weight::Fine, How::Changed, at, text("arch.diff_not_old", "It isn't on its way out any more", &[])),
            _ => {}
        }
    }

    fn fields(&mut self, a: &[Field], b: &[Field], u: Used, at: &[String]) {
        // a message knows its fields by their numbers
        let key = |f: &Field| f.number.map_or_else(|| f.name.clone(), |n| n.to_string());
        let index = |l: &[Field]| l.iter().enumerate().map(|(i, f)| (key(f), i)).collect::<HashMap<_, _>>();
        let (ia, ib) = (index(a), index(b));
        for f in a {
            let at = [at, std::slice::from_ref(&f.name)].concat();
            match ib.get(&key(f)) {
                Some(i) => self.field(f, &b[*i], u, &at),
                None => {
                    // the same name with another number is another field
                    if let Some(g) = b.iter().find(|g| f.number.is_some() && g.name == f.name) {
                        let (x, y) = (f.number.unwrap_or_default().to_string(), g.number.unwrap_or_default().to_string());
                        self.say(u.weight(Weight::Breaks, Weight::Breaks), How::Changed, &at, text("arch.diff_number", "Its number was {before} and is {after}", &[("before", &x), ("after", &y)]));
                        continue;
                    }
                    let comes = if self.is_strict() { Weight::Breaks } else { Weight::Look };
                    let w = u.weight(comes, Weight::Breaks);
                    let what = if u.goes { text("arch.diff_field_gone", "It isn't there any more", &[]) } else { text("arch.diff_field_unused", "It isn't taken any more", &[]) };
                    self.say(w, How::Removed, &at, what);
                }
            }
        }
        for g in b.iter().filter(|g| !ia.contains_key(&key(g)) && !(g.number.is_some() && a.iter().any(|f| f.name == g.name))) {
            let at = [at, std::slice::from_ref(&g.name)].concat();
            if u.comes && g.needed && g.usual.is_empty() {
                self.say(Weight::Breaks, How::Added, &at, text("arch.diff_field_needed", "It's new, and has to be sent", &[]));
            } else {
                self.say(Weight::Fine, How::Added, &at, text("arch.diff_field_new", "It's new", &[]));
            }
        }
    }

    fn field(&mut self, f: &Field, g: &Field, u: Used, at: &[String]) {
        use Weight::*;
        self.out.texts += usize::from(f.about != g.about);
        self.old(f.old, g.old, at);
        if f.name != g.name {
            self.say(Look, How::Changed, at, text("arch.diff_renamed", "It's called {name} now. That changes code and JSON, but not what's sent", &[("name", &g.name)]));
        }
        // what a type is called isn't sent, so what counts is what's in it
        let names_count = self.kind == ContractKind::Graphql;
        if f.kind != g.kind && !names_count && core(&f.kind).0 == core(&g.kind).0 && let (Some((a, x)), Some((b, y))) = (laid_open(self.before, f), laid_open(self.after, g)) {
            if x.is_empty() || y.is_empty() || self.pairs.insert((x.into(), y.into(), u.comes, u.goes)) {
                self.fields(a, b, u, at);
            }
        } else if f.kind != g.kind {
            let values = [("before", f.kind.as_str()), ("after", g.kind.as_str())];
            let what = text("arch.diff_kind", "It was {before} and is {after}", &values);
            let w = match () {
                _ if self.kind == ContractKind::Grpc && same_on_the_wire(&f.kind, &g.kind) => u.weight(Look, Look),
                _ if bare(&f.kind) == bare(&g.kind) => u.weight(Look, Look),
                _ => u.weight(if fits(&f.kind, &g.kind) { Fine } else { Breaks }, if fits(&g.kind, &f.kind) { Fine } else { Breaks }),
            };
            self.say(w, How::Changed, at, what);
        }
        match (f.needed, g.needed) {
            (false, true) => self.say(u.weight(if g.usual.is_empty() { Breaks } else { Fine }, Fine), How::Changed, at, text("arch.diff_now_needed", "It always has to be there now", &[])),
            (true, false) => self.say(u.weight(Fine, Breaks), How::Changed, at, text("arch.diff_not_needed", "It can be left out now", &[])),
            _ => {}
        }
        let list = |l: &[String]| l.iter().cloned().collect::<BTreeSet<_>>();
        self.values(&list(&f.values), &list(&g.values), u, at);
        if f.limits != g.limits {
            let or_none = |s: &str| if s.is_empty() { "none".to_string() } else { s.to_string() };
            self.say(u.weight(Look, Look), How::Changed, at, text("arch.diff_limits", "Its limits were: {before}. They are: {after}", &[("before", &or_none(&f.limits)), ("after", &or_none(&g.limits))]));
        }
        if f.usual != g.usual {
            let or_none = |s: &str| if s.is_empty() { "nothing".to_string() } else { s.to_string() };
            self.say(u.weight(Look, Fine), How::Changed, at, text("arch.diff_usual", "If it isn't said it was {before} and is {after}", &[("before", &or_none(&f.usual)), ("after", &or_none(&g.usual))]));
        }
        if !f.inside.is_empty() && !g.inside.is_empty() {
            self.fields(&f.inside, &g.inside, u, at);
        }
    }

    fn values(&mut self, a: &BTreeSet<String>, b: &BTreeSet<String>, u: Used, at: &[String]) {
        use Weight::*;
        if a == b {
            return;
        }
        let some = |l: Vec<&String>| {
            let more = l.len().saturating_sub(6);
            let s = l.into_iter().take(6).cloned().collect::<Vec<_>>().join(", ");
            if more > 0 { format!("{s} +{more}") } else { s }
        };
        if a.is_empty() {
            return self.say(u.weight(Breaks, Fine), How::Changed, at, text("arch.diff_values_only", "It can only be one of these now: {values}", &[("values", &some(b.iter().collect()))]));
        }
        if b.is_empty() {
            return self.say(u.weight(Fine, Look), How::Changed, at, text("arch.diff_values_any", "It can be anything now, and not only one of some values", &[]));
        }
        let (gone, new): (Vec<&String>, Vec<&String>) = (a.difference(b).collect(), b.difference(a).collect());
        if !gone.is_empty() {
            self.say(u.weight(Breaks, Fine), How::Removed, at, text("arch.diff_values_gone", "Values that are gone: {values}", &[("values", &some(gone))]));
        }
        if !new.is_empty() {
            self.say(u.weight(Fine, Look), How::Added, at, text("arch.diff_values_new", "Values that are new: {values}", &[("values", &some(new))]));
        }
    }

    fn typed(&mut self, name: &str, x: &Type, y: &Type, u: Used) {
        use Weight::*;
        let at = [name.to_string()];
        self.out.texts += usize::from(x.about != y.about);
        self.old(x.old, y.old, &at);
        if x.sort != y.sort {
            return self.say(u.weight(Breaks, Breaks), How::Changed, &at, text("arch.diff_kind", "It was {before} and is {after}", &[("before", &x.sort), ("after", &y.sort)]));
        }
        if x.kind != y.kind {
            let w = u.weight(if fits(&x.kind, &y.kind) { Fine } else { Breaks }, if fits(&y.kind, &x.kind) { Fine } else { Breaks });
            self.say(w, How::Changed, &at, text("arch.diff_kind", "It was {before} and is {after}", &[("before", &x.kind), ("after", &y.kind)]));
        }
        self.fields(&x.fields, &y.fields, u, &at);
        if x.values.iter().chain(&y.values).any(|v| v.number.is_some()) {
            // by their numbers, which is what's sent
            let of = |t: &Type| t.values.iter().map(|v| (v.number, v.name.clone())).collect::<BTreeMap<_, _>>();
            let (a, b) = (of(x), of(y));
            for (n, v) in &a {
                if let Some(w) = b.get(n).filter(|w| *w != v) {
                    self.say(u.weight(Look, Look), How::Changed, &[&at[..], std::slice::from_ref(v)].concat(), text("arch.diff_renamed", "It's called {name} now. That changes code and JSON, but not what's sent", &[("name", w)]));
                }
            }
            let left = |l: &BTreeMap<Option<i64>, String>, o: &BTreeMap<Option<i64>, String>| l.iter().map(|(n, v)| if o.contains_key(n) { format!("{}", n.unwrap_or_default()) } else { v.clone() }).collect::<BTreeSet<_>>();
            self.values(&left(&a, &b), &left(&b, &a), u, &at);
        } else {
            let of = |t: &Type| t.values.iter().map(|v| v.name.clone()).collect::<BTreeSet<_>>();
            self.values(&of(x), &of(y), u, &at);
        }
        let of = |t: &Type| t.of.iter().cloned().collect::<BTreeSet<_>>();
        if x.sort == "union" {
            self.values(&of(x), &of(y), u, &at);
        } else if self.kind == ContractKind::Graphql {
            // it can be asked for by what it has in common with others
            for n in of(x).difference(&of(y)) {
                self.say(u.weight(Fine, Breaks), How::Removed, &at, text("arch.diff_not_one_of", "It isn't {name} any more", &[("name", n)]));
            }
            for n in of(y).difference(&of(x)) {
                self.say(Fine, How::Added, &at, text("arch.diff_one_of", "It's {name} as well now", &[("name", n)]));
            }
        }
        let free: Vec<&String> = x.kept_free.iter().filter(|f| !y.kept_free.contains(f)).collect();
        if !free.is_empty() {
            self.say(Look, How::Removed, &at, text("arch.diff_free", "These numbers and names can be used again, which isn't safe: {values}", &[("values", &free.into_iter().take(6).cloned().collect::<Vec<_>>().join(", "))]));
        }
    }
}

fn is_success(code: &str) -> bool {
    code.starts_with('2') || code == "default"
}
