//! What a connection means: one thing calls another, reads from it, publishes to it and so on. Nobody has to say it. What's
//! likely can be told from the ends and the name, but it's only offered.

use super::{Connection, Direction, Id, Model, Object, ObjectKind, Subtype};
use serde::{Deserialize, Serialize};

/// The kinds of connections. Each is a word that stands between what it starts from and what it leads to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum Relation {
    Uses,
    Calls,
    ReadsFrom,
    WritesTo,
    /// Both of these, as most apps do with their database.
    ReadsAndWrites,
    SendsTo,
    ReceivesFrom,
    PublishesTo,
    ConsumesFrom,
    DependsOn,
    Implements,
    Extends,
}

impl Relation {
    pub const ALL: [Relation; 12] = {
        use Relation::*;
        [Uses, Calls, ReadsFrom, WritesTo, ReadsAndWrites, SendsTo, ReceivesFrom, PublishesTo, ConsumesFrom, DependsOn, Implements, Extends]
    };

    /// As it's in files.
    pub fn id(self) -> &'static str {
        match self {
            Relation::Uses => "uses",
            Relation::Calls => "calls",
            Relation::ReadsFrom => "reads-from",
            Relation::WritesTo => "writes-to",
            Relation::ReadsAndWrites => "reads-and-writes",
            Relation::SendsTo => "sends-to",
            Relation::ReceivesFrom => "receives-from",
            Relation::PublishesTo => "publishes-to",
            Relation::ConsumesFrom => "consumes-from",
            Relation::DependsOn => "depends-on",
            Relation::Implements => "implements",
            Relation::Extends => "extends",
        }
    }

    /// In plain English, to stand between two names.
    pub fn name(self) -> &'static str {
        match self {
            Relation::Uses => "Uses",
            Relation::Calls => "Calls",
            Relation::ReadsFrom => "Reads from",
            Relation::WritesTo => "Writes to",
            Relation::ReadsAndWrites => "Reads and writes",
            Relation::SendsTo => "Sends to",
            Relation::ReceivesFrom => "Receives from",
            Relation::PublishesTo => "Publishes to",
            Relation::ConsumesFrom => "Consumes from",
            Relation::DependsOn => "Depends on",
            Relation::Implements => "Implements",
            Relation::Extends => "Extends",
        }
    }

    /// The one that a word means, however it's written: `readsFrom`, `reads_from`, `Reads from` or only `reads`.
    pub fn read(s: &str) -> Option<Relation> {
        let plain: String = s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect();
        let is = |r: &Relation| r.id().replace('-', "") == plain;
        Relation::ALL.into_iter().find(is).or(match plain.as_str() {
            "use" => Some(Relation::Uses),
            "call" | "requests" | "invokes" => Some(Relation::Calls),
            "reads" | "read" | "queries" => Some(Relation::ReadsFrom),
            "writes" | "write" | "stores" => Some(Relation::WritesTo),
            "readswrites" | "readwrite" | "readsfromandwritesto" => Some(Relation::ReadsAndWrites),
            "sends" | "send" => Some(Relation::SendsTo),
            "receives" | "receive" => Some(Relation::ReceivesFrom),
            "publishes" | "publish" | "produces" | "producesto" => Some(Relation::PublishesTo),
            "consumes" | "consume" | "subscribesto" => Some(Relation::ConsumesFrom),
            "depends" | "needs" | "requires" => Some(Relation::DependsOn),
            "inherits" | "inheritsfrom" => Some(Relation::Extends),
            _ => None,
        })
    }

    /// Whether something is changed at the other end by it.
    pub fn writes(self) -> bool {
        matches!(self, Relation::WritesTo | Relation::ReadsAndWrites | Relation::SendsTo | Relation::PublishesTo)
    }

    /// Whether whoever does it goes on without an answer.
    pub fn is_loose(self) -> bool {
        matches!(self, Relation::SendsTo | Relation::ReceivesFrom | Relation::PublishesTo | Relation::ConsumesFrom)
    }

    /// The icon, in the language of `crate::icons`. They have to be told apart where they're small.
    pub fn path(self) -> &'static str {
        match self {
            // a hand on something
            Relation::Uses => "O10 10 3 3 M10 2.5 L10 5 M10 15 L10 17.5 M2.5 10 L5 10 M15 10 L17.5 10",
            Relation::Calls => "M7 4 L2.5 10 L7 16 M13 4 L17.5 10 L13 16",
            // out of a tray, and into it
            Relation::ReadsFrom => "M3 11 L3 17 L17 17 L17 11 M10 13 L10 3 M6 7 L10 3 L14 7",
            Relation::WritesTo => "M3 11 L3 17 L17 17 L17 11 M10 3 L10 13 M6 9 L10 13 L14 9",
            Relation::ReadsAndWrites => "M3 12 L3 17 L17 17 L17 12 M6.5 13 L6.5 3 M3.5 6 L6.5 3 L9.5 6 M13.5 3 L13.5 13 M10.5 10 L13.5 13 L16.5 10",
            // an envelope that goes, and one that comes
            Relation::SendsTo => "M2 6 L13 6 L13 15 L2 15 Z M2 6.5 L7.5 11 L13 6.5 M15.5 7.5 L18.5 10.5 L15.5 13.5",
            Relation::ReceivesFrom => "M7 6 L18 6 L18 15 L7 15 Z M7 6.5 L12.5 11 L18 6.5 M4.5 7.5 L1.5 10.5 L4.5 13.5",
            // waves that go out, and an ear for them
            Relation::PublishesTo => "O5 10 2 2 M9 5.5 C12 7.5 12 12.5 9 14.5 M12.5 2.8 C17.5 6 17.5 14 12.5 17.2",
            Relation::ConsumesFrom => "O15 10 2 2 M11 5.5 C8 7.5 8 12.5 11 14.5 M7.5 2.8 C2.5 6 2.5 14 7.5 17.2",
            Relation::DependsOn => "O6 10 3.6 3.6 O14 10 3.6 3.6",
            // the triangle of drawings of classes, once open and once with a bar
            Relation::Implements => "M4 12 L10 3 L16 12 Z M10 13.5 L10 14.8 M10 16.3 L10 17.6",
            Relation::Extends => "M4 11 L10 2.5 L16 11 Z M10 11 L10 17.5",
        }
    }
}

