//! What's written in the files, with the place of each part.

use super::super::import::{Issue, Lines, NOTHING, further};
use serde_json::Value;

/// A file that was read.
pub struct Doc {
    pub name: String,
    pub value: Value,
    pub lines: Lines,
}

/// A part of a file.
#[derive(Clone)]
pub struct Node<'a> {
    pub v: &'a Value,
    doc: &'a Doc,
    at: u64,
    /// The way to it, for people.
    pub said: String,
    /// The line of what it's in, for what has none of its own.
    line: Option<usize>,
}

impl<'a> Node<'a> {
    pub fn of(doc: &'a Doc) -> Node<'a> {
        Node { v: &doc.value, doc, at: NOTHING, said: String::new(), line: None }
    }

    /// The same place with nothing in it.
    pub fn bare(self) -> Node<'a> {
        Node { v: &Value::Null, ..self }
    }

    pub fn line(&self) -> Option<usize> {
        self.line
    }

    pub fn file(&self) -> &'a str {
        &self.doc.name
    }

    pub fn issue(&self, message: String) -> Issue {
        Issue { file: self.doc.name.clone(), path: self.said.clone(), line: self.line, message }
    }

    /// Where it is, as in `shop.yaml:12`.
    pub fn place(&self) -> String {
        match self.line {
            Some(l) => format!("{}:{l}", self.doc.name),
            None => self.doc.name.clone(),
        }
    }

    fn inner(&self, v: &'a Value, at: u64, said: String) -> Node<'a> {
        Node { v, doc: self.doc, at, said, line: self.doc.lines.at(at).or(self.line) }
    }

    pub fn get(&self, key: &str) -> Option<Node<'a>> {
        let v = self.v.as_object()?.get(key)?;
        Some(self.under(key, v))
    }

    fn under(&self, key: &str, v: &'a Value) -> Node<'a> {
        let at = if self.at == NOTHING { further(NOTHING, key) } else { further(further(self.at, "."), key) };
        self.inner(v, at, if self.said.is_empty() { key.into() } else { format!("{}.{key}", self.said) })
    }

    /// The names in it with what stands behind each, in the order of the file as far as that's known.
    pub fn entries(&self) -> Vec<(&'a String, Node<'a>)> {
        let mut out: Vec<_> = self.v.as_object().into_iter().flatten().map(|(k, v)| (k, self.under(k, v))).collect();
        out.sort_by_key(|(_, n)| n.line);
        out
    }

    pub fn items(&self) -> Vec<Node<'a>> {
        self.v.as_array().into_iter().flatten().enumerate().map(|(i, v)| self.inner(v, further(self.at, &format!("[{i}]")), format!("{}[{i}]", self.said))).collect()
    }

    /// One value as a text, however it's written.
    pub fn text(&self) -> Option<String> {
        match self.v {
            Value::String(s) => Some(s.clone()),
            Value::Number(n) => Some(n.to_string()),
            Value::Bool(b) => Some(b.to_string()),
            _ => None,
        }
    }

    pub fn is_nothing(&self) -> bool {
        self.v.is_null()
    }

    pub fn is_map(&self) -> bool {
        self.v.is_object()
    }

    pub fn is_list(&self) -> bool {
        self.v.is_array()
    }
}
