//! As much of XML as the files of projects need: elements with what's written in them. Entities are only the usual five, and nothing
//! else is ever looked for.

/// An element with all that's in it, by the names on the way to it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Element {
    pub name: String,
    pub given: Vec<(String, String)>,
    pub text: String,
    pub inside: Vec<Element>,
}

impl Element {
    pub fn given(&self, name: &str) -> Option<&str> {
        self.given.iter().find(|g| g.0.eq_ignore_ascii_case(name)).map(|g| g.1.as_str())
    }

    pub fn child(&self, name: &str) -> Option<&Element> {
        self.inside.iter().find(|e| e.name == name)
    }

    pub fn said(&self, name: &str) -> Option<&str> {
        self.child(name).map(|e| e.text.trim()).filter(|t| !t.is_empty())
    }
}

/// How deep elements can be in each other. What's further in is as if it was right there.
const DEEP: usize = 60;

fn plain(s: &str) -> String {
    if !s.contains('&') {
        return s.into();
    }
    let mut out = s.to_string();
    for (a, b) in [("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&apos;", "'"), ("&amp;", "&")] {
        out = out.replace(a, b);
    }
    out
}

/// The outermost element with all that's in it, as far as it goes.
pub fn read(text: &str) -> Element {
    let mut stack = vec![Element::default()];
    let mut rest = text;
    let close = |stack: &mut Vec<Element>| {
        if stack.len() > 1 && let Some(e) = stack.pop() && let Some(p) = stack.last_mut() {
            p.inside.push(e);
        }
    };
    while let Some(i) = rest.find('<') {
        if let Some(e) = stack.last_mut() {
            e.text += &plain(&rest[..i]);
        }
        rest = &rest[i..];
        // what's only said about it, and what's as it is
        let skipped = [("<!--", "-->"), ("<![CDATA[", "]]>"), ("<?", "?>"), ("<!", ">")].into_iter().find(|s| rest.starts_with(s.0));
        if let Some((from, to)) = skipped {
            let inner = &rest[from.len()..];
            let end = inner.find(to).unwrap_or(inner.len());
            if from == "<![CDATA[" && let Some(e) = stack.last_mut() {
                e.text += &inner[..end];
            }
            rest = inner.get(end + to.len()..).unwrap_or_default();
            continue;
        }
        // a `>` can be in what's given
        let mut quote = None;
        let end = rest.char_indices().find(|(_, c)| {
            match quote {
                Some(q) => if *c == q { quote = None },
                None if matches!(c, '"' | '\'') => quote = Some(*c),
                None => return *c == '>',
            }
            false
        }).map(|e| e.0);
        let Some(end) = end else { break };
        let tag = &rest[1..end];
        rest = &rest[end + 1..];
        if let Some(name) = tag.strip_prefix('/') {
            // one that was never closed ends with what it's in
            let name = local(name.trim());
            if let Some(at) = stack.iter().rposition(|e| e.name == name).filter(|at| *at > 0) {
                while stack.len() > at {
                    close(&mut stack);
                }
            }
            continue;
        }
        let whole = tag.ends_with('/');
        let tag = tag.trim_end_matches('/');
        let (name, given) = tag.split_once(char::is_whitespace).unwrap_or((tag, ""));
        stack.push(Element { name: local(name), given: read_given(given), ..Default::default() });
        if whole || stack.len() > DEEP {
            close(&mut stack);
        }
    }
    while stack.len() > 1 {
        close(&mut stack);
    }
    let mut top = stack.pop().unwrap_or_default();
    if top.inside.is_empty() { Element::default() } else { top.inside.swap_remove(0) }
}

/// A name without the one that says where it's from.
fn local(name: &str) -> String {
    name.rsplit(':').next().unwrap_or_default().to_string()
}

fn read_given(mut s: &str) -> Vec<(String, String)> {
    let mut out = vec![];
    while let Some((name, rest)) = s.split_once('=') {
        let rest = rest.trim_start();
        let Some(q) = rest.chars().next().filter(|c| matches!(c, '"' | '\'')) else { break };
        let Some((v, more)) = rest[1..].split_once(q) else { break };
        out.push((name.trim().to_string(), plain(v)));
        s = more;
    }
    out
}

#[test]
fn elements_are_read() {
    let e = read("<?xml version='1.0'?><!-- <a> --><p:project a=\"1 > 0\"><b>x &amp; y</b><c/><d Include='z'><v><![CDATA[<2>]]></v></d></p:project>");
    assert_eq!((e.name.as_str(), e.given("A"), e.said("b")), ("project", Some("1 > 0"), Some("x & y")));
    assert_eq!(e.child("d").and_then(|d| d.said("v")), Some("<2>"));
    assert_eq!(e.child("d").and_then(|d| d.given("include")), Some("z"));
    let s = "<a b='c'><d>e</f></a>&<![CDATA[g]]>";
    (0..=s.len()).for_each(|i| drop(read(&s[..i])));
    drop(read(&"<a>".repeat(20_000)));
}
