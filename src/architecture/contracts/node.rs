//! JSON and YAML as one thing, with everything in the order that it's written in. The reader of an import isn't used, as that knows
//! what each of its fields has to be.

use serde::de::{Deserialize, Deserializer, Error as _, MapAccess, SeqAccess, Visitor};
use std::collections::HashMap;
use yaml_rust2::parser::{Event, Parser};
use yaml_rust2::scanner::TScalarStyle;

use super::Trouble;

/// How deep it can go, and how much there can be in it, with what stands for something else counted each time. A long text counts as
/// several things.
const DEEPEST: usize = 100;
const MOST: usize = 400_000;

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Node {
    #[default]
    Nothing,
    Flag(bool),
    /// As it's written.
    Number(String),
    Text(String),
    List(Vec<Node>),
    Map(Table),
}

/// Names with what they stand for, in their order.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Table {
    list: Vec<(String, Node)>,
    at: HashMap<String, usize>,
}

impl Table {
    /// The later one counts if it's there twice.
    fn put(&mut self, name: String, n: Node) {
        match self.at.get(&name) {
            Some(i) => self.list[*i].1 = n,
            None => {
                self.at.insert(name.clone(), self.list.len());
                self.list.push((name, n));
            }
        }
    }

    pub fn get(&self, name: &str) -> Option<&Node> {
        self.at.get(name).map(|i| &self.list[*i].1)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &Node)> {
        self.list.iter().map(|(k, v)| (k.as_str(), v))
    }
}

static NOTHING: Node = Node::Nothing;

impl Node {
    /// What has that name in it. Nothing at all if there's none.
    pub fn get(&self, name: &str) -> &Node {
        match self {
            Node::Map(t) => t.get(name).unwrap_or(&NOTHING),
            _ => &NOTHING,
        }
    }

    pub fn has(&self, name: &str) -> bool {
        matches!(self, Node::Map(t) if t.get(name).is_some())
    }

    pub fn text(&self) -> &str {
        match self {
            Node::Text(s) | Node::Number(s) => s,
            _ => "",
        }
    }

    pub fn is_true(&self) -> bool {
        *self == Node::Flag(true)
    }

    pub fn list(&self) -> &[Node] {
        match self {
            Node::List(l) => l,
            _ => &[],
        }
    }

    pub fn map(&self) -> impl Iterator<Item = (&str, &Node)> {
        let t = if let Node::Map(t) = self { Some(t) } else { None };
        t.into_iter().flat_map(Table::iter)
    }

    pub fn is_map(&self) -> bool {
        matches!(self, Node::Map(_))
    }

    /// What a pointer such as `#/components/schemas/Order` leads to.
    pub fn at(&self, pointer: &str) -> Option<&Node> {
        let mut n = self;
        for part in pointer.strip_prefix('#')?.split('/').skip(1).take(DEEPEST) {
            let name = unescaped(part);
            n = match n {
                Node::Map(t) => t.get(&name)?,
                Node::List(l) => l.get(name.parse::<usize>().ok()?)?,
                _ => return None,
            };
        }
        Some(n)
    }

    /// In a few words, for a value that's only shown.
    pub fn brief(&self) -> String {
        match self {
            Node::Nothing => "null".into(),
            Node::Flag(b) => b.to_string(),
            Node::Number(s) => s.clone(),
            Node::Text(s) => s.clone(),
            Node::List(l) => format!("[{}]", l.iter().take(8).map(Node::brief).collect::<Vec<_>>().join(", ")),
            Node::Map(_) => "{…}".into(),
        }
    }

    fn count(&self) -> usize {
        1 + match self {
            Node::List(l) => l.iter().map(Node::count).sum(),
            Node::Map(t) => t.list.iter().map(|x| x.0.len() / 64 + x.1.count()).sum(),
            Node::Text(s) | Node::Number(s) => s.len() / 64,
            _ => 0,
        }
    }
}

/// A part of a pointer: `~1` is a slash, `~0` a tilde, and the rest is as in an address.
pub fn unescaped(s: &str) -> String {
    let mut out = vec![];
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let hex = |i: usize| s.get(i + 1..i + 3).filter(|h| h.bytes().all(|b| b.is_ascii_hexdigit())).and_then(|h| u8::from_str_radix(h, 16).ok());
        match (b[i], hex(i)) {
            (b'%', Some(c)) => {
                out.push(c);
                i += 3;
            }
            (c, _) => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).replace("~1", "/").replace("~0", "~")
}

