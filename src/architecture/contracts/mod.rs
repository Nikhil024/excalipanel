//! What's in a contract: its operations with what they take and give, and the types of these. All five kinds are read into the same
//! [`Outline`], which is what's shown, exported and compared.
//!
//! A text comes from others, so it can be broken, huge or made to do harm. Nothing in it is run or fetched, what refers to something
//! outside of it is only named, and there are limits to how much is read. What can't be read is shown as text, with the reason.

mod asyncapi;
pub mod compare;
mod graphql;
pub(super) mod node;
mod openapi;
mod proto;
mod schema;
mod tools;
mod words;

use super::{Contract, ContractKind, MOST_WRITTEN, MessageFormat};
use std::collections::BTreeMap;

/// How many operations, types and fields are read of one text.
pub const MOST_ITEMS: usize = 5_000;
pub const MOST_FIELDS: usize = 60_000;
/// How deep fields that have fields of their own are read.
pub const DEEPEST: usize = 12;

/// Why something can't be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trouble {
    /// Counted from 1.
    pub line: Option<usize>,
    /// In plain English, without the line and without a full stop.
    pub why: String,
}

impl Trouble {
    fn new(line: Option<usize>, why: &str) -> Trouble {
        Trouble { line: line.filter(|l| *l > 0), why: why.trim_end_matches('.').into() }
    }
}

impl std::fmt::Display for Trouble {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self.line {
            Some(n) => write!(f, "{} (line {n}).", self.why),
            None => write!(f, "{}.", self.why),
        }
    }
}

/// All that a text says, in the order it says it.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Outline {
    pub title: String,
    /// What it says about itself.
    pub version: String,
    /// The language with its version, such as OpenAPI 3.1.0.
    pub language: String,
    pub about: String,
    /// Addresses with what's said about each.
    pub servers: Vec<(String, String)>,
    pub groups: Vec<Group>,
    /// By their names, which are what [`Field::of`] refers to.
    pub types: BTreeMap<String, Type>,
    /// What wasn't read, such as what's in other files.
    pub notes: Vec<String>,
}

/// Operations that belong together: a tag, a service, a channel.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Group {
    pub name: String,
    pub about: String,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Item {
    /// Such as GET, rpc, query, sends or tool.
    pub verb: String,
    /// Such as `/orders/{id}`.
    pub name: String,
    pub summary: String,
    pub about: String,
    pub old: bool,
    pub parts: Vec<Part>,
}

/// Whether something goes to whoever offers the interface, or comes from there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Way {
    In,
    Out,
}

/// What an operation takes or gives.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    /// Such as Query, Body or 200.
    pub name: String,
    pub way: Way,
    pub about: String,
    pub fields: Vec<Field>,
    /// In which ways it can be written, such as `application/json`. Only OpenAPI says so.
    pub forms: Vec<String>,
    /// Whether all of it can be left out, whatever is needed in it.
    pub optional: bool,
}

/// Something with a name and a type.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Field {
    pub name: String,
    /// The type in words, such as `list of Order`.
    pub kind: String,
    /// The types of the outline that it's made of.
    pub of: Vec<String>,
    pub needed: bool,
    pub old: bool,
    pub about: String,
    /// The only values that it can have.
    pub values: Vec<String>,
    /// What it's limited to, such as `at most 10 characters`.
    pub limits: String,
    /// What it is if it isn't said.
    pub usual: String,
    /// What a message knows it by.
    pub number: Option<i64>,
    /// Those of a type without a name.
    pub inside: Vec<Field>,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Type {
    /// Such as object, message, enum or union.
    pub sort: String,
    pub about: String,
    pub old: bool,
    pub fields: Vec<Field>,
    pub values: Vec<Value>,
    /// What it can be one of, or is made of besides its fields.
    pub of: Vec<String>,
    /// Numbers and names that aren't used again.
    pub kept_free: Vec<String>,
    /// If it's only another name for something, what that is.
    pub kind: String,
}

/// One of the values that a type can have.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Value {
    pub name: String,
    pub about: String,
    pub old: bool,
    pub number: Option<i64>,
}

impl Outline {
    pub fn items(&self) -> usize {
        self.groups.iter().map(|g| g.items.len()).sum()
    }

    /// The operations or types that have all these words in their names or in what's said about them. By the numbers of the group and the item.
    pub fn find(&self, words: &str) -> Vec<(usize, usize)> {
        let wanted: Vec<String> = words.to_lowercase().split_whitespace().map(String::from).collect();
        let mut out = vec![];
        for (g, group) in self.groups.iter().enumerate() {
            for (i, x) in group.items.iter().enumerate() {
                let text = format!("{} {} {} {} {}", group.name, x.verb, x.name, x.summary, x.about).to_lowercase();
                if wanted.iter().all(|w| text.contains(w)) {
                    out.push((g, i));
                }
            }
        }
        out
    }

    fn cut(&mut self, budget: &Budget) {
        if budget.cut {
            self.notes.push(format!("There's more in it than is shown here: up to {MOST_ITEMS} operations and types, and {MOST_FIELDS} fields."));
        }
    }
}

