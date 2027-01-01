//! `.proto` files: services with what they do, messages, and enums.

use super::words::{Language, Word, Words, split};
use super::{Budget, Field, Group, Item, MOST_ITEMS, Outline, Part, Trouble, Type, Value, Way, brief};
use std::collections::BTreeMap;

/// How deep messages can be in each other.
const DEEPEST: usize = 40;
const SCALARS: [&str; 15] = [
    "double", "float", "int32", "int64", "uint32", "uint64", "sint32", "sint64", "fixed32", "fixed64", "sfixed32", "sfixed64", "bool", "string", "bytes",
];

struct Reads {
    w: Words,
    o: Outline,
    budget: Budget,
    package: String,
    /// What each file has that's named in here.
    imports: Vec<String>,
}

pub(super) fn read(text: &str) -> Result<Outline, Trouble> {
    let w = Words::new(split(text, Language::Proto)?);
    let mut r = Reads { w, o: Outline::default(), budget: Budget::default(), package: String::new(), imports: vec![] };
    let mut syntax = "proto2".to_string();
    if r.w.peek().is_none() {
        return Err(Trouble::new(None, "There's nothing in it"));
    }
    while r.w.peek().is_some() {
        let about = r.w.comment();
        if r.w.take(';') {
            continue;
        }
        let line = r.w.line();
        match r.w.name("a message, an enum or a service")?.as_str() {
            what @ ("syntax" | "edition") => {
                r.w.need('=')?;
                syntax = match r.w.next() {
                    Some(Word::Text(s)) => if what == "edition" { format!("edition {s}") } else { s },
                    _ => return Err(Trouble::new(Some(line), "It doesn't say which version it is")),
                };
                r.w.need(';')?;
            }
            "package" => {
                r.package = r.w.name("the name of the package")?;
                r.w.need(';')?;
            }
            "import" => {
                let _ = r.w.takes("public") || r.w.takes("weak");
                match r.w.next() {
                    Some(Word::Text(s)) => r.imports.push(s),
                    _ => return Err(Trouble::new(Some(line), "It doesn't say which file it needs")),
                }
                r.w.need(';')?;
            }
            "option" => r.option()?,
            "message" => r.message("", about, 0)?,
            "enum" => r.choice("", about)?,
            "service" => r.service(about)?,
            "extend" => {
                r.w.name("a message")?;
                r.w.skip()?;
            }
            other => return Err(Trouble::new(Some(line), &format!("“{}” isn't known here", other.chars().take(40).collect::<String>()))),
        }
    }
    r.o.language = format!("Protobuf, {syntax}");
    r.o.title = r.package.clone();
    if !r.imports.is_empty() {
        let l = r.imports.iter().take(5).cloned().collect::<Vec<_>>().join(", ");
        let more = r.imports.len().saturating_sub(5);
        r.o.notes.push(format!("Other files aren't read: {l}{}.", if more > 0 { format!(" and {more} more") } else { String::new() }));
    }
    r.link();
    let budget = std::mem::take(&mut r.budget);
    r.o.cut(&budget);
    Ok(r.o)
}

impl Reads {
    /// `option … = …;`, after the first word.
    fn option(&mut self) -> Result<(), Trouble> {
        while !self.w.take(';') {
            match self.w.peek() {
                None => return self.w.no("“;”"),
                Some(Word::Sign('{' | '(' | '[')) => self.w.skip()?,
                _ => drop(self.w.next()),
            }
        }
        Ok(())
    }

    /// What's in brackets behind a field. Tells whether it's on its way out, and what it is if it isn't said.
    fn hints(&mut self) -> Result<(bool, String), Trouble> {
        let (mut old, mut usual) = (false, String::new());
        if !self.w.sees('[') {
            return Ok((old, usual));
        }
        self.w.next();
        while !self.w.take(']') {
            let deprecated = self.w.is("deprecated");
            let default = self.w.is("default");
            match self.w.peek() {
                None => return self.w.no("“]”"),
                Some(Word::Sign('{' | '(' | '[')) => self.w.skip()?,
                _ => drop(self.w.next()),
            }
            if (deprecated || default) && self.w.take('=') {
                let v = match self.w.next() {
                    Some(Word::Name(n)) => n,
                    Some(Word::Text(s)) => format!("“{s}”"),
                    _ => return self.w.no("a value"),
                };
                if deprecated { old = v == "true" } else { usual = v }
            }
        }
        Ok((old, usual))
    }

    fn number(&mut self) -> Result<i64, Trouble> {
        let line = self.w.line();
        let n = self.w.name("a number")?;
        let (minus, digits) = n.strip_prefix('-').map_or((1, n.as_str()), |d| (-1, d));
        let read = digits.strip_prefix("0x").or(digits.strip_prefix("0X")).map_or_else(|| digits.parse(), |h| i64::from_str_radix(h, 16));
        read.ok().and_then(|n: i64| n.checked_mul(minus)).ok_or_else(|| Trouble::new(Some(line), &format!("“{}” isn't a number", n.chars().take(40).collect::<String>())))
    }

