//! The schema language of GraphQL: types, and what can be asked for, changed and listened to.

use super::words::{Language, Word, Words, split};
use super::{Budget, Field, Group, Item, Outline, Part, Trouble, Type, Value, Way, brief};
use std::collections::BTreeMap;

/// How deep values and lists can be in each other.
const DEEPEST: usize = 40;

struct Reads {
    w: Words,
    types: BTreeMap<String, Type>,
    /// The fields of each type with what they take, as only those of the first types are operations.
    takes: BTreeMap<(String, String), Vec<Field>>,
    budget: Budget,
    roots: Vec<(&'static str, String)>,
}

pub(super) fn read(text: &str) -> Result<Outline, Trouble> {
    let w = Words::new(split(text, Language::Graphql)?);
    if w.peek().is_none() {
        return Err(Trouble::new(None, "There's nothing in it"));
    }
    let mut r = Reads { w, types: BTreeMap::new(), takes: BTreeMap::new(), budget: Budget::default(), roots: vec![] };
    let mut o = Outline { language: "GraphQL".into(), ..Default::default() };
    while r.w.peek().is_some() {
        r.definition(&mut o)?;
    }
    let mut roots = std::mem::take(&mut r.roots);
    if roots.is_empty() {
        roots = vec![("query", "Query".into()), ("mutation", "Mutation".into()), ("subscription", "Subscription".into())];
    }
    for (verb, name) in roots {
        let Some(t) = r.types.remove(&name) else { continue };
        let title = match verb {
            "query" => "Queries",
            "mutation" => "Mutations",
            _ => "Subscriptions",
        };
        let mut g = Group { name: title.into(), about: t.about, items: vec![] };
        for f in t.fields {
            let takes = r.takes.remove(&(name.clone(), f.name.clone())).unwrap_or_default();
            let mut parts = vec![];
            if !takes.is_empty() {
                parts.push(Part { name: "Takes".into(), way: Way::In, about: String::new(), fields: takes, forms: vec![], optional: false });
            }
            let (item, about, old) = (f.name.clone(), f.about.clone(), f.old);
            parts.push(Part { name: "Gives".into(), way: Way::Out, about: String::new(), fields: vec![Field { name: "answer".into(), about: String::new(), old: false, ..f }], forms: vec![], optional: false });
            g.items.push(Item { verb: verb.into(), name: item, about, old, parts, ..Default::default() });
        }
        o.groups.push(g);
    }
    // a field of a type can take something as well
    for (of, t) in &mut r.types {
        for f in &mut t.fields {
            let takes = r.takes.remove(&(of.clone(), f.name.clone())).unwrap_or_default();
            f.inside = takes.into_iter().map(|t| Field { name: format!("takes {}", t.name), ..t }).collect();
        }
    }
    // what's known without being said, and what's nowhere
    let known: Vec<String> = r.types.keys().cloned().collect();
    let known = |n: &String| known.binary_search(n).is_ok();
    fn keep(l: &mut [Field], known: &dyn Fn(&String) -> bool) {
        for f in l {
            f.of.retain(|n| known(n));
            keep(&mut f.inside, known);
        }
    }
    r.types.values_mut().for_each(|t| {
        keep(&mut t.fields, &known);
        t.of.retain(|n| known(n));
    });
    o.groups.iter_mut().flat_map(|g| &mut g.items).flat_map(|i| &mut i.parts).for_each(|p| keep(&mut p.fields, &known));
    o.types = r.types;
    o.cut(&r.budget);
    Ok(o)
}

impl Reads {
    fn text(&mut self) -> String {
        match self.w.peek() {
            Some(Word::Text(s)) => {
                let s = brief(s);
                self.w.next();
                s
            }
            _ => String::new(),
        }
    }