/// Words of a name, without what's around them.
fn words(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(str::to_lowercase).collect()
}

/// Beginnings of words that tell of reading, and of writing.
const READING: [&str; 12] = ["read", "quer", "look", "load", "fetch", "list", "show", "search", "find", "ask", "check", "get"];
const WRITING: [&str; 14] = ["writ", "stor", "save", "keep", "updat", "insert", "add", "record", "put", "creat", "delet", "index", "fill", "note"];

fn says(name: &[String], all: &[&str]) -> bool {
    // short ones begin too many others, such as `add` does an address
    let is = |w: &str, a: &str| if a.len() > 3 { w.starts_with(a) } else { w.strip_prefix(a).is_some_and(|r| r.is_empty() || r == "s") };
    name.iter().any(|w| all.iter().any(|a| is(w, a)))
}

/// Whether the name of a connection tells of reading, and whether of writing.
pub fn told_by_name(c: &Connection) -> (bool, bool) {
    let w = words(&c.name);
    (says(&w, &READING), says(&w, &WRITING))
}

/// What's kept somewhere, whoever is asked for it: a queue, a topic, or something that's looked into.
#[derive(Clone, Copy, PartialEq)]
enum Keeps {
    Queue,
    Topic,
    Data,
    Nothing,
}

fn keeps(m: &Model, o: &Object) -> Keeps {
    let o = m.meant(o);
    if o.kind != ObjectKind::Store {
        return Keeps::Nothing;
    }
    match o.subtype.or_else(|| super::suggested(m, o)) {
        Some(Subtype::Queue) => Keeps::Queue,
        Some(Subtype::Topic) => Keeps::Topic,
        _ => Keeps::Data,
    }
}

