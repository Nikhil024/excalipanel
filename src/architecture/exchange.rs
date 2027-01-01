//! The model as other programs read and write it, which has nothing to do with the format of the project's own file.
//!
//! What goes out is only what's listed here. All else is left out, and the file says so.

use super::{
    Connection, Diagram, Direction, Flow, Id, Kind, Link, Model, Object, ObjectKind, Path, Route, Status, Step, StepKind, Subtype,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const FORMAT: &str = "excalipanel-model";
/// The newest that's read. A file is written as the oldest one that has all that's in it, for programs that only know that.
pub const FORMAT_VERSION: u32 = 3;

fn unset<T: Default + PartialEq>(v: &T) -> bool {
    *v == T::default()
}

/// What an export is about. It never has more than that, apart from [`Exchange::references`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case", tag = "kind", content = "id")]
pub enum Scope {
    Landscape,
    Domain(Id),
    /// An object with all that's in it.
    Object(Id),
    Diagram(Id),
    Flow(Id),
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Exchange {
    pub format: String,
    pub version: u32,
    #[serde(default, skip_serializing_if = "unset")]
    pub name: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<Scope>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Source>,
    #[serde(default, skip_serializing_if = "unset")]
    pub domains: Vec<XDomain>,
    #[serde(default, skip_serializing_if = "unset")]
    pub tag_groups: Vec<XTagGroup>,
    #[serde(default, skip_serializing_if = "unset")]
    pub technologies: Vec<XTechnology>,
    #[serde(default, skip_serializing_if = "unset")]
    pub teams: Vec<XTeam>,
    /// Where things run. Since version 2.
    #[serde(default, skip_serializing_if = "unset")]
    pub environments: Vec<XEnvironment>,
    #[serde(default, skip_serializing_if = "unset")]
    pub objects: Vec<XObject>,
    #[serde(default, skip_serializing_if = "unset")]
    pub connections: Vec<XConnection>,
    #[serde(default, skip_serializing_if = "unset")]
    pub diagrams: Vec<XDiagram>,
    #[serde(default, skip_serializing_if = "unset")]
    pub flows: Vec<XFlow>,
    /// Since version 3, and so are the next two.
    #[serde(default, skip_serializing_if = "unset")]
    pub contracts: Vec<super::XContract>,
    #[serde(default, skip_serializing_if = "unset")]
    pub channels: Vec<super::XChannel>,
    #[serde(default, skip_serializing_if = "unset")]
    pub documents: Vec<super::XDocument>,
    /// What isn't in the scope but is referred to, with nothing but its name.
    #[serde(default, skip_serializing_if = "unset")]
    pub references: Vec<Reference>,
    /// What was left out, and how much of it.
    #[serde(default, skip_serializing_if = "unset")]
    pub omitted: Vec<Omission>,
}

/// Where a file comes from.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Source {
    pub app: String,
    pub project: Id,
    pub revision: u64,
    /// Which version or proposal it was, if it isn't how things were then.
    #[serde(default, skip_serializing_if = "unset")]
    pub label: String,
    /// In milliseconds since 1970.
    pub exported: i64,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct XDomain {
    pub id: Id,
    pub name: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct XTagGroup {
    pub id: Id,
    pub name: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub icon: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub tags: Vec<XTag>,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct XTag {
    pub id: Id,
    pub name: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub color: String,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct XTechnology {
    pub id: Id,
    pub name: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub url: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub docs: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub news: String,
    /// The name of an icon of the app. Pictures of one's own aren't exported.
    #[serde(default, skip_serializing_if = "unset")]
    pub icon: String,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct XTeam {
    pub id: Id,
    pub name: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub color: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct XEnvironment {
    pub id: Id,
    pub name: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub color: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct XLink {
    #[serde(default, skip_serializing_if = "unset")]
    pub name: String,
    pub url: String,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct XObject {
    pub id: Id,
    pub name: String,
    #[serde(rename = "type")]
    pub kind: ObjectKind,
    /// What kind of an app, a store and so on it is, such as `database`. Since version 2.
    #[serde(default, skip_serializing_if = "unset")]
    pub subtype: Option<Subtype>,
    /// The domain it's in. It can be left out if there's a parent, or only one domain.
    #[serde(default, skip_serializing_if = "unset")]
    pub domain: Option<Id>,
    /// For nodes and what's on them, the environment in place of a domain. Since version 2.
    #[serde(default, skip_serializing_if = "unset")]
    pub environment: Option<Id>,
    /// What an instance is one of. Its name is that of this. Since version 2.
    #[serde(default, skip_serializing_if = "unset")]
    pub of: Option<Id>,
    /// How many of a node or an instance there are. Since version 2.
    #[serde(default, skip_serializing_if = "unset")]
    pub count: Option<u32>,
    /// The object it's in, unless it's right in the domain.
    #[serde(default, skip_serializing_if = "unset")]
    pub parent: Option<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub external: bool,
    #[serde(default, skip_serializing_if = "unset")]
    pub status: Status,
    #[serde(default, skip_serializing_if = "unset")]
    pub caption: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub links: Vec<XLink>,
    #[serde(default, skip_serializing_if = "unset")]
    pub tags: Vec<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub technologies: Vec<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub teams: Vec<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub groups: Vec<Id>,
    /// For a group, the one it's in.
    #[serde(default, skip_serializing_if = "unset")]
    pub group_parent: Option<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub external_id: Option<String>,
    #[serde(default, skip_serializing_if = "unset")]
    pub created: i64,
    #[serde(default, skip_serializing_if = "unset")]
    pub updated: i64,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct XConnection {
    pub id: Id,
    #[serde(default, skip_serializing_if = "unset")]
    pub name: String,
    pub from: Id,
    pub to: Id,
    #[serde(default, skip_serializing_if = "unset")]
    pub via: Option<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub direction: Direction,
    /// What kind of a connection it is, such as `reads-from`. Since version 2.
    #[serde(default, skip_serializing_if = "unset")]
    pub relation: Option<super::Relation>,
    #[serde(default, skip_serializing_if = "unset")]
    pub status: Status,
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub links: Vec<XLink>,
    #[serde(default, skip_serializing_if = "unset")]
    pub tags: Vec<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub technologies: Vec<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub external_id: Option<String>,
    #[serde(default, skip_serializing_if = "unset")]
    pub created: i64,
    #[serde(default, skip_serializing_if = "unset")]
    pub updated: i64,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct XDiagram {
    pub id: Id,
    pub name: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
    pub level: super::Level,
    /// The domain or the object it looks into, or the landscape.
    pub scope: Id,
    /// Which environment a deployment diagram shows. Since version 2.
    #[serde(default, skip_serializing_if = "unset")]
    pub environment: Option<Id>,
    #[serde(default, skip_serializing_if = "unset")]
    pub objects: Vec<XPlace>,
    #[serde(default, skip_serializing_if = "unset")]
    pub connections: Vec<XLine>,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct XPlace {
    pub object: Id,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct XLine {
    pub connection: Id,
    /// The objects it's drawn between, which its ends can be inside of.
    pub from: Id,
    pub to: Id,
    #[serde(default, skip_serializing_if = "unset")]
    pub route: Route,
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct XFlow {
    pub id: Id,
    pub name: String,
    pub diagram: Id,
    #[serde(default, skip_serializing_if = "unset")]
    pub description: String,
    #[serde(default, skip_serializing_if = "unset")]
    pub steps: Vec<Step>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Reference {
    pub id: Id,
    pub kind: Kind,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Omission {
    pub what: String,
    pub count: usize,
}

/// Counts what's left out.
#[derive(Default)]
struct Left(BTreeMap<&'static str, usize>);

impl Left {
    fn out(&mut self, what: &'static str, n: usize) {
        if n > 0 {
            *self.0.entry(what).or_default() += n;
        }
    }
}

/// Whether an address only means something on this computer.
pub fn is_local(url: &str) -> bool {
    let u = url.trim();
    let drive = u.len() > 2 && u.as_bytes()[0].is_ascii_alphabetic() && u.as_bytes()[1] == b':' && matches!(u.as_bytes()[2], b'\\' | b'/');
    super::links::is_local(u) || drive || u.starts_with(['/', '\\', '~', '.']) || u.get(..5).is_some_and(|s| s.eq_ignore_ascii_case("file:"))
}

/// Whether something in an address is meant to be secret.
fn has_secret(url: &str) -> bool {
    let after = url.split_once("://").map(|u| u.1);
    let host = after.map_or("", |a| a.split(['/', '?', '#']).next().unwrap_or_default());
    let words = ["token", "key", "secret", "password", "passwd", "pwd", "signature", "auth", "code", "session", "credential"];
    // these are too short to go by the end of a word
    let whole = ["sig", "pw"];
    host.contains('@')
        || url.split(['?', '#', '&', ';']).skip(1).any(|p| {
            let name = p.split('=').next().unwrap_or_default().to_lowercase();
            let last = name.rsplit(['_', '-', '.']).next().unwrap_or_default();
            whole.contains(&last) || words.iter().any(|w| name.ends_with(w))
        })
}

/// What stands around a word without being of it.
pub(super) fn is_around(c: char) -> bool {
    c.is_whitespace() || matches!(c, '<' | '>' | '(' | ')' | '[' | ']' | '"' | '`' | ',')
}

/// How long the address is that a text begins with. Brackets are of it if they're closed in it.
fn address_len(s: &str) -> usize {
    let mut open = vec![];
    for (i, c) in s.char_indices() {
        match c {
            '(' | '[' => open.push(c),
            ')' if open.pop() != Some('(') => return i,
            ']' if open.pop() != Some('[') => return i,
            c if c.is_whitespace() || matches!(c, '<' | '>' | '"' | '`') => return i,
            _ => {}
        }
    }
    s.len()
}

/// A text without addresses of people, addresses that hold secrets, and places on this computer.
pub fn redacted(s: &str) -> String {
    without(s, true)
}

/// The same for what's written in a language of its own, such as a contract. What looks like a path in there is one of the interface.
pub fn redacted_source(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut put = |word: &str| {
        let bare = word.trim_matches(['.', ':', ';', '\'']);
        let mail = !bare.contains('/') && bare.split_once('@').is_some_and(|(a, b)| !a.is_empty() && b.contains('.') && !b.starts_with('.') && b.chars().all(|c| c.is_alphanumeric() || matches!(c, '.' | '-')));
        match () {
            _ if mail => out += &word.replace(bare, "(address left out)"),
            _ if bare.get(..5).is_some_and(|b| b.eq_ignore_ascii_case("file:")) => out += &word.replace(bare, "(path left out)"),
            _ => out += word,
        }
    };
    let s = without_words(s, false);
    let mut from = 0;
    for (i, c) in s.char_indices().filter(|c| is_around(c.1)) {
        put(&s[from..i]);
        put(&s[i..i + c.len_utf8()]);
        from = i + c.len_utf8();
    }
    put(&s[from..]);
    out
}

/// The links that others get, without those that only work here or let somebody in.
pub fn shared_links(l: &[Link]) -> Vec<XLink> {
    let private = |l: &&Link| is_local(&l.url) || has_secret(&l.url) || l.url.trim().to_lowercase().starts_with("mailto:") || redacted(&l.url) != l.url;
    l.iter().filter(|l| !private(l)).map(|l| XLink { name: redacted(&l.name), url: l.url.clone() }).collect()
}

/// Only without addresses that hold secrets, and words that look like the key of a service.
pub fn without_secrets(s: &str) -> String {
    without(s, false)
}

/// How the keys of some services begin.
const KEYS: [&str; 15] = ["exk_", "exa_", "whsec_", "sk-", "sk_", "pk_live_", "rk_", "ghp_", "gho_", "github_pat_", "xoxb-", "xoxp-", "AKIA", "AIza", "eyJ"];

/// How an address of somebody looks within a link, such as in `?who=ann@example.com`.
fn names_somebody(url: &str) -> bool {
    let url = url.replace("%40", "@");
    let own = |c: char| c.is_alphanumeric() || matches!(c, '.' | '_' | '%' | '+' | '-');
    url.match_indices('@').any(|(i, _)| {
        let host: String = url[i + 1..].chars().take_while(|c| own(*c)).collect();
        // not the version of a package, as in `react@19.0.0`
        let end = host.trim_end_matches('.').rsplit_once('.').is_some_and(|(a, z)| !a.is_empty() && z.chars().count() > 1 && z.chars().all(char::is_alphabetic));
        end && url[..i].ends_with(own)
    })
}

/// How far a place on this computer goes that a text begins with, or nothing if it doesn't. Names in it can have spaces, so
/// it goes on as long as what comes next looks like more of it. That's sometimes too much, which is better than too little.
/// `close` is the sign that ends it, if it's in quotes or brackets.
fn path_len(s: &str, close: Option<char>) -> Option<usize> {
    /// How many words are looked at for more of it, and how many bytes in all, as a long text can have many of them.
    const AHEAD: usize = 6;
    const FAR: usize = 1000;
    let whole = s;
    let s = &whole[..(FAR.min(whole.len())..=whole.len()).find(|i| whole.is_char_boundary(*i)).unwrap_or(whole.len())];
    let b = s.as_bytes();
    let file = s.get(..5).is_some_and(|f| f.eq_ignore_ascii_case("file:"));
    let drive = |s: &str| { let b = s.as_bytes(); b.len() > 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'\\' | b'/') };
    let shared = s.starts_with("\\\\") && s[2..].starts_with(|c: char| c.is_alphanumeric());
    let home = ["~/", "~\\", "$HOME/", "%USERPROFILE%\\", "%APPDATA%\\"].iter().any(|h| s.starts_with(h));
    let root = b.first() == Some(&b'/') && b.len() > 3 && s[1..].starts_with(|c: char| c.is_alphanumeric() || matches!(c, '.' | '_'));
    if !(file || drive(s) || shared || home || root) {
        return None;
    }
    let is_way = |c: char| c == '/' || c == '\\' && !root;
    let enough = |s: &str| !root || s.matches(is_way).count() > 1;
    if let Some(z) = close {
        let mut open = 0;
        for (i, c) in s.char_indices().take_while(|(_, c)| *c != '\n') {
            if c == '(' && z == ')' || c == '[' && z == ']' {
                open += 1;
            } else if c == z && open > 0 {
                open -= 1;
            } else if c == z {
                return enough(&s[..i]).then_some(i);
            }
        }
    }
    let line = &s[..s.find(['\n', '<', '>', '"', '`', '|', '\t']).unwrap_or(s.len())];
    let word = |from: usize| line[from..].find(' ').map_or(line.len(), |i| from + i);
    let bare = |w: &str| w.trim_end_matches(['.', ',', ':', ';', '!', '?', ')', ']', '\'']).len();
    let ends = |w: &str| bare(w) < w.len();
    let has_ending = |w: &str| w[..bare(w)].rsplit_once('.').is_some_and(|(a, z)| !a.is_empty() && (2..=5).contains(&z.len()) && z.chars().all(|c| c.is_ascii_alphanumeric()) && z.contains(|c: char| c.is_ascii_alphabetic()));
    let other = |w: &str| w.contains("://") || w.contains('@') || w.starts_with(is_way) || w.starts_with('~') || drive(w);
    let mut end = word(0);
    loop {
        let last = line[..end].rsplit(is_way).next().unwrap_or_default();
        if has_ending(last) || ends(&line[..end]) {
            break;
        }
        // the words after it, up to the end of a sentence or to another address
        let (mut next, mut from) = (vec![], end);
        while next.len() < AHEAD && from < line.len() {
            let to = word(from + 1);
            let w = &line[from + 1..to];
            if other(w) {
                break;
            }
            next.push((w, to));
            if ends(w) {
                break;
            }
            from = to;
        }
        let more = next.iter().find(|(w, _)| w.contains(is_way)).or_else(|| next.iter().find(|(w, _)| has_ending(w)));
        match more {
            Some((_, to)) => end = *to,
            None => {
                // such as the name of somebody
                let named = next.iter().take(3).take_while(|(w, _)| w.starts_with(char::is_uppercase)).last();
                end = named.map_or(end, |n| n.1);
                break;
            }
        }
    }
    if end == s.len() && s.len() < whole.len() {
        // it goes on where nobody looked, up to the end of the word at least
        return Some(end + whole[end..].find(char::is_whitespace).unwrap_or(whole.len() - end));
    }
    let end = bare(&line[..end]);
    enough(&line[..end]).then_some(end)
}

/// A text without places on this computer, as far as they can be told from others.
fn without_paths(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let (mut done, mut before) = (0, None);
    for (i, c) in s.char_indices() {
        let starts = before.is_none_or(|b: char| is_around(b) || matches!(b, '=' | ':' | '\'' | '|' | ';'));
        if i >= done && starts && (matches!(c, '/' | '\\' | '~' | '$' | '%') || c.is_ascii_alphabetic()) {
            let close = before.and_then(|b| Some(match b { '<' => '>', '(' => ')', '[' => ']', b @ ('"' | '`' | '\'') => b, _ => return None }));
            if let Some(n) = path_len(&s[i..], close) {
                out += &s[done..i];
                out += "(path left out)";
                done = i + n;
            }
        }
        before = Some(c);
    }
    out + &s[done..]
}

fn without(s: &str, all: bool) -> String {
    // an id that's in there could look like anything
    super::mentions::beside(s, &|s| without_text(s, all))
}

fn without_text(s: &str, all: bool) -> String {
    if !all {
        return without_words(s, false);
    }
    without_words(&without_paths(s), true)
}

fn without_words(s: &str, all: bool) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    // whole addresses first, as they can have anything in them
    while let Some(at) = rest.find("://") {
        let scheme = rest[..at].char_indices().rev().take_while(|(_, c)| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')).last().map_or(at, |c| c.0);
        let (before, url) = rest.split_at(scheme);
        let len = 3 + at - scheme + address_len(&url[3 + at - scheme..]);
        let (url, after) = url.split_at(len);
        out += &redacted_words(before, all);
        let bare = url.trim_end_matches(['.', ',', ':', ';', '!', '?']);
        if all && bare.to_lowercase().starts_with("file:") {
            out += "(path left out)";
        } else if has_secret(bare) || all && names_somebody(bare) {
            out += "(link left out)";
        } else {
            out += bare;
        }
        out += &url[bare.len()..];
        rest = after;
    }
    out + &redacted_words(rest, all)
}

/// Where a key is in a word, such as in `TOKEN=ghp_...`.
fn key_in(word: &str) -> Option<(usize, usize)> {
    let own = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.' | '/' | '+');
    let starts = |i: &usize| !word[..*i].ends_with(|c: char| c.is_ascii_alphanumeric());
    let from = KEYS.iter().flat_map(|k| word.match_indices(k).map(|m| m.0).filter(starts)).min()?;
    let len = word[from..].find(|c| !own(c)).unwrap_or(word.len() - from);
    (len > 18).then_some((from, from + len))
}

fn redacted_words(s: &str, all: bool) -> String {
    let is_mail = |s: &str| s.split_once('@').is_some_and(|(a, b)| !a.is_empty() && b.contains('.') && !b.starts_with('.'));
    let mut out = String::with_capacity(s.len());
    let mut put = |word: &str| {
        let bare = word.trim_end_matches(['.', ':', ';', '!', '?']);
        let ways = bare.matches(['/', '\\']).count();
        let b = bare.as_bytes();
        let drive = b.len() > 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'\\' | b'/');
        let path = bare.len() > 3 && !bare.starts_with("//") && (drive || bare.starts_with("~/") || bare.starts_with("\\\\") || is_local(bare) && ways > 1);
        if let Some((from, to)) = key_in(bare) {
            out.push_str(&bare[..from]);
            out.push_str("(key left out)");
            out.push_str(&bare[to..]);
        } else if all && bare.split('/').any(is_mail) {
            out.push_str("(address left out)");
        } else if all && (path || bare.to_lowercase().starts_with("file:")) {
            out.push_str("(path left out)");
        } else if bare.contains(['?', '#']) && bare.contains('=') && has_secret(bare) {
            out.push_str("(link left out)");
        } else {
            return out.push_str(word);
        }
        out.push_str(&word[bare.len()..]);
    };
    let mut from = 0;
    for (i, c) in s.char_indices().filter(|c| is_around(c.1)) {
        put(&s[from..i]);
        put(&s[i..i + c.len_utf8()]);
        from = i + c.len_utf8();
    }
    put(&s[from..]);
    out
}

/// What a scope has in it: the objects, the connections, the diagrams and the flows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Selection {
    pub objects: BTreeSet<Id>,
    pub connections: BTreeSet<Id>,
    pub diagrams: BTreeSet<Id>,
    pub flows: BTreeSet<Id>,
}

/// What's in the paths of a flow too.
pub fn all_steps(steps: &[Step]) -> Vec<&Step> {
    let mut out = vec![];
    for s in steps {
        out.push(s);
        if let StepKind::Alternate { paths } | StepKind::Parallel { paths } = &s.kind {
            paths.iter().for_each(|p: &Path| out.extend(all_steps(&p.steps)));
        }
    }
    out
}

/// What's in a scope. Nothing if there's no such thing.
///
/// A connection is in a domain or an object if one of its ends is. A diagram has what's shown on it, and a flow what its
/// steps are about.
pub fn select(m: &Model, scope: &Scope) -> Option<Selection> {
    let shown = |o: &Object| o.kind != ObjectKind::Root;
    let mut s = Selection::default();
    let within = |fits: &dyn Fn(&Object) -> bool| {
        let mut objects: BTreeSet<Id> = m.objects.values().filter(|o| shown(o) && fits(o)).map(|o| o.id.clone()).collect();
        // where it runs goes along
        let runs = |o: &&std::sync::Arc<Object>| o.kind == ObjectKind::Instance && o.of.as_ref().is_some_and(|of| objects.contains(of));
        let runs: Vec<Id> = m.objects.values().filter(runs).flat_map(|o| m.above(&o.id).into_iter().map(|a| a.id.clone()).chain([o.id.clone()])).collect();
        objects.extend(runs);
        let connections = m.connections.values().filter(|c| objects.contains(&c.from) || objects.contains(&c.to)).map(|c| c.id.clone()).collect();
        let whole = |d: &super::Diagram| *scope == Scope::Landscape && d.scope == m.landscape.id;
        let diagrams: BTreeSet<Id> = m.diagrams.values().filter(|d| whole(d) || m.objects.get(&d.scope).is_some_and(|o| fits(o))).map(|d| d.id.clone()).collect();
        let flows = m.flows.values().filter(|f| diagrams.contains(&f.diagram)).map(|f| f.id.clone()).collect();
        Selection { objects, connections, diagrams, flows }
    };
    match scope {
        Scope::Landscape => s = within(&|_| true),
        Scope::Domain(d) => {
            m.domains.get(d)?;
            s = within(&|o| o.domain == *d);
        }
        Scope::Object(id) => {
            m.objects.get(id).filter(|o| shown(o))?;
            s = within(&|o| m.is_within(&o.id, id));
        }
        Scope::Diagram(id) => {
            let d = m.diagrams.get(id)?;
            s.objects = d.placements.values().map(|p| p.object.clone()).collect();
            s.connections = d.edges.values().map(|e| e.connection.clone()).collect();
            s.diagrams = [id.clone()].into();
            s.flows = m.flows.values().filter(|f| f.diagram == *id).map(|f| f.id.clone()).collect();
        }
        Scope::Flow(id) => {
            let f = m.flows.get(id)?;
            for step in all_steps(&f.steps) {
                match &step.kind {
                    StepKind::Process { object } => s.objects.extend(object.iter().filter(|o| m.objects.contains_key(*o)).cloned()),
                    StepKind::Message { connection, from, to, .. } => {
                        s.objects.extend(from.iter().chain(to).filter(|o| m.objects.contains_key(*o)).cloned());
                        s.connections.extend(connection.iter().filter(|c| m.connections.contains_key(*c)).cloned());
                    }
                    _ => {}
                }
            }
            s.diagrams = [f.diagram.clone()].into();
            s.flows = [id.clone()].into();
        }
    }
    Some(s)
}

/// What goes into a file for other programs.
pub struct Export<'a> {
    pub model: &'a Model,
    pub project: &'a str,
    pub revision: u64,
    pub label: String,
    pub scope: Scope,
    /// Leaves out what could be private: places on this computer, addresses of people, and addresses with secrets.
    pub redact: bool,
    pub time: i64,
}

impl Export<'_> {
    fn text(&self, s: &str) -> String {
        if self.redact { redacted(s) } else { s.into() }
    }

    fn links(&self, l: &[Link], left: &mut Left) -> Vec<XLink> {
        if !self.redact {
            return l.iter().map(|l| XLink { name: l.name.clone(), url: l.url.clone() }).collect();
        }
        let out = shared_links(l);
        left.out("private links", l.len() - out.len());
        out
    }

    fn object(&self, o: &Object, left: &mut Left) -> XObject {
        let parent = o.parent.as_ref().and_then(|p| self.model.objects.get(p)).filter(|p| p.kind != ObjectKind::Root);
        left.out("unknown fields", o.extra.len());
        left.out("labels of other programs", o.labels.len());
        XObject {
            id: o.id.clone(),
            name: self.text(&o.name),
            kind: o.kind,
            subtype: o.subtype,
            domain: (!o.kind.is_deployed()).then(|| o.domain.clone()),
            environment: o.kind.is_deployed().then(|| o.domain.clone()),
            of: o.of.clone(),
            count: o.count,
            parent: parent.map(|p| p.id.clone()),
            external: o.external,
            status: o.status,
            caption: self.text(&o.caption),
            description: self.text(&o.description),
            links: self.links(&o.links, left),
            tags: o.tags.clone(),
            technologies: o.technologies.clone(),
            teams: o.teams.clone(),
            groups: o.groups.clone(),
            group_parent: o.group_parent.clone(),
            external_id: o.external_id.as_deref().map(|e| self.text(e)),
            created: o.created,
            updated: o.updated,
        }
    }

    fn connection(&self, c: &Connection, left: &mut Left) -> XConnection {
        left.out("unknown fields", c.extra.len());
        left.out("labels of other programs", c.labels.len());
        XConnection {
            id: c.id.clone(),
            name: self.text(&c.name),
            from: c.from.clone(),
            to: c.to.clone(),
            via: c.via.clone(),
            direction: c.direction,
            relation: c.relation,
            status: c.status,
            description: self.text(&c.description),
            links: self.links(&c.links, left),
            tags: c.tags.clone(),
            technologies: c.technologies.clone(),
            external_id: c.external_id.as_deref().map(|e| self.text(e)),
            created: c.created,
            updated: c.updated,
        }
    }

    fn diagram(&self, d: &Diagram, left: &mut Left) -> XDiagram {
        let object = |p: &Id| d.placements.get(p).map(|p| p.object.clone()).unwrap_or_default();
        left.out("drawn elements", d.drawing.len() + d.under.len());
        let scope = self.model.objects.get(&d.scope).filter(|o| o.kind == ObjectKind::Root).map_or(&d.scope, |o| &o.domain);
        XDiagram {
            id: d.id.clone(),
            name: self.text(&d.name),
            description: self.text(&d.description),
            level: d.level,
            scope: scope.clone(),
            environment: d.environment.clone(),
            objects: d.placements.values().map(|p| XPlace { object: p.object.clone(), x: p.x, y: p.y, width: p.width, height: p.height }).collect(),
            connections: d.edges.values().map(|e| XLine { connection: e.connection.clone(), from: object(&e.from), to: object(&e.to), route: e.route }).collect(),
        }
    }

    fn steps(&self, l: &[Step], left: &mut Left) -> Vec<Step> {
        let one = |s: &Step, left: &mut Left| {
            left.out("unknown fields", s.extra.len());
            let paths = |l: &[Path], left: &mut Left| {
                l.iter().map(|p| Path { id: p.id.clone(), name: self.text(&p.name), steps: self.steps(&p.steps, left), extra: Default::default() }).collect()
            };
            let kind = match &s.kind {
                StepKind::Alternate { paths: p } => StepKind::Alternate { paths: paths(p, left) },
                StepKind::Parallel { paths: p } => StepKind::Parallel { paths: paths(p, left) },
                k => k.clone(),
            };
            Step { id: s.id.clone(), title: self.text(&s.title), detail: self.text(&s.detail), kind, extra: Default::default() }
        };
        l.iter().map(|s| one(s, left)).collect()
    }

    fn flow(&self, f: &Flow, left: &mut Left) -> XFlow {
        XFlow {
            id: f.id.clone(),
            name: self.text(&f.name),
            diagram: f.diagram.clone(),
            description: self.text(&f.description),
            steps: self.steps(&f.steps, left),
        }
    }

    /// Nothing if there's no such thing as the scope.
    pub fn run(&self) -> Option<Exchange> {
        let m = self.model;
        let s = select(m, &self.scope)?;
        let mut left = Left::default();
        let objects: Vec<XObject> = m.objects.values().filter(|o| s.objects.contains(&o.id)).map(|o| self.object(o, &mut left)).collect();
        let connections: Vec<XConnection> =
            m.connections.values().filter(|c| s.connections.contains(&c.id)).map(|c| self.connection(c, &mut left)).collect();
        let diagrams: Vec<XDiagram> = m.diagrams.values().filter(|d| s.diagrams.contains(&d.id)).map(|d| self.diagram(d, &mut left)).collect();
        let flows: Vec<XFlow> = m.flows.values().filter(|f| s.flows.contains(&f.id)).map(|f| self.flow(f, &mut left)).collect();
        // the lists that these use, and no more
        let all = self.scope == Scope::Landscape;
        let used = |f: &dyn Fn(&XObject) -> Vec<Id>, g: &dyn Fn(&XConnection) -> Vec<Id>| -> BTreeSet<Id> {
            objects.iter().flat_map(f).chain(connections.iter().flat_map(g)).collect()
        };
        let written = super::exchange_written::written(m, &self.scope, &s.objects, &s.diagrams, self.redact);
        let mut tags = used(&|o| o.tags.clone(), &|c| c.tags.clone());
        tags.extend(written.documents.iter().flat_map(|d| d.tags.iter().cloned()));
        let technologies = used(&|o| o.technologies.clone(), &|c| c.technologies.clone());
        let teams = used(&|o| o.teams.clone(), &|_| vec![]);
        let of_domains: BTreeSet<Id> = objects.iter().filter_map(|o| o.domain.clone()).chain(diagrams.iter().map(|d| d.scope.clone())).collect();
        let mut tag_groups: Vec<_> = m.tag_groups.values().collect();
        tag_groups.sort_by(|a, b| a.order.total_cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
        let tag_groups = tag_groups.into_iter().map(|g| {
            let mut own: Vec<_> = m.tags.values().filter(|t| t.group == g.id && (all || tags.contains(&t.id))).collect();
            own.sort_by(|a, b| a.order.total_cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
            let tags = own.into_iter().map(|t| XTag { id: t.id.clone(), name: self.text(&t.name), color: t.color.clone() }).collect();
            XTagGroup { id: g.id.clone(), name: self.text(&g.name), icon: g.icon.clone(), tags }
        });
        let tag_groups: Vec<XTagGroup> = tag_groups.filter(|g| all || !g.tags.is_empty()).collect();
        let tech: Vec<XTechnology> = m
            .technologies
            .values()
            .filter(|t| all || technologies.contains(&t.id))
            .map(|t| {
                left.out("pictures of technologies", usize::from(t.custom));
                let public = |url: &String| if self.redact && (is_local(url) || has_secret(url)) { String::new() } else { url.clone() };
                XTechnology {
                    id: t.id.clone(),
                    name: self.text(&t.name),
                    description: self.text(&t.description),
                    url: public(&t.url),
                    docs: public(&t.docs),
                    news: public(&t.news),
                    icon: if t.custom { String::new() } else { t.icon.clone() },
                }
            })
            .collect();
        let domains: Vec<XDomain> = m
            .domains
            .values()
            .filter(|d| all || of_domains.contains(&d.id))
            .map(|d| XDomain { id: d.id.clone(), name: self.text(&d.name), description: if all || self.scope == Scope::Domain(d.id.clone()) { self.text(&d.description) } else { String::new() } })
            .collect();
        let teams: Vec<XTeam> = m
            .teams
            .values()
            .filter(|t| all || teams.contains(&t.id))
            .map(|t| XTeam { id: t.id.clone(), name: self.text(&t.name), color: t.color.clone(), description: self.text(&t.description) })
            .collect();
        let places: BTreeSet<&Id> = objects.iter().filter_map(|o| o.environment.as_ref()).chain(diagrams.iter().filter_map(|d| d.environment.as_ref())).collect();
        let environments = m.environments_in_order().into_iter().filter(|e| all || places.contains(&e.id));
        let environments: Vec<XEnvironment> = environments.map(|e| XEnvironment { id: e.id.clone(), name: self.text(&e.name), color: e.color.clone(), description: self.text(&e.description) }).collect();
        // who's referred to from in here, but isn't in here
        let mut wanted: BTreeSet<(Kind, Id)> = BTreeSet::new();
        for o in &objects {
            wanted.extend(o.parent.iter().chain(&o.groups).chain(&o.group_parent).chain(&o.of).map(|i| (Kind::Object, i.clone())));
        }
        for c in &connections {
            wanted.extend([&c.from, &c.to].into_iter().chain(&c.via).map(|i| (Kind::Object, i.clone())));
        }
        for d in &diagrams {
            let places = d.objects.iter().map(|p| &p.object).chain(d.connections.iter().flat_map(|l| [&l.from, &l.to]));
            wanted.extend(places.map(|i| (Kind::Object, i.clone())));
            wanted.extend(d.connections.iter().map(|l| (Kind::Connection, l.connection.clone())));
            if m.objects.contains_key(&d.scope) {
                wanted.insert((Kind::Object, d.scope.clone()));
            }
        }
        for f in &flows {
            wanted.insert((Kind::Diagram, f.diagram.clone()));
            for step in all_steps(&f.steps) {
                match &step.kind {
                    StepKind::Process { object } => wanted.extend(object.iter().map(|i| (Kind::Object, i.clone()))),
                    StepKind::Message { connection, from, to, .. } => {
                        wanted.extend(connection.iter().map(|i| (Kind::Connection, i.clone())));
                        wanted.extend(from.iter().chain(to).map(|i| (Kind::Object, i.clone())));
                    }
                    StepKind::Subflow { flow } => wanted.extend(flow.iter().map(|i| (Kind::Flow, i.clone()))),
                    _ => {}
                }
            }
        }
        wanted.extend(written.wanted());
        let here = |k: &Kind, i: &Id| match k {
            Kind::Object => s.objects.contains(i),
            Kind::Connection => s.connections.contains(i),
            Kind::Diagram => s.diagrams.contains(i),
            Kind::Flow => s.flows.contains(i),
            _ => false,
        };
        let references = wanted.into_iter().filter(|(k, i)| !here(k, i) && m.get(*k, i).is_some());
        let mut references: Vec<Reference> = references.map(|(kind, id)| Reference { name: self.text(&m.name_of(kind, &id)), id, kind }).collect();
        references.sort_by(|a, b| (a.kind, &a.name, &a.id).cmp(&(b.kind, &b.name, &b.id)));
        left.out("decisions", m.decisions.len());
        left.out("attached files", written.files);
        left.out("private links", written.private);
        left.out("links to decisions", written.decisions);
        left.out("unknown fields", written.unknown);
        left.out("unknown fields", if all { m.extra.len() + m.landscape.extra.len() } else { 0 });
        let new_level = |l: super::Level| matches!(l, super::Level::Landscape | super::Level::Code | super::Level::Deployment);
        let new_kind = |o: &XObject| o.kind == ObjectKind::Code || o.kind.is_deployed() || o.subtype.is_some();
        let new_technology = |t: &XTechnology| !t.docs.is_empty() || !t.news.is_empty();
        let newer = !environments.is_empty() || tech.iter().any(new_technology) || connections.iter().any(|c| c.relation.is_some()) || objects.iter().any(new_kind) || diagrams.iter().any(|d| new_level(d.level));
        Some(Exchange {
            format: FORMAT.into(),
            version: match () {
                _ if !written.is_empty() => 3,
                _ if newer => 2,
                _ => 1,
            },
            name: self.text(&m.landscape.name),
            description: if all { self.text(&m.landscape.description) } else { String::new() },
            scope: Some(self.scope.clone()),
            source: Some(Source { app: crate::identity::ID.into(), project: self.project.into(), revision: self.revision, label: self.label.clone(), exported: self.time }),
            domains,
            tag_groups,
            technologies: tech,
            teams,
            environments,
            objects,
            connections,
            diagrams,
            flows,
            contracts: written.contracts,
            channels: written.channels,
            documents: written.documents,
            references,
            omitted: left.0.into_iter().map(|(what, count)| Omission { what: what.into(), count }).collect(),
        })
    }
}
