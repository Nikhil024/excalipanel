//! Records that are named in a text. It's a link such as `[Shop](record:object/x)`, so it can still be read elsewhere. What's shown is
//! what the record is called now, and not what it was called when somebody wrote that.

use super::markdown::{self, Block, Span};
use super::{Id, Kind, Model, ObjectKind, Record, plain_name};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ops::Range;
use std::sync::Arc;

const BEGINS: &str = "record:";
/// How links to attached files begin.
pub const ATTACHED: &str = "attachment:";
/// How far back the sign is looked for that a mention begins with.
const LONGEST: usize = 60;

/// What can be named in a text.
pub const KINDS: [Kind; 6] = [Kind::Object, Kind::Diagram, Kind::Decision, Kind::Document, Kind::Contract, Kind::Channel];

pub fn address(kind: Kind, id: &str) -> String {
    format!("{BEGINS}{}/{id}", super::history::kind_id(kind))
}

/// What a link in a text leads to, if that's a record.
pub fn read(address: &str) -> Option<(Kind, Id)> {
    let (kind, id) = address.strip_prefix(BEGINS)?.split_once('/')?;
    let kind = super::history::kind_from(kind).filter(|k| KINDS.contains(k))?;
    (!id.is_empty()).then(|| (kind, id.into()))
}

/// The id of the attached file that a link leads to.
pub fn attached(address: &str) -> Option<&str> {
    address.strip_prefix(ATTACHED).filter(|i| !i.is_empty())
}

/// What a record is called in a text. Nothing if it's gone.
pub fn name(m: &Model, kind: Kind, id: &str) -> Option<String> {
    match m.get(kind, id)? {
        Record::Decision(d) => Some(format!("{}. {}", d.number, d.title)),
        Record::Object(o) if o.kind == ObjectKind::Root => None,
        r => Some(m.title(&r)),
    }
}

