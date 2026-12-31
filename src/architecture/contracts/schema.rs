//! What a JSON Schema says, in words. OpenAPI, AsyncAPI and the tools of MCP all use it, each a bit differently.

use super::node::{Node, unescaped};
use super::{Budget, DEEPEST, Field, Group, Item, MOST_ITEMS, Outline, Part, Trouble, Type, Value, Way, brief};
use std::collections::{BTreeMap, BTreeSet};

/// Where the types that have names of their own are.
const NAMED: [&str; 5] = ["#/components/schemas/", "#/definitions/", "#/$defs/", "#/components/messages/", "#/types/"];
/// How many references are followed one after the other.
const FAR: usize = 20;

pub(super) struct Schemas<'a> {
    pub root: &'a Node,
    /// Whether types are named, or written out wherever they're used.
    pub named: bool,
    pub budget: Budget,
    /// What refers to other files.
    pub outside: BTreeSet<String>,
    /// References that lead nowhere.
    pub lost: BTreeSet<String>,
    /// References that are being written out, to end where they'd begin anew.
    open: Vec<String>,
}

impl<'a> Schemas<'a> {
    pub fn new(root: &'a Node, named: bool) -> Self {
        Schemas { root, named, budget: Budget::default(), outside: BTreeSet::new(), lost: BTreeSet::new(), open: vec![] }
    }

