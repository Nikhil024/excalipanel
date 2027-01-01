//! What one has to know about a part before changing it: what it is, whose it is, what's beside it, what was decided and which rules it has
//! to keep. For people at a command line, for agents that write code, and as the `CODEOWNERS` of a repository.

use super::code::{Glob, Owners, Place, places_of};
use super::ownership::owners;
use super::radar::{Ring, Verdicts, verdict_of};
use super::rules::{self, What, in_order};
use super::{DecisionStatus, Graph, Id, Kind, Model, Object, ObjectKind, Project, Status, dependencies, exchange, plain_name, reach};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// How many of each are told of.
const MOST: usize = 40;
const LONGEST: usize = 1500;

/// Something that's needed or needs something, how many steps away, and who looks after it.
#[derive(Clone, Debug, PartialEq)]
pub struct Reached {
    pub object: Id,
    pub path: String,
    pub steps: usize,
    pub owners: Vec<String>,
}

fn names(m: &Model, l: &[&Id]) -> Vec<String> {
    let mut out: Vec<String> = l.iter().filter_map(|t| m.teams.get(*t)).map(|t| t.name.clone()).collect();
    out.sort_by_key(|n| plain_name(n));
    out
}

pub fn owner_names(m: &Model, o: &Object) -> Vec<String> {
    names(m, &owners(m, o).0)
}

/// What an object needs, or what needs it, the nearest first. What's inside of others isn't told by itself.
pub fn reached(m: &Model, g: &Graph, object: &str, forward: bool, most: usize) -> Vec<Reached> {
    let all = reach(m, g, object, forward);
    let mut out: Vec<Reached> = all.iter().filter(|(_, n)| **n <= most).filter_map(|(id, n)| {
        let o = m.objects.get(id)?;
        Some(Reached { object: id.clone(), path: m.path_of(id), steps: *n, owners: owner_names(m, o) })
    }).collect();
    out.sort_by_cached_key(|r| (r.steps, r.path.to_lowercase(), r.object.clone()));
    out
}

/// The decisions about something or about what it's in, those that hold first.
pub fn decisions(m: &Model, objects: &[Id]) -> Vec<Id> {
    let about: BTreeSet<Id> = objects.iter().flat_map(|o| m.above(o).into_iter().map(|a| a.id.clone()).chain([o.clone()])).collect();
    let mut all: Vec<_> = m.decisions.values().filter(|d| d.objects.iter().any(|o| about.contains(o))).collect();
    let rank = |s: DecisionStatus| match s {
        DecisionStatus::Accepted => 0,
        DecisionStatus::Draft => 1,
        _ => 2,
    };
    all.sort_by_key(|d| (rank(d.status), std::cmp::Reverse(d.number)));
    all.into_iter().map(|d| d.id.clone()).collect()
}

/// The versions in which something wasn't as in the one before, the newest first: the name, the time and what became of it.
pub fn versions(p: &Project, object: &str) -> Vec<(String, i64, &'static str)> {
    let mut out = vec![];
    let mut later = p.model.objects.get(object).cloned();
    let mut name = ("Now".to_string(), 0);
    let mut all: Vec<_> = p.versions.iter().collect();
    all.sort_by_key(|v| std::cmp::Reverse(v.time));
    let bare = |o: &Arc<Object>| Object { updated: 0, ..Object::clone(o) };
    for v in all {
        let was = v.model.objects.get(object).cloned();
        let what = match (&was, &later) {
            (None, Some(_)) => Some("new"),
            (Some(_), None) => Some("gone"),
            (Some(a), Some(b)) if !Arc::ptr_eq(a, b) && bare(a) != bare(b) => Some("changed"),
            _ => None,
        };
        if let Some(w) = what {
            out.push((name.0.clone(), name.1, w));
        }
        (later, name) = (was, (v.name.clone(), v.time));
    }
    if later.is_some() && !p.versions.is_empty() {
        out.push((name.0, name.1, "new"));
    }
    out.truncate(10);
    out
}

/// The rules about code that a file has to keep.
pub fn rules_for_file(m: &Model, path: &str) -> Vec<Id> {
    let fits = |w: &What| match w {
        What::Text { files, .. } | What::FileNames { files, .. } | What::Imports { files, .. } => Glob::new(files).is_ok_and(|g| g.fits(path)),
        _ => false,
    };
    in_order(m).into_iter().filter(|(_, r)| !r.off && r.what().is_some_and(fits)).map(|r| r.0.clone()).collect()
}