/// How much may still be read.
struct Budget {
    items: usize,
    fields: usize,
    /// How much may still be looked at, as a few types that are made of each other can come to a great deal.
    steps: usize,
    /// How many bytes of texts may still be kept, as one that many refer to is there for each of them.
    texts: usize,
    cut: bool,
}

impl Default for Budget {
    fn default() -> Self {
        Budget { items: MOST_ITEMS, fields: MOST_FIELDS, steps: 500_000, texts: 16 << 20, cut: false }
    }
}

impl Budget {
    fn item(&mut self) -> bool {
        self.cut |= self.items == 0;
        self.items = self.items.saturating_sub(1);
        !self.cut
    }

    fn step(&mut self) -> bool {
        self.cut |= self.steps == 0;
        self.steps = self.steps.saturating_sub(1);
        self.steps > 0
    }

    /// The same for something that takes several steps at once.
    fn spend(&mut self, n: usize) -> bool {
        self.steps = self.steps.saturating_sub(n);
        self.step() && !self.cut
    }

    fn keeps(&mut self, bytes: usize) -> bool {
        self.cut |= self.texts < bytes;
        self.texts = self.texts.saturating_sub(bytes);
        !self.cut
    }

    /// A text as it's shown, if there's room for it.
    fn say(&mut self, s: &str) -> String {
        let s = brief(s);
        if self.keeps(s.len()) { s } else { String::new() }
    }

    fn field(&mut self) -> bool {
        self.cut |= self.fields == 0;
        self.fields = self.fields.saturating_sub(1);
        !self.cut
    }
}

/// Texts in it that are longer than this are cut where they're shown.
const LONGEST: usize = 20_000;

fn brief(s: &str) -> String {
    let s = s.trim();
    match s.char_indices().nth(LONGEST) {
        Some((i, _)) => format!("{}…", &s[..i]),
        None => s.into(),
    }
}

/// Reads a contract as what it's said to be.
pub fn read(kind: ContractKind, text: &str) -> Result<Outline, Trouble> {
    if text.len() > MOST_WRITTEN {
        return Err(Trouble::new(None, &format!("It's larger than {} MB", MOST_WRITTEN >> 20)));
    }
    match kind {
        ContractKind::Openapi => openapi::read(&node::read(text)?),
        ContractKind::Asyncapi => asyncapi::read(&node::read(text)?),
        ContractKind::Mcp => tools::read(&node::read(text)?),
        ContractKind::Grpc => proto::read(text),
        ContractKind::Graphql => graphql::read(text),
    }
}

/// What kind of a contract a text most likely is.
pub fn guess(text: &str, file: &str) -> Option<ContractKind> {
    let ending = file.rsplit_once('.').map(|e| e.1.to_lowercase()).unwrap_or_default();
    match ending.as_str() {
        "proto" => return Some(ContractKind::Grpc),
        "graphql" | "graphqls" | "gql" => return Some(ContractKind::Graphql),
        _ => {}
    }
    // only what's at the beginning of a line, as any of these words can be in a description
    let head: Vec<&str> = text.lines().take(400).map(str::trim_start).collect();
    let says = |w: &str| head.iter().any(|l| l.trim_start_matches(['{', ' ']).trim_start_matches(['"', '\'']).starts_with(w));
    let whole = text.trim_start_matches('\u{feff}').trim_start();
    if whole.starts_with(['{', '[']) || says("openapi:") || says("swagger:") || says("asyncapi:") {
        let n = node::read(text).ok()?;
        return match () {
            _ if n.has("openapi") || n.has("swagger") => Some(ContractKind::Openapi),
            _ if n.has("asyncapi") => Some(ContractKind::Asyncapi),
            _ if tools::list(&n).is_some() => Some(ContractKind::Mcp),
            _ => None,
        };
    }
    match () {
        _ if says("syntax ") || says("syntax=") || says("message ") && text.contains(';') || says("service ") && text.contains("rpc ") => Some(ContractKind::Grpc),
        _ if ["type ", "schema ", "schema{", "extend ", "input ", "interface ", "scalar ", "union ", "directive "].iter().any(|w| says(w)) => Some(ContractKind::Graphql),
        _ => None,
    }
}

impl Contract {
    /// What's in its text.
    pub fn outline(&self) -> Result<Outline, Trouble> {
        read(self.kind, &self.text)
    }

    /// Whether there's something to read.
    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty()
    }
}

/// The fields of a message, as far as its schema can be read.
pub fn message(format: MessageFormat, text: &str) -> Result<Outline, Trouble> {
    if text.len() > MOST_WRITTEN {
        return Err(Trouble::new(None, &format!("It's larger than {} MB", MOST_WRITTEN >> 20)));
    }
    match format {
        MessageFormat::JsonSchema => {
            let n = node::read(text)?;
            schema::alone(&n)
        }
        MessageFormat::Avro => {
            let n = node::read(text)?;
            schema::avro(&n, &mut Budget::default())
        }
        MessageFormat::Protobuf => proto::read(text),
        MessageFormat::Text => Err(Trouble::new(None, "It's only a text")),
    }
}