    fn reserved(&mut self, free: &mut Vec<String>) -> Result<(), Trouble> {
        let mut now = String::new();
        loop {
            match self.w.next() {
                Some(Word::Sign(';')) => break,
                Some(Word::Sign(',')) => free.push(std::mem::take(&mut now)),
                Some(Word::Name(n)) if n == "to" => now += " to ",
                Some(Word::Name(s) | Word::Text(s)) => now += &s,
                _ => return self.w.no("“;”"),
            }
            if free.len() > MOST_ITEMS {
                return self.w.no("fewer of these");
            }
        }
        free.push(now);
        Ok(())
    }

    /// A type: its name is that of what it's in, a dot, and its own.
    fn put(&mut self, name: String, t: Type) {
        if self.budget.item() {
            self.o.types.insert(name, t);
        }
    }

    fn message(&mut self, within: &str, about: String, depth: usize) -> Result<(), Trouble> {
        let name = format!("{within}{}", self.w.name("the name of the message")?);
        self.body(&name, about, depth)
    }

    /// What's in a message, from its first bracket on.
    fn body(&mut self, name: &str, about: String, depth: usize) -> Result<(), Trouble> {
        if depth > DEEPEST {
            return self.w.no("fewer messages in each other");
        }
        self.w.need('{')?;
        let mut t = Type { sort: "message".into(), about: brief(&about), ..Default::default() };
        // the choices that are open, of which a field is one
        let mut one_of: Option<String> = None;
        loop {
            let about = self.w.comment();
            if self.w.take(';') {
                continue;
            }
            if self.w.take('}') {
                match one_of.take() {
                    Some(_) => continue,
                    None => break,
                }
            }
            let line = self.w.line();
            let word = self.w.name("a field")?;
            // any of these words can also be the type or the name of a field
            let another = matches!(self.w.peek(), Some(Word::Name(_))) && !matches!(self.w.second(), Some(Word::Sign('=')));
            match word.as_str() {
                "message" if another => self.message(&format!("{name}."), about, depth + 1)?,
                "enum" if another => self.choice(&format!("{name}."), about)?,
                "option" | "extensions" => self.option()?,
                "reserved" if !matches!(self.w.second(), Some(Word::Sign('='))) => self.reserved(&mut t.kept_free)?,
                "extend" if matches!(self.w.second(), Some(Word::Sign('{'))) => {
                    self.w.name("a message")?;
                    self.w.skip()?;
                }
                "oneof" if matches!(self.w.second(), Some(Word::Sign('{'))) => {
                    one_of = Some(self.w.name("the name of the choice")?);
                    self.w.need('{')?;
                }
                first => {
                    let (rule, kind) = match first {
                        "repeated" | "optional" | "required" if matches!(self.w.peek(), Some(Word::Name(_))) => (first.to_string(), self.w.name("a type")?),
                        k => (String::new(), k.to_string()),
                    };
                    if kind == "group" {
                        let own = self.w.name("the name of the group")?;
                        self.w.need('=')?;
                        let number = self.number()?;
                        self.hints()?;
                        self.body(&format!("{name}.{own}"), about.clone(), depth + 1)?;
                        t.fields.push(Field { name: own.to_lowercase(), kind: said(&rule, &own), of: vec![format!("{name}.{own}")], number: Some(number), about: brief(&about), needed: rule == "required", ..Default::default() });
                        continue;
                    }
                    let (kind, of) = if kind == "map" && self.w.take('<') {
                        let key = self.w.name("the type of the key")?;
                        self.w.need(',')?;
                        let of = self.w.name("the type of the value")?;
                        self.w.need('>')?;
                        (format!("map of {key} to {of}"), vec![of])
                    } else {
                        (said(&rule, &kind), vec![kind])
                    };
                    let own = self.w.name("the name of the field")?;
                    if !self.w.take('=') {
                        return Err(Trouble::new(Some(line), &format!("The field “{}” has no number", own.chars().take(40).collect::<String>())));
                    }
                    let number = self.number()?;
                    let (old, usual) = self.hints()?;
                    self.w.need(';')?;
                    let after = self.w.trailing();
                    let about = [about, after].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
                    if self.budget.field() {
                        let limits = one_of.as_ref().map(|o| format!("one of {o}")).unwrap_or_default();
                        t.fields.push(Field { name: own, kind, of, needed: rule == "required", old, about: brief(&about), limits, usual, number: Some(number), ..Default::default() });
                    }
                }
            }
        }
        self.put(name.into(), t);
        Ok(())
    }