/// Why a file or a line is there: whose it is and what it has to do with.
#[derive(Clone, Debug, PartialEq)]
pub struct Why {
    /// The most inner things that it's of.
    pub objects: Vec<Id>,
    /// The folder or the file that says so.
    pub by: String,
    pub owners: Vec<String>,
    pub decisions: Vec<Id>,
    pub rules: Vec<Id>,
    /// Of the first of these.
    pub versions: Vec<(String, i64, &'static str)>,
}

pub fn why(p: &Project, g: &Graph, repository: &str, path: &str, line: Option<u32>) -> Why {
    let m = &p.model;
    let (by, objects) = Owners::new(m).with_way(repository, path, line);
    let mut own: Vec<String> = objects.iter().filter_map(|o| m.objects.get(o)).flat_map(|o| owner_names(m, o)).collect();
    own.sort_by_key(|n| plain_name(n));
    own.dedup();
    let mut rules: Vec<Id> = rules_for_file(m, path);
    for r in objects.iter().take(3).flat_map(|o| rules::about(m, g, o)) {
        if !rules.contains(&r) {
            rules.push(r);
        }
    }
    Why { decisions: decisions(m, &objects), versions: objects.first().map(|o| versions(p, o)).unwrap_or_default(), owners: own, rules, by, objects }
}

// ------------------------------------------------------------------------------ CODEOWNERS

/// The lines that such a block begins and ends with. What's outside of them is nobody else's business.
pub const BEGINS: &str = "# begin: from the model of Excalipanel. Change it there, not here";
pub const ENDS: &str = "# end: from the model of Excalipanel";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CodeOwners {
    pub block: String,
    /// What has an owner and doesn't say where it is, and what says where it is and has no owner.
    pub without_place: Vec<Id>,
    pub without_owner: Vec<Id>,
}

/// How a team is called by whoever hosts the code: what its description has with an `@`, or else its name behind that of the organization.
/// Nothing if its name has no letter that's allowed there.
pub fn team_handle(m: &Model, team: &str, organization: &str) -> String {
    let Some(t) = m.teams.get(team) else { return String::new() };
    let fits = |w: &&str| w.len() > 1 && w.starts_with('@') && w[1..].chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '/' | '.'));
    if let Some(w) = t.description.split_whitespace().map(|w| w.trim_end_matches(['.', ',', ';', ')'])).find(fits) {
        return w.into();
    }
    let slug = plain_name(&t.name).split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join("-");
    if slug.is_empty() {
        return String::new();
    }
    let org = organization.trim_start_matches('@').trim_matches('/');
    if org.is_empty() { format!("@{slug}") } else { format!("@{org}/{slug}") }
}

/// Who owns which folders of a repository. The last line that fits counts there, so what's further in comes later.
pub fn codeowners(m: &Model, repository: &str, organization: &str) -> CodeOwners {
    let mut out = CodeOwners::default();
    let mut by: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for o in m.objects.values().filter(|o| super::code::has_places(o.kind) && o.status != Status::Removed && !o.external) {
        let own: Vec<Place> = places_of(m, o).into_iter().map(|p| p.0).filter(|p| p.repository == repository).collect();
        let (teams, is_own) = owners(m, o);
        if own.is_empty() {
            if is_own && !teams.is_empty() && places_of(m, o).is_empty() {
                out.without_place.push(o.id.clone());
            }
            continue;
        }
        let handles: Vec<String> = teams.iter().map(|t| team_handle(m, t, organization)).filter(|h| !h.is_empty()).collect();
        if handles.is_empty() {
            out.without_owner.push(o.id.clone());
            continue;
        }
        // one that isn't a path, as nobody looked at what's in a file from elsewhere, could make a line of its own
        for p in own.into_iter().filter(|p| super::code::tidy(&p.path).is_some_and(|t| t == p.path)) {
            by.entry(p.path).or_default().extend(handles.iter().cloned());
        }
    }
    // what only says the same as what it's in is left out
    let same = |p: &str, h: &BTreeSet<String>| {
        let mut up = p;
        while !up.is_empty() {
            up = up.rsplit_once('/').map_or("", |x| x.0);
            if let Some(x) = by.get(up) {
                return x == h;
            }
        }
        false
    };
    let mut lines: Vec<(usize, String, String)> = by.iter().filter(|(p, h)| !same(p, h)).map(|(p, h)| {
        let file = p.rsplit('/').next().is_some_and(|n| n.trim_start_matches('.').contains('.') || is_file(n));
        // these mean something there
        let way: String = p.chars().flat_map(|c| if matches!(c, ' ' | '#' | '*' | '?' | '[' | '!' | '\\') { vec!['\\', c] } else { vec![c] }).collect();
        let way = if p.is_empty() { "*".into() } else if file { format!("/{way}") } else { format!("/{way}/") };
        (if p.is_empty() { 0 } else { 1 + p.matches('/').count() }, way, h.iter().cloned().collect::<Vec<_>>().join(" "))
    }).collect();
    lines.sort();
    let wide = lines.iter().map(|l| l.1.chars().count()).max().unwrap_or(0).min(60);
    out.block = format!("{BEGINS}\n{}{ENDS}\n", lines.iter().map(|(_, w, h)| format!("{w:wide$} {h}\n")).collect::<String>());
    [&mut out.without_place, &mut out.without_owner].into_iter().for_each(|l| l.sort_by_cached_key(|o| m.path_of(o).to_lowercase()));
    out
}