    fn definition(&mut self, o: &mut Outline) -> Result<(), Trouble> {
        let about = self.text();
        let more = self.w.takes("extend");
        let line = self.w.line();
        let word = self.w.name("a type")?;
        match word.as_str() {
            "schema" => {
                if !more {
                    o.about = about;
                }
                self.hints()?;
                if self.w.take('{') {
                    while !self.w.take('}') {
                        self.text();
                        let verb = match self.w.name("query, mutation or subscription")?.as_str() {
                            "query" => "query",
                            "mutation" => "mutation",
                            "subscription" => "subscription",
                            _ => return self.w.no("query, mutation or subscription"),
                        };
                        self.w.need(':')?;
                        let name = self.w.name("a type")?;
                        self.roots.push((verb, name));
                    }
                }
            }
            sort @ ("type" | "interface" | "input") => {
                let name = self.w.name("the name of the type")?;
                let mut t = Type { sort: if sort == "type" { "object".into() } else { sort.into() }, about, ..Default::default() };
                if self.w.takes("implements") {
                    self.w.take('&');
                    while let Some(Word::Name(n)) = self.w.peek() {
                        t.of.push(n.clone());
                        self.w.next();
                        self.w.take('&');
                    }
                }
                self.hints()?;
                if self.w.take('{') {
                    while !self.w.take('}') {
                        let (f, takes) = self.field(sort == "input")?;
                        if self.budget.field() {
                            if !takes.is_empty() {
                                self.takes.insert((name.clone(), f.name.clone()), takes);
                            }
                            t.fields.push(f);
                        }
                    }
                }
                self.put(name, t);
            }
            "enum" => {
                let name = self.w.name("the name of the enum")?;
                self.hints()?;
                let mut t = Type { sort: "enum".into(), about, ..Default::default() };
                if self.w.take('{') {
                    while !self.w.take('}') {
                        let about = self.text();
                        let name = self.w.name("a value")?;
                        let (old, why) = self.hints()?;
                        if self.budget.field() {
                            t.values.push(Value { name, about: [about, why].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" "), old, number: None });
                        }
                    }
                }
                self.put(name, t);
            }
            "union" => {
                let name = self.w.name("the name of the union")?;
                self.hints()?;
                let mut t = Type { sort: "union".into(), about, ..Default::default() };
                if self.w.take('=') {
                    self.w.take('|');
                    loop {
                        t.of.push(self.w.name("a type")?);
                        if !self.w.take('|') {
                            break;
                        }
                    }
                }
                self.put(name, t);
            }
            "scalar" => {
                let name = self.w.name("the name of the scalar")?;
                self.hints()?;
                self.put(name, Type { sort: "scalar".into(), about, ..Default::default() });
            }
            "directive" => {
                self.w.need('@')?;
                self.w.name("the name of the directive")?;
                if self.w.sees('(') {
                    self.w.skip()?;
                }
                self.w.takes("repeatable");
                if !self.w.takes("on") {
                    return self.w.no("“on”");
                }
                self.w.take('|');
                loop {
                    self.w.name("a place")?;
                    if !self.w.take('|') {
                        break;
                    }
                }
            }
            "query" | "mutation" | "subscription" | "fragment" => return Err(Trouble::new(Some(line), "It asks for something, and isn't a schema")),
            other => return Err(Trouble::new(Some(line), &format!("“{}” isn't known here", other.chars().take(40).collect::<String>()))),
        }
        Ok(())
    }

    /// Adds a type, or what's added to one that's there. What's added can come first.
    fn put(&mut self, name: String, t: Type) {
        match self.types.get_mut(&name) {
            Some(old) => {
                if old.about.is_empty() {
                    old.about = t.about;
                }
                old.fields.extend(t.fields);
                old.values.extend(t.values);
                old.of.extend(t.of);
            }
            None if self.budget.item() => drop(self.types.insert(name, t)),
            None => {}
        }
    }

    fn field(&mut self, input: bool) -> Result<(Field, Vec<Field>), Trouble> {
        let about = self.text();
        let name = self.w.name("a field")?;
        let mut takes = vec![];
        if !input && self.w.take('(') {
            while !self.w.take(')') {
                let (f, _) = self.field(true)?;
                if self.budget.field() {
                    takes.push(f);
                }
            }
        }
        self.w.need(':')?;
        let (kind, of, needed) = self.kind(0)?;
        let mut usual = String::new();
        if input && self.w.take('=') {
            usual = self.value(0)?;
        }
        let (old, why) = self.hints()?;
        let about = [about, why].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
        // what has a value of its own needn't be said
        let needed = needed && (usual.is_empty() || !input);
        Ok((Field { name, kind, of: vec![of], needed, old, about, usual, ..Default::default() }, takes))
    }

    /// In words, with the type in it and whether it's always there.
    fn kind(&mut self, depth: usize) -> Result<(String, String, bool), Trouble> {
        if depth > DEEPEST {
            return self.w.no("fewer lists in each other");
        }
        let (kind, of) = if self.w.take('[') {
            let (k, of, always) = self.kind(depth + 1)?;
            self.w.need(']')?;
            (format!("list of {k}{}", if always { "" } else { " or null" }), of)
        } else {
            let n = self.w.name("a type")?;
            (n.clone(), n)
        };
        let always = self.w.take('!');
        Ok((kind, of, always))
    }

    fn value(&mut self, depth: usize) -> Result<String, Trouble> {
        if depth > DEEPEST {
            return self.w.no("fewer values in each other");
        }
        match self.w.peek() {
            Some(Word::Sign('[' | '{')) => {
                self.w.skip()?;
                Ok("{…}".into())
            }
            Some(Word::Sign('$')) => {
                self.w.next();
                self.w.name("a name")
            }
            Some(Word::Name(_)) => self.w.name("a value"),
            Some(Word::Text(_)) => Ok(format!("“{}”", self.text())),
            _ => self.w.no("a value"),
        }
    }

    /// What's said about something with `@`. Tells whether it's on its way out, and why.
    fn hints(&mut self) -> Result<(bool, String), Trouble> {
        let (mut old, mut why) = (false, String::new());
        while self.w.take('@') {
            let name = self.w.name("the name of the directive")?;
            if name != "deprecated" {
                if self.w.sees('(') {
                    self.w.skip()?;
                }
                continue;
            }
            old = true;
            if self.w.take('(') {
                while !self.w.take(')') {
                    let key = self.w.name("a name")?;
                    self.w.need(':')?;
                    let v = if key == "reason" { self.text() } else { String::new() };
                    if v.is_empty() && !self.w.sees(')') && key != "reason" {
                        self.value(0)?;
                    } else {
                        why = v;
                    }
                }
            }
        }
        Ok((old, why))
    }
}
