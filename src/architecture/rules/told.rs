//! What was found, in the forms that people and other programs read: plain text, JSON, SARIF 2.1.0, annotations for GitHub and the code
//! quality of GitLab.

use super::{Breach, Outcome, State};
use crate::architecture::findings::Severity;
use crate::architecture::{Id, Kind, Model};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};

/// One thing that was found, whatever found it.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// A word for what found it, that stays the same: the id of a rule, or such as `code/gone`.
    pub check: String,
    pub title: String,
    pub why: String,
    pub severity: Severity,
    pub message: String,
    /// Where it is, from the top of what's looked at on.
    pub file: Option<(String, Option<usize>)>,
    /// What it's about in the model, with the ids.
    pub objects: Vec<(Id, String)>,
    /// The same for as long as it's about the same.
    pub key: String,
    /// Why it's left as it is, if it is.
    pub left: Option<String>,
}

impl Item {
    /// A number for it that others keep to know it again.
    pub fn print(&self) -> String {
        Sha256::digest(self.key.as_bytes()).iter().take(16).map(|b| format!("{b:02x}")).collect()
    }
}

/// What rules came to, for others. `files` says where objects are written down, if that's known.
pub fn items(m: &Model, o: &Outcome, files: &dyn Fn(&Id) -> Option<(String, usize)>) -> Vec<Item> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    o.breaches.iter().map(|b| {
        let rule = m.landscape.rules.get(&b.rule);
        let there = b.objects.first().and_then(files);
        Item {
            check: check_name(m, &b.rule),
            title: rule.map(|r| r.name.clone()).unwrap_or_default(),
            why: rule.map(|r| r.why.clone()).unwrap_or_default(),
            severity: b.severity,
            message: b.text.plain(),
            file: b.file.clone().map(|(_, f, l)| (f, l)).or(there.map(|(f, l)| (f, Some(l)))),
            objects: b.objects.iter().map(|i| (i.clone(), m.name_of(Kind::Object, i))).collect(),
            key: {
                let key = named(m, b);
                // two connections can say the same
                let n = seen.entry(key.clone()).or_default();
                *n += 1;
                if *n > 1 { format!("{key} #{n}") } else { key }
            },
            left: b.except.as_ref().map(|e| e.reason.clone()),
        }
    }).collect()
}

/// The key of something by names, as a model that's read from files has other ids each time.
fn named(m: &Model, b: &Breach) -> String {
    let rest = b.key.strip_prefix(&format!("{}:", b.rule)).unwrap_or(&b.key);
    let rest = if let Some((r, f, _)) = &b.file {
        let more = rest.strip_prefix(&format!("{r}:{f}:")).unwrap_or(rest);
        format!("{}:{f}:{more}", m.landscape.code.repositories.get(r).map_or("", |r| &r.name))
    } else {
        let one = |id: &str| {
            let line = || m.connections.get(id).map(|c| format!("{} -> {}: {}", m.path_of(&c.from), m.path_of(&c.to), c.name));
            m.objects.get(id).map(|o| m.path_of(&o.id)).or_else(line).or_else(|| m.technologies.get(id).map(|t| t.name.clone())).unwrap_or_else(|| id.into())
        };
        rest.split(':').map(one).collect::<Vec<_>>().join(":")
    };
    format!("{}:{rest}", check_name(m, &b.rule))
}

/// A word for a rule that other programs can keep: where it's from, or its name with nothing but letters in it.
pub fn check_name(m: &Model, rule: &str) -> String {
    let Some(r) = m.landscape.rules.get(rule) else { return rule.into() };
    let word = |s: &str| s.to_lowercase().split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join("-");
    let own = if r.from.is_empty() { word(&r.name) } else { r.from.clone() };
    // two rules can be of the same one of a collection, or have names with no letter of these
    let first = |f: &dyn Fn(&super::Rule) -> bool| m.landscape.rules.iter().find(|(_, x)| f(x)).map(|x| x.0.as_str());
    let same = |x: &super::Rule| if r.from.is_empty() { x.from.is_empty() && word(&x.name) == own } else { x.from == r.from };
    if !own.is_empty() && first(&same) == Some(rule) { own } else { format!("{own}{}{rule}", if own.is_empty() { "" } else { "-" }) }
}

fn level(s: Severity) -> &'static str {
    match s {
        Severity::High => "error",
        Severity::Medium => "warning",
        Severity::Low => "note",
    }
}

