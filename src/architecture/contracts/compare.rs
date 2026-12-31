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
    let used = used(kind, before, after);
    for (name, x) in &before.types {
        let u = used.get(name.as_str()).copied().unwrap_or_default();
        match after.types.get(name) {
            Some(y) => c.typed(std::slice::from_ref(name), x, y, u),
            // where it was used something else is said to be there now
            None => c.say(Weight::Fine, How::Removed, std::slice::from_ref(name), text("arch.diff_type_gone", "This type isn't there any more", &[])),
        }
    }
    for name in after.types.keys().filter(|n| !before.types.contains_key(*n)) {
        c.say(Weight::Fine, How::Added, std::slice::from_ref(name), text("arch.diff_type_new", "This type is new", &[]));
    }
    if kind == ContractKind::Grpc && before.title != after.title {
        // a method is asked for by the name of its service, which begins with that of the package
        let w = if before.items() > 0 { Weight::Breaks } else { Weight::Look };
        c.say(w, How::Changed, &["package".into()], text("arch.diff_kind", "It was {before} and is {after}", &[("before", or(&before.title, "nothing")), ("after", or(&after.title, "nothing"))]));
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

fn or<'a>(s: &'a str, none: &'a str) -> &'a str {
    if s.is_empty() { none } else { s }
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
fn used<'a>(kind: ContractKind, a: &'a Outline, b: &'a Outline) -> HashMap<&'a str, Used> {
    fn names<'a>(l: &'a [Field], out: &mut Vec<&'a str>, takes: &mut Option<Vec<&'a str>>) {
        for f in l {
            out.extend(f.of.iter().map(String::as_str));
            match takes {
                Some(t) => names(&f.inside, t, &mut None),
                None => names(&f.inside, out, takes),
            }
        }
    }
    let mut out: HashMap<&str, Used> = HashMap::new();
    for o in [a, b] {
        if o.items() == 0 {
            out.extend(o.types.keys().map(|k| (k.as_str(), Used { comes: true, goes: true })));
            continue;
        }
        // what a field takes is sent, though the type that it's a field of comes out
        let mut takes = (kind == ContractKind::Graphql).then(Vec::new);
        for way in [Way::Out, Way::In] {
            let mut todo = if way == Way::In { takes.take().unwrap_or_default() } else { vec![] };
            o.groups.iter().flat_map(|g| &g.items).flat_map(|i| &i.parts).filter(|p| p.way == way).for_each(|p| names(&p.fields, &mut todo, &mut takes));
            let mut seen: BTreeSet<&str> = BTreeSet::new();
            while let Some(n) = todo.pop() {
                if !seen.insert(n) {
                    continue;
                }
                let u = out.entry(n).or_default();
                if way == Way::In { u.comes = true } else { u.goes = true };
                if let Some(t) = o.types.get(n) {
                    names(&t.fields, &mut todo, &mut takes);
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
    // the same goes for what a list has in it
    let one = |k: &str, x: &str| {
        let ((a, k), (b, x)) = (core(k), core(x));
        a == b && (k == x || x == "anything" || k.split(" (").next() == Some("integer") && x.split(" (").next() == Some("number"))
    };
    s.iter().all(|k| l.contains("anything") || l.iter().any(|x| one(k, x)))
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

/// The same for lists of these.
fn is_sent_alike(a: &str, b: &str) -> bool {
    let ((p, a), (q, b)) = (core(a), core(b));
    p == q && same_on_the_wire(a, b)
}

/// Types of messages that are read all the same if one stands where the other was.
fn same_on_the_wire(a: &str, b: &str) -> bool {
    [&["int32", "int64", "uint32", "uint64", "bool"][..], &["sint32", "sint64"], &["string", "bytes"], &["fixed32", "sfixed32"], &["fixed64", "sfixed64"]].iter().any(|l| l.contains(&a) && l.contains(&b))
}

/// What a kind is a list or a map of, with how it's said.
fn core(kind: &str) -> (&str, &str) {
    let mut rest = kind;
    while let Some(r) = rest.strip_prefix("list of ").or(rest.strip_prefix("map of ")).or(rest.strip_prefix("stream of ")) {
        rest = r;
    }
    (&kind[..kind.len() - rest.len()], rest)
}

/// Without that it can be nothing, if that's said of both.
fn there<'a>(a: &'a str, b: &'a str) -> (&'a str, &'a str) {
    a.strip_suffix(" or null").zip(b.strip_suffix(" or null")).unwrap_or((a, b))
}

/// The type with a name that a kind stands for in the end.
fn named<'a>(o: &'a Outline, f: &'a Field, rest: &str) -> Option<(&'a str, &'a Type)> {
    let name = f.of.iter().find(|n| *n == rest)?;
    o.types.get_key_value(name).map(|(n, t)| (n.as_str(), t))
}

/// The same in a message, where a name can mean another type than one that's called the same elsewhere. What stands before it is said as well.
fn named_in_message<'a>(o: &'a Outline, f: &'a Field) -> (&'a str, Option<(&'a str, &'a Type)>) {
    let kind = present(&f.kind);
    (&kind[..kind.rfind(' ').map_or(0, |i| i + 1)], f.of.first().and_then(|n| o.types.get_key_value(n)).map(|(n, t)| (n.as_str(), t)))
}

/// Without that one can tell if it was sent, which changes nothing of how it's sent.
fn present(kind: &str) -> &str {
    kind.strip_suffix(" or nothing").unwrap_or(kind)
}

/// The only values that there can be, whether they've a name of their own or not.
fn listed(o: &Outline, f: &Field, rest: &str) -> Option<BTreeSet<String>> {
    match named(o, f, rest) {
        Some((_, t)) => (t.sort == "enum").then(|| t.values.iter().map(|v| v.name.clone()).collect()),
        None => (!f.values.is_empty()).then(|| f.values.iter().cloned().collect()),
    }
}

/// What a part of OpenAPI has in it in each of the ways it can be written, and what comes with all of them.
fn forms(p: &Part) -> (Vec<(&str, Vec<Field>)>, Vec<Field>) {
    let mut out = vec![];
    let (own, with): (Vec<&Field>, Vec<&Field>) = p.fields.iter().partition(|f| !f.name.ends_with(" (header)"));
    let several = own.iter().any(|f| f.name.starts_with("body as "));
    for mime in &p.forms {
        let one = own.iter().find(|f| f.name.strip_prefix("body as ").is_some_and(|l| l.split(", ").any(|m| m == mime)));
        let fields = match one {
            Some(f) if f.kind == "object" && !f.inside.is_empty() => f.inside.clone(),
            Some(f) => vec![Field { name: "body".into(), ..(*f).clone() }],
            None if several => vec![],
            None => own.iter().map(|f| (*f).clone()).collect(),
        };
        // what's behind it, such as how letters are written, is none of the kind
        out.push((mime.split(';').next().unwrap_or_default().trim(), fields));
    }
    (out, with.into_iter().cloned().collect())
}

/// The fields of what a kind stands for in the end.
fn laid_open<'a>(o: &'a Outline, f: &'a Field, rest: &str) -> Option<&'a [Field]> {
    match o.types.get(rest) {
        Some(t) => (matches!(t.sort.as_str(), "object" | "message") && f.of.iter().any(|n| n == rest)).then_some(&t.fields[..]),
        None => (rest == "object" && !f.inside.is_empty()).then_some(&f.inside[..]),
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

    fn item(&mut self, x: &Item, y: &Item) {
        let at = [title(y)];
        self.out.texts += usize::from((&x.about, &x.summary) != (&y.about, &y.summary));
        self.old(x.old, y.old, &at);
        let name = |p: &Part| (p.way, p.name.clone());
        for p in &x.parts {
            match y.parts.iter().find(|q| name(q) == name(p)) {
                Some(q) if p.name == "Path" || p.name == "In the address" => {
                    // by where they are, as only that matters
                    let by_place = |p: &Part, path: &str| -> Vec<Field> {
                        let order: Vec<&str> = path.split('{').skip(1).filter_map(|s| s.split('}').next()).collect();
                        p.fields.iter().map(|f| Field { name: order.iter().position(|o| *o == f.name).map_or(f.name.clone(), |i| format!("{{{}}}", i + 1)), ..f.clone() }).collect()
                    };
                    self.fields(&by_place(p, &x.name), &by_place(q, &y.name), Used::of(p.way), &[&at[..], std::slice::from_ref(&p.name)].concat());
                }
                Some(q) => {
                    self.out.texts += usize::from(p.about != q.about && p.forms == q.forms);
                    let at = [&at[..], std::slice::from_ref(&p.name)].concat();
                    match (p.optional, q.optional) {
                        (true, false) => self.say(Weight::Breaks, How::Changed, &at, text("arch.diff_now_needed", "It always has to be there now", &[])),
                        (false, true) => self.say(Weight::Fine, How::Changed, &at, text("arch.diff_not_needed", "It can be left out now", &[])),
                        _ => {}
                    }
                    if p.forms.is_empty() || q.forms.is_empty() || p.forms == q.forms { self.fields(&p.fields, &q.fields, Used::of(p.way), &at) } else { self.forms(p, q, &at) }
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
                _ if q.optional => self.say(Weight::Fine, How::Added, &at, text("arch.diff_part_new", "It's new", &[])),
                _ if !self.is_whole(q) => self.fields(&[], &q.fields, Used::of(q.way), &at),
                _ if q.way == Way::Out && (self.kind != ContractKind::Openapi || is_success(&q.name)) => {
                    self.say(Weight::Look, How::Added, &at, text("arch.diff_answer_new", "It's new, and not everybody may know what to do with it", &[]));
                }
                _ => self.say(Weight::Fine, How::Added, &at, text("arch.diff_part_new", "It's new", &[])),
            }
        }
    }

    /// The same part in each way that it can be written. One that isn't taken or given any more is a loss for whoever used that.
    fn forms(&mut self, p: &Part, q: &Part, at: &[String]) {
        let ((a, own), (b, theirs)) = (forms(p), forms(q));
        let u = Used::of(p.way);
        self.fields(&own, &theirs, u, at);
        let same = |x: &str, y: &str| x.eq_ignore_ascii_case(y) || x == "*/*" || y == "*/*";
        let mut done: Vec<(&[Field], &[Field])> = vec![];
        for (mime, x) in &a {
            match b.iter().find(|y| same(mime, y.0)) {
                Some((_, y)) if !done.iter().any(|d| *d == (&x[..], &y[..])) => {
                    done.push((x, y));
                    self.fields(x, y, u, &if a.len() > 1 { [at, &[mime.to_string()]].concat() } else { at.to_vec() });
                }
                Some(_) => {}
                None => self.say(Weight::Breaks, How::Removed, at, text("arch.diff_form_gone", "It can't be written as {name} any more", &[("name", mime)])),
            }
        }
        for (mime, _) in b.iter().filter(|y| !a.iter().any(|x| same(x.0, y.0))) {
            self.say(Weight::Fine, How::Added, at, text("arch.diff_form_new", "It can be written as {name} as well now", &[("name", mime)]));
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
        fn names(l: &[Field]) -> HashMap<&str, &Field> {
            l.iter().rev().filter(|f| f.number.is_some()).map(|f| (f.name.as_str(), f)).collect()
        }
        let (na, nb) = (names(a), names(b));
        for f in a {
            let at = [at, std::slice::from_ref(&f.name)].concat();
            match ib.get(&key(f)) {
                Some(i) => self.field(f, &b[*i], u, &at),
                None => {
                    // the same name with another number is another field
                    if let Some(g) = nb.get(f.name.as_str()).filter(|_| f.number.is_some()) {
                        let (x, y) = (f.number.unwrap_or_default().to_string(), g.number.unwrap_or_default().to_string());
                        self.say(u.weight(Weight::Breaks, Weight::Breaks), How::Changed, &at, text("arch.diff_number", "Its number was {before} and is {after}", &[("before", &x), ("after", &y)]));
                        continue;
                    }
                    // elsewhere what isn't known is passed over
                    let comes = if self.kind == ContractKind::Graphql { Weight::Breaks } else { Weight::Look };
                    let w = u.weight(comes, Weight::Breaks);
                    let what = if u.goes { text("arch.diff_field_gone", "It isn't there any more", &[]) } else { text("arch.diff_field_unused", "It isn't taken any more", &[]) };
                    self.say(w, How::Removed, &at, what);
                }
            }
        }
        for g in b.iter().filter(|g| !ia.contains_key(&key(g)) && !(g.number.is_some() && na.contains_key(g.name.as_str()))) {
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
        let done = self.other_name(f, g, u, at);
        if !done && f.kind != g.kind {
            let values = [("before", f.kind.as_str()), ("after", g.kind.as_str())];
            let what = text("arch.diff_kind", "It was {before} and is {after}", &values);
            let w = match () {
                _ if self.kind == ContractKind::Grpc && (present(&f.kind) == present(&g.kind) || is_sent_alike(present(&f.kind), present(&g.kind))) => u.weight(Look, Look),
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
        if !done {
            self.values(&list(&f.values), &list(&g.values), u, at);
        }
        if f.limits != g.limits {
            self.say(u.weight(Look, Look), How::Changed, at, text("arch.diff_limits", "Its limits were: {before}. They are: {after}", &[("before", or(&f.limits, "none")), ("after", or(&g.limits, "none"))]));
        }
        if f.usual != g.usual {
            self.say(u.weight(Look, Fine), How::Changed, at, text("arch.diff_usual", "If it isn't said it was {before} and is {after}", &[("before", or(&f.usual, "nothing")), ("after", or(&g.usual, "nothing"))]));
        }
        if self.kind == ContractKind::Graphql {
            // what a field takes
            self.fields(&f.inside, &g.inside, Used::of(Way::In), at);
        } else if f.kind == g.kind || !f.inside.is_empty() && !g.inside.is_empty() {
            self.fields(&f.inside, &g.inside, u, at);
        }
    }

    /// If a type has another name or none any more, what counts is what's in it. Tells whether that was compared.
    fn other_name(&mut self, f: &Field, g: &Field, u: Used, at: &[String]) -> bool {
        if self.kind == ContractKind::Graphql || f.kind == g.kind && f.of == g.of {
            return false;
        }
        let (before, after) = (self.before, self.after);
        let ((from, a), (to, b), kinds) = if self.kind == ContractKind::Grpc {
            (named_in_message(before, f), named_in_message(after, g), None)
        } else {
            let (x, y) = there(&f.kind, &g.kind);
            let ((from, x), (to, y)) = (core(x), core(y));
            ((from, named(before, f, x)), (to, named(after, g, y)), Some((x, y)))
        };
        if from != to {
            return false;
        }
        if let (Some((x, a)), Some((y, b))) = (a, b) && a.sort == b.sort {
            // under the same name they're looked at as types
            if x != y && self.pairs.insert((x.into(), y.into(), u.comes, u.goes)) {
                self.typed(at, a, b, u);
            }
            return true;
        }
        let Some((x, y)) = kinds else { return false };
        if let (Some(a), Some(b)) = (laid_open(before, f, x), laid_open(after, g, y)) {
            self.fields(a, b, u, at);
            return true;
        }
        if let (Some(a), Some(b)) = (listed(before, f, x), listed(after, g, y)) {
            self.values(&a, &b, u, at);
            return true;
        }
        false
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

    fn typed(&mut self, at: &[String], x: &Type, y: &Type, u: Used) {
        use Weight::*;
        self.out.texts += usize::from(x.about != y.about);
        self.old(x.old, y.old, &at);
        if x.sort != y.sort {
            return self.say(u.weight(Breaks, Breaks), How::Changed, at, text("arch.diff_kind", "It was {before} and is {after}", &[("before", &x.sort), ("after", &y.sort)]));
        }
        // what it's limited to is said behind it
        let ((a, before), (b, after)) = (x.kind.split_once(", ").unwrap_or((&x.kind, "")), y.kind.split_once(", ").unwrap_or((&y.kind, "")));
        if a != b {
            let w = match bare(a) == bare(b) {
                true => u.weight(Look, Look),
                false => u.weight(if fits(a, b) { Fine } else { Breaks }, if fits(b, a) { Fine } else { Breaks }),
            };
            self.say(w, How::Changed, at, text("arch.diff_kind", "It was {before} and is {after}", &[("before", a), ("after", b)]));
        }
        if before != after {
            self.say(u.weight(Look, Look), How::Changed, at, text("arch.diff_limits", "Its limits were: {before}. They are: {after}", &[("before", or(before, "none")), ("after", or(after, "none"))]));
        }
        self.fields(&x.fields, &y.fields, u, &at);
        if x.values.iter().chain(&y.values).any(|v| v.number.is_some()) {
            // by their numbers, which is what's sent
            let of = |t: &Type| t.values.iter().map(|v| (v.number, v.name.clone())).collect::<BTreeMap<_, _>>();
            let (a, b) = (of(x), of(y));
            for (n, v) in &a {
                if let Some(w) = b.get(n).filter(|w| *w != v) {
                    self.say(u.weight(Look, Look), How::Changed, &[at, std::slice::from_ref(v)].concat(), text("arch.diff_renamed", "It's called {name} now. That changes code and JSON, but not what's sent", &[("name", w)]));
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
                self.say(u.weight(Fine, Breaks), How::Removed, at, text("arch.diff_not_one_of", "It isn't {name} any more", &[("name", n)]));
            }
            for n in of(y).difference(&of(x)) {
                self.say(Fine, How::Added, at, text("arch.diff_one_of", "It's {name} as well now", &[("name", n)]));
            }
        }
        let free: Vec<&String> = x.kept_free.iter().filter(|f| !y.kept_free.contains(f)).collect();
        if !free.is_empty() {
            self.say(Look, How::Removed, at, text("arch.diff_free", "These numbers and names can be used again, which isn't safe: {values}", &[("values", &free.into_iter().take(6).cloned().collect::<Vec<_>>().join(", "))]));
        }
    }
}

fn is_success(code: &str) -> bool {
    code.starts_with('2') || code == "default"
}