/// A name between brackets, so that it's read back as it is.
fn between(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars().map(|c| if c.is_control() { ' ' } else { c }) {
        if c.is_ascii_punctuation() && !matches!(c, '.' | ',' | '-' | '/' | '(' | ')' | '\'' | '"' | ':' | ';' | '?' | '&' | '+' | '=' | '%' | '$' | '@' | '#') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

pub fn written(name: &str, kind: Kind, id: &str) -> String {
    written_as(name, &address(kind, id))
}

/// The same with another address.
pub(super) fn written_as(name: &str, address: &str) -> String {
    format!("[{}]({address})", between(name))
}

/// The same for an attached file.
pub fn attachment(name: &str, id: &str) -> String {
    format!("[{}]({ATTACHED}{id})", between(name))
}

fn each<'a>(blocks: &'a [Block], f: &mut dyn FnMut(&'a Span)) {
    for b in blocks {
        match b {
            Block::Heading(_, s) | Block::Paragraph(s) => s.iter().for_each(&mut *f),
            Block::Quote(b) => each(b, f),
            Block::List(_, items) => items.iter().for_each(|i| each(i, f)),
            Block::Code(_) | Block::Rule => {}
        }
    }
}

/// The records that a text names, each once.
pub fn of(text: &str) -> BTreeSet<(Kind, Id)> {
    let mut out = BTreeSet::new();
    // most texts name nothing, and needn't be read for that
    if text.contains(BEGINS) {
        each(&markdown::parse(text), &mut |s| out.extend(s.link.as_deref().and_then(read)));
    }
    out
}

/// Gives what's named in a text that was read the name that it has now. What `name` knows nothing of has a line through it and
/// leads nowhere. One that's written in several looks is one name.
pub fn resolve(blocks: &mut [Block], name: &dyn Fn(Kind, &str) -> Option<String>, gone: &dyn Fn(&str) -> String) {
    let line = |spans: &mut Vec<Span>| {
        let mut before: Option<String> = None;
        let mut out: Vec<Span> = Vec::with_capacity(spans.len());
        for mut s in std::mem::take(spans) {
            let Some((kind, id)) = s.link.as_deref().and_then(read) else {
                before = None;
                out.push(s);
                continue;
            };
            let same = before.is_some() && before == s.link;
            before = s.link.clone();
            match name(kind, &id) {
                Some(_) if same => continue,
                Some(n) => s.text = n,
                None if same => continue,
                None => (s.text, s.struck, s.link) = (gone(&s.text), true, None),
            }
            out.push(s);
        }
        *spans = out;
    };
    for b in blocks {
        match b {
            Block::Heading(_, s) | Block::Paragraph(s) => line(s),
            Block::Quote(b) => resolve(b, name, gone),
            Block::List(_, items) => items.iter_mut().for_each(|i| resolve(i, name, gone)),
            Block::Code(_) | Block::Rule => {}
        }
    }
}

/// A text as it's read in this model.
pub fn parsed(m: &Model, text: &str) -> Vec<Block> {
    let mut b = markdown::parse(text);
    if text.contains(BEGINS) {
        resolve(&mut b, &|k, i| name(m, k, i), &|s| s.into());
    }
    b
}

/// A text where each record that's named has its name of now, as a text of its own without the link. For whoever knows nothing of ids.
pub fn as_names(m: &Model, text: &str) -> String {
    if !text.contains(BEGINS) {
        return text.into();
    }
    markdown::with_links(text, &mut |label, a| {
        let (k, i) = read(a)?;
        Some(name(m, k, &i).map_or_else(|| label.into(), |n| between(&n)))
    })
}

/// The same with what each was called when it was written, for whoever mustn't get to know more of it than the text says.
pub fn as_written(text: &str) -> String {
    if !text.contains(BEGINS) {
        return text.into();
    }
    markdown::with_links(text, &mut |label, a| read(a).map(|_| label.into()))
}

/// The same text for records and files with other ids.
pub(super) fn remap(text: &mut String, ids: &HashMap<Id, Id>) {
    if text.contains(BEGINS) || text.contains(ATTACHED) {
        *text = markdown::with_links(text, &mut |label, a| {
            let new = match (read(a), attached(a)) {
                (Some((k, i)), _) => address(k, ids.get(&i)?),
                (_, Some(i)) => format!("{ATTACHED}{}", ids.get(i)?),
                _ => return None,
            };
            Some(format!("[{label}]({new})"))
        });
    }
}

/// Does something to a text, but not to the ids of what it names and of attached files.
pub(super) fn beside(text: &str, f: &dyn Fn(&str) -> String) -> String {
    if !text.contains(BEGINS) && !text.contains(ATTACHED) {
        return f(text);
    }
    let mut ids: Vec<String> = vec![];
    let plain = markdown::with_links(text, &mut |label, a| {
        (read(a).is_some() || attached(a).is_some()).then(|| {
            ids.push(a.into());
            format!("[{label}](record:{})", ids.len() - 1)
        })
    });
    markdown::with_links(&f(&plain), &mut |label, a| {
        let n: usize = a.strip_prefix(BEGINS)?.parse().ok()?;
        Some(format!("[{label}]({})", ids.get(n)?))
    })
}

/// All texts with Markdown in them, by what they're of.
pub fn texts(m: &Model) -> impl Iterator<Item = (Kind, &Id, &str)> {
    let all = m.objects.values().map(|o| (Kind::Object, &o.id, o.description.as_str()));
    let all = all.chain(m.connections.values().map(|c| (Kind::Connection, &c.id, c.description.as_str())));
    let all = all.chain(m.diagrams.values().map(|d| (Kind::Diagram, &d.id, d.description.as_str())));
    let all = all.chain(m.decisions.values().flat_map(|d| [&d.context, &d.decision, &d.notes].map(|t| (Kind::Decision, &d.id, t.as_str()))));
    let all = all.chain(m.contracts.values().map(|c| (Kind::Contract, &c.id, c.description.as_str())));
    let all = all.chain(m.channels.values().map(|c| (Kind::Channel, &c.id, c.description.as_str())));
    all.chain(m.documents.values().map(|d| (Kind::Document, &d.id, d.text.as_str())))
}

/// Where each record is named, for all that's named anywhere. It's worked out once for each change of the model.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Named(BTreeMap<Id, Vec<(Kind, Id)>>);

impl Named {
    pub fn new(m: &Model) -> Named {
        let mut out: BTreeMap<Id, Vec<(Kind, Id)>> = BTreeMap::new();
        for (kind, id, text) in texts(m) {
            for (_, to) in of(text) {
                let l = out.entry(to.clone()).or_default();
                // a decision has several texts
                if to != *id && !l.iter().any(|x| x.1 == *id) {
                    l.push((kind, id.clone()));
                }
            }
        }
        for l in out.values_mut() {
            l.sort_by_cached_key(|(k, i)| (*k, plain_name(&m.name_of(*k, i)), i.clone()));
        }
        Named(out)
    }

    pub fn at(&self, id: &str) -> &[(Kind, Id)] {
        self.0.get(id).map_or(&[], Vec::as_slice)
    }
}

/// The records that a text names and that aren't there, with what they were called when it was written.
pub fn lost(m: &Model) -> Vec<(Kind, Id, String)> {
    let mut out = vec![];
    for (kind, id, text) in texts(m).filter(|t| t.2.contains(BEGINS)) {
        each(&markdown::parse(text), &mut |s| {
            if let Some((k, i)) = s.link.as_deref().and_then(read) && name(m, k, &i).is_none() {
                out.push((kind, id.clone(), s.text.clone()));
            }
        });
    }
    out
}

// --------------------------------------------------------------- writing

/// Something that can be named.
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub kind: Kind,
    pub id: Id,
    pub name: String,
    /// What it's in, to tell two of the same name apart.
    pub within: String,
}

/// What's typed of a name after a `#`, if the cursor is right behind it. Works in characters, and covers the sign as well.
pub fn typing(text: &str, cursor: usize) -> Option<Range<usize>> {
    let c: Vec<char> = text.chars().take(cursor).collect();
    let mut i = c.len();
    while i > 0 && c.len() - i < LONGEST {
        i -= 1;
        match c[i] {
            // two in a row are a heading, and one behind a letter is a part of an address
            '#' if i == 0 || c[i - 1].is_whitespace() || matches!(c[i - 1], '(' | '"' | '“' | '*' | '_') => {
                let typed = &c[i + 1..];
                let fits = typed.first().is_none_or(|x| !x.is_whitespace() && *x != '#') && typed.iter().filter(|x| **x == ' ').count() <= 3;
                return fits.then_some(i..c.len());
            }
            '#' | '\n' | '[' | ']' => return None,
            _ => {}
        }
    }
    None
}

/// What fits what's typed, the best first.
pub fn candidates(m: &Model, typed: &str, except: &str, most: usize) -> Vec<Candidate> {
    let wanted = plain_name(typed);
    let mut out: Vec<(usize, usize, String, Kind, Id)> = vec![];
    let mut put = |order: usize, kind: Kind, id: &Id, name: &str| {
        let plain = plain_name(name);
        let rank = match plain.find(&wanted) {
            _ if id == except => return,
            Some(0) => 0,
            Some(i) if plain[..i].ends_with(|c: char| !c.is_alphanumeric()) => 1,
            Some(_) => 2,
            None => return,
        };
        out.push((rank, order, plain, kind, id.clone()));
    };
    m.objects.values().filter(|o| o.kind != ObjectKind::Root && o.kind != ObjectKind::Instance).for_each(|o| put(0, Kind::Object, &o.id, &o.name));
    m.diagrams.values().for_each(|d| put(1, Kind::Diagram, &d.id, &d.name));
    m.decisions.values().for_each(|d| put(2, Kind::Decision, &d.id, &format!("{}. {}", d.number, d.title)));
    m.documents.values().for_each(|d| put(3, Kind::Document, &d.id, &d.title));
    m.contracts.values().for_each(|c| put(4, Kind::Contract, &c.id, &c.name));
    m.channels.values().for_each(|c| put(5, Kind::Channel, &c.id, &c.name));
    out.sort();
    out.truncate(most);
    let within = |kind: Kind, id: &Id| match kind {
        Kind::Object => m.above(id).iter().take(2).map(|o| if o.kind == ObjectKind::Root { m.title(&Record::Object(Arc::clone(o))) } else { o.name.clone() }).collect::<Vec<_>>().join(", "),
        Kind::Diagram => m.diagrams.get(id).map(|d| m.name_of(Kind::Object, &d.scope)).filter(|n| !n.is_empty() && m.objects.contains_key(&m.diagrams[id].scope)).unwrap_or_default(),
        _ => String::new(),
    };
    out.into_iter().map(|(_, _, _, kind, id)| Candidate { name: name(m, kind, &id).unwrap_or_default(), within: within(kind, &id), kind, id }).collect()
}

/// Puts something in place of what's typed, and tells where the cursor goes then.
pub fn put(text: &str, typed: Range<usize>, new: &str) -> (String, usize) {
    let c: Vec<char> = text.chars().collect();
    let (from, to) = (typed.start.min(c.len()), typed.end.clamp(typed.start.min(c.len()), c.len()));
    let space = if c.get(to).is_none_or(|x| x.is_alphanumeric()) { " " } else { "" };
    let s = c[..from].iter().collect::<String>() + new + space + &c[to..].iter().collect::<String>();
    (s, from + new.chars().count() + space.len())
}