    fn choice(&mut self, within: &str, about: String) -> Result<(), Trouble> {
        let name = format!("{within}{}", self.w.name("the name of the enum")?);
        self.w.need('{')?;
        let mut t = Type { sort: "enum".into(), about: brief(&about), ..Default::default() };
        while !self.w.sees('}') {
            let about = self.w.comment();
            if self.w.take(';') {
                continue;
            }
            let own = self.w.name("a value")?;
            if own == "option" && !self.w.sees('=') {
                self.option()?;
                continue;
            }
            if own == "reserved" && !self.w.sees('=') {
                self.reserved(&mut t.kept_free)?;
                continue;
            }
            self.w.need('=')?;
            let number = self.number()?;
            let (old, _) = self.hints()?;
            self.w.need(';')?;
            let after = self.w.trailing();
            if self.budget.field() {
                t.values.push(Value { name: own, about: brief(&[about, after].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ")), old, number: Some(number) });
            }
        }
        self.w.next();
        self.put(name, t);
        Ok(())
    }

    fn service(&mut self, about: String) -> Result<(), Trouble> {
        let mut g = Group { name: self.w.name("the name of the service")?, about: brief(&about), items: vec![] };
        self.w.need('{')?;
        while !self.w.take('}') {
            let about = self.w.comment();
            if self.w.take(';') {
                continue;
            }
            match self.w.name("a method")?.as_str() {
                "option" => {
                    self.option()?;
                    continue;
                }
                "rpc" => {}
                _ => return self.w.no("“rpc”"),
            }
            let name = self.w.name("the name of the method")?;
            let takes = self.message_of()?;
            if !self.w.takes("returns") {
                return self.w.no("“returns”");
            }
            let gives = self.message_of()?;
            let mut old = false;
            if self.w.take('{') {
                while !self.w.take('}') {
                    if self.w.take(';') {
                        continue;
                    }
                    if self.w.takes("option") {
                        let deprecated = self.w.is("deprecated");
                        if deprecated {
                            self.w.next();
                            self.w.need('=')?;
                            old = self.w.is("true");
                        }
                        self.option()?;
                    } else {
                        return self.w.no("“}”");
                    }
                }
            } else {
                self.w.need(';')?;
            }
            let after = self.w.trailing();
            let about = [about, after].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" ");
            let part = |name: &str, way: Way, (stream, of): (bool, String)| Part {
                name: name.into(),
                way,
                about: String::new(),
                forms: vec![],
                optional: false,
                fields: vec![Field { name: "message".into(), kind: if stream { format!("stream of {of}") } else { of.clone() }, of: vec![of], needed: true, ..Default::default() }],
            };
            if self.budget.item() {
                g.items.push(Item { verb: "rpc".into(), name, about: brief(&about), old, parts: vec![part("Takes", Way::In, takes), part("Gives", Way::Out, gives)], ..Default::default() });
            }
        }
        self.o.groups.push(g);
        Ok(())
    }

    fn message_of(&mut self) -> Result<(bool, String), Trouble> {
        self.w.need('(')?;
        let stream = self.w.is("stream") && matches!(self.w.second(), Some(Word::Name(_)));
        if stream {
            self.w.next();
        }
        let of = self.w.name("a message")?;
        self.w.need(')')?;
        Ok((stream, of))
    }

    /// Finds what each name of a type means: first right in the message, then in what that's in, and so on.
    fn link(&mut self) {
        let types: BTreeMap<String, ()> = self.o.types.keys().map(|k| (k.clone(), ())).collect();
        let package = format!(".{}.", self.package);
        let find = |of: &str, within: &str| -> Option<String> {
            if SCALARS.contains(&of) {
                return None;
            }
            if let Some(full) = of.strip_prefix('.') {
                let own = of.strip_prefix(&package).filter(|_| package.len() > 2).unwrap_or(full);
                return types.contains_key(own).then(|| own.to_string());
            }
            let mut at = within;
            loop {
                let full = if at.is_empty() { of.to_string() } else { format!("{at}.{of}") };
                if types.contains_key(&full) {
                    return Some(full);
                }
                if at.is_empty() {
                    break;
                }
                at = at.rsplit_once('.').map_or("", |a| a.0);
            }
            // with the package before it
            let short = of.strip_prefix(&package[1..]).filter(|_| package.len() > 2)?;
            types.contains_key(short).then(|| short.to_string())
        };
        for (name, t) in &mut self.o.types {
            t.fields.iter_mut().for_each(|f| f.of = f.of.iter().filter_map(|o| find(o, name)).collect());
        }
        for f in self.o.groups.iter_mut().flat_map(|g| &mut g.items).flat_map(|i| &mut i.parts).flat_map(|p| &mut p.fields) {
            f.of = f.of.iter().filter_map(|o| find(o, "")).collect();
        }
    }
}

fn said(rule: &str, kind: &str) -> String {
    match rule {
        "repeated" => format!("list of {kind}"),
        "optional" => format!("{kind} or nothing"),
        _ => kind.into(),
    }
}