/// Whether something without an ending is a file, as those of tools are.
fn is_file(name: &str) -> bool {
    ["Makefile", "Dockerfile", "Containerfile", "Gemfile", "Rakefile", "LICENSE", "CODEOWNERS", "README", "justfile", "gradlew", "mvnw"].contains(&name)
        || name.ends_with("file") && name.starts_with(char::is_uppercase)
}

/// A `CODEOWNERS` with the block in the place of the one that's there, or at the end. All else stays as it is, letter by letter. If the
/// last line of the block is gone, nobody knows how far it went, so what's below stays too.
pub fn with_block(text: &str, block: &str) -> String {
    let all: Vec<&str> = text.split_inclusive('\n').collect();
    let is = |l: &&str, w: &str| l.trim_end() == w;
    let windows = all.first().is_some_and(|l| l.ends_with("\r\n"));
    let block = if windows { block.replace('\n', "\r\n") } else { block.to_string() };
    if let Some(from) = all.iter().position(|l| is(l, BEGINS)) {
        let to = all[from..].iter().position(|l| is(l, ENDS)).map_or(from, |n| from + n);
        return all[..from].concat() + &block + &all[to + 1..].concat();
    }
    let end = if windows { "\r\n" } else { "\n" };
    let mut out = text.to_string();
    if !out.is_empty() && !out.ends_with('\n') {
        out += end;
    }
    if !out.is_empty() && !out.ends_with("\n\n") && !out.ends_with("\n\r\n") {
        out += end;
    }
    out + &block
}

// ------------------------------------------------------------------------------ for agents

fn cut(s: &str) -> String {
    let s = s.trim();
    if s.chars().count() <= LONGEST { s.into() } else { s.chars().take(LONGEST).collect::<String>() + "…" }
}