impl<'de> Deserialize<'de> for Node {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Node, D::Error> {
        struct Reads;
        impl<'de> Visitor<'de> for Reads {
            type Value = Node;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("JSON")
            }
            fn visit_unit<E>(self) -> Result<Node, E> {
                Ok(Node::Nothing)
            }
            fn visit_bool<E>(self, b: bool) -> Result<Node, E> {
                Ok(Node::Flag(b))
            }
            fn visit_i64<E>(self, n: i64) -> Result<Node, E> {
                Ok(Node::Number(n.to_string()))
            }
            fn visit_u64<E>(self, n: u64) -> Result<Node, E> {
                Ok(Node::Number(n.to_string()))
            }
            fn visit_f64<E>(self, n: f64) -> Result<Node, E> {
                Ok(Node::Number(n.to_string()))
            }
            fn visit_str<E>(self, s: &str) -> Result<Node, E> {
                Ok(Node::Text(s.into()))
            }
            fn visit_string<E>(self, s: String) -> Result<Node, E> {
                Ok(Node::Text(s))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Node, A::Error> {
                let mut l = vec![];
                while let Some(n) = a.next_element()? {
                    l.push(n);
                    if l.len() > MOST {
                        return Err(A::Error::custom("there's too much in it"));
                    }
                }
                Ok(Node::List(l))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<Node, A::Error> {
                let mut t = Table::default();
                while let Some((k, v)) = a.next_entry::<String, Node>()? {
                    t.put(k, v);
                }
                Ok(Node::Map(t))
            }
        }
        d.deserialize_any(Reads)
    }
}

/// Reads a text as either of the two.
pub fn read(text: &str) -> Result<Node, Trouble> {
    let text = text.trim_start_matches('\u{feff}');
    if text.trim().is_empty() {
        return Err(Trouble::new(None, "There's nothing in it"));
    }
    if text.trim_start().starts_with(['{', '[']) {
        // YAML can begin like that as well
        match serde_json::from_str::<Node>(text) {
            Ok(n) => return Ok(n),
            Err(e) if text.trim_start().starts_with("{\"") || text.trim_start().starts_with("[{\"") || text.contains("\n") && text.contains("\": ") => {
                return Err(Trouble::new(Some(e.line()), &format!("It isn't valid JSON: {e}")));
            }
            Err(_) => {}
        }
    }
    yaml(text)
}

/// The containers that aren't complete, each with the name that comes next in it, and the number that others know it by.
struct Open {
    node: Node,
    name: Option<String>,
    known: usize,
}

fn yaml(text: &str) -> Result<Node, Trouble> {
    let mut stack: Vec<Open> = vec![];
    let mut known: HashMap<usize, (Node, usize)> = HashMap::new();
    let mut out: Option<Node> = None;
    let (mut count, mut documents) = (0, 0);
    let mut p = Parser::new_from_str(text);
    // one by one, as the reader's own way calls itself for each level, however deep it goes
    loop {
        let (e, m) = p.next_token().map_err(|e| Trouble::new(Some(e.marker().line()), &format!("It isn't valid YAML: {}", e.info())))?;
        let no = |s: &str| Err(Trouble::new(Some(m.line()), s));
        count += 1;
        if count > MOST {
            return no("There's too much in it");
        }
        let is_name = matches!(stack.last(), Some(Open { node: Node::Map(_), name: None, .. }));
        let done = match e {
            Event::StreamEnd => return Ok(out.unwrap_or_default()),
            Event::DocumentStart => {
                documents += 1;
                if documents > 1 {
                    // the first one is what it's about
                    return Ok(out.unwrap_or_default());
                }
                continue;
            }
            Event::MappingStart(..) | Event::SequenceStart(..) if is_name => return no("A name was expected here"),
            Event::MappingStart(..) | Event::SequenceStart(..) if stack.len() >= DEEPEST => return no("It's nested too deep"),
            Event::MappingStart(known, _) => {
                stack.push(Open { node: Node::Map(Table::default()), name: None, known });
                continue;
            }
            Event::SequenceStart(known, _) => {
                stack.push(Open { node: Node::List(vec![]), name: None, known });
                continue;
            }
            Event::MappingEnd | Event::SequenceEnd => match stack.pop() {
                Some(o) => {
                    if o.known > 0 {
                        let n = o.node.count();
                        // a copy is kept of it, so it counts as well
                        count += n;
                        known.insert(o.known, (o.node.clone(), n));
                    }
                    o.node
                }
                None => continue,
            },
            Event::Alias(a) => match known.get(&a) {
                Some((n, size)) => {
                    count += size;
                    if count > MOST {
                        return no("There's too much in it");
                    }
                    n.clone()
                }
                None => return no("It refers to itself"),
            },
            Event::Scalar(s, style, a, _) => {
                let n = if is_name || style != TScalarStyle::Plain { Node::Text(s) } else { plain(s) };
                if a > 0 {
                    known.insert(a, (n.clone(), n.count()));
                }
                n
            }
            _ => continue,
        };
        match stack.last_mut() {
            None => out = Some(done),
            Some(Open { node: Node::List(l), .. }) => l.push(done),
            Some(Open { node: Node::Map(t), name, .. }) => match name.take() {
                // what's in others goes in here, but what's here itself comes first
                Some(k) if k == "<<" => {
                    let from = match &done {
                        Node::List(l) => l.iter().collect(),
                        n => vec![n],
                    };
                    for (k, v) in from.into_iter().flat_map(Node::map) {
                        if t.get(k).is_none() {
                            t.put(k.into(), v.clone());
                        }
                    }
                }
                Some(k) => t.put(k, done),
                None => *name = Some(done.text().into()),
            },
            Some(_) => {}
        }
    }
}

fn plain(s: String) -> Node {
    match s.as_str() {
        "" | "~" | "null" | "Null" | "NULL" => Node::Nothing,
        "true" | "True" | "TRUE" => Node::Flag(true),
        "false" | "False" | "FALSE" => Node::Flag(false),
        n if n.parse::<f64>().is_ok_and(f64::is_finite) && n.contains(|c: char| c.is_ascii_digit()) => Node::Number(s),
        _ => Node::Text(s),
    }
}