/// What kind a connection likely is, if nobody said so. It goes by what's at its ends, and by its name where these leave it open.
/// Nothing if neither says enough.
pub fn likely(m: &Model, c: &Connection) -> Option<Relation> {
    if c.relation.is_some() {
        return None;
    }
    guessed(m, c, &c.from, &c.to)
}

/// The same for one that isn't there yet, or whatever was said about it.
pub fn guessed(m: &Model, c: &Connection, from: &Id, to: &Id) -> Option<Relation> {
    let (a, b) = (m.objects.get(from)?, m.objects.get(to)?);
    let (a_is, b_is) = (m.meant(a), m.meant(b));
    let w = words(&c.name);
    // what's written on it is what somebody meant
    let said = |starts: &[&str]| w.first().is_some_and(|w| starts.iter().any(|s| w.starts_with(s)));
    for (starts, r) in [
        (&["implement"][..], Relation::Implements),
        (&["extend", "inherit"], Relation::Extends),
        (&["publish", "announc", "emit", "produc"], Relation::PublishesTo),
        (&["consum", "subscrib", "listen"], Relation::ConsumesFrom),
        (&["call", "invok"], Relation::Calls),
        (&["depend"], Relation::DependsOn),
    ] {
        if said(starts) {
            return Some(r);
        }
    }
    let (reads, writes) = told_by_name(c);
    match keeps(m, b) {
        Keeps::Queue if a_is.kind != ObjectKind::Actor => return Some(if says(&w, &["receiv", "tak", "read", "process", "handl"]) { Relation::ReceivesFrom } else { Relation::SendsTo }),
        Keeps::Topic if a_is.kind != ObjectKind::Actor => return Some(if says(&w, &["receiv", "tak", "read", "process", "handl"]) { Relation::ConsumesFrom } else { Relation::PublishesTo }),
        Keeps::Data => {
            return Some(match (reads, writes) {
                (true, false) => Relation::ReadsFrom,
                (false, true) => Relation::WritesTo,
                _ => Relation::ReadsAndWrites,
            });
        }
        _ => {}
    }
    match (a_is.kind, b_is.kind) {
        (ObjectKind::Actor, _) => Some(Relation::Uses),
        // what it keeps goes to them
        (ObjectKind::Store, _) => (keeps(m, a) != Keeps::Data).then_some(Relation::SendsTo),
        (ObjectKind::Code, ObjectKind::Code) => {
            let is = |o: &Object, s: Subtype| o.subtype == Some(s);
            Some(if is(b_is, Subtype::Interface) && !is(a_is, Subtype::Interface) && w.is_empty() { Relation::Implements } else { Relation::Uses })
        }
        _ if said(&["send", "mail", "notif", "tell", "pass", "push", "forward"]) => Some(Relation::SendsTo),
        _ if said(&["receiv", "get", "take"]) => Some(Relation::ReceivesFrom),
        (_, ObjectKind::App | ObjectKind::Component) => {
            // a page in a browser or a program at somebody's desk isn't called by others
            let shown = matches!(b_is.subtype, Some(Subtype::WebApp | Subtype::MobileApp | Subtype::DesktopApp));
            Some(if shown || c.direction == Direction::None { Relation::Uses } else { Relation::Calls })
        }
        (_, ObjectKind::System) => {
            let asks = c.technologies.iter().filter_map(|t| m.technologies.get(t)).any(|t| {
                let n = t.name.to_lowercase();
                ["http", "rest", "grpc", "graphql", "soap"].iter().any(|k| n.contains(k))
            });
            Some(if asks { Relation::Calls } else { Relation::Uses })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_of_others_are_understood() {
        for r in Relation::ALL {
            assert_eq!(serde_json::to_value(r).unwrap(), r.id());
            for s in [r.id().to_string(), r.id().replace('-', "_"), r.name().to_string(), r.id().replace('-', "").to_uppercase()] {
                assert_eq!(Relation::read(&s), Some(r), "{s}");
            }
        }
        assert_eq!(Relation::read("reads"), Some(Relation::ReadsFrom));
        assert_eq!(Relation::read("likes"), None);
    }
}