    /// What a node really is, if it only says where that is.
    pub fn follow(&mut self, mut n: &'a Node) -> &'a Node {
        for _ in 0..FAR {
            let to = n.get("$ref").text();
            if to.is_empty() {
                return n;
            }
            match self.root.at(to) {
                Some(x) => n = x,
                None => {
                    if to.starts_with('#') { self.lost.insert(to.into()) } else { self.outside.insert(to.into()) };
                    return n;
                }
            }
        }
        n
    }

    /// The name of the type that a reference leads to.
    fn type_at(&self, to: &str) -> Option<String> {
        let name = NAMED.iter().find_map(|p| to.strip_prefix(p)).filter(|n| !n.contains('/'))?;
        self.root.at(to)?;
        Some(unescaped(name))
    }

    /// The type in words, and the types with names in it.
    fn kind(&mut self, n: &'a Node, depth: usize) -> (String, Vec<String>) {
        if depth > DEEPEST || !self.budget.step() {
            return ("…".into(), vec![]);
        }
        let to = n.get("$ref").text();
        if !to.is_empty() {
            if self.named && let Some(name) = self.type_at(to) {
                return (name.clone(), vec![name]);
            }
            if self.root.at(to).is_none() {
                if to.starts_with('#') { self.lost.insert(to.into()) } else { self.outside.insert(to.into()) };
                return (format!("see {to}"), vec![]);
            }
            let x = self.follow(n);
            return if std::ptr::eq(x, n) || !x.get("$ref").text().is_empty() { ("something that only leads to itself".into(), vec![]) } else { self.kind(x, depth + 1) };
        }
        let mut of = vec![];
        for (key, joint) in [("oneOf", " or "), ("anyOf", " or "), ("allOf", " and ")] {
            let l = n.get(key).list();
            if l.is_empty() || key == "allOf" && n.has("properties") {
                continue;
            }
            let mut words: Vec<String> = vec![];
            for x in l.iter().take(12) {
                let (k, o) = self.kind(x, depth + 1);
                if !words.contains(&k) {
                    words.push(k);
                }
                of.extend(o);
            }
            if l.len() > 12 {
                words.push(format!("{} more", l.len() - 12));
            }
            // descriptions and the like can stand there by themselves
            if words.len() > 1 {
                words.retain(|w| w != "anything");
            }
            of.dedup();
            return (words.join(joint), of);
        }
        let types: Vec<&str> = match n.get("type") {
            Node::List(l) => l.iter().map(|t| if *t == Node::Nothing { "null" } else { t.text() }).collect(),
            Node::Text(s) => vec![s],
            _ if n.has("properties") || n.has("additionalProperties") => vec!["object"],
            _ if n.has("items") => vec!["array"],
            _ if n.has("enum") || n.has("const") => vec!["string"],
            _ => vec!["anything"],
        };
        let mut words = vec![];
        for t in types.into_iter().take(12) {
            words.push(match t {
                "array" => {
                    let (k, o) = if n.has("items") { self.kind(n.get("items"), depth + 1) } else { ("anything".into(), vec![]) };
                    of.extend(o);
                    format!("list of {k}")
                }
                "object" if !n.has("properties") && n.get("additionalProperties").is_map() => {
                    let (k, o) = self.kind(n.get("additionalProperties"), depth + 1);
                    of.extend(o);
                    format!("map of {k}")
                }
                "null" => "null".into(),
                t => match n.get("format").text() {
                    "" => t.to_string(),
                    f => format!("{t} ({f})"),
                },
            });
        }
        if n.get("nullable").is_true() && !words.iter().any(|w| w == "null") {
            words.push("null".into());
        }
        (words.join(" or "), of)
    }

    /// What's inside of something without a name: its own fields, or those of what a list has.
    fn inside(&mut self, n: &'a Node, depth: usize) -> Vec<Field> {
        if depth > DEEPEST || !self.budget.step() {
            return vec![];
        }
        let to = n.get("$ref").text().to_string();
        if !to.is_empty() {
            if self.named && self.type_at(&to).is_some() || self.open.contains(&to) {
                return vec![];
            }
            let x = self.follow(n);
            if std::ptr::eq(x, n) {
                return vec![];
            }
            self.open.push(to);
            let out = self.inside(x, depth);
            self.open.pop();
            return out;
        }
        if n.has("items") {
            return self.inside(n.get("items"), depth + 1);
        }
        let mut out = self.fields(n, depth);
        if out.is_empty() && n.get("additionalProperties").is_map() {
            out = self.inside(n.get("additionalProperties"), depth + 1);
        }
        for key in ["oneOf", "anyOf"] {
            for x in n.get(key).list().iter().take(12) {
                for f in self.inside(x, depth + 1) {
                    if !out.iter().any(|o| o.name == f.name) {
                        // not all of them have it
                        out.push(Field { needed: false, ..f });
                    }
                }
            }
        }
        out
    }

    /// The fields of an object, with those that it has from others.
    pub fn fields(&mut self, n: &'a Node, depth: usize) -> Vec<Field> {
        let mut out: Vec<Field> = vec![];
        let mut at: BTreeMap<String, usize> = BTreeMap::new();
        for x in n.get("allOf").list().iter().take(50) {
            if !self.budget.step() {
                break;
            }
            let to = x.get("$ref").text().to_string();
            let own = if to.is_empty() {
                self.fields_of_depth(x, depth + 1)
            } else if self.open.contains(&to) || depth > DEEPEST {
                vec![]
            } else {
                let y = self.follow(x);
                self.open.push(to);
                let l = if std::ptr::eq(x, y) { vec![] } else { self.fields_of_depth(y, depth + 1) };
                self.open.pop();
                l
            };
            for f in own {
                match at.get(&f.name) {
                    Some(i) => out[*i] = f,
                    None => {
                        at.insert(f.name.clone(), out.len());
                        out.push(f);
                    }
                }
            }
        }
        let needed: BTreeSet<&str> = n.get("required").list().iter().map(Node::text).collect();
        for (name, x) in n.get("properties").map() {
            if !self.budget.field() {
                break;
            }
            let f = self.field(name, x, needed.contains(name), depth);
            match at.get(name) {
                Some(i) => out[*i] = f,
                None => {
                    at.insert(name.into(), out.len());
                    out.push(f);
                }
            }
        }
        // what's needed can also be said of a field that's from elsewhere
        for f in out.iter_mut().filter(|f| needed.contains(f.name.as_str())) {
            f.needed = true;
        }
        out
    }

    fn fields_of_depth(&mut self, n: &'a Node, depth: usize) -> Vec<Field> {
        if depth > DEEPEST { vec![] } else { self.fields(n, depth) }
    }

    pub fn field(&mut self, name: &str, n: &'a Node, needed: bool, depth: usize) -> Field {
        let (kind, of) = self.kind(n, depth);
        // what's said right there comes before what's said where it leads
        let x = self.follow(n);
        let about = if n.get("description").text().is_empty() && of.is_empty() { x.get("description").text() } else { n.get("description").text() };
        let own = if self.named && !of.is_empty() && n.has("$ref") { n } else { x };
        Field {
            name: name.into(),
            about: brief(about),
            needed,
            old: n.get("deprecated").is_true() || own.get("deprecated").is_true(),
            values: values(if own.has("items") && !own.has("enum") { own.get("items") } else { own }),
            limits: limits(own),
            usual: if own.has("default") { own.get("default").brief() } else { String::new() },
            number: None,
            inside: if depth < DEEPEST { self.inside(n, depth + 1) } else { vec![] },
            kind,
            of,
        }
    }

    /// What's sent or given as a whole, such as a body. Its fields if it has some of its own, and else a field for all of it.
    pub fn whole(&mut self, name: &str, n: &'a Node, needed: bool) -> Vec<Field> {
        if *n == Node::Nothing || !self.budget.field() {
            return vec![];
        }
        let f = self.field(name, n, needed, 0);
        if f.of.is_empty() && f.kind == "object" && !f.inside.is_empty() { f.inside } else { vec![f] }
    }

    pub fn typed(&mut self, n: &'a Node) -> Type {
        // a type can be another name for one
        let to = n.get("$ref").text();
        if !to.is_empty() {
            let (kind, of) = self.kind(n, 0);
            return Type { sort: "type".into(), kind, of, about: brief(n.get("description").text()), ..Default::default() };
        }
        let (kind, of) = self.kind(n, 0);
        let fields = self.fields(n, 0);
        let all = values(n);
        let sort = match () {
            _ if !all.is_empty() => "enum",
            _ if !n.get("oneOf").list().is_empty() || !n.get("anyOf").list().is_empty() => "union",
            _ if !fields.is_empty() || kind == "object" => "object",
            _ => "type",
        };
        let fields = if fields.is_empty() && sort == "type" { self.inside(n, 0) } else { fields };
        let parents: Vec<String> = n.get("allOf").list().iter().filter_map(|x| self.type_at(x.get("$ref").text())).collect();
        Type {
            sort: sort.into(),
            about: brief(n.get("description").text()),
            old: n.get("deprecated").is_true(),
            // the fields of what it's made of are among its own already
            of: if sort == "object" { parents } else { of },
            kind: if matches!(sort, "object" | "union") && fields.is_empty() || sort == "type" { [kind, limits(n)].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ") } else { String::new() },
            values: all.into_iter().map(|name| Value { name, ..Default::default() }).collect(),
            fields,
            kept_free: vec![],
        }
    }

    /// All types of a list, by their names.
    pub fn types(&mut self, list: &'a Node) -> BTreeMap<String, Type> {
        let mut out = BTreeMap::new();
        for (name, n) in list.map() {
            if !self.budget.item() {
                break;
            }
            self.open.push(format!("#/components/schemas/{name}"));
            let t = self.typed(n);
            self.open.pop();
            out.insert(name.to_string(), t);
        }
        out
    }

    /// Says what wasn't read.
    pub fn finish(self, o: &mut Outline) {
        let some = |l: &BTreeSet<String>| {
            let mut s = l.iter().take(5).cloned().collect::<Vec<_>>().join(", ");
            if l.len() > 5 {
                s += &format!(" and {} more", l.len() - 5);
            }
            s
        };
        if !self.outside.is_empty() {
            o.notes.push(format!("Other files and addresses aren't read: {}.", some(&self.outside)));
        }
        if !self.lost.is_empty() {
            o.notes.push(format!("These lead nowhere: {}.", some(&self.lost)));
        }
        o.cut(&self.budget);
    }
}

fn values(n: &Node) -> Vec<String> {
    if n.has("const") {
        return vec![n.get("const").brief()];
    }
    n.get("enum").list().iter().take(MOST_ITEMS).map(Node::brief).collect()
}

fn limits(n: &Node) -> String {
    let mut out: Vec<String> = vec![];
    let mut say = |key: &str, words: &str| {
        let v = n.get(key);
        if matches!(v, Node::Number(_) | Node::Text(_)) {
            out.push(words.replace("{}", v.text()));
        }
    };
    say("minimum", "at least {}");
    say("exclusiveMinimum", "more than {}");
    say("maximum", "at most {}");
    say("exclusiveMaximum", "less than {}");
    say("multipleOf", "a multiple of {}");
    say("minLength", "at least {} characters");
    say("maxLength", "at most {} characters");
    say("pattern", "like {}");
    say("minItems", "at least {} of them");
    say("maxItems", "at most {} of them");
    if n.get("uniqueItems").is_true() {
        out.push("each only once".into());
    }
    if n.get("readOnly").is_true() {
        out.push("only in answers".into());
    }
    if n.get("writeOnly").is_true() {
        out.push("never in answers".into());
    }
    out.join(", ")
}

/// A schema by itself, as a message has it.
pub(super) fn alone(n: &Node) -> Result<Outline, Trouble> {
    if !n.is_map() {
        return Err(Trouble::new(None, "It isn't a schema"));
    }
    let mut s = Schemas::new(n, true);
    let fields = s.whole(if n.get("title").text().is_empty() { "message" } else { n.get("title").text() }, n, true);
    let list = if n.has("$defs") { n.get("$defs") } else { n.get("definitions") };
    let types = s.types(list);
    let part = Part { name: "Message".into(), way: Way::Out, about: String::new(), fields };
    let item = Item { verb: "message".into(), name: n.get("title").text().into(), about: brief(n.get("description").text()), parts: vec![part], ..Default::default() };
    let mut o = Outline { title: n.get("title").text().into(), language: "JSON Schema".into(), groups: vec![Group { items: vec![item], ..Default::default() }], types, ..Default::default() };
    s.finish(&mut o);
    Ok(o)
}

/// The same in the language of Avro.
pub(super) fn avro(n: &Node) -> Result<Outline, Trouble> {
    struct Reads {
        types: BTreeMap<String, Type>,
        budget: Budget,
    }
    impl Reads {
        fn kind(&mut self, n: &Node, depth: usize) -> (String, Vec<String>) {
            if depth > DEEPEST {
                return ("…".into(), vec![]);
            }
            let known = ["null", "boolean", "int", "long", "float", "double", "bytes", "string"];
            match n {
                Node::Text(s) if known.contains(&s.as_str()) => (s.clone(), vec![]),
                Node::Text(s) => (s.clone(), vec![s.clone()]),
                Node::List(l) => {
                    let all: Vec<_> = l.iter().take(20).map(|x| self.kind(x, depth + 1)).collect();
                    (all.iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join(" or "), all.into_iter().flat_map(|x| x.1).collect())
                }
                Node::Map(_) => match n.get("type") {
                    Node::Text(t) if t == "array" => {
                        let (k, of) = self.kind(n.get("items"), depth + 1);
                        (format!("list of {k}"), of)
                    }
                    Node::Text(t) if t == "map" => {
                        let (k, of) = self.kind(n.get("values"), depth + 1);
                        (format!("map of {k}"), of)
                    }
                    Node::Text(t) if matches!(t.as_str(), "record" | "enum" | "fixed" | "error") => {
                        let name = match n.get("name").text() {
                            "" => t.clone(),
                            s => s.to_string(),
                        };
                        self.typed(&name, n, depth + 1);
                        (name.clone(), vec![name])
                    }
                    Node::Text(t) => match n.get("logicalType").text() {
                        "" => (t.clone(), vec![]),
                        l => (format!("{t} ({l})"), vec![]),
                    },
                    x => self.kind(x, depth + 1),
                },
                _ => ("anything".into(), vec![]),
            }
        }

        fn typed(&mut self, name: &str, n: &Node, depth: usize) {
            if self.types.contains_key(name) || !self.budget.item() {
                return;
            }
            // so that one that's in itself ends
            self.types.insert(name.into(), Type::default());
            let mut fields = vec![];
            for f in n.get("fields").list() {
                if !self.budget.field() {
                    break;
                }
                let (kind, of) = self.kind(f.get("type"), depth);
                let usual = if f.has("default") { f.get("default").brief() } else { String::new() };
                fields.push(Field { name: f.get("name").text().into(), kind, of, needed: !f.has("default"), about: brief(f.get("doc").text()), usual, ..Default::default() });
            }
            let values = n.get("symbols").list().iter().map(|s| Value { name: s.text().into(), ..Default::default() }).collect();
            let sort = n.get("type").text().to_string();
            self.types.insert(name.into(), Type { sort, about: brief(n.get("doc").text()), fields, values, ..Default::default() });
        }
    }
    let mut r = Reads { types: BTreeMap::new(), budget: Budget::default() };
    let (kind, of) = r.kind(n, 0);
    if kind == "anything" || kind.is_empty() {
        return Err(Trouble::new(None, "It isn't a schema of Avro"));
    }
    let name = n.get("name").text().to_string();
    let part = Part { name: "Message".into(), way: Way::Out, about: String::new(), fields: vec![Field { name: "message".into(), kind, of, needed: true, ..Default::default() }] };
    let item = Item { verb: "message".into(), name: name.clone(), about: brief(n.get("doc").text()), parts: vec![part], ..Default::default() };
    let mut o = Outline { title: name, language: "Avro".into(), groups: vec![Group { items: vec![item], ..Default::default() }], types: r.types, ..Default::default() };
    o.cut(&r.budget);
    Ok(o)
}