/// All there's to know about an object for whoever changes its code, as Markdown. It has nothing private in it.
pub fn page(p: &Project, g: &Graph, object: &str, shared: &Verdicts) -> Option<String> {
    let m = &p.model;
    let o = m.objects.get(object).filter(|o| o.kind != ObjectKind::Root)?;
    let say = |s: &str| exchange::redacted(s);
    let line = |s: &str| say(s).split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = format!("# {}\n\n", line(&m.path_of(object)));
    let word = o.subtype.map_or_else(|| o.kind.word().to_string(), |s| format!("{} ({})", o.kind.word(), s.name().to_lowercase()));
    let mut first = vec![format!("- Kind: {word}{}", if o.external { ", external" } else { "" })];
    if o.status != Status::Live {
        first.push(format!("- Status: {}", serde_json::to_value(o.status).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default()));
    }
    let own = owner_names(m, o);
    first.push(format!("- Owner: {}", if own.is_empty() { "nobody says".into() } else { own.join(", ") }));
    let places: Vec<String> = places_of(m, o).iter().map(|(p, _)| format!("`{}`{}", p.told(), m.landscape.code.repositories.get(&p.repository).map(|r| format!(" in {}", r.name)).unwrap_or_default())).collect();
    if !places.is_empty() {
        first.push(format!("- Code: {}", places.join(", ")));
    }
    let tags: Vec<String> = o.tags.iter().map(|t| m.name_of(Kind::Tag, t)).collect();
    if !tags.is_empty() {
        first.push(format!("- Tags: {}", tags.join(", ")));
    }
    out += &first.join("\n");
    out += "\n\n";
    for t in [&o.caption, &o.description] {
        if !t.trim().is_empty() {
            out += &format!("{}\n\n", cut(&say(t)));
        }
    }
    let technologies: Vec<String> = o.technologies.iter().filter_map(|t| m.technologies.get(t)).map(|t| match verdict_of(t, shared).map(|v| v.0) {
        Some(v) if v.ring == Ring::Hold => format!("- {}: **on hold**, not for anything new{}", t.name, if v.reason.is_empty() { String::new() } else { format!(". {}", line(&v.reason)) }),
        Some(v) => format!("- {} ({})", t.name, v.ring.name().to_lowercase()),
        None => format!("- {}", t.name),
    }).collect();
    if !technologies.is_empty() {
        out += &format!("## Made with\n\n{}\n\n", technologies.join("\n"));
    }
    let inside: Vec<String> = g.children(object).iter().filter_map(|c| m.objects.get(c)).filter(|c| c.status != Status::Removed).take(MOST).map(|c| format!("- {}{}", line(&c.name), if c.caption.is_empty() { String::new() } else { format!(": {}", line(&c.caption)) })).collect();
    if !inside.is_empty() {
        out += &format!("## In it\n\n{}\n\n", inside.join("\n"));
    }
    let all = dependencies(m, g, object);
    for (title, incoming) in [("## Uses", false), ("## Used by", true)] {
        let mut l = vec![];
        for d in all.iter().filter(|d| if incoming { d.incoming } else { d.outgoing }) {
            let far = m.objects.get(&d.far);
            let who = far.map(|f| owner_names(m, f)).unwrap_or_default();
            let what = line(&d.connection.name);
            let kind = d.connection.relation.map(|r| r.name().to_lowercase()).unwrap_or_default();
            let said = [what, kind].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
            l.push(format!("- {}{}{}", line(&m.path_of(&d.far)), if said.is_empty() { String::new() } else { format!(": {said}") }, if who.is_empty() { String::new() } else { format!(" (ask {})", who.join(", ")) }));
        }
        l.dedup();
        if !l.is_empty() {
            let more = l.len().saturating_sub(MOST);
            l.truncate(MOST);
            out += &format!("{title}\n\n{}\n{}\n", l.join("\n"), if more > 0 { format!("- and {more} more\n") } else { String::new() });
        }
    }
    let decided: Vec<String> = decisions(m, &[object.to_string()]).iter().filter_map(|d| m.decisions.get(d)).take(12).map(|d| {
        let status = serde_json::to_value(d.status).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default();
        let text = [&d.summary, &d.decision].into_iter().find(|t| !t.trim().is_empty()).map(|t| format!("\n\n  {}", cut(&say(t)).replace('\n', "\n  "))).unwrap_or_default();
        format!("- **{}. {}** ({status}){text}", d.number, line(&d.title))
    }).collect();
    if !decided.is_empty() {
        out += &format!("## Decided\n\nWhat's accepted holds until another decision takes its place.\n\n{}\n\n", decided.join("\n"));
    }
    let mut kept = rules::about(m, g, object);
    // where its code is, the rules for these files hold as well
    let code = in_order(m).into_iter().filter(|(_, r)| !r.off && r.is_of_code() && !places.is_empty() && r.trouble(m).is_none());
    kept.extend(code.map(|r| r.0.clone()));
    let kept: Vec<String> = kept.iter().filter_map(|r| m.landscape.rules.get(r)).take(MOST).map(|r| {
        let files = match r.what() {
            Some(What::Text { files, .. } | What::FileNames { files, .. } | What::Imports { files, .. }) if !files.is_empty() => format!(" In `{files}`."),
            _ => String::new(),
        };
        format!("- **{}** ({}){}{}", line(&r.name), r.severity.name().to_lowercase(), if r.why.is_empty() { String::new() } else { format!(": {}{}", line(&r.why), if files.is_empty() || r.why.trim_end().ends_with(['.', '!', '?']) { "" } else { "." }) }, files)
    }).collect();
    if !kept.is_empty() {
        out += &format!("## Rules to keep\n\n{}\n\n", kept.join("\n"));
    }
    let broken = rules::check_model(m, g, shared);
    let broken: Vec<String> = broken.open().filter(|b| b.objects.first().is_some_and(|x| m.is_within(x, object))).take(12).map(|b| format!("- {}", line(&b.text.plain()))).collect();
    if !broken.is_empty() {
        out += &format!("## Broken already\n\nDon't add to these.\n\n{}\n\n", broken.join("\n"));
    }
    Some(out.trim_end().to_string() + "\n")
}

/// A few facts about an object for a list.
pub fn row(m: &Model, id: &str) -> Value {
    let Some(o) = m.objects.get(id) else { return Value::Null };
    let places: Vec<Value> = places_of(m, o).into_iter().map(|(p, _)| json!({ "repository": m.landscape.code.repositories.get(&p.repository).map(|r| r.name.clone()), "path": p.path, "line": p.line })).collect();
    let mut v = json!({ "id": o.id, "name": o.name, "path": m.path_of(id), "type": o.kind, "owners": owner_names(m, o) });
    if !places.is_empty() {
        v["places"] = json!(places);
    }
    v
}