/// For GitHub's code scanning and others. What has no file is said to be in `model`, the file that the model is in.
pub fn sarif(all: &[Item], version: &str, model: &str) -> Value {
    let mut rules: BTreeMap<&str, &Item> = BTreeMap::new();
    for i in all {
        rules.entry(&i.check).or_insert(i);
    }
    let number: BTreeMap<&str, usize> = rules.keys().enumerate().map(|(n, k)| (*k, n)).collect();
    let described: Vec<Value> = rules.values().map(|i| {
        let why = if i.why.is_empty() { &i.title } else { &i.why };
        json!({ "id": i.check, "name": i.title, "shortDescription": { "text": i.title }, "fullDescription": { "text": why }, "defaultConfiguration": { "level": level(i.severity) } })
    }).collect();
    let results: Vec<Value> = all.iter().map(|i| {
        let (file, line) = i.file.clone().unwrap_or((model.into(), None));
        let mut place = json!({ "physicalLocation": { "artifactLocation": { "uri": address(&file), "uriBaseId": "SRCROOT" }, "region": { "startLine": line.unwrap_or(1) } } });
        if !i.objects.is_empty() {
            place["logicalLocations"] = i.objects.iter().take(10).map(|(id, n)| json!({ "name": n, "fullyQualifiedName": id, "kind": "element" })).collect();
        }
        let mut r = json!({
            "ruleId": i.check, "ruleIndex": number[i.check.as_str()], "level": level(i.severity), "message": { "text": i.message }, "locations": [place],
            "partialFingerprints": { "excalipanel/v1": i.print() },
        });
        if let Some(l) = &i.left {
            r["suppressions"] = json!([{ "kind": "external", "justification": l }]);
        }
        r
    }).collect();
    json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json", "version": "2.1.0",
        "runs": [{ "tool": { "driver": { "name": "excalipanel", "version": version, "rules": described } }, "columnKind": "unicodeCodePoints", "results": results }],
    })
}

/// A path as an address, which has no spaces and the like in it.
fn address(path: &str) -> String {
    path.bytes().map(|b| match b {
        b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => (b as char).to_string(),
        b => format!("%{b:02X}"),
    }).collect()
}

/// Lines that GitHub shows next to the code of a pull request.
pub fn github(all: &[Item], model: &str) -> String {
    // what a terminal would take for more than a text has no place in a log either
    let text = |s: &str| s.chars().filter(|c| !c.is_control() || matches!(c, '\r' | '\n')).collect::<String>().replace('%', "%25").replace('\r', "%0D").replace('\n', "%0A");
    let value = |s: &str| text(s).replace(':', "%3A").replace(',', "%2C");
    all.iter().filter(|i| i.left.is_none()).map(|i| {
        let word = match i.severity {
            Severity::High => "error",
            Severity::Medium => "warning",
            Severity::Low => "notice",
        };
        let (file, line) = i.file.clone().unwrap_or((model.into(), None));
        let why = if i.why.is_empty() { String::new() } else { format!("\n{}", i.why) };
        format!("::{word} file={},line={},title={}::{}\n", value(&file), line.unwrap_or(1), value(&i.title), text(&format!("{}{why}", i.message)))
    }).collect()
}

/// What GitLab shows in a merge request as code quality.
pub fn gitlab(all: &[Item], model: &str) -> Value {
    all.iter().filter(|i| i.left.is_none()).map(|i| {
        let severity = match i.severity {
            Severity::High => "critical",
            Severity::Medium => "major",
            Severity::Low => "minor",
        };
        let (file, line) = i.file.clone().unwrap_or((model.into(), None));
        json!({ "description": i.message, "check_name": i.check, "fingerprint": i.print(), "severity": severity, "location": { "path": file, "lines": { "begin": line.unwrap_or(1) } } })
    }).collect()
}

pub fn as_json(i: &Item) -> Value {
    let mut v = json!({
        "check": i.check, "title": i.title, "severity": i.severity, "message": i.message, "fingerprint": i.print(),
        "objects": i.objects.iter().map(|(id, n)| json!({ "id": id, "name": n })).collect::<Vec<_>>(),
    });
    if !i.why.is_empty() {
        v["why"] = json!(i.why);
    }
    if let Some((f, l)) = &i.file {
        v["file"] = json!(f);
        if let Some(l) = l {
            v["line"] = json!(l);
        }
    }
    if let Some(l) = &i.left {
        v["leftBecause"] = json!(l);
    }
    v
}

/// How each rule came out, in a word and with why.
pub fn state_word(s: &State) -> (&'static str, Option<String>) {
    match s {
        State::Kept => ("kept", None),
        State::Broken(n) => ("broken", Some(n.to_string())),
        State::Off => ("off", None),
        State::Unclear(t) => ("unclear", Some(t.plain())),
        State::NoCode => ("no-code", None),
    }
}
